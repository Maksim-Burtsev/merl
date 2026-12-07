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
    #[serde(default)]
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
        (self.message, self.message_path) = (self.recorded_answer(), None);
        true
    }

    fn recorded_answer(&mut self) -> String {
        if self.base_place().is_some() {
            return "no definition".into();
        }
        let Some((range, word)) = self.word_here(self.kind()) else {
            return "no word".into();
        };
        let (col, word) = (range.start, word.to_owned());
        let here = self.rel_path();
        let row = (self.recorded.iter().flat_map(|r| &r.0))
            .find(|r| {
                (r.at.path.as_str(), r.at.line, r.at.col) == (here.as_str(), self.line + 1, col)
                    && self.still_reads(&r.at)
                    && r.to.iter().all(|to| self.still_reads(to))
            })
            .cloned();
        let Some(row) = row.filter(|r| !r.to.is_empty()) else {
            return format!("{word}: no definition");
        };
        let via = format!("{word}: via {}", row.via);
        if let [to] = row.to.as_slice() {
            self.jump_to_col(&self.root.join(&to.path), to.line, to.col);
            return via;
        }
        let what = if row.implementations {
            "implementations"
        } else {
            "declarations"
        };
        let status = format!("{via}, {} {what}", row.to.len());
        let items = row.to.iter().map(recorded_item).collect();
        self.show_picker(PickerKind::Definitions, items);
        if let Some(p) = &mut self.picker {
            p.title.clone_from(&status);
        }
        status
    }

    fn still_reads(&self, spot: &Spot) -> bool {
        let Some(n) = spot.line.checked_sub(1) else {
            return false;
        };
        if spot.path == self.rel_path() {
            return self.buf.lines.get(n) == Some(&spot.text);
        }
        std::fs::read_to_string(self.root.join(&spot.path))
            .is_ok_and(|text| text.lines().nth(n) == Some(spot.text.as_str()))
    }
}

fn recorded_item(to: &Spot) -> PickItem {
    let head = format!("{}: ", at_label(Path::new(&to.path), to.line));
    PickItem {
        label: head.clone() + &clip(to.text.trim(), MAX_LABEL_TEXT),
        code_at: Some(head.len()),
        path_at: Some(0..to.path.len()),
        line: to.line,
        col: to.col,
        deleted: false,
        path: to.path.clone().into(),
    }
}
