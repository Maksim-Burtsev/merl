use super::*;
use crate::real::tests::waits_on_a_pipe;

#[test]
fn a_new_walk_keeps_the_cursor_row_and_an_open_picker() {
    let (dir, mut a) = files_app("live");
    let walk = |a: &mut App| {
        let (tree, files) = crate::tree::build(&a.root, false);
        a.project_walked(tree, files);
    };
    walk(&mut a);
    a.tree.reveal(Path::new("b.rs"));
    std::fs::write(dir.join("a2.rs"), "x\n").unwrap();
    walk(&mut a);
    assert_eq!(
        a.tree_top, 0,
        "a panel showing its first row keeps showing it"
    );
    std::fs::remove_file(dir.join("a2.rs")).unwrap();
    walk(&mut a);
    a.tree_top = 1;
    press(&mut a, KeyCode::Char('o'), KeyModifiers::NONE);

    std::fs::write(dir.join("a0.rs"), "x\n").unwrap();
    std::fs::remove_file(dir.join("a.rs")).unwrap();
    std::fs::write(dir.join("a1.rs"), "x\n").unwrap();
    walk(&mut a);
    assert_eq!(a.files, ["a0.rs", "a1.rs", "b.rs"].map(PathBuf::from));
    assert_eq!(
        a.tree.selected().unwrap().path,
        Path::new("b.rs"),
        "the tree cursor keeps its entry"
    );
    assert_eq!(
        a.tree_top, 2,
        "one row more above the cursor: the scroll follows"
    );
    let p = a.picker.as_mut().unwrap();
    p.settle();
    assert_eq!(p.counts().1, 2, "the open picker still lists a.rs and b.rs");
    press(&mut a, KeyCode::Esc, KeyModifiers::NONE);
    press(&mut a, KeyCode::Char('o'), KeyModifiers::NONE);
    let p = a.picker.as_mut().unwrap();
    p.settle();
    assert_eq!(p.counts().1, 3, "reopened, it lists the new walk");
    press(&mut a, KeyCode::Esc, KeyModifiers::NONE);

    a.tree.reveal(Path::new("b.rs"));
    a.tree_top = 2;
    std::fs::remove_file(dir.join("a0.rs")).unwrap();
    walk(&mut a);
    assert_eq!(
        a.tree_top, 1,
        "rows leaving above the cursor pull the scroll back, never below the first row"
    );
    a.tree_top = 1;
    std::fs::remove_file(dir.join("a1.rs")).unwrap();
    std::fs::write(dir.join("c.rs"), "x\n").unwrap();
    walk(&mut a);
    assert_eq!((a.tree_top, a.tree.cursor), (0, 0));

    let (_, mut r) = review_app("live-review");
    let panel = |r: &App| {
        let rows = r.tree.nodes.iter().map(|n| (n.path.clone(), n.expanded));
        (rows.collect::<Vec<_>>(), r.tree.cursor, r.tree_top)
    };
    let before = panel(&r);
    let (tree, files) = crate::tree::build(&r.root, false);
    r.project_walked(tree, files.clone());
    assert_eq!(
        (panel(&r), &r.files),
        (before, &files),
        "the review panel is not the walk"
    );
}

#[test]
#[cfg(unix)]
fn a_file_without_write_permission_is_read_only() {
    use std::os::unix::fs::PermissionsExt;
    let (dir, mut a) = project_app(
        "readonly",
        &[("src/a.rs", "fn x() {}\n"), (".env", "API_KEY=\n")],
    );
    let (env, other) = (dir.join(".env"), dir.join("src/a.rs"));
    let open = |a: &mut App, p: &Path| {
        a.jump_to(&other, 1);
        a.jump_to(p, 1);
    };
    let chmod = |p: &Path, mode| {
        std::fs::set_permissions(p, std::fs::Permissions::from_mode(mode)).unwrap();
    };
    open(&mut a, &env);
    assert_eq!(a.buf.readonly, None);

    chmod(&env, 0o444);
    open(&mut a, &env);
    if std::fs::OpenOptions::new().write(true).open(&env).is_ok() {
        std::fs::remove_dir_all(&dir).unwrap();
        return;
    }
    assert_eq!(
        a.buf.readonly,
        Some("no write permission"),
        "read-only from the moment it opens, not from the first failed save"
    );

    let outside = std::env::temp_dir().join(format!("merl-ro-out-{}", std::process::id()));
    std::fs::write(&outside, "fn x() {}\n").unwrap();
    chmod(&outside, 0o444);
    open(&mut a, &outside);
    assert_eq!(
        a.buf.readonly,
        Some("outside the project"),
        "where the file is says more than what it is missing: the standard library and a \
         dependency are unwritable on most machines, and `outside the project` is the reason \
         that explains them"
    );
    chmod(&outside, 0o644);
    std::fs::remove_file(&outside).unwrap();

    chmod(&env, 0o444);
    let started = App::new(
        dir.clone(),
        Tree::default(),
        Vec::new(),
        Buffer::load(&env).unwrap(),
        None,
    );
    assert_eq!(
        started.buf.readonly,
        Some("no write permission"),
        "`merl .env`: the file named on the command line never reaches `open`"
    );

    chmod(&env, 0o644);
    open(&mut a, &env);
    assert_eq!(
        a.buf.readonly, None,
        "every load asks again: a `chmod` outside merl is picked up"
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn history_walks_back_and_forward() {
    let (dir, mut a) = files_app("walk");
    let (x, y) = (dir.join("a.rs"), dir.join("b.rs"));
    a.jump_to(&x, 1);
    a.jump_to(&y, 1);
    a.jump_to(&y, 5);
    assert_eq!(
        a.history,
        [
            (x.clone(), TextLine::File(0), 0),
            (y.clone(), TextLine::File(0), 0),
            (y.clone(), TextLine::File(4), 0)
        ]
    );
    assert_eq!(a.hist_idx, 2);

    press(&mut a, KeyCode::Char('['), KeyModifiers::NONE);
    assert_eq!((a.buf.path.clone().unwrap(), a.line), (y.clone(), 0));
    press(&mut a, KeyCode::Char('['), KeyModifiers::NONE);
    assert_eq!((a.buf.path.clone().unwrap(), a.line), (x.clone(), 0));
    press(&mut a, KeyCode::Char(']'), KeyModifiers::NONE);
    assert_eq!((a.buf.path.clone().unwrap(), a.line), (y.clone(), 0));
    assert_eq!(a.history.len(), 3, "walking does not record anything");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn history_truncates_forward_and_stops_at_the_ends() {
    let (dir, mut a) = files_app("ends");
    let (x, y) = (dir.join("a.rs"), dir.join("b.rs"));
    press(&mut a, KeyCode::Char('['), KeyModifiers::NONE);
    assert_eq!(a.message, "start of history");
    press(&mut a, KeyCode::Char(']'), KeyModifiers::NONE);
    assert_eq!(a.message, "end of history");

    a.jump_to(&x, 1);
    a.jump_to(&y, 1);
    a.jump_to(&y, 5);
    press(&mut a, KeyCode::Char('['), KeyModifiers::NONE);
    press(&mut a, KeyCode::Char('['), KeyModifiers::NONE);
    a.jump_to(&y, 8);
    assert_eq!(
        a.history,
        [(x, TextLine::File(0), 0), (y, TextLine::File(7), 0)],
        "a jump from the middle of the history drops everything after it"
    );
    assert_eq!(a.hist_idx, 1);
    press(&mut a, KeyCode::Char(']'), KeyModifiers::NONE);
    assert_eq!(a.message, "end of history");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn repeated_jumps_to_the_same_spot_are_not_recorded() {
    let (dir, mut a) = files_app("dup");
    let x = dir.join("a.rs");
    a.jump_to(&x, 3);
    a.jump_to(&x, 3);
    a.jump_to(&x, 3);
    assert_eq!(a.history, [(x, TextLine::File(2), 0)]);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn far_moves_become_stops_and_near_moves_update_the_current_one() {
    let (dir, mut a) = files_app("wander");
    let (x, y) = (dir.join("a.rs"), dir.join("b.rs"));
    a.jump_to(&x, 1);
    a.jump_to(&y, 1);
    for _ in 0..3 {
        press(&mut a, KeyCode::Down, KeyModifiers::NONE);
    }
    assert_eq!(
        a.history,
        [
            (x.clone(), TextLine::File(0), 0),
            (y.clone(), TextLine::File(3), 0)
        ],
        "three lines down is still \"here\": the current stop follows the cursor"
    );
    press(&mut a, KeyCode::End, KeyModifiers::CONTROL);
    assert_eq!(
        a.history,
        [
            (x.clone(), TextLine::File(0), 0),
            (y.clone(), TextLine::File(3), 0),
            (y.clone(), TextLine::File(39), 1)
        ],
        "the end of the file (36 lines away) is somewhere else: a new stop"
    );
    press(&mut a, KeyCode::Char('['), KeyModifiers::NONE);
    assert_eq!(at(&a), (y.clone(), 3));
    press(&mut a, KeyCode::Char('['), KeyModifiers::NONE);
    assert_eq!(at(&a), (x.clone(), 0));
    press(&mut a, KeyCode::Char(']'), KeyModifiers::NONE);
    press(&mut a, KeyCode::Char(']'), KeyModifiers::NONE);
    assert_eq!(at(&a), (y, 39));
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn paging_moves_the_current_stop_instead_of_adding_stops() {
    let (dir, mut a) = files_app("paging");
    let (x, y) = (dir.join("a.rs"), dir.join("b.rs"));
    a.jump_to(&x, 1);
    press(&mut a, KeyCode::Char('d'), KeyModifiers::CONTROL);
    press(&mut a, KeyCode::Char('d'), KeyModifiers::CONTROL);
    a.jump_to(&y, 1);
    press(&mut a, KeyCode::PageDown, KeyModifiers::NONE);
    assert_eq!(
        a.history,
        [
            (x.clone(), TextLine::File(24), 0),
            (y.clone(), TextLine::File(24), 0)
        ],
        "however far a page is, the current stop follows the cursor"
    );
    press(&mut a, KeyCode::Char('['), KeyModifiers::NONE);
    assert_eq!(at(&a), (x.clone(), 24), "one `[` is back");
    press(&mut a, KeyCode::Char('u'), KeyModifiers::CONTROL);
    press(&mut a, KeyCode::Char(']'), KeyModifiers::NONE);
    assert_eq!(
        at(&a),
        (y.clone(), 24),
        "`]` still works after reading around"
    );
    assert_eq!(
        a.history,
        [(x, TextLine::File(12), 0), (y, TextLine::File(24), 0)]
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn wandering_after_going_back_moves_that_stop() {
    let (dir, mut a) = files_app("stale");
    let (x, y) = (dir.join("a.rs"), dir.join("b.rs"));
    a.jump_to(&x, 1);
    a.jump_to(&y, 1);
    press(&mut a, KeyCode::Char('['), KeyModifiers::NONE);
    for _ in 0..4 {
        press(&mut a, KeyCode::Down, KeyModifiers::NONE);
    }
    press(&mut a, KeyCode::Char(']'), KeyModifiers::NONE);
    press(&mut a, KeyCode::Char('['), KeyModifiers::NONE);
    assert_eq!(
        at(&a),
        (x, 4),
        "back lands where the cursor was left, not where it arrived"
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn find_next_is_a_stop_even_when_near() {
    let (dir, mut a) = files_app("find");
    let x = dir.join("a.rs");
    a.jump_to(&x, 1);
    find(&mut a, "x");
    press(&mut a, KeyCode::Enter, KeyModifiers::NONE);
    press(&mut a, KeyCode::Char('n'), KeyModifiers::NONE);
    assert_eq!(
        a.history,
        [(x.clone(), TextLine::File(0), 0), (x, TextLine::File(1), 0)]
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_jump_that_goes_nowhere_keeps_the_forward_history() {
    let (dir, mut a) = files_app("noop");
    let (x, y) = (dir.join("a.rs"), dir.join("b.rs"));
    a.jump_to(&x, 1);
    a.jump_to(&y, 1);
    a.jump_to(&y, 5);
    press(&mut a, KeyCode::Char('['), KeyModifiers::NONE);
    press(&mut a, KeyCode::Char('['), KeyModifiers::NONE);
    a.jump_to(&x, 1);
    assert_eq!(a.history.len(), 3);
    press(&mut a, KeyCode::Char(']'), KeyModifiers::NONE);
    assert_eq!(at(&a), (y, 0));
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn enter_on_the_open_file_in_the_tree_keeps_the_cursor() {
    let (dir, mut a) = files_app("tree");
    let x = dir.join("a.rs");
    a.tree = crate::tree::build(&dir, false).0;
    a.jump_to(&x, 5);
    a.focus = Focus::Tree;
    press(&mut a, KeyCode::Enter, KeyModifiers::NONE);
    assert_eq!((at(&a), a.focus), ((x.clone(), 4), Focus::Code));
    assert_eq!(a.history, [(x, TextLine::File(4), 0)]);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn picking_the_open_file_keeps_the_cursor() {
    let (dir, mut a) = files_app("pick");
    let x = dir.join("a.rs");
    a.tree = crate::tree::build(&dir, false).0;
    a.files = vec![PathBuf::from("a.rs"), PathBuf::from("b.rs")];
    a.jump_to(&x, 5);
    a.tree.reveal(Path::new("b.rs"));
    a.focus = Focus::Tree;
    press(&mut a, KeyCode::Char('o'), KeyModifiers::NONE);
    a.picker.as_mut().unwrap().settle();
    press(&mut a, KeyCode::Enter, KeyModifiers::NONE);
    assert_eq!(
        (at(&a), a.focus, a.mode),
        ((x.clone(), 4), Focus::Code, Mode::Normal),
        "like Enter in the tree: the picker's items carry no line, and line 1 is not where the \
         user was"
    );
    assert_eq!(
        a.tree.selected().unwrap().path,
        Path::new("a.rs"),
        "the tree cursor still lands on the file"
    );
    assert_eq!(a.history, [(x, TextLine::File(4), 0)]);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn history_keeps_the_last_fifty_stops() {
    let (dir, mut a) = files_app("cap");
    let (x, y) = (dir.join("a.rs"), dir.join("b.rs"));
    for _ in 0..30 {
        a.jump_to(&x, 1);
        a.jump_to(&y, 1);
    }
    assert_eq!((a.history.len(), a.hist_idx), (50, 49));
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn stored_positions_survive_a_reload() {
    let dir = std::env::temp_dir().join(format!("merl-stale-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("f.txt");
    std::fs::write(&path, "abcdefghij\n".repeat(50)).unwrap();
    let mut a = App::new(
        dir.clone(),
        Tree::default(),
        Vec::new(),
        Buffer::load(&path).unwrap(),
        None,
    );
    a.jump_to(&path, 40);
    a.col = 8;
    press(&mut a, KeyCode::Down, KeyModifiers::SHIFT);
    press(&mut a, KeyCode::Char('/'), KeyModifiers::NONE);
    std::fs::write(&path, "éé\ny\n").unwrap();
    a.reload(false);
    typed(&mut a, "z");
    press(&mut a, KeyCode::Backspace, KeyModifiers::NONE);
    assert_eq!(
        (a.line, a.col),
        (1, 0),
        "empty query: back to the (clamped) find anchor"
    );
    press(&mut a, KeyCode::Esc, KeyModifiers::NONE);
    press(&mut a, KeyCode::Left, KeyModifiers::NONE);
    assert_eq!(
        (a.line, a.col, a.selection()),
        (1, 0, None),
        "a plain arrow collapses the selection to its clamped anchor"
    );
    a.jump_to(&path, 1);
    assert_eq!(a.history.len(), 4);
    assert_eq!(a.history[1], (path.clone(), TextLine::File(40), 0));
    press(&mut a, KeyCode::Char('['), KeyModifiers::NONE);
    press(&mut a, KeyCode::Char('['), KeyModifiers::NONE);
    assert_eq!((a.line, a.col, a.hist_idx), (1, 0, 1));
    assert_eq!(
        a.history[1],
        (path.clone(), TextLine::File(1), 0),
        "`[` onto the stop at line 40 lands on the clamped line, rewrites that stop, and keeps \
         the forward history instead of reading the clamp as a new move"
    );
    assert_eq!(a.history.len(), 4);
    press(&mut a, KeyCode::Char(']'), KeyModifiers::NONE);
    assert_eq!(a.hist_idx, 2);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_stop_whose_file_is_gone_is_dropped_and_walked_past() {
    let (dir, mut a) = files_app("gone");
    let (x, y, z) = (dir.join("a.rs"), dir.join("b.rs"), dir.join("c.rs"));
    std::fs::write(&z, "x\n".repeat(40)).unwrap();
    a.jump_to(&z, 3);
    a.jump_to(&x, 5);
    a.jump_to(&x, 30);
    a.jump_to(&y, 1);
    std::fs::remove_file(&x).unwrap();
    press(&mut a, KeyCode::Char('['), KeyModifiers::NONE);
    assert_eq!(
        (at(&a), a.hist_idx, a.history.len()),
        ((z.clone(), 2), 0, 2),
        "the gone file's stops are dropped and `[` goes on to the next one that opens"
    );
    assert_eq!(a.message, "a.rs gone");
    press(&mut a, KeyCode::Char(']'), KeyModifiers::NONE);
    assert_eq!(
        (at(&a), a.hist_idx, a.message.as_str()),
        ((y.clone(), 0), 1, "")
    );
    let w = dir.join("d.rs");
    for p in [&x, &w] {
        std::fs::write(p, "x\n".repeat(40)).unwrap();
        a.jump_to(p, 9);
    }
    a.jump_to(&y, 20);
    for _ in 0..3 {
        press(&mut a, KeyCode::Char('['), KeyModifiers::NONE);
    }
    assert_eq!(
        (at(&a), a.hist_idx, a.history.len()),
        ((y.clone(), 0), 1, 5)
    );
    std::fs::remove_file(&x).unwrap();
    std::fs::remove_file(&w).unwrap();
    press(&mut a, KeyCode::Char(']'), KeyModifiers::NONE);
    assert_eq!(
        (at(&a), a.hist_idx, a.history.len()),
        ((y.clone(), 19), 2, 3)
    );
    assert_eq!(
        a.message, "2 files gone",
        "`]` drops them the same way, two files at once; a walk that runs off the end says what \
         it dropped first, and then that this is the end"
    );
    std::fs::remove_file(&z).unwrap();
    press(&mut a, KeyCode::Char('['), KeyModifiers::NONE);
    press(&mut a, KeyCode::Char('['), KeyModifiers::NONE);
    assert_eq!(
        (at(&a), a.hist_idx, a.history.len()),
        ((y.clone(), 0), 0, 2)
    );
    assert_eq!(a.message, "c.rs gone");
    press(&mut a, KeyCode::Char('['), KeyModifiers::NONE);
    assert_eq!(a.message, "start of history");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_gone_file_outside_is_named_from_its_root() {
    let (dir, mut a) = files_app("gone-outside");
    let registry = external_root(
        "gone-outside",
        &[
            ("serde-1.0.200/src/lib.rs", "x\n"),
            ("serde-1.0.200/src/de.rs", "x\n"),
        ],
    );
    let (lib, de) = (
        registry.join("serde-1.0.200/src/lib.rs"),
        registry.join("serde-1.0.200/src/de.rs"),
    );
    use_roots(&mut a, Kind::Rust, &[registry.join("serde-1.0.200")]);
    a.jump_to(&dir.join("a.rs"), 1);
    a.jump_to(&lib, 1);
    a.jump_to(&dir.join("b.rs"), 1);
    std::fs::remove_file(&lib).unwrap();
    press(&mut a, KeyCode::Char('['), KeyModifiers::NONE);
    assert_eq!(
        a.message, "serde-1.0.200/src/lib.rs gone",
        "`[` onto its stop"
    );
    a.jump_to(&de, 1);
    std::fs::remove_file(&de).unwrap();
    a.reload(false);
    assert_eq!(
        a.message, "serde-1.0.200/src/de.rs gone",
        "the open file goes"
    );
    std::fs::remove_dir_all(&dir).unwrap();
    std::fs::remove_dir_all(&registry).unwrap();
}

#[test]
fn dropping_a_stop_does_not_leave_its_neighbours_as_twins() {
    let (dir, mut a) = files_app("twins");
    let (x, y) = (dir.join("a.rs"), dir.join("b.rs"));
    a.jump_to(&y, 1);
    a.jump_to(&x, 5);
    a.jump_to(&y, 1);
    std::fs::remove_file(&x).unwrap();
    press(&mut a, KeyCode::Char('['), KeyModifiers::NONE);
    assert_eq!(
        (at(&a), a.hist_idx, a.history.len()),
        ((y, 0), 0, 1),
        "b, a, b with `a` gone leaves one `b`, not a press that moves nothing"
    );
    assert_eq!(a.message, "a.rs gone");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
#[cfg(unix)]
fn a_file_that_does_not_open_is_named_from_the_root_with_the_reason() {
    use std::os::unix::fs::PermissionsExt;
    let (dir, mut a) = project_app(
        "no-open",
        &[
            ("open.txt", "ok\n"),
            ("src/locked.txt", "secret\n"),
            ("src/gone.txt", "x\n"),
            ("src/dir.txt", "x\n"),
        ],
    );
    let locked = dir.join("src/locked.txt");
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o000)).unwrap();
    a.jump_to(&dir.join("open.txt"), 1);
    let open = |a: &mut App, query: &str, before_enter: &dyn Fn()| {
        press(a, KeyCode::Char('o'), KeyModifiers::NONE);
        typed(a, query);
        a.picker.as_mut().unwrap().settle();
        before_enter();
        press(a, KeyCode::Enter, KeyModifiers::NONE);
        a.message.clone()
    };
    if std::fs::read(&locked).is_err() {
        assert_eq!(
            open(&mut a, "locked", &|| ()),
            "src/locked.txt: permission denied"
        );
    }
    let d = dir.join("src/dir.txt");
    let to_dir = || {
        std::fs::remove_file(&d).unwrap();
        std::fs::create_dir(&d).unwrap();
    };
    assert_eq!(
        open(&mut a, "dir.txt", &to_dir),
        "src/dir.txt: is a directory"
    );
    let gone = dir.join("src/gone.txt");
    assert_eq!(
        open(&mut a, "gone", &|| std::fs::remove_file(&gone).unwrap()),
        "src/gone.txt: no such file"
    );
    assert_eq!(
        a.buf.path.as_deref(),
        Some(&*dir.join("open.txt")),
        "the open file stays"
    );
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o644)).unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
#[cfg(unix)]
fn a_file_swapped_for_a_device_is_not_read() {
    let (dir, mut a) = files_app("device");
    let path = dir.join("a.rs");
    a.jump_to(&path, 5);
    std::fs::remove_file(&path).unwrap();
    std::os::unix::fs::symlink("/dev/null", &path).unwrap();
    for force in [false, true] {
        assert!(a.reload(force));
        assert_eq!((a.message.as_str(), a.buf.lines.len()), ("a.rs gone", 40));
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
#[cfg(unix)]
fn a_save_does_not_wait_on_a_pipe_in_the_place_of_its_file() {
    let (dir, mut a) = files_app("pipe");
    let path = dir.join("a.rs");
    a.jump_to(&path, 5);
    press(&mut a, KeyCode::Enter, KeyModifiers::NONE);
    typed(&mut a, "z");
    std::fs::remove_file(&path).unwrap();
    assert!(!waits_on_a_pipe(&path, || a.save()), "compared with it");
    assert!(
        a.dirty && a.conflict,
        "as a file changed by another program"
    );
    assert!(!waits_on_a_pipe(&path, || a.save()), "written into it");
    assert_eq!(a.message, "save failed: not a regular file");
    assert!(a.dirty && a.conflict, "the text is not lost in it");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_pipe_that_replaces_a_file_after_its_read_does_not_hold_the_keys() {
    let (dir, mut a) = files_app("late-pipe");
    let path = dir.join("a.rs");
    a.jump_to(&path, 5);
    std::fs::write(&path, "y\n").unwrap();
    let read = a.reread().unwrap().read(false);
    std::fs::remove_file(&path).unwrap();
    assert!(!waits_on_a_pipe(&path, || drop(a.take_reread(read, false))));
    assert_eq!(a.buf.lines, ["y"]);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
#[cfg(unix)]
fn a_reason_without_a_word_of_its_own_drops_the_os_error_number() {
    let (dir, mut a) = project_app("loop", &[("open.txt", "ok\n")]);
    std::os::unix::fs::symlink("loop.txt", dir.join("loop.txt")).unwrap();
    a.jump_to(&dir.join("open.txt"), 1);
    a.jump_to(&dir.join("loop.txt"), 1);
    assert_eq!(
        a.message, "loop.txt: Too many levels of symbolic links",
        "a reason with no short word is the OS's text, without the `(os error N)`"
    );
    assert_eq!(a.buf.path.as_deref(), Some(&*dir.join("open.txt")));
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_stop_that_does_not_open_for_another_reason_leaves_the_history_alone() {
    let (dir, mut a) = files_app("stuck");
    let (x, y) = (dir.join("a.rs"), dir.join("b.rs"));
    a.jump_to(&x, 5);
    a.jump_to(&y, 1);
    (a.dirty, a.conflict) = (true, true);
    std::fs::remove_file(&x).unwrap();
    press(&mut a, KeyCode::Char('['), KeyModifiers::NONE);
    assert_eq!(
        (at(&a), a.hist_idx, a.history.len()),
        ((y.clone(), 0), 1, 2),
        "edits that cannot be saved keep merl on the file: no reason to drop a stop"
    );
    (a.dirty, a.conflict) = (false, false);
    std::fs::create_dir(&x).unwrap();
    press(&mut a, KeyCode::Char('['), KeyModifiers::NONE);
    assert_eq!(
        (at(&a), a.hist_idx, a.history.len()),
        ((y, 0), 1, 2),
        "nor is a file that is there and does not open"
    );
    assert_eq!(a.message, "a.rs: is a directory");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_file_picker_reads_no_pattern_syntax() {
    let (dir, mut a) = project_app(
        "o-literal",
        &[
            ("a$b.txt", "x\n"),
            ("ab.txt", "x\n"),
            ("!test.md", "x\n"),
            ("src/test_plan.md", "x\n"),
            ("^up.txt", "x\n"),
            ("'draft'.md", "x\n"),
            ("cost$", "x\n"),
            ("win\\dir.txt", "x\n"),
            ("!bang.txt", "x\n"),
            ("\\!bang.txt", "x\n"),
        ],
    );
    let mut rows = |query: &str| {
        press(&mut a, KeyCode::Char('o'), KeyModifiers::NONE);
        typed(&mut a, query);
        let p = a.picker.as_mut().unwrap();
        p.settle();
        let mut rows: Vec<String> = p.window(50).0.into_iter().map(|r| r.item.label).collect();
        rows.sort();
        press(&mut a, KeyCode::Esc, KeyModifiers::NONE);
        rows
    };
    assert_eq!(rows("a$b.txt"), ["a$b.txt"]);
    assert_eq!(rows("!test"), ["!test.md"]);
    assert_eq!(rows("test"), ["!test.md", "src/test_plan.md"]);
    assert_eq!(rows("^up"), ["^up.txt"]);
    assert_eq!(rows("'draft'"), ["'draft'.md"]);
    assert_eq!(rows("cost$"), ["cost$"]);
    assert_eq!(rows("win\\ dir"), ["win\\dir.txt"]);
    assert_eq!(rows("\\dir"), ["win\\dir.txt"]);
    assert_eq!(rows("\\!bang"), ["\\!bang.txt"]);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn history_walk_puts_the_line_back_on_the_screen_row_it_was_left_on() {
    let (dir, mut a) = files_app("screen");
    let (x, y) = (dir.join("a.rs"), dir.join("b.rs"));
    let text: String = (0..200).map(|i| format!("l{i}\n")).collect();
    for f in [&x, &y] {
        std::fs::write(f, &text).unwrap();
    }
    let row = |a: &mut App| {
        a.clamp_scroll();
        a.rows_between((a.top_line, a.top_row), a.cursor_at())
    };
    let goto = |a: &mut App, n: &str| {
        press(a, KeyCode::Char(':'), KeyModifiers::NONE);
        for c in n.chars() {
            press(a, KeyCode::Char(c), KeyModifiers::NONE);
        }
        press(a, KeyCode::Enter, KeyModifiers::NONE);
    };
    let down = |a: &mut App, n: usize| {
        for _ in 0..n {
            press(a, KeyCode::Down, KeyModifiers::NONE);
            row(a);
        }
    };
    a.jump_to(&x, 100);
    row(&mut a);
    down(&mut a, 8);
    let in_x = row(&mut a);
    assert_eq!((a.line, in_x), (107, 20));
    goto(&mut a, "40");
    row(&mut a);
    down(&mut a, 2);
    let in_x_top = row(&mut a);
    press(&mut a, KeyCode::Esc, KeyModifiers::NONE);
    a.jump_to(&y, 150);
    press(&mut a, KeyCode::Up, KeyModifiers::NONE);
    row(&mut a);
    press(&mut a, KeyCode::Char('['), KeyModifiers::NONE);
    assert_eq!((a.line, row(&mut a)), (41, in_x_top));
    press(&mut a, KeyCode::Char('['), KeyModifiers::NONE);
    assert_eq!((a.line, row(&mut a)), (107, in_x));
    press(&mut a, KeyCode::Char(']'), KeyModifiers::NONE);
    assert_eq!((a.line, row(&mut a)), (41, in_x_top));

    press(&mut a, KeyCode::Char('['), KeyModifiers::NONE);
    a.view_h = 10;
    press(&mut a, KeyCode::Char(']'), KeyModifiers::NONE);
    assert_eq!(a.line, 41);
    assert!(row(&mut a) < 10);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_dependency_root_locks_only_the_files_the_walk_did_not_list() {
    let (dir, mut a) = project_app(
        "editable",
        &[
            ("src/pkg/a.py", "x = 1\n"),
            (".gitignore", "node_modules/\n"),
            ("web/node_modules/lib/i.js", "x\n"),
        ],
    );
    use_roots(&mut a, Kind::Python, &[dir.join("src")]);
    a.jump_to(&dir.join("src/pkg/a.py"), 1);
    assert_eq!(a.buf.readonly, None, "an editable install's own source");
    a.walked_roots
        .insert(dir.join("web/node_modules"), Arc::new(Vec::new()));
    a.jump_to(&dir.join("web/node_modules/lib/i.js"), 1);
    assert_eq!(a.buf.readonly, Some("outside the project"));
    std::fs::remove_dir_all(dir).unwrap();
}

fn libraries_app(tag: &str) -> (PathBuf, App) {
    project_app(
        tag,
        &[
            (".gitignore", "node_modules/\nbazel-out/\nsite-packages/\n"),
            ("main.py", "import pkg\n\npkg.f()\n"),
            (".venv/.gitignore", "*\n"),
            (".venv/pyvenv.cfg", "home = /usr/bin\n"),
            (
                ".venv/lib/python3.99/site-packages/pkg/__init__.py",
                "def f():\n    pass\n",
            ),
            ("node_modules/lib.js", "x\n"),
            ("bazel-out/gen.py", "x = 1\n"),
            ("site-packages/mod.py", "x = 1\n"),
        ],
    )
}

#[test]
fn a_library_s_file_opens_read_only_from_the_tree_before_any_d() {
    let (dir, mut a) = libraries_app("lib-tree");
    for (folder, file) in [
        ("node_modules", "node_modules/lib.js"),
        ("bazel-out", "bazel-out/gen.py"),
        ("site-packages", "site-packages/mod.py"),
        (".venv", ".venv/pyvenv.cfg"),
    ] {
        a.focus = Focus::Tree;
        a.tree.reveal(Path::new(folder));
        press(&mut a, KeyCode::Enter, KeyModifiers::NONE);
        a.tree.reveal(Path::new(file));
        press(&mut a, KeyCode::Enter, KeyModifiers::NONE);
        assert_eq!(
            a.buf.path.as_deref(),
            Some(&*dir.join(file)),
            "{}",
            a.message
        );
        assert_eq!(
            a.buf.readonly,
            Some("outside the project"),
            "{file}: a library is read-only before `d` has looked for libraries (#1199)"
        );
    }
    a.jump_to(&dir.join("main.py"), 1);
    assert_eq!(a.buf.readonly, None, "the project's own file");
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_library_s_file_opens_read_only_from_o_before_any_d() {
    let (dir, mut a) = libraries_app("lib-o");
    press(&mut a, KeyCode::Char('o'), KeyModifiers::NONE);
    typed(&mut a, "pyvenv");
    a.picker.as_mut().unwrap().settle();
    press(&mut a, KeyCode::Enter, KeyModifiers::NONE);
    assert_eq!(
        a.buf.path.as_deref(),
        Some(&*dir.join(".venv/pyvenv.cfg")),
        "{}",
        a.message
    );
    assert_eq!(a.buf.readonly, Some("outside the project"));
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_library_s_file_d_reaches_opens_read_only() {
    let (dir, mut a) = libraries_app("lib-d");
    d_on(&mut a, "main.py", "pkg.f");
    let (path, _) = at(&a);
    assert!(
        path.ends_with("site-packages/pkg/__init__.py"),
        "{} {}",
        path.display(),
        a.message
    );
    assert_eq!(a.buf.readonly, Some("outside the project"));
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_library_s_file_opens_read_only_from_the_command_line() {
    let (dir, a) = libraries_app("lib-cli");
    let file = dir.join("node_modules/lib.js");
    let b = App::new(
        dir.clone(),
        a.tree,
        a.files,
        Buffer::load(&file).unwrap(),
        None,
    );
    assert_eq!(b.buf.readonly, Some("outside the project"));
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn every_ignored_library_folder_opens_read_only_before_any_d() {
    let folders = [
        "dist-packages",
        "vendor",
        "Pods",
        "deps",
        "_build",
        ".build",
        "local",
        ".dart_tool",
    ];
    let ignore: String = folders
        .iter()
        .map(|f| format!("/app/{f}/\n"))
        .chain(["*.log\n".to_owned()])
        .collect();
    let mut files = vec![
        (".gitignore", ignore.as_str()),
        ("web/vendor/x.php", "<?php\n"),
        ("web/vendor/debug.log", "x\n"),
    ];
    let paths: Vec<String> = folders
        .iter()
        .map(|f| format!("app/{f}/lib/x.txt"))
        .collect();
    files.extend(paths.iter().map(|p| (p.as_str(), "x\n")));
    let (dir, mut a) = project_app("lib-more", &files);
    for file in &paths {
        a.jump_to(&dir.join(file), 1);
        assert_eq!(
            a.buf.path.as_deref(),
            Some(&*dir.join(file)),
            "{}",
            a.message
        );
        assert_eq!(
            a.buf.readonly,
            Some("outside the project"),
            "{file}: an ignored library folder is read-only before `d` (#1254)"
        );
    }
    for file in ["web/vendor/x.php", "web/vendor/debug.log"] {
        a.jump_to(&dir.join(file), 1);
        assert_eq!(
            a.buf.path.as_deref(),
            Some(&*dir.join(file)),
            "{}",
            a.message
        );
        assert_eq!(
            a.buf.readonly, None,
            "{file}: a committed `vendor/` stays editable"
        );
    }
    std::fs::remove_dir_all(dir).unwrap();
}
