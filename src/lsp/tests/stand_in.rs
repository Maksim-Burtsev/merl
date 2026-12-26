use crate::lsp::wire;
use crate::servers::Machine;
use crate::theme::ServerSetting;
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::io::Write;
use std::path::{Path, PathBuf};

pub const TABLE: &str = "MERL_LSP_STAND_IN";
pub const TEST: &str = "lsp::tests::stand_in::serve";
pub const FIRST_ASK: u64 = crate::lsp::FIRST_REQUEST;

pub fn capabilities() -> Value {
    let pyright_s = json!({ "workDoneProgress": true });
    json!({ "definitionProvider": pyright_s, "implementationProvider": true })
}

#[derive(Deserialize)]
struct Table {
    log: PathBuf,
    #[serde(default)]
    on: HashMap<String, Vec<Act>>,
}

#[derive(Deserialize, Default, Clone)]
#[serde(default, deny_unknown_fields)]
pub struct Act {
    result: Value,
    error: Option<Value>,
    send: Vec<Value>,
    after_ms: u64,
    silent: bool,
    exit: Option<i32>,
    stderr: String,
    stderr_open_s: u64,
    child: bool,
}

impl Table {
    fn act(&self, method: &str, nth: usize) -> Act {
        if let Some(acts) = self.on.get(method) {
            return acts
                .get(nth)
                .or_else(|| acts.last())
                .cloned()
                .unwrap_or_default();
        }
        match method {
            "initialize" => Act {
                result: json!({ "capabilities": capabilities() }),
                ..Act::default()
            },
            "exit" => Act {
                exit: Some(0),
                ..Act::default()
            },
            _ => Act::default(),
        }
    }
}

pub fn as_pyright(bin: &Path, on: &Value) -> (Machine, PathBuf) {
    as_server(bin, on, ("python", "pyright-langserver"))
}

pub fn as_server(bin: &Path, on: &Value, (key, program): (&str, &str)) -> (Machine, PathBuf) {
    drop(std::fs::remove_dir_all(bin));
    std::fs::create_dir_all(bin).unwrap();
    let link = bin.join(program);
    std::os::unix::fs::symlink(std::env::current_exe().unwrap(), &link).unwrap();
    let log = bin.join("got.jsonl");
    let table = json!({ "log": log, "on": on });
    let command = format!("{} --exact {TEST} --nocapture", link.display());
    let machine = Machine {
        home: None,
        env: std::env::vars_os()
            .filter(|(k, _)| k != "PATH")
            .chain([(TABLE.into(), table.to_string().into())])
            .collect(),
        toolchains: Vec::new(),
        config: HashMap::from([(key.to_owned(), ServerSetting::Command(command))]),
    };
    (machine, log)
}

pub fn got(log: &Path) -> Vec<Value> {
    (std::fs::read(log).unwrap_or_default())
        .split_inclusive(|&b| b == b'\n')
        .filter(|line| line.ends_with(b"\n"))
        .map(|line| serde_json::from_slice(line).unwrap())
        .collect()
}

#[test]
fn a_line_the_stand_in_is_still_writing_is_left_for_the_next_read() {
    let log = std::env::temp_dir().join(format!("merl-half-line-{}", std::process::id()));
    let whole = "{\"pid\":1}\n{\"method\":\"é\"}\n";
    let mid_letter = whole.find('é').unwrap() + 1;
    for cut in [whole.len() - 1, mid_letter] {
        std::fs::write(&log, whole.as_bytes().get(..cut).unwrap()).unwrap();
        assert_eq!(got(&log), [json!({ "pid": 1 })], "cut at byte {cut}");
    }
    std::fs::write(&log, whole).unwrap();
    assert_eq!(got(&log), [json!({ "pid": 1 }), json!({ "method": "é" })]);
    std::fs::remove_file(log).unwrap();
}

fn fill(template: &Value, got: &Value) -> Value {
    let mut text = template.to_string();
    let params = &got["params"];
    for (name, value) in [
        ("$uri", &params["textDocument"]["uri"]),
        ("$id", &params["id"]),
    ] {
        text = text.replace(&Value::from(name).to_string(), &value.to_string());
    }
    serde_json::from_str(&text).unwrap()
}

#[test]
fn serve() {
    let Some(table) = std::env::var_os(TABLE) else {
        return;
    };
    let table: Table = serde_json::from_str(table.to_str().unwrap()).unwrap();
    let mut log = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&table.log)
        .unwrap();
    let env: Vec<String> = std::env::vars_os()
        .map(|(k, _)| k.to_string_lossy().into_owned())
        .collect();
    log.write_all(format!("{}\n", json!({ "pid": std::process::id(), "env": env })).as_bytes())
        .unwrap();
    let mut seen: HashMap<String, usize> = HashMap::new();
    let mut input = std::io::stdin().lock();
    let mut out = std::io::stdout().lock();
    while let Some(got) = wire::read(&mut input) {
        log.write_all(format!("{got}\n").as_bytes()).unwrap();
        let method = got["method"].as_str().unwrap_or_default().to_owned();
        let nth = seen.entry(method.clone()).or_default();
        let act = table.act(&method, *nth);
        *nth += 1;
        if act.child {
            let held = "sleep 60 </dev/null >/dev/null 2>&1 & echo $!";
            let started = std::process::Command::new("sh")
                .args(["-c", held])
                .output()
                .unwrap();
            let child: u64 = String::from_utf8_lossy(&started.stdout)
                .trim()
                .parse()
                .unwrap();
            log.write_all(format!("{}\n", json!({ "child": child })).as_bytes())
                .unwrap();
        }
        if !act.stderr.is_empty() {
            eprintln!("{}", act.stderr);
        }
        std::thread::sleep(std::time::Duration::from_millis(act.after_ms));
        let mut reply: Vec<Value> = act.send.iter().map(|m| fill(m, &got)).collect();
        if let Some(id) = got.get("id").filter(|_| !act.silent && !method.is_empty()) {
            reply.push(match &act.error {
                Some(error) => json!({ "jsonrpc": "2.0", "id": id, "error": error }),
                None => json!({ "jsonrpc": "2.0", "id": id, "result": fill(&act.result, &got) }),
            });
        }
        for message in reply {
            out.write_all(&wire::frame(&message)).unwrap();
        }
        out.flush().unwrap();
        if let Some(code) = act.exit {
            if act.stderr_open_s > 0 {
                let held = format!("sleep {} </dev/null >/dev/null &", act.stderr_open_s);
                std::process::Command::new("sh")
                    .args(["-c", &held])
                    .status()
                    .unwrap();
            }
            std::process::exit(code);
        }
    }
    std::process::exit(0);
}
