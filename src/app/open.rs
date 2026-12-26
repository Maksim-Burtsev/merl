use super::{
    App, Buffer, Center, Edit, Focus, HIST_MAX, HIST_NEAR, Mode, Path, PathBuf, PickItem, TextLine,
    Tree, buffer, edit, git, lock_no_write,
};
use crate::buffer::FileText;
use crate::real::canonicalize;

const A_LINK: &str = "a link";

pub struct Reread {
    path: PathBuf,
    link_text: Option<Vec<u8>>,
    shown: u64,
    turn: u64,
}

pub struct FromDisk {
    turn: u64,
    found: Found,
}

enum Found {
    Gone,
    AsShown,
    Other(FileText),
}

pub enum Taken {
    Outdated,
    Kept { redraw: bool },
    Replaced(Vec<String>),
}

impl Reread {
    pub fn read(self, even_as_shown: bool) -> FromDisk {
        let is_link = self.link_text.is_some();
        let found = match (self.link_text).map_or_else(|| buffer::read_file(&self.path), Ok) {
            Err(_) => Found::Gone,
            Ok(bytes) if !even_as_shown && buffer::hash(&bytes) == self.shown => Found::AsShown,
            Ok(bytes) => {
                let mut text = FileText::of(self.path, &bytes);
                if is_link {
                    text.format.readonly = Some(A_LINK);
                }
                Found::Other(text)
            }
        };
        FromDisk {
            turn: self.turn,
            found,
        }
    }
}

impl App {
    pub(super) fn reveal(&mut self, path: &Path) {
        if let Ok(rel) = path.strip_prefix(&self.root) {
            self.tree.reveal(rel);
        }
    }

    fn open(&mut self, path: &Path, line: usize) -> bool {
        let same = self.buf.path.as_deref() == Some(path);
        if !same {
            if !self.flush() {
                return false;
            }
            match self.load(path) {
                Ok(mut buf) => {
                    self.lock_unwritable(&mut buf);
                    let old = std::mem::replace(&mut self.buf, buf);
                    self.swap_collapsed(&old, path);
                    let (undo, redo) = (
                        std::mem::take(&mut self.undo),
                        std::mem::take(&mut self.redo),
                    );
                    if let Some(p) = old.path.clone()
                        && old.readonly.is_none()
                        && !(undo.is_empty() && redo.is_empty())
                    {
                        let format = old.format();
                        self.stash.insert(p, (old.lines, format, undo, redo));
                    }
                    if let Some((lines, format, undo, redo)) = self.stash.remove(path) {
                        self.undo = undo;
                        match reload_step(&lines, format, &self.buf) {
                            Some(step) => self.undo.push(step),
                            None => self.redo = redo,
                        }
                    }
                    self.undo_break = true;
                    self.edit_kind = edit::Kind::Other;
                    self.anchor = None;
                    self.preview = None;
                    self.notes.here.clear();
                    let rel = path.strip_prefix(&self.root).ok();
                    if rel.is_some_and(|rel| {
                        self.review.as_ref().is_some_and(|r| r.file(rel).is_some())
                    }) {
                        self.previewed.remove(path);
                    }
                    self.dirty = false;
                    self.conflict = false;
                    self.walked_here = false;
                    if self.mode == Mode::Edit {
                        self.mode = Mode::Normal;
                    }
                    self.go((0, 0));
                    self.want_x = 0;
                    (self.top_line, self.top_row) = (0, 0);
                    self.diff = git::Diff::default();
                    self.refresh_diff();
                    if self.notes.on {
                        self.notes_resolve();
                    }
                    self.note_recent();
                }
                Err(e) => {
                    self.say_about(path, &format!(": {}", why_not(&e)));
                    return false;
                }
            }
        }
        if !(same && line == 0) {
            self.goto_line(line.max(1));
        }
        self.reveal(path);
        true
    }

    pub(super) fn lock_unwritable(&self, buf: &mut Buffer) {
        let Some(path) = buf.path.as_deref() else {
            return;
        };
        let listed = path
            .strip_prefix(&self.root)
            .is_ok_and(|rel| self.files.iter().any(|f| f == rel));
        let inside = path.strip_prefix(&self.root).is_ok_and(|rel| {
            super::links::in_project(Path::new(""), &rel.to_string_lossy()).is_some()
        });
        let library = path.strip_prefix(&self.root).is_ok_and(|rel| {
            rel.ancestors().skip(1).any(|dir| {
                dir.file_name().and_then(|n| n.to_str()).is_some_and(|n| {
                    matches!(
                        n,
                        ".venv"
                            | "site-packages"
                            | "dist-packages"
                            | "node_modules"
                            | "vendor"
                            | "Pods"
                            | "deps"
                            | "_build"
                            | ".build"
                            | "local"
                            | ".dart_tool"
                    ) || n.starts_with("bazel-")
                }) && !self.files.iter().any(|f| f.starts_with(dir))
            })
        });
        let external = !inside
            || library
            || !listed
                && self
                    .external
                    .values()
                    .any(|(roots, _)| roots.iter().any(|r| path.starts_with(r)))
            || !listed && self.walked_roots.keys().any(|r| path.starts_with(r));
        if external {
            buf.readonly.get_or_insert("outside the project");
        }
        lock_no_write(buf);
    }

    pub(super) fn in_project(&self, path: &Path) -> Option<PathBuf> {
        let root = canonicalize(&self.root).ok()?;
        if canonicalize(path).is_ok_and(|real| !real.starts_with(&root)) {
            return None;
        }
        let dir = path.parent()?;
        let (real, rest) = (dir.ancestors())
            .find_map(|a| Some((canonicalize(a).ok()?, dir.strip_prefix(a).ok()?)))?;
        let resolved = real.join(rest).join(path.file_name()?);
        let rel = resolved.strip_prefix(root).ok()?;
        Some(rel.to_path_buf())
    }

    fn load(&self, path: &Path) -> anyhow::Result<Buffer> {
        if let Some(r) = &self.review
            && let Ok(rel) = path.strip_prefix(&self.root)
            && r.file(rel).is_some_and(|f| f.status == 'D')
        {
            let mut buf = Buffer::from_bytes(path.to_path_buf(), &r.base_bytes(&self.root, rel)?);
            buf.readonly = Some("deleted in this branch");
            return Ok(buf);
        }
        match self.reviewed_link(path) {
            Some(link) => Ok(link),
            None => Buffer::load(path),
        }
    }

    pub(super) fn reviewed_link(&self, path: &Path) -> Option<Buffer> {
        let rel = path.strip_prefix(&self.root).ok()?;
        (self.review.as_ref()?.file(rel)).filter(|f| !f.untracked)?;
        let to = std::fs::read_link(path).ok()?;
        let mut buf = Buffer::from_bytes(path.to_path_buf(), to.to_string_lossy().as_bytes());
        buf.readonly = Some(A_LINK);
        Some(buf)
    }

    pub(super) fn shows_a_link(&self) -> bool {
        self.buf.readonly == Some(A_LINK)
    }

    pub(super) fn refresh_diff(&mut self) {
        self.notes.printed.clear();
        let Some(r) = &self.review else {
            self.want_diff = true;
            return;
        };
        let Some(path) = self.buf.path.clone() else {
            return;
        };
        self.want_diff = false;
        let rel = path.strip_prefix(&self.root).ok();
        let file = rel.and_then(|rel| r.file(rel));
        self.diff = match file {
            Some(f) if f.status == 'D' => git::Diff {
                marks: (0..self.buf.lines.len())
                    .map(|l| (l, git::Mark::Deleted))
                    .collect(),
                ..Default::default()
            },
            _ => r.diff(&self.root, &path, file),
        };
        self.base = match rel {
            Some(rel) if !self.diff.ghosts.is_empty() => {
                let from = file.and_then(|f| f.old.as_deref()).unwrap_or(rel);
                let key = format!("{}:{}", r.merge_base, from.display());
                match self.base.take() {
                    Some((k, b)) if k == key => Some((k, b)),
                    _ => r
                        .base_bytes(&self.root, from)
                        .ok()
                        .map(|bytes| (key, Buffer::from_bytes(self.root.join(from), &bytes))),
                }
            }
            _ => None,
        };
        self.clamp_top();
        self.clamp_cursor();
    }

    pub fn project_walked(&mut self, tree: Tree, files: Vec<PathBuf>) {
        self.files = files;
        self.ignored = tree.ignored_files();
        if self.review.is_none() {
            self.refresh_tree(tree);
        }
    }

    pub(super) fn refresh_tree(&mut self, tree: Tree) {
        let row = |t: &Tree| t.visible().iter().position(|&i| i == t.cursor).unwrap_or(0);
        let before = row(&self.tree);
        self.tree.refresh(tree);
        if self.tree_top > 0 {
            self.tree_top = (self.tree_top + row(&self.tree)).saturating_sub(before);
        }
    }

    pub fn reload(&mut self, force: bool) -> bool {
        let Some(reread) = self.reread() else {
            return false;
        };
        !matches!(
            self.take_reread(reread.read(force), force),
            Taken::Outdated | Taken::Kept { redraw: false }
        )
    }

    pub fn reread(&self) -> Option<Reread> {
        let path = self.buf.path.clone()?;
        Some(Reread {
            link_text: self.reviewed_link(&path).map(|b| b.to_bytes()),
            path,
            shown: self.buf.disk_hash,
            turn: self.disk_turn,
        })
    }

    pub fn take_reread(&mut self, read: FromDisk, force: bool) -> Taken {
        if read.turn != self.disk_turn {
            return Taken::Outdated;
        }
        let mut buf = match read.found {
            Found::Gone => {
                if force {
                    (self.dirty, self.conflict) = (false, false);
                }
                self.message = format!("{} gone", self.rel_path());
                return Taken::Kept { redraw: true };
            }
            Found::AsShown => {
                let redraw = std::mem::take(&mut self.conflict);
                return Taken::Kept { redraw };
            }
            Found::Other(_) if self.dirty && !force => {
                self.conflict = true;
                return Taken::Kept { redraw: true };
            }
            Found::Other(text) => Buffer::of(text),
        };
        self.disk_turn += 1;
        self.lock_unwritable(&mut buf);
        let reading = self.deleted.map(|(_, i)| (self.line_str().to_owned(), i));
        let old = std::mem::replace(&mut self.buf, buf);
        #[cfg(not(target_family = "wasm"))]
        if old.disk_hash != self.buf.disk_hash {
            self.drop_search();
        }
        self.carry_collapsed(&old.lines);
        if self.review.is_some() {
            if let Some(rel) = self.rel_current() {
                self.seen.remove(&rel);
            }
            let to = |l: &mut usize| *l = carried(&old.lines, &self.buf.lines, *l);
            let here = self.at();
            let stop = self.history.get_mut(self.hist_idx);
            let stop = stop.filter(|s| Some(&s.0) == self.buf.path.as_ref() && s.1 == here);
            let deleted = self.deleted.as_mut().map(|(k, _)| k);
            [&mut self.line, &mut self.top_line, &mut self.find_view.0]
                .into_iter()
                .chain(deleted)
                .for_each(to);
            let carry = |t: &mut TextLine| match t {
                TextLine::File(l) | TextLine::Deleted(l, _) => to(l),
            };
            std::iter::once(&mut self.find_anchor.0)
                .chain(self.anchor.as_mut().map(|a| &mut a.0))
                .chain(self.find_sel.as_mut().map(|a| &mut a.0))
                .chain(stop.map(|s| &mut s.1))
                .chain(
                    self.notes
                        .editing
                        .iter_mut()
                        .flat_map(|e| [&mut e.first, &mut e.last]),
                )
                .for_each(carry);
        }
        self.dirty = false;
        self.conflict = false;
        self.last_edit = None;
        self.redo.clear();
        if old.readonly.is_some() {
            self.undo.clear();
        } else {
            self.undo
                .extend(reload_step(&old.lines, old.format(), &self.buf));
        }
        self.undo_break = true;
        self.edit_kind = edit::Kind::Other;
        self.refresh_diff();
        if let Some(reading) = reading {
            self.find_deleted_again(reading);
        }
        self.clamp_cursor();
        self.sync_want_x();
        self.clamp_scroll();
        self.message = "reloaded".into();
        Taken::Replaced(old.lines)
    }

    fn find_deleted_again(&mut self, (text, i): (String, usize)) {
        let near = self.at().key();
        let found = (self.diff.ghosts.iter())
            .flat_map(|(&k, g)| g.iter().enumerate().map(move |(j, t)| (k, j, t)))
            .filter(|&(_, _, t)| *t == text)
            .min_by_key(|&(k, j, _)| (k.abs_diff(near), j.abs_diff(i)));
        if let Some((k, j, _)) = found {
            self.set_at(TextLine::Deleted(k, j));
        }
    }

    fn near(&self, a: TextLine, b: TextLine) -> bool {
        let (lo, hi) = (a.min(b), a.max(b));
        std::iter::successors(Some(lo), |&t| self.next_line(t))
            .take(HIST_NEAR)
            .any(|t| t == hi)
    }

    pub(super) fn pos(&self) -> Option<(PathBuf, TextLine, usize)> {
        self.buf.path.clone().map(|p| (p, self.at(), self.col))
    }

    pub(crate) fn hist_note(&mut self, jump: bool) {
        let Some(pos) = self.pos() else {
            return;
        };
        if let Some(cur) = self.history.get(self.hist_idx) {
            if *cur == pos {
                return;
            }
            if !jump && cur.0 == pos.0 && self.near(cur.1, pos.1) {
                self.history[self.hist_idx] = pos;
                return;
            }
            self.history.truncate(self.hist_idx + 1);
        }
        self.history.push(pos);
        if self.history.len() > HIST_MAX {
            self.history.remove(0);
        }
        self.hist_idx = self.history.len() - 1;
    }

    pub(super) fn note_hist_row(&mut self) {
        let Some(pos) = self
            .pos()
            .filter(|p| self.history.get(self.hist_idx) == Some(p))
        else {
            return;
        };
        let (top, cur) = ((self.top_line, self.top_row), self.cursor_at());
        let row = self.rows_between(top, cur);
        if top <= cur && row < self.view_h {
            self.hist_rows.insert(pos, row);
        }
        let history = &self.history;
        self.hist_rows.retain(|stop, _| history.contains(stop));
    }

    pub fn jump_to(&mut self, path: &Path, line: usize) {
        self.jump_to_col(path, line, 0);
    }

    pub(super) fn jump_to_col(&mut self, path: &Path, line: usize, col: usize) {
        let before = (self.at(), self.col);
        self.preview_jumped();
        if self.open(path, line) {
            self.focus = Focus::Code;
            if col > 0 {
                self.reach((TextLine::File(self.line), col));
                self.go(self.clamp_pos((self.line, col)));
                self.sync_want_x();
            }
        }
        self.drop_selection_if_moved(before);
        self.hist_note(true);
    }

    pub(super) fn jump_to_item(&mut self, item: &PickItem) {
        let path = self.root.join(&item.path);
        if item.deleted {
            self.jump_to_deleted(&path, item.line, item.col);
        } else {
            self.jump_to_col(&path, item.line, item.col);
        }
    }

    pub(super) fn jump_to_deleted(&mut self, path: &Path, n: usize, col: usize) {
        let before = (self.at(), self.col);
        self.preview_jumped();
        if self.open(path, 0) {
            self.focus = Focus::Code;
            let nearest = (self.diff.ghost_from.iter())
                .flat_map(|(&k, &from)| {
                    (0..self.deleted_at(k)).map(move |i| (TextLine::Deleted(k, i), from + i + 1))
                })
                .min_by_key(|&(_, line)| line.abs_diff(n));
            let t = nearest.map_or_else(|| TextLine::File(n.saturating_sub(1)), |(t, _)| t);
            self.reach((t, col));
            let (t, col) = self.clamp_place((t, col));
            self.set_at(t);
            self.col = col;
            self.sync_want_x();
            self.center = Center::Cursor;
        }
        self.drop_selection_if_moved(before);
        self.hist_note(true);
    }

    pub(super) fn hist_go(&mut self, delta: isize) {
        let mut gone = Vec::new();
        let landed = loop {
            let next = self
                .hist_idx
                .checked_add_signed(delta)
                .filter(|i| *i < self.history.len());
            let Some(i) = next else {
                self.message = if delta < 0 {
                    "start of history".into()
                } else {
                    "end of history".into()
                };
                break None;
            };
            let (path, line, col) = self.history[i].clone();
            let twin = self.history[i] == self.history[self.hist_idx];
            if !twin && self.open(&path, line.key() + 1) {
                break Some((i, path, line, col));
            }
            if !twin && (self.dirty || path.exists()) {
                return;
            }
            self.history.remove(i);
            self.hist_idx -= usize::from(i < self.hist_idx);
            if !twin && !gone.contains(&path) {
                gone.push(path);
            }
        };
        match &gone[..] {
            [] => {}
            [one] => self.say_about(one, " gone"),
            _ => self.message = format!("{} files gone", gone.len()),
        }
        let Some((i, path, line, col)) = landed else {
            return;
        };
        self.hist_idx = i;
        self.focus = Focus::Code;
        let (line, col) = self.clamp_place((line, col));
        self.set_at(line);
        self.col = col;
        self.sync_want_x();
        if let Some(&row) = self.hist_rows.get(&self.history[i]) {
            self.center = Center::Off;
            (self.top_line, self.top_row) = self.back_rows(self.cursor_at(), row);
        }
        self.history[i] = (path, self.at(), self.col);
    }
}

pub(super) fn carried(old: &[String], new: &[String], l: usize) -> usize {
    let (_, tail) = lines_alike_at_start_and_end(old, new);
    if l >= old.len() - tail {
        l + new.len() - old.len()
    } else {
        l.min(new.len() - tail)
    }
}

fn lines_alike_at_start_and_end(old: &[String], new: &[String]) -> (usize, usize) {
    let same = |(a, b): &(&String, &String)| a == b;
    let head = old.iter().zip(new).take_while(same).count();
    let ends = old.iter().rev().zip(new.iter().rev());
    let tail = ends
        .take(old.len().min(new.len()) - head)
        .take_while(same)
        .count();
    (head, tail)
}

fn reload_step(old: &[String], was: buffer::Format, buf: &Buffer) -> Option<Edit> {
    let (new, is) = (&buf.lines, buf.format());
    let (head, tail) = lines_alike_at_start_and_end(old, new);
    if head == old.len() && head == new.len() && was == is {
        return None;
    }
    Some(Edit {
        line: head,
        old: old[head..old.len() - tail].to_vec(),
        new: new[head..new.len() - tail].to_vec(),
        before: (head.min(old.len() - 1), 0),
        after: (head.min(new.len() - 1), 0),
        format: Some((was, is)),
        note: None,
    })
}

pub(crate) fn error_text(e: &anyhow::Error) -> String {
    let mut text = Vec::new();
    for cause in e.chain() {
        if cause.is::<std::io::Error>() {
            text.push(why_not(e));
            break;
        }
        text.push(cause.to_string());
    }
    text.join(": ")
}

pub(super) fn why_not(e: &anyhow::Error) -> String {
    use std::io::ErrorKind::{IsADirectory, NotFound, PermissionDenied};
    match e.downcast_ref::<std::io::Error>().map(std::io::Error::kind) {
        Some(PermissionDenied) => "permission denied".into(),
        Some(NotFound) => "no such file".into(),
        Some(IsADirectory) => "is a directory".into(),
        _ => {
            let mut why = e.root_cause().to_string();
            if let Some(i) = why.find(" (os error ") {
                why.truncate(i);
            }
            why
        }
    }
}
