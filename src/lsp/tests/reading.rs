use super::{LONG, Scratch, State, answer, at, definitions_sent, wait_for};
use crate::lsp::Place;
use crate::lsp::worker::REPORTS_WORK_WITHIN;
use serde_json::{Value, json};
use std::sync::mpsc::RecvTimeoutError;
use std::time::{Duration, Instant};

const TEXT: &str = "a\nb\n";

fn progress(kind: &str) -> Value {
    json!({ "jsonrpc": "2.0", "method": "$/progress",
            "params": { "token": "index", "value": { "kind": kind } } })
}

fn line_1(s: &Scratch) -> Place {
    Place {
        path: s.root().join("a.rs"),
        line: 1,
        col: 0,
        end: (1, 0),
    }
}

fn first_answer_was_empty(s: &Scratch, asked: &super::Asked) {
    s.until(|got| got.iter().any(|m| m["method"] == "textDocument/definition"));
    assert_eq!(
        asked.answer.recv_timeout(Duration::from_millis(300)),
        Err(RecvTimeoutError::Timeout)
    );
    assert_eq!(definitions_sent(s), 1);
}

#[test]
fn an_empty_answer_while_the_server_reads_the_project_is_asked_again_at_its_next_report() {
    let s = Scratch::new("reading-report");
    let mut server = s.start(&json!({
        "initialized": [{ "send": [progress("begin")] }],
        "textDocument/didOpen": [{}, { "send": [progress("report")] }],
        "textDocument/definition": [{ "result": null }, { "result": at("$uri", 1, 0) }],
    }));
    let asked = server.definition(&s.root().join("a.rs"), TEXT.into(), 0, 0);
    let asked = asked.unwrap();
    first_answer_was_empty(&s, &asked);
    assert_eq!(server.state(), State::Loading);
    server.open(&s.root().join("b.rs"), "b\n".into());
    assert_eq!(answer(&asked), [line_1(&s)]);
    assert_eq!(definitions_sent(&s), 2);
}

#[test]
fn an_empty_answer_once_the_server_has_read_the_project_is_no_definition() {
    let s = Scratch::new("reading-done");
    let mut server = s.start(&json!({
        "initialized": [{ "send": [progress("begin")] }],
        "textDocument/didOpen": [{}, { "send": [progress("end")] }],
        "textDocument/definition": [{ "result": null }],
    }));
    let asked = server.definition(&s.root().join("a.rs"), TEXT.into(), 0, 0);
    let asked = asked.unwrap();
    first_answer_was_empty(&s, &asked);
    server.open(&s.root().join("b.rs"), "b\n".into());
    assert_eq!(answer(&asked), []);
    assert_eq!(definitions_sent(&s), 2);
    wait_for(&mut server, State::Ready);
}

#[test]
fn an_empty_answer_from_a_server_that_reports_no_work_is_asked_again_after_its_first_seconds() {
    let s = Scratch::new("reading-grace");
    let started = Instant::now();
    let mut server = s.start(&json!({
        "textDocument/definition": [{ "result": null }, { "result": at("$uri", 1, 0) }],
    }));
    let asked = server.definition(&s.root().join("a.rs"), TEXT.into(), 0, 0);
    let asked = asked.unwrap();
    first_answer_was_empty(&s, &asked);
    assert_eq!(server.state(), State::Loading);
    assert_eq!(answer(&asked), [line_1(&s)]);
    assert!(started.elapsed() >= REPORTS_WORK_WITHIN);
    assert_eq!(definitions_sent(&s), 2);
}

#[test]
fn an_answer_with_a_place_lands_at_once_while_the_server_reads_or_has_not_said() {
    for (tag, initialized) in [
        (
            "reading-lands-open",
            json!([{ "send": [progress("begin")] }]),
        ),
        ("reading-lands-silent", json!([{}])),
    ] {
        let s = Scratch::new(tag);
        let mut server = s.start(&json!({
            "initialized": initialized,
            "textDocument/definition": [{ "result": at("$uri", 1, 0) }],
        }));
        let asked = server.definition(&s.root().join("a.rs"), TEXT.into(), 0, 0);
        let asked = asked.unwrap();
        assert_eq!(asked.answer.recv_timeout(LONG), Ok(Ok(vec![line_1(&s)])));
        assert_eq!(definitions_sent(&s), 1, "{tag}");
    }
}

#[test]
fn a_wait_its_caller_dropped_is_not_asked_again() {
    let s = Scratch::new("reading-dropped");
    let mut server = s.start(&json!({
        "initialized": [{ "send": [progress("begin")] }],
        "textDocument/didOpen": [{}, { "send": [progress("report")] }],
        "textDocument/definition": [{ "result": null }],
    }));
    let asked = server.definition(&s.root().join("a.rs"), TEXT.into(), 0, 0);
    let asked = asked.unwrap();
    first_answer_was_empty(&s, &asked);
    drop(asked);
    server.open(&s.root().join("b.rs"), "b\n".into());
    let opened =
        |got: &[Value]| (got.iter().filter(|m| m["method"] == "textDocument/didOpen")).count();
    s.until(|got| opened(got) == 2);
    std::thread::sleep(Duration::from_millis(300));
    assert_eq!(definitions_sent(&s), 1);
}
