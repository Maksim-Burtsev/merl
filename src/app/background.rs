use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender, TryRecvError};
use std::thread::JoinHandle;

use super::recorded::{Answer, answer_of, item_at};
use super::served::{Asking, Refused, Servers};
use super::{
    App, Arc, Buffer, CMode, Duration, HashMap, Instant, KeyCode, KeyEvent, KeyModifiers, Kind,
    Mode, PathBuf, Paths, PickItem, PickerKind, TextLine, Tree, Walked, buffer, git, search,
    whole_at,
};
use crate::d_count::{Outcome, Pressed};
use crate::lsp::Failed;

pub const SEARCHING_AFTER: Duration = Duration::from_millis(250);
pub(super) const SEARCHING: &str = "searching…";
const GOPLS_HAS_NO_PACKAGE: &str = "no package metadata for file ";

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
    rooting: bool,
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
        let unsaved_text_was_sent = self.server.is_some() || self.rooting;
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
        (self.background.search.as_ref()).is_some_and(|s| s.server.is_none() && !s.rooting)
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
                    let mut search = Search {
                        place,
                        since: Instant::now(),
                        told: None,
                        server: None,
                        language,
                        rooting: true,
                    };
                    self.root_again(&mut search);
                    search
                } else {
                    self.ask(self.place())
                }
            }
        };
        self.wait_for(search, wait);
    }

    fn ask_server(&mut self) -> Result<Option<Asking>, Box<Told>> {
        if let Some(said) = self.said_on_a_deleted_line() {
            return Err(Box::new(Told::served(Outcome::Deleted, "", said)));
        }
        let language = self.served_language().unwrap_or("this file").to_owned();
        let no_server = || {
            let message = format!("no language server for {language}");
            Box::new(Told::served(Outcome::NoServer, "", message))
        };
        let Some((range, word)) = self.word_here(self.kind()) else {
            return Err(Box::new(Told::said("no word".into())));
        };
        let word = word.to_owned();
        let Some(path) = self.buf.path.clone() else {
            return Err(no_server());
        };
        let text = self.served_text();
        let right_after_the_word = self.col == range.end;
        let at = (self.line, self.col - usize::from(right_after_the_word));
        let servers = (self.background.servers.as_mut())
            .ok_or_else(|| Box::new(Told::said(String::new())))?;
        match servers.ask(&path, text, at, word, false) {
            Ok(asking) => Ok(Some(asking)),
            Err(Refused::Rooting) => Ok(None),
            Err(Refused::NoServer) => Err(no_server()),
            Err(Refused::Exited { name, said }) => {
                Err(Box::new(Told::served(Outcome::Died, &name, said)))
            }
        }
    }

    fn hear(&mut self, asking: &mut Asking, wait: Duration) -> Option<Told> {
        let by = Instant::now() + wait;
        loop {
            let left = by.saturating_duration_since(Instant::now());
            let places = match asking.asked.answer.recv_timeout(left) {
                Ok(Ok(places)) => places,
                Ok(Err(Failed(_))) if asking.implementations => Vec::new(),
                Ok(Err(Failed(why))) => {
                    let said = match self.build_line_that_leaves_it_out(&why) {
                        Some(line) => format!("{}: not in the build ({line})", asking.word),
                        None => format!("{}: {} failed", asking.word, asking.name),
                    };
                    return Some(Told::served(Outcome::Failed, &asking.name, said));
                }
                Err(RecvTimeoutError::Timeout) => return None,
                Err(RecvTimeoutError::Disconnected) => {
                    let said = self.background.servers.as_mut()?.exited(asking);
                    return Some(Told::served(Outcome::Died, &asking.name, said));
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
                Err(Refused::NoServer | Refused::Rooting) => {
                    let message = "no definition".into();
                    return Some(Told::served(Outcome::NoAnswer, &asking.name, message));
                }
                Err(Refused::Exited { name, said }) => {
                    return Some(Told::served(Outcome::Died, &name, said));
                }
            }
        }
    }

    fn build_line_that_leaves_it_out(&self, why: &str) -> Option<&str> {
        if !why.starts_with(GOPLS_HAS_NO_PACKAGE) {
            return None;
        }
        let line = (self.buf.lines.iter())
            .take_while(|l| !l.starts_with("package "))
            .find(|l| l.starts_with("//go:build "))?
            .trim_end();
        let any_file = std::path::Path::new("");
        let holds = search::go_built(any_file, line, &self.go_build) == search::GoBuilt::Compiled;
        let names_a_go_version = line.contains("go1.");
        (!holds || names_a_go_version).then_some(line)
    }

    fn told_of(&self, asking: &Asking, places: Vec<crate::lsp::Place>) -> Option<Told> {
        let mut found: Vec<crate::lsp::Place> = Vec::new();
        let mut on_itself = false;
        for mut p in places {
            p.path = asking.in_worktree(p.path);
            if asking.answered_with_whole_functions() {
                self.narrow_to_the_name(&asking.word, &mut p);
            }
            if p.path == asking.path && p.covers(asking.at) {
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
        let name = &asking.name;
        let items = found.iter().map(|p| self.served_item(p)).collect();
        let (status, answer) = answer_of(&asking.word, name, asking.implementations, items);
        let said = match asking.lacking {
            Some(lacking) => format!("{status}, {lacking}"),
            None => status.clone(),
        };
        Some(match answer {
            Answer::Nowhere => Told::served(Outcome::NoAnswer, name, said),
            Answer::Jump(item) => Told {
                jumped: vec![PickItem {
                    path: self.root.join(&item.path),
                    ..item
                }],
                ..Told::served(Outcome::Jump, name, said)
            },
            Answer::List(items) => Told {
                picked: Some((PickerKind::Definitions, status, items)),
                ..Told::served(Outcome::List, name, said)
            },
        })
    }

    fn narrow_to_the_name(&self, word: &str, p: &mut crate::lsp::Place) {
        let shown = p.path.strip_prefix(&self.root).unwrap_or(&p.path);
        let line = self.file_line(shown, p.line).unwrap_or_default();
        let end = if p.end.0 == p.line {
            p.end.1
        } else {
            line.len()
        };
        let answer = line.get(p.col..end).unwrap_or_default();
        let name = search::shell_function_name(answer)
            .filter(|name| whole_at(name, word, "").is_some())
            .and_then(|name| Some((whole_at(answer, name, ".:-")?, name.len())));
        if let Some((at, len)) = name {
            (p.col, p.end) = (p.col + at, (p.line, p.col + at + len));
        }
    }

    fn served_item(&self, p: &crate::lsp::Place) -> PickItem {
        let shown = p.path.strip_prefix(&self.root).unwrap_or(&p.path);
        let text = self.file_line(shown, p.line).unwrap_or_default();
        item_at(shown, p.line + 1, p.col, &text)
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
            servers.leave(&left);
        }
        let Some(at) = at else {
            return;
        };
        let text = self.served_text();
        if let Some(servers) = &mut self.background.servers
            && servers.show(&at.0, text, now)
        {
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
            rooting: false,
        }
    }

    fn root_again(&mut self, search: &mut Search) {
        if !search.rooting {
            return;
        }
        match self.ask_server() {
            Ok(Some(asking)) => (search.server, search.rooting) = (Some(asking), false),
            Ok(None) => {}
            Err(told) => (search.told, search.rooting) = (Some(*told), false),
        }
    }

    fn wait_for(&mut self, mut search: Search, wait: Duration) {
        let left = wait.saturating_sub(search.since.elapsed());
        if search.told.is_none()
            && let Some(asking) = &mut search.server
        {
            search.told = self.hear(asking, left);
        } else if search.told.is_none() && !search.rooting {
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
            if let Some(asking) = &search.server {
                let listed = told.picked.as_ref().map(|(_, _, items)| items);
                self.record(asking, listed.unwrap_or(&told.jumped));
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
                let server = (self.message_name.as_ref())
                    .filter(|(message, _)| *message == told.message)
                    .and_then(|(message, at)| message.get(at.clone()));
                p.server_at = (server.and_then(|name| naming(&title, name))).map(|(_, at)| at);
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
        } else if search.rooting {
            self.count(&search, Outcome::Dropped, String::new(), Instant::now());
        }
        if search.told.is_none()
            && search.server.is_none()
            && !search.rooting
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
        self.root_again(&mut search);
        if search.told.is_none()
            && let Some(asking) = &mut search.server
        {
            search.told = self.hear(asking, Duration::ZERO);
        } else if search.told.is_none() && !search.rooting {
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
    let at = message.rfind(name)?;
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
