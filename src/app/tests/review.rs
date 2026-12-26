#![expect(
    clippy::too_many_lines,
    clippy::cognitive_complexity,
    reason = "test tables"
)]
use super::*;

#[test]
fn review_walks_past_files_without_hunks() {
    let png: &[u8] = b"\x89PNG\0\0";
    let (dir, mut a) = review_app_with("reviewbin", &[("a.png", png), ("z.png", png)]);
    assert_eq!(
        panel_rows(&a),
        [
            "M src/a.rs",
            "A a.png",
            "M crlf.txt",
            "D gone",
            "A new",
            "M tail",
            "A z.png"
        ]
    );
    let r = a.review.as_ref().unwrap();
    assert!(r.files[1].binary && !r.files[1].has_hunks());
    assert!(!r.files[2].binary && r.files[2].has_hunks());
    press(&mut a, KeyCode::Char('c'), KeyModifiers::NONE);
    assert_eq!(at(&a), (dir.join("tail"), 0));
    press(&mut a, KeyCode::Char('c'), KeyModifiers::NONE);
    assert_eq!(
        at(&a),
        (dir.join("tail"), 0),
        "only z.png is left: not a stop"
    );
    assert_eq!(a.message, "last hunk of the review");
    for _ in 0..3 {
        press(&mut a, KeyCode::Char('C'), KeyModifiers::NONE);
    }
    assert_eq!(at(&a), (dir.join("crlf.txt"), 1));
    press(&mut a, KeyCode::Char('C'), KeyModifiers::NONE);
    assert_eq!(at(&a), (dir.join("src/a.rs"), 5));
    assert_eq!(a.message, "skipped 1 file without hunks");
    assert_eq!(a.review_status().unwrap(), "hunk 2/2  viewed 2/5");
    a.focus = Focus::Tree;
    a.tree.reveal(Path::new("a.png"));
    press(&mut a, KeyCode::Char('m'), KeyModifiers::NONE);
    assert!(a.viewed.contains_key(Path::new("a.png")));
    assert_eq!(
        a.review_status().unwrap(),
        "hunk 2/2  viewed 2/5",
        "a.png is ticked, but c does not stop on it"
    );
    drop(std::fs::remove_dir_all(dir));
}

#[test]
fn review_stops_on_an_image_where_the_terminal_draws_pictures() {
    let png: &[u8] = b"\x89PNG\0\0";
    let (dir, mut a) = review_app_with("reviewpics", &[("a.png", png), ("z.png", png)]);
    a.diagrams = crate::mermaid::Diagrams::with_cell(Some((10, 20)));
    let c = |a: &mut App| press(a, KeyCode::Char('c'), KeyModifiers::NONE);
    c(&mut a);
    assert_eq!(at(&a), (dir.join("tail"), 0));
    c(&mut a);
    assert_eq!(at(&a), (dir.join("z.png"), 0));
    assert_eq!(a.message, "");
    c(&mut a);
    assert_eq!(a.message, "last hunk of the review");
    while at(&a) != (dir.join("crlf.txt"), 1) {
        press(&mut a, KeyCode::Char('C'), KeyModifiers::NONE);
    }
    press(&mut a, KeyCode::Char('C'), KeyModifiers::NONE);
    assert_eq!(at(&a), (dir.join("a.png"), 0));
    let r = a.review.clone().unwrap();
    assert!(r.files[1].is_stop(&dir, true) && !r.files[1].is_stop(&dir, false));
    drop(std::fs::remove_dir_all(dir));
}

#[test]
fn viewed_marks_follow_the_walk_the_key_and_the_disk() {
    let (dir, mut a) = review_app("viewed");
    let c = |a: &mut App| press(a, KeyCode::Char('c'), KeyModifiers::NONE);
    let viewed = |a: &App| {
        let mut v: Vec<_> = a.viewed.keys().cloned().collect();
        v.sort();
        v
    };
    while a.message != "first hunk of the review" {
        press(&mut a, KeyCode::Char('C'), KeyModifiers::NONE);
    }
    a.message.clear();
    while at(&a).0 == dir.join("src/a.rs") {
        assert!(a.viewed.is_empty(), "still inside the file");
        c(&mut a);
    }
    assert_eq!(viewed(&a), [PathBuf::from("src/a.rs")]);
    assert_eq!(a.message, "", "the walk marks in silence");
    press(&mut a, KeyCode::Char('C'), KeyModifiers::NONE);
    assert_eq!(
        at(&a).0,
        dir.join("src/a.rs"),
        "a viewed file is still a stop"
    );
    assert_eq!(viewed(&a), [PathBuf::from("src/a.rs")], "`C` marks nothing");

    while a.message != "last hunk of the review" {
        c(&mut a);
    }
    assert_eq!(at(&a).0, dir.join("tail"));
    assert_eq!(viewed(&a).len(), a.review.as_ref().unwrap().files.len());

    press(&mut a, KeyCode::Char('m'), KeyModifiers::NONE);
    assert_eq!(a.message, "not viewed");
    assert!(!a.viewed.contains_key(Path::new("tail")));
    press(&mut a, KeyCode::Char('m'), KeyModifiers::NONE);
    assert_eq!(a.message, "viewed");
    assert_eq!(
        a.viewed[Path::new("tail")],
        0x5634_7619_43bd_e994,
        "FNV-1a of `t1\\n`, kept on disk (#240): another hash takes every kept tick off"
    );
    a.focus = Focus::Tree;
    a.tree.reveal(Path::new("new"));
    press(&mut a, KeyCode::Char('m'), KeyModifiers::NONE);
    assert!(
        !a.viewed.contains_key(Path::new("new")) && a.viewed.contains_key(Path::new("tail")),
        "`m` marks the panel's row, not the open file"
    );
    a.tree.reveal(Path::new("src"));
    a.message.clear();
    let before = viewed(&a);
    press(&mut a, KeyCode::Char('m'), KeyModifiers::NONE);
    assert_eq!(
        (viewed(&a), a.message.as_str()),
        (before, ""),
        "a directory is not a file of the review"
    );

    let text = std::fs::read_to_string(dir.join("tail")).unwrap();
    std::fs::write(dir.join("tail"), text.to_uppercase()).unwrap();
    let fresh = a.review.as_ref().unwrap().refresh(&a.root).unwrap();
    assert!(
        a.review_refreshed(fresh),
        "the tick goes when a viewed line is rewritten with the same counts"
    );
    assert!(!a.viewed.contains_key(Path::new("tail")));
    assert!(
        a.hidden.contains_key(Path::new("tail")),
        "#240: viewed before"
    );
    assert!(a.viewed.contains_key(Path::new("src/a.rs")));
    let fresh = a.review.as_ref().unwrap().refresh(&a.root).unwrap();
    assert!(!a.review_refreshed(fresh), "nothing moved");
    assert!(
        a.hidden.contains_key(Path::new("tail")),
        "no tick until viewed again"
    );
    std::fs::write(dir.join("tail"), &text).unwrap();
    let fresh = a.review.as_ref().unwrap().refresh(&a.root).unwrap();
    assert!(a.review_refreshed(fresh));
    assert!(
        a.viewed.contains_key(Path::new("tail")) && a.hidden.is_empty(),
        "written back as it was viewed, it is viewed again"
    );
    std::fs::write(dir.join("tail"), text.to_uppercase()).unwrap();
    let fresh = a.review.as_ref().unwrap().refresh(&a.root).unwrap();
    assert!(a.review_refreshed(fresh));
    assert!(
        a.hidden.contains_key(Path::new("tail")),
        "rewritten, no tick again"
    );
    a.tree.reveal(Path::new("tail"));
    press(&mut a, KeyCode::Char('m'), KeyModifiers::NONE);
    assert!(
        a.viewed.contains_key(Path::new("tail")) && a.hidden.is_empty(),
        "viewed again, it has its tick"
    );
    drop(std::fs::remove_dir_all(dir));
}

fn panel_rows(a: &App) -> Vec<String> {
    let files = a.review.as_ref().unwrap().files.iter();
    files
        .map(|f| format!("{} {}", f.status, f.path.display()))
        .collect()
}

fn marks(a: &App) -> (Vec<PathBuf>, Vec<PathBuf>) {
    let sorted = |m: &HashMap<PathBuf, u64>| {
        let mut v: Vec<_> = m.keys().cloned().collect();
        v.sort();
        v
    };
    (sorted(&a.viewed), sorted(&a.hidden))
}

#[test]
fn a_file_the_agent_answered_in_loses_its_tick_and_one_nobody_touched_keeps_it() {
    let (dir, mut a) = review_app("viewedanswered");
    let paths = |p: &[&str]| p.iter().map(PathBuf::from).collect::<Vec<_>>();
    a.focus = Focus::Tree;
    for f in ["tail", "src/a.rs"] {
        a.tree.reveal(Path::new(f));
        press(&mut a, KeyCode::Char('m'), KeyModifiers::NONE);
    }
    let notes = dir.join(".git/merl/notes/feature");
    std::fs::create_dir_all(notes.parent().unwrap()).unwrap();
    std::fs::write(
        &notes,
        "# merl notes\n\ntail:1\n> t1\nwhy t1\n\nsrc/a.rs:2\n> B\nwhy B\n",
    )
    .unwrap();
    let a = review_start(&dir, None);
    assert_eq!(
        marks(&a),
        (paths(&["src/a.rs", "tail"]), vec![]),
        "the user's own notes take no tick"
    );
    std::fs::write(
        &notes,
        "# merl notes\n\ntail:1\n> t1\nwhy t1\nagent: it was\n\nsrc/a.rs:2\n> B\nwhy B\n",
    )
    .unwrap();
    let a = review_start(&dir, None);
    assert_eq!(marks(&a), (paths(&["src/a.rs"]), paths(&["tail"])));
    drop(std::fs::remove_dir_all(dir));
}

#[test]
fn viewed_marks_outlive_the_session_and_a_changed_file_loses_its_tick() {
    let (dir, mut a) = review_app("viewedkept");
    let git = |args: &[&str]| {
        let mut cmd = std::process::Command::new("git");
        let out = cmd.arg("-C").arg(&dir).args(args).output().unwrap();
        assert!(out.status.success(), "git {args:?}");
    };
    let paths = |p: &[&str]| p.iter().map(PathBuf::from).collect::<Vec<_>>();
    a.focus = Focus::Tree;
    for f in ["tail", "src/a.rs"] {
        a.tree.reveal(Path::new(f));
        press(&mut a, KeyCode::Char('m'), KeyModifiers::NONE);
    }
    let a = review_start(&dir, None);
    assert_eq!(marks(&a), (paths(&["src/a.rs", "tail"]), vec![]));
    git(&["branch", "dev", "main"]);
    let a = review_start(&dir, Some("dev"));
    assert_eq!(
        marks(&a),
        (vec![], vec![]),
        "the same branch against another base is another review"
    );

    std::fs::write(dir.join("tail"), "t1\nfixed\n").unwrap();
    git(&["commit", "-qam", "fix"]);
    let mut a = review_start(&dir, None);
    assert_eq!(marks(&a), (paths(&["src/a.rs"]), paths(&["tail"])));
    press(&mut a, KeyCode::Char('m'), KeyModifiers::NONE);
    let mut a = review_start(&dir, None);
    assert_eq!(
        marks(&a),
        (paths(&["new", "src/a.rs"]), paths(&["tail"])),
        "a mark written for another file does not bring back the tick at the next start"
    );
    a.focus = Focus::Tree;
    a.tree.reveal(Path::new("tail"));
    press(&mut a, KeyCode::Char('m'), KeyModifiers::NONE);
    let mut a = review_start(&dir, None);
    let all = (paths(&["new", "src/a.rs", "tail"]), vec![]);
    assert_eq!(
        marks(&a),
        all,
        "viewed again, `tail` is viewed at what it is now"
    );
    let refresh = |a: &mut App| {
        let fresh = a.review.as_ref().unwrap().refresh(&a.root).unwrap();
        a.review_refreshed(fresh)
    };
    git(&["switch", "-qc", "other"]);
    let listed = a.review.as_ref().unwrap().refresh(&a.root).unwrap();
    git(&["switch", "-q", "feature"]);
    a.review_refreshed(listed);
    assert_eq!(
        a.review.as_ref().unwrap().branch,
        "other",
        "a listing taken on `other` is its review, though HEAD is back on `feature` when it arrives"
    );
    assert_eq!(marks(&a), (vec![], vec![]));
    refresh(&mut a);
    assert_eq!(
        marks(&a),
        all,
        "the next listing brings `feature`'s review back"
    );
    press(&mut a, KeyCode::Char('m'), KeyModifiers::NONE);
    assert_eq!(a.message, "not viewed");
    let a = review_start(&dir, None);
    assert_eq!(
        marks(&a),
        (paths(&["src/a.rs", "tail"]), vec![]),
        "a tick taken off stays off"
    );
    drop(std::fs::remove_dir_all(dir));
}

#[test]
fn a_second_round_walks_past_the_files_ticked_in_the_first() {
    let (dir, _) = review_app("viewedround");
    let git = |args: &[&str]| {
        let mut cmd = std::process::Command::new("git");
        let out = cmd.arg("-C").arg(&dir).args(args).output().unwrap();
        assert!(out.status.success(), "git {args:?}");
    };
    let open_on = |buf: Buffer| {
        let review = git::Review::open(&dir, None, None).unwrap();
        let tree = crate::tree::from_listing(
            &review
                .files
                .iter()
                .map(|f| f.path.clone())
                .collect::<Vec<_>>(),
        );
        let (_, files) = crate::tree::build(&dir, false);
        let mut a = App::new(dir.clone(), tree, files, buf, None);
        a.start_review(review);
        a
    };
    let open = || open_on(Buffer::empty());
    let key = |a: &mut App, ch| press(a, KeyCode::Char(ch), KeyModifiers::NONE);
    let mut a = open();
    assert_eq!(
        (at(&a), a.message.as_str()),
        ((dir.join("src/a.rs"), 1), "")
    );
    while at(&a).0 != dir.join("gone") {
        key(&mut a, 'c');
    }
    a.focus = Focus::Tree;
    a.tree.reveal(Path::new("tail"));
    key(&mut a, 'm');
    std::fs::write(dir.join("crlf.txt"), "one\r\nTWO\nthree\n").unwrap();
    git(&["commit", "-qam", "fix"]);

    let mut named = open_on(Buffer::load(&dir.join("src/a.rs")).unwrap());
    assert_eq!(
        at(&named).0,
        dir.join("src/a.rs"),
        "a file named on the command line is kept"
    );
    key(&mut named, 'c');
    key(&mut named, 'c');
    assert_eq!(at(&named).0, dir.join("crlf.txt"));
    key(&mut named, 'C');
    assert_eq!(
        at(&named).0,
        dir.join("src/a.rs"),
        "`c` ticked `src/a.rs` again in this round as it left it: a stop for `C` (#823)"
    );
    let mut a = open();
    assert_eq!(
        at(&a),
        (dir.join("crlf.txt"), 1),
        "opens on the first unticked file: `crlf.txt` lost its tick to the fix"
    );
    key(&mut a, '[');
    assert_eq!(
        at(&a).0,
        dir.join("crlf.txt"),
        "the ticked first file was never shown"
    );
    key(&mut a, 'C');
    assert_eq!(
        (at(&a), a.message.as_str()),
        ((dir.join("crlf.txt"), 1), "first hunk of the review"),
        "`C` passes over `src/a.rs`, ticked in the first round (#823)"
    );
    key(&mut a, 'c');
    assert_eq!(
        at(&a),
        (dir.join("gone"), 0),
        "`gone` was left by `C`, never ticked"
    );
    key(&mut a, 'c');
    assert_eq!(at(&a).0, dir.join("new"));
    key(&mut a, 'c');
    assert_eq!(
        (at(&a).0, a.message.as_str()),
        (dir.join("new"), "last hunk of the review"),
        "`tail`, ticked by `m`, is no stop for `c`"
    );
    key(&mut a, 'C');
    assert_eq!(
        at(&a).0,
        dir.join("gone"),
        "`C` stops on a file ticked in this round"
    );
    walk_into(&mut a, "tail");
    key(&mut a, 'C');
    assert_eq!(at(&a).0, dir.join("new"), "and on `new`, ticked by `c` now");
    key(&mut a, 'C');
    std::fs::write(dir.join("new"), "n\nchanged\n").unwrap();
    key(&mut a, 'c');
    assert_eq!(
        at(&a).0,
        dir.join("new"),
        "changed on disk since its tick, before any re-list: a stop again"
    );
    std::fs::write(dir.join("new"), "n\n").unwrap();

    let mut a = open();
    assert_eq!(
        (at(&a), a.message.as_str()),
        ((dir.join("src/a.rs"), 1), "all files viewed")
    );
    key(&mut a, 'c');
    key(&mut a, 'c');
    assert_eq!(
        at(&a),
        (dir.join("crlf.txt"), 1),
        "with every file ticked, `c` walks them all from the first (#823)"
    );
    key(&mut a, 'C');
    assert_eq!(at(&a).0, dir.join("src/a.rs"), "and so does `C`");
    std::fs::write(dir.join("new"), "n\nmore\n").unwrap();
    git(&["commit", "-qam", "more"]);
    let fresh = a.review.as_ref().unwrap().refresh(&a.root).unwrap();
    a.review_refreshed(fresh);
    key(&mut a, 'c');
    assert_eq!(
        at(&a).0,
        dir.join("new"),
        "a fix pushed while it is open: `c` passes over the ticked files to it again"
    );
    drop(std::fs::remove_dir_all(dir));
}

#[test]
fn a_review_started_without_a_file_opens_on_the_first_unread() {
    let (dir, mut a) = review_app("viewedgone");
    for f in ["src/a.rs", "crlf.txt", "gone"] {
        a.focus = Focus::Tree;
        a.tree.reveal(Path::new(f));
        press(&mut a, KeyCode::Char('m'), KeyModifiers::NONE);
    }
    let review = git::Review::open(&dir, None, None).unwrap();
    let tree = crate::tree::from_listing(
        &review
            .files
            .iter()
            .map(|f| f.path.clone())
            .collect::<Vec<_>>(),
    );
    let (_, files) = crate::tree::build(&dir, false);
    let mut a = App::new(dir.clone(), tree, files, Buffer::empty(), None);
    a.start_review(review);
    assert_eq!(at(&a), (dir.join("new"), 0));
    drop(std::fs::remove_dir_all(dir));
}

#[test]
fn the_agents_order_moves_the_files_and_leaves_the_viewed_marks_alone() {
    let (dir, mut a) = review_app("ordermarks");
    let git = |args: &[&str]| {
        let mut cmd = std::process::Command::new("git");
        let out = cmd.arg("-C").arg(&dir).args(args).output().unwrap();
        assert!(out.status.success(), "git {args:?}");
    };
    let paths = |p: &[&str]| p.iter().map(PathBuf::from).collect::<Vec<_>>();
    let rows = |a: &App| {
        (a.tree.visible().iter())
            .map(|&i| a.tree.nodes[i].path.display().to_string())
            .collect::<Vec<_>>()
    };
    let listed = |a: &App| {
        a.review
            .as_ref()
            .unwrap()
            .files
            .iter()
            .map(|f| f.path.clone())
            .collect::<Vec<_>>()
    };
    a.focus = Focus::Tree;
    for f in ["tail", "src/a.rs"] {
        a.tree.reveal(Path::new(f));
        press(&mut a, KeyCode::Char('m'), KeyModifiers::NONE);
    }
    let order = dir.join(".git/merl/review/feature");
    std::fs::create_dir_all(order.parent().unwrap()).unwrap();
    std::fs::write(&order, "# commit 1\ntail\nsrc/a.rs\nnew\n").unwrap();
    let mut a = review_start(&dir, None);
    assert_eq!(
        listed(&a),
        paths(&["tail", "src/a.rs", "new", "crlf.txt", "gone"])
    );
    assert_eq!(
        rows(&a),
        ["tail", "src", "src/a.rs", "new", "crlf.txt", "gone"]
    );
    std::fs::write(&order, "new\ncrlf.txt\n").unwrap();
    let fresh = a.review.as_ref().unwrap().refresh(&a.root).unwrap();
    assert!(a.review_refreshed(fresh));
    assert_eq!(
        rows(&a),
        ["new", "crlf.txt", "src", "src/a.rs", "gone", "tail"]
    );
    assert_eq!(marks(&a), (paths(&["src/a.rs", "tail"]), vec![]));

    std::fs::write(dir.join("tail"), "t1\nfixed\n").unwrap();
    std::fs::write(dir.join("added.rs"), "fn added() {}\n").unwrap();
    git(&["add", "-A"]);
    git(&["commit", "-qm", "fix"]);
    std::fs::write(&order, "# commit 2\nadded.rs\nsrc/a.rs\nnew\ntail\n").unwrap();
    let a = review_start(&dir, None);
    assert_eq!(
        listed(&a),
        paths(&["added.rs", "src/a.rs", "new", "tail", "crlf.txt", "gone"])
    );
    assert_eq!(marks(&a), (paths(&["src/a.rs"]), paths(&["tail"])));
    drop(std::fs::remove_dir_all(dir));
}

#[test]
fn c_walks_past_the_files_the_agent_skipped_and_enter_opens_one() {
    let (dir, _) = review_app("agentskip");
    let mut a = skipping_review(
        &dir,
        "# commit 1\nskip src/a.rs\ncrlf.txt\n  skip ./gone\nnew\ntail\n",
    );
    let c = |a: &mut App, key: char| press(a, KeyCode::Char(key), KeyModifiers::NONE);
    assert_eq!(
        panel_rows(&a),
        ["M src/a.rs", "M crlf.txt", "D gone", "A new", "M tail"]
    );
    let skipped: Vec<_> = (a.review.as_ref().unwrap().files.iter())
        .filter(|f| f.agent_skipped)
        .map(|f| f.path.display().to_string())
        .collect();
    assert_eq!(skipped, ["src/a.rs", "gone"]);
    assert_eq!(at(&a), (dir.join("crlf.txt"), 1));
    c(&mut a, 'c');
    assert_eq!(at(&a), (dir.join("new"), 0));
    c(&mut a, 'c');
    assert_eq!(at(&a), (dir.join("tail"), 0));
    c(&mut a, 'C');
    assert_eq!(at(&a), (dir.join("new"), 0));
    c(&mut a, 'C');
    assert_eq!(at(&a), (dir.join("crlf.txt"), 1));
    c(&mut a, 'C');
    assert_eq!(at(&a), (dir.join("crlf.txt"), 1));
    assert_eq!(a.message, "first hunk of the review");

    a.focus = Focus::Tree;
    a.tree.reveal(Path::new("src/a.rs"));
    press(&mut a, KeyCode::Enter, KeyModifiers::NONE);
    assert_eq!(at(&a).0, dir.join("src/a.rs"));
    a.focus = Focus::Code;
    c(&mut a, 'c');
    assert_eq!(at(&a), (dir.join("src/a.rs"), 5));
    c(&mut a, 'c');
    assert_eq!(
        at(&a),
        (dir.join("tail"), 0),
        "crlf.txt and new are ticked, gone skipped"
    );
    drop(std::fs::remove_dir_all(dir));
}

#[test]
fn the_files_the_agent_kept_ticked_the_review_is_read_and_a_ticked_skipped_file_walks_again() {
    let (dir, _) = review_app("agentskipread");
    let order = "# commit 1\nskip src/\ncrlf.txt\nskip gone\nnew\ntail\n";
    let mut a = skipping_review(&dir, order);
    let c = |a: &mut App, key: char| press(a, KeyCode::Char(key), KeyModifiers::NONE);
    let skipped: Vec<_> = (a.review.as_ref().unwrap().files.iter())
        .filter(|f| f.agent_skipped)
        .map(|f| f.path.display().to_string())
        .collect();
    assert_eq!(skipped, ["src/a.rs", "gone"], "skip src/ covers src/a.rs");
    a.focus = Focus::Tree;
    for f in ["crlf.txt", "new", "tail"] {
        a.tree.reveal(Path::new(f));
        c(&mut a, 'm');
    }
    let mut a = skipping_review(&dir, order);
    assert_eq!(at(&a), (dir.join("crlf.txt"), 1));
    assert_eq!(a.message, "all files viewed");
    c(&mut a, 'c');
    assert_eq!(
        at(&a),
        (dir.join("new"), 0),
        "every kept file is ticked: c walks them again"
    );
    c(&mut a, 'C');
    c(&mut a, 'C');
    assert_eq!(
        at(&a),
        (dir.join("crlf.txt"), 1),
        "src/a.rs is still left out"
    );

    a.focus = Focus::Tree;
    a.tree.reveal(Path::new("src/a.rs"));
    c(&mut a, 'm');
    a.focus = Focus::Code;
    c(&mut a, 'C');
    assert_eq!(
        at(&a),
        (dir.join("src/a.rs"), 5),
        "ticked, src/a.rs is walked like any file"
    );
    drop(std::fs::remove_dir_all(dir));
}

#[test]
fn a_skipped_file_changed_since_the_order_s_commit_loses_its_robot() {
    let (dir, _) = review_app("agentskipchanged");
    let read = git::git(&dir, &["rev-parse", "HEAD"]).unwrap();
    std::fs::write(dir.join("tail"), "t1\nfixed\n").unwrap();
    git::git(&dir, &["commit", "-qam", "fix"]).unwrap();
    let skipped = |order: &str| {
        let a = skipping_review(&dir, order);
        let files = &a.review.as_ref().unwrap().files;
        let left: Vec<_> = (files.iter().filter(|f| f.agent_skipped))
            .map(|f| f.path.display().to_string())
            .collect();
        (left, at(&a).0)
    };
    let order = "skip src/\nskip tail\ncrlf.txt\nnew\n";
    assert_eq!(
        skipped(&format!("# commit {read}\n{order}")),
        (vec!["src/a.rs".to_owned()], dir.join("tail")),
        "tail changed since the order's commit, src/a.rs did not"
    );
    let kept = (
        vec!["src/a.rs".to_owned(), "tail".to_owned()],
        dir.join("crlf.txt"),
    );
    assert_eq!(skipped(order), kept, "no # commit line");
    assert_eq!(
        skipped(&format!("# commit 0123abc\n{order}")),
        kept,
        "unknown commit"
    );
    assert_eq!(
        skipped(&format!("# commit --output=out\n{order}")),
        kept,
        "not a commit"
    );
    assert!(!dir.join("out").exists(), "the line never reaches git");

    let fixed = git::git(&dir, &["rev-parse", "HEAD"]).unwrap();
    git::git(&dir, &["mv", "tail", "tail2"]).unwrap();
    git::git(&dir, &["commit", "-qm", "move"]).unwrap();
    std::fs::write(dir.join("src/a.rs"), "edited\n").unwrap();
    assert_eq!(
        skipped(&format!("# commit {fixed}\nskip src/\nskip tail\n")),
        (vec![], dir.join("src/a.rs")),
        "src/a.rs is edited on disk, tail moved away"
    );
    drop(std::fs::remove_dir_all(dir));
}

#[test]
fn the_status_counts_the_ticked_stops_and_reads_all_of_them_after_the_walk() {
    let (dir, _) = review_app("viewedcount");
    let order = "# commit 1\nskip src/a.rs\ncrlf.txt\ngone\nnew\ntail\n";
    let mut a = skipping_review(&dir, order);
    let c = |a: &mut App, key: char| press(a, KeyCode::Char(key), KeyModifiers::NONE);
    let viewed = |a: &App| {
        let status = a.review_status().unwrap();
        format!("viewed{}", status.split_once("viewed").unwrap().1)
    };
    a.focus = Focus::Tree;
    for f in ["new", "tail"] {
        a.tree.reveal(Path::new(f));
        c(&mut a, 'm');
    }
    let mut a = skipping_review(&dir, order);
    assert_eq!(at(&a), (dir.join("crlf.txt"), 1));
    assert_eq!(viewed(&a), "viewed 2/4", "src/a.rs is left out");
    c(&mut a, 'c');
    assert_eq!(at(&a).0, dir.join("gone"));
    assert_eq!(viewed(&a), "viewed 3/4");
    c(&mut a, 'c');
    assert_eq!(a.message, "last hunk of the review");
    assert_eq!(viewed(&a), "viewed 4/4");
    c(&mut a, 'm');
    assert_eq!(viewed(&a), "viewed 3/4", "m takes a tick off");
    a.focus = Focus::Tree;
    a.tree.reveal(Path::new("src/a.rs"));
    c(&mut a, 'm');
    assert_eq!(
        viewed(&a),
        "viewed 4/5",
        "a ticked skipped file is a stop again"
    );
    drop(std::fs::remove_dir_all(dir));
}

fn skipping_review(dir: &Path, order: &str) -> App {
    let file = dir.join(".git/merl/review/feature");
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(&file, order).unwrap();
    let review = git::Review::open(dir, None, None).unwrap();
    let paths: Vec<_> = review.files.iter().map(|f| f.path.clone()).collect();
    let (_, files) = crate::tree::build(dir, false);
    let tree = crate::tree::from_listing(&paths);
    let mut a = App::new(dir.to_path_buf(), tree, files, Buffer::empty(), None);
    a.start_review(review);
    a
}

#[test]
fn viewed_marks_are_the_branch_s_through_a_detached_head_and_a_namesake_tag() {
    let (dir, mut a) = review_app("viewedhead");
    let git = |args: &[&str]| {
        let mut cmd = std::process::Command::new("git");
        let out = cmd.arg("-C").arg(&dir).args(args).output().unwrap();
        assert!(out.status.success(), "git {args:?}");
    };
    let refresh = |a: &mut App| {
        let fresh = a.review.as_ref().unwrap().refresh(&a.root).unwrap();
        a.review_refreshed(fresh)
    };
    let paths = |p: &[&str]| p.iter().map(PathBuf::from).collect::<Vec<_>>();
    a.focus = Focus::Tree;
    for f in ["tail", "src/a.rs"] {
        a.tree.reveal(Path::new(f));
        press(&mut a, KeyCode::Char('m'), KeyModifiers::NONE);
    }
    a.focus = Focus::Code;

    git(&["tag", "feature"]);
    refresh(&mut a);
    assert_eq!(
        a.review.as_ref().unwrap().branch,
        "feature",
        "a tag named `feature` makes `git rev-parse --abbrev-ref HEAD` read `heads/feature`"
    );
    assert_eq!(
        marks(&a).0,
        paths(&["src/a.rs", "tail"]),
        "a tag named like the branch changes nothing"
    );
    let mut a = review_start(&dir, None);
    assert_eq!(marks(&a).0, paths(&["src/a.rs", "tail"]));

    git(&["switch", "-q", "--detach"]);
    assert!(refresh(&mut a));
    assert_eq!(
        marks(&a).0,
        paths(&["src/a.rs", "tail"]),
        "the ticks stay while detached"
    );
    press(&mut a, KeyCode::Char('m'), KeyModifiers::NONE);
    git(&["switch", "-q", "feature"]);
    refresh(&mut a);
    let all = paths(&["new", "src/a.rs", "tail"]);
    assert_eq!(marks(&a).0, all);
    assert_eq!(marks(&review_start(&dir, None)).0, all);

    let store = dir.join(".git/merl/viewed");
    let kept = std::fs::read_to_string(&store).unwrap();
    git(&["switch", "-q", "--detach"]);
    std::fs::write(dir.join("src/a.rs"), "elsewhere\n").unwrap();
    git(&["commit", "-qam", "elsewhere"]);
    let mut a = review_start(&dir, None);
    assert_eq!(a.review.as_ref().unwrap().branch, "HEAD");
    assert_eq!(
        marks(&a),
        (vec![], vec![]),
        "started detached, on a commit of no branch: nothing read"
    );
    a.focus = Focus::Tree;
    a.tree.reveal(Path::new("src/a.rs"));
    press(&mut a, KeyCode::Char('m'), KeyModifiers::NONE);
    assert_eq!(marks(&a).0, paths(&["src/a.rs"]), "in memory");
    for branch in ["main", "feature"] {
        git(&["switch", "-q", branch]);
        refresh(&mut a);
        assert_eq!(
            std::fs::read_to_string(&store).unwrap(),
            kept,
            "{branch} neither gets the session's mark nor gives its own"
        );
    }
    assert_eq!(
        marks(&a),
        (vec![], paths(&["src/a.rs"])),
        "`elsewhere` was viewed"
    );
    press(&mut a, KeyCode::Char('m'), KeyModifiers::NONE);
    assert_eq!(std::fs::read_to_string(&store).unwrap(), kept);
    drop(std::fs::remove_dir_all(dir));
}

#[test]
fn a_viewed_mark_that_cannot_be_saved_says_so() {
    let png: &[u8] = b"\x89PNG\0\0";
    let (dir, mut a) = review_app_with("viewedunsaved", &[("o.png", png)]);
    let store = dir.join(".git/merl/viewed");
    std::fs::create_dir_all(store.parent().unwrap()).unwrap();
    std::fs::write(&store, b"\xff\n").unwrap();
    for _ in 0..2 {
        a.message.clear();
        press(&mut a, KeyCode::Char('c'), KeyModifiers::NONE);
        assert!(
            a.message.starts_with("viewed marks not saved"),
            "{}",
            a.message
        );
    }
    assert_eq!(
        std::fs::read(&store).unwrap(),
        b"\xff\n",
        "a store left not UTF-8 after the start cannot be read, so it is not written"
    );
    std::fs::write(dir.join("zz.txt"), "z\n").unwrap();
    let fresh = a.review.as_ref().unwrap().refresh(&a.root).unwrap();
    a.review_refreshed(fresh);
    let both = vec![PathBuf::from("new"), PathBuf::from("tail")];
    assert_eq!(
        marks(&a).0,
        both,
        "the unsaved marks stay through a new listing on the same branch"
    );
    for _ in 0..2 {
        press(&mut a, KeyCode::Char('m'), KeyModifiers::NONE);
        assert!(
            a.message.starts_with("viewed marks not saved"),
            "{}",
            a.message
        );
    }
    assert_eq!(std::fs::read(&store).unwrap(), b"\xff\n");
    drop(std::fs::remove_dir_all(dir));
}

#[test]
fn a_viewed_store_that_fails_says_why_in_a_few_words() {
    let (dir, _) = review_app("viewedio");
    let store = dir.join(".git/merl/viewed");
    std::fs::create_dir_all(&store).unwrap();
    let a = review_start(&dir, None);
    assert!(
        a.message.starts_with("viewed marks not read: ") && a.message.ends_with(": is a directory"),
        "{}",
        a.message
    );
    drop(std::fs::remove_dir_all(dir));
    let (dir, mut a) = review_app("viewedio2");
    std::fs::create_dir_all(dir.join(".git/merl/viewed")).unwrap();
    press(&mut a, KeyCode::Char('m'), KeyModifiers::NONE);
    assert!(
        a.message.starts_with("viewed marks not saved: ")
            && a.message.ends_with(": is a directory"),
        "{}",
        a.message
    );
    drop(std::fs::remove_dir_all(dir));
}

#[test]
fn a_viewed_store_that_cannot_be_read_is_not_taken_for_an_empty_one() {
    let (dir, _) = review_app("viewedunread");
    let store = dir.join(".git/merl/viewed");
    std::fs::create_dir_all(store.parent().unwrap()).unwrap();
    std::fs::write(&store, b"\xff\n").unwrap();
    let mut a = review_start(&dir, None);
    assert!(
        a.message.starts_with("viewed marks not read: "),
        "{}",
        a.message
    );
    assert_eq!(marks(&a), (vec![], vec![]));
    press(&mut a, KeyCode::Char('m'), KeyModifiers::NONE);
    assert_eq!(a.message, "viewed", "said once");
    std::fs::write(dir.join("zz.txt"), "z\n").unwrap();
    let fresh = a.review.as_ref().unwrap().refresh(&a.root).unwrap();
    a.review_refreshed(fresh);
    assert_eq!(marks(&a).0, [PathBuf::from("new")]);
    assert_eq!(std::fs::read(&store).unwrap(), b"\xff\n");
    drop(std::fs::remove_dir_all(dir));
}

#[test]
fn a_refresh_that_cannot_find_the_store_keeps_the_key() {
    let (dir, mut a) = review_app("viewedgitless");
    let git = |args: &[&str]| {
        let mut cmd = std::process::Command::new("git");
        let out = cmd.arg("-C").arg(&dir).args(args).output().unwrap();
        assert!(out.status.success(), "git {args:?}");
    };
    press(&mut a, KeyCode::Char('m'), KeyModifiers::NONE);
    git(&["switch", "-qc", "other"]);
    let listed = a.review.as_ref().unwrap().refresh(&a.root).unwrap();
    let (real, hidden) = (dir.join(".git"), dir.join(".git-hidden"));
    std::fs::rename(&real, &hidden).unwrap();
    a.review_refreshed(listed);
    std::fs::rename(&hidden, &real).unwrap();
    assert_eq!(marks(&a).0, [PathBuf::from("new")], "still `feature`'s");
    let store = std::fs::read_to_string(dir.join(".git/merl/viewed")).unwrap();
    assert!(!store.contains("\tother\t"), "{store}");
    let fresh = a.review.as_ref().unwrap().refresh(&a.root).unwrap();
    a.review_refreshed(fresh);
    assert_eq!(marks(&a), (vec![], vec![]), "`other`'s");
    a.focus = Focus::Tree;
    a.tree.reveal(Path::new("tail"));
    press(&mut a, KeyCode::Char('m'), KeyModifiers::NONE);
    let store = std::fs::read_to_string(dir.join(".git/merl/viewed")).unwrap();
    let other: Vec<_> = store.lines().filter(|l| l.contains("\tother\t")).collect();
    assert!(other.len() == 1 && other[0].ends_with("\ttail"), "{store}");
    drop(std::fs::remove_dir_all(dir));
}

#[test]
fn a_name_with_a_newline_is_not_kept_as_another_file() {
    let (dir, mut a) = review_app_with("viewednl", &[("new\nx", b"x\n")]);
    a.focus = Focus::Tree;
    for f in ["new\nx", "tail"] {
        a.tree.reveal(Path::new(f));
        press(&mut a, KeyCode::Char('m'), KeyModifiers::NONE);
    }
    let a = review_start(&dir, None);
    assert_eq!(marks(&a), (vec![PathBuf::from("tail")], vec![]));
    drop(std::fs::remove_dir_all(dir));
}

#[test]
fn a_start_leaves_the_viewed_store_as_it_is() {
    let (dir, mut a) = review_app("viewedstart");
    press(&mut a, KeyCode::Char('m'), KeyModifiers::NONE);
    let store = dir.join(".git/merl/viewed");
    let today = crate::stats::utc_today();
    let text = std::fs::read_to_string(&store).unwrap();
    let old = text.replace(&crate::stats::date(today), &crate::stats::date(today - 10));
    std::fs::write(&store, &old).unwrap();
    let a = review_start(&dir, None);
    assert_eq!(marks(&a).0, [PathBuf::from("new")]);
    assert_eq!(
        std::fs::read_to_string(&store).unwrap(),
        old,
        "a start without a new mark does not start the store's 30 days again"
    );
    drop(std::fs::remove_dir_all(dir));
}

#[test]
fn a_stopped_rebase_keeps_the_ticks_of_files_not_replayed_yet() {
    let (dir, _) = review_app("viewedrebase");
    let git = |args: &[&str]| {
        let mut cmd = std::process::Command::new("git");
        cmd.arg("-C").arg(&dir).args(args).env("GIT_EDITOR", "true");
        cmd.output().unwrap().status.success()
    };
    std::fs::write(dir.join("late"), "l\n").unwrap();
    assert!(git(&["add", "late"]) && git(&["commit", "-qm", "two"]));
    assert!(git(&["switch", "-q", "main"]));
    std::fs::write(dir.join("src/a.rs"), "conflict\n").unwrap();
    assert!(git(&["commit", "-qam", "main moves"]) && git(&["switch", "-q", "feature"]));
    let mut a = review_start(&dir, None);
    let refresh = |a: &mut App| {
        let fresh = a.review.as_ref().unwrap().refresh(&a.root).unwrap();
        a.review_refreshed(fresh)
    };
    a.focus = Focus::Tree;
    a.tree.reveal(Path::new("late"));
    press(&mut a, KeyCode::Char('m'), KeyModifiers::NONE);

    assert!(!git(&["rebase", "main"]), "stops on the conflict");
    refresh(&mut a);
    assert!(a.review.as_ref().unwrap().file(Path::new("late")).is_none());
    a.tree.reveal(Path::new("tail"));
    press(&mut a, KeyCode::Char('m'), KeyModifiers::NONE);
    let during = review_start(&dir, None);
    assert_eq!(during.review.as_ref().unwrap().branch, "feature");
    let hidden = vec![PathBuf::from("late")];
    assert_eq!(marks(&during), (vec![PathBuf::from("tail")], hidden));

    std::fs::write(dir.join("src/a.rs"), "a\nB\nc\nd\ne\nF\n").unwrap();
    assert!(git(&["add", "src/a.rs"]) && git(&["rebase", "--continue"]));
    refresh(&mut a);
    let both = (vec![PathBuf::from("late"), PathBuf::from("tail")], vec![]);
    assert_eq!(marks(&a), both);
    assert_eq!(marks(&review_start(&dir, None)), both);
    drop(std::fs::remove_dir_all(dir));
}

#[test]
fn the_viewed_store_keeps_other_bases_and_names_as_they_are() {
    let (dir, mut a) = review_app_with("viewedbases", &[("cr\r", b"x\n")]);
    let out = std::process::Command::new("git")
        .arg("-C")
        .arg(&dir)
        .args(["branch", "dev", "main"])
        .output()
        .unwrap();
    assert!(out.status.success());
    let mark = |a: &mut App, f: &str| {
        a.focus = Focus::Tree;
        a.tree.reveal(Path::new(f));
        press(a, KeyCode::Char('m'), KeyModifiers::NONE);
    };
    mark(&mut a, "cr\r");
    mark(&mut a, "tail");
    let mut dev = review_start(&dir, Some("dev"));
    assert_eq!(marks(&dev), (vec![], vec![]));
    mark(&mut dev, "new");
    let paths = |p: &[&str]| p.iter().map(PathBuf::from).collect::<Vec<_>>();
    assert_eq!(marks(&review_start(&dir, None)).0, paths(&["cr\r", "tail"]));
    assert_eq!(marks(&review_start(&dir, Some("dev"))).0, paths(&["new"]));
    drop(std::fs::remove_dir_all(dir));
}

#[test]
fn a_worktree_review_shares_the_viewed_marks() {
    let (dir, mut a) = review_app("viewedwt");
    let wt = PathBuf::from(format!("{}-wt", dir.display()));
    let git = |args: &[&str]| {
        let mut cmd = std::process::Command::new("git");
        let out = cmd.arg("-C").arg(&dir).args(args).output().unwrap();
        assert!(out.status.success(), "git {args:?}");
    };
    press(&mut a, KeyCode::Char('m'), KeyModifiers::NONE);
    git(&["switch", "-q", "main"]);
    git(&["worktree", "add", "-q", wt.to_str().unwrap(), "feature"]);
    let mut b = review_start(&wt, None);
    assert_eq!(marks(&b).0, [PathBuf::from("new")]);
    b.focus = Focus::Tree;
    b.tree.reveal(Path::new("tail"));
    press(&mut b, KeyCode::Char('m'), KeyModifiers::NONE);
    let store = std::fs::read_to_string(dir.join(".git/merl/viewed")).unwrap();
    assert!(store.contains("\ttail\n"), "{store}");
    assert!(
        !dir.join(".git/worktrees")
            .join(wt.file_name().unwrap())
            .join("merl")
            .exists(),
        "the store is in the common git dir, not the worktree's"
    );
    drop(std::fs::remove_dir_all(wt));
    drop(std::fs::remove_dir_all(dir));
}

#[test]
fn the_viewed_store_forgets_old_reviews_and_is_replaced_whole() {
    let (dir, _) = review_app("viewedstore");
    let store = dir.join(".git/merl/viewed");
    let today = crate::stats::utc_today();
    let line = |days, branch| {
        let day = crate::stats::date(today - days);
        format!("{day}\t{branch}\tmain\t{:016x}\tx.rs\n", 7)
    };
    let own = format!(
        "{}\tfeature\tmain\t{:016x}\ttail\n",
        crate::stats::date(today - 40),
        7
    );
    let old = line(40, "stale") + &line(10, "recent") + &own;
    std::fs::create_dir_all(store.parent().unwrap()).unwrap();
    std::fs::write(&store, &old).unwrap();
    let reader = dir.join(".git/viewed-open-elsewhere");
    std::fs::hard_link(&store, &reader).unwrap();
    let mut a = review_start(&dir, None);
    assert_eq!(marks(&a), (vec![], vec![]), "its own marks, 40 days old");
    press(&mut a, KeyCode::Char('m'), KeyModifiers::NONE);
    let text = std::fs::read_to_string(&store).unwrap();
    assert!(
        !text.contains("\tstale\t") && !text.contains("\ttail\n"),
        "{text}"
    );
    assert!(text.contains(&line(10, "recent")), "{text}");
    let mark = "\tfeature\tmain\t";
    assert!(text.contains(mark) && text.ends_with("\tnew\n"), "{text}");
    assert_eq!(
        std::fs::read_to_string(&reader).unwrap(),
        old,
        "replaced whole: a merl reading it meanwhile has the old one entire"
    );
    let left: Vec<_> = std::fs::read_dir(store.parent().unwrap())
        .unwrap()
        .collect();
    assert_eq!(left.len(), 1, "no temp file left behind");
    drop(std::fs::remove_dir_all(dir));
}

#[test]
fn a_live_review_follows_edits_untracked_files_and_commits() {
    let (dir, mut a) = review_app("livereview");
    let git = |args: &[&str]| {
        let mut cmd = std::process::Command::new("git");
        let out = cmd.arg("-C").arg(&dir).args(args).output().unwrap();
        assert!(out.status.success(), "git {args:?}");
    };
    let refresh = |a: &mut App| {
        let fresh = a.review.as_ref().unwrap().refresh(&a.root).unwrap();
        a.review_refreshed(fresh)
    };
    let rows = |a: &App| -> Vec<(char, String, usize, usize)> {
        let files = a.review.as_ref().unwrap().files.iter();
        files
            .map(|f| (f.status, f.path.display().to_string(), f.added, f.deleted))
            .collect()
    };
    let row = |s: char, p: &str, n: usize, m: usize| (s, p.to_owned(), n, m);
    let place = |a: &App| {
        let vis = a.tree.visible();
        let row = vis.iter().position(|&i| i == a.tree.cursor).unwrap();
        let selected = a.tree.selected().unwrap().path.clone();
        (at(a), a.col, a.top_line, selected, row - a.tree_top)
    };
    assert!(!refresh(&mut a), "nothing changed: nothing to draw");
    a.tree.reveal(Path::new("new"));
    a.tree_top = 1;
    let before = place(&a);
    assert_eq!(a.review_status().unwrap(), "hunk 1/1  viewed 0/5");

    std::fs::write(dir.join("src/keep.rs"), "k1\nk2\nK\nk3\n").unwrap();
    std::fs::create_dir(dir.join("pkg")).unwrap();
    std::fs::write(dir.join("pkg/mod.py"), "x = 1\ny = 2\n").unwrap();
    std::fs::write(dir.join("pkg/logo.png"), b"\x89PNG\0").unwrap();
    std::fs::write(dir.join("zz.py"), "z = 1\nz = 2\nlast").unwrap();
    std::fs::write(dir.join(".gitignore"), "*.log\n").unwrap();
    std::fs::write(dir.join("agent.log"), "noise\n").unwrap();
    assert!(refresh(&mut a));
    assert_eq!(
        rows(&a),
        vec![
            row('A', "pkg/logo.png", 0, 0),
            row('A', "pkg/mod.py", 2, 0),
            row('M', "src/a.rs", 2, 2),
            row('M', "src/keep.rs", 1, 0),
            row('A', ".gitignore", 1, 0),
            row('M', "crlf.txt", 1, 1),
            row('D', "gone", 0, 2),
            row('A', "new", 1, 0),
            row('M', "tail", 0, 2),
            row('A', "zz.py", 3, 0),
        ]
    );
    assert_eq!(a.review_status().unwrap(), "hunk 1/1  viewed 0/9");
    assert_eq!(place(&a), before, "rows came in above: nothing moved");
    let shown = |a: &App, p: &str| {
        a.tree
            .visible()
            .iter()
            .any(|&i| a.tree.nodes[i].path == Path::new(p))
    };
    assert!(shown(&a, "pkg/mod.py"), "a new directory comes open");
    a.tree.reveal(Path::new("src"));
    a.tree.collapse();
    a.tree.reveal(Path::new("new"));
    std::fs::write(dir.join("pkg/mod.py"), "x = 1\n").unwrap();
    assert!(refresh(&mut a));
    assert_eq!(rows(&a)[1], row('A', "pkg/mod.py", 1, 0));
    assert!(a.review.as_ref().unwrap().files[0].binary);
    assert!(
        !shown(&a, "src/a.rs"),
        "a directory the reader closed stays closed"
    );

    press(&mut a, KeyCode::Char('c'), KeyModifiers::NONE);
    press(&mut a, KeyCode::Char('c'), KeyModifiers::NONE);
    assert_eq!(at(&a), (dir.join("zz.py"), 0));
    assert_eq!(
        (a.diff.marks.len(), &a.diff.hunks),
        (3, &vec![TextLine::File(0)]),
        "`c` walks into the untracked file as into any added one: every line is added"
    );
    assert_eq!(a.review_status().unwrap(), "hunk 1/1  viewed 2/9");

    a.jump_to(&dir.join("src/keep.rs"), 3);
    assert_eq!(a.diff.marks.len(), 1);
    std::fs::write(dir.join("src/keep.rs"), "k1\nk2\nk3\n").unwrap();
    a.reload(false);
    assert!(refresh(&mut a));
    assert!(
        a.review
            .as_ref()
            .unwrap()
            .file(Path::new("src/keep.rs"))
            .is_none(),
        "a reverted file leaves the panel"
    );
    assert_eq!(at(&a), (dir.join("src/keep.rs"), 2));
    assert!(
        a.diff.marks.is_empty(),
        "the open one stays open, without marks"
    );
    assert_eq!(a.review_status(), None);

    a.jump_to(&dir.join("new"), 1);
    assert_eq!(a.diff.marks.len(), 1);
    let listed = rows(&a);
    git(&["add", "-A"]);
    git(&["commit", "-q", "-m", "more work"]);
    assert!(
        refresh(&mut a),
        "the rows are tracked now: `untracked` went"
    );
    assert_eq!(rows(&a), listed);
    assert_eq!(a.review_status().unwrap(), "hunk 1/1  viewed 2/8");
    git(&["branch", "-f", "main", "HEAD~1"]);
    assert!(refresh(&mut a));
    assert_eq!(
        rows(&a),
        vec![
            row('A', "pkg/logo.png", 0, 0),
            row('A', "pkg/mod.py", 1, 0),
            row('A', ".gitignore", 1, 0),
            row('A', "zz.py", 3, 0),
        ]
    );
    assert_eq!(at(&a), (dir.join("new"), 0));
    assert!(
        a.diff.marks.is_empty(),
        "`new`, open and not touched on disk, loses its marks"
    );
    assert_eq!(a.review_status(), None);
    git(&["branch", "-f", "main", "HEAD"]);
    assert!(refresh(&mut a));
    assert_eq!(a.review_status(), None);
    a.focus = Focus::Tree;
    for key in [KeyCode::Down, KeyCode::Enter, KeyCode::Char('c')] {
        press(&mut a, key, KeyModifiers::NONE);
    }
    assert_eq!(
        at(&a),
        (dir.join("new"), 0),
        "the base caught up with the branch: keys find no row"
    );
    drop(std::fs::remove_dir_all(dir));
}

#[test]
fn the_open_file_gets_new_marks_when_only_the_branch_changed() {
    let (dir, mut a) = review_app("livemarks");
    let git = |args: &[&str]| {
        let mut cmd = std::process::Command::new("git");
        let out = cmd.arg("-C").arg(&dir).args(args).output().unwrap();
        assert!(out.status.success(), "git {args:?}");
    };
    let refresh = |a: &mut App| {
        let fresh = a.review.as_ref().unwrap().refresh(&a.root).unwrap();
        a.review_refreshed(fresh)
    };
    let keep = dir.join("src/keep.rs");
    std::fs::write(&keep, "k1\nK2\nk3\n").unwrap();
    git(&["commit", "-qam", "second"]);
    std::fs::write(&keep, "k1\nK2\nK3\n").unwrap();
    git(&["commit", "-qam", "third"]);
    assert!(refresh(&mut a));
    a.jump_to(&keep, 1);
    assert_eq!(a.diff.marks.len(), 2);
    git(&["branch", "-f", "main", "HEAD~1"]);
    assert!(refresh(&mut a));
    assert_eq!(
        a.diff.marks.len(),
        1,
        "the base moves up to `second`: one mark is left"
    );
    git(&["rm", "-q", "--cached", "src/keep.rs"]);
    assert!(refresh(&mut a));
    let rows = a.review.as_ref().unwrap().files.iter();
    let rows: Vec<_> = rows
        .filter(|f| f.path == Path::new("src/keep.rs"))
        .collect();
    assert_eq!(
        (rows.len(), rows[0].status, rows[0].untracked),
        (1, 'A', true),
        "the file left the index: one row, the file on disk, not the deletion"
    );
    assert_eq!(a.diff.marks.len(), 3, "every line added");
    assert_eq!(at(&a), (keep, 0));
    drop(std::fs::remove_dir_all(dir));
}

#[test]
fn a_deleted_file_written_again_is_one_row() {
    let (dir, mut a) = review_app("liveagain");
    std::fs::write(dir.join("gone"), "fresh\n").unwrap();
    let fresh = a.review.as_ref().unwrap().refresh(&a.root).unwrap();
    assert!(a.review_refreshed(fresh));
    let names = a.tree.nodes.iter().map(|n| n.path.to_str().unwrap());
    assert_eq!(
        names.collect::<Vec<_>>(),
        vec!["src", "src/a.rs", "crlf.txt", "gone", "new", "tail"]
    );
    press(&mut a, KeyCode::Char('C'), KeyModifiers::NONE);
    assert_eq!(at(&a), (dir.join("gone"), 0));
    assert_eq!(
        (a.buf.lines.clone(), a.buf.readonly),
        (vec!["fresh".to_owned()], None)
    );
    press(&mut a, KeyCode::Char('C'), KeyModifiers::NONE);
    assert_eq!(at(&a), (dir.join("crlf.txt"), 1));
    press(&mut a, KeyCode::Char('c'), KeyModifiers::NONE);
    press(&mut a, KeyCode::Char('c'), KeyModifiers::NONE);
    assert_eq!(at(&a), (dir.join("new"), 0));
    drop(std::fs::remove_dir_all(dir));
}

#[test]
fn the_current_hunk_stays_current_when_one_is_added_above() {
    let (dir, mut a) = review_app("livehunk");
    a.jump_to(&dir.join("src/a.rs"), 6);
    a.view_h = 4;
    a.clamp_scroll();
    a.top_line = 3;
    a.anchor = Some((TextLine::File(4), 0));
    let stop = |a: &App| a.history[a.hist_idx].clone();
    assert_eq!(stop(&a), (dir.join("src/a.rs"), TextLine::File(5), 0));
    assert_eq!(a.review_status().unwrap(), "hunk 2/2  viewed 0/5");
    std::fs::write(dir.join("src/a.rs"), "new\nnew\na\nB\nc\nd\ne\nF\n").unwrap();
    assert!(a.reload(false));
    assert_eq!(
        (a.line, a.top_line, a.buf.lines[a.line].as_str()),
        (7, 5, "F")
    );
    assert_eq!(a.review_status().unwrap(), "hunk 3/3  viewed 0/5");
    assert_eq!(
        a.anchor,
        Some((TextLine::File(6), 0)),
        "what is selected is still selected"
    );
    assert_eq!(
        stop(&a),
        (dir.join("src/a.rs"), TextLine::File(7), 0),
        "the history stop is still under the cursor"
    );
    a.anchor = None;
    let text = |r: std::ops::Range<usize>| r.map(|i| format!("l{i}\n")).collect::<String>();
    std::fs::write(dir.join("src/a.rs"), text(0..40)).unwrap();
    a.reload(false);
    (a.view_h, a.line, a.top_line) = (10, 35, 30);
    std::fs::write(dir.join("src/a.rs"), text(25..40)).unwrap();
    a.reload(false);
    assert_eq!(
        (a.line, a.top_line, a.buf.lines[a.line].as_str()),
        (10, 5, "l35"),
        "a block deleted above the pane carries the scroll from where it was, not from where \
         the shorter file clamps it"
    );
    std::fs::write(dir.join("src/a.rs"), "new\nnew\na\nB\nc\nd\ne\nF\n").unwrap();
    a.reload(false);
    a.jump_to(&dir.join("src/a.rs"), 8);
    press(&mut a, KeyCode::Char('c'), KeyModifiers::NONE);
    assert_eq!(at(&a), (dir.join("crlf.txt"), 1));
    let text = |n: usize| (0..n).map(|i| format!("{i}\n")).collect::<String>();
    for (old, new, l, want) in [
        (text(6), text(6) + "x\n", 3, 3),
        (text(6), "x\n".to_owned() + &text(6), 3, 4),
        (text(6), text(6).replace("3\n", "x\ny\n"), 3, 3),
        (text(6), text(6).replace("1\n", ""), 3, 2),
        ("a\nb\n".into(), "a\na\nb\n".into(), 0, 0),
        (text(6), text(6).replace("2\n3\n", ""), 3, 2),
    ] {
        let lines = |s: &str| s.lines().map(String::from).collect::<Vec<_>>();
        assert_eq!(
            carried(&lines(&old), &lines(&new), l),
            want,
            "{old:?} {new:?}: a write below the cursor or on its line leaves it, one above moves \
             it, and its own lines gone it takes the line after them"
        );
    }
    drop(std::fs::remove_dir_all(dir));
}

#[test]
fn review_walks_past_a_submodule_and_a_file_that_does_not_open() {
    let (dir, mut a) = review_app("reviewsub");
    let git = |at: &Path, args: &[&str]| {
        let out = std::process::Command::new("git")
            .arg("-C")
            .arg(at)
            .args(["-c", "user.email=t@t", "-c", "user.name=t"])
            .args(args)
            .output()
            .unwrap();
        assert!(out.status.success(), "git {args:?}");
    };
    let sub = dir.join("sub");
    std::fs::create_dir(&sub).unwrap();
    git(&sub, &["init", "-q"]);
    git(&sub, &["commit", "-q", "--allow-empty", "-m", "sub"]);
    git(&dir, &["add", "-A"]);
    git(&dir, &["commit", "-q", "-m", "submodule"]);
    a.start_review(git::Review::open(&dir, None, None).unwrap());
    assert_eq!(
        panel_rows(&a),
        [
            "M src/a.rs",
            "M crlf.txt",
            "D gone",
            "A new",
            "A sub",
            "M tail"
        ]
    );
    let r = a.review.as_ref().unwrap();
    assert_eq!(r.files[4].path, Path::new("sub"));
    assert!(!r.files[4].has_hunks(), "a submodule is listed, not a stop");
    press(&mut a, KeyCode::Char('c'), KeyModifiers::NONE);
    assert_eq!(at(&a), (dir.join("tail"), 0));
    assert_eq!(a.message, "skipped 1 file without hunks");
    assert!(a.viewed.contains_key(Path::new("new")) && !a.viewed.contains_key(Path::new("sub")));
    std::fs::remove_file(dir.join("new")).unwrap();
    std::fs::create_dir(dir.join("new")).unwrap();
    walk_into(&mut a, "gone");
    press(&mut a, KeyCode::Char('c'), KeyModifiers::NONE);
    assert_eq!(
        at(&a),
        (dir.join("tail"), 0),
        "`new` changed since its tick: a stop again (#824)"
    );
    assert!(
        a.message.contains("new: "),
        "the status says why `new` does not open: {}",
        a.message
    );
    walk_into(&mut a, "gone");
    (a.dirty, a.conflict) = (true, true);
    a.message = "save failed: x".into();
    a.hunk(1);
    assert_eq!(
        at(&a),
        (dir.join("gone"), 0),
        "edits that cannot be saved hold merl on the file"
    );
    assert_eq!(a.message, "save failed: x", "what the status says stays");
    (a.dirty, a.conflict) = (false, false);
    std::fs::remove_file(dir.join("tail")).unwrap();
    walk_into(&mut a, "gone");
    press(&mut a, KeyCode::Char('c'), KeyModifiers::NONE);
    assert_eq!(at(&a), (dir.join("gone"), 0));
    assert!(
        a.message.contains("tail: "),
        "nothing ahead opens: the reason again, not a retry: {}",
        a.message
    );
    drop(std::fs::remove_dir_all(dir));
}

#[cfg(unix)]
#[test]
fn review_walks_past_a_link_to_a_directory_wherever_it_is() {
    for (link, to) in [("a/link", "../src"), ("m_link", "src"), ("z_link", "src")] {
        let (dir, _) = review_app(&format!("dirlink-{}", link.replace('/', "-")));
        std::fs::create_dir_all(dir.join(link).parent().unwrap()).unwrap();
        std::os::unix::fs::symlink(to, dir.join(link)).unwrap();
        for args in [&["add", "-A"][..], &["commit", "-q", "-m", "link"]] {
            let mut git = std::process::Command::new("git");
            assert!(
                git.arg("-C")
                    .arg(&dir)
                    .args(args)
                    .status()
                    .unwrap()
                    .success()
            );
        }
        let r = git::Review::open(&dir, None, None).unwrap();
        assert!(!r.file(Path::new(link)).unwrap().has_hunks(), "{link}");
        let first = r.first_file(&dir, false).unwrap();
        assert_eq!(first, dir.join("src/a.rs"), "{link}");
        let (_, files) = crate::tree::build(&dir, false);
        let panel: Vec<_> = r.files.iter().map(|f| f.path.clone()).collect();
        let buf = Buffer::load(&first).unwrap();
        let mut a = App::new(
            dir.clone(),
            crate::tree::from_files(&panel),
            files,
            buf,
            None,
        );
        a.start_review(r);
        let mut walk = |key: char, end: &str| {
            let mut stops = vec![a.rel_current().unwrap()];
            loop {
                press(&mut a, KeyCode::Char(key), KeyModifiers::NONE);
                assert!(!a.message.contains("error"), "{link}: {}", a.message);
                if a.message == end {
                    return stops;
                }
                let rel = a.rel_current().unwrap();
                if stops.last() != Some(&rel) {
                    stops.push(rel);
                }
            }
        };
        let forward = ["src/a.rs", "crlf.txt", "gone", "new", "tail"].map(PathBuf::from);
        assert_eq!(walk('c', "last hunk of the review"), forward, "{link}");
        let back = walk('C', "first hunk of the review");
        assert_eq!(
            back.iter().rev().collect::<Vec<_>>(),
            forward.iter().collect::<Vec<_>>()
        );
        drop(std::fs::remove_dir_all(dir));
    }
}

#[cfg(unix)]
#[test]
fn enter_on_a_link_to_a_directory_in_the_review_panel_opens_nothing() {
    let (dir, _) = review_app("dirlink-enter");
    std::os::unix::fs::symlink("src", dir.join("alink")).unwrap();
    for args in [&["add", "-A"][..], &["commit", "-q", "-m", "link"]] {
        let mut git = std::process::Command::new("git");
        assert!(
            git.arg("-C")
                .arg(&dir)
                .args(args)
                .status()
                .unwrap()
                .success()
        );
    }
    let r = git::Review::open(&dir, None, None).unwrap();
    let (_, files) = crate::tree::build(&dir, false);
    let panel: Vec<_> = r.files.iter().map(|f| f.path.clone()).collect();
    let first = r.first_file(&dir, false).unwrap();
    let mut a = App::new(
        dir.clone(),
        crate::tree::from_files(&panel),
        files,
        Buffer::load(&first).unwrap(),
        None,
    );
    a.start_review(r);
    a.focus = Focus::Tree;
    a.tree.reveal(Path::new("alink"));
    let before = (at(&a), a.message.clone());
    press(&mut a, KeyCode::Enter, KeyModifiers::NONE);
    assert_eq!((at(&a), a.message.clone()), before);
    drop(std::fs::remove_dir_all(dir));
}

#[test]
fn review_walks_hunks_across_files_and_opens_deleted_files_from_the_base() {
    let (dir, mut a) = review_app("reviewapp");
    let c = |a: &mut App| press(a, KeyCode::Char('c'), KeyModifiers::NONE);
    let big_c = |a: &mut App| press(a, KeyCode::Char('C'), KeyModifiers::NONE);
    assert_eq!(
        panel_rows(&a),
        ["M src/a.rs", "M crlf.txt", "D gone", "A new", "M tail"]
    );
    assert_eq!(at(&a), (dir.join("new"), 0));
    assert_eq!(a.review_status().unwrap(), "hunk 1/1  viewed 0/5");
    c(&mut a);
    assert_eq!(at(&a), (dir.join("tail"), 0));
    assert_eq!(
        a.diff.ghosts[&1],
        vec!["t2", "t3"],
        "a deletion at the end of `tail` is a stop on its last line, with the ghosts under it"
    );
    assert_eq!(a.review_status().unwrap(), "hunk 1/1  viewed 1/5");
    c(&mut a);
    assert_eq!(at(&a), (dir.join("tail"), 0));
    assert_eq!(a.message, "last hunk of the review");
    press(&mut a, KeyCode::Char('['), KeyModifiers::NONE);
    assert_eq!(
        at(&a),
        (dir.join("new"), 0),
        "a file crossing is one stop: `[` goes straight back to the previous file"
    );
    big_c(&mut a);
    assert_eq!(
        at(&a),
        (dir.join("tail"), 0),
        "`[` is no walk: `C` goes back to the hunk left"
    );
    big_c(&mut a);
    assert_eq!(at(&a), (dir.join("new"), 0));
    big_c(&mut a);
    assert_eq!(at(&a), (dir.join("gone"), 0));
    assert_eq!(a.buf.lines, vec!["x", "y"], "read from the base");
    assert_eq!(a.diff.marks.len(), 2);
    assert!(a.diff.marks.values().all(|m| *m == git::Mark::Deleted));
    assert_eq!(a.buf.readonly, Some("deleted in this branch"));
    assert!(a.review_status().unwrap().starts_with("hunk 0/0"));
    big_c(&mut a);
    assert_eq!(at(&a), (dir.join("crlf.txt"), 1));
    assert_eq!(a.buf.readonly, Some("mixed line endings"));
    assert_eq!(
        a.diff.hunks,
        vec![TextLine::File(1)],
        "a read-only buffer that the branch did not delete keeps its real diff"
    );
    assert_eq!(a.diff.marks.len(), 1);
    big_c(&mut a);
    assert_eq!(at(&a), (dir.join("src/a.rs"), 5));
    assert_eq!(a.review_status().unwrap(), "hunk 2/2  viewed 2/5");
    big_c(&mut a);
    assert_eq!(at(&a), (dir.join("src/a.rs"), 1));
    assert_eq!(a.diff.ghosts[&1], vec!["b"]);
    big_c(&mut a);
    assert_eq!(a.message, "first hunk of the review");
    c(&mut a);
    assert_eq!(at(&a), (dir.join("src/a.rs"), 5));
    press(&mut a, KeyCode::Char('['), KeyModifiers::NONE);
    assert_eq!(
        at(&a),
        (dir.join("src/a.rs"), 1),
        "`[` walks back through the same stops"
    );
    let names: Vec<_> = a
        .tree
        .nodes
        .iter()
        .map(|n| n.path.to_str().unwrap())
        .collect();
    assert_eq!(
        names,
        vec!["src", "src/a.rs", "crlf.txt", "gone", "new", "tail"],
        "the panel lists only the branch's files"
    );
    assert_eq!(
        a.review
            .as_ref()
            .unwrap()
            .files
            .iter()
            .map(|f| f.status)
            .collect::<Vec<_>>(),
        vec!['M', 'M', 'D', 'A', 'M']
    );
    a.tree.reveal(Path::new("src/a.rs"));
    a.focus = Focus::Tree;
    press(&mut a, KeyCode::Enter, KeyModifiers::NONE);
    assert_eq!(
        at(&a),
        (dir.join("src/a.rs"), 1),
        "Enter in the panel opens a file on its first hunk"
    );
    press(&mut a, KeyCode::Down, KeyModifiers::NONE);
    a.focus = Focus::Tree;
    a.tree.reveal(Path::new("src/a.rs"));
    press(&mut a, KeyCode::Enter, KeyModifiers::NONE);
    assert_eq!(
        (at(&a), a.line_str()),
        ((dir.join("src/a.rs"), 2), "c"),
        "Enter on the open file stays put"
    );
    a.jump_to(&dir.join("src/a.rs"), 6);
    (a.top_line, a.top_row) = (5, 0);
    a.jump_to(&dir.join("new"), 0);
    assert_eq!(
        (at(&a), a.top_line),
        ((dir.join("new"), 0), 0),
        "a shorter file opened from far down a long one does not read the old viewport"
    );
    let outside = std::env::temp_dir().join(format!("merl-outside-{}", std::process::id()));
    std::fs::write(&outside, "fn x() {}\n").unwrap();
    a.jump_to(&outside, 1);
    assert_eq!(a.buf.readonly, Some("outside the project"));
    assert!(
        a.diff.marks.is_empty() && a.diff.hunks.is_empty(),
        "outside the project nothing is marked deleted"
    );
    std::fs::remove_file(&outside).unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn c_and_big_c_from_another_file_go_back_to_the_hunk_left() {
    let (dir, mut a) = review_app("reviewback");
    let c = |a: &mut App| press(a, KeyCode::Char('c'), KeyModifiers::NONE);
    let big_c = |a: &mut App| press(a, KeyCode::Char('C'), KeyModifiers::NONE);
    assert_eq!(
        panel_rows(&a),
        ["M src/a.rs", "M crlf.txt", "D gone", "A new", "M tail"]
    );
    let outside = dir.join("src/keep.rs");
    a.jump_to(&outside, 2);
    c(&mut a);
    assert_eq!(
        at(&a),
        (dir.join("src/a.rs"), 1),
        "nothing to go back to yet: `c` starts from the first file"
    );
    a.jump_to(&outside, 2);
    c(&mut a);
    assert_eq!(
        at(&a),
        (dir.join("src/a.rs"), 1),
        "back to `B` itself, not to `F` after it"
    );
    c(&mut a);
    assert_eq!(at(&a), (dir.join("src/a.rs"), 5));
    a.jump_to(&outside, 2);
    big_c(&mut a);
    assert_eq!(at(&a), (dir.join("src/a.rs"), 5), "`C` goes back too");
    c(&mut a);
    assert_eq!(at(&a), (dir.join("crlf.txt"), 1));
    assert_eq!(a.review_status().unwrap(), "hunk 1/1  viewed 1/5");
    a.jump_to(&outside, 2);
    assert_eq!(a.review_status(), None);
    c(&mut a);
    assert_eq!(at(&a), (dir.join("crlf.txt"), 1));
    c(&mut a);
    assert_eq!(at(&a), (dir.join("gone"), 0), "on from the hunk left");
    a.jump_to(&outside, 2);
    big_c(&mut a);
    assert_eq!(
        at(&a),
        (dir.join("gone"), 0),
        "a deleted file is one stop at its top"
    );
    big_c(&mut a);
    assert_eq!(at(&a), (dir.join("crlf.txt"), 1));
    big_c(&mut a);
    assert_eq!(at(&a), (dir.join("src/a.rs"), 5));
    a.jump_to(&outside, 2);
    c(&mut a);
    assert_eq!(
        at(&a),
        (dir.join("src/a.rs"), 5),
        "walked back onto the second hunk: the way back is the second hunk too"
    );
    a.jump_to(&dir.join("tail"), 1);
    big_c(&mut a);
    assert_eq!(
        at(&a),
        (dir.join("src/a.rs"), 5),
        "an excursion into another file of the review goes back to the hunk left too"
    );
    a.jump_to(&dir.join("new"), 1);
    c(&mut a);
    assert_eq!(at(&a), (dir.join("src/a.rs"), 5), "`c` the same");
    a.jump_to(&dir.join("src/a.rs"), 1);
    c(&mut a);
    assert_eq!(
        at(&a),
        (dir.join("src/a.rs"), 1),
        "in the file of the hunk left `c` walks on from the cursor"
    );
    c(&mut a);
    c(&mut a);
    assert_eq!(
        at(&a),
        (dir.join("gone"), 0),
        "`c` passes over `crlf.txt`, ticked when `c` left it (#824)"
    );
    a.jump_to(&dir.join("src/a.rs"), 1);
    c(&mut a);
    assert_eq!(
        at(&a),
        (dir.join("gone"), 0),
        "the hunks below the cursor in the file of the excursion are not the walk's"
    );
    a.focus = Focus::Tree;
    a.tree.reveal(Path::new("tail"));
    press(&mut a, KeyCode::Enter, KeyModifiers::NONE);
    a.focus = Focus::Code;
    a.jump_to(&outside, 2);
    c(&mut a);
    assert_eq!(
        at(&a),
        (dir.join("tail"), 0),
        "Enter in the tree moves the walk: the way back is the file it opened"
    );
    a.jump_to(&dir.join("src/a.rs"), 6);
    big_c(&mut a);
    assert_eq!(
        at(&a),
        (dir.join("tail"), 0),
        "the hunks above the cursor in the file of the excursion are not the walk's"
    );
    a.jump_to(&dir.join("src/a.rs"), 4);
    walk_into(&mut a, "src/a.rs");
    a.jump_to(&outside, 2);
    c(&mut a);
    assert_eq!(
        at(&a),
        (dir.join("src/a.rs"), 5),
        "Enter on the file already open makes it the walk's, from the cursor"
    );
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let lock = |name: &str, mode: u32| {
            let p = std::fs::Permissions::from_mode(mode);
            std::fs::set_permissions(dir.join(name), p).unwrap();
        };
        a.jump_to(&outside, 2);
        lock("tail", 0o000);
        walk_into(&mut a, "tail");
        c(&mut a);
        assert_eq!(
            at(&a),
            (dir.join("src/a.rs"), 5),
            "a file that does not open in the tree does not move the walk"
        );
        lock("tail", 0o644);
        a.jump_to(&dir.join("new"), 1);
        lock("src/a.rs", 0o000);
        c(&mut a);
        assert_eq!(
            at(&a),
            (dir.join("tail"), 0),
            "the hunk left does not open: `c` walks on from the cursor"
        );
        assert!(
            a.message.contains("src/a.rs"),
            "and says why: {}",
            a.message
        );
        lock("src/a.rs", 0o644);
    }
    drop(std::fs::remove_dir_all(dir));
}

#[test]
fn the_hunk_left_is_forgotten_when_the_review_follows_another_branch() {
    let (dir, mut a) = review_app("reviewbackswitch");
    let c = |a: &mut App| press(a, KeyCode::Char('c'), KeyModifiers::NONE);
    a.jump_to(&dir.join("tail"), 1);
    c(&mut a);
    a.jump_to(&dir.join("src/a.rs"), 1);
    let mut fresh = a.review.clone().unwrap();
    fresh.branch = "other".into();
    a.review_refreshed(fresh);
    c(&mut a);
    assert_eq!(at(&a), (dir.join("src/a.rs"), 1));
    drop(std::fs::remove_dir_all(dir));
}

#[test]
fn merl_review_started_on_nothing_makes_its_first_hunk_the_walks() {
    let (dir, _) = review_app("reviewbackstart");
    let review = git::Review::open(&dir, None, None).unwrap();
    let (_, files) = crate::tree::build(&dir, false);
    let paths: Vec<_> = review.files.iter().map(|f| f.path.clone()).collect();
    let tree = crate::tree::from_listing(&paths);
    let mut a = App::new(dir.clone(), tree, files, Buffer::empty(), None);
    a.start_review(review);
    assert_eq!(at(&a), (dir.join("src/a.rs"), 1));
    a.jump_to(&dir.join("tail"), 1);
    press(&mut a, KeyCode::Char('c'), KeyModifiers::NONE);
    assert_eq!(
        at(&a),
        (dir.join("src/a.rs"), 1),
        "before any key the walk stands on the first hunk merl opened"
    );
    drop(std::fs::remove_dir_all(dir));
}

#[test]
fn the_hunk_left_is_found_by_its_place_in_its_file() {
    let (dir, mut a) = review_app("reviewbackgone");
    let c = |a: &mut App| press(a, KeyCode::Char('c'), KeyModifiers::NONE);
    let big_c = |a: &mut App| press(a, KeyCode::Char('C'), KeyModifiers::NONE);
    let outside = dir.join("src/keep.rs");
    let refresh = |a: &mut App| {
        let fresh = a.review.as_ref().unwrap().refresh(&a.root).unwrap();
        a.review_refreshed(fresh);
    };
    let write = |a: &mut App, name: &str, text: &str| {
        a.jump_to(&outside, 2);
        std::fs::write(dir.join(name), text).unwrap();
        refresh(a);
    };
    let here = |a: &App| (at(a).0, a.buf.lines[a.line].clone());
    let src = dir.join("src/a.rs");
    let on = |word: &str| (src.clone(), word.to_owned());
    write(&mut a, "src/a.rs", "a\nB\nc\nD\ne\nF\n");
    a.jump_to(&src, 4);
    c(&mut a);
    assert_eq!((here(&a), a.line), (on("F"), 5));
    std::fs::write(&src, "a\nB\nB2\nB3\nB4\nc\nD\ne\nF\n").unwrap();
    assert!(a.reload(false));
    assert_eq!((here(&a), a.line), (on("F"), 8));
    a.jump_to(&outside, 2);
    refresh(&mut a);
    c(&mut a);
    assert_eq!(
        (here(&a), a.line_str()),
        (on("F"), "F"),
        "`B` grew by three lines and `D` came down past where `F` was: `c` finds `F`"
    );
    write(&mut a, "src/a.rs", "p1\np2\np3\np4\np5\na\nB\nc\nD\ne\nF\n");
    a.jump_to(&src, 1);
    c(&mut a);
    assert_eq!((here(&a), a.line), (on("B"), 6));
    write(&mut a, "src/a.rs", "p1\na\nB\nc\nD\ne\nF\n");
    c(&mut a);
    assert_eq!(
        (here(&a), a.line),
        (on("B"), 2),
        "lines deleted above while away: `c` goes back to `B`, now above where it was left"
    );
    c(&mut a);
    assert_eq!(here(&a), on("D"), "and the next `c` to `D`, unread");
    write(&mut a, "src/a.rs", "p1\na\nB\nc\nd\ne\nf\n");
    big_c(&mut a);
    assert_eq!(
        here(&a),
        on("B"),
        "`D` and `F` reverted under the reader of the third hunk: `C` goes to the file's last"
    );
    walk_into(&mut a, "gone");
    c(&mut a);
    assert_eq!(at(&a), (dir.join("new"), 0));
    write(&mut a, "new", "");
    let r = a.review.as_ref().unwrap();
    assert!(r.file(Path::new("new")).is_some_and(|f| !f.has_hunks()));
    c(&mut a);
    assert_eq!(at(&a), (dir.join("new"), 0));
    walk_into(&mut a, "src/a.rs");
    a.jump_to(&src, 3);
    c(&mut a);
    assert_eq!(at(&a), (dir.join("crlf.txt"), 1));
    write(&mut a, "crlf.txt", "one\r\ntwo\n");
    big_c(&mut a);
    assert_eq!(at(&a), (dir.join("tail"), 0));
    assert_eq!(
        a.review_status().unwrap(),
        "hunk 1/1  viewed 2/4",
        "crlf.txt as it was at the base: the review drops the file"
    );
    write(&mut a, "src/a.rs", "a\nB\nc\nd\ne\nF\n");
    walk_into(&mut a, "src/a.rs");
    a.jump_to(&src, 2);
    c(&mut a);
    assert_eq!(at(&a), (src.clone(), 5));
    a.jump_to(&outside, 2);
    std::fs::remove_file(&src).unwrap();
    refresh(&mut a);
    big_c(&mut a);
    assert_eq!(
        at(&a),
        (src.clone(), 0),
        "the agent deleted the file: back to its top"
    );
    assert_eq!(a.buf.readonly, Some("deleted in this branch"));
    drop(std::fs::remove_dir_all(dir));
}

#[test]
fn a_deleted_file_with_nothing_to_read_is_gone_back_to() {
    let (dir, mut a) = review_app("reviewbackempty");
    let git = |args: &[&str]| {
        let mut cmd = std::process::Command::new("git");
        let out = cmd.arg("-C").arg(&dir).args(args).output().unwrap();
        assert!(out.status.success(), "git {args:?}");
    };
    git(&["switch", "-q", "main"]);
    std::fs::write(dir.join("empty"), "").unwrap();
    git(&["add", "empty"]);
    git(&["commit", "-q", "-m", "empty"]);
    git(&["switch", "-q", "feature"]);
    git(&["merge", "-q", "main", "-m", "merge"]);
    std::fs::write(dir.join("empty"), "e\n").unwrap();
    git(&["commit", "-qam", "fill"]);
    a.start_review(git::Review::open(&dir, None, None).unwrap());
    a.jump_to(&dir.join("crlf.txt"), 2);
    press(&mut a, KeyCode::Char('c'), KeyModifiers::NONE);
    assert_eq!(at(&a), (dir.join("empty"), 0));
    a.jump_to(&dir.join("src/keep.rs"), 2);
    std::fs::remove_file(dir.join("empty")).unwrap();
    let fresh = a.review.as_ref().unwrap().refresh(&a.root).unwrap();
    a.review_refreshed(fresh);
    let f = a.review.as_ref().unwrap().file(Path::new("empty")).unwrap();
    assert!(f.status == 'D' && !f.has_hunks());
    press(&mut a, KeyCode::Char('c'), KeyModifiers::NONE);
    assert_eq!(at(&a), (dir.join("empty"), 0));
    assert_eq!(a.buf.readonly, Some("deleted in this branch"));
    drop(std::fs::remove_dir_all(dir));
}

#[test]
fn review_marks_changed_rows_in_u_and_s_and_lists_its_files_first_in_o() {
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;
    use ratatui::style::Color;
    let (dir, mut a) = review_app("reviewlists");
    a.show_tree = false;
    std::fs::write(dir.join("src/a.rs"), "a\nB c\nc\nd\ne\nF\n").unwrap();
    let theme = crate::theme::load(crate::theme::DEFAULT).unwrap();
    let screen = |a: &mut App| {
        if let Some(p) = &mut a.picker {
            p.settle();
        }
        let mut t = Terminal::new(TestBackend::new(70, 16)).unwrap();
        t.draw(|f| crate::ui::draw(f, a, &theme)).unwrap();
        let buf = t.backend().buffer();
        (0..buf.area.height)
            .map(|y| {
                let cells = (0..buf.area.width).map(|x| &buf[(x, y)]);
                let text: String = cells.clone().map(ratatui::buffer::Cell::symbol).collect();
                (text, cells.map(|c| c.fg).collect::<Vec<_>>())
            })
            .collect::<Vec<_>>()
    };
    let colour_after_first_char = |rows: &[(String, Vec<Color>)], needle: &str| {
        rows.iter()
            .find_map(|(t, c)| {
                let at = t.find(needle)?;
                Some(c[t.get(..at).unwrap().chars().count() + 1])
            })
            .unwrap_or_else(|| panic!("{needle:?} not in {rows:#?}"))
    };
    let esc = |a: &mut App| press(a, KeyCode::Esc, KeyModifiers::NONE);

    a.jump_to(&dir.join("src/a.rs"), 3);
    a.col = 0;
    press(&mut a, KeyCode::Char('u'), KeyModifiers::NONE);
    let rows = screen(&mut a);
    assert_eq!(
        colour_after_first_char(&rows, "\u{2502}\u{258e}  2  B c"),
        Color::Green
    );
    colour_after_first_char(&rows, "\u{2502}   3  c");
    esc(&mut a);

    press(&mut a, KeyCode::Char('s'), KeyModifiers::NONE);
    typed(&mut a, "c");
    a.settle_search();
    let rows = screen(&mut a);
    colour_after_first_char(&rows, "\u{2502}\u{258e}  2  B c");
    colour_after_first_char(&rows, "\u{2502}   3  c");
    esc(&mut a);

    press(&mut a, KeyCode::Char('o'), KeyModifiers::NONE);
    let rows = screen(&mut a);
    let listed: Vec<&str> = rows
        .iter()
        .filter_map(|(t, _)| {
            let t = t.trim_end_matches([' ', '\u{2502}']);
            t.rsplit_once('\u{2502}').map(|(_, r)| r.trim_end())
        })
        .skip_while(|r| !r.starts_with('>'))
        .skip(1)
        .collect();
    assert_eq!(
        listed,
        [
            "M src/a.rs",
            "M crlf.txt",
            "A new",
            "M tail",
            "  src/keep.rs",
        ],
        "{:#?}",
        rows.iter().map(|(t, _)| t).collect::<Vec<_>>()
    );
    let (t, c) = rows
        .iter()
        .find(|(t, _)| t.contains("\u{2502}M src/a.rs"))
        .unwrap();
    let at = t
        .split_once("\u{2502}M src/a.rs")
        .unwrap()
        .0
        .chars()
        .count()
        + 1;
    assert_eq!(c[at], c[at + 2], "the letter takes the name's colour");
    esc(&mut a);

    a.review_list_marks = false;
    a.review_open_files_first = false;
    press(&mut a, KeyCode::Char('u'), KeyModifiers::NONE);
    colour_after_first_char(&screen(&mut a), "\u{2502}src/a.rs ");
    esc(&mut a);
    press(&mut a, KeyCode::Char('o'), KeyModifiers::NONE);
    let rows = screen(&mut a);
    assert!(!rows.iter().any(|(t, _)| t.contains("M src/a.rs")));
    drop(std::fs::remove_dir_all(dir));
}

#[test]
fn deleted_lines_are_lines_of_the_text() {
    use TextLine::{Deleted, File};
    let (dir, mut a) = review_app("onetext");
    use_roots(&mut a, Kind::Rust, &[]);
    let key = |a: &mut App, c| press(a, c, KeyModifiers::NONE);
    a.jump_to(&dir.join("src/a.rs"), 1);
    key(&mut a, KeyCode::Char('c'));
    assert_eq!((a.at(), a.line_str()), (File(1), "B"));
    key(&mut a, KeyCode::Char('c'));
    assert_eq!((a.at(), a.line_str()), (File(5), "F"));
    key(&mut a, KeyCode::Char('C'));
    assert_eq!((a.at(), a.line_str()), (File(1), "B"));
    assert_eq!(a.review_status().unwrap(), "hunk 1/2  viewed 0/5");
    key(&mut a, KeyCode::Up);
    assert_eq!((a.at(), a.line_str()), (Deleted(1, 0), "b"));
    assert_eq!(a.review_status().unwrap(), "hunk 1/2  viewed 0/5");
    key(&mut a, KeyCode::Char('c'));
    assert_eq!(
        (a.at(), a.line_str()),
        (File(5), "F"),
        "from a deleted line `c` goes on to the next hunk"
    );
    key(&mut a, KeyCode::Up);
    assert_eq!((a.at(), a.line_str()), (Deleted(5, 0), "f"));
    assert_eq!(a.review_status().unwrap(), "hunk 2/2  viewed 0/5");
    key(&mut a, KeyCode::Char('C'));
    assert_eq!((a.at(), a.line_str()), (File(1), "B"));
    key(&mut a, KeyCode::Up);

    key(&mut a, KeyCode::Up);
    key(&mut a, KeyCode::Char('/'));
    typed(&mut a, "b");
    assert_eq!((a.at(), a.message.as_str()), (Deleted(1, 0), "1/2"));
    key(&mut a, KeyCode::Enter);
    key(&mut a, KeyCode::Char('n'));
    assert_eq!(
        (a.at(), a.message.as_str()),
        (File(1), "2/2"),
        "`/` finds the deleted `b` and the added `B` alike, in the order they are drawn"
    );
    key(&mut a, KeyCode::Char('n'));
    assert_eq!(a.at(), Deleted(1, 0));
    key(&mut a, KeyCode::Esc);

    press(&mut a, KeyCode::Char('c'), KeyModifiers::CONTROL);
    assert_eq!(
        (a.clipboard.take().as_deref(), a.message.as_str()),
        (Some("b\n"), "copied 1 line"),
        "Ctrl+C copies the deleted line"
    );
    press(&mut a, KeyCode::Down, KeyModifiers::SHIFT);
    press(&mut a, KeyCode::Right, KeyModifiers::SHIFT);
    press(&mut a, KeyCode::Char('c'), KeyModifiers::CONTROL);
    assert_eq!(
        (a.clipboard.take().as_deref(), a.message.as_str()),
        (Some("b\nB"), "copied 2 lines"),
        "a selection from the deleted line into the added one copies both"
    );

    let file = a.buf.lines.clone();
    key(&mut a, KeyCode::Esc);
    key(&mut a, KeyCode::Up);
    key(&mut a, KeyCode::Enter);
    assert_eq!((a.mode, a.message.as_str()), (Mode::Normal, "deleted"));
    key(&mut a, KeyCode::Down);
    key(&mut a, KeyCode::Home);
    key(&mut a, KeyCode::Enter);
    assert_eq!(a.mode, Mode::Edit);
    key(&mut a, KeyCode::Backspace);
    assert_eq!(
        a.message, "deleted",
        "the break the deleted line is drawn after"
    );
    key(&mut a, KeyCode::Up);
    key(&mut a, KeyCode::Char('x'));
    assert_eq!((a.at(), a.message.as_str()), (Deleted(1, 0), "deleted"));
    key(&mut a, KeyCode::Up);
    press(&mut a, KeyCode::Down, KeyModifiers::SHIFT);
    press(&mut a, KeyCode::Down, KeyModifiers::SHIFT);
    assert_eq!(a.at(), File(1));
    key(&mut a, KeyCode::Backspace);
    assert_eq!(a.message, "deleted", "a selection from `a` over `b`");
    assert_eq!(a.buf.lines, file, "nothing edits a deleted line");
    key(&mut a, KeyCode::End);
    key(&mut a, KeyCode::Char('!'));
    assert_eq!(
        a.buf.lines[1], "B!",
        "the file's own lines are edited as ever"
    );
    key(&mut a, KeyCode::Esc);
    press(&mut a, KeyCode::Char('z'), KeyModifiers::CONTROL);

    key(&mut a, KeyCode::Up);
    key(&mut a, KeyCode::Char('d'));
    assert_eq!(
        (a.at(), a.message.as_str()),
        (Deleted(1, 0), "no definition for b"),
        "`d` reads the word on a deleted line: nothing declares `b`"
    );

    walk_into(&mut a, "tail");
    a.jump_to(&dir.join("tail"), 1);
    key(&mut a, KeyCode::Char('c'));
    assert_eq!(
        (a.at(), a.line_str()),
        (Deleted(1, 0), "t2"),
        "the lines deleted at the end of a file are lines too"
    );
    press(&mut a, KeyCode::End, KeyModifiers::CONTROL);
    assert_eq!(a.line_str(), "t3");
    key(&mut a, KeyCode::Char('C'));
    assert_eq!((a.at(), a.line_str()), (Deleted(1, 0), "t2"));
    key(&mut a, KeyCode::Char('C'));
    assert_eq!((at(&a), a.at()), ((dir.join("new"), 0), File(0)));
    key(&mut a, KeyCode::Char('c'));
    assert_eq!((a.line_str(), a.at()), ("t2", Deleted(1, 0)));
    drop(std::fs::remove_dir_all(dir));
}

#[test]
fn a_deleted_line_is_refused_and_returned_to_every_way() {
    use TextLine::{Deleted, File};
    let (dir, mut a) = review_app("onetext-ways");
    use_roots(&mut a, Kind::Rust, &[]);
    let key = |a: &mut App, c| press(a, c, KeyModifiers::NONE);
    let shift = |a: &mut App, c| press(a, c, KeyModifiers::SHIFT);
    a.jump_to(&dir.join("src/a.rs"), 1);
    shift(&mut a, KeyCode::Right);
    press(&mut a, KeyCode::Char('c'), KeyModifiers::CONTROL);
    assert_eq!(a.clipboard.take().as_deref(), Some("a"));
    key(&mut a, KeyCode::Enter);
    key(&mut a, KeyCode::Char('z'));
    assert_eq!(a.buf.lines[0], "z");
    press(&mut a, KeyCode::Char('z'), KeyModifiers::CONTROL);
    key(&mut a, KeyCode::Esc);

    let file = a.buf.lines.clone();
    a.jump_to(&dir.join("src/a.rs"), 1);
    shift(&mut a, KeyCode::Down);
    shift(&mut a, KeyCode::Down);
    key(&mut a, KeyCode::Enter);
    a.paste("zz");
    assert_eq!(
        (a.message.as_str(), &a.buf.lines),
        ("deleted", &file),
        "a paste over a selection that holds the deleted `b` is refused"
    );
    key(&mut a, KeyCode::Esc);
    key(&mut a, KeyCode::Esc);

    a.jump_to(&dir.join("src/a.rs"), 2);
    key(&mut a, KeyCode::Up);
    assert_eq!(a.at(), Deleted(1, 0));
    key(&mut a, KeyCode::Char('u'));
    let p = a.picker.as_mut().expect("the uses of b");
    p.settle();
    let rows: Vec<String> = p.window(9).0.iter().map(|r| r.item.label.clone()).collect();
    assert_eq!(
        rows,
        ["src/a.rs:2: b"],
        "`u` reads the word on a deleted line: `b` is only there"
    );
    key(&mut a, KeyCode::Esc);
    key(&mut a, KeyCode::Char('d'));
    assert_eq!(
        (a.message.as_str(), a.picker.is_none()),
        ("no definition for b", true),
        "`d` reads the word on a deleted line"
    );

    key(&mut a, KeyCode::Char('/'));
    typed(&mut a, "d");
    assert_ne!(a.at(), Deleted(1, 0));
    key(&mut a, KeyCode::Esc);
    assert_eq!(
        a.at(),
        Deleted(1, 0),
        "Esc from `/` puts the cursor back on the deleted line it started from"
    );

    a.jump_to(&dir.join("tail"), 1);
    key(&mut a, KeyCode::Char('/'));
    typed(&mut a, "t");
    key(&mut a, KeyCode::Enter);
    assert_eq!((a.at(), a.message.as_str()), (File(0), "1/3"));
    key(&mut a, KeyCode::Char('N'));
    assert_eq!(
        (a.at(), a.message.as_str()),
        (Deleted(1, 1), "3/3"),
        "`N` goes back over the end of the file onto the lines deleted there"
    );
    key(&mut a, KeyCode::Char('N'));
    assert_eq!((a.at(), a.message.as_str()), (Deleted(1, 0), "2/3"));
    key(&mut a, KeyCode::Esc);

    key(&mut a, KeyCode::Down);
    assert_eq!(a.line_str(), "t3");
    std::fs::write(dir.join("tail"), "t1\nA\nB\n").unwrap();
    assert!(a.reload(false));
    assert_eq!(
        (a.at(), a.line_str()),
        (Deleted(1, 1), "t3"),
        "lines appended under a deletion: git keys it above the first new line, and the cursor \
         stays on the deleted line it was reading"
    );
    drop(std::fs::remove_dir_all(dir));
}

#[test]
fn a_generated_file_is_one_stop_until_enter_loads_its_diff() {
    let (dir, mut a) = review_app_with_lock("reviewfold");
    let lock = dir.join("poetry.lock");
    let key = |a: &mut App, code| press(a, code, KeyModifiers::NONE);
    assert_eq!(
        panel_rows(&a),
        [
            "M src/a.rs",
            "M crlf.txt",
            "D gone",
            "A new",
            "M poetry.lock",
            "M tail"
        ]
    );
    assert_eq!(at(&a).0, dir.join("new"));
    key(&mut a, KeyCode::Char('c'));
    assert_eq!(at(&a).0, lock);
    assert!(a.folded_here().is_some());
    assert_eq!(a.review_status().unwrap(), "folded  viewed 1/6");
    key(&mut a, KeyCode::Char('c'));
    assert_eq!(at(&a).0, dir.join("tail"), "one stop, then the next file");
    assert!(a.viewed.contains_key(Path::new("poetry.lock")));
    key(&mut a, KeyCode::Char('C'));
    assert_eq!(at(&a).0, lock, "`C` comes back to the fold");
    assert!(a.folded_here().is_some());
    key(&mut a, KeyCode::Char('C'));
    assert_eq!(at(&a).0, dir.join("new"), "`C` goes on from the fold too");
    key(&mut a, KeyCode::Char('c'));
    assert_eq!(
        at(&a).0,
        dir.join("tail"),
        "`c` passes over the fold ticked when `c` left it (#824)"
    );
    key(&mut a, KeyCode::Char('C'));
    let folded_at = at(&a);
    assert_eq!(folded_at.0, lock);
    for code in [
        KeyCode::Down,
        KeyCode::PageDown,
        KeyCode::Char('v'),
        KeyCode::Char('d'),
    ] {
        key(&mut a, code);
    }
    press(&mut a, KeyCode::Char('c'), KeyModifiers::CONTROL);
    assert_eq!(
        at(&a),
        folded_at,
        "the keys that read the text wait for the diff"
    );
    assert_eq!(a.mode, Mode::Normal);
    assert!(a.selection().is_none());
    assert_eq!(
        a.message, "",
        "no definition looked up, no hidden line copied"
    );
    key(&mut a, KeyCode::Tab);
    a.tree.reveal(Path::new("tail"));
    key(&mut a, KeyCode::Enter);
    assert_eq!(
        at(&a).0,
        dir.join("tail"),
        "Enter in the panel opens its row"
    );
    key(&mut a, KeyCode::Char('C'));
    assert!(a.folded_here().is_some(), "the panel's Enter loads no diff");
    key(&mut a, KeyCode::Enter);
    assert!(a.folded_here().is_none());
    assert_eq!(
        a.mode,
        Mode::Normal,
        "Enter loads the diff, it does not edit"
    );
    assert_eq!(at(&a), (lock.clone(), 1));
    assert_eq!(a.review_status().unwrap(), "hunk 1/3  viewed 2/6");
    key(&mut a, KeyCode::Char('c'));
    assert_eq!(at(&a), (lock.clone(), 4));
    let mut again = review_start(&dir, None);
    again.jump_to(&lock, 1);
    assert!(
        again.folded_here().is_none(),
        "loaded stays loaded when the branch is reviewed again"
    );
    drop(std::fs::remove_dir_all(dir));
}

#[test]
fn a_fold_keeps_a_jumps_line_and_never_covers_text_in_sight() {
    let (dir, _) = review_app("reviewfold2");
    let git = |args: &[&str]| {
        let mut cmd = std::process::Command::new("git");
        let out = cmd.arg("-C").arg(&dir).args(args).output().unwrap();
        assert!(out.status.success(), "git {args:?}");
    };
    let lines: String = (0..9).map(|i| format!("l{i}\n")).collect();
    git(&["switch", "-q", "main"]);
    std::fs::write(dir.join("poetry.lock"), &lines).unwrap();
    std::fs::write(dir.join("Cargo.lock"), &lines).unwrap();
    std::fs::write(dir.join("uv.lock"), &lines).unwrap();
    git(&["add", "-A"]);
    git(&["commit", "-q", "-m", "locks"]);
    git(&["switch", "-q", "feature"]);
    git(&["merge", "-q", "main", "-m", "merge"]);
    let bumped = lines.replace("l1", "L1").replace("l7", "L7");
    std::fs::write(dir.join("poetry.lock"), bumped).unwrap();
    git(&["mv", "uv.lock", "src/uv.lock"]);
    git(&["commit", "-qam", "bump"]);
    let mut a = review_start(&dir, None);
    let lock = dir.join("poetry.lock");
    a.jump_to(&lock, 6);
    assert!(a.folded_here().is_some());
    press(&mut a, KeyCode::Enter, KeyModifiers::NONE);
    assert!(a.folded_here().is_none());
    assert_eq!(at(&a), (lock, 5), "the jump's line, not the first hunk");
    a.jump_to(&dir.join("src/uv.lock"), 1);
    let r = a.review.as_ref().unwrap();
    assert!(
        r.file(Path::new("src/uv.lock"))
            .is_some_and(|f| f.generated)
    );
    assert!(
        a.folded_here().is_none(),
        "a renamed lock file has nothing to fold"
    );
    a.jump_to(&dir.join("Cargo.lock"), 1);
    press(&mut a, KeyCode::Enter, KeyModifiers::NONE);
    assert_eq!(a.mode, Mode::Edit);
    typed(&mut a, "x");
    press(&mut a, KeyCode::Char('s'), KeyModifiers::CONTROL);
    let fresh = a.review.as_ref().unwrap().refresh(&dir).unwrap();
    assert!(
        fresh
            .file(Path::new("Cargo.lock"))
            .is_some_and(|f| f.generated)
    );
    a.review_refreshed(fresh);
    assert!(
        a.folded_here().is_none(),
        "a file edited in sight stays shown when a refresh lists it as generated"
    );
    press(&mut a, KeyCode::Esc, KeyModifiers::NONE);
    assert!(a.folded_here().is_none(), "still in sight after the edit");
    drop(std::fs::remove_dir_all(dir));
}

#[test]
fn review_stops_on_every_empty_file_and_walks_past_a_binary_one() {
    let png: &[u8] = b"\x89PNG\0\0";
    let extra: &[(&str, &[u8])] = &[("e", b""), ("z.png", png), ("zy", b""), ("zz", b"")];
    let (dir, mut a) = review_app_with("reviewempty", extra);
    let order = |a: &App| -> Vec<_> {
        let r = a.review.as_ref().unwrap();
        r.files.iter().map(|f| f.path.clone()).collect()
    };
    assert_eq!(
        order(&a),
        [
            "src/a.rs", "crlf.txt", "e", "gone", "new", "tail", "z.png", "zy", "zz"
        ]
        .map(PathBuf::from)
    );
    let viewed = |a: &App, p: &str| a.viewed.contains_key(Path::new(p));
    let c = |a: &mut App| press(a, KeyCode::Char('c'), KeyModifiers::NONE);
    c(&mut a);
    c(&mut a);
    assert_eq!(at(&a), (dir.join("zy"), 0));
    assert_eq!(a.message, "skipped 1 file without hunks");
    assert!(viewed(&a, "tail") && !viewed(&a, "zy"));
    c(&mut a);
    assert_eq!(at(&a), (dir.join("zz"), 0));
    assert!(viewed(&a, "zy") && !viewed(&a, "zz"));
    c(&mut a);
    assert_eq!(at(&a), (dir.join("zz"), 0));
    assert_eq!(a.message, "last hunk of the review");
    assert!(viewed(&a, "zz") && !viewed(&a, "z.png"));
    a.jump_to(&dir.join("src/keep.rs"), 1);
    c(&mut a);
    assert_eq!(at(&a), (dir.join("zz"), 0));
    let mut back = vec![];
    while at(&a) != (dir.join("crlf.txt"), 1) {
        press(&mut a, KeyCode::Char('C'), KeyModifiers::NONE);
        back.push(at(&a).0.strip_prefix(&dir).unwrap().to_path_buf());
    }
    assert_eq!(
        back,
        ["zy", "tail", "new", "gone", "e", "crlf.txt"].map(PathBuf::from)
    );

    std::fs::write(dir.join("src/__init__.py"), "").unwrap();
    let mut a = review_start(&dir, None);
    a.buf = Buffer::empty();
    a.start_review(git::Review::open(&dir, None, None).unwrap());
    assert_eq!(order(&a)[0], Path::new("src/__init__.py"));
    assert_eq!(at(&a), (dir.join("src/__init__.py"), 0));
}

fn branch_repo(tag: &str, base: &[(&str, &str)], work: &[&[&str]]) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("merl-{tag}-{}", std::process::id()));
    drop(std::fs::remove_dir_all(&dir));
    let git = |args: &[&str]| {
        let mut cmd = std::process::Command::new("git");
        let out = cmd.arg("-C").arg(&dir).args(args).output().unwrap();
        assert!(out.status.success(), "git {args:?}");
    };
    for (name, text) in base {
        let path = dir.join(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
    git(&["init", "-q", "-b", "main"]);
    git(&["config", "user.email", "t@t"]);
    git(&["config", "user.name", "t"]);
    git(&["add", "."]);
    git(&["commit", "-q", "-m", "base"]);
    git(&["switch", "-q", "-c", "feature"]);
    for args in work {
        git(args);
    }
    git(&["commit", "-qam", "work"]);
    dir
}

fn started_as_main_starts(dir: &Path) -> App {
    let r = git::Review::open(dir, None, None).unwrap();
    let buf = (r.first_file(dir, false)).map_or_else(Buffer::empty, |p| Buffer::load(&p).unwrap());
    let paths: Vec<PathBuf> = r.files.iter().map(|f| f.path.clone()).collect();
    let (_, files) = crate::tree::build(dir, false);
    let mut a = App::new(
        dir.to_path_buf(),
        crate::tree::from_listing(&paths),
        files,
        buf,
        None,
    );
    a.start_review(r);
    a
}

#[test]
fn a_review_whose_first_file_is_deleted_opens_on_it() {
    let base = [("a/empty", ""), ("a/gone.py", "g\n"), ("b.py", "x\n")];
    for (gone, note) in [
        ("a/empty", Some("empty file, deleted")),
        ("a/gone.py", None),
    ] {
        let dir = branch_repo("reviewfirstgone", &base, &[&["rm", "-q", gone]]);
        std::fs::write(dir.join("b.py"), "y\n").unwrap();
        let mut a = started_as_main_starts(&dir);
        assert_eq!(at(&a), (dir.join(gone), 0));
        assert_eq!(a.buf.readonly, Some("deleted in this branch"));
        assert_eq!(a.empty_note().as_deref(), note);
        press(&mut a, KeyCode::Char('c'), KeyModifiers::NONE);
        assert_eq!(at(&a), (dir.join("b.py"), 0));
        drop(std::fs::remove_dir_all(dir));
    }
}

#[test]
fn a_deleted_matlab_m_of_the_review_is_matlab() {
    let base = [("a.m", "% setup\nglobal count;\n"), ("b.py", "x\n")];
    let dir = branch_repo("reviewgonem", &base, &[&["rm", "-q", "a.m"]]);
    std::fs::write(dir.join("b.py"), "y\n").unwrap();
    let a = started_as_main_starts(&dir);
    assert_eq!(at(&a), (dir.join("a.m"), 0));
    assert_eq!(a.kind(), None);
    assert_eq!(a.kind_at(Path::new("a.m")), None);
    drop(std::fs::remove_dir_all(dir));
}

#[test]
fn an_empty_file_of_the_review_shows_its_note_until_it_has_text() {
    let base = [("a.py", "x\n"), ("old", ""), ("keep.py", "k\n")];
    let moves: &[&[&str]] = &[&["mv", "old", "new"], &["mv", "keep.py", "kept.py"]];
    let dir = branch_repo("reviewnote", &base, moves);
    std::fs::write(dir.join("a.py"), "y\n").unwrap();
    std::fs::write(dir.join("e"), "").unwrap();
    let mut a = started_as_main_starts(&dir);
    assert_eq!(a.empty_note(), None);
    let note = |a: &mut App, file: &str| {
        a.jump_to(&dir.join(file), 1);
        a.empty_note()
    };
    assert_eq!(note(&mut a, "new").unwrap(), "empty file, renamed from old");
    assert_eq!(note(&mut a, "kept.py"), None);
    assert_eq!(note(&mut a, "e").unwrap(), "empty file, added");
    press(&mut a, KeyCode::Enter, KeyModifiers::NONE);
    press(&mut a, KeyCode::Char('x'), KeyModifiers::NONE);
    assert_eq!(a.buf.lines, ["x"]);
    assert_eq!(a.empty_note(), None);

    let (plain_dir, mut plain) = project_app("emptynote", &[("blank", "")]);
    plain.jump_to(&plain_dir.join("blank"), 1);
    assert_eq!(plain.empty_note(), None);
    drop(std::fs::remove_dir_all(plain_dir));
    drop(std::fs::remove_dir_all(dir));
}

#[test]
fn a_file_renamed_without_changes_hides_its_text_and_takes_only_the_keys_that_leave_it() {
    let moved = "def f():\n    return 1\n\n\ndef g():\n    return 2\n\n\ndef h():\n    return 3\n";
    let base = [
        ("a.py", "x\n"),
        ("text.py", "def t():\n    pass\n"),
        ("c.py", moved),
        ("old", ""),
    ];
    let work: &[&[&str]] = &[
        &["mv", "text.py", "words.py"],
        &["mv", "c.py", "d.py"],
        &["mv", "old", "new"],
    ];
    let dir = branch_repo("reviewrename", &base, work);
    std::fs::write(dir.join("a.py"), "y\n").unwrap();
    std::fs::write(
        dir.join("d.py"),
        format!("{moved}\n\ndef i():\n    return 4\n"),
    )
    .unwrap();
    let mut a = started_as_main_starts(&dir);
    let open = |a: &mut App, file: &str| {
        a.jump_to(&dir.join(file), 1);
        a.renamed_here()
            .map(|(o, n)| (o.to_path_buf(), n.to_path_buf()))
    };
    assert_eq!(open(&mut a, "d.py"), None);
    assert_eq!(open(&mut a, "new"), None);
    assert_eq!(a.empty_note().unwrap(), "empty file, renamed from old");
    let words = Some((PathBuf::from("text.py"), PathBuf::from("words.py")));
    assert_eq!(open(&mut a, "new"), None);
    press(&mut a, KeyCode::Char('c'), KeyModifiers::NONE);
    let shown = a
        .renamed_here()
        .map(|(o, n)| (o.to_path_buf(), n.to_path_buf()));
    assert_eq!(shown, words);
    assert_eq!(a.review_status().unwrap(), "hunk 0/0  viewed 1/4");
    for code in [
        KeyCode::Down,
        KeyCode::Enter,
        KeyCode::Char('x'),
        KeyCode::Char('d'),
    ] {
        press(&mut a, code, KeyModifiers::NONE);
    }
    press(&mut a, KeyCode::Char('c'), KeyModifiers::CONTROL);
    assert_eq!(a.clipboard, None);
    assert_eq!((at(&a), a.mode), ((dir.join("words.py"), 0), Mode::Normal));
    assert_eq!(a.buf.lines, ["def t():", "    pass"]);
    press(&mut a, KeyCode::Char('C'), KeyModifiers::NONE);
    assert_ne!(at(&a).0, dir.join("words.py"));
    assert_eq!(a.renamed_here(), None);
    a.jump_to(&dir.join("d.py"), 1);
    press(&mut a, KeyCode::Enter, KeyModifiers::NONE);
    std::fs::write(dir.join("d.py"), moved).unwrap();
    a.review_refreshed(git::Review::open(&dir, None, None).unwrap());
    assert!(
        !a.review
            .as_ref()
            .unwrap()
            .file(Path::new("d.py"))
            .unwrap()
            .has_hunks()
    );
    assert_eq!((a.mode, a.renamed_here()), (Mode::Edit, None));
    drop(std::fs::remove_dir_all(dir));
}

#[test]
fn only_a_file_renamed_with_changes_is_headed_by_its_old_path() {
    let moved = "def f():\n    return 1\n\n\ndef g():\n    return 2\n";
    let base = [
        ("a.py", "x\n"),
        ("text.py", "def t():\n    pass\n"),
        ("c.py", moved),
    ];
    let work: &[&[&str]] = &[&["mv", "text.py", "words.py"], &["mv", "c.py", "d.py"]];
    let dir = branch_repo("renameband", &base, work);
    std::fs::write(dir.join("a.py"), "y\n").unwrap();
    std::fs::write(
        dir.join("d.py"),
        format!("{moved}\n\ndef h():\n    return 3\n"),
    )
    .unwrap();
    let mut a = started_as_main_starts(&dir);
    let band = |a: &mut App, file: &str| {
        a.jump_to(&dir.join(file), 1);
        a.renamed_with_changes()
            .map(|(o, n)| (o.to_path_buf(), n.to_path_buf()))
    };
    let d = Some((PathBuf::from("c.py"), PathBuf::from("d.py")));
    assert_eq!(band(&mut a, "d.py"), d);
    assert_eq!(band(&mut a, "words.py"), None);
    assert_eq!(band(&mut a, "a.py"), None);
    drop(std::fs::remove_dir_all(dir));
}

#[test]
fn a_jump_into_a_file_renamed_without_changes_shows_its_code_and_the_walk_still_stops_on_the_rename()
 {
    let base = [("a.py", "x\n"), ("text.py", "def t():\n    pass\n")];
    let dir = branch_repo("jumprename", &base, &[&["mv", "text.py", "words.py"]]);
    std::fs::write(dir.join("a.py"), "from words import t\n\nt()\n").unwrap();
    let mut a = started_as_main_starts(&dir);
    a.jump_to(&dir.join("a.py"), 3);
    press(&mut a, KeyCode::Char('d'), KeyModifiers::NONE);
    assert_eq!(
        (at(&a), a.renamed_here()),
        ((dir.join("words.py"), 0), None)
    );
    assert_eq!(a.buf.lines, ["def t():", "    pass"]);
    a.jump_to(&dir.join("a.py"), 1);
    while at(&a).0 == dir.join("a.py") {
        press(&mut a, KeyCode::Char('c'), KeyModifiers::NONE);
    }
    let shown = a
        .renamed_here()
        .map(|(o, n)| (o.to_path_buf(), n.to_path_buf()));
    let words = (PathBuf::from("text.py"), PathBuf::from("words.py"));
    assert_eq!(shown, Some(words));
    drop(std::fs::remove_dir_all(dir));
}

#[test]
fn a_review_started_on_a_line_stays_on_it() {
    let (dir, _) = review_app("review-at-line");
    let review = git::Review::open(&dir, None, None).unwrap();
    let (tree, files) = crate::tree::build(&dir, false);
    let buf = Buffer::load(&dir.join("src/a.rs")).unwrap();
    let mut a = App::new(dir.clone(), tree, files, buf, Some((4, 1)));
    a.start_review(review);
    assert_eq!(a.line, 3);
    drop(std::fs::remove_dir_all(dir));
}

#[test]
fn a_review_says_the_unread_marks_over_the_pushed_branch_over_the_skipped_files() {
    let png: &[u8] = b"\x89PNG\0\0";
    let (dir, _) = review_app_with("review-says", &[("src/0.png", png)]);
    let start = |dir: &Path| {
        let mut review = git::Review::open(dir, None, None).unwrap();
        assert_eq!(review.files[0].path, Path::new("src/0.png"));
        review.note = Some("behind origin/feature".into());
        let (tree, files) = crate::tree::build(dir, false);
        let mut a = App::new(dir.to_path_buf(), tree, files, Buffer::empty(), None);
        a.start_review(review);
        a.message
    };
    assert_eq!(start(&dir), "behind origin/feature");
    std::fs::create_dir_all(dir.join(".git/merl/viewed")).unwrap();
    let said = start(&dir);
    assert!(said.starts_with("viewed marks not read: "), "{said}");
    drop(std::fs::remove_dir_all(dir));
}

#[test]
fn a_file_the_branch_deleted_is_viewed_with_the_hash_zero() {
    let (dir, mut a) = review_app("viewed-gone");
    a.jump_to(&dir.join("gone"), 1);
    press(&mut a, KeyCode::Char('m'), KeyModifiers::NONE);
    assert_eq!(a.viewed.get(Path::new("gone")), Some(&0));
    drop(std::fs::remove_dir_all(dir));
}

#[test]
fn a_mark_the_listing_dropped_is_hidden_though_the_file_is_as_viewed() {
    let (dir, mut a) = review_app("viewed-unlisted");
    a.jump_to(&dir.join("tail"), 1);
    press(&mut a, KeyCode::Char('m'), KeyModifiers::NONE);
    let mut fresh = a.review.clone().unwrap();
    fresh.files.retain(|f| f.path != Path::new("tail"));
    a.review_refreshed(fresh);
    assert_eq!(
        marks(&a),
        (vec![], vec![PathBuf::from("tail")]),
        "kept for when the listing has it again"
    );
    drop(std::fs::remove_dir_all(dir));
}

#[test]
fn an_unfolded_file_stays_unfolded_whatever_is_written_into_it() {
    let (dir, mut a) = review_app_with_lock("unfolded-written");
    press(&mut a, KeyCode::Char('c'), KeyModifiers::NONE);
    assert!(a.folded_here().is_some());
    press(&mut a, KeyCode::Enter, KeyModifiers::NONE);
    assert!(a.folded_here().is_none());
    std::fs::write(dir.join("poetry.lock"), lock_lines(&[0, 1, 4, 7])).unwrap();
    let mut a = review_start(&dir, None);
    a.jump_to(&dir.join("poetry.lock"), 1);
    assert!(a.folded_here().is_none());
    drop(std::fs::remove_dir_all(dir));
}

#[test]
fn cutting_a_line_above_a_changed_pair_draws_before_the_diff_catches_up() {
    use ratatui::{Terminal, backend::TestBackend};
    let (dir, mut a) = review_app("cut-pair");
    a.jump_to(&dir.join("src/a.rs"), 3);
    let theme = crate::theme::load(crate::theme::DEFAULT).unwrap();
    let mut t = Terminal::new(TestBackend::new(70, 16)).unwrap();
    t.draw(|f| crate::ui::draw(f, &mut a, &theme)).unwrap();
    press(&mut a, KeyCode::Enter, KeyModifiers::NONE);
    press(&mut a, KeyCode::Char('x'), KeyModifiers::CONTROL);
    t.draw(|f| crate::ui::draw(f, &mut a, &theme)).unwrap();
    assert_eq!(a.buf.lines.len(), 5);
    drop(std::fs::remove_dir_all(dir));
}

fn walk_into(a: &mut App, rel: &str) {
    a.focus = Focus::Tree;
    a.tree.reveal(Path::new(rel));
    press(a, KeyCode::Enter, KeyModifiers::NONE);
    a.focus = Focus::Code;
}

#[test]
fn c_in_a_hunk_taller_than_the_screen_stands_on_its_first_row_not_drawn_yet() {
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;
    let tall: String = (0..60).map(|i| format!("t{i}\n")).collect();
    let (dir, mut a) = review_app_with("tallhunk", &[("big", tall.as_bytes())]);
    a.show_tree = false;
    let theme = crate::theme::load(crate::theme::DEFAULT).unwrap();
    let mut t = Terminal::new(TestBackend::new(40, 22)).unwrap();
    let mut c = |a: &mut App, code: KeyCode, m: KeyModifiers| {
        press(a, code, m);
        t.draw(|f| crate::ui::draw(f, a, &theme)).unwrap();
        (
            a.buf.path.clone().unwrap(),
            a.line,
            a.top_line,
            a.bottom_line(),
        )
    };
    let tall = dir.join("big");
    let mut now = c(&mut a, KeyCode::Char('C'), KeyModifiers::NONE);
    for _ in 0..9 {
        if now.0 == tall {
            break;
        }
        now = c(&mut a, KeyCode::Char('C'), KeyModifiers::NONE);
    }
    assert_eq!(
        (&now.0, now.1),
        (&tall, 0),
        "the hunk's first row, as before"
    );
    let first_screen = now.3;
    now = c(&mut a, KeyCode::Char('c'), KeyModifiers::NONE);
    assert_eq!(
        (&now.0, now.1),
        (&tall, first_screen + 1),
        "the first row the screen did not draw"
    );
    now = c(&mut a, KeyCode::Char('d'), KeyModifiers::CONTROL);
    let scrolled_to = now.3;
    now = c(&mut a, KeyCode::Char('c'), KeyModifiers::NONE);
    assert_eq!(now.1, scrolled_to + 1, "rows Ctrl+D drew count as seen");
    let mut stops = vec![now.1];
    for _ in 0..9 {
        if now.0 != tall {
            break;
        }
        now = c(&mut a, KeyCode::Char('c'), KeyModifiers::NONE);
        stops.push(now.1);
    }
    assert!(
        (0..60).all(|l| a.seen[Path::new("big")].contains_key(&TextLine::File(l))),
        "every row of the hunk was drawn before c left it: {stops:?}"
    );
    assert_eq!(
        now.0,
        dir.join("crlf.txt"),
        "then on to the next file, as before"
    );
    drop(std::fs::remove_dir_all(dir));
}

#[test]
fn c_walks_the_deleted_rows_of_a_tall_replaced_block_and_a_tall_deleted_file() {
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;
    let dir = std::env::temp_dir().join(format!("merl-tallgone-{}", std::process::id()));
    drop(std::fs::remove_dir_all(&dir));
    std::fs::create_dir_all(&dir).unwrap();
    let git = |args: &[&str]| {
        let out = std::process::Command::new("git")
            .arg("-C")
            .arg(&dir)
            .args(args)
            .output()
            .unwrap();
        assert!(out.status.success(), "git {args:?}");
    };
    let lines =
        |p: &str, r: std::ops::Range<usize>| r.map(|i| format!("{p}{i}\n")).collect::<String>();
    git(&["init", "-q", "-b", "main"]);
    git(&["config", "user.email", "t@t"]);
    git(&["config", "user.name", "t"]);
    std::fs::write(dir.join("big"), lines("b", 0..100)).unwrap();
    std::fs::write(dir.join("gone"), lines("g", 0..80)).unwrap();
    git(&["add", "."]);
    git(&["commit", "-q", "-m", "base"]);
    git(&["switch", "-q", "-c", "feature"]);
    let replaced = lines("b", 0..40) + &lines("new", 40..70) + &lines("b", 70..100);
    std::fs::write(dir.join("big"), &replaced).unwrap();
    std::fs::remove_file(dir.join("gone")).unwrap();
    std::fs::write(dir.join("new"), "n\n").unwrap();
    git(&["add", "-A"]);
    git(&["commit", "-q", "-m", "work"]);
    let mut a = review_start(&dir, None);
    a.show_tree = false;
    a.jump_to(&dir.join("big"), 1);
    let theme = crate::theme::load(crate::theme::DEFAULT).unwrap();
    let mut t = Terminal::new(TestBackend::new(40, 22)).unwrap();
    let mut c = |a: &mut App| {
        press(a, KeyCode::Char('c'), KeyModifiers::NONE);
        t.draw(|f| crate::ui::draw(f, a, &theme)).unwrap();
        (a.buf.path.clone().unwrap(), a.at())
    };
    let mut stops = vec![c(&mut a)];
    for _ in 0..12 {
        if stops.last().unwrap().0 != dir.join("big") {
            break;
        }
        stops.push(c(&mut a));
    }
    let in_big: Vec<_> = stops
        .iter()
        .filter(|s| s.0 == dir.join("big"))
        .map(|s| s.1)
        .collect();
    assert_eq!(
        in_big[0],
        TextLine::File(40),
        "the replaced block's first added line, as before"
    );
    assert!(
        in_big.contains(&TextLine::Deleted(40, 0)),
        "c goes up to the deleted rows centring the first added line left off the screen: {in_big:?}"
    );
    assert!(
        in_big.len() > 3 && stops.iter().any(|s| s.0 == dir.join("gone")),
        "then down the added rows, and on to the deleted file: {stops:?}"
    );
    let mut in_gone = vec![stops.last().unwrap().1];
    for _ in 0..9 {
        let (path, at) = c(&mut a);
        if path != dir.join("gone") {
            break;
        }
        in_gone.push(at);
    }
    assert!(
        in_gone.len() > 2 && in_gone.windows(2).all(|w| w[0] < w[1]),
        "an 80-line deleted file is walked down, not left after one screen: {in_gone:?}"
    );
    a.jump_to(&dir.join("big"), 1);
    std::fs::write(dir.join("big"), replaced.replace("new45\n", "newer45\n")).unwrap();
    assert!(a.reload(false));
    assert!(
        !a.seen.contains_key(Path::new("big")),
        "a file changed on disk is read again"
    );
    drop(std::fs::remove_dir_all(dir));
}

fn feature_repo(tag: &str, base: &[(&str, String)], feature: &[(&str, String)]) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("merl-{tag}-{}", std::process::id()));
    drop(std::fs::remove_dir_all(&dir));
    std::fs::create_dir_all(&dir).unwrap();
    let git = |args: &[&str]| {
        let out = std::process::Command::new("git")
            .arg("-C")
            .arg(&dir)
            .args(args)
            .output()
            .unwrap();
        assert!(out.status.success(), "git {args:?}");
    };
    git(&["init", "-q", "-b", "main"]);
    git(&["config", "user.email", "t@t"]);
    git(&["config", "user.name", "t"]);
    for (name, text) in base {
        std::fs::write(dir.join(name), text).unwrap();
    }
    git(&["add", "."]);
    git(&["commit", "-q", "-m", "base"]);
    git(&["switch", "-q", "-c", "feature"]);
    for (name, text) in feature {
        std::fs::write(dir.join(name), text).unwrap();
    }
    std::fs::write(dir.join("new"), "n\n").unwrap();
    git(&["add", "-A"]);
    git(&["commit", "-q", "-m", "work"]);
    dir
}

fn numbered(p: &str, r: std::ops::Range<usize>) -> String {
    r.map(|i| format!("{p}{i}\n")).collect()
}

#[test]
fn c_on_a_change_taller_than_half_the_screen_draws_it_whole() {
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;
    let changed = numbered("b", 0..30)
        + &numbered("added", 0..15)
        + &numbered("b", 30..60)
        + &numbered("new", 0..5)
        + &numbered("b", 72..90)
        + "short\n"
        + &numbered("b", 91..100);
    let dir = feature_repo(
        "halfhunk",
        &[("big", numbered("b", 0..100))],
        &[("big", changed)],
    );
    let mut a = review_start(&dir, None);
    a.show_tree = false;
    a.jump_to(&dir.join("big"), 1);
    let theme = crate::theme::load(crate::theme::DEFAULT).unwrap();
    let mut t = Terminal::new(TestBackend::new(40, 22)).unwrap();
    let mut step = |a: &mut App, key: Option<char>| {
        if let Some(k) = key {
            press(a, KeyCode::Char(k), KeyModifiers::NONE);
        }
        t.draw(|f| crate::ui::draw(f, a, &theme)).unwrap();
        (a.at(), a.top_line, a.top_row, a.bottom_line())
    };
    let whole_added = |a: &App| (TextLine::File(30), 30 + 15 - a.view_h, 0, 44);
    let now = step(&mut a, Some('c'));
    assert_eq!(
        now,
        whole_added(&a),
        "15 added rows on a pane of {}: the last one on the bottom row",
        a.view_h
    );
    let place = |s: (TextLine, usize, usize, usize)| (s.0, s.1, s.2);
    let replaced = (TextLine::File(75), 75, 0);
    assert_eq!(
        place(step(&mut a, Some('c'))),
        replaced,
        "12 deleted rows above the first added line and 5 added below: the top on the first deleted row"
    );
    assert_eq!(
        step(&mut a, Some('c')),
        (TextLine::File(98), 89, 0, 107),
        "a short change is centred, as before"
    );
    assert_eq!(
        place(step(&mut a, Some('C'))),
        replaced,
        "C back lands on it whole too"
    );
    for _ in 0..3 {
        if a.buf.path.as_deref() != Some(&*dir.join("big")) {
            break;
        }
        step(&mut a, Some('c'));
    }
    walk_into(&mut a, "big");
    let now = step(&mut a, None);
    assert_eq!(now, whole_added(&a), "the panel opens the file on it whole");
    find(&mut a, "new0");
    press(&mut a, KeyCode::Enter, KeyModifiers::NONE);
    assert_eq!(
        place(step(&mut a, None)),
        (TextLine::File(75), 75, 2),
        "/ onto a change's first line centres it, as before"
    );
    drop(std::fs::remove_dir_all(dir));
}

#[test]
fn c_steps_through_a_change_the_pinned_declarations_keep_from_fitting() {
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;
    let body = |r: std::ops::Range<usize>| -> String {
        r.map(|i| format!("        x{i} = {i}\n")).collect()
    };
    let head = "class K:\n    def m(self):\n";
    let base = format!("{head}{}", body(0..60));
    let block: String = (0..20).map(|i| format!("        y{i} = {i}\n")).collect();
    let changed = format!("{head}{}{block}{}", body(0..30), body(30..60));
    let dir = feature_repo("pinnedhunk", &[("k.py", base)], &[("k.py", changed)]);
    let mut a = review_start(&dir, None);
    a.show_tree = false;
    a.jump_to(&dir.join("k.py"), 1);
    let theme = crate::theme::load(crate::theme::DEFAULT).unwrap();
    let mut t = Terminal::new(TestBackend::new(40, 22)).unwrap();
    let mut c = |a: &mut App| {
        press(a, KeyCode::Char('c'), KeyModifiers::NONE);
        t.draw(|f| crate::ui::draw(f, a, &theme)).unwrap();
        (a.buf.path.clone().unwrap(), a.line)
    };
    assert_eq!(c(&mut a), (dir.join("k.py"), 32), "the block's first line");
    assert!(
        a.view_h >= 20 && !a.pinned(a.top_line).is_empty(),
        "20 rows fit on the pane of {} only without its pinned rows",
        a.view_h
    );
    let mut stops = Vec::new();
    while c(&mut a).0 == dir.join("k.py") && stops.len() < 9 {
        stops.push(a.line);
    }
    assert!(
        (32..52).all(|l| a.seen[Path::new("k.py")].contains_key(&TextLine::File(l))),
        "every row of the block was drawn before c left it: {stops:?}"
    );
    drop(std::fs::remove_dir_all(dir));
}

fn data_line(name: &str, n: usize) -> String {
    let numbers: Vec<_> = (0..n).map(|i| i.to_string()).collect();
    format!("{name} = [{}]\n", numbers.join(", "))
}

struct Screens {
    term: ratatui::Terminal<ratatui::backend::TestBackend>,
    theme: crate::theme::Theme,
    drawn: Vec<String>,
}

impl Screens {
    fn new(a: &mut App, w: u16, h: u16) -> Self {
        a.show_tree = false;
        let mut screens = Self {
            term: ratatui::Terminal::new(ratatui::backend::TestBackend::new(w, h)).unwrap(),
            theme: crate::theme::load(crate::theme::DEFAULT).unwrap(),
            drawn: Vec::new(),
        };
        screens.draw(a);
        screens
    }

    fn draw(&mut self, a: &mut App) {
        self.term
            .draw(|f| crate::ui::draw(f, a, &self.theme))
            .unwrap();
        let buf = self.term.backend().buffer();
        self.drawn.extend((0..buf.area.height).map(|y| {
            (0..buf.area.width)
                .map(|x| buf[(x, y)].symbol())
                .collect::<String>()
        }));
    }

    fn key(&mut self, a: &mut App, code: KeyCode, m: KeyModifiers) -> (TextLine, usize) {
        press(a, code, m);
        self.draw(a);
        (a.at(), a.col)
    }

    fn c(&mut self, a: &mut App) -> (TextLine, usize) {
        self.key(a, KeyCode::Char('c'), KeyModifiers::NONE)
    }

    fn resize(&mut self, a: &mut App, w: u16, h: u16) {
        self.term.backend_mut().resize(w, h);
        self.draw(a);
    }

    fn rows_never_drawn(&self, a: &App, t: TextLine) -> Vec<String> {
        let text = a.text(t);
        (a.text_rows(text).into_iter())
            .map(|r| text.get(r).unwrap().trim_end().to_owned())
            .filter(|row| !self.drawn.iter().any(|d| d.contains(row.as_str())))
            .collect()
    }
}

fn on_the_first_change_of_big(dir: &Path) -> (App, Screens) {
    let mut a = review_start(dir, None);
    a.jump_to(&dir.join("big"), 1);
    let mut s = Screens::new(&mut a, 80, 24);
    s.c(&mut a);
    (a, s)
}

#[test]
fn c_draws_every_row_of_a_changed_line_taller_than_the_screen() {
    let base = numbered("b", 0..60);
    let long = data_line("data", 1000);
    let with = |line: &str| {
        numbered("b", 0..20) + line + &numbered("b", 21..50) + "changed\n" + &numbered("b", 51..60)
    };
    let next = (TextLine::File(50), 0);
    for (tag, old, new, t) in [
        ("longadded", base, with(&long), TextLine::File(20)),
        (
            "longgone",
            numbered("b", 0..20) + &long + &numbered("b", 21..60),
            with("short\n"),
            TextLine::Deleted(20, 0),
        ),
    ] {
        let dir = feature_repo(tag, &[("big", old)], &[("big", new)]);
        let (mut a, mut s) = on_the_first_change_of_big(&dir);
        let rows = a.text_rows(a.text(t));
        assert!(rows.len() > 2 * a.view_h);
        let mut stops = Vec::new();
        while stops.last() != Some(&next) && stops.len() < 12 {
            stops.push(s.c(&mut a));
        }
        assert_eq!(stops.pop(), Some(next), "{tag}: then the next change");
        assert_eq!(s.rows_never_drawn(&a, t), [""; 0], "{tag}: {stops:?}");
        assert!(
            stops
                .iter()
                .all(|&(at, col)| at == t && rows.iter().any(|r| r.start == col)),
            "{tag}: each stop is a row's first column: {stops:?}"
        );
        assert!(
            stops.windows(2).all(|w| w[0].1 < w[1].1),
            "{tag}: {stops:?}"
        );
        assert_eq!(
            s.key(&mut a, KeyCode::Char('C'), KeyModifiers::NONE),
            (TextLine::File(20), 0),
            "{tag}: C returns to the hunk's start"
        );
        assert_eq!(
            s.c(&mut a),
            next,
            "{tag}: once every row was drawn, c leaves it at once"
        );
        drop(std::fs::remove_dir_all(dir));
    }
}

#[test]
fn c_draws_the_last_line_of_a_tall_change_to_its_last_row() {
    let changed = numbered("b", 0..10)
        + &numbered("new", 10..40)
        + &data_line("tail", 300)
        + &numbered("b", 41..60);
    let dir = feature_repo(
        "talltail",
        &[("big", numbered("b", 0..60))],
        &[("big", changed)],
    );
    let (mut a, mut s) = on_the_first_change_of_big(&dir);
    let mut stops = Vec::new();
    while a.rel_current() == Some("big".into()) && stops.len() < 20 {
        stops.push(s.c(&mut a));
    }
    assert_ne!(a.rel_current(), Some("big".into()), "c did leave the file");
    a.jump_to(&dir.join("big"), 1);
    let tail = s.rows_never_drawn(&a, TextLine::File(40));
    assert_eq!(tail, [""; 0], "{stops:?}");
    drop(std::fs::remove_dir_all(dir));
}

#[test]
fn a_row_read_before_a_resize_or_out_of_order_is_not_walked_again() {
    let changed = numbered("b", 0..20) + &data_line("data", 700) + &numbered("b", 21..60);
    let dir = feature_repo(
        "longresized",
        &[("big", numbered("b", 0..60))],
        &[("big", changed)],
    );
    let t = TextLine::File(20);
    let first_byte_below = |a: &App| {
        let rows = a.text_rows(a.text(t));
        let below = match a.top_line {
            20 => a.top_row + a.view_h,
            top => a.view_h - (20 - top),
        };
        rows[below - a.ghost_rows(20)].start
    };
    for (w, h) in [(50, 24), (110, 24), (80, 12)] {
        let (mut a, mut s) = on_the_first_change_of_big(&dir);
        let read = first_byte_below(&a);
        s.resize(&mut a, w, h);
        let drawn_by_the_resize = first_byte_below(&a);
        let rows = a.text_rows(a.text(t));
        let (at, col) = s.c(&mut a);
        let row = rows.iter().position(|r| r.start == col).unwrap();
        let unread = read.max(drawn_by_the_resize);
        assert!(
            at == t && rows[row].start <= unread && unread < rows[row].end,
            "{w}x{h}: {unread} is the first byte not drawn, c stands on {:?}",
            rows[row]
        );
    }
    let (mut a, mut s) = on_the_first_change_of_big(&dir);
    let below = first_byte_below(&a);
    s.key(&mut a, KeyCode::End, KeyModifiers::NONE);
    let end = s.key(&mut a, KeyCode::End, KeyModifiers::NONE);
    assert_eq!((end, a.top_line), ((t, a.text(t).len()), 20));
    let drawn_by_end = a.text_rows(a.text(t))[a.top_row - a.ghost_rows(20)].start;
    let mut stops = Vec::new();
    while a.rel_current() == Some("big".into()) && stops.len() < 12 {
        stops.push(s.c(&mut a));
    }
    assert_ne!(a.rel_current(), Some("big".into()), "c did leave the file");
    stops.pop();
    assert_eq!(stops[0], (t, below), "the first row End passed over");
    assert!(
        stops.iter().all(|&(at, col)| at == t && col < drawn_by_end),
        "End drew the rows from {drawn_by_end}: {stops:?}"
    );
    drop(std::fs::remove_dir_all(dir));
}

#[test]
fn c_leaves_a_wrapped_line_that_fits_the_screen_at_once() {
    let line = data_line("data", 100);
    let changed =
        numbered("b", 0..20) + &line + &numbered("b", 21..50) + "x\n" + &numbered("b", 51..60);
    let dir = feature_repo(
        "wrappedfits",
        &[("big", numbered("b", 0..60))],
        &[("big", changed)],
    );
    let (mut a, mut s) = on_the_first_change_of_big(&dir);
    assert!(a.text_rows(&line).len() > 5);
    assert_eq!((a.at(), a.col), (TextLine::File(20), 0));
    assert_eq!(s.c(&mut a), (TextLine::File(50), 0));
    drop(std::fs::remove_dir_all(dir));
}

#[test]
fn turning_wrap_on_after_an_unwrapped_draw_still_walks_the_unseen_rows() {
    let changed = numbered("b", 0..20) + &data_line("data", 700) + &numbered("b", 21..60);
    let dir = feature_repo(
        "nowrapwalk",
        &[
            ("big.csv", numbered("b", 0..60)),
            ("short.csv", numbered("s", 0..30)),
        ],
        &[
            ("big.csv", changed),
            (
                "short.csv",
                numbered("s", 0..10)
                    + "a,b,c,d,e,f,g,h,i,j,k,l,m,n,o,p,q,r,s,t,u,v,w,x\n"
                    + &numbered("s", 11..30),
            ),
        ],
    );
    let mut a = review_start(&dir, None);
    a.jump_to(&dir.join("big.csv"), 1);
    let mut s = Screens::new(&mut a, 80, 24);
    s.c(&mut a);
    assert!(a.nowrap());
    s.key(&mut a, KeyCode::Char('w'), KeyModifiers::NONE);
    assert!(!a.nowrap());
    let mut stops = Vec::new();
    while a.rel_current() == Some("big.csv".into()) && stops.len() < 12 {
        stops.push(s.c(&mut a));
    }
    assert_ne!(a.rel_current(), Some("big.csv".into()));
    assert!(
        stops.len() > 2,
        "c walked the wrapped rows before leaving: {stops:?}"
    );
    a.jump_to(&dir.join("big.csv"), 1);
    assert_eq!(
        s.rows_never_drawn(&a, TextLine::File(20)),
        [""; 0],
        "{stops:?}"
    );

    let mut s = Screens::new(&mut a, 100, 24);
    a.jump_to(&dir.join("short.csv"), 1);
    a.remember_hunk();
    s.draw(&mut a);
    s.c(&mut a);
    assert_eq!(a.rel_current(), Some("short.csv".into()));
    assert!(a.nowrap());
    press(&mut a, KeyCode::Char('w'), KeyModifiers::NONE);
    assert!(!a.nowrap());
    (a.top_line, a.top_row, a.center) = (10, 0, Center::Off);
    s.resize(&mut a, 14, 4);
    assert!(a.text_rows(a.text(TextLine::File(10))).len() >= 4);
    s.c(&mut a);
    assert!(
        a.viewed.contains_key(Path::new("short.csv")),
        "a short unwrapped line already drawn whole is not walked again"
    );
    drop(std::fs::remove_dir_all(dir));
}

#[test]
fn typing_or_focusing_a_review_note_leaves_off_screen_code_rows_unseen() {
    let changed = numbered("b", 0..20) + &data_line("data", 700) + &numbered("b", 21..60);
    let dir = feature_repo(
        "noteseen",
        &[("big", numbered("b", 0..60))],
        &[("big", changed)],
    );
    let mut a = review_start(&dir, None);
    a.jump_to(&dir.join("big"), 1);
    let mut s = Screens::new(&mut a, 80, 12);
    s.c(&mut a);
    let last_row = a.text_rows(a.text(TextLine::File(20))).pop().unwrap();
    press(&mut a, KeyCode::Char('a'), KeyModifiers::NONE);
    a.paste(&"note ".repeat(180));
    s.draw(&mut a);
    let seen = &a.seen[Path::new("big")][&TextLine::File(20)];
    assert!(
        !seen
            .iter()
            .any(|d| d.start <= last_row.start && last_row.end <= d.end),
        "typing a note does not mark off-screen tail bytes as drawn: {seen:?}"
    );
    drop(std::fs::remove_dir_all(dir));

    let line12 = data_line("head", 196);
    let dir2 = feature_repo(
        "notefocus",
        &[("keep", "k\n".into())],
        &[("a_big", line12.clone())],
    );
    std::fs::create_dir_all(dir2.join(".git/merl/notes")).unwrap();
    let reply = "reply ".repeat(180);
    std::fs::write(
        dir2.join(".git/merl/notes/feature"),
        format!(
            "# merl notes\n\na_big:1\n> {}\nwhy\nagent: {reply}\n",
            line12.trim_end()
        ),
    )
    .unwrap();
    let mut a2 = review_start(&dir2, None);
    a2.jump_to(&dir2.join("new"), 1);
    a2.remember_hunk();
    let mut s2 = Screens::new(&mut a2, 80, 24);
    s2.key(&mut a2, KeyCode::Char('C'), KeyModifiers::NONE);
    assert_eq!((a2.notes.focus, a2.top_line, a2.top_row), (Some(0), 0, 1));
    assert_eq!(
        s2.c(&mut a2),
        (TextLine::File(0), 0),
        "c visits unseen row 0 before leaving a focused note"
    );
    assert_eq!(a2.rel_current(), Some("a_big".into()));
    assert!(!a2.viewed.contains_key(Path::new("a_big")));
    s2.c(&mut a2);
    assert_eq!(a2.notes.focus, Some(0));
    s2.c(&mut a2);
    assert_eq!(a2.rel_current(), Some("new".into()));
    assert!(a2.viewed.contains_key(Path::new("a_big")));
    drop(std::fs::remove_dir_all(dir2));
}

#[test]
fn touching_drawn_ranges_clipped_lines_and_m_then_c_on_a_tall_line() {
    let changed = numbered("b", 0..20) + &data_line("data", 700) + &numbered("b", 21..60);
    let dir = feature_repo(
        "touchseam",
        &[("big", numbered("b", 0..60))],
        &[("big", changed)],
    );
    let mut a = review_start(&dir, None);
    a.show_tree = false;
    a.jump_to(&dir.join("big"), 1);
    a.remember_hunk();
    let mut s = Screens::new(&mut a, 80, 11);
    let rows80 = a.text_rows(a.text(TextLine::File(20)));
    let seam = rows80[10].start;
    let covered = 0..rows80[20].start;
    a.seen.clear();
    (a.top_line, a.top_row, a.line, a.col, a.center) = (20, 0, 20, 0, Center::Off);
    s.draw(&mut a);
    (a.top_line, a.top_row, a.line, a.col, a.center) = (20, 10, 20, seam, Center::Off);
    s.draw(&mut a);
    (a.top_line, a.top_row, a.line, a.col, a.center) = (20, 0, 20, 0, Center::Off);
    s.resize(&mut a, 110, 4);
    let rows110 = a.text_rows(a.text(TextLine::File(20)));
    let straddling = rows110
        .iter()
        .find(|r| r.start < seam && seam < r.end && r.end <= covered.end)
        .cloned()
        .expect("a wider row straddles the seam of the two touching draws");
    let first_stop = s.c(&mut a);
    assert!(
        first_stop.0 == TextLine::File(20) && first_stop.1 >= straddling.end,
        "c skipped {straddling:?} across coalesced seam {seam}, stopping at {first_stop:?}"
    );
    drop(std::fs::remove_dir_all(dir));

    let clipped = "x".repeat(20_005) + "\n";
    let dir2 = feature_repo(
        "clippedrow",
        &[("big", numbered("b", 0..60))],
        &[(
            "big",
            numbered("b", 0..20) + &clipped + &numbered("b", 20..50) + "z\n",
        )],
    );
    let mut a2 = review_start(&dir2, None);
    a2.jump_to(&dir2.join("big"), 1);
    let mut s2 = Screens::new(&mut a2, 83, 21);
    assert_eq!(a2.text_rows(&clipped).last(), Some(&(20_000..20_000)));
    a2.seen.insert(
        PathBuf::from("big"),
        HashMap::from([(TextLine::File(20), std::iter::once(0..20_000).collect())]),
    );
    (a2.top_line, a2.top_row, a2.line, a2.col, a2.center) = (20, 230, 20, 18_400, Center::Off);
    s2.draw(&mut a2);
    assert_eq!(
        s2.c(&mut a2),
        (TextLine::File(20), 20_000),
        "c stops to draw the trailing ellipsis row before leaving"
    );
    assert!(s2.drawn.iter().any(|row| row.contains('\u{2026}')));
    assert_eq!(s2.c(&mut a2), (TextLine::File(51), 0));
    drop(std::fs::remove_dir_all(dir2));

    let dir3 = feature_repo(
        "mthenc",
        &[("big", numbered("b", 0..60))],
        &[(
            "big",
            numbered("b", 0..20) + &data_line("data", 700) + &numbered("b", 21..50) + "z\n",
        )],
    );
    let (mut a3, mut s3) = on_the_first_change_of_big(&dir3);
    s3.key(&mut a3, KeyCode::Char('m'), KeyModifiers::NONE);
    assert_eq!(
        s3.c(&mut a3),
        (TextLine::File(50), 0),
        "m then c skips the remaining unseen rows of the tall line"
    );
    drop(std::fs::remove_dir_all(dir3));
}

#[test]
fn unwrapped_tall_hunk_walks_forward_without_ping_pong_and_checks_left_scroll() {
    let wide = "a,".repeat(60) + "z\n";
    let dir = feature_repo(
        "nowrapcsv35",
        &[("keep", "k\n".into())],
        &[("big.csv", wide.repeat(35))],
    );
    let mut a = review_start(&dir, None);
    a.jump_to(&dir.join("big.csv"), 1);
    a.remember_hunk();
    let mut s = Screens::new(&mut a, 80, 24);
    assert!(a.nowrap());
    let first = s.c(&mut a);
    assert!(
        first.0 > TextLine::File(20),
        "c jumps directly to the first unseen line below the screen: {first:?}"
    );
    s.c(&mut a);
    assert_ne!(a.rel_current(), Some("big.csv".into()));
    assert!(a.viewed.contains_key(Path::new("big.csv")));
    drop(std::fs::remove_dir_all(dir));

    let clipped = "x".repeat(20_005) + "\n";
    let dir2 = feature_repo(
        "nowrapleft",
        &[("clip.csv", clipped.clone())],
        &[("clip.csv", "hi\n".to_owned() + &clipped + &wide.repeat(30))],
    );
    let mut a2 = review_start(&dir2, None);
    a2.jump_to(&dir2.join("clip.csv"), 1);
    a2.remember_hunk();
    a2.seen.clear();
    a2.view_w = 50;
    a2.view_h = 10;
    (a2.top_line, a2.top_row, a2.left) = (0, 0, 20_001);
    a2.note_seen();
    let seen = &a2.seen[Path::new("clip.csv")];
    assert!(
        !seen.contains_key(&TextLine::Deleted(0, 0))
            && !seen.contains_key(&TextLine::File(0))
            && !seen.contains_key(&TextLine::File(1)),
        "lines scrolled completely off the left edge are not marked seen: {seen:?}"
    );
    drop(std::fs::remove_dir_all(dir2));
}

#[test]
fn top_of_file_waiting_agent_notes_all_stop_before_hunk_walk() {
    let tall = data_line("head", 220);
    let dir = feature_repo("topnotes", &[("z.rs", "old\n".into())], &[("z.rs", tall)]);
    std::fs::create_dir_all(dir.join(".git/merl/notes")).unwrap();
    let reply = "reply ".repeat(220);
    std::fs::write(
        dir.join(".git/merl/notes/feature"),
        format!(
            "# merl notes\n\nz.rs:1\n> vanished_1\nq1\nagent: {reply}\n\nz.rs:2\n> vanished_2\nq2\nagent: second\n"
        ),
    )
    .unwrap();
    let mut a = review_start(&dir, None);
    let mut s = Screens::new(&mut a, 80, 24);
    assert_eq!(a.rel_current(), Some("new".into()));
    s.c(&mut a);
    assert_eq!(
        (a.rel_current().as_deref(), a.notes.focus),
        (Some(Path::new("z.rs")), Some(0))
    );
    s.c(&mut a);
    assert_eq!(
        (a.rel_current().as_deref(), a.notes.focus),
        (Some(Path::new("z.rs")), Some(1))
    );
    s.c(&mut a);
    assert_eq!(
        (a.rel_current().as_deref(), a.notes.focus),
        (Some(Path::new("z.rs")), None)
    );
    assert!(!a.viewed.contains_key(Path::new("z.rs")));
    while a.rel_current() == Some("z.rs".into()) && a.message.is_empty() {
        s.c(&mut a);
    }
    assert_eq!(s.rows_never_drawn(&a, TextLine::File(0)), [""; 0]);
    drop(std::fs::remove_dir_all(dir));
}
