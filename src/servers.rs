use std::collections::HashMap;
use std::ffi::{OsStr, OsString};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::lsp::Ready;
use crate::real::canonicalize;
use crate::theme::ServerSetting;

pub struct Language {
    pub name: &'static str,
    pub key: &'static str,
    pub ids: &'static [&'static str],
    pub programs: &'static [(&'static str, &'static [&'static str])],
    pub ready: Ready,
    pub options: fn(root: &Path) -> Value,
    pub settings: fn(python: Option<&Path>) -> Value,
    pub compile_commands: fn(root: &Path) -> Option<PathBuf>,
    pub lacking: fn(root: &Path, file: &Path) -> Option<&'static str>,
}

pub fn language(path: &Path, text: &str) -> Option<&'static Language> {
    let id = crate::lsp::known_language_id(path, text)?;
    LANGUAGES.iter().find(|l| l.ids.contains(&id))
}

const TYPESCRIPT: Language = Language {
    name: "TypeScript",
    key: "typescript",
    ids: &["typescript", "typescriptreact"],
    programs: &[("typescript-language-server", &["--stdio"])],
    ready: Ready::Initialized,
    options: |_| {
        json!({
            "tsserver": { "useSyntaxServer": "never" },
            "disableAutomaticTypingAcquisition": true,
        })
    },
    settings: |_| {
        json!({
            "typescript": {
                "tsserver": { "useSyntaxServer": "never" },
                "disableAutomaticTypeAcquisition": true,
            },
            "vtsls": { "autoUseWorkspaceTsdk": true },
        })
    },
    compile_commands: |_| None,
    lacking: |_, _| None,
};

const C: Language = Language {
    name: "C",
    key: "c",
    ids: &["c"],
    programs: &[("clangd", &[])],
    ready: Ready::Initialized,
    options: |root| {
        let unsearched = compile_commands(root).filter(|d| d != root && *d != root.join("build"));
        (unsearched.as_deref().and_then(Path::to_str))
            .map_or(Value::Null, |dir| json!({ "compilationDatabasePath": dir }))
    },
    settings: |_| Value::Null,
    compile_commands,
    lacking: |root, file| (!compile_commands_in_reach(root, file)).then_some("no compile commands"),
};

fn compile_commands_in_reach(root: &Path, file: &Path) -> bool {
    let read = [
        "compile_commands.json",
        "compile_flags.txt",
        "build/compile_commands.json",
    ];
    compile_commands(root).is_some()
        || (file.ancestors().skip(1)).any(|d| read.iter().any(|name| d.join(name).is_file()))
}

pub const LANGUAGES: &[Language] = &[
    Language {
        name: "Python",
        key: "python",
        ids: &["python"],
        programs: &[
            ("basedpyright-langserver", &["--stdio"]),
            ("pyright-langserver", &["--stdio"]),
            ("ty", &["server"]),
            ("pylsp", &[]),
        ],
        ready: Ready::Initialized,
        options: |_| Value::Null,
        settings: |python| json!({ "python": { "pythonPath": python.and_then(Path::to_str) } }),
        compile_commands: |_| None,
        lacking: |_, _| None,
    },
    Language {
        name: "Rust",
        key: "rust",
        ids: &["rust"],
        programs: &[("rust-analyzer", &[])],
        ready: Ready::Quiescent,
        options: |_| json!({ "files": { "watcher": "server" } }),
        settings: |_| Value::Null,
        compile_commands: |_| None,
        lacking: |_, _| None,
    },
    TYPESCRIPT,
    Language {
        name: "JavaScript",
        ids: &["javascript", "javascriptreact"],
        ..TYPESCRIPT
    },
    Language {
        name: "Go",
        key: "go",
        ids: &["go"],
        programs: &[("gopls", &[])],
        ready: Ready::Initialized,
        options: |_| Value::Null,
        settings: |_| Value::Null,
        compile_commands: |_| None,
        lacking: |_, _| None,
    },
    Language {
        name: "Lua",
        key: "lua",
        ids: &["lua"],
        programs: &[("lua-language-server", &[])],
        ready: Ready::Initialized,
        options: |_| Value::Null,
        settings: |_| Value::Null,
        compile_commands: |_| None,
        lacking: |_, _| None,
    },
    Language {
        name: "Bash",
        key: "bash",
        ids: &["shellscript"],
        programs: &[("bash-language-server", &["start"])],
        ready: Ready::Initialized,
        options: |_| Value::Null,
        settings: |_| Value::Null,
        compile_commands: |_| None,
        lacking: |_, _| None,
    },
    Language {
        name: "Swift",
        key: "swift",
        ids: &["swift"],
        programs: &[("sourcekit-lsp", &[])],
        ready: Ready::Initialized,
        options: |_| Value::Null,
        settings: |_| Value::Null,
        compile_commands: |_| None,
        lacking: |_, _| None,
    },
    Language {
        name: "PHP",
        key: "php",
        ids: &["php"],
        programs: &[("intelephense", &["--stdio"])],
        ready: Ready::Initialized,
        options: |_| Value::Null,
        settings: |_| Value::Null,
        compile_commands: |_| None,
        lacking: |_, _| None,
    },
    Language {
        name: "Dart",
        key: "dart",
        ids: &["dart"],
        programs: &[("dart", &["language-server"])],
        ready: Ready::Initialized,
        options: |_| Value::Null,
        settings: |_| Value::Null,
        compile_commands: |_| None,
        lacking: |_, _| None,
    },
    Language {
        name: "Ruby",
        key: "ruby",
        ids: &["ruby"],
        programs: &[("solargraph", &["stdio"])],
        ready: Ready::Initialized,
        options: |_| Value::Null,
        settings: |_| Value::Null,
        compile_commands: |_| None,
        lacking: |_, _| None,
    },
    C,
    Language {
        name: "C++",
        ids: &["cpp"],
        ..C
    },
    Language {
        name: "Objective-C",
        ids: &["objective-c"],
        ..C
    },
    Language {
        name: "Objective-C++",
        ids: &["objective-cpp"],
        ..C
    },
    Language {
        name: "C#",
        key: "csharp",
        ids: &["csharp"],
        programs: &[("csharp-ls", &[])],
        ready: Ready::Initialized,
        options: |_| Value::Null,
        settings: |_| Value::Null,
        compile_commands: |_| None,
        lacking: |_, _| None,
    },
];

const TYPESCRIPT_LANGUAGE_SERVER: &str = "typescript-language-server/lib/cli.mjs";
const PROJECT_TYPESCRIPT: &[&str] = &[
    "node_modules/typescript",
    ".vscode/pnpify/typescript",
    ".yarn/sdks/typescript",
    ".pnpm/sdks/typescript",
];
const STRIPPED: &[&str] = &["RUSTUP_TOOLCHAIN", "CARGO"];
const CARGO_WAITS: std::time::Duration = std::time::Duration::from_secs(10);

#[derive(Clone)]
pub struct Machine {
    pub home: Option<PathBuf>,
    pub env: Vec<(OsString, OsString)>,
    pub toolchains: Vec<PathBuf>,
    pub config: HashMap<String, ServerSetting>,
}

impl Machine {
    pub fn here(config: HashMap<String, ServerSetting>) -> Self {
        let home = dirs::home_dir();
        let mut toolchains: Vec<PathBuf> = [".cargo/bin", "go/bin", ".local/bin"]
            .iter()
            .filter_map(|d| Some(home.as_ref()?.join(d)))
            .collect();
        toolchains.extend(["/opt/homebrew/bin", "/usr/local/bin"].map(PathBuf::from));
        Self {
            home,
            env: std::env::vars_os().collect(),
            toolchains,
            config,
        }
    }

    fn var(&self, name: &str) -> Option<&OsStr> {
        (self.env.iter())
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.as_os_str())
    }

    fn zed(&self) -> Option<PathBuf> {
        let data = if cfg!(target_os = "macos") {
            "Library/Application Support/Zed"
        } else {
            ".local/share/zed"
        };
        Some(self.home.as_ref()?.join(data).join("languages"))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Server {
    pub name: String,
    pub program: PathBuf,
    pub real: PathBuf,
    pub args: Vec<OsString>,
    pub env: Vec<(OsString, OsString)>,
    pub root: PathBuf,
    pub python_path: Option<PathBuf>,
    pub borrowed: Option<Borrowed>,
    pub options: Value,
    pub settings: Value,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Borrowed {
    pub main: PathBuf,
    pub worktree: PathBuf,
}

impl Borrowed {
    fn is_main_s(&self, path: &Path) -> bool {
        path.starts_with(&self.main) && !path.starts_with(&self.worktree)
    }

    pub fn in_worktree(&self, answer: &Path) -> Option<PathBuf> {
        if !self.is_main_s(answer) {
            return None;
        }
        let here = self.worktree.join(answer.strip_prefix(&self.main).ok()?);
        here.is_file().then_some(here)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Found {
    Server(Box<Server>),
    Off,
    Missing {
        names: Vec<String>,
        looked: Vec<PathBuf>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Place {
    Folder(PathBuf),
    Zed(PathBuf),
}

impl Place {
    fn path(&self) -> &Path {
        match self {
            Self::Folder(p) | Self::Zed(p) => p,
        }
    }

    fn find(&self, name: &str) -> Option<PathBuf> {
        match self {
            Self::Folder(dir) => Some(dir.join(name)).filter(|p| executable(p)),
            Self::Zed(languages) => newest_in_zed(languages, name),
        }
    }
}

pub fn find(lang: &Language, root: &Path, machine: &Machine) -> Found {
    let programs: Vec<(String, Vec<OsString>)> = match machine.config.get(lang.key) {
        Some(ServerSetting::On(false)) => return Found::Off,
        Some(ServerSetting::Command(command)) => {
            let mut words = command.split_whitespace();
            let Some(name) = words.next() else {
                return Found::Off;
            };
            vec![(name.to_owned(), words.map(OsString::from).collect())]
        }
        Some(ServerSetting::On(true)) | None => (lang.programs.iter())
            .map(|(name, args)| {
                (
                    (*name).to_owned(),
                    args.iter().map(OsString::from).collect(),
                )
            })
            .collect(),
    };
    let python = (lang.key == "python")
        .then(|| venv(root, machine))
        .flatten();
    let places = places(machine);
    for (name, args) in &programs {
        let program = if name.contains('/') {
            (std::path::absolute(name).ok()).filter(|p| executable(p))
        } else {
            places.iter().find_map(|p| p.find(name))
        };
        if let Some(program) = program {
            let (python_path, borrowed) = match &python {
                Some((venv, borrowed)) => (Some(venv.join("bin/python")), borrowed.clone()),
                None => (None, None),
            };
            return Found::Server(Box::new(Server {
                name: name.clone(),
                real: canonicalize(&program).unwrap_or_else(|_| program.clone()),
                program,
                args: args.clone(),
                env: (machine.env.iter())
                    .filter(|(k, _)| !STRIPPED.iter().any(|s| k == s))
                    .cloned()
                    .collect(),
                root: root.to_path_buf(),
                options: (lang.options)(root),
                settings: (lang.settings)(python_path.as_deref()),
                python_path,
                borrowed,
            }));
        }
    }
    let searched = programs.iter().any(|(name, _)| !name.contains('/'));
    Found::Missing {
        names: programs.into_iter().map(|(n, _)| n).collect(),
        looked: (places.iter())
            .filter(|_| searched)
            .map(|p| p.path().to_path_buf())
            .collect(),
    }
}

pub fn cargo(machine: &Machine) -> Option<PathBuf> {
    places(machine).iter().find_map(|p| p.find("cargo"))
}

pub fn cargo_workspace(
    cargo: &Path,
    package: &Path,
    top: &Path,
    machine: &Machine,
) -> Option<PathBuf> {
    let mut cargo = std::process::Command::new(cargo)
        .args([
            "metadata",
            "--no-deps",
            "--format-version",
            "1",
            "--manifest-path",
        ])
        .arg(package.join("Cargo.toml"))
        .current_dir(package)
        .env_clear()
        .envs(
            (machine.env.iter())
                .filter(|(k, _)| !STRIPPED.iter().any(|s| k == s))
                .map(|(k, v)| (k, v)),
        )
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null())
        .spawn()
        .ok()?;
    let mut stdout = cargo.stdout.take()?;
    let read = std::thread::spawn(move || {
        let mut bytes = Vec::new();
        std::io::Read::read_to_end(&mut stdout, &mut bytes).map(|_| bytes)
    });
    let deadline = std::time::Instant::now() + CARGO_WAITS;
    while cargo.try_wait().ok()?.is_none() {
        if std::time::Instant::now() >= deadline {
            drop(cargo.kill());
            drop(cargo.wait());
            return None;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    let metadata: Value = serde_json::from_slice(&read.join().ok()?.ok()?).ok()?;
    let real = canonicalize(Path::new(metadata["workspace_root"].as_str()?)).ok()?;
    (package.ancestors())
        .take_while(|d| d.starts_with(top))
        .find(|d| canonicalize(d).is_ok_and(|d| d == real))
        .map(Path::to_path_buf)
}

fn places(machine: &Machine) -> Vec<Place> {
    let path = machine.var("PATH").map(std::env::split_paths);
    let mut folders: Vec<PathBuf> = (path.into_iter().flatten())
        .filter(|folder| folder.is_absolute())
        .collect();
    let mason = (machine.home.as_ref()).map(|h| h.join(".local/share/nvim/mason/bin"));
    folders.extend(mason);
    let mut places: Vec<Place> = Vec::new();
    for folder in folders {
        let place = Place::Folder(folder);
        if !places.contains(&place) {
            places.push(place);
        }
    }
    places.extend(machine.zed().map(Place::Zed));
    for folder in &machine.toolchains {
        let place = Place::Folder(folder.clone());
        if !places.contains(&place) {
            places.push(place);
        }
    }
    places
}

pub fn exited(name: &str, refused: Option<&str>) -> String {
    if refused.is_some_and(|r| r.contains("Could not find a valid TypeScript installation")) {
        format!("no TypeScript for {name}")
    } else {
        format!("{name} exited")
    }
}

fn typescript_beside(server: &Path, machine: &Machine) -> bool {
    let node_path = machine.var("NODE_PATH").map(std::env::split_paths);
    let in_node_path = (node_path.into_iter().flatten()).filter(|d| d.is_absolute());
    (server.ancestors().map(|d| d.join("node_modules")))
        .chain(in_node_path)
        .any(|d| d.join("typescript").exists())
}

fn executable(path: &Path) -> bool {
    std::fs::metadata(path).is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
}

fn version(name: &str) -> Vec<u64> {
    name.split(|c: char| !c.is_ascii_digit())
        .filter_map(|n| n.parse().ok())
        .collect()
}

fn newest_in_zed(languages: &Path, name: &str) -> Option<PathBuf> {
    let mut found = Vec::new();
    for server in std::fs::read_dir(languages).ok()?.flatten() {
        let server = server.path();
        found.push((Vec::new(), server.join("node_modules/.bin").join(name)));
        for entry in std::fs::read_dir(&server).into_iter().flatten().flatten() {
            let file = entry.file_name();
            let Some(rest) = file.to_str().and_then(|f| f.strip_prefix(name)) else {
                continue;
            };
            if !rest.starts_with(['-', '_']) || rest.ends_with(".metadata") {
                continue;
            }
            let at = entry.path();
            for candidate in [at.clone(), at.join("bin").join(name), at.join(name)] {
                found.push((version(rest), candidate));
            }
        }
    }
    (found.into_iter())
        .filter(|(_, p)| executable(p))
        .max_by(|a, b| a.0.cmp(&b.0))
        .map(|(_, p)| p)
}

fn venv(root: &Path, machine: &Machine) -> Option<(PathBuf, Option<Borrowed>)> {
    let checkouts = checkouts(root);
    let mains = checkouts.iter().flat_map(|(main, worktree)| {
        let beside = root.strip_prefix(worktree).ok().map(|rest| main.join(rest));
        beside.into_iter().chain([main.clone()])
    });
    let v = [root.join(".venv"), root.join("venv")]
        .into_iter()
        .chain(machine.var("VIRTUAL_ENV").map(PathBuf::from))
        .chain(mains.flat_map(|m| [m.join(".venv"), m.join("venv")]))
        .find(|v| v.join("bin/python").is_file())?;
    let borrowed = checkouts
        .map(|(main, worktree)| Borrowed { main, worktree })
        .filter(|b| canonicalize(&v).is_ok_and(|real| b.is_main_s(&real)));
    Some((v, borrowed))
}

struct LinkedWorktree {
    common_dir: PathBuf,
    top: PathBuf,
}

fn linked_worktree(root: &Path) -> Option<LinkedWorktree> {
    let dirs = crate::git::dirs(root)?;
    if dirs.worktree_head_dir == dirs.common_refs_dir {
        return None;
    }
    let top = crate::git::git(root, &["rev-parse", "--show-toplevel"]).ok()?;
    Some(LinkedWorktree {
        common_dir: dirs.common_refs_dir,
        top: canonicalize(Path::new(&top)).ok()?,
    })
}

fn checkouts(root: &Path) -> Option<(PathBuf, PathBuf)> {
    let LinkedWorktree { common_dir, top } = linked_worktree(root)?;
    if common_dir.file_name()? != ".git" {
        return None;
    }
    Some((common_dir.parent()?.to_path_buf(), top))
}

pub fn compile_commands(root: &Path) -> Option<PathBuf> {
    let mut cmake: Vec<PathBuf> = (std::fs::read_dir(root).into_iter().flatten().flatten())
        .filter(|e| e.file_name().to_string_lossy().starts_with("cmake-build-"))
        .map(|e| e.path())
        .collect();
    cmake.sort();
    [root.to_path_buf(), root.join("build"), root.join("out")]
        .into_iter()
        .chain(cmake)
        .find(|d| d.join("compile_commands.json").is_file())
}

pub fn listing(folder: &Path, shallow: bool, machine: &Machine) -> String {
    let folder = canonicalize(folder).unwrap_or_else(|_| folder.to_path_buf());
    let (_, files) = crate::tree::build(&folder, shallow);
    let ids: std::collections::HashSet<&str> = (files.iter())
        .filter_map(|f| {
            let matlab_or_objc = f.extension().is_some_and(|e| e == "m");
            let text = if matlab_or_objc {
                String::from_utf8_lossy(&std::fs::read(folder.join(f)).ok()?).into_owned()
            } else {
                String::new()
            };
            crate::lsp::known_language_id(f, &text)
        })
        .collect();
    let shown = |p: &Path| p.strip_prefix(&folder).unwrap_or(p).display().to_string();
    let row = |label: &str, text: String| format!("{label:<10} {text}\n");
    let worktree = linked_worktree(&folder);
    let without_node_modules = worktree.as_ref().is_some_and(|LinkedWorktree { top, .. }| {
        !(folder.ancestors())
            .take_while(|d| d.starts_with(top))
            .any(|d| d.join("node_modules").is_dir())
    });
    let above_its_files = |lang: &Language, top: &Path, names: &[&str]| {
        let of_lang = |f: &&PathBuf| language(f, "").is_some_and(|l| l.key == lang.key);
        let mut dirs = std::collections::HashSet::new();
        for file in files.iter().filter(of_lang) {
            let file = folder.join(file);
            let above = file.ancestors().skip(1).take_while(|d| d.starts_with(top));
            dirs.extend(above.map(Path::to_path_buf));
        }
        (dirs.iter()).any(|d| names.iter().any(|name| d.join(name).exists()))
    };
    let mut out = String::new();
    let mut listed: Vec<&Language> = Vec::new();
    for lang in LANGUAGES {
        if !lang.ids.iter().any(|id| ids.contains(id)) {
            continue;
        }
        if let Some(first) = listed.iter().find(|l| l.key == lang.key) {
            out.push_str(&row(lang.name, format!("the same as {}", first.name)));
            continue;
        }
        listed.push(lang);
        match find(lang, &folder, machine) {
            Found::Server(s) => {
                let name = s.program.file_name().unwrap_or_default().to_string_lossy();
                out.push_str(&row(lang.name, format!("{name}  {}", shown(&s.program))));
                if shown(&s.real) != shown(&s.program) {
                    out.push_str(&row("", format!("runs {}", shown(&s.real))));
                }
                if s.real.ends_with(TYPESCRIPT_LANGUAGE_SERVER)
                    && !typescript_beside(&s.real, machine)
                    && !above_its_files(lang, Path::new("/"), PROJECT_TYPESCRIPT)
                {
                    let what = "no TypeScript in the project or next to the server";
                    out.push_str(&row("", what.into()));
                }
                if let Some(python) = &s.python_path {
                    out.push_str(&row("", format!("python {}", shown(python))));
                }
                if let Some(b) = &s.borrowed {
                    let main = b.main.display();
                    out.push_str(&row("", format!("borrowed from the main checkout {main}")));
                }
            }
            Found::Off => out.push_str(&row(lang.name, "off in config.toml".into())),
            Found::Missing { names, looked } if looked.is_empty() => {
                out.push_str(&row(
                    lang.name,
                    format!("no program at {}", names.join(", ")),
                ));
            }
            Found::Missing { names, looked } => {
                out.push_str(&row(lang.name, format!("none of {} in:", names.join(", "))));
                for place in looked {
                    out.push_str(&row("", format!("  {}", place.display())));
                }
            }
        }
        if lang.key == TYPESCRIPT.key && without_node_modules {
            out.push_str(&row("", "no node_modules in this worktree".into()));
        }
        if lang.key == "dart"
            && let Some(LinkedWorktree { top, .. }) = &worktree
            && !above_its_files(lang, top, &[".dart_tool/package_config.json"])
        {
            out.push_str(&row("", "no package config in this worktree".into()));
        }
    }
    if out.is_empty() {
        let names: Vec<&str> = LANGUAGES.iter().map(|l| l.name).collect();
        let (last, rest) = names.split_last().unwrap_or((&"", &[]));
        out = format!("no {} or {last} files here\n", rest.join(", "));
    }
    out
}

#[cfg(test)]
mod tests;
