use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use notify::{EventKind, RecommendedWatcher, RecursiveMode, Watcher};

use crate::tree::Tree;

const QUIET: Duration = Duration::from_millis(200);
const MAX_WAIT: Duration = Duration::from_secs(1);
const READ_AT_ONCE: Duration = Duration::from_millis(50);
const REST: u32 = 9;
const LONGEST_REST: Duration = Duration::from_secs(10);

#[derive(Default)]
pub struct Debounce {
    pending: Option<Burst>,
}

#[derive(Clone, Copy)]
struct Burst {
    first_event: Instant,
    last_event: Instant,
}

impl Debounce {
    pub fn touch(&mut self, now: Instant) {
        let first_event = self.pending.map_or(now, |b| b.first_event);
        self.pending = Some(Burst {
            first_event,
            last_event: now,
        });
    }

    #[cfg(not(target_family = "wasm"))]
    pub fn at(&self) -> Option<Instant> {
        (self.pending).map(|b| (b.last_event + QUIET).min(b.first_event + MAX_WAIT))
    }

    pub fn due(&mut self, now: Instant) -> bool {
        let due = self
            .pending
            .is_some_and(|b| now - b.last_event >= QUIET || now - b.first_event >= MAX_WAIT);
        if due {
            self.pending = None;
        }
        due
    }
}

#[derive(Default)]
pub struct OpenFile {
    path: Option<PathBuf>,
    opened: u64,
    changed: bool,
    reading: bool,
    rests_until: Option<Instant>,
}

impl OpenFile {
    pub fn opened(&mut self, path: Option<&Path>) {
        if self.path.as_deref() != path {
            *self = Self {
                path: path.map(Path::to_path_buf),
                opened: self.opened + 1,
                ..Self::default()
            };
        }
    }

    pub fn touch(&mut self) {
        self.changed = true;
    }

    pub fn wait(&self, now: Instant) -> Option<Duration> {
        let rest = (self.rests_until).map_or(Duration::ZERO, |t| t.saturating_duration_since(now));
        (self.changed && !self.reading).then_some(rest)
    }

    pub fn read_due(&mut self, now: Instant) -> Option<u64> {
        if !self.wait(now)?.is_zero() {
            return None;
        }
        (self.changed, self.reading) = (false, true);
        Some(self.opened)
    }

    pub fn is_read(&mut self, opened: u64) -> bool {
        opened == self.opened && std::mem::take(&mut self.reading)
    }

    pub fn rest(&mut self, now: Instant, after_work_of: Duration) {
        let rest = after_work_of.saturating_sub(READ_AT_ONCE) * REST;
        self.rests_until = Some(now + rest.min(LONGEST_REST));
    }
}

pub struct Project {
    root: PathBuf,
    shallow: bool,
    walked_dirs_rel: HashSet<PathBuf>,
    listed: HashSet<PathBuf>,
    open: HashSet<PathBuf>,
    read: HashSet<PathBuf>,
    changed: Debounce,
    walking: bool,
}

impl Project {
    pub fn new(root: &Path, shallow: bool, tree: &Tree) -> Self {
        let mut p = Self {
            root: root.canonicalize().unwrap_or_else(|_| root.to_path_buf()),
            shallow,
            walked_dirs_rel: HashSet::new(),
            listed: HashSet::new(),
            open: HashSet::new(),
            read: HashSet::new(),
            changed: Debounce::default(),
            walking: false,
        };
        p.list(tree);
        p
    }

    fn list(&mut self, tree: &Tree) {
        self.walked_dirs_rel = tree.dirs();
        self.listed = tree.nodes.iter().map(|n| n.path.clone()).collect();
    }

    pub fn shown(&mut self, tree: &Tree) -> bool {
        let open = tree.open_ignored();
        let inside = tree.nodes.iter().filter(|n| n.ignored && !open.is_empty());
        let inside = inside.filter(|n| n.path.parent().is_some_and(|d| open.contains(d)));
        self.read = inside.map(|n| n.path.clone()).collect();
        let moved = open != self.open;
        self.open = open;
        moved
    }

    pub fn event(&mut self, ev: &notify::Event, now: Instant) {
        if self.concerns(ev) {
            self.changed.touch(now);
        }
    }

    fn concerns(&self, ev: &notify::Event) -> bool {
        if matches!(ev.kind, EventKind::Access(_)) {
            return false;
        }
        ev.need_rescan()
            || ev.paths.iter().any(|p| {
                let Some(rel) = self.in_walk(p) else {
                    return false;
                };
                let name = rel.file_name().and_then(|n| n.to_str());
                rel.as_os_str().is_empty()
                    || matches!(name, Some(".gitignore" | ".ignore"))
                    || (self.listed.contains(rel) || self.read.contains(rel))
                        != crate::tree::listable(
                            p,
                            p.symlink_metadata().ok().map(|m| m.file_type()),
                        )
            })
    }

    fn in_walk<'a>(&self, p: &'a Path) -> Option<&'a Path> {
        let rel = p.strip_prefix(&self.root).ok()?;
        let dir = rel.parent().unwrap_or(rel);
        let seen = self.walked_dirs_rel.contains(dir) || self.open.contains(dir);
        (dir.as_os_str().is_empty() || seen).then_some(rel)
    }

    pub fn touched(&self, ev: &notify::Event) -> bool {
        !matches!(ev.kind, EventKind::Access(_))
            && (ev.need_rescan() || ev.paths.iter().any(|p| self.in_walk(p).is_some()))
    }

    pub fn walk_due(&mut self, now: Instant) -> bool {
        let due = !self.walking && self.changed.due(now);
        self.walking |= due;
        due
    }

    pub fn walked(&mut self, tree: &Tree, now: Instant) {
        self.walking = false;
        let known = std::mem::take(&mut self.walked_dirs_rel);
        self.list(tree);
        if !self.walked_dirs_rel.is_subset(&known) {
            self.changed.touch(now);
        }
    }

    pub fn watch(&self, watcher: &mut RecommendedWatcher, watched: &mut HashSet<PathBuf>) {
        if !cfg!(target_os = "linux") {
            if watched.insert(PathBuf::new()) {
                let mode = if self.shallow {
                    RecursiveMode::NonRecursive
                } else {
                    RecursiveMode::Recursive
                };
                drop(watcher.watch(&self.root, mode));
            }
            return;
        }
        let mut want: HashSet<PathBuf> = self.walked_dirs_rel.union(&self.open).cloned().collect();
        want.insert(PathBuf::new());
        for d in watched.difference(&want) {
            drop(watcher.unwatch(&self.root.join(d)));
        }
        for d in &want {
            drop(watcher.watch(&self.root.join(d), RecursiveMode::NonRecursive));
        }
        *watched = want;
    }
}

pub struct Repo {
    head: PathBuf,
    refs: PathBuf,
    packed_refs: PathBuf,
    reftables: [PathBuf; 2],
    changed: Debounce,
    listing: bool,
}

impl Repo {
    pub fn new(dirs: &crate::git::GitDirs) -> Self {
        let (git_dir, common_dir) = (&dirs.worktree_head_dir, &dirs.common_refs_dir);
        Self {
            head: git_dir.join("HEAD"),
            refs: common_dir.join("refs"),
            packed_refs: common_dir.join("packed-refs"),
            reftables: [git_dir.join("reftable"), common_dir.join("reftable")],
            changed: Debounce::default(),
            listing: false,
        }
    }

    pub fn event(&mut self, ev: &notify::Event, project_touched: bool, now: Instant) {
        if project_touched || self.moves_the_branch(ev) {
            self.changed.touch(now);
        }
    }

    pub fn touch(&mut self, now: Instant) {
        self.changed.touch(now);
    }

    fn moves_the_branch(&self, ev: &notify::Event) -> bool {
        let lock = |p: &Path| p.extension().is_some_and(|e| e == "lock");
        !matches!(ev.kind, EventKind::Access(_))
            && ev.paths.iter().any(|p| {
                let store = [&self.refs, &self.reftables[0], &self.reftables[1]];
                *p == self.head
                    || *p == self.packed_refs
                    || !lock(p) && store.iter().any(|dir| p.starts_with(dir))
            })
    }

    pub fn list_due(&mut self, now: Instant) -> bool {
        let due = !self.listing && self.changed.due(now);
        self.listing |= due;
        due
    }

    pub fn listing(&mut self) {
        self.listing = true;
    }

    pub fn listed(&mut self) {
        self.listing = false;
    }

    pub fn watch(&self, watcher: &mut RecommendedWatcher) {
        for (path, mode) in [
            (self.head.parent(), RecursiveMode::NonRecursive),
            (self.packed_refs.parent(), RecursiveMode::NonRecursive),
            (Some(self.refs.as_path()), RecursiveMode::Recursive),
            (
                Some(self.reftables[0].as_path()),
                RecursiveMode::NonRecursive,
            ),
            (
                Some(self.reftables[1].as_path()),
                RecursiveMode::NonRecursive,
            ),
        ] {
            drop(watcher.watch(path.unwrap_or_else(|| Path::new("")), mode));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tree;
    use notify::event::{CreateKind, DataChange, Flag, ModifyKind, RemoveKind, RenameMode};

    #[test]
    fn a_burst_of_events_is_one_refresh() {
        let t0 = Instant::now();
        let ms = |n| t0 + Duration::from_millis(n);
        let mut d = Debounce::default();
        assert!(!d.due(ms(0)), "nothing happened");
        for i in 0..10 {
            d.touch(ms(i * 50));
            assert!(!d.due(ms(i * 50 + 49)), "not due while events keep coming");
        }
        assert!(!d.due(ms(450 + 199)));
        assert!(d.due(ms(450 + 200)));
        assert!(!d.due(ms(5000)), "once per burst");
        let mut d = Debounce::default();
        let fired = (0..40).find(|i| {
            d.touch(ms(i * 50));
            d.due(ms(i * 50 + 1))
        });
        assert_eq!(
            fired,
            Some(20),
            "events that never pause are answered after MAX_WAIT"
        );
    }

    #[test]
    fn a_file_that_keeps_changing_rests_the_longer_the_more_a_read_of_it_costs() {
        let t0 = Instant::now();
        let ms = |n| t0 + Duration::from_millis(n);
        let reads = |cost| {
            let mut f = OpenFile::default();
            f.opened(Some(Path::new("app.log")));
            assert_eq!(f.read_due(ms(0)), None, "nothing changed");
            let (mut reads, mut answer_at) = (0, None);
            for now in 0..60_000 {
                if now % 100 == 0 {
                    f.touch();
                }
                if answer_at == Some(now) {
                    assert!(f.is_read(1));
                    f.rest(ms(now), Duration::from_millis(cost));
                }
                if f.read_due(ms(now)).is_some() {
                    reads += 1;
                    answer_at = Some(now + cost);
                }
            }
            reads
        };
        assert_eq!(reads(5), 600, "an ordinary file: every change at once");
        assert_eq!(reads(50), 600);
        assert_eq!(reads(1000), 7, "of 600 changes, each read taking a second");
    }

    #[test]
    fn a_change_during_a_read_or_a_rest_is_read_after_it_and_another_file_waits_for_neither() {
        let t0 = Instant::now();
        let ms = |n| t0 + Duration::from_millis(n);
        let (log, small) = (Path::new("app.log"), Path::new("main.rs"));
        let mut f = OpenFile::default();
        f.opened(Some(log));
        f.touch();
        let first = f.read_due(ms(0)).unwrap();
        f.touch();
        assert_eq!(f.read_due(ms(100)), None, "one read at a time");
        assert!(f.is_read(first));
        f.rest(ms(150), Duration::from_millis(150));
        assert_eq!(f.wait(ms(1000)), Some(Duration::from_millis(50)));
        let last = f.read_due(ms(1050)).expect("changed while it was read");
        f.rest(ms(1050), Duration::from_mins(1));
        assert_eq!(f.rests_until, Some(ms(11_050)), "a stalled read");

        f.touch();
        f.opened(Some(small));
        assert_eq!(f.wait(ms(1050)), None, "opening it has read it");
        assert!(!f.is_read(last), "an answer about the file left");
        f.touch();
        let first = f.read_due(ms(1050));
        assert!(first.is_some(), "the log's rest is not this file's");
        f.opened(Some(log));
        f.opened(Some(small));
        assert!(!f.is_read(first.unwrap()), "read before it was opened anew");
    }

    fn project(tag: &str) -> (PathBuf, Project) {
        let dir = std::env::temp_dir().join(format!("merl-watch-{}-{tag}", std::process::id()));
        drop(std::fs::remove_dir_all(&dir));
        for f in [
            "src/app.rs",
            "src/deep/x.rs",
            "target/debug/merl",
            ".git/index",
            ".env",
        ] {
            std::fs::create_dir_all(dir.join(f).parent().unwrap()).unwrap();
            std::fs::write(dir.join(f), b"x").unwrap();
        }
        std::fs::write(dir.join(".gitignore"), "target/\n.env*\n").unwrap();
        let dir = dir.canonicalize().unwrap();
        let (tree, _) = tree::build(&dir, false);
        let p = Project::new(&dir, false, &tree);
        (dir, p)
    }

    #[test]
    fn only_events_that_change_the_list_ask_for_a_walk() {
        let (dir, p) = project("events");
        for f in [
            "new.rs",
            "src/deep/new.rs",
            "target/new",
            "node_modules/a/index.js",
            ".env.local",
        ] {
            std::fs::create_dir_all(dir.join(f).parent().unwrap()).unwrap();
            std::fs::write(dir.join(f), b"x").unwrap();
        }
        std::fs::remove_file(dir.join("src/app.rs")).unwrap();
        let create = EventKind::Create(CreateKind::File);
        let remove = EventKind::Remove(RemoveKind::Any);
        let rename = EventKind::Modify(ModifyKind::Name(RenameMode::Any));
        let write = EventKind::Modify(ModifyKind::Data(DataChange::Any));
        let access = EventKind::Access(notify::event::AccessKind::Any);
        for (kind, paths, want) in [
            (create, vec!["new.rs"], true),
            (create, vec!["node_modules"], true),
            (create, vec![".env.local"], true),
            (write, vec![".env"], false),
            (write, vec!["target"], false),
            (write, vec!["src/deep/new.rs"], true),
            (remove, vec!["src/app.rs"], true),
            (rename, vec!["src/app.rs"], true),
            (EventKind::Any, vec![""], true),
            (create, vec!["node_modules/a/index.js"], false),
            (create, vec!["target/new"], false),
            (rename, vec![".git/index"], false),
            (rename, vec!["target/new", "new.rs"], true),
            (rename, vec!["target/new", ".git/index"], false),
            (write, vec!["src/deep/x.rs"], false),
            (create, vec!["src/deep/x.rs"], false),
            (write, vec![".gitignore"], true),
            (write, vec!["src/.ignore"], true),
            (write, vec!["target/.gitignore"], false),
            (access, vec!["new.rs"], false),
            (create, vec!["../elsewhere.rs"], false),
        ] {
            let mut ev = notify::Event::new(kind);
            for path in &paths {
                ev = ev.add_path(dir.join(path));
            }
            assert_eq!(p.concerns(&ev), want, "{kind:?} {paths:?}");
        }
        for (kind, path, want) in [
            (write, "src/deep/x.rs", true),
            (create, "new.rs", true),
            (write, "target/new", false),
            (rename, ".git/index", false),
            (access, "src/deep/x.rs", false),
            (write, "../elsewhere.rs", false),
        ] {
            let ev = notify::Event::new(kind).add_path(dir.join(path));
            assert_eq!(
                p.touched(&ev),
                want,
                "the review panel counts a plain save too, in the same directories: {kind:?} {path}"
            );
        }
        let ev = notify::Event::new(EventKind::Other).set_flag(Flag::Rescan);
        assert!(
            p.concerns(&ev) && p.touched(&ev),
            "inotify overflowed: no path, something was missed"
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn a_write_to_a_fifo_asks_for_no_walk() {
        let (dir, _) = project("fifo");
        let mkfifo = std::process::Command::new("mkfifo")
            .arg(dir.join("src/pipe"))
            .status();
        assert!(mkfifo.unwrap().success());
        let (tree, _) = tree::build(&dir, false);
        let p = Project::new(&dir, false, &tree);
        let write = EventKind::Modify(ModifyKind::Data(DataChange::Any));
        assert!(!p.concerns(&notify::Event::new(write).add_path(dir.join("src/pipe"))));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn an_ignored_directory_counts_while_the_tree_has_it_open() {
        let (dir, mut p) = project("open");
        let (mut t, _) = tree::build(&dir, false);
        let create = |f: &str| {
            std::fs::write(dir.join(f), b"x").unwrap();
            notify::Event::new(EventKind::Create(CreateKind::Any)).add_path(dir.join(f))
        };
        assert!(!p.shown(&t) && !p.concerns(&create("target/one")));
        t.reveal(Path::new("target"));
        t.expand();
        assert!(p.shown(&t), "one more directory to watch");
        assert!(!p.shown(&t));
        assert!(
            !p.concerns(&create("target/one")),
            "read when it was expanded"
        );
        assert!(p.concerns(&create("target/new")));
        let any = |f: &str| notify::Event::new(EventKind::Any).add_path(dir.join(f));
        assert!(!p.concerns(&any("target/debug")), "a row read into it");
        assert!(
            !p.concerns(&create("target/debug/new")),
            "`debug` is not open"
        );
        t.collapse();
        assert!(p.shown(&t));
        assert!(!p.concerns(&create("target/after")));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn one_walk_at_a_time_and_one_more_for_a_new_directory() {
        let (dir, mut p) = project("walks");
        let t0 = Instant::now();
        let ms = |n| t0 + Duration::from_millis(n);
        let create = |p: &mut Project, f: &str, at| {
            std::fs::create_dir_all(dir.join(f).parent().unwrap()).unwrap();
            std::fs::write(dir.join(f), b"x").unwrap();
            let ev = notify::Event::new(EventKind::Create(CreateKind::File));
            p.event(&ev.add_path(dir.join(f)), at);
        };
        assert!(!p.walk_due(ms(0)));
        create(&mut p, "a.rs", ms(0));
        assert!(!p.walk_due(ms(100)) && p.walk_due(ms(200)));
        create(&mut p, "b.rs", ms(250));
        assert!(!p.walk_due(ms(600)), "changes during the walk wait for it");
        let (tree, _) = tree::build(&dir, false);
        p.walked(&tree, ms(700));
        assert!(p.walk_due(ms(700)), "changes during the walk are not lost");
        let (tree, _) = tree::build(&dir, false);
        p.walked(&tree, ms(800));
        assert!(
            !p.walk_due(ms(5000)),
            "no new directory: nothing more to find"
        );

        std::fs::create_dir_all(dir.join("services")).unwrap();
        let ev = notify::Event::new(EventKind::Create(CreateKind::Folder));
        p.event(&ev.add_path(dir.join("services")), ms(6000));
        assert!(p.walk_due(ms(6200)));
        let (tree, _) = tree::build(&dir, false);
        p.walked(&tree, ms(6300));
        assert!(
            !p.walk_due(ms(6400)) && p.walk_due(ms(6500)),
            "a file written into `services/` before it was listed reported nothing: the walk \
             that finds `services/` asks for one more"
        );
        std::fs::remove_dir_all(dir.join("services")).unwrap();
        let (tree, _) = tree::build(&dir, false);
        p.walked(&tree, ms(6600));
        assert!(
            !p.walk_due(ms(9000)),
            "a walk that only lost a directory asks for nothing"
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_commit_asks_for_a_listing_and_the_index_does_not() {
        let common = Path::new("/repo/.git");
        let mut r = Repo::new(&crate::git::GitDirs {
            worktree_head_dir: common.join("worktrees/wt"),
            common_refs_dir: common.to_path_buf(),
        });
        let rename = EventKind::Modify(ModifyKind::Name(RenameMode::Any));
        for (path, want) in [
            ("worktrees/wt/HEAD", true),
            ("refs/heads/feature", true),
            ("refs/heads/feat/live", true),
            ("refs/remotes/origin/master", true),
            ("packed-refs", true),
            ("reftable/tables.list", true),
            (
                "worktrees/wt/reftable/0x000000000002-0x000000000002-a1b2c3d4.ref",
                true,
            ),
            ("reftable/tables.list.lock", false),
            ("worktrees/wt/HEAD.lock", false),
            ("refs/heads/feature.lock", false),
            ("HEAD", false),
            ("worktrees/wt/index", false),
            ("worktrees/wt/ORIG_HEAD", false),
            ("objects/ab/cdef", false),
        ] {
            let ev = notify::Event::new(rename).add_path(common.join(path));
            assert_eq!(r.moves_the_branch(&ev), want, "{path}");
        }
        let read = notify::Event::new(EventKind::Access(notify::event::AccessKind::Any));
        assert!(!r.moves_the_branch(&read.add_path(common.join("worktrees/wt/HEAD"))));
        let t0 = Instant::now();
        let ms = |n| t0 + Duration::from_millis(n);
        let head = notify::Event::new(rename).add_path(common.join("worktrees/wt/HEAD"));
        let index = notify::Event::new(rename).add_path(common.join("worktrees/wt/index"));
        r.event(&index, false, ms(0));
        assert!(!r.list_due(ms(1000)));
        r.event(&head, false, ms(1000));
        r.event(&index, true, ms(1100));
        assert!(!r.list_due(ms(1200)) && r.list_due(ms(1300)), "debounced");
        r.touch(ms(1400));
        assert!(!r.list_due(ms(2000)), "the first one is not back");
        r.listed();
        assert!(r.list_due(ms(2000)) && !r.list_due(ms(9000)));
    }

    #[test]
    fn a_project_named_by_a_path_that_is_not_canonical_hears_the_canonical_paths_of_its_events() {
        let (dir, _) = project("canonical");
        let (tree, _) = tree::build(&dir, false);
        let p = Project::new(&dir.join("src/.."), false, &tree);
        std::fs::write(dir.join("new.rs"), b"x").unwrap();
        let ev =
            notify::Event::new(EventKind::Create(CreateKind::File)).add_path(dir.join("new.rs"));
        assert!(p.concerns(&ev));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    fn heard(rx: &std::sync::mpsc::Receiver<notify::Event>, file: &Path, wait: Duration) -> bool {
        std::iter::from_fn(|| rx.recv_timeout(wait).ok())
            .any(|ev| ev.paths.iter().any(|f| f.ends_with(file)))
    }

    fn watcher() -> (RecommendedWatcher, std::sync::mpsc::Receiver<notify::Event>) {
        let (tx, rx) = std::sync::mpsc::channel();
        let watcher = notify::recommended_watcher(move |ev: notify::Result<notify::Event>| {
            if let Ok(ev) = ev {
                drop(tx.send(ev));
            }
        })
        .unwrap();
        (watcher, rx)
    }

    #[cfg(not(target_os = "linux"))]
    #[test]
    fn the_root_is_watched_whole_and_a_shallow_one_alone() {
        for shallow in [false, true] {
            let (dir, _) = project(&format!("shallow-{shallow}"));
            let (tree, _) = tree::build(&dir, shallow);
            let p = Project::new(&dir, shallow, &tree);
            let (mut w, rx) = watcher();
            p.watch(&mut w, &mut HashSet::new());
            std::thread::sleep(Duration::from_millis(300));
            std::fs::write(dir.join("src/deep/new.rs"), b"x").unwrap();
            std::fs::write(dir.join("top.rs"), b"x").unwrap();
            let events: Vec<_> =
                std::iter::from_fn(|| rx.recv_timeout(Duration::from_secs(2)).ok()).collect();
            let seen = |f: &str| {
                events
                    .iter()
                    .any(|ev| ev.paths.iter().any(|p| p.ends_with(f)))
            };
            assert!(seen("top.rs"), "shallow: {shallow}");
            assert_eq!(seen("src/deep/new.rs"), !shallow, "shallow: {shallow}");
            std::fs::remove_dir_all(&dir).unwrap();
        }
    }

    #[test]
    fn a_write_a_new_file_a_rename_and_a_delete_under_the_root_are_each_heard_at_their_path() {
        type Seen = fn(&Project, &notify::Event) -> bool;
        let (dir, p) = project("ops");
        let (mut w, rx) = watcher();
        p.watch(&mut w, &mut HashSet::new());
        std::thread::sleep(Duration::from_millis(300));
        let at = |f: &str| dir.join(f);
        let hears = |step: &str, files: &[&str], seen: Seen| {
            let mut waiting: HashSet<PathBuf> = files.iter().map(|f| at(f)).collect();
            while !waiting.is_empty() {
                let ev = rx.recv_timeout(Duration::from_secs(5));
                let ev = ev.unwrap_or_else(|_| panic!("{step}: no event for {waiting:?}"));
                if seen(&p, &ev) {
                    waiting.retain(|f| !ev.paths.contains(f));
                }
            }
        };
        std::fs::write(at("src/deep/x.rs"), b"y").unwrap();
        hears("write", &["src/deep/x.rs"], Project::touched);
        std::fs::write(at("src/deep/new.rs"), b"y").unwrap();
        hears("create", &["src/deep/new.rs"], Project::concerns);
        std::fs::rename(at("src/app.rs"), at("src/moved.rs")).unwrap();
        hears("rename", &["src/app.rs", "src/moved.rs"], Project::concerns);
        std::fs::remove_file(at("src/deep/x.rs")).unwrap();
        hears("delete", &["src/deep/x.rs"], Project::concerns);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_head_and_packed_refs_replaced_by_a_rename_are_heard() {
        let git = std::env::temp_dir().join(format!("merl-watch-{}-git", std::process::id()));
        drop(std::fs::remove_dir_all(&git));
        std::fs::create_dir_all(git.join("refs")).unwrap();
        for f in ["HEAD", "packed-refs"] {
            std::fs::write(git.join(f), b"x").unwrap();
        }
        let git = git.canonicalize().unwrap();
        let r = Repo::new(&crate::git::GitDirs {
            worktree_head_dir: git.clone(),
            common_refs_dir: git.clone(),
        });
        let (mut w, rx) = watcher();
        r.watch(&mut w);
        std::thread::sleep(Duration::from_millis(300));
        for f in ["HEAD", "packed-refs", "HEAD", "packed-refs"] {
            let lock = git.join(format!("{f}.lock"));
            std::fs::write(&lock, b"y").unwrap();
            std::fs::rename(&lock, git.join(f)).unwrap();
            assert!(heard(&rx, Path::new(f), Duration::from_secs(5)), "{f}");
        }
        std::fs::remove_dir_all(&git).unwrap();
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn a_directory_deleted_and_made_again_is_watched_again() {
        let (dir, mut p) = project("rewatch");
        let (tx, rx) = std::sync::mpsc::channel();
        let mut watcher = notify::recommended_watcher(move |ev: notify::Result<notify::Event>| {
            if let Ok(ev) = ev {
                drop(tx.send(ev));
            }
        })
        .unwrap();
        let mut watched = HashSet::new();
        p.watch(&mut watcher, &mut watched);
        std::fs::remove_dir_all(dir.join("src/deep")).unwrap();
        std::fs::create_dir_all(dir.join("src/deep")).unwrap();
        std::thread::sleep(Duration::from_millis(300));
        let (tree, _) = tree::build(&dir, false);
        p.walked(&tree, Instant::now());
        p.watch(&mut watcher, &mut watched);
        while rx.try_recv().is_ok() {}
        std::fs::write(dir.join("src/deep/again.rs"), b"x").unwrap();
        let seen = std::iter::from_fn(|| rx.recv_timeout(Duration::from_secs(5)).ok())
            .any(|ev| ev.paths.iter().any(|f| f.ends_with("src/deep/again.rs")));
        assert!(seen, "no event from the directory that was made again");
        std::fs::write(dir.join("target/debug/new"), b"x").unwrap();
        let seen = std::iter::from_fn(|| rx.recv_timeout(Duration::from_millis(500)).ok())
            .any(|ev| ev.paths.iter().any(|f| f.starts_with(dir.join("target"))));
        assert!(!seen, "an ignored directory is not watched");
        let (mut t, _) = tree::build(&dir, false);
        t.reveal(Path::new("target"));
        t.expand();
        assert!(p.shown(&t));
        p.watch(&mut watcher, &mut watched);
        std::fs::write(dir.join("target/open"), b"x").unwrap();
        let seen = std::iter::from_fn(|| rx.recv_timeout(Duration::from_secs(5)).ok())
            .any(|ev| ev.paths.iter().any(|f| f.ends_with("target/open")));
        assert!(
            seen,
            "no event from the ignored directory the tree has open"
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
