use std::path::Path;

use serde::{Deserialize, Serialize};

use super::{App, Kind, MAX_LABEL_TEXT, PickItem, PickerKind, at_label, clip};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Spot {
    pub path: String,
    pub line: usize,
    pub col: usize,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Row {
    pub at: Spot,
    pub via: String,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub implementations: bool,
    pub to: Vec<Spot>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Recording(Vec<Row>);

impl Recording {
    pub fn parse(rows: &str) -> Self {
        Self(
            (rows.lines())
                .filter_map(|row| serde_json::from_str(row).ok())
                .collect(),
        )
    }
}

impl App {
    pub(super) fn define_from_recording(&mut self) -> bool {
        if self.recorded.is_none() || self.kind() == Some(Kind::Markdown) {
            return false;
        }
        if let Some(said) = self.recorded_answer() {
            (self.message, self.message_path) = (said, None);
        }
        true
    }

    pub(super) fn said_on_a_deleted_line(&self) -> Option<String> {
        self.base_place().map(|_| "deleted".into())
    }

    fn recorded_answer(&mut self) -> Option<String> {
        if let Some(said) = self.said_on_a_deleted_line() {
            return Some(said);
        }
        let Some((range, word)) = self.word_here(self.kind()) else {
            return Some("no word".into());
        };
        let (col, word) = (range.start, word.to_owned());
        let here = self.rel_path();
        let row = (self.recorded.iter().flat_map(|r| &r.0)).find(|r| {
            (r.at.path.as_str(), r.at.line, r.at.col) == (here.as_str(), self.line + 1, col)
                && self.still_reads(&r.at)
                && r.to.iter().all(|to| self.still_reads(to))
        });
        let (via, implementations) =
            row.map_or(("", false), |r| (r.via.as_str(), r.implementations));
        let items = (row.iter().flat_map(|r| &r.to))
            .map(|to| item_at(Path::new(&to.path), to.line, to.col, &to.text))
            .collect();
        let (status, answer) = answer_of(&word, via, implementations, items);
        let named = row.and_then(|r| {
            let at = status.rfind(&r.via)?;
            Some(at..at + r.via.len())
        });
        self.message_name = named.clone().map(|at| (status.clone(), at));
        match answer {
            Answer::Nowhere => Some(status),
            Answer::Jump(to) => {
                let path = self.root.join(&to.path);
                self.jump_to_col(&path, to.line, to.col);
                (self.buf.path.as_deref() == Some(path.as_path())).then_some(status)
            }
            Answer::List(items) => {
                self.show_picker(PickerKind::Definitions, items);
                if let Some(p) = &mut self.picker {
                    p.title.clone_from(&status);
                    p.server_at = named;
                }
                Some(status)
            }
        }
    }

    fn still_reads(&self, spot: &Spot) -> bool {
        self.reads(&spot.path, spot.line).as_deref() == Some(spot.text.as_str())
    }

    fn reads(&self, path: &str, line: usize) -> Option<String> {
        let n = line.checked_sub(1)?;
        if path == self.rel_path() {
            return self.buf.lines.get(n).cloned();
        }
        let text = std::fs::read_to_string(self.root.join(path)).ok()?;
        text.lines().nth(n).map(str::to_owned)
    }
}

#[cfg(not(target_family = "wasm"))]
impl App {
    pub(super) fn record(&self, asking: &super::served::Asking, places: &[PickItem]) {
        let servers = self.background.servers.as_ref();
        let Some(out) = servers.and_then(super::served::Servers::records_to) else {
            return;
        };
        let spot = |path: &Path, line: usize, col: usize| {
            let path = self.root.join(path);
            let path = path.strip_prefix(&self.root).ok()?.to_str()?.to_owned();
            let text = self.reads(&path, line)?;
            Some(Spot {
                path,
                line,
                col,
                text,
            })
        };
        let to: Option<Vec<Spot>> = (places.iter())
            .map(|p| spot(&p.path, p.line, p.col))
            .collect();
        let col = self.word_here(self.kind()).map(|(range, _)| range.start);
        let at = col.and_then(|col| spot(&asking.path, self.line + 1, col));
        let (Some(at), Some(to)) = (at, to.filter(|to| !to.is_empty())) else {
            return;
        };
        let row = Row {
            at,
            via: asking.name.clone(),
            implementations: asking.implementations,
            to,
        };
        let file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(out);
        if let (Ok(mut file), Ok(row)) = (file, serde_json::to_string(&row)) {
            drop(std::io::Write::write_all(
                &mut file,
                (row + "\n").as_bytes(),
            ));
        }
    }
}

pub(super) enum Answer {
    Nowhere,
    Jump(PickItem),
    List(Vec<PickItem>),
}

pub(super) fn answer_of(
    word: &str,
    server: &str,
    implementations: bool,
    mut items: Vec<PickItem>,
) -> (String, Answer) {
    let via = format!("{word}: via {server}");
    match items.len() {
        0 => (format!("{word}: no definition"), Answer::Nowhere),
        1 => (via, Answer::Jump(items.remove(0))),
        n => {
            let what = if implementations {
                "implementations"
            } else {
                "declarations"
            };
            (format!("{via}, {n} {what}"), Answer::List(items))
        }
    }
}

pub(super) fn item_at(path: &Path, line: usize, col: usize, text: &str) -> PickItem {
    let head = format!("{}: ", at_label(path, line));
    PickItem {
        label: head.clone() + &clip(text.trim(), MAX_LABEL_TEXT),
        code_at: Some(head.len()),
        path_at: Some(0..path.display().to_string().len()),
        line,
        col,
        deleted: false,
        path: path.to_path_buf(),
    }
}
