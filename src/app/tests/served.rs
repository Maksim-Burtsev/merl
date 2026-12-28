use super::review_deleted::{on_deleted, orders_review};
use super::*;
use crate::app::served::{Asking, Refused, Servers};
use crate::lsp::tests::stand_in::{self, got};
use crate::servers::Machine;
use crate::theme::ServerSetting;
use serde_json::{Value, json};

const B: &str = "def make():\n    return 1\n\n\ndef make():\n    return 2\n";

fn serve(a: &mut App, on: &Value) -> PathBuf {
    serve_as(a, on, ("python", "pyright-langserver"))
}

fn serve_as(a: &mut App, on: &Value, server: (&str, &str)) -> PathBuf {
    let (machine, log) = stand_in::as_server(&a.root.with_extension("bin"), on, server);
    let servers_log = log.with_file_name("servers.log");
    a.background.servers = Some(Servers::new(a.root.clone(), machine, servers_log));
    log
}

fn served(tag: &str, on: &Value) -> (PathBuf, App, PathBuf) {
    let (dir, mut a) = project_app(
        &format!("served-{tag}"),
        &[
            (
                "a.py",
                "from b import make\n\nvalue = make()\nprint(value)\n",
            ),
            ("b.py", B),
            ("README.md", "See [the maker](b.py).\n"),
            ("main.go", "package main\n\nfunc main() {}\n"),
        ],
    );
    a.no_external();
    let log = serve(&mut a, on);
    (dir, a, log)
}

fn methods(log: &Path) -> Vec<String> {
    (got(log).iter())
        .filter_map(|m| m["method"].as_str().map(str::to_owned))
        .collect()
}

pub(super) fn pids(log: &Path) -> Vec<u32> {
    (got(log).iter())
        .filter_map(|m| m["pid"].as_u64())
        .map(|p| u32::try_from(p).unwrap())
        .collect()
}

pub(super) fn alive(pid: u32) -> bool {
    std::process::Command::new("ps")
        .args(["-p", &pid.to_string()])
        .stdout(std::process::Stdio::null())
        .status()
        .unwrap()
        .success()
}

pub(super) fn until(what: impl Fn() -> bool) {
    let gives_up = Instant::now() + Duration::from_secs(30);
    while !what() {
        assert!(Instant::now() < gives_up, "never came");
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn tick_until(a: &mut App, done: impl Fn(&App) -> bool) {
    let gives_up = Instant::now() + Duration::from_secs(30);
    while !done(a) {
        assert!(Instant::now() < gives_up, "still {}", a.message);
        std::thread::sleep(Duration::from_millis(5));
        a.tick();
    }
}

fn answered(a: &mut App) {
    tick_until(a, |a| !a.searching());
}

fn counted(a: &mut App) -> Vec<String> {
    (a.counted().into_iter())
        .map(|p| {
            let waited = if p.wait.is_some() { "waited" } else { "-" };
            format!("{}/{}/{}/{waited}", p.outcome.name(), p.language, p.server)
        })
        .collect()
}

fn uri(path: &Path) -> String {
    format!("file://{}", std::fs::canonicalize(path).unwrap().display())
}

fn at_(uri: &str, line: usize, character: usize) -> Value {
    let start = json!({ "line": line, "character": character });
    json!({ "uri": uri, "range": { "start": start, "end": start } })
}

fn from_to(uri: &str, from: (usize, usize), to: (usize, usize)) -> Value {
    let position = |(line, character)| json!({ "line": line, "character": character });
    json!({ "uri": uri, "range": { "start": position(from), "end": position(to) } })
}

fn d_at(a: &mut App, file: &str, line: usize, col: usize) {
    a.jump_to(&a.root.join(file), line + 1);
    a.col = col;
    press(a, KeyCode::Char('d'), KeyModifiers::NONE);
    answered(a);
}

fn asked_for_implementations(log: &Path) -> bool {
    methods(log).contains(&"textDocument/implementation".to_owned())
}

fn definition(result: &Value) -> Value {
    json!({ "textDocument/definition": [{ "result": result }] })
}

#[test]
fn one_place_from_the_server_is_a_jump_that_names_the_server_and_goes_back() {
    let (dir, mut a, _) = served("one", &json!({}));
    serve(&mut a, &definition(&at_(&uri(&dir.join("b.py")), 4, 4)));
    d_on(&mut a, "a.py", "value = make");
    answered(&mut a);
    assert_eq!(a.buf.path.as_deref(), Some(&*dir.join("b.py")));
    assert_eq!((a.line, a.col), (4, 4));
    assert_eq!(a.message, "make: via pyright");
    press(&mut a, KeyCode::Char('['), KeyModifiers::NONE);
    assert_eq!(at(&a), (dir.join("a.py"), 2));
    assert_eq!(counted(&mut a), ["jump/Python/pyright/waited"]);
}

#[test]
fn several_places_open_the_list_once_a_line_without_the_place_under_the_cursor() {
    let (dir, mut a, _) = served("list", &json!({}));
    let (a_py, b) = (uri(&dir.join("a.py")), uri(&dir.join("b.py")));
    let places = json!([
        at_(&b, 4, 4),
        at_(&a_py, 3, 0),
        at_(&b, 0, 5),
        at_(&b, 0, 4),
        from_to(&a_py, (2, 8), (2, 12)),
        from_to(&a_py, (2, 0), (2, 5))
    ]);
    serve(&mut a, &definition(&places));
    d_on(&mut a, "a.py", "value = make");
    answered(&mut a);
    assert_eq!(a.message, "make: via pyright, 4 declarations");
    let (rows, paths): (Vec<String>, Vec<PathBuf>) = {
        let p = a.picker.as_mut().expect("the list");
        p.settle();
        let shown = p.window(9).0;
        let cols: Vec<usize> = shown.iter().map(|r| r.item.col).collect();
        assert_eq!(cols, [5, 4, 0, 0], "a.py:3 is `value`, not `make`");
        (shown.into_iter())
            .map(|r| (r.item.label, r.item.path))
            .unzip()
    };
    let relative = ["b.py", "b.py", "a.py", "a.py"].map(PathBuf::from);
    assert_eq!(paths, relative, "the review's marks look rows up by these");
    assert_eq!(
        rows,
        [
            "b.py:1: def make():",
            "b.py:5: def make():",
            "a.py:3: value = make()",
            "a.py:4: print(value)"
        ]
    );
    assert_eq!(at(&a), (dir.join("a.py"), 2));
    assert_eq!(counted(&mut a), ["list/Python/pyright/waited"]);
}

#[test]
fn a_served_row_in_the_open_file_shows_its_unsaved_text() {
    let (dir, mut a, _) = served("unsaved-row", &json!({}));
    let (a_py, b) = (uri(&dir.join("a.py")), uri(&dir.join("b.py")));
    serve(
        &mut a,
        &definition(&json!([at_(&b, 0, 4), at_(&a_py, 3, 0)])),
    );
    a.jump_to(&dir.join("a.py"), 4);
    press(&mut a, KeyCode::End, KeyModifiers::NONE);
    press(&mut a, KeyCode::Enter, KeyModifiers::NONE);
    typed(&mut a, "  # mine");
    let theirs = "from b import make\n\nvalue = make()\nprint(value)\n# theirs\n";
    std::fs::write(dir.join("a.py"), theirs).unwrap();
    press(&mut a, KeyCode::Esc, KeyModifiers::NONE);
    assert!(a.conflict, "the edit is left unsaved: {}", a.message);
    d_on(&mut a, "a.py", "value = make");
    answered(&mut a);
    let p = a.picker.as_mut().expect("the list");
    p.settle();
    let rows: Vec<String> = (p.window(9).0.into_iter()).map(|r| r.item.label).collect();
    assert_eq!(
        rows,
        ["b.py:1: def make():", "a.py:4: print(value)  # mine"]
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn d_on_the_definition_itself_asks_the_server_for_implementations() {
    let (dir, mut a, log) = served("itself", &json!({}));
    let b = uri(&dir.join("b.py"));
    let on = json!({
        "textDocument/definition": [{ "result": [at_(&b, 0, 4)] }],
        "textDocument/implementation": [{ "result": [at_(&b, 4, 4)] }],
    });
    serve(&mut a, &on);
    d_on(&mut a, "b.py", "^def make");
    answered(&mut a);
    assert!(asked_for_implementations(&log));
    assert_eq!(
        (at(&a), a.message.as_str()),
        ((dir.join("b.py"), 4), "make: via pyright")
    );
    assert_eq!(counted(&mut a), ["jump/Python/pyright/waited"]);
}

fn rewrite(file: &Path, text: &str, mode: u32) {
    let to = |m| std::os::unix::fs::PermissionsExt::from_mode(m);
    std::fs::set_permissions(file, to(0o644)).unwrap();
    std::fs::write(file, text).unwrap();
    std::fs::set_permissions(file, to(mode)).unwrap();
}

#[test]
fn a_file_rewritten_while_d_waits_drops_the_press_and_the_next_d_lands() {
    let cases: [(_, _, _, _, &[u64]); 3] = [
        ("itself", 0, (0, 4), 800, &[0, 3]),
        ("another-line", 0, (4, 4), 800, &[0, 3]),
        ("loading", 1500, (7, 4), 0, &[3]),
    ];
    let both = cases.iter().flat_map(|case| [(case, 0o444), (case, 0o644)]);
    for (&(case, starts_ms, (line, col), answers_ms, asked), mode) in both {
        let tag = format!("rewritten-{case}-{mode:o}");
        let (dir, mut a, _) = served(&tag, &json!({}));
        let file = dir.join("b.py");
        let b = uri(&file);
        let log = serve(
            &mut a,
            &json!({
                "initialize": [{ "result": { "capabilities": stand_in::capabilities() },
                    "after_ms": starts_ms }],
                "textDocument/definition": [
                    { "result": at_(&b, line, col), "after_ms": answers_ms },
                    { "result": at_(&b, 7, 4) },
                ],
                "textDocument/implementation": [{ "result": at_(&b, 7, 4) }],
            }),
        );
        let asked_from = || -> Vec<u64> {
            (got(&log).iter())
                .filter(|m| m["method"] == "textDocument/definition")
                .map(|m| m["params"]["position"]["line"].as_u64().unwrap())
                .collect()
        };
        rewrite(&file, B, mode);
        d_on(&mut a, "b.py", "^def make");
        until(|| starts_ms > 0 || !asked_from().is_empty());
        assert!(a.searching(), "{tag}: {}", a.message);
        assert_eq!(a.buf.readonly.is_some(), mode == 0o444, "{tag}");

        rewrite(&file, &format!("def other():\n    return 0\n\n{B}"), mode);
        a.reload(false);
        a.tick();
        assert!(!a.searching(), "{tag}: {}", a.message);
        assert_eq!(
            (at(&a), a.col, a.message.as_str()),
            ((file.clone(), 0), 4, "reloaded"),
            "{tag}"
        );

        d_on(&mut a, "b.py", "^def make");
        answered(&mut a);
        assert_eq!(
            (at(&a), a.message.as_str()),
            ((file, 7), "make: via pyright"),
            "{tag}"
        );
        assert_eq!(asked_from(), asked, "{tag}");
        assert!(!asked_for_implementations(&log), "{tag}");
        assert_eq!(
            counted(&mut a),
            [
                "dropped/Python/pyright/waited",
                "jump/Python/pyright/waited"
            ],
            "{tag}"
        );
    }
}

#[test]
fn ctrl_r_on_an_unchanged_file_keeps_the_d_that_waits() {
    let (dir, mut a, _) = served("reread", &json!({}));
    let b = uri(&dir.join("b.py"));
    let answer = json!({ "result": at_(&b, 4, 4), "after_ms": 800 });
    serve(&mut a, &json!({ "textDocument/definition": [answer] }));
    d_on(&mut a, "b.py", "^def make");
    press(&mut a, KeyCode::Char('r'), KeyModifiers::CONTROL);
    a.tick();
    assert!(a.searching(), "{}", a.message);
    answered(&mut a);
    assert_eq!(
        (at(&a), a.message.as_str()),
        ((dir.join("b.py"), 4), "make: via pyright")
    );
}

#[test]
fn d_anywhere_in_the_definition_s_name_asks_for_implementations_but_for_itself() {
    for col in [4, 6, 8] {
        let (dir, mut a, _) = served(&format!("in-name-{col}"), &json!({}));
        let b = uri(&dir.join("b.py"));
        let name = from_to(&b, (0, 4), (0, 8));
        let on = json!({
            "textDocument/definition": [{ "result": [name] }],
            "textDocument/implementation": [{ "result": [name, at_(&b, 4, 4)] }],
        });
        let log = serve(&mut a, &on);
        d_at(&mut a, "b.py", 0, col);
        assert!(asked_for_implementations(&log), "from column {col}");
        assert_eq!(
            (at(&a), a.message.as_str()),
            ((dir.join("b.py"), 4), "make: via pyright"),
            "from column {col}"
        );
    }
}

#[test]
fn d_right_after_a_word_asks_at_its_last_letter_and_on_the_word_where_the_cursor_is() {
    let (dir, mut a, log) = served("word-end", &json!({}));
    std::fs::write(dir.join("a.py"), "'\u{e9}', make()\nmake\n").unwrap();
    for (line, col, asked) in [
        (0, 6, 5),
        (0, 8, 7),
        (0, 9, 8),
        (0, 10, 8),
        (1, 0, 0),
        (1, 4, 3),
    ] {
        d_at(&mut a, "a.py", line, col);
        let sent = got(&log);
        let last = sent
            .iter()
            .rfind(|m| m["method"] == "textDocument/definition");
        let position = &last.unwrap()["params"]["position"];
        let sent = (&position["line"], &position["character"]);
        assert_eq!(
            sent,
            (&json!(line), &json!(asked)),
            "the cursor at {line}:{col}"
        );
    }
}

#[test]
fn a_definition_on_the_cursor_s_line_at_another_word_is_a_jump_along_the_line() {
    let code = "ys = [y for y in range(3)]\ndouble = lambda x:x\n";
    for (line, col, name, lands, said) in [
        (0, 6, (12, 13), 12, "y: via pyright"),
        (1, 18, (16, 17), 16, "x: via pyright"),
        (0, 12, (0, 2), 0, "y: via pyright"),
    ] {
        let tag = format!("served-same-line-{line}-{col}");
        let (dir, mut a) = project_app(&tag, &[("c.py", code)]);
        a.no_external();
        let c = uri(&dir.join("c.py"));
        let place = from_to(&c, (line, name.0), (line, name.1));
        let on = json!({
            "textDocument/definition": [{ "result": [place] }],
            "textDocument/implementation": [{ "result": [] }],
        });
        let log = serve(&mut a, &on);
        d_at(&mut a, "c.py", line, col);
        assert_eq!((a.line, a.col, a.message.as_str()), (line, lands, said));
        assert!(!asked_for_implementations(&log), "{said} from {col}");
        assert_eq!(counted(&mut a), ["jump/Python/pyright/waited"]);
    }
}

#[test]
fn d_on_a_definition_named_beyond_ascii_asks_for_implementations() {
    let (dir, mut a) = project_app("served-beyond-ascii", &[("g.py", "größe = 1\n")]);
    a.no_external();
    let g = uri(&dir.join("g.py"));
    let on = json!({
        "textDocument/definition": [{ "result": [from_to(&g, (0, 0), (0, 5))] }],
        "textDocument/implementation": [{ "result": [] }],
    });
    let log = serve(&mut a, &on);
    d_at(&mut a, "g.py", 0, "größ".len());
    assert!(asked_for_implementations(&log));
    assert_eq!((a.col, a.message.as_str()), (6, "e: no definition"));
}

#[test]
fn a_server_that_answers_with_the_whole_declaration_is_on_itself_on_the_first_line_only() {
    let code = "def make():\n    return make()\n";
    for (line, col, implementations, lands) in [(0, 4, true, (1, 0)), (1, 11, false, (0, 0))] {
        let tag = format!("served-whole-{line}");
        let (dir, mut a) = project_app(&tag, &[("r.py", code)]);
        a.no_external();
        let r = uri(&dir.join("r.py"));
        let on = json!({
            "textDocument/definition": [{ "result": [from_to(&r, (0, 0), (1, 17))] }],
            "textDocument/implementation": [{ "result": [at_(&r, 1, 0)] }],
        });
        let log = serve(&mut a, &on);
        d_at(&mut a, "r.py", line, col);
        assert_eq!(asked_for_implementations(&log), implementations);
        assert_eq!((a.line, a.col), lands, "from line {line}");
    }
}

#[test]
fn a_shell_function_answered_whole_is_landed_on_at_its_name() {
    let code = "make() { make; }

function other {
    other
}
foo-bar() (
  foo-bar
)
x=${x:-2}
other
y=$(y 1)
";
    let (one_line, keyword) = (((0, 0), (0, 16)), ((2, 0), (4, 1)));
    let (hyphen, variable) = (((5, 0), (7, 1)), ((8, 0), (8, 9)));
    for (what, at, (from, to), lands, said) in [
        (
            "a call after `function`",
            (3, 4),
            keyword,
            (2, 9),
            "other: via",
        ),
        (
            "a recursive call on the first line",
            (0, 9),
            one_line,
            (0, 0),
            "make: via",
        ),
        (
            "the name in the definition",
            (0, 2),
            one_line,
            (0, 2),
            "make: no definition",
        ),
        (
            "the name after `function`",
            (2, 11),
            keyword,
            (2, 11),
            "other: no definition",
        ),
        (
            "a part of a hyphenated name",
            (6, 7),
            hyphen,
            (5, 0),
            "bar: via",
        ),
        (
            "a part of it in the definition",
            (5, 5),
            hyphen,
            (5, 5),
            "bar: no definition",
        ),
        (
            "a variable in its own assignment",
            (8, 5),
            variable,
            (8, 5),
            "x: no definition",
        ),
        (
            "a variable set from a command of its name",
            (10, 4),
            ((10, 0), (10, 8)),
            (10, 4),
            "y: no definition",
        ),
        (
            "an answer without the word",
            (9, 0),
            ((2, 0), (2, 0)),
            (2, 0),
            "other: via",
        ),
    ] {
        let tag = format!("served-shell-name-{}-{}", at.0, at.1);
        let (dir, mut a) = project_app(&tag, &[("b.sh", code)]);
        a.no_external();
        let b = uri(&dir.join("b.sh"));
        let on = definition(&from_to(&b, from, to));
        serve_as(&mut a, &on, ("bash", "bash-language-server"));
        d_at(&mut a, "b.sh", at.0, at.1);
        assert_eq!((a.line, a.col), lands, "{what}");
        assert!(a.message.starts_with(said), "{what}: {}", a.message);
    }
}

#[test]
fn an_indented_or_unrelated_shell_function_lands_by_the_same_rule() {
    let code = "make() { make; }\nother\n  function inner {\n    inner\n  }\n";
    let (one_line, indented) = (((0, 0), (0, 16)), ((2, 2), (4, 3)));
    for (i, (what, at, (from, to), lands, said)) in [
        (
            "an answer on another function",
            (1, 0),
            one_line,
            (0, 0),
            "other: via",
        ),
        (
            "an indented function",
            (3, 4),
            indented,
            (2, 11),
            "inner: via",
        ),
        (
            "the name of an indented function",
            (2, 15),
            indented,
            (2, 15),
            "inner: no definition",
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let tag = format!("served-shell-indented-{i}");
        let (dir, mut a) = project_app(&tag, &[("b.sh", code)]);
        a.no_external();
        let b = uri(&dir.join("b.sh"));
        let on = definition(&from_to(&b, from, to));
        serve_as(&mut a, &on, ("bash", "bash-language-server"));
        d_at(&mut a, "b.sh", at.0, at.1);
        assert_eq!((a.line, a.col), lands, "{what}");
        assert!(a.message.starts_with(said), "{what}: {}", a.message);
    }
}

#[test]
fn a_non_shell_function_answered_whole_keeps_its_start() {
    let code = "function make() {\n  return make()\n}\n";
    let (dir, mut a) = project_app("served-ts-whole", &[("a.ts", code)]);
    a.no_external();
    let ts = uri(&dir.join("a.ts"));
    let on = definition(&from_to(&ts, (0, 0), (2, 1)));
    serve_as(&mut a, &on, ("typescript", "typescript-language-server"));
    d_at(&mut a, "a.ts", 1, 9);
    assert_eq!((a.line, a.col), (0, 0));
}

#[test]
fn the_list_s_title_marks_its_server_even_when_the_status_line_adds_a_note() {
    let files = [
        ("use.c", "int main(void) { return twice(1); }\n"),
        (
            "util.h",
            "int twice(int);\nint twice(int x) { return x * 2; }\n",
        ),
    ];
    let (dir, mut a) = project_app("served-title-lacking", &files);
    a.no_external();
    let util = uri(&dir.join("util.h"));
    let on = definition(&json!([at_(&util, 0, 4), at_(&util, 1, 4)]));
    serve_as(&mut a, &on, ("c", "commands"));
    d_on(&mut a, "use.c", "return twice");
    answered(&mut a);
    assert_eq!(
        a.message,
        "twice: via commands, 2 declarations, no compile commands"
    );
    let picker = a.picker.as_ref().unwrap();
    assert_eq!(
        picker.title.get(picker.server_at.clone().unwrap()),
        Some("commands")
    );
}

#[test]
fn a_press_while_the_server_loads_is_held_and_lands_when_it_answers() {
    let (dir, mut a, _) = served("loading", &json!({}));
    let b = uri(&dir.join("b.py"));
    let on = json!({
        "initialize": [{ "result": { "capabilities": stand_in::capabilities() }, "after_ms": 1500 }],
        "textDocument/definition": [{ "result": at_(&b, 4, 4) }],
    });
    serve(&mut a, &on);
    d_on(&mut a, "a.py", "value = make");
    assert!(a.searching());
    assert_eq!(a.message, "searching… pyright is loading");
    answered(&mut a);
    assert_eq!(
        (at(&a), a.message.as_str()),
        ((dir.join("b.py"), 4), "make: via pyright")
    );
    let pressed = a.counted();
    assert_eq!(pressed.len(), 1, "the landing is not a press of its own");
    let waited = pressed[0].wait.unwrap();
    assert!(waited >= Duration::from_millis(1500), "{waited:?}");
}

#[test]
fn a_held_press_keeps_saying_the_server_loads_between_its_progress_reports() {
    let (dir, mut a, _) = served("progress", &json!({}));
    let b = uri(&dir.join("b.py"));
    let progress = |kind: &str| {
        json!({ "jsonrpc": "2.0", "method": "$/progress",
            "params": { "token": "index", "value": { "kind": kind } } })
    };
    let on = json!({
        "initialize": [{ "result": { "capabilities": stand_in::capabilities() }, "after_ms": 400,
            "send": [progress("begin")] }],
        "initialized": [{ "send": [progress("end")] }],
        "textDocument/definition": [{ "result": at_(&b, 4, 4), "after_ms": 600 }],
    });
    serve(&mut a, &on);
    d_on(&mut a, "a.py", "value = make");
    let mut said = vec![a.message.clone()];
    while a.searching() {
        std::thread::sleep(Duration::from_millis(5));
        a.tick();
        if said.last() != Some(&a.message) {
            said.push(a.message.clone());
        }
    }
    assert_eq!(said, ["searching… pyright is loading", "make: via pyright"]);
}

#[test]
fn esc_drops_a_press_held_while_the_server_loads() {
    let (dir, mut a, log) = served("esc", &json!({}));
    let b = uri(&dir.join("b.py"));
    let on = json!({
        "initialize": [{ "result": { "capabilities": stand_in::capabilities() }, "after_ms": 800 }],
        "textDocument/definition": [{ "result": at_(&b, 4, 4) }],
    });
    serve(&mut a, &on);
    d_on(&mut a, "a.py", "value = make");
    assert!(a.searching());
    press(&mut a, KeyCode::Esc, KeyModifiers::NONE);
    assert!(!a.searching());
    assert_eq!(a.message, "");
    until(|| methods(&log).contains(&"initialized".to_owned()));
    for _ in 0..40 {
        a.tick();
        std::thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(at(&a), (dir.join("a.py"), 2));
    assert!(!methods(&log).contains(&"textDocument/definition".to_owned()));
    assert_eq!(counted(&mut a), ["dropped/Python/pyright/waited"]);
}

#[test]
fn with_no_server_installed_d_stays_and_says_so_without_the_rules() {
    let (dir, mut a, _) = served("missing", &json!({}));
    let machine = Machine {
        home: None,
        env: Vec::new(),
        toolchains: Vec::new(),
        config: HashMap::from([(
            "python".to_owned(),
            ServerSetting::Command("/nowhere/pyright-langserver".into()),
        )]),
    };
    a.background.servers = Some(Servers::new(dir.clone(), machine, dir.join("servers.log")));
    d_on(&mut a, "a.py", "value = make");
    assert_eq!(
        (at(&a), a.message.as_str()),
        ((dir.join("a.py"), 2), "no language server for Python")
    );
    d_on(&mut a, "main.go", "func main");
    assert_eq!(a.message, "no language server for Go");
    assert!(!a.searching());
    assert_eq!(counted(&mut a), ["no server/Python//-", "no server/Go//-"]);
}

#[test]
fn a_server_with_no_answer_leaves_the_cursor_and_says_no_definition() {
    let (dir, mut a, _) = served("silent", &definition(&Value::Null));
    d_on(&mut a, "a.py", "value = make");
    answered(&mut a);
    assert_eq!(
        (at(&a), a.message.as_str()),
        ((dir.join("a.py"), 2), "make: no definition")
    );
    assert_eq!(counted(&mut a), ["no answer/Python/pyright/waited"]);
}

#[test]
fn a_server_s_error_leaves_the_cursor_and_says_the_server_failed() {
    let error = json!({ "code": -32603, "message": "boom" });
    let on = json!({ "textDocument/definition": [{ "error": error }] });
    let (dir, mut a, _) = served("error", &on);
    d_on(&mut a, "a.py", "value = make");
    answered(&mut a);
    assert_eq!(
        (at(&a), a.message.as_str()),
        ((dir.join("a.py"), 2), "make: pyright failed")
    );
    assert_eq!(counted(&mut a), ["failed/Python/pyright/waited"]);
}

#[test]
fn an_error_to_implementations_on_the_definition_itself_says_no_definition_and_is_logged() {
    let (dir, mut a, log) = served("impl-error", &json!({}));
    let b = uri(&dir.join("b.py"));
    let error = json!({ "code": 0, "message": "make is a var, not a type" });
    let on = json!({
        "textDocument/definition": [{ "result": [at_(&b, 0, 4)] }],
        "textDocument/implementation": [{ "error": error }],
    });
    serve(&mut a, &on);
    d_on(&mut a, "b.py", "^def make");
    answered(&mut a);
    assert!(asked_for_implementations(&log));
    assert_eq!(
        (at(&a), a.message.as_str()),
        ((dir.join("b.py"), 0), "make: no definition")
    );
    assert_eq!(counted(&mut a), ["no answer/Python/pyright/waited"]);
    let servers_log = std::fs::read_to_string(log.with_file_name("servers.log")).unwrap();
    assert!(
        servers_log.contains("make is a var, not a type"),
        "{servers_log}"
    );
}

#[test]
fn d_on_the_definition_with_a_server_that_lists_no_implementations_says_no_definition() {
    let (dir, mut a, log) = served("no-impl", &json!({}));
    let b = uri(&dir.join("b.py"));
    let on = json!({
        "initialize": [{ "result": { "capabilities": { "definitionProvider": true } } }],
        "textDocument/definition": [{ "result": [at_(&b, 0, 4)] }],
        "textDocument/implementation": [{ "result": [at_(&b, 4, 4)] }],
    });
    serve(&mut a, &on);
    d_on(&mut a, "b.py", "^def make");
    answered(&mut a);
    assert_eq!(
        (at(&a), a.message.as_str()),
        ((dir.join("b.py"), 0), "make: no definition")
    );
    assert!(!methods(&log).contains(&"textDocument/implementation".to_owned()));
}

#[test]
fn a_server_that_dies_says_it_exited_and_the_next_d_starts_it_again() {
    let (dir, mut a, log) = served(
        "died",
        &json!({ "textDocument/definition": [{ "exit": 1, "silent": true }] }),
    );
    d_on(&mut a, "a.py", "value = make");
    answered(&mut a);
    assert_eq!(
        (at(&a), a.message.as_str()),
        ((dir.join("a.py"), 2), "pyright exited")
    );
    press(&mut a, KeyCode::Char('d'), KeyModifiers::NONE);
    answered(&mut a);
    assert_eq!(a.message, "pyright exited");
    assert_eq!(pids(&log).len(), 2, "started once more");
    assert_eq!(counted(&mut a), ["died/Python/pyright/waited"; 2]);
}

#[test]
fn a_typescript_server_that_finds_no_typescript_says_so_on_every_d() {
    let files = [("app.ts", "const a = 1\nconst b = a\n")];
    let said_after = |tag: &str, refusal: &str| {
        let (_, mut a) = project_app(tag, &files);
        a.no_external();
        let error = json!({ "code": -32603, "message": refusal });
        let on = json!({ "initialize": [{ "error": error }] });
        let log = serve_as(&mut a, &on, TYPESCRIPT_SERVER);
        let said = [(); 3].map(|()| {
            d_on(&mut a, "app.ts", "const b = a");
            answered(&mut a);
            a.message.clone()
        });
        assert_eq!(pids(&log).len(), 2, "left down after its second death");
        assert_eq!(
            counted(&mut a),
            [
                "died/TypeScript/typescript-language-server/waited",
                "died/TypeScript/typescript-language-server/waited",
                "died/TypeScript/typescript-language-server/-",
            ]
        );
        let marked = (a.message_name.as_ref()).and_then(|(m, at)| m.get(at.clone()));
        assert_eq!(marked, Some(TYPESCRIPT_SERVER.1));
        said
    };
    let none = "Request initialize failed with message: Could not find a valid TypeScript installation. Please ensure that the \"typescript\" dependency is installed in the workspace or that a valid `tsserver.path` is specified. Exiting.";
    assert_eq!(
        said_after("served-without-ts", none),
        ["no TypeScript for typescript-language-server"; 3]
    );
    assert_eq!(
        said_after("served-refused", "Request initialize failed"),
        ["typescript-language-server exited"; 3]
    );
    for (tag, remove_program) in [
        ("served-cleared-exit", false),
        ("served-cleared-spawn", true),
    ] {
        let (_, mut a) = project_app(tag, &files);
        a.no_external();
        let error = json!({ "code": -32603, "message": none });
        let on = json!({ "initialize": [{ "error": error }] });
        serve_as(&mut a, &on, TYPESCRIPT_SERVER);
        d_on(&mut a, "app.ts", "const b = a");
        answered(&mut a);
        assert_eq!(a.message, "no TypeScript for typescript-language-server");
        let bin = a.root.with_extension("bin").join(TYPESCRIPT_SERVER.1);
        std::fs::remove_file(&bin).unwrap();
        if !remove_program {
            use std::os::unix::fs::PermissionsExt;
            std::fs::write(&bin, "#!/bin/sh\nexit 1\n").unwrap();
            std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        for _ in 0..2 {
            d_on(&mut a, "app.ts", "const b = a");
            answered(&mut a);
            assert_eq!(a.message, "typescript-language-server exited", "{tag}");
        }
    }
}

#[test]
fn a_markdown_link_opens_its_file_with_no_server() {
    let (dir, mut a, log) = served("markdown", &json!({}));
    d_on(&mut a, "README.md", "the maker");
    assert_eq!(a.buf.path.as_deref(), Some(&*dir.join("b.py")));
    assert_eq!(pids(&log).len(), 0, "a server started");
    assert_eq!(counted(&mut a), [""; 0], "no server was asked");
}

#[test]
fn with_the_setting_off_d_counts_nothing() {
    let (_, mut a) = project_app("served-off", &[("a.py", "def make():\n    make()\n")]);
    a.no_external();
    d_on(&mut a, "a.py", "    make");
    assert_eq!(a.line, 0, "the rules answered");
    assert_eq!(counted(&mut a), [""; 0]);
}

#[test]
fn a_press_held_when_merl_quits_counts_as_dropped() {
    let on = json!({ "initialize": [{ "result": { "capabilities": {} }, "after_ms": 800 }] });
    let (_, mut a, _) = served("quit-held", &on);
    d_on(&mut a, "a.py", "value = make");
    assert!(a.searching());
    assert_eq!(counted(&mut a), ["dropped/Python/pyright/waited"]);
    assert!(!a.searching());
}

#[test]
fn a_press_dropped_by_a_d_in_another_file_keeps_the_language_it_was_pressed_in() {
    let on = json!({ "initialize": [{ "result": { "capabilities": {} }, "after_ms": 800 }] });
    let (_, mut a, _) = served("dropped-elsewhere", &on);
    d_on(&mut a, "a.py", "value = make");
    assert!(a.searching());
    d_on(&mut a, "main.go", "func main");
    assert_eq!(
        counted(&mut a),
        ["dropped/Python/pyright/waited", "no server/Go//-"]
    );
}

#[test]
fn the_wait_ends_when_the_server_answers_not_when_help_is_closed() {
    let (dir, mut a, _) = served("help-open", &json!({}));
    let b = dir.join("b.py");
    let answer =
        json!({ "jsonrpc": "2.0", "id": stand_in::FIRST_ASK, "result": at_(&uri(&b), 4, 4) });
    let then_asks = json!({ "jsonrpc": "2.0", "id": 7, "method": "workspace/configuration",
        "params": { "items": [] } });
    let on = json!({
        "textDocument/definition": [{ "silent": true }],
        "textDocument/didOpen": [{}, { "send": [answer, then_asks] }],
    });
    let log = serve(&mut a, &on);
    let pressed = Instant::now();
    d_on(&mut a, "a.py", "value = make");
    assert!(a.searching(), "the server is silent until b.py is shown");
    press(&mut a, KeyCode::Char('?'), KeyModifiers::NONE);
    until(|| methods(&log).contains(&"textDocument/definition".to_owned()));
    let servers = a.background.servers.as_mut().unwrap();
    servers.show(&b, B.into(), Instant::now());
    until(|| {
        got(&log)
            .iter()
            .any(|m| m["method"].is_null() && m["id"] == 7)
    });
    a.tick();
    let answered_by = pressed.elapsed();
    while pressed.elapsed() <= answered_by * 2 {
        std::thread::sleep(Duration::from_millis(10));
        a.tick();
    }
    assert!(a.searching(), "the answer waits for Help to close");
    press(&mut a, KeyCode::Char('?'), KeyModifiers::NONE);
    answered(&mut a);
    assert_eq!(at(&a), (b, 4));
    let waited = a.counted()[0].wait.unwrap();
    assert!(waited <= answered_by, "{waited:?} of {answered_by:?}");
}

#[test]
fn d_on_no_word_counts_nothing_and_an_unsaved_buffer_has_no_server() {
    let (dir, mut a, _) = served("no-word", &json!({}));
    a.jump_to(&dir.join("a.py"), 2);
    press(&mut a, KeyCode::Char('d'), KeyModifiers::NONE);
    assert_eq!(a.message, "no word");
    assert_eq!(counted(&mut a), [""; 0]);
    a.jump_to(&dir.join("a.py"), 3);
    a.buf.path = None;
    press(&mut a, KeyCode::Char('d'), KeyModifiers::NONE);
    assert_eq!(a.message, "no language server for Python");
    assert_eq!(counted(&mut a), ["no server/Python//-"]);
}

#[test]
fn the_file_of_presses_holds_no_word_and_no_path() {
    let (dir, mut a, _) = served("no-names", &json!({}));
    serve(&mut a, &definition(&at_(&uri(&dir.join("b.py")), 4, 4)));
    d_on(&mut a, "a.py", "value = make");
    answered(&mut a);
    let file = dir.with_extension("state").join("d.tsv");
    crate::d_count::add(&file, 0, "main", &a.counted()).unwrap();
    let text = std::fs::read_to_string(&file).unwrap();
    let mut row: Vec<&str> = text.lines().nth(1).unwrap().split('\t').collect();
    assert!(row[4].parse::<u64>().is_ok(), "{row:?}");
    row[4] = "N";
    assert_eq!(
        row,
        ["1970-01-01", "jump", "Python", "pyright", "N", "main"]
    );
    for name in ["make", "a.py", "b.py", "served-no-names"] {
        assert!(!text.contains(name), "{name} in {text}");
    }
}

#[test]
fn d_on_a_deleted_line_or_file_in_review_says_deleted_unless_servers_are_off() {
    let (dir, mut a) = orders_review("served-deleted");
    let log = serve(&mut a, &json!({}));
    let service = dir.join("app/services/orders.py");
    let legacy = dir.join("app/legacy.py");
    let on_line = |a: &mut App| {
        on_deleted(a, &service, "get_order_with_items", "get_order_with_items");
    };
    let on_file = |a: &mut App| {
        a.jump_to(&legacy, 2);
        a.col = a.line_str().find("key").unwrap();
    };
    for go in [&on_line as &dyn Fn(&mut App), &on_file] {
        go(&mut a);
        let from = (a.buf.path.clone(), a.at());
        press(&mut a, KeyCode::Char('d'), KeyModifiers::NONE);
        let here = (a.buf.path.clone(), a.at());
        assert_eq!((here, a.message.as_str()), (from, "deleted"));
    }
    assert!(!methods(&log).contains(&"textDocument/definition".to_owned()));
    assert_eq!(counted(&mut a), ["deleted/Python//-"; 2]);
    a.background.servers = None;
    on_line(&mut a);
    press(&mut a, KeyCode::Char('d'), KeyModifiers::NONE);
    assert_eq!(
        a.line_str(),
        "    def get_order_with_items(self, order_id):",
        "{}",
        a.message
    );
    on_file(&mut a);
    press(&mut a, KeyCode::Char('d'), KeyModifiers::NONE);
    assert_eq!(a.line_str(), "def get(key):", "{}", a.message);
    drop(std::fs::remove_dir_all(dir));
}

#[test]
fn showing_a_file_starts_its_server_and_opens_the_file_there() {
    let (dir, mut a, log) = served("shown", &json!({}));
    a.jump_to(&dir.join("a.py"), 1);
    a.tick();
    until(|| methods(&log).contains(&"textDocument/didOpen".to_owned()));
    let opened = got(&log)
        .into_iter()
        .find(|m| m["method"] == "textDocument/didOpen");
    let opened = opened.unwrap();
    assert_eq!(
        opened["params"]["textDocument"]["text"],
        "from b import make\n\nvalue = make()\nprint(value)\n"
    );
}

#[test]
fn no_server_is_left_once_merl_quits_or_panics() {
    for panics in [false, true] {
        let (dir, mut a, log) = served(&format!("quit-{panics}"), &json!({}));
        a.jump_to(&dir.join("a.py"), 1);
        a.tick();
        until(|| !pids(&log).is_empty());
        let pid = pids(&log)[0];
        assert!(alive(pid));
        if panics {
            let quit = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
                let _held = a;
                panic!("merl panics");
            }));
            assert!(quit.is_err());
        } else {
            drop(a);
        }
        assert!(!alive(pid), "pid {pid} outlived merl");
    }
}

fn nested(n: usize) -> String {
    (1..=n).map(|k| format!("p{k}/")).collect()
}

fn projects(tag: &str, on: &Value) -> (PathBuf, App, PathBuf) {
    let files: Vec<(String, &str)> = (1..=4)
        .flat_map(|n| {
            [
                (format!("{}pyproject.toml", nested(n)), ""),
                (format!("{}m.py", nested(n)), "x = 1\n"),
            ]
        })
        .collect();
    let files: Vec<(&str, &str)> = files.iter().map(|(p, t)| (p.as_str(), *t)).collect();
    let (dir, mut a) = project_app(&format!("served-{tag}"), &files);
    let log = serve(&mut a, on);
    (dir, a, log)
}

fn shown(servers: &mut Servers, dir: &Path, n: usize, now: Instant) {
    servers.show(
        &dir.join(format!("{}m.py", nested(n))),
        "x = 1\n".into(),
        now,
    );
}

fn asked_in(servers: &mut Servers, dir: &Path, n: usize) -> Asking {
    let path = dir.join(format!("{}m.py", nested(n)));
    let Ok(asking) = servers.ask(&path, "x = 1\n".into(), (0, 0), "x".into(), false) else {
        panic!("no server for p{n}");
    };
    asking
}

#[test]
fn a_fourth_nested_project_stops_the_server_asked_longest_ago() {
    let (dir, mut a, log) = projects("fourth", &json!({}));
    let servers = a.background.servers.as_mut().unwrap();
    let now = Instant::now();
    for n in 1..=3 {
        shown(servers, &dir, n, now);
        until(|| pids(&log).len() == n);
    }
    drop(asked_in(servers, &dir, 1));
    shown(servers, &dir, 4, now);
    until(|| pids(&log).len() == 4);
    let p = pids(&log);
    until(|| !alive(p[1]));
    assert!([p[0], p[2], p[3]].iter().all(|&pid| alive(pid)), "{p:?}");
}

#[test]
fn a_server_not_asked_for_ten_minutes_stops_and_waits_for_d_not_for_a_file() {
    let (dir, mut a, log) = projects("idle", &json!({}));
    let servers = a.background.servers.as_mut().unwrap();
    let now = Instant::now();
    shown(servers, &dir, 1, now);
    until(|| pids(&log).len() == 1);
    servers.tick(now + Duration::from_secs(599), None);
    assert!(alive(pids(&log)[0]), "stopped before ten minutes");
    servers.tick(now + Duration::from_secs(601), None);
    until(|| !alive(pids(&log)[0]));
    shown(servers, &dir, 1, now);
    std::thread::sleep(Duration::from_millis(800));
    assert_eq!(pids(&log).len(), 1, "a file shown started it again");
    drop(asked_in(servers, &dir, 1));
    until(|| pids(&log).len() == 2);
}

#[test]
fn a_server_a_press_is_held_on_is_in_use_however_long_ago_it_was_asked() {
    let (dir, mut a, log) = projects("held", &json!({ "initialize": [{ "silent": true }] }));
    let servers = a.background.servers.as_mut().unwrap();
    let now = Instant::now();
    let held = asked_in(servers, &dir, 1);
    until(|| pids(&log).len() == 1);
    servers.tick(now + Duration::from_secs(601), Some(&held));
    std::thread::sleep(Duration::from_millis(800));
    assert!(alive(pids(&log)[0]), "stopped under a held press");
}

#[test]
fn quitting_with_three_servers_waits_one_grace_not_three() {
    let (dir, mut a, log) = projects("grace", &json!({ "shutdown": [{ "silent": true }] }));
    let servers = a.background.servers.as_mut().unwrap();
    let now = Instant::now();
    for n in 1..=3 {
        shown(servers, &dir, n, now);
        until(|| methods(&log).iter().filter(|m| *m == "initialized").count() == n);
    }
    let quit = Instant::now();
    drop(a);
    assert!(
        quit.elapsed() < Duration::from_millis(1200),
        "{:?}",
        quit.elapsed()
    );
    assert!(pids(&log).iter().all(|&pid| !alive(pid)));
}

fn opened(log: &Path) -> Vec<String> {
    (got(log).into_iter())
        .filter(|m| m["method"] == "textDocument/didOpen")
        .map(|m| {
            m["params"]["textDocument"]["uri"]
                .as_str()
                .unwrap()
                .to_owned()
        })
        .collect()
}

fn rust_servers(dir: &Path, cargo: Option<PathBuf>) -> (Servers, PathBuf) {
    let (mut machine, log) = stand_in::as_pyright(&dir.with_extension("bin"), &json!({}));
    let python = machine.config.remove("python").unwrap();
    machine.config.insert("rust".to_owned(), python);
    machine.toolchains.extend(cargo);
    let servers = Servers::new(dir.to_path_buf(), machine, dir.join("servers.log"));
    (servers, log)
}

fn shown_once_rooted(servers: &mut Servers, file: &Path) {
    let gives_up = Instant::now() + Duration::from_secs(30);
    while !servers.show(file, "pub fn x() {}\n".into(), Instant::now()) {
        assert!(Instant::now() < gives_up, "{} never rooted", file.display());
        std::thread::sleep(Duration::from_millis(10));
    }
}

pub(super) fn roots(log: &Path) -> Vec<String> {
    let mut roots: Vec<String> = (got(log).iter())
        .filter(|m| m["method"] == "initialize")
        .map(|m| m["params"]["rootUri"].as_str().unwrap().to_owned())
        .collect();
    roots.sort();
    roots
}

fn stand_in_cargo(dir: &Path, script: &str) -> PathBuf {
    let bin = dir.with_extension("cargo");
    std::fs::create_dir_all(&bin).unwrap();
    std::fs::write(bin.join("cargo"), format!("#!/bin/sh\n{script}\n")).unwrap();
    let executable = std::os::unix::fs::PermissionsExt::from_mode(0o755);
    std::fs::set_permissions(bin.join("cargo"), executable).unwrap();
    bin
}

const PATH_MEMBER: &[(&str, &str)] = &[
    (
        "Cargo.toml",
        "[package]\nname = \"app\"\n\n[dependencies]\nutil = { path = \"util\" }\n\n[workspace]\n",
    ),
    ("src/main.rs", "fn main() {}\n"),
    ("util/Cargo.toml", "[package]\nname = \"util\"\n"),
    ("util/src/lib.rs", "pub fn x() {}\n"),
];

fn slow_cargo_naming_the_top(dir: &Path) -> PathBuf {
    let real = std::fs::canonicalize(dir).unwrap();
    let answer = format!("{{\"workspace_root\":\"{}\"}}", real.display());
    stand_in_cargo(dir, &format!("sleep 1\necho '{answer}'"))
}

#[test]
fn a_crate_s_files_wait_for_cargo_without_blocking_and_d_meanwhile_starts_no_server() {
    let (dir, a) = project_app("served-rooting", PATH_MEMBER);
    let (mut servers, log) = rust_servers(&dir, Some(slow_cargo_naming_the_top(&dir)));
    let util = dir.join("util/src/lib.rs");
    let begun = Instant::now();
    assert!(!servers.show(&util, "pub fn x() {}\n".into(), Instant::now()));
    assert!(
        begun.elapsed() < Duration::from_millis(500),
        "show waited for cargo"
    );
    let asked = servers.ask(&util, "pub fn x() {}\n".into(), (0, 7), "x".into(), false);
    assert!(
        matches!(asked, Err(Refused::Rooting)),
        "d started a server before cargo answered"
    );
    shown_once_rooted(&mut servers, &util);
    until(|| opened(&log).len() == 1);
    assert_eq!(
        roots(&log),
        [uri(&dir)],
        "cargo's /private/var answer maps onto the folder's /var form"
    );
    drop(a);
}

fn rooting_app(tag: &str) -> (PathBuf, App, PathBuf) {
    let (dir, mut a) = project_app(tag, PATH_MEMBER);
    let main = uri(&dir.join("src/main.rs"));
    let quiescent = json!({ "jsonrpc": "2.0", "method": "experimental/serverStatus",
                            "params": { "health": "ok", "quiescent": true } });
    let on = json!({
        "initialized": [{ "send": [quiescent] }],
        "textDocument/definition": [{ "result": at_(&main, 0, 3) }],
    });
    let (mut machine, log) =
        stand_in::as_server(&dir.with_extension("bin"), &on, ("rust", "rust-analyzer"));
    machine.toolchains.push(slow_cargo_naming_the_top(&dir));
    a.background.servers = Some(Servers::new(dir.clone(), machine, dir.join("servers.log")));
    (dir, a, log)
}

#[test]
fn a_d_pressed_while_cargo_answers_waits_through_an_autosave_and_lands_once_rooted() {
    let (dir, mut a, log) = rooting_app("served-rooting-app");
    a.autosave = Duration::ZERO;
    d_on(&mut a, "util/src/lib.rs", "x|()");
    assert!(a.searching() && opened(&log).is_empty(), "{}", a.message);
    a.buf.lines.push("fn y() {}".into());
    (a.dirty, a.last_edit) = (true, Some(Instant::now()));
    a.tick();
    a.tick();
    let saved = std::fs::read_to_string(dir.join("util/src/lib.rs")).unwrap();
    assert!(saved.contains("fn y"), "no autosave: {saved:?}");
    assert!(a.searching(), "the autosave dropped the d");
    answered(&mut a);
    assert_eq!(
        a.buf.path.as_deref(),
        Some(&*dir.join("src/main.rs")),
        "{}",
        a.message
    );
    assert_eq!(roots(&log), [uri(&dir)]);
    assert_eq!(opened(&log)[0], uri(&dir.join("util/src/lib.rs")));
}

#[test]
fn a_d_left_while_cargo_answers_is_counted_as_dropped() {
    let (_, mut a, log) = rooting_app("served-rooting-dropped");
    d_on(&mut a, "util/src/lib.rs", "x|()");
    assert!(a.searching(), "{}", a.message);
    assert_eq!(counted(&mut a), ["dropped/Rust//-"]);
    assert_eq!(opened(&log), Vec::<String>::new());
}

#[test]
fn a_read_only_file_rewritten_while_cargo_answers_drops_the_d() {
    let (dir, mut a, log) = rooting_app("served-rooting-rewritten");
    let file = dir.join("util/src/lib.rs");
    let text = std::fs::read_to_string(&file).unwrap();
    rewrite(&file, &text, 0o444);
    d_on(&mut a, "util/src/lib.rs", "x|()");
    assert!(a.searching() && opened(&log).is_empty(), "{}", a.message);
    rewrite(&file, &format!("pub fn y() {{}}\n{text}"), 0o444);
    a.reload(false);
    a.tick();
    assert!(!a.searching(), "{}", a.message);
    assert_eq!(a.message, "reloaded");
    assert_eq!(counted(&mut a), ["dropped/Rust//-"]);
}

#[test]
fn cargo_is_not_run_for_a_language_with_its_server_off() {
    let (dir, a) = project_app("served-cargo-off", PATH_MEMBER);
    let ran = dir.with_extension("ran");
    let cargo = stand_in_cargo(&dir, &format!("touch {}\nexit 101", ran.display()));
    let (mut machine, _) = stand_in::as_pyright(&dir.with_extension("bin"), &json!({}));
    machine.config = HashMap::from([("rust".to_owned(), ServerSetting::On(false))]);
    machine.toolchains.push(cargo);
    let mut servers = Servers::new(dir.clone(), machine, dir.join("servers.log"));
    assert!(servers.show(&dir.join("util/src/lib.rs"), "x\n".into(), Instant::now()));
    std::thread::sleep(Duration::from_millis(300));
    assert!(!ran.exists(), "cargo ran for a language with no server");
    drop(a);
}

#[test]
fn two_members_of_one_cargo_workspace_shown_in_turn_start_one_server_when_cargo_fails() {
    let (dir, a) = project_app(
        "served-workspace",
        &[
            ("Cargo.toml", "[workspace]\nmembers = [\"crates/*\"]\n"),
            ("crates/a/Cargo.toml", "[package]\nname = \"a\"\n"),
            ("crates/a/src/lib.rs", "pub fn a() {}\n"),
            ("crates/b/Cargo.toml", "[package]\nname = \"b\"\n"),
            ("crates/b/src/lib.rs", "pub fn b() {}\n"),
        ],
    );
    let failing = stand_in_cargo(&dir, "exit 101");
    let (mut servers, log) = rust_servers(&dir, Some(failing));
    for member in ["a", "b"] {
        shown_once_rooted(
            &mut servers,
            &dir.join(format!("crates/{member}/src/lib.rs")),
        );
    }
    until(|| opened(&log).len() == 2);
    assert_eq!(roots(&log), [uri(&dir)], "{:?}", opened(&log));
    drop(a);
}

#[test]
fn a_nested_project_gets_a_server_of_its_own_in_either_order() {
    for (n, order) in [["m.py", "tools/n.py"], ["tools/n.py", "m.py"]]
        .iter()
        .enumerate()
    {
        let (dir, a) = project_app(
            &format!("served-nested-{n}"),
            &[
                ("pyproject.toml", ""),
                ("m.py", "x = 1\n"),
                ("tools/pyproject.toml", ""),
                ("tools/n.py", "y = 2\n"),
            ],
        );
        let (machine, log) = stand_in::as_pyright(&dir.with_extension("bin"), &json!({}));
        let mut servers = Servers::new(dir.clone(), machine, dir.join("servers.log"));
        for file in order {
            servers.show(&dir.join(file), "x = 1\n".into(), Instant::now());
        }
        until(|| opened(&log).len() == 2);
        let both = [uri(&dir), uri(&dir.join("tools"))];
        assert_eq!(roots(&log), both, "{order:?}");
        drop(a);
    }
}

#[test]
fn a_rust_file_s_root_is_cargo_s_workspace_root_in_either_order() {
    let package = |name: &str| format!("[package]\nname = \"{name}\"\nedition = \"2021\"\n");
    let app = format!(
        "{}\n[dependencies]\nutil = {{ path = \"util\" }}\n\n[workspace]\nmembers = [\"tools/gen\"]\nexclude = [\"old\"]\n",
        package("app")
    );
    let generator = package("gen").replace("[package]\n", "[package]\nworkspace = \"../..\"\n");
    let fuzz = format!("{}\n[workspace]\n", package("fuzz"));
    let files = [
        ("src/main.rs", "fn main() {}\n"),
        ("util/src/lib.rs", "pub fn u() {}\n"),
        ("old/src/lib.rs", "pub fn o() {}\n"),
        ("fuzz/src/lib.rs", "pub fn f() {}\n"),
        ("tools/gen/src/lib.rs", "pub fn g() {}\n"),
    ];
    let cargo = PathBuf::from(std::env::var_os("CARGO").expect("tests run by cargo"));
    for reversed in [false, true] {
        let (dir, a) = project_app(
            &format!("served-cargo-{reversed}"),
            &[
                ("Cargo.toml", app.as_str()),
                ("util/Cargo.toml", package("util").as_str()),
                ("old/Cargo.toml", package("old").as_str()),
                ("fuzz/Cargo.toml", fuzz.as_str()),
                ("tools/gen/Cargo.toml", generator.as_str()),
                files[0],
                files[1],
                files[2],
                files[3],
                files[4],
            ],
        );
        let (mut servers, log) = rust_servers(&dir, cargo.parent().map(Path::to_path_buf));
        let mut order: Vec<&str> = files.iter().map(|(f, _)| *f).collect();
        if reversed {
            order.reverse();
        }
        for file in &order {
            shown_once_rooted(&mut servers, &dir.join(file));
        }
        until(|| opened(&log).len() == 5);
        let three = [uri(&dir), uri(&dir.join("fuzz")), uri(&dir.join("old"))];
        assert_eq!(
            roots(&log),
            three,
            "{order:?}: util, a path dependency, and gen, naming its workspace, on the top server; old, excluded, and fuzz, a [workspace] of its own, on theirs"
        );
        drop(a);
    }
}

#[test]
fn a_file_outside_the_opened_folder_goes_to_a_running_server_and_starts_none() {
    let (dir, a) = project_app(
        "served-outside",
        &[
            ("pkg/pyproject.toml", ""),
            ("pkg/m.py", "x = 1\n"),
            ("other/pyproject.toml", ""),
            ("other/n.py", "x = 1\n"),
        ],
    );
    let outside = dir.with_extension("site-packages").join("lib.py");
    std::fs::create_dir_all(outside.parent().unwrap()).unwrap();
    std::fs::write(&outside, "x = 1\n").unwrap();
    let (machine, log) = stand_in::as_pyright(&dir.with_extension("bin"), &json!({}));
    let mut servers = Servers::new(dir.clone(), machine, dir.join("servers.log"));
    let ask = |servers: &mut Servers, file: &Path| {
        servers.ask(file, "x = 1\n".into(), (0, 0), "x".into(), false)
    };
    servers.show(&outside, "x = 1\n".into(), Instant::now());
    assert!(ask(&mut servers, &outside).is_err(), "no server runs yet");
    for file in ["pkg/m.py", "other/n.py"] {
        drop(ask(&mut servers, &dir.join(file)));
    }
    servers.show(&outside, "x = 1\n".into(), Instant::now());
    assert!(ask(&mut servers, &outside).is_ok());
    until(|| opened(&log).len() == 3);
    std::thread::sleep(Duration::from_millis(300));
    assert_eq!(
        roots(&log),
        [uri(&dir.join("other")), uri(&dir.join("pkg"))]
    );
    drop(a);
}

#[test]
fn d_on_a_file_outside_the_folder_brings_back_the_server_that_idled_out() {
    let (dir, a) = project_app(
        "served-outside-idle",
        &[("pkg/pyproject.toml", ""), ("pkg/m.py", "x = 1\n")],
    );
    let outside = dir.with_extension("site-packages").join("lib.py");
    std::fs::create_dir_all(outside.parent().unwrap()).unwrap();
    std::fs::write(&outside, "x = 1\n").unwrap();
    let (machine, log) = stand_in::as_pyright(&dir.with_extension("bin"), &json!({}));
    let mut servers = Servers::new(dir.clone(), machine, dir.join("servers.log"));
    let ask = |servers: &mut Servers, file: &Path| {
        servers.ask(file, "x = 1\n".into(), (0, 0), "x".into(), false)
    };
    drop(ask(&mut servers, &dir.join("pkg/m.py")));
    until(|| roots(&log).len() == 1);
    servers.tick(Instant::now() + Duration::from_secs(601), None);
    until(|| !alive(pids(&log)[0]));
    servers.show(&outside, "x = 1\n".into(), Instant::now());
    std::thread::sleep(Duration::from_millis(300));
    assert_eq!(pids(&log).len(), 1, "a file shown started it again");
    assert!(ask(&mut servers, &outside).is_ok());
    until(|| roots(&log).len() == 2);
    assert_eq!(roots(&log), [uri(&dir.join("pkg")), uri(&dir.join("pkg"))]);
    drop(a);
}

#[test]
fn d_on_a_file_outside_the_folder_brings_back_the_server_three_others_stopped() {
    let (dir, a) = project_app(
        "served-outside-capped",
        &[
            ("pkg/pyproject.toml", ""),
            ("pkg/m.py", "x = 1\n"),
            ("other/pyproject.toml", ""),
            ("other/n.py", "x = 1\n"),
            ("main.go", "package main\n"),
            ("m.lua", "x = 1\n"),
            ("m.php", "<?php\n"),
        ],
    );
    let outside = dir.with_extension("site-packages").join("lib.py");
    std::fs::create_dir_all(outside.parent().unwrap()).unwrap();
    std::fs::write(&outside, "x = 1\n").unwrap();
    let (mut machine, log) = stand_in::as_pyright(&dir.with_extension("bin"), &json!({}));
    for key in ["go", "lua", "php"] {
        let command = machine.config["python"].clone();
        machine.config.insert(key.to_owned(), command);
    }
    let mut servers = Servers::new(dir.clone(), machine, dir.join("servers.log"));
    let show = |servers: &mut Servers, file: &Path| {
        servers.show(file, "x = 1\n".into(), Instant::now());
    };
    let ask = |servers: &mut Servers, file: &Path| {
        servers.ask(file, "x = 1\n".into(), (0, 0), "x".into(), false)
    };
    let three_others = |servers: &mut Servers, started: usize| {
        for (n, file) in ["main.go", "m.lua", "m.php"].iter().enumerate() {
            assert!(ask(servers, &dir.join(file)).is_ok());
            until(|| pids(&log).len() == started + n + 1);
        }
        until(|| !alive(pids(&log)[started - 1]));
    };
    for (n, file) in ["pkg/m.py", "other/n.py"].iter().enumerate() {
        assert!(ask(&mut servers, &dir.join(file)).is_ok());
        until(|| roots(&log).len() == n + 1);
    }
    three_others(&mut servers, 2);
    show(&mut servers, &outside);
    std::thread::sleep(Duration::from_millis(800));
    assert_eq!(pids(&log).len(), 5, "a file outside shown started it again");
    assert!(ask(&mut servers, &outside).is_ok());
    until(|| roots(&log).len() == 6);
    let all = got(&log);
    let last = all.iter().rfind(|m| m["method"] == "initialize").unwrap();
    assert_eq!(last["params"]["rootUri"], uri(&dir.join("other")));
    three_others(&mut servers, 6);
    show(&mut servers, &dir.join("pkg/m.py"));
    until(|| pids(&log).len() == 10);
    three_others(&mut servers, 10);
    std::fs::remove_dir_all(dir.join("pkg")).unwrap();
    let refused = ask(&mut servers, &outside);
    assert!(matches!(refused, Err(Refused::NoServer)), "folder gone");
    drop(a);
}

#[test]
fn a_missing_server_is_looked_for_again_on_d_not_on_every_file_shown() {
    let (dir, a, _) = served("missing-later", &json!({}));
    let bin = dir.with_extension("later");
    std::fs::create_dir_all(&bin).unwrap();
    let program = bin.join("pyright-langserver");
    let command = format!(
        "{} --exact {} --nocapture",
        program.display(),
        stand_in::TEST
    );
    let (mut machine, log) = stand_in::as_pyright(&dir.with_extension("bin"), &json!({}));
    machine.config = HashMap::from([("python".to_owned(), ServerSetting::Command(command))]);
    let mut servers = Servers::new(dir.clone(), machine, dir.join("servers.log"));
    let now = Instant::now();
    servers.show(&dir.join("a.py"), "x\n".into(), now);
    std::os::unix::fs::symlink(std::env::current_exe().unwrap(), &program).unwrap();
    servers.show(&dir.join("b.py"), "x\n".into(), now);
    std::thread::sleep(Duration::from_millis(800));
    assert_eq!(pids(&log).len(), 0, "looked again for a file shown");
    let asked = servers.ask(&dir.join("a.py"), "x\n".into(), (0, 0), "x".into(), false);
    assert!(asked.is_ok(), "d did not look again");
    until(|| pids(&log).len() == 1);
    drop(a);
}

#[test]
fn the_first_line_of_a_file_with_a_bom_is_asked_at_the_cursor() {
    let (dir, mut a, log) = served("bom", &definition(&Value::Null));
    std::fs::write(dir.join("c.py"), "\u{feff}value = make()\n").unwrap();
    a.jump_to(&dir.join("c.py"), 1);
    a.col = a.line_str().find("make").unwrap();
    press(&mut a, KeyCode::Char('d'), KeyModifiers::NONE);
    answered(&mut a);
    let asked = got(&log)
        .into_iter()
        .find(|m| m["method"] == "textDocument/definition");
    assert_eq!(
        asked.unwrap()["params"]["position"],
        json!({ "line": 0, "character": 8 })
    );
}

#[test]
fn several_implementations_open_the_list_named_so() {
    let (dir, mut a, _) = served("implementations", &json!({}));
    let b = uri(&dir.join("b.py"));
    let on = json!({
        "textDocument/definition": [{ "result": [at_(&b, 0, 4)] }],
        "textDocument/implementation": [{ "result": [at_(&b, 4, 4), at_(&b, 1, 4)] }],
    });
    serve(&mut a, &on);
    d_on(&mut a, "b.py", "^def make");
    answered(&mut a);
    assert_eq!(a.message, "make: via pyright, 2 implementations");
    assert_eq!(counted(&mut a), ["list/Python/pyright/waited"]);
}

#[test]
fn a_move_drops_a_press_held_while_the_server_loads() {
    let (dir, mut a, log) = served("move", &json!({}));
    let b = uri(&dir.join("b.py"));
    let on = json!({
        "initialize": [{ "result": { "capabilities": stand_in::capabilities() }, "after_ms": 800 }],
        "textDocument/definition": [{ "result": at_(&b, 4, 4) }],
    });
    serve(&mut a, &on);
    d_on(&mut a, "a.py", "value = make");
    assert!(a.searching());
    press(&mut a, KeyCode::Down, KeyModifiers::NONE);
    a.tick();
    assert!(!a.searching());
    until(|| methods(&log).contains(&"initialized".to_owned()));
    for _ in 0..40 {
        a.tick();
        std::thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(at(&a), (dir.join("a.py"), 3));
    assert!(!a.message.starts_with("searching"), "{}", a.message);
    assert_eq!(counted(&mut a), ["dropped/Python/pyright/waited"]);
}

#[test]
fn an_empty_answer_in_the_server_s_first_seconds_waits_saying_it_loads_then_lands() {
    let (dir, mut a, _) = served("reading-grace", &json!({}));
    let b = uri(&dir.join("b.py"));
    let on =
        json!({ "textDocument/definition": [{ "result": null }, { "result": at_(&b, 4, 4) }] });
    serve(&mut a, &on);
    d_on(&mut a, "a.py", "value = make");
    let mut said = vec![a.message.clone()];
    while a.searching() {
        std::thread::sleep(Duration::from_millis(5));
        a.tick();
        if said.last() != Some(&a.message) {
            said.push(a.message.clone());
        }
    }
    assert!(
        said.contains(&"searching… pyright is loading".to_owned()),
        "{said:?}"
    );
    assert!(
        !said.iter().any(|m| m.contains("no definition")),
        "{said:?}"
    );
    assert_eq!(
        (at(&a), a.message.as_str()),
        ((dir.join("b.py"), 4), "make: via pyright")
    );
}

#[test]
fn esc_or_a_move_drops_a_press_waiting_for_the_server_to_read_the_project() {
    let progress = |kind: &str| {
        json!({ "jsonrpc": "2.0", "method": "$/progress",
            "params": { "token": "index", "value": { "kind": kind } } })
    };
    for (tag, key) in [("esc", KeyCode::Esc), ("move", KeyCode::Down)] {
        let (dir, mut a, _) = served(&format!("reading-{tag}"), &json!({}));
        let log = serve(
            &mut a,
            &json!({
                "initialized": [{ "send": [progress("begin")] }],
                "textDocument/didOpen": [{}, { "send": [progress("report")] }],
                "textDocument/definition": [{ "result": null }],
            }),
        );
        let asks = || {
            (methods(&log).into_iter())
                .filter(|m| m == "textDocument/definition")
                .count()
        };
        d_on(&mut a, "a.py", "value = make");
        until(|| asks() == 1);
        for _ in 0..30 {
            a.tick();
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(a.searching(), "{tag}");
        assert_eq!(a.message, "searching… pyright is loading", "{tag}");
        press(&mut a, key, KeyModifiers::NONE);
        a.tick();
        assert!(!a.searching(), "{tag}");
        assert!(!a.message.starts_with("searching"), "{tag}: {}", a.message);
        a.jump_to(&dir.join("b.py"), 1);
        a.tick();
        until(|| about(&log, &dir.join("b.py")) == ["textDocument/didOpen"]);
        std::thread::sleep(Duration::from_millis(300));
        assert_eq!(asks(), 1, "{tag}: the dropped press is not asked again");
        assert_eq!(counted(&mut a), ["dropped/Python/pyright/waited"], "{tag}");
    }
}

#[test]
fn edits_made_before_a_press_held_on_a_server_are_still_autosaved() {
    let (dir, mut a, _) = served("autosave", &json!({}));
    let b = uri(&dir.join("b.py"));
    let on = json!({
        "initialize": [{ "result": { "capabilities": stand_in::capabilities() }, "after_ms": 1000 }],
        "textDocument/definition": [{ "result": at_(&b, 4, 4) }],
    });
    serve(&mut a, &on);
    let file = dir.join("a.py");
    a.jump_to(&file, 3);
    a.buf.lines[3] = "print(value)  # not saved yet".into();
    (a.dirty, a.last_edit) = (true, Some(Instant::now()));
    a.autosave = Duration::ZERO;
    a.col = a.line_str().find("make").unwrap();
    press(&mut a, KeyCode::Char('d'), KeyModifiers::NONE);
    assert!(a.searching());
    tick_until(&mut a, |_| {
        std::fs::read_to_string(&file).is_ok_and(|t| t.contains("not saved yet"))
    });
    assert!(a.searching(), "the save dropped the press");
    answered(&mut a);
    assert_eq!(at(&a), (dir.join("b.py"), 4));
}

fn about(log: &Path, file: &Path) -> Vec<String> {
    let file = uri(file);
    (got(log).iter())
        .filter(|m| m["params"]["textDocument"]["uri"] == file.as_str())
        .filter_map(|m| m["method"].as_str().map(str::to_owned))
        .collect()
}

fn shown_once(a: &mut App, log: &Path, file: &Path) {
    a.jump_to(file, 1);
    a.tick();
    until(|| about(log, file).contains(&"textDocument/didOpen".to_owned()));
}

#[test]
fn a_file_no_longer_shown_and_rewritten_is_sent_again_before_d_asks_from_another() {
    let (dir, mut a, _) = served("left", &json!({}));
    let b = dir.join("b.py");
    let log = serve(&mut a, &definition(&at_(&uri(&b), 6, 4)));
    shown_once(&mut a, &log, &b);
    shown_once(&mut a, &log, &dir.join("a.py"));
    std::fs::write(&b, format!("\n\n{B}")).unwrap();
    d_on(&mut a, "a.py", "value = make");
    answered(&mut a);
    assert_eq!(
        about(&log, &b),
        ["textDocument/didOpen", "textDocument/didChange"],
        "the server is told what b.py says on disk once merl no longer shows it"
    );
    let all = got(&log);
    let at = |m: &str| all.iter().position(|s| s["method"] == m).unwrap();
    let changed = at("textDocument/didChange");
    assert_eq!(
        all[changed]["params"]["contentChanges"][0]["text"],
        format!("\n\n{B}")
    );
    assert!(changed < at("textDocument/definition"));
}

#[test]
fn a_file_saved_on_screen_is_changed_in_its_server_not_closed() {
    let (dir, mut a, log) = served("saved", &json!({}));
    let file = dir.join("a.py");
    shown_once(&mut a, &log, &file);
    a.buf.lines[3] = "print(value, 2)".into();
    a.dirty = true;
    a.save();
    a.tick();
    until(|| about(&log, &file).len() > 1);
    assert_eq!(
        about(&log, &file),
        ["textDocument/didOpen", "textDocument/didChange"]
    );
}

#[test]
fn a_file_left_for_a_binary_one_stays_open_in_its_server_and_follows_the_disk() {
    let (dir, mut a, _) = served("binary", &json!({}));
    let b = dir.join("b.py");
    let log = serve(&mut a, &definition(&at_(&uri(&b), 4, 4)));
    std::fs::write(dir.join("pic.bin"), b"\0\x01\x02").unwrap();
    shown_once(&mut a, &log, &b);
    a.jump_to(&dir.join("pic.bin"), 1);
    a.tick();
    std::fs::write(&b, format!("\n\n{B}")).unwrap();
    d_at(&mut a, "a.py", 2, 8);
    assert_eq!(
        about(&log, &b),
        ["textDocument/didOpen", "textDocument/didChange"]
    );
}

#[test]
fn a_file_left_for_another_project_stays_open_in_its_own_server() {
    let manifest = uri(&Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml"));
    let (dir, mut a, log) = projects("left-other", &definition(&at_(&manifest, 0, 0)));
    let (p1, p2) = (dir.join("p1/m.py"), dir.join("p1/p2/m.py"));
    shown_once(&mut a, &log, &p1);
    shown_once(&mut a, &log, &p2);
    for file in ["p1/m.py", "p1/p2/m.py"] {
        a.jump_to(&dir.join(file), 1);
        a.tick();
        d_at(&mut a, file, 0, 0);
        a.tick();
    }
    for file in [&p1, &p2] {
        assert_eq!(
            about(&log, file),
            ["textDocument/didOpen", "textDocument/definition"]
        );
    }
    std::fs::write(&p1, "\nx = 1\n").unwrap();
    let written = notify::Event::new(notify::EventKind::Any).add_path(p1.clone());
    a.background.servers.as_mut().unwrap().on_disk(&written);
    until(|| about(&log, &p1).ends_with(&["textDocument/didChange".to_owned()]));
    assert_eq!(pids(&log).len(), 2, "one server per project");
}

#[test]
fn the_language_named_is_the_one_the_server_is_picked_by_not_the_colours() {
    let long = "x = 1\n".repeat(30_001);
    let (dir, mut a) = project_app("served-named", &[("long.py", &long)]);
    a.no_external();
    let machine = Machine {
        home: None,
        env: Vec::new(),
        toolchains: Vec::new(),
        config: HashMap::from([(
            "python".to_owned(),
            ServerSetting::Command("/nowhere/pyright-langserver".into()),
        )]),
    };
    a.background.servers = Some(Servers::new(dir.clone(), machine, dir.join("servers.log")));
    d_on(&mut a, "long.py", "x = 1");
    assert_eq!(a.buf.language(), None);
    assert_eq!(a.message, "no language server for Python");
    assert_eq!(counted(&mut a), ["no server/Python//-"]);
}

#[test]
fn a_script_that_loses_its_first_line_is_closed_in_the_server() {
    let (dir, mut a, log) = served("unscripted", &json!({}));
    let tool = dir.join("tool");
    std::fs::write(&tool, "x = 1\n").unwrap();
    let mut servers = a.background.servers.take().unwrap();
    let now = Instant::now();
    servers.show(&tool, "#!/usr/bin/env python3\nx = 1\n".into(), now);
    until(|| methods(&log).contains(&"textDocument/didOpen".to_owned()));
    servers.show(&tool, "x = 1\n".into(), now);
    until(|| methods(&log).contains(&"textDocument/didClose".to_owned()));
    assert_eq!(
        about(&log, &tool),
        ["textDocument/didOpen", "textDocument/didClose"]
    );
}

#[test]
fn a_python_script_with_no_extension_and_a_pyw_go_to_their_project_s_server() {
    let script = "#!/usr/bin/env python3\nfrom b import make\n\nvalue = make()\n";
    let (dir, mut a) = project_app(
        "served-script",
        &[
            ("pkg/pyproject.toml", ""),
            ("pkg/b.py", B),
            ("pkg/bin/tool", script),
            ("pkg/gui.pyw", "from b import make\n\nvalue = make()\n"),
        ],
    );
    a.no_external();
    let b = dir.join("pkg/b.py");
    let log = serve(&mut a, &definition(&at_(&uri(&b), 4, 4)));
    for file in ["pkg/bin/tool", "pkg/gui.pyw"] {
        d_on(&mut a, file, "value = make");
        answered(&mut a);
        assert_eq!(
            (at(&a), a.message.as_str()),
            ((b.clone(), 4), "make: via pyright"),
            "{file}"
        );
    }
    let ids: Vec<(String, String)> = (got(&log).iter())
        .filter(|m| m["method"] == "textDocument/didOpen")
        .map(|m| &m["params"]["textDocument"])
        .map(|doc| {
            let uri = doc["uri"].as_str().unwrap();
            let name = uri.rsplit('/').next().unwrap().to_owned();
            (name, doc["languageId"].as_str().unwrap().to_owned())
        })
        .filter(|(name, _)| name != "b.py")
        .collect();
    let python = |name: &str| (name.to_owned(), "python".to_owned());
    assert_eq!(ids, [python("tool"), python("gui.pyw")]);
    let roots: Vec<Value> = (got(&log).iter())
        .filter(|m| m["method"] == "initialize")
        .map(|m| m["params"]["rootUri"].clone())
        .collect();
    assert_eq!(roots, [uri(&dir.join("pkg"))], "one server, at the project");
    assert_eq!(counted(&mut a), ["jump/Python/pyright/waited"; 2]);
}

const TYPESCRIPT_SERVER: (&str, &str) = ("typescript", "typescript-language-server");

#[test]
fn typescript_and_javascript_of_one_project_go_to_one_server_launched_for_typescript() {
    let (dir, mut a) = project_app(
        "served-ts",
        &[
            ("package.json", "{}\n"),
            ("src/vanilla.ts", "export const createStore = () => 1\n"),
            (
                "src/react.tsx",
                "import { createStore } from './vanilla'\n\nexport const store = createStore()\n",
            ),
            ("rollup.config.mjs", "export default {}\n"),
            ("bin/cli", "#!/usr/bin/env node\nrequire('../src/react')\n"),
        ],
    );
    a.no_external();
    let vanilla = dir.join("src/vanilla.ts");
    let items = json!({ "items": [{ "section": "python" }, { "section": "" }] });
    let ask = json!({ "jsonrpc": "2.0", "id": "c", "method": "workspace/configuration", "params": items });
    let on = json!({
        "initialized": [{ "send": [ask] }],
        "textDocument/definition": [{ "result": at_(&uri(&vanilla), 0, 13) }],
    });
    let log = serve_as(&mut a, &on, TYPESCRIPT_SERVER);
    for file in ["rollup.config.mjs", "bin/cli", "src/vanilla.ts"] {
        shown_once(&mut a, &log, &dir.join(file));
    }
    d_on(&mut a, "src/react.tsx", "store = createStore");
    answered(&mut a);
    assert_eq!(
        (at(&a), a.message.as_str()),
        ((vanilla, 0), "createStore: via typescript-language-server")
    );
    assert_eq!(a.message_name, Some((a.message.clone(), 17..43)));
    assert_eq!(pids(&log).len(), 1, "one server for both languages");
    let ids: Vec<(String, String)> = (got(&log).iter())
        .filter(|m| m["method"] == "textDocument/didOpen")
        .map(|m| &m["params"]["textDocument"])
        .map(|doc| {
            let uri = doc["uri"].as_str().unwrap();
            let name = uri.rsplit('/').next().unwrap().to_owned();
            (name, doc["languageId"].as_str().unwrap().to_owned())
        })
        .collect();
    let id = |name: &str, id: &str| (name.to_owned(), id.to_owned());
    assert_eq!(
        ids,
        [
            id("rollup.config.mjs", "javascript"),
            id("cli", "javascript"),
            id("vanilla.ts", "typescript"),
            id("react.tsx", "typescriptreact"),
        ]
    );
    let all = got(&log);
    let initialize = all.iter().find(|m| m["method"] == "initialize").unwrap();
    assert_eq!(initialize["params"]["rootUri"], uri(&dir));
    let options = &initialize["params"]["initializationOptions"];
    assert_eq!(options["tsserver"]["useSyntaxServer"], "never");
    assert_eq!(options["disableAutomaticTypingAcquisition"], true);
    let reply = all
        .iter()
        .find(|m| m["id"] == "c" && m.get("method").is_none());
    let reply = &reply.unwrap()["result"];
    assert_eq!(reply[0], Value::Null, "no Python settings");
    assert_eq!(
        (
            &reply[1]["typescript"]["tsserver"]["useSyntaxServer"],
            &reply[1]["vtsls"]["autoUseWorkspaceTsdk"]
        ),
        (&json!("never"), &json!(true)),
        "all of them for the empty section, as vtsls asks"
    );
    assert_eq!(
        counted(&mut a),
        ["jump/TypeScript/typescript-language-server/waited"]
    );
}

#[test]
fn the_name_of_a_loading_server_is_marked_for_the_status_line_to_shorten() {
    let (_, mut a) = project_app(
        "served-ts-loading",
        &[
            ("package.json", "{}\n"),
            ("src/redux.ts", "export const x = createStore()\n"),
        ],
    );
    a.no_external();
    let silent = json!({ "initialize": [{ "silent": true }] });
    serve_as(&mut a, &silent, TYPESCRIPT_SERVER);
    d_on(&mut a, "src/redux.ts", "x = createStore");
    let loading = "searching\u{2026} typescript-language-server is loading";
    assert_eq!(a.message, loading);
    assert_eq!(a.message_name, Some((loading.to_owned(), 13..39)));
}

#[test]
fn with_no_typescript_server_d_names_the_language_of_the_file() {
    let (dir, mut a) = project_app(
        "served-no-ts",
        &[
            ("app.ts", "export const a = 1\n"),
            ("menu.js", "export const b = 2\n"),
        ],
    );
    a.no_external();
    let machine = Machine {
        home: None,
        env: Vec::new(),
        toolchains: Vec::new(),
        config: HashMap::new(),
    };
    a.background.servers = Some(Servers::new(dir.clone(), machine, dir.join("servers.log")));
    d_on(&mut a, "app.ts", "const a");
    assert_eq!(a.message, "no language server for TypeScript");
    d_on(&mut a, "menu.js", "const b");
    assert_eq!(a.message, "no language server for JavaScript");
    assert_eq!(
        counted(&mut a),
        ["no server/TypeScript//-", "no server/JavaScript//-"]
    );
}

#[test]
fn a_matlab_file_is_named_by_its_whole_text_not_its_blank_first_line() {
    let (dir, mut a) = project_app(
        "served-matlab",
        &[("f.m", "\n% twice\nfunction y = f(x)\n  y = 2 * x;\nend\n")],
    );
    a.no_external();
    let machine = Machine {
        home: None,
        env: Vec::new(),
        toolchains: Vec::new(),
        config: HashMap::new(),
    };
    a.background.servers = Some(Servers::new(dir.clone(), machine, dir.join("servers.log")));
    d_on(&mut a, "f.m", "y = f");
    assert_eq!(a.message, "no language server for MATLAB");
    assert_eq!(counted(&mut a), ["no server/MATLAB//-"]);
}

#[test]
fn rust_analyzer_is_asked_only_once_it_says_it_is_quiescent() {
    let (dir, mut a) = project_app(
        "served-rust",
        &[
            ("Cargo.toml", "[package]\nname = \"a\"\n"),
            ("src/main.rs", "fn main() {\n    run();\n}\n\nfn run() {}\n"),
        ],
    );
    a.no_external();
    let main = dir.join("src/main.rs");
    let on = definition(&at_(&uri(&main), 4, 3));
    let log = serve_as(&mut a, &on, ("rust", "rust-analyzer"));
    d_on(&mut a, "src/main.rs", "run|();");
    std::thread::sleep(Duration::from_millis(300));
    a.tick();
    assert_eq!(a.message, "searching\u{2026} rust-analyzer is loading");
    assert!(
        !methods(&log).contains(&"textDocument/definition".to_owned()),
        "asked before it reported itself quiescent"
    );
    let all = got(&log);
    let initialize = all.iter().find(|m| m["method"] == "initialize").unwrap();
    let experimental = &initialize["params"]["capabilities"]["experimental"];
    assert_eq!(experimental["serverStatusNotification"], true);
}

#[test]
fn python_s_server_is_told_the_project_s_interpreter() {
    let (dir, mut a) = project_app(
        "served-venv",
        &[
            ("pyproject.toml", ""),
            ("m.py", "x = 1\n"),
            (".venv/bin/python", ""),
        ],
    );
    a.no_external();
    let items = json!({ "items": [{ "section": "python" }] });
    let ask = json!({ "jsonrpc": "2.0", "id": "c", "method": "workspace/configuration", "params": items });
    let log = serve(&mut a, &json!({ "initialized": [{ "send": [ask] }] }));
    a.jump_to(&dir.join("m.py"), 1);
    a.tick();
    let the_reply = |m: &Value| m["id"] == "c" && m.get("method").is_none();
    until(|| got(&log).iter().any(the_reply));
    let reply = got(&log).into_iter().find(the_reply).unwrap();
    let python = dir.join(".venv/bin/python");
    assert_eq!(reply["result"], json!([{ "pythonPath": python }]));
}

#[test]
fn a_c_file_with_no_compile_commands_gets_what_clangd_answers_and_the_status_says_so() {
    let (dir, mut a) = project_app(
        "served-c",
        &[
            (
                "main.c",
                "#include <stdio.h>\n\nint main(void) {\n\treturn puts(\"\");\n}\n",
            ),
            ("util.h", "int twice(int);\nint twice(int);\n"),
            ("use.cpp", "#include \"util.h\"\nint four = twice(2);\n"),
        ],
    );
    a.no_external();
    let sdk = external_root(
        "served-c",
        &[("usr/include/stdio.h", "int puts(const char *);\n")],
    );
    let stdio = sdk.join("usr/include/stdio.h");
    let util = uri(&dir.join("util.h"));
    let on = json!({ "textDocument/definition": [
        { "result": at_(&uri(&stdio), 0, 4) },
        { "result": [at_(&util, 0, 4), at_(&util, 1, 4)] },
    ] });
    let log = serve_as(&mut a, &on, ("c", "clangd"));
    d_on(&mut a, "main.c", "return puts");
    answered(&mut a);
    assert_eq!(
        (at(&a), a.message.as_str()),
        (
            (stdio.canonicalize().unwrap(), 0),
            "puts: via clangd, no compile commands"
        ),
        "a header outside the project opens"
    );
    d_on(&mut a, "use.cpp", "= twice");
    answered(&mut a);
    assert_eq!(
        a.message,
        "twice: via clangd, 2 declarations, no compile commands"
    );
    let title = a.picker.as_ref().expect("the list").title.clone();
    assert_eq!(title, "twice: via clangd, 2 declarations");
    let all = got(&log);
    let initialize = all.iter().find(|m| m["method"] == "initialize").unwrap();
    assert_eq!(initialize["params"]["rootUri"], uri(&dir));
    assert_eq!(initialize["params"]["initializationOptions"], Value::Null);
    let opened: Vec<&Value> = (all.iter())
        .filter(|m| m["method"] == "textDocument/didOpen")
        .map(|m| &m["params"]["textDocument"]["languageId"])
        .collect();
    assert_eq!(opened, ["c", "cpp"], "one clangd for C and C++");
    assert_eq!(
        counted(&mut a),
        ["jump/C/clangd/waited", "list/C++/clangd/waited"]
    );
}

#[test]
fn clangd_is_told_where_the_compile_commands_are_and_the_status_says_nothing_more() {
    let (dir, mut a) = project_app(
        "served-c-commands",
        &[
            ("src/main.c", "int one(void);\nint x = one();\n"),
            ("out/compile_commands.json", "[]"),
        ],
    );
    a.no_external();
    let main = uri(&dir.join("src/main.c"));
    let log = serve_as(&mut a, &definition(&at_(&main, 0, 4)), ("c", "clangd"));
    d_on(&mut a, "src/main.c", "= one");
    answered(&mut a);
    assert_eq!(a.message, "one: via clangd");
    let all = got(&log);
    let initialize = all.iter().find(|m| m["method"] == "initialize").unwrap();
    assert_eq!(
        initialize["params"]["initializationOptions"],
        json!({ "compilationDatabasePath": dir.join("out") })
    );
}

#[test]
fn the_next_d_restarts_clangd_once_the_compile_commands_it_started_with_are_not_these() {
    let (dir, a) = project_app(
        "served-c-restart",
        &[("src/main.c", "x\n"), ("m.py", "x\n"), ("m.lua", "x\n")],
    );
    let bin = dir.with_extension("bin");
    let main = dir.join("src/main.c");
    let on = definition(&at_(&uri(&main), 0, 0));
    let (mut machine, log) = stand_in::as_server(&bin, &on, ("c", "clangd"));
    for key in ["python", "lua"] {
        let command = machine.config["c"].clone();
        machine.config.insert(key.to_owned(), command);
    }
    let mut servers = Servers::new(dir.clone(), machine, dir.join("servers.log"));
    let ask = |servers: &mut Servers, file: &Path| {
        let Ok(asking) = servers.ask(file, "x\n".into(), (0, 0), "x".into(), false) else {
            panic!("no server for {}", file.display());
        };
        let answer = asking.asked.answer.recv_timeout(Duration::from_secs(30));
        assert!(matches!(answer, Ok(Ok(places)) if places.len() == 1));
        (pids(&log).len(), asking.lacking.is_some())
    };
    let told = || {
        let all = got(&log);
        let last = all.iter().rfind(|m| m["method"] == "initialize").unwrap();
        last["params"]["initializationOptions"]["compilationDatabasePath"].clone()
    };
    let write = |folder: &str| {
        std::fs::create_dir_all(dir.join(folder)).unwrap();
        std::fs::write(dir.join(folder).join("compile_commands.json"), "[]").unwrap();
    };
    let forget = |folder: &str| {
        std::fs::remove_file(dir.join(folder).join("compile_commands.json")).unwrap();
    };
    ask(&mut servers, &dir.join("m.py"));
    ask(&mut servers, &dir.join("m.lua"));
    assert_eq!(ask(&mut servers, &main), (3, true));
    write("cmake-build-debug");
    servers.show(&main, "x\n".into(), Instant::now());
    drop(servers.ask(&main, "x\n".into(), (0, 0), "x".into(), true));
    std::thread::sleep(Duration::from_millis(800));
    assert_eq!(pids(&log).len(), 3, "a file shown, or a press's second ask");
    assert_eq!(ask(&mut servers, &main), (4, false));
    until(|| !alive(pids(&log)[2]));
    assert_eq!(told(), json!(dir.join("cmake-build-debug")));
    write("cmake-build-debug");
    assert_eq!(ask(&mut servers, &main).0, 4, "written again");
    write("out");
    assert_eq!(ask(&mut servers, &main), (5, false), "moved");
    assert_eq!(told(), json!(dir.join("out")));
    write("build");
    assert_eq!(ask(&mut servers, &main), (6, false), "clangd's own place");
    assert_eq!(told(), Value::Null);
    write("");
    assert_eq!(ask(&mut servers, &main), (7, false), "the root");
    for folder in ["", "build", "out", "cmake-build-debug"] {
        forget(folder);
    }
    assert_eq!(ask(&mut servers, &main), (8, true), "deleted");
    write("out");
    let outside = dir.with_extension("sdk").join("stdio.h");
    assert_eq!(ask(&mut servers, &outside), (9, false));
    assert_eq!(ask(&mut servers, &dir.join("m.py")).0, 9, "not C's");
    assert!(pids(&log)[..2].iter().all(|&pid| alive(pid)));
    forget("out");
    assert_eq!(ask(&mut servers, &main), (10, true), "deleted, once told");
    assert_eq!(told(), Value::Null);
    until(|| !pids(&log)[2..9].iter().any(|&pid| alive(pid)));
    write("out");
    std::fs::remove_file(bin.join("clangd")).unwrap();
    assert_eq!(ask(&mut servers, &main).0, 10, "no program to restart");
    assert!(alive(pids(&log)[9]));
    drop(a);
}

#[test]
fn a_clangd_whose_folder_is_deleted_is_not_stopped_for_one_that_cannot_start_there() {
    let (dir, a) = project_app(
        "served-c-deleted",
        &[("sub/x.c", "x\n"), ("sub/compile_commands.json", "[]")],
    );
    let bin = dir.with_extension("bin");
    let (machine, log) = stand_in::as_server(&bin, &json!({}), ("c", "clangd"));
    let mut servers = Servers::new(dir.clone(), machine, dir.join("servers.log"));
    let ask = |servers: &mut Servers, file: &Path| {
        servers.ask(file, "x\n".into(), (0, 0), "x".into(), false)
    };
    assert!(ask(&mut servers, &dir.join("sub/x.c")).is_ok());
    until(|| roots(&log) == [uri(&dir.join("sub"))]);
    std::fs::remove_dir_all(dir.join("sub")).unwrap();
    let outside = dir.with_extension("sdk").join("stdio.h");
    assert!(ask(&mut servers, &outside).is_ok());
    assert!(alive(pids(&log)[0]));
    drop(a);
}

#[test]
fn a_go_file_goes_to_gopls_at_its_module_and_a_jump_into_the_standard_library_opens_it() {
    let (dir, mut a) = project_app(
        "served-go",
        &[
            ("go.mod", "module example.com/app\n"),
            ("tools/go.mod", "module example.com/tools\n"),
            (
                "tools/gen/main.go",
                "package main\n\nimport \"fmt\"\n\nfunc main() {\n\tfmt.Println(1)\n}\n",
            ),
        ],
    );
    a.no_external();
    let goroot = external_root(
        "served-go",
        &[(
            "src/fmt/print.go",
            "package fmt\n\nfunc Println(a ...any) {}\n",
        )],
    );
    let print = goroot.join("src/fmt/print.go");
    let log = serve_as(
        &mut a,
        &definition(&at_(&uri(&print), 2, 5)),
        ("go", "gopls"),
    );
    d_on(&mut a, "tools/gen/main.go", "fmt.Println");
    answered(&mut a);
    assert_eq!(
        (at(&a), a.message.as_str()),
        ((print.canonicalize().unwrap(), 2), "Println: via gopls")
    );
    let all = got(&log);
    let initialize = all.iter().find(|m| m["method"] == "initialize").unwrap();
    assert_eq!(initialize["params"]["rootUri"], uri(&dir.join("tools")));
    let open = all.iter().find(|m| m["method"] == "textDocument/didOpen");
    assert_eq!(open.unwrap()["params"]["textDocument"]["languageId"], "go");
    assert_eq!(counted(&mut a), ["jump/Go/gopls/waited"]);
}

#[test]
fn a_go_file_its_build_line_leaves_out_says_so_and_any_other_failure_names_gopls() {
    let tagged = "// Copyright\n\n//go:build pprof\n// +build pprof\n\npackage app\n\nvar a = b\n";
    let plain = "package app\n\n//go:build pprof\nvar a = b\n";
    let (dir, mut a) = project_app(
        "served-go-build",
        &[
            ("go.mod", "module example.com/app\n"),
            ("tagged.go", tagged),
            ("plain.go", plain),
            ("built_linux.go", &tagged.replace("pprof", "!pprof")),
            ("newer.go", &tagged.replace("pprof", "go1.99")),
        ],
    );
    a.no_external();
    let no_package = format!(
        "no package metadata for file {}",
        uri(&dir.join("tagged.go"))
    );
    for (file, message, said) in [
        (
            "tagged.go",
            no_package.as_str(),
            "b: not in the build (//go:build pprof)",
        ),
        ("plain.go", &no_package, "b: gopls failed"),
        ("built_linux.go", &no_package, "b: gopls failed"),
        (
            "newer.go",
            &no_package,
            "b: not in the build (//go:build go1.99)",
        ),
        ("tagged.go", "boom", "b: gopls failed"),
    ] {
        let error = json!({ "code": 0, "message": message });
        let on = json!({ "textDocument/definition": [{ "error": error }] });
        serve_as(&mut a, &on, ("go", "gopls"));
        d_on(&mut a, file, "= b");
        a.col = 8;
        press(&mut a, KeyCode::Char('d'), KeyModifiers::NONE);
        answered(&mut a);
        assert_eq!(a.message, said, "{file}: {message}");
    }
}

#[test]
fn a_swift_file_goes_to_sourcekit_lsp_at_its_package_and_a_jump_into_a_generated_interface_opens_it()
 {
    let (dir, mut a) = project_app(
        "served-swift",
        &[
            ("Package.swift", "// swift-tools-version:5.9\n"),
            ("Examples/Package.swift", "// swift-tools-version:5.9\n"),
            (
                "Examples/Sources/Demo/main.swift",
                "let name = String(\"demo\")\nprint(name)\n",
            ),
        ],
    );
    a.no_external();
    let generated = external_root(
        "served-swift",
        &[(
            "sourcekit-lsp/GeneratedInterfaces/1/Swift.String.swiftinterface",
            "import SwiftShims\n\n@frozen public struct String {\n}\n",
        )],
    );
    let string = generated.join("sourcekit-lsp/GeneratedInterfaces/1/Swift.String.swiftinterface");
    let log = serve_as(
        &mut a,
        &definition(&at_(&uri(&string), 2, 22)),
        ("swift", "sourcekit-lsp"),
    );
    d_on(&mut a, "Examples/Sources/Demo/main.swift", "= String");
    answered(&mut a);
    assert_eq!(
        (at(&a), a.message.as_str()),
        (
            (string.canonicalize().unwrap(), 2),
            "String: via sourcekit-lsp"
        )
    );
    let all = got(&log);
    let initialize = all.iter().find(|m| m["method"] == "initialize").unwrap();
    assert_eq!(initialize["params"]["rootUri"], uri(&dir.join("Examples")));
    let open = all.iter().find(|m| m["method"] == "textDocument/didOpen");
    assert_eq!(
        open.unwrap()["params"]["textDocument"]["languageId"],
        "swift"
    );
    assert_eq!(counted(&mut a), ["jump/Swift/sourcekit-lsp/waited"]);
}

#[test]
fn a_dart_file_goes_to_dart_at_its_package_and_a_jump_into_the_sdk_opens_it() {
    let (dir, mut a) = project_app(
        "served-dart",
        &[
            ("pubspec.yaml", "name: workspace\n"),
            ("pkgs/app/pubspec.yaml", "name: app\n"),
            (
                "pkgs/app/bin/app.dart",
                "void main() {\n  print('app');\n}\n",
            ),
        ],
    );
    a.no_external();
    let sdk = external_root(
        "served-dart",
        &[(
            "lib/core/print.dart",
            "part of dart.core;\n\nvoid print(Object? object) {}\n",
        )],
    );
    let print = sdk.join("lib/core/print.dart");
    let log = serve_as(
        &mut a,
        &definition(&at_(&uri(&print), 2, 5)),
        ("dart", "dart"),
    );
    d_on(&mut a, "pkgs/app/bin/app.dart", "print");
    answered(&mut a);
    assert_eq!(
        (at(&a), a.message.as_str()),
        ((print.canonicalize().unwrap(), 2), "print: via dart")
    );
    let all = got(&log);
    let initialize = all.iter().find(|m| m["method"] == "initialize").unwrap();
    assert_eq!(initialize["params"]["rootUri"], uri(&dir.join("pkgs/app")));
    let open = all.iter().find(|m| m["method"] == "textDocument/didOpen");
    assert_eq!(
        open.unwrap()["params"]["textDocument"]["languageId"],
        "dart"
    );
    assert_eq!(counted(&mut a), ["jump/Dart/dart/waited"]);
}

#[test]
fn a_ruby_file_goes_to_solargraph_at_its_gemfile_and_a_jump_into_a_gem_s_signatures_opens_it() {
    let (dir, mut a) = project_app(
        "served-ruby",
        &[
            ("Gemfile", "source \"https://rubygems.org\"\n"),
            ("engines/billing/Gemfile", "gemspec\n"),
            (
                "engines/billing/lib/billing.rb",
                "module Billing\n  TOTALS = {}.merge(a: 1)\nend\n",
            ),
        ],
    );
    a.no_external();
    let gems = external_root(
        "served-ruby",
        &[(
            "gems/rbs-4.2.0/core/hash.rbs",
            "class Hash[unchecked out K, unchecked out V]\n  def merge: () -> self\nend\n",
        )],
    );
    let hash = gems.join("gems/rbs-4.2.0/core/hash.rbs");
    let log = serve_as(
        &mut a,
        &definition(&at_(&uri(&hash), 1, 6)),
        ("ruby", "solargraph"),
    );
    d_on(&mut a, "engines/billing/lib/billing.rb", "merge");
    answered(&mut a);
    assert_eq!(
        (at(&a), a.message.as_str()),
        ((hash.canonicalize().unwrap(), 1), "merge: via solargraph")
    );
    let all = got(&log);
    let initialize = all.iter().find(|m| m["method"] == "initialize").unwrap();
    assert_eq!(
        initialize["params"]["rootUri"],
        uri(&dir.join("engines/billing"))
    );
    let open = all.iter().find(|m| m["method"] == "textDocument/didOpen");
    assert_eq!(
        open.unwrap()["params"]["textDocument"]["languageId"],
        "ruby"
    );
    assert_eq!(counted(&mut a), ["jump/Ruby/solargraph/waited"]);
}

#[test]
fn a_shell_script_with_no_extension_goes_to_bash_language_server_at_the_repository() {
    let (dir, mut a) = project_app(
        "served-bash",
        &[
            (".git/HEAD", "ref: refs/heads/master\n"),
            ("nvm.sh", "nvm_ls() {\n  :\n}\n"),
            (
                "test/fast/Running nvm ls",
                "#!/bin/sh\n\n. ../../nvm.sh\n\nnvm_ls\n",
            ),
        ],
    );
    a.no_external();
    let nvm = dir.join("nvm.sh");
    let log = serve_as(
        &mut a,
        &definition(&at_(&uri(&nvm), 0, 0)),
        ("bash", "bash-language-server"),
    );
    d_on(&mut a, "test/fast/Running nvm ls", "^nvm_ls");
    answered(&mut a);
    assert_eq!(
        (at(&a), a.message.as_str()),
        ((nvm, 0), "nvm_ls: via bash-language-server")
    );
    let all = got(&log);
    let initialize = all.iter().find(|m| m["method"] == "initialize").unwrap();
    assert_eq!(initialize["params"]["rootUri"], uri(&dir));
    let open = all.iter().find(|m| m["method"] == "textDocument/didOpen");
    assert_eq!(
        open.unwrap()["params"]["textDocument"]["languageId"],
        "shellscript"
    );
    assert_eq!(counted(&mut a), ["jump/Bash/bash-language-server/waited"]);
}

#[test]
fn a_bashrc_goes_to_bash_language_server_by_its_name() {
    let (dir, mut a) = project_app(
        "served-bashrc",
        &[(".bashrc", "greet() {\n  echo \"hi $1\"\n}\n\ngreet world\n")],
    );
    a.no_external();
    let bashrc = dir.join(".bashrc");
    let log = serve_as(
        &mut a,
        &definition(&at_(&uri(&bashrc), 0, 0)),
        ("bash", "bash-language-server"),
    );
    d_on(&mut a, ".bashrc", "^|greet world");
    answered(&mut a);
    assert_eq!(
        (at(&a), a.message.as_str()),
        ((bashrc, 0), "greet: via bash-language-server")
    );
    let open = got(&log)
        .into_iter()
        .find(|m| m["method"] == "textDocument/didOpen");
    assert_eq!(
        open.unwrap()["params"]["textDocument"]["languageId"],
        "shellscript"
    );
    assert_eq!(counted(&mut a), ["jump/Bash/bash-language-server/waited"]);
}

#[test]
fn a_lua_file_goes_to_lua_language_server_at_the_repository_and_a_jump_into_its_meta_opens_it() {
    let (dir, mut a) = project_app(
        "served-lua",
        &[(
            "lua/plugin/init.lua",
            "local M = {}\n\nfunction M.say(n)\n  return string.format(\"%d\", n)\nend\n\nreturn M\n",
        )],
    );
    a.no_external();
    let meta = external_root(
        "served-lua",
        &[(
            "meta/Lua 5.4 en-us utf8/string.lua",
            "string = {}\n\nfunction string.format(s, ...) end\n",
        )],
    );
    let string = meta.join("meta/Lua 5.4 en-us utf8/string.lua");
    let log = serve_as(
        &mut a,
        &definition(&at_(&uri(&string), 2, 16)),
        ("lua", "lua-language-server"),
    );
    d_on(&mut a, "lua/plugin/init.lua", "format");
    answered(&mut a);
    assert_eq!(
        (at(&a), a.message.as_str()),
        (
            (string.canonicalize().unwrap(), 2),
            "format: via lua-language-server"
        )
    );
    let all = got(&log);
    let initialize = all.iter().find(|m| m["method"] == "initialize").unwrap();
    assert_eq!(initialize["params"]["rootUri"], uri(&dir));
    let open = all.iter().find(|m| m["method"] == "textDocument/didOpen");
    assert_eq!(open.unwrap()["params"]["textDocument"]["languageId"], "lua");
    assert_eq!(counted(&mut a), ["jump/Lua/lua-language-server/waited"]);
}

#[test]
fn a_php_file_goes_to_intelephense_at_the_repository_and_a_jump_into_its_stubs_opens_it() {
    let (dir, mut a) = project_app(
        "served-php",
        &[
            (".git/HEAD", "ref: refs/heads/master\n"),
            ("packages/billing/composer.json", "{}\n"),
            (
                "packages/billing/src/Invoice.php",
                "<?php\n\nfunction size(string $s): int\n{\n    return strlen($s);\n}\n",
            ),
        ],
    );
    a.no_external();
    let stubs = external_root(
        "served-php",
        &[(
            "lib/stub/standard/standard_0.php",
            "<?php\n\nfunction strlen(string $string): int {}\n",
        )],
    );
    let standard = stubs.join("lib/stub/standard/standard_0.php");
    let log = serve_as(
        &mut a,
        &definition(&at_(&uri(&standard), 2, 9)),
        ("php", "intelephense"),
    );
    d_on(&mut a, "packages/billing/src/Invoice.php", "strlen");
    answered(&mut a);
    assert_eq!(
        (at(&a), a.message.as_str()),
        (
            (standard.canonicalize().unwrap(), 2),
            "strlen: via intelephense"
        )
    );
    let all = got(&log);
    let initialize = all.iter().find(|m| m["method"] == "initialize").unwrap();
    assert_eq!(initialize["params"]["rootUri"], uri(&dir));
    let open = all.iter().find(|m| m["method"] == "textDocument/didOpen");
    assert_eq!(open.unwrap()["params"]["textDocument"]["languageId"], "php");
    assert_eq!(counted(&mut a), ["jump/PHP/intelephense/waited"]);
}

#[test]
fn a_c_sharp_file_goes_to_csharp_ls_at_the_repository_not_at_its_csproj() {
    let (dir, mut a) = project_app(
        "served-csharp",
        &[
            (".git/HEAD", "ref: refs/heads/master\n"),
            (
                "src/Api/Api.csproj",
                "<Project Sdk=\"Microsoft.NET.Sdk\" />\n",
            ),
            (
                "src/Api/Program.cs",
                "var greeter = new Greeter();\nConsole.WriteLine(greeter.Hello());\n",
            ),
            (
                "src/Api/Greeter.cs",
                "namespace Api;\n\npublic class Greeter\n{\n    public string Hello() => \"hi\";\n}\n",
            ),
        ],
    );
    let greeter = dir.join("src/Api/Greeter.cs");
    let log = serve_as(
        &mut a,
        &definition(&at_(&uri(&greeter), 2, 13)),
        ("csharp", "csharp-ls"),
    );
    d_on(&mut a, "src/Api/Program.cs", "Greeter");
    answered(&mut a);
    assert_eq!(
        (at(&a), a.message.as_str()),
        ((greeter, 2), "Greeter: via csharp-ls")
    );
    let all = got(&log);
    let initialize = all.iter().find(|m| m["method"] == "initialize").unwrap();
    assert_eq!(initialize["params"]["rootUri"], uri(&dir));
    let open = all.iter().find(|m| m["method"] == "textDocument/didOpen");
    assert_eq!(
        open.unwrap()["params"]["textDocument"]["languageId"],
        "csharp"
    );
    assert_eq!(counted(&mut a), ["jump/C#/csharp-ls/waited"]);
}

#[test]
fn a_change_on_disk_reaches_the_servers_as_created_or_changed_and_a_read_not_at_all() {
    use crate::app::served::appeared;
    use notify::EventKind;
    use notify::event::{AccessKind, CreateKind, DataChange, ModifyKind, RemoveKind, RenameMode};
    let rename = |mode| EventKind::Modify(ModifyKind::Name(mode));
    assert_eq!(appeared(EventKind::Access(AccessKind::Any)), None);
    assert_eq!(appeared(EventKind::Create(CreateKind::File)), Some(true));
    assert_eq!(appeared(rename(RenameMode::To)), Some(true));
    assert_eq!(appeared(rename(RenameMode::Any)), Some(true));
    let written = EventKind::Modify(ModifyKind::Data(DataChange::Content));
    assert_eq!(appeared(written), Some(false));
    assert_eq!(appeared(EventKind::Remove(RemoveKind::File)), Some(false));
}
