use std::collections::HashMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::mpsc::Sender;

use anyhow::{Context, Result};

use crate::app::App;
use crate::app::served::Servers;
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
    pub notes: Vec<(PathBuf, String)>,
}

pub struct Sitting {
    config: theme::Config,
    theme: String,
    diagrams: Diagrams,
    servers: Option<(Machine, PathBuf)>,
    heard: Sender<Msg>,
    copier: Option<Sender<String>>,
    opened: u64,
    started_in: Option<PathBuf>,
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
            crate::start_tutor(&mut app, sample.drill, root)?;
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

    pub fn close(&mut self, mut open: Open, out: &mut impl Write) -> Result<(), Open> {
        if !open.app.flush() {
            return Err(open);
        }
        self.put_away(open, out);
        Ok(())
    }

    pub fn quit(mut self, open: Open, out: &mut impl Write) -> Left {
        if let Err(unsaved) = self.close(open, out) {
            self.put_away(unsaved, out);
        }
        self.left
    }

    fn put_away(&mut self, open: Open, out: &mut impl Write) {
        let Open {
            mut app,
            live,
            checkout,
        } = open;
        drop(live);
        self.left.counted.push((checkout, app.counted()));
        self.left.rows.extend(app.review_rows());
        let started_in = self
            .started_in
            .as_deref()
            .unwrap_or(&app.root)
            .to_path_buf();
        if let Some((file, line)) = app.notes_farewell(&started_in) {
            match self.left.notes.iter_mut().find(|(f, _)| *f == file) {
                Some(said) => said.1 = line,
                None => self.left.notes.push((file, line)),
            }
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
