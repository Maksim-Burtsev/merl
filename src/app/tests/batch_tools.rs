use super::*;
use serde_json::{Value, json};

const COMMON: &str =
    "- PR bodies end with:\n    Footer line\n\n- Commit trailers:\n    Trailer: x\n";

fn epic_body(
    name: &str,
    ledger: &str,
    common: &str,
    transcripts: &[(&str, Vec<Value>)],
) -> (std::process::Output, PathBuf) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let dir = std::env::temp_dir().join(format!("merl-{name}-{}", std::process::id()));
    drop(std::fs::remove_dir_all(&dir));
    std::fs::create_dir_all(dir.join("bin")).unwrap();
    let gh = dir.join("bin/gh");
    std::fs::write(&gh, "#!/bin/sh\necho \"$@\"\n").unwrap();
    std::fs::set_permissions(&gh, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
    std::fs::write(dir.join("ledger.md"), ledger).unwrap();
    std::fs::write(dir.join("COMMON.md"), common).unwrap();
    let subagents = dir.join(".claude/projects/p/s/subagents");
    std::fs::create_dir_all(&subagents).unwrap();
    let canonical = dir.canonicalize().unwrap().display().to_string();
    for (agent, lines) in transcripts {
        let text: String = lines.iter().map(|l| format!("{l}\n")).collect();
        std::fs::write(
            subagents.join(format!("agent-{agent}.jsonl")),
            text.replace("{run}", &canonical),
        )
        .unwrap();
    }
    let path = format!(
        "{}:{}",
        dir.join("bin").display(),
        std::env::var("PATH").unwrap()
    );
    let run = std::process::Command::new("python3")
        .arg(root.join(".claude/skills/batch/bin/epic-body"))
        .arg(&dir)
        .env("PATH", path)
        .env("HOME", &dir)
        .output()
        .unwrap();
    (run, dir)
}

#[test]
fn epic_body_closes_what_the_ledger_does_not_mark_part() {
    let (run, dir) = epic_body(
        "epic-body",
        "| Lane | Task | Kind | Branch | Agent | State |\n|---|---|---|---|---|---|\n\
        | A | #1 cmake | epic | b/1 | x | merged in epic; upstream report left to owner |\n\
        | B | #2 #3 ts | epic | b/2 | x | part #3: merged in epic |\n\
        | C | #4 docs | epic | b/4 | x | PART: merged in epic |\n",
        COMMON,
        &[],
    );
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    let body = std::fs::read_to_string(dir.join("epic-body.md")).unwrap();
    assert!(
        body.starts_with("Closes #1, closes #2.\n\nPart of #3, #4:"),
        "{body}"
    );
    assert!(
        body.contains("### #1: issue view 1 --repo Maksim-Burtsev/merl "),
        "{body}"
    );
}

#[test]
fn epic_body_names_the_header_it_reads_and_writes_nothing_without_it() {
    for ledger in [
        "| Task | Issue | Kind | Branch | Agent | State |\n|---|---|---|---|---|---|\n\
         | str1530 | #1530 | epic | b/str1530 | x | merged into epic |\n",
        "| Name | Task | Kind | Branch | Agent | State |\n|---|---|---|---|---|---|\n\
         | str1530 | #1530 | own PR | b/str1530 | x | PR open |\n",
        "no table\n",
    ] {
        let (run, dir) = epic_body("epic-body-header", ledger, "", &[]);
        assert!(!run.status.success(), "{ledger}");
        assert!(
            String::from_utf8_lossy(&run.stderr)
                .contains("| Name | Task | Kind | Branch | Agent | State | Tokens | Min |"),
            "{}",
            String::from_utf8_lossy(&run.stderr)
        );
        assert!(!dir.join("epic-body.md").exists(), "{ledger}");
    }
}

#[test]
fn epic_body_names_the_footer_label_it_reads_and_writes_nothing_without_it() {
    let ledger = "| Name | Task | Kind | Branch | Agent | State | Tokens | Min |\n|---|---|---|---|---|---|---|---|\n\
        | str1530 | #1530 | epic | b/str1530 | x | merged into epic | 1 | 1 |\n";
    let (run, dir) = epic_body(
        "epic-body-footer",
        ledger,
        &COMMON.replace(
            "PR bodies end with:",
            "PR bodies (only if a task file asks for a PR) end with:",
        ),
        &[],
    );
    let stderr = String::from_utf8_lossy(&run.stderr);
    assert!(!run.status.success(), "{stderr}");
    assert!(stderr.contains("under PR bodies end with: in "), "{stderr}");
    assert!(!dir.join("epic-body.md").exists(), "{stderr}");
    let (run, dir) = epic_body(
        "epic-body-trailers",
        ledger,
        "- PR bodies end with:\n    Footer line\n",
        &[],
    );
    let stderr = String::from_utf8_lossy(&run.stderr);
    assert!(!run.status.success(), "{stderr}");
    assert!(stderr.contains("under Commit trailers: in "), "{stderr}");
    assert!(!dir.join("epic-body.md").exists(), "{stderr}");
    let (run, dir) = epic_body("epic-body-footer", ledger, COMMON, &[]);
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    let body = std::fs::read_to_string(dir.join("epic-body.md")).unwrap();
    assert!(body.ends_with("Keys — none\n\nFooter line\n"), "{body}");
    let squash = std::fs::read_to_string(dir.join("squash-msg.txt")).unwrap();
    assert!(squash.ends_with("\n\nTrailer: x\n"), "{squash}");
}

#[test]
fn epic_body_finds_a_report_by_name_by_branch_and_by_the_agent_after_a_restart() {
    let prompt = |task: &str| json!({"type": "user", "message": {"role": "user", "content": format!("Read {{run}}/task-{task}.md")}});
    let said = |stop: &str, text: &str| json!({"type": "assistant", "message": {"stop_reason": stop, "content": [{"type": "text", "text": text}]}});
    let report = |what: &str| {
        said(
            "end_turn",
            &format!("- **Before:** {what} before\n- **After:** {what} after"),
        )
    };
    let stopped = json!({"type": "user", "message": {"role": "user", "content": [
        {"type": "text", "text": "[Request interrupted by user for tool use]"}
    ]}});
    let (run, dir) = epic_body(
        "epic-body-reports",
        "| Name | Task | Kind | Branch | Agent | State | Tokens | Min |\n|---|---|---|---|---|---|---|---|\n\
        | dartcs | #1 | epic | b/dartcs-family | x | merged | 1 | 1 |\n\
        | str | #2 | epic | b/str1530 | x | merged | 1 | 1 |\n\
        | swift | #3 | epic | b/swift-family | a57225e6 -> a998829b | merged | 1 | 1 |\n\
        | kettle | #4 | epic | b/kettle-family | x | merged | 1 | 1 |\n\
        | wj | #5 | epic | b/wj | x | merged | 1 | 1 |\n\
        | plain | #6 | epic | b/plain | x | merged | 1 | 1 |\n",
        COMMON,
        &[
            ("a9129306686dd2957", vec![prompt("dartcs"), report("Dart")]),
            (
                "a1000000000000000",
                vec![prompt("str1530"), report("String")],
            ),
            (
                "a57225e691544acc7",
                vec![
                    prompt("swift"),
                    said("stop_sequence", "You've hit your limit"),
                ],
            ),
            (
                "a998829be22189ef1",
                vec![prompt("swift-restart"), report("Swift")],
            ),
            (
                "a6e81cd4b36efb4c3",
                vec![
                    prompt("kettle"),
                    report("Kettle"),
                    said("tool_use", "Checking the notice."),
                    stopped,
                ],
            ),
            (
                "a4444444444444444",
                vec![
                    prompt("wj"),
                    report("Early"),
                    report("Motion"),
                    said(
                        "end_turn",
                        "That notice was only the watcher. The report above stands.\n- **Test:** still green",
                    ),
                ],
            ),
            (
                "a5555555555555555",
                vec![
                    prompt("plain"),
                    said("end_turn", "Waiting for CI."),
                    said("end_turn", "Moved the file, no fields here."),
                ],
            ),
        ],
    );
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    let body = std::fs::read_to_string(dir.join("epic-body.md")).unwrap();
    for what in ["Dart", "String", "Swift", "Kettle", "Motion"] {
        assert!(body.contains(&format!("**Today** {what} before")), "{body}");
    }
    assert!(body.contains("> Moved the file, no fields here."), "{body}");
    for stray in ["limit", "Checking", "Early", "watcher", "Waiting"] {
        assert!(!body.contains(stray), "{stray}: {body}");
    }
}

fn usage_replies(dir: &Path, reply: &Value) -> String {
    std::fs::create_dir_all(dir.join("bin")).unwrap();
    std::fs::write(dir.join("reply.json"), reply.to_string()).unwrap();
    let token = json!({"claudeAiOauth": {"accessToken": "t"}});
    for (tool, says) in [
        ("security", format!("echo '{token}'")),
        (
            "curl",
            format!("cat '{}'", dir.join("reply.json").display()),
        ),
    ] {
        let path = dir.join("bin").join(tool);
        std::fs::write(&path, format!("#!/bin/sh\n{says}\n")).unwrap();
        std::fs::set_permissions(&path, std::os::unix::fs::PermissionsExt::from_mode(0o755))
            .unwrap();
    }
    format!(
        "{}:{}",
        dir.join("bin").display(),
        std::env::var("PATH").unwrap()
    )
}

fn spend(dir: &Path, reply: &Value, args: &[&str]) -> (Option<i32>, String) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let run = std::process::Command::new("python3")
        .arg(root.join(".claude/skills/batch/bin/spend"))
        .arg(dir)
        .args(args)
        .env("PATH", usage_replies(dir, reply))
        .env("HOME", dir)
        .env("CLAUDE_CODE_SESSION_ID", "ours")
        .output()
        .unwrap();
    let out = String::from_utf8_lossy(&run.stdout).into_owned();
    (
        run.status.code(),
        out + &String::from_utf8_lossy(&run.stderr),
    )
}

#[test]
fn spend_counts_the_run_s_own_messages_and_flags_each_limit_it_reaches() {
    let dir = std::env::temp_dir().join(format!("merl-spend-{}", std::process::id()));
    drop(std::fs::remove_dir_all(&dir));
    let limits = |week: f64| {
        json!({"seven_day": {"utilization": 100}, "limits": [
            {"kind": "weekly_all", "is_active": true, "percent": 100, "percent_precise": week},
            {"kind": "weekly_scoped", "is_active": true, "percent_precise": 85,
                "scope": {"model": {"display_name": "Fable"}}},
            {"kind": "weekly_scoped", "is_active": false, "percent_precise": 99,
                "scope": {"model": {"display_name": "Idle"}}},
        ], "weekly_scoped_shares": [{"used_percent_of_weekly": 12}]})
    };
    let (code, out) = spend(&dir, &limits(40.0), &["--init"]);
    assert_eq!(code, Some(0), "{out}");
    assert!(out.starts_with("init: week 40.0, session ours, "), "{out}");

    let said = |id: &str, at: &str, model: &str, usage: Value| json!({"type": "assistant", "timestamp": at, "message": {"id": id, "model": model, "usage": usage}});
    let output = |tokens: u64| json!({"input_tokens": 0, "output_tokens": tokens});
    let later = "2999-01-01T00:00:00.000Z";
    let long_haiku =
        json!({"input_tokens": 0, "output_tokens": 0, "cache_read_input_tokens": 20_000_000});
    let cached = json!({"input_tokens": 1_000_000, "output_tokens": 0, "cache_read_input_tokens": 5_000_000,
        "cache_creation_input_tokens": 1_000_000, "cache_creation": {"ephemeral_1h_input_tokens": 500_000}});
    for (file, lines) in [
        (
            "p/ours.jsonl",
            vec![
                said(
                    "before",
                    "2000-01-01T00:00:00.000Z",
                    "claude-opus-5-6",
                    output(9_000_000),
                ),
                said("m1", later, "claude-opus-5-6", output(10)),
                said("m1", later, "claude-opus-5-6[1m]", output(500_000)),
            ],
        ),
        (
            "p/ours/subagents/agent-a1.jsonl",
            vec![said("m2", later, "claude-opus-5-6", cached)],
        ),
        (
            "q/theirs.jsonl",
            vec![
                said("m1", later, "claude-opus-5-6", output(500_000)),
                said("m3", later, "claude-sonnet-5-5", output(5_850_000)),
                said("m4", later, "claude-haiku-5-5-20260901", long_haiku),
            ],
        ),
    ] {
        let path = dir.join(".claude/projects").join(file);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        let text: String = lines.iter().map(|l| format!("{l}\n")).collect();
        std::fs::write(path, text).unwrap();
    }
    let share = "run $21.50 of $81.00 on this Mac";
    let line = |week: &str, points: &str, limits: &str| {
        format!("week {week} | {share} | run {points} pts | {limits}\n")
    };
    for (week, args, wanted) in [
        (
            60.0,
            &[][..],
            line(
                "60.0 (start 40.0, +20.0)",
                "5.3 of 15",
                "hard stop 95 | Fable 85.0",
            ),
        ),
        (
            60.0,
            &["--budget", "5", "--hard", "60", "Fable"][..],
            line(
                "60.0 (start 40.0, +20.0)",
                "5.3 of 5",
                "hard stop 60 | Fable 85.0 | BUDGET | HARDSTOP | CAP Fable",
            ),
        ),
        (
            60.0,
            &["--hard", "80", "Opus"][..],
            line("60.0 (start 40.0, +20.0)", "5.3 of 15", "hard stop 80"),
        ),
        (
            10.0,
            &["Opus"][..],
            line(
                "10.0 (start 40.0, +10.0 since its reset)",
                "2.7 of 15",
                "hard stop 95",
            ),
        ),
    ] {
        assert_eq!(spend(&dir, &limits(week), args), (Some(0), wanted));
    }

    let new = said("m5", later, "claude-next-9", output(1_000_000));
    std::fs::write(dir.join(".claude/projects/q/new.jsonl"), format!("{new}\n")).unwrap();
    let (_, out) = spend(&dir, &limits(60.0), &[]);
    assert!(
        out.contains("run $21.50 of $131.00 ") && out.ends_with(" | UNPRICED claude-next-9\n"),
        "{out}"
    );
    for (reply, why) in [
        (
            json!({"error": {"type": "rate_limit_error"}}),
            "error rate_limit_error",
        ),
        (json!({"limits": []}), "no weekly_all limit"),
        (
            json!({"limits": [{"kind": "weekly_all", "percent": 100}]}),
            "'percent_precise'",
        ),
    ] {
        let (code, out) = spend(&dir, &reply, &[]);
        assert_eq!(code, Some(2), "{out}");
        assert!(
            out.starts_with("UNREAD usage, ") && out.contains(why),
            "{out}"
        );
    }
}

#[cfg(target_os = "macos")]
fn watch(name: &str, reply: &Value, args: &[&str]) -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let dir = std::env::temp_dir().join(format!("merl-watch-{name}-{}", std::process::id()));
    drop(std::fs::remove_dir_all(&dir));
    std::fs::create_dir_all(dir.join("tasks")).unwrap();
    let path = usage_replies(&dir, reply);
    let run = std::process::Command::new("zsh")
        .arg(root.join(".claude/skills/batch/bin/watch"))
        .arg("100")
        .arg(dir.join("tasks"))
        .args(args)
        .env("PATH", path)
        .env("WATCH_SECONDS", "0")
        .output()
        .unwrap();
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    String::from_utf8_lossy(&run.stdout).into_owned()
}

#[cfg(target_os = "macos")]
#[test]
fn watch_stops_on_the_precise_week_or_the_run_s_model_cap_whichever_binds_first() {
    let week = json!({"kind": "weekly_all", "is_active": false, "percent_precise": 99.1});
    let fable = json!({"kind": "weekly_scoped", "is_active": true, "percent_precise": 100,
        "scope": {"model": {"display_name": "Fable"}}});
    let both = json!({"seven_day": {"utilization": 100}, "limits": [week, fable]});
    let fable_line = "USAGE Fable 100 (week 99.1, Fable 100), stop at 100\n";
    let opus = json!({"kind": "weekly_scoped", "is_active": true, "percent_precise": 100,
        "scope": {"model": {"display_name": "Claude Opus"}}});
    let full_week = json!({"kind": "weekly_all", "is_active": true, "percent_precise": 100});
    let half_fable = json!({"kind": "weekly_scoped", "is_active": true, "percent_precise": 50,
        "scope": {"model": {"display_name": "Fable"}}});
    let idle_fable = json!({"kind": "weekly_scoped", "is_active": false, "percent_precise": 100,
        "scope": {"model": {"display_name": "Fable"}}});
    let rounded_week = json!({"kind": "weekly_all", "is_active": true, "percent": 100});
    let only_week = json!({"seven_day": {"utilization": 100}, "limits": [week]});
    for (name, reply, args, first) in [
        ("both", &both, &[][..], fable_line),
        ("fable", &both, &["Fable"][..], fable_line),
        ("two-models", &both, &["Opus", "Fable"][..], fable_line),
        (
            "spaced",
            &json!({"limits": [week, opus]}),
            &[][..],
            "USAGE Claude Opus 100 (week 99.1, Claude Opus 100), stop at 100\n",
        ),
        (
            "full-week",
            &json!({"limits": [full_week, half_fable]}),
            &[][..],
            "USAGE week 100 (week 100, Fable 50), stop at 100\n",
        ),
        (
            "rate-limited",
            &json!({"error": {"type": "rate_limit_error"}}),
            &[][..],
            "UNREAD usage, endpoint gave error rate_limit_error\n",
        ),
        (
            "no-week",
            &json!({"limits": [fable]}),
            &[][..],
            "UNREAD usage, endpoint gave nothing\n",
        ),
        (
            "rounded-week",
            &json!({"limits": [rounded_week, fable]}),
            &[][..],
            "UNREAD usage, endpoint gave nothing\n",
        ),
    ] {
        let out = watch(name, reply, args);
        assert!(out.starts_with(first), "{name}: {out}");
        assert!(
            first.starts_with("USAGE") || !out.contains("USAGE"),
            "{name}: {out}"
        );
    }
    for (name, reply, args) in [
        ("week", &only_week, &[][..]),
        ("opus", &both, &["Opus"][..]),
        ("idle", &json!({"limits": [week, idle_fable]}), &[][..]),
    ] {
        let out = watch(name, reply, args);
        assert!(
            !out.contains("USAGE") && out.contains("TICK usage week 99.1 (week 99.1)"),
            "{name}: {out}"
        );
    }
}

#[cfg(target_os = "macos")]
#[test]
fn stuck_counts_an_agent_stopped_with_task_stop_as_finished() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let dir = std::env::temp_dir().join(format!("merl-stuck-{}", std::process::id()));
    drop(std::fs::remove_dir_all(&dir));
    std::fs::create_dir_all(&dir).unwrap();
    for (agent, last) in [
        (
            "a1000000",
            json!({"type": "assistant", "message": {"stop_reason": "end_turn", "content": [
                {"type": "text", "text": "Done."}
            ]}}),
        ),
        (
            "a2000000",
            json!({"type": "user", "message": {"role": "user", "content": [
                {"type": "text", "text": "[Request interrupted by user for tool use]"}
            ]}}),
        ),
        (
            "a3000000",
            json!({"type": "assistant", "message": {"stop_reason": "tool_use", "content": [
                {"type": "tool_use", "name": "Bash", "input": {"command": "cargo test"}}
            ]}}),
        ),
        (
            "a4000000",
            json!({"type": "user", "message": {"role": "user", "content": [
                {"type": "text", "text": "[Request interrupted by user]"}
            ]}}),
        ),
        (
            "a5000000",
            json!({"type": "user", "message": {"role": "user", "content": [
                {"type": "tool_result", "tool_use_id": "t", "content": "ok"}
            ]}}),
        ),
    ] {
        std::fs::write(dir.join(format!("{agent}.output")), format!("{last}\n")).unwrap();
    }
    let run = std::process::Command::new("zsh")
        .arg(root.join(".claude/skills/batch/bin/stuck"))
        .arg(&dir)
        .output()
        .unwrap();
    let out = String::from_utf8_lossy(&run.stdout);
    assert!(out.contains("| a3000000 |  | 0 | `cargo test"), "{out}");
    assert!(out.contains("| a5000000 |"), "{out}");
    assert!(
        !out.contains("a2000000") && !out.contains("a4000000"),
        "{out}"
    );
    assert!(out.contains("\n3 finished."), "{out}");
}
