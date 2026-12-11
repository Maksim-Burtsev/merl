use std::collections::{HashMap, HashSet};
use std::ffi::OsStr;
use std::fs::FileType;
use std::path::{Path, PathBuf};

use ignore::WalkBuilder;

pub struct Node {
    pub path: PathBuf,
    pub depth: usize,
    pub is_dir: bool,
    pub expanded: bool,
    pub ignored: bool,
}

impl Node {
    pub fn name(&self) -> String {
        self.path
            .file_name()
            .unwrap_or(self.path.as_os_str())
            .to_string_lossy()
            .into_owned()
    }
}

#[derive(Default)]
pub struct Tree {
    pub nodes: Vec<Node>,
    pub cursor: usize,
    expanded_but_not_walked: HashSet<PathBuf>,
    ignored_dirs_read_from: PathBuf,
    folded: HashSet<usize>,
    lift: Vec<usize>,
}

pub fn build(root: &Path, shallow: bool) -> (Tree, Vec<PathBuf>) {
    build_ordered(root, shallow, &Order::default())
}

#[expect(
    clippy::nonminimal_bool,
    reason = "each filter reads as a list of exclusions, `!a && !(b && c)`; De Morgan folds them into one negation"
)]
pub fn build_ordered(root: &Path, shallow: bool, order: &Order) -> (Tree, Vec<PathBuf>) {
    let walked: Vec<(PathBuf, bool)> = WalkBuilder::new(root)
        .hidden(false)
        .require_git(root.ancestors().any(|d| d.join(".git").exists()))
        .max_depth(shallow.then_some(1))
        .filter_entry(|e| !is_store(e.file_name()) && !(e.path_is_symlink() && e.path().is_dir()))
        .build()
        .filter_map(Result::ok)
        .filter(|e| listable(e.path(), e.file_type()))
        .filter_map(|e| {
            let rel = e.path().strip_prefix(root).ok()?.to_path_buf();
            let is_dir = e.file_type().is_some_and(|t| t.is_dir());
            (!rel.as_os_str().is_empty() && !(shallow && is_dir)).then_some((rel, is_dir))
        })
        .collect();
    let listed: HashSet<&Path> = walked.iter().map(|(p, _)| p.as_path()).collect();
    let dirs = walked.iter().filter(|(_, is_dir)| *is_dir);
    #[expect(
        clippy::needless_collect,
        reason = "`listed` borrows `walked`, which the next statement moves"
    )]
    let ignored: Vec<(PathBuf, bool)> = std::iter::once(Path::new(""))
        .chain(dirs.map(|(p, _)| p.as_path()))
        .flat_map(|dir| read_level(root, dir))
        .filter(|(p, is_dir)| !listed.contains(p.as_path()) && !(shallow && *is_dir))
        .collect();
    let mut nodes: Vec<Node> = walked
        .into_iter()
        .map(|(p, is_dir)| node(p, is_dir, false))
        .chain(ignored.into_iter().map(|(p, is_dir)| node(p, is_dir, true)))
        .collect();
    nodes.sort_by_cached_key(|n| sort_key(&n.path, n.is_dir, &Order::default()));

    let files = nodes
        .iter()
        .filter(|n| !n.is_dir && !n.ignored)
        .map(|n| n.path.clone())
        .collect();
    if !order.0.is_empty() {
        nodes.sort_by_cached_key(|n| sort_key(&n.path, n.is_dir, order));
    }
    let tree = Tree {
        nodes,
        ignored_dirs_read_from: root.to_path_buf(),
        ..Tree::default()
    };
    (tree, files)
}

pub fn is_store(name: &OsStr) -> bool {
    matches!(name.to_str(), Some(".git" | ".hg" | ".svn"))
}

pub fn listable(path: &Path, kind: Option<FileType>) -> bool {
    let plain = |t: FileType| t.is_dir() || t.is_file();
    kind.is_some_and(plain)
        || match std::fs::metadata(path) {
            Ok(m) => plain(m.file_type()),
            Err(_) => kind.is_some_and(|t| t.is_symlink()),
        }
}

fn read_level(root: &Path, dir: &Path) -> Vec<(PathBuf, bool)> {
    let Ok(read) = std::fs::read_dir(root.join(dir)) else {
        return Vec::new();
    };
    read.flatten()
        .filter(|e| !is_store(&e.file_name()))
        .filter(|e| listable(&e.path(), e.file_type().ok()))
        .map(|e| {
            let is_dir = e
                .file_type()
                .is_ok_and(|t| t.is_dir() || t.is_symlink() && e.path().is_dir());
            (dir.join(e.file_name()), is_dir)
        })
        .collect()
}

fn node(path: PathBuf, is_dir: bool, ignored: bool) -> Node {
    Node {
        depth: path.components().count() - 1,
        path,
        is_dir,
        expanded: false,
        ignored,
    }
}

#[cfg(test)]
pub fn from_files(files: &[PathBuf]) -> Tree {
    from_files_in(files, &Order::default())
}

pub fn from_listing(files: &[PathBuf]) -> Tree {
    from_files_in(files, &Order::of(files))
}

fn from_files_in(files: &[PathBuf], order: &Order) -> Tree {
    let mut entries: Vec<(PathBuf, bool)> = files.iter().map(|p| (p.clone(), false)).collect();
    for f in files {
        for dir in f.ancestors().skip(1) {
            if !dir.as_os_str().is_empty() && !entries.iter().any(|(p, _)| p == dir) {
                entries.push((dir.to_path_buf(), true));
            }
        }
    }
    entries.sort_by_cached_key(|(p, is_dir)| sort_key(p, *is_dir, order));
    let nodes = entries
        .into_iter()
        .map(|(p, is_dir)| Node {
            expanded: true,
            ..node(p, is_dir, false)
        })
        .collect();
    Tree {
        nodes,
        ..Tree::default()
    }
}

pub(crate) fn sort_key(path: &Path, is_dir: bool, order: &Order) -> Vec<(usize, u8, String)> {
    let last = path.components().count() - 1;
    let mut prefix = PathBuf::new();
    path.components()
        .enumerate()
        .map(|(i, c)| {
            prefix.push(c);
            let rank = u8::from(i == last && !is_dir);
            (
                order.at(&prefix),
                rank,
                c.as_os_str().to_string_lossy().to_lowercase(),
            )
        })
        .collect()
}

#[derive(Default)]
pub struct Order(HashMap<PathBuf, usize>);

pub fn orders_on() -> bool {
    !std::env::var("MERL_ORDER").is_ok_and(|v| v == "off")
}

impl Order {
    pub fn read(file: &Path, under: &Path) -> Self {
        let text = std::fs::read_to_string(file).unwrap_or_default();
        Self::of(order_lines(&text).filter_map(|(_, p)| p.strip_prefix(under).ok()))
    }

    pub fn of<P: AsRef<Path>>(paths: impl IntoIterator<Item = P>) -> Self {
        let mut at = HashMap::new();
        for (i, path) in paths.into_iter().enumerate() {
            for a in path
                .as_ref()
                .ancestors()
                .filter(|a| !a.as_os_str().is_empty())
            {
                at.entry(a.to_path_buf()).or_insert(i);
            }
        }
        Self(at)
    }

    fn at(&self, path: &Path) -> usize {
        self.0.get(path).copied().unwrap_or(usize::MAX)
    }
}

pub fn skipped_in(file: &Path) -> HashSet<PathBuf> {
    let text = std::fs::read_to_string(file).unwrap_or_default();
    order_lines(&text)
        .filter(|&(skip, _)| skip)
        .map(|(_, p)| p.to_path_buf())
        .collect()
}

pub fn order_commit(file: &Path) -> Option<String> {
    let text = std::fs::read_to_string(file).ok()?;
    let sha = (text.lines()).find_map(|l| l.trim().strip_prefix("# commit "))?;
    let sha = sha.trim();
    (!sha.is_empty() && sha.bytes().all(|b| b.is_ascii_hexdigit())).then(|| sha.to_owned())
}

fn order_lines(text: &str) -> impl Iterator<Item = (bool, &Path)> {
    text.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(|l| match l.strip_prefix("skip ") {
            Some(path) => (true, path.trim()),
            None => (false, l),
        })
        .map(|(skip, l)| (skip, Path::new(l.trim_start_matches("./"))))
}

#[derive(Clone)]
pub struct OrderFile {
    pub file: PathBuf,
    pub under: PathBuf,
}

impl OrderFile {
    pub fn read(&self) -> Order {
        Order::read(&self.file, &self.under)
    }
}

impl Tree {
    pub fn refresh(&mut self, mut fresh: Self) {
        let mut expanded = std::mem::take(&mut self.expanded_but_not_walked);
        let open = self.nodes.iter().filter(|n| n.expanded);
        expanded.extend(open.map(|n| n.path.clone()));
        let known: HashSet<&Path> = self.nodes.iter().map(|n| n.path.as_path()).collect();
        for n in &mut fresh.nodes {
            n.expanded = expanded.remove(&n.path) || n.expanded && !known.contains(&*n.path);
        }
        fresh.expanded_but_not_walked = expanded;
        fresh.sync_ignored();
        let index: HashMap<&Path, usize> = fresh
            .nodes
            .iter()
            .enumerate()
            .map(|(i, n)| (n.path.as_path(), i))
            .collect();
        let vis = self.visible();
        let at = vis.iter().position(|&i| i == self.cursor).unwrap_or(0);
        let (above, below) = vis.split_at(at.min(vis.len()));
        let cursor = below
            .iter()
            .chain(above.iter().rev())
            .find_map(|&i| index.get(self.nodes[i].path.as_path()).copied())
            .unwrap_or(0);
        fresh.cursor = cursor;
        let folded: HashSet<&Path> = self
            .folded
            .iter()
            .map(|&i| self.nodes[i].path.as_path())
            .collect();
        fresh.folded = (fresh.nodes.iter().enumerate())
            .filter(|(_, n)| folded.contains(n.path.as_path()))
            .map(|(i, _)| i)
            .collect();
        *self = fresh;
    }

    fn sync_ignored(&mut self) {
        let len = self.nodes.len();
        let mut i = 0;
        while let Some(n) = self.nodes.get(i) {
            if !(n.ignored && n.is_dir) {
                i += 1;
                continue;
            }
            let below = self.nodes[i + 1..]
                .iter()
                .take_while(|c| c.depth > n.depth)
                .count();
            if !n.expanded && below > 0 {
                let open = self
                    .nodes
                    .drain(i + 1..i + 1 + below)
                    .filter(|c| c.expanded);
                self.expanded_but_not_walked.extend(open.map(|c| c.path));
            } else if n.expanded && below == 0 {
                let mut level: Vec<Node> = read_level(&self.ignored_dirs_read_from, &n.path)
                    .into_iter()
                    .map(|(p, is_dir)| Node {
                        expanded: self.expanded_but_not_walked.remove(&p),
                        ..node(p, is_dir, true)
                    })
                    .collect();
                level.sort_by_cached_key(|c| sort_key(&c.path, c.is_dir, &Order::default()));
                self.nodes.splice((i + 1)..=i, level);
            }
            i += 1;
        }
        if self.nodes.len() != len {
            self.folded.clear();
        }
    }

    pub fn dirs(&self) -> HashSet<PathBuf> {
        let dirs = self.nodes.iter().filter(|n| n.is_dir && !n.ignored);
        dirs.map(|n| n.path.clone()).collect()
    }

    pub fn open_ignored(&self) -> HashSet<PathBuf> {
        let open = self
            .nodes
            .iter()
            .filter(|n| n.ignored && n.is_dir && n.expanded);
        open.map(|n| n.path.clone()).collect()
    }

    pub fn ignored_files(&self) -> Vec<PathBuf> {
        let dirs = self.dirs();
        let walked = |p: &Path| p.as_os_str().is_empty() || dirs.contains(p);
        let files = self.nodes.iter().filter(|n| n.ignored && !n.is_dir);
        let files = files.filter(|n| n.path.parent().is_some_and(walked));
        files.map(|n| n.path.clone()).collect()
    }

    pub fn visible(&self) -> Vec<usize> {
        let mut out = Vec::new();
        let mut hidden_below = usize::MAX;
        for (i, n) in self.nodes.iter().enumerate() {
            if n.depth > hidden_below {
                continue;
            }
            hidden_below = usize::MAX;
            if !self.folded.contains(&i) {
                out.push(i);
            }
            if n.is_dir && !n.expanded {
                hidden_below = n.depth;
            }
        }
        out
    }

    pub fn fold(&mut self, lacks: impl Fn(&Node, usize) -> usize) {
        self.folded.clear();
        self.lift = vec![0; self.nodes.len()];
        let mut chains = Vec::new();
        let mut top = 0;
        while top < self.nodes.len() {
            let mut head = top;
            while self.only_dir_child(head) {
                head += 1;
            }
            if head > top {
                chains.push((top, head));
            }
            top = head + 1;
        }
        for (top, head) in chains.into_iter().rev() {
            let end = self.end(head);
            let shown_below = if self.nodes[head].expanded {
                usize::MAX
            } else {
                self.nodes[head].depth + 1
            };
            let mut hidden_below = usize::MAX;
            let mut lack = 0;
            for j in head + 1..end {
                let n = &self.nodes[j];
                if n.depth > hidden_below || n.depth > shown_below {
                    continue;
                }
                hidden_below = usize::MAX;
                if n.is_dir && !n.expanded {
                    hidden_below = n.depth;
                }
                lack = lack.max(lacks(n, n.depth - self.lift[j]));
            }
            let levels = lack.div_ceil(2).min(head - top);
            self.folded.extend(head - levels..head);
            for lift in &mut self.lift[head..end] {
                *lift += levels;
            }
        }
    }

    pub fn shown(&self) -> usize {
        let mut i = self.cursor;
        while self.folded.contains(&i) {
            i += 1;
        }
        i
    }

    pub fn settle(&mut self) {
        self.cursor = self.shown();
    }

    pub fn drawn_depth(&self, i: usize) -> usize {
        self.nodes[i].depth - self.lift.get(i).copied().unwrap_or(0)
    }

    pub fn row_name(&self, i: usize) -> String {
        let parts: Vec<String> = self.nodes[self.row_nodes(i)]
            .iter()
            .map(Node::name)
            .collect();
        parts.join("/")
    }

    pub fn row_nodes(&self, i: usize) -> std::ops::RangeInclusive<usize> {
        let joined = (0..i).rev().take_while(|j| self.folded.contains(j)).count();
        i - joined..=i
    }

    fn only_dir_child(&self, i: usize) -> bool {
        let n = &self.nodes[i];
        let child = self.nodes.get(i + 1);
        n.is_dir
            && !n.ignored
            && n.expanded
            && child.is_some_and(|c| c.is_dir && !c.ignored && c.depth == n.depth + 1)
            && self.end(i + 1) == self.end(i)
    }

    fn end(&self, i: usize) -> usize {
        let depth = self.nodes[i].depth;
        let below = self.nodes[i + 1..].iter().position(|n| n.depth <= depth);
        below.map_or(self.nodes.len(), |b| i + 1 + b)
    }

    fn parent(&self, i: usize) -> Option<usize> {
        let depth = self.nodes[i].depth;
        self.nodes[..i].iter().rposition(|n| n.depth + 1 == depth)
    }

    pub fn selected(&self) -> Option<&Node> {
        self.nodes.get(self.cursor)
    }

    pub fn move_by(&mut self, delta: isize) {
        let vis = self.visible();
        let Some(at) = vis.iter().position(|&i| i == self.cursor) else {
            self.cursor = vis.first().copied().unwrap_or(0);
            return;
        };
        let next = at.saturating_add_signed(delta).min(vis.len() - 1);
        self.cursor = vis[next];
    }

    pub fn up(&mut self) {
        self.move_by(-1);
    }

    pub fn down(&mut self) {
        self.move_by(1);
    }

    pub fn toggle(&mut self) {
        if let Some(n) = self.nodes.get_mut(self.cursor)
            && n.is_dir
        {
            n.expanded = !n.expanded;
        }
        self.sync_ignored();
    }

    pub fn expand(&mut self) {
        if let Some(n) = self.nodes.get_mut(self.cursor)
            && n.is_dir
        {
            n.expanded = true;
        }
        self.sync_ignored();
    }

    pub fn collapse(&mut self) {
        match self.nodes.get_mut(self.cursor) {
            Some(n) if n.is_dir && n.expanded => {
                n.expanded = false;
                self.sync_ignored();
            }
            Some(_) => {
                while let Some(p) = self.parent(self.cursor) {
                    self.cursor = p;
                    if !self.folded.contains(&p) {
                        break;
                    }
                }
            }
            None => {}
        }
    }

    pub fn reveal(&mut self, rel: &Path) {
        let Some(at) = self.nodes.iter().position(|n| n.path == rel) else {
            return;
        };
        for n in &mut self.nodes[..at] {
            if n.is_dir && rel.starts_with(&n.path) {
                n.expanded = true;
            }
        }
        self.cursor = at;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture(tag: &str) -> Tree {
        let dir = std::env::temp_dir().join(format!("merl-tree-{}-{tag}", std::process::id()));
        drop(std::fs::remove_dir_all(&dir));
        std::fs::create_dir_all(dir.join("src/deep")).unwrap();
        for f in ["Zed.toml", "aaa.rs", "src/app.rs", "src/deep/x.rs"] {
            std::fs::write(dir.join(f), b"x").unwrap();
        }
        let (tree, files) = build(&dir, false);
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(
            tree.nodes.iter().map(Node::name).collect::<Vec<_>>(),
            ["src", "deep", "x.rs", "app.rs", "aaa.rs", "Zed.toml"],
            "directories first, then files, both case-insensitive"
        );
        assert_eq!(
            files,
            [
                PathBuf::from("src/deep/x.rs"),
                PathBuf::from("src/app.rs"),
                PathBuf::from("aaa.rs"),
                PathBuf::from("Zed.toml"),
            ]
        );
        tree
    }

    fn project(tag: &str, files: &[&str]) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("merl-live-{}-{tag}", std::process::id()));
        drop(std::fs::remove_dir_all(&dir));
        for f in files {
            std::fs::create_dir_all(dir.join(f).parent().unwrap()).unwrap();
            std::fs::write(dir.join(f), b"x").unwrap();
        }
        dir
    }

    fn rows(t: &Tree) -> Vec<String> {
        let vis = t.visible();
        vis.iter()
            .map(|&i| t.nodes[i].path.to_string_lossy().into_owned())
            .collect()
    }

    #[test]
    fn refresh_keeps_the_cursor_entry_and_the_expanded_directories() {
        let dir = project(
            "keep",
            &["api/a.py", "services/deep/x.py", "services/user.py", "z.py"],
        );
        let (mut t, _) = build(&dir, false);
        t.reveal(Path::new("services/user.py"));
        assert_eq!(
            rows(&t),
            [
                "api",
                "services",
                "services/deep",
                "services/user.py",
                "z.py"
            ]
        );

        for f in ["aaa/new.py", "services/billing.py", "services/deep/y.py"] {
            std::fs::create_dir_all(dir.join(f).parent().unwrap()).unwrap();
            std::fs::write(dir.join(f), b"x").unwrap();
        }
        std::fs::remove_file(dir.join("z.py")).unwrap();
        let (fresh, files) = build(&dir, false);
        t.refresh(fresh);
        assert_eq!(t.selected().unwrap().path, Path::new("services/user.py"));
        assert_eq!(
            rows(&t),
            [
                "aaa",
                "api",
                "services",
                "services/deep",
                "services/billing.py",
                "services/user.py"
            ],
            "`services` stays expanded, `api` and `services/deep` collapsed, `aaa` arrives collapsed"
        );
        assert!(files.contains(&"services/deep/y.py".into()) && !files.contains(&"z.py".into()));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn refresh_moves_the_cursor_off_a_deleted_entry_to_its_neighbour() {
        let dir = project("gone", &["a.py", "b.py", "c.py", "lib/x.py"]);
        let (mut t, _) = build(&dir, false);
        for (delete, from, to) in [
            ("b.py", "b.py", "c.py"),
            ("c.py", "c.py", "a.py"),
            ("lib", "lib/x.py", "a.py"),
        ] {
            t.reveal(Path::new(from));
            drop(std::fs::remove_file(dir.join(delete)));
            drop(std::fs::remove_dir_all(dir.join(delete)));
            t.refresh(build(&dir, false).0);
            assert_eq!(t.selected().unwrap().path, Path::new(to), "{delete}");
        }
        std::fs::remove_file(dir.join("a.py")).unwrap();
        t.refresh(build(&dir, false).0);
        assert!(t.selected().is_none() && t.nodes.is_empty());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_directory_that_one_walk_missed_comes_back_expanded() {
        let dir = project("away", &["gen/deep/x.py", "gen/y.py", "z.py"]);
        let (mut t, _) = build(&dir, false);
        t.reveal(Path::new("gen/deep/x.py"));
        let before = rows(&t);
        std::fs::rename(dir.join("gen"), dir.with_extension("aside")).unwrap();
        t.refresh(build(&dir, false).0);
        assert_eq!(
            rows(&t),
            ["z.py"],
            "`git stash -u`, a walk, `git stash pop`, a walk"
        );
        std::fs::rename(dir.with_extension("aside"), dir.join("gen")).unwrap();
        t.refresh(build(&dir, false).0);
        assert_eq!(rows(&t), before);
        t.reveal(Path::new("gen"));
        t.collapse();
        t.refresh(build(&dir, false).0);
        assert_eq!(
            rows(&t),
            ["gen", "z.py"],
            "collapsed by hand after that, it stays collapsed"
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn refresh_respects_gitignore_and_picks_up_a_changed_one() {
        let dir = project(
            "ignore",
            &[".gitignore", "a.py", "node_modules/pkg/index.js"],
        );
        std::fs::write(dir.join(".gitignore"), "node_modules/\n").unwrap();
        let (mut t, files) = build(&dir, false);
        assert_eq!(files, [PathBuf::from(".gitignore"), "a.py".into()]);
        assert!(t.dirs().is_empty(), "an ignored directory is not watched");

        std::fs::create_dir_all(dir.join("target/debug")).unwrap();
        std::fs::write(dir.join("target/debug/merl"), b"x").unwrap();
        std::fs::write(dir.join(".gitignore"), "target/\n").unwrap();
        let (fresh, files) = build(&dir, false);
        t.refresh(fresh);
        assert_eq!(
            files,
            [
                PathBuf::from("node_modules/pkg/index.js"),
                ".gitignore".into(),
                "a.py".into()
            ]
        );
        assert_eq!(t.dirs().len(), 2, "node_modules and node_modules/pkg");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_gitignore_above_the_repository_is_read_only_outside_one() {
        let home = project(
            "above",
            &[
                ".gitignore",
                "proj/main.py",
                "proj/src/a.py",
                "proj/README.md",
            ],
        );
        std::fs::write(home.join(".gitignore"), "src/\n*.md\n").unwrap();
        let proj = home.join("proj");
        assert_eq!(
            build(&proj, false).1,
            [PathBuf::from("main.py")],
            "a folder outside git keeps the rules of the folders above it"
        );
        std::fs::create_dir(proj.join(".git")).unwrap();
        assert_eq!(
            build(&proj, false).1,
            [
                PathBuf::from("src/a.py"),
                "main.py".into(),
                "README.md".into()
            ],
            "git reads no .gitignore above the repository"
        );
        assert_eq!(
            build(&proj.join("src"), false).1,
            [PathBuf::from("a.py")],
            "nor when merl opens a folder inside it"
        );
        std::fs::remove_dir_all(&home).unwrap();
    }

    #[test]
    fn the_project_order_moves_the_rows_and_leaves_the_file_list_alone() {
        let dir = std::env::temp_dir().join(format!("merl-tree-order-{}", std::process::id()));
        drop(std::fs::remove_dir_all(&dir));
        for f in ["sub/a.rs", "sub/b.rs", "sub/z/c.rs", "top.rs"] {
            std::fs::create_dir_all(dir.join(f).parent().unwrap()).unwrap();
            std::fs::write(dir.join(f), "").unwrap();
        }
        let file = dir.join("order");
        std::fs::write(&file, "# notes\ntop.rs\n./sub/b.rs\nsub/z/c.rs\n").unwrap();
        let order = OrderFile {
            file,
            under: PathBuf::from("sub"),
        }
        .read();
        let (t, files) = build_ordered(&dir.join("sub"), false, &order);
        let rows: Vec<_> = t
            .nodes
            .iter()
            .map(|n| n.path.display().to_string())
            .collect();
        assert_eq!(rows, ["b.rs", "z", "z/c.rs", "a.rs"]);
        assert_eq!(files, build(&dir.join("sub"), false).1);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_listing_keeps_its_order_and_the_tree_its_shape() {
        let listed =
            ["src/b/y.rs", "README", "src/a.rs", "tests/t.rs", "src/c.rs"].map(PathBuf::from);
        let t = from_listing(&listed);
        let rows: Vec<_> = t
            .visible()
            .iter()
            .map(|&i| t.nodes[i].path.to_str().unwrap())
            .collect();
        assert_eq!(
            rows,
            [
                "src",
                "src/b",
                "src/b/y.rs",
                "src/a.rs",
                "src/c.rs",
                "README",
                "tests",
                "tests/t.rs"
            ]
        );
        let order = Order::of(["b/y.rs", "a.rs"]);
        let mut paths = ["c.rs", "a.rs", "b", "b/y.rs", "b/x.rs"].map(PathBuf::from);
        paths.sort_by_cached_key(|p| sort_key(p, p.extension().is_none(), &order));
        assert_eq!(
            paths.clone().map(|p| p.display().to_string()),
            ["b", "b/y.rs", "b/x.rs", "a.rs", "c.rs"]
        );
        let mut plain = paths.clone();
        plain.sort_by_cached_key(|p| sort_key(p, p.extension().is_none(), &Order::default()));
        assert_eq!(
            plain.map(|p| p.display().to_string()),
            ["b", "b/x.rs", "b/y.rs", "a.rs", "c.rs"]
        );
    }

    #[test]
    fn from_files_adds_the_directories_above_them_expanded() {
        let t = from_files(&["src/b/y.rs".into(), "README".into(), "src/a.rs".into()]);
        let rows: Vec<_> = t
            .visible()
            .iter()
            .map(|&i| (t.nodes[i].depth, t.nodes[i].path.to_str().unwrap()))
            .collect();
        assert_eq!(
            rows,
            vec![
                (0, "src"),
                (1, "src/b"),
                (2, "src/b/y.rs"),
                (1, "src/a.rs"),
                (0, "README")
            ]
        );
    }

    #[test]
    fn collapsed_by_default_and_toggles() {
        let mut t = fixture("toggle");
        assert_eq!(t.visible().len(), 3, "only the root level shows");
        t.toggle();
        assert_eq!(
            t.visible()
                .iter()
                .map(|&i| t.nodes[i].name())
                .collect::<Vec<_>>(),
            ["src", "deep", "app.rs", "aaa.rs", "Zed.toml"]
        );
        t.down();
        assert_eq!(t.selected().unwrap().name(), "deep");
        t.collapse();
        assert_eq!(t.selected().unwrap().name(), "src");
        t.collapse();
        assert_eq!(t.visible().len(), 3);
    }

    #[test]
    fn reveal_expands_ancestors() {
        let mut t = fixture("reveal");
        t.reveal(Path::new("src/deep/x.rs"));
        assert_eq!(t.selected().unwrap().name(), "x.rs");
        assert_eq!(t.visible().len(), 6);
        for _ in 0..10 {
            t.down();
        }
        assert_eq!(t.selected().unwrap().name(), "Zed.toml");
    }

    #[test]
    #[cfg(unix)]
    fn a_fifo_is_neither_a_row_nor_in_the_list() {
        let dir = project("fifo", &["a.py", "src/b.py", "build/out.txt"]);
        std::fs::write(dir.join(".gitignore"), "build/\n*.sock\n").unwrap();
        for f in ["pipe", "src/pipe", "srv.sock", "build/b.sock"] {
            let mkfifo = std::process::Command::new("mkfifo")
                .arg(dir.join(f))
                .status();
            assert!(mkfifo.unwrap().success(), "{f}");
        }
        std::os::unix::fs::symlink("a.py", dir.join("link.py")).unwrap();
        std::os::unix::fs::symlink("pipe", dir.join("link.pipe")).unwrap();
        std::os::unix::fs::symlink("missing.py", dir.join("gone.py")).unwrap();
        let (mut t, files) = build(&dir, false);
        assert_eq!(
            files,
            [
                PathBuf::from("src/b.py"),
                ".gitignore".into(),
                "a.py".into(),
                "gone.py".into(),
                "link.py".into()
            ],
            "a link that leads nowhere stays a row, as it was before FIFOs were left out"
        );
        assert_eq!(t.ignored_files(), [] as [PathBuf; 0]);
        t.reveal(Path::new("build"));
        t.expand();
        t.reveal(Path::new("src"));
        t.expand();
        assert_eq!(
            rows(&t),
            [
                "build",
                "build/out.txt",
                "src",
                "src/b.py",
                ".gitignore",
                "a.py",
                "gone.py",
                "link.py"
            ]
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn dotfiles_are_walked_but_git_and_ignored_files_are_not() {
        let dir = std::env::temp_dir().join(format!("merl-tree-{}-dot", std::process::id()));
        drop(std::fs::remove_dir_all(&dir));
        for d in [".git", ".hg", ".svn", ".github/workflows", ".cache"] {
            std::fs::create_dir_all(dir.join(d)).unwrap();
        }
        for (f, text) in [
            (".git/HEAD", "ref: refs/heads/master"),
            (".hg/requires", "store"),
            (".svn/wc.db", "x"),
            (".github/workflows/ci.yml", "on: push"),
            (".env", "PORT=1"),
            (".gitignore", ".cache/"),
            (".cache/blob", "x"),
        ] {
            std::fs::write(dir.join(f), text).unwrap();
        }
        let (t, files) = build(&dir, false);
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(
            files,
            [
                PathBuf::from(".github/workflows/ci.yml"),
                PathBuf::from(".env"),
                PathBuf::from(".gitignore"),
            ]
        );
        let row = |n: &Node| (n.path.to_str().unwrap().to_owned(), n.ignored);
        assert_eq!(
            t.nodes.iter().map(row).collect::<Vec<_>>(),
            [
                (".cache".into(), true),
                (".github".into(), false),
                (".github/workflows".into(), false),
                (".github/workflows/ci.yml".into(), false),
                (".env".into(), false),
                (".gitignore".into(), false),
            ],
            "the ignored `.cache/` is a row, and nothing below it; the stores are not"
        );
    }

    #[test]
    fn an_ignored_directory_is_read_when_expanded_and_stays_read_across_walks() {
        let dir = project(
            "ignored",
            &[
                ".gitignore",
                ".env",
                "a.py",
                "src/local.yml",
                "node_modules/b.js",
                "node_modules/pkg/index.js",
                "node_modules/pkg/lib/x.js",
            ],
        );
        std::fs::write(dir.join(".gitignore"), "node_modules/\n.env\nlocal.yml\n").unwrap();
        let (mut t, files) = build(&dir, false);
        assert_eq!(files, [PathBuf::from(".gitignore"), "a.py".into()]);
        assert_eq!(
            rows(&t),
            ["node_modules", "src", ".env", ".gitignore", "a.py"]
        );
        assert_eq!(t.dirs(), HashSet::from([PathBuf::from("src")]));
        assert_eq!(
            t.ignored_files(),
            [PathBuf::from("src/local.yml"), ".env".into()]
        );

        t.reveal(Path::new("node_modules"));
        t.expand();
        t.down();
        t.toggle();
        assert_eq!(t.selected().unwrap().path, Path::new("node_modules/pkg"));
        assert_eq!(
            rows(&t)[..5],
            [
                "node_modules",
                "node_modules/pkg",
                "node_modules/pkg/lib",
                "node_modules/pkg/index.js",
                "node_modules/b.js",
            ]
        );
        assert!(
            t.nodes
                .iter()
                .filter(|n| n.path.starts_with("node_modules"))
                .all(|n| n.ignored)
        );
        t.down();
        t.expand();
        t.down();
        assert_eq!(
            t.selected().unwrap().path,
            Path::new("node_modules/pkg/lib/x.js")
        );

        std::fs::write(dir.join("c.py"), b"x").unwrap();
        let before = rows(&t);
        t.refresh(build(&dir, false).0);
        assert_eq!(
            t.selected().unwrap().path,
            Path::new("node_modules/pkg/lib/x.js"),
            "a walk does not go into `node_modules/`; what was open is read again, and the cursor keeps its row. What an ignored directory holds is not for `o`"
        );
        assert_eq!(rows(&t)[..before.len()], before[..]);
        assert_eq!(rows(&t).last().unwrap(), "c.py");
        assert_eq!(
            t.ignored_files(),
            [PathBuf::from("src/local.yml"), ".env".into()]
        );

        t.reveal(Path::new("node_modules"));
        t.collapse();
        assert_eq!(
            rows(&t),
            ["node_modules", "src", ".env", ".gitignore", "a.py", "c.py"],
            "collapsed, it forgets its rows; expanded again, it reads the disk as it is now, and what was open inside it opens again"
        );
        assert_eq!(
            t.nodes.len(),
            7,
            "`src/local.yml` below the collapsed `src`"
        );
        std::fs::write(dir.join("node_modules/pkg/new.js"), b"x").unwrap();
        t.expand();
        assert_eq!(
            rows(&t)[..6],
            [
                "node_modules",
                "node_modules/pkg",
                "node_modules/pkg/lib",
                "node_modules/pkg/lib/x.js",
                "node_modules/pkg/index.js",
                "node_modules/pkg/new.js",
            ]
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn a_link_to_a_directory_is_a_directory_the_walk_does_not_follow() {
        let dir = project("dirlink", &["docs/a.md", "z.py"]);
        std::os::unix::fs::symlink("docs", dir.join("alink")).unwrap();
        std::os::unix::fs::symlink("..", dir.join("docs/up")).unwrap();
        let (mut t, files) = build(&dir, false);
        assert_eq!(files, [PathBuf::from("docs/a.md"), "z.py".into()]);
        assert_eq!(rows(&t), ["alink", "docs", "z.py"]);
        t.reveal(Path::new("alink"));
        t.toggle();
        assert_eq!(
            rows(&t),
            ["alink", "alink/up", "alink/a.md", "docs", "z.py"]
        );
        t.down();
        t.toggle();
        assert_eq!(
            rows(&t)[..5],
            [
                "alink",
                "alink/up",
                "alink/up/alink",
                "alink/up/docs",
                "alink/up/z.py"
            ],
            "the link back up is a directory too, read one level when it is opened, not before"
        );
        assert_eq!(t.dirs(), HashSet::from([PathBuf::from("docs")]));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    fn narrow(width: usize) -> impl Fn(&Node, usize) -> usize {
        move |n, depth| (2 * depth + 2 + n.name().len().min(12)).saturating_sub(width)
    }

    fn drawn(t: &Tree) -> Vec<String> {
        let vis = t.visible();
        let row = |&i: &usize| format!("{}{}", "  ".repeat(t.drawn_depth(i)), t.row_name(i));
        vis.iter().map(row).collect()
    }

    #[test]
    fn a_one_child_chain_keeps_its_rows_while_the_names_below_fit() {
        let mut t = from_files(&["a/b/c/d/x.rs".into(), "a/b/c/d/y.rs".into()]);
        t.fold(narrow(14));
        assert_eq!(
            drawn(&t),
            [
                "a",
                "  b",
                "    c",
                "      d",
                "        x.rs",
                "        y.rs"
            ]
        );
    }

    #[test]
    fn the_lowest_directories_of_a_chain_share_a_row_as_few_as_give_the_names_room() {
        let mut t = from_files(&["a/b/c/d/x.rs".into(), "a/b/c/d/y.rs".into()]);
        t.fold(narrow(10));
        assert_eq!(drawn(&t), ["a", "  b/c/d", "    x.rs", "    y.rs"]);
        t.fold(narrow(0));
        assert_eq!(drawn(&t), ["a/b/c/d", "  x.rs", "  y.rs"]);
    }

    #[test]
    fn left_and_right_work_on_a_shared_row() {
        let mut t = from_files(&["a/b/c/d/x.rs".into(), "a/b/c/d/y.rs".into()]);
        t.fold(narrow(10));
        t.down();
        assert_eq!(t.selected().unwrap().path, Path::new("a/b/c/d"));
        t.collapse();
        t.fold(narrow(10));
        assert_eq!(drawn(&t), ["a", "  b/c/d"]);
        t.collapse();
        assert_eq!(t.selected().unwrap().path, Path::new("a"));
        t.down();
        t.expand();
        t.fold(narrow(10));
        assert_eq!(drawn(&t), ["a", "  b/c/d", "    x.rs", "    y.rs"]);
        t.down();
        t.collapse();
        assert_eq!(t.selected().unwrap().path, Path::new("a/b/c/d"));
    }

    #[test]
    fn collapsing_a_high_directory_of_a_chain_leaves_the_rows_above_it_alone() {
        let mut t = from_files(&["a/b/c/d/e/x.rs".into(), "a/b/c/d/e/y.rs".into()]);
        t.fold(narrow(12));
        assert_eq!(
            drawn(&t),
            ["a", "  b", "    c/d/e", "      x.rs", "      y.rs"]
        );
        t.down();
        t.collapse();
        t.fold(narrow(12));
        assert_eq!(drawn(&t), ["a", "  b"]);
        t.expand();
        t.fold(narrow(12));
        assert_eq!(
            drawn(&t),
            ["a", "  b", "    c/d/e", "      x.rs", "      y.rs"]
        );
    }

    #[test]
    fn an_odd_lack_folds_one_more_level() {
        let mut t = from_files(&["a/b/c/d/x.rs".into()]);
        t.fold(narrow(11));
        assert_eq!(drawn(&t), ["a", "  b/c/d", "    x.rs"]);
    }

    #[test]
    fn a_lower_chain_folds_before_the_one_above_it() {
        let mut t = from_files(&["a/b/c/d/e/x.rs".into(), "a/b/z.rs".into()]);
        t.fold(narrow(14));
        assert_eq!(
            drawn(&t),
            ["a", "  b", "    c", "      d/e", "        x.rs", "    z.rs"]
        );
    }

    #[test]
    fn a_refresh_keeps_the_rows_folded_until_the_next_draw() {
        let dir = project("refold", &["a/b/c/d/x.rs", "z.rs"]);
        let (mut t, _) = build(&dir, false);
        t.reveal(Path::new("a/b/c/d/x.rs"));
        t.fold(narrow(10));
        let before = drawn(&t);
        t.refresh(build(&dir, false).0);
        assert_eq!(t.visible().len(), before.len());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_directory_with_two_children_ends_the_chain_and_its_children_never_fold() {
        let mut t = from_files(&["a/b/c/e/x.rs".into(), "a/b/d/f/y.rs".into()]);
        t.fold(narrow(0));
        assert_eq!(drawn(&t), ["a/b", "  c/e", "    x.rs", "  d/f", "    y.rs"]);
    }

    #[test]
    fn a_fold_shows_the_cursor_on_its_row_and_a_key_settles_it_there() {
        let mut t = from_files(&["a/b/c/d/x.rs".into()]);
        t.fold(narrow(0));
        assert_eq!(t.nodes[t.shown()].path, Path::new("a/b/c/d"));
        assert_eq!(t.selected().unwrap().path, Path::new("a"));
        t.settle();
        assert_eq!(t.selected().unwrap().path, Path::new("a/b/c/d"));
    }

    #[test]
    fn an_ignored_directory_stays_a_row_of_its_own() {
        let dir = project("chain", &[".gitignore", "a/b/gen/deep/x.py"]);
        std::fs::write(dir.join(".gitignore"), "gen/\n").unwrap();
        let (mut t, _) = build(&dir, false);
        t.reveal(Path::new("a/b/gen"));
        t.expand();
        t.down();
        t.expand();
        t.fold(narrow(0));
        assert_eq!(
            drawn(&t),
            ["a/b", "  gen", "    deep", "      x.py", ".gitignore"]
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_shallow_walk_lists_the_root_files_alone() {
        let dir = project("shallow", &[".gitignore", "a.py", "x.log", "src/b.py"]);
        std::fs::write(dir.join(".gitignore"), "*.log\n").unwrap();
        let (t, files) = build(&dir, true);
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(files, [PathBuf::from(".gitignore"), "a.py".into()]);
        let row = |n: &Node| (n.path.to_str().unwrap().to_owned(), n.ignored);
        assert_eq!(
            t.nodes.iter().map(row).collect::<Vec<_>>(),
            [
                (".gitignore".into(), false),
                ("a.py".into(), false),
                ("x.log".into(), true),
            ],
            "no directory: it would open onto nothing"
        );
    }

    #[test]
    fn a_directory_new_to_a_refresh_comes_as_the_fresh_tree_has_it() {
        let mut t = from_files(&["a/x.rs".into()]);
        t.refresh(from_files(&["a/x.rs".into(), "b/y.rs".into()]));
        assert_eq!(
            rows(&t),
            ["a", "a/x.rs", "b", "b/y.rs"],
            "open in the review panel"
        );
        let dir = project("fresh", &["a/x.rs"]);
        let (mut t, _) = build(&dir, false);
        t.reveal(Path::new("a/x.rs"));
        std::fs::create_dir_all(dir.join("b")).unwrap();
        std::fs::write(dir.join("b/y.rs"), b"x").unwrap();
        t.refresh(build(&dir, false).0);
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(rows(&t), ["a", "a/x.rs", "b"], "closed in the project tree");
    }

    #[test]
    fn toggle_leaves_a_file_alone_and_reveal_an_unknown_path() {
        let mut t = fixture("file-toggle");
        t.reveal(Path::new("aaa.rs"));
        let before = rows(&t);
        t.toggle();
        assert!(!t.selected().unwrap().expanded);
        assert_eq!(rows(&t), before);
        t.reveal(Path::new("nowhere.rs"));
        assert_eq!(t.selected().unwrap().path, Path::new("aaa.rs"));
        assert_eq!(rows(&t), before);
    }
}
