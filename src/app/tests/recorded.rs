use super::*;
use crate::app::recorded::Recording;
use serde_json::{Value, json};

const A: &str = "from b import make\n\nvalue = make()\nprint(value)\n";
const B: &str = "def make():\n    return 1\n\n\ndef make():\n    return 2\n";
const ONE: &str = r#"{"at":{"path":"a.py","line":3,"col":8,"text":"value = make()"},"via":"pyright","to":[{"path":"b.py","line":5,"col":4,"text":"def make():"}]}"#;
const TWO: &str = r#"{"at":{"path":"a.py","line":3,"col":8,"text":"value = make()"},"via":"pyright","to":[{"path":"b.py","line":1,"col":4,"text":"def make():"},{"path":"b.py","line":5,"col":4,"text":"def make():"}]}"#;

fn recorded(tag: &str, rows: &str) -> (PathBuf, App) {
    let (dir, mut a) = project_app(
        &format!("recorded-{tag}"),
        &[
            ("a.py", A),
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
    std::fs::write(dir.join("a.py"), "from b import make\n\nother = make()\n").unwrap();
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
    let labels: Vec<String> = (p.window(9).0.into_iter()).map(|r| r.item.label).collect();
    assert_eq!(labels, ["b.py:1: def make():", "b.py:5: def make():"]);
    press(&mut a, KeyCode::Down, KeyModifiers::NONE);
    press(&mut a, KeyCode::Enter, KeyModifiers::NONE);
    assert_eq!(place(&a), ("b.py".into(), 5, 4));
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_recorded_jump_merl_cannot_take_leaves_the_reason_on_the_status_line() {
    let (dir, mut a) = project_app("recorded-refused", &[("src/a.py", A), ("b.py", B)]);
    a.no_external();
    a.recorded = Some(Recording::parse(&ONE.replace("\"a.py\"", "\"src/a.py\"")));
    let a_py = dir.join("src/a.py");
    a.jump_to(&a_py, 4);
    press(&mut a, KeyCode::End, KeyModifiers::NONE);
    press(&mut a, KeyCode::Enter, KeyModifiers::NONE);
    typed(&mut a, "# mine");
    std::fs::remove_dir_all(dir.join("src")).unwrap();
    press(&mut a, KeyCode::Esc, KeyModifiers::NONE);
    let refused = a.message.clone();
    assert!(refused.starts_with("save failed"), "{refused}");
    a.jump_to(&a_py, 3);
    a.col = 8;
    press(&mut a, KeyCode::Char('d'), KeyModifiers::NONE);
    assert_eq!(
        (place(&a), a.message.clone()),
        (("src/a.py".into(), 3, 8), refused)
    );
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

fn at_line(uri: &str, line: usize, character: usize) -> Value {
    let start = json!({ "line": line, "character": character });
    json!({ "uri": uri, "range": { "start": start, "end": start } })
}

fn recorded_by_a_stand_in(
    tag: &str,
    on: impl Fn(&str) -> Value,
    (file, line, col): (&str, usize, usize),
) -> (PathBuf, App, String) {
    use crate::app::served::{RECORD_TO, Servers};
    let (dir, mut a) = recorded(tag, "");
    a.recorded = None;
    let b = std::fs::canonicalize(dir.join("b.py")).unwrap();
    let on = on(&format!("file://{}", b.display()));
    let (mut machine, log) =
        crate::lsp::tests::stand_in::as_pyright(&dir.with_extension("bin"), &on);
    let out = log.with_file_name("d.jsonl");
    machine.env.push((RECORD_TO.into(), out.clone().into()));
    let servers_log = log.with_file_name("servers.log");
    a.background.servers = Some(Servers::new(dir.clone(), machine, servers_log));
    a.jump_to(&dir.join(file), line);
    a.col = col;
    press(&mut a, KeyCode::Char('d'), KeyModifiers::NONE);
    let gives_up = Instant::now() + Duration::from_secs(30);
    while a.searching() {
        assert!(Instant::now() < gives_up, "still {}", a.message);
        std::thread::sleep(Duration::from_millis(5));
        a.tick();
    }
    a.background.servers = None;
    let rows = std::fs::read_to_string(&out).unwrap_or_default();
    (dir, a, rows)
}

fn definition(result: &Value) -> Value {
    json!({ "textDocument/definition": [{ "result": result }] })
}

#[test]
fn what_a_server_answered_is_recorded_and_plays_back_without_it() {
    let inside_make = ("a.py", 3, 10);
    let (dir, mut a, rows) =
        recorded_by_a_stand_in("record", |b| definition(&at_line(b, 4, 4)), inside_make);
    assert_eq!(place(&a), ("b.py".into(), 5, 4), "{}", a.message);
    assert_eq!(rows, format!("{ONE}\n"));

    a.recorded = Some(Recording::parse(&rows));
    a.jump_to(&dir.join("a.py"), 3);
    a.col = 10;
    press(&mut a, KeyCode::Char('d'), KeyModifiers::NONE);
    assert_eq!(place(&a), ("b.py".into(), 5, 4), "{}", a.message);
    assert_eq!(a.message, "make: via pyright");
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_list_a_server_answered_is_recorded_as_one_row_on_a_line_of_its_own() {
    let places = |b: &str| definition(&json!([at_line(b, 0, 4), at_line(b, 4, 4)]));
    let (dir, a, rows) = recorded_by_a_stand_in("record-list", places, ("a.py", 3, 10));
    assert_eq!(a.message, "make: via pyright, 2 declarations");
    assert_eq!(rows, format!("{TWO}\n"));
    std::fs::remove_dir_all(dir).unwrap();
}

fn shown(a: &mut App) -> String {
    let list = a.picker.as_mut().map(|p| {
        p.settle();
        let rows: Vec<String> = (p.window(9).0.iter())
            .map(|r| format!("{:?}", r.item))
            .collect();
        (p.title.clone(), rows)
    });
    let at = (a.rel_path(), a.line, a.col, a.mode);
    format!("{at:?} {:?} {:?} {list:?}", a.message, a.message_path)
}

#[test]
fn a_recording_shows_what_its_server_showed() {
    let jump = |b: &str| definition(&at_line(b, 4, 4));
    let declarations = |b: &str| definition(&json!([at_line(b, 0, 4), at_line(b, 4, 4)]));
    let nothing = |_: &str| definition(&json!([]));
    let implementations = |b: &str| {
        json!({
            "textDocument/definition": [{ "result": [at_line(b, 0, 4)] }],
            "textDocument/implementation": [{ "result": [at_line(b, 4, 4), at_line(b, 1, 4)] }],
        })
    };
    let cases: [(&str, &dyn Fn(&str) -> Value, (&str, usize, usize)); 4] = [
        ("jump", &jump, ("a.py", 3, 10)),
        ("declarations", &declarations, ("a.py", 3, 10)),
        ("nothing", &nothing, ("a.py", 3, 10)),
        ("implementations", &implementations, ("b.py", 1, 4)),
    ];
    for (tag, on, (file, line, col)) in cases {
        let (dir, mut a, rows) =
            recorded_by_a_stand_in(&format!("agree-{tag}"), on, (file, line, col));
        let served = shown(&mut a);
        std::fs::remove_dir_all(dir).unwrap();
        let (dir, mut a) = recorded(&format!("agree-{tag}-played"), &rows);
        a.jump_to(&dir.join(file), line);
        a.col = col;
        press(&mut a, KeyCode::Char('d'), KeyModifiers::NONE);
        assert_eq!(shown(&mut a), served, "{tag}");
        std::fs::remove_dir_all(dir).unwrap();
    }
}

#[test]
fn implementations_a_server_answered_are_recorded_as_implementations() {
    let on_itself = |b: &str| {
        json!({
            "textDocument/definition": [{ "result": [at_line(b, 0, 4)] }],
            "textDocument/implementation": [{ "result": [at_line(b, 4, 4)] }],
        })
    };
    let (dir, a, rows) = recorded_by_a_stand_in("record-impl", on_itself, ("b.py", 1, 4));
    assert_eq!(place(&a), ("b.py".into(), 5, 4), "{}", a.message);
    let row = r#"{"at":{"path":"b.py","line":1,"col":4,"text":"def make():"},"via":"pyright","implementations":true,"to":[{"path":"b.py","line":5,"col":4,"text":"def make():"}]}"#;
    assert_eq!(rows, format!("{row}\n"));
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_recorded_list_of_implementations_says_so() {
    let implementations = TWO.replace(
        r#""via":"pyright","#,
        r#""via":"pyright","implementations":true,"#,
    );
    let (dir, mut a) = recorded("impl-list", &implementations);
    d_on(&mut a, "a.py", "value = |make()");
    assert_eq!(a.message, "make: via pyright, 2 implementations");
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn d_off_a_word_says_so_beside_a_recording() {
    let (dir, mut a) = recorded("no-word", ONE);
    a.jump_to(&dir.join("a.py"), 2);
    press(&mut a, KeyCode::Char('d'), KeyModifiers::NONE);
    assert_eq!(
        (place(&a), a.message.as_str()),
        (("a.py".into(), 2, 0), "no word")
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_row_with_no_places_is_no_answer() {
    let nowhere = ONE.replace(
        r#""to":[{"path":"b.py","line":5,"col":4,"text":"def make():"}]"#,
        r#""to":[]"#,
    );
    let (dir, mut a) = recorded("nowhere", &nowhere);
    d_on(&mut a, "a.py", "value = |make()");
    assert_eq!(
        (place(&a), a.message.as_str()),
        (("a.py".into(), 3, 8), "make: no definition")
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_recorded_line_edited_but_not_saved_is_not_played() {
    let (dir, mut a) = recorded("unsaved", ONE);
    let a_py = dir.join("a.py");
    a.jump_to(&a_py, 3);
    press(&mut a, KeyCode::End, KeyModifiers::NONE);
    press(&mut a, KeyCode::Enter, KeyModifiers::NONE);
    typed(&mut a, "  # mine");
    std::fs::write(&a_py, format!("{A}# theirs\n")).unwrap();
    press(&mut a, KeyCode::Esc, KeyModifiers::NONE);
    assert!(a.conflict, "the edit is left unsaved: {}", a.message);
    a.col = 8;
    press(&mut a, KeyCode::Char('d'), KeyModifiers::NONE);
    assert_eq!(
        (place(&a), a.message.as_str()),
        (("a.py".into(), 3, 8), "make: no definition")
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn d_on_a_deleted_line_says_what_a_server_says_there_though_a_row_sits_at_its_place() {
    use super::review_deleted::{on_deleted, orders_review};
    use crate::app::served::Servers;
    let (dir, mut a) = orders_review("recorded-deleted");
    let service = dir.join("app/services/orders.py");
    on_deleted(
        &mut a,
        &service,
        "get_order_with_items",
        "get_order_with_items",
    );
    let from = a.at();
    let stand_in = crate::lsp::tests::stand_in::as_pyright;
    let (machine, log) = stand_in(&dir.with_extension("bin"), &json!({}));
    let servers_log = log.with_file_name("servers.log");
    a.background.servers = Some(Servers::new(dir.clone(), machine, servers_log));
    press(&mut a, KeyCode::Char('d'), KeyModifiers::NONE);
    let served = (a.at(), a.message.clone());
    a.background.servers = None;
    let spot = |line: usize, col: usize, text: &str| json!({ "path": a.rel_path(), "line": line, "col": col, "text": text });
    let at = spot(a.line + 1, a.col, &a.buf.lines[a.line]);
    let row = json!({ "at": at, "via": "pyright", "to": [spot(1, 0, &a.buf.lines[0])] });
    a.recorded = Some(Recording::parse(&row.to_string()));
    press(&mut a, KeyCode::Char('d'), KeyModifiers::NONE);
    assert_eq!((a.at(), a.message.clone()), served);
    assert_eq!((served.0, served.1.as_str()), (from, "no definition"));
    std::fs::remove_dir_all(dir).unwrap();
}
