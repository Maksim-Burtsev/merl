use super::{LONG, Scratch};
use crate::lsp::{Failed, Launch, Place, Ready, Server, cargo_package, language_id, root, wire};
use crate::servers::{Found, Machine, cargo_workspace, find, language};
use crate::theme::ServerSetting;
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap};
use std::ffi::OsString;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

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
const FAILED: &str = "$failed";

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
    let progress = |kind: &str| {
        json!({ "jsonrpc": "2.0", "method": "$/progress",
                "params": { "token": "read", "value": { "kind": kind } } })
    };
    let read = json!([{ "send": [progress("begin"), progress("end")] }]);
    let on = json!({
        "initialize": [group.initialize],
        "initialized": read,
        "textDocument/definition": replies,
    })
    .to_string()
    .replace("$root", &wire::uri(&std::fs::canonicalize(&root).unwrap()))
    .replace(OUTSIDE, &wire::uri(&outside));
    let mut server = s.start_at(
        &root,
        &serde_json::from_str(&on).unwrap(),
        Ready::Initialized,
    );
    let mut wrong = Vec::new();
    for cursor in &group.cursors {
        let file = root.join(&cursor.file);
        let asked = server
            .definition(&file, cursor.text.clone(), cursor.line, cursor.col)
            .unwrap();
        let got: Vec<_> = match asked.answer.recv_timeout(LONG) {
            Ok(Ok(places)) => places.iter().map(|p| landed(p, &root, &outside)).collect(),
            Ok(Err(Failed)) => vec![(FAILED.to_owned(), 0, 0)],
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

#[derive(Deserialize)]
struct Job {
    top: PathBuf,
    cmd: Vec<String>,
    env: Vec<(String, String)>,
    options: Value,
    settings: Value,
    per_root: bool,
    quiescent: bool,
    pause_ms: u64,
    cursors: Vec<(String, usize, usize)>,
    out: PathBuf,
    log: PathBuf,
}

fn press(server: &mut Server, file: &Path, text: &str, line: usize, col: usize) -> (u128, Value) {
    let start = Instant::now();
    let places = server
        .definition(file, text.to_owned(), line, col)
        .and_then(|asked| asked.answer.recv_timeout(Duration::from_secs(180)).ok())
        .and_then(Result::ok);
    let ms = start.elapsed().as_micros();
    let places = places.map(|p| {
        p.iter()
            .map(|p| json!([p.path, p.line, p.col]))
            .collect::<Vec<_>>()
    });
    (ms, json!(places))
}

#[test]
fn the_client_asked_directly_plays_a_job_of_tools_lsp_bench() {
    let Some(job) = std::env::var_os("MERL_LSP_BENCH") else {
        return;
    };
    let job: Job = serde_json::from_str(job.to_str().unwrap()).unwrap();
    let launch = |settings| Launch {
        command: PathBuf::from(&job.cmd[0]),
        args: job.cmd[1..].iter().map(OsString::from).collect(),
        env: job.env.iter().map(|(k, v)| (k.into(), v.into())).collect(),
        options: job.options.clone(),
        settings,
        ready: if job.quiescent {
            Ready::Quiescent
        } else {
            Ready::Initialized
        },
    };
    let begun = Instant::now();
    let mut servers: BTreeMap<PathBuf, Server> = BTreeMap::new();
    let machine = Machine::here(HashMap::new());
    let cargo = crate::servers::cargo(&machine);
    let mut cargo_said: HashMap<PathBuf, Option<PathBuf>> = HashMap::new();
    let mut out = std::fs::File::create(&job.out).unwrap();
    let mut ask = |(name, line, col): &(String, usize, usize)| {
        let file = job.top.join(name);
        let text = std::fs::read_to_string(&file).unwrap_or_default();
        let id = language_id(&file, &text);
        let package = (id == "rust")
            .then(|| cargo_package(&file, &job.top))
            .flatten();
        let said = package.and_then(|p| {
            let ask = || (cargo.as_ref()).and_then(|c| cargo_workspace(c, &p, &job.top, &machine));
            cargo_said.entry(p.clone()).or_insert_with(ask).clone()
        });
        let root = root(&file, id, &job.top, servers.keys(), said.as_deref());
        let server = servers.entry(root.clone()).or_insert_with(|| {
            let found = language(&file, &text).map(|lang| {
                let mut machine = machine.clone();
                let command = ServerSetting::Command(job.cmd.join(" "));
                machine.config.insert(lang.key.to_owned(), command);
                find(lang, &root, &machine)
            });
            let settings = match found {
                Some(Found::Server(found)) if job.per_root => found.settings,
                _ => job.settings.clone(),
            };
            Server::start(launch(settings), &root, job.log.clone())
        });
        std::thread::sleep(Duration::from_millis(job.pause_ms));
        let (took, places) = press(server, &file, &text, *line, *col);
        (took, places, root, begun.elapsed().as_micros())
    };
    let mut unanswered = Vec::new();
    for cursor in &job.cursors {
        let (first, places, root, since) = ask(cursor);
        let (again, ..) = ask(cursor);
        let (name, line, col) = cursor;
        let row = json!({
            "file": name, "line": line, "col": col, "root": root,
            "first_us": first, "again_us": again, "places": places,
            "since_start_us": since,
        });
        writeln!(out, "{row}").unwrap();
        if places == json!([]) {
            unanswered.push(cursor);
        }
    }
    for cursor in unanswered {
        let (_, places, root, since) = ask(cursor);
        let (name, line, col) = cursor;
        let row = json!({
            "file": name, "line": line, "col": col, "root": root, "late": true, "places": places,
            "since_start_us": since,
        });
        writeln!(out, "{row}").unwrap();
    }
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
