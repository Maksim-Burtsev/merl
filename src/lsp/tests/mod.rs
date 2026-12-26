mod bench;
mod reading;
pub mod stand_in;
mod watched;

use super::worker::{Doc, Docs, Shown};
use super::{
    Asked, Failed, Launch, Place, QUIT_GRACE, Ready, Server, State, after_death, cargo_package,
    known_language_id, language_id, wire,
};
use serde_json::{Value, json};
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc::RecvTimeoutError;
use std::time::{Duration, Instant};

const LONG: Duration = Duration::from_secs(30);

fn root<'a>(
    file: &Path,
    top: &Path,
    running_for_its_language: impl IntoIterator<Item = &'a PathBuf>,
) -> PathBuf {
    super::root(
        file,
        language_id(file, ""),
        top,
        running_for_its_language,
        None,
    )
}

#[test]
fn a_script_is_python_by_its_first_line_and_roots_at_its_project() {
    for (first, id) in [
        ("#!/usr/bin/env python3\n", "python"),
        ("#!/usr/bin/python\nx = 1\n", "python"),
        ("#!/usr/bin/env -S python3.12 -u\n", "python"),
        ("#!/usr/bin/python3.12\n", "python"),
        ("#!/home/u/.venv/bin/python3.11\n", "python"),
        ("#!/bin/sh\n", "shellscript"),
        ("#!/usr/bin/env pythonic\n", ""),
        ("import os\n", ""),
        ("", ""),
    ] {
        assert_eq!(language_id(Path::new("bin/tool"), first), id, "{first}");
    }
    let python = "#!/usr/bin/env python3\n";
    assert_eq!(language_id(Path::new("gui.pyw"), ""), "python");
    assert_eq!(language_id(Path::new("build.rs"), python), "rust");
    assert_eq!(language_id(Path::new("deploy.sh"), python), "shellscript");
    assert_eq!(language_id(Path::new("notes.txt"), ""), "txt");
    assert_eq!(language_id(Path::new("notes.txt"), python), "python");
    assert_eq!(known_language_id(Path::new("notes.rust"), ""), None);
    let s = Scratch::new("script-root");
    let top = s.root();
    std::fs::create_dir_all(top.join("pkg/bin")).unwrap();
    std::fs::write(top.join("pkg/pyproject.toml"), "").unwrap();
    let script = top.join("pkg/bin/tool");
    let id = language_id(&script, python);
    assert_eq!(super::root(&script, id, &top, [], None), top.join("pkg"));
}

#[test]
fn a_node_script_is_javascript_by_its_first_line() {
    for (first, id) in [
        ("#!/usr/bin/env node\n", "javascript"),
        ("#!/usr/local/bin/node\nconsole.log(1)\n", "javascript"),
        ("#!/usr/bin/env -S node --no-warnings\n", "javascript"),
        ("#!/usr/bin/env nodemon\n", ""),
        ("#!/usr/bin/env deno\n", ""),
    ] {
        assert_eq!(language_id(Path::new("bin/cli"), first), id, "{first}");
    }
    assert_eq!(
        language_id(Path::new("cli.ts"), "#!/usr/bin/env node\n"),
        "typescript"
    );
}

#[test]
fn a_shell_script_is_bash_by_its_extension_or_its_first_line_and_roots_at_the_repository() {
    for (file, first, id) in [
        ("install.sh", "", "shellscript"),
        ("lib/util.bash", "", "shellscript"),
        ("test/fast/Running nvm", "#!/bin/sh\n", "shellscript"),
        ("bin/tool", "#!/usr/bin/env bash\nset -e\n", "shellscript"),
        ("bin/tool", "#!/usr/bin/env -S bash -eu\n", "shellscript"),
        ("bin/tool", "#!/bin/zsh\n", ""),
        ("bin/tool", "#!/usr/bin/env fish\n", ""),
        ("prompt.zsh", "#!/bin/sh\n", "zsh"),
        (
            "demo.tcl",
            "#!/bin/sh\n# the next line restarts using tclsh \\\nexec tclsh \"$0\" \"$@\"\n",
            "tcl",
        ),
        ("tool.pl", "#!/bin/sh\neval 'exec perl -x $0'\n", "pl"),
        ("probe.x y", "#!/bin/sh\n", "shellscript"),
        (
            "test/fast/Listing versions/Running 'nvm ls 0.2' should display only 0.2.x versions",
            "#!/bin/sh\n",
            "shellscript",
        ),
        ("probe-0.2", "#!/bin/sh\n", "2"),
        (".env.local", "#!/bin/sh\n", "local"),
        ("Makefile.in", "#!/bin/sh\n", "in"),
        ("go.mod", "#!/bin/sh\n", "mod"),
        ("probe.x y", "", "x y"),
        (".bashrc", "", "shellscript"),
        (".bash_profile", "", "shellscript"),
        (".bash_logout", "", "shellscript"),
        (".bash_aliases", "", "shellscript"),
        (".profile", "", "shellscript"),
        ("etc/bash.bashrc", "", "bashrc"),
        ("bashrc", "", ""),
        (".bash-profile", "", ""),
        (".bash_history", "", ""),
        (".zshrc", "", ""),
        (".zprofile", "", ""),
    ] {
        assert_eq!(language_id(Path::new(file), first), id, "{file} {first}");
        let colours = crate::buffer::Buffer::from_bytes(file.into(), first.as_bytes());
        assert!(
            id != "shellscript" || colours.language() == Some("Bourne Again Shell (bash)"),
            "merl colours as Bash what goes to bash-language-server: {file} {first}"
        );
    }
    let not_utf8 = <std::ffi::OsStr as std::os::unix::ffi::OsStrExt>::from_bytes(b"caf\xE9.tcl");
    assert_eq!(
        known_language_id(Path::new(not_utf8), "#!/bin/sh\nexec tclsh \"$0\"\n"),
        None,
        "a Tcl name that is not UTF-8 is still Tcl"
    );
    let s = Scratch::new("shell-root");
    let top = s.root();
    std::fs::create_dir_all(top.join("repo/.git")).unwrap();
    std::fs::create_dir_all(top.join("repo/test/fast")).unwrap();
    std::fs::create_dir_all(top.join("loose")).unwrap();
    let in_repo = top.join("repo/test/fast/install.sh");
    assert_eq!(root(&in_repo, &top, []), top.join("repo"));
    let loose = top.join("loose/setup.sh");
    assert_eq!(root(&loose, &top, []), top, "else the folder merl opened");
}

#[test]
fn a_php_file_is_php_by_its_extension_or_its_first_line_and_roots_at_the_repository() {
    for (file, first, id) in [
        ("src/Composer/Composer.php", "", Some("php")),
        ("views/show.phtml", "", Some("php")),
        ("legacy/old.php5", "", Some("php")),
        ("tests/fixtures/echo.phpt", "", Some("php")),
        ("artisan", "#!/usr/bin/env php\n<?php\n", Some("php")),
        ("bin/composer", "#!/usr/bin/php\n", Some("php")),
        ("bin/console", "#!/usr/bin/env php8.3\n", Some("php")),
        ("resources/views/show.blade.php", "", None),
        ("bin/tool.phar", "#!/usr/bin/env php\n", None),
        ("bin/tool", "#!/usr/bin/env perl\n", None),
    ] {
        assert_eq!(
            known_language_id(Path::new(file), first),
            id,
            "{file} {first}"
        );
        let colours = crate::treesitter::for_syntax("PHP", Some(Path::new(file)), &[first.into()]);
        assert_eq!(
            colours.is_some_and(|l| l.name == "php"),
            id.is_some(),
            "merl colours as PHP what goes to the PHP server: {file} {first}"
        );
    }
    let s = Scratch::new("php-root");
    let top = s.root();
    std::fs::create_dir_all(top.join("app/.git")).unwrap();
    std::fs::create_dir_all(top.join("app/packages/billing")).unwrap();
    std::fs::write(top.join("app/packages/billing/composer.json"), "{}").unwrap();
    let nested = top.join("app/packages/billing/src/Invoice.php");
    assert_eq!(
        root(&nested, &top, []),
        top.join("app"),
        "a nested composer.json is no root of its own"
    );
}

#[test]
fn a_ruby_file_is_ruby_as_merl_colours_it_and_roots_at_the_nearest_gemfile() {
    for (file, first, id) in [
        ("lib/thor.rb", "", Some("ruby")),
        ("Gemfile", "", Some("ruby")),
        ("Rakefile", "", Some("ruby")),
        ("thor.gemspec", "", Some("ruby")),
        ("lib/tasks/db.rake", "", Some("ruby")),
        ("config.ru", "", Some("ruby")),
        ("bin/thor", "#!/usr/bin/env ruby\n", Some("ruby")),
        ("bin/rails", "#!/usr/bin/env ruby3.3\n", Some("ruby")),
        ("bin/tool", "#!/usr/bin/env perl\n", None),
    ] {
        assert_eq!(
            known_language_id(Path::new(file), first),
            id,
            "{file} {first}"
        );
        let colours = crate::treesitter::for_syntax("Ruby", Some(Path::new(file)), &[first.into()]);
        assert_eq!(
            colours.is_some_and(|l| l.name == "ruby"),
            id.is_some(),
            "merl colours as Ruby what goes to the Ruby server: {file} {first}"
        );
    }
    let s = Scratch::new("ruby-root");
    let top = s.root();
    let touch = |f: &str| {
        let f = top.join(f);
        std::fs::create_dir_all(f.parent().unwrap()).unwrap();
        std::fs::write(f, "").unwrap();
    };
    touch(".git/HEAD");
    touch("Gemfile");
    touch("gems/billing/gems.rb");
    let root = |f: &str| root(&top.join(f), &top, []);
    assert_eq!(root("lib/app.rb"), top);
    assert_eq!(
        root("gems/billing/lib/billing.rb"),
        top.join("gems/billing")
    );
    std::fs::remove_file(top.join("Gemfile")).unwrap();
    assert_eq!(root("lib/app.rb"), top, "else the repository");
}

#[test]
fn a_c_sharp_file_is_c_sharp_by_its_extension_and_roots_at_the_repository() {
    assert_eq!(
        known_language_id(Path::new("src/Api/Program.cs"), ""),
        Some("csharp")
    );
    let colours = crate::treesitter::for_syntax("C#", Some(Path::new("src/Api/Program.cs")), &[]);
    assert!(colours.is_some_and(|l| l.name == "c_sharp"));
    let script = Path::new("build.csx");
    assert_eq!(
        (
            known_language_id(script, ""),
            crate::treesitter::for_syntax("C#", Some(script), &[]).map(|l| l.name)
        ),
        (None, Some("c_sharp")),
        "a .csx script is coloured as C# and kept from csharp-ls, which loads no script"
    );
    let s = Scratch::new("csharp-root");
    let top = s.root();
    std::fs::create_dir_all(top.join("app/.git")).unwrap();
    std::fs::create_dir_all(top.join("app/src/Api")).unwrap();
    std::fs::write(top.join("app/src/Api/Api.csproj"), "").unwrap();
    std::fs::write(top.join("app/src/App.sln"), "").unwrap();
    let nested = top.join("app/src/Api/Program.cs");
    assert_eq!(
        root(&nested, &top, []),
        top.join("app"),
        "a .csproj or .sln is no root of its own: csharp-ls finds the solution below the root"
    );
}

#[test]
fn a_typescript_or_javascript_root_is_the_nearest_lockfile_else_the_repository() {
    let s = Scratch::new("ts-root");
    let top = s.root();
    let touch = |f: &str| {
        let f = top.join(f);
        std::fs::create_dir_all(f.parent().unwrap()).unwrap();
        std::fs::write(f, "").unwrap();
    };
    touch("work/.git/HEAD");
    touch("work/packages/ui/package.json");
    touch("work/packages/ui/tsconfig.json");
    let work = top.join("work");
    let ui = "work/packages/ui/src/button.tsx";
    let root = |f: &str| root(&top.join(f), &top, []);
    assert_eq!(root(ui), work, "with no lockfile, the repository");
    assert_eq!(
        super::root(&top.join(ui), "typescriptreact", &top, [&top], None),
        work,
        "whichever server runs already"
    );
    assert_eq!(root("notes/a.ts"), top, "else the opened folder");
    for lockfile in [
        "package-lock.json",
        "yarn.lock",
        "pnpm-lock.yaml",
        "bun.lockb",
        "bun.lock",
    ] {
        let web = top.join(lockfile.replace('.', "-"));
        let rel = |f: &str| {
            web.join(f)
                .strip_prefix(&top)
                .unwrap()
                .display()
                .to_string()
        };
        touch(&rel(lockfile));
        touch(&rel("packages/ui/package.json"));
        touch(&rel("packages/ui/tsconfig.json"));
        touch(&rel("packages/ui/.git"));
        touch(&rel("packages/site/jsconfig.json"));
        for file in [
            "packages/ui/src/button.tsx",
            "packages/site/menu.js",
            "scripts/build.mjs",
        ] {
            assert_eq!(root(&rel(file)), web, "{lockfile}: one server for {file}");
        }
    }
    touch("package-lock.json");
    touch("packages/api/yarn.lock");
    let api = top.join("packages/api");
    assert_eq!(
        root("packages/api/src/main.ts"),
        api,
        "a package with a lockfile of its own is a project of its own"
    );
    assert_eq!(
        super::root(
            &top.join(ui),
            "typescriptreact",
            &top.join("work/packages"),
            [],
            None
        ),
        top.join("work/packages"),
        "a lockfile or a .git above the opened folder is no root"
    );
}

#[test]
fn a_package_in_node_modules_is_never_a_root_of_its_own() {
    let s = Scratch::new("node-modules-root");
    let top = s.root();
    let touch = |f: &str| {
        let f = top.join(f);
        std::fs::create_dir_all(f.parent().unwrap()).unwrap();
        std::fs::write(f, "").unwrap();
    };
    touch("package-lock.json");
    touch("packages/api/yarn.lock");
    let api = top.join("packages/api");
    touch("node_modules/zod/package.json");
    touch("node_modules/zod/yarn.lock");
    touch("node_modules/@types/node/package.json");
    for dependency in [
        "node_modules/zod/index.d.ts",
        "node_modules/@types/node/fs.d.ts",
    ] {
        assert_eq!(
            super::root(&top.join(dependency), "typescript", &top, [&api], None),
            top,
            "{dependency}: the lockfile above, not the one the package ships"
        );
    }
    touch("pyproject.toml");
    touch("node_modules/node-gyp/gyp/pyproject.toml");
    let gyp = top.join("node_modules/node-gyp/gyp/pylib/gyp/input.py");
    assert_eq!(
        super::root(&gyp, "python", &top, [], None),
        top,
        "in every language"
    );
    let inside = top.join("node_modules/lit");
    touch("node_modules/lit/packages/core/yarn.lock");
    assert_eq!(
        super::root(
            &inside.join("packages/core/index.ts"),
            "typescript",
            &inside,
            [],
            None
        ),
        inside.join("packages/core"),
        "unless merl was opened inside node_modules"
    );
}

#[test]
fn vendor_and_dot_build_are_never_a_root_in_any_language() {
    let s = Scratch::new("vendor-root");
    let top = s.root();
    let touch = |f: &str| {
        let f = top.join(f);
        std::fs::create_dir_all(f.parent().unwrap()).unwrap();
        std::fs::write(f, "").unwrap();
    };
    for f in [
        ".git/HEAD",
        "Cargo.toml",
        "vendor/either/Cargo.toml",
        "app/Package.swift",
        "app/.build/checkouts/Parser/Package.swift",
        "app/.build/index-build/checkouts/Parser/Package.swift",
        "Gemfile",
        "vendor/bundle/ruby/3.4.0/gems/rack/Gemfile",
        "vendor/acme/lib/.git",
        "vendored/own/Cargo.toml",
    ] {
        touch(f);
    }
    for (file, own) in [
        ("vendor/either/src/lib.rs", ""),
        ("app/.build/checkouts/Parser/Sources/Parser/P.swift", "app"),
        (
            "app/.build/index-build/checkouts/Parser/Sources/Parser/P.swift",
            "app",
        ),
        ("vendor/bundle/ruby/3.4.0/gems/rack/lib/rack.rb", ""),
        ("vendor/acme/lib/src/A.php", ""),
        ("vendored/own/src/lib.rs", "vendored/own"),
    ] {
        assert_eq!(root(&top.join(file), &top, []), top.join(own), "{file}");
    }
    let vendored = top.join("vendor/either/src/lib.rs");
    assert_eq!(
        cargo_package(&vendored, &top),
        Some(top.clone()),
        "cargo is asked about the project, not about the vendored crate"
    );
    let inside = top.join("vendor");
    assert_eq!(
        root(&vendored, &inside, []),
        top.join("vendor/either"),
        "unless merl was opened inside vendor/"
    );
    assert_eq!(
        cargo_package(&vendored, &inside),
        Some(top.join("vendor/either"))
    );
    let inside_build = top.join("app/.build");
    assert_eq!(
        root(
            &top.join("app/.build/checkouts/Parser/Sources/Parser/P.swift"),
            &inside_build,
            []
        ),
        top.join("app/.build/checkouts/Parser"),
        "unless merl was opened inside .build/"
    );
}

#[test]
fn a_member_of_a_uv_workspace_roots_at_the_workspace() {
    let s = Scratch::new("uv-workspace");
    let top = s.root();
    let write = |f: &str, text: &str| {
        let f = top.join(f);
        std::fs::create_dir_all(f.parent().unwrap()).unwrap();
        std::fs::write(f, text).unwrap();
    };
    write(".git/HEAD", "");
    write(
        "pyproject.toml",
        "[tool.uv.workspace]\n\
         members = [\"packages/*\", \"./cli/\", \"deep/**\", \"apps/**/web\", \"lib?\", \"cls[ab]\", \"caret[^a]\", \"lit[^]\", \"rev[z-a]\", \"svc-[!x]\", \"tag-[!x]y\", \"pkg**/sub\", \"a/*\"]\n\
         exclude = [\"packages/old\", \"packages/{{cookiecutter.slug}}\", \"deep/no*\", \"cli/x\", \"a[!x]b\"]\n",
    );
    let project = |name: &str, more: &str| {
        write(
            &format!("{name}/pyproject.toml"),
            &format!("[project]\nname = \"p\"\n{more}"),
        );
    };
    let members = [
        "packages/api",
        "cli",
        "deep/x",
        "deep/x/y",
        "apps/web",
        "apps/one/two/web",
        "liba",
        "clsa",
        "careta",
        "caret^",
        "lit^",
        "svc-a",
        "tag-ay",
        "pkg1/sub",
    ];
    let apart = [
        "packages/api/examples/demo",
        "packages/group/inner",
        "packages/old",
        "packages/{{cookiecutter.slug}}",
        "deep/not/y",
        "libcc",
        "clsc",
        "caretb",
        "reva",
        "svc-x",
        "tag-/y",
        "pkgsub",
        "a/b",
        "tools/lone",
    ];
    for name in members.into_iter().chain(apart) {
        project(name, "");
    }
    project("packages/managed", "[tool.uv]\nmanaged = true\n");
    project("packages/apart", "[tool.uv]\nmanaged = false\n");
    let root = |f: &str| root(&top.join(f).join("src/a.py"), &top, []);
    assert_eq!(
        root("packages/api"),
        top.join("packages/api"),
        "with no .venv at the top there is nothing to find there"
    );
    write(".venv/bin/python", "");
    for member in members.into_iter().chain(["packages/managed"]) {
        assert_eq!(root(member), top, "{member} is a member");
    }
    assert_eq!(root("scripts"), top, "a folder with no pyproject.toml");
    for other in apart.into_iter().chain(["packages/apart"]) {
        assert_eq!(root(other), top.join(other), "{other} is no member");
    }
    let member = top.join("packages/api");
    assert_eq!(
        super::root(&member.join("src/a.py"), "python", &member, [], None),
        member,
        "a workspace above the opened folder is no root"
    );
}

#[test]
fn a_nested_uv_workspace_is_a_boundary_of_its_own() {
    let s = Scratch::new("uv-nested-workspace");
    let top = s.root();
    let write = |f: &str, text: &str| {
        let f = top.join(f);
        std::fs::create_dir_all(f.parent().unwrap()).unwrap();
        std::fs::write(f, text).unwrap();
    };
    write(".git/HEAD", "");
    write(".venv/bin/python", "");
    write(
        "pyproject.toml",
        "[tool.uv.workspace]\nmembers = [\"deep/**\"]\nexclude = [\"deep/own\"]\n",
    );
    write(
        "deep/own/pyproject.toml",
        "[project]\nname = \"own\"\n[tool.uv.workspace]\nmembers = [\"sub\"]\nexclude = [\"out\"]\n",
    );
    for sub in ["deep/own/sub", "deep/own/out", "deep/own/unlisted"] {
        write(
            &format!("{sub}/pyproject.toml"),
            "[project]\nname = \"p\"\n",
        );
    }
    let root = |f: &str| root(&top.join(f).join("src/a.py"), &top, []);
    assert_eq!(root("deep/own"), top.join("deep/own"));
    assert_eq!(
        root("deep/own/sub"),
        top.join("deep/own/sub"),
        "unsynced nested workspace does not leak members to the outer workspace"
    );
    write("deep/own/.venv/bin/python", "");
    assert_eq!(root("deep/own"), top.join("deep/own"));
    assert_eq!(root("deep/own/sub"), top.join("deep/own"));
    assert_eq!(root("deep/own/out"), top.join("deep/own/out"));
    assert_eq!(root("deep/own/unlisted"), top.join("deep/own/unlisted"));
}

#[test]
fn c_family_ids_and_a_c_or_c_plus_plus_root_at_the_nearest_compile_commands_else_the_repository() {
    for (file, text, id) in [
        ("a.c", "", "c"),
        ("a.h", "", "cpp"),
        ("a.cc", "", "cpp"),
        ("a.hpp", "", "cpp"),
        ("a.m", "#import <Foundation/Foundation.h>\n", "objective-c"),
        ("a.m", "function y = f(x)\n  y = x;\nend\n", "m"),
        ("a.mm", "", "objective-cpp"),
    ] {
        assert_eq!(language_id(Path::new(file), text), id, "{file} {text}");
    }
    let s = Scratch::new("c-root");
    let top = s.root();
    let touch = |f: &str| {
        let f = top.join(f);
        std::fs::create_dir_all(f.parent().unwrap()).unwrap();
        std::fs::write(f, "").unwrap();
    };
    touch(".git/HEAD");
    touch("build/compile_commands.json");
    touch("third_party/zlib/compile_commands.json");
    let root = |f: &str| root(&top.join(f), &top, []);
    assert_eq!(
        root("src/main.c"),
        top,
        "build/ is where the commands are, not a root"
    );
    assert_eq!(
        root("third_party/zlib/inflate.c"),
        top.join("third_party/zlib")
    );
}

#[test]
fn a_go_root_is_the_nearest_go_work_else_the_nearest_go_mod_else_the_repository() {
    let s = Scratch::new("go-root");
    let top = s.root();
    let touch = |f: &str| {
        let f = top.join(f);
        std::fs::create_dir_all(f.parent().unwrap()).unwrap();
        std::fs::write(f, "").unwrap();
    };
    touch(".git/HEAD");
    touch("go.mod");
    touch("tools/go.mod");
    let root = |f: &str| root(&top.join(f), &top, []);
    assert_eq!(root("cmd/app/main.go"), top);
    assert_eq!(root("tools/gen/gen.go"), top.join("tools"));
    std::fs::remove_file(top.join("go.mod")).unwrap();
    assert_eq!(root("cmd/app/main.go"), top, "else the repository");
    touch("staging/go.work");
    touch("staging/api/go.mod");
    touch("staging/unlisted/go.mod");
    for module in ["api", "unlisted"] {
        assert_eq!(
            root(&format!("staging/{module}/types.go")),
            top.join("staging"),
            "{module}: one gopls answers for the workspace and a module go.work does not list"
        );
    }
    let api = top.join("staging/api");
    assert_eq!(
        super::root(&api.join("types.go"), "go", &api, [], None),
        api,
        "a go.work above the opened folder is no root"
    );
    touch("go.work");
    assert_eq!(root("cmd/app/main.go"), top);
    assert_eq!(
        root("staging/api/types.go"),
        top.join("staging"),
        "the nearer of two go.work"
    );
}

#[test]
fn a_swift_root_is_the_nearest_package_swift_else_the_repository() {
    let s = Scratch::new("swift-root");
    let top = s.root();
    let touch = |f: &str| {
        let f = top.join(f);
        std::fs::create_dir_all(f.parent().unwrap()).unwrap();
        std::fs::write(f, "").unwrap();
    };
    touch(".git/HEAD");
    touch("Package.swift");
    touch("Examples/Package.swift");
    let root = |f: &str| root(&top.join(f), &top, []);
    assert_eq!(root("Sources/App/main.swift"), top);
    assert_eq!(
        root("Examples/Sources/Demo/main.swift"),
        top.join("Examples")
    );
    std::fs::remove_file(top.join("Package.swift")).unwrap();
    assert_eq!(root("Sources/App/main.swift"), top, "else the repository");
}

#[test]
fn a_dart_root_is_the_nearest_pubspec_yaml_else_the_repository() {
    let s = Scratch::new("dart-root");
    let top = s.root();
    let touch = |f: &str| {
        let f = top.join(f);
        std::fs::create_dir_all(f.parent().unwrap()).unwrap();
        std::fs::write(f, "").unwrap();
    };
    touch(".git/HEAD");
    touch("pubspec.yaml");
    touch("pkgs/shelf/pubspec.yaml");
    let root = |f: &str| root(&top.join(f), &top, []);
    assert_eq!(root("lib/src/app.dart"), top);
    assert_eq!(root("pkgs/shelf/lib/shelf.dart"), top.join("pkgs/shelf"));
    std::fs::remove_file(top.join("pubspec.yaml")).unwrap();
    assert_eq!(root("lib/src/app.dart"), top, "else the repository");
}

#[test]
fn a_member_of_a_pub_workspace_roots_at_the_pubspec_that_lists_the_workspace() {
    let s = Scratch::new("pub-workspace");
    let top = s.root();
    let write = |f: &str, text: &str| {
        let f = top.join(f);
        std::fs::create_dir_all(f.parent().unwrap()).unwrap();
        std::fs::write(f, text).unwrap();
    };
    write(".git/HEAD", "");
    write(
        "pubspec.yaml",
        "name: _\nworkspace:\n  - protobuf\n  - tools\n",
    );
    write(
        "protobuf/pubspec.yaml",
        "name: protobuf\nresolution: workspace\n",
    );
    write(
        "tools/pubspec.yaml",
        "name: tools\nresolution: 'workspace' # with the rest\nworkspace: [gen]\n",
    );
    write(
        "tools/gen/pubspec.yaml",
        "name: gen\nresolution: workspace\n",
    );
    write(
        "example/pubspec.yaml",
        "name: example\ndependencies:\n  protobuf:\n    path: ../protobuf\n",
    );
    let root = |f: &str| root(&top.join(f), &top, []);
    assert_eq!(root("tool/release.dart"), top);
    assert_eq!(root("protobuf/lib/protobuf.dart"), top);
    assert_eq!(
        root("tools/lib/tools.dart"),
        top,
        "a member that lists members of its own is still a member"
    );
    assert_eq!(root("tools/gen/lib/gen.dart"), top, "and so are they");
    assert_eq!(
        root("example/lib/main.dart"),
        top.join("example"),
        "a package that is no member keeps a server of its own"
    );
    let member = top.join("protobuf");
    assert_eq!(
        super::root(&member.join("lib/protobuf.dart"), "dart", &member, [], None),
        member,
        "a workspace above the opened folder is no root"
    );
    write("local/pubspec.yaml", "name: local\nresolution: local\n");
    assert_eq!(
        root("local/lib/local.dart"),
        top.join("local"),
        "a resolution other than workspace makes no member"
    );
    write("vend/pubspec.yaml", "name: vend\nworkspace:\n  - m\n");
    write(
        "vend/m/pubspec.yaml",
        "name: m\nresolution: \"workspace\"\n",
    );
    assert_eq!(
        root("vend/m/lib/m.dart"),
        top.join("vend"),
        "the nearer of two workspaces"
    );
}

struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("merl-lsp-{name}-{}", std::process::id()));
        drop(std::fs::remove_dir_all(&dir));
        std::fs::create_dir_all(dir.join("root")).unwrap();
        Self(dir)
    }

    fn root(&self) -> PathBuf {
        self.0.join("root")
    }

    fn start(&self, on: &Value) -> Server {
        self.start_at(&self.root(), on, Ready::Initialized)
    }

    fn start_at(&self, root: &Path, on: &Value, ready: Ready) -> Server {
        self.start_with(root, on, ready, Docs::default())
    }

    fn start_with(&self, root: &Path, on: &Value, ready: Ready, docs: Docs) -> Server {
        let table = json!({ "log": self.0.join("got.jsonl"), "on": on });
        let launch = Launch {
            command: std::env::current_exe().unwrap(),
            args: ["--exact", stand_in::TEST, "--nocapture"]
                .map(OsString::from)
                .to_vec(),
            env: std::env::vars_os()
                .filter(|(k, _)| k != "CARGO")
                .chain([(stand_in::TABLE.into(), table.to_string().into())])
                .collect(),
            options: json!({ "from": "the caller" }),
            settings: json!({ "python": { "pythonPath": "/venv/bin/python" } }),
            ready,
        };
        Server::holding(docs, launch, root, self.0.join("cache/servers.log"))
    }

    fn got(&self) -> Vec<Value> {
        std::fs::read_to_string(self.0.join("got.jsonl"))
            .unwrap_or_default()
            .lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect()
    }

    fn methods(&self) -> Vec<String> {
        self.got()
            .iter()
            .filter_map(|m| m["method"].as_str().map(str::to_owned))
            .collect()
    }

    fn first(&self, method: &str) -> Value {
        self.got()
            .into_iter()
            .find(|m| m["method"] == method)
            .unwrap_or_else(|| panic!("the stand-in got no {method}: {:?}", self.methods()))
    }

    fn until(&self, what: impl Fn(&[Value]) -> bool) -> Vec<Value> {
        let by = Instant::now() + LONG;
        loop {
            let got = self.got();
            if what(&got) {
                return got;
            }
            assert!(Instant::now() < by, "the stand-in never got it: {got:?}");
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    fn pids(&self) -> Vec<u32> {
        self.got()
            .iter()
            .filter_map(|m| m["pid"].as_u64())
            .map(|p| u32::try_from(p).unwrap())
            .collect()
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        drop(std::fs::remove_dir_all(&self.0));
    }
}

fn alive(pid: u32) -> bool {
    Command::new("ps")
        .args(["-p", &pid.to_string()])
        .stdout(Stdio::null())
        .status()
        .unwrap()
        .success()
}

fn answer(asked: &Asked) -> Vec<Place> {
    asked.answer.recv_timeout(LONG).unwrap().unwrap()
}

fn wait_for(server: &mut Server, state: State) {
    let by = Instant::now() + LONG;
    while server.state() != state {
        assert!(
            Instant::now() < by,
            "the server stayed {:?}",
            server.state()
        );
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn at(uri: &str, line: usize, character: usize) -> Value {
    let start = json!({ "line": line, "character": character });
    json!({ "uri": uri, "range": { "start": start, "end": start } })
}

fn definition_replies(result: &Value) -> Value {
    json!({ "textDocument/definition": [{ "result": result }] })
}

#[test]
fn a_position_crosses_multi_byte_text_in_utf_16_when_the_server_offers_nothing_else() {
    let s = Scratch::new("utf16");
    let file = s.root().join("a.rs");
    let mut server = s.start(&definition_replies(&at("$uri", 0, 7)));
    let text = "let é𝄞 = 1;\nuse é𝄞x;\n";
    let asked = server
        .definition(&file, text.into(), 1, "use é𝄞".len())
        .unwrap();
    let place = Place {
        path: file.clone(),
        line: 0,
        col: "let é𝄞".len(),
        end: (0, "let é𝄞".len()),
    };
    assert_eq!(answer(&asked), vec![place]);
    let asked = s.first("textDocument/definition")["params"]["position"].clone();
    assert_eq!(asked, json!({ "line": 1, "character": 7 }));
}

#[test]
fn a_position_is_counted_in_bytes_when_the_server_takes_utf_8() {
    let s = Scratch::new("utf8");
    let file = s.root().join("a.rs");
    let on = json!({
        "initialize": [{ "result": { "capabilities": { "positionEncoding": "utf-8", "definitionProvider": true } } }],
        "textDocument/definition": [{ "result": [at("$uri", 0, 10)] }],
    });
    let mut server = s.start(&on);
    server.open(&file, "on disk\n".into());
    wait_for(&mut server, State::Ready);
    let unsaved = "let é𝄞 = 1;\nuse é𝄞x;\n";
    let asked = server
        .definition(&file, unsaved.into(), 1, "use é𝄞".len())
        .unwrap();
    let place = Place {
        path: file.clone(),
        line: 0,
        col: "let é𝄞".len(),
        end: (0, "let é𝄞".len()),
    };
    assert_eq!(answer(&asked), vec![place]);
    let initialize = &s.first("initialize")["params"];
    assert_eq!(
        initialize["capabilities"]["general"]["positionEncodings"],
        json!(["utf-8", "utf-16"])
    );
    assert_eq!(
        initialize["initializationOptions"],
        json!({ "from": "the caller" })
    );
    assert_eq!(
        s.first("textDocument/definition")["params"]["position"],
        json!({ "line": 1, "character": 10 })
    );
    let change = &s.first("textDocument/didChange")["params"];
    assert_eq!(change["contentChanges"][0]["text"], unsaved);
    assert_eq!(change["textDocument"]["version"], 2);
    let order = s.methods();
    let change_at = order.iter().position(|m| m == "textDocument/didChange");
    let ask_at = order.iter().position(|m| m == "textDocument/definition");
    assert!(change_at < ask_at, "{order:?}");
}

#[test]
fn a_utf_8_column_in_an_unopened_file_that_is_not_utf_8_keeps_its_line() {
    let s = Scratch::new("latin1");
    let file = s.root().join("latin1.c");
    std::fs::write(&file, b"int caf\xe9 = 1;\nint abcdef = 2;\n").unwrap();
    let real = std::fs::canonicalize(&file).unwrap();
    let on = json!({
        "initialize": [{ "result": { "capabilities": { "positionEncoding": "utf-8", "definitionProvider": true } } }],
        "textDocument/definition": [{ "result": at(&wire::uri(&real), 1, 4) }],
    });
    let mut server = s.start(&on);
    let asked = server
        .definition(&s.root().join("a.c"), "int x = abcdef;\n".into(), 0, 8)
        .unwrap();
    let place = Place {
        path: file,
        line: 1,
        col: 4,
        end: (1, 4),
    };
    assert_eq!(answer(&asked), vec![place]);
}

#[test]
fn crlf_text_is_sent_as_it_is_and_its_columns_ignore_the_carriage_return() {
    let s = Scratch::new("crlf");
    let file = s.root().join("a.py");
    let mut server = s.start(&definition_replies(&at("$uri", 1, 3)));
    let text = "a\r\nbé x\r\n";
    let asked = server
        .definition(&file, text.into(), 1, "bé ".len())
        .unwrap();
    let place = Place {
        path: file.clone(),
        line: 1,
        col: "bé ".len(),
        end: (1, "bé ".len()),
    };
    assert_eq!(answer(&asked), vec![place]);
    assert_eq!(
        s.first("textDocument/didOpen")["params"]["textDocument"]["text"],
        text
    );
    assert_eq!(
        s.first("textDocument/definition")["params"]["position"],
        json!({ "line": 1, "character": 3 })
    );
}

#[test]
fn a_file_with_no_final_newline_is_sent_without_one() {
    let s = Scratch::new("no-newline");
    let file = s.root().join("a.rs");
    let mut server = s.start(&definition_replies(&at("$uri", 0, 3)));
    let text = "fn a() {}\nfn b() { a() }";
    let asked = server.definition(&file, text.into(), 1, 9).unwrap();
    let place = Place {
        path: file.clone(),
        line: 0,
        col: 3,
        end: (0, 3),
    };
    assert_eq!(answer(&asked), vec![place]);
    let open = &s.first("textDocument/didOpen")["params"]["textDocument"];
    assert_eq!(open["text"], text);
    assert_eq!(open["languageId"], "rust");
}

#[test]
fn a_symlinked_root_is_sent_as_its_real_path_and_answered_as_the_caller_s() {
    let s = Scratch::new("symlink");
    let real = s.0.join("real");
    std::fs::create_dir_all(&real).unwrap();
    let link = s.0.join("link");
    std::os::unix::fs::symlink(&real, &link).unwrap();
    let file = link.join("a.rs");
    let mut server = s.start_at(
        &link,
        &definition_replies(&at("$uri", 0, 0)),
        Ready::Initialized,
    );
    let asked = server
        .definition(&file, "fn a() {}\n".into(), 0, 3)
        .unwrap();
    let place = Place {
        path: file,
        line: 0,
        col: 0,
        end: (0, 0),
    };
    assert_eq!(answer(&asked), vec![place]);
    let real_file = wire::uri(&std::fs::canonicalize(&real).unwrap().join("a.rs"));
    let open = s.first("textDocument/didOpen");
    assert_eq!(open["params"]["textDocument"]["uri"], real_file.as_str());
    let ask = s.first("textDocument/definition");
    assert_eq!(ask["params"]["textDocument"]["uri"], real_file.as_str());
}

#[test]
fn a_reply_that_comes_after_its_cancel_reaches_nobody() {
    let s = Scratch::new("cancel");
    let file = s.root().join("a.rs");
    let late = json!({ "jsonrpc": "2.0", "id": "$id", "result": at("file:///late.rs", 9, 0) });
    let mut server = s.start(&json!({
        "textDocument/definition": [{ "silent": true }, { "result": at("$uri", 2, 0) }],
        "$/cancelRequest": [{ "send": [late] }],
    }));
    let text = "a\nb\nc\n";
    let first = server.definition(&file, text.into(), 0, 0).unwrap();
    s.until(|got| got.iter().any(|m| m["method"] == "textDocument/definition"));
    drop(first);
    let second = server.definition(&file, text.into(), 1, 0).unwrap();
    let place = Place {
        path: file,
        line: 2,
        col: 0,
        end: (2, 0),
    };
    assert_eq!(answer(&second), vec![place]);
    let asked = s.first("textDocument/definition")["id"].clone();
    assert_eq!(s.first("$/cancelRequest")["params"]["id"], asked);
}

#[test]
fn a_server_that_exits_mid_request_is_logged_started_once_more_then_left_down() {
    let s = Scratch::new("exit");
    let file = s.root().join("a.rs");
    let mut server = s.start(&json!({
        "textDocument/definition": [{ "stderr": "boom: the stand-in fell over", "exit": 3, "silent": true }],
    }));
    server.open(&file, "fn a() {}\n".into());
    server.open(&s.root().join("c.rs"), "fn c() {}\n".into());
    let asked = server
        .definition(&file, "fn a() {}\n".into(), 0, 3)
        .unwrap();
    let gone = asked.answer.recv_timeout(LONG);
    assert_eq!(gone, Err(RecvTimeoutError::Disconnected));
    assert_eq!(server.state(), State::Exited);
    let log = std::fs::read_to_string(s.0.join("cache/servers.log")).unwrap();
    assert!(log.contains("exited: exit status: 3"), "{log}");
    assert!(log.contains("boom: the stand-in fell over"), "{log}");
    server.open(&s.root().join("b.rs"), "fn b() {}\n".into());
    let asked = server
        .definition(&file, "fn a() {}\n".into(), 0, 3)
        .unwrap();
    let gone = asked.answer.recv_timeout(LONG);
    assert_eq!(gone, Err(RecvTimeoutError::Disconnected));
    assert_eq!(server.state(), State::Down);
    assert!(
        server
            .definition(&file, "fn a() {}\n".into(), 0, 3)
            .is_none()
    );
    let pids = s.pids();
    assert_eq!(pids.len(), 2, "{pids:?}");
    let second: Vec<String> = s
        .got()
        .iter()
        .skip_while(|m| m["pid"].as_u64() != Some(u64::from(pids[1])))
        .filter_map(|m| m["method"].as_str().map(str::to_owned))
        .collect();
    assert_eq!(
        second,
        [
            "initialize",
            "initialized",
            "textDocument/didOpen",
            "textDocument/didOpen",
            "textDocument/didOpen",
            "textDocument/definition"
        ]
    );
}

#[test]
fn a_file_left_or_opened_while_its_server_is_dying_is_what_the_restart_reopens() {
    let s = Scratch::new("dying");
    let [a, b, c] = ["a.rs", "b.rs", "c.rs"].map(|n| s.root().join(n));
    let (left, _) = written(&s, "left.rs", "fn rewritten() {}\n");
    let mut server = s.start(&json!({
        "textDocument/implementation": [{ "exit": 3, "silent": true, "stderr_open_s": 3 }],
    }));
    server.open(&a, "fn a() {}\n".into());
    server.open(&left, "fn left() {}\n".into());
    server.open(&c, "fn c() {}\n".into());
    let first = server
        .implementation(&c, "fn c() {}\n".into(), 0, 3)
        .unwrap();
    s.until(|got| (got.iter()).any(|m| m["method"] == "textDocument/implementation"));
    let pid = s.pids()[0];
    let by = Instant::now() + LONG;
    while alive(pid) {
        assert!(Instant::now() < by, "the stand-in never exited");
        std::thread::sleep(Duration::from_millis(10));
    }
    let missed = "the worker ended before the test had acted: the test is too slow, not merl";
    server.close(&a);
    server.leave(&left);
    server.open(&b, "fn b() {}\n".into());
    assert_ne!(server.state(), State::Exited, "{missed}");
    let lost = server.definition(&c, "fn c() {}\n".into(), 0, 3).unwrap();
    server.open(&c, "fn c2() {}\n".into());
    assert_ne!(server.state(), State::Exited, "{missed}");
    for asked in [first, lost] {
        let gone = asked.answer.recv_timeout(LONG);
        assert_eq!(gone, Err(RecvTimeoutError::Disconnected));
    }
    wait_for(&mut server, State::Exited);
    let again = server.definition(&b, "fn b() {}\n".into(), 0, 3).unwrap();
    assert_eq!(answer(&again), Vec::new());
    assert_eq!(
        reopened_by_the_second(&s),
        [
            ("b.rs", "fn b() {}\n"),
            ("c.rs", "fn c2() {}\n"),
            ("left.rs", "fn rewritten() {}\n")
        ]
        .map(|(n, t)| (n.into(), t.into()))
    );
}

#[test]
fn a_file_left_or_opened_after_its_server_ended_and_before_its_reap_is_reopened() {
    let s = Scratch::new("ended");
    let [a, b, c] = ["a.rs", "b.rs", "c.rs"].map(|n| s.root().join(n));
    let (left, _) = written(&s, "left.rs", "fn rewritten() {}\n");
    let mut server = s.start(&json!({
        "textDocument/implementation": [{ "exit": 3, "silent": true }],
    }));
    server.open(&a, "fn a() {}\n".into());
    server.open(&left, "fn left() {}\n".into());
    server.open(&c, "fn c() {}\n".into());
    let first = server
        .implementation(&c, "fn c() {}\n".into(), 0, 3)
        .unwrap();
    let gone = first.answer.recv_timeout(LONG);
    assert_eq!(gone, Err(RecvTimeoutError::Disconnected));
    server.close(&a);
    server.leave(&left);
    server.open(&b, "fn b() {}\n".into());
    let again = server.definition(&c, "fn c() {}\n".into(), 0, 3).unwrap();
    assert_eq!(answer(&again), Vec::new());
    assert_eq!(
        reopened_by_the_second(&s),
        [
            ("b.rs", "fn b() {}\n"),
            ("c.rs", "fn c() {}\n"),
            ("left.rs", "fn rewritten() {}\n")
        ]
        .map(|(n, t)| (n.into(), t.into()))
    );
}

fn reopened_by_the_second(s: &Scratch) -> Vec<(String, String)> {
    let pids = s.pids();
    assert_eq!(pids.len(), 2, "{pids:?}");
    let mut reopened: Vec<(String, String)> = s
        .got()
        .iter()
        .skip_while(|m| m["pid"].as_u64() != Some(u64::from(pids[1])))
        .filter(|m| m["method"] == "textDocument/didOpen")
        .filter_map(|m| {
            let doc = &m["params"]["textDocument"];
            let name = doc["uri"].as_str()?.rsplit('/').next()?;
            Some((name.to_owned(), doc["text"].as_str()?.to_owned()))
        })
        .collect();
    reopened.sort();
    reopened
}

#[test]
fn a_command_that_does_not_start_is_logged_tried_once_more_then_left_down() {
    let s = Scratch::new("missing");
    let launch = Launch {
        command: s.0.join("no-such-server"),
        args: Vec::new(),
        env: Vec::new(),
        options: Value::Null,
        settings: Value::Null,
        ready: Ready::Initialized,
    };
    let mut server = Server::start(launch, &s.root(), s.0.join("cache/servers.log"));
    assert_eq!(server.state(), State::Exited);
    let file = s.root().join("a.rs");
    assert!(server.definition(&file, String::new(), 0, 0).is_none());
    assert_eq!(server.state(), State::Down);
    let log = std::fs::read_to_string(s.0.join("cache/servers.log")).unwrap();
    assert_eq!(
        log.matches("no-such-server did not start").count(),
        2,
        "{log}"
    );
}

#[test]
fn a_second_death_within_thirty_seconds_leaves_the_server_down() {
    let first = Instant::now();
    assert_eq!(after_death(None, first), State::Exited);
    let soon = first + Duration::from_secs(29);
    assert_eq!(after_death(Some(first), soon), State::Down);
    let later = first + Duration::from_secs(31);
    assert_eq!(after_death(Some(first), later), State::Exited);
}

#[test]
fn a_server_that_never_answers_holds_the_request_and_is_killed_half_a_second_after_quit() {
    let s = Scratch::new("deaf");
    let file = s.root().join("a.rs");
    let mut server = s.start(&json!({
        "initialize": [{ "silent": true }],
        "shutdown": [{ "silent": true }],
        "exit": [{}],
    }));
    let asked = server
        .definition(&file, "fn a() {}\n".into(), 0, 3)
        .unwrap();
    let got = s.until(|got| got.iter().any(|m| m["method"] == "initialize"));
    let pid = s.pids()[0];
    assert_eq!(
        asked.answer.recv_timeout(Duration::from_millis(300)),
        Err(RecvTimeoutError::Timeout)
    );
    assert_eq!(server.state(), State::Loading);
    assert!(!got.iter().any(|m| m["method"] == "textDocument/definition"));
    let quit = Instant::now();
    drop(asked);
    drop(server);
    assert!(quit.elapsed() >= QUIT_GRACE, "{:?}", quit.elapsed());
    assert!(!alive(pid));
    assert!(s.methods().contains(&"shutdown".to_owned()));
}

#[test]
fn a_server_killed_after_quit_takes_its_children_with_it() {
    let s = Scratch::new("children");
    let server = s.start(&json!({
        "initialized": [{ "child": true }],
        "shutdown": [{ "silent": true }],
        "exit": [{}],
    }));
    let child = child_of(&s);
    assert!(alive(child));
    drop(server);
    wait_gone(child);
}

fn child_of(s: &Scratch) -> u32 {
    let got = s.until(|got| got.iter().any(|m| m["child"].is_u64()));
    let child = got.iter().find_map(|m| m["child"].as_u64()).unwrap();
    u32::try_from(child).unwrap()
}

fn wait_gone(pid: u32) {
    let by = Instant::now() + LONG;
    while alive(pid) {
        assert!(Instant::now() < by, "the server's child outlived its kill");
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn a_dropped_client_shuts_its_server_down_and_leaves_no_process() {
    let s = Scratch::new("quit");
    let (a, b) = (s.root().join("a.rs"), s.root().join("b.rs"));
    let mut server = s.start(&json!({}));
    wait_for(&mut server, State::Ready);
    server.open(&a, "fn a() {}\n".into());
    server.open(&b, "fn b() {}\n".into());
    server.close(&a);
    s.until(|got| got.iter().any(|m| m["method"] == "textDocument/didClose"));
    let pid = s.pids()[0];
    let env = s.got()[0]["env"].clone();
    assert!(env.as_array().unwrap().contains(&json!(stand_in::TABLE)));
    assert!(!env.as_array().unwrap().contains(&json!("CARGO")), "{env}");
    drop(server);
    assert!(!alive(pid));
    let order = s.methods();
    let shutdown = order.iter().position(|m| m == "shutdown").unwrap();
    assert_eq!(order[shutdown + 1..], ["exit"], "{order:?}");
    let close = s.first("textDocument/didClose");
    assert_eq!(
        close["params"]["textDocument"]["uri"],
        s.first("textDocument/didOpen")["params"]["textDocument"]["uri"]
    );
}

#[test]
fn a_request_waits_until_a_server_that_reports_quiescence_is_quiescent() {
    let s = Scratch::new("quiescent");
    let file = s.root().join("a.rs");
    let status = |quiescent: bool| {
        json!({ "jsonrpc": "2.0", "method": "experimental/serverStatus",
                "params": { "health": "ok", "quiescent": quiescent } })
    };
    let on = json!({
        "initialized": [{ "send": [status(false)] }],
        "textDocument/didChange": [{ "send": [status(true)] }],
        "textDocument/definition": [{ "result": at("$uri", 0, 0) }],
    });
    let mut server = s.start_at(&s.root(), &on, Ready::Quiescent);
    server.open(&file, "fn a() {}\n".into());
    let asked = server
        .definition(&file, "fn a() {}\n".into(), 0, 3)
        .unwrap();
    s.until(|got| got.iter().any(|m| m["method"] == "textDocument/didOpen"));
    assert_eq!(
        asked.answer.recv_timeout(Duration::from_millis(300)),
        Err(RecvTimeoutError::Timeout)
    );
    assert_eq!(server.state(), State::Loading);
    assert!(!s.methods().contains(&"textDocument/definition".to_owned()));
    server.open(&file, "fn a() {}\nfn b() {}\n".into());
    assert_eq!(answer(&asked).len(), 1);
    wait_for(&mut server, State::Ready);
    let order = s.methods();
    let ask_at = order.iter().position(|m| m == "textDocument/definition");
    assert!(order.iter().position(|m| m == "textDocument/didChange") < ask_at);
    let initialize = &s.first("initialize")["params"]["capabilities"];
    assert_eq!(initialize["experimental"]["serverStatusNotification"], true);
}

#[test]
fn work_done_progress_shows_as_loading_and_the_server_s_requests_are_answered() {
    let s = Scratch::new("progress");
    let progress = |kind: &str| {
        json!({ "jsonrpc": "2.0", "method": "$/progress",
                "params": { "token": "t", "value": { "kind": kind, "title": "indexing" } } })
    };
    let on = json!({
        "initialized": [{ "send": [
            progress("begin"),
            { "jsonrpc": "2.0", "id": "w", "method": "window/workDoneProgress/create", "params": { "token": "t" } },
            { "jsonrpc": "2.0", "id": "c", "method": "workspace/configuration", "params": { "items": [{}, {}] } },
            { "jsonrpc": "2.0", "id": "u", "method": "merl/unknown" },
        ] }],
        "textDocument/didOpen": [{ "send": [progress("end")] }],
    });
    let mut server = s.start(&on);
    let got = s.until(|got| got.iter().any(|m| m["id"] == "u"));
    assert_eq!(server.state(), State::Loading);
    let reply = |id: &str| got.iter().find(|m| m["id"] == id).unwrap().clone();
    assert_eq!(reply("w")["result"], Value::Null);
    assert_eq!(reply("c")["result"], json!([null, null]));
    assert_eq!(reply("u")["error"]["code"], -32601);
    server.open(&s.root().join("a.rs"), "fn a() {}\n".into());
    wait_for(&mut server, State::Ready);
}

#[test]
fn open_files_are_closed_oldest_first_once_their_text_passes_the_budget() {
    let doc = |name: &str, text: &str| Doc {
        path: PathBuf::from(name),
        uri: name.to_owned(),
        text: text.to_owned(),
        version: 1,
        opened: std::time::UNIX_EPOCH,
        left: false,
        returned: false,
    };
    let mut docs = Docs::under(25);
    assert_eq!(docs.show(doc("a", "0123456789")), (Shown::New, vec![]));
    assert_eq!(docs.show(doc("b", "0123456789")), (Shown::New, vec![]));
    assert_eq!(docs.show(doc("a", "0123456789")), (Shown::Same, vec![]));
    let (shown, closed) = docs.show(doc("c", "0123456789"));
    assert_eq!((shown, closed), (Shown::New, vec![doc("b", "0123456789")]));
    let (shown, closed) = docs.show(doc("a", "changed"));
    assert_eq!((shown, closed.len()), (Shown::Changed, 0));
    let (shown, closed) = docs.show(doc("big", &"x".repeat(40)));
    assert_eq!((shown, closed.len()), (Shown::New, 2));
}

fn sent(s: &Scratch) -> Vec<String> {
    (s.got().iter())
        .filter_map(|m| {
            let what = m["method"].as_str()?.strip_prefix("textDocument/")?;
            let uri = m["params"]["textDocument"]["uri"].as_str()?;
            Some(format!("{what} {}", uri.rsplit('/').next()?))
        })
        .collect()
}

fn written(s: &Scratch, name: &str, text: &str) -> (PathBuf, String) {
    let file = s.root().join(name);
    std::fs::write(&file, text).unwrap();
    (file, text.to_owned())
}

fn visit(server: &mut Server, (file, text): &(PathBuf, String)) {
    let asked = server.definition(file, text.clone(), 0, 0).unwrap();
    assert_eq!(answer(&asked).len(), 1);
    server.leave(file);
}

fn in_a_file_nobody_touches(line: usize) -> Value {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");
    at(&wire::uri(&manifest), line, 0)
}

fn answers_somewhere() -> Value {
    definition_replies(&in_a_file_nobody_touches(0))
}

#[test]
fn a_document_past_the_budget_is_closed_in_the_running_server() {
    let s = Scratch::new("budget");
    let mut server = s.start_with(
        &s.root(),
        &answers_somewhere(),
        Ready::Initialized,
        Docs::under(25),
    );
    let [a, b] = ["a.rs", "b.rs"].map(|n| written(&s, n, "fn a_long_name() {}\n"));
    wait_for(&mut server, State::Ready);
    visit(&mut server, &a);
    visit(&mut server, &b);
    assert_eq!(
        sent(&s),
        [
            "didOpen a.rs",
            "definition a.rs",
            "didClose a.rs",
            "didOpen b.rs",
            "definition b.rs"
        ]
    );
}

#[test]
fn the_last_three_files_shown_stay_open_and_a_fourth_closes_the_oldest() {
    let s = Scratch::new("kept");
    let mut server = s.start(&answers_somewhere());
    let [a, b, c, d] = ["a.rs", "b.rs", "c.rs", "d.rs"].map(|n| written(&s, n, "fn x() {}\n"));
    wait_for(&mut server, State::Ready);
    for file in [&a, &b, &c, &a, &d] {
        visit(&mut server, file);
    }
    assert_eq!(
        sent(&s),
        [
            "didOpen a.rs",
            "definition a.rs",
            "didOpen b.rs",
            "definition b.rs",
            "didOpen c.rs",
            "definition c.rs",
            "definition a.rs",
            "didClose b.rs",
            "didOpen d.rs",
            "definition d.rs"
        ]
    );
}

#[test]
fn a_kept_file_rewritten_on_disk_is_sent_again_at_once_and_a_deleted_one_closed() {
    let s = Scratch::new("kept-rewritten");
    let mut server = s.start(&answers_somewhere());
    let [a, b] = ["a.rs", "b.rs"].map(|n| written(&s, n, "fn x() {}\n"));
    wait_for(&mut server, State::Ready);
    visit(&mut server, &a);
    visit(&mut server, &b);
    written(&s, "a.rs", "\u{feff}\nfn x() {}\n");
    server.on_disk(std::slice::from_ref(&a.0), false);
    let got = s.until(|got| (got.iter()).any(|m| m["method"] == "textDocument/didChange"));
    let change = &got.last().unwrap()["params"];
    assert_eq!(change["contentChanges"][0]["text"], "\nfn x() {}\n");
    assert_eq!(change["textDocument"]["version"], 2);
    std::fs::remove_file(&a.0).unwrap();
    server.on_disk(std::slice::from_ref(&a.0), false);
    s.until(|got| (got.iter()).any(|m| m["method"] == "textDocument/didClose"));
    assert_eq!(sent(&s)[4..], ["didChange a.rs", "didClose a.rs"]);
}

#[test]
fn a_kept_file_shown_by_another_path_is_not_opened_twice_and_hears_of_a_change_by_either() {
    let s = Scratch::new("kept-two-paths");
    let mut server = s.start(&answers_somewhere());
    let (real, link) = (s.0.join("lib"), s.0.join("link"));
    std::fs::create_dir_all(&real).unwrap();
    std::os::unix::fs::symlink(&real, &link).unwrap();
    std::fs::write(real.join("l.rs"), "fn l() {}\n").unwrap();
    wait_for(&mut server, State::Ready);
    for dir in [&real, &link] {
        visit(&mut server, &(dir.join("l.rs"), "fn l() {}\n".into()));
    }
    std::fs::write(real.join("l.rs"), "\nfn l() {}\n").unwrap();
    server.on_disk(&[real.join("l.rs").canonicalize().unwrap()], false);
    s.until(|got| (got.iter()).any(|m| m["method"] == "textDocument/didChange"));
    assert_eq!(
        sent(&s),
        [
            "didOpen l.rs",
            "definition l.rs",
            "definition l.rs",
            "didChange l.rs"
        ]
    );
}

#[test]
fn a_kept_path_that_now_leads_to_another_file_is_asked_about_there() {
    let s = Scratch::new("kept-repointed");
    let mut server = s.start(&answers_somewhere());
    let link = s.0.join("current");
    let file = (link.join("l.rs"), "fn l() {}\n".to_owned());
    for version in ["v1", "v2"] {
        let dir = s.0.join(version);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("l.rs"), &file.1).unwrap();
        drop(std::fs::remove_file(&link));
        std::os::unix::fs::symlink(&dir, &link).unwrap();
        visit(&mut server, &file);
    }
    let versions = s.got().into_iter().filter_map(|m| {
        let uri = m["params"]["textDocument"]["uri"].as_str()?.to_owned();
        let what = m["method"].as_str()?.strip_prefix("textDocument/")?;
        Some(format!("{what} {}", uri.rsplit('/').nth(1)?))
    });
    assert_eq!(
        versions.collect::<Vec<_>>(),
        [
            "didOpen v1",
            "definition v1",
            "didClose v1",
            "didOpen v2",
            "definition v2"
        ]
    );
}

#[test]
fn a_kept_file_that_differs_only_in_line_endings_is_not_sent_and_one_turned_binary_is_closed() {
    let s = Scratch::new("kept-endings");
    let mut server = s.start(&answers_somewhere());
    let a = (written(&s, "a.rs", "a\r\nb\n").0, "a\r\nb\r\n".to_owned());
    let b = written(&s, "b.rs", "fn b() {}\n");
    wait_for(&mut server, State::Ready);
    visit(&mut server, &a);
    visit(&mut server, &b);
    written(&s, "a.rs", "\0");
    visit(&mut server, &b);
    assert_eq!(
        sent(&s)[2..],
        [
            "didOpen b.rs",
            "definition b.rs",
            "didClose a.rs",
            "definition b.rs"
        ]
    );
}

fn progress(kind: &str) -> Value {
    json!({ "jsonrpc": "2.0", "method": "$/progress",
        "params": { "token": "index", "value": { "kind": kind } } })
}

#[test]
fn a_file_come_back_to_is_opened_anew_when_its_answer_is_in_a_file_changed_since_or_none() {
    let s = Scratch::new("kept-stale");
    let main = written(&s, "main.cc", "#include \"a.h\"\n");
    let header = written(&s, "a.h", "int a();\n");
    let on_line = |line| json!({ "result": at(&wire::uri(&header.0), line, 4) });
    let mut server = s.start(&json!({
        "initialized": [{ "send": [progress("begin"), progress("end")] }],
        "textDocument/definition":
            [on_line(0), on_line(0), on_line(0), on_line(1), { "result": null }, on_line(1)],
    }));
    let d = |server: &mut Server| {
        let asked = server.definition(&main.0, main.1.clone(), 0, 0).unwrap();
        answer(&asked)[0].line
    };
    let back = |server: &mut Server| {
        server.leave(&main.0);
        server.open(&main.0, main.1.clone());
    };
    wait_for(&mut server, State::Ready);
    assert_eq!(d(&mut server), 0);
    back(&mut server);
    assert_eq!(d(&mut server), 0);
    assert_eq!(sent(&s)[1..], ["definition main.cc", "definition main.cc"]);
    std::thread::sleep(Duration::from_millis(30));
    written(&s, "a.h", "\nint a();\n");
    assert_eq!(d(&mut server), 1, "the old line is asked again");
    let anew = [
        "definition main.cc",
        "didClose main.cc",
        "didOpen main.cc",
        "definition main.cc",
    ];
    assert_eq!(sent(&s)[3..], anew);
    back(&mut server);
    assert_eq!(d(&mut server), 1, "no answer is asked again");
    assert_eq!(sent(&s)[7..], anew);
}

#[test]
fn an_answer_in_a_file_moved_away_or_under_a_folder_swapped_in_is_asked_again() {
    let renames = [
        ("moved", vec![("inc/a.h", "a.h")]),
        ("swapped", vec![("inc", "old"), ("new", "inc")]),
    ];
    for (tag, renames) in renames {
        let s = Scratch::new(&format!("kept-{tag}"));
        for dir in ["inc", "new"] {
            std::fs::create_dir_all(s.root().join(dir)).unwrap();
            written(&s, &format!("{dir}/a.h"), "int a();\n");
        }
        let main = written(&s, "main.cc", "#include \"a.h\"\n");
        std::thread::sleep(Duration::from_millis(30));
        let kept = json!({ "result": at(&wire::uri(&s.root().join("inc/a.h")), 0, 4) });
        let anew = json!({ "result": in_a_file_nobody_touches(5) });
        let mut server = s.start(&json!({
            "textDocument/definition": [kept, kept, kept, anew],
        }));
        wait_for(&mut server, State::Ready);
        let mut lines = Vec::new();
        for visits in 0..3 {
            if visits == 2 {
                std::thread::sleep(Duration::from_millis(30));
                for (from, to) in &renames {
                    std::fs::rename(s.root().join(from), s.root().join(to)).unwrap();
                }
            }
            let asked = server.definition(&main.0, main.1.clone(), 0, 0).unwrap();
            lines.push(answer(&asked)[0].line);
            server.leave(&main.0);
        }
        assert_eq!(lines, [0, 0, 5], "{tag}");
    }
}

#[test]
fn a_file_that_never_left_the_screen_is_not_opened_anew() {
    let s = Scratch::new("never-left");
    let main = written(&s, "main.cc", "#include \"a.h\"\n");
    let header = written(&s, "a.h", "int a();\n");
    let mut server = s.start(&definition_replies(&at(&wire::uri(&header.0), 0, 4)));
    wait_for(&mut server, State::Ready);
    for _ in 0..2 {
        let asked = server.definition(&main.0, main.1.clone(), 0, 0).unwrap();
        assert_eq!(answer(&asked)[0].line, 0);
        std::thread::sleep(Duration::from_millis(30));
        written(&s, "a.h", "\nint a();\n");
    }
    assert_eq!(
        sent(&s),
        [
            "didOpen main.cc",
            "definition main.cc",
            "definition main.cc"
        ]
    );
}

#[test]
fn the_root_is_the_nearest_marker_else_the_repository_never_above_the_opened_folder() {
    let s = Scratch::new("root");
    let top = s.root().join("repo");
    let dir = |d: &Path| std::fs::create_dir_all(d).unwrap();
    let touch = |f: PathBuf| std::fs::write(f, "").unwrap();
    dir(&top.join(".git"));
    dir(&top.join("crates/one/src"));
    dir(&top.join("web/src"));
    touch(top.join("Cargo.toml"));
    touch(top.join("crates/one/Cargo.toml"));
    touch(s.root().join("tsconfig.json"));
    let rust = top.join("crates/one/src/lib.rs");
    assert_eq!(root(&rust, &top, []), top.join("crates/one"));
    assert_eq!(root(&top.join("web/src/a.ts"), &top, []), top);
    assert_eq!(
        root(&top.join("web/src/a.ts"), &top.join("web"), []),
        top.join("web")
    );
    assert_eq!(root(Path::new("/elsewhere/a.rs"), &top, []), top);
}

#[test]
fn a_cargo_workspace_of_two_members_is_one_root() {
    let s = Scratch::new("workspace");
    let top = s.root();
    let write = |f: &str, text: &str| {
        let f = top.join(f);
        std::fs::create_dir_all(f.parent().unwrap()).unwrap();
        std::fs::write(f, text).unwrap();
    };
    let ws = "[workspace]\nmembers = [\"crates/*\", \"crates/**/app\", \"templates/{{crate_name}}/*\", \"braced/{b,c}\", \"./tools/gen/\", \"fuzz\", \"deep/**\", \"pin/keep\"]\nexclude = [\"crates/old\", \"pin\"]\n";
    write("Cargo.toml", ws);
    write("crates/a/Cargo.toml", "[package]\nname = \"a\"\n");
    write("crates/app/Cargo.toml", "[package]\nname = \"app\"\n");
    write(
        "crates/group/inner/Cargo.toml",
        "[package]\nname = \"inner\"\n",
    );
    write(
        "templates/{{crate_name}}/sub/Cargo.toml",
        "[package]\nname = \"sub\"\n",
    );
    write("braced/b/Cargo.toml", "[package]\nname = \"b\"\n");
    write("tools/gen/Cargo.toml", "[package]\nname = \"gen\"\n");
    write("crates/old/Cargo.toml", "[package]\nname = \"old\"\n");
    write("deep/x/y/Cargo.toml", "[package]\nname = \"y\"\n");
    write("pin/keep/Cargo.toml", "[package]\nname = \"keep\"\n");
    write("fuzz/Cargo.toml", "[workspace]\nmembers = [\".\"]\n");
    write("other/Cargo.toml", "[package]\nname = \"other\"\n");
    let root = |f: &str, top: &Path| root(&top.join(f), top, []);
    assert_eq!(root("crates/a/src/lib.rs", &top), top);
    assert_eq!(root("crates/app/src/lib.rs", &top), top);
    assert_eq!(
        root("crates/group/inner/src/lib.rs", &top),
        top.join("crates/group/inner")
    );
    assert_eq!(root("templates/{{crate_name}}/sub/src/lib.rs", &top), top);
    assert_eq!(root("braced/b/src/lib.rs", &top), top.join("braced/b"));
    assert_eq!(root("tools/gen/src/main.rs", &top), top);
    assert_eq!(root("crates/old/src/lib.rs", &top), top.join("crates/old"));
    assert_eq!(root("fuzz/src/lib.rs", &top), top.join("fuzz"));
    assert_eq!(root("other/src/lib.rs", &top), top.join("other"));
    assert_eq!(root("deep/x/y/src/lib.rs", &top), top);
    assert_eq!(root("pin/keep/src/lib.rs", &top), top);
    let member = top.join("crates/a");
    assert_eq!(root("src/lib.rs", &member), member);
}

#[test]
fn a_file_with_a_manifest_above_it_goes_to_its_own_root_whatever_runs_above_it() {
    let s = Scratch::new("running");
    let top = s.root();
    let nested = top.join("examples/x");
    std::fs::create_dir_all(nested.join("scripts")).unwrap();
    std::fs::create_dir_all(top.join(".git")).unwrap();
    std::fs::write(top.join("pyproject.toml"), "").unwrap();
    std::fs::write(nested.join("pyproject.toml"), "").unwrap();
    let (inner, outer) = (nested.join("a.py"), top.join("b.py"));
    assert_eq!(root(&inner, &top, []), nested);
    assert_eq!(root(&inner, &top, [&top]), nested);
    assert_eq!(root(&outer, &top, [&nested]), top);
    assert_eq!(root(&inner, &top, [&nested, &top]), nested);
    let rust = nested.join("scripts/gen.rs");
    assert_eq!(
        root(&rust, &top, []),
        top,
        "with no manifest, the repository"
    );
    assert_eq!(
        root(&rust, &top, [&top, &nested]),
        nested,
        "else the deepest running root above it"
    );
}

#[test]
fn cargo_s_workspace_root_wins_over_the_reading_of_members() {
    let s = Scratch::new("cargo-said");
    let top = s.root().join("repo");
    let util = top.join("util");
    std::fs::create_dir_all(&util).unwrap();
    let app =
        "[package]\nname = \"app\"\n\n[workspace]\n\n[dependencies]\nutil = { path = \"util\" }\n";
    std::fs::write(top.join("Cargo.toml"), app).unwrap();
    std::fs::write(util.join("Cargo.toml"), "[package]\nname = \"util\"\n").unwrap();
    let file = util.join("src/lib.rs");
    let said = |cargo: Option<&Path>| super::root(&file, "rust", &top, [], cargo);
    assert_eq!(
        said(None),
        util,
        "the reading of members misses a path dependency"
    );
    assert_eq!(said(Some(&top)), top);
    assert_eq!(
        said(Some(s.root().as_path())),
        util,
        "never above the opened folder"
    );
    assert_eq!(
        said(Some(&top.join("other"))),
        util,
        "never beside the package"
    );
}

#[test]
fn a_uri_round_trips_and_text_before_a_header_is_skipped() {
    let path = Path::new("/p/@scope/a b%#é+.ts");
    assert_eq!(wire::path(&wire::uri(path)).as_deref(), Some(path));
    assert_eq!(wire::uri(Path::new("/a b")), "file:///a%20b");
    assert_eq!(wire::path("file:///a%+1b"), Some(PathBuf::from("/a%+1b")));
    let stream = b"\nrunning 1 test\nContent-Length: 2\r\n\r\n{}";
    assert_eq!(wire::read(&mut &stream[..]), Some(json!({})));
    assert_eq!(wire::frame(&json!({})), b"Content-Length: 2\r\n\r\n{}");
}

#[test]
fn a_uri_that_names_no_utf_8_path_names_no_file() {
    use std::os::unix::ffi::OsStrExt;
    let path = Path::new(std::ffi::OsStr::from_bytes(b"/p/\xFF/a.rs"));
    assert_eq!(wire::uri(path), "file:///p/%FF/a.rs");
    assert_eq!(wire::path(&wire::uri(path)), None);
    assert_eq!(
        wire::path("file:///p/%EF%BF%BD.rs").unwrap(),
        Path::new("/p/\u{FFFD}.rs")
    );
}

#[test]
fn a_garbled_stream_finds_the_next_header_or_ends() {
    let glued = b"noiseContent-Length: 2\r\n\r\n{}junkContent-Length: 7\r\n\r\n{\"a\":1}";
    let mut glued = &glued[..];
    assert_eq!(wire::read(&mut glued), Some(json!({})));
    assert_eq!(wire::read(&mut glued), Some(json!({ "a": 1 })));
    assert_eq!(wire::read(&mut glued), None);
    let twice = b"noiseContent-Length: 5Content-Length: 2\r\n\r\n{}";
    assert_eq!(wire::read(&mut &twice[..]), Some(json!({})));
    let unheld = b"Content-Length: 1000000000000000\r\n\r\n{}";
    assert_eq!(wire::read(&mut &unheld[..]), None);
    let huge = format!(
        "Content-Length: {}\r\n\r\n{{}}",
        isize::MAX.unsigned_abs() + 1
    );
    let mut huge = huge.as_bytes();
    assert_eq!(wire::read(&mut huge), None);
    assert_eq!(
        huge, b"{}",
        "ends at once, never reading on to the stream's end"
    );
    let short = b"Content-Length: 99\r\n\r\n{}";
    assert_eq!(wire::read(&mut &short[..]), None);
}

#[test]
fn merl_declares_declarations_as_neovim_does_so_pyright_leaves_the_stub_out() {
    let s = Scratch::new("declaration");
    let mut server = s.start(&json!({}));
    wait_for(&mut server, State::Ready);
    let asked = &s.first("initialize")["params"]["capabilities"]["textDocument"];
    assert_eq!(asked["declaration"], json!({ "linkSupport": true }));
}

#[test]
fn a_server_that_refuses_initialize_is_logged_and_never_ready() {
    let s = Scratch::new("refused");
    let mut server = s.start(&json!({
        "initialize": [{ "error": { "code": -32603, "message": "bad options" }, "child": true }],
    }));
    wait_for(&mut server, State::Exited);
    wait_gone(child_of(&s));
    assert!(!s.methods().contains(&"initialized".to_owned()));
    let log = std::fs::read_to_string(s.0.join("cache/servers.log")).unwrap();
    assert!(log.contains("refused initialize"), "{log}");
    assert!(log.contains("bad options"), "{log}");
}

fn definitions_sent(s: &Scratch) -> usize {
    let asks = s.methods().into_iter();
    asks.filter(|m| m == "textDocument/definition").count()
}

#[test]
fn an_error_reply_reaches_the_caller_as_a_failure_and_is_logged() {
    let s = Scratch::new("error");
    let error = json!({ "code": -32603, "message": "boom" });
    let mut server = s.start(&json!({ "textDocument/definition": [{ "error": error }] }));
    let asked = server
        .definition(&s.root().join("a.rs"), "a\n".into(), 0, 0)
        .unwrap();
    assert_eq!(
        asked.answer.recv_timeout(LONG),
        Ok(Err(Failed("boom".into())))
    );
    let log = std::fs::read_to_string(s.0.join("cache/servers.log")).unwrap();
    assert!(log.contains("textDocument/definition"), "{log}");
    assert!(log.contains("boom"), "{log}");
}

#[test]
fn a_method_the_server_does_not_list_is_answered_empty_and_never_sent() {
    let s = Scratch::new("unlisted");
    let mut server = s.start(&json!({
        "initialize": [{ "result": { "capabilities": { "implementationProvider": false } } }],
        "textDocument/implementation": [{ "result": at("$uri", 0, 0) }],
    }));
    let asked = server
        .implementation(&s.root().join("a.rs"), "a\n".into(), 0, 0)
        .unwrap();
    assert_eq!(answer(&asked), []);
    assert!(
        !s.methods()
            .contains(&"textDocument/implementation".to_owned())
    );
}

#[test]
fn content_modified_is_asked_once_more_and_the_second_answer_lands() {
    let s = Scratch::new("modified");
    let modified = json!({ "code": -32801, "message": "content modified" });
    let mut server = s.start(&json!({
        "textDocument/definition": [{ "error": modified }, { "result": at("$uri", 1, 0) }],
    }));
    let file = s.root().join("a.rs");
    let asked = server.definition(&file, "a\nb\n".into(), 0, 0).unwrap();
    let place = Place {
        path: file,
        line: 1,
        col: 0,
        end: (1, 0),
    };
    assert_eq!(answer(&asked), vec![place]);
    assert_eq!(definitions_sent(&s), 2);
}

#[test]
fn an_empty_answer_to_a_request_sent_before_the_server_had_its_configuration_is_asked_once_more() {
    let s = Scratch::new("unconfigured");
    let ask = json!({ "jsonrpc": "2.0", "id": "c", "method": "workspace/configuration",
        "params": { "items": [{ "section": "bashIde" }] } });
    let mut server = s.start(&json!({
        "initialized": [{ "send": [ask] }],
        "textDocument/definition": [{ "result": null }, { "result": at("$uri", 1, 0) }],
    }));
    let file = s.root().join("a.sh");
    let asked = server
        .definition(&file, "f\nf() {}\n".into(), 0, 0)
        .unwrap();
    let place = Place {
        path: file,
        line: 1,
        col: 0,
        end: (1, 0),
    };
    assert_eq!(answer(&asked), vec![place]);
    let got = s.got();
    let configured = (got.iter())
        .position(|m| m["id"] == "c" && m.get("method").is_none())
        .unwrap();
    let asks: Vec<usize> = (got.iter().enumerate())
        .filter(|(_, m)| m["method"] == "textDocument/definition")
        .map(|(i, _)| i)
        .collect();
    assert_eq!(asks.len(), 2, "{:?}", s.methods());
    assert!(asks[0] < configured && configured < asks[1], "{got:?}");
}

fn configured_then(definition: &Value) -> Value {
    let ask = json!({ "jsonrpc": "2.0", "id": "c", "method": "workspace/configuration",
        "params": { "items": [{ "section": "bashIde" }] } });
    json!({ "initialized": [{ "send": [ask] }], "textDocument/definition": definition })
}

#[test]
fn a_place_answered_before_the_server_had_its_configuration_is_not_asked_again() {
    let s = Scratch::new("unconfigured-place");
    let mut server = s.start(&configured_then(&json!([{ "result": at("$uri", 1, 0) }])));
    let file = s.root().join("a.sh");
    let asked = server
        .definition(&file, "f\nf() {}\n".into(), 0, 0)
        .unwrap();
    assert_eq!(answer(&asked).len(), 1);
    assert_eq!(definitions_sent(&s), 1);
}

#[test]
fn a_failure_answered_before_the_server_had_its_configuration_is_not_asked_again() {
    let s = Scratch::new("unconfigured-error");
    let error = json!({ "code": -32603, "message": "boom" });
    let mut server = s.start(&configured_then(&json!([{ "error": error }])));
    let asked = server
        .definition(&s.root().join("a.sh"), "f\n".into(), 0, 0)
        .unwrap();
    assert_eq!(
        asked.answer.recv_timeout(LONG),
        Ok(Err(Failed("boom".into())))
    );
    assert_eq!(definitions_sent(&s), 1);
}

#[test]
fn an_empty_answer_before_the_configuration_after_the_text_changed_is_not_asked_again() {
    let s = Scratch::new("unconfigured-text");
    let mut server = s.start(&configured_then(&json!([
        { "result": null, "after_ms": 300 },
        { "result": at("$uri", 1, 0) },
    ])));
    let file = s.root().join("a.sh");
    let asked = server
        .definition(&file, "f\nf() {}\n".into(), 0, 0)
        .unwrap();
    server.open(&file, "x\nf\nf() {}\n".into());
    assert_eq!(answer(&asked), []);
    assert_eq!(definitions_sent(&s), 1);
}

#[test]
fn a_request_cancelled_twice_by_the_server_is_no_answer_and_not_a_failure() {
    let s = Scratch::new("cancelled");
    let cancelled = json!({ "code": -32800, "message": "request cancelled" });
    let server_cancelled = json!({ "code": -32802, "message": "server cancelled" });
    let mut server = s.start(&json!({
        "textDocument/definition": [{ "error": cancelled }, { "error": server_cancelled }],
    }));
    let asked = server
        .definition(&s.root().join("a.rs"), "a\n".into(), 0, 0)
        .unwrap();
    assert_eq!(answer(&asked), []);
    assert_eq!(definitions_sent(&s), 2);
}

#[test]
fn a_failure_after_content_modified_is_still_a_failure() {
    let s = Scratch::new("modified-then-failed");
    let modified = json!({ "code": -32801, "message": "content modified" });
    let error = json!({ "code": -32603, "message": "boom" });
    let mut server = s.start(&json!({
        "textDocument/definition": [{ "error": modified }, { "error": error }],
    }));
    let asked = server
        .definition(&s.root().join("a.rs"), "a\n".into(), 0, 0)
        .unwrap();
    assert_eq!(
        asked.answer.recv_timeout(LONG),
        Ok(Err(Failed("boom".into())))
    );
    let log = std::fs::read_to_string(s.0.join("cache/servers.log")).unwrap();
    assert!(log.contains("boom"), "{log}");
}

#[test]
fn content_modified_after_the_text_changed_is_no_answer_and_not_asked_again() {
    let s = Scratch::new("modified-text");
    let modified = json!({ "code": -32801, "message": "content modified" });
    let mut server = s.start(&json!({
        "textDocument/definition": [{ "error": modified, "after_ms": 300 }, { "result": at("$uri", 1, 0) }],
    }));
    let file = s.root().join("a.rs");
    let asked = server.definition(&file, "a\nb\n".into(), 0, 0).unwrap();
    server.open(&file, "x\na\nb\n".into());
    assert_eq!(answer(&asked), []);
    assert_eq!(definitions_sent(&s), 1);
}

#[test]
fn a_stopped_server_reads_down_and_a_drop_after_it_sends_one_shutdown() {
    let s = Scratch::new("stop");
    let mut server = s.start(&json!({}));
    wait_for(&mut server, State::Ready);
    server.stop();
    server.stop();
    wait_for(&mut server, State::Down);
    drop(server);
    let shutdowns = s.methods().iter().filter(|m| *m == "shutdown").count();
    assert_eq!(shutdowns, 1, "{:?}", s.methods());
}

#[test]
fn a_server_that_reports_it_is_busy_again_holds_the_next_request() {
    let s = Scratch::new("busy-again");
    let file = s.root().join("a.rs");
    let status = |quiescent: bool| {
        json!({ "jsonrpc": "2.0", "method": "experimental/serverStatus",
                "params": { "health": "ok", "quiescent": quiescent } })
    };
    let on = json!({
        "initialized": [{ "send": [status(true)] }],
        "textDocument/didChange": [{ "send": [status(false)] }],
        "textDocument/definition": [{ "result": at("$uri", 0, 0) }],
    });
    let mut server = s.start_at(&s.root(), &on, Ready::Quiescent);
    wait_for(&mut server, State::Ready);
    server.open(&file, "fn a() {}\n".into());
    let text = "fn a() {}\nfn b() {}\n";
    server.open(&file, text.into());
    wait_for(&mut server, State::Loading);
    let asked = server.definition(&file, text.into(), 0, 3).unwrap();
    assert_eq!(
        asked.answer.recv_timeout(Duration::from_millis(300)),
        Err(RecvTimeoutError::Timeout)
    );
    assert!(!s.methods().contains(&"textDocument/definition".to_owned()));
}

#[test]
fn a_request_dropped_while_held_is_never_sent() {
    let s = Scratch::new("held");
    let file = s.root().join("a.rs");
    let mut server = s.start(&json!({
        "initialize": [{ "after_ms": 300, "result": { "capabilities": stand_in::capabilities() } }],
        "textDocument/definition": [{ "result": at("$uri", 0, 0) }],
    }));
    let text = "fn a() {}\n";
    drop(server.definition(&file, text.into(), 0, 3).unwrap());
    wait_for(&mut server, State::Ready);
    let kept = server.definition(&file, text.into(), 0, 3).unwrap();
    assert_eq!(answer(&kept).len(), 1);
    let sent: Vec<Value> = (s.got().into_iter())
        .filter(|m| m["method"] == "textDocument/definition")
        .collect();
    assert_eq!(sent.len(), 1, "{sent:?}");
}

#[test]
fn configuration_is_answered_from_the_caller_s_settings_by_section() {
    let s = Scratch::new("settings");
    let items = json!([
        { "section": "python" },
        { "section": "python.pythonPath" },
        { "section": "rust" },
        { "section": "" },
    ]);
    let on = json!({ "initialized": [{ "send": [
        { "jsonrpc": "2.0", "id": "c", "method": "workspace/configuration", "params": { "items": items } },
    ] }] });
    let _server = s.start(&on);
    let got = s.until(|got| {
        got.iter()
            .any(|m| m["id"] == "c" && m.get("method").is_none())
    });
    let reply = got
        .iter()
        .find(|m| m["id"] == "c" && m.get("method").is_none())
        .unwrap();
    let all = json!({ "python": { "pythonPath": "/venv/bin/python" } });
    assert_eq!(
        reply["result"],
        json!([{ "pythonPath": "/venv/bin/python" }, "/venv/bin/python", null, all]),
        "an empty section is all of them, as vtsls asks"
    );
}

#[test]
fn an_answer_in_an_open_file_outside_the_root_keeps_the_caller_s_path_and_text() {
    let s = Scratch::new("outside");
    let outside = s.0.join("outside");
    std::fs::create_dir_all(&outside).unwrap();
    std::os::unix::fs::symlink(&outside, s.0.join("linked")).unwrap();
    let lib = s.0.join("linked/lib.rs");
    std::fs::write(&lib, "pub fn a() {}\n").unwrap();
    let real = std::fs::canonicalize(&lib).unwrap();
    let mut server = s.start(&definition_replies(&at(&wire::uri(&real), 0, 10)));
    server.open(&lib, "pub fn é𝄞a() {}\n".into());
    let asked = server
        .definition(&s.root().join("a.rs"), "fn b() { a() }\n".into(), 0, 9)
        .unwrap();
    let place = Place {
        path: lib,
        line: 0,
        col: 13,
        end: (0, 13),
    };
    assert_eq!(answer(&asked), vec![place]);
}

#[test]
fn an_answer_in_a_closed_file_outside_the_root_lands_on_the_path_it_was_shown_under() {
    let s = Scratch::new("outside-closed");
    let outside = s.0.join("outside");
    std::fs::create_dir_all(&outside).unwrap();
    std::os::unix::fs::symlink(&outside, s.0.join("linked")).unwrap();
    let lib = s.0.join("linked/lib.rs");
    std::fs::write(&lib, "pub fn a() {}\n").unwrap();
    let real = std::fs::canonicalize(&lib).unwrap();
    let mut server = s.start(&definition_replies(&at(&wire::uri(&real), 0, 7)));
    server.open(&lib, "pub fn a() {}\n".into());
    server.close(&lib);
    let asked = server
        .definition(&s.root().join("a.rs"), "fn b() { a() }\n".into(), 0, 9)
        .unwrap();
    let place = Place {
        path: lib,
        line: 0,
        col: 7,
        end: (0, 7),
    };
    assert_eq!(answer(&asked), vec![place]);
}
