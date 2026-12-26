use std::os::unix::fs::{PermissionsExt, symlink};
use std::process::Command;

use super::*;

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("merl-servers-{name}-{}", std::process::id()));
    drop(std::fs::remove_dir_all(&dir));
    std::fs::create_dir_all(&dir).unwrap();
    dir.canonicalize().unwrap()
}

fn program(path: &Path) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, "#!/bin/sh\n").unwrap();
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).unwrap();
}

fn machine(dir: &Path, path: &[&str]) -> Machine {
    let path = std::env::join_paths(path.iter().map(|p| dir.join(p))).unwrap();
    Machine {
        home: Some(dir.join("home")),
        env: vec![
            ("PATH".into(), path),
            ("RUSTUP_TOOLCHAIN".into(), "stable".into()),
            ("CARGO".into(), "/bin/cargo".into()),
            ("LANG".into(), "C".into()),
        ],
        toolchains: vec![dir.join("toolchain"), dir.join("bin")],
        config: HashMap::new(),
    }
}

fn server(found: Found) -> Server {
    match found {
        Found::Server(s) => *s,
        other => panic!("{other:?}"),
    }
}

const PYTHON: &Language = &LANGUAGES[0];
const RUST: &Language = &LANGUAGES[1];
const JAVASCRIPT: &Language = &LANGUAGES[3];
const GO: &Language = &LANGUAGES[4];
const LUA: &Language = &LANGUAGES[5];
const BASH: &Language = &LANGUAGES[6];
const SWIFT: &Language = &LANGUAGES[7];
const PHP: &Language = &LANGUAGES[8];
const DART: &Language = &LANGUAGES[9];
const RUBY: &Language = &LANGUAGES[10];
const CSHARP: &Language = &LANGUAGES[15];

fn zed(dir: &Path) -> PathBuf {
    Machine {
        home: Some(dir.join("home")),
        ..machine(dir, &[])
    }
    .zed()
    .unwrap()
}

#[test]
fn nothing_found_names_every_program_and_every_place_in_order() {
    let dir = scratch("missing");
    let m = machine(&dir, &["bin", "usr"]);
    let Found::Missing { names, looked } = find(PYTHON, &dir.join("project"), &m) else {
        panic!("found one");
    };
    assert_eq!(
        names,
        [
            "basedpyright-langserver",
            "pyright-langserver",
            "ty",
            "pylsp"
        ]
    );
    let home = dir.join("home");
    assert_eq!(
        looked,
        [
            dir.join("bin"),
            dir.join("usr"),
            home.join(".local/share/nvim/mason/bin"),
            zed(&dir),
            dir.join("toolchain"),
        ],
        "the toolchain folder already on PATH is looked in once"
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_first_program_of_the_list_wins_wherever_it_is() {
    let dir = scratch("order");
    let project = dir.join("project");
    program(&dir.join("bin/pylsp"));
    program(&dir.join("toolchain/pyright-langserver"));
    let m = machine(&dir, &["bin"]);
    let s = server(find(PYTHON, &project, &m));
    assert_eq!(s.program, dir.join("toolchain/pyright-langserver"));
    assert_eq!(s.args, ["--stdio"]);
    program(&dir.join("bin/pyright-langserver"));
    let s = server(find(PYTHON, &project, &m));
    assert_eq!(s.program, dir.join("bin/pyright-langserver"), "PATH first");
    std::fs::write(dir.join("bin/basedpyright-langserver"), "not executable").unwrap();
    assert_eq!(server(find(PYTHON, &project, &m)).program, s.program);
    program(&dir.join("home/.local/share/nvim/mason/bin/basedpyright-langserver"));
    let s = server(find(PYTHON, &project, &m));
    assert_eq!(
        s.program,
        dir.join("home/.local/share/nvim/mason/bin/basedpyright-langserver")
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_server_the_tree_brings_never_wins_over_the_reader_s() {
    let dir = scratch("tree");
    let project = dir.join("project");
    program(&project.join("node_modules/.bin/rust-analyzer"));
    program(&dir.join("bin/rust-analyzer"));
    let m = machine(&dir, &["bin"]);
    assert_eq!(
        server(find(RUST, &project, &m)).program,
        dir.join("bin/rust-analyzer")
    );
    program(&project.join(".venv/bin/python"));
    program(&project.join(".venv/bin/basedpyright-langserver"));
    program(&dir.join("bin/pyright-langserver"));
    let s = server(find(PYTHON, &project, &m));
    assert_eq!(
        (s.program, s.python_path),
        (
            dir.join("bin/pyright-langserver"),
            Some(project.join(".venv/bin/python"))
        ),
        "the venv still names the interpreter"
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_server_only_in_the_tree_is_missing_until_its_folder_is_on_path() {
    let dir = scratch("tree-only");
    let project = dir.join("project");
    program(&project.join("node_modules/.bin/rust-analyzer"));
    program(&project.join(".venv/bin/python"));
    program(&project.join(".venv/bin/pylsp"));
    program(&dir.join("plain/venv/bin/python"));
    program(&dir.join("plain/venv/bin/pylsp"));
    program(&dir.join("active/bin/python"));
    program(&dir.join("active/bin/pylsp"));
    let mut m = machine(&dir, &["bin"]);
    m.env
        .push(("VIRTUAL_ENV".into(), dir.join("active").into()));
    let readers = vec![
        dir.join("bin"),
        dir.join("home/.local/share/nvim/mason/bin"),
        zed(&dir),
        dir.join("toolchain"),
    ];
    let missing = |lang: &Language, root: &Path, m: &Machine| match find(lang, root, m) {
        Found::Missing { names, looked } => (names, looked),
        other => panic!("{root:?}: {other:?}"),
    };
    assert_eq!(
        missing(RUST, &project, &m),
        (vec!["rust-analyzer".to_owned()], readers.clone())
    );
    for root in [&project, &dir.join("plain"), &dir.join("no-venv")] {
        assert_eq!(missing(PYTHON, root, &m).1, readers, "{root:?}");
    }
    m.config
        .insert("python".into(), ServerSetting::Command("pylsp".into()));
    assert_eq!(
        missing(PYTHON, &project, &m),
        (vec!["pylsp".to_owned()], readers),
        "a bare name in [servers]"
    );
    let m = machine(&dir, &["project/.venv/bin", "project/node_modules/.bin"]);
    assert_eq!(
        server(find(PYTHON, &project, &m)).program,
        project.join(".venv/bin/pylsp")
    );
    assert_eq!(
        server(find(RUST, &project, &m)).program,
        project.join("node_modules/.bin/rust-analyzer")
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_name_on_path_is_resolved_to_the_program_behind_it() {
    let dir = scratch("real");
    let based = dir.join("node_modules/basedpyright/langserver.index.js");
    program(&based);
    std::fs::create_dir_all(dir.join("bin")).unwrap();
    symlink(&based, dir.join("bin/pyright-langserver")).unwrap();
    let s = server(find(PYTHON, &dir.join("project"), &machine(&dir, &["bin"])));
    assert_eq!(s.program, dir.join("bin/pyright-langserver"));
    assert_eq!(s.real, based);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_config_names_the_command_or_turns_the_language_off() {
    let dir = scratch("config");
    program(&dir.join("bin/rust-analyzer"));
    program(&dir.join("toolchain/my-ra"));
    program(&dir.join("abs/ra"));
    let mut m = machine(&dir, &["bin"]);
    let project = dir.join("project");
    assert_eq!(
        server(find(RUST, &project, &m)).program,
        dir.join("bin/rust-analyzer")
    );
    m.config.insert(
        "rust".into(),
        ServerSetting::Command("my-ra --log x".into()),
    );
    let s = server(find(RUST, &project, &m));
    assert_eq!(
        (s.program, s.args),
        (
            dir.join("toolchain/my-ra"),
            vec!["--log".into(), "x".into()]
        )
    );
    let abs = dir.join("abs/ra").display().to_string();
    m.config.insert("rust".into(), ServerSetting::Command(abs));
    assert_eq!(server(find(RUST, &project, &m)).program, dir.join("abs/ra"));
    m.config
        .insert("rust".into(), ServerSetting::Command("gone".into()));
    let Found::Missing { names, .. } = find(RUST, &project, &m) else {
        panic!("found gone");
    };
    assert_eq!(names, ["gone"]);
    m.config.insert("rust".into(), ServerSetting::On(false));
    assert_eq!(find(RUST, &project, &m), Found::Off);
    m.config.insert("rust".into(), ServerSetting::On(true));
    assert_eq!(
        server(find(RUST, &project, &m)).program,
        dir.join("bin/rust-analyzer")
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn zed_s_newest_version_is_taken() {
    let dir = scratch("zed");
    let ra = zed(&dir).join("rust-analyzer");
    program(&ra.join("rust-analyzer-0.3.9"));
    program(&ra.join("rust-analyzer-0.3.10"));
    program(&ra.join("rust-analyzer-0.3.11.metadata"));
    std::fs::create_dir_all(ra.join("rust-analyzer-0.2.0")).unwrap();
    let m = machine(&dir, &[]);
    assert_eq!(
        server(find(RUST, &dir, &m)).program,
        ra.join("rust-analyzer-0.3.10")
    );
    program(&zed(&dir).join("rust-analyzer/rust-analyzer-2025-01-20"));
    let dated = server(find(RUST, &dir, &m));
    assert_eq!(dated.program, ra.join("rust-analyzer-2025-01-20"));
    assert_eq!(dated.name, "rust-analyzer");
    let npm = zed(&dir).join("basedpyright/node_modules/.bin/basedpyright-langserver");
    program(&npm);
    assert_eq!(server(find(PYTHON, &dir, &m)).program, npm);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_server_does_not_inherit_cargo_s_toolchain() {
    let dir = scratch("env");
    program(&dir.join("bin/rust-analyzer"));
    let s = server(find(RUST, &dir, &machine(&dir, &["bin"])));
    let keys: Vec<_> = s.env.iter().map(|(k, _)| k.to_str().unwrap()).collect();
    assert_eq!(keys, ["PATH", "LANG"]);
    assert_eq!((s.root, s.python_path), (dir.clone(), None));
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn python_gets_the_project_s_interpreter() {
    let dir = scratch("venv");
    let project = dir.join("project");
    program(&dir.join("bin/pylsp"));
    let mut m = machine(&dir, &["bin"]);
    assert_eq!(server(find(PYTHON, &project, &m)).python_path, None);
    program(&dir.join("active/bin/python"));
    m.env
        .push(("VIRTUAL_ENV".into(), dir.join("active").into()));
    let python = |m: &Machine| server(find(PYTHON, &project, m)).python_path.unwrap();
    assert_eq!(python(&m), dir.join("active/bin/python"));
    program(&project.join("venv/bin/python"));
    assert_eq!(python(&m), project.join("venv/bin/python"));
    program(&project.join(".venv/bin/python"));
    assert_eq!(python(&m), project.join(".venv/bin/python"));
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn each_language_s_server_is_launched_as_its_row_says() {
    let dir = scratch("launch");
    let project = dir.join("project");
    for name in [
        "pylsp",
        "rust-analyzer",
        "typescript-language-server",
        "gopls",
        "lua-language-server",
        "bash-language-server",
        "sourcekit-lsp",
        "intelephense",
        "dart",
        "solargraph",
        "csharp-ls",
    ] {
        program(&dir.join("bin").join(name));
    }
    let m = machine(&dir, &["bin"]);
    let python = server(find(PYTHON, &project, &m));
    let no_venv = json!({ "python": { "pythonPath": null } });
    assert_eq!((python.options, python.settings), (Value::Null, no_venv));
    program(&project.join(".venv/bin/python"));
    let venv = json!({ "python": { "pythonPath": project.join(".venv/bin/python") } });
    assert_eq!(server(find(PYTHON, &project, &m)).settings, venv);
    let rust = server(find(RUST, &project, &m));
    assert_eq!(
        (rust.options, rust.settings),
        (json!({ "files": { "watcher": "server" } }), Value::Null),
        "rust-analyzer keeps its own watcher: merl's misses what it used to see"
    );
    let ts = server(find(&TYPESCRIPT, &project, &m));
    assert_eq!(
        ts.options,
        json!({
            "tsserver": { "useSyntaxServer": "never" },
            "disableAutomaticTypingAcquisition": true,
        }),
        "typescript-language-server's: no syntax-only server answering while the project loads"
    );
    assert_eq!(
        ts.settings,
        json!({
            "typescript": {
                "tsserver": { "useSyntaxServer": "never" },
                "disableAutomaticTypeAcquisition": true,
            },
            "vtsls": { "autoUseWorkspaceTsdk": true },
        }),
        "vtsls's the same, and no pythonPath beside the project's venv"
    );
    for (lang, name, args) in [
        (GO, "gopls", &[][..]),
        (LUA, "lua-language-server", &[]),
        (SWIFT, "sourcekit-lsp", &[]),
        (BASH, "bash-language-server", &["start"]),
        (PHP, "intelephense", &["--stdio"]),
        (DART, "dart", &["language-server"]),
        (RUBY, "solargraph", &["stdio"]),
        (CSHARP, "csharp-ls", &[]),
    ] {
        let s = server(find(lang, &project, &m));
        assert_eq!(
            (s.name.as_str(), s.args, s.options, s.settings),
            (
                name,
                args.iter().map(OsString::from).collect::<Vec<_>>(),
                Value::Null,
                Value::Null
            ),
            "{name} as it comes, as the bench's referees start it: what was measured"
        );
    }
    assert_eq!(
        (LANGUAGES.iter())
            .filter(|l| l.ready == Ready::Quiescent)
            .map(|l| l.name)
            .collect::<Vec<_>>(),
        ["Rust"],
        "rust-analyzer alone is asked once quiescent, the others once initialized"
    );
    let not_utf8: &OsStr =
        std::os::unix::ffi::OsStrExt::from_bytes(b"/home/u/\xff/.venv/bin/python");
    let not_utf8 = Path::new(not_utf8);
    assert_eq!(
        (PYTHON.settings)(Some(not_utf8)),
        json!({ "python": { "pythonPath": null } }),
        "an interpreter whose path is not UTF-8 is not sent, and merl --servers does not panic"
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn both_languages_get_typescript_language_server_and_vtsls_only_when_named() {
    let dir = scratch("typescript");
    let project = dir.join("project");
    let mut m = machine(&dir, &["bin"]);
    program(&dir.join("bin/vtsls"));
    let Found::Missing { names, .. } = find(&TYPESCRIPT, &project, &m) else {
        panic!("vtsls is not in the list");
    };
    assert_eq!(names, ["typescript-language-server"]);
    program(&dir.join("toolchain/typescript-language-server"));
    let ts = server(find(&TYPESCRIPT, &project, &m));
    assert_eq!(
        (ts.name.as_str(), ts.args.as_slice()),
        ("typescript-language-server", &["--stdio".into()][..])
    );
    assert_eq!(server(find(JAVASCRIPT, &project, &m)), ts);
    m.config.insert(
        "typescript".into(),
        ServerSetting::Command("vtsls --stdio".into()),
    );
    let vtsls = server(find(JAVASCRIPT, &project, &m));
    assert_eq!(
        (vtsls.program, vtsls.settings),
        (dir.join("bin/vtsls"), ts.settings),
        "with the syntax-only server off too"
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn typescript_and_javascript_are_two_names_for_one_server() {
    let row = |file: &str, text: &str| language(Path::new(file), text).map(|l| (l.name, l.key));
    for file in ["a.ts", "a.tsx", "a.mts", "a.cts"] {
        assert_eq!(row(file, ""), Some(("TypeScript", "typescript")), "{file}");
    }
    for file in ["a.js", "a.jsx", "a.mjs", "a.cjs"] {
        assert_eq!(row(file, ""), Some(("JavaScript", "typescript")), "{file}");
    }
    assert_eq!(
        row("bin/cli", "#!/usr/bin/env node\n"),
        Some(("JavaScript", "typescript"))
    );
    assert_eq!(row("bin/cli", ""), None);
}

#[test]
fn c_c_plus_plus_and_objective_c_share_clangd_told_where_the_compile_commands_are() {
    let row = |file: &str, text: &str| language(Path::new(file), text).map(|l| (l.name, l.key));
    for (file, name) in [
        ("a.c", "C"),
        ("a.h", "C++"),
        ("a.cpp", "C++"),
        ("a.hh", "C++"),
        ("a.m", "Objective-C"),
        ("a.mm", "Objective-C++"),
    ] {
        assert_eq!(row(file, ""), Some((name, "c")), "{file}");
    }
    assert_eq!(row("a.m", "function y = f(x)\nend\n"), None, "MATLAB");
    let dir = scratch("clangd");
    let project = dir.join("project");
    program(&dir.join("bin/clangd"));
    let m = machine(&dir, &["bin"]);
    let clangd = server(find(&C, &project, &m));
    assert_eq!(
        (clangd.name.as_str(), clangd.args.as_slice()),
        ("clangd", &[][..])
    );
    assert_eq!(
        (clangd.options, clangd.settings),
        (Value::Null, Value::Null)
    );
    let lacking = |file: &str| (C.lacking)(&project, &project.join(file));
    assert_eq!(lacking("src/a.c"), Some("no compile commands"));
    let write = |file: &str| {
        let file = project.join(file);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, "[]").unwrap();
    };
    write("vendor/build/compile_commands.json");
    assert_eq!(
        (lacking("vendor/z.c"), lacking("src/a.c")),
        (None, Some("no compile commands")),
        "clangd finds a build/ beside any folder above the file"
    );
    write("lib/build/compile_flags.txt");
    assert_eq!(
        lacking("lib/l.c"),
        Some("no compile commands"),
        "clangd reads no compile_flags.txt in build/"
    );
    write("src/compile_flags.txt");
    assert_eq!(
        lacking("src/a.c"),
        None,
        "but one beside the file's folders"
    );
    write("build/compile_commands.json");
    assert_eq!(
        server(find(&C, &project, &m)).options,
        Value::Null,
        "clangd looks in build/ by itself, and keeps looking beside each file"
    );
    std::fs::remove_dir_all(project.join("build")).unwrap();
    write("cmake-build-debug/compile_commands.json");
    assert_eq!(
        server(find(&C, &project, &m)).options,
        json!({ "compilationDatabasePath": project.join("cmake-build-debug") }),
        "never in cmake-build-*/ or out/"
    );
    assert_eq!(lacking("tests/t.c"), None);
    for folder in ["vendor", "lib", "src"] {
        std::fs::remove_dir_all(project.join(folder)).unwrap();
    }
    assert_eq!(C.ready, Ready::Initialized);
    std::fs::write(project.join("a.c"), "\n").unwrap();
    std::fs::write(project.join("a.cpp"), "\n").unwrap();
    std::fs::write(project.join("a.mm"), "\n").unwrap();
    std::fs::write(project.join("f.m"), "function y = f(x)\nend\n").unwrap();
    std::fs::write(project.join("g.m"), b"\n% M\xfcller\ny = 1;\n").unwrap();
    assert_eq!(
        listing(&project, false, &m),
        format!(
            "C          clangd  {}/bin/clangd\nC++        the same as C\nObjective-C++ the same as C\n",
            dir.display()
        ),
        "MATLAB's f.m is no Objective-C, nor its Latin-1 g.m"
    );
    std::fs::create_dir_all(project.join("ios")).unwrap();
    std::fs::write(project.join("ios/App.m"), "#import \"App.h\"\n").unwrap();
    assert_eq!(
        listing(&project.join("ios"), false, &m),
        format!("Objective-C clangd  {}/bin/clangd\n", dir.display())
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

#[cfg(target_os = "linux")]
#[test]
fn a_root_whose_path_is_not_utf_8_tells_clangd_no_folder_and_does_not_panic() {
    let dir = scratch("not-utf-8");
    let name: &OsStr = std::os::unix::ffi::OsStrExt::from_bytes(b"\xff");
    let project = dir.join(name);
    std::fs::create_dir_all(project.join("out")).unwrap();
    std::fs::write(project.join("out/compile_commands.json"), "[]").unwrap();
    assert_eq!((C.options)(&project), Value::Null);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_client_s_bench_launches_each_server_as_merl_does() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/lsp-bench/servers.json");
    let bench: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    for lang in LANGUAGES {
        let spec = &bench[lang.key];
        let cmd: Vec<&str> = (spec["cmd"].as_array().unwrap().iter())
            .filter_map(Value::as_str)
            .collect();
        assert!(
            (lang.programs.iter()).any(|(p, args)| [&[*p][..], args].concat() == cmd),
            "{cmd:?}"
        );
        assert_eq!(spec["quiescent"] == true, lang.ready == Ready::Quiescent);
        let options = Some((lang.options)(Path::new("/nowhere"))).filter(|o| !o.is_null());
        assert_eq!(
            spec["options"],
            options.unwrap_or_else(|| json!({})),
            "{}",
            lang.key
        );
        assert_eq!(spec["settings"], (lang.settings)(None), "{}", lang.key);
    }
}

fn git(dir: &Path, args: &[&str]) {
    let out = Command::new("git")
        .current_dir(dir)
        .args(args)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn a_worktree_of_a_nested_project_borrows_the_main_checkout_s_venv_beside_it() {
    let dir = scratch("nested");
    let main = dir.join("main");
    std::fs::create_dir_all(main.join("backend")).unwrap();
    std::fs::write(main.join("backend/pyproject.toml"), "").unwrap();
    git(&main, &["init", "-q"]);
    git(&main, &["add", "backend"]);
    let commit = [
        "-c",
        "user.name=t",
        "-c",
        "user.email=t@t",
        "commit",
        "-qm",
        "x",
    ];
    git(&main, &commit);
    git(&main, &["worktree", "add", "-q", "--detach", "../wt"]);
    program(&dir.join("bin/pyright-langserver"));
    program(&main.join(".venv/bin/python"));
    program(&main.join("backend/.venv/bin/python"));
    let m = machine(&dir, &["bin"]);
    let s = server(find(PYTHON, &dir.join("wt/backend"), &m));
    assert_eq!(s.python_path, Some(main.join("backend/.venv/bin/python")));
    assert!(s.borrowed.is_some());
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_worktree_borrows_the_main_checkout_s_venv_and_maps_answers_back() {
    let dir = scratch("worktree");
    let main = dir.join("main");
    std::fs::create_dir_all(main.join("src/pkg")).unwrap();
    std::fs::write(main.join("src/pkg/db.py"), "x = 1\n").unwrap();
    std::fs::write(main.join("only_main.py"), "\n").unwrap();
    git(&main, &["init", "-q"]);
    git(&main, &["add", "src"]);
    git(
        &main,
        &[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "commit",
            "-qm",
            "x",
        ],
    );
    git(&main, &["worktree", "add", "-q", "--detach", "../wt"]);
    let wt = dir.join("wt");
    program(&dir.join("bin/pyright-langserver"));
    let m = machine(&dir, &["bin"]);
    assert_eq!(
        server(find(PYTHON, &wt, &m)).python_path,
        None,
        "no venv anywhere"
    );
    program(&main.join(".venv/bin/python"));
    program(&main.join(".venv/bin/basedpyright-langserver"));
    let s = server(find(PYTHON, &wt.join("src"), &m));
    assert_eq!(s.python_path, Some(main.join(".venv/bin/python")));
    assert_eq!(
        s.program,
        dir.join("bin/pyright-langserver"),
        "never a server from the borrowed venv (#1684)"
    );
    let borrowed = s.borrowed.unwrap();
    assert_eq!(
        borrowed,
        Borrowed {
            main: main.clone(),
            worktree: wt.clone()
        }
    );
    assert_eq!(
        borrowed.in_worktree(&main.join("src/pkg/db.py")),
        Some(wt.join("src/pkg/db.py"))
    );
    let library = ".venv/lib/python3.12/site-packages/click/core.py";
    let site = main.join(library);
    std::fs::create_dir_all(site.parent().unwrap()).unwrap();
    std::fs::write(&site, "x = 1\n").unwrap();
    assert_eq!(borrowed.in_worktree(&site), None);
    assert_eq!(borrowed.in_worktree(&main.join("only_main.py")), None);
    assert_eq!(borrowed.in_worktree(&dir.join("elsewhere.py")), None);
    program(&dir.join("bin/rust-analyzer"));
    let rust = server(find(RUST, &wt, &m));
    assert_eq!((rust.python_path, rust.borrowed), (None, None));
    assert_eq!(server(find(PYTHON, &main, &m)).borrowed, None, "its own");
    symlink(main.join(".venv"), wt.join(".venv")).unwrap();
    let linked = server(find(PYTHON, &wt, &m));
    assert_eq!(
        (linked.python_path, linked.borrowed),
        (Some(wt.join(".venv/bin/python")), Some(borrowed.clone())),
        "a review folder links the main checkout's .venv in (git::check_out_folder)"
    );
    assert_eq!(
        borrowed.in_worktree(&site),
        Some(wt.join(library)),
        "a library file is reached through the link"
    );
    std::fs::remove_file(wt.join(".venv")).unwrap();
    program(&wt.join(".venv/bin/python"));
    let s = server(find(PYTHON, &wt, &m));
    assert_eq!(
        (s.python_path, s.borrowed),
        (Some(wt.join(".venv/bin/python")), None)
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_review_folder_inside_the_main_checkout_s_git_dir_is_not_the_main_checkout() {
    let dir = scratch("folder");
    let main = dir.join("main");
    std::fs::create_dir_all(main.join("pkg")).unwrap();
    std::fs::write(main.join("pkg/db.py"), "x = 1\n").unwrap();
    git(&main, &["init", "-q"]);
    git(&main, &["add", "pkg"]);
    git(
        &main,
        &[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "commit",
            "-qm",
            "x",
        ],
    );
    let wt = main.join(".git/merl/branches/b/wt");
    git(
        &main,
        &["worktree", "add", "-q", "--detach", wt.to_str().unwrap()],
    );
    program(&dir.join("bin/pylsp"));
    let m = machine(&dir, &["bin"]);
    program(&wt.join(".venv/bin/python"));
    assert_eq!(server(find(PYTHON, &wt, &m)).borrowed, None, "its own venv");
    std::fs::remove_dir_all(wt.join(".venv")).unwrap();
    program(&main.join(".venv/bin/python"));
    symlink(main.join(".venv"), wt.join(".venv")).unwrap();
    let borrowed = server(find(PYTHON, &wt, &m)).borrowed.unwrap();
    assert_eq!(
        borrowed.in_worktree(&main.join("pkg/db.py")),
        Some(wt.join("pkg/db.py"))
    );
    assert_eq!(
        borrowed.in_worktree(&wt.join("pkg/db.py")),
        None,
        "already there"
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_usual_toolchain_folders_are_the_home_s_and_homebrew_s() {
    let m = Machine::here(HashMap::new());
    let home = m.home.clone().unwrap();
    assert_eq!(
        m.toolchains,
        [
            home.join(".cargo/bin"),
            home.join("go/bin"),
            home.join(".local/bin"),
            PathBuf::from("/opt/homebrew/bin"),
            PathBuf::from("/usr/local/bin"),
        ]
    );
}

#[test]
fn the_listing_names_each_language_s_server_or_every_place_looked() {
    let dir = scratch("listing");
    let main = dir.join("main");
    std::fs::create_dir_all(&main).unwrap();
    std::fs::write(main.join("a.py"), "\n").unwrap();
    git(&main, &["init", "-q"]);
    git(&main, &["add", "a.py"]);
    git(
        &main,
        &[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "commit",
            "-qm",
            "x",
        ],
    );
    let m = machine(&dir, &["bin"]);
    std::fs::create_dir_all(dir.join("empty")).unwrap();
    assert_eq!(
        listing(&dir.join("empty"), false, &m),
        "no Python, Rust, TypeScript, JavaScript, Go, Lua, Bash, Swift, PHP, Dart, Ruby, C, C++, Objective-C, Objective-C++ or C# files here\n"
    );
    git(&main, &["worktree", "add", "-q", "--detach", "../wt"]);
    let wt = dir.join("wt");
    std::fs::write(wt.join("lib.rs"), "\n").unwrap();
    std::fs::write(wt.join("ui.ts"), "\n").unwrap();
    program(&main.join(".venv/bin/python"));
    program(&main.join(".venv/bin/basedpyright-langserver"));
    let based = dir.join("node_modules/basedpyright/langserver.index.js");
    program(&based);
    std::fs::create_dir_all(dir.join("bin")).unwrap();
    symlink(&based, dir.join("bin/pyright-langserver")).unwrap();
    let (d, mn) = (dir.display(), main.display());
    let zed = zed(&dir);
    assert_eq!(
        listing(&wt, false, &m),
        format!(
            "Python     pyright-langserver  {d}/bin/pyright-langserver
           runs {d}/node_modules/basedpyright/langserver.index.js
           python {mn}/.venv/bin/python
           borrowed from the main checkout {mn}
Rust       none of rust-analyzer in:
             {d}/bin
             {d}/home/.local/share/nvim/mason/bin
             {z}
             {d}/toolchain
TypeScript none of typescript-language-server in:
             {d}/bin
             {d}/home/.local/share/nvim/mason/bin
             {z}
             {d}/toolchain
           no node_modules in this worktree
",
            z = zed.display()
        )
    );
    std::fs::create_dir_all(wt.join("node_modules")).unwrap();
    let ra = dir.join("ra/rust-analyzer");
    program(&ra);
    program(&dir.join("bin/typescript-language-server"));
    let mut m = m;
    m.config.insert(
        "rust".into(),
        ServerSetting::Command(ra.display().to_string()),
    );
    m.config.insert("python".into(), ServerSetting::On(false));
    assert_eq!(
        listing(&wt, false, &m),
        format!(
            "Python     off in config.toml
Rust       rust-analyzer  {d}/ra/rust-analyzer
TypeScript typescript-language-server  {d}/bin/typescript-language-server
"
        )
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_listing_names_only_the_languages_of_the_folder_s_files() {
    let dir = scratch("listing-languages");
    let mut m = machine(&dir, &["bin"]);
    m.config
        .insert("python".into(), ServerSetting::Command("/no/pylsp".into()));
    std::fs::create_dir_all(dir.join("stubs/deep")).unwrap();
    std::fs::write(dir.join("stubs/a.pyi"), "\n").unwrap();
    std::fs::write(dir.join("stubs/deep/b.rs"), "\n").unwrap();
    assert_eq!(
        listing(&dir.join("stubs"), true, &m),
        "Python     no program at /no/pylsp\n"
    );
    std::fs::create_dir_all(dir.join("windows")).unwrap();
    std::fs::write(dir.join("windows/gui.pyw"), "\n").unwrap();
    std::fs::write(dir.join("windows/notes.rust"), "\n").unwrap();
    assert_eq!(
        listing(&dir.join("windows"), false, &m),
        "Python     no program at /no/pylsp\n"
    );
    std::fs::create_dir_all(dir.join("menus")).unwrap();
    std::fs::write(dir.join("menus/menu.js"), "\n").unwrap();
    program(&dir.join("bin/typescript-language-server"));
    assert_eq!(
        listing(&dir.join("menus"), false, &m),
        format!(
            "JavaScript typescript-language-server  {}\n",
            dir.join("bin/typescript-language-server").display()
        ),
        "JavaScript alone gets the server's row"
    );
    std::fs::create_dir_all(dir.join("cmd")).unwrap();
    std::fs::write(dir.join("cmd/main.go"), "package main\n").unwrap();
    program(&dir.join("toolchain/gopls"));
    assert_eq!(
        listing(&dir.join("cmd"), false, &m),
        format!(
            "Go         gopls  {}\n",
            dir.join("toolchain/gopls").display()
        ),
        "gopls where `go install` puts it, off PATH"
    );
    for (folder, file, name, server) in [
        ("Sources", "App/main.swift", "Swift", "sourcekit-lsp"),
        ("dart", "lib/main.dart", "Dart", "dart"),
        ("gem", "Gemfile", "Ruby", "solargraph"),
        ("scripts", "install.sh", "Bash", "bash-language-server"),
        ("dotfiles", ".bashrc", "Bash", "bash-language-server"),
        ("web", "index.php", "PHP", "intelephense"),
    ] {
        let file = dir.join(folder).join(file);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, "\n").unwrap();
        let path = dir.join("bin").join(server);
        program(&path);
        assert_eq!(
            listing(&dir.join(folder), false, &m),
            format!("{name:<10} {server}  {}\n", path.display())
        );
    }
    std::fs::create_dir_all(dir.join("nvim/lua")).unwrap();
    std::fs::write(dir.join("nvim/lua/init.lua"), "\n").unwrap();
    let mason = dir.join("home/.local/share/nvim/mason/bin/lua-language-server");
    program(&mason);
    assert_eq!(
        listing(&dir.join("nvim"), false, &m),
        format!("Lua        lua-language-server  {}\n", mason.display()),
        "Mason's lua-language-server, off PATH"
    );
    assert_eq!(
        listing(&dir.join("stubs/deep"), false, &m),
        format!(
            "Rust       none of rust-analyzer in:
             {d}/bin
             {d}/home/.local/share/nvim/mason/bin
             {}
             {d}/toolchain
",
            zed(&dir).display(),
            d = dir.display()
        )
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_listing_names_csharp_ls_for_a_folder_of_c_sharp_files() {
    let dir = scratch("listing-csharp");
    let m = machine(&dir, &["bin"]);
    std::fs::create_dir_all(dir.join("api")).unwrap();
    std::fs::write(dir.join("api/Program.cs"), "\n").unwrap();
    program(&dir.join("bin/csharp-ls"));
    assert_eq!(
        listing(&dir.join("api"), false, &m),
        format!(
            "C#         csharp-ls  {}\n",
            dir.join("bin/csharp-ls").display()
        )
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_worktree_lacks_node_modules_only_for_typescript_or_javascript_and_up_to_its_top() {
    let dir = scratch("listing-ts");
    let main = dir.join("main");
    std::fs::create_dir_all(&main).unwrap();
    std::fs::write(main.join("a.py"), "\n").unwrap();
    git(&main, &["init", "-q"]);
    git(&main, &["add", "a.py"]);
    git(
        &main,
        &[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "commit",
            "-qm",
            "x",
        ],
    );
    git(&main, &["worktree", "add", "-q", "--detach", "../wt"]);
    let wt = dir.join("wt");
    let mut m = machine(&dir, &["bin"]);
    m.config.insert("python".into(), ServerSetting::On(false));
    m.config
        .insert("typescript".into(), ServerSetting::On(false));
    assert_eq!(listing(&wt, false, &m), "Python     off in config.toml\n");
    std::fs::create_dir_all(wt.join("web")).unwrap();
    std::fs::write(wt.join("web/app.tsx"), "\n").unwrap();
    std::fs::write(wt.join("web/menu.js"), "\n").unwrap();
    assert_eq!(
        listing(&wt.join("web"), false, &m),
        "TypeScript off in config.toml
           no node_modules in this worktree
JavaScript the same as TypeScript
"
    );
    std::fs::create_dir_all(wt.join("scripts")).unwrap();
    std::fs::write(wt.join("scripts/build.mjs"), "\n").unwrap();
    assert_eq!(
        listing(&wt.join("scripts"), false, &m),
        "JavaScript off in config.toml\n           no node_modules in this worktree\n",
        "JavaScript alone is served by the same server, so the note goes with it"
    );
    std::fs::create_dir_all(wt.join("node_modules")).unwrap();
    assert_eq!(
        listing(&wt.join("web"), false, &m),
        "TypeScript off in config.toml\nJavaScript the same as TypeScript\n"
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_fresh_worktree_of_a_dart_package_lacks_a_package_config_and_a_clone_says_nothing() {
    let dir = scratch("listing-dart");
    let main = dir.join("main");
    std::fs::create_dir_all(main.join("packages/ui/lib")).unwrap();
    std::fs::create_dir_all(main.join("packages/other/lib")).unwrap();
    std::fs::write(main.join("packages/ui/lib/a.dart"), "\n").unwrap();
    std::fs::write(main.join("packages/other/lib/b.dart"), "\n").unwrap();
    std::fs::write(main.join(".gitignore"), ".dart_tool\n").unwrap();
    git(&main, &["init", "-q"]);
    git(&main, &["add", "."]);
    let who = ["-c", "user.name=t", "-c", "user.email=t@t"];
    git(&main, &[&who[..], &["commit", "-qm", "x"]].concat());
    git(&main, &["worktree", "add", "-q", "--detach", "../wt"]);
    git(&dir, &["clone", "-q", "main", "clone"]);
    let wt = dir.join("wt");
    let ui = wt.join("packages/ui");
    let other = wt.join("packages/other");
    program(&dir.join("bin/dart"));
    let m = machine(&dir, &["bin"]);
    let row = format!("Dart       dart  {}\n", dir.join("bin/dart").display());
    let lacking = format!("{row}           no package config in this worktree\n");
    let config = ".dart_tool/package_config.json";
    std::fs::create_dir_all(dir.join(".dart_tool")).unwrap();
    std::fs::write(dir.join(config), "{}\n").unwrap();
    for folder in [&wt, &ui] {
        assert_eq!(listing(folder, false, &m), lacking, "{}", folder.display());
    }
    assert_eq!(listing(&main, false, &m), row, "the main checkout");
    assert_eq!(listing(&dir.join("clone"), false, &m), row, "a fresh clone");
    std::fs::create_dir_all(wt.join(".dart_tool")).unwrap();
    std::fs::write(wt.join(config), "{}\n").unwrap();
    for folder in [&wt, &ui] {
        assert_eq!(listing(folder, false, &m), row, "{}", folder.display());
    }
    std::fs::remove_dir_all(wt.join(".dart_tool")).unwrap();
    std::fs::create_dir_all(other.join(".dart_tool")).unwrap();
    std::fs::write(other.join(config), "{}\n").unwrap();
    assert_eq!(listing(&wt, false, &m), row, "another package has one");
    assert_eq!(listing(&ui, false, &m), lacking, "this package lacks one");
    std::fs::remove_dir_all(other.join(".dart_tool")).unwrap();
    assert_eq!(listing(&wt, false, &m), lacking);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_listing_says_when_typescript_language_server_has_no_typescript_in_reach() {
    let dir = scratch("listing-no-ts");
    let cli = dir.join("npm/node_modules/typescript-language-server/lib/cli.mjs");
    program(&cli);
    std::fs::create_dir_all(dir.join("bin")).unwrap();
    symlink(&cli, dir.join("bin/typescript-language-server")).unwrap();
    let app = dir.join("app");
    std::fs::create_dir_all(app.join("packages/web/src")).unwrap();
    std::fs::write(app.join("packages/web/src/a.ts"), "\n").unwrap();
    std::fs::write(app.join("menu.js"), "\n").unwrap();
    let mut m = machine(&dir, &["bin"]);
    let says = |m: &Machine| {
        let listing = listing(&app, false, m);
        assert!(listing.contains("runs"), "{listing}");
        listing.contains("           no TypeScript in the project or next to the server\n")
    };
    let d = dir.display();
    assert_eq!(
        listing(&app, false, &m),
        format!(
            "TypeScript typescript-language-server  {d}/bin/typescript-language-server
           runs {}
           no TypeScript in the project or next to the server
JavaScript the same as TypeScript
",
            cli.display()
        )
    );
    for (found, place) in [
        ("beside the server", "npm/node_modules/typescript"),
        ("at the top", "app/node_modules/typescript"),
        ("above the project", "node_modules/typescript"),
        ("in a package", "app/packages/web/node_modules/typescript"),
        ("in Yarn's SDKs", "app/.yarn/sdks/typescript"),
    ] {
        std::fs::create_dir_all(dir.join(place)).unwrap();
        assert!(!says(&m), "{found}");
        std::fs::remove_dir_all(dir.join(place)).unwrap();
        assert!(says(&m), "{found}, removed");
    }
    std::fs::create_dir_all(dir.join("shared/typescript")).unwrap();
    let multi = std::env::join_paths([Path::new("/nowhere"), &dir.join("shared")]).unwrap();
    m.env.push(("NODE_PATH".into(), multi));
    assert!(!says(&m), "on NODE_PATH");
    m.env.pop();
    for ignored in ["", "/nowhere:", "tests/fixtures"] {
        m.env.push(("NODE_PATH".into(), ignored.into()));
        assert!(says(&m), "ignored NODE_PATH {ignored:?}");
        m.env.pop();
    }
    std::fs::remove_file(dir.join("bin/typescript-language-server")).unwrap();
    program(&dir.join("bin/typescript-language-server"));
    assert_eq!(
        listing(&app, false, &m),
        format!(
            "TypeScript typescript-language-server  {d}/bin/typescript-language-server\nJavaScript the same as TypeScript\n"
        ),
        "a version manager's shim hides where the server is"
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn compile_commands_are_looked_for_where_builds_put_them() {
    let dir = scratch("cc");
    assert_eq!(compile_commands(&dir), None);
    for folder in [
        "cmake-build-release",
        "cmake-build-debug",
        "out",
        "build",
        "",
    ] {
        std::fs::create_dir_all(dir.join(folder)).unwrap();
        std::fs::write(dir.join(folder).join("compile_commands.json"), "[]").unwrap();
        assert_eq!(compile_commands(&dir), Some(dir.join(folder)));
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

fn from_the_working_folder(path: &Path) -> PathBuf {
    let up = std::env::current_dir().unwrap().components().count() - 1;
    let mut relative: PathBuf = std::iter::repeat_n("..", up).collect();
    relative.push(path.strip_prefix("/").unwrap());
    relative
}

#[test]
fn an_empty_or_relative_path_entry_is_skipped() {
    let dir = scratch("relative-path");
    let project = dir.join("project");
    program(&dir.join("near/rust-analyzer"));
    program(&dir.join("near/cargo"));
    let near = from_the_working_folder(&dir.join("near"));
    assert!(executable(&near.join("rust-analyzer")), "{near:?}");
    let mut m = machine(&dir, &[]);
    let entries = [
        PathBuf::new(),
        near,
        ".".into(),
        dir.join("bin"),
        PathBuf::new(),
    ];
    m.env[0].1 = std::env::join_paths(entries).unwrap();
    let Found::Missing { looked, .. } = find(RUST, &project, &m) else {
        panic!("found through a relative entry");
    };
    assert_eq!(
        looked,
        [
            dir.join("bin"),
            dir.join("home/.local/share/nvim/mason/bin"),
            zed(&dir),
            dir.join("toolchain"),
        ]
    );
    assert_eq!(cargo(&m), None, "cargo is looked for in the same places");
    let m = machine(&dir, &["near"]);
    assert_eq!(
        server(find(RUST, &project, &m)).program,
        dir.join("near/rust-analyzer")
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_relative_command_is_the_file_from_merl_s_working_folder_by_its_full_path() {
    let dir = scratch("relative-command");
    program(&dir.join("abs/ra"));
    let command = from_the_working_folder(&dir.join("abs/ra"));
    let mut m = machine(&dir, &[]);
    m.config.insert(
        "rust".into(),
        ServerSetting::Command(command.display().to_string()),
    );
    let s = server(find(RUST, &dir.join("project"), &m));
    assert_eq!(s.program, std::env::current_dir().unwrap().join(command));
    assert_eq!(s.real, dir.join("abs/ra"));
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_bare_repository_s_worktree_lacks_node_modules_and_borrows_no_venv() {
    let dir = scratch("bare");
    let main = dir.join("main");
    std::fs::create_dir_all(&main).unwrap();
    std::fs::write(main.join("a.ts"), "\n").unwrap();
    std::fs::write(main.join("a.py"), "\n").unwrap();
    git(&main, &["init", "-q"]);
    git(&main, &["add", "."]);
    git(
        &main,
        &[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "commit",
            "-qm",
            "x",
        ],
    );
    git(&dir, &["clone", "-q", "--bare", "main", "x.git"]);
    let add = ["worktree", "add", "-q", "--detach", "wt"];
    git(&dir, &[&["--git-dir=x.git"][..], &add].concat());
    program(&dir.join(".venv/bin/python"));
    program(&dir.join("bin/pylsp"));
    let mut m = machine(&dir, &["bin"]);
    m.config
        .insert("typescript".into(), ServerSetting::On(false));
    let (python, wt) = (dir.join("bin/pylsp"), dir.join("wt"));
    let python = format!("Python     pylsp  {}\n", python.display());
    assert_eq!(
        listing(&wt, false, &m),
        format!(
            "{python}TypeScript off in config.toml\n           no node_modules in this worktree\n"
        )
    );
    std::fs::create_dir_all(wt.join("node_modules")).unwrap();
    assert_eq!(
        listing(&wt, false, &m),
        format!("{python}TypeScript off in config.toml\n")
    );
    std::fs::remove_dir_all(&dir).unwrap();
}
