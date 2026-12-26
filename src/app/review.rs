use std::ops::Range;

use anyhow::Context as _;

use super::{
    App, Buffer, Center, Focus, HashMap, HashSet, Instant, Mode, Path, PathBuf, TextLine,
    error_text, git, plural, shown_str, wrap,
};
use crate::reviews::{Session, Spot, Stop};

impl App {
    pub fn start_review(&mut self, review: git::Review) {
        self.start_review_at(review, false);
    }

    pub fn start_review_at(&mut self, mut review: git::Review, last_stop: bool) {
        let note = review.note.take();
        self.viewed_branch = review.branch_name().map(str::to_owned);
        self.review = Some(review);
        if let Some(link) = (self.buf.path.as_deref()).and_then(|p| self.reviewed_link(p)) {
            self.buf = link;
        }
        self.notes.on = true;
        self.refresh_diff();
        self.notes_sync();
        self.load_viewed();
        let marks_failed =
            (self.message.starts_with("viewed marks not read")).then(|| self.message.clone());
        if let Some(path) = self.buf.path.clone() {
            self.reveal(&path);
            if self.line == 0
                && let Some(&h) = self.diff.hunks.first()
            {
                self.stand_on(h);
                self.hist_note(true);
            }
        }
        let stop = |f: &&git::ReviewFile| {
            !f.left_out(&self.viewed) && f.is_stop(&self.root, self.diagrams.on())
        };
        let end = |files: &[git::ReviewFile], is: &dyn Fn(&&git::ReviewFile) -> bool| {
            let mut files = files.iter();
            let found = if last_stop {
                files.rfind(is)
            } else {
                files.find(is)
            };
            found.cloned()
        };
        let files = self.review.as_ref().map_or(&[][..], |r| &r.files);
        let unread = end(files, &|f| stop(f) && !self.ticked(&f.path));
        let all_viewed = unread.is_none();
        let first = unread.or_else(|| end(files, &stop));
        let first_stop = first.as_ref().map(|f| f.path.clone());
        if self.buf.path.is_none() {
            let skipped_stop = || end(files, &|f| f.is_stop(&self.root, self.diagrams.on()));
            if let Some(f) = first.or_else(skipped_stop) {
                self.open_review_file(&f, last_stop);
                self.remember_hunk();
            } else if let Some(p) =
                (self.review.as_ref()).and_then(|r| r.first_file(&self.root, self.diagrams.on()))
            {
                self.jump_to(&p, 1);
            }
        }
        if self.notes.home.is_none() {
            self.notes.home = self.rel_current();
        }
        self.walked_here = first_stop.is_some() && self.rel_current() == first_stop;
        if !last_stop && let (Some(r), Some(rel)) = (&self.review, self.rel_current()) {
            let walked: Vec<_> = (r.files.iter())
                .filter(|f| !f.left_out(&self.viewed))
                .collect();
            let skipped = (walked.iter())
                .take_while(|f| !f.is_stop(&self.root, self.diagrams.on()))
                .count();
            if walked.get(skipped).is_some_and(|f| f.path == rel) {
                self.say_skipped(skipped);
            }
        }
        if all_viewed && first_stop.is_some() {
            self.message = "all files viewed".into();
        }
        if let Some(note) = note {
            self.message = note;
        }
        if let Some(failed) = marks_failed {
            self.message = failed;
        }
        self.open_session();
    }

    fn open_session(&mut self) {
        if cfg!(target_family = "wasm") {
            return;
        }
        if let Some(r) = &self.review {
            let (repo, branch) = (self.root_name(), r.branch_or_commit(&self.root));
            let (opened, root, unfolded) = (r.clone(), self.root.clone(), self.unfolded.clone());
            let counting = std::thread::spawn(move || count_stops(&opened, &root, &unfolded));
            let stop = self.review_stop();
            self.session = Some(Session::new(
                Instant::now(),
                repo,
                branch,
                r,
                counting,
                stop,
            ));
        }
    }

    pub(super) fn review_spot(&self) -> Spot {
        let r = self.review.as_ref();
        Spot {
            open_file: self.buf.path.clone(),
            cursor_line: self.at(),
            file_in_review: (self.rel_current())
                .is_some_and(|rel| r.is_some_and(|r| r.file(&rel).is_some())),
        }
    }

    fn review_stop(&self) -> Option<Stop> {
        let rel = self.rel_current()?;
        let f = self.review.as_ref()?.file(&rel)?;
        let i = match f.status {
            _ if !f.has_hunks() => return None,
            _ if folded(f, &self.unfolded) => 0,
            'D' => (self.line == 0).then_some(0)?,
            _ => self.diff.hunks.iter().position(|&h| h == self.at())?,
        };
        Some((rel, i + 1))
    }

    pub(super) fn review_count(
        &mut self,
        at: Option<Instant>,
        from: &Spot,
        action: Option<&str>,
        quit: bool,
    ) {
        let to = self.review_spot();
        let walked = *from != to && matches!(action, Some("c" | "C" | "Tree: Enter"));
        let stop = walked.then(|| self.review_stop()).flatten();
        let end = action == Some("c") && self.message == "last hunk of the review";
        if let Some(s) = &mut self.session {
            if let Some(at) = at {
                s.pressed(at, from, quit);
            }
            s.moved(action, from, &to, stop, end);
        }
    }

    pub fn review_row(&mut self) -> Option<(String, String, String)> {
        let s = self.session.as_mut()?;
        let columns = s.columns(self.viewed.keys())?;
        Some((s.repo.clone(), s.branch.clone(), columns))
    }

    pub fn review_rows(&mut self) -> Vec<(String, String, String)> {
        let closed = std::mem::take(&mut self.sessions_closed_by_switch_with_viewed).into_iter();
        let mut rows: Vec<_> = closed
            .filter_map(|(mut s, viewed)| {
                let columns = s.columns(viewed.iter())?;
                Some((s.repo, s.branch, columns))
            })
            .collect();
        rows.extend(self.review_row());
        rows
    }

    pub(super) fn hunk(&mut self, dir: isize) {
        let Some(r) = self.review.clone() else {
            return;
        };
        if dir > 0
            && self.hunk_left(&r).is_none()
            && let Some((t, row)) = self.unseen_in_hunk()
        {
            self.notes.focus = None;
            self.stand_on(t);
            self.apply_want_x(row);
            return;
        }
        let next = match self.next_hunk(&r, dir) {
            Next::Back(rel, h) => {
                self.notes.focus = None;
                let path = self.root.join(rel);
                self.jump_to_hunk(&path, h);
                if self.buf.path.as_deref() == Some(&*path) {
                    self.walked_here = true;
                    return;
                }
                if self.dirty {
                    return;
                }
                self.hunk_ahead(dir).map_or(Next::On, Next::Here)
            }
            next => next,
        };
        let stop = self.next_stop(dir);
        self.notes.focus = None;
        if let Next::Here(h) = next {
            let path = self.buf.path.clone().expect("hunks are of an open file");
            self.jump_to_hunk(&path, h);
            if let Some((t, _, Some(idx))) = stop.filter(|s| s.0 == h) {
                self.set_at(t);
                self.notes.focus = Some(idx);
            }
            self.remember_hunk();
            return;
        }
        let mut read = self
            .rel_current()
            .filter(|rel| dir > 0 && r.file(rel).is_some());
        let (mut skipped, mut failed) = (0, None);
        let walk_all = self.every_stop_ticked(&r);
        let ahead: Vec<_> = self
            .ahead(&r, dir)
            .into_iter()
            .filter(|f| walk_all || !self.passed_over(f, dir))
            .collect();
        for f in ahead {
            if !f.is_stop(&self.root, self.diagrams.on()) {
                skipped += 1;
            } else if self.open_review_file(f, dir < 0) {
                self.walked_here = true;
                self.remember_hunk();
                match failed {
                    Some(why) => self.message = why,
                    None => self.say_skipped(skipped),
                }
                self.mark_viewed(read.take());
                return;
            } else if self.dirty {
                return;
            } else {
                failed = Some(std::mem::take(&mut self.message));
            }
        }
        self.message = failed.unwrap_or_else(|| {
            let end = if dir > 0 { "last" } else { "first" };
            format!("{end} hunk of the review")
        });
        self.mark_viewed(read.take());
    }

    pub fn note_seen(&mut self) {
        let Some(rel) = self
            .rel_current()
            .filter(|_| self.review.is_some() && self.view_w > 0)
        else {
            return;
        };
        let mut at = (self.top_line, self.top_row);
        let mut rows = Vec::new();
        for _ in 0..self.view_h.saturating_sub(self.pinned(self.top_line).len()) {
            if let Some(drawn) = self.text_at_row(at.0, at.1) {
                rows.push(drawn);
            }
            let next = self.forward_rows(at, 1);
            if next == at {
                break;
            }
            at = next;
        }
        let mut seen = self.seen.remove(&rel).unwrap_or_default();
        for drawn in rows.chunk_by(|a, b| a.0 == b.0) {
            let ((t, first), (_, last)) = (drawn[0], drawn[drawn.len() - 1]);
            if self.nowrap() {
                if let Some(new) = self.unwrapped_drawn(t) {
                    let entry = seen.entry(t).or_default();
                    if !new.is_empty() {
                        add_range(entry, new);
                    }
                }
                continue;
            }
            let bytes = self.bytes_of_rows(t);
            add_range(
                seen.entry(t).or_default(),
                bytes[first].start..bytes[last].end,
            );
        }
        self.seen.insert(rel, seen);
    }

    fn unwrapped_drawn(&self, t: TextLine) -> Option<Range<usize>> {
        let raw = self.text(t);
        let text = shown_str(raw);
        let clips = Buffer::clips(raw);
        let end = wrap::width(text);
        if end == 0 && !clips {
            return Some(0..(text.len() + 1));
        }
        let w = end + usize::from(clips);
        let (bytes, start, right_clipped) = match t {
            TextLine::File(_) => {
                let u = self.unwrapped_row(raw);
                (u.bytes, self.left + usize::from(u.left_mark), u.right_mark)
            }
            TextLine::Deleted(..) => {
                let (b, _) = wrap::cut(text, self.left, self.left + self.view_w);
                (b, self.left, w > self.left + self.view_w)
            }
        };
        (start < w).then(|| {
            let tail = !right_clipped && (clips || !bytes.is_empty());
            bytes.start..(bytes.end + usize::from(tail))
        })
    }

    fn bytes_of_rows(&self, t: TextLine) -> Vec<Range<usize>> {
        let mut rows = self.text_rows(self.text(t));
        if let Some(last) = rows.last_mut() {
            last.end += 1;
        }
        rows
    }

    pub(super) fn unseen_in_hunk(&self) -> Option<(TextLine, usize)> {
        let rel = self.rel_current()?;
        let top_note = (self.notes.focus).is_some_and(|i| {
            self.notes
                .here
                .iter()
                .any(|h| h.idx == i && h.top.is_some())
        });
        if self.viewed.contains_key(&rel) || self.folded_here().is_some() || top_note {
            return None;
        }
        let lines = self.tall_hunk_lines(self.at())?;
        let cursor = self.notes.focus.is_none().then(|| {
            (
                self.at(),
                wrap::col_to_row(&self.text_rows(self.line_str()), self.col),
            )
        });
        let seen = self.seen.get(&rel);
        lines.into_iter().find_map(|t| {
            let entry = seen.and_then(|s| s.get(&t));
            if self.nowrap() {
                return (entry.is_none() && Some((t, 0)) != cursor).then_some((t, 0));
            }
            let drawn = entry.map_or(&[][..], Vec::as_slice);
            let rows = self.bytes_of_rows(t).into_iter().enumerate();
            rows.filter(|(_, b)| !drawn.iter().any(|d| d.start <= b.start && b.end <= d.end))
                .map(|(row, _)| (t, row))
                .find(|&unseen| Some(unseen) != cursor)
        })
    }

    pub(super) fn tall_hunk_lines(&self, t: TextLine) -> Option<Vec<TextLine>> {
        let lines = self.hunk_lines(t);
        (lines.contains(&t) && self.whole_hunk(&lines).is_none()).then_some(lines)
    }

    pub(super) fn show_whole_hunk(&mut self) {
        let lines = self.hunk_lines(self.at());
        if lines.contains(&self.at())
            && let Some((first, last)) = self.whole_hunk(&lines)
        {
            let top = self.fit_top((self.top_line, self.top_row), last);
            (self.top_line, self.top_row) = top.min(first);
        }
    }

    fn whole_hunk(&self, lines: &[TextLine]) -> Option<((usize, usize), (usize, usize))> {
        let first = (lines.first()?.key(), 0);
        let top = if first.0 == 0 {
            self.note_rows_top()
        } else {
            0
        };
        let rows = lines
            .iter()
            .map(|&t| self.text_rows(self.text(t)).len() + self.note_rows_after(t));
        let rows = top + rows.sum::<usize>();
        let last = self.forward_rows(first, rows.min(self.view_h + 1) - 1);
        (self.fit_top(first, last) == first).then_some((first, last))
    }

    fn hunk_lines(&self, t: TextLine) -> Vec<TextLine> {
        let at = self.hunk_place(t);
        let hunks = self.diff.hunks.iter().rev();
        let start = hunks
            .copied()
            .find(|&h| h <= at)
            .unwrap_or(TextLine::File(0));
        let first = match self.deleted_at(start.key()) {
            0 => start,
            _ => TextLine::Deleted(start.key(), 0),
        };
        std::iter::successors(Some(first), |&t| self.next_line(t))
            .take_while(|&t| self.changed(t))
            .filter(|t| !self.hidden(t.key()))
            .collect()
    }

    pub(super) fn changed(&self, t: TextLine) -> bool {
        match t {
            TextLine::Deleted(..) => true,
            TextLine::File(l) => self.diff.marks.contains_key(&l),
        }
    }

    pub(super) fn next_hunk(&self, r: &git::Review, dir: isize) -> Next {
        match self.hunk_left(r) {
            Some((rel, h)) => Next::Back(rel, h),
            None => self.hunk_ahead(dir).map_or(Next::On, Next::Here),
        }
    }

    fn waiting_stops(&self) -> Vec<(TextLine, u8, Option<usize>)> {
        (self.notes.here.iter())
            .filter(|h| {
                self.notes
                    .list
                    .get(h.idx)
                    .is_some_and(super::notes::Note::agent_last)
            })
            .map(|h| {
                let rank = if h.top.is_some() { 0 } else { 2 };
                (h.at, rank, Some(h.idx))
            })
            .collect()
    }

    pub(super) fn enter_at_answer(&mut self, at: TextLine, last: bool) {
        self.notes_sync();
        let hunk = stop_order(&(at, 1, None));
        let mut answers = self.waiting_stops();
        answers.sort_by_key(stop_order);
        let pick = if last {
            answers.into_iter().rev().find(|s| stop_order(s) > hunk)
        } else {
            answers.into_iter().find(|s| stop_order(s) < hunk)
        };
        if let Some((t, _, Some(idx))) = pick {
            self.set_at(t);
            self.notes.focus = Some(idx);
            self.center = Center::Cursor;
        }
    }

    pub(super) fn next_stop(&self, dir: isize) -> Option<(TextLine, u8, Option<usize>)> {
        if self.folded_here().is_some() {
            return None;
        }
        let focused = (self.notes.focus)
            .and_then(|i| self.notes.here.iter().find(|h| h.idx == i))
            .map(|h| (h.at, if h.top.is_some() { 0 } else { 2 }, Some(h.idx)));
        let here = stop_order(&focused.unwrap_or_else(|| (self.hunk_place(self.at()), 1, None)));
        let mut stops: Vec<_> = self.diff.hunks.iter().map(|&h| (h, 1, None)).collect();
        stops.extend(self.waiting_stops());
        stops.sort_by_key(stop_order);
        if dir > 0 {
            stops.into_iter().find(|s| stop_order(s) > here)
        } else {
            stops.into_iter().rev().find(|s| stop_order(s) < here)
        }
    }

    pub(super) fn hunk_ahead(&self, dir: isize) -> Option<TextLine> {
        self.next_stop(dir).map(|s| s.0)
    }

    pub(super) fn hunk_place(&self, t: TextLine) -> TextLine {
        match t {
            TextLine::Deleted(k, _) if self.diff.hunks.contains(&TextLine::File(k)) => {
                TextLine::File(k)
            }
            t => t,
        }
    }

    pub(super) fn ahead<'r>(&self, r: &'r git::Review, dir: isize) -> Vec<&'r git::ReviewFile> {
        let at = self
            .rel_current()
            .and_then(|rel| r.files.iter().position(|f| f.path == rel));
        let span = match (at, dir > 0) {
            (Some(i), true) => &r.files[i + 1..],
            (Some(i), false) => &r.files[..i],
            (None, _) => &r.files[..],
        };
        let walked = span.iter().filter(|f| !f.left_out(&self.viewed));
        if dir > 0 {
            walked.collect()
        } else {
            walked.rev().collect()
        }
    }

    pub(crate) fn remember_hunk(&mut self) {
        let i = self.diff.hunks.iter().filter(|&&h| h < self.at()).count();
        self.last_hunk = self.rel_current().map(|rel| (rel, i));
    }

    pub(super) fn hunk_left(&self, r: &git::Review) -> Option<(PathBuf, TextLine)> {
        let (rel, i) = self.last_hunk.clone()?;
        if self.rel_current().as_ref() == Some(&rel) {
            return None;
        }
        let f = r
            .file(&rel)
            .filter(|f| f.is_stop(&self.root, self.diagrams.on()))?;
        let hunks = review_hunks(&self.root, r, f);
        let h = hunks.get(i).or_else(|| hunks.last()).copied();
        Some((rel, h.unwrap_or(TextLine::File(0))))
    }

    pub fn folded_here(&self) -> Option<&git::ReviewFile> {
        let rel = self.rel_current()?;
        let f = self.review.as_ref()?.file(&rel)?;
        folded(f, &self.unfolded).then_some(f)
    }

    pub fn empty_note(&self) -> Option<String> {
        let rel = self.rel_current()?;
        let f = self.review.as_ref()?.file(&rel)?;
        let blank = matches!(self.buf.lines.as_slice(), [l] if l.is_empty());
        if f.has_hunks() || f.binary || !blank {
            return None;
        }
        Some(match (f.status, &f.old) {
            ('A', _) => "empty file, added".into(),
            ('D', _) => "empty file, deleted".into(),
            (_, Some(old)) => format!("empty file, renamed from {}", old.display()),
            _ => "empty file".into(),
        })
    }

    pub fn renamed_here(&self) -> Option<(&Path, &Path)> {
        let rel = self.rel_current()?;
        let f = self.review.as_ref()?.file(&rel)?;
        let blank = matches!(self.buf.lines.as_slice(), [l] if l.is_empty());
        let pure = f.status == 'R' && !f.has_hunks() && !f.binary && !self.buf.binary();
        let in_use = self.mode == Mode::Edit || self.dirty || self.previewing();
        (self.walked_here && pure && !blank && !in_use)
            .then_some((f.old.as_deref()?, f.path.as_path()))
    }

    pub fn renamed_with_changes(&self) -> Option<(&Path, &Path)> {
        let rel = self.rel_current()?;
        let f = self.review.as_ref()?.file(&rel)?;
        (f.status == 'R' && f.has_hunks()).then_some((f.old.as_deref()?, f.path.as_path()))
    }

    pub fn picture_sides(&self) -> Option<Vec<Side>> {
        if !self.diagrams.on() {
            return None;
        }
        let rel = self.rel_current()?;
        let r = self.review.as_ref()?;
        let f = r.file(&rel).filter(|f| f.is_picture())?;
        let old = || Side {
            old: true,
            path: self.old_picture(r, f.old.as_deref().unwrap_or(&f.path)),
        };
        let new = || Side {
            old: false,
            path: Some(self.root.join(&f.path))
                .filter(|p| p.is_file())
                .ok_or_else(|| "not on disk".to_owned()),
        };
        Some(match f.status {
            'A' => vec![new()],
            'D' => vec![old()],
            _ => vec![old(), new()],
        })
    }

    fn old_picture(&self, r: &git::Review, rel: &Path) -> Result<PathBuf, String> {
        let key = (r.merge_base.clone(), rel.to_path_buf());
        let mut memo = self.old_picture.borrow_mut();
        match &*memo {
            Some((k, got)) if *k == key => got.clone(),
            _ => {
                let got = (r.base_file(&self.root, rel)).map_err(|e| error_text(&e));
                *memo = Some((key, got.clone()));
                got
            }
        }
    }

    pub fn text_hidden(&self) -> bool {
        self.folded_here().is_some() || self.renamed_here().is_some()
    }

    pub(super) fn unfold(&mut self) {
        let Some(rel) = self.folded_here().map(|f| f.path.clone()) else {
            return;
        };
        self.unfolded.insert(rel);
        self.save_unfolded();
        match self.diff.hunks.first() {
            Some(&h) if self.diff.hunks.contains(&self.at()) => self.stand_on(h),
            _ => self.center = Center::Cursor,
        }
        self.remember_hunk();
    }

    pub(super) fn toggle_viewed(&mut self) {
        let rel = match self.focus {
            Focus::Tree => self.tree.selected().map(|n| n.path.clone()),
            Focus::Code => self.rel_current(),
        };
        let Some(rel) = rel.filter(|p| self.review.as_ref().is_some_and(|r| r.file(p).is_some()))
        else {
            return;
        };
        if self.viewed.remove(&rel).is_some() {
            self.message = "not viewed".into();
            self.save_viewed();
        } else {
            self.message = "viewed".into();
            self.mark_viewed(Some(rel));
        }
    }

    fn mark_viewed(&mut self, rels: impl IntoIterator<Item = PathBuf>) {
        let mut any = false;
        for rel in rels {
            let hash = self.disk_hash(&rel);
            self.hidden.remove(&rel);
            self.ticked_this_round.insert(rel.clone());
            self.viewed.insert(rel, hash);
            any = true;
        }
        if any {
            self.save_viewed();
        }
    }

    fn ticked(&self, rel: &Path) -> bool {
        self.viewed.get(rel) == Some(&self.disk_hash(rel))
    }

    fn passed_over(&self, f: &git::ReviewFile, dir: isize) -> bool {
        (dir > 0 || !self.ticked_this_round.contains(&f.path))
            && f.is_stop(&self.root, self.diagrams.on())
            && self.ticked(&f.path)
    }

    fn stops<'a>(&'a self, r: &'a git::Review) -> impl Iterator<Item = &'a git::ReviewFile> {
        (r.files.iter())
            .filter(|f| !f.left_out(&self.viewed) && f.is_stop(&self.root, self.diagrams.on()))
    }

    fn every_stop_ticked(&self, r: &git::Review) -> bool {
        self.stops(r).all(|f| self.ticked(&f.path))
    }

    fn disk_hash(&self, rel: &Path) -> u64 {
        let path = self.root.join(rel);
        let link = self.reviewed_link(&path).map(|b| b.to_bytes());
        let answers = self.answers_of(rel);
        link.map_or_else(|| std::fs::read(&path), Ok)
            .map_or(0, |bytes| {
                let fnv = |h: u64, &b: &u8| (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3);
                let h = bytes.iter().fold(0xcbf2_9ce4_8422_2325, fnv);
                answers.as_bytes().iter().fold(h, fnv)
            })
    }

    fn answers_of(&self, rel: &Path) -> String {
        (self.notes.list.iter())
            .filter(|n| n.path == rel)
            .map(crate::app::notes::Note::agent_text)
            .collect()
    }

    fn recheck_viewed(&mut self) -> bool {
        let (mut viewed, mut hidden) = (HashMap::new(), HashMap::new());
        for (p, &h) in self.viewed.iter().chain(&self.hidden) {
            let listed = self.review.as_ref().is_some_and(|r| r.file(p).is_some());
            let to = if listed && self.disk_hash(p) == h {
                &mut viewed
            } else {
                &mut hidden
            };
            to.insert(p.clone(), h);
        }
        let moved = viewed != self.viewed;
        (self.viewed, self.hidden) = (viewed, hidden);
        moved
    }

    fn viewed_store(&self) -> Option<PathBuf> {
        git::dirs(&self.root).map(|d| d.common_refs_dir.join("merl/viewed"))
    }

    fn unfolded_store(&self) -> Option<PathBuf> {
        git::dirs(&self.root).map(|d| d.common_refs_dir.join("merl/unfolded"))
    }

    fn load_viewed(&mut self) {
        let (Some(branch), Some(r)) = (&self.viewed_branch, &self.review) else {
            return;
        };
        let read = (self.viewed_store())
            .context("no git directory")
            .and_then(|store| read_viewed(&store, branch, &r.base, crate::stats::utc_today()));
        self.viewed.clear();
        self.hidden.clear();
        self.unfolded = (self.unfolded_store())
            .and_then(|store| read_viewed(&store, branch, &r.base, crate::stats::utc_today()).ok())
            .map(|marks| marks.into_keys().collect())
            .unwrap_or_default();
        match read {
            Ok(marks) => self.viewed = marks,
            Err(e) => {
                self.viewed_branch = None;
                self.message = format!("viewed marks not read: {}", error_text(&e));
            }
        }
        self.recheck_viewed();
    }

    fn follow_branch(&mut self) -> bool {
        let (Some(key), Some(r)) = (&self.viewed_branch, &self.review) else {
            return false;
        };
        let Some(branch) = r.branch_name().filter(|b| b != key).map(str::to_owned) else {
            return false;
        };
        if self.viewed_store().is_none() {
            return false;
        }
        self.viewed_branch = Some(branch);
        self.load_viewed();
        true
    }

    fn save_viewed(&mut self) {
        let (Some(store), Some(r), Some(branch)) =
            (self.viewed_store(), &self.review, &self.viewed_branch)
        else {
            return;
        };
        let marks = self.viewed.iter().chain(&self.hidden);
        if let Err(e) = write_viewed(&store, branch, &r.base, marks, crate::stats::utc_today()) {
            self.message = format!("viewed marks not saved: {}", error_text(&e));
        }
    }

    fn save_unfolded(&mut self) {
        let (Some(store), Some(r), Some(branch)) =
            (self.unfolded_store(), &self.review, &self.viewed_branch)
        else {
            return;
        };
        let files = self.unfolded.iter().map(|p| (p, &0));
        if let Err(e) = write_viewed(&store, branch, &r.base, files, crate::stats::utc_today()) {
            self.message = format!("unfolded files not saved: {e:#}");
        }
    }

    fn say_skipped(&mut self, skipped: usize) {
        if skipped > 0 {
            let s = plural(skipped);
            self.message = format!("skipped {skipped} file{s} without hunks");
        }
    }

    pub(super) fn open_review_file(&mut self, f: &git::ReviewFile, last: bool) -> bool {
        let Some(r) = &self.review else { return false };
        let path = self.root.join(&f.path);
        let hunks = review_hunks(&self.root, r, f);
        let h = if last { hunks.last() } else { hunks.first() };
        let h = h.copied().unwrap_or(TextLine::File(0));
        self.jump_to_hunk(&path, h);
        if self.buf.path.as_deref() == Some(&path) {
            if self.notes.home.is_none() {
                self.notes.home = self.rel_current();
            }
            self.enter_at_answer(h, last);
        }
        self.buf.path.as_deref() == Some(&path)
    }

    fn jump_to_hunk(&mut self, path: &Path, h: TextLine) {
        self.jump_to(path, h.key() + 1);
        if self.buf.path.as_deref() == Some(path) {
            self.stand_on(h);
        } else {
            self.center = Center::Cursor;
        }
    }

    fn stand_on(&mut self, h: TextLine) {
        self.set_at(self.clamp_line(h));
        (self.col, self.want_x, self.center) = (0, 0, Center::WholeHunk);
    }

    pub fn review_status(&self) -> Option<String> {
        let r = self.review.as_ref()?;
        r.file(&self.rel_current()?)?;
        let ticked = (self.stops(r))
            .filter(|f| self.viewed.contains_key(&f.path))
            .count();
        let viewed = format!("viewed {ticked}/{}", self.stops(r).count());
        if self.folded_here().is_some() {
            return Some(format!("folded  {viewed}"));
        }
        let at = self.hunk_place(self.at());
        let hunk = self.diff.hunks.iter().filter(|&&h| h <= at).count();
        Some(format!("hunk {hunk}/{}  {viewed}", self.diff.hunks.len()))
    }

    pub fn review_refreshed(&mut self, fresh: git::Review) -> bool {
        let Some(old) = &self.review else {
            return false;
        };
        if *old == fresh {
            return self.follow_branch() | self.recheck_viewed();
        }
        let rel = self.rel_current();
        let kind = |r: &git::Review| {
            let f = r.file(rel.as_deref()?)?;
            Some((f.status, f.old.clone(), f.untracked))
        };
        let stale = old.merge_base != fresh.merge_base || kind(old) != kind(&fresh);
        let switched = old.branch != fresh.branch;
        let paths: Vec<PathBuf> = fresh.files.iter().map(|f| f.path.clone()).collect();
        let shown = rel.clone().filter(|_| self.folded_here().is_none());
        self.review = Some(fresh);
        self.refresh_tree(crate::tree::from_listing(&paths));
        let link_now = (self.buf.path.as_deref()).is_some_and(|p| self.reviewed_link(p).is_some());
        if stale && link_now != self.shows_a_link() {
            self.reload(true);
        } else if stale {
            self.refresh_diff();
        }
        if switched {
            self.last_hunk = None;
            self.seen.clear();
            self.ticked_this_round.clear();
        }
        let closed = if switched { self.session.take() } else { None };
        let reopen = closed.is_some();
        if let Some(s) = closed {
            self.sessions_closed_by_switch_with_viewed
                .push((s, self.viewed.keys().cloned().collect()));
        }
        self.follow_branch();
        if let Some(rel) = shown
            && self.folded_here().is_some()
        {
            self.unfolded.insert(rel);
            self.save_unfolded();
        }
        if reopen {
            self.open_session();
        }
        self.recheck_viewed();
        true
    }
}

pub struct Side {
    pub old: bool,
    pub path: Result<PathBuf, String>,
}

pub(super) type OldPicture = ((String, PathBuf), Result<PathBuf, String>);

pub(super) enum Next {
    Back(PathBuf, TextLine),
    Here(TextLine),
    On,
}

fn count_stops(
    r: &git::Review,
    root: &Path,
    unfolded: &HashSet<PathBuf>,
) -> Option<HashMap<PathBuf, usize>> {
    (r.files.iter())
        .map(|f| Some((f.path.clone(), stops_in(r, root, f, unfolded)?)))
        .collect()
}

fn folded(f: &git::ReviewFile, unfolded: &HashSet<PathBuf>) -> bool {
    f.generated && f.has_hunks() && !unfolded.contains(&f.path)
}

fn stops_in(
    r: &git::Review,
    root: &Path,
    f: &git::ReviewFile,
    unfolded: &HashSet<PathBuf>,
) -> Option<usize> {
    match f.has_hunks() {
        true if folded(f, unfolded) => Some(1),
        true => Some(review_hunks(root, r, f).len()).filter(|&n| n > 0),
        false => Some(0),
    }
}

fn add_range(ranges: &mut Vec<Range<usize>>, mut new: Range<usize>) {
    ranges.retain(|r| {
        let apart = r.end < new.start || new.end < r.start;
        if !apart {
            new = r.start.min(new.start)..r.end.max(new.end);
        }
        apart
    });
    ranges.push(new);
}

fn review_hunks(root: &Path, r: &git::Review, f: &git::ReviewFile) -> Vec<TextLine> {
    match f.status {
        'D' => vec![TextLine::File(0)],
        _ => r.diff(root, &root.join(&f.path), Some(f)).hunks,
    }
}

const FORGET_DAYS: i64 = 30;

fn fresh(day: &str, today: i64) -> bool {
    crate::stats::day(day).is_some_and(|d| today - d < FORGET_DAYS)
}

fn read_store(store: &Path) -> anyhow::Result<String> {
    match std::fs::read_to_string(store) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(String::new()),
        read => read.with_context(|| format!("{}", store.display())),
    }
}

fn read_viewed(
    store: &Path,
    branch: &str,
    base: &str,
    today: i64,
) -> anyhow::Result<HashMap<PathBuf, u64>> {
    let text = read_store(store)?;
    let mark = |line: &str| {
        let [day, b, s, hash, path] = line.splitn(5, '\t').collect::<Vec<_>>()[..] else {
            return None;
        };
        let hash = u64::from_str_radix(hash, 16).ok()?;
        (fresh(day, today) && b == branch && s == base).then(|| (PathBuf::from(path), hash))
    };
    Ok(text.split('\n').filter_map(mark).collect())
}

fn write_viewed<'a>(
    store: &Path,
    branch: &str,
    base: &str,
    marks: impl Iterator<Item = (&'a PathBuf, &'a u64)>,
    today: i64,
) -> anyhow::Result<()> {
    use std::fmt::Write as _;
    let old = read_store(store)?;
    let mut text = String::new();
    for line in old.split('\n') {
        let mut cols = line.splitn(4, '\t');
        let (Some(day), Some(b), Some(s)) = (cols.next(), cols.next(), cols.next()) else {
            continue;
        };
        if fresh(day, today) && (b, s) != (branch, base) {
            text.push_str(line);
            text.push('\n');
        }
    }
    let day = crate::stats::date(today);
    for (path, hash) in marks {
        if let Some(path) = path.to_str().filter(|p| !p.contains('\n')) {
            _ = writeln!(text, "{day}\t{branch}\t{base}\t{hash:016x}\t{path}");
        }
    }
    crate::stats::write(store, &text)
}

fn stop_order(s: &(TextLine, u8, Option<usize>)) -> (bool, TextLine, u8, usize) {
    (s.1 != 0, s.0, s.1, s.2.unwrap_or(usize::MAX))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_review_is_forgotten_on_its_thirtieth_day() {
        let dir = std::env::temp_dir().join(format!("merl-viewededge-{}", std::process::id()));
        drop(std::fs::remove_dir_all(&dir));
        std::fs::create_dir_all(&dir).unwrap();
        let store = dir.join("viewed");
        let today = 20_000;
        let line = |days, branch: &str| {
            let day = crate::stats::date(today - days);
            format!("{day}\t{branch}\tmain\t{:016x}\t{branch}.rs\n", 7)
        };
        let old = line(29, "recent") + &line(30, "edge") + &line(31, "stale");
        std::fs::write(&store, old).unwrap();
        let read = |branch| read_viewed(&store, branch, "main", today).unwrap();
        assert_eq!(read("recent").len(), 1);
        assert!(read("edge").is_empty() && read("stale").is_empty());
        write_viewed(&store, "feature", "main", std::iter::empty(), today).unwrap();
        assert_eq!(std::fs::read_to_string(&store).unwrap(), line(29, "recent"));
        drop(std::fs::remove_dir_all(dir));
    }

    #[test]
    fn a_path_with_a_tab_or_a_carriage_return_reads_back() {
        let dir = std::env::temp_dir().join(format!("merl-viewedtab-{}", std::process::id()));
        drop(std::fs::remove_dir_all(&dir));
        std::fs::create_dir_all(&dir).unwrap();
        let store = dir.join("viewed");
        let paths = [PathBuf::from("a\tb.rs"), PathBuf::from("Icon\r")];
        write_viewed(
            &store,
            "feature",
            "main",
            paths.iter().map(|p| (p, &7)),
            20_000,
        )
        .unwrap();
        let read = read_viewed(&store, "feature", "main", 20_000).unwrap();
        assert_eq!(read.len(), 2);
        assert!(paths.iter().all(|p| read.get(p) == Some(&7)), "{read:?}");
        drop(std::fs::remove_dir_all(dir));
    }
}
