use super::{LONG, Scratch};
use crate::lsp::{Place, Ready, wire};
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[derive(Deserialize)]
struct Set {
    groups: Vec<Group>,
}

#[derive(Deserialize)]
struct Group {
    name: String,
    initialize: Value,
    files: BTreeMap<String, String>,
    cursors: Vec<Cursor>,
}

#[derive(Deserialize)]
struct Cursor {
    name: String,
    file: String,
    text: String,
    line: usize,
    col: usize,
    reply: Value,
    expect: Vec<(String, usize, usize)>,
    known: Option<String>,
}

const OUTSIDE: &str = "$outside";

fn ci_set() -> Set {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/lsp-bench/ci.json");
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn landed(place: &Place, root: &Path, outside: &Path) -> (String, usize, usize) {
    let name = match place.path.strip_prefix(root) {
        Ok(rest) => rest.to_string_lossy().into_owned(),
        Err(_) => match place.path.strip_prefix(outside) {
            Ok(rest) => format!("{OUTSIDE}/{}", rest.to_string_lossy()),
            Err(_) => place.path.to_string_lossy().into_owned(),
        },
    };
    (name, place.line, place.col)
}

fn play(group: &Group, n: usize) -> Vec<String> {
    let s = Scratch::new(&format!("bench-{n}"));
    let root = s.root();
    let outside = s.0.join("outside");
    std::fs::create_dir_all(&outside).unwrap();
    let outside = std::fs::canonicalize(outside).unwrap();
    let on_disk = |name: &str| match name.strip_prefix(OUTSIDE) {
        Some(rest) => outside.join(rest.trim_start_matches('/')),
        None => root.join(name),
    };
    for (name, text) in &group.files {
        let path: PathBuf = on_disk(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
    let replies: Vec<&Value> = group.cursors.iter().map(|c| &c.reply).collect();
    let on = json!({ "initialize": [group.initialize], "textDocument/definition": replies })
        .to_string()
        .replace("$root", &wire::uri(&std::fs::canonicalize(&root).unwrap()))
        .replace(OUTSIDE, &wire::uri(&outside));
    let mut server = s.start_at(&root, &serde_json::from_str(&on).unwrap(), Ready::Initialized);
    let mut wrong = Vec::new();
    for cursor in &group.cursors {
        let file = root.join(&cursor.file);
        let asked = server
            .definition(&file, cursor.text.clone(), cursor.line, cursor.col)
            .unwrap();
        let got: Vec<_> = match asked.answer.recv_timeout(LONG) {
            Ok(places) => places.iter().map(|p| landed(p, &root, &outside)).collect(),
            Err(e) => {
                wrong.push(format!("{} / {}: no answer, {e}", group.name, cursor.name));
                continue;
            }
        };
        match (&cursor.known, got == cursor.expect) {
            (None, false) => wrong.push(format!(
                "{} / {}: expected {:?}, landed {got:?}",
                group.name, cursor.name, cursor.expect
            )),
            (Some(issue), true) => wrong.push(format!(
                "{} / {}: lands now, so {issue} is fixed: take `known` off it",
                group.name, cursor.name
            )),
            _ => {}
        }
    }
    wrong
}

#[test]
fn every_cursor_of_the_in_ci_set_lands_where_the_server_says() {
    let set = ci_set();
    let count: usize = set.groups.iter().map(|g| g.cursors.len()).sum();
    assert!(count >= 24, "the in-CI set shrank to {count} cursors");
    let wrong: Vec<String> = set
        .groups
        .iter()
        .enumerate()
        .flat_map(|(n, g)| play(g, n))
        .collect();
    assert!(
        wrong.is_empty(),
        "{} of {count} cursors did not land where the server said:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}
