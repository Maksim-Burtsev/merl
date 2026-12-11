use super::{Scratch, Server};
use crate::lsp::wire;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::time::Duration;

const AFTER_A_BURST: Duration = Duration::from_millis(1300);

fn registering(watchers: &Value) -> Value {
    let register = json!({
        "jsonrpc": "2.0", "id": "watch", "method": "client/registerCapability",
        "params": { "registrations": [{
            "id": "w", "method": "workspace/didChangeWatchedFiles",
            "registerOptions": { "watchers": watchers },
        }] },
    });
    json!({ "initialized": [{ "send": [register] }] })
}

fn started(s: &Scratch, on: &Value, answered: &str) -> (Server, PathBuf) {
    let server = s.start(on);
    s.until(|got| (got.iter()).any(|m| m["id"] == answered && m.get("result").is_some()));
    (server, s.root().canonicalize().unwrap())
}

fn write(file: &Path, text: &str) {
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(file, text).unwrap();
}

fn notices(s: &Scratch) -> Vec<Value> {
    std::thread::sleep(AFTER_A_BURST);
    s.got()
        .into_iter()
        .filter(|m| m["method"] == "workspace/didChangeWatchedFiles")
        .map(|m| m["params"]["changes"].clone())
        .collect()
}

fn change(file: &Path, kind: u8) -> Value {
    json!({ "uri": wire::uri(file), "type": kind })
}

#[test]
fn a_change_a_server_watches_reaches_it_in_one_notice_with_its_kind() {
    let s = Scratch::new("watched-pyright");
    let on = registering(&json!([
        { "globPattern": "**/pyrightconfig.json", "kind": 7 },
        { "globPattern": "**", "kind": 7 },
        { "globPattern": { "baseUri": "file:///opt/homebrew/lib/python3.13/site-packages", "pattern": "**" }, "kind": 7 },
    ]));
    let (mut server, root) = started(&s, &on, "watch");
    let offered = &s.first("initialize")["params"]["capabilities"]["workspace"];
    assert_eq!(
        offered["didChangeWatchedFiles"],
        json!({ "dynamicRegistration": true, "relativePatternSupport": true })
    );
    let [new, old, gone, git] = ["new.py", "old.py", "gone.py", ".git/index"].map(|f| root.join(f));
    write(&new, "x = 1\n");
    write(&old, "\nx = 2\n");
    write(&git, "");
    server.on_disk(std::slice::from_ref(&new), true);
    server.on_disk(std::slice::from_ref(&old), false);
    server.on_disk(&[gone.clone(), git], false);
    let one = json!([change(&gone, 3), change(&new, 1), change(&old, 2)]);
    assert_eq!(
        notices(&s),
        [one],
        "git's own files are no project's change"
    );
}

#[test]
fn a_burst_of_a_thousand_files_is_one_notice_of_only_what_the_server_named() {
    let s = Scratch::new("watched-gopls");
    let base = wire::uri(&s.root().canonicalize().unwrap());
    let on = registering(&json!([
        { "globPattern": "**/*.{mod,work}", "kind": 7 },
        { "globPattern": { "baseUri": { "uri": "file:///elsewhere", "name": "w" }, "pattern": "**" } },
        { "globPattern": { "baseUri": base, "pattern": "**/*.{go,mod,sum,work}" }, "kind": 7 },
    ]));
    let (mut server, root) = started(&s, &on, "watch");
    let go = (0..1000).map(|n| root.join(format!("pkg/f{n:03}.go")));
    let go: Vec<PathBuf> = go.collect();
    let (module, readme) = (root.join("go.mod"), root.join("README.md"));
    for f in go.iter().chain([&module, &readme]) {
        write(f, "package pkg\n");
    }
    for f in &go {
        server.on_disk(std::slice::from_ref(f), true);
    }
    server.on_disk(&[module.clone(), readme], false);
    let mut expected: Vec<Value> = go.iter().map(|f| change(f, 1)).collect();
    expected.insert(0, change(&module, 2));
    assert_eq!(notices(&s), [Value::Array(expected)]);
}

#[test]
fn a_server_that_names_nothing_takes_it_back_or_names_other_kinds_hears_nothing() {
    let unregister = json!({
        "jsonrpc": "2.0", "id": "back", "method": "client/unregisterCapability",
        "params": { "unregisterations": [{ "id": "w", "method": "workspace/didChangeWatchedFiles" }] },
    });
    let mut taken_back = registering(&json!([{ "globPattern": "**" }]));
    taken_back["initialized"][0]["send"]
        .as_array_mut()
        .unwrap()
        .push(unregister);
    let deletions_only = registering(&json!([{ "globPattern": "**/*.py", "kind": 4 }]));
    let watch_nothing = registering(&json!([]));
    for (name, on, answered) in [
        ("nothing", watch_nothing, "watch"),
        ("taken-back", taken_back, "back"),
        ("deletions-only", deletions_only, "watch"),
    ] {
        let s = Scratch::new(&format!("unwatched-{name}"));
        let (mut server, root) = started(&s, &on, answered);
        let file = root.join("a.py");
        write(&file, "x = 1\n");
        server.on_disk(&[file], false);
        assert_eq!(notices(&s), Vec::<Value>::new(), "{name}");
    }
}
