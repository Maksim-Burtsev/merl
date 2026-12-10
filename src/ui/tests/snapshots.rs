use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::layout::Position;
use ratatui::style::Color;

use crate::app::{App, Focus};
use crate::buffer::Buffer;
use crate::tutor::{Drill, Tutor, press};

const SIZES: &[(u16, u16)] = &[(80, 24), (120, 33), (185, 55)];
const THEMES: &[&str] = &[crate::theme::DEFAULT, "github-light"];
const CODES: &str = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789#$%&*+=@^~";

type State = (&'static str, fn(&mut App));

const THREADS: &str = "# merl notes

old.py:3
> def gone():
delete this file
agent: deleted it; store.py reads the file itself now

store.py:13
>         self.config = config or load_config()
why not pass the config in?
agent: the CLI builds it once; tests pass their own

store.py:13
>         self.config = config or load_settings()
rename the call in config.py too
agent: config.py has no call to it, only cli.py, renamed there
user: then the docstring of cli.py too

store.py:14
>         self.notes: list[Note] = self._read()
agent: read lazily, on the first access? the CLI often lists nothing
";

fn on_call(a: &mut App) {
    at(a, "store.py", 13, "load_config");
}

const STATES: &[State] = &[
    ("start", |_| {}),
    ("code", |a| {
        on_call(a);
        a.focus = Focus::Code;
        a.clock = Some("14:32".into());
    }),
    ("tree", |a| {
        on_call(a);
        a.marks = [("store.py", 'M'), ("PLAN.md", 'A')]
            .map(|(p, m)| (p.into(), m))
            .into();
        press(a, "<Tab><Up><Up>");
    }),
    ("help", |a| {
        on_call(a);
        press(a, "?");
    }),
    ("files", |a| press(a, "ost")),
    ("files-recent", |a| {
        at(a, "config.py", 18, "load_config");
        on_call(a);
        press(a, "o");
    }),
    ("files-recent-typed", |a| {
        at(a, "config.py", 18, "load_config");
        on_call(a);
        press(a, "opy");
    }),
    ("search", |a| {
        press(a, "sload_config");
        a.settle_search();
    }),
    ("symbols", |a| {
        on_call(a);
        press(a, "DNote");
    }),
    ("usages", |a| {
        at(a, "config.py", 18, "load_config");
        press(a, "u");
    }),
    ("definitions", |a| {
        at(a, "cli.py", 24, "render");
        press(a, "d");
    }),
    ("definition-jump", |a| {
        on_call(a);
        press(a, "d");
    }),
    ("served-list", |a| {
        let models = std::fs::canonicalize(a.root.join("models.py")).unwrap();
        let place = |line: usize| {
            let at = serde_json::json!({ "line": line, "character": 8 });
            serde_json::json!({ "uri": format!("file://{}", models.display()),
                "range": { "start": at, "end": at } })
        };
        let places = [47, 53, 60].map(place);
        served(
            a,
            &serde_json::json!({ "textDocument/definition": [{ "result": places }] }),
        );
        at(a, "cli.py", 24, "render");
        press(a, "d");
        let gives_up = std::time::Instant::now() + std::time::Duration::from_secs(30);
        while a.picker.is_none() && std::time::Instant::now() < gives_up {
            std::thread::sleep(std::time::Duration::from_millis(5));
            a.tick();
        }
    }),
    ("served-loading", |a| {
        served(
            a,
            &serde_json::json!({ "initialize": [{ "silent": true }] }),
        );
        on_call(a);
        press(a, "d");
    }),
    ("served-list-long-name", |a| {
        let vanilla = typescript(a, "src/vanilla.ts", VANILLA);
        typescript(a, "src/middleware/redux.ts", REDUX);
        let place = |line: usize| {
            let at = serde_json::json!({ "line": line, "character": 16 });
            serde_json::json!({ "uri": format!("file://{}", vanilla.display()),
                "range": { "start": at, "end": at } })
        };
        let places = [0, 1, 2].map(place);
        let on = serde_json::json!({ "textDocument/definition": [{ "result": places }] });
        served_as(a, &on, TYPESCRIPT_SERVER);
        at(a, "src/middleware/redux.ts", 4, "createStore");
        press(a, "d");
        let gives_up = std::time::Instant::now() + std::time::Duration::from_secs(30);
        while a.picker.is_none() && std::time::Instant::now() < gives_up {
            std::thread::sleep(std::time::Duration::from_millis(5));
            a.tick();
        }
    }),
    ("served-loading-long-name", |a| {
        let file = "src/middleware/subscribeWithSelector.ts";
        typescript(a, file, REDUX);
        let silent = serde_json::json!({ "initialize": [{ "silent": true }] });
        served_as(a, &silent, TYPESCRIPT_SERVER);
        at(a, file, 4, "createStore");
        press(a, "d");
    }),
    ("recorded-list", |a| {
        a.recorded = Some(crate::tutor::recorded());
        at(a, "cli.py", 24, "render");
        press(a, "d");
    }),
    ("recorded-jump", |a| {
        a.recorded = Some(crate::tutor::recorded());
        on_call(a);
        press(a, "d");
    }),
    ("themes", |a| press(a, "T")),
    ("goto", |a| {
        on_call(a);
        press(a, ":42");
    }),
    ("find", |a| {
        on_call(a);
        press(a, "/note");
    }),
    ("new-file", |a| press(a, "<C-n>todo.txt")),
    ("edit", |a| {
        on_call(a);
        press(a, "<End><Enter>  # hi");
    }),
    ("selection", |a| {
        on_call(a);
        press(a, "vv");
    }),
    ("fold", |a| {
        for line in [13, 17, 24, 29, 33, 40] {
            at(a, "store.py", line, "");
            press(a, "f");
        }
    }),
    ("nowrap", |a| at(a, "export.csv", 1, "")),
    ("preview", |a| {
        at(a, "PLAN.md", 1, "");
        press(a, "p");
    }),
    ("preview-csv", |a| {
        at(a, "export.csv", 1, "");
        press(a, "p");
        a.settle_parse();
    }),
    ("preview-jsonl", |a| {
        let path = a.root.join("events.jsonl");
        let records = [
            r#"{"at":"2026-10-09T21:14:03Z","note":"buy milk","tags":["home"],"done":false}"#,
            r#"{"at":"2026-10-09T21:15:40Z","note":"call the dentist","tags":[],"meta":{}}"#,
            r#"[1, 2.50, "three", null, {"four": 4}]"#,
        ];
        std::fs::write(&path, records.join("\n") + "\n").unwrap();
        a.jump_to(&path, 1);
        press(a, "p");
        a.settle_parse();
    }),
    ("image", |a| {
        let path = a.root.join("logo.png");
        let alpha = |x: u32| if x < 48 { 255 } else { 0 };
        image::RgbaImage::from_fn(96, 48, |x, _| image::Rgba([0, 0, 0, alpha(x)]))
            .save(&path)
            .unwrap();
        a.diagrams = crate::mermaid::Diagrams::with_cell(Some((10, 20)));
        a.jump_to(&path, 1);
        a.diagrams.file_size(&path);
        for job in a.diagrams.jobs() {
            a.diagrams.done(crate::mermaid::render(job));
        }
    }),
    ("review", |a| review(a, &[], None, Some("store.py"))),
    ("review-notes", |a| {
        review(a, &[], None, Some("store.py"));
        a.jump_to(&a.root.join("store.py"), 13);
        press(a, "arename the call in config.py too<Esc>");
        a.jump_to(&a.root.join("store.py"), 39);
        a.notes_sync();
        press(
            a,
            "<S-Down><S-Down>aa test for count?<Enter>and one for an empty store<Esc>",
        );
    }),
    ("review-thread", |a| {
        review(a, &[], None, Some("store.py"));
        let dir = a.root.join(".git/merl/notes");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("feature"), THREADS).unwrap();
        a.jump_to(&a.root.join("store.py"), 1);
        a.notes_sync();
    }),
    ("review-skipped", |a| {
        review_branch(a, &["tests/__init__.py"], None);
        let order = a.root.join(".git/merl/review/feature");
        std::fs::create_dir_all(order.parent().unwrap()).unwrap();
        let skips = "store.py\nskip tests/__init__.py\ntags.py\nskip Makefile\n";
        std::fs::write(order, skips).unwrap();
        review_open(a, None);
    }),
    ("review-empty", |a| {
        review(a, &["tests/__init__.py"], None, None);
    }),
    ("review-rename", |a| {
        review(a, &[], Some(("config.py", "app/settings.py")), None);
    }),
    ("review-rename-edited", |a| {
        review(a, &[], Some(("store.py", "app/store.py")), None);
        press(a, "c");
    }),
    ("tutor", |a| {
        a.tutor = Some(Tutor {
            step: 3,
            dir: a.root.clone(),
            drill: None,
            card: crate::tutor::Card::Down,
        });
        crate::tutor::begin(a).unwrap();
    }),
    ("tutor-card", |a| {
        a.tutor = Some(Tutor {
            step: 3,
            dir: a.root.clone(),
            drill: None,
            card: crate::tutor::Card::Up,
        });
        crate::tutor::begin(a).unwrap();
    }),
    ("drill", |a| {
        let drill = Drill::new(5, None, None, crate::stats::utc_today()).unwrap();
        a.tutor = Some(Tutor {
            step: 0,
            dir: a.root.clone(),
            drill: Some(drill),
            card: crate::tutor::Card::Down,
        });
        crate::tutor::begin(a).unwrap();
    }),
];

fn served(a: &mut App, on: &serde_json::Value) {
    served_as(a, on, ("python", "pyright-langserver"));
}

const TYPESCRIPT_SERVER: (&str, &str) = ("typescript", "typescript-language-server");
const VANILLA: &str = "export function createStore<T>(): StoreApi<T>
export function createStore<T>(init: T): StoreApi<T>
export function createStore<T>(init?: T) {
  return api(init)
}
";
const REDUX: &str = "import { createStore } from '../vanilla'

export const redux = (reducer, initial) => {
  const store = createStore(initial)
  return store
}
";

fn served_as(a: &mut App, on: &serde_json::Value, server: (&str, &str)) {
    let bin = a.root.with_extension("bin");
    let (machine, _) = crate::lsp::tests::stand_in::as_server(&bin, on, server);
    let servers = crate::app::served::Servers::new(a.root.clone(), machine, bin.join("log"));
    a.background.servers = Some(servers);
}

fn typescript(a: &App, file: &str, text: &str) -> PathBuf {
    let path = a.root.join(file);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, text).unwrap();
    std::fs::canonicalize(path).unwrap()
}

fn at(a: &mut App, file: &str, line: usize, word: &str) {
    a.jump_to(&a.root.join(file), line);
    a.col = a.line_str().find(word).unwrap_or(0);
    a.sync_want_x();
}

fn review(a: &mut App, empty: &[&str], moved: Option<(&str, &str)>, open: Option<&str>) {
    review_branch(a, empty, moved);
    review_open(a, open);
}

fn review_branch(a: &App, empty: &[&str], moved: Option<(&str, &str)>) {
    let dir = &a.root;
    let git = |args: &[&str]| {
        let out = std::process::Command::new("git")
            .arg("-C")
            .arg(dir)
            .args(args)
            .output()
            .unwrap();
        assert!(out.status.success(), "git {args:?}");
    };
    git(&["init", "-q", "-b", "main"]);
    git(&["config", "user.email", "t@t"]);
    git(&["config", "user.name", "t"]);
    git(&["add", "."]);
    git(&["commit", "-q", "-m", "base"]);
    git(&["switch", "-q", "-c", "feature"]);
    let store = std::fs::read_to_string(dir.join("store.py")).unwrap();
    let store = store.replace("load_config(", "load_settings(").replace(
        "    def remove",
        "    def count(self) -> int:\n        return len(self.notes)\n\n    def remove",
    );
    std::fs::write(dir.join("store.py"), store).unwrap();
    std::fs::write(dir.join("tags.py"), "TAGS = [\"work\", \"home\"]\n").unwrap();
    std::fs::remove_file(dir.join("Makefile")).unwrap();
    for name in empty {
        std::fs::write(dir.join(name), "").unwrap();
    }
    if let Some((from, to)) = moved {
        std::fs::create_dir_all(dir.join(to).parent().unwrap()).unwrap();
        std::fs::rename(dir.join(from), dir.join(to)).unwrap();
    }
    git(&["add", "-A"]);
    git(&["commit", "-q", "-m", "work"]);
}

fn review_open(a: &mut App, open: Option<&str>) {
    let dir = a.root.clone();
    let review = crate::git::Review::open(&dir, None, None).unwrap();
    let (_, files) = crate::tree::build(&dir, false);
    let paths: Vec<PathBuf> = review.files.iter().map(|f| f.path.clone()).collect();
    let mut new = App::new(
        dir.clone(),
        crate::tree::from_listing(&paths),
        files,
        open.map_or_else(Buffer::empty, |f| Buffer::load(&dir.join(f)).unwrap()),
        None,
    );
    (new.theme, new.theme_dir) = (a.theme.clone(), None);
    (new.view_w, new.view_h) = (a.view_w, a.view_h);
    new.no_external();
    new.start_review(review);
    *a = new;
}

fn notes(state: &str) -> PathBuf {
    let dir = std::env::temp_dir()
        .join(format!("merl-snapshots-{}", std::process::id()))
        .join(state)
        .join("notes");
    drop(std::fs::remove_dir_all(&dir));
    std::fs::create_dir_all(dir.join("tests")).unwrap();
    for (name, text) in crate::tutor::SAMPLE_FILES {
        std::fs::write(dir.join(name), text).unwrap();
    }
    dir
}

fn frame(
    state: &State,
    theme: &str,
    (w, h): (u16, u16),
) -> (Terminal<TestBackend>, Option<Position>) {
    let dir = notes(state.0);
    let (tree, files) = crate::tree::build(&dir, false);
    let mut a = App::new(dir, tree, files, Buffer::empty(), None);
    (a.theme, a.theme_dir) = (theme.to_owned(), None);
    a.no_external();
    let mut terminal = Terminal::new(TestBackend::new(w, h)).unwrap();
    let draw = |t: &mut Terminal<TestBackend>, a: &mut App| {
        let theme = crate::theme::load_from(None, a.shown_theme()).unwrap();
        t.draw(|f| super::draw(f, a, &theme)).unwrap();
    };
    draw(&mut terminal, &mut a);
    (state.1)(&mut a);
    if let Some(p) = &mut a.picker {
        p.settle();
    }
    draw(&mut terminal, &mut a);
    while a.parsing() {
        a.parse_more();
    }
    draw(&mut terminal, &mut a);
    drop(std::fs::remove_dir_all(a.root.parent().unwrap()));
    (terminal, a.cursor_cell)
}

fn text(t: &Terminal<TestBackend>) -> String {
    let buf = t.backend().buffer();
    let mut out = String::new();
    for y in 0..buf.area.height {
        let mut row = String::new();
        let mut skip = 0;
        for x in 0..buf.area.width {
            if skip > 0 {
                skip -= 1;
                continue;
            }
            let s = buf[(x, y)].symbol();
            skip = crate::wrap::width(s).saturating_sub(1);
            row.push_str(s);
        }
        out += row.trim_end();
        out.push('\n');
    }
    out
}

fn styles(t: &Terminal<TestBackend>) -> String {
    let buf = t.backend().buffer();
    let mut seen: Vec<String> = Vec::new();
    let mut grid = String::new();
    for y in 0..buf.area.height {
        for x in 0..buf.area.width {
            let c = &buf[(x, y)];
            let mut style = format!("fg {} bg {}", hex(c.fg), hex(c.bg));
            if !c.modifier.is_empty() {
                let _ = write!(style, " {:?}", c.modifier);
            }
            let i = seen.iter().position(|s| *s == style).unwrap_or_else(|| {
                seen.push(style);
                seen.len() - 1
            });
            grid.push(CODES.chars().nth(i).expect("more styles than codes"));
        }
        grid.push('\n');
    }
    for (code, style) in CODES.chars().zip(&seen) {
        let _ = writeln!(grid, "{code} {style}");
    }
    grid
}

fn hex(c: Color) -> String {
    match c {
        Color::Rgb(r, g, b) => format!("#{r:02x}{g:02x}{b:02x}"),
        c => format!("{c:?}").to_lowercase(),
    }
}

fn cursor(at: Option<Position>) -> String {
    at.map_or_else(
        || "cursor hidden".to_owned(),
        |p| format!("cursor {},{}", p.x, p.y),
    )
}

fn render(state: &State) -> String {
    let mut out = format!("merl snapshot: {}\n", state.0);
    for &size in SIZES {
        let mut first = String::new();
        for &theme in THEMES {
            let (t, at) = frame(state, theme, size);
            let (text, head) = (text(&t), format!("{}x{} {theme}", size.0, size.1));
            if first.is_empty() || text != first {
                let _ = write!(out, "\n==== {head} text, {}\n{text}", cursor(at));
                first = text;
            }
            let _ = write!(out, "\n==== {head} styles\n{}", styles(&t));
        }
    }
    out
}

fn dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/snapshots")
}

fn diff(old: &str, new: &str) -> String {
    let (a, b): (Vec<&str>, Vec<&str>) = (old.lines().collect(), new.lines().collect());
    let mut lcs = vec![vec![0u32; b.len() + 1]; a.len() + 1];
    for i in (0..a.len()).rev() {
        for j in (0..b.len()).rev() {
            lcs[i][j] = if a[i] == b[j] {
                lcs[i + 1][j + 1] + 1
            } else {
                lcs[i + 1][j].max(lcs[i][j + 1])
            };
        }
    }
    let (mut i, mut j, mut out, mut n) = (0, 0, String::new(), 0);
    let (mut head, mut said) = ("", "");
    while (i < a.len() || j < b.len()) && n < 60 {
        if let Some(line) = b.get(j).filter(|l| l.starts_with("====")) {
            head = line;
        }
        if i < a.len() && j < b.len() && a[i] == b[j] {
            (i, j) = (i + 1, j + 1);
            continue;
        }
        if head != said {
            let _ = writeln!(out, "{head}");
            said = head;
        }
        if i < a.len() && (j == b.len() || lcs[i + 1][j] >= lcs[i][j + 1]) {
            let _ = writeln!(out, "-{:4} {}", i + 1, a[i]);
            i += 1;
        } else {
            let _ = writeln!(out, "+{:4} {}", j + 1, b[j]);
            j += 1;
        }
        n += 1;
    }
    out
}

fn check(name: &str) {
    let state = STATES.iter().find(|s| s.0 == name).unwrap();
    let path = dir().join(format!("{name}.txt"));
    let got = render(state);
    if std::env::var_os("MERL_UPDATE_SNAPSHOTS").is_some_and(|v| v == "1") {
        std::fs::create_dir_all(dir()).unwrap();
        std::fs::write(&path, &got).unwrap();
        return;
    }
    let want = std::fs::read_to_string(&path).unwrap_or_default();
    assert!(
        got == want,
        "the {name} screen changed; if on purpose, `MERL_UPDATE_SNAPSHOTS=1 cargo test \
         snapshots` and commit tests/snapshots/{name}.txt\n{}",
        diff(&want, &got)
    );
}

macro_rules! snapshots {
    ($($test:ident: $name:literal,)*) => {
        $(#[test]
        fn $test() {
            check($name);
        })*

        #[test]
        fn snapshots_match_the_states() {
            let tested = [$($name),*];
            let states: Vec<&str> = STATES.iter().map(|s| s.0).collect();
            assert_eq!(states, tested, "every state has its test");
            let mut files: Vec<String> = std::fs::read_dir(dir())
                .unwrap()
                .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
                .collect();
            files.sort();
            let mut want: Vec<String> = states.iter().map(|s| format!("{s}.txt")).collect();
            want.sort();
            assert_eq!(files, want, "a golden file without its state, or none for one");
        }
    };
}

snapshots! {
    snapshot_start: "start",
    snapshot_code: "code",
    snapshot_tree: "tree",
    snapshot_help: "help",
    snapshot_files: "files",
    snapshot_files_recent: "files-recent",
    snapshot_files_recent_typed: "files-recent-typed",
    snapshot_search: "search",
    snapshot_symbols: "symbols",
    snapshot_usages: "usages",
    snapshot_definitions: "definitions",
    snapshot_definition_jump: "definition-jump",
    snapshot_served_list: "served-list",
    snapshot_served_loading: "served-loading",
    snapshot_served_list_long_name: "served-list-long-name",
    snapshot_served_loading_long_name: "served-loading-long-name",
    snapshot_recorded_list: "recorded-list",
    snapshot_recorded_jump: "recorded-jump",
    snapshot_themes: "themes",
    snapshot_goto: "goto",
    snapshot_find: "find",
    snapshot_new_file: "new-file",
    snapshot_edit: "edit",
    snapshot_selection: "selection",
    snapshot_fold: "fold",
    snapshot_nowrap: "nowrap",
    snapshot_preview: "preview",
    snapshot_preview_csv: "preview-csv",
    snapshot_preview_jsonl: "preview-jsonl",
    snapshot_image: "image",
    snapshot_review: "review",
    snapshot_review_notes: "review-notes",
    snapshot_review_thread: "review-thread",
    snapshot_review_skipped: "review-skipped",
    snapshot_review_empty: "review-empty",
    snapshot_review_rename: "review-rename",
    snapshot_review_rename_edited: "review-rename-edited",
    snapshot_tutor: "tutor",
    snapshot_tutor_card: "tutor-card",
    snapshot_drill: "drill",
}
