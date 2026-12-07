use std::ops::ControlFlow;
use std::sync::mpsc::{Receiver, channel};

use super::notes::{note, screen};
use super::review_folder::Clones;
use super::served::{alive, got, pids, until};
use super::*;
use crate::lsp::tests::stand_in;
use crate::servers::Machine;
use crate::sitting::{Asked, Open, Sitting, Target};
use crate::{Heard, Msg, Opened};
use serde_json::json;

const NONE: KeyModifiers = KeyModifiers::NONE;

fn two_repositories(tag: &str) -> (Clones, Clones) {
    let (a, b) = (
        Clones::new(&format!("{tag}-a")),
        Clones::new(&format!("{tag}-b")),
    );
    a.git("a", &["switch", "-q", "-c", "work", "main"]);
    a.commit("a", "a.py", "x = 1\n");
    a.commit("a", "b.py", "def b():\n    return 1\n");
    a.git("a", &["push", "-q", "origin", "work"]);
    let long = |first: &str, last: &str| format!("{first}\n{}{last}\n", "same\n".repeat(12));
    b.git("a", &["switch", "-q", "main"]);
    b.commit("a", "zz.txt", &long("first", "last"));
    b.git("a", &["push", "-q", "origin", "main"]);
    b.git("a", &["switch", "-q", "-c", "other", "main"]);
    b.commit("a", "other.py", "y = 2\n");
    b.commit("a", "zz.txt", &long("FIRST", "LAST"));
    b.git("a", &["push", "-q", "origin", "other"]);
    (a, b)
}

fn sitting(servers: Option<(Machine, PathBuf)>) -> (Sitting, Receiver<Msg>) {
    let (tx, heard) = channel();
    let config = crate::theme::Config::default();
    let theme = crate::theme::DEFAULT.to_owned();
    let diagrams = crate::mermaid::Diagrams::default();
    (Sitting::new(config, theme, diagrams, servers, tx), heard)
}

fn branch(repository: PathBuf, branch: &str, on_last_stop: bool) -> Target {
    Target {
        at: Opened {
            project_root: repository,
            shallow: false,
            file: None,
            at: None,
        },
        review: Some(Asked {
            branch: Some(branch.to_owned()),
            base: None,
            on_last_stop,
        }),
        sample: None,
    }
}

fn closed(sitting: &mut Sitting, open: Open) {
    assert!(sitting.close(open, &mut Vec::new()).is_none(), "refused");
}

fn hear(open: &mut Open, heard: &Receiver<Msg>, done: impl Fn(&App) -> bool) -> Vec<PathBuf> {
    let gives_up = Instant::now() + Duration::from_secs(30);
    let mut changed = Vec::new();
    while !done(&open.app) {
        assert!(Instant::now() < gives_up, "never heard");
        open.live.spawn_jobs(&mut open.app);
        let msg = heard.recv_timeout(Duration::from_millis(20));
        if let Ok(Msg::From(_, Heard::Fs(ev))) = &msg {
            changed.extend(ev.paths.iter().cloned());
        }
        assert!(open.live.on_msg(&mut open.app, msg).is_continue());
    }
    changed
}

fn files(a: &App) -> Vec<String> {
    let files = a.review.as_ref().unwrap().files.iter();
    files.map(|f| f.path.display().to_string()).collect()
}

#[test]
fn one_sitting_leaves_a_review_in_one_repository_for_a_review_in_another() {
    let (xs, ys) = two_repositories("sitting-move");
    let (mut sitting, heard) = sitting(None);
    let a_root = xs.dir.join("a");
    let mut a = sitting.open(branch(a_root.clone(), "work", false)).unwrap();
    assert_eq!(
        a.app.root, a_root,
        "a branch checked out is read where it is"
    );
    assert_eq!(
        (files(&a.app), a.app.rel_path()),
        (
            vec!["a.py".to_owned(), "b.py".to_owned()],
            "a.py".to_owned()
        )
    );
    press(&mut a.app, KeyCode::Char('m'), NONE);
    screen(&mut a.app);
    note(&mut a.app, "why one");
    press(&mut a.app, KeyCode::Char('c'), NONE);
    assert_eq!(a.app.rel_path(), "b.py");
    press(&mut a.app, KeyCode::Enter, NONE);
    typed(&mut a.app, "z");
    assert!(a.app.dirty, "{:?} {}", a.app.mode, a.app.message);
    let unsaved = a.app.buf.lines.join("\n") + "\n";
    closed(&mut sitting, a);
    assert_eq!(
        std::fs::read_to_string(a_root.join("b.py")).unwrap(),
        unsaved,
        "the edit nobody saved is on disk"
    );
    let ticks = std::fs::read_to_string(a_root.join(".git/merl/viewed")).unwrap();
    assert!(ticks.contains("a.py"), "{ticks}");

    let mut b = sitting.open(branch(ys.b(), "other", false)).unwrap();
    let b_root = b.app.root.clone();
    assert_ne!(a_root, b_root);
    assert_eq!(
        (files(&b.app), b.app.rel_path(), b.app.diff.hunks.len()),
        (
            vec!["other.py".to_owned(), "zz.txt".to_owned()],
            "other.py".to_owned(),
            1
        )
    );
    let s = screen(&mut b.app);
    assert!(s.contains("other \u{2190} origin/main"), "{s}");
    assert!(s.contains("zz.txt") && !s.contains("b.py"), "{s}");
    assert!(b.app.notes.list.is_empty() && b.app.viewed.is_empty());
    note(&mut b.app, "why two");

    let settled = Instant::now() + Duration::from_millis(300);
    hear(&mut b, &heard, |_| Instant::now() > settled);
    std::fs::write(a_root.join("left.py"), "new in the repository left\n").unwrap();
    std::fs::write(b_root.join("other.py"), "y = 3\n").unwrap();
    let mut changed = hear(&mut b, &heard, |b| b.buf.lines == ["y = 3"]);
    let a_while = Instant::now() + Duration::from_millis(300);
    changed.extend(hear(&mut b, &heard, |_| Instant::now() > a_while));
    assert!(
        !changed.iter().any(|p| p.ends_with("left.py")),
        "the repository left is no longer watched: {changed:?}"
    );
    closed(&mut sitting, b);

    let mut a = sitting.open(branch(a_root.clone(), "work", false)).unwrap();
    assert!(a.app.viewed.contains_key(Path::new("a.py")));
    assert_eq!(a.app.notes.list.len(), 1);
    press(&mut a.app, KeyCode::Down, NONE);
    let left = sitting.quit(a, &mut Vec::new());
    let branches: Vec<_> = left.rows.iter().map(|(_, b, _)| b.as_str()).collect();
    assert_eq!(branches, ["work", "other", "work"]);
    let lines: Vec<_> = left.notes.iter().map(|(_, line)| line.as_str()).collect();
    let of_b = ys.b().join(".git/merl/notes/other");
    assert_eq!(
        lines,
        [
            "merl: 1 note for your agent in .git/merl/notes/work".to_owned(),
            format!("merl: 1 note for your agent in {}", of_b.display())
        ],
        "a branch opened twice is named once, each by a path from where the sitting started"
    );
    assert!(a_root.join(".git/merl/notes/work").is_file() && of_b.is_file());
    assert_eq!(left.pressed.get("m"), Some(&1), "{:?}", left.pressed);
    assert_eq!(left.pressed.get("Enter"), Some(&1), "{:?}", left.pressed);
}

#[test]
fn a_close_that_cannot_save_is_refused_and_only_the_quit_drops_the_edit() {
    let (xs, _ys) = two_repositories("sitting-refused");
    let (mut sitting, _heard) = sitting(None);
    let mut a = sitting
        .open(branch(xs.dir.join("a"), "work", false))
        .unwrap();
    let file = a.app.root.join("a.py");
    press(&mut a.app, KeyCode::Enter, NONE);
    typed(&mut a.app, "z");
    std::fs::write(&file, "written by somebody else\n").unwrap();
    let Some(mut a) = sitting.close(a, &mut Vec::new()) else {
        panic!("a close that cannot save went through");
    };
    assert_eq!(a.app.buf.lines, ["zx = 1"]);
    assert!(a.app.dirty && a.app.conflict);
    assert_eq!(a.app.rel_path(), "a.py");
    press(&mut a.app, KeyCode::Esc, NONE);
    let left = sitting.quit(a, &mut Vec::new());
    assert_eq!(left.rows.len(), 1, "the refused close recorded nothing");
    assert_eq!(
        std::fs::read_to_string(&file).unwrap(),
        "written by somebody else\n"
    );
}

#[test]
fn a_listing_of_the_review_left_does_not_replace_the_open_one() {
    let (xs, ys) = two_repositories("sitting-stale");
    let (mut sitting, _heard) = sitting(None);
    let a = sitting.open(branch(xs.b(), "work", false)).unwrap();
    let (from_a, listing) = (a.live.heard.opened, a.app.review.clone().unwrap());
    closed(&mut sitting, a);
    let mut b = sitting.open(branch(ys.b(), "other", false)).unwrap();
    let shown = b.app.buf.path.clone().unwrap();
    std::fs::write(&shown, "y = 9\n").unwrap();
    let saved = || notify::Event::new(notify::EventKind::Any).add_path(shown.clone());
    let late = [
        Heard::ReviewListed(Ok(listing.clone())),
        Heard::ProjectWalked(Tree::default(), Vec::new()),
        Heard::Marks(HashMap::from([(PathBuf::from("other.py"), 'M')])),
        Heard::Fs(saved()),
        Heard::DiffDone(shown.clone(), git::Diff::default()),
        Heard::SearchDone {
            seq: 0,
            rows: Vec::new(),
        },
    ];
    for heard in late {
        let heard = b.live.on_msg(&mut b.app, Ok(Msg::From(from_a, heard)));
        assert_eq!(heard, ControlFlow::Continue(false));
    }
    assert_eq!(files(&b.app), ["other.py", "zz.txt"]);
    assert!(!b.app.files.is_empty() && b.app.marks.is_empty());
    assert_eq!(
        (b.app.buf.lines.as_slice(), b.app.diff.hunks.len()),
        (&["y = 2".to_owned()][..], 1)
    );
    let own = b.live.heard.opened;
    let heard = b
        .live
        .on_msg(&mut b.app, Ok(Msg::From(own, Heard::Fs(saved()))));
    assert_eq!(heard, ControlFlow::Continue(true));
    assert_eq!(b.app.buf.lines, ["y = 9"], "its own messages are heard");
    let heard = Heard::ReviewListed(Ok(listing));
    let heard = b.live.on_msg(&mut b.app, Ok(Msg::From(own, heard)));
    assert_eq!(heard, ControlFlow::Continue(true));
    assert_eq!(files(&b.app), ["a.py", "b.py"]);
}

#[test]
fn pictures_drawn_for_a_review_are_deleted_at_its_close_and_the_next_one_still_draws() {
    let (xs, ys) = two_repositories("sitting-pictures");
    let (tx, _heard) = channel();
    let config = crate::theme::Config::default();
    let theme = crate::theme::DEFAULT.to_owned();
    let diagrams = crate::mermaid::Diagrams::with_cell(Some((10, 20)));
    let mut sitting = Sitting::new(config, theme, diagrams, None, tx);
    let mut a = sitting
        .open(branch(xs.dir.join("a"), "work", false))
        .unwrap();
    let picture = a.app.root.join("drawn.png");
    image::RgbaImage::from_pixel(40, 40, image::Rgba([10, 20, 30, 255]))
        .save(&picture)
        .unwrap();
    a.app.jump_to(&picture, 1);
    for _ in 0..3 {
        screen(&mut a.app);
        for job in a.app.diagrams.jobs() {
            a.app.diagrams.done(crate::mermaid::render(job));
        }
    }
    let mut sent = Vec::new();
    a.app.diagrams.flush(&mut sent).unwrap();
    assert!(String::from_utf8_lossy(&sent).contains("a=p,"), "drawn");
    "nord".clone_into(&mut a.app.theme);
    let mut out = Vec::new();
    assert!(sitting.close(a, &mut out).is_none());
    assert_eq!(out, b"\x1b_Ga=d,d=A,q=2\x1b\\");
    let mut b = sitting.open(branch(ys.b(), "other", false)).unwrap();
    assert!(b.app.diagrams.on(), "the terminal still draws pictures");
    assert_eq!(b.app.theme, "nord", "the theme picked in the sitting stays");
    let mut out = Vec::new();
    screen(&mut b.app);
    b.app.diagrams.flush(&mut out).unwrap();
    sitting.quit(b, &mut out);
    assert_eq!(
        out, b"",
        "nothing of the review left is placed or deleted again"
    );
}

#[test]
fn a_review_opens_on_its_last_stop_when_asked() {
    let (_xs, ys) = two_repositories("sitting-last");
    let (mut sitting, _heard) = sitting(None);
    let b = sitting.open(branch(ys.b(), "other", true)).unwrap();
    assert_eq!(b.app.rel_path(), "zz.txt");
    assert_eq!(b.app.diff.hunks.len(), 2);
    assert_eq!(Some(&b.app.at()), b.app.diff.hunks.last());
    assert_eq!(b.app.review_status().unwrap(), "hunk 2/2  viewed 0/2");
    closed(&mut sitting, b);
    let b = sitting.open(branch(ys.b(), "other", false)).unwrap();
    assert_eq!(b.app.review_status().unwrap(), "hunk 1/1  viewed 0/2");
}

#[test]
fn the_server_of_the_repository_left_stops_and_the_next_one_starts_in_its_own() {
    let (xs, ys) = two_repositories("sitting-served");
    let slow = json!({ "initialize": [{ "result": { "capabilities": {} }, "after_ms": 800 }] });
    let (machine, log) = stand_in::as_pyright(&xs.dir.join("bin"), &slow);
    let (mut sitting, _heard) = sitting(Some((machine, log.with_file_name("servers.log"))));
    let mut a = sitting.open(branch(xs.b(), "work", false)).unwrap();
    d_on(&mut a.app, "a.py", "x");
    assert!(a.app.searching());
    until(|| !pids(&log).is_empty());
    let of_a = pids(&log)[0];
    assert!(alive(of_a));
    closed(&mut sitting, a);
    assert!(!alive(of_a), "the server of the repository left still runs");

    let mut b = sitting
        .open(branch(ys.dir.join("a"), "other", false))
        .unwrap();
    let b_root = b.app.root.clone();
    assert_eq!(b_root, ys.dir.join("a"));
    b.app.tick();
    until(|| pids(&log).len() > 1);
    let started: Vec<_> = (got(&log).into_iter())
        .filter(|m| m["method"] == "initialize")
        .map(|m| m["params"]["rootUri"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(started.len(), 2, "{started:?}");
    assert!(
        started[1].ends_with(&b_root.display().to_string()),
        "{started:?}"
    );
    let of_b = *pids(&log).last().unwrap();
    assert!(alive(of_b));
    let left = sitting.quit(b, &mut Vec::new());
    assert!(!alive(of_b));
    let counted: Vec<_> = (left.counted.iter())
        .map(|(checkout, pressed)| {
            let outcomes: Vec<_> = pressed.iter().map(|p| p.outcome.name()).collect();
            (*checkout, outcomes)
        })
        .collect();
    assert_eq!(
        counted,
        [("worktree", vec!["dropped"]), ("main", vec![])],
        "the d held at the close is dropped and counted where it was pressed"
    );
}
