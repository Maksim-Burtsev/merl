#[cfg(test)]
pub mod tests;
mod watched;
mod wire;
mod worker;

use serde_json::Value;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};
use worker::{Ask, Docs, Ended, Event, FIRST_REQUEST, Paths};

const RESTART_WINDOW: Duration = Duration::from_secs(30);
const QUIT_GRACE: Duration = Duration::from_millis(500);

pub struct Launch {
    pub command: PathBuf,
    pub args: Vec<OsString>,
    pub env: Vec<(OsString, OsString)>,
    pub options: Value,
    pub settings: Value,
    pub ready: Ready,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ready {
    Initialized,
    Quiescent,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Loading,
    Ready,
    Exited,
    Down,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Place {
    pub path: PathBuf,
    pub line: usize,
    pub col: usize,
    pub end: (usize, usize),
}

impl Place {
    pub fn covers(&self, at: (usize, usize)) -> bool {
        self.line == at.0 && self.col <= at.1 && at <= self.end
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Failed(pub String);

pub struct Asked {
    pub answer: Receiver<Result<Vec<Place>, Failed>>,
    id: u64,
    events: Sender<Event>,
}

impl Drop for Asked {
    fn drop(&mut self) {
        drop(self.events.send(Event::Cancel(self.id)));
    }
}

pub struct Server {
    launch: Launch,
    paths: Arc<Paths>,
    log: PathBuf,
    state: Arc<Mutex<State>>,
    running: Option<(Sender<Event>, JoinHandle<Ended>)>,
    parked: Docs,
    refused: Option<String>,
    died: Option<Instant>,
    next_id: u64,
}

impl Server {
    pub fn start(launch: Launch, root: &Path, log: PathBuf) -> Self {
        Self::holding(Docs::default(), launch, root, log)
    }

    fn holding(docs: Docs, launch: Launch, root: &Path, log: PathBuf) -> Self {
        let paths = Paths {
            root: root.to_path_buf(),
            real_root: std::fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf()),
            outside: Mutex::default(),
        };
        let mut server = Self {
            launch,
            paths: Arc::new(paths),
            log,
            state: Arc::new(Mutex::new(State::Loading)),
            running: None,
            parked: docs,
            refused: None,
            died: None,
            next_id: FIRST_REQUEST,
        };
        server.run();
        server
    }

    pub fn state(&mut self) -> State {
        self.reap();
        worker::get(&self.state)
    }

    pub fn refused(&mut self) -> Option<&str> {
        self.reap();
        self.refused.as_deref()
    }

    pub fn open(&mut self, path: &Path, text: String) {
        if let Err(Event::Open(path, text)) = self.tell(Event::Open(path.to_path_buf(), text))
            && worker::get(&self.state) != State::Down
        {
            drop(self.parked.show(self.paths.doc(path, text)));
        }
    }

    pub fn leave(&mut self, path: &Path) {
        if self.tell(Event::Leave(path.to_path_buf())).is_err() {
            self.parked.leave(path);
        }
    }

    pub fn close(&mut self, path: &Path) {
        if self.tell(Event::Close(path.to_path_buf())).is_err() {
            drop(self.parked.close(path));
        }
    }

    pub fn on_disk(&mut self, paths: &[PathBuf], appeared: bool) {
        drop(self.tell(Event::OnDisk(paths.to_vec(), appeared)));
    }

    fn tell(&mut self, event: Event) -> Result<(), Event> {
        let state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some((events, _)) = &self.running
            && *state != State::Exited
        {
            drop(events.send(event));
            return Ok(());
        }
        drop(state);
        self.reap();
        Err(event)
    }

    pub fn definition(
        &mut self,
        path: &Path,
        text: String,
        line: usize,
        col: usize,
    ) -> Option<Asked> {
        let method = ("textDocument/definition", "definitionProvider");
        self.request(method, path, text, (line, col))
    }

    pub fn implementation(
        &mut self,
        path: &Path,
        text: String,
        line: usize,
        col: usize,
    ) -> Option<Asked> {
        let method = ("textDocument/implementation", "implementationProvider");
        self.request(method, path, text, (line, col))
    }

    fn request(
        &mut self,
        (method, provider): (&'static str, &'static str),
        path: &Path,
        text: String,
        (line, col): (usize, usize),
    ) -> Option<Asked> {
        if self.state() == State::Exited {
            self.run();
        }
        let (events, _) = self.running.as_ref()?;
        let (reply, answer) = channel();
        let id = self.next_id;
        self.next_id += 1;
        let ask = Ask {
            id,
            method,
            provider,
            path: path.to_path_buf(),
            text,
            line,
            col,
            reply,
        };
        events.send(Event::Ask(ask)).ok()?;
        Some(Asked {
            answer,
            id,
            events: events.clone(),
        })
    }

    pub fn stop(&self) {
        if let Some((events, _)) = &self.running {
            drop(events.send(Event::Stop(Instant::now() + QUIT_GRACE)));
        }
    }

    fn run(&mut self) {
        self.refused = None;
        let docs = std::mem::take(&mut self.parked);
        match worker::spawn(&self.launch, &self.paths, docs, &self.state, &self.log) {
            Ok(running) => self.running = Some(running),
            Err((docs, error)) => {
                worker::note(
                    &self.log,
                    &format!("{} did not start: {error}", self.launch.command.display()),
                );
                self.parked = docs;
                self.died(Instant::now());
            }
        }
    }

    fn reap(&mut self) {
        if worker::get(&self.state) != State::Exited {
            return;
        }
        let Some((_, worker)) = self.running.take() else {
            return;
        };
        let at = match worker.join() {
            Ok(ended) => {
                self.parked = ended.docs;
                self.refused = ended.refused;
                ended.at
            }
            Err(_) => Instant::now(),
        };
        self.died(at);
    }

    fn died(&mut self, at: Instant) {
        let state = after_death(self.died, at);
        if state == State::Down {
            self.parked = Docs::default();
        }
        worker::set(&self.state, state);
        self.died = Some(at);
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        self.stop();
        if let Some((_, worker)) = self.running.take() {
            drop(worker.join());
        }
    }
}

fn after_death(before: Option<Instant>, at: Instant) -> State {
    if before.is_some_and(|b| at.saturating_duration_since(b) < RESTART_WINDOW) {
        State::Down
    } else {
        State::Exited
    }
}

pub fn root<'a>(
    file: &Path,
    language_id: &str,
    top: &Path,
    running_for_its_language: impl IntoIterator<Item = &'a PathBuf>,
    cargo_said: Option<&Path>,
) -> PathBuf {
    let markers = markers(language_id);
    let dirs = outside_dependencies(file, top);
    let found = |names: &[&str]| {
        dirs.iter()
            .find(|d| names.iter().any(|n| d.join(n).exists()))
            .map(|d| d.to_path_buf())
    };
    let nearest = markers.iter().find_map(|tier| found(tier));
    let workspace = nearest.as_deref().and_then(|package| match language_id {
        "rust" => (cargo_said.filter(|w| package.starts_with(w) && w.starts_with(top)))
            .map(Path::to_path_buf)
            .or_else(|| cargo_workspace(package, &dirs)),
        "dart" => pub_workspace(package, &dirs),
        "python" => uv_workspace(package, &dirs),
        _ => None,
    });
    if let Some(own) = workspace.or(nearest) {
        return own;
    }
    let under = (running_for_its_language.into_iter())
        .filter(|r| r.starts_with(top) && file.starts_with(r));
    (under.max_by_key(|r| r.components().count()).cloned())
        .or_else(|| found(&[".git"]))
        .unwrap_or_else(|| top.to_path_buf())
}

const DEPENDENCIES: &[&str] = &["node_modules", "vendor", ".build"];

fn outside_dependencies<'a>(file: &'a Path, top: &Path) -> Vec<&'a Path> {
    let in_dependencies = |d: &Path| {
        (d.strip_prefix(top).into_iter())
            .flat_map(Path::components)
            .any(|c| DEPENDENCIES.iter().any(|name| c.as_os_str() == *name))
    };
    (file.ancestors().skip(1))
        .take_while(|d| d.starts_with(top))
        .filter(|d| !in_dependencies(d))
        .collect()
}

pub fn cargo_package(file: &Path, top: &Path) -> Option<PathBuf> {
    (outside_dependencies(file, top).into_iter())
        .find(|d| d.join("Cargo.toml").exists())
        .map(Path::to_path_buf)
}

fn manifest(path: &Path) -> Option<toml::Table> {
    toml::from_str(&std::fs::read_to_string(path).ok()?).ok()
}

fn listed(workspace: &toml::Value, key: &str) -> Vec<String> {
    (workspace.get(key).and_then(|v| v.as_array()).into_iter())
        .flatten()
        .filter_map(|v| v.as_str())
        .map(|s| s.trim_start_matches("./").trim_end_matches('/').to_owned())
        .collect()
}

fn glob(pattern: &str, mode: watched::Glob, rel: &str) -> bool {
    watched::glob_regex(pattern, mode).is_some_and(|r| r.is_match(rel))
}

fn cargo_workspace(package: &Path, dirs: &[&Path]) -> Option<PathBuf> {
    let at = dirs.iter().position(|d| *d == package)?;
    dirs[at..].iter().find_map(|d| {
        let table = manifest(&d.join("Cargo.toml"))?;
        let ws = table.get("workspace")?;
        let rel = package.strip_prefix(d).ok()?.to_str()?;
        let members = listed(ws, "members");
        let member = rel.is_empty()
            || members.iter().any(|m| m == rel)
            || members
                .iter()
                .any(|m| glob(m, watched::Glob::WithinFolder, rel))
                && !listed(ws, "exclude")
                    .iter()
                    .any(|e| Path::new(rel).starts_with(e));
        member.then(|| d.to_path_buf())
    })
}

fn uv_workspace(package: &Path, dirs: &[&Path]) -> Option<PathBuf> {
    let uv = |d: &Path| {
        let table = manifest(&d.join("pyproject.toml"))?;
        table.get("tool")?.get("uv").cloned()
    };
    let managed = uv(package).and_then(|uv| uv.get("managed")?.as_bool());
    if managed == Some(false) {
        return None;
    }
    let at = dirs.iter().position(|d| *d == package)?;
    let (d, ws) = (dirs[at..].iter()).find_map(|d| Some((*d, uv(d)?.get("workspace")?.clone())))?;
    let rel = package.strip_prefix(d).ok()?.to_str()?;
    let names =
        |key: &str, mode: watched::Glob| listed(&ws, key).iter().any(|p| glob(p, mode, rel));
    let member = rel.is_empty()
        || d.join(".venv/bin/python").is_file()
            && names("members", watched::Glob::WithinFolder)
            && !names("exclude", watched::Glob::AcrossFolders);
    member.then(|| d.to_path_buf())
}

fn pub_workspace(package: &Path, dirs: &[&Path]) -> Option<PathBuf> {
    let pubspec = |d: &Path| std::fs::read_to_string(d.join("pubspec.yaml")).unwrap_or_default();
    let is_member = |text: &str| {
        (text.lines().filter_map(|l| l.strip_prefix("resolution:")))
            .filter_map(|v| v.split('#').next())
            .any(|v| v.trim().trim_matches(['"', '\'']) == "workspace")
    };
    let lists_members = |text: &str| text.lines().any(|l| l.starts_with("workspace:"));
    if !is_member(&pubspec(package)) {
        return None;
    }
    (dirs.iter())
        .find(|d| {
            let text = pubspec(d);
            lists_members(&text) && !is_member(&text)
        })
        .map(|d| d.to_path_buf())
}

fn markers(language_id: &str) -> &'static [&'static [&'static str]] {
    match language_id {
        "python" => &[&["pyproject.toml"]],
        "rust" => &[&["Cargo.toml"]],
        "typescript" | "typescriptreact" | "javascript" | "javascriptreact" => &[
            &[
                "package-lock.json",
                "yarn.lock",
                "pnpm-lock.yaml",
                "bun.lockb",
                "bun.lock",
            ],
            &[".git"],
        ],
        "go" => &[&["go.work"], &["go.mod"]],
        "swift" => &[&["Package.swift"]],
        "dart" => &[&["pubspec.yaml"]],
        "ruby" => &[&["Gemfile", "gems.rb"]],
        "c" | "cpp" => &[&["compile_commands.json"]],
        _ => &[],
    }
}

fn extension(path: &Path) -> &str {
    path.extension()
        .and_then(|e| e.to_str())
        .unwrap_or_default()
}

pub fn language_id<'a>(path: &'a Path, text: &str) -> &'a str {
    known_language_id(path, text).unwrap_or_else(|| extension(path))
}

const BASH_FILES: &[&str] = &[
    ".bashrc",
    ".bash_profile",
    ".bash_logout",
    ".bash_aliases",
    ".profile",
];

pub fn known_language_id(path: &Path, text: &str) -> Option<&'static str> {
    let name = (path.file_name().and_then(|n| n.to_str())).unwrap_or_default();
    let python = |first: &str| {
        crate::treesitter::hashbang(first)
            .and_then(|program| program.strip_prefix("python"))
            .is_some_and(|version| version.chars().all(|c| c.is_ascii_digit() || c == '.'))
    };
    Some(match extension(path) {
        "py" | "pyi" | "pyw" => "python",
        "rs" => "rust",
        "ts" | "mts" | "cts" => "typescript",
        "tsx" => "typescriptreact",
        "js" | "mjs" | "cjs" => "javascript",
        "jsx" => "javascriptreact",
        "go" => "go",
        "lua" => "lua",
        "swift" => "swift",
        "dart" => "dart",
        "cs" => "csharp",
        "c" => "c",
        "h" | "cc" | "cpp" | "cxx" | "hpp" | "hh" | "hxx" => "cpp",
        "sh" | "bash" => "shellscript",
        _ if BASH_FILES.contains(&name) => "shellscript",
        "m" if crate::search::objc_m(text) => "objective-c",
        "mm" => "objective-cpp",
        _ if crate::treesitter::php(path) => "php",
        _ if crate::treesitter::ruby(path) => "ruby",
        _ if text.lines().next().is_some_and(python) => "python",
        _ => match text.lines().next().and_then(crate::treesitter::hashbang) {
            Some("node") => "javascript",
            Some("sh" | "bash")
                if path.extension().is_none() || crate::buffer::by_name(path, text).is_none() =>
            {
                "shellscript"
            }
            _ => match text.lines().next().and_then(crate::treesitter::interpreter) {
                Some(id) if path.extension().is_none() => id,
                _ => return None,
            },
        },
    })
}
