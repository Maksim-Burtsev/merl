use std::collections::HashMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::mpsc::Sender;

use anyhow::{Context, Result};

use crate::app::served::Servers;
use crate::app::{App, notes};
use crate::buffer::Buffer;
use crate::d_count::Pressed;
use crate::mermaid::Diagrams;
use crate::servers::Machine;
use crate::{Hearing, Msg, Opened, Watching, git, live, theme, tree};

pub struct Asked {
    pub branch: Option<String>,
    pub base: Option<String>,
    pub on_last_stop: bool,
}

pub struct Sample {
    pub drill: Option<u16>,
}

pub struct Target {
    pub at: Opened,
    pub review: Option<Asked>,
    pub sample: Option<Sample>,
}

pub struct Open {
    pub app: App,
    pub live: Watching,
    checkout: &'static str,
}

#[derive(Default)]
pub struct Left {
    pub pressed: HashMap<&'static str, u64>,
    pub missed: HashMap<&'static str, u64>,
    pub counted: Vec<(&'static str, Vec<Pressed>)>,
    pub rows: Vec<(String, String, String)>,
    pub notes: Vec<String>,
}

pub type ServersStoppedOnDrop = App;

pub struct Sitting {
    config: theme::Config,
    theme: String,
    diagrams: Diagrams,
    servers: Option<(Machine, PathBuf)>,
    heard: Sender<Msg>,
    copier: Option<Sender<String>>,
    opened: u64,
    started_in: Option<PathBuf>,
    notes: Vec<PathBuf>,
    left: Left,
}

impl Sitting {
    pub fn new(
        config: theme::Config,
        theme: String,
        diagrams: Diagrams,
        servers: Option<(Machine, PathBuf)>,
        heard: Sender<Msg>,
    ) -> Self {
        Self {
            config,
            theme,
            diagrams,
            servers,
            heard,
            copier: crate::spawn_copier(),
            opened: 0,
            started_in: None,
            notes: Vec::new(),
            left: Left::default(),
        }
    }

    pub fn open(&mut self, target: Target) -> Result<Open> {
        let Opened {
            project_root: mut root,
            shallow,
            mut file,
            at: line,
        } = target.at;
        let last_stop = target.review.as_ref().is_some_and(|r| r.on_last_stop);
        let (review, pushed_folder) = match &target.review {
            Some(asked) => {
                let (review, folder) = open_review(asked, &mut root, &mut file)?;
                (Some(review), folder)
            }
            None => (None, None),
        };
        let git_dirs = git::dirs(&root);
        let checkout = crate::checkout(git_dirs.as_ref());
        let tree_order = (crate::git_toplevel(&root))
            .zip(git_dirs.clone())
            .filter(|_| tree::orders_on() && review.is_none())
            .map(|(top, dirs)| tree::OrderFile {
                file: dirs.common_refs_dir.join("merl").join("tree"),
                under: root
                    .strip_prefix(&top)
                    .unwrap_or_else(|_| Path::new(""))
                    .to_path_buf(),
            });
        let order = tree_order
            .as_ref()
            .map(tree::OrderFile::read)
            .unwrap_or_default();
        let (walked, files) = tree::build_ordered(&root, shallow, &order);
        let project = live::Project::new(&root, shallow, &walked);
        let ignored = walked.ignored_files();
        let tree = match &review {
            Some(r) => {
                tree::from_listing(&r.files.iter().map(|f| f.path.clone()).collect::<Vec<_>>())
            }
            None => walked,
        };
        let buf = match &file {
            Some(p) => Buffer::load(p)?,
            None => Buffer::empty(),
        };
        let mut app = App::new(root.clone(), tree, files, buf, line);
        app.diagrams = std::mem::take(&mut self.diagrams);
        app.shallow = shallow;
        app.tree_order = tree_order;
        app.ignored = ignored;
        app.pushed_folder = pushed_folder;
        if target.sample.is_none() {
            app.recent_file = git_dirs.map(|d| d.worktree_head_dir.join("merl/recent"));
        }
        app.note_recent();
        if let Some(r) = review {
            app.start_review_at(r, last_stop);
        }
        crate::configure(&mut app, &self.config, self.theme.clone());
        if let Some(sample) = target.sample {
            crate::start_tutor(&mut app, sample.drill, root, self.config.language_servers)?;
        } else if let Some((machine, log)) = &self.servers {
            app.background.servers = Some(Servers::new(root, machine.clone(), log.clone()));
        }
        app.background.waits = Some(crate::app::SEARCHING_AFTER);
        self.opened += 1;
        let heard = Hearing {
            to: self.heard.clone(),
            opened: self.opened,
        };
        let live = Watching::start(&mut app, project, heard, self.copier.clone());
        self.started_in.get_or_insert_with(|| app.root.clone());
        Ok(Open {
            app,
            live,
            checkout,
        })
    }

    pub fn close(
        &mut self,
        mut open: Open,
        out: &mut impl Write,
    ) -> Result<ServersStoppedOnDrop, Box<Open>> {
        if !open.app.flush() {
            return Err(Box::new(open));
        }
        let Open {
            mut app,
            live,
            checkout,
        } = open;
        drop(live);
        self.left.counted.push((checkout, app.counted()));
        self.left.rows.extend(app.review_rows());
        if let Some(file) = app.notes_file().filter(|f| !self.notes.contains(f)) {
            self.notes.push(file);
        }
        for (action, n) in app.pressed.drain() {
            *self.left.pressed.entry(action).or_default() += n;
        }
        for (action, n) in app.missed.drain() {
            *self.left.missed.entry(action).or_default() += n;
        }
        self.theme.clone_from(&app.theme);
        drop(app.diagrams.clear(out));
        self.diagrams = Diagrams::with_cell(app.diagrams.cell());
        Ok(app)
    }

    pub fn quit(
        mut self,
        mut open: Open,
        out: &mut impl Write,
    ) -> (Left, Option<ServersStoppedOnDrop>) {
        open.app.dirty = false;
        let closed = self.close(open, out).ok();
        let started_in = self.started_in.unwrap_or_default();
        let lines = (self.notes.iter()).filter_map(|file| notes::farewell(file, &started_in));
        self.left.notes = lines.collect();
        (self.left, closed)
    }
}

fn open_review(
    asked: &Asked,
    root: &mut PathBuf,
    file: &mut Option<PathBuf>,
) -> Result<(git::Review, Option<git::Opened>)> {
    *root = crate::git_toplevel(root).context("--review needs a git repository")?;
    let base = asked.base.as_deref();
    let (at, r) = match asked.branch.as_deref() {
        Some(b) => match git::worktree_of(root, b) {
            Some(wt) => (wt.clone(), git::Review::open(&wt, None, base)?),
            None => git::Review::open_branch(root, b, base)?,
        },
        None => (root.clone(), git::Review::open(root, None, base)?),
    };
    let opened = git::Opened::mark(&at);
    let top = root.clone();
    std::thread::spawn(move || git::sweep_folders(&top, std::time::SystemTime::now()));
    if at != *root {
        let rel = |f: PathBuf| Some(at.join(f.strip_prefix(&*root).ok()?));
        *file = file.take().and_then(rel).filter(|f| f.is_file());
        *root = at;
    }
    Ok((r, opened))
}
