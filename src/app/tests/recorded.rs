use super::*;
use crate::app::recorded::Recording;

const B: &str = "def make():\n    return 1\n\n\ndef make():\n    return 2\n";
const ONE: &str = r#"{"at":{"path":"a.py","line":3,"col":8,"text":"value = make()"},"via":"pyright","to":[{"path":"b.py","line":5,"col":4,"text":"def make():"}]}"#;
const TWO: &str = r#"{"at":{"path":"a.py","line":3,"col":8,"text":"value = make()"},"via":"pyright","to":[{"path":"b.py","line":1,"col":4,"text":"def make():"},{"path":"b.py","line":5,"col":4,"text":"def make():"}]}"#;

fn recorded(tag: &str, rows: &str) -> (PathBuf, App) {
    let (dir, mut a) = project_app(
        &format!("recorded-{tag}"),
        &[
            (
                "a.py",
                "from b import make\n\nvalue = make()\nprint(value)\n",
            ),
            ("b.py", B),
            ("README.md", "See [the maker](b.py).\n"),
        ],
    );
    a.no_external();
    a.recorded = Some(Recording::parse(rows));
    (dir, a)
}

fn place(a: &App) -> (String, usize, usize) {
    (a.rel_path(), a.line + 1, a.col)
}

#[test]
fn d_lands_where_the_recording_says_from_anywhere_in_the_word() {
    for col in [8, 10, 12] {
        let (dir, mut a) = recorded(&format!("jump-{col}"), ONE);
        a.jump_to(&dir.join("a.py"), 3);
        a.col = col;
        press(&mut a, KeyCode::Char('d'), KeyModifiers::NONE);
        assert_eq!(place(&a), ("b.py".into(), 5, 4), "{col}");
        assert_eq!(a.message, "make: via pyright", "{col}");
        std::fs::remove_dir_all(dir).unwrap();
    }
}

#[test]
fn a_word_the_recording_lacks_stays_put_though_the_rules_know_it() {
    let (dir, mut a) = recorded("lacks", ONE);
    d_on(&mut a, "a.py", "from b import |make");
    assert_eq!(place(&a), ("a.py".into(), 1, 14));
    assert_eq!(a.message, "make: no definition");
    a.recorded = None;
    d_on(&mut a, "a.py", "from b import |make");
    assert_eq!(a.message, "make: via import b.py, 2 declarations");
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_recording_of_other_text_is_not_played() {
    let (dir, mut a) = recorded("stale-to", ONE);
    std::fs::write(dir.join("b.py"), format!("import os\n{B}")).unwrap();
    d_on(&mut a, "a.py", "value = |make()");
    assert_eq!(place(&a), ("a.py".into(), 3, 8));
    assert_eq!(a.message, "make: no definition");
    std::fs::remove_dir_all(dir).unwrap();

    let (dir, mut a) = recorded("stale-at", ONE);
    std::fs::write(
        dir.join("a.py"),
        "from b import make\n\nother = make()\n",
    )
    .unwrap();
    d_on(&mut a, "a.py", "other = |make()");
    assert_eq!(place(&a), ("a.py".into(), 3, 8));
    assert_eq!(a.message, "make: no definition");
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn several_recorded_places_open_the_list() {
    let (dir, mut a) = recorded("list", TWO);
    d_on(&mut a, "a.py", "value = |make()");
    assert_eq!(a.mode, Mode::Picker(PickerKind::Definitions));
    assert_eq!(a.message, "make: via pyright, 2 declarations");
    let p = a.picker.as_mut().unwrap();
    assert_eq!(p.title, a.message);
    p.settle();
    let labels: Vec<String> = (p.window(9).0.into_iter())
        .map(|r| r.item.label)
        .collect();
    assert_eq!(labels, ["b.py:1: def make():", "b.py:5: def make():"]);
    press(&mut a, KeyCode::Down, KeyModifiers::NONE);
    press(&mut a, KeyCode::Enter, KeyModifiers::NONE);
    assert_eq!(place(&a), ("b.py".into(), 5, 4));
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_markdown_link_opens_beside_a_recording() {
    let (dir, mut a) = recorded("markdown", ONE);
    d_on(&mut a, "README.md", "the maker");
    assert_eq!(a.rel_path(), "b.py", "{}", a.message);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_broken_row_is_no_answer() {
    let rows = format!("not json\n{ONE}\n{{\"at\":1}}\n");
    assert_eq!(Recording::parse(&rows), Recording::parse(ONE));
    assert_eq!(Recording::parse(""), Recording::default());
}

#[test]
fn what_a_server_answered_is_recorded_and_plays_back_without_it() {
    use crate::app::served::{RECORD_TO, Servers};
    let (dir, mut a) = recorded("record", "");
    a.recorded = None;
    let b = std::fs::canonicalize(dir.join("b.py")).unwrap();
    let start = serde_json::json!({ "line": 4, "character": 4 });
    let answer = serde_json::json!({ "uri": format!("file://{}", b.display()),
        "range": { "start": start, "end": start } });
    let on = serde_json::json!({ "textDocument/definition": [{ "result": answer }] });
    let (mut machine, log) =
        crate::lsp::tests::stand_in::as_pyright(&dir.with_extension("bin"), &on);
    let out = log.with_file_name("d.jsonl");
    machine.env.push((RECORD_TO.into(), out.clone().into()));
    let servers_log = log.with_file_name("servers.log");
    a.background.servers = Some(Servers::new(dir.clone(), machine, servers_log));
    let d_inside_make = |a: &mut App| {
        a.jump_to(&dir.join("a.py"), 3);
        a.col = 10;
        press(a, KeyCode::Char('d'), KeyModifiers::NONE);
    };
    d_inside_make(&mut a);
    let gives_up = Instant::now() + Duration::from_secs(30);
    while a.searching() {
        assert!(Instant::now() < gives_up, "still {}", a.message);
        std::thread::sleep(Duration::from_millis(5));
        a.tick();
    }
    assert_eq!(place(&a), ("b.py".into(), 5, 4), "{}", a.message);
    let rows = std::fs::read_to_string(&out).unwrap();
    assert_eq!(rows.trim_end(), ONE);

    a.background.servers = None;
    a.recorded = Some(Recording::parse(&rows));
    d_inside_make(&mut a);
    assert_eq!(place(&a), ("b.py".into(), 5, 4), "{}", a.message);
    assert_eq!(a.message, "make: via pyright");
    std::fs::remove_dir_all(dir).unwrap();
}
