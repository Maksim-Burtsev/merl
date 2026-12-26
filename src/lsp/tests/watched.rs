use super::{Ready, Scratch, Server};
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
    started_at(s, &s.root(), on, answered)
}

fn started_at(s: &Scratch, root: &Path, on: &Value, answered: &str) -> (Server, PathBuf) {
    std::fs::create_dir_all(root).unwrap();
    let server = s.start_at(root, on, Ready::Initialized);
    s.until(|got| (got.iter()).any(|m| m["id"] == answered && m.get("result").is_some()));
    (server, root.canonicalize().unwrap())
}

fn sent_after(on: &mut Value, message: Value) {
    let send = on["initialized"][0]["send"].as_array_mut().unwrap();
    send.push(message);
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
    let under_a_store = s.root().join("repo/.git/worktrees/proj");
    let (mut server, root) = started_at(&s, &under_a_store, &on, "watch");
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
        "git's own files are no project's change, even for a project that lives under .git"
    );
}

#[test]
fn a_glob_is_matched_from_the_root_its_star_stops_at_a_slash_and_no_kind_is_every_kind() {
    let s = Scratch::new("watched-globs");
    let base = wire::uri(&s.root().canonicalize().unwrap());
    let on = registering(&json!([
        { "globPattern": "Cargo.toml" },
        { "globPattern": "*.py" },
        { "globPattern": { "baseUri": base, "pattern": "{**/*.ts,**/*.tsx}" } },
        { "globPattern": { "baseUri": base, "pattern": "{src/**,tests/**}" } },
        { "globPattern": { "baseUri": base, "pattern": "[z-a]*" } },
    ]));
    let (mut server, root) = started(&s, &on, "watch");
    let [manifest, top, deeper, root_ts, deep_tsx, deep_src] = [
        "Cargo.toml",
        "a.py",
        "sub/b.py",
        "index.ts",
        "pkg/ui/app.tsx",
        "src/lsp/watched.rs",
    ]
    .map(|f| root.join(f));
    for f in [&manifest, &top, &deeper, &root_ts, &deep_tsx, &deep_src] {
        write(f, "");
    }
    server.on_disk(
        &[
            root,
            manifest.clone(),
            top.clone(),
            deeper,
            root_ts.clone(),
            deep_tsx.clone(),
            deep_src.clone(),
        ],
        false,
    );
    let one = json!([
        change(&manifest, 2),
        change(&top, 2),
        change(&root_ts, 2),
        change(&deep_tsx, 2),
        change(&deep_src, 2),
    ]);
    assert_eq!(notices(&s), [one]);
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
    sent_after(&mut taken_back, unregister);
    let mut replaced = registering(&json!([{ "globPattern": "**" }]));
    let mut again = registering(&json!([{ "globPattern": "**/*.md" }]));
    again["initialized"][0]["send"][0]["id"] = json!("again");
    sent_after(&mut replaced, again["initialized"][0]["send"][0].take());
    let deletions_only = registering(&json!([{ "globPattern": "**/*.py", "kind": 4 }]));
    let watch_nothing = registering(&json!([]));
    for (name, on, answered) in [
        ("nothing", watch_nothing, "watch"),
        ("taken-back", taken_back, "back"),
        ("replaced-under-its-id", replaced, "again"),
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
