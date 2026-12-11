use notify::EventKind;
use notify::event::ModifyKind;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use crate::lsp::{self, Asked, Launch, State};
use crate::servers::{self, Borrowed, Found, Machine};

const AT_ONCE: usize = 3;
const IDLE: Duration = Duration::from_secs(600);
pub const RECORD_TO: &str = "MERL_RECORD_D";

pub struct Servers {
    top: PathBuf,
    machine: Machine,
    log: PathBuf,
    running: Vec<Running>,
    stopping: Vec<lsp::Server>,
    idle: Vec<(&'static str, PathBuf)>,
    missing: Vec<(&'static str, PathBuf)>,
    pub(super) synced: Option<(PathBuf, u64)>,
}

struct Running {
    language: &'static str,
    root: PathBuf,
    name: String,
    borrowed: Option<Borrowed>,
    server: lsp::Server,
    asked: Instant,
}

pub struct Asking {
    pub asked: Asked,
    pub name: String,
    language: &'static str,
    root: PathBuf,
    borrowed: Option<Borrowed>,
    pub path: PathBuf,
    pub at: (usize, usize),
    pub word: String,
    pub implementations: bool,
}

pub enum Refused {
    NoServer,
    Exited(String),
}

impl Servers {
    pub fn new(top: PathBuf, machine: Machine, log: PathBuf) -> Self {
        Self {
            top,
            machine,
            log,
            running: Vec::new(),
            stopping: Vec::new(),
            idle: Vec::new(),
            missing: Vec::new(),
            synced: None,
        }
    }

    pub fn show(&mut self, path: &Path, text: String, now: Instant) {
        match self.serving(path, &text, now, false) {
            Some(i) => self.running[i].server.open(path, text),
            None => self.close(path),
        }
    }

    pub fn close(&mut self, path: &Path) {
        for r in &mut self.running {
            r.server.close(path);
        }
    }

    pub fn on_disk(&mut self, ev: &notify::Event) {
        let Some(appeared) = appeared(&ev.kind) else {
            return;
        };
        for r in &mut self.running {
            r.server.on_disk(&ev.paths, appeared);
        }
    }

    pub fn ask(
        &mut self,
        path: &Path,
        text: String,
        at: (usize, usize),
        word: String,
        implementations: bool,
    ) -> Result<Asking, Refused> {
        let now = Instant::now();
        let i = (self.serving(path, &text, now, true)).ok_or(Refused::NoServer)?;
        let r = &mut self.running[i];
        r.asked = now;
        let asked = if implementations {
            r.server.implementation(path, text, at.0, at.1)
        } else {
            r.server.definition(path, text, at.0, at.1)
        };
        Ok(Asking {
            asked: asked.ok_or_else(|| Refused::Exited(r.name.clone()))?,
            name: r.name.clone(),
            language: r.language,
            root: r.root.clone(),
            borrowed: r.borrowed.clone(),
            path: path.to_path_buf(),
            at,
            word,
            implementations,
        })
    }

    pub fn loading(&mut self, a: &Asking) -> bool {
        (self.running.iter_mut())
            .find(|r| r.language == a.language && r.root == a.root)
            .is_some_and(|r| r.server.state() == State::Loading)
    }

    pub fn tick(&mut self, now: Instant, held: Option<&Asking>) {
        let idle = |r: &Running| {
            now.saturating_duration_since(r.asked) >= IDLE
                && held.is_none_or(|a| (a.language, &a.root) != (r.language, &r.root))
        };
        while let Some(i) = self.running.iter().position(idle) {
            let r = &self.running[i];
            self.idle.push((r.language, r.root.clone()));
            self.retire(i);
        }
        self.stopping
            .retain_mut(|s| matches!(s.state(), State::Loading | State::Ready));
    }

    fn serving(&mut self, path: &Path, text: &str, now: Instant, asked: bool) -> Option<usize> {
        let language = servers::language(path, text)?;
        let running = (self.running.iter()).map(|r| (r.language, &r.root));
        let idle = self.idle.iter().map(|(l, root)| (*l, root));
        let known = running.chain(idle).filter(|(l, _)| *l == language.key);
        let root = lsp::root(path, language.key, &self.top, known.map(|(_, root)| root));
        let same = |r: &Running| r.language == language.key && r.root == root;
        if let Some(i) = self.running.iter().position(same) {
            return Some(i);
        }
        let key = (language.key, root);
        if self.idle.contains(&key) {
            if !asked {
                return None;
            }
            self.idle.retain(|k| *k != key);
        }
        if self.missing.contains(&key) && !asked {
            return None;
        }
        let Found::Server(found) = servers::find(language, &key.1, &self.machine) else {
            if !self.missing.contains(&key) {
                self.missing.push(key);
            }
            return None;
        };
        self.missing.retain(|k| *k != key);
        if self.running.len() >= AT_ONCE
            && let Some(oldest) = (0..self.running.len()).min_by_key(|&i| self.running[i].asked)
        {
            self.retire(oldest);
        }
        let name = name_of(&found.name);
        let launch = Launch {
            command: found.program,
            args: found.args,
            env: found.env,
            options: found.options,
            settings: found.settings,
            ready: language.ready,
        };
        let server = lsp::Server::start(launch, &key.1, self.log.clone());
        self.running.push(Running {
            language: key.0,
            root: key.1,
            name,
            borrowed: found.borrowed,
            server,
            asked: now,
        });
        Some(self.running.len() - 1)
    }

    fn retire(&mut self, i: usize) {
        let r = self.running.remove(i);
        r.server.stop();
        self.stopping.push(r.server);
    }

    pub fn records_to(&self) -> Option<PathBuf> {
        let named = (self.machine.env.iter()).find(|(name, _)| name == RECORD_TO);
        named.map(|(_, file)| PathBuf::from(file))
    }
}

impl Drop for Servers {
    fn drop(&mut self) {
        for r in &self.running {
            r.server.stop();
        }
    }
}

impl super::App {
    pub(super) fn served_language(&self) -> Option<&str> {
        let first = self.buf.lines.first().map_or("", String::as_str);
        let claimed = (self.buf.path.as_deref()).and_then(|p| servers::language(p, first));
        claimed.map(|l| l.name).or_else(|| self.buf.language())
    }
}

impl Asking {
    pub fn in_worktree(&self, path: PathBuf) -> PathBuf {
        (self.borrowed.as_ref())
            .and_then(|b| b.in_worktree(&path))
            .unwrap_or(path)
    }
}

pub fn appeared(kind: &EventKind) -> Option<bool> {
    match kind {
        EventKind::Access(_) => None,
        EventKind::Create(_) | EventKind::Modify(ModifyKind::Name(_)) => Some(true),
        _ => Some(false),
    }
}

fn name_of(searched: &str) -> String {
    let name = searched.rsplit('/').next().unwrap_or(searched);
    name.strip_suffix("-langserver").unwrap_or(name).to_owned()
}
