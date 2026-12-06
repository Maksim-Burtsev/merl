use super::review_deleted::{on_deleted, orders_review};
use super::*;
use crate::app::served::Servers;
use crate::lsp::tests::stand_in;
use crate::servers::Machine;
use crate::theme::ServerSetting;
use serde_json::{Value, json};

const B: &str = "def make():\n    return 1\n\n\ndef make():\n    return 2\n";

fn serve(a: &mut App, on: &Value) -> PathBuf {
    let (machine, log) = stand_in::as_pyright(&a.root.with_extension("bin"), on);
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

fn got(log: &Path) -> Vec<Value> {
    (std::fs::read_to_string(log).unwrap_or_default().lines())
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

fn methods(log: &Path) -> Vec<String> {
    (got(log).iter())
        .filter_map(|m| m["method"].as_str().map(str::to_owned))
        .collect()
}

fn pids(log: &Path) -> Vec<u32> {
    (got(log).iter())
        .filter_map(|m| m["pid"].as_u64())
        .map(|p| u32::try_from(p).unwrap())
        .collect()
}

fn alive(pid: u32) -> bool {
    std::process::Command::new("ps")
        .args(["-p", &pid.to_string()])
        .stdout(std::process::Stdio::null())
        .status()
        .unwrap()
        .success()
}

fn until(what: impl Fn() -> bool) {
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

fn uri(path: &Path) -> String {
    format!("file://{}", std::fs::canonicalize(path).unwrap().display())
}

fn at_(uri: &str, line: usize, character: usize) -> Value {
    let start = json!({ "line": line, "character": character });
    json!({ "uri": uri, "range": { "start": start, "end": start } })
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
}

#[test]
fn several_places_open_the_list_once_a_line_without_the_cursor_s_own() {
    let (dir, mut a, _) = served("list", &json!({}));
    let (a_py, b) = (uri(&dir.join("a.py")), uri(&dir.join("b.py")));
    let places = json!([
        at_(&b, 4, 4),
        at_(&a_py, 3, 0),
        at_(&b, 0, 5),
        at_(&b, 0, 4),
        at_(&a_py, 2, 0)
    ]);
    serve(&mut a, &definition(&places));
    d_on(&mut a, "a.py", "value = make");
    answered(&mut a);
    assert_eq!(a.message, "make: via pyright, 3 declarations");
    let rows: Vec<String> = {
        let p = a.picker.as_mut().expect("the list");
        p.settle();
        (p.window(9).0.into_iter()).map(|r| r.item.label).collect()
    };
    assert_eq!(
        rows,
        [
            "b.py:1: def make():",
            "b.py:5: def make():",
            "a.py:4: print(value)"
        ]
    );
    assert_eq!(at(&a), (dir.join("a.py"), 2));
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
    assert!(methods(&log).contains(&"textDocument/implementation".to_owned()));
    assert_eq!(
        (at(&a), a.message.as_str()),
        ((dir.join("b.py"), 4), "make: via pyright")
    );
}

#[test]
fn a_press_while_the_server_loads_is_held_and_lands_when_it_answers() {
    let (dir, mut a, _) = served("loading", &json!({}));
    let b = uri(&dir.join("b.py"));
    let on = json!({
        "initialize": [{ "result": { "capabilities": {} }, "after_ms": 1500 }],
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
        "initialize": [{ "result": { "capabilities": {} }, "after_ms": 400,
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
        "initialize": [{ "result": { "capabilities": {} }, "after_ms": 800 }],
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
}

#[test]
fn a_markdown_link_opens_its_file_with_no_server() {
    let (dir, mut a, log) = served("markdown", &json!({}));
    d_on(&mut a, "README.md", "the maker");
    assert_eq!(a.buf.path.as_deref(), Some(&*dir.join("b.py")));
    assert_eq!(pids(&log).len(), 0, "a server started");
}

#[test]
fn d_on_a_deleted_line_in_review_says_no_definition() {
    let (dir, mut a) = orders_review("served-deleted");
    let log = serve(&mut a, &json!({}));
    let service = dir.join("app/services/orders.py");
    on_deleted(
        &mut a,
        &service,
        "get_order_with_items",
        "get_order_with_items",
    );
    let from = a.at();
    press(&mut a, KeyCode::Char('d'), KeyModifiers::NONE);
    assert_eq!((a.at(), a.message.as_str()), (from, "no definition"));
    assert!(!methods(&log).contains(&"textDocument/definition".to_owned()));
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

#[test]
fn three_servers_run_at_once_and_one_not_asked_for_ten_minutes_stops() {
    let files: Vec<(String, &str)> = (1..=4)
        .flat_map(|n| {
            [
                (format!("p{n}/pyproject.toml"), ""),
                (format!("p{n}/m.py"), "x = 1\n"),
            ]
        })
        .collect();
    let files: Vec<(&str, &str)> = files.iter().map(|(p, t)| (p.as_str(), *t)).collect();
    let (dir, mut a) = project_app("served-three", &files);
    let log = serve(&mut a, &json!({}));
    let servers = a.background.servers.as_mut().unwrap();
    let now = Instant::now();
    for n in 1..=4 {
        servers.show(&dir.join(format!("p{n}/m.py")), "x = 1\n".into(), now);
        until(|| pids(&log).len() == n);
    }
    let p = pids(&log);
    until(|| !alive(p[0]));
    assert!(p[1..].iter().all(|&pid| alive(pid)), "{p:?}");
    servers.tick(now + Duration::from_secs(601));
    until(|| p[1..].iter().all(|&pid| !alive(pid)));
    servers.show(&dir.join("p2/m.py"), "x = 1\n".into(), now);
    assert_eq!(
        pids(&log).len(),
        4,
        "an idle server waits for d, not for a file shown"
    );
}
