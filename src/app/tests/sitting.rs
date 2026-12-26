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
    b.git("a", &["switch", "-q", "-c", "lone", "main"]);
    std::fs::write(b.dir.join("a/aa.bin"), b"\0\x01\x02\0").unwrap();
    b.commit("a", "only.py", "z = 3\n");
    b.git("a", &["push", "-q", "origin", "lone"]);
    b.git("a", &["switch", "-q", "other"]);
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
    let Ok(servers_stopped_on_drop) = sitting.close(open, &mut Vec::new()) else {
        panic!("refused");
    };
    drop(servers_stopped_on_drop);
}

fn plain(folder: &Path, file: &str) -> Target {
    Target {
        at: Opened {
            project_root: folder.to_path_buf(),
            shallow: false,
            file: Some(folder.join(file)),
            at: None,
        },
        review: None,
        sample: None,
    }
}

fn hold_down(a: &mut App) {
    let t = Instant::now();
    for i in 0..20 {
        let at = t + Duration::from_millis(30) * i;
        a.key_at(KeyEvent::new(KeyCode::Down, NONE), at);
    }
    let at = t + Duration::from_millis(30) * 20;
    a.key_at(KeyEvent::new(KeyCode::Esc, NONE), at);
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
    press(&mut b.app, KeyCode::Char('m'), NONE);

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
    let (left, _) = sitting.quit(a, &mut Vec::new());
    let branches: Vec<_> = left.rows.iter().map(|(_, b, _)| b.as_str()).collect();
    assert_eq!(branches, ["work", "other", "work"]);
    let of_b = ys.b().join(".git/merl/notes/other");
    assert_eq!(
        left.notes,
        [
            "merl: 1 note for your agent in .git/merl/notes/work".to_owned(),
            format!("merl: 1 note for your agent in {}", of_b.display())
        ],
        "a branch opened twice is named once, each by a path from where the sitting started"
    );
    assert!(a_root.join(".git/merl/notes/work").is_file() && of_b.is_file());
    assert_eq!(left.pressed.get("m"), Some(&2), "{:?}", left.pressed);
    assert_eq!(left.pressed.get("Enter"), Some(&1), "{:?}", left.pressed);
}

#[test]
fn the_notes_lines_are_read_at_the_quit_from_where_the_sitting_started() {
    let (xs, ys) = two_repositories("sitting-notes");
    let (a_root, b_root) = (xs.dir.join("a"), ys.dir.join("a"));
    let (mut sitting, _heard) = sitting(None);
    for (root, name, text) in [
        (&a_root, "work", "one"),
        (&b_root, "other", "two"),
        (&a_root, "work", "three"),
    ] {
        let mut open = sitting.open(branch(root.clone(), name, false)).unwrap();
        screen(&mut open.app);
        press(&mut open.app, KeyCode::Char('c'), NONE);
        note(&mut open.app, text);
        closed(&mut sitting, open);
    }
    let b = sitting
        .open(branch(b_root.clone(), "other", false))
        .unwrap();
    let (left, _) = sitting.quit(b, &mut Vec::new());
    let of_b = b_root.join(".git/merl/notes/other");
    assert_eq!(
        left.notes,
        [
            "merl: 2 notes for your agent in .git/merl/notes/work".to_owned(),
            format!("merl: 1 note for your agent in {}", of_b.display())
        ]
    );

    let (mut sitting, _heard) = self::sitting(None);
    let a = sitting.open(branch(a_root.clone(), "work", false)).unwrap();
    closed(&mut sitting, a);
    std::fs::remove_file(a_root.join(".git/merl/notes/work")).unwrap();
    let a = sitting.open(branch(a_root, "work", false)).unwrap();
    let (left, _) = sitting.quit(a, &mut Vec::new());
    assert_eq!(left.notes, [""; 0], "no line for notes that are gone");
}

#[test]
fn a_folder_opened_twice_adds_up_its_misses_and_a_quit_saves_nothing() {
    let dir = std::env::temp_dir().canonicalize().unwrap();
    let dir = dir.join(format!("merl-sitting-plain-{}", std::process::id()));
    drop(std::fs::remove_dir_all(&dir));
    let (proj, out) = (dir.join("proj"), dir.join("out"));
    std::fs::create_dir_all(&proj).unwrap();
    std::fs::create_dir_all(&out).unwrap();
    std::fs::write(proj.join("long.txt"), "x\n".repeat(60)).unwrap();
    std::fs::write(out.join("real.txt"), "before\n").unwrap();
    std::os::unix::fs::symlink("../out/real.txt", proj.join("link.txt")).unwrap();
    let (mut sitting, heard) = sitting(None);
    let mut a = sitting.open(plain(&proj, "link.txt")).unwrap();
    assert!(a.app.review.is_none() && a.app.tutor.is_none());
    assert_eq!(a.app.buf.lines, ["before"]);
    let settled = Instant::now() + Duration::from_millis(300);
    hear(&mut a, &heard, |_| Instant::now() > settled);
    std::fs::write(out.join("real.txt"), "after\n").unwrap();
    hear(&mut a, &heard, |a| a.buf.lines == ["after"]);
    a.app.jump_to(&proj.join("long.txt"), 1);
    a.app.view_h = 10;
    hold_down(&mut a.app);
    let once = a.app.missed.clone();
    assert!(!once.is_empty(), "a held Down misses a key");
    closed(&mut sitting, a);

    let mut a = sitting.open(plain(&proj, "long.txt")).unwrap();
    a.app.view_h = 10;
    hold_down(&mut a.app);
    press(&mut a.app, KeyCode::Enter, NONE);
    typed(&mut a.app, "z");
    assert!(a.app.dirty && !a.app.conflict);
    let (left, _) = sitting.quit(a, &mut Vec::new());
    let twice: HashMap<_, _> = once.iter().map(|(k, n)| (*k, n * 2)).collect();
    assert_eq!(left.missed, twice);
    assert_eq!(
        std::fs::read_to_string(proj.join("long.txt")).unwrap(),
        "x\n".repeat(60),
        "what the loop left unsaved the quit does not save"
    );
    std::fs::remove_dir_all(&dir).unwrap();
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
    let theirs = xs.dir.join("theirs.py");
    std::fs::write(&theirs, "written by somebody else\n").unwrap();
    std::fs::rename(&theirs, &file).unwrap();
    let Err(mut a) = sitting.close(a, &mut Vec::new()) else {
        panic!("a close that cannot save went through");
    };
    assert_eq!(a.app.buf.lines, ["zx = 1"]);
    assert!(a.app.dirty && a.app.conflict);
    assert_eq!(a.app.rel_path(), "a.py");
    press(&mut a.app, KeyCode::Esc, NONE);
    let (left, _) = sitting.quit(*a, &mut Vec::new());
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

fn a_file_open(tag: &str) -> (PathBuf, Sitting, Receiver<Msg>, Open) {
    let dir = std::env::temp_dir().canonicalize().unwrap();
    let dir = dir.join(format!("merl-sitting-{tag}-{}", std::process::id()));
    drop(std::fs::remove_dir_all(&dir));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("app.log"), "0\n").unwrap();
    let (mut sitting, heard) = sitting(None);
    let mut open = sitting.open(plain(&dir, "app.log")).unwrap();
    open.live.spawn_jobs(&mut open.app);
    (dir.join("app.log"), sitting, heard, open)
}

fn told(open: &mut Open, heard: Heard) -> ControlFlow<(), bool> {
    let own = open.live.heard.opened;
    open.live.on_msg(&mut open.app, Ok(Msg::From(own, heard)))
}

fn written(open: &mut Open, file: &Path, text: &str) -> ControlFlow<(), bool> {
    std::fs::write(file, text).unwrap();
    let ev = notify::Event::new(notify::EventKind::Any).add_path(file.to_path_buf());
    told(open, Heard::Fs(ev))
}

fn read_of_the_open_file(open: &mut Open, heard: &Receiver<Msg>) -> Heard {
    let gives_up = Instant::now() + Duration::from_secs(30);
    loop {
        assert!(Instant::now() < gives_up, "never read");
        open.live.spawn_jobs(&mut open.app);
        let msg = heard.recv_timeout(Duration::from_millis(20));
        if let Ok(Msg::From(_, read @ Heard::Reread { .. })) = msg {
            return read;
        }
    }
}

#[test]
fn a_file_written_many_times_in_a_row_holds_up_no_key_and_ends_as_it_is_on_disk() {
    let (file, _sitting, heard, mut a) = a_file_open("growing");
    let mut text = "0\n".to_owned();
    for n in 1..=100 {
        text += &format!("{n}\n");
        assert_eq!(
            written(&mut a, &file, &text),
            ControlFlow::Continue(false),
            "the event itself reads nothing on the thread that takes the keys"
        );
        assert_eq!(a.app.buf.lines, ["0"]);
    }
    let read = read_of_the_open_file(&mut a, &heard);
    assert_eq!(told(&mut a, read), ControlFlow::Continue(true), "drawn");
    assert_eq!(a.app.buf.lines.len(), 101, "one read for them all");
    assert_eq!(a.app.message, "reloaded");
    std::fs::remove_file(&file).unwrap();
    hear(&mut a, &heard, |a| a.message == "app.log gone");
    assert_eq!(a.app.buf.lines.len(), 101, "a deleted file stays on screen");
    std::fs::remove_dir_all(file.parent().unwrap()).unwrap();
}

#[test]
fn a_file_costly_to_read_rests_and_one_opened_meanwhile_does_not() {
    let (file, _sitting, heard, mut a) = a_file_open("rests");
    let twin = file.with_file_name("twin.log");
    std::fs::write(&twin, "0\n").unwrap();
    assert!(written(&mut a, &file, "1\n").is_continue());
    let read = match read_of_the_open_file(&mut a, &heard) {
        Heard::Reread { opened, read, .. } => Heard::Reread {
            opened,
            read,
            took: Duration::from_secs(1),
        },
        other => other,
    };
    assert_eq!(told(&mut a, read), ControlFlow::Continue(true));
    assert!(written(&mut a, &file, "0\n").is_continue());
    let rest = a.live.open_file.wait(Instant::now()).unwrap();
    assert!(rest > Duration::from_secs(5), "{rest:?}");
    press(&mut a.app, KeyCode::Char('r'), KeyModifiers::CONTROL);
    assert_eq!(a.app.buf.lines, ["0"], "Ctrl+R waits for no rest");

    a.app.jump_to(&twin, 1);
    a.live.spawn_jobs(&mut a.app);
    a.app.jump_to(&file, 1);
    a.live.spawn_jobs(&mut a.app);
    assert!(written(&mut a, &file, "2\n").is_continue());
    let late = read_of_the_open_file(&mut a, &heard);
    a.app.jump_to(&twin, 1);
    a.live.spawn_jobs(&mut a.app);
    assert_eq!(told(&mut a, late), ControlFlow::Continue(false));
    assert_eq!(
        (a.app.rel_path(), a.app.buf.lines.as_slice()),
        ("twin.log".to_owned(), &["0".to_owned()][..]),
        "an answer about the file left, whose text was the same"
    );
    std::fs::remove_dir_all(file.parent().unwrap()).unwrap();
}

#[test]
fn edits_made_while_the_file_is_read_are_a_conflict_and_a_save_makes_the_read_old() {
    let (file, _sitting, heard, mut a) = a_file_open("read-late");
    assert!(written(&mut a, &file, "theirs\n").is_continue());
    let late = read_of_the_open_file(&mut a, &heard);
    press(&mut a.app, KeyCode::Enter, NONE);
    typed(&mut a.app, "m");
    assert!(!a.app.conflict);
    assert_eq!(told(&mut a, late), ControlFlow::Continue(true));
    assert!(a.app.conflict, "changed on disk");
    assert_eq!(a.app.buf.lines, ["m0"]);

    assert!(written(&mut a, &file, "0\n").is_continue());
    let as_shown = read_of_the_open_file(&mut a, &heard);
    assert_eq!(told(&mut a, as_shown), ControlFlow::Continue(true));
    assert!(!a.app.conflict, "back as merl last saw it");
    assert!(written(&mut a, &file, "0\n").is_continue());
    let as_shown = read_of_the_open_file(&mut a, &heard);
    std::fs::write(&file, "theirs\n").unwrap();
    a.app.save();
    assert!(a.app.conflict);
    assert_eq!(told(&mut a, as_shown), ControlFlow::Continue(false));
    assert!(a.app.conflict, "found by the save after the read");
    assert!(
        a.live.open_file.wait(Instant::now()).is_some(),
        "read again"
    );

    let late = read_of_the_open_file(&mut a, &heard);
    press(&mut a.app, KeyCode::Backspace, NONE);
    press(&mut a.app, KeyCode::Char('s'), KeyModifiers::CONTROL);
    assert!(!a.app.conflict && !a.app.dirty);
    assert_eq!(told(&mut a, late), ControlFlow::Continue(false));
    assert_eq!(
        a.app.buf.lines,
        ["0"],
        "what was read before a save of the text merl knew does not come back over it"
    );
    std::fs::remove_dir_all(file.parent().unwrap()).unwrap();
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
    assert!(sitting.close(a, &mut out).is_ok());
    assert_eq!(out, b"\x1b_Ga=d,d=A,q=2\x1b\\");
    let mut b = sitting.open(branch(ys.b(), "other", false)).unwrap();
    assert!(b.app.diagrams.on(), "the terminal still draws pictures");
    assert_eq!(b.app.theme, "nord", "the theme picked in the sitting stays");
    let mut out = Vec::new();
    screen(&mut b.app);
    b.app.diagrams.flush(&mut out).unwrap();
    drop(sitting.quit(b, &mut out));
    assert_eq!(
        out, b"",
        "nothing of the review left is placed or deleted again"
    );
}

#[test]
fn a_review_opens_on_its_last_stop_when_asked() {
    let (_xs, ys) = two_repositories("sitting-last");
    let (mut sitting, _heard) = sitting(None);
    let b = sitting.open(branch(ys.b(), "other", false)).unwrap();
    assert_eq!(b.app.review_status().unwrap(), "hunk 1/1  viewed 0/2");
    closed(&mut sitting, b);
    let mut b = sitting.open(branch(ys.b(), "other", true)).unwrap();
    assert_eq!(b.app.rel_path(), "zz.txt");
    assert_eq!(b.app.diff.hunks.len(), 2);
    assert_eq!(Some(&b.app.at()), b.app.diff.hunks.last());
    assert_eq!(b.app.review_status().unwrap(), "hunk 2/2  viewed 0/2");
    press(&mut b.app, KeyCode::Char('m'), NONE);
    assert_eq!(b.app.message, "viewed");
    closed(&mut sitting, b);
    let b = sitting.open(branch(ys.b(), "other", true)).unwrap();
    assert_eq!(
        b.app.rel_path(),
        "other.py",
        "as the first stop is the first unread one, the last is the last unread one"
    );
    closed(&mut sitting, b);

    let lone = sitting.open(branch(ys.b(), "lone", false)).unwrap();
    assert_eq!(files(&lone.app), ["aa.bin", "only.py"]);
    assert_eq!(lone.app.rel_path(), "only.py");
    assert_eq!(lone.app.message, "skipped 1 file without hunks");
    closed(&mut sitting, lone);
    let lone = sitting.open(branch(ys.b(), "lone", true)).unwrap();
    assert_eq!(
        (lone.app.rel_path().as_str(), lone.app.message.as_str()),
        ("only.py", ""),
        "nothing was passed on the way to a last stop"
    );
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
    let (left, servers_stopped_on_drop) = sitting.quit(b, &mut Vec::new());
    assert!(
        alive(of_b),
        "the quit hands back what it counted before the servers are waited for"
    );
    drop(servers_stopped_on_drop);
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
