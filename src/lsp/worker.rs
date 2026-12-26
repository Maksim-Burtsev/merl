use super::watched::Watched;
use super::wire::{self, Encoding};
use super::{Failed, Launch, Place, Ready, State};
use serde_json::{Value, json};
use std::borrow::Cow;
use std::collections::{HashMap, HashSet, VecDeque};
use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::fs::MetadataExt;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const OPEN_BUDGET: usize = 32 << 20;
const OPEN_AT_ONCE: usize = 3;
const STDERR_LINES: usize = 20;
const INITIALIZE: u64 = 0;
const SHUTDOWN: u64 = 1;
pub const FIRST_REQUEST: u64 = SHUTDOWN + 1;
const REAP_AFTER_DEATH: Duration = Duration::from_secs(2);
pub const REPORTS_WORK_WITHIN: Duration = Duration::from_secs(2);
const CONTENT_MODIFIED: i64 = -32801;
const CANCELLED: i64 = -32800;
const SERVER_CANCELLED: i64 = -32802;

pub enum Event {
    Message(Value),
    Closed,
    Open(PathBuf, String),
    Leave(PathBuf),
    Close(PathBuf),
    OnDisk(Vec<PathBuf>, bool),
    Ask(Ask),
    Cancel(u64),
    Stop(Instant),
}

pub struct Ask {
    pub id: u64,
    pub method: &'static str,
    pub provider: &'static str,
    pub path: PathBuf,
    pub text: String,
    pub line: usize,
    pub col: usize,
    pub reply: Sender<Result<Vec<Place>, Failed>>,
}

pub struct Ended {
    pub docs: Docs,
    pub refused: Option<String>,
    pub at: Instant,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Doc {
    pub path: PathBuf,
    pub uri: String,
    pub text: String,
    pub version: i64,
    pub opened: SystemTime,
    pub left: bool,
    pub returned: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Shown {
    New,
    Changed,
    Same,
}

pub struct Docs {
    open: Vec<Doc>,
    budget: usize,
}

impl Default for Docs {
    fn default() -> Self {
        Self::under(OPEN_BUDGET)
    }
}

impl Docs {
    pub fn under(budget: usize) -> Self {
        Self {
            open: Vec::new(),
            budget,
        }
    }

    pub fn show(&mut self, doc: Doc) -> (Shown, Vec<Doc>) {
        let shown = if let Some(at) = self.open.iter().position(|d| d.uri == doc.uri) {
            let shown = if self.open[at].text == doc.text {
                Shown::Same
            } else {
                self.rewrite(at, doc.text);
                Shown::Changed
            };
            let mut back = self.open.remove(at);
            back.path = doc.path;
            back.returned |= std::mem::take(&mut back.left);
            self.open.push(back);
            shown
        } else {
            self.open.push(doc);
            Shown::New
        };
        let mut closed = Vec::new();
        while self.open.len() > OPEN_AT_ONCE
            || self.open.len() > 1
                && self.open.iter().map(|d| d.text.len()).sum::<usize>() > self.budget
        {
            closed.push(self.open.remove(0));
        }
        (shown, closed)
    }

    fn rewrite(&mut self, at: usize, text: String) {
        let doc = &mut self.open[at];
        doc.text = text;
        doc.version += 1;
    }

    pub fn leave(&mut self, path: &Path) {
        if let Some(doc) = self.open.iter_mut().find(|d| d.path == path) {
            doc.left = true;
        }
    }

    pub fn close(&mut self, path: &Path) -> Option<Doc> {
        let at = self.open.iter().position(|d| d.path == path)?;
        Some(self.open.remove(at))
    }

    fn get(&self, path: &Path) -> Option<&Doc> {
        self.open.iter().find(|d| d.path == path)
    }

    fn last(&self) -> Option<&Doc> {
        self.open.last()
    }
}

pub struct Paths {
    pub root: PathBuf,
    pub real_root: PathBuf,
    pub outside: Mutex<HashMap<PathBuf, PathBuf>>,
}

impl Paths {
    pub fn doc(&self, path: PathBuf, text: String) -> Doc {
        let real = if let Ok(rest) = path.strip_prefix(&self.root) {
            self.real_root.join(rest)
        } else {
            let real = std::fs::canonicalize(&path).unwrap_or_else(|_| path.clone());
            let mut outside = self.outside.lock().unwrap_or_else(PoisonError::into_inner);
            outside.insert(real.clone(), path.clone());
            real
        };
        Doc {
            uri: wire::uri(&real),
            path,
            text,
            version: 1,
            opened: SystemTime::now(),
            left: false,
            returned: false,
        }
    }

    fn caller_path(&self, real: PathBuf) -> PathBuf {
        if let Ok(rest) = real.strip_prefix(&self.real_root) {
            return self.root.join(rest);
        }
        let outside = self.outside.lock().unwrap_or_else(PoisonError::into_inner);
        outside.get(&real).cloned().unwrap_or(real)
    }
}

struct Request {
    id: u64,
    method: &'static str,
    provider: &'static str,
    uri: String,
    version: i64,
    line: usize,
    before: String,
    reply: Sender<Result<Vec<Place>, Failed>>,
    asked_again: bool,
    before_configuration: bool,
}

pub struct Worker {
    paths: Arc<Paths>,
    ready_when: Ready,
    settings: Value,
    child: Child,
    writer: Sender<Vec<u8>>,
    stderr: Arc<Mutex<VecDeque<String>>>,
    stderr_done: Receiver<()>,
    state: Arc<Mutex<State>>,
    docs: Docs,
    watched: Watched,
    encoding: Encoding,
    capabilities: Value,
    initialized: Option<Instant>,
    refused: Option<String>,
    quiescent: bool,
    progress: HashSet<String>,
    progress_seen: bool,
    held: Vec<Request>,
    waiting: Vec<Request>,
    pending: HashMap<u64, Request>,
    stopping: Option<Instant>,
    log: PathBuf,
    command: PathBuf,
}

pub fn set(state: &Mutex<State>, to: State) {
    *state.lock().unwrap_or_else(PoisonError::into_inner) = to;
}

pub fn get(state: &Mutex<State>) -> State {
    *state.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn spawn(
    launch: &Launch,
    paths: &Arc<Paths>,
    docs: Docs,
    state: &Arc<Mutex<State>>,
    log: &Path,
) -> Result<(Sender<Event>, JoinHandle<Ended>), (Docs, std::io::Error)> {
    let spawned = Command::new(&launch.command)
        .args(&launch.args)
        .env_clear()
        .envs(launch.env.iter().map(|(k, v)| (k, v)))
        .current_dir(&paths.real_root)
        .process_group(0)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn();
    let mut child = match spawned {
        Ok(child) => child,
        Err(e) => return Err((docs, e)),
    };
    let (Some(stdin), Some(stdout), Some(stderr)) =
        (child.stdin.take(), child.stdout.take(), child.stderr.take())
    else {
        kill(&mut child);
        drop(child.wait());
        return Err((docs, std::io::Error::other("no pipes to the server")));
    };
    let (events, inbox) = channel();
    let from_server = events.clone();
    std::thread::spawn(move || read_messages(stdout, &from_server));
    let (writer, outgoing) = channel::<Vec<u8>>();
    std::thread::spawn(move || write_messages(stdin, &outgoing));
    let tail = Arc::new(Mutex::new(VecDeque::new()));
    let (stderr_finished, stderr_done) = channel();
    let kept = Arc::clone(&tail);
    std::thread::spawn(move || {
        keep_tail(stderr, &kept);
        drop(stderr_finished);
    });
    set(state, State::Loading);
    let worker = Worker {
        paths: Arc::clone(paths),
        ready_when: launch.ready,
        settings: launch.settings.clone(),
        child,
        writer,
        stderr: tail,
        stderr_done,
        state: Arc::clone(state),
        docs,
        watched: Watched::new(&paths.real_root),
        encoding: Encoding::Utf16,
        capabilities: Value::Null,
        initialized: None,
        refused: None,
        quiescent: false,
        progress: HashSet::new(),
        progress_seen: false,
        held: Vec::new(),
        waiting: Vec::new(),
        pending: HashMap::new(),
        stopping: None,
        log: log.to_path_buf(),
        command: launch.command.clone(),
    };
    worker.initialize(&launch.options);
    let handle = std::thread::spawn(move || worker.run(&inbox));
    Ok((events, handle))
}

fn read_messages(stdout: impl Read, events: &Sender<Event>) {
    let mut reader = BufReader::new(stdout);
    while let Some(message) = wire::read(&mut reader) {
        if events.send(Event::Message(message)).is_err() {
            return;
        }
    }
    drop(events.send(Event::Closed));
}

fn write_messages(mut stdin: impl Write, outgoing: &Receiver<Vec<u8>>) {
    for bytes in outgoing {
        if stdin
            .write_all(&bytes)
            .and_then(|()| stdin.flush())
            .is_err()
        {
            return;
        }
    }
}

fn keep_tail(stderr: impl Read, tail: &Mutex<VecDeque<String>>) {
    for line in BufReader::new(stderr).lines() {
        let Ok(line) = line else { return };
        let mut tail = tail.lock().unwrap_or_else(PoisonError::into_inner);
        if tail.len() == STDERR_LINES {
            tail.pop_front();
        }
        tail.push_back(line);
    }
}

pub fn note(log: &Path, what: &str) {
    if let Some(dir) = log.parent() {
        drop(std::fs::create_dir_all(dir));
    }
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(log)
    {
        drop(writeln!(file, "{} {what}", jiff::Timestamp::now()));
    }
}

impl Worker {
    fn write(&self, message: &Value) {
        drop(self.writer.send(wire::frame(message)));
    }

    fn notify(&self, method: &str, params: &Value) {
        self.write(&json!({ "jsonrpc": "2.0", "method": method, "params": params }));
    }

    fn initialize(&self, options: &Value) {
        let root = &self.paths.real_root;
        let uri = wire::uri(root);
        let name = root.file_name().unwrap_or_default().to_string_lossy();
        self.write(&json!({
            "jsonrpc": "2.0",
            "id": INITIALIZE,
            "method": "initialize",
            "params": {
                "processId": std::process::id(),
                "clientInfo": { "name": "merl", "version": env!("CARGO_PKG_VERSION") },
                "rootUri": uri,
                "rootPath": root.to_string_lossy(),
                "workspaceFolders": [{ "uri": uri, "name": name }],
                "initializationOptions": options,
                "capabilities": {
                    "general": { "positionEncodings": ["utf-8", "utf-16"] },
                    "textDocument": {
                        "synchronization": { "dynamicRegistration": false },
                        "definition": { "linkSupport": true },
                        "declaration": { "linkSupport": true },
                        "implementation": { "linkSupport": true },
                    },
                    "window": { "workDoneProgress": true },
                    "workspace": {
                        "configuration": true,
                        "workspaceFolders": true,
                        "didChangeWatchedFiles": {
                            "dynamicRegistration": true,
                            "relativePatternSupport": true,
                        },
                    },
                    "experimental": { "serverStatusNotification": self.ready_when == Ready::Quiescent },
                },
            },
        }));
    }

    fn run(mut self, inbox: &Receiver<Event>) -> Ended {
        loop {
            let event = match self.due() {
                Some(by) => inbox.recv_timeout(by.saturating_duration_since(Instant::now())),
                None => inbox.recv().map_err(|_| RecvTimeoutError::Disconnected),
            };
            match event {
                Err(RecvTimeoutError::Timeout) if self.stopping.is_none() => self.on_due(),
                Err(_) | Ok(Event::Closed) => break,
                Ok(Event::Stop(by)) => {
                    if self.stopping.is_none() {
                        self.stopping = Some(by);
                        self.write(
                            &json!({ "jsonrpc": "2.0", "id": SHUTDOWN, "method": "shutdown" }),
                        );
                    }
                }
                Ok(Event::Message(m)) => self.message(&m),
                Ok(Event::Open(path, text)) => self.open(path, text),
                Ok(Event::Leave(path)) => self.docs.leave(&path),
                Ok(Event::Close(path)) => self.close(&path),
                Ok(Event::OnDisk(paths, appeared)) => {
                    self.changed_on_disk(&paths);
                    self.watched.heard(paths, appeared, Instant::now());
                }
                Ok(Event::Ask(ask)) => self.ask(ask),
                Ok(Event::Cancel(id)) => self.cancel(id),
            }
            self.release();
            set(&self.state, self.showing());
        }
        self.end(inbox)
    }

    fn due(&self) -> Option<Instant> {
        let waits_for_word = self.silent_until().filter(|_| !self.waiting.is_empty());
        let timers = [waits_for_word, self.watched.due_at()];
        self.stopping.or_else(|| timers.into_iter().flatten().min())
    }

    fn on_due(&mut self) {
        if let Some(changes) = self.watched.due(Instant::now()) {
            self.notify("workspace/didChangeWatchedFiles", &changes);
        }
    }

    fn end(mut self, inbox: &Receiver<Event>) -> Ended {
        let by = self
            .stopping
            .unwrap_or_else(|| Instant::now() + REAP_AFTER_DEATH);
        let status = reap(&mut self.child, by);
        if self.stopping.is_none() {
            let _ = self.stderr_done.recv_timeout(REAP_AFTER_DEATH);
            let tail = self.stderr.lock().unwrap_or_else(PoisonError::into_inner);
            let mut what = format!(
                "{} in {} exited: {status}",
                self.command.display(),
                self.paths.root.display()
            );
            for line in tail.iter() {
                what.push_str("\n    ");
                what.push_str(line);
            }
            drop(tail);
            note(&self.log, &what);
            let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            *state = State::Exited;
            let unread: Vec<Event> = inbox.try_iter().collect();
            drop(state);
            for event in unread {
                match event {
                    Event::Open(path, text) => drop(self.docs.show(self.paths.doc(path, text))),
                    Event::Leave(path) => self.docs.leave(&path),
                    Event::Close(path) => drop(self.docs.close(&path)),
                    _ => {}
                }
            }
        } else {
            set(&self.state, State::Down);
        }
        Ended {
            docs: std::mem::take(&mut self.docs),
            refused: self.refused.take(),
            at: Instant::now(),
        }
    }

    fn showing(&self) -> State {
        if self.ready() && self.progress.is_empty() && self.waiting.is_empty() {
            State::Ready
        } else {
            State::Loading
        }
    }

    fn ready(&self) -> bool {
        self.initialized.is_some() && (self.ready_when == Ready::Initialized || self.quiescent)
    }

    fn silent_until(&self) -> Option<Instant> {
        let until = self.initialized? + REPORTS_WORK_WITHIN;
        (!self.progress_seen && Instant::now() < until).then_some(until)
    }

    fn reading(&self) -> bool {
        !self.progress.is_empty() || self.silent_until().is_some()
    }

    fn same_text(&self, request: &Request) -> bool {
        (self.docs.open.iter()).any(|d| d.uri == request.uri && d.version == request.version)
    }

    fn ask_again(&mut self) {
        for request in std::mem::take(&mut self.waiting) {
            if self.same_text(&request) {
                self.held.push(request);
            } else {
                drop(request.reply.send(Ok(Vec::new())));
            }
        }
    }

    fn release(&mut self) {
        if !self.reading() {
            self.ask_again();
        }
        if !self.ready() || self.stopping.is_some() {
            return;
        }
        for request in std::mem::take(&mut self.held) {
            if !self.serves(request.provider) {
                drop(request.reply.send(Ok(Vec::new())));
                continue;
            }
            let character = self.encoding.units(&request.before);
            self.write(&json!({
                "jsonrpc": "2.0",
                "id": request.id,
                "method": request.method,
                "params": {
                    "textDocument": { "uri": request.uri },
                    "position": { "line": request.line, "character": character },
                },
            }));
            self.pending.insert(request.id, request);
        }
    }

    fn serves(&self, provider: &str) -> bool {
        !matches!(
            self.capabilities.get(provider),
            None | Some(Value::Null | Value::Bool(false))
        )
    }

    fn changed_on_disk(&mut self, paths: &[PathBuf]) {
        let named = |d: &Doc| (paths.iter()).any(|p| *p == d.path || wire::uri(p) == d.uri);
        if self.docs.open.iter().any(|d| d.left && named(d)) {
            self.send_left_as_on_disk();
        }
    }

    fn send_left_as_on_disk(&mut self) {
        for at in (0..self.docs.open.len()).rev() {
            let doc = &self.docs.open[at];
            if !doc.left {
                continue;
            }
            match text_on_disk(&doc.path) {
                None => {
                    let gone = self.docs.open.remove(at);
                    self.sync_close(&gone);
                }
                Some(text) if !doc.text.lines().eq(text.lines()) => {
                    self.docs.rewrite(at, text);
                    self.sync_change(&self.docs.open[at]);
                }
                Some(_) => {}
            }
        }
    }

    fn open(&mut self, path: PathBuf, text: String) {
        self.send_left_as_on_disk();
        let doc = self.paths.doc(path, text);
        if (self.docs.get(&doc.path)).is_some_and(|d| d.uri != doc.uri) {
            self.close(&doc.path);
        }
        let (shown, closed) = self.docs.show(doc);
        for doc in closed {
            self.sync_close(&doc);
        }
        let Some(doc) = self.docs.last() else {
            return;
        };
        match shown {
            Shown::New if self.initialized.is_some() => self.sync_open(doc),
            Shown::Changed => self.sync_change(doc),
            Shown::New | Shown::Same => {}
        }
    }

    fn sync_change(&self, doc: &Doc) {
        if self.initialized.is_some() {
            self.notify(
                "textDocument/didChange",
                &json!({
                    "textDocument": { "uri": doc.uri, "version": doc.version },
                    "contentChanges": [{ "text": doc.text }],
                }),
            );
        }
    }

    fn sync_open(&self, doc: &Doc) {
        self.notify(
            "textDocument/didOpen",
            &json!({ "textDocument": {
                "uri": doc.uri,
                "languageId": super::language_id(&doc.path, &doc.text),
                "version": doc.version,
                "text": doc.text,
            } }),
        );
    }

    fn sync_close(&self, doc: &Doc) {
        if self.initialized.is_some() {
            self.notify(
                "textDocument/didClose",
                &json!({ "textDocument": { "uri": doc.uri } }),
            );
        }
    }

    fn close(&mut self, path: &Path) {
        if let Some(doc) = self.docs.close(path) {
            self.sync_close(&doc);
        }
    }

    fn ask(&mut self, ask: Ask) {
        self.open(ask.path.clone(), ask.text);
        let Some(doc) = self.docs.get(&ask.path) else {
            return;
        };
        self.held.push(Request {
            id: ask.id,
            method: ask.method,
            provider: ask.provider,
            uri: doc.uri.clone(),
            version: doc.version,
            line: ask.line,
            before: wire::before(wire::nth_line(&doc.text, ask.line), ask.col).to_owned(),
            reply: ask.reply,
            asked_again: false,
            before_configuration: false,
        });
    }

    fn cancel(&mut self, id: u64) {
        self.held.retain(|r| r.id != id);
        self.waiting.retain(|r| r.id != id);
        if self.pending.remove(&id).is_some() {
            self.notify("$/cancelRequest", &json!({ "id": id }));
        }
    }

    fn message(&mut self, m: &Value) {
        let method = m["method"].as_str();
        match (method, m.get("id")) {
            (Some(method), Some(id)) => self.answer_server(method, id, &m["params"]),
            (Some(method), None) => self.notified(method, &m["params"]),
            (None, Some(id)) => match id.as_u64() {
                Some(INITIALIZE) if m.get("error").is_some() => self.refused(&m["error"]),
                Some(INITIALIZE) => self.on_initialize(&m["result"]["capabilities"]),
                Some(SHUTDOWN) => self.notify("exit", &Value::Null),
                Some(id) => self.answered(id, m),
                None => {}
            },
            (None, None) => {}
        }
    }

    fn answer_server(&mut self, method: &str, id: &Value, params: &Value) {
        let result = match method {
            "workspace/configuration" => {
                for request in self.pending.values_mut() {
                    request.before_configuration = true;
                }
                (params["items"].as_array().into_iter().flatten())
                    .map(|item| match item["section"].as_str() {
                        Some("") => self.settings.clone(),
                        Some(section) => (section.split('.'))
                            .fold(&self.settings, |v, k| &v[k])
                            .clone(),
                        None => Value::Null,
                    })
                    .collect()
            }
            "workspace/workspaceFolders" => {
                let uri = wire::uri(&self.paths.real_root);
                json!([{ "uri": uri, "name": "" }])
            }
            "client/registerCapability" => {
                self.watched.register(params);
                Value::Null
            }
            "client/unregisterCapability" => {
                self.watched.unregister(params);
                Value::Null
            }
            "window/workDoneProgress/create" | "window/showMessageRequest" => Value::Null,
            _ => {
                self.write(&json!({
                    "jsonrpc": "2.0",
                    "id": id,
                    "error": { "code": -32601, "message": format!("merl does not handle {method}") },
                }));
                return;
            }
        };
        self.write(&json!({ "jsonrpc": "2.0", "id": id, "result": result }));
    }

    fn notified(&mut self, method: &str, params: &Value) {
        match method {
            "$/progress" => {
                self.ask_again();
                let token = params["token"].to_string();
                match params["value"]["kind"].as_str() {
                    Some("begin") => {
                        self.progress_seen = true;
                        self.progress.insert(token);
                    }
                    Some("end") => {
                        self.progress.remove(&token);
                    }
                    _ => {}
                }
            }
            "experimental/serverStatus" => {
                self.quiescent = params["quiescent"].as_bool().unwrap_or(false);
            }
            _ => {}
        }
    }

    fn refused(&mut self, error: &Value) {
        let what = format!("{} refused initialize: {error}", self.command.display());
        note(&self.log, &what);
        self.refused = Some(error.to_string());
        kill(&mut self.child);
    }

    fn on_initialize(&mut self, capabilities: &Value) {
        self.encoding = Encoding::of(capabilities);
        self.capabilities = capabilities.clone();
        self.notify("initialized", &json!({}));
        self.initialized = Some(Instant::now());
        for doc in &mut self.docs.open {
            (doc.opened, doc.returned) = (SystemTime::now(), false);
        }
        for doc in &self.docs.open {
            self.sync_open(doc);
        }
    }

    fn answered(&mut self, id: u64, m: &Value) {
        let Some(mut request) = self.pending.remove(&id) else {
            return;
        };
        let outdated = m.get("error").is_some_and(|error| {
            matches!(
                error["code"].as_i64(),
                Some(CONTENT_MODIFIED | CANCELLED | SERVER_CANCELLED)
            )
        });
        let empty = m.get("error").is_none() && locations(&m["result"]).next().is_none();
        let unconfigured = request.before_configuration && empty;
        let same_text = self.same_text(&request);
        if (outdated || unconfigured) && same_text && !request.asked_again {
            request.asked_again = true;
            self.held.push(request);
            return;
        }
        if empty && same_text && self.reading() {
            self.waiting.push(request);
            return;
        }
        if let Some(error) = m.get("error") {
            if outdated {
                drop(request.reply.send(Ok(Vec::new())));
            } else {
                let what = format!(
                    "{} answered {} with {error}",
                    self.command.display(),
                    request.method
                );
                note(&self.log, &what);
                let why = error["message"].as_str().unwrap_or_default();
                drop(request.reply.send(Err(Failed(why.to_owned()))));
            }
            return;
        }
        let places: Vec<Place> = locations(&m["result"])
            .filter_map(|(uri, (line, character), end)| {
                let real = wire::path(uri)?;
                let open =
                    (self.docs.open.iter()).find(|d| wire::path(&d.uri).as_ref() == Some(&real));
                let path =
                    open.map_or_else(|| self.paths.caller_path(real.clone()), |d| d.path.clone());
                let text: Cow<str> = match open {
                    Some(doc) => Cow::Borrowed(&doc.text),
                    None => Cow::Owned(
                        String::from_utf8_lossy(&std::fs::read(&real).unwrap_or_default())
                            .into_owned(),
                    ),
                };
                let byte_col =
                    |(line, units)| self.encoding.byte_col(wire::nth_line(&text, line), units);
                let col = byte_col((line, character));
                let end = (end.0, byte_col(end)).max((line, col));
                Some(Place {
                    path,
                    line,
                    col,
                    end,
                })
            })
            .collect();
        if self.reopened_after_a_kept_answer(&request, &places) {
            self.held.push(request);
            return;
        }
        drop(request.reply.send(Ok(places)));
    }

    fn reopened_after_a_kept_answer(&mut self, request: &Request, places: &[Place]) -> bool {
        let asked = self.docs.open.iter().position(|d| d.uri == request.uri);
        let Some(at) = asked.filter(|&at| self.docs.open[at].returned) else {
            return false;
        };
        let doc = &self.docs.open[at];
        let rewritten_since = |p: &Place| p.path != doc.path && changed_after(&p.path, doc.opened);
        if doc.version != request.version
            || !places.is_empty() && !places.iter().any(rewritten_since)
        {
            return false;
        }
        self.sync_close(doc);
        let doc = &mut self.docs.open[at];
        (doc.opened, doc.returned) = (SystemTime::now(), false);
        self.sync_open(&self.docs.open[at]);
        true
    }
}

fn changed_after(path: &Path, opened: SystemTime) -> bool {
    let changed = |m: &std::fs::Metadata| {
        let nanos = Duration::from_nanos(m.ctime_nsec().try_into().unwrap_or(0));
        UNIX_EPOCH + Duration::from_secs(m.ctime().try_into().unwrap_or(0)) + nanos
    };
    let renamed = |dir: &Path| {
        std::fs::metadata(dir).is_ok_and(|m| {
            let gained_or_lost_an_entry = m.modified().is_ok_and(|at| at >= changed(&m));
            changed(&m) > opened && !gained_or_lost_an_entry
        })
    };
    std::fs::metadata(path).map_or(true, |m| changed(&m) > opened)
        || path.ancestors().skip(1).any(renamed)
}

fn text_on_disk(path: &Path) -> Option<String> {
    let budget = u64::try_from(OPEN_BUDGET).ok()?;
    std::fs::metadata(path)
        .ok()
        .filter(|m| m.is_file() && m.len() <= budget)?;
    let bytes = std::fs::read(path).ok()?;
    crate::buffer::text_of(&bytes).map(Cow::into_owned)
}

type Position = (usize, usize);

fn locations(result: &Value) -> impl Iterator<Item = (&str, Position, Position)> {
    let list = match result {
        Value::Array(list) => list.as_slice(),
        Value::Null => &[],
        one => std::slice::from_ref(one),
    };
    list.iter().filter_map(|l| {
        let uri = l.get("targetUri").or_else(|| l.get("uri"))?.as_str()?;
        let range = l.get("targetSelectionRange").or_else(|| l.get("range"))?;
        let n = |v: &Value| v.as_u64().and_then(|n| usize::try_from(n).ok());
        let position = |p: &Value| Some((n(&p["line"])?, n(&p["character"])?));
        let start = position(&range["start"])?;
        Some((uri, start, position(&range["end"]).unwrap_or(start)))
    })
}

fn reap(child: &mut Child, by: Instant) -> String {
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return status.to_string(),
            Ok(None) if Instant::now() < by => std::thread::sleep(Duration::from_millis(10)),
            _ => break,
        }
    }
    kill(child);
    child
        .wait()
        .map_or_else(|e| e.to_string(), |s| format!("{s}, killed by merl"))
}

fn kill(child: &mut Child) {
    let group = format!("-{}", child.id());
    drop(
        Command::new("kill")
            .args(["-KILL", "--", &group])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status(),
    );
    drop(child.kill());
}
