use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender, TryRecvError};
use std::thread::JoinHandle;

use super::served::{Asking, Refused, Servers};
use super::{
    App, Arc, Buffer, CMode, Duration, HashMap, Instant, KeyCode, KeyEvent, KeyModifiers, Kind,
    MAX_LABEL_TEXT, Mode, PathBuf, Paths, PickItem, PickerKind, TextLine, Tree, Walked, at_label,
    buffer, clip, git, search,
};
use crate::d_count::{Outcome, Pressed};
use crate::lsp::Failed;

pub const SEARCHING_AFTER: Duration = Duration::from_millis(250);
pub(super) const SEARCHING: &str = "searching…";

type Warming = HashMap<Kind, Option<JoinHandle<Walked>>>;
type AtBase = Option<(String, Box<App>)>;

#[derive(Default)]
pub struct Background {
    pub waits: Option<Duration>,
    searcher: Option<Searcher>,
    search: Option<Search>,
    pub(super) dropped: Vec<JoinHandle<()>>,
    pub servers: Option<Servers>,
    counted: Vec<Pressed>,
}

struct Searcher {
    asks: Sender<Ask>,
    told: Receiver<Told>,
    dropped: Arc<AtomicBool>,
    thread: JoinHandle<()>,
}

struct Search {
    place: Place,
    since: Instant,
    told: Option<Told>,
    server: Option<Asking>,
    language: String,
}

#[derive(PartialEq)]
struct Place {
    at: Option<(PathBuf, TextLine, usize)>,
    edits: usize,
    on_disk: u64,
    previewing: bool,
}

#[derive(Clone)]
struct Caches {
    external: HashMap<Kind, (Vec<PathBuf>, Paths)>,
    walked_roots: HashMap<PathBuf, Paths>,
    node_modules_of: Option<PathBuf>,
    otp: Option<Vec<PathBuf>>,
    c_includes: HashMap<(PathBuf, CMode), Paths>,
    clang_include: std::sync::OnceLock<Option<PathBuf>>,
    c_files: HashMap<CMode, (Paths, Paths)>,
}

struct Ask {
    root: PathBuf,
    files: Vec<PathBuf>,
    path: Option<PathBuf>,
    lines: Vec<String>,
    format: buffer::Format,
    at: (usize, usize, Option<(usize, usize)>),
    review: Option<git::Review>,
    diff: git::Diff,
    go_build: search::GoBuild,
    shaped: Arc<search::ShapedFiles>,
    caches: Caches,
    warming: Warming,
}

struct Told {
    message: String,
    message_path: Option<(String, usize)>,
    picked: Option<(PickerKind, String, Vec<PickItem>)>,
    jumped: Vec<PickItem>,
    caches: Option<Caches>,
    warming: Warming,
    served: Option<(Outcome, String, Instant)>,
}

impl Search {
    fn still_at(&self, now: &Place) -> bool {
        let was = &self.place;
        let saved_since = was.on_disk != now.on_disk;
        let unsaved_text_was_sent = self.server.is_some();
        (&was.at, was.edits, was.previewing) == (&now.at, now.edits, now.previewing)
            && (!saved_since || unsaved_text_was_sent)
    }
}

impl Told {
    fn said(message: String) -> Self {
        Self {
            message,
            message_path: None,
            picked: None,
            jumped: Vec::new(),
            caches: None,
            warming: Warming::new(),
            served: None,
        }
    }

    fn served(outcome: Outcome, server: &str, message: String) -> Self {
        Self {
            served: Some((outcome, server.to_owned(), Instant::now())),
            ..Self::said(message)
        }
    }
}

impl Searcher {
    fn start() -> Self {
        let (asks, asked) = mpsc::channel::<Ask>();
        let (tell, told) = mpsc::channel();
        let dropped = Arc::new(AtomicBool::new(false));
        let flag = Arc::clone(&dropped);
        let named = std::thread::Builder::new().name(search::THREAD.into());
        let thread = named.spawn(move || {
            search::drop_this_thread_s_search_on(flag);
            let mut at_base = None;
            for ask in asked {
                let told = ask.answer(&mut at_base);
                if tell.send(told).is_err() {
                    break;
                }
            }
        });
        let thread = thread.expect("a thread for d's search");
        Self {
            asks,
            told,
            dropped,
            thread,
        }
    }
}

impl Ask {
    fn answer(self, at_base: &mut AtBase) -> Told {
        let mut buf = Buffer::empty();
        (buf.path, buf.lines) = (self.path, self.lines);
        buf.set_format(self.format);
        let mut app = App::new(self.root, Tree::default(), self.files, buf, None);
        (app.line, app.col, app.deleted) = self.at;
        (app.review, app.diff, app.go_build) = (self.review, self.diff, self.go_build);
        (app.shaped, app.warming) = (self.shaped, self.warming);
        app.adopt(self.caches);
        app.at_base = at_base.take();
        app.history.clear();
        let (message, picked, _) = app.answer_of_d();
        *at_base = app.at_base.take();
        let last = app.history.len().saturating_sub(1);
        let jumped = (app.history.iter().enumerate())
            .filter_map(|(n, (path, at, col))| {
                let (line, deleted) = match *at {
                    TextLine::File(l) => (l + 1, false),
                    TextLine::Deleted(k, i) if n == last => {
                        let from = app.diff.ghost_from.get(&k).copied().unwrap_or(0);
                        (from + i + 1, true)
                    }
                    TextLine::Deleted(..) => return None,
                };
                Some(PickItem {
                    label: String::new(),
                    path: path.clone(),
                    line,
                    col: *col,
                    code_at: None,
                    path_at: None,
                    deleted,
                })
            })
            .collect();
        Told {
            message,
            message_path: app.message_path.take(),
            picked,
            jumped,
            caches: Some(app.caches()),
            warming: std::mem::take(&mut app.warming),
            served: None,
        }
    }
}

impl App {
    pub fn searching(&self) -> bool {
        self.background.search.is_some()
    }

    pub fn searching_on_disk(&self) -> bool {
        (self.background.search.as_ref()).is_some_and(|s| s.server.is_none())
    }

    fn place(&self) -> Place {
        Place {
            at: self.pos(),
            edits: self.undo.len(),
            on_disk: self.buf.disk_hash,
            previewing: self.previewing(),
        }
    }

    fn caches(&self) -> Caches {
        Caches {
            external: self.external.clone(),
            walked_roots: self.walked_roots.clone(),
            node_modules_of: self.node_modules_of.clone(),
            otp: self.otp.clone(),
            c_includes: self.c_includes.clone(),
            clang_include: self.clang_include.clone(),
            c_files: self.c_files.clone(),
        }
    }

    fn adopt(&mut self, c: Caches) {
        (self.external, self.walked_roots) = (c.external, c.walked_roots);
        (self.node_modules_of, self.otp) = (c.node_modules_of, c.otp);
        (self.c_includes, self.clang_include, self.c_files) =
            (c.c_includes, c.clang_include, c.c_files);
    }

    pub(super) fn define(&mut self) {
        let served = self.background.servers.is_some() && self.kind() != Some(Kind::Markdown);
        let wait = match self.background.waits {
            Some(wait) => wait,
            None if served => SEARCHING_AFTER,
            None => return self.goto_definition(),
        };
        let place = self.place();
        let search = match self.background.search.take() {
            Some(s) if s.still_at(&place) => s,
            stale => {
                self.background.search = stale;
                self.drop_search();
                if served {
                    let language = self.served_language().unwrap_or_default().to_owned();
                    let since = Instant::now();
                    let (told, server) = match self.ask_server() {
                        Ok(asking) => (None, Some(asking)),
                        Err(told) => (Some(*told), None),
                    };
                    Search {
                        place,
                        since,
                        told,
                        server,
                        language,
                    }
                } else {
                    self.ask(self.place())
                }
            }
        };
        self.wait_for(search, wait);
    }

    fn ask_server(&mut self) -> Result<Asking, Box<Told>> {
        if self.base_place().is_some() {
            return Err(Box::new(Told::served(
                Outcome::NoAnswer,
                "",
                "no definition".into(),
            )));
        }
        let language = self.served_language().unwrap_or("this file").to_owned();
        let no_server = || {
            let message = format!("no language server for {language}");
            Box::new(Told::served(Outcome::NoServer, "", message))
        };
        let Some((_, word)) = self.word_here(self.kind()) else {
            return Err(Box::new(Told::said("no word".into())));
        };
        let word = word.to_owned();
        let Some(path) = self.buf.path.clone() else {
            return Err(no_server());
        };
        let text = self.served_text();
        let at = (self.line, self.col);
        let servers = (self.background.servers.as_mut())
            .ok_or_else(|| Box::new(Told::said(String::new())))?;
        servers
            .ask(&path, text, at, word, false)
            .map_err(|refused| match refused {
                Refused::NoServer => no_server(),
                Refused::Exited(name) => {
                    Box::new(Told::served(Outcome::Died, &name, format!("{name} exited")))
                }
            })
    }

    fn hear(&mut self, asking: &mut Asking, wait: Duration) -> Option<Told> {
        let by = Instant::now() + wait;
        loop {
            let left = by.saturating_duration_since(Instant::now());
            let places = match asking.asked.answer.recv_timeout(left) {
                Ok(Ok(places)) => places,
                Ok(Err(Failed)) => {
                    let said = format!("{}: {} failed", asking.word, asking.name);
                    return Some(Told::served(Outcome::Failed, &asking.name, said));
                }
                Err(RecvTimeoutError::Timeout) => return None,
                Err(RecvTimeoutError::Disconnected) => {
                    let name = &asking.name;
                    return Some(Told::served(Outcome::Died, name, format!("{name} exited")));
                }
            };
            if let Some(told) = self.told_of(asking, places) {
                return Some(told);
            }
            let text = self.served_text();
            let servers = self.background.servers.as_mut()?;
            let word = std::mem::take(&mut asking.word);
            match servers.ask(&asking.path, text, asking.at, word, true) {
                Ok(again) => *asking = again,
                Err(Refused::NoServer) => {
                    let message = "no definition".into();
                    return Some(Told::served(Outcome::NoAnswer, &asking.name, message));
                }
                Err(Refused::Exited(name)) => {
                    let message = format!("{name} exited");
                    return Some(Told::served(Outcome::Died, &name, message));
                }
            }
        }
    }

    fn told_of(&self, asking: &Asking, places: Vec<crate::lsp::Place>) -> Option<Told> {
        let mut found: Vec<crate::lsp::Place> = Vec::new();
        let mut on_itself = false;
        for mut p in places {
            p.path = asking.in_worktree(p.path);
            if p.path == asking.path && p.line == asking.at.0 {
                on_itself = true;
            } else if !found.iter().any(|f| f.path == p.path && f.line == p.line) {
                found.push(p);
            }
        }
        if found.is_empty() && on_itself && !asking.implementations {
            return None;
        }
        let files: Vec<PathBuf> = found.iter().map(|p| p.path.clone()).collect();
        found.sort_by_key(|p| (files.iter().position(|f| *f == p.path), p.line));
        let (word, name) = (&asking.word, &asking.name);
        let via = format!("{word}: via {name}");
        let items: Vec<PickItem> = found.iter().map(|p| self.served_item(p)).collect();
        Some(match items.len() {
            0 => Told::served(Outcome::NoAnswer, name, format!("{word}: no definition")),
            1 => Told {
                jumped: (items.into_iter())
                    .map(|item| PickItem {
                        path: self.root.join(&item.path),
                        ..item
                    })
                    .collect(),
                ..Told::served(Outcome::Jump, name, via)
            },
            n => {
                let what = if asking.implementations {
                    "implementations"
                } else {
                    "declarations"
                };
                let status = format!("{via}, {n} {what}");
                Told {
                    picked: Some((PickerKind::Definitions, status.clone(), items)),
                    ..Told::served(Outcome::List, name, status)
                }
            }
        })
    }

    fn served_item(&self, p: &crate::lsp::Place) -> PickItem {
        let text = if self.buf.path.as_deref() == Some(p.path.as_path()) {
            self.buf.lines.get(p.line).cloned()
        } else {
            (std::fs::read_to_string(&p.path).ok())
                .and_then(|t| t.lines().nth(p.line).map(str::to_owned))
        };
        let shown = p.path.strip_prefix(&self.root).unwrap_or(&p.path);
        let head = format!("{}: ", at_label(shown, p.line + 1));
        PickItem {
            label: head.clone() + &clip(text.unwrap_or_default().trim(), MAX_LABEL_TEXT),
            code_at: Some(head.len()),
            path_at: Some(0..shown.display().to_string().len()),
            line: p.line + 1,
            col: p.col,
            deleted: false,
            path: shown.to_path_buf(),
        }
    }

    fn searching_says(&mut self) -> String {
        let bg = &mut self.background;
        if let (
            Some(Search {
                server: Some(a), ..
            }),
            Some(servers),
        ) = (&bg.search, &mut bg.servers)
        {
            let loading = format!("{SEARCHING} {} is loading", a.name);
            if self.message == loading || servers.loading(a) {
                self.message_name = naming(&loading, &a.name);
                return loading;
            }
        }
        SEARCHING.into()
    }

    fn served_text(&self) -> String {
        let text = String::from_utf8_lossy(&self.buf.to_bytes()).into_owned();
        match text.strip_prefix('\u{feff}') {
            Some(without_bom) => without_bom.to_owned(),
            None => text,
        }
    }

    fn sync_shown(&mut self) {
        let bg = &mut self.background;
        let Some(servers) = &mut bg.servers else {
            return;
        };
        let now = Instant::now();
        let held = (bg.search.as_ref()).and_then(|s| s.server.as_ref());
        servers.tick(now, held);
        let at = (self.buf.path.clone())
            .filter(|_| !self.buf.binary())
            .map(|path| (path, self.buf.disk_hash));
        if servers.synced == at {
            return;
        }
        if let Some((left, _)) = servers.synced.take()
            && at.as_ref().is_none_or(|(path, _)| *path != left)
        {
            servers.close(&left);
        }
        let Some(at) = at else {
            return;
        };
        let text = self.served_text();
        if let Some(servers) = &mut self.background.servers {
            servers.show(&at.0, text, now);
            servers.synced = Some(at);
        }
    }

    fn ask(&mut self, place: Place) -> Search {
        let warming = (self.warming.iter_mut())
            .filter_map(|(kind, walk)| walk.take().map(|w| (*kind, Some(w))))
            .collect();
        let ask = Ask {
            root: self.root.clone(),
            files: self.files.clone(),
            path: self.buf.path.clone(),
            lines: self.buf.lines.clone(),
            format: self.buf.format(),
            at: (self.line, self.col, self.deleted),
            review: self.review.clone(),
            diff: self.diff.clone(),
            go_build: self.go_build.clone(),
            shaped: Arc::clone(&self.shaped),
            caches: self.caches(),
            warming,
        };
        let searcher = self.background.searcher.get_or_insert_with(Searcher::start);
        if searcher.asks.send(ask).is_err() {
            self.searcher_died();
        }
        Search {
            place,
            since: Instant::now(),
            told: None,
            server: None,
            language: String::new(),
        }
    }

    fn wait_for(&mut self, mut search: Search, wait: Duration) {
        let left = wait.saturating_sub(search.since.elapsed());
        if search.told.is_none()
            && let Some(asking) = &mut search.server
        {
            search.told = self.hear(asking, left);
        } else if search.told.is_none() {
            let Some(searcher) = &self.background.searcher else {
                return;
            };
            match searcher.told.recv_timeout(left) {
                Ok(told) => search.told = Some(told),
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => return self.searcher_died(),
            }
        }
        if let Some(mut told) = search.told.take() {
            if let Some((outcome, server, heard)) = told.served.take() {
                self.message_name = naming(&told.message, &server);
                self.count(&search, outcome, server, heard);
            }
            self.answered(told);
        } else {
            self.background.search = Some(search);
            self.message = self.searching_says();
            self.keys_action_of_key_in_hand = None;
        }
    }

    fn answered(&mut self, told: Told) {
        if let Some(caches) = told.caches {
            self.adopt(caches);
        }
        self.warming.extend(told.warming);
        for to in told.jumped {
            self.jump_to_item(&to);
            let refused = self.buf.path.as_deref() != Some(to.path.as_path());
            if refused {
                return;
            }
        }
        if let Some((kind, title, items)) = told.picked {
            self.show_picker(kind, items);
            if let Some(p) = &mut self.picker {
                p.title = title;
            }
        }
        (self.message, self.message_path) = (told.message, told.message_path);
    }

    pub(super) fn drop_search(&mut self) {
        let Some(search) = self.background.search.take() else {
            return;
        };
        if let Some(asking) = &search.server {
            self.count(
                &search,
                Outcome::Dropped,
                asking.name.clone(),
                Instant::now(),
            );
        }
        if search.told.is_none()
            && search.server.is_none()
            && let Some(searcher) = self.background.searcher.take()
        {
            searcher.dropped.store(true, Ordering::Relaxed);
            self.background.dropped.push(searcher.thread);
            self.warming.retain(|_, walk| walk.is_some());
        }
        if self.message.starts_with(SEARCHING) {
            self.message.clear();
        }
    }

    fn count(&mut self, search: &Search, outcome: Outcome, server: String, end: Instant) {
        let wait = end.saturating_duration_since(search.since);
        self.background.counted.push(Pressed {
            outcome,
            language: search.language.clone(),
            server,
            wait: search.server.is_some().then_some(wait),
        });
    }

    pub fn counted(&mut self) -> Vec<Pressed> {
        self.drop_search();
        std::mem::take(&mut self.background.counted)
    }

    fn searcher_died(&mut self) {
        self.background.search = None;
        if let Some(searcher) = self.background.searcher.take()
            && let Err(panic) = searcher.thread.join()
        {
            panic_again_unless_dropped(&*panic);
        }
    }

    fn reap_dropped(&mut self) {
        let (ended, running) = std::mem::take(&mut self.background.dropped)
            .into_iter()
            .partition(JoinHandle::is_finished);
        self.background.dropped = running;
        for thread in ended {
            if let Err(panic) = thread.join() {
                panic_again_unless_dropped(&*panic);
            }
        }
    }

    pub(super) fn definition_tick(&mut self) -> bool {
        self.reap_dropped();
        self.sync_shown();
        if self.background.search.is_none() {
            return false;
        }
        let place = self.place();
        let Some(mut search) = self.background.search.take() else {
            return false;
        };
        if !search.still_at(&place) {
            self.background.search = Some(search);
            self.drop_search();
            return true;
        }
        if search.told.is_none()
            && let Some(asking) = &mut search.server
        {
            search.told = self.hear(asking, Duration::ZERO);
        } else if search.told.is_none() {
            let got = (self.background.searcher.as_ref()).map(|s| s.told.try_recv());
            match got {
                Some(Ok(told)) => search.told = Some(told),
                Some(Err(TryRecvError::Empty)) => {}
                Some(Err(TryRecvError::Disconnected)) | None => {
                    self.searcher_died();
                    return true;
                }
            }
        }
        let told = search.told.is_some();
        self.background.search = Some(search);
        let card_takes_keys = self
            .tutor
            .as_ref()
            .is_some_and(crate::tutor::Tutor::card_up);
        if self.mode != Mode::Normal || self.picker.is_some() || card_takes_keys {
            return false;
        }
        if told {
            self.key(KeyEvent::new(KeyCode::Char('d'), KeyModifiers::NONE));
            self.drop_search();
            return true;
        }
        let says = self.searching_says();
        let ours = self.message.is_empty() || self.message.starts_with(SEARCHING);
        let changed = ours && self.message != says;
        if changed {
            self.message = says;
        }
        changed
    }
}

fn naming(message: &str, name: &str) -> Option<(String, std::ops::Range<usize>)> {
    let at = message.rfind(name).filter(|_| !name.is_empty())?;
    Some((message.to_owned(), at..at + name.len()))
}

fn panic_again_unless_dropped(panic: &(dyn std::any::Any + Send)) {
    if panic.is::<search::Dropped>() {
        return;
    }
    let why = (panic.downcast_ref::<&str>().copied())
        .or_else(|| panic.downcast_ref::<String>().map(String::as_str))
        .unwrap_or("no message");
    panic!("d's search panicked: {why}");
}
