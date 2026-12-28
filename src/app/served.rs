use notify::EventKind;
use notify::event::ModifyKind;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, TryRecvError, channel};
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
    last_stopped: HashMap<&'static str, PathBuf>,
    missing: Vec<(&'static str, PathBuf)>,
    cargo: HashMap<PathBuf, Cargo>,
    pub(super) synced: Option<(PathBuf, u64)>,
}

enum Cargo {
    Asking(Receiver<Option<PathBuf>>),
    Said(Option<PathBuf>),
}

struct Rooting;

#[derive(Clone, Copy, PartialEq)]
enum Why {
    Shown,
    Pressed,
    FollowUp,
}

struct Running {
    language: &'static str,
    root: PathBuf,
    name: String,
    borrowed: Option<Borrowed>,
    compile_commands: Option<PathBuf>,
    lacking: fn(root: &Path, file: &Path) -> Option<&'static str>,
    server: lsp::Server,
    asked: Instant,
}

pub struct Asking {
    pub asked: Asked,
    pub name: String,
    language: &'static str,
    root: PathBuf,
    borrowed: Option<Borrowed>,
    pub lacking: Option<&'static str>,
    pub path: PathBuf,
    pub at: (usize, usize),
    pub word: String,
    pub implementations: bool,
}

pub enum Refused {
    NoServer,
    Rooting,
    Exited { name: String, said: String },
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
            last_stopped: HashMap::new(),
            missing: Vec::new(),
            cargo: HashMap::new(),
            synced: None,
        }
    }

    pub fn show(&mut self, path: &Path, text: String, now: Instant) -> bool {
        match self.serving(path, &text, now, Why::Shown) {
            Ok(Some(i)) => self.running[i].server.open(path, text),
            Ok(None) => self.close(path),
            Err(Rooting) => return false,
        }
        true
    }

    pub fn leave(&mut self, path: &Path) {
        for r in &mut self.running {
            r.server.leave(path);
        }
    }

    fn close(&mut self, path: &Path) {
        for r in &mut self.running {
            r.server.close(path);
        }
    }

    pub fn on_disk(&mut self, ev: &notify::Event) {
        let Some(appeared) = appeared(ev.kind) else {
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
        let why = if implementations {
            Why::FollowUp
        } else {
            Why::Pressed
        };
        let i = match self.serving(path, &text, now, why) {
            Ok(Some(i)) => i,
            Ok(None) => return Err(Refused::NoServer),
            Err(Rooting) => return Err(Refused::Rooting),
        };
        let r = &mut self.running[i];
        r.asked = now;
        let asked = if implementations {
            r.server.implementation(path, text, at.0, at.1)
        } else {
            r.server.definition(path, text, at.0, at.1)
        };
        let Some(asked) = asked else {
            return Err(Refused::Exited {
                name: r.name.clone(),
                said: servers::exited(&r.name, r.server.refused()),
            });
        };
        Ok(Asking {
            asked,
            name: r.name.clone(),
            language: r.language,
            root: r.root.clone(),
            borrowed: r.borrowed.clone(),
            lacking: (r.lacking)(&r.root, path),
            path: path.to_path_buf(),
            at,
            word,
            implementations,
        })
    }

    fn answering(&mut self, a: &Asking) -> Option<&mut Running> {
        (self.running.iter_mut()).find(|r| r.language == a.language && r.root == a.root)
    }

    pub fn loading(&mut self, a: &Asking) -> bool {
        (self.answering(a)).is_some_and(|r| r.server.state() == State::Loading)
    }

    pub fn exited(&mut self, a: &Asking) -> String {
        let refused = self.answering(a).and_then(|r| r.server.refused());
        servers::exited(&a.name, refused)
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

    fn serving(
        &mut self,
        path: &Path,
        text: &str,
        now: Instant,
        why: Why,
    ) -> Result<Option<usize>, Rooting> {
        let Some(language) = servers::language(path, text) else {
            return Ok(None);
        };
        let asked = why != Why::Shown;
        let root = if path.starts_with(&self.top) {
            let package = (language.key == "rust")
                .then(|| lsp::cargo_package(path, &self.top))
                .flatten();
            let cargo_said = match package {
                Some(package) => self.cargo_said(language, package)?,
                None => None,
            };
            let running = (self.running.iter()).map(|r| (r.language, &r.root));
            let idle = self.idle.iter().map(|(l, root)| (*l, root));
            let known = running.chain(idle).filter(|(l, _)| *l == language.key);
            let known = known.map(|(_, root)| root);
            lsp::root(path, language.key, &self.top, known, cargo_said.as_deref())
        } else {
            let ours = self.running.iter().filter(|r| r.language == language.key);
            let latest = ours.max_by_key(|r| r.asked).map(|r| &r.root);
            let stopped = || {
                let root = self.last_stopped.get(language.key)?;
                (asked && root.is_dir()).then_some(root)
            };
            match latest.or_else(stopped) {
                Some(root) => root.clone(),
                None => return Ok(None),
            }
        };
        let same = |r: &Running| r.language == language.key && r.root == root;
        let compile_commands = (language.compile_commands)(&root);
        let same = self.running.iter().position(same);
        let restarts = |i: usize| {
            why == Why::Pressed
                && self.running[i].compile_commands != compile_commands
                && root.is_dir()
        };
        if same.is_some_and(|i| !restarts(i)) {
            return Ok(same);
        }
        let key = (language.key, root);
        if self.idle.contains(&key) {
            if !asked {
                return Ok(None);
            }
            self.idle.retain(|k| *k != key);
        }
        if self.missing.contains(&key) && !asked {
            return Ok(None);
        }
        let Found::Server(found) = servers::find(language, &key.1, &self.machine) else {
            if same.is_none() && !self.missing.contains(&key) {
                self.missing.push(key);
            }
            return Ok(same);
        };
        self.missing.retain(|k| *k != key);
        let oldest = || (0..self.running.len()).min_by_key(|&i| self.running[i].asked);
        let full = self.running.len() >= AT_ONCE;
        if let Some(i) = same.or_else(|| full.then(oldest)?) {
            self.retire(i);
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
            lacking: language.lacking,
            compile_commands,
            root: key.1,
            name,
            borrowed: found.borrowed,
            server,
            asked: now,
        });
        Ok(Some(self.running.len() - 1))
    }

    fn cargo_said(
        &mut self,
        language: &servers::Language,
        package: PathBuf,
    ) -> Result<Option<PathBuf>, Rooting> {
        let answer = match self.cargo.remove(&package) {
            Some(Cargo::Said(said)) => Err(said),
            Some(Cargo::Asking(answer)) => Ok(answer),
            None if !matches!(
                servers::find(language, &package, &self.machine),
                Found::Server(_)
            ) =>
            {
                return Ok(None);
            }
            None => match servers::cargo(&self.machine) {
                Some(cargo) => {
                    let (tell, answer) = channel();
                    let (top, machine) = (self.top.clone(), self.machine.clone());
                    let asks = package.clone();
                    std::thread::spawn(move || {
                        let said = servers::cargo_workspace(&cargo, &asks, &top, &machine);
                        drop(tell.send(said));
                    });
                    Ok(answer)
                }
                None => Err(None),
            },
        };
        let said = match answer {
            Err(said) => said,
            Ok(answer) => match answer.try_recv() {
                Ok(said) => said,
                Err(TryRecvError::Empty) => {
                    self.cargo.insert(package, Cargo::Asking(answer));
                    return Err(Rooting);
                }
                Err(TryRecvError::Disconnected) => None,
            },
        };
        self.cargo.insert(package, Cargo::Said(said.clone()));
        Ok(said)
    }

    fn retire(&mut self, i: usize) {
        let r = self.running.remove(i);
        r.server.stop();
        self.last_stopped.insert(r.language, r.root);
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
        let text = self.buf.lines.join("\n");
        let claimed = (self.buf.path.as_deref()).and_then(|p| servers::language(p, &text));
        claimed.map(|l| l.name).or_else(|| self.buf.language())
    }
}

impl Asking {
    pub fn answered_with_whole_functions(&self) -> bool {
        self.language == "bash"
    }

    pub fn in_worktree(&self, path: PathBuf) -> PathBuf {
        (self.borrowed.as_ref())
            .and_then(|b| b.in_worktree(&path))
            .unwrap_or(path)
    }
}

pub fn appeared(kind: EventKind) -> Option<bool> {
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
