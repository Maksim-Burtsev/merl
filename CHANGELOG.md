# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.12.1] - 2026-12-27

### Added

- `merl --servers` says `no TypeScript in the project or next to the server` when typescript-language-server has none to run with (#1764)
- `merl --servers` says `no package config in this worktree` in a git worktree where `dart pub get` has not run (#1803)

### Fixed

- `merl --servers` no longer finds a server through an empty or relative entry of `PATH`, and says `no node_modules in this worktree` in a worktree of a bare repository too (#1721)
- A big log that a program keeps writing to no longer freezes the keys while it is open outside a review: at 100 MB a press could take seconds (#1903)

### Security

- A file whose name holds line breaks no longer writes notes of its own into the file your agent reads: the name is quoted there as git quotes it (#1554)
- A viewed tick no longer stays on a file changed on purpose to keep it: ticks rest on SHA-256, and the ones you have are kept (#1554)
- merl no longer runs a `textconv` program from your git config, which a branch's `.gitattributes` could ask for: the diff is of the file's own lines, and a file git sees as binary, a `git-crypt` one too, has no marks (#1554)
- `--review` and `--base` refuse a name that starts with `-`, typed or the remote's default branch, instead of handing it to git as an option (#1554)
- `d` on a deleted line no longer writes outside `.git/merl` when the base's tree holds a path or a link made for that (#1554)
- `--review` of a branch whose name runs through a link in the folder of another reviewed branch no longer deletes what the link leads to, your own clone included. A branch whose folder would lie in the one of another branch is refused, with a link or without: `fix/web/colours` in a clone named `web`, while the folder of a reviewed `fix` is still there. A review of any other branch clears it away (#1554)
- A file, a picture too, that turns into a device or a pipe while it is open no longer freezes merl or fills its memory, and a save over it says why it failed and keeps your text (#1554)
- An SVG that links a device as a picture no longer fills merl's memory when it is drawn (#1554)

## [0.12.0] - 2026-12-26

### Added

- `merl --servers` prints, for each language of the folder's files, the language server merl finds and where (the real program behind its name), the venv it would hand Python's server, or the names it looked for and every place it looked; in a git worktree with no `node_modules`, it says so for TypeScript (#1658)

### Fixed

- In `merl --review`, `Ctrl+C` on a selection of the whole file (`Ctrl+A`, `Ctrl+Home` then `Ctrl+Shift+End`, or `v` grown to the file) copies the file as the branch has it: the rows the branch deleted, drawn red, came along, and the clipboard held neither the old file nor the new one (`copied 59 lines` for a file of 31). Any selection short of the whole file still copies every row it holds, red ones included, and `Ctrl+X` over red rows still cuts nothing (#1265)
- `d` no longer holds the screen still while it searches a big tree: merl keeps taking keys, after 250 ms without an answer the status line says `searching…`, and Esc or a key that moves the cursor drops the search. The keys pressed meanwhile used to wait and were played into whatever `d` opened, and merl ignored a closed terminal until the search ended (#1553)
- On the selected row of a list (`d`, `u`, `s`), the line number and the class at the row's end, and the Files picker's `recently opened` and `file results` tags, are drawn in the theme's own selected-text colour in the 11 themes that give one, as the row's code already was: in miasma, papercolor-light and papercolor they could not be read on the selection. The other 86 themes, the default one among them, draw as before (#1618)
- `d` in SQL on a quoted name no longer jumps to a definition that spells it in another case: the column `"role"` landed on `CREATE TYPE "Role"`, and `"ID"` on a table's `"id"`, which Postgres keeps apart. A quoted name now matches a `CREATE`, a `RENAME TO`, a `WITH` query or a column of a `CREATE TABLE` only in its own case, an unquoted definition read in lower case as Postgres reads it, and says `no definition` otherwise; an unquoted name still matches in any case (#1698)
- `o`: a file's whole path typed, such as `src/search/r.rs`, is the first row, above `recently opened`, so Enter opens it. A file you opened before whose path only fuzzy-matches it, such as `src/search/rust_rebound.rs`, came first and Enter opened that one instead (#1753)
- `--review`: the line merl prints when you quit counts only the notes that wait for your agent: a note it has not answered, or your answer under its own. A round where you only read its answers no longer ends with `merl: 2 notes for your agent`, and prints no line (#1769)
- `f` on a C# file that starts with an attribute, such as `[assembly: CLSCompliant(true)]`, folds the block under the cursor or says there is nothing to fold. merl crashed (#1846)

## [0.11.0] - 2026-12-06

### Added

- `*` finds the word under the cursor in the file as a whole word, in its case, and goes to the next one; `n` / `N` walk the rest, and on a selection in one line it finds the selection as `/` does (#923)
- `merl --drill` asks for `*` too: find `config` as a whole word and go to its next use (#923)
- `Ctrl+A` selects the whole file, in the code pane and in edit mode, so `Ctrl+C` copies it and Backspace or typing replaces it (#1263)
- `merl --tutor` has a lesson on `Ctrl+A` after the one on `v`, and `merl --drill` asks you to copy the whole file (#1263)
- Review notes are threads with your agent: `merl --for-agents` tells it to delete a note it simply fixed, as before, and to answer under one where there is something to discuss, moving the thread with the code it changed. On the next review the answer shows under your note (`↳ agent`), `c` stops at it as at a hunk, and a file where the agent only answered comes back unticked; Enter on the thread writes your one answer for the round (`↳ you`), and Enter again edits it. A thread whose code is gone waits above its file, its old lines quoted, or above the review when the file is gone (#1307)
- `f` folds SQL (`.sql`), where it said `no fold rules for .sql`: a statement over several lines, from its first line to its last, a `WITH` query's body (`name AS (`), and a statement inside a function's `$$` body; a PL/pgSQL `IF … THEN`, `ELSE` or `LOOP` line folds the function around it. (#1345)
- `f` folds Vue (`.vue`), Svelte (`.svelte`) and Astro (`.astro`) files, where it said `no fold rules for .vue`: an element from its opening tag to its closing one, a tag written over several lines, the `<script>` and `<style>` blocks, and in Svelte an `{#if}`, `{#each}`, `{#await}`, `{#key}` or `{#snippet}` block to its `{/…}`, with its `{:else}`, `{:then}` and `{:catch}` branches on their own. (#1346)
- `f` folds Groovy (`.groovy`, `.gradle`, `Jenkinsfile`), where it said `no fold rules`: a class, method, closure or block, a call, list or map over several lines, and a call whose string argument spans lines (`sh '''`), each from its first line; a line inside a method folds the method. (#1347)
- `f` folds Solidity (`.sol`), where it said `no fold rules for .sol`: a contract, interface or library body, a function or modifier body, a block, `if` / `else` / `for` / `while`, `assembly` and its blocks, a `struct`, `enum`, `event` or `error` over several lines, a call, `emit`, a tuple or an inline array, and a block comment, each from its first line; a line inside a function folds the function. (#1348)
- `f` folds Starlark (`.bzl`, `.bazel`, `BUILD`, `WORKSPACE`, `BUCK`, `Tiltfile`), where it said `no fold rules`: a `def`, an `if` with its `elif` / `else`, a `for`, a `while`, a `with`, a call, list, dict or tuple over several lines and a multi-line string, each from its first line; a line inside a `def` folds the `def`. (#1349)
- `f` folds Julia (`.jl`), where it said `no fold rules for .jl`: a `function`, `macro`,
  `module`, `struct`, `if`, `for`, `while`, `try`, `let`, `quote`, `begin` or `do` block to its
  `end`, as Neovim folds it; `end` and `begin` inside an index (`xs[end]`) and the `for` / `if`
  of a comprehension fold nothing. Anywhere else inside a function, f folds the function (#1350)
- `f` folds Nix (`.nix`), where it said `no fold rules for .nix`: an attribute set, a list, a `let`, a `with`, an `if`, a function and a `''` string over several lines, as Neovim folds them. (#1351)
- `f` folds Clojure, Common Lisp, Racket and Scheme (`.clj`, `.cljs`, `.cljc`, `.bb`, `.lisp`, `.cl`, `.asd`, `.rkt`, `.scm`, `.ss`, `.sld`), where it said `no fold rules for .EXT`: a top-level form over several lines folds from its first line (a Clojure `^metadata` line included) to its closing paren, from any line inside it. Quoted forms, reader conditionals, `#_` / `#;` discarded forms and `#+` / `#-` feature forms stay unfolded, as in Neovim. (#1352)
- `f` folds Terraform (`.tf`), where it said `no fold rules for .tf`: a block, an object, a heredoc and a `/* */` comment over several lines, as Neovim folds them. (#1353)
- `f` folds Make (`Makefile`, `GNUmakefile`, `.mk`) and CMake (`CMakeLists.txt`, `.cmake`), where it said `no fold rules`: a rule with its recipe, an `ifeq` / `ifdef` … `endif` and a `define` … `endef` in Make; `if`, `foreach`, `while`, `function`, `macro` and `block` in CMake, each from its first line; a line inside a rule, a `define`, a CMake `function` or `macro` folds it. (#1354)
- `f` folds Zig (`.zig`), where it said `no fold rules for .zig`: a block, `struct` / `enum` / `union` / `opaque` / error set, `if` / `else` / `while` / `for` / `switch`, an initializer list, a call, a parameter list or an `asm` over several lines, and a multi-line `\\` string, each from its first line; a line inside a function or test folds the function. (#1355)
- `f` folds Erlang (`.erl`, `.hrl`), where it said `no fold rules for .erl`: a function clause
  from its head to its `;` or `.`, an anonymous or named `fun` … `end`, a `case` or `maybe` …
  `end`, a map `#{` … `}` and a multi-line `-export` / `-export_type`; anywhere else inside a
  function it folds that clause, as Neovim with nvim-treesitter does (#1356)

### Changed

- `merl --help` lists `merl --for-agents`, the guide that tells your agent how to prepare a review for you, and the README names it under reviewing a branch (#600)
- Review notes are on without a setting: in `merl --review`, `a` leaves a note for the agent on the line or the selection, and `?` lists it under Review; when you only read, without a review, `a` does nothing, as before. The `review_notes` setting is gone (a config that still has it opens as before) (#836)
- `merl --tutor` ends with four review lessons where it had three: after `c`, `C` and `m`, `a` leaves a note on store.py; `merl --drill` asks for a note too (#836)
- Typing (an edit, a note, a prompt, a picker's query) draws the same cursor as reading, in the theme's `Cursor` colours, where it took a second colour (`lCursor`, else the accent) that read at 2.3:1 on github-light's note band and under 3:1 on the cursor line of ayu-light, tokyonight-day and others; an edit and a note are told apart by `[edit]` in the status bar, a prompt and a picker by their own line (#1060)
- `d`'s list of definitions reads like `u`'s: the file's path as a header flush left, each row the line number and the code, and in Python, Rust, Java, Kotlin, C#, JavaScript, Solidity, Swift, C, shell and Starlark the class it sits in dim at the row's end; the row no longer repeats the name, and the reason stays only when the rows were found in different ways. With the tree open, every picker (`o`'s files, `s`'s search, `D`'s symbols, `u`'s usages, `T`'s themes and this list) has its left border on the code's first column instead of sitting centred over the code (#1122)
- In `--review`, a file your agent left out (🤖) that changes after the commit on the order's `# commit SHA` line, in a later commit or on disk, loses its 🤖, and `c` walks into it again, as GitHub clears "Viewed" when a file changes; a file unchanged since that commit keeps its 🤖, and so does every skipped file when the order has no `# commit` line or names a commit the repository does not have (#1189)
- `merl --for-agents` tells an agent preparing a review to leave out what you need not read by default (tests, docs, media, generated files; never CI, manifests, migrations or auth), so its files show 🤖 and `c` walks past them without you asking; tell your agent otherwise to keep every file (#1306)
- `d`'s list of definitions in Go ends each row with the type or function it sits in, dim, as in Python and Rust; a field of a struct written in place shows none (#1327)
- `d`'s list of definitions shows the class a TypeScript definition sits in, dim at the row's end, as it does in JavaScript; a key of an object passed to a call (`const x = createAction({ visible: … })`) shows none, and a member of `declare namespace A.B` shows the whole `A.B` (#1328)
- `d`'s list of definitions in Ruby ends each row with the class or module it sits in, dim, as in Python and Rust; an instance variable's row names its class, not the method that assigns it (#1329)
- `d`'s list of definitions shows the class a C++ definition sits in, dim at the row's end, as it does in C: `Depot::open` and `Shed::open` in one file no longer differ only by their line number. A parameter shows its function (`DBImpl::Get`), a constant of an enum written on one line shows its enum (#1330)
- `d`'s list of definitions in PHP ends each row with the class it sits in, dim, as in Python and Rust; a parameter's row names its function, and a property promoted by a constructor names its class (#1331)
- `d`'s list of definitions in Lua ends each row with the function it sits in, dim, as in Python and Rust, including a function assigned to a name (`M.set = function(k)`) (#1332)
- `d`'s list of definitions in SQL ends a column's row with its table, dim, as in Python and Rust: `id` of `CREATE TABLE post` and `id` of `CREATE TABLE comment` no longer differ only by their file and line (#1333)
- `d`'s list of definitions in Racket, Scheme, Common Lisp, Emacs Lisp and Nix ends each row with the definition it sits in, dim, as in Python and Rust; a top-level form indented as if nested shows none (#1334)
- `f` on a Starlark `if` or `for` whose header wraps inside a bracket folds the whole statement, header and block, as when the header fits on one line; on such an `elif` it folds the `elif` and its block, as in Python. It used to fold only the bracketed lines of the header (#1468)
- `--review`: the status line counts the files you have viewed out of the files `c` stops on,
  `hunk 2/5  viewed 90/121`, in place of the open file's place in the list, `file 84/121`, which
  overstated what was left once files were ticked. A finished walk reads `121/121`. (#1505)

### Fixed

- A link to a file inside the project (`CLAUDE.md` → `AGENTS.md`) is one file under two names: `merl CLAUDE.md` keeps the name `CLAUDE.md` instead of switching to `AGENTS.md`; `s` and `u` list each line once instead of twice, under the name of the file you are in, else under `AGENTS.md`; and `--review` of a file the branch turned into a link shows the link's own change, `+AGENTS.md`, read-only, as GitHub does, instead of the text it leads to (#767)
- `d` in Rust on a method of a value bound by a nested tuple pattern (`let (kept, (dipper, _)) = (spoons, (Dipper, 1));`, or the same pattern over a call returning a nested tuple) lands on that value's method instead of a picker of every namesake, and a value built by a standard library associated call other than `new` / `from` (`String::from_utf8(b)?`, `String::from_utf16_lossy(w)`) is typed by that function's declared return type, and one built by a chain such a call or a constructor heads (`PathBuf::from(p).join("x")`) by the declared return types along it, so its methods go into the toolchain's sources instead of a project method of the same name; inside a dependency's sources, a type its file imports from its own crate (`use self::look::Look;`) or reaches through a glob of its own modules (`use self::class::*;`, when the crate declares exactly one and no globbed module imports that name) is typed too, so a field of a value of that type lands on it (#1044)
- `d` in Swift on a member of a generic value bound by a protocol or class from outside the project (`Key: CodingKey`, `S: Sequence`, `where ExtendedType: Bundle`) no longer jumps to a project namesake: it goes to the project's extension of that protocol or class, else says "no definition" (#1068)
- In `--review`, `c`, `C` and opening a file from the tree on a change taller than half the screen that still fits on it scroll just enough to draw the whole change, its last line on the bottom row at most, instead of centring its first line and leaving its bottom below the screen for the next `c` to skip; a shorter change is centred as before, and a change that cannot be drawn whole is stepped through as before, the declarations pinned above the code counted (#1190)
- A library's file under an ignored `dist-packages`, `vendor`, `Pods`, `deps`, `_build`,
  `.build`, `local` or `.dart_tool` folder opens read-only (`outside the project`) from the first
  moment, as one under `node_modules` does, not only after a `d` has looked there. A committed
  `vendor/` stays editable, the files it ignores included; a project's own ignored `local/` or
  `deps/` is read-only too (#1254)
- `d` in SQL on a column reads the scope of a CTE that shares a table's name and the UNION branch the cursor is in: a column inside the CTE's own body (`WITH samovars AS (SELECT spout FROM samovars)`), in an outer query whose subquery declares the CTE, or in a UNION branch that reads only one table lands on that table's column, where it said "no definition"; a column in a CTE's body no longer jumps to a CTE declared after it in the same `WITH`, which it cannot see (#1260)
- `d` in Python on a name a function declares `global` and assigns, with no binding at the module's top level, lands on that assignment instead of jumping to a namesake elsewhere in the project, such as a pytest fixture of the same name (#1268)
- `d` in Bash on a variable read in a later arm of a `case` no longer jumps to an assignment in an earlier arm that `;;` ended, which does not run before it: it lands on the assignment above the `case`; inside a loop, where an earlier pass may have run that arm, it still lands on the nearest assignment (#1270)
- `d` on a parameter of an arrow function that a template expression in a Svelte, Vue or Astro component opens on a line above (`.map(([code, locale]) => ({` with the cursor in its body) lands on that parameter instead of offering a namesake of another file (#1273)
- `d` on a member whose receiver merl cannot type, in a Vue or Svelte component or a JS/TS file, no longer jumps to a namesake field of another class when a key of an inline object type (`Array<{name: string}>`, a nested `pageData: {…}` of an interface) or a store's `$value` could be the one: those keys are counted and offered in the picker (#1274)
- `d` on a member of a Svelte store's value (`$settings.sortBy`) jumps to the member of the store's type when the store is a `writable<T>` or `readable<T>` of `svelte/store` or a `persisted<T>` of `svelte-persisted-store`, declared once, instead of offering every namesake (#1274)
- `d` on a member of a name imported from a module a dependency declares ambiently, such as `page.data` with `page` from SvelteKit's `$app/state`, opens the member in the interface the import is declared as (`Page`), where it said "no definition" (#1275)
- `d` in Java on a getter of a Lombok `@Data` class whose annotations above it run over several lines (`@GVK(` … `)`) lands on its field instead of offering a picker; a lambda parameter is also typed after a `.next()` step, after a `.map(Type::method)` step (by the method's return type) and in `Collectors.toMap(x -> …)`, and a `var` assigned from a call with a call in its arguments takes the call's return type (#1278)
- `d` in Java on a method of a builder lambda's parameter (`emit(type, builder -> builder.attribute(…)` and the `.attribute(…)` lines that follow), on a Lombok setter passed as `x::setY` in a lambda over `Mono.just(Type.from(…))`, and on a record's accessor of a body read with Spring's `request.bodyToMono(Type.class)` lands on its declaration instead of offering a picker (#1278)
- `d` in PHP on a method at the end of a chain that starts with a static call, such as `Album::query()->find(..)` where the model declares `query(): AlbumBuilder`, lands on its one declaration; a link whose method documents `@return $this` or `@return static` (Laravel's query builder) keeps the chain going, and a call with quoted arguments (`->where('a', 'b')`) no longer breaks it. A chain whose first link declares no return type, as `Song::query()` on a model with its own builder, keeps the picker (#1279)
- `d` in PHP on a static call on a class from `vendor/`, such as Laravel's `Arr::get(..)` or `Collection::wrap(..)`, lands on what that one class, its traits and its parents declare, even when its file sits outside the folder its namespace names (`Illuminate\Support\Arr` lives in `Collections/Arr.php`), where it offered, or jumped to, a namesake method of another class in that namespace such as `Env::get`; on a class name, as in its `use` line, it lands on the class. A member that class, its traits and its parents do not declare (one only `__callStatic` answers), or a class the project also declares with that member, keeps the search over the namespace it had (#1279)
- `d` in Dart on a member of a `dart:io` class the SDK declares elsewhere, such as `isNotEmpty` in `response.redirects.isNotEmpty` of an `HttpClientResponse`, or reached through a field declared with its value (`final Spoon ladle = Spoon();`), jumps to that member instead of a picker of every namesake (#1280)
- `d` in C# lands on the member of a collection's element in three more shapes, where it offered a picker: a `foreach` over what `Select(i => i.ToDto())` or `Select(i => new Dto(…))` makes, the element `items[i]` of such a list after `.ToList()`, and the parameter of a lambda over an array that `JsonSerializer.Deserialize<T[]>(…) ?? Array.Empty<T>()` gives (#1282)
- `d` in Swift on an implicit member passed to a method of a value (`session.request(.home)`), or to a memberwise init whose property is typed by its value (`var path = Path.home`), reads the parameter's type and jumps to its member instead of a picker of every namesake (#1286)
- `d` on a key of an object literal nested under another key (`inner: { locale: … }`) in TypeScript and JavaScript says it is a key, where it jumped to a module-level variable of the same name (#1291)
- `d` on a key of a type literal nested under another key (`let t: {` / `inner: {` / `locale: string } };`), or of a parameter's type literal inside an object literal, in TypeScript stays on the key as on a key of an interface, and on a key of an object literal after a ternary's `:` (`inner: c ? a : {`) in TypeScript and JavaScript says it is a key; both jumped to a module-level variable of the same name (#1297)
- `d` in C# lands on the member of the type a FluentValidation validator checks, in the lambda of `RuleFor(x => x.Street)`, `RuleForEach` or `When` inside a class deriving from `AbstractValidator<T>`, and on the type a `using CardType = Some.Namespace.CardType;` alias of the file names, where it offered a picker of every namesake (#1298)
- `d` in Dart lands on the one declaration instead of a picker of every namesake for: a field of the enclosing class read by its bare name (`$value` or `${value}` in a string, or `value` outside one); a field a parent class declares and makes with a constructor call (`_completer.complete(..)` under `final _completer = Completer<..>();`); the variable of a `for (final entry in fields)` loop over a list whose element type is written (`List<T>`, `Set<T>`, `Iterable<T>`, or a literal `<T>[]`); a member of a list literal (`['gzip', 'deflate'].contains(..)`); and a member an SDK class inherits from a class of its own library (`file.existsSync()` reaching `FileSystemEntity`) (#1299)
- `d` in Dart follows a local set from an awaited getter (`final body = await operation.value;`) to the type its `Future<T>` declares, also when `T` comes from the future a `CancelableOperation.fromFuture(..)`-style factory wraps, so `body.headers` lands on the one `headers` instead of a picker (#1299)
- `d` in C# on a method of a class whose base class is outside the project, such as `Find` in `basket.Find(…)` with `class Basket : List<Item>`, no longer jumps straight to the project's extension method of that name: the base may declare its own `Find`, which C# calls first, so `d` offers the extension in a picker. An interface outside the project, such as `IEquatable<Order>`, still jumps (#1301)
- `d` in Rust follows a call of a local closure (`let m = |path: &str| gitignore.matched(path, false);` then `m("a").is_ignore()`) to the type its body returns, read from a written `-> T` or from a body that is one expression, so the method after the call lands on its one declaration instead of a picker; a closure whose body has statements, or whose result starts at one of its own parameters, still opens the picker (#1302)
- `d` in Rust on a variant brought by a glob over a dependency's enum (`use regex_syntax::hir::HirKind::*;` then `Capture(..)` in a `match`) opens that variant in the dependency, where it opened a picker of namesakes or jumped to a struct of the same name; a name the file also imports, or a glob over a module rather than an enum, keeps the answer it had (#1302)
- `d` in Rust on a variant reached through a crate of the workspace that hands another crate on (`use grep::printer::SummaryKind;`, where `grep` has `pub extern crate grep_printer as printer;`, then `SummaryKind::PathWithMatch`) opens that variant, where it said "no definition" (#1302)
- `d` in Rust on a path whose type a `use` inside a `mod tests` brings (`use grep_regex::RegexMatcher;` then `RegexMatcher::new(..)`) follows that `use` past a multi-line string the module holds at column 0, so it lands on the one `new` instead of a picker of every `new` (#1302)
- `d` in Rust follows a parameter typed by the trait's own associated type (`caps: &mut Self::Captures` in a default method of a trait declaring `type Captures: Captures;`) through that type's bound, so `caps.get(0)` lands on the bound trait's `get`, and `let m = caps.get(0).unwrap();` then `m.end` lands on the field of the type `get` returns, instead of a picker; the same chain on a parameter bound by a generic (`holes: &H` with `H: Holes`) is followed too, and an associated type with no bound, or `Self::X` inside an `impl`, still opens the picker (#1302)
- `d` in Rust inside a package's `tests/` folder reads it as Cargo does, a crate per root (`tests/suite.rs` with `mod util;`, a `tests/NAME/main.rs`, or a test file declared by no other), so `use crate::util::Matcher;` in a test file lands on the `Matcher` of that test crate instead of a picker of every `Matcher`; a module two roots declare still opens the picker (#1302)
- `d` in Rust on a method of a closure's parameter, where the closure is an argument of a project method (`matcher.captures_iter(b"a, b", &mut caps, |caps| { caps.get(0) })`), types the parameter by that method's `F: FnMut(&Self::Captures)` bound and the receiver's `impl` of the trait (`type Captures = RegexCaptures;`), so `get` lands on `RegexCaptures::get` instead of a picker; a closure that ends on the cursor's line, or whose parameter is written with a type, still opens the picker (#1302)
- `d` in Rust on a method reached through a `for` variable over a project iterator (`for ig in self.parents().take_while(|ig| ..)`, `Parents` having `impl Iterator for Parents { type Item = &Ignore; }`) types the variable by that `Item`, through std adapters that keep it (`filter`, `skip`, `take_while`, `rev`, ..) and with the loop's `{` on a line of its own, so `ig.inner.ignore_matcher.matched(..).map(..)` lands on the one `map` instead of a picker; an adapter the iterator declares itself, one that changes the item (`map`), or an iterator generic over its item still opens the picker (#1302)
- `d` in Rust on a method of a closure's parameter on the closure's own line (`m.each(b"x", &mut caps, |caps| caps.get(1).is_some())`, or `|caps: &Grain| caps.get(0)`) takes the parameter's type alone, since it hides any outer `caps`, so `get` lands on its one declaration instead of a picker; the same name after the closure ends still reads the outer one, and a closure that binds the name again (`|caps: &Grain| { let caps = ..; caps.get(0) }`) opens the picker where it jumped to the parameter's type (#1302)
- `d` in Rust under an `if let` or `while let` whose `{` is on the next line (`if let Some(held) = grain()` then `{`) no longer jumps to the type of an outer `held` the pattern hides; it opens the picker (#1302)
- `d` in Rust on a method of a name bound again earlier on the cursor's line (`let held = held.grind(); held.get()`, `let Some(held) = grain() else { return 0 }; held.get()`, `{ let held = Grain; held.get(); }`, a one-line `match grain() { Some(held) => held.get(), .. }`) or by a project macro taking the name (`sift!(held);`) no longer jumps to the type of the outer `held` it hides; it opens the picker. A `let` whose statement has not ended at the cursor (`let held = held.grind()`), a later arm of the one-line `match`, and std macros (`dbg!(held)`, `assert!(..)`) keep the answer they had (#1302)
- `d` in Rust on a name a `let` binds again after a statement on a line above (`held.get(); let held = Grain;` then `held.get()` on the next line) no longer jumps to the type of the outer `held` it hides: `get` opens the picker, and `d` on `held` lands on that `let` instead of the outer binding; a `let` inside a block closed above keeps the answer it had (#1302, #1385)
- `d` in Rust on a method of a name an `if let` or `while let` binds as `Some(x)` or `Ok(x)` over a call whose written return type is an `Option` or a `Result` (`if let Some(held) = grain()`, the `{` on that line or below), or as a `match` arm on its own line (`Some(held) => held.get(),` under `match grain()`), lands on the method of the type inside, instead of a picker; a pattern that does not match the type (`Ok(held)` over an `Option`), a let chain (`&& ..`), an arm with a guard and a one-line body keep the picker (#1302)
- `d` in Rust on a method of a name bound by `let held = Caps;` (a unit struct the project declares as `struct Caps;`), by a `let Some(held) = grain() else { .. };` (the `else` on the `let`'s line, its block on that line or below) over a call returning a written `Option` or `Result`, or by a rebinding through a method whose return type is declared (`let held = held.into_grain();`) lands on the method of that type, instead of a picker; a tuple struct's name (`let held = Pair;`, a function), a pattern that does not match the type (`Some(held)` over a `Result`), an `else` on a line of its own and a method the outer type does not declare still do not jump (#1302)
- `d` in Rust on a method of a name an `if let` binds on the cursor's own line (`let n = if let Some(held) = grain() { held.get() } else { 0 };`) lands on the method of the type inside the call's written `Option` or `Result`, and in that line's `else { held.get() }` on the method of the outer `held` the pattern does not reach, instead of a picker; a pattern that does not match the type keeps the picker (#1302)
- `d` in Rust on a method of a name bound by a `let Some(held) = grain()` whose `else` sits on a line of its own, or whose scrutinee wraps over lines (`let Some(held) = sack` then `.first()` then `else {`), lands on the method of the type inside the written `Option` or `Result`, instead of a picker; a pattern that does not match the type, or a scrutinee holding a block, keeps the picker (#1302)
- `d` in Rust on a method of a name bound by a `for` over a std container's iterator (`for held in v.iter().filter(..)`, `v` a `Vec<Grain>`, a `VecDeque` or an array) or by the one parameter of a closure handed to it (`v.iter().for_each(|held| ..)`, `.map(|held| ..)`, the argument list wrapped or not) lands on the method of the element type, instead of a picker; an adapter that changes the item (`map`, `enumerate`, `zip`), a closure's second parameter (`fold`), and a project trait giving the container an `iter` of its own keep the picker (#1302)
- `d` in Rust on a one-line `if let` (`let n = if let Some(held) = grain() { 0 } else { 1 } + held.get();`) reads every use after its first block, in an `else if` or past the whole `if`, as the outer `held` the pattern does not reach, where it opened a picker; and a name bound again inside either block (`else { for held in v.iter() { held.get(); } 0 }`, a `while let Some(held)`) no longer jumps to the outer `held`'s type or to the pattern's, it opens the picker (#1302)
- A selection in a picker's query (`o`, `s`, `T`, …) is drawn like a selection in the code, in the theme's selection colour, as LazyVim draws it: the cursor on its first cell no longer vanishes into it, as it did in github-light, tokyonight-moon, gruvbox and most bundled themes. The `/`, `:` and `new:` prompts keep their reversed band (#1312)
- `d` in PHP on a static call on a vendor class the project also declares as an empty stub, as IDE helper files do (`namespace Illuminate\Support; class Arr {}`), lands on what the vendor class declares, where it jumped to a project class sharing only the short name, such as `App\Support\Arr::get`; a project class of that name that declares the member, takes it from a trait or a parent, tags it with `@method` or answers it through `__callStatic` keeps the search it had (#1317)
- `d` in PHP on a method or property of a vendor class the project also declares as an empty stub, as IDE helper files do, lands on what the vendor class declares when the receiver is a typed parameter, a `new` binding or a typed `$this->field`, where it offered, or jumped to, a namesake by name; the same holds for a vendor class whose parent the project stubs, where it found nothing. A project class of that name that declares the member, takes it from a trait or a parent, or answers it through `__call`, `__callStatic` or `__get` keeps the search it had (#1323)
- `d` in PHP on a member of a variable bound from a method called on a typed property, such as `$info = $this->encyclopedia->getArtistInformation($artist); $info?->url`, lands on the member of the class the method declares it returns, where it offered every namesake by name; a union return, a first-class callable or an untyped property keeps the picker (#1326)
- `d` in Bash jumps from a name to the `env NAME=…` line that hands it to the script, from the command after bats's `run` to its function, and from a call to the function its own script defines, when that script sources no other file (#1335)
- `d` in Bash jumps from a variable to the call that fills it through a function's argument, as `bats_separate_lines lines output` fills bats's `lines` (#1335)
- `d` in Bash jumps from a call to the function its own script defines when the script sources other files, as long as each of them is found in the project, defines no function of that name and sources nothing itself, as for `buffer` in bats's `bats-format-pretty` (#1335)
- `d` in Bash jumps from a variable read in a function that only ever runs after `other && function` to the assignment `other` makes first, skipping the one it clears before a `return 1`, as for `ISPC_Api` in acme.sh's `_ISPC_login` (#1335)
- `d` in C++ on a struct declared inside a function goes to the one in scope: a namesake declared inside another function of the file no longer joins a picker, and the innermost one in scope hides the rest (#1336)
- `d` in C++ on a class template's name in `Ladder<K, C>::Iterator::Seek` goes to the class: the line that defines a nested class out of line, `struct Ladder<K, C>::Rung {`, no longer counts as a declaration of `Ladder` (#1336)
- `d` in C++ on a type name inside a class's method goes to the class's own nested type before a namesake of the namespace (`Writer` in `DBImpl::BuildBatchGroup` is `DBImpl::Writer`, not `log::Writer`), and outside the class a nested type no longer joins the namespace's type in a picker (#1336)
- `d` in C++ on a method declared in a class goes to that class's out-of-line definition with the same parameters, not to a picker of every namesake method (`void Clear();` in `VersionEdit` to `VersionEdit::Clear()`) (#1336)
- `d` in C++ on a type name inside a method goes to the namespace's type when another class only declares a namesake inside its body (`Table` in `VersionSet::ApproximateOffsetOf` is `leveldb::Table`, not `MemTable`'s private `typedef`), and inside a class template's out-of-line method (`void Coaster<K>::Lay() {`) it goes to the template's own nested type instead of the namespace's namesake (#1336)
- `d` in C++ on a type name in the parameters of a method defined outside its class (`void Trivet::Place(Stand* s) {`) goes to the class's own nested type, as C++ looks it up, instead of jumping to the namespace's namesake; when the type may come from a base class, it opens a picker (#1336)
- `d` in C++ on a member reached through a call with no receiver inside a method (`user_comparator()->Compare` in `DBImpl::DoCompactionWork`) reads the call as the class's own method first, as C++ does, instead of a picker, or a jump through a namespace's function of the same name (#1336)
- `d` in C++ on a member reached through a subscript of a local `std::vector`, `std::array`, `std::deque` or `std::span` (`inputs[i]->file_size`) goes to the element type's member instead of a picker (#1336)
- `d` in C++ on a member of a qualified call's result (`test::RandomString(...).ToString()`) goes to the return type's member when the only other function of that name is `static` in another source file, which the call cannot see (#1336)
- `d` in C++ on a standard library name written `std::mutex` goes to the class instead of a picker that also offers `unique_lock::mutex()`: a name qualified by `std::` is never a member of a class (#1336)
- `d` in JavaScript and TypeScript on a default import now lands on the declaration the module exports as its default (`export { name as default }`, in a package or in the project, and `export default name` in a package's types) instead of saying no definition or offering every namesake (#1337)
- `d` in JavaScript and TypeScript on a name a `require` or `import` takes from a file inside a package (`require("redbean-node/dist/bean-model")`) now lands in that file's declarations, instead of offering a picker with the same name in other folders of the package and in the built `.js` beside it (#1337)
- `d` in JavaScript on the key of a renamed `require` (`autoStart` in `const { autoStart: start } = require("./cf")`) now lands on the module's export instead of saying there is no definition (#1337)
- `d` in JavaScript on a member a `require`d package declares twice, once in its ES-module copy (`dayjs/esm/index.d.ts`, `ws`'s `index.d.mts`), now lands in the copy `require` reads instead of offering both (#1337)
- `d` in JavaScript and TypeScript on a member of a named import that its module binds as `const name = new Class(…)` (`log.debug` with `export const log = new Logger()`) now lands on the method of that class instead of offering every `debug` in the project (#1337)
- `d` in JavaScript on a member of a value typed by a JSDoc `@typedef` that joins an object type with `&` (`/** @typedef {Result[] & { timings?: Record<string, number> }} Results */`, then `/** @type {Results} */ const results = []` and `results.timings`) now lands on that `@typedef` instead of offering every `timings` in the project (#1337)
- `d` in Svelte, JavaScript and TypeScript on a component a package's entry re-exports as a default (`import { Button } from "@immich/ui"`, with `export { default as Button } from './components/Button/Button.svelte'`) now lands on its `declare const Button` in that file, instead of offering the `type Button = ReturnType<typeof Button>` beside it and every namesake component elsewhere in the package (#1337)
- `d` in JavaScript and TypeScript on a member of a name declared again earlier on the same line (`{ const { k } = box; k.pour(); }`, `const k = new Teapot(); return k.pour();`, `xs.map((t) => { const k = t; return k.pour(); })`) opens a picker that holds the answer instead of jumping to the member of an outer `k`'s type; and on a member of a name a `var` declares further down its function or inside one of its blocks (`if (on) { var k = new Teapot(); } return k.pour();`, a `var` after the use, in a `for`, a `try` or a `case`), it reads the `var` instead of an outer `k` of another type, which it jumped to before; a declaration in a block that closed before the use or opens after it, and a `var` below the use of a parameter or of a name already assigned above, keep the outer `k`'s answer (#1337)
- `d` in JavaScript and TypeScript on a member of a name a `var` of an outer function declares (`function inner() { return k.pour(); } var k = new Teapot();`, or a `var k` in an `if` above an arrow that reads it) now reads that `var` instead of jumping to the member of a module-level `k` of another type; a parameter or a declaration of the inner function's own keeps its answer (#1337)
- `d` in JavaScript on `node.parent` inside an ESLint rule's visitor (`ObjectPattern(node) { node.parent }`, `"Property:exit"(node)`) now lands on the `parent` that ESLint's `interface NodeParentExtension` declares, instead of a picker of every `parent` in the project; a `Program` visitor's node, which has no parent, keeps today's answer (#1337)
- `d` in JavaScript on a member of a value a function returns under a JSDoc `@returns` that joins types with `&` (`@returns {Required<VerifyOptions> & InternalOptions}`, then `const options = normalize(…)` and `options.filename`) now lands on the one side's `@property` that declares it, instead of offering every `filename` in the project; a member both sides declare keeps the picker (#1337)
- `d` in JavaScript and TypeScript on a member of what a method returns, when the method's object is itself read from a field (`const sourceCode = context.sourceCode; sourceCode.getScope(node).variables`, or `const scope = sourceCode.getScope(node); scope.variables`), now lands on the member of the return type the method declares instead of offering every `variables` in the project (#1337)
- `d` in JavaScript and TypeScript on a member of a callback's parameter over an array a type declares inside a namespace (`scope.variables.forEach(variable => { … variable.references`, with `namespace Scope { interface Scope { variables: Variable[] } }`) now lands on the member of the namespace's own element type, also when the arrow's body spans several lines or the arrow starts the line after the call's `(` (`sourceCode.ast.tokens.filter(` with `token =>` on the next line), instead of offering every `references` in the project (#1337)
- `d` in JavaScript and TypeScript on a member of a name a `while` takes from `pop()` or `shift()` of a local array (`const queue = [sourceCode.getScope(node)]; let scope; while ((scope = queue.pop())) { scope.childScopes`), and on a member of a loop or callback element of an array written with one element (`const roots = [getRoot()]; for (const root of roots) root.children`), now lands on the member of that element's type instead of offering every `childScopes` in the project, also when the loop pushes the element's own children back (`queue.push(...scope.childScopes)`); an array of several elements or a spread, an array the code changes elsewhere (a `push` of another type, an index write, a reassignment), or a name the loop's body writes before the use (`[scope] = …` included), keeps the picker (#1337)
- `d` in Dart lands on the superclass constructor's parameter from a `super.` parameter, and on the class from a generic type followed by a call on the same line, not on a picker with its constructor (#1338)
- `d` in Dart on a named constructor of a class from outside the project whose first parameter has no type (`ArgumentError.value(x, 'name')`) lands on that constructor in the SDK, not on a project member of the same name or a picker of them; on a method of a field or local set to a typed list literal (`final files = <MapEntry<String, MultipartFile>>[];`, then `files.add(...)`) it lands on `List`'s method, not on a picker of project namesakes (#1338)
- `d` in Dart on a member of the loop variable of a `for` or `await for` over a call of the class's own method (`await for (final chunk in finalize())`, `finalize` returning a `Stream<Uint8List>`) lands on the element type's member, not on a picker of project namesakes (#1338)
- `d` in Dart on a name through an import prefix whose library only hands it on (`web_adapter.compute`, with `dio_web_adapter.dart` a list of `export` lines) lands on the declaration the exports reach, not on a picker of every namesake; on a member of a local set to an entry's `.value` or `.key` (`final file = entry.value;` with `MapEntry<String, MultipartFile> entry`) it lands on that type's member (#1338)
- `d` in Python on a keyword argument of a Django `Model.objects.create(...)` (`Note.objects.create(user=alice)`) lands on the model's field of that name, declared in the model or a base class of the project, instead of saying it is an argument label (#1339)
- `d` in Python on a member of a mock that `with patch("pkg.thing") as m:`, `with patch.object(obj, "name") as m:` or `m = mocker.patch("pkg.thing")` binds (`m.return_value`, `m.call_args`) lands on that member of `unittest.mock`'s `MagicMock` instead of opening a picker that lacks it; a patch given a replacement (`new`, `new_callable`, `autospec`), `patch.dict`, and a patcher that is not entered keep today's answer (#1339)
- `d` in Python on a member of a test parameter that a `@patch("pkg.thing")` or `@patch.object(obj, "name")` decorator fills (`def test_x(self, mock_thing)`, `mock_thing.return_value`) lands on that member of `unittest.mock`'s `MagicMock` too: the decorators fill the parameters after `self` bottom-up, a `patch` with a replacement and `patch.dict` fill none, and a parameter past them, or one an `autospec` patch fills, keeps today's answer (#1339)
- `d` in Python on a keyword argument of a function or class outside the project that `d` finds by its import (`time_machine.travel(now, tick=False)`) lands on that parameter, or on the field of an outside dataclass or pydantic model, instead of saying it is an argument label; a keyword that only `**kwargs` takes, and a callee found by name only, keep today's answer (#1339)
- `d` in Python on a member read through a standard-library property whose typeshed stub returns `Self` (`existing.parent.mkdir(parents=True)` on a `Path`) lands on that member of the receiver's class, `Path.mkdir` and its `parents` parameter, instead of opening a picker of every `mkdir` or saying `parents` is an argument label; a module of the same name under `site-packages` or in any other folder than the interpreter's `lib/pythonX.Y` keeps today's answer (#1339)
- `d` in Python on a member of an instance an outside module binds once at its top level (`@pytest.mark.usefixtures`, where pytest's `mark` is `MARK_GEN = MarkGenerator()`) lands on that member of its class, or on its annotation under the class's `if TYPE_CHECKING:` when nothing in the class binds it at run time, instead of saying there is no definition; an instance or class the library or the project binds or changes again (a second assignment, a `global`, a star import, `structures.MARK_GEN = …`, `MARK_GEN.member = …`, `self.member = …`, `setattr`, `globals()`, `__dict__.update`), a decorated class, a class with a base, and a member only `__getattr__` answers (`pytest.mark.django_db`) keep today's answer; a project class's `if TYPE_CHECKING:` annotation keeps today's answer too (#1339)
- `d` in Python on a member of the value a call returns, when the called name is a parameter or local typed `Callable[..., T]` or `Callable[[..], T]` (a pytest fixture parameter `index_document: Callable[..., Document]`, then `doc = index_document()` and `doc.pk`), lands on that member of `T` instead of opening a picker of every `pk`; a name rebound in the function, a module-level value, and a `Callable` imported from anywhere but `typing` or `collections.abc` keep today's answer (#1339)
- `d` in Python on a member of a name typed in an outer scope (`def f(d: Doc)`, `d = Doc()`, a typed attribute) no longer jumps to the outer type's member where the name is rebound: by a one-line nested `def` or `class` (`def g(d): return d.stamp()`), a lambda whose body wraps onto the next line, a `with ... as (d, e)` target, a nested tuple target (`(n, (d, m)) = ...`), or an assignment under `global` or `nonlocal` above the use; it opens the picker of every member of that name (#1339)
- `d` in Python on a member of a list's element (`nodes[0].metadata`, where `nodes` is a parameter typed `list[BaseNode]` or `Sequence[BaseNode]`, or holds what a function declared `-> list["BaseNode"]` returns) lands on that member of the element's class instead of opening a picker of every `metadata`; a slice (`nodes[1:]`), a `dict`'s value, a tuple's item and an index of an index keep today's answer (#1339)
- `d` in Python on a local that a function assigns more than once (`ids = search("a")`, then `len(ids)` on the next line, and `ids = search("b")` further down) lands on the assignment the read sees, the nearest `ids = ...` above it in the same block, instead of opening a picker of every assignment; an assignment in another block (an `if`, a loop, a `try` or `with` body above), a read inside a loop or in a `while` condition whose loop assigns the name after it, a `del`, `+=`, walrus, `as`, `for`, `import` or unpacking target (`[ids, n] = ...`) between them, a line between them or the read's own line that names it before a plain `=` (a keyword argument `f(ids, key=1)`, `d[ids] = 1`), a statement between them wrapped over several lines or holding a triple-quoted string, a `;` on those lines, a read on a wrapped line or inside a one-line nested `def`, a `lambda` or a generator (which run it later), a `global` or `nonlocal` of that name, and a module's top level keep the picker (#1339)
- `d` in Ruby on a method of an ActiveRecord model that `Model.find` returned (`@account = Account.find(id)` set once in the class, or a parameterless method ending in `@account ||= Account.find(id)`) lands on the model's method instead of offering every namesake (#1340)
- `d` in Ruby on a method of what another method returns, when that method ends in a call chain (`Webfinger.new(uri).perform`, or `@resource ||= Webfinger.new(uri).perform` with the ivar set nowhere else) and its `rescue` clauses only raise or give `nil`, lands on the returned class's method instead of offering every namesake (#1340)
- `d` in Ruby on a method of a method parameter whose YARD tag names one class (`# @param [Account] account` above `def call(account)`), read directly or through an `@account = account` set once in the class, lands on that class's method instead of offering every namesake; a `*`, `**` or `&` parameter, and one the method assigns again, binds in a pattern or a lambda, keep today's answer (#1340)
- `d` in Ruby no longer jumps to the first type of a name bound again before the use (a block parameter, `rescue => x`, a pattern, a multiple assignment, a second statement on the line, a nested `def`, an `@ivar` set in a multiple assignment or by `instance_variable_set`, or a parameter assigned in a branch): it offers every namesake instead (#1340)
- `d` in Ruby on a name used after a block closed earlier on the same line, whose parameter has the same name (`items.each { |entry| entry.lstrip }; entry.reconcile`), lands on the outer name's method again instead of offering every namesake (#1340)
- `d` in Swift, from a test target, on a member its own target declares again with the same signature (`result.isFailure` where both the library and the tests extend `Result` with `var isFailure`) lands on the test target's one, which shadows the library's, instead of a picker of both; and on a member read without a call (`error.asAFError?.reason`) where a property and a method share the name, it lands on the property instead of a picker with the method (#1341)
- `d` in Swift on a key path handed to a generic wrapper's method that takes a closure of the wrapped value (`mutableState.read(\.eventMonitor)` on a `Protected<MutableState>`) lands on the wrapped type's member instead of a picker of every namesake (#1341)
- `d` in Swift on a call of overloads that differ only by the type of an argument (`upload(stream, with: request)` where `stream` is an `InputStream` and the other `upload`s take `Data` or `URL`) lands on the one overload that takes it, when the argument is a literal, a value of a written type or a constructor call and the other overloads take structs of other names; a protocol, a generic or defaults still open a picker (#1341)
- `d` in Swift on such a call whose argument is a static call followed by a property (`session.upload(data, to: url)` with `let url = Endpoint.method(.post).url`) reads the argument's type from the static func's written return type and the property's written type, so it lands on the overload that takes it; a generic return, an optional chain or a generic property still open a picker (#1341)
- `d` in Swift on a call of such overloads where one takes an array or an alias of one (`serialize(component, forKey: keyPath)` against `serialize(_: URLEncodedFormComponent, ..)`, `serialize(_: URLEncodedFormComponent.Object, ..)` and `serialize(_: [URLEncodedFormComponent], ..)`) rules out the array ones for a value of a project type, and reads the type of the element in `array.enumerated().map { index, component in` as it does in a `for (index, component) in array.enumerated()` loop, so it lands on the one overload that takes it (#1341)
- `d` in Swift on a method a class gets from a default implementation in a constrained protocol extension (`serializer.serializeDownload(..)` on a `JSONResponseSerializer`, a `ResponseSerializer`, which refines `DataResponseSerializerProtocol & DownloadResponseSerializerProtocol`, served by `extension DownloadResponseSerializerProtocol where Self: DataResponseSerializerProtocol`) lands on that implementation instead of a picker of every namesake: the class's protocols are followed through the protocols they refine, and an extension bounded by `where Self: P` counts when the class conforms to every `P`; any other `where` clause still leaves it to the picker (#1341)
- `d` in Swift on a member at the end of a chain of calls that starts with a value (`session.download(.get).serializingDecodable(TestResponse.self).response`) follows each call's written return type, a generic one such as `DownloadTask<Value>` included, and lands on that type's member instead of a picker of every namesake; when an `if let`, a `for`, a `case let`, a closure's or a nested func's parameter or a block's `let` of the same name sits between the value's binding and the call, it keeps the picker. A call whose written return type is a generic parameter (`func held<T>(_ t: T) -> T`, the parameter list spread over lines, or one of the enclosing type's, an extension's included) no longer counts as returning a project type of that name, and a closure's parameter (`others.map { w in w.sift(1).scoops }`) is typed by the closure the cursor is in, not by another closure on the line or an earlier `w` of the same name; all of these opened the wrong member before (#1341)
- `d` in Swift on an argument label inside an implicit `.init(` handed to a type's call (`AuthenticationInterceptor(…, refreshWindow: .init(interval: 30, maximumAttempts: 1))`) lands on the parameter of the type the outer callee's parameter of that label names (`RefreshWindow`'s `init`) instead of finding nothing; a call on a value, overloads, a generic, an alias or a type declared more than once still find nothing (#1341)
- `d` in Swift on an implicit member passed to a method of a value (`kite.fly(.squall)`) whose name a closure parameter, an `if let`, a `case let`, a `for` or a nested func's parameter rebinds earlier on the same line (`{ (kite: Buoy) in kite.fly(.squall) }`, `for kite in buoys { kite.fly(.squall) }`) opens a picker that holds the answer instead of jumping to the case of the outer value's type (#1341)
- `d` in Swift on a method of a value rebound earlier on the same line by a `let` or `guard let` statement (`do { let torch = Ember(); torch.flare() }`, `guard let torch = maybe else { return }; torch.flare()`), or written as a projected value (`$glim.flare()` on a property wrapper whose `projectedValue` is another type), opens a picker that holds the right method instead of jumping to the method of the outer value's type (#1341)
- `d` in Swift on a member of an enum payload bound by a pattern (`if case let .multipartEncodingFailed(reason) = self, reason.isBodyPartInputStreamCreationFailed`, `guard case let .held(x) = m`, `if case .held(let x) = m`) lands on the member of the payload's type written in the enum's `case` instead of a picker of every namesake; an `else if case let … = reason` that reads the name it binds no longer jumps to the member of the outer `reason`'s type, and a generic enum, a payload of another arity, a second `case` or a rebinding later on the line still open a picker (#1341)
- `d` in Swift on a member of an enum payload bound by a `switch` arm (`switch mooring { case let .held(kite): kite.fly(.squall) }`, `case .snagged(let reason):` on a line of its own, `switch self` included) reads the subject from the arm's `switch` header and lands on the member of the payload's type written in the enum's `case` instead of a picker of every namesake; a later arm, a `where` clause, an arm of several patterns, a generic enum, a rebinding in the arm or a subject of the bound name still open a picker (#1341)
- `d` in JavaScript and TypeScript on a name where it is declared, as a parameter of a signature written over several lines or as one of several names in a `let` (`let text, ast, scopeManager;`), stays there instead of jumping to a namesake in another file, and on a part of a hyphenated JSX attribute (`aria-label=`, `data-id=`) says there is no definition instead of jumping to a variable of that name (#1342)
- `d` in Julia on a function the project only extends with a method (`Base.isempty(df::AbstractDataFrame) = ...`) offers Base's methods beside the extension instead of jumping to the extension alone, when asked outside the file that extends it (#1343)
- `d` in Racket and Scheme on a name a `let-values` binds, or a pattern variable of a `syntax-rules` rule, stays on it or lands on it from its uses instead of jumping to a namesake elsewhere; in Common Lisp `d` stays on a `defgeneric` parameter and lands on a `(:method …)` parameter from that method's body; a Scheme name with `%` in it (`%hash-table-delete!`, Racket's `option-snip%`) is read whole (#1344)
- `d` in an R7RS library on a name its `(import (rename …))` gives, such as `%hash-table-delete!` in chibi-scheme's SRFI 125, lands on the rename in the `.sld` that includes the file instead of saying no definition (#1344)
- `f` in a Starlark function whose parameters wrap onto several lines folds the whole function, from the `def` line and from anywhere in its body, as in Python; it used to fold only the parameter lines (#1359)
- `d` in Julia on a function the project only extends with a method (`Base.isempty(df::AbstractDataFrame) = ...`) offers the extension in a list instead of jumping straight to it when merl finds no definition of that function outside the project, as when Julia is not on `PATH`, since the call may be another module's own method (#1361)
- `d` in Julia on a function the project extends after `import Base: isempty` (`isempty(m::Money) = ...`) offers the extension in a list, as it does for `Base.isempty(...) = ...`, instead of jumping straight to it when merl finds no definition of that function outside the project (#1363)
- `d` in Julia finds a method whose signature runs over several lines before its `=` (`Base.push!(xs::Vector, row;` then `strict = true) = ...`) instead of saying there is no definition (#1363)
- `d` in Julia offers a method the project adds to a function it imports in a list, as it does for `import Base: isempty` in the same file, also when the `import` sits in the module file that `include`s the method's file, or runs over lines (`import Base:` with the names below); a function named like a macro the file imports (`using Test: @test`, then `test(x) = ...`) is jumped to instead of offered in a one-row list (#1365)
- `d` in Julia on `Union` no longer lands on `Union{}(a...) = ...` in `boot.jl`, a method of the empty union: a method of `Name{}` is not one of `Name` (#1371)
- `d` in Julia on a field of a value (`f.fun(x)`, `g(x).fun`) no longer jumps to a function of that name, which a value's member never is: it offers the structs' fields of that name, or says it does not know (#1372)
- `d` in Julia on a type after `::` (`i::Integer`, `bc::Base.Broadcast.Broadcasted`) looks the type up instead of a member of the value, so a type from Base or a package is found; a type parameter of a `where` or a `struct` still is not (#1375)
- `d` in Julia on the variable of a `catch err` block lands on that `catch` (#1375)
- `d` in Julia on a parametric alias (`AbstractVector`, `AbstractMatrix`) lands on its `const AbstractVector{T} = AbstractArray{T,1}` (#1375)
- `d` in Julia on `Base` (`Base.show(io, x) = ...`) lands on `baremodule Base` instead of a picker that also offered the `const Base` of Base's own `Iterators` and `Order` submodules (#1375)
- `d` in Julia on a field of a parameter typed by a struct (`gd.cols` in `f(gd::GroupedDataFrame)`) lands on that struct's field instead of a picker of every `cols` field; an abstract or `where`-bound type, a reassigned parameter, or a `getproperty` method of the type or its supertypes that may answer the name keeps the picker (#1375)
- `d` in Julia on a type name that is not called (`x::T`, `x isa T`, `S <: T`, `Vector{T}`, `@test_throws T`, `=> T`) lands on its `struct`, `abstract type` or `const` instead of a picker that also offered its constructors; a call `T(x)`, a second type of that name, or the name bound anywhere in the enclosing top-level block (`let`, `do`, `catch`, `for`, a parameter, an assignment) keeps the picker (#1375)
- `d` in Go on a member of a name declared again earlier on the same line (`if t := NewCoupon(); t != nil { t.Rate() }`, `{ t := Coupon{}; t.Rate() }`, `for _, t := range coupons { t.Rate() }`, a type switch or a `select` case on one line), while that declaration's block is still open at the use, opens a picker that holds the answer instead of jumping to the member of an outer `t`'s type; and on a member of a name a `switch` init declares (`switch t := NewCoupon(); {` with the use in a case below), it lands on the member of that type instead of the outer `t`'s (#1380)
- `d` in Java and Kotlin on a member of a name declared again in the middle of the cursor's line (`void local() { Kettle x = new Kettle(); x.pour(); }` over a field `Teapot x`, `var x = new Kettle(); x.pour();`, `new Consumer<Kettle>() { public void accept(Kettle z) { z.pour(); } }`, Kotlin's `if (c) { val z = Kettle(); z.pour() }`) or bound by a `switch` pattern (`case Kettle x -> x.pour();`) opens a picker that holds the answer instead of jumping to the member of the outer name's type; under `case Kettle x:` over several lines, and after `if (!(o instanceof Kettle x)) return;`, it lands on `Kettle.pour`. A use before the declaration on the line, a closed block (`{ Kettle x = new Kettle(); } x.pour();`) and a negated pattern whose `if` does not exit keep the outer name's member (#1381)
- `d` in PHP no longer jumps to the first type of a variable bound again before the use (a second statement on the line, `$a = $x = new T()`, `??=` and the other compound assignments, `instanceof` narrowing to another class, a closure on the line that does not capture it, `use (&$x)`, `unset`, `extract()`, a variable variable, an out-parameter of `preg_match` or `parse_str` (a read in another argument, or in a bitwise `&`, keeps the jump), a keyed destructuring, or a `foreach` header or destructuring wrapped over several lines): it offers every namesake instead (#1382)
- `d` in C# on a member of a name bound again by another type no longer jumps to the member of the outer name's type: a lambda's or `delegate`'s parameter (`k => k.Pour(); k.Pour();`), `foreach (var x in ts) x.Pour(); x.Pour();`, `catch (TeaError x) { … } x.Pour();`, `{ using var x = new Teapot(); x.Pour(); }`, a local in a block on one line, `is Teapot { } x`, switch-expression arms (`Teapot x => x.Pour(), TeaError x => x.Pour()`, also over lines with `when`), a query's `from x in`, and `if (o is not Teapot x) return;` above the use now open a picker that holds the answer (#1383)
- `d` in C++ and C on a member of a name bound again on the same line (in a block, a range-`for`, a lambda, an `if` init statement, a `catch`) now reads the binding that holds the cursor, no longer the last one on the line (#1387)
- `d` in C++ and C on a member of a name declared without a value in a `for` or `if` init statement (`for (T x; ; )`, `if (T x; ok)`) or by a lambda's capture with no parameter list (`[x = T()] { … }`) lands on that binding's type, no longer on the outer namesake's (#1387)
- `d` in C++ and C on a member of a name declared by a macro defined in the same file (`DECL(T, x); x.get()`, with `#define DECL(T, n) T n`) offers a picker, no longer a jump to the outer namesake's type (#1387)
- `d` in C++ and C on a member of a name declared by a macro defined in an included header of the project offers a picker too, no longer a jump to the outer namesake's type (#1387)
- `d` in Dart no longer jumps to the outer type's member where a typed name is bound again on
  the cursor's own line, by a type pattern (`if (o case T x)`, `case T x:`, a switch-expression
  arm `T x =>`), or promoted by `is`; a promoted name opens a picker (#1388)
- `d` in Scala no longer jumps to the outer type's member on a name bound again by a `for` generator or enumerator, a pattern `val`, `given`, `implicit val` or a colon lambda, or after a closed `case` arm on the same line: it opens the picker (#1389)
- `d` on `this.member` inside a one-line anonymous class (`new Kettle { … this.pour() }`, `object : Kettle() { … }`) in Java, Kotlin and Scala no longer jumps to the outer class's member of that name: it opens the picker (#1389)
- `d` in Scala on a name bound by a `for (x <- …)` generator on the cursor's line lands on the generator instead of the outer type's member, and `x.member` after a lambda, `case` arm or `for` that closed earlier on the line goes to the outer `x`'s type instead of a picker (#1389)
- `d` on `this.member` inside a Scala anonymous class written over several lines (`new Kettle {`, `new Kettle with Mixin {`) opens the picker instead of jumping to the outer class's member (#1389)
- `d` in Scala on a name bound by a later generator of a `for` (`for (m <- ms; x <- List(m)) println(x)`) lands on that generator instead of the outer type's member (#1389)
- `d` in Scala on a name bound by a `for { … }` or a bracketless `for … do` / `yield` generator, on the cursor's line or the lines above (`for { m <- ms; x <- List(m) } println(x)`), lands on that generator instead of the outer type's member (#1389)
- `d` on a bare call inside a one-line anonymous class (`new Kettle { def z() = pour() }` in Scala, `new Kettle() { void z() { pour(); } }` in Java) lands on the base's member instead of the outer class's (#1389)
- `d` in Scala on a name bound by a tuple pattern in a `for` generator (`for { (n, x) <- pairs } println(x)`), or by a generator of a `for { … }` / `for ( … )` over several lines whose body opens on `} {` or `) {`, lands on that generator instead of the outer type's member (#1389)
- `d` in Lua no longer lands on an outer binding, or its table's method, when the name is bound again earlier on the cursor's own line: by a closure's or a loop's parameter, a `local` after `;` or before `until`, or a reassignment (#1393)
- `d` in Lua no longer lands on an outer binding, or its table's method, when the name is bound again on an earlier line: by a `local` after `;`, a reassignment on a line of its own, or a parameter of a list split over two lines (#1393)
- `d` in Bash on a variable bound again earlier on the cursor's line (`for x in a b; do echo "$x"; done`, `read -r x; echo "$x"`, `x=1; echo "$x"`, a `local` in a one-line function) lands on that binding instead of an older assignment, a command named like a function no longer lands on a `local` variable of its name, and a `x=1 cmd` prefix, which sets `x` for that command only, no longer counts as an assignment for the lines below it (#1395)
- `d` in Julia no longer lands on the parameter, an earlier local or the module-level namesake when the name is bound again by an enclosing `let`, a `let …;` earlier on the cursor's line, or an assignment ended by `;` earlier on the line (#1396)
- `d` in Julia on a name in the body of a comprehension that spans several lines, `[c.volume` / `for c in pots]`, lands on the `for` line below that binds it, not on the parameter of the same name (#1396)
- `d` in Solidity on a named argument's key (`Crate({heft: heft})`, `emit Counted({tally: tally})`, on one line or several) no longer jumps to the local or parameter of the same name: a struct's field is found by name, and an event's or function's parameter keeps a picker. On a name in its own declaration's initializer (`uint256 notch = notch + 1;`, `(uint256 a, uint256 notch) = (notch, 1);`, `for (uint256 i = i; …)`), `d` no longer answers with that line, where the name is not yet bound, but with the outer binding (#1397)
- `d` in Groovy and Jenkins pipelines on a name bound again by a local earlier on its line, a typed closure parameter or `def (a, x) = …` lands on that binding, not on the outer field, and a closure closed before the cursor no longer hides the outer name (#1398)
- `d` in Java and Kotlin on a name after a lambda, a `for`, an `if (… instanceof T x)`, a `catch` or a `try (…)` closed earlier on its line no longer lands on the closed binding: it goes to the outer field, and a method called on that name no longer jumps to a member of the closed binding's type (#1398)
- `d` in Java on a name after one of these, earlier on its line, goes to the outer field instead of the pattern's type: a closed `for` or `if` with a `/* … */` comment in the line, `o instanceof T x` in a statement that is no `if`, `if (o instanceof T x) … else …` whose `else` finishes normally, and a `switch` whose `case T x` arm has ended (#1398)
- `d` in Java on a local declared after a comma (`Mug d = new Mug(), c = d;`), or in an earlier `case …:` group of the same `switch`, lands on that local instead of an outer field of the same name, and a method called on it goes to the local's type; a method called on a `case T x ->` pattern goes to `T`'s method instead of opening a picker (#1398)
- `d` in Java on a local declared after a comma in a `for` header (`for (Mug d = …, c = d; …)`), or after a comma on a continuation line (`Mug d = new Mug(),` / `c = d;`), lands on that local instead of an outer field of the same name; and `d` in a Groovy script or Jenkinsfile on a name assigned at its top level (`x = 1`, then `println x`) lands on that assignment (#1398)
- `d` in Groovy on a local declared after a comma (`def a = 1, x = 2`) or with no value (`Mug c` on its own line), on a closure parameter with a default (`{ Mug c = new Mug() -> c }`), or on one whose closure header spans lines (`{ String s,` / `Mug c ->`) lands on that binding instead of an outer field of the same name (#1398)
- `d` in Groovy on a closure parameter whose default holds a comma (`{ Mug c = make(1, 2) -> c }`) lands on that parameter instead of an outer field of the same name (#1398)
- `d` in a Jenkinsfile or Groovy script on a name declared at its top level (`def target = 'eu'`) no longer jumps there from a method of the script, a class in it, a line above the declaration or `env.target`: none of these can see that local. From a closure such as `node { … }` it still lands on it (#1398)
- `d` in Groovy on a method called on a typed local or field (`Auger c = new Auger()`, then `[1].each { c.bore() }`) goes to that type's method instead of opening a picker of every method of that name (#1398)
- `d` on a name declared after a comma (Groovy `def a, x`, Java `int a, b, x;`, Scala `val a, x = …`) lands on that local instead of an outer field of the same name; a Groovy call without parentheses such as `assertEquals c, x` or `System.out.println c, x` no longer counts as declaring `x` (#1398)
- `d` in Nix lands on the binding that holds at the cursor: a `let` or lambda closed earlier on the line, or one opened later on it, no longer takes the name, and a `rec { }` set's own attribute wins over an outer binding of its name (#1399)
- `d` in Starlark and Python lands on the binding that holds at the cursor's column: a one-line `def f(x): return x`, `def f(x = 2): return x` or `def f(): x = 1; return x` gives its parameter or local, a comprehension or lambda gives its own variable inside it, and no longer takes a namesake read beside it on the line, as in `[x for x in xs] + [x]` (#1399)
- `d` in Objective-C on a name bound again by a block parameter or by a `for (id x in xs)` with no braces lands on that binding, no longer on the outer namesake (#1400)
- `d` in C on a member of a name declared in parentheses (`struct beta (*a) = 0;`) reads that declaration's type, no longer the outer namesake's (#1400)
- `d` in C on a member of a name whose type is a `typedef` inside the function (`typedef struct beta B; B *a = 0; a->get`) lands on that type's member, no longer in a picker of every namesake (#1400)
- `d` in Common Lisp, Emacs Lisp and Scheme on a name bound again by `dolist`, `dotimes`, `do`,
  `destructuring-bind`, `multiple-value-bind`, `seq-let`, `with-slots`, `receive`, `guard`,
  `cl-flet`, `cl-labels`, `macrolet` or `symbol-macrolet` stays on that binding instead of jumping
  to the top-level function of the same name (#1401)
- `d` in Racket, Scheme, Clojure, Emacs Lisp and Common Lisp on a name bound again by a `for`
  clause, an internal `define` or `define-values`, `case-lambda`, a rest-symbol `lambda`, `as->`,
  `catch`, a `:let` of `for`/`doseq`, a `reify` or `defrecord` method, `if-let`, `cl-loop`,
  `condition-case` or `handler-case` stays on that binding instead of jumping to the top-level
  function of the same name; the else branch of `if-let` no longer reads the name as bound (#1401)
- `d` in Racket and Emacs Lisp on a name bound by a `match` or `match-lambda` clause, by
  `match-define`, or by a comma-led atom of a `pcase-let` backquote pattern (and a plain
  `pcase-let` binding) stays on that binding instead of jumping to the top-level function of the
  same name; constructors, quoted symbols and the expressions of `?`, `app` and `==` stay unbound.
  A `match` is read this way only in a file with Racket's `match` (`#lang racket` or a
  `racket/match` require) and no `match` of its own, such as SICP's matcher (#1401)
- `d` in Racket, Scheme, Emacs Lisp and Common Lisp on a name inside the value of a `let`,
  `pcase-let` or `flet` entry no longer lands on a name the same form binds: those are bound only
  in the body (#1401)
- `d` in TypeScript and JavaScript on a method of a value built from a class declared inside the function (`class Cup { … }` then `const y = new Cup(); y.pour()`, or `new Cup().pour()`) lands on that local class's method instead of the method of the class of the same name the file imports, and when a parameter or a `const` of that name hides the import, it offers a picker instead of jumping to the imported class (#1406)
- `d` in TypeScript and JavaScript on a method of a value built from a constructor function declared inside the function (`function Cup() { this.pour = … }` or `Cup.prototype.pour = …`, then `const y = new Cup(); y.pour()`) lands on that local method instead of the method of the class of the same name the file imports (#1406)
- `d` in TypeScript and JavaScript on a name, or a method of a value built from it, whose `function` declaration comes below the use in the same function (`const y = new Cup(); y.pour(); function Cup() { … }`) lands on that local function instead of the import of the same name, since JavaScript hoists function declarations to the top of their block (#1406)
- `d` in Python on a name the file imports and then defines again itself, as a class or a function, jumps to the file's own definition, not to the imported one (#1407)
- `d` in Python on a method of a variable made from a class the file imports, `x = Cup()` or `x: Cup`, jumps to the imported class's method when the file defines its own `Cup` too but the import is the later binding (#1407)
- `d` on a member in Java and Kotlin no longer jumps to an imported class's method when the class around the cursor declares a nested class of that name: `c.pour()` with a `Cup c` lands on the nested `Cup`'s `pour` (#1408)
- `d` in Go on `pkg.Name`, where the imported package's `package` clause names it unlike its path, opens that package's `Name` instead of a namesake field elsewhere in the project (#1409)
- `d` in Rust on a function or type declared inside a function body under the same name as one the file imports (`use crate::kettle::steep;` and a `fn steep()` inside a function) no longer jumps to the imported one: it offers the declarations by name, the local one first; and on the declaration of a method or an associated constant named like an import (`impl Infuser { fn steep(&self) }`) it no longer jumps to the imported function (#1410)
- `d` in Rust on a call above a function or type declared later in the same function body under an imported name (`steep(2);` then `fn steep()`) no longer jumps to the imported one: it offers the declarations by name, the local one first (#1410)
- `d` in Go on a field of a local of an anonymous struct type (`cup := struct{ Size int }{}`, `var cup struct { … }`) lands on the field in that struct instead of jumping to a field of the same name in another type (#1411)
- `d` in PHP no longer follows a `use` commented out inside a `/* */` block over the real import of the same name (#1412)
- `d` in Ruby on a method called on a class that two modules and the top level each declare (`Cup.new.pour`) lands on the class Ruby itself finds: inside `module A::Inner` the top-level one rather than `A`'s, in a class that does `include B` `B`'s rather than the top-level one, and inside `class Cup` itself that class rather than a namesake; on a line that opens a class or module still open at the cursor (`module A; class User; def go; Cup.new.pour; end; end; end`) it offers the picker instead of jumping to the top-level one (#1414)
- `d` in Scala on a name two packages of the project declare goes to the one imported in the cursor's block, and no longer reads an `import` in another block, a string or a comment as the file's (#1415)
- `d` in C# no longer reads a `using` inside a `/* … */` comment as an import, which made it jump to the namesake type the file does not import (#1416)
- `d` in Vue and Svelte no longer jumps into a `<script>` block commented out with `<!-- -->`: a name defined there and imported for real lands on the import, and a name defined only there finds no definition (#1417)
- `d` in C, C++ and Objective-C no longer takes a function written in a `//` comment, or on the line that opens a `/* */` block, for its definition (#1421)
- `d` in Ruby on a method a class gets from an included module no longer jumps into a string of that class that spans lines and holds a `def` of the same name (`%q{…}`, `%Q(…)`, `%(…)`, `%w[…]`, `"…"`, `'…'`): it lands on the module's method, and a class or method written in such a string elsewhere in the project is no longer offered beside the real one (#1422)
- `d` in Kotlin and Scala no longer jumps to a definition inside a nested block comment (`/* a /* b */ … */`): the comment ends at its own `*/`, as the compilers read it (#1423)
- `d` in Kotlin and Scala on a type whose name a nested block comment (`/* a /* b */ … */`) also declares goes to the real declaration, no longer says "no definition" (#1424)
- `d` in Rust no longer jumps into a nested block comment, `/* a /* b */ … */`, taking a function or a type written in it for a definition (#1425)
- `d` in Rust finds a function or a type written right after a block comment closed on its line, `/* x */ pub fn mix() {}`, instead of jumping to a namesake in the toolchain's sources (#1425)
- `d` in Bash no longer takes a function or variable written inside a `"…"` or `$'…'` string over several lines for a definition (#1426)
- `d` in PHP no longer takes code written inside a `'…'` or `"…"` string over several lines for a definition, and in Swift none inside a nested `/* /* */ */` comment or a `#if false` block (#1427)
- `d` in Common Lisp no longer takes a form behind `#+nil`, `#+(or)` or `#-(and)` for a definition, in Clojure the second form of `#_ #_`, and in Solidity code inside a string continued by `\` at its line ends (#1428)
- `d` in Kotlin and Java no longer jumps to an imported type's member when the class around the cursor declares a nested type of that name: `Pot.boil()` on a nested `object Pot`, `Cup.make()` on a nested class's companion and a static `Pot.boil();` land on the nested type's member (#1430)
- `d` in Clojure on a name the `ns` form `:refer`s offers a picker instead of jumping into the
  other namespace when the file defines the name itself, or when a reader conditional refers the
  name (or binds an alias) from two namespaces. (#1431)
- `d` in Clojure, Common Lisp, Racket, Scheme and Emacs Lisp finds a definition whose name sits on
  the line under `(defn`, `(defun` or `(define`. (#1431)
- `d` in Ruby on a method that a class defines and a module it prepends defines too lands on the module's method, which Ruby calls first, not on the class's own (#1432)
- `d` in Python on `self.pour(…)` in a class whose `__init__` sets `self.pour = …` lands on that assignment, not on the `pour` the class inherits, which the assignment hides (#1432)
- `d` in TypeScript and JavaScript finds a class method whose declaration line ends in a comment, `fill() {} // a note` or `pour(): void { /* a note */ }`, instead of saying `no definition` (#1433)
- `d` in Kotlin and Scala on a local whose name is written again inside a nested block comment (`/* … /* … */ val x = 0 */`) lands on the real local instead of saying "no definition" (#1434)
- `d` in Java, Kotlin and Scala on a call inside a nested, inner or anonymous class goes to the
  method its own base declares or inherits, no longer to the enclosing class's method of the same
  name; and on a method of a class written on one line, to that line, no longer to the base's
  method. (#1435)
- `d` in C# on a call that a subclass's own overloads cannot take, by the number of arguments or by an `int` or string literal, lands on the inherited method the call reaches, not on the subclass's overload (#1436)
- `d` in Swift on a call that a subclass's own overloads cannot take, by argument labels or by an `Int`, `String` or `Bool` literal, lands on the inherited method the call reaches, not on the subclass's overload (#1436)
- `d` on a type parameter named like a type of the project (`class Box<Cup>` while `class Cup` exists) in C#, Rust, Go and C++ lands on the parameter inside its generic instead of on the project type (#1438)
- `d` on a member of a value whose type is a type parameter with no bound (`x.pour()` in `func f[T any](x T)`, `func f<T>(_ x: T)`, `fn f<T>(x: T)`) in Go, Swift and Rust no longer jumps to a project type's method of that name; in Go, a bound interface of the project (`[T Pourer]`) leads to its method (#1438)
- `d` on a member of a field typed by such a parameter (`held.pour()`, `self.held.pour()` inside `Rack<T>`) in Swift no longer jumps to a project type's method of that name (#1438)
- `d` on `self.held.pour()` inside `impl<T> Rack<T>`, where the struct has a field `held: T`, no longer jumps to a project type's method of that name in Rust (#1438)
- `d` on a method through a Go type parameter bound by an interface written on one line (`[T Pourer]` with `type Pourer interface{ Pour() }`) lands on the interface instead of offering every `Pour` of the project (#1438)
- `d` on a member of a value or field whose type is a C# type parameter with no `where` constraint (`x.Quaff()` in `void Sip<T>(T x)`, `held.Quaff()` / `this.held.Quaff()` inside `class Rack<T>`) no longer jumps to a project type's method of that name; a constrained one (`where T : Goblet`) still lands on the constraint's method, and so does an `override` or an explicit interface implementation, which inherits it unwritten (#1438)
- `d` on a member of a C# property or a field initialized by a call whose type is an unconstrained type parameter (`public T Held { get; set; }`, `T made = Make();`), or of a value typed by a variant parameter (`interface I<in T>`, `<out T>`), no longer jumps to a project type's method of that name (#1438)
- `d` on a member of a Go field typed by its struct's type parameter (`c.held.Clink()` with `c Cup[T]`) follows the type argument written at that position, so it lands on the bound's method (`[T Toaster]`), the concrete type's (`Cup[Goblet]`), or says "no definition" for an unbounded one, instead of jumping to a project type's method of that name; a method of an inline bound (`[T interface{ Clink() }]`) lands on that bound (#1438)
- `d` on `self.held.quaff()` in Rust no longer jumps to a project type's method of that name when the field is `&T` or `Box<T>`, or the impl is an `unsafe impl` (#1438)
- `d` on `self.held.quaff()` in Rust no longer jumps to a project type's method of that name when the impl's header wraps onto several lines (`impl<T>` then `Decanter<T>`, or `impl<T> Siphon` then `for Decanter<T>`), or when the impl sits in another file than its struct (#1438)
- `d` on a type parameter named like a type of the project lands on the parameter, not the project type, when a C++ `template <…>` list wraps over lines or a `requires` line stands under it, and inside a C# class whose attribute with arguments shares its header line (`[Obsolete("x")] class Box<Cup>`); a member of a C# value typed by an unconstrained parameter no longer jumps to a project type's method of that name when the method carries such an attribute or a `where` constrains another parameter (#1438)
- `d` on a Swift type parameter used inside an `extension` of its generic type (`extension Cask { func f(_ x: Cup) }` of `struct Cask<Cup>`) lands on the parameter, not on a project type of the same name, also when the type is declared in another file; when two types of that name exist, it offers both answers (#1438)
- `d` on a generic extension method (`static void Touch<U>(this U x)`) called on a value typed by a C# type parameter with no constraint lands on the extension instead of saying "no definition" (#1438)
- `d` on a Swift type parameter used inside a type nested in its generic type or in an extension of it (`struct Cask<Cup> { struct Inner { func f(_ x: Cup) } }`) lands on the parameter, not on a project type of the same name (#1438)
- `d` on a member of a C++ value whose type is a template parameter named like a type of the project, with no concept or `requires` (`x.pour()` / `x->pour()` in `template <class Cup> void f(Cup x)` while `struct Cup` exists, a local `Cup y`, a field `held` or `this->held` inside `template <typename Cup> struct Rack`), no longer jumps to that type's method (#1438)
- `d` on a member of a Rust value whose type parameter has a bound with no such method (`x.pour()` in `fn h<Cup: Clone>(x: Cup)` or under `where Cup: Clone`) says "no definition" instead of jumping to the method of the project type the parameter is named like; a bound trait that declares the method still leads to it (#1438)
- `d` on a type parameter named like a type of the project (`class Box<Cup>` beside a `class Cup`) lands on the parameter inside its generic in TypeScript, Java, Kotlin, Scala and Dart, instead of on the type (#1439)
- `d` on such a type parameter also lands on it when the generic wraps its `<…>` list over several lines, in TypeScript, Java, Kotlin, Scala and Dart (#1439)
- `d` on a type parameter after an argument whose type wraps over lines (`function f<A>(x: A, y: Array<` … `>): A {`) lands on the parameter in TypeScript instead of finding nothing (#1439)
- `d` on a type parameter lands on it in TypeScript also when the list closes on its last parameter's line (`class C<` … `  Cup> {`) and in a class method whose argument type wraps over lines (`own<A>(x: A, y: Array<` … `>): A {`) (#1439)
- `d` in Racket no longer jumps to a project definition of the same name from a word in a comment, a string, the text of an `at-exp` `@{…}` form or a method name in `(send obj name …)`: it answers nothing there; code commented out by `#;` is still looked up, and a name bound by `with-syntax` lands on its binding (#1441)
- `d` on the label of a named argument in Ruby without parentheses (`pot.brew cup: 4`), in Julia (`brew(; cup = 4)`) and on an Elixir keyword (`brew(cup: 4)`) no longer jumps to a local or a function named like the label: Ruby and Julia land on the parameter, Elixir says it is a key (#1446)
- `d` on a Clojure keyword (`(brew :cup m)`, `(:cup m)`, `::cup`, `{:cup 1}`) and on a key of a Julia named tuple (`(cup = 1, b = 2)`, `(; cup = 1)`) no longer jumps to a local, a parameter or a function named like it (#1446)
- `d` on the label of a named argument in Dart (`brew(cup: 4)`, `pot.brew(cup: 4)`, `Cup.sized(cup: 4)`) lands on the callee's `{…}` parameter or its `this.cup`, instead of a picker of a local, a field and a top-level constant named like it (#1446)
- `d` on the label of a named argument in Ruby lands on the parameter of a method declared without parentheses (`def brew cups, cup: 0`), and on a label after a positional argument of a call without parentheses (`brew 1, cup: 4`, `pot.brew 1, cup: 4, lid: 2`), where it said "argument label" and stayed (#1446)
- `d` on the label of a named argument in Ruby on a continuation line of a call without parentheses (`brew 1,` then `cup: 4` on the next line) lands on the parameter instead of a local named like the label, and a label after a string argument (`brew "a b", cup: 4`) finds its callee, where it said "argument label" and stayed (#1446)
- `d` on the label of a named argument in Ruby inside a block (`items.each { |i| brew i, cup: 4 }`, also with the label on the next line) lands on the parameter instead of a local named like the label (#1446)
- `d` on a Ruby block's own parameter, keyword or not (`items.each { |i, cup: 1| … }`, `do |i, cup: 1, **opts, &blk|`), and on a lambda's parameter or its use in the body (`->(i, cup: 1) { cup }`) lands on the block's line instead of a local named like it, or "argument label" in a `do` block (#1446)
- `d` on the label of a named argument in Kotlin (`brew(cup = 4)`) lands on the parameter of the one top-level function it calls, instead of a picker of every parameter of a function or method of that name (#1446)
- `d` on a Ruby keyword parameter in its own `def` line (`def kwshort mugful: 0`) lands on the parameter instead of a picker of unrelated methods with that name (#1446)
- `d` on the label of a Julia keyword argument after a typed positional one (`pour(pot; cup = 4)` to `pour(p::Pot; cup = 2)`) lands on the parameter of the one method it calls, where it said "argument label" and stayed (#1446)
- `d` on a Clojure keyword passed as a keyword argument (`(brew :cup 4)` to `(defn brew [& {:keys [cup]}] …)`) lands on the callee's `{:keys […]}` when the call reaches one such function, where it said "no definition" (#1446)
- `d` in C# on a key of an object initializer (`new Cup { Lid = Lid }`, `Cup c = new() { Lid = 4 }`) lands on the property or field of the type being built, even when a parameter or local of the same name is in scope, instead of on that parameter or local (#1447)
- `d` on a bare case of a C# switch-expression arm (`Rook => 1,` after a `using static`) no longer jumps to the word itself as if it were a lambda parameter (#1448)
- `d` in Java on a bare enum case lands on the case of the enum the code means: a `case ROOK:` or `case ROOK ->` in a `switch` on a variable whose enum type is known, and a plain `ROOK` after `import static aviary.Corvid.*;` or `import static aviary.Corvid.ROOK;`, where it said "no definition"; a case label in a switch on a type merl cannot read, a name the enclosing enum declares itself, and a static import of an enum outside the project still do not jump (#1448)
- `d` in Kotlin on a bare enum case (`LARK ->` in a `when`, or a plain `LARK`) after `import gambit.Warbler.LARK` or `import gambit.Caper.*` lands on that enum's case, the explicit import winning over a star import of a namesake's enum, where it said "no definition" (#1448)
- `d` in Rust on a variant after `use crate::chessman::Chessman::{self, *};` lands on it as after `use crate::chessman::Chessman::*;`, where it said "no definition" (#1448)
- `d` in C# on a bare enum case after `using static Shop.Rookery.Corvid;` (`case Rook:`, a switch-expression arm, a plain `Rook`) lands on that enum's case, where it said "no definition"; a member or parameter of the same name keeps its answer (#1448)
- `d` in Swift on `.rook` in a `case` of a `switch` on a local or parameter, or after `x ==` / `x !=`, lands on the case of that variable's written type instead of offering every enum's `rook` (#1448)
- `d` in Swift on `.rook` passed to a top-level function (`perch(.rook)`, `nest(depth: 1, piece: .rook)`) lands on the case of the parameter's written type instead of offering every enum's `rook`; a method or a local closure of the same name keeps the picker (#1448)
- `d` in Dart on `Corvid.rook` lands on Corvid's `rook` when the enum is declared on one line (`enum Corvid { raven, rook }`), instead of offering every enum's `rook` (#1448)
- `d` in Dart on a dot shorthand compared with a typed variable (`bird == .rook`, `piece != .rook`) lands on the case of that variable's enum instead of offering every enum's `rook` (#1448)
- `d` in Dart on a dot shorthand whose type is written down lands on that enum's case instead of offering every enum's `rook`: an argument to a top-level function's typed parameter (`land(.rook)`, `nest(1, piece: .rook)`), a `case .rook:` in a `switch` statement on a typed variable, and `return .rook` / `=> .rook` in a function with a declared return type; a closure, a class's type parameter and a method call keep the picker (#1448)
- `d` in Scala on a bare enum case after `import Hound.*`, `import Hound._` or `import Hound.Setter` (`case Setter =>`, a plain `Setter`) lands on that enum's case instead of offering every enum's `Setter`; two wildcard imports that both hold the case keep the picker (#1448)
- `d` in Dart on a dot shorthand arm of a `switch` expression on a typed parameter (`return switch (piece) { .rook => 1, … }`, `=> switch (piece) {`) lands on that enum's case instead of offering every enum's `rook`, and `d` on `piece` inside such an arm lands on the parameter instead of the `switch` line; an untyped subject or a closure parameter keeps the picker (#1448)
- `d` on a method called through a `this` or `self` that a nested construct rebinds no longer lands on the enclosing class's method: a `function` opened on the same line in TypeScript and JavaScript, `instance_eval` / `instance_exec` / `class_eval` / `module_eval` blocks in Ruby, and `.with { }` / `.tap { }` closures in Groovy now offer a picker, or the receiver's method when its type is written (#1450)
- `d` on a bare call inside Kotlin's `with(x) { }`, `x.apply { }` or `x.run { }` no longer jumps to the enclosing class's method when merl cannot tell the receiver's type: it offers the picker of every declaration of that name, or says there is none. A receiver written as a constructor call, `Griddle().apply { }`, now leads to `Griddle`'s method (#1450)
- `d` on a bare call inside a Groovy closure whose `delegate` is set later with `resolveStrategy = Closure.DELEGATE_FIRST` or `DELEGATE_ONLY` no longer jumps to the enclosing class's method: it lands on the delegate's method when merl knows the delegate's type, and offers the picker otherwise (#1450)
- `d` on a name a Python, PHP or Dart file imports from a package that is not installed (`import pytest` with no pytest on disk, `use Symfony\…\Route;` with no `vendor/`, a `package:` import missing from the pub cache) lands on the import line, `via import X (not installed)`, as in TypeScript, instead of on a project namesake the file never imports (a Python name the file binds again, as in `try: from ujson import loads` / `except ImportError:`, and a package the project maps with `package_dir`, a local `venv/` or conda env or an editable install holds keep their answer); a Dart `@override` or `@deprecated` no longer jumps to a project function of that name, and a Dart annotation such as `@Route('/home')` lands on the class instead of a picker of the class and its constructor (#1452)
- `d` on a Java `java.lang` annotation (`@Override`, `@Deprecated`, `@SuppressWarnings`, …) no longer jumps to a project namesake in a package the file neither is in nor imports; on a Swift attribute (`@available`, `@escaping`, `@discardableResult`, `@MainActor`, `@Published`, …) it lands only on a type (a property wrapper, result builder or global actor), never on a `func`, and not on one in a module `Package.swift` declares that the file neither imports nor gets re-exported; and on a named element of a Java annotation (`@Audited(level = 5)`) it lands on the element `int level()` of the `@interface` (#1452)
- `d` on a C# attribute (`[Authorize]`, `[Obsolete]`, …) or a `new X()` no longer jumps to a project type of that name in a namespace the file does not open (by a `using`, a `global using`, a `<Using>` of the csproj or `Directory.Build.props`, or its own namespace); `[X]` also finds a project `XAttribute`, and a named argument `[X(Name = …)]` lands on that attribute's property (#1452)
- `d` on a Kotlin annotation the language imports itself (`@Deprecated`, `@Suppress`, `@JvmStatic`, `@Target`, …, also after `@file:` or `@get:`) no longer jumps to a project namesake in a package the file neither is in nor imports; and a C# file of several block namespaces, each with its own `using`s, now finds an attribute or a `new X()` only in the namespaces that block opens (#1452)
- `d` on a name a Python file imports from a package that is not installed, in an import wrapped in `( … )` over several lines, lands on that name's line of the import, `via import X (not installed)`, instead of on a project namesake the file never imports (#1452)
- `d` on a name a Python file imports from a package that is not installed, in an import continued with a backslash (`from steeplab import leaf, \` then `fixture` on the next line), lands on that name's line of the import instead of on a project namesake the file never imports; in Dart, a name two or more missing `package:` imports could give opens a picker of those import lines instead of jumping to a namesake the file does not import (#1452)
- `d` on a Dart name of dart:core (`Duration`, `print`, …) no longer lands on the line of a `package:` import missing from the pub cache, nor on a project namesake the file does not import: with no Dart SDK on disk it finds nothing (#1452)
- `d` on a name of a plain Python `import` continued with a backslash (`import steepcan, \` then `steepjar` on the next line), from a package that is not installed, lands on that name's line of the import instead of saying "no definition"; a comment that ends in a backslash continues no import (#1452)
- `d` in PHP on a class a file `use`s from a package that is not installed (`#[Route('/x')]`, `new Route('/x')` after `use Symfony\Component\Routing\Annotation\Route;`) answers the `use` line, `(not installed)`, in a project with no `composer.json` too, instead of jumping to a project class of that name in another namespace; and `d` in Dart on `@override` / `@deprecated` no longer offers a package's fields or locals named `override`, only the dart:core declaration when the SDK is on disk; PHP class names match without regard to case, so `use acme\routing\Route;` finds the project's `Acme\Routing\Route` (#1452)
- `d` on a C# object initializer key or a Julia named-argument label inside a string interpolation (`$"{new Cup { Lid = Lid }}"`, `"$(brew(cup; width=width))"`) lands on the property or the parameter, as it does outside the string, instead of on a local of the same name (#1453)
- `d` in TypeScript and JavaScript finds a class method whose body sits on its declaration line (`pour(): string { return "tea"; }`), as it does one whose body spans several lines (#1454)
- `d` in Python reads the parameters of a function with a PEP 695 type-parameter list (`def serve[T: Cup](item: T, cup: Cup)`), and jumps from `T` to that list, on a `def`, a `class` or a `type` alias (#1455)
- `d` in Python reads a generic function's return type (`def make[T]() -> Cup:`), takes no constraint tuple (`[T: (str, bytes)]`) for a class's bases or a function's parameters, and lands on a def's own `[T]` before a module-level `T = TypeVar("T")` (#1459)
- `d` in Python lands on the `[T]` of a type-parameter list wrapped over lines (`def f[` / `    T,` / `](x: T):`) and of a `type Pair[T] = …` alias before a module-level `T = TypeVar("T")`, and a local or parameter of that wrapped def still wins (#1459)
- `d` in Scala on a name a renaming import binds (`import shop.cups.{Mug => Cup}`, `{Mug as Cup}`) lands on the original class, and a method called on it (`new Cup().pour()`, `val a = Cup(); a.pour()`) on the original's method, instead of on another package's namesake `class Cup`; in Kotlin a method called on a renamed import's constructor (`Cup().pour()`) lands on the original's method instead of a picker; in Elixir `d` on the alias of `alias Shop.Cups, as: C` lands on `defmodule Shop.Cups` instead of a project `defmodule C` (#1466)
- `d` in C# follows a renaming `using Cup = Shop.Cups.Mug;`: `new Cup()`, `Cup` and a receiver built by `new Cup()` land on `Mug`, and a `class Cup` of an enclosing namespace, which hides the alias, no longer sends `new Cup().Pour()` to `Mug.Pour` (#1466)
- `d` in Kotlin on a method called through a typealias (`typealias Kettle = shop.cups.Mug`, then `Kettle().pour()` or `val k = Kettle(); k.pour()`) lands on the aliased class's method instead of a picker (#1466)
- `d` in Go on a method or field of a composite literal (`Teapot{}.Pour()`, `c.Mug{}.Pour()`, and through a type alias, `type Cup = c.Mug` then `Cup{}.Pour()`) lands on that type's member instead of a picker of every namesake (#1466)
- `d` in Swift through a `typealias Cup = Mug` when a target the file does not import declares its own `Cup`: `d` on `Cup` lands on the typealias line, and a method called on a value it builds (`let a = Cup(); a.pour()`, `Cup().pour()`) on `Mug`'s method, instead of pickers (#1466)
- `d` in Kotlin on a method called through an imported typealias (`import shop.Kettle`, or `import shop.Kettle as K`, then `Kettle().pour()`) lands on the aliased class's method instead of a picker (#1466)
- `d` in Scala on a method called on a `val` or `var` built with `new` (`val a = new Cup(); a.pour()`, renamed import or not) lands on that class's method instead of a picker (#1466)
- `d` in Scala through a package renamed by an import (`import shop.{cups => c}`, then `new c.Mug()` or `new c.Mug().pour()`) lands on that package's class and its method, and a method called on a `val` built with type arguments (`val a = new Box[Int](); a.open()`) lands on the class's method, instead of pickers (#1466)
- `d` in Kotlin on a method called through a typealias of a typealias (`typealias Dram = Quaich`, `typealias Quaich = shop.cups.Tankard`, then `Dram().swig()`) lands on the class's method instead of a picker (#1466)
- `d` in TypeScript on a name imported from a barrel that imports it and hands it on in an `export { … }` list (`import presentCollection from "./collection"; export { presentCollection };`), renamed on import or not, lands on its declaration instead of "no definition" (#1466)
- `d` in Elixir on the alias of `alias Ecto.Changeset, as: C`, a module outside the project, no longer jumps to the project's own `defmodule C` (#1466)
- `d` in C# through a `using Sb = System.Text.StringBuilder;` alias of a type outside the project no longer jumps to a project class named `Sb` or its members (`Sb.Create()`, `Sb.Inner.Run()`), and a method called on a value of the alias (`Sb s; s.Append()`) says it is outside the project instead of a picker of namesakes (#1466)
- `d` on a member of an awaited TypeScript call declared to return `Promise<T>` (`(await shop.find()).boil()`, or `const k = await shop.find()` then `k.boil()`) lands on `T`'s member instead of a picker of every namesake, and a method declared to return `this` right after a typed variable (`kettle.size(2).named('a').boil()`) keeps the variable's type; an un-awaited call, and an `any` or undeclared return, still open the picker (#1469)
- `d` on a member at the end of a call chain headed by a static or companion factory (`Kettle.builder().size(2).build().boil()` in Java, Kotlin, C# and Dart) follows each link's declared return type and lands on that type's member instead of a picker of every namesake, and in TypeScript a chain of calls with declared returns (`shop.counter().kettle().boil()`, `Kettle.builder().size(2).build()`) keeps its type past the first call; a link with no declared return still opens the picker (#1469)
- `d` on a member after a TypeScript method declared to return `this`, past the first call of a chain (`new Kettle().size(2).named('a').boil()`), keeps the receiver's own type, a subclass's included, and in Swift a chain from a static factory (`Kettle.builder().size(2).build().boil()`, wrapped or on one line) follows each link's declared return even where a link's name sits on several types (#1469)
- `d` on a member past a Rust `.await` in a chain (`shop.find().await?.boil()`, where `find` is an `async fn` declared to return `Result<Kettle, _>`) and past a Python method declared `-> Self` (`Kettle().size(2).named("a").boil()`) lands on that type's member instead of a picker of every namesake; a plain `fn` returning a future still opens the picker (#1469)
- `d` on a member of a Python dict indexed by a key (`by_name["a"].boil()`, `by_name: dict[str, Kettle]`, a `Mapping` or `defaultdict` too) lands on the value type's member instead of a picker of every namesake; a loop over the dict itself (its keys) still opens the picker (#1469)
- `d` on a member of a TypeScript `Record<K, V>` indexed by a key (`by_name['a'].boil()`) and of a Java `Map<K, V>` read with `.get(k)` (`by_name.get("a").boil()`) lands on the value type's member instead of a picker of every namesake; a value type that is not a plain name, or a project class named like the container, still opens the picker (#1469)
- `d` on a member of a Kotlin `Map<K, V>` read by key (`byName["a"]!!.boil()`, `byName["a"]?.boil()`, `byName.getValue("a").boil()`, `byName.get("a")!!.boil()`), of a C# `Dictionary<K, V>` indexed by a key (`byName["a"].Boil()`, or `var j = byName["a"]` then `j.Boil()`), of a TypeScript `Map<K, V>` read with `.get(k)!` or `.get(k)?.` and of a Java `Map<K, V>` read with `.getOrDefault(k, d)` lands on the value type's member instead of a picker of every namesake; a value type that is not a plain name, or a project class named like the container, still opens the picker (#1469)
- `d` on a member at the end of a Java chain headed by `new` (`new Kettle().size(2).boil()`), past a Java method declared to return `Optional<T>` or `List<T>` and read with `orElseThrow()` or `get(i)` (`shop.maybe().orElseThrow().boil()`), and of an indexed Java array (`arr[0].boil()`, `Kettle[] arr`) or Kotlin `List<T>` (`kettles[0].boil()`) lands on that type's member instead of a picker of every namesake; a project class named like the container, and a type parameter, still open the picker (#1469)
- `d` on a member of a Java `var` or a Dart `final` initialized from a static factory (`var b = Kettle.builder().size(2);` then `b.build()`, `final b = Kettle.builder();` then `b.size(2)`) follows each link's declared return and lands on that type's member instead of a picker of every namesake; a link with no declared return still opens the picker (#1469)
- `d` on a member of an awaited Dart method call declared to return `Future<T>` (`(await shop.find()).boil()`, or `final k = await shop.find();` then `k.boil()`) lands on `T`'s member instead of a picker of every namesake; an un-awaited call, and a `T` that is a type parameter of the class or the method, still open the picker (#1469)
- `d` on a member of an indexed Dart `List<T>` or `Map<K, V>` (`kettles[0].boil()`, `byName['a']!.boil()`) and of an indexed C# `List<T>` (`kettles[0].Boil()`) lands on the element type's member instead of a picker of every namesake; an index of an index, a value type that is not a plain name, or a type parameter still opens the picker (#1469)
- `d` on a member of a Swift array or dictionary read by subscript (`tapers[0].snuff()`, `byName["a"]?.snuff()`, the parameter written `[Taper]` or `[String: Taper]`) lands on the element type's member, and after a call whose overloads return different types (Alamofire's `session.request(urlRequest).validate().response { … }`) the call's argument labels pick the overload, where each opened a picker of every namesake; a range in the brackets, an element that is not a project type, and overloads the labels cannot tell apart keep the picker (#1469)
- `d` in Rust on a member past a call whose return is written with another crate of the workspace (ripgrep's `args.walk_builder()?.build()`, `-> anyhow::Result<ignore::WalkBuilder>`) lands on that crate's member instead of a picker of every namesake, and a method that crate does not export (`pub(crate)` or private) says no definition where `d` jumped to it through a `use` of the type (#1469)
- `d` on a Go type declared inside a function or a block lands on that local type, not on a package-level type of the same name, and `d` on the parameter of a Java lambda after `return` lands on the parameter, not on a field of its name (#1470)
- `d` jumps straight to the one name in scope where it used to offer a picker with an out-of-scope namesake: a Go type switch's `n := o.(type)` over an outer `n`, a Python `case [value]:` capture over an earlier `value`, a Python module-level class or function over one defined inside another function, and a Ruby or Kotlin top-level function called from another top-level function over a class member of its name (#1470)
- `d` on a bare Kotlin call lands on the function of the file's own package when a namesake sits in a package the file does not import, and `d` on a call to a Scala `def` declared inside a method lands on that local `def`, not on an object member of its name, which it used to jump to or offer (#1470)
- `d` on a call to a Kotlin `fun` declared inside a function, made from that function's own body (a recursive call) or on the same line as its declaration, lands on that local `fun`, not on a class or object member of its name, which it used to jump to (#1470)
- `d` on a Go type declared in a grouped `type ( … )` inside a function lands on that local type, not on a package-level type of the same name (#1470)
- `d` on the name of a Go type declared inside a function lands on that declaration, and `d` on a field of such a local struct, in its keyed literal (`Damper{Draft: 2}`) or through a variable of it (`d.Draft`), lands on the local struct's field, not on the field of a package-level type of the same name (#1470)
- `d` on a key of a keyed literal of a Go type declared inside a function over another struct (`type Opts Config` or `type Opts = Config`, then `Opts{Name: "x"}`) lands on the field of that struct, where it used to offer every `Name` field by name (#1470)
- `d` on a field name in a Go anonymous struct, written on one line (`[]struct{ Flue Flue }{}`), over several lines or nested as a field's type (`Grate struct {` / `Flue Flue`), says "no definition" instead of jumping to a type of the same name (#1470)
- `d` on a recursive call inside a Kotlin or Scala function declared inside another, when written on one line before its `;` or marked `tailrec` / `@tailrec`, lands on that local function, not on a class or object member of its name, which it used to jump to (#1470)
- `d` on a field name of a Go struct declared in a grouped `type ( … )` (`type ( Kiln struct { Flue Flue } )`) offers the other fields of that name, as on a field of `type Kiln struct`, instead of jumping to a type of the same name (#1470)
- `d` on a member called on what a generic base returns as its type parameter (`shelf.first().fill()` where `class Shelf extends Rack<Cup>` and `first()` returns `T`), in Java, Kotlin and C#, lands on `Cup`'s member instead of a picker of every namesake, a level further down too (`class Tall extends Shelf`), and in Java and C# from a bare call inside the subclass (`first().fill()`); a base written without arguments, an argument that is the subclass's own type parameter, or a method's own type parameter still open the picker (#1481)
- `d` on the same shape in TypeScript (`class Shelf extends Rack<Cup>`, also through `this.first()` and a field typed `T`) and Go (a struct embedding `Box[Cup]`, then `s.First().Fill()`, also through an embedded `*Shelf` and a `*Cup` argument) lands on `Cup`'s member; a base without arguments, the subclass's own type parameter and a method's own `<T>` still open the picker (#1481)
- `d` on the same shape in Swift (`class Shelf: Rack<Cup>`, then `shelf.first().fill()`, also through `self.first()`, a bare `first()` inside the subclass and `class Tall: Shelf`) lands on `Cup`'s member; a base without arguments, the subclass's own type parameter and a method's own `<T>` still open the picker (#1481)
- `d` on the same Swift shape through a method or a property declared in an `extension` of the base, or a stored property typed `T` (`shelf.load.fill()`), lands on `Cup`'s member; a property typed with a type parameter in an `extension` of a generic type no longer jumps to a project class that happens to share the parameter's name (#1481)
- `d` on a member of what a TypeScript method returns as a type parameter (`lid(): T` in `class Dish<T>`, or a method's own `<T>`) no longer jumps to a project class that happens to be named `T`; it opens the picker of every namesake (#1481)
- `d` on a member of what a bare call inside a Kotlin class's own function returns (`first().fill()` in `class Shelf : Rack<Cup>`, or any member function of the class or its bases) lands on the returned type's member; inside a lambda (`apply`, `with`, `run`), an extension function, an `object :` expression, a companion object, or beside a local function of that name it still opens the picker (#1481)
- `d` on a property written through a typed receiver (`b.size = new Cog()`, `this.size = …`) lands on its `set size` in TypeScript and JavaScript instead of on `get size`, and in Python on its `@size.setter`; a read (`b.size`, `b.size.next()`, `if b.size:`, `{ size: b.size }`) of a Python `@property` with a setter, or of a TypeScript `get`/`set` pair written over several lines or decorated, lands on the getter instead of a picker of the two; `+=`, `del`, `++` and destructuring keep the picker (#1482)
- `d` on the member after a property lands on that member instead of a picker of every namesake when the property's type is written: a Dart getter with a setter beside it (`b.size.next()`, bare `size.next()` inside the class), a one-line Kotlin `val size: Cog get() = inner`, and a JavaScript getter typed by JSDoc `@type {Cog}` or `@returns {Cog}`; `d` on `field` inside a Kotlin property's `get()` or `set()` lands on that property (#1483)
- `d` in Dart on a member of a local bound to a getter or field read (`final s = w.slack; s.click()`) lands on the member of the getter's declared type instead of offering every namesake; an untyped getter keeps the picker (#1483)
- `d` on a method of a name bound by unpacking a call whose return type is written (Python `first, second = serve_two()` with `-> tuple[Platter, Saucepan]`, a TypeScript `const [plate, pan] = servePair()` with `: [Platter, Saucepan]`, Go's later results `_, pan := servePair()` with `(*Platter, *Saucepan)`), a Python `near, far = Platter(), Saucepan()` or a TypeScript `const [a, b]: [Platter, Saucepan]`, lands on the method of that position's type instead of a picker of every namesake (#1484)
- `d` on a method of a name taken out of an object whose type is a one-line `interface Kit { cup: Cup; mug: Mug }` or `type Kit = { … }` (a TypeScript `const { cup, mug } = makeKit()`, a parameter `({ cup, mug }: Kit)`, or `kit.mug`) lands on the method of that field's type instead of a picker of every namesake (#1484)
- `d` on a method of a name a Rust `let` takes out of a struct (`let Kit { crock, wok } = kit;`, `let Kit { wok: w, .. } = kit;`, `let Rack(front, back) = rack;`) lands on the method of that field's type instead of a picker of every namesake (#1484)
- `d` on a method of a name a Swift `let (crock, wok) = servePair()` or a C# `var (crock, wok) = ServePair()` takes out of a call whose tuple return is written (`-> (Crock, Wok)`, `(Crock, Wok)`), or a C# `var (crock, wok) = new Hamper()` over its one `Deconstruct(out Crock crock, out Wok wok)`, lands on the method of that position's type instead of a picker of every namesake (#1484)
- `d` on a method of a name a Scala `val (crock, wok) = servePair()` takes out of a call whose tuple return is written (`def servePair(): (Crock, Wok)`) lands on the method of that position's type instead of a picker of every namesake (#1484)
- `d` on a method of a name a Kotlin `val (crock, wok) = servePair()` takes out of a call of a top-level `fun` whose return is a `Pair<Crock, Wok>`, a `Triple<…>` or a project data class lands on the method of that position's type instead of a picker of every namesake (#1484)
- `d` on a method of a name a Scala case-class pattern binds (`val Kit(crock, wok) = serveKit()`, `case Kit(crock, wok) =>` over `case class Kit(crock: Crock, wok: Wok)`) lands on the method of that field's type instead of a picker of every namesake (#1484)
- `d` on a method of a name a Kotlin `val (crock, wok) = Crock() to Wok()` or a `kits.forEach { (crock, wok) -> … }` over a written list of a data class takes out lands on the method of that position's type, and a `val (crock) = serveNested()` over a `Pair<Crock, List<Wok>>` types its plain positions, instead of a picker of every namesake (#1484)
- `d` on a method of a name a TypeScript parameter takes out of an object whose type is imported from another file (`function f({ cup, mug }: Kit)` with `import { Kit } from "./kit"`) lands on the method of that field's type instead of a picker of every namesake: the type's name after the pattern no longer counts as one of the names it binds (#1484)
- `d` on a method of a name a Swift `let (crock, wok): (Crock, Wok) = …` binds under a written tuple annotation, or a `let (crock, wok) = (Crock(), Wok())` takes out of a tuple of values, and on `t.wok.stew()` after `let t = serveNamed()` with `-> (crock: Crock, wok: Wok)`, lands on the method of that position's or label's type instead of a picker of every namesake (#1484)
- `d` on a method of a name a C# `(var cup, var mug) = Pair()` takes out of a call whose tuple return is written (`static (Cup, Mug) Pair()`), and on `t.mug.Fill()` after `var t = Named()` with `static (Cup cup, Mug mug) Named()`, lands on the method of that position's or that element's type instead of a picker of every namesake (#1484)
- `d` in Rust on a method of a name a parameter takes out of a struct (`fn c(Kit { cup, mug }: Kit)`), a tuple pattern under a written annotation (`let (a, b): (Cup, Mug) = pair();`), a tuple of unit structs (`let (p, q) = (Cup, Mug);`) or a tuple pattern with `..` (`let (.., z) = triple();`) binds lands on the method of that field's or position's type instead of a picker of every namesake (#1484)
- `d` on a method of a name a Scala pattern binds lands on its type in more shapes: `val Kit(c, d) = kit()` and `case Kit(g, h) =>` over a `case class Kit` declared in another file, `val (e, f) = (new Cup, new Mug)`, `pair() match { case (c, w) => … }` (also on one line), `val (a, b) = Obj.pair()` on an object, a `def pair():` whose tuple return is written on the next line, and a local `def pair() = (new Cup, new Mug)` that shadows a member (#1484)
- `d` on a method of a class whose whole body sits on one line (`class Cup { fill(): void {} }`, `impl Cup { fn fill(&self) {} }`, `class Cup; def fill; end; end`) finds that method in TypeScript, JavaScript, Rust, Swift, C#, PHP, Dart and Ruby, instead of jumping to another class's namesake (#1486)
- `d` on a method of a Swift top-level `let` / `var` in `main.swift` (`let b = Bowl()`, then `b.rinse()`) lands on that type's method, as it does for a function's local, and in Rust on a method of a unit struct bound by its path (`let b = crate::bowl::Bowl;`, `self::Bowl`, `super::…`, or `bowl::Bowl` through a `mod bowl;` of the same file) lands on that struct's method instead of a picker of every namesake (#1487)
- `d` on a member called on a Java lambda's parameter over a field declared `List<Cup>` (`cups.forEach(c -> c.fill())`, `this.cups.forEach(…)`, `cups.stream().map(…)`) lands on `Cup`'s member, as it did over a parameter or a local, also in a two-parameter comparator (`cups.sort((x, y) -> x.size() - y.size())`); a raw `List` still opens the picker, and a field `c` of another type never answers for the lambda's own `c` (#1488)
- `d` on a member called on a TypeScript callback's parameter over an array whose element type is written (`const cups: Cup[]`, `Array<Cup>`): `cups.map(c => c.slosh())`, `forEach(function (c) {…})`, `filter`, `find`, `some`, `every`, and both parameters of `sort((a, b) => …)` land on `Cup`'s member, also when an outer `c` of another type is in scope (#1488)
- `d` on a member called on a Python lambda's parameter over a `list[Cup]`: `map(lambda c: …, cups)`, `filter`, `sorted(cups, key=lambda c: …)`, `max` / `min` and `cups.sort(key=…)`, and a lambda assigned to a `Callable[[Cup], bool]`, lands on `Cup`'s member, also when an outer `c` holds another type (#1488)
- `d` on a member called on a TypeScript arrow's untyped parameter passed to a function of the same file that declares it (`function each(f: (c: Cup) => void)`, then `each(c => c.slosh())`) lands on `Cup`'s member, also inside a function body; a method of an object (`pots.each(c => …)`), a generic callee, a callee passed around or shadowed by a parameter, and an arrow whose body declares the name again keep the picker (#1488)
- `d` on a member called on a Dart closure's untyped parameter over a list whose element type is written (`List<Cup> cups`, a field `final List<Cup> cups`): `cups.forEach((c) => c.fill())`, `map`, `where`, `any`, `firstWhere`, and both parameters of `sort((a, b) => …)` / `reduce` land on `Cup`'s member, also when an outer `c` holds another type; a raw `List` keeps the picker (#1488)
- `d` on a member called on a Go function literal's typed parameter (`each(cups, func(c *Cup) { c.Fill() })`) lands on `Cup.Fill` when an outer `c` of another type is in scope on the lines above (#1488)
- `d` on a member called on a C# lambda's parameter in `cups.Sort((a, b) => a.Size() - b.Size())` over a `List<Cup>` lands on `Cup`'s member for both parameters, and so does `Action<Cup> f = c => c.Fill();` written after a `{` or a `;` on the same line; a pair in another call (`Select((c, i) => …)`) keeps the picker (#1488)
- `d` on a member called on a Dart closure's untyped parameter passed to a top-level function of the same file that declares it (`void each(void Function(Cup) f)`, then `each((c) => c.fill())`) lands on `Cup`'s member; a call inside a class, a callee shadowed by a parameter or a local function keep the picker (#1488)
- `d` in a Swift method written on one line (`func pour() { _ = cup.fill() }`, `cups.forEach { $0.fill() }`) types a property of the enclosing type again: every other property's declaration above it was read as a local that might rebind the name, so each such cursor opened the picker (#1488)
- `d` on a Swift name bound earlier on the same line, by a parameter of a method written on one line (`func pour(cup: Mug) { _ = cup }`) or a `guard let` before a `;` (`guard let cup = … else { return }; _ = cup`), lands on that line instead of a property of the same name (#1488)
- `d` on a member called on a Kotlin lambda's parameter passed as the trailing lambda of a method of the same class that declares its type (`fun each(f: (Cup) -> Unit)`, then `each { it.fill() }` or `each { c -> c.fill() }`) lands on `Cup`'s member; a generic callee, a callee shadowed by a parameter, a local function or an inner class's method of the same name, and a lambda nested in another keep the picker (#1488)
- `d` on a Kotlin lambda's parameter that the lambda's body declares again (`cups.forEach { c -> val c = Mug(); c.fill() }`) no longer lands on the collection's element type (#1488)
- `d` on a member called on a C# lambda's parameter passed to a method of the enclosing class that takes a single `Action<Cup>` or `Func<Cup, …>` (`void Each(Action<Cup> f)`, then `Each(c => c.Fill())` or `Each(c =>` with a block on the next lines) lands on `Cup`'s member; overloads, a generic method, a second parameter, a callee shadowed by a parameter or a local function, and a nested class's call to the outer method keep the picker (#1488)
- `d` on a member called on a Swift closure's named parameter over an array whose element type is written (`cups.forEach { c in … }`, `map`, `filter`, `first`, `(c) in`, both parameters of `sorted { a, b in … }`), on one line or over several, lands on `Cup`'s member; a closure whose body names the parameter again before the cursor, or nests another closure, keeps the picker; a parameter in parentheses passed to a method declaring `(Cup) -> Void` (`each { (c) in … }`) lands on `Cup`'s member too (#1488)
- `d` on a member called on Swift's `$1` in a comparator over an array whose element type is written (`cups.sorted { $0.size() < $1.size() }`, `sort`, `min` / `max`, with or without `(by:`) lands on `Cup`'s member for both `$0` and `$1`; `$1` in any other closure (`reduce`, `map`) keeps the picker (#1488)
- `d` on a member called on either parameter of a Kotlin comparator lambda over a collection whose element type is written (`cups.sortedWith { a, b -> a.size() - b.size() }`, `sortWith`, `maxWith`, `minWith`) lands on `Cup`'s member; two parameters on any other call (`byName.forEach { k, v -> … }`) and a parameter the body declares again keep the picker (#1488)
- `d` on a member called on a Swift closure's parameter whose type is written, on one line (`cups.map { (c: Cup) in c.fill() }`, `each { (c: Cup) in … }`, `pair { (a: Mug, c: Cup) in … }`, `(c: Cup) -> Bool in`), lands on that type's member, as it already did over several lines; a body that names the parameter again or opens another closure before the cursor keeps the picker (#1488)
- `d` on a member called on a Swift closure's parameter in a one-line trailing closure passed to a method of the enclosing type (`func each(_ f: (Cup) -> Void)`, then `each { x in _ = x.fill() }`) lands on `Cup`'s member, as it did over several lines; a body that declares the name again keeps the picker (#1488)
- `d` on a member called on a Rust closure's parameter passed to a function that declares its input (`fn each(f: impl Fn(&Cup))`, then `each(|x| { x.fill(); })`), or to `max_by_key` over a `Vec<Cup>`, lands on `Cup`'s member instead of a picker of every namesake (#1488)
- `d` on a member called on a Swift closure's parameter in a trailing closure passed to a top-level function (`func each(_ f: (Cup) -> Void)`, then `each { x in _ = x.fill() }` in a top-level function, on one line or over several) lands on `Cup`'s member instead of a picker (#1488)
- `d` on a member of a Python list comprehension variable (`[x.fill() for x in cups]`, `cups: List[Cup]`) lands on the element type's member instead of a picker of every namesake (#1488)
- `d` on a member called on a Swift closure's parameter in a trailing closure passed to a top-level function (`func each(_ f: (Cup) -> Void)`, then `each { x in _ = x.fill() }`) from a method of a type declared as a plain `class Mug {` or `struct Mug {`, whose extensions are all written `extension Mug {`, lands on `Cup`'s member instead of a picker; a base class, a protocol, generics, an outer type, an extension through another name and a parameter named `each` keep the picker (#1488)
- `d` on a static method called through its class (`Cup.make()` in Java, C#, TypeScript, a Kotlin companion object's `fun`) lands on the static one when the class also has an instance method of that name, and in Java and Kotlin a chain past such a call (`Cup.make().fill()`) follows the type both overloads return (#1489)
- `d` in Java follows a chain through a nested class and a static field (`Cup.Size.LARGE.grow()`, `Cup.SHARED.fill()`) and through a package-qualified class (`statics.Cup.make()`), where it opened a picker of every namesake (#1489)
- `d` in Swift follows a chain through a static property (`Cup.shared.fill()`) and through a case of a nested enum (`Cup.Size.large.grow()`), where it opened a picker of every namesake (#1489)
- `d` follows a chain through a Kotlin nested enum's case (`Cup.Size.LARGE.grow()`) or a `val` of a companion object or an `object` (`Cup.shared.fill()`), through a Scala companion object's member (`Cup.make().fill()`, `Cup.shared.fill()`), through a Dart factory or named constructor (`Cup.forge().fill()`) and through a Ruby class method that returns `new` (`Cup.make.fill`), and `Cup::make` in Ruby lands on `def self.make`, where each opened a picker of every namesake (#1489)
- `d` in Ruby on `Helpers.fmt` lands on a `def fmt` that `module_function :fmt` names below it, where it said "no definition" (#1489)
- `d` follows a C# chain through a static property (`Cup.Shared.Fill()`) and a TypeScript chain past a static method called through its class (`Cup.make().fill()`), even with an instance namesake, and `Self::MAX` in Rust lands on the associated const, where each opened a picker of every namesake (#1489)
- `d` in TypeScript on a method called on an instance (`c.make(2)` with `c: Cup`) lands on the instance method when the class also has a static one of that name, where it opened a picker of both (#1489)
- `d` in C# follows a chain through a nested class and its static field (`Cup.Size.Large.Grow()`), where it opened a picker of every namesake (#1489)
- `d` on a case of a Swift nested enum written on one line (`enum Size { case large }` in `Cup` and in `Mug`, then `Cup.Size.large`) lands on that type's case, where it said "no definition" (#1489)
- `d` in Rust on `Cup::new()`, `Cup::MAX`, `cup::Cup::new()` or an alias `Beaker::new()`, where `Cup` is imported through a module the file declares (`mod cup;` then `use cup::Cup;`), lands on that type's own `new` or `MAX` instead of a picker of every namesake (#1489)
- `d` on a static method called through a TypeScript import alias of its class (`Beaker.make()` with `import { Cup as Beaker } from "./cup"`) lands on the static one when the class also has an instance method of that name, where it opened a picker of both (#1489)
- `d` on a member of a value checked by `instanceof` (TypeScript, JavaScript) or `isinstance` (Python) lands on the checked type's member inside the check and after an early return on its negation, no longer on the declared base's, when the checked class derives from the declared type (or the declared type is unknown); a check it cannot read, a class outside the project or an unrelated one, and a value assigned again after the check keep the declared type's answer (#1493)
- `d` also narrows on a condition wrapped over several lines, after `if (v instanceof T) {…} else { return; }` / `if isinstance(v, T): … else: return`, and on a checked `this.x` / `self.x` attribute (#1493)
- The narrowing also ends when the value is assigned again later in a loop around the cursor, through destructuring (`[c] = xs`, `({ c } = o)`, `c, *rest = xs`), or, for `this.x` / `self.x`, after a call of another method of `this` / `self` (#1493)
- `d` on a member after a cast lands on the cast's type: Java `((Cup) v).fill()` with a one-letter or twice-cast value, C# `((Cup)v).Fill()`, `(v as Cup).Fill()` and `(v as Cup)?.Fill()`; Kotlin `if (x !is Cup) return` types `x` as `Cup` below it, and a Java or Kotlin name checked or cast in another method, or in a Kotlin `if (x is T) { … }` / `when (x) { … }` block that closed above, keeps its declared type (#1494)
- `d` after more casts and checks lands on the written type: C# `g.Fill()` after `if (v is not Cup g) return;`, Java `x.size()` after a closed `if (x instanceof Cup) { … }` (the declared type), Kotlin `val z = (x as? Cup) ?: return`, Scala `v.asInstanceOf[Cup].fill()` and `val k = v.asInstanceOf[Cup]`, Dart `(v as Cup).fill()`, `(v as Cup?)?.fill()` and `final k = v as Cup;` (#1494)
- `d` in a Swift `switch` arm `case let e as Cup:` lands on `Cup`'s member for `e.fill()` (#1494)
- `d` on a Dart local or parameter checked with `is` lands on the checked type's member where Dart promotes it: inside `if (v is Cup) { … }` and below `if (v is! Cup) return;`, also when the exit is a wrapped `throw` (which jumped to the declared type before); a check of a type outside the declared one or an enclosing check, a value assigned again, or an `else` branch keep the declared type or the picker (#1494)
- `d` in Rust on a member of a name an `if let`, a `match` arm or a `let … else` takes out of a place declared `Option<Cup>` or `Result<Cup, _>` (`if let Some(c) = &n`, `match &n { Some(d) => … }`, `let Ok(f) = &r else { return };`) lands on `Cup`'s member instead of a picker of every namesake (#1494)
- `d` on a Kotlin member after `val y = x ?: return` lands on the member of `x`'s declared type instead of a picker (#1494)
- `d` in a Swift `switch` arm `case let (e, f) as (Cup, Mug):` lands on `Cup`'s member for `e.fill()` and `Mug`'s for `f.size()` instead of a picker of every namesake (#1494)
- `d` on a member of a name a Dart `switch` case binds (`case Cup c: c.fill(); case Mug c: c.size();`, on one line or over several) lands on that arm's type, and inside the first branch of `x is Cup ? x.size() : 0` on `Cup`'s member, instead of a picker of every namesake; a case with a `when` guard, the `else` branch, a `||` or `&&` before the check, and `!(x is Cup)` keep today's answer (#1494)
- `d` on a member after a TypeScript angle-bracket cast in a `.ts` file lands on the cast's type: `(<Cup>v).fill()` and `const j = <Cup>v; j.fill()`, where it opened a picker of every namesake (#1494)
- `d` on a TypeScript member in the `else` of `if (x instanceof Cup) { … }`, `x` declared `Cup | Mug`, lands on `Mug`'s member instead of a picker of every namesake (#1494)
- `d` in Rust on a member after `downcast_ref::<Cup>()` or `downcast_mut::<Cup>()` on a value declared `&dyn Any` (`if let Some(c) = v.downcast_ref::<Cup>() { c.fill(); }`, `v.downcast_ref::<Cup>().unwrap().size()`) lands on `Cup`'s member instead of a picker of every namesake (#1494)
- `d` on a member of a Python name bound by `case Cup() as c:` or `y = cast(Cup, x)`, and after a later `y = m`, lands on the narrowed or reassigned type's member instead of a picker of every namesake (#1494)
- `d` on a method of a name a Scala `case Some(e) =>` arm binds in `n match { … }`, `n` declared `Option[Cup]`, lands on `Cup`'s method instead of a picker of every namesake (#1494)
- `d` on a member of a Rust parameter typed through a module the file declares (`k: other::Mug`), or of a plain Scala class parameter (`class Use(m: Mug)`), jumps to the type's member instead of opening a picker (#1495)
- `d` in Rust on a method a blanket impl gives (`impl<T: Wash> Rinse for T`) jumps to the impl's method, as rust-analyzer does, not to the trait's declaration, when the project implements the bound for the receiver's type (#1497)
- `d` in TypeScript on a member read through a variable whose type is written (`const lid: Lid = { size: 1 }; lid.size`) jumps to the type's member, as tsserver does, not to the object literal's key (#1498)
- `d` on a Kotlin, Scala, Swift, C# or Rust extension declared in two packages, modules or namespaces lands on the one the file imports instead of offering both (#1499)
- `d` on a member of a Dart `extension … on T`, a Scala 2 `implicit class C(x: T)` or a TypeScript `declare module` augmentation lands on the extension of the receiver's type (or of a type it extends or mixes in) instead of offering every namesake, and a class's own method in a file that augments it lands on the class (#1499)
- `d` on a member of an unnamed Dart `extension on T` (in the same library) or of an extension on a generic type (`extension X<T> on Box<T>`) lands on it instead of offering every namesake, and a Dart parameter after a generic one (`Box<int> box, Jar<String> jar`) is no longer read as the first one's type (#1499)
- `d` on a Kotlin member reached through a call of a project top-level `fun` with one declaration and a written return type (`pot().burnish()`, `val k = serveKit(); k.wok.stew()`, `fun pot(): pkg.Cauldron`), in a top-level function's body, lands on the member of that type instead of offering every namesake (#1499)
- `d` on a member of a Scala 2 generic implicit class (`implicit class C[A](x: Box[A])`) on a value written `Box[Int]` lands on that class's member instead of offering every namesake, and a member of a project generic class on such a value lands on the class (#1499)
- `d` on a member of a TypeScript array (`xs.last()` with `xs: number[]` or `Array<T>`) that the project adds to `Array` in a `declare global { interface Array<T> { … } }` lands on that declaration instead of offering a project class's method of the same name too (#1499)
- `d` on a Kotlin member reached through a call of a project top-level `fun` inside a standard-library lambda that has no receiver (`xs.forEach { pot().burnish() }`, also `map`, `filter`, `let`, `also`, `repeat` and others) lands on the member of that type instead of offering every namesake (#1499)
- `d` on a member through `this` or a self alias lands on the right object: in Scala `self.count` under `class Outer { self =>` goes to `Outer`'s `count` from inside a nested class that declares its own; in TypeScript and JavaScript `this.size` in a method of an object literal (`const box = { size: 3, grow() { return this.size; } }`) goes to the literal's key instead of a class field of the same name; in C# `anon.count` after `var anon = new { count = 5 };` goes to the initializer; in Java and Kotlin `this.count` inside an anonymous class (`new Runnable() { int count; … }`, `object : Runnable { var count = 0 … }`) goes to its own field instead of a picker that lacks it (#1501)
- `d` on `this.size` in a method of an object literal that has no key `size` (`const box = { grow() { return this.size; } }` inside `class Shelf { size = 0; … }`) opens a picker instead of jumping to the class's field: there `this` is the literal (#1501)
- `d` on a member through a Scala alias of an outer class (`class Crate { outer =>`, then `outer.pry()` in a nested class) or through `Crate.this` lands on the outer class's member instead of opening a picker, and `d` through a Go struct declared on one line (`type Plain struct{ Base }`) reaches the embedded type's fields and methods (#1502)
- `d` in PHP on `$self->tick()` after `$self = $this;` (also inside a closure that captures it with `use ($self)`) lands on the class's own `tick`, and `$this->tick()` inside `new class { … }` lands on the anonymous class's member, or on the class it extends, instead of opening a picker (#1502)
- `d` in Ruby on `me.tick` after `me = self` in an instance method, also inside a block, lands on the class's own `tick` instead of opening a picker (#1502)
- `d` on a member through a Kotlin `this@sync` in an extension declared inside an interface or class (`suspend fun Syncable.sync() = this@sync.syncWith(…)`) lands on the receiver's member, and in Java `this.tick()` inside an anonymous `new Base() { … }` that does not declare `tick` lands on `Base.tick`, instead of a picker (#1502)
- `d` on a member through `outer = self` from a Python class nested in a method lands on the outer class's member instead of a picker (#1502)
- `d` on a member through a Scala self type (`trait Shelf { me: Outer =>`, then `me.tick()`) lands on `Outer.tick` when the trait does not declare `tick` itself, instead of a picker (#1502)
- Ctrl+C and Ctrl+X on a Mac reach the system clipboard in terminals that ignore the OSC 52 escape, such as iTerm2 with its default settings, where Cmd+V elsewhere pasted the old clipboard: on a local session merl also hands the text to `pbcopy`; over SSH, OSC 52 stays the only path (#1506)
- `--review` no longer exits with a panic when `Ctrl+Z` undoes a note, or `a` adds a second one, on a line shorter than the column the cursor was in, an empty line above all (#1507)
- `d` in C# on a member of a `using` alias (`using Pot = Statics.Samovar;` then `Pot.Boil()`) lands on the aliased type's member, where it jumped to a private nested class of the same name inside an unrelated type (#1512)
- In Java and Kotlin, a local or a field named like a class in one file no longer turns `d` on that class's members in other files into a picker (#1514)
- In Java, `d` on a member reached through a field named like a class inside an anonymous subclass whose base declares that field (`new Dresser() { … Tureen.make().quaff() … }`) lands on the member of the field's type instead of a picker (#1514)
- In Java, `d` on a method called on a parameter whose written type is a class that an inherited field shares its name with (`void param(Tagine Tagine) { Tagine.simmer(); }`, `Consumer<Tagine> f = Tagine -> Tagine.simmer();` in a subclass of a class declaring `Cassole Tagine`) lands on the class's method instead of a picker (#1514)
- `d` on a method called on a local, a parameter or a field named exactly like a project class (Java `Pot Kettle; Kettle.boil()`, Kotlin `val Kettle = Pot(); Kettle.boil()`) lands on the method of the variable's type (`Pot.boil`) instead of the class's namesake or a picker, and in Rust a `let` or a parameter named like a struct with named fields (`let Kettle = Pot::make(); Kettle.boil()`) is the variable it is, so `d` on it lands on the `let` and its methods on `Pot`'s (#1515)
- In Java, `d` on a method called on a field inherited from a base class in another file, named like a project class (`Gravy.drizzle()` in a subclass of a class declaring `Boat Gravy`), lands on the method of the field's type (`Boat.drizzle`) instead of the class's namesake (#1515)
- In Rust, `d` on a `let` or a parameter named like a struct with named fields declared in another file (`let Kettle = Pot::make(); Kettle.boil()` beside `use kettle::Kettle;`) lands on the `let`, and its methods on `Pot`'s, where it jumped to the struct or opened a picker of both `boil` (#1515)
- In Java, `d` on a method called on a field inherited from a base class and named like a project class lands on the method of the field's type also in a file that checks the name with `instanceof` (`if (Tagine instanceof Cassole) { Tagine.simmer(); }` lands on `Cassole.simmer`, not the class `Tagine`'s) (#1515)
- In Java, `d` on a method called on the parameter of a lambda assigned to a local whose type is written (`Consumer<Pot> f = Kettle -> Kettle.boil();`, also `Function`, `Predicate`, `UnaryOperator`) lands on the method of that type instead of a picker (#1515)
- In Kotlin, `d` on a member reached through a property named like a class inside a receiver scope of the property's owner (`pour.apply { Saucer.make().splash() }`, `with(pour) { … }`, `pour.run { … }`, `pour.runCatching { … }`, `fun Trivet.dribble()`, `fun <T : Credenza> T.decanted()`) lands on the member of the property's type instead of a picker (#1515)
- In Kotlin, `d` on a member reached through a property named like a class also lands on the member of the property's type when the property is inherited by the class the cursor is in (`class Beaker : Bombard() { … Rhyton.make().gurgle() }`, also through a `typealias` or an `import … as`) or belongs to the receiver of a lambda passed to a project function declared with a receiver function type (`fun infuse(block: Settle.() -> Unit)`, `fun <T> T.tap(block: T.() -> Unit)`), and inside a companion object or a nested class of the property's owner, which cannot see it, `d` follows the class (`Saucer.make().splash()` lands on `Saucer.splash`) instead of a picker (#1515)
- `d` on a member of a Kotlin or Scala local, parameter or class parameter (`ladle.stir()` inside `class Stirrer(ladle: File)`) no longer jumps to a top-level function of the same name, such as `fun stir()` in a Kotlin package `ladle`, which a value cannot call (#1520)
- Kotlin: `d` after a call on an instance no longer types the call through a `companion object`
  function of the same name; `Bucksaw().hoist().whittle()` reaches the inherited `hoist`, while
  `Bucksaw.hoist()` still goes to the companion's (#1522).
- `d` in Swift on a word inside a string literal (`"c.dunk()"`, a `"""` block, a raw `#"…"#` string) no longer jumps through the type of the name before the dot: it answers as on any word in a string; inside an interpolation (`"\(c.dunk())"`, `#"\#(c.dunk())"#`) it still reads code (#1525)
- `d` in Python, TypeScript and JavaScript, Java, Kotlin, Groovy, Scala, C#, Go and Dart on a word inside a string literal (`"t.rate()"`, a text block, a raw or verbatim string, a template literal's text) no longer jumps through the type of the name before the dot: it answers as on any word in a string; inside an interpolation (`f"{t.rate()}"`, `` `${t.rate()}` ``, `$"{t.Rate()}"`, `'${t.describe()}'`, `s"${t.rate()}"`) it still reads code (#1526)
- `d` in Python on a word of a string that is a whole dotted path, as `@patch("pkg.mod.Class.method")` writes one, jumps again to the declaration that path names; a path that names nothing in the project (a Django `"app.Model"`) answers as before (#1526)
- `d` on a member of a parameter, written on the closing line of a wrapped parameter list (`): TopicDao = database.topicDao()` in Kotlin, `): number => s.blot()` in TypeScript, `) => s.Blot();` in C#) or after a text block that closes at the function's own indent (`""" + s.blot()` in Kotlin and Scala), jumps through the parameter's type instead of listing every member of that name (#1528)
- `d` on a property set in an object initializer inside a C# interpolation hole jumps to the property, not to a local of the same name, when the hole is in a `$$"""` raw string or follows a verbatim `@""""` string on its line (#1530)
- `d` on a named-argument label inside a Julia string interpolation lands on the parameter also when a character literal (`'"'`) or a `#= … =#` comment comes before the string on its line, where the hole was not read as code (#1530)
- `d` in PHP on a name in a string's text that only looks like code says "no definition" instead of jumping to a namesake: a `->name` that no `$variable` leads (`"<?php echo \$__env->make(); ?>"`, `"<?php if (auth()->guard()) ?>"`) or that follows an index (`"Row $list[0]->lid"`, which PHP prints as text), and a quoted word in `<?= … ?>` inside an HTML attribute (#1530)
- `d` in C++ on a member written inside a raw string that spans lines (`R"x(` … `s.blot()` … `)x"`) answers by name, as in a plain string, instead of jumping through `s`'s type as if the string were code (#1531)
- A save that fails, on a full disk for one, no longer leaves the file empty on disk: merl first writes the new text to a file beside it and touches the file itself only once that whole write went through, so on a full disk the file keeps its old text and `save failed` says why, without a `changed on disk` that would offer to reload the empty file. The file is still written in place, so its links, permissions, owner, Finder tags and creation date stay; review notes are saved the same way (#1532)
- Inside a git repository merl reads ignore rules as git does: a `.gitignore` in a folder above the repository (such as a `*` in `~/.gitignore` for dotfiles kept in git) no longer hides the project's own files from the tree, `s`, `d` and `o` (#1533)
- merl started with something other than a terminal on stdin (`rg -l foo | xargs merl`, `merl FILE < /dev/null`) opens as usual instead of spinning on a blank screen that no key leaves (#1534)
- `d` on a method call no longer stands still for seconds in a large Rust workspace: listing the files of a crate took time that grew with the square of the project's files (#1535)
- `d` on a method of a local bound to a literal or to a standard-library constructor (`out.append` after `var out = [Int]()`, `text.includes` after `const text = "a,b"`, `out.add` after `val out = mutableListOf<Int>()`) in Swift, TypeScript, JavaScript, Kotlin, C# and Dart says "no definition" instead of jumping to the project's only method of that name; a project extension of that name still answers (#1536)
- `d` in TypeScript and JavaScript on the name of a function expression (`return async function loader(…)`, `.map(function mapper(n) …)`) offers the project's namesakes as a declaration's own name does, instead of jumping to an unrelated object key of that name (#1536)
- `d` in Rust on a name bound earlier on the same line, by a match arm (`Ok(entry) => push(entry)`), a closure (`|rel| r.file(rel)`) or a one-line `if let`, lands on that binding instead of an outer variable of the same name a few lines up (#1537)
- `d` on a field reached through a field of a Go struct that is itself a struct (`cfg.Server.Host` over `Server struct { Host string }`) lands on that nested field, where it used to jump to a field of another struct, into a dependency, offer a picker or say "no definition" (#1538)
- `f` inside a TypeScript method whose return type has a comma in its generics (`Record<string, T>`, `Promise<Map<K, V>>`) folds that method, not the whole class (#1539)
- `f` on the declaration or a parameter line of a method whose parameters wrap and whose `{` ends the last of them folds that method in Java, C#, Kotlin, Swift, Rust and Solidity, where it folded the whole class or said `nothing to fold` (#1540)
- `d` in C# on a project type inside a generic call after `select`, `where`, `orderby`, `when`, `do`, `?` or `>`, in a conversion operator, or in a type that ends a wrapped declaration jumps to the type again instead of calling it a local type parameter (#1541)
- A review (`merl -r` / `--review`) no longer rewrites the reviewed worktree's git index when a tracked file is touched but its content is unchanged, so an agent's `git add` or `git commit` there no longer fails now and then on `index.lock` (#1542)
- In `--review`, a note stays on the line you wrote it on: two notes of the same text on two alike lines (`return err`) no longer fall under one of them, and a note whose line only moved, because the agent added an import above it or changed other lines around it, stays live on that line instead of jumping to an alike line nearby. A note whose own line the agent changed or deleted sits dim with `(changed)` under the deleted copy of that line, above the code that replaced it; when merl cannot tell which deleted line was the noted one, the note waits above the file as `line N, changed`, the same with merl open and after a reopen (#1543)
- `d` in Rust on `Send`, `Sync` or `Unpin` lands on the `auto trait` in `core`, and `Sync`, `Copy` and `Sized` no longer offer the runtime stubs of `rtstartup` beside it (#1544)
- `d` in Python on a method of a builtin type (`url.startswith`, `seen.issubset`) on a value of unknown type says `builtin, no source` instead of jumping to the one standard-library class that has a method of that name, such as `UserString.startswith` (#1545)
- `d` in TypeScript on a name bound by `import * as Box from './box'` (`<Box.Part />`, `Box.Part`) lands on that import line instead of a same-named declaration inside the module or elsewhere, and on a namespace a package index re-exports (`export * as Popover from './popover'`, then `import { Popover } from './index'`) it lands on that module instead of saying `no definition` (#1546)
- `d` in Dart on a top-level name the file gets only through its imports (`test(` in a file importing `package:test/test.dart`) no longer jumps to a project function of that name in a file it does not import: it lands on the declaration the imported package exports, and `expect(` and `equals(` land there too instead of opening a picker of every package member so named (#1547)
- `d` in C++ on a call of a free function declared inside a namespace with its parameters wrapped over lines and its `{` on a line of its own lands on that function, where it said "no definition" or jumped to a class member of the same name; a call from outside any class no longer offers a member function as its answer when a free function of that name is found (#1548)
- `d` in C++ on a base class named in a constructor's initializer list, `Gaiwan::Gaiwan(int a) : ext::Gaiwan(a, 0)`, no longer jumps to the derived class of the same name when the project does not declare `ext`: it says there is no definition (#1552)
- `d` in C++ on the name of a constructor defined out of its class, `Taper::Taper(int n)`, lands on the declaration spelled through a `typedef` (`Taper(Gills n)` with `typedef int Gills;`) instead of the definition of another overload (#1552)
- `d` in TypeScript and JavaScript on a keyword (`export`, `import`, `const`) or on a primitive type in a type annotation (`moduleName?: string`) says `no definition` instead of jumping to the project's only member of that name (#1559)
- `d` in Rust on `Vec`, `String`, `Box`, `Option` or `Result` that the file neither declares nor imports lands on the standard library's definition, and on a primitive type (`usize`, `str`) on its documentation in `core`, instead of on a project item of that name such as a vendored `struct Vec` (#1559)
- `d` in C++ on a member of an `auto` local built by a standard container's constructor (`auto seen = std::vector<int>(); seen.push_back(p)`) answers it as a standard library member, as for a declared `std::vector<int>`, instead of jumping to the project's only method of that name (#1559)
- `d` in TypeScript on a member of a local built by a call of an import that is not installed (`const jitiLoader = createJiti(""); jitiLoader.import(p)`) says `no definition` instead of jumping to the project's only member of that name (#1559)
- `d` in Swift and C# answers about as fast as it did before one-line class bodies were read (#1486): the check for a declaration inside `class A { func f() {} }` is compiled once per word instead of once per declaration shape, a project search reuses a pattern it has already compiled, and the C# and Swift binding checks skip lines that do not hold the name (#1561)
- `d` in C#, Java, Kotlin and Groovy is about a third faster: the checks for a local binding and for a declaration reuse the patterns they compiled for the last few names, instead of compiling them again for each line (#1561)
- `d` in C++ on an unqualified call in a free function no longer jumps to a class member of that name when the project has no free function of it: such a call cannot reach a member, so it says "no definition"; inside an out-of-class member definition the class's own member is still found (#1562)
- `d` in Go on a field declared inside a nested struct of a named type (`State struct { Run struct { RepoID int64 } }`) lands on itself or offers the other fields of that name, where it said "no definition"; a field reached through a `*struct {` or one-line `struct{ … }` field (`o.Ptr.Port`, `o.One.Port`) lands on that nested field instead of offering unrelated `Port` methods (#1563)
- `f` in TypeScript on a function whose return type holds an object type spread over lines (`): Promise<{ results: T[] }> {`) folds the whole function, no longer only its parameters and that type (#1564)
- `d` on a member of a field typed by a type parameter named like a project type (`template <typename Goblet> class Rack { public: Goblet* held; void f() { held->quaff(); } }`) says "no definition" in a C++ `class`, also under an access label, as it already did in a `struct`, instead of jumping to the project type's method; in C# the same holds for a field of a class whose attribute with arguments shares its header line (`[Obsolete("old")] class Pail<Situla> { Situla Held; … Held.Tipple() }`); and a Swift type name declared as a `typealias` or nested type in an enclosing type (`struct Band { typealias Brim = Int; struct Rivet { func set(_ b: Brim) } }`) lands on that declaration instead of a picker of every namesake (#1572)
- `d` in PHP on a member of a global class outside the project (`$out = new \ArrayObject(); $out->count()`) says "no definition" instead of jumping to a project method of the same name, also when the project merl opened has no `composer.json` of its own, as when a file of a folder outside git is opened (#1577)
- `d` in PHP on a method of a class declared with an attribute in front of it on the same line (`#[\AllowDynamicProperties] final class Basket`) jumps through the object's type, `$this` included, instead of searching by name (#1582)
- On Linux, a review no longer leaves out a file rewritten to the same size within the second git last wrote its index (an agent editing right after its commit): the file is listed as changed again (#1583)
- `d` on a property set in an object initializer inside a C# interpolation hole lands on the property also when an earlier hole on the line has a bracket inside a string and a format clause (`$"{F(")"):dd\\'MM} {new ScopeView { Checked = Checked }}"`), where it jumped to a local of the same name (#1585)
- `d` in PHP on `self::C`, `static::C` or `Class::C`, where the class takes the constant from a project interface it implements, lands on the interface's constant when the interface declares it on a line of its own: it said "no definition" or opened a picker of every constant of that name (#1588)
- In `--review`, a note you wrote stays on its own line after you quit and reopen merl, even when the agent's change shifted the file by exactly the gap between two alike lines (`return err`), when you wrote the note on the agent's uncommitted lines, or when the agent amended or rebased its commit: merl now keeps, beside the notes, git's id of the file as you saw it and finds the line through it. A note whose own line the agent changed or deleted sits dim with `(changed)` under that line's deleted copy. The notes file the agent reads does not change (#1594)
- In `--review`, on a file checked out with CRLF line endings (`text eol=crlf` in `.gitattributes`, or `core.autocrlf=true`), a note whose own line the agent changed, deleted or moved away now sits dim with `(changed)` under that line's deleted copy, as on an LF checkout, instead of waiting above the file as `line N, changed` (#1603)
- In `--review`, a note you wrote on two or more lines, the first or the last of which the agent then changed or deleted, names the lines you wrote it on, `lines 13 to 14`, instead of a range that mixed a line's number now with the deleted line's old one, `lines 17 to -14`; the same while you answer it (#1604)
- In a PHP file with HTML around `<?php … ?>`, and in other files whose embedded language is joined from several pieces, two quick edits no longer leave that language painted from text it no longer holds (#1632)

## [0.10.0] - 2026-10-26

### Added

- `merl --tutor` ends with three review lessons: the sample project becomes an agent's uncommitted work in six files, the review panel takes the left, and `c`, `C` and `m` are taught on it; `merl --drill` asks them too. Without git the three are skipped with one line (#158)
- `p` previews MDX files as Markdown, the way GitHub shows them, and Jupyter notebooks as their cells: Markdown rendered, code highlighted in the notebook's language, each cell's output below it dimmed (printed text, a result's text form, a traceback, `▣ image/png` for a picture); a notebook that is not nbformat 4 stays as source and says why (#770)
- With the tree or the review panel focused, `PgUp` / `PgDn` move its cursor a page, `Home` /
  `End` (with `Ctrl` or without) to the first and the last row, `Ctrl+D` / `Ctrl+U` half a page,
  and `{` / `}` to the previous and the next folder row, past the last folder to the last row;
  `Ctrl+D` / `Ctrl+U` and `{` / `}` used to move the code behind it (#889)
- In `--review`, the files your agent left out of the reading order (`skip PATH` in its order file) stay in the panel with a 🤖 and a dim row, and `c` / `C` walk past them; `Enter` in the panel still opens one. `merl --for-agents` tells the agent what it may leave out: tests, docs, the changelog, media, generated and lock files (#1041)
- `merl -r upstream/feat` reviews the branch `feat` of the remote `upstream`, a pull request from a fork: merl fetches it from that remote and opens it in its own folder, against origin's base, as it does a branch of origin. No local branch is made or moved. A name on no remote now says `no branch feat on origin` instead of git's `fatal: invalid reference` (#1188)

### Changed

- A file reached through a link that leads out of the project, to a file or to a folder (a
  team's shared `AGENTS.md` linked into each repo), opens editable from the tree, `o` and `d`, as
  it does from the command line: a save writes into the file the link leads to and keeps the
  link (#500)
- `merl --tutor` opens each lesson as a card in the middle of the screen, the code dimmed behind it; Enter sends the card down into a rounded box at the bottom and the lesson starts, and `i` brings the card back. The drill's task sits in the same box (#501)
- `p` on a Markdown file hides HTML comments, as GitHub and GitLab do, and draws a bare `https://…` or `www.…` address in the link colour; `d` on a row of the preview follows the first link on it (#728)
- A second round of `--review` keeps to what changed since your ticks: `C` passes over the files ticked in an earlier round as `c` does, and with every file ticked, `c` walks them all from the first (#823)
- `v` grows the selection through what the syntax tree holds: the word, inside the quotes, the string, inside the brackets, the brackets, the line, then the statement, block and function as whole lines, then the file; `V` steps back one press. A file with no grammar keeps word, line, paragraph, file (#924)
- `v` inside code of another language embedded in a file (an HTML `<script>` or `<style>`, a Vue or Svelte block, a Markdown code fence) grows through that language's own steps, as in a file of it: the word, inside the brackets, the brackets, the line, the block, the function; at the block's edge the next `v` takes the host's element, then `<body>` (#1194)

### Fixed

- A Markdown code block whose label Neovim does not know as a language (`rb`, `rs`, `yml`, `md`, `kt` …) and a heredoc named that way (`<<~RB`) are drawn as plain code, as in LazyVim; a block labelled `ruby`, `py`, `sh`, `ts` and the other names Neovim knows keeps its colours, a `bzl` block is coloured as Starlark, and the `p` preview still colours every block by its label (#879)
- The line numbers are drawn as LazyVim draws them: the cursor line's number takes `CursorLineNr`'s own background, the plain one in most themes, and the cursor line's band starts at the text; in the 17 themes whose `LineNr` has a background of its own (kanagawa, solarized, iceberg and others) a strip of it runs down the number column (#913)
- `d` in C# on a bare call that a `using static` brings in (`Steam()` under `using static Shop.Tea.Spices;`) jumps to that static member when the class and every base it names are in the project and none declares the name, instead of a picker with another type's namesake (#938)
- `d` in the review folder of another branch (`merl -r feature/x`) finds the libraries of PHP, Swift, CocoaPods, Elixir, Erlang, Perl, Dart and Rust as in your checkout: beside `.venv` and `node_modules`, the folder links your `vendor/`, `.build/`, `Pods/`, `deps/`, `_build/`, `local/`, `.dart_tool/` and `Cargo.lock`, each only when the branch does not track it. The libraries are your checkout's versions, not the branch's (#972)
- `d` in Swift on a name rebound by the shorthand `guard let x else` / `if let x {` / `while let x {`
  or captured by a closure's `[x]` / `[weak x]` lands on that rebinding, as sourcekit-lsp does,
  instead of the outer declaration (#986)
- `merl FILE:LINE:COL` with a column past the dim `…` of a line longer than 20 KB opens on that column, as an `s` hit does, and draws the line on to it, instead of landing on the `…`; a column past the line's end lands on its end (#1031)
- `d` in Rust on a method of a standard library value whose type is written (`s: &str`, `let s = "…"`, a `String` field, `v: Vec<T>`) jumps to that method in the toolchain's sources, through `Deref` from `String` to `str` and `PathBuf` to `Path`, instead of a picker of every namesake in the project (#1044)
- `d` in Rust on a method of a standard library value no longer jumps to a project method of the same name (`name.len()` landing on a `Leaf::len`): it goes into the toolchain's sources, or says there is no definition when they do not have it. This covers `self` in `impl … for str`, `let v = Vec::new()`, `let s = String::from(…)`, `Option<T>` parameters and a `let` holding what a project method returns (`let s = leaf.trim()`) (#1044)
- `d` in Rust on a method of a `vec![…]` value, held by a `let` alone or by its place in a tuple (`let (mut a, mut b) = (vec![], vec![]);`), goes into `Vec` in the toolchain's sources instead of a project method of the same name (#1044)
- `d` in Rust on a method of an array literal (`[a, b].contains(&x)`) goes into the array's, then the slice's methods in the toolchain's sources instead of a project method of the same name (#1044)
- `d` in Rust on a slice method of a `Vec` (`v.windows(2)`, `v.contains(&x)`) goes into the slice's methods in the toolchain's sources, as Rust derefs a `Vec` to `[T]` (#1044)
- `d` in Rust on a field or method of an indexed value (`lines[0].end` with `lines: Vec<Range<usize>>`, `leaves[i].name`) goes to the element type's field or method, in the project or in the toolchain's sources, instead of a picker of every namesake (#1044)
- `d` in Rust on a method or field after a chain of standard library calls (`got.lines().nth(1).unwrap()`, `out` from a `const &str`'s `.replace(..)`, `map.get(k).unwrap().field.clone()`) follows each call's declared return type in the toolchain's sources, `Iterator`'s methods included, instead of a picker of every namesake or a project method of the same name (#1044)
- `d` in Rust on a method of a `for` loop variable over a standard library iterator (`for dir in env::split_paths(&paths)`) takes the iterator's `Item` type, and on a value from `.as_ref()` of a parameter bound by one `AsRef<T>` (`fn f<P: AsRef<Path>>(p: P)`, `let p = p.as_ref();`) takes `T`, so `dir.join(..)` and `p.display()` land in the toolchain's `Path` instead of a picker of every namesake or a project method of the same name (#1044)
- `d` in Rust on a method of a name bound by an enum variant's pattern (`Error::Glob { ref err, .. } => err.clone()`, with `err: String` in the variant) or by a `for` over a `Vec`, a slice or an array (`for name in &names` with `names: Vec<String>`) takes the field's or the element's type, so it lands in the toolchain's `String` instead of a picker of every namesake or a project method of the same name (#1044)
- `d` in Rust on a field or method after a slice method of a `Vec` (`v.first().unwrap().name` with `v: Vec<Leaf>`) reads the slice's `T` as the `Vec`'s element and lands on `Leaf::name` instead of a picker of every namesake (#1044)
- `d` in Rust on a method of a name bound by an or-pattern of enum variants (`Error::Glob { ref err, .. } | Error::Parse { ref err } => err.clone()`) takes the field's type when every alternative writes the same one, instead of a picker of every namesake or a project method of the same name (#1044)
- `d` in Rust on a method of a name bound by a tuple variant's pattern (`Error::Io(ref err) => err.clone()`, with `Io(String)` in the enum) takes the type written at its place, so it lands in the toolchain's `String` instead of a picker of every namesake or a project method of the same name (#1044)
- `d` in Rust on a field or method after a slice method of a slice or an array (`s.first().unwrap().name` with `s: &[Leaf]` or `s: [Leaf; 2]`) reads the slice's `T` as the element and lands on `Leaf::name` instead of a picker of every namesake (#1044)
- `d` in Rust on a method of a name bound by a pattern of an enum variant written on one line (`Hot { note: String },`) takes the field's type as for a variant over several lines, instead of a picker of every namesake or a project method of the same name (#1044)
- `d` in Rust on a field or method of a tuple struct's place (`self.0.entry(..)` with `struct LiteralStrategy(fnv::HashMap<..>)`) takes the type written at that place, following a project type alias to the std type it names (`type HashMap<K, V> = std::collections::HashMap<..>`) and a path whose first name a `use` brings in (`collections::HashMap` under `use std::collections;`), instead of a picker of every namesake or a project method of the same name (#1044)
- `d` in Rust on a method of a field whose type is written with another crate's path (`m: hashbrown::HashMap<..>`) no longer jumps to the standard library's type of the same name: it keeps the picker (#1044)
- `d` in Rust on a method of a name bound by an or-pattern split over lines (`Pour::Hot { ref note }` above `| Pour::Iced { ref note, .. } => note.len()`) reads the pattern as on one line: it lands in the toolchain's `String` instead of a picker of every namesake or a project method of the same name (#1044)
- `d` in Rust on a method of a value a `match` gives (`let s = match o { None => r.clone(), Some(ref e) => e.to_string() };`) takes the standard library type its typed arms agree on, and `.to_string()` and `.clone()` on a standard library value keep its type for the next call: `s.clone()` lands in the toolchain's `String` instead of a picker of every namesake or a project method of the same name (#1044)
- `d` in Rust on a field or method of a name bound by a tuple pattern from a call that returns a tuple (`let (alpha, err) = parents.add_child(&root);`, then `alpha.absolute_base.as_ref().unwrap()`) takes the type at the name's place in the returned tuple, instead of a picker of every namesake (#1044)
- `d` in Rust on a method of a value a `let` chain takes from a standard library value built by an associated call (`let n = String::from(..); let t = n.to_string(); t.len()`, `let v = Vec::with_capacity(2); let w = v.clone();`) lands in the toolchain's sources instead of a project method of the same name (#1044)
- `d` in Rust on a method of a name bound by an enum variant's pattern whose field's path starts with a name a `use` brings in (`collections::HashMap<..>` under `use std::collections;`) lands in the toolchain's `HashMap`, as it does for `std::collections::HashMap<..>`, instead of a picker of every namesake (#1044)
- `d` in Rust on a field or method of a name a tuple pattern rebinds from its own value (`let (spoons, _) = spoons.split();`, then `spoons.tea.heap()`) takes the type at the name's place in the returned tuple, instead of a picker of every namesake; a `let` that rebinds a name already rebound above reads the nearest binding, not the one before it (#1044)
- `d` in Rust on a field or method of a name bound by an enum variant's pattern whose place holds a project type (`Ladle::Deep(ref scoop) => scoop.heap()`), or by a `for` over a `Vec`, a slice or an array of one (`for scoop in &scoops`), lands on that type's field or method instead of a picker of every namesake (#1044)
- `d` in Rust follows a type into a dependency's sources when `Cargo.lock` holds one version of it: a variant pattern of a dependency's enum (`HirKind::Repetition(mut x) => x.sub`), a path through the dependency's name (`fn new_glob(..) -> glob::Pattern`) and a `for` over a `Vec<_>` collected from a `.map(|s| new_glob(s))` land on the dependency's field or method; two locked versions, a renamed dependency or a missing source keep the picker (#1044)
- `d` in Rust on a method of a place written with the standard library's path (`std::collections::HashMap<..>`) in a file that also has `use hashbrown::HashMap;` lands in the toolchain's `HashMap` instead of a picker: the written path, not the file's import, names the type (#1044)
- `d` in Rust on a method called on the result of another call (`cmd.arg("x").stdout()`, `Builder::new().build()`, a builder written one call per line, a `let` bound to such a chain) jumps to the method of the type the calls return, instead of a picker of every namesake (#1045)
- `d` in Rust on a member of a value bound by `let x = f(..)?`, `let x = f(..).unwrap()` or `.expect(..)` jumps to the member of the type inside the function's `Result` or `Option`, instead of a picker of every namesake (#1046)
- `d` in Rust on the call in `let x = x(..)` jumps to the function `x` rather than offering the `let` being written beside it, and a member of that `x` is looked up on the function's return type (#1047)
- `d` in Swift on the name right of the `=` in `let x = x.read(..)` jumps to the property or method `x` rather than offering the `let` being written as a declaration (#1047)
- `d` in Rust on a member of a value whose type is imported from another crate of the workspace (`sunk: &SinkMatch` with `use grep_searcher::SinkMatch`) jumps to that member in the other crate, instead of a picker of every namesake (#1048)
- `d` in C++ on a member of a `std::vector`, `std::string`, `std::atomic` or another standard
  class (`tables_.size()`, `r.clear()`) jumps to that class's member in the libc++ headers, or
  offers only its overloads, instead of every standard class's namesake (#1049)
- `d` in C, C++ and Objective-C on a function's prototype jumps to its definition, and on the
  definition to the prototype, when that is the only other declaration of the name, instead of
  offering a picker of one (#1050)
- `d` in C and C++ on a type, an enum constant or a member the current file defines no longer
  offers a namesake defined in another `.c`, `.cc` or `.cpp` file, which only that file sees (#1051)
- `d` in Swift on a call whose overloads differ by a defaulted parameter or a trailing closure
  (`.authenticate(username: u, password: p)`, `state.write { … }`) jumps to the one overload the
  call fits, and `d` on an argument label of a function declared over several lines lands on its
  `func` line (#1052)
- `d` in Swift on a member of a value typed through a `typealias` (`var response:
  AFDataResponse<Data?>`) follows the alias to the type it names and jumps to the member, not to
  a picker of every namesake (#1053)
- `d` in Swift on a member of `let session = stored(Session())`, where `stored` is a method of
  the enclosing type reached through the implicit `self`, looks the member up on that method's
  declared return type rather than by name across the project (#1054)
- `d` in Swift on a member of an enum case (`TestTrusts.leafExpired.trust`) reads the case as a
  value of its enum and jumps to the enum's member, not to a picker of namesakes (#1055)
- `d` reads a Bash script with no extension by its `#!` line (`#!/usr/bin/env bash`), where it
  said "no rules for this file", and finds the functions such scripts declare from the other
  shell files of the project (#1056)
- `d` in Bash on `$name` assigned with a plain `name=` jumps to the nearest assignment above in
  the same function, or at the top level of the file, where it offered a picker of every
  namesake in the project (#1057)
- `d` works in bats test files (`.bats`), where it said "no rules for .bats", and on the
  `NAME` of a `load NAME` line opens `NAME.bash` (#1058)
- `d` in Bash on the path of a `source` or `.` line opens the file, also behind a leading
  `$VAR/`, where it said "no definition" (#1059)
- `d` in Lua on the path of a `require "a.b.c"` opens the module, `a/b/c.lua` or `a/b/c/init.lua`
  (also under `lua/`), where it offered namesakes or jumped to another file; a module from outside
  the project says "no definition" (#1061)
- `d` in Lua on a bare name no longer offers another file's top-level `local`, which only that
  file sees: a builtin such as `assert` or `type` says "no definition" where it jumped into a test
  file or offered other files' `local type = type`; beside another file's `function M.name`, which
  a bare name cannot reach either, both are still offered (#1062)
- `d` in SQL on a column written through its table or alias (`c.content`, `comment.content`) jumps to the column's line in that table's `CREATE TABLE`, `ADD COLUMN` or `RENAME COLUMN … TO`, the version in effect at the cursor in a migrations folder, instead of saying "no definition"; so does a bare column where SQL names one table (`INSERT INTO t (col)`, `UPDATE t SET col`, `ALTER TABLE t … col`, `UPDATE OF col ON t` in a trigger, a `SELECT` from one table), and an `ADD COLUMN` on the line under its `ALTER TABLE` is found (#1063)
- `d` in SQL on a column of a table renamed by `ALTER TABLE old RENAME TO new` finds it in the old table's `CREATE TABLE`, and a column of a table made by `CREATE TABLE t AS SELECT …` lands on its item in the select list, instead of saying "no definition" (#1063)
- `d` in an SQL migration (`up.sql` / `down.sql` in dated folders) jumps to the `CREATE` in effect where the cursor runs, the latest in an earlier migration's `up.sql`, earlier in the same file, or a `down.sql`'s own `up.sql`, instead of a picker of every version a later migration or `down.sql` re-creates (#1064)
- `d` in SQL on a table, view, function or type that only an `ALTER … RENAME TO` names, such as a
  table made by `ALTER TABLE user_ RENAME TO person`, jumps to that line, where it said "no
  definition"; a name some `CREATE` declares still jumps to the `CREATE` (#1065)
- `d` in SQL on a table alias reads it in its own `UNION` branch or subquery, where it could jump
  to the same alias in another branch; an alias in a subquery shadows the outer one, and a
  correlated subquery still sees the outer query's (#1066)
- `d` in Swift on an implicit member, `.success(x)` or `.failure(e)`, no longer lands on an
  instance property the project adds to the type in an extension: with no enum case or static
  member of that name in the project, it says "no definition" (#1067)
- `d` in Swift on a member of a value whose type comes from outside the project (`[CodingKey]`,
  `Substring`, `URLSession`) no longer lands on a namesake in one of the project's own types: it
  answers from the project's extensions of that type, or says "no definition"; and a member of a
  value never lands on an enum case or a static member (#1068)
- `d` in Swift on a member of an array element taken by index (`let end = path[0]`) and on a
  static member of a type from outside the project (`Task.isCancelled`,
  `URLProtocol.property(forKey:in:)`) no longer lands on a namesake of the project's own types
  either (#1068)
- `d` in Swift on a member of a field read off a value from outside the project
  (`fileURL.lastPathComponent.isEmpty`, `challenge.protectionSpace.host`) says "no definition"
  unless one of the project's extensions declares it, instead of landing on a namesake (#1068)
- `d` in Swift follows such a value one more step back (`let request = lastRequest`, then
  `let url = request.url`: `url.host` says "no definition"), and no longer takes an extension of
  one of the project's own types for one of that value's type (#1068)
- `d` in Swift on a member of a typealias of a collection (`typealias Parameters = [String: Any]`,
  then `parameters.isEmpty`) answers from the project's extensions of the collection or says
  "no definition", instead of landing on a namesake (#1068)
- `d` in Swift on a member of a value cast in parentheses to a type from outside the project
  (`(error as? URLError)?.userInfo`) answers from the project's extensions of that type, or of a
  type it may inherit from, or says "no definition", instead of landing on a namesake (#1068)
- `d` in Swift on a closure's parameter that a generic wrapper hands its wrapped value
  (`let box = Protected(State())`, then `box.write { state in state.queue.isEmpty }`) reads the
  parameter as that value: its fields lead to their declarations, and a member of a field from
  outside the project answers from the project's extensions or says "no definition", instead of
  landing on a namesake (#1068)
- `d` in Swift reads a nested type that several types declare (`struct MutableState` inside
  `Session` and inside another class) as the enclosing type's own, and a field whose type is
  written over several lines, so a member of such a value no longer lands on a namesake; where
  the nested type stays ambiguous (a type declared inside a function, or one past a type that
  inherits), `d` keeps the picker (#1068)
- `d` in Swift on a member of a dictionary's `keys` or `values` (`parameters.keys.sorted`) and of
  a value whose type is nested in a generic type from outside the project
  (`AsyncStream<Element>.AsyncIterator`) answers from the project's extensions or says "no
  definition", instead of landing on a namesake; a typealias inside one of the project's types no
  longer stands for an outside type's nested type of the same name (#1068)
- `d` in Swift on a member of a value whose type is nested in one of the project's generic types
  (`mine: Hopper<Element>.Slot`) or declared in an extension of a nested type (`extension R.Bag {
  struct Inner }`) lands on that type's member, instead of a picker or a namesake's; a nested name
  written inside a namespace (`Box.Lid` in `extension NS`), which may mean the namespace's own
  type or a top-level one, keeps the picker (#1068)
- `d` in Swift on a member of a call's result, the call made on a value from outside the project
  with only literal arguments (`key.prefix(1).uppercased()`), answers from the project's
  extensions or says "no definition", instead of landing on a namesake (#1068)
- `d` in Swift on a member of a value built from an array literal of strings
  (`[a, b].compactMap(\.self).joinedWithAmpersands()`) types it through the project's
  `extension [String]`, so a member of the `String` it returns says "no definition" instead of
  landing on a namesake (#1068)
- `d` in Swift on a member of a closure's parameter, the closure passed to a method of the
  enclosing type whose parameter is a typealias of a function type (`validate { _, response, data
  in data?.isEmpty }`), types the parameter from that typealias, instead of landing on a namesake;
  where the closure may go to another of the method's closures, or the parameter's type is a
  generic, `d` keeps the picker (#1068)
- `d` in Swift on a member of a call's result, the call made on a value from outside the project
  with arguments that are literals or values of types from outside (`key.prefix(n).uppercased()`,
  `let parts = key.components(separatedBy: other)`), answers from the project's extensions or
  says "no definition", instead of landing on a namesake; an argument of a project type, or one a
  closure's parameter on the line shadows, keeps today's answer (#1068)
- `d` in Swift on a member of a value read through an optional chain in a binding, off a field
  typed by one of the project's protocols (`if let configuration = delegate?.sessionConfiguration`,
  then `configuration.httpCookieStorage`), types it from the protocol's requirement, so a member
  of a value from outside the project a few steps on (`!cookies.isEmpty`) says "no definition"
  instead of landing on a namesake (#1068)
- `d` in Swift on a member of a subscript of a value from outside the project
  (`key[range].lowercased()`, `key` a `String`) says "no definition" unless one of the project's
  extensions declares the member or a subscript of an outside type, and a value bound by a
  `guard` condition on the `else` line (`let url = request.url else { return }`) is read like the
  conditions above it, instead of landing on a namesake (#1068)
- `d` in Swift on an implicit member such as `completionHandler(.allow)`, `return .allow` or
  `fileManager: FileManager = .default` reads the type written next to it (the closure
  parameter's, the function's or property's declared type, the annotation): it lands on that
  type's case or static member, and says "no definition" for a type from outside the project
  rather than jumping to a namesake of the project's own (#1069)
- `d` in Rust on a field where its struct declares it no longer jumps to a namesake (a module the file imports, a method of the same name): it offers them as at other declarations, or stays on the field (#1070)
- `d` in Java on a getter called on another getter, `user.getSpec().getDisplayName()`, follows the
  return type of each getter (or the type of the Lombok field it reads) and lands on the method or
  the field, where it offered every namesake in the project or jumped to another class's (#1071)
- `d` in Java, Kotlin, Swift and Dart on a call that starts a line of a chain (`.listReply(…)` under `return service`) keeps the receiver of the line above, as in TypeScript, instead of a picker of every namesake; a Swift or Dart implicit member on its own line (`.success(x)` after `(` or `,`) still stands alone. In Go, where the dot ends the line above, `d` no longer jumps to an unrelated namesake (#1072)
- `d` in Go on a method behind a chain of calls (`db.GetEngine(ctx).Join(…).Where(…).And`) follows each call's return type: it lands on the project's method, or says "no definition" when a call returns a type of a package outside the project, instead of a picker of every namesake or a jump to one (#1072)
- `d` in Swift on a method behind a call with several overloads (`session.streamRequest(.default).publishDecodable`) lands on the method of the type all the overloads return, a signature wrapped over up to 16 lines included, instead of a picker of every namesake (#1072)
- `d` in Dart on a method behind a chain of calls and getters (`headers.keys.map(…).contains`) follows each one's declared return type, into the Dart SDK too, instead of a picker of every namesake (#1072)
- `d` in Java on a call with explicit type arguments, `IndexSpecs.<Post, String>single(..)`, jumps
  to the method, also when its own type parameters nest (`<K extends Comparable<K>>`), where it
  said "no definition" or jumped to a namesake (#1074)
- `d` in Java on a call whose receiver it cannot type leaves out the namesakes whose parameters
  cannot take the call's arguments, keeping them all when none can, as on a typed call; in
  Kotlin it leaves out the overloads that lack a named argument the call passes (#1075)
- `d` in JavaScript on `this.x` inside `module.exports = class X`, `exports.X = class X` or `const X = class X` lands on the class's field, its own or its base's, instead of an unrelated namesake or nothing (#1076)
- `d` in JavaScript and TypeScript on a name declared in a list, `let a, b, c;` or `let a = f(x, y), b = 2;`, lands on that line, instead of a namesake elsewhere or nothing (#1077)
- `d` in JavaScript and TypeScript on a member found nowhere else offers the plain property signatures of the installed type declarations (`callee: Expression | Super;` in `@types/estree`), instead of "no definition" (#1078)
- `d` in an ESLint rule on a member of a visitor's node (`ObjectExpression(node) { node.properties }`, `"NewExpression:exit"(node)`) jumps to its declaration in `@types/estree`, through the interfaces it extends, instead of offering every namesake in `node_modules` (#1078)
- `d` in an ESLint rule on a member of a visitor's node whose `@types/estree` type is a union (`CallExpression(node) { node.callee }`, `SimpleCallExpression | NewExpression`) jumps to the declaration every member of the union shares, instead of offering every namesake; a member only some of them declare, or each declares apart, stays a picker (#1078)
- `d` in JavaScript and TypeScript on a member of a value whose type is a union jumps to the member of the one type its `type` tag picks, inside a `case` of `switch (pattern.type)` that nothing falls into (`case "ObjectPattern": pattern.properties`) and after `property.type === "Property" ?` (`property.value`), instead of offering every namesake (#1078)
- `d` in JavaScript and TypeScript on a member no longer jumps to an unrelated name of the project: when the receiver's type comes from a package that is not installed it says so, a local variable of another function is never a member, and a top-level function or class found only by name is offered, not jumped to; a member of a project class whose base comes from a package (a Sequelize model's `changed()`) is no longer a namesake's, and a member of a default-imported value typed `A & { … }` over several lines jumps to its line in the type (#1079)
- `d` in PHP on a name written without `$`, such as a function call `config(...)` or a static
  call `File::copy(...)`, no longer offers or jumps to `$config = ...` assignments, nor to a
  property when the name is called (#1080)
- `d` in PHP on a member of a receiver typed with a class from outside the project
  (`function (JoinClause $join) { $join->on(...) }`, a property typed `ChannelMetadata`) looks in
  `vendor/` and says "no definition" when the class is not there, instead of jumping to a project
  method of the same name; a constructor's `/** @param User $user */` wins over the
  `Authenticatable` it declares (#1081)
- `d` in PHP follows a type written in a class's `@property` or `@property-read` docblock line,
  so `$song->artist->name` jumps to `Artist`'s `name` instead of offering every `name` (#1082)
- `d` in Dart on a member of a list, map, `Completer` or another SDK type no longer jumps to a
  project name: never to a function's local variable, never from `lib/` into the package's
  `test/`, and a receiver whose written type is an SDK class opens that class's member in the SDK
  (#1083)
- `d` in Dart finds a named or optional parameter whose list `dart format` closes with `})` or
  `])`, before a body or a constructor's initializer list, where a field of the same name used to
  win (#1084)
- `d` in Dart on a member behind a typed receiver finds it in the class's base, mixins and
  interfaces, behind a `_Private` type, a field typed in the class body, a `?.` and a local set
  from a constructor call written over several lines, and in a file with a conditional import,
  and picks the getter on a read and the setter on an assignment, where it opened a picker (#1085)
- `d` in Dart on an SDK name no longer offers the SDK's platform patch files, `Uri.parse`,
  `Map.from` and other statics of an SDK class open that class's member instead of a picker of
  hundreds or a project namesake, a called SDK class (`StateError(…)`, `Completer<T>()`)
  lands on its constructor, a written one on the class, and a class or function of a package the
  library neither imports nor gets through an export is no longer offered beside the one it
  sees (#1086)
- `d` in Dart finds a field or a local declared with a function type, as
  `void Function(Object object) logPrint;`, where it said "no definition" (#1087)
- `d` reads a Blazor `.razor` file as C#: its `@inject` fields, `@code` members and `@expr` / `@(...)` in the markup jump to their definitions, with the `@using` lines of `_Imports.razor` above it, instead of saying "no rules for .razor" (#1088)
- `d` in C# on a property of a positional record, such as `Quantity` of
  `record BasketQuantity(int ProductId, int Quantity)`, offers the record's header among the
  declarations, where it offered every other `Quantity` but that one; a header split over several
  lines counts too (#1089)
- `d` in C# keeps to the project and the projects it references when its `.csproj` compiles a
  file from outside its directory with `<Compile Include="..\Shared\…">`, where it offered the
  namesakes of every other project; that file now counts as the project's own (#1090)
- `d` in Ruby on a bare call the class and its ancestors do not define (a Rails `update!` in a
  model, `head` in a controller) offers the methods of that name in a picker when every one sits in
  an unrelated class, where it jumped to one of them; top-level methods, schema columns, module
  methods and a concern's call into its host class still jump (#1093)
- `d` in Ruby on a bare `next`, `redo`, `retry` or `break` says "no definition", where `next` jumped
  to a serializer's `attribute :next` (#1094)
- `d` in Ruby on a bare constant such as `Account` resolves it through the cursor's nesting, its
  ancestors and then the top level, and jumps, where it offered every class of that name, the
  copies migrations nest inside themselves included (#1095)
- `d` in Ruby on the method of `PurgeDomainService.new.call(domain)`, with no parentheses on `new`,
  jumps to the class's own method, as it already did after `new(...)`, where it offered every
  method of that name (#1096)
- `d` in Ruby on the method of `self.class.m` in an instance method jumps to the class's own class
  method, and of `Const.instance.m` to the instance method when `Const` includes `Singleton`, where
  both offered a picker (#1097)
- `d` in Ruby with the cursor on the `@` of `@account` or `@@count` reads the variable, as it does
  from its name, where it said "no word" (#1098)
- `d` in Python on a field a `@classmethod` assigns through `cls` (`cls.client = cls.client_class()`), such as `client` in `self.client` of a Django or DRF test, lands on that assignment instead of saying "no definition" (#1099)
- `d` in Python on `post`, `get`, `patch` or `delete` in `self.client.post(...)` of a Django or DRF test jumps to the method of the test client the class uses, DRF's `APIClient` in an `APITestCase` and Django's `Client` in a plain `TestCase`, instead of opening a picker of every `post` (#1099)
- `d` in Python on a method of a value a standard-library call returns (`log = logging.getLogger(__name__)`, then `info` in `log.info(…)`) reads the call's return type from typeshed's stubs, which merl now carries, and jumps to `Logger.info` in the interpreter's `logging` (in the stub when no interpreter is found) instead of a picker of every namesake or a project method of the same name. A return type a dependency's own stub or annotation declares is followed the same way (#1100)
- `d` in Go on a member behind an index, `pools[k].Get()` or `xs[i].F`, jumps to it through the
  declared `[]T`, `[N]T`, `map[K]V` or variadic `...T`, where it offered a picker by name (#1101)
- `d` in Go on a field of a struct declared inside a `type ( … )` group jumps to the field, from a
  receiver (`t.Line`) or a key of its literal (`{Line: 1}` in a `[]Token{…}` table), where it
  jumped to a method of the same name or offered a picker (#1102)
- `d` in Lua on a bare name no longer jumps to a key of a table literal in another file: Kong's
  builtin `require` says "no definition" where it jumped to a sandbox's `require = function` (#1112)
- `d` in PHP on a word in the prose of a heredoc or nowdoc, `{name}` placeholders included, says there is no definition instead of jumping to a property or method of that name; an interpolated `$var`, `$var->prop` or `{$…}` is still followed, and `${var}` now jumps to the variable `$var` as `$var` does (#1113)
- `d` in PHP on a word in the prose of a quoted string (`'…'` or `"…"` holding a space), or on interpolation-shaped text in a nowdoc or a single-quoted string, says there is no definition too; a string holding just a name, such as the callable `[$obj, 'method']` or `'App\Models\User'`, is still looked up (#1113)
- `d` in Ruby inside a setter `def name=(value)` or `def []=(key, value)` reads the cursor as in an
  instance method: `self.class.m` there jumps to the class method, and a local of the setter no
  longer joins the candidates of a namesake in another method (#1114)
- `d` in Java on a member of a project type (`Registry.lookup(...)`) reads a method
  whose return type carries a type-use annotation (`<T> @Nullable T`), and no longer jumps to a
  namesake of another class, or of a class of the same name in another package, when the type's
  own declaration cannot be read (#1115)
- `d` in Go on a key of an element literal of a named slice or map type (`Host:` in
  `UpstreamPool{ {Host: …} }`, `type UpstreamPool []*Upstream`) jumps to the element's field,
  an embedded one included, where it offered a picker of every namesake or found nothing (#1116)
- `d` in Java on a method call named like a parameter or local (`notch()` beside a parameter `notch`) jumps to the method instead of the variable, and on a name bound by a record pattern (`instanceof Notch(int depth)`, `case Notch(int depth) ->`) jumps to that binding instead of the record's component (#1126)
- `d` in Kotlin on a call to a local function named like a member (`fun swirl()` inside a function, then `swirl()`) jumps to the local function instead of the member (#1126)
- `d` in Java on a member reached through `this.` or `Outer.this.` jumps to the one the shape
  names: a name with no `(` after it to the field, not a method of the same name, and
  `Outer.this.x` inside an inner class to the outer class's field, not the inner class's
  namesake; `this.hopper.charge()` then follows the field's type (#1127)
- `d` in Java on a default method of an implemented interface jumps to it: `crank()` inside a
  class that implements `Turnable` without overriding `crank`, and `Turnable.super.crank()`,
  where it offered every override in the project (#1128)
- `d` in Java on a member of an element taken out of a collection written with its element type
  (`stones.get(0).turn()`, `stones` a `List<Stone>`; also `getFirst`, `peek`, `pop`,
  `orElseThrow` and the like on a `Deque`, `Queue` or `Optional`) jumps to the element type's
  member, where it offered every namesake (#1129)
- `d` in Kotlin on a member of a local initialized by a literal (`val note = "…"`, then
  `note.trimIndent()`) says there is no definition in the project instead of jumping to a
  project method of that name, and still jumps to the project's own extension on the literal's
  type (`fun String.steepness()`); a Java `var` initialized by a string reads the same (#1131)
- `d` in Kotlin inside a scope function follows the receiver it works on: a bare call or
  `this.` inside `with(x) { }`, `x.run { }` and `x.apply { }` jumps to the member of `x`'s type
  instead of the enclosing class's namesake, `it` inside `x.let { }` and `x.also { }` is `x`, and
  a member after `x.apply { }.` or `x.also { }.` is one of `x`'s type, where it offered a
  picker of every namesake (#1132)
- `d` in Kotlin follows a chain of project calls past its first call: `.water(3)` after
  `Recipe.Builder().grounds(2)` on the lines above, a local initialized by such a chain
  (`built.grounds`), and `Recipe.Builder().grounds(1).finish().water` jump to the member of the
  type each call returns, and a name destructured from a data class
  (`val (stroke, mesh) = plunger`, `for ((stroke, mesh) in plungers)`) has the type of the property at its position, where each
  offered a picker of every namesake (#1133)
- `d` in C# on a member called on another call's result of a .NET type, `sb.Append(name).Append("!")` on one line or over several, says there is no definition in the project instead of jumping to a project method of that name; a call's result of a project type leads to the member of the type the method returns, and a project extension method of that name is still found, also when its parameter list wraps after `(` (#1134)
- `d` in C# on a member of a local built by a chain of calls, `var made = new Brewer().Leaf("green").Build();` on one line or over several, or through a `using` alias of the type, jumps to the member of the type the last method returns instead of a picker of every namesake (#1135)
- `d` in C# on a member of a name bound by `foreach (var x in items)` over a list of one type, or by a deconstruction `var (a, b) = (new A(), new B())`, jumps to the member of that type instead of a picker of every namesake (#1136)
- `d` in C# reads nothing declared inside `#if false … #endif`, so a class there no longer makes `new Mug()` or a member of the real `Mug` a picker (#1137)
- `d` in C++ on a member called on another call's result, `maker.leaf("x").build().sip()`,
  `Maker{}.build().sip()`, `pour_mug().sip()`, or on a name declared `auto x = ` such a chain,
  jumps to the member of the type the call returns instead of opening a picker of every
  namesake (#1138)
- `d` in Dart on a name in a constructor's initializer list other than the field being assigned,
  as the right-hand `size` of `size = size ?? 0`, jumps to the constructor's parameter instead of
  the field (#1139)
- `d` in C++ on a member of a name bound by a range `for` over a `std::` container,
  `if (auto* x = dynamic_cast<T*>(..))`, a structured binding of a `std::pair` or `std::tuple`, or
  a lambda's init-capture `[x = T{}]` jumps to the member of its type instead of opening a picker
  of every namesake (#1140)
- `d` in C++ on a member of a name whose type is a `using` or `typedef` alias of a project class
  jumps to the member of that class, and `d` on a qualified alias name no longer offers a struct
  declared inside a function of another file (#1141)
- `d` in C# on a parameter of a member written on one line, `int Pour(int size) => size`, in a class with a primary constructor that has a parameter of that name, jumps to the member's parameter instead of the constructor's (#1142)
- `d` in C++ inside a lambda on a name its init-capture binds, `[cup = Stove{}]() { return cup.sip(); }`, jumps to the capture instead of an outer local of that name, and no longer to a member of that local's type (#1143)
- `d` in C++ on a member of a name whose type is a `using` or `typedef` alias of a `std::` type
  (`using Cups = std::vector<int>; cups.size()`) says it is outside the project, rather than
  jumping to a project method of that name (#1144)
- `d` in TypeScript and JavaScript on a member of a string, an array, a `Map` or a `Promise` (`words.join(" ").trim()`, `text.trim()` on `text: string`, `cups.get(…)` on a `Map`, `Promise.resolve(…).then(…)`) says it is a builtin with no source instead of jumping to a project member of that name (#1145)
- `d` in TypeScript and JavaScript on a call of a function declared further down inside the calling function (`function inner()` below its use) jumps to that declaration instead of offering it beside every other file's function of that name (#1146)
- `d` in TypeScript and JavaScript on a name reached through a namespace re-export (`export * as parts from "./lever.mjs"`, then `parts.Shower` or a parameter typed `mesh.Strainer`) jumps to its declaration instead of a picker of everything of that name (#1147)
- `d` in TypeScript and JavaScript on `this.member` inside a class expression (`const Cup = class Mug { … }`, or `= class { … }`) jumps to the class expression's own member instead of a picker of every member of that name (#1148)
- `d` in JavaScript and TypeScript on a member of `self` or `that` bound by `const self = this;` (`self.bar` in a nested `function`) jumps to the member `this` has there, a constructor function's `this.bar = bar;` included, instead of finding nothing (#1149)
- `d` in JavaScript on a name taken from a module whose `module.exports = { …, ...require("./roast.cjs") }` re-exports another module jumps to its export there (`exports.darken = function`) instead of finding nothing (#1150)
- `d` in Python on a member of a value the standard library holds says "builtin, no source" instead of jumping to a project method of that name: a name assigned from a method of a `str` (`text = raw.strip()` then `text.split()`), a string literal and calls on it (`" ".join(words).split()`), the file of `with open(...) as handle`, and a module of the standard library (`os.path.join`), and an element of a list summed from such values (`parts = text.split(",") + words.split()`, then `[p.strip() for p in parts]`) (#1151)
- `d` in Python follows a chain of calls through each call's declared return type (`make_brewer().leaves(1).build().size`), a builder written one call per line (`.leaves(3)` under `Brewer()`), and a name assigned such a chain, instead of a picker of every namesake (#1152)
- `d` in Python follows a receiver typed through a module-level alias of a class (`Machine = Brewer`, `machine: Machine`) to the class's member, instead of a picker of every namesake (#1153)
- `d` in Python on a member of a name with a declared type that is reassigned from its own member (`cup = cup.next` in a loop) lands on the declared type's member, instead of a picker of every namesake; on the `cup` to the right of that `=` it offers both the parameter and the assignment, which reaches it on the next turn of the loop (#1154)
- `d` in Python on a member of a value taken out of a typed `dict`, by `.items()`, `.values()` or `.get()`, lands on the value type's member, instead of a picker of every namesake (#1155)
- `d` in Python on a name read in a class body (`warm = heat + 1` under `heat = 80`) lands on the class attribute above it, not on a module-level namesake (#1156)
- `d` in Python on a member that the receiver's class and its bases, all in the project, do not declare says "no definition" instead of jumping to another class's member of that name (#1157)
- `d` in Python on a call of a function the module declares at top level jumps to it, no longer a picker beside another module's function of that name that this one does not import (#1158)
- `d` in Ruby on a core method of a string, a hash or an array whose class is plain from the code
  (`raw.to_s.strip`, `text.upcase` on `text = raw.to_s.strip`, `{ a: 1 }.dig(:a)`,
  `File.basename(raw).chomp`) says it is a builtin with no source instead of offering a project
  method of that name; a method the project adds to `String` by `refine` or a reopened class still
  jumps (#1159)
- `d` in Ruby follows a chain of calls whose methods end in `self` or `Cup.new(..)`, written on
  one line (`Brewer.new.leaves(1).build.sip`) or one call per line (`.leaves(3)`, `.build` on lines
  of their own), and a local assigned from such a chain, instead of a picker of namesakes (#1160)
- `d` in Ruby on a method of a local assigned once from `Const.new(..)` jumps to that class's
  method, through `kettle&.cold`, a `tap { |k| k.cold }` block parameter, a constant alias
  (`Urn = Samovar`, then `Urn.new(1).pour`) and `cup = cup.next_cup`, instead of a picker of
  namesakes (#1161)
- `d` in Ruby on the right-hand name of `x = x.y` jumps to the local that line assigns, not to a
  method of that name; `x = x() + 1` still goes to the method (#1162)
- `d` in Ruby on `super` jumps to the method it calls, in the class's included modules (the last
  included first) and then its superclass, and on a member of a `Struct.new(:color)` value
  (`Leaf.new("g").color`) to the `:color` of that `Struct.new` line (#1163)
- `d` in Rust on `Alias::new(..)` through a `type Alias = Type;` goes to `Type::new`, rather than
  opening a picker of every `new` in the project (#1164)
- `d` in Rust on a method of a project trait called on a string (`"oolong".sniff()`, or a local
  holding a string literal) goes to the trait's `impl … for str`, rather than to the trait's
  declaration (#1165)
- `d` in Rust on a call of a function goes to it when a closure earlier in the function has a
  parameter of the same name (`|gulp: u32| gulp + 1`), rather than opening a picker (#1166)
- `d` in Rust on a method of a value whose type is named through an alias, `use self::pantry::Sheet` re-exporting `Leaf as Sheet` or `type Tin = Leaf`, jumps to the type's own method, not to the trait default it overrides (#1167)
- `d` in Swift on a member of a name bound by `for (i, x) in xs.enumerated()`, by `let (a, b) =
  pair` or of `$0` in `xs.map { $0.member }` jumps to the member of the element or tuple item's
  type rather than offering every namesake (#1168)
- `d` in Swift on a class method reached through a subclass (`Gyokuro.make()`), on a member of
  its result, and on a member past the second call of a chain (`Whisk().sift(1).finish().taste()`)
  jumps to the declaration rather than offering every namesake (#1169)
- `d` in Swift on `super.member` in an extension of a subclass jumps to the superclass's member
  rather than offering every namesake (#1170)
- `d` in Swift on a member of a value typed through a `typealias` declared in each arm of `#if`
  offers the member of every arm's type, not every namesake in the project (#1171)
- `d` in Swift on a call outside a function no longer offers a `func` nested inside that function, which is not visible there (#1172)
- `d` in Swift on a member of a constructor's or a method's result, `Bowl(froth: 1).taste()`, jumps to that type's member instead of a picker of every namesake (#1173)
- `d` in PHP on a member of a method call's result (`$leaf->steep()->pour()`, a builder chain, `$cup = $cup->steep()`) follows the declared return type instead of offering every namesake (#1174)
- `d` in PHP on a variable bound by array destructuring of `new` (`[$a, $b] = [new A(), new B()]`) takes its element's class (#1175)
- `d` in PHP on a trait method renamed by `as` in a `use` block jumps to the trait's method instead of saying "no definition" (#1176)
- `d` in PHP on a method of an anonymous class (`new class extends Leaf { … }`) jumps to its own method instead of a picker of every namesake (#1177)
- `d` in PHP on a class imported by a group `use`, `use Shop\Tea\{Leaf, Oolong as Dark};`, jumps to the class, and a method of a variable it constructs to that class's method, not to a picker of every namesake (#1178)
- `d` in PHP on a method of a variable constructed from a class outside the project, `$when = new DateTimeImmutable()`, looks in `vendor/` as for a typed parameter, and says "no definition" when the class is not there, instead of jumping to a project method of that name (#1179)
- `d` in Bash no longer offers a function-shaped line inside a multi-line single-quoted string, the `: '…'` block comment or a `usage='…'` value, as a declaration (#1180)
- `d` in Bash on the `$leaf` of `local leaf=$leaf` (or `${leaf}`) jumps to the outer `leaf` instead of offering a picker of one row as if the cursor sat on the declaration (#1181)
- `d` in Bash on a command named like a project variable, `date +%s` beside `date=monday`, says "no definition" instead of jumping to the variable, and on the name after `export -f` offers functions only (#1182)
- `d` in Bash on a variable assigned by `printf -v stamp …` jumps to that line instead of saying "no definition" (#1183)
- `d` in Ruby on `new` of a class with no `initialize` of its own (`Samovar.new(1)`, or its alias `Urn.new(1)`) lands on the `initialize` Ruby calls, from an included module or a superclass, instead of saying "no definition" (#1185)
- `d` in PHP on a member called after a method declared `: self`, on an object of a subclass, jumps to the member of the class declaring that method, as intelephense does, instead of a picker of every namesake; a `: static` step still follows the object's own class (#1186)
- A library's file, under `.venv`, `site-packages`, `node_modules` or a `bazel-*` folder, opens
  read-only (`outside the project`) from the command line, the tree, `o` and `d` alike, before
  any `d` has looked for libraries: a stray key no longer autosaves into an installed package. A
  package linked in with `npm link` is read-only too; open its own folder to edit it (#1199)
- A review folder with a file you edited or added in it is no longer deleted, edits and all, by the sweep of folders no merl has opened for 14 days or whose branch is gone: the sweep leaves it until it is clean (#1200)
- `d` in Go on a member of a local assigned from a chain of method calls, `mug := NewBlend().Leaf("green").Build()`
  on one line or over lines ending in `.`, lands on the method of the chain's last result type, as gopls does,
  instead of a picker of every namesake (#1201)
- `d` in Go on a member of a name bound by a three-clause `for` header, `for i, cup := 0, (Stove{}); i < 1; i++ {`,
  lands on the method of the bound value's type, as gopls does, instead of a picker of every namesake (#1202)
- `d` in Go on a member of a parameter typed by a type parameter, `t T` under `[T Sipper]`, lands on the member of
  its constraint, as gopls does, instead of a picker of every namesake (#1203)
- `d` in Go on a member of a generic function's result, `First(mugs).Sip()` under `func First[T Sipper](xs []T) T`,
  lands on the member of the type the arguments give `T` (`Mug.Sip`), as gopls does, instead of a picker of every
  namesake (#1203)
- `d` in Go on a member of a value returned by a package whose source merl does not read, `f, _ := os.Open(name)`
  then `f.Close()`, `time.Now().Weekday()`, `strings.NewReader("x").Len()`, says there is no definition in the
  project instead of jumping to a project method of the same name; a call given an argument of a project type,
  `slices.Max(mugs).Sip()`, still offers the project's namesakes, since a generic function may return that type
  (#1204)
- `d` in C on a name that is both a `struct` tag and a function lands on the tag after `struct`, `union` or `enum`
  and on the function before `(`, as clangd does, instead of a picker of both (#1205)
- `d` in C on a designator in the initializer of a declared struct, `.next` in `struct carafe c = { .next = 0 };`,
  lands on the field of that struct, as clangd does, instead of a picker of every field of that name (#1206)
- `d` in Lua on a method called on a string a standard library call returns, `tostring(v):upper()` or `string.format(..):lower()`, no longer jumps to a project namesake of that method (#1207)
- `d` in Lua on a method called down a chain of methods that `return self`, `Gaiwan.new(2):soak(5):unfold()` on one line or over several, or through a local set from such a chain, jumps to that table's method instead of opening a picker of every namesake (#1208)
- `d` in Lua on the label of `goto continue` jumps to its `::continue::` in the enclosing blocks of the same function, instead of saying there is no definition (#1209)
- `d` in Go on a member of a local typed by a package outside the project, `var sb strings.Builder` or `new(bytes.Buffer)`, no longer jumps to a project method of that name when the package is not read (#1210)
- `d` in C on a member of a value whose struct the project never declares, `struct tm *t` or `div_t d`, no longer jumps to a project struct's field of that name (#1211)
- `d` in C on the label of `goto` lands on the label, not on a local of its name (#1212)
- `d` in Lua on a member of the standard library, `string.format`, `table.insert` or `("cup"):upper()`, says "no definition" instead of jumping to a project function of that name, unless the project patches the library itself (#1213)
- `d` in Lua on a call written above the `local function` of its name no longer jumps to that local, which does not reach back (#1214)
- `d` in Lua jumps to the method through a class a module hands on as `M.Gaiwan = Gaiwan`, through a subclass made by `setmetatable({}, { __index = Base })`, and through a local that shadows its module on its own line, `local gaiwan = gaiwan.Gaiwan.new(1)`, instead of a picker (#1215)
- `d` in Dart on a member of a `String`, `StringBuffer` or other `dart:core` value, `name.trim()`, says "no definition" when the SDK is not found, instead of jumping to a project method of that name; a project extension on the type or one of its supertypes (`on Iterable<T>`, `on Object`) still answers (#1216)
- `d` in Dart on a call inside a class whose body declares that method jumps to the method, not to a picker with top-level functions of its name (#1217)
- `d` in Dart on a member of a call's result types it by a top-level function's written return
  type, a constructor call at the head of a chain, and a local set from a chain of calls, where it
  opened a picker of every namesake or jumped to an unrelated one (#1218)
- `d` in Dart finds a name bound by a list pattern, `final [one, ...rest] = chawans;`, and types
  `one` by the list's written element type, where it said "no definition" and a member of it
  opened a picker (#1219)
- `d` in Dart types a parameter written as a bounded type parameter, `<T extends Chawan>(T t)`, by
  its bound, where a member of it opened a picker of every namesake (#1220)
- `d` in Dart types a local made from a class reached through a prefixed import of a library that
  re-exports it, `barrel.Whisk()`, where a member of it opened a picker of every namesake (#1221)
- `d` in SQL on a column a table takes from another through `INHERITS (parent)` or `LIKE parent` jumps to the column in the parent's `CREATE TABLE`, instead of saying "no definition"; a column the table declares itself still wins (#1222)
- `d` in SQL on a column in an `INSERT`'s `ON CONFLICT (…)`, its `DO UPDATE SET col =`, `EXCLUDED.col`, a `RETURNING` list, `CREATE INDEX … ON t (col)` and `COMMENT ON COLUMN t.col` jumps to the column in that table, instead of saying "no definition"; a subquery there keeps its own tables (#1223)
- `d` in SQL on an unquoted column takes the unquoted column of its name, and a quoted one its exact spelling, where a table declares both `"Lid"` and `lid`: `lid` no longer lands on `"Lid"` (#1224)
- `d` in SQL on a name inside a `LANGUAGE sql` function body jumps to the column of the statement's table where it has one, as PostgreSQL resolves it, instead of to the function's parameter of that name; a `plpgsql` body keeps the parameter (#1225)
- `d` in SQL no longer jumps to a `CREATE` that only a dollar-quoted string holds inside a function's dollar-quoted body (`$body$ … $$ CREATE TABLE … $$ … $body$`): a dollar quote of another tag inside a body is read as a string up to its own tag (#1226)
- `d` in SQL reads block comments as nesting, as PostgreSQL does, so a `CREATE TABLE` inside a nested `/* /* */ … */` is no longer a definition; a file with no `*/` left over once each comment ends at its first `*/` (as MySQL and SQLite read it) keeps reading them so, and a `*/` inside a string or a `--` comment counts for neither (#1227)
- `d` in SQL on a name the statement itself declares lands on that declaration instead of saying "no definition": an output alias in `ORDER BY` (with or without `AS`), a name in a column alias list (`FROM samovars AS s (x, y)`), a `WINDOW` name after `OVER`, and a column of a CTE in the `SELECT` that reads it; a table's column still lands on the table, and so does an `INSERT` target column, and a PL/pgSQL variable keeps its name (#1228)
- `d` in SQL reads a column after a select modifier (`SQL_NO_CACHE`, `HIGH_PRIORITY`, `STRAIGHT_JOIN`, `DISTINCT ON (…)`, `TOP 5 WITH TIES`) as the table's, not as an alias of the modifier (#1228)
- Opening a review again no longer throws away the edits you made in its folder: a folder with edits stays at its commit, edits and all, and the review says `behind origin/BRANCH` (or `diverged from`), as your own checkout does; a folder with no edits moves to what was pushed, as before (#1229)
- `d` in Rust on a method of a standard library value that the toolchain's sources do not answer (`v.windows(2)` on a `vec![…]` with no sources installed) no longer jumps to a project trait of the same name that has no impl for that type: it says there is no definition. A project trait implemented for the type (`impl Sniff for str`, `impl<T> Panes for [T]`, a blanket `impl<T> Panes for T`) still answers (#1232)
- `d` in SQL finds a plpgsql variable declared under `DECLARE`, in a function or a `DO` block, and an output name of `RETURNS TABLE (…)`; the same name declared in two nested blocks gives the picker (#1234)
- A commit you made inside a review's folder (`merl -r feat`) stays there when you open that review again, as an edit does, instead of being left on no branch; if `feat` moved on meanwhile, the review says `diverged from origin/feat`. A folder at a tip that was force-pushed away still moves to the new one (#1237)
- `d` in a plpgsql function lands on the column, not on a parameter of its name, in an `INSERT INTO t (x)` column list, an `UPDATE … SET x =` target and a body under `#variable_conflict use_column`, as PostgreSQL reads the name (#1239)
- `d` in SQL finds a column qualified by the table an `UPDATE` targets, or by its alias (`UPDATE t SET … WHERE t.x`), as it does for a `FROM` item (#1240)
- `d` in a plpgsql function lands on the column, not on a parameter or variable of its name, in an `UPDATE … SET (a, b) =` list, a `SET x[1] =` or `SET x.f =` target, and a `MERGE`'s `UPDATE SET` and `INSERT (…)` column list (#1245)
- `d` in C++ on the name of a constructor or destructor defined inside its class (`Harness() : constructor_(nullptr) {}`) stays on that definition, as on a method defined in its class, instead of jumping to the `class` line (#1248)
- `d` in C++ on the name of a constructor defined out of its class (`Key::Key(int a, int b) {}`) lands on the declaration of that overload in the class instead of another overload's definition, and on a delegating call (`Steeper() : Steeper(500) {}`) on the one constructor taking that many arguments, at its definition out of the class when the project has exactly one (as clangd does); where more than one could take them, or no declaration has the definition's spelling, it answers as before (#1248)
- `d` in C++ on a delegating call in a constructor defined out of its class (`Spout::Spout() : Spout(500) {}`) lands on the one constructor of that class taking that many arguments, as it already did inside the class, when the class is written in the same file or in a header the file includes; where more than one could take them, it answers as before (#1248)
- `d` in C++ on a delegating call lands on the constructor's definition when it is written with its namespace spelled out (`pot::Beaker::Beaker() {}` outside `namespace pot`) instead of stopping at its declaration in the class, and no longer takes a namesake class's definition in another namespace for it (#1248)
- `d` in C++ on a base class's constructor called with its namespace in an initializer list (`Widget(int a) : ext::Widget(a, 0) {}`) no longer jumps to the derived class's own constructor of that many arguments (#1248)
- `d` in JavaScript on a member of a value a function returns under a JSDoc object type
  (`@returns {{socketPath: string}}`) lands on that key, as tsserver does, instead of a namesake
  field of an unrelated class found by name (#1249)
- `d` in Python on a local assigned in a function body stays on its line instead of jumping to a namesake elsewhere in the project, such as a pytest fixture of the same name (#1268)
- `d` in Go on a `:=` declaration no longer jumps to a namesake `:=` local of a function literal in another function, as if it were declared at package level (#1269)
- `d` in Bash on a variable read inside an `elif` or `else` branch no longer jumps to an
  assignment in an earlier branch of the same `if`, which never ran: it lands on the assignment
  above the `if` (#1270)
- `d` in C, C++ and Objective-C on `INFINITY` or `NAN` below `#include <math.h>` and `#include <float.h>` jumps to the definition clang's own `float.h` undefines and writes again, which is the one the compiler uses, instead of the SDK's `math.h` it replaces; a `math.h` included after `float.h` keeps its own (#1271)
- `d` in Swift on a parameter of a signature wrapped over several lines, or on a generic
  parameter (`class Kiln<Glaze: Sendable>`), answers as at a declaration, instead of jumping to
  a property or a type of the same name (#1272)
- `d` in Svelte, Vue and Astro no longer jumps to a namesake out of scope: a `{#each}` binding answers from its own block, not a sibling block's; a key at the start of a line in a TypeScript type literal (`locale: string;`, also in `.ts` and `.js` files) is its own definition, not a use of a later local of its name; and a bare name in a template that only a file the component does not import declares is offered in a picker rather than jumped to (#1273)
- `d` on a name imported from a module an installed dependency declares ambiently, such as SvelteKit's `$app/navigation` or `$app/state`, no longer lands on its import line as if the package were not installed: it opens the declaration in the dependency's `.d.ts`, or the source line its declaration map names (`goto` opens SvelteKit's `client.js`); a member of such an import (`page.data`) says "no definition" instead of jumping to the import (#1275)
- `d` on an Objective-C method's parameter, or on a parameter of a block or function-pointer typedef, stays on it instead of jumping to a namesake found by name in another file (#1276)
- `d` on a Sass variable lands on the `@each`, `@for`, `@mixin` or `@function` that binds it, instead of a namesake found by name in another file or "no definition" (#1277)
- `d` in Java on a member of a lambda parameter jumps when the chain the lambda is passed to says its type: `client.fetch(Post.class, name).map(post -> post.getSpec()…)`, a call declared to return `Mono<T>` / `Flux<T>` / `List<T>` …, or a name declared so, through `filter`, `doOnNext`, `switchIfEmpty`, `stream` and the like, instead of a picker of every namesake (#1278)
- `d` in PHP on a call of a Composer package's helper function, such as Laravel's `env(..)`, `config(..)` or `app(..)`, lands on the one global function a file Composer loads declares, instead of offering every `env` in `vendor/`; a call after `=>` or `?:` (`'queue' => env('DB_QUEUE')`) is read as a call (#1279)
- `d` in PHP on a method a class inherits from a package in `vendor/`, such as `$user->refresh()` on a Laravel model or `$this->error(..)` in a console command, lands on its one declaration up the package's parents and traits, instead of offering every `refresh` in `vendor/` or finding none; a trait listed on the second line of a `use A,` list is read, so its method is no longer passed over for the parent's (#1279)
- `d` in Dart on a member reached through a chain of fields or getters with no call in it, such as `uri` in `err.requestOptions.uri`, lands on the one declaration the chain's types lead to instead of offering every member of that name (#1280)
- `d` in C++ on a standard member overloaded only by `const` or `volatile`, such as `data()` of a `std::string`, `back()` of a `std::vector` or `load()` of a `std::atomic`, called on an object that is neither, lands on the overload C++ calls instead of offering both (#1281)
- `d` in C# lands on the member of a collection's element: a `foreach` variable over a call's result, the parameter of a LINQ lambda (`.Where(o => o.Buyer)`) and what `First()` / `FirstOrDefault()` return, where it offered a picker (#1282)
- `d` in an ESLint rule typed `/** @type {import('../types').Rule.RuleModule} */` on a member of its `context` (`context.report`, `context.sourceCode`) or of the `sourceCode` read from it (`sourceCode.getTokenAfter(node)`) jumps to its one declaration in the rule types or in `@eslint/core`, instead of offering every namesake in the project and `node_modules` (#1283)
- `d` in SQL on `NEW.col` or `OLD.col` in a trigger function jumps to the column of the table the function's trigger is on (`CREATE TRIGGER … ON t … EXECUTE FUNCTION f ()`), the trigger in effect at the cursor in a migrations folder, instead of saying "no definition"; a function run by triggers on several tables still says "no definition" (#1284)
- `d` in Ruby on an instance variable a controller action reads but never assigns, such as `@webhook` in `disable`, lands on the one `before_action` method that assigns it (`set_webhook`) instead of offering every assignment in the class (#1285)
- `d` in Swift on an implicit member passed as an argument (`Encoder(arrays: .indexed)`, `Boundary.mark(kind: .first)`) reads the type of the callee's parameter and jumps to its member, instead of a picker of every namesake, and answers none for a type from outside the project instead of jumping to a namesake of the project (#1286)
- `d` in an ESLint rule typed `/** @type {import('../types').Rule.RuleModule} */` on one of its own keys (`create`, `meta: { docs`) or on a listener method of the object its `create` returns (`onCodePathStart`) jumps to the one interface member that declares it, instead of offering every namesake in the project and `node_modules` (#1288)
- `d` in Kotlin lands on the member itself where it offered a picker of namesakes: a member of an `enum class` value, of the parameter of `Flavor.entries.forEach { flavor -> }`, of an outer lambda's parameter read inside a nested lambda or a call's arguments, and of a constructor parameter without `val` read in a property initializer; `string.name` after `import <pkg>.R.string` opens the resource (#1289)
- `d` in Lua lands on the member where it offered namesakes or found nothing: a field of a LuaLS `---@class`, through a `---@param`, a local function's `---@return` or the `---@class` above a required module's table; a method of the table a module function returns as `setmetatable({..}, { __index = _M })`; and a module member made by a call, `typedefs.uuid = Schema.define {` (#1290)

## [0.9.0] - 2026-10-18

### Added

- The status bar shows the time of day on its right edge, as LazyVim does, so a full-screen
  terminal keeps a clock in sight. It goes before the path would be shortened and while a `:`,
  `/` or `new:` prompt is open. `clock` in `~/.config/merl/config.toml` sets its format
  (`"%H:%M"` by default, `"%I:%M %p"` for 12 hours, `"%H:%M:%S"` with seconds) or turns it off
  (`clock = false`); a format merl cannot read stops it at start. (#761)
- A review's stop on a file renamed and edited heads the code pane with `old/path  →  new/path`,
  the changed part on the review's word tints, on every hunk of the file (#885)

### Changed

- `merl -r BRANCH` for a branch checked out nowhere opens it in a folder of its own, at what was
  pushed, and leaves your checkout, its branch and your uncommitted work as they were: reviews of
  two branches in two tabs keep their own trees. The next review of the branch reuses its folder,
  a key that edits code there says `read-only`, `d` into libraries reads your checkout's `.venv`,
  `node_modules` and `target/`, and a folder goes away by itself once its branch is gone from
  origin or no merl has opened it for 14 days (#215)
- A line folded with `f` says how many lines it hides: its chip reads `32 lines ⋯`, `1 line ⋯`
  for one; when the count does not fit the row, the chip stays a plain `⋯` (#634)
- Code is coloured as LazyVim colours it, from tree-sitter's syntax tree and the theme's Neovim
  colours, in Python, Go, Rust, Markdown, TypeScript, TSX, JavaScript, JSX, Bash, JSON, YAML,
  TOML, Lua, C, C++, Java, C#, Kotlin, Scala, Swift, Ruby, PHP, Elixir, Zig, HTML, CSS, XML, Dockerfiles,
  CMake, Protobuf, HCL, Terraform, INI, Nix, Scheme, Racket, Common Lisp, Emacs Lisp, R, Erlang, SQL, Vue, Svelte, GraphQL, nginx, GDScript, Starlark, Solidity, diffs and tree-sitter queries, with the code embedded in them (a fenced block,
  a regex, a `run:` script). Other files keep the colours they had. The hidden `tree_sitter =
  true` that turned this on early is gone: delete it from `~/.config/merl/config.toml`, where merl
  now stops on it. (#810)
- The default theme, `tokyonight-moon`, is tokyonight.nvim's Moon as Neovim paints it, where it
  shipped folke's Sublime file: the files merl does not colour with tree-sitter come closer to
  LazyVim too. (#812)
- In `--review`, `c` passes over the files ticked viewed in an earlier round, by `c` or `m`, and
  goes to the changed and the unread; a file changed since its tick is a stop again, and `C`
  still stops on every file. A reopened review opens on the first unticked file, or says `all
  files viewed`. (#824)
- Mermaid pictures in the Markdown preview (`p`) are drawn by merman 0.9: labels take more room
  and wrap sooner, a class diagram loses the rules between its name, fields and methods, and
  more diagrams draw (Temporal's sequence diagrams among them). A flowchart with a `{` in an edge
  label, which merman 0.7 drew anyway, now stays source. (#834)
- A Cmd+letter other than Cmd+C and Cmd+X does nothing, in terminals that pass it on: Cmd+O no
  longer opens the files list as `o`, nor Cmd+S starts a search as `s`. An Alt+Ctrl+letter whose
  Ctrl+letter merl does not bind does nothing too: Alt+Ctrl+Q no longer closes the `?` overlay, a
  picker or a prompt, clears the find or drops the selection as Esc. (#839)
- A colour theme's background for a piece of code is drawn behind it, as LazyVim draws it: the
  green and red tint under the added and removed lines of a diff or a patch (tokyonight, github,
  gruvbox, rose-pine, …), and tokyonight's tint behind Markdown headings and inline code. The
  cursor line's band yields to it, a selection paints over it, and in a review the added and
  removed lines keep their own tint over it, as Neovim's DiffAdd does. (#845)
- The status bar no longer ends with `? help`: the start screen lists `?` among its keys. (#857)
- `c` in a review, inside a hunk taller than the screen, stands on the hunk's first changed row
  not drawn yet before it moves to the next hunk; rows you scrolled past or found with `/` count
  as seen. A hunk that fits on the screen walks as before (#908)

### Removed

- F12 and Shift+F12, the VS Code aliases of `d` and `u`: press `d` and `u` (#921)

### Fixed

- `d` on a method of a `const trait` of Rust's standard library (`clone`, `default`, `into_iter`)
  finds the trait's method: first in the list, or the jump when that trait alone declares it (#514).
- While text is selected, the cursor line drops its band, as in Neovim's Visual mode: in
  github-light a selection on the cursor line no longer blends into it (#554).
- merl draws its own cursor in the theme's colours and hides the terminal's, so a light theme
  in a dark terminal, or a dark one in a light terminal, keeps a cursor you can see, over mosh
  too. Typing (an edit, a note, a picker's input) shows a block of a second colour instead of a
  bar (#558).
- `d` in a C# review no longer jumps to a namesake the branch deleted that C# could not mean: a
  property where only a type stands, an overload that cannot take the call's arguments, a member
  of another class, or a declaration in a project the file does not reference (#580).
- A MATLAB or Octave `.m` file is no longer read as Objective-C: merl tells a `.m` by its first
  99 lines, as Vim and Neovim do, so a MATLAB file gets MATLAB colours and `d`, `u` and `D` stop
  reading its lines with C's rules (#589).
- `d` in TypeScript on a method of an anonymous default class (`export default class extends
  Base {`) jumps to it through the receiver's type, where it offered every method of that name
  (#817)
- A theme that ships tree-sitter queries of its own colours code with them, as LazyVim does: Rust
  attributes, `crate`/`self`/`super` and lifetimes in github-dark and github-light, PHP's `<?php`
  and `$`, and the extra captures of alabaster, catppuccin, solarized, vscode, jellybeans,
  moonfly, nightfly and vesper (#819).
- `d` no longer crashes on non-ASCII text next to the word in an Erlang string, an R `pkg::name`,
  a Python statement or a component name (#863).
- Leaving a review note returns to the mode it was opened from: a note opened with `a` while
  reading goes back to reading, block cursor, however you leave it (an arrow, Backspace on an
  empty note, Ctrl+X, Ctrl+Z / Ctrl+Y), where it used to land in edit mode on the code (#881).
- Over mosh, or in any terminal without an alternate screen, quitting merl leaves an empty
  screen with the prompt at the top, where merl's last frame stayed with the prompt printed over
  it (#882)
- Find reaches a match past the dim `…` that ends a line longer than 20 KB: the cursor goes
  to it and the line is drawn on to 20 KB past it, where `/` said `0/9` and parked the cursor on
  the `…`; a hit of `s` there opens on the hit (#888)
- A find word that stops matching puts the cursor and the view back where `/` was pressed, as Vim, Neovim and Helix do; Enter on `no match` leaves the cursor there, no longer where the word's first letters last matched (#895)
- `d` on a method of TypeScript's anonymous default class (`export default class extends Base {`
  or `implements I {`) names the class after its import in the status line, `spin → Spinner.spin`
  where it said `extends.spin` (#896)
- `d` in SQL finds a CTE written with a column list or `AS MATERIALIZED`, stops reading a CTE
  inside a subquery as the table of its name after the subquery's closing bracket, and no longer
  jumps to a `CREATE` inside a string over several lines; in Dart it no longer jumps to a class
  inside a nested `/* */` comment (#931).
- `d` in a shell script tells a variable from a function of the same name: `$name`, `${name}`
  and `$((name))` lead to the variable, `name` run as a command to the function. It no longer
  jumps to a function from a case pattern (`name)`), from `command name` or `builtin name`, or
  from a `'$name'` in single quotes (#931).
- `d` on a name imported from a package of your own monorepo, in a review of a branch checked out
  nowhere, reads the reviewed branch's copy of that package as your checkout does, instead of
  jumping to a namesake in another dependency (#932)
- `d` in Go on a member of a name a multi-value `:=` or `var` declares (`k, err := Kettle{}, nil`)
  lands on its type's method, not a picker of every namesake: each name takes the value in its
  own position (#933).
- `d` in Go inside an `if` whose header declares a name again (`if k := (Teapot{}); …`)
  lands on the method of the header's value, not a picker of every namesake (#934).
- `d` in C# types a receiver whose class is `partial` over several files, has a namesake in another
  namespace, or has a declaration-shaped line in a comment or a string, so `kettle.Pour` lands
  on its own `Pour` instead of offering every `Pour` (#935).
- `d` in C# on a type name with a namesake in another namespace (`Stale.Kettle`, through a `using`
  alias or the enclosing namespace) goes to the one C# means, `d` on a `partial` class in `new
  Kettle(1)` goes to its constructor, and `new Stale.Kettle().Pour(4)` goes to that class's `Pour`
  (#935).
- `d` on `this.x` in C# no longer offers a local `x` of another method as a field (#936).
- `d` on a C# call with string or integer literal arguments goes to the overload whose
  parameters are exactly `string` or `int`, where the overloads have the same arity (#937).
- `d` in C# on a member of a lambda's parameter, in a lambda assigned to a `Func<…>` or
  `Action<…>` (`Func<Teapot, int> f = cup => cup.Pour(1);`), lands on the member of the
  delegate's parameter type instead of offering every member of the name (#939).
- `d` in C++ on a name in a member function's body looks in its class and the class's bases first:
  a base's field jumps there, a call offers that class's overloads only, not every namesake in
  the project (#940).
- `d` in C++ on an argument in a constructor's member initializer list (`: spout_(spout)`) jumps
  to the constructor's parameter (#941).
- `d` in C++ on the name of an out-of-class definition (`int Kettle::decant(int cups) const`)
  jumps to the declaration whose parameter list it repeats, not a picker of every overload (#942).
- `d` in C++ on a member of a receiver whose class has a namesake in another namespace
  (`stale::Kettle far; far.decant(1)`) follows the class the declaration names (#943).
- `d` in C++ on a type written with its namespace (`stale::Kettle`) or behind a namespace alias
  (`namespace bt = infuse; bt::Kettle`) jumps to the class in that namespace instead of offering
  its namesakes (#943).
- `d` in C++ on a call of an overloaded member picks the overload its plain arguments can reach:
  `cup.decant(1)` jumps to `decant(int)`, not `decant(const char*)`, and `decant("two")` the
  other way; arguments of an unknown type keep the picker (#943).
- `d` in C and C++ no longer offers a declaration that sits inside `#if 0` or `#if false`, which
  no build compiles (#944).
- `d` in C++ on an unqualified call from code outside a class looks the function up as C++
  does: in the innermost namespace around the call that declares it, through a `using X::name;`
  above it, and in the namespaces of its arguments' classes, so `steep(leaf)` with an
  `infuse::Leaf leaf` jumps to `infuse::steep` and `steep(4)` in global code to `::steep`; a
  `using namespace` or an argument of unknown type keeps the picker (#944).
- `d` in SQL on a table alias of a `FROM` or `JOIN`, with or without `AS`, finds the alias in its
  statement, and an alias named like a table no longer jumps to the table (#945).
- `d` in SQL on a schema-qualified name jumps to the declaration in that schema, not to a picker
  of every schema's namesake (#946).
- `d` in SQL on a name of a function's parameter, inside its `$$` body, finds the parameter
  instead of a table of that name (#947).
- `d` in Dart reads local scope: a parameter, a local, a local function, a loop or `catch`
  variable and a record or object pattern variable named like a field, a top-level function or an
  import prefix lands on its own declaration, not on the namesake (#948).
- `d` in Dart on a member reads the receiver's type where the code writes it: a typed
  parameter or local (`Teapot pot`), a local made by a constructor (`final k = Kettle.cold()`,
  also through an import prefix), the head of a cascade (`Kettle(1)..pour(2)`), `this` and
  `super` (through `extends`). It lands on that class's member, where it offered every
  class's namesake (#949).
- `d` in Dart on a named constructor through an import prefix, as `cold` in
  `stale.Kettle.cold()`, jumps to `Kettle.cold();` in the prefixed file when that constructor
  has no parameters and no body, instead of offering the namesakes of other classes (#950).
- `d` in Dart follows a plain import and a `part`: a name the file's library, its parts or its
  imports without a prefix declare is no longer offered beside the namesakes of a file imported
  only under a prefix, or of a file the library does not import, as `steep(1)` and
  `Kettle.cold()`. `Kettle` before `.cold()` is the class, not its constructor, and `d` on an
  import prefix, as `stale` in `stale.Kettle`, lands on its `import` line (#950).
- `d` in Lua no longer jumps to `local f = function` from the `f` inside its own value, where the
  local is not yet in scope (#951).
- `d` in Lua on a method of a receiver built by `X.new()` (which returns `setmetatable(…, X)`),
  or of `self` in `function X.m(self)` and `function X:m()`, jumps to `X`'s method instead of
  offering every namesake in the project (#952).
- `d` in Lua on a name the file binds with a top-level `local` (`local function pour`,
  `local Teapot = require(…)`, a `local later` that `function later()` assigns) jumps to that
  local instead of offering namesakes from other files (#953).
- `d` in Lua finds a module field assigned a local, as `M.steep = pour` (#954).
- `d` on a PHP function call (`steep(3)`, `\Shop\Tea\steep(3)`) jumps to the function PHP
  calls, by the `use function` imports, then the file's namespace, then the global one, instead
  of a picker of every namesake, methods included (#955).
- `d` on a PHP method call jumps to the receiver's own method when the code names its class: on
  `(new Kettle())->pour()`, on a variable assigned twice (the last assignment above wins, when
  it stands in the cursor's own block), on `$pot = $this->pot;` and on a variable a closure
  captures by `use ($pot)`, instead of a picker of every `pour` (#956).
- `d` on a Bash variable bound by `for name in`, `select`, `read` (`read -a` too) or
  `mapfile`/`readarray` jumps to that line of the same file instead of finding nothing (#957).
- `d` into a package of your own monorepo, in a review of a branch checked out nowhere, opens the
  reviewed branch's copy of it from a package's own `node_modules` and from Solidity and CSS
  imports too, instead of your checkout's copy or a namesake in another dependency (#960)
- `d` in Java on `new Name()` inside a class that declares a nested `Name` no longer jumps to
  a class of that name elsewhere in the package; it offers both (#961).
- `d` in Java and Kotlin on a member after `super.` looks in the class's direct base when the
  project declares it, so `super.rinse()` lands on the base's `rinse` instead of offering every
  override (#963).
- `d` on a Java or Kotlin call tells a typed receiver's overloads apart: in Kotlin by the number
  of arguments (defaults, `vararg` and a trailing lambda counted), and in both by string or integer
  literal arguments, which pick the overload taking exactly `String` or `int` / `Int` (#964).
- `d` in Java and Kotlin on a member of a freshly constructed object (`new Lid().pour(1)`,
  `Cosy().tilt()`) looks in the constructed class, and `new Lid()` inside a class that declares
  a nested `Lid` lands on that nested class or its constructor instead of offering the package's
  `Lid` beside it (#965).
- `d` in Java reads a parameter or local whose type is written with its package
  (`tea.stale.Kettle stale`), so `stale.pour` lands on that class's `pour` instead of offering
  every `pour` (#966).
- `d` in Kotlin on a member of `it` or of a lambda's parameter, in a `forEach`, `map`, `filter`,
  `sumOf` and the like over a collection whose element type is written (`glasses: List<Glass>`),
  looks the member up in that element type instead of offering every namesake in the project
  (#967).
- `d` in Kotlin inside a top-level extension function reads `this` as the receiver type: a bare
  call, `this.name` and `this@function.name` land on the receiver's member, which wins over an
  extension of the same name, instead of offering every namesake in the project (#968).
- `d` in Kotlin on a member of a `when` subject in its `else` branch reads the subject by its
  declared type, and a subject bound by `when (val x = ...)` gets the smart cast of its `is`
  branches, instead of offering every namesake in the project (#969).
- `d` in Kotlin on a name in a property's initializer that the primary constructor declares as a
  parameter, `private val vapor: Int = vapor`, jumps to the parameter instead of offering the
  property itself (#970).
- `d` in Python follows `global` and `nonlocal` to the module's or the enclosing function's
  variable instead of stopping on the statement, lands on a comprehension's or a lambda's own
  variable when it is used before its `for` (`[cup * 2 for cup in cups]`) instead of a
  module-level namesake, and finds the names a `match` case captures (`case [first, *rest]:`,
  `case {"heat": heat}:`, `case steep:` over an imported `steep`) (#974).
- `d` in TypeScript on a call of an overloaded method or function jumps to the overload signature
  whose number of parameters fits the call, as tsserver does, and never offers the
  implementation's line; when several signatures fit, the picker holds those (#975).
- `d` in TypeScript reads merged declarations: a member of an interface declared twice in one
  file, a name another block of the same `namespace` exports, and a call of a function merged
  with a namespace each land on their declaration, where they offered namesakes (#976).
- `d` in TypeScript reads type parameters: a `T` lands on the `<T …>` that declares it, and a
  member of a value typed `T`, or of `xs[0]` with `xs: T[]`, lands on the member of `T`'s
  constraint, where it offered every namesake. A property of a one-line object type alias
  (`type Blend = { leaves: number }`) is found too, also when a `const` shares the alias's
  name (#977).
- `d` in TypeScript on `this.member` inside a `function` that declares `this: Type`, and in the
  arrow functions inside it, jumps to that type's member, where it offered every member of that
  name (#978).
- `d` in Python on a class attribute read through the class name (`Kettle.material`) lands on
  the class's attribute, instead of a module-level function of the same name, when another
  module's `Kettle` is imported under an alias (`from tea.stale import Kettle as StaleKettle`)
  inside a block (#979).
- `d` in Python on a name two `from x import *` lines both export lands on the later module's
  declaration, the one Python binds, instead of offering both (#980).
- `d` in Python on a method of a class a `from x import *` brings in (`Teapot().pour()`,
  `teapot = Teapot()` then `teapot.pour()`) lands on that class's method instead of offering every
  method of the name (#981).
- `d` in Ruby finds a method declared by `define_method(:name)`, and `Klass.name` finds a method
  of a module the class `extend`s. A block parameter used on the block's own line (`{ |x| x + 1 }`)
  leads to the parameter, not to a method of its name, and `name()` with parentheses leads to the
  method even when a local shares its name (#982).
- `d` in Swift on a call of an overloaded method leads to the overload whose argument labels
  match the call (`pour(over:)`, `pour(_:)`), and on a constructor call such as
  `Cup(from: saucer)` to the one `init` whose labels match, no longer to the type (#983).
- `d` in Swift on a method a type takes from a protocol extension's default (`pot.steep()`, or
  `rinse()` inside the type) leads to that default, and on a receiver typed by a protocol
  (`any Brewing`, `some Brewing`) to the protocol's requirement, no longer offering every
  namesake by name (#984).
- `d` in Swift on a bare call inside a top-level function leads to the top-level function of
  that name, no longer offering a type's methods beside it: they need an implicit `self` the
  function does not have (#985).
- `d` in Rust on `Self` inside an `impl` jumps to the `impl` line, and on `new` of `Self::new` to
  the type's `new`, as `Kettle::new` does, instead of "no definition" and every `new` by name.
  Inside a `trait`, `Self` stays unanswered (#987).
- `d` in Rust on a trait's method called by path, `Pour::pour(k)` or `<Kettle as Pour>::pour(k)`,
  jumps to the method of the `impl Pour for Kettle`, as rust-analyzer does, instead of the trait's
  declaration or every `pour` by name. A type imported under another name (`use x::Teapot as
  Pot`) is read through the alias (#988).
- `d` in Rust on `self.m()` in a trait's default method jumps to the trait's own `m`, and on
  `t.m()` of a `t: &T` whose `T: Trait` (in `<…>` or `where`) to `Trait::m`, instead of every `m`
  by name. A method none of the bounds declares keeps today's answer (#989).
- `d` in Rust on a name nothing declares but a `macro_rules!` of the project does, through an
  invocation such as `vessel!(Caddy)` whose macro declares `struct $name`, jumps to that
  invocation instead of "no definition" (#990).
- `d` in Ruby on a method called on `Const.new(…)` jumps to that class's method, found as a bare
  call inside the class finds it (its reopenings, its `include`s, its superclasses), instead of
  offering every method of that name. A class the project does not declare, or one that defines
  `self.new`, still gets the list by name (#991).
- `d` in Swift on a parameter of a closure written on one line, `cups.map { water in water.ounces }`,
  lands on the parameter, not on a property of the same name (#992).
- `d` in Rust on a method a type declares itself and through a trait it implements, `kettle.pour()`,
  lands on the type's own method, which Rust calls, instead of offering both (#993).
- `d` on a member of a JavaScript constructor function's instance, or of `this` in its prototype
  methods, lands on its `this.name = …` or `Ctor.prototype.name = …`, and a member of a class
  assigned to `exports.Name` on its field (#1001)
- `d` on a type name inside a JSDoc `{…}` in a JavaScript file lands on its `@typedef`, class or
  constructor function instead of finding nothing (#1002)
- `d` on a JavaScript or TypeScript `var` declared again in a block of the same function offers
  every declaration, not only the first (#1003)
- `d` on a member of a JavaScript class that declares a field and a method of one name lands on
  the field, which shadows the method, instead of the method; when the method is declared first,
  it offers both (#1004)
- `d` in a review no longer drops a deleted definition when the branch has a comment or a string on the line of the same number (#1006)
- `d` on a JavaScript function or class a CommonJS module assigns to `exports.name` lands on that
  assignment, from a destructured `require`, an import, `mod.name` and `exports.name` alike (#1007)
- `d` on a JavaScript or TypeScript default import whose module ends in `export default Name;`
  lands on the `Name` the module declares, not on the export line (#1008)
- `d` in a review no longer drops a deleted TypeScript or JavaScript definition whose head runs over several lines because of what the branch now has on the lines below it (#1012)
- `d` in a review tells apart the overloads of a TypeScript function the branch deleted by the
  call's arity, as it does for live ones, where it offered every overload in a picker (#1014)
- `d` in C++ on a qualified `ns::Name` jumps to the one `Name` declared in `ns`, also when another file opens `namespace ns {` again or writes `using namespace ns;` (#1019)
- `d` in C and C++ on a call inside a one-line function (`int f() { return g(6); }`) jumps to `g`'s definition instead of offering its declaration beside it (#1020)
- `d` on a parameter of a C++ operator (`bool Cmp::operator()(int pour) const`) lands on the
  parameter, not on a picker of the functions sharing its name (#1029)
- `d` in C no longer jumps to a function of another file made `static` through a macro
  (`#define local static`, as zlib writes it), and on a call in that file lands on it (#1030)

## [0.8.5] - 2026-10-13

### Added

- `o` remembers the files you open, 200 per project (per worktree, in `.git/merl/recent`), across
  restarts, as VS Code's Quick Open does. With nothing typed it lists only them, the open file
  first and the cursor on the one before, so `o` Enter goes back there; typed, the files whose
  name matches come first under `recently opened`, then the project as before under `file
  results`. `--review` keeps its order. (#406)

### Changed

- `--review`: the panel's row of the file in view keeps the selection colour while the code has
  the keys, so each `c` into the next file shows in the panel. (#738)
- `dracula`'s cursor line is its Neovim original's again, `#424450`, where #66 had moved it by
  hand. (#801)
- The chrome takes the theme's Neovim colours, as LazyVim draws them: after `/`, `n` or `N` the
  match under the cursor is in `CurSearch` and the other matches in `Search`; the status line is
  `StatusLine`, the file path at its left in its text colour and bold, the line numbers `LineNr`,
  the cursor line's number `CursorLineNr`, the cursor line `CursorLine` and the selection `Visual`.
  Themes without Neovim colours (`shokunin-*`, `lucerna`, `seneca*`, a `.tmTheme` of your own
  without its `.groups.json`) draw the match under the cursor a shade stronger than the others, and
  the path in the accent. (#796, #813)
- The Markdown preview (`p`) keeps each heading's `#` … `######` in front of its text, in the
  heading's colour, so every level is told apart, as glow and LazyVim show them. (#765)
- A Ctrl+letter merl does not bind does nothing, wherever letters are keys (the code, the tree,
  `--review`, editing, the `?` overlay): Ctrl+Q no longer quits, and Ctrl+T, Ctrl+W and Ctrl+P no
  longer act as `t`, `w` and `p`. Typing in a prompt or a picker keeps its Ctrl+A, Ctrl+E, Ctrl+U
  and Ctrl+W. (#699)

### Fixed

- In `--review`, `c` / `C` after opening another changed file (`o`, a search, `d`) go back to the hunk you left instead of walking on from that file; `Enter` in the tree moves the walk to the file it opens (#855).
- In `--review`, a jump (`d`, `D`, `s`, `[`, the tree, a picker) into a file renamed without changes shows its code; only the `c` / `C` walk stops on the rename screen (#759).
- `d` on a Go method promoted through embedded structs jumps to the shallowest one, as the compiler picks it, instead of the first found down the first embedded field; two at the same depth offer every namesake (#822).
- In `--review`, cutting a line above a changed line at the end of the file no longer crashes merl (#831).

## [0.8.4] - 2026-10-11

### Added

- `p` previews more than Markdown: a `.csv` or `.tsv` file as a table with its first row bold,
  a `.jsonl` or `.ndjson` file as its records, each pretty-printed and highlighted with a rule
  between them, and a `.mmd` or `.mermaid` file as its diagram, where merl draws Mermaid. The
  file is read whole in the background, the status bar saying `[parsing]`, and the preview opens
  when it is done; a file the parser cannot read whole stays as source and the status bar says
  why (`p: line 41 is not JSON`). On any other file `p` says `no preview for .xyz`. (#763)
- Two themes of merl's own with almost no syntax colours, for prose and for a review where
  colour gets in the way: `seneca` and `seneca-light`, text in one grey and comments in a darker
  one, and the dark `lucerna`, which adds brighter keywords and a bronze for definitions and the
  chrome. (#775)
- `f` folds Objective-C, `.m` files and the `.h` headers that hold Objective-C, where it said
  `no fold rules for .m`: on top of C's folds, an `@interface`, `@implementation` or `@protocol`
  to its `@end`, a method, a method declaration or `@property` wrapped over lines, a block, an
  `@[…]` or `@{…}` literal, `@try` with its `@catch` and `@finally`, and `@autoreleasepool`.
  (#625)
- Pictures, where merl draws Mermaid (Ghostty, kitty, WezTerm): a PNG, JPEG, GIF, WebP, BMP, ICO
  or TIFF file opens as the picture, centred in the code pane, shrunk until it fits and never
  enlarged, its transparent parts over a grey checkerboard, and its size, `1185×960`, in the
  status bar where the line and column stand. A GIF or an animated WebP plays in a loop. `p` on
  an SVG draws it, `p` again shows its source. The Markdown preview draws a local image that
  stands on its own line, `![alt](path)` or an `<img>` tag with its `width` and
  `align="center"`, taking the theme's variant of a `<picture>` or of `#gh-dark-mode-only`;
  images from the web and inside a sentence stay `▣ alt`. A file merl cannot read whole stays
  as before and the status bar says why (`AVIF not drawn`); a terminal that draws no pictures
  names it in the note, `PNG 1185×960, not shown`. (#760)
- `f` folds Elixir (`.ex`, `.exs`), where it said `no fold rules for .ex`: a `do` … `end` block,
  an `fn` … `end`, a `case` or `fn` clause through its body, a call's arguments wrapped over
  lines, `@doc """` and a list, map or tuple. (#626)
- `f` folds RBS signatures (`.rbs`), a `class`, `module` or `interface` to its `end`, and zsh
  (`.zsh`, `.zshrc`), as shell plus an anonymous function `() {` and `{ … } always { … }`,
  where both said `no fold rules`. (#626)
- `f` folds XML (`.xml`), where it said `no fold rules for .xml`: an element from its opening
  tag to its closing one, and a comment over several lines. (#627)
- `f` folds Dart (`.dart`), where it said `no fold rules for .dart`: a class, enum or extension
  with its annotations, a function body in braces or after `=>`, a block, a `switch`, a call's
  arguments, a list, set or map literal and a string over several lines, and a run of imports.
  (#625)
- `f` folds Scala (`.scala`, `.sc`), where it said `no fold rules for .scala`: a class, trait or
  object with its annotations, a `def` or `val` through its body, a wrapped `import`, `for`,
  `while`, `try` and `match`, and a block passed to a call (`xs.map { x =>`). (#625)
- `--review` with pictures: a changed image shows its old picture on the left in a red frame and
  its new one on the right in a green frame, each with its size under it, `960×468`; an added
  image stands alone in green, a deleted one alone in red. `c` and `C` stop on them. A side merl
  cannot read whole shows its note in its frame and the status bar says why. Where no pictures
  are drawn, images stay `binary file, not shown` and the walk passes them. (#769)

### Changed

- `--review`: a file renamed without changes shows, where its text would be, the old and the
  new path with the part that changed on the review's word tints
  (`app/util/text.py  →  lib/text.py`), `renamed, no changes` and `c  next file`, as GitHub and
  GitLab hide its text; the line breaks in two when the pane is too narrow. Keys that act on the
  text do nothing there; `c`, `C`, `o`, `s`, the panel, `?` and `q` work as anywhere. (#746)

### Fixed

- `f` in Swift no longer folds the parameters of a function named in backticks, ``func
  `default`(``; in PHP a `#` comment right after a word, `$y# note }`, no longer ends the block
  at its `}`, and an anonymous class, `new readonly class extends Base {`, no longer folds as a
  declared one. (#625)
- `f` no longer crashes merl in a C or C++ file whose last word is `do` or `try`, as a file left
  half-written ends. (#756)
- `f` in Scala 3 code without braces folds as far as Neovim does: an `object X:`, `class` or
  `trait` with an indented body, a definition closed by an `end` marker, a `match` or `.match`
  with its cases on the lines below, and a body after `new X:`, where the fold stopped short or
  ran on; a wildcard import, `import a.*`, no longer folds the lines after it. (#774)
- `f` in Scala 3 folds as far as Neovim does where it stopped after a line or ran on: a `for`,
  `while`, `try` or `catch` alone on its line, `for a <- xs; b <- ys yield`, a `val x =` whose
  body goes on in `||` or `&&` lines, a `match` inside a `case` arm, a guard on the line under
  its `case`, a class whose parameters wrap onto the next line, a `val` inside a lambda, a
  definition after `x: @unchecked`, and names such as `Boolean_||`. (#780)
- `d` in C++ finds the members of a class whose head carries a block comment,
  `class Box /* api */ {`, as in any other class, where it said `no definition`. (#782)
- `d` in C# on a name a deconstruction declares, `foreach (var (left, right) in pairs)` or
  `(var a, int b) = Split(x);`, jumps to the deconstruction instead of a field of the same name
  or nowhere. (#784)
- `d` in Rust on a method of a value made by a function that bounds a closure in a `where`
  clause, `where F: Fn() -> Sled`, jumps to the method of the type the function returns, not of
  the closure's. (#785)
- `d` in Rust on a method of a value whose type a `use crate::…`, `use super::…` or `use
  self::…` brings in jumps to that type's method, where it offered every method of the name.
  (#783)
- `d` in Elixir on the parameter of an `fn` opened at the end of a one-line `def`, `def run(xs),
  do: Enum.map(xs, fn x ->`, jumps to that `fn` on the lines below it, not to a function of the
  same name. (#786)
- `d` in Java on a method called with a text block as its only argument, `fit("""…""")`, jumps
  to the overload of one parameter, where it offered every overload. (#788)
- `d` in Java and Kotlin on a parameter or local of a function, read inside a class declared in
  that function, jumps to it, where it said `no definition`. (#787)
- `d` in Ruby on a name a comment mentions after a paren-less `def`'s parameters, `def lash
  fore, aft # scupper`, no longer takes the name for a parameter of that `def`. (#789)
- `d` in Ruby on a method a superclass or an included module declares reads that parent as Ruby
  does: `Base` in `class Cart < Base` inside `module Shop` is `Shop::Base`, where it could jump
  to another `Base` of the project, `Billing::Base`. A concern's class method, `Bulletin.deliver_all`,
  no longer counts for a class that does not include the concern because another class of its
  file does. (#793)
- `d` in TypeScript and JavaScript on a name imported through a `baseUrl` that the tsconfig
  inherits by `"extends"` jumps to its definition, where it stopped at the import as if the
  module were a missing npm package. (#790)
- `d` in Python on a parameter where its `def` declares it, `def go(limit):`, offers what else is
  named so in a list instead of jumping to a variable of that name in another file, as it did
  for a parameter with a default; on a keyword argument after a `lambda:`, `lambda: go(limit=1)`,
  it lands on the parameter of `go`. (#791)
- `d` in Python on a Django setting assigned under a module-level `if`, `else` or `try`,
  `settings.CACHE_DIR` with `if DEBUG:` then `    CACHE_DIR = "cache"`, jumps to it in the
  project's settings module, where it said `no definition`. (#792)
- `d` in TypeScript on a method declaration no longer offers, as its implementation, the method
  of a class whose base is imported through more than four `export * from` barrels: such a base
  may be another class of the same name, and the method is now offered by name. (#794)

## [0.8.3] - 2026-10-07

### Added

- The tree marks a file changed since the last commit with `M` and a new one with `A`, staged or
  not, in the review panel's column before the name, and follows the disk as an agent writes
  (#402).
- `p` draws a Markdown file's Mermaid diagrams as pictures, in the theme's colours, in place of
  their source, in terminals that draw pictures (Ghostty, kitty, WezTerm; not inside tmux). A
  diagram wider than the pane shrinks to it, down to half its size; a wider one, one the renderer
  cannot read, and every diagram in other terminals stay their source. Building merl needs Rust
  1.95. (#727)
- `d` on a C++ member reads the class its receiver is declared as: `key.size()` with a
  `const Slice& key` lands on `Slice::size` (`via key: Slice`) instead of offering every `size`
  of the project. The receiver is a parameter, a local (`auto x = new T(…)` included), a field
  of the class the method is in, or `this`; `std::unique_ptr<T>` is `T`, a member the class
  inherits is found in its bases, and a chain names each link
  (`via thread: ThreadState → shared: SharedState`). A receiver of a `std::` type never lands in
  the project: `v->clear()` on a `std::vector` searches the headers outside it. One whose `->`
  reaches a type of the project, `std::optional<Tariff>` or `std::vector<Tariff>::iterator`, and
  any qualifier the rules cannot place (a namespace alias, a namespace a macro opens) are searched
  by name as before.
  `it->Valid()` on an `Iterator* it` lands on the declaration in `class Iterator`, where it
  offered the overrides beside it; a receiver whose type is not known still offers them (#373). (#389)
- `d` in four more places of stylesheets. `styles.container` behind
  `import styles from './Button.module.css'`, or a name a named import takes from a CSS Module,
  lands on `.container {` in that file only, `container: via import src/Button.module.css`, where
  it said `no definition for container`. A Sass variable, mixin or function the project does not
  declare is found in `node_modules` from a Sass file, a Less variable from a Less file, and a
  class of a `.sass` file is found in its indented rules, `&__item` and all. (#590)

### Changed

- A tree too narrow for its names widens while it has the keys: on Tab, when a row on its screen
  is cut at 30 columns, the tree widens to the longest row on its screen, at most half the
  screen, and keeps that width until Tab back to the code returns it to 30 columns; a longer
  name found during the visit widens it on the next Tab. Where every name fits, nothing moves.
  A chain of directories that each hold only the next one, too deep for the names below it to
  keep 12 columns, shares one row from its lowest directories, cut from the left at a `/`
  (`…/twofactor/totp`); Left, Right and Enter work on the shared row. (#399)
- Line numbers and the `‹` `›` `…` marks read at 3:1 on the background in every theme: a theme
  whose own gutter colour is fainter has it lightened (darkened in a light theme) in its own hue
  until it gets there, never past the theme's comments. 50 of the 94 themes change, the default
  among them (1.3:1 before); the rest draw as before. (#555)
- `d` outside the project in JavaScript and TypeScript lists a declaration once when another
  package keeps a copy of its own: a line of the copy of `typescript` another package keeps is no
  longer listed beside the same line of the copy Node loads from the open file. A member is
  looked for in the packages the file imports before every installed one, so its picker lists
  those alone. (#318)
- `c` and `C` in `--review` stand on the first line a hunk added, where they stood on the first
  line it deleted: on a hunk that rewrites code, the cursor is on the new code, the old code
  above it, a key Up away. A hunk that only deletes still stands on its first deleted line.
  (#690)
- `v` grows on to the whole file: a fourth press, after the word, the line and the paragraph,
  selects every line of the file, the cursor at its end; Ctrl+C then copies it all. (#635)
- Shift+PgUp / Shift+PgDn, Shift+Home / Shift+End and Ctrl+Shift+Home / Ctrl+Shift+End extend
  the selection over everything the cursor passes, as Shift with an arrow does, where they moved
  the cursor and dropped the selection; the same moves without Shift drop it, as in VS Code.
  (#687)
- The lists of `u`, `s` and `d`'s choices name a file once, above its rows, and each row shows
  the line number and the code: `polar/license_key/endpoints.py` over `242  license_key = await …`
  instead of the path repeated on every row. A row still too wide for the list wraps under its
  code instead of stopping at the border mid-word. `u` no longer writes `declaration` before
  its first rows: the title counts them. With the tree open and the code at least 80 columns
  wide, every list sits over the code instead of over the tree, its text where the code starts. (#479)
- The first `d` that leaves the project no longer waits for the walk of the standard library and
  the dependencies (about 0.9 s for Rust): merl walks them in the background once a file of that
  language opens. Rust's standard library is read without its tests and benches. (#318)
- A `d` in JavaScript or TypeScript that searches the dependencies by name no longer reads all of
  `node_modules` again on every press: the lines of each file that could declare something are
  kept after the first. On eslint, 9 in 10 presses take under 160 ms, where they took up to
  400 ms. (#318)
- `d` in TypeScript and JavaScript reads the type of a receiver in five more places. In
  `function Row({ apiKey }: Props)` `apiKey.id` lands on the `id` its `Props` field's type
  declares, as `auth.user` does after `const { auth } = useStores()`, `membership.permission`
  inside `for (const membership of document.memberships)`, and `server.post` after `const server
  = getTestServer()` whose body does `const server = new TestServer(); return server;`. Each
  offered a picker of every namesake. `props.href` with `props: Omit<Props, "document"> & { href:
  string }` lands on the `href` of the literal, where it jumped to another class's `href`, and `d`
  on `rest` after `const { id, ...rest } = document` lands on that line, where it said "no
  definition". (#354)
- `--review`: `c` and `C` stop on every file of the review, an empty one included (a new
  `__init__.py`, a pure rename, a mode change), and the review opens on one when it comes first,
  a deleted one too; `c` ticks it when it leaves it, as any other file. An empty file's stop
  says `empty file, added` (or `deleted`, `renamed from …`) and `c  next file` where its text
  would be. Only binary files and submodules, which merl cannot show, are still walked past.
  (#715, #720)
- `/` and `s` open with the selected text as the query when the selection is within one line,
  already searched and selected so typing replaces it; without a selection, or with one over
  several lines, they open as before. (#410)
- Undo steps close as in VS Code: a cursor move ends the step, so typing after the cursor went
  away and came back is undone on its own; so does a switch between typing and deleting, and a
  space typed after a word starts one. A cut, a paste and Tab are steps of their own; Enter starts
  a step that the typing after it joins. (#478)
- The selected row of every picker (`o`, `s`, `u`, `D`, `d`'s choices, `T`) and the tree's cursor
  while the tree has the keys take the theme's selection colour as it is, as LazyVim's picker
  and tree do, instead of the cursor line's, which could barely be seen (1.09:1 in the default
  theme). Eight themes take their selection back from their Neovim original: tokyonight-moon
  selects in its blue, rose-pine-moon, rose-pine-dawn, nightfox, nordfox, gruvbox-material-light,
  solarized-light and material-light in their own colour. Selected code is no longer repainted
  grey over a review's added and deleted rows. (#556)

### Fixed

- `--review` opens on its first file when the branch deleted it, where it opened on the second
  and only `C` reached the first. (#720)
- `d` on a Java or Groovy call lands on the right overload when a parameter's annotation or
  default value holds a comparison: the `<` of `@Max(LOW < HIGH ? 1 : 2)` or of
  `boolean fast = pace<1` no longer hides the parameters after it. (#700)
- `d` in PHP on a relative namespace segment in a file of several `namespace` blocks, `Legacy` in
  `Legacy\Entry::OPEN`, reads it in the block it stands in. It read it in the file's first block
  and said `no definition`. (#617)
- `d` in a Vue or Svelte component on a member of a `v-for` or `{#each}` item named like a
  `const` of the script above, `theme` in `{{ settings.theme }}` under `v-for="settings in
  rows"`, no longer jumps to the key of the script's `const settings = { theme }`: the item is
  another value, and `d` searches the member by name. (#618)
- Ctrl+Shift+D no longer opens the symbols list, as `D` does, in Ghostty, kitty and WezTerm:
  a Ctrl chord with Shift is never read as the bare letter, and one merl does not bind does
  nothing. (#688)
- In `--review`, a file the branch deleted draws the red `▎` of a deleted line on every line,
  where it drew the `▁` that marks lines deleted below one. (#642)
- `d` on `Shuttle` in a Groovy `new Shuttle(m)` lands on `Shuttle(@Named("cfg") Map<K, V> m)`
  instead of offering a picker with `Shuttle(String s, int n)`: an annotation with arguments no
  longer hides the commas of a generic type, or a default value, behind it. (#679)
- `d` in Clojure on the alias before `/`, `version` in `(version/in-range? v version)`, lands on
  `in-range?` in the namespace the `ns` form requires under that name, or on the namespace's file
  when it does not define it. It jumped to a local `version` in scope, or said `no definition`.
  (#735)
- `d` in Common Lisp on a variable `loop` binds, `line` of `(loop for line in data …)`, lands
  on its `for`, `as` or `with` clause, a destructuring `for (key value) in …` included, where it
  jumped to a global of the same name or said `no definition`. (#734)
- `d` in Emacs Lisp on a variable bound earlier in the same `when-let*`, `if-let*`, `and-let*`,
  `pcase-let*` or `let*` list, `limit` in `(when-let* ((limit limit) (limit (* 2 limit))) …)`,
  lands on the binding just above it, where it jumped to an outer `let` of the same name. A
  binding's own value still reads the one outside it. (#731)
- `d` in Racket on a variable of a named `let`, `(let loop ([xs xs] [n 0]) …)`, or on a name an
  `inherit`, `inherit-field`, `init-field` or `field` clause of the class around binds, lands on
  that binding, where it jumped to a namesake elsewhere in the project. (#733)
- `d` in an R7RS project (chibi-scheme) on a parameter of an `opt-lambda` lands on it; a
  definition in a `cond-expand` branch other than the one that includes the file is no longer
  jumped to; and a `.scm` or `.sld` file no longer searches Racket's collections, where `d`
  offered their files. (#732)
- Selected text takes the colour its theme's Neovim original gives it: srcery and lackluster
  painted it in the selection's own colour, so it could not be read; solarized, material,
  hojicha, neomodern-light, miasma and papercolor change their selected text too. (#686)

## [0.8.2] - 2026-10-04

### Added

- `f` folds Go, JavaScript, TypeScript (JSX and TSX included), Rust, C, C++, C#, Java, Kotlin,
  Swift and PHP, where it said `no fold rules for .go`: on a line that opens a construct it folds
  what Neovim's treesitter folds there in that language (a function, a class, an `if` and its
  branches, a `switch`, a loop, an object, an array, and where the language's folds have them, a
  `case`, a call's arguments wrapped over lines, a JSX element, a C `#ifdef` to its `#endif`, a
  Rust `impl`, a run of imports, a Go composite literal and each of its elements); in C, C++,
  C#, Java and Rust, on the header line of a function, class or `if` whose `{` stands on the
  next line it folds that body, and `f` there again unfolds it; anywhere else inside a function
  it folds the function; a raw string or a template literal at column 0 inside a body does not
  end it, and the HTML around PHP's `<?php … ?>` is not read as code. An Objective-C header still
  says `no fold rules for .h`. (#625)
- `f` folds Ruby, Lua and shell, where it said `no fold rules for .rb`. On a line a word opens
  (`def`, `class`, `module`, `if`, `unless`, `case`, `while`, `for`, `begin`, `do`, a lambda;
  Lua's `function`, `if`, `for`, `while`, `repeat`, `do`, a table or a call wrapped over lines;
  shell's functions, `if`, `case`, `for`, `while`, `until` and heredocs) it folds that block, its
  `end`, `fi`, `done` or `esac` shown after the `⋯`; on `else`, `elsif`, `when`, `rescue`,
  `ensure`, `elseif` or `elif` it folds that branch; anywhere else inside a method or function it
  folds the method or function. (#626)
- `f` folds YAML, JSON, TOML, HTML, CSS / SCSS and Markdown too, where it said
  `no fold rules for .json`: a key with what is nested under it and a list item in YAML, an
  object or an array in JSON, a table and a wrapped array in TOML, an element from its start tag
  to its end tag in HTML, a rule in CSS from the first line of its selectors, and in Markdown a
  heading with its section, a list and a code block. On a line inside one, `f` folds the
  innermost one around it. (#627)
- `d`, `u` and `D` in Groovy, Gradle build scripts and Jenkinsfiles, where `d` said `no rules for
  .groovy`, `no rules for .gradle` and `no rules for this file`. `.groovy`, `.gvy`, `.gradle`,
  `*.jenkinsfile` and `Jenkinsfile` are one kind with Java, Kotlin and Scala, so a Groovy class
  finds the Java class it calls and back. `d` on `buildDocs` in `dependsOn 'buildDocs'` lands on
  its `tasks.register('buildDocs', Copy)` or `task buildDocs {`; on `kotlinVersion` in
  `"${kotlinVersion}"`, on `ext.kotlinVersion = …` or its line inside `ext {`; on `buildPlugin`
  in a Jenkinsfile, on `def call(` of the shared library's `vars/buildPlugin.groovy`. It finds
  `trait`, a method or a variable with `def` and a method's parameters; a Gradle or Jenkins block
  or call (`dependencies {`, `node {`, `sh 'make'`) declares nothing, nor does a line inside a
  `'''` or `$/ … /$` string. `D` lists Groovy's `def` methods and Gradle's tasks, and no `def`
  variable. (#423)
- `d`, `u` and `D` in Erlang (`.erl`, `.hrl`, `.escript`), searched with Elixir as one kind,
  where `d` said `no rules for .erl`. `d` on `total` in `shop_order:total(X)`, or in Elixir's
  `:shop_order.total(x)`, lands on its clauses in `shop_order.erl`, `total: via shop_order`; on
  `#order{` on the `-record(order, …)`, on `total` in `R#order.total` or `#order{total = T}` on
  that field, on `?DEFAULT_TOTAL` on its `-define`, and on `-include("shop.hrl")` it opens the
  header. A local call lands on the clauses of its own module or of the one its `-import` names. Mix's `deps/`, rebar3's
  `_build/default/lib` and the sources of the installed OTP are searched too. `D` lists modules,
  records, macros, types and function clauses. (#425)
- `d`, `u` and `D` in Haskell, where `d` said `no rules for .hs`. `d` on `formatPrice` behind
  `import Shop.Money (Money (..), formatPrice)` lands on its signature in `src/Shop/Money.hs`,
  `formatPrice: via import src/Shop/Money.hs`; on a `go` a `where` binds, on that `go` in the same
  file, `go: local`, never another module's; on `lookup` in `Map.lookup` behind
  `import qualified Data.Map as Map`, `no definition for lookup`, never the project's own `lookup`.
  `D` lists signatures, functions with none, `data`, `newtype`, `type`, `class` and `pattern`, and
  `u` reads `foldl'` as one name. (#426)
- `d`, `u` and `D` in OCaml (`.ml`, `.mli`) and F# (`.fs`, `.fsi`, `.fsx`), where `d` said
  `no rules for .ml`. `d` on `format_price` in `Money.format_price` lands on its `let` in
  `lib/money.ml`, `format_price: via Money`, never on the `.mli`'s `val`; from an `.mli`, on the
  `.ml`; on a name a local `let` binds, on that `let` in the same file, `prefix: local`, never on
  another file's. It finds `let`, `type` with its constructors and fields, `module`, `val`,
  `exception`, `external`, `class` and `method`, and F#'s `member`, `override`, `abstract` and
  `namespace`. `D` lists each module's items, and `u` reads `x'` as one name. `List.map` is
  looked for in the OCaml standard library and the opam switch. (#427)
- `d`, `u` and `D` in Julia, where `d` said `no rules for .jl`. `d` on `format_price` lands on
  its one-line `format_price(m::Money) = …`, on `check` in `@check` on its `macro check(ex)`, on
  a name the function assigns or takes on that line, `m → report.m (local)`, never on another file's global
  `m`; on the path of `include("../src/money.jl")`, the file; on `DataFrame` or a name
  `import DataFrames: select` binds, the installed DataFrames at the version `Manifest.toml`
  pins, read-only, and on Base and the standard library in the Julia on the PATH. `D` lists
  functions, one-line methods, structs, abstract and primitive types, macros and modules, and
  `sort!` is a name of its own for `d` and `u`. (#429)
- `d`, `u` and `D` in R (`.R`, `.r`, `.Rprofile`), where `d` said `no rules for .R`. `d` on
  `format_price` lands on its `format_price <- function(cents) {`; on `label` in `cart$label()`, on
  the R6 method `label = function()`; on `area`, a picker of its `setGeneric` and every
  `setMethod`; on the path in `source("R/money.R")`, that file. `filter` in `dplyr::filter(x)` says
  `no definition for filter` rather than landing on the project's own `filter`. `D` lists functions,
  S4 and reference classes, generics and R6 classes, and `u` reads `print.invoice` and `.onLoad` as
  one name. (#422)
- `d` and `D` in Perl (`.pl`, `.pm`, `.t`), where `d` said `no rules for .pm`. `d` on `new` in
  `Shop::Order->new` lands on `sub new` of the file that declares `package Shop::Order`, `new: via
  Shop::Order`, and on `Order` there on that `package` line; on `$order->total`, on `sub total` by
  name; on a `my` or `state` variable, on its nearest declaration in the same file, `self: local`,
  never on another file's `my $self`; on `basename` behind `use File::Basename qw(basename)`, on
  its `sub basename` in `@INC`, read-only. A constant, a `has` attribute, an `our` variable and
  5.38's `class`, `method` and `field` are found too, nothing in POD, a heredoc or after
  `__END__`, and `D` lists the subs, methods, packages and classes. (#424)
- `d`, `u` and `D` in GDScript, Godot's language, where `d` said `no rules for .gd`. `d` on a
  `func`, a `class_name`, an inner `class`, a `signal` (from `died.emit()` or
  `emit_signal("died")`), a member `var` or `const` or an `enum` value lands on its declaration;
  on a `var`, a `for` variable or a parameter of the function around the cursor, on that line,
  `direction (local)`, never on another script's `direction`. `GameState.add_coins` lands in the
  script `project.godot` autoloads as `GameState`, `add_coins: via GameState`, and a
  `res://` path opens its file. A node path (`$Sprite2D`, `%HealthBar`) names nothing. `D` lists
  functions, classes, enums, `class_name`s and signals. (#434)
- `d`, `u` and `D` in Solidity, where `d` said `no rules for .sol`. `d` on `withinSupply` in a
  function's header lands on its `modifier withinSupply(uint256 amount) {`, on `Minted` in
  `emit Minted(…)` on its `event`, on `MAX_SUPPLY` on its `uint256 public constant MAX_SUPPLY`; on
  a name an `import {ERC20} from "@openzeppelin/…";` binds, on its `abstract contract ERC20` in
  `node_modules`, `ERC20: via import @openzeppelin/contracts/token/ERC20/ERC20.sol`, a path
  resolved through `remappings.txt`, `foundry.toml` and `lib/` too; on the import's path, that
  file; on a parameter or a local, the line that declares it. `D` lists contracts, libraries,
  modifiers, events and errors beside functions, structs, enums and interfaces. (#433)
- `d` follows a `$ref` in OpenAPI and JSON Schema files (`.yaml`, `.yml`, `.json`). On `User` in
  `$ref: '#/components/schemas/User'` it lands on `components/schemas/User`, where it offered
  every key named `User`; on `'./schemas/order.yaml#/Order'` on `Order:` in that file, where it
  said `no definition for Order`; in a `.json` file on `"#/$defs/address"`, where it said
  `no rules for .json`. An escaped key (`~1users`), an item index, an `$anchor`, a URL a
  project file declares as its `$id`, and a `discriminator.mapping` value are followed too; a
  `$ref` in a block scalar or a comment is not. (#435)
- `d`, `u` and `D` in Clojure, Emacs Lisp, Scheme and Racket, and Common Lisp, where `d` said
  `no rules for .clj`, `.el`, `.scm`, `.rkt` or `.lisp`. `d` on `format-price` in
  `money/format-price` lands on its `(defn format-price` in the file of the namespace the `ns`
  form requires as `money`, `format-price: via import src/shop/money.clj`, and finds nothing for
  `str/join` of a namespace outside the project; on a name a `let` or the parameters of a `defn`,
  `defun`, `define` or `lambda` bind, on that binding, `total: local`; on `(require 'shop-money)`
  or `(require "utils.rkt")`, the file. `D` lists each dialect's functions, macros and types, and
  `u` reads `format-price`, `empty?` and `*out*` as one name. (#428)
- `d` and `D` in Starlark: Bazel's `BUILD`, `*.bazel` and `.bzl` files, `.star`, Tilt's `Tiltfile`
  and Buck's `BUCK`, where `d` said `no rules for .bzl`. `d` on a macro or a rule a `load` takes
  lands on its declaration in the file the `load` names, `shop_binary: via import tools/defs.bzl`;
  anywhere on a label, on what it names: `":api"` on the target's `name = "api"` line, `"api.go"`
  and `"//tools:defs.bzl"` on the file, `"@rules_go"` on its `bazel_dep` line, and in a project
  Bazel has built, `"@rules_go//go:def.bzl"` and the names loaded from it in the repository Bazel
  fetched, read-only. `D` lists the rules, the providers and the targets. (#431)
- `d` in Kotlin follows the names Gradle and Android generate from files that are no code, where
  it said `no definition`: in a `build.gradle.kts`, `d` on any segment of
  `libs.google.oss.licenses` lands on its `google-oss-licenses = …` in
  `gradle/libs.versions.toml` (`libs.plugins.…`, `libs.bundles.…`, `libs.versions.…` in their
  tables), and in Kotlin or Java, `d` on `bookmark_removed` in `R.string.bookmark_removed` lands
  on its `<string name="bookmark_removed">` in `res/values/strings.xml`, with a picker when a
  translation declares it too; `R.drawable.x` and the other file resources open the file, and
  `R.id.x` its `@+id/x` in a layout. (#385)

### Changed

- `d` outside the project answers faster: the dependencies are read in parallel, each file's
  comments are lexed once, and a Python member is looked for in the packages the file imports
  before every installed one, so its picker lists those alone (#318).
- `d` in Java and Kotlin reads the type a cast, a pattern or a smart cast gives the receiver:
  `var m = (Meter) any`, `((Meter) any).reading()`, `any instanceof Gauge g`, Kotlin's `dao as
  NewsDao`, `(dao as? NewsDao)?.purge()`, and `dao.purge()` inside `if (dao is NewsDao)` or an
  `is NewsDao ->` branch of `when (dao)` jump to that type's member, `purge → NewsDao.purge (via
  dao: NewsDao)`, where they offered every `purge` of the project. So do a dotted type,
  `Meter.Dial dial`, and Kotlin's `x?.m` and `x!!.m`; `Map.Entry` says `no definition`. (#388,
  #391)

### Fixed

- `d` on `Settings` in a Java `new Settings(entries)` no longer jumps to `Settings(String path)`
  when the class also declares `Settings(Map<String, Object> entries)`: the comma inside `<…>` of
  a parameter list no longer counts as a second parameter. (#675)
- A `.fs` file is highlighted as F#, not GLSL. (#427)
- A Bazel `BUILD` file is highlighted as Starlark instead of as XML, and a `BUCK` or `.star` file
  is highlighted at all. (#431)
- After `s` or `D` to a Nix name ending in `'`, such as `discount'`, the hint that `d` would have
  got there counts the run, as it does for every other name. (#648)

## [0.8.1] - 2026-10-02

### Added

- `f` folds Python code into one line ending in `⋯`: on a line that opens a construct it folds
  that construct (`def`, `class`, `if` / `elif` / `else`, `for`, `while`, `with`, `try` /
  `except` / `finally`, `match` / `case`, a call, list or dict wrapped over lines, a docstring, a
  run of imports); anywhere else inside a function it folds the function, from a blank line
  between methods the class. `f` on the folded line unfolds it; Up and Down step over a fold, and
  a jump inside one (`:`, `/`, `n`, `d`, `u`, `s`, `[`) opens it. A fold stays with its file
  across jumps and moves with the lines written above it. Other languages say
  `no fold rules for .rs` until they are proven the same way (#623). (#598)
- `d`, `u` and `D` in Nix, where `d` said `no rules for .nix`. `d` on `mkService` in
  `shopLib.mkService` lands on its `mkService = { name, port ? 8080 }:` in `lib/default.nix`; on a
  name a `let` binds or a parameter (`{ config, pkgs, ... }:`, `x:`) names, on that binding in the
  same file, `pkgs: local`, never on another file's `pkgs =`; on a path, `./nginx.nix` or `../lib`,
  the file or the directory's `default.nix`. `D` lists the bindings of functions, and `u` reads
  `my-package` and `x'` as one name. (#430)
- `d`, `u` and `D` in CMake (`CMakeLists.txt`, `.cmake`), where `d` said `no rules for .txt`.
  `d` on a call of `shop_add_library` lands on its `function(shop_add_library name)` in
  `cmake/ShopHelpers.cmake`, whatever case the call is written in; on `${SHOP_WARNINGS}` on its
  `set(`, on `SHOP_TESTS` on its `option(`, on `core` of `Shop::core` on the
  `add_library(Shop::core ALIAS shop_core)` that makes it. `d` on `include(ShopHelpers)`,
  `add_subdirectory(app)` or `find_package(Boost)` opens the file it names, and on
  `FetchContent_Declare` CMake's own `Modules/FetchContent.cmake`, read-only. `D` lists functions,
  macros and targets, and `u` reads `shop-core` and `Shop::core` as one name. (#432)
- `d` in HTML, CSS, SCSS and Less. On a class in `className="btn-primary"` of a `.tsx` file, or
  in `class="btn-primary"` of an HTML file, it lands on `.btn-primary {` in the stylesheet,
  where it said `no definition for btn` or `no rules for .html`; `u` reads `btn-primary` whole.
  A stylesheet's custom properties, SCSS variables, mixins, functions and placeholders, Less
  variables and mixins, and keyframes are found too, a `@use` namespace narrowing them to its
  module, and the path of a `<link href>`, a `<script src>` and an `@import` or `@use` opens
  its file. `D` lists the mixins, functions, placeholders and keyframes. (#415)
- `d`, `u` and `D` in Dart (`.dart`, Flutter included), where `d` said `no rules for .dart`.
  `d` on `formatPrice` lands on `String formatPrice(int cents) =>` in the project; on `get` of
  `http.get` behind `import 'package:http/http.dart' as http` it opens the `http` package's
  `get` in the pub cache, read-only, saying `via import package:http/http.dart`. Classes behind
  their modifiers, mixins, extensions, enums and their values, typedefs, functions, methods,
  getters, setters, constructors (`User.fromJson`) and fields are found; a call statement is not
  taken for a declaration. Outside the project `d` reaches the packages `pub get` lists and the
  SDK. `D` lists `abstract interface class Repo` as `Repo`, and functions and methods too, and
  `_$UserFromJson` is one name. (#414)
- `d`, `u` and `D` in Vue, Svelte and Astro components (`.vue`, `.svelte`, `.astro`), where `d`
  said `no rules for .vue`. Inside a component's `<script>` block (Astro: its frontmatter) every
  TypeScript rule applies: `d` on `formatName` lands on `src/names.ts`, `via import`. From a
  `.ts` file, `d` on `UserCard` of `import UserCard from './UserCard.vue'` opens the component,
  where it said `no definition for UserCard`. In the template, `{{ label }}` lands on the
  script's `const label`, an `item` of `v-for` or `{#each}` on that line (`item: local`), and a
  `<user-card>` tag no import binds on `UserCard.vue`. The template and the `<style>` block
  declare nothing, and `D` lists the script only. `.astro` is highlighted as TSX. (#413)
- `d`, `u` and `D` in Scala. `.scala`, `.sc`, `.sbt` and `.mill` files are one kind with Java and
  Kotlin, so `d` on `Ledger.total(xs)` in a `.java` file lands on the `def total` of `object
  Ledger` in a `.scala` one, where it said `no definition for total`, and `d` in a `.scala` file
  works where it said `no rules for .scala`. It finds `class`, `case class`, `trait`, `object`,
  `enum` and its cases, `def`, `val`, `var`, `type`, a named `given` and a case class's fields,
  behind Scala's modifiers; a match case and Java's `case RED:` declare nothing. `D` lists
  Scala's types, `given`s and `def`s. A declaration-shaped line in a Java text block or a Kotlin
  raw string no longer turns a jump into an offer, and in Kotlin a member of a named `object`
  is that object's: `this.heat` inside a nested `object Kiln` lands on `Kiln.heat`, where it
  jumped to the outer class's `heat`. (#416)
- `d` and `D` in Objective-C. A `.m` or `.mm` file joins C and C++, where it said `no rules for
  .m`, and a header reads `@interface`, `@protocol`, methods by any part of their selector,
  `@property` and `NS_ENUM`: `d` on `findUserWithID` in `[repo findUserWithID:@"42"]` offers the
  header's declaration beside the `.m` file's definition, `self.repository.baseURL` lands on the
  `@property`, and `NSString` on Foundation's `@interface NSString`, read-only, from the SDK's
  frameworks. `D` lists classes, protocols and methods. A C or C++ file reads no framework.
  (#417)
- `d`, `u` and `D` in PowerShell (`.ps1`, `.psm1`, `.psd1`), where `d` said `no rules for
  .ps1`. `d` on `get-shopuser` lands on `function Get-ShopUser`, as names ignore case; on `$Id`
  under a `param(` block it says `Id: local`; on `$script:BaseUri` it finds the assignment; on
  the path of `Import-Module ./Shop/Users.psm1` or a dot-source it opens the file. Classes,
  enums, filters and aliases are found too, and outside the project the module directories of
  `PSModulePath`. `u` and `d` read `Get-ShopUser` as one name, and `D` lists it whole. (#420)
- `d` in Ruby looks outside the project: in the gems `Gemfile.lock` names, at their locked
  versions, in the standard library, and in the core's RBS signatures. `throttle` in a
  `Rack::Attack` initializer lands on rack-attack's `def throttle`, read-only, where it said `no
  definition for throttle`, and `Account.find` reaches ActiveRecord's. The gems are found in the
  project's `BUNDLE_PATH`, `GEM_HOME`, or the Ruby `.ruby-version` names under rbenv, mise, asdf
  or chruby; nothing of the project is run. `mattr_accessor` and `cattr_accessor` declare their
  names as `attr_accessor` does. (#369)
- `d` in JavaScript reads the types JSDoc writes. With `/** @type {ParsedCLIOptions} */ let
  options;`, `@param {ParsedCLIOptions} options` or a function's `@returns {CodePathState}`,
  `options.maxWarnings` lands on the `@property` line of the `@typedef {Object}
  ParsedCLIOptions` that declares it, saying `via options: ParsedCLIOptions`, where it jumped to
  another type's `maxWarnings` found by name. A `@typedef {import("./options").X} X` reads the
  type of that module, and the search by name counts a typedef's `@property` lines as fields.
  (#347)
- `d` in C knows the struct of a receiver from its declaration. In `void f(client *c)`,
  `c->flags` lands on the `flags` of `client`, saying `via c: client`, where it offered every
  `flags` of the project. The type comes from a parameter or a local, a
  declaration at file scope or a global a header declares once (`extern struct redisServer
  server;`), or a function's return type (`lookupClient(x)->flags`), and is followed through a
  chain, `c->bstate.btype` and `c->argv[j]->ptr` included. A receiver not read offers the fields
  of the name as before, and a longer chain says where it broke. (#386)
- `d` in C and C++ knows enum constants and the member functions a class only declares. `return
  GREEN;` lands on `GREEN` in its `enum`, where it said `no definition for GREEN`, and a constant
  in an initializer list is still no declaration. `it->Valid()` offers the interface's `virtual
  bool Valid() const = 0;` beside the overrides, and on an out-of-line `Status
  VersionSet::Recover(…) {` it lands on the declaration in `class VersionSet` instead of offering
  another class's `Recover`. A member declared in its class and defined out of line stays one
  row, the definition. (#373)
- `d` in Java and Kotlin reads the type a receiver's declaration writes: on `line.total()`
  with `Line line` (a parameter, a local, a field, `var line = new Line()`, Kotlin's
  `newsDao: NewsDao` or `val g = Gauge()`), and on `newsDao::deleteAll`, it jumps to that type's
  member or one of a type it extends in the project, `total → Line.total (via line: Line)`,
  where it offered every `total` of the project. A type the project does not declare, such as
  `ArrayList`, Spring's or Compose's, and a string literal say `no definition` instead of
  offering or jumping to a namesake; a project's Kotlin extension on the type still counts. A
  type parameter, a smart cast and a type the rules do not read stay by name, as before.
  (#388, #391)
- `d` in Java on a Lombok accessor, `user.getTitle()` of a `@Data`, `@Value`, `@Getter` or
  `@Setter` class, lands on the field Lombok writes it for, `getTitle → User.title (via user:
  User)`, where it said `no definition`; `User::getTitle` and the classes it extends find it the
  same way. A receiver whose type is not read offers the fields, never jumps to one; a method
  written by hand wins, and a `static` field or `AccessLevel.NONE` gets none. (#381)
- `d` in Ruby reads the Rails DSL: `has_many :followers`, `belongs_to`, `scope :recent`,
  attachments, `attribute`, `enum` and `delegate :email, to: :user` declare the name, and a column
  of `db/schema.rb` is found under its table, `collections.language`. `Account.recent` lands on
  its `scope`, one of a concern's `included do` too; `x.followers` offers the declaration. They
  said "no definition". (#374)

### Changed

- The `?` overlay on a screen narrower than 118 columns wraps an action too long for its row
  onto the next row, under its own column, instead of cutting it at the border (#458).
- `d` in Python reads a dependency's modules as Python imports them (#329). `pytest.fixture` lands
  on `_pytest/fixtures.py` and `pytest.mark` on `MARK_GEN` in `_pytest/mark/structures.py`, saying
  `via import _pytest.mark.structures`, where it offered every `fixture` installed or jumped to a
  namesake in another package: a module that hands a name on through its imports is followed,
  relative and `*` imports too, down to the import line of a compiled source (`StringIO` in
  `io.py`). `json.dumps` is `json/__init__.py`'s alone, never `kombu/utils/json.py`'s, and under a
  `.venv` the base interpreter's pip is no longer searched. A name the imports lead nowhere with is
  offered, never jumped to.
- `d` in Python reads classes declared in dependencies (#340). `self.assertEqual` in a
  `unittest.TestCase` subclass lands on `unittest/case.py`, saying `assertEqual →
  TestCase.assertEqual (via self: T)`, where it said `no definition for assertEqual`; `p.write_bytes`
  with `p: Path` lands on `pathlib`'s, not on a namesake in `anyio`, and `Document.objects` reaches
  the `objects` of a base outside. Bases are followed through the dependency's own imports.
- `d` in C and C++ looks outside the project in the headers the file includes first. On
  `pthread_equal` it lands on `pthread/pthread.h`, one row where the header and a link to it
  were two; `printf` no longer offers gettext's `libintl.h`, nor `s.append("x")` 148 methods
  from headers `s.cc` never includes. A `.c` file reads no C++ header, libc++'s own headers
  (`<string>`, `<mutex>`) are read, and `std::mutex` finds the class and `std::malloc` its
  declaration, where they found none. A word no included header declares is searched by name, as before. (#382)

- `d` in TypeScript and JavaScript finds a member behind an imported qualifier that no
  declaration pattern read: an enum member, `CollectionPermission.Admin` and `ImageStatus.ZOOMED`
  with no value, a static field, `TableCell.presetColors`, and a key of an exported `const`
  object literal, `RateLimiterStrategy.TwentyFivePerMinute`. `env.APP_NAME`, where the module
  exports `new Environment()` as its default, lands on the field of `Environment`, `via env:
  Environment`, and `QUOTE_SETTINGS.backtick` on the key of a `const` literal of the file itself.
  A member of a JavaScript global, `JSON.parse`, is looked for in TypeScript's lib and
  `@types/node` and in what the project declares global (`window.dataLayer` in a `declare
  global`), never among the project's methods. They said "no definition", and
  `JSON.parse` jumped to a project method called `parse`. (#341)
- `d` in TypeScript and JavaScript on a name imported from a barrel of the project that hands it
  on from a package, `export { x } from "lodash"`, lands on `x` in the installed package, as an
  import straight from the package does, or on the import with `(not installed)`. It searched
  the project by name. (#527)
- `d` in Java and Kotlin reads the `import` lines: a class the file imports from the project
  opens in that package's file, `User: via import src/main/java/app/a/User.java`, not a picker
  of every `User`; `import static a.b.C.*` finds `isNull` in `C`; a name imported from outside
  the project, `Objects.equals` or Compose's `stringResource`, says `no definition` instead of
  landing on a namesake; and on the import line a package segment such as `halo` declares
  nothing. A capitalised name the file does not import is its own package's first, then that
  of a wildcard import. The packages are what the files' `package` lines say. (#372)
- `d` in Java and Kotlin reads more of the language: a constructor whose parameters wrap, a
  record's components (`vote.group()`), and the `val`s of a one-line Kotlin primary
  constructor (`s.height`) are declarations; a line inside a Kotlin raw string or a Java text
  block is none. A Java call is never a variable, `values()` lands on its enum, `new Rule(a, b)`
  on the constructor taking two arguments and an overload on the one the arguments fit; and a
  Kotlin infix call, `alias(x) apply false`, finds only an `infix fun`. (#367)
- `d` in Swift reads the type of the value in front of the dot. `lhs.value` in `static func -
  (lhs: Instant, rhs: Instant)` lands on `Instant.value`, `value → Instant.value (via lhs:
  Instant)`, and so does a member on a property (`let encoder: FormEncoder`), on a local made by
  `FormEncoder()` or by a call declaring `-> FormEncoder`, on `self.session.request`, on an
  optional `backup?.encode(…)` and on the element of a loop over `[T]`. On a type from outside
  that the project only extends, `URLRequest` or `Data`, it lands on the extension declaring the
  member, or says `no definition`. It offered every member of the name in the project. A
  protocol, `any` or `some`, a generic parameter, a tuple or a closure stays found by name. (#384)
- `d` in Swift reads a member's kind from how it is written. An implicit member, `.bytes` in
  `case let .bytes(count):` or `.post` as an argument, lands on the enum case or `static` member
  of the name, and in a `case` pattern on a case alone; `Endpoint.method(…)` lands on the
  `static func` and no longer offers the instance property beside it. A bare name in a type's
  body, `lock()` in `extension Lock` or `timeout` in a subclass of `BaseTestCase`, lands on that
  type's member, its extensions' or its superclass's: `timeout → BaseTestCase.timeout (via self:
  DownloadTests)`. It offered every declaration of the name in the project. (#380)
- `d` in Rust on `x.word` lands on the `word` of the type `x` holds, as it does in Python,
  TypeScript and Go: `td.path()` after `let td = tmpdir();` goes to `TempDir::path`, `via
  tmpdir() -> TempDir`, and `self.config.capacity` to the field of `Config`, `via self.config:
  Config`, where both offered every namesake of the project. The type comes from the `impl`
  around `self`, a parameter's or a closure parameter's type, `let x: T`, `T { … }`, `T::new()`
  and a function's `-> T`; `Option<T>`, a generic and a type declared twice stay the search by
  name. (#377)
- `d` in Rust looks where a path's first name says, before any namesake of the project: the
  crate a `use` names or the path spells (`crate`, `self`, `super`, a crate of the workspace, the
  standard library, a crate of `Cargo.lock`), and in it the module the path spells. `File::open`
  behind `use std::fs::File` lands on `File::open` in the standard library, `io` in `io::Result`
  on its `pub mod io;`, a name `use crate::helpers::norm` brings in on `norm` in `helpers.rs`, and
  `std::fs` on the standard library's `fs` rather than every platform's `os/*/fs.rs`. They jumped
  to a project method of the same name or offered every namesake. (#350)
- Every list you filter by typing reads the query as you write it, as `D` has since #293: in
  `o`'s file picker, the theme list and the `d` and `u` pickers, `^`, `$`, `!`, `'` and `\` are
  characters of the name: `!test` finds `!test.md` instead of hiding every path holding `test`,
  and `.rs$` looks for a `$` instead of the end of the path. Spaces still separate words
  matched in any order. (#519)
- `d` in PHP resolves a class name as PHP does, through the file's `use`, else its `namespace`,
  and follows `composer.json`'s PSR-4 map to the file. `Song::query()` behind `use
  App\Models\Song;` lands on `Song::query (via import app/Models/Song.php)`, and
  `AlbumResource::toArray()` on the `AlbumResource` of the file's own namespace, where both
  offered every declaration of the name. A class outside the map is read in `vendor/` first:
  `Arr::get()` behind `use Illuminate\Support\Arr;` lands on Laravel's `get`, not on the
  project's own. In a monorepo a package's file reads the root `composer.json`'s map too, a
  name in a file of several `namespace` blocks resolves in its own block, and `<?php namespace
  X;` on one line counts as the file's namespace. (#351, #579)
- `d` in PHP proves the class of the receiver in front of `->`: `$event->podcast` in
  `handle(UserUnsubscribed $event)` lands on the `podcast` of `UserUnsubscribed`, `(via $event:
  UserUnsubscribed)`, and `$this->artistRepository->getRecentlyAdded()` on the method of
  `ArtistRepository`. The class comes from a typed parameter or property, `new T(…)`, or the
  return type of `T::make()`, `$this->make()` or `make()`. It offered every property or method
  of the name in the project. (#361)
- `d` in Python lands where one answer fits in four more places. A function declared inside
  another and called there is that function's local, `pick → outer.pick (local)`, where `d`
  offered every `pick` of the project. A parameter of a signature wrapped over several lines
  lands on its own line, not on the `def`'s. A `def` nested in a function is no method, so
  `job.run()` no longer offers it beside `Job.run`. A call of an `@overload` set lands on its
  implementation instead of offering every stub; a `.pyi` of overloads only keeps its picker.
  (#338)
- `d` in C# reads the type a receiver is written with: `service.ExtractRedirectUri` after
  `var service = new RedirectService()` jumps to `RedirectService`'s method, through fields,
  properties, parameters, `this`, `base`, casts, patterns and an awaited call, and names the
  links on the status line (`via _uow: Uow → Users: UserRepo`). `Checked = …` in
  `new ScopeViewModel { … }` jumps to `ScopeViewModel.Checked`. A member of a type the project
  does not declare, a MAUI `Label`'s `Text` or an EF `DbContext`'s `SaveChangesAsync`, says `no
  definition` instead of offering or jumping to the project's namesakes, unless the project
  declares an extension method for it. (#352)
- `d` in C# looks only in the projects a file compiles against: its own `.csproj` and the
  projects that one references, `<ProjectReference>` items of a `Directory.Build.props` above it
  included. In a solution of many projects, `new Address(…)` jumps to its own project's `Address`
  instead of offering another project's namesake beside it. A file under no `.csproj` is seen
  from everywhere; a script, two projects in one directory, a source file a `.csproj` pulls in
  from outside its directory, a shared project and a reference that cannot be read keep the
  whole repository in sight, as before. (#349)
- `d` in C# reads a name as C# resolves it. A type where only a type can stand, `Buyer buyer`,
  `new Address(`, `List<Buyer>`, `(Buyer)x` or a base in a class header, jumps to the type, not
  to a property or a constructor named like it. A bare name in a class lands on what the class,
  a `partial` part of it or a base it names declares, `IsBusyFor → ViewModelBase.IsBusyFor (via
  OrderViewModel)`, before any namesake, and another class's member is never offered for it. A
  segment of a `using` or `namespace` line offers the project's namespaces of that name and
  nothing else, `no definition` when there are none. An overload that cannot take the call's
  number of arguments is not offered. A constructor whose body stands on its line or whose
  parameters wrap counts as a declaration, and a use of the type lands on the type, not on it.
  They offered every declaration of the name. (#360)
- `d` in Swift offers only what the compiler sees from the cursor. A file of the library no
  longer offers a declaration of a test target (`.testTarget(` in `Package.swift`, or `Tests/`
  with no manifest), another file's `private` or `fileprivate`, a type declared inside another
  function, or a nested `PathMonitor.Result` for a bare `Result` outside `PathMonitor`: `d` on
  `Result<Int, Error>` says `no definition for Result` where it jumped to the nested one. A
  generic parameter binds its name, so `Value` in `struct StreamPublisher<Value: Sendable>`
  lands on that header, `Value: local`, where it jumped to a namesake inside a test. Inside a
  function nested in another, the outer function's locals and parameters are found too. (#375,
  #564)

### Fixed

- `[` and `]` bring back the screen you left: the line you jumped from stands on the same row it
  stood on, where it came back to the middle of the screen. (#621)

- In `--review`, `p` on a Markdown file of the review shows it rendered, where it said `in review`:
  a file the branch adds or changes as it stands now, a deleted one as it was, without the diff's
  marks; `p` again shows the source with its diff. A file shown rendered that the branch comes to
  change stays rendered; a file of the review opened again shows its source. (#596)

- `d` in Python showed each declaration twice when `sys.path` lists a directory and its
  `site-packages` both, as a pyenv, uv or python.org `python3` does without a `.venv`. (#329)

- `d` in C reads no declaration inside a multi-line `#define`, and a one-line `typedef struct
  client { int flags; } client;` declares `client` alone: `return flags;` and `return args;`
  jump to the global they read instead of offering a macro's parameter or a struct's field.
  (#382)

- `d` in TypeScript and JavaScript on an arrow function's parameter itself, `crate` in
  `crates.map(crate => 0)`, offers a namesake elsewhere under "at a declaration", or stays on
  the line when there is none. It jumped to a module-level `const` of the same name. (#534)
- `d` in Kotlin names the members of a class whose header wraps over lines, `class Repo @Inject
  constructor(` … `) : Base {`, and of its `companion object` as those of a one-line header:
  the status reads `getTopics → Repo.getTopics` and `DEFAULT → Repo.DEFAULT`, and `Repo::m`
  and `Repo.DEFAULT` find them. The walk up to the class stopped at the `) : Base {` line and at
  `companion object`, so those members had no class in their name. (#523)
- `d` in Swift on a function's parameter in its header, as `attempt` in
  `func probe(_ attempt: Int) {`, answers as on any declaration: the line itself, or the
  namesakes offered under "at a declaration". It jumped to a lone namesake elsewhere. A name a
  `for`, an `if let` or a closure binds over an outer one of the same name answers the same way;
  it jumped to the outer one. (#533)
- `d` on a key of a Rust struct literal, `hyperlink` in `Printer { hyperlink: 1 }` or `Self {
  hyperlink: 1 }`, lands on the field `hyperlink` of `Printer`, the project's or a dependency's.
  It jumped to a method `hyperlink()` of the same name, or said "no definition". (#529)
- `d` no longer crashes merl on a line where a non-ASCII character stands next to a name: in
  Rust inside the brackets of a call whose name ends in a combining accent (`méthode(42)` as
  macOS spells it), in PHP on a namespaced name after a `©`, and in C or C++ inside a block
  whose header holds non-ASCII names on both sides of a bracket. It panicked, which left the
  terminal unusable until `reset`. (#543)
- `d` in Go on a parameter's type named like the method it belongs to, the second `Send` of
  `Send(msg Send) error`, jumps to `type Send`. It offered a picker of `type Send` and every
  method `Send` beside it. (#536)
- `d` in Ruby on a method written `def User.build` inside `class User` names it `User.build` in
  the status line, and its parameter `User.build.arg`: the class was named twice,
  `User.User.build`. (#535)
- `d` in C# on a constant after `is`, `Max` in `x is Max` with a `const int Max`, lands on the
  constant when no type of that name is in sight. It said `no definition for Max`. (#581)
- `d` in Swift on a call of a local function or type, `vent()` under `func vent() {}` declared
  inside the method, lands on that local declaration, `(local)`, from the method's body and from
  a function nested in it, whether it is declared above the call or below; two local overloads
  are offered together. It jumped to the type's member of the same name through `self`, or
  offered both. (#577)

## [0.8.0] - 2026-10-01

### Added

- In `--review`, `s`, `D`, `u` and `d` find the code the branch deleted as well as the files on
  disk. A deleted line in their lists is a row like any other, told apart by the gutter's `▎`
  in red, as an added one is by its green, and Enter lands on it. `d` on a deleted line reads
  the code as the base had it: it opens the function the call called, on its red lines when the
  branch deleted or rewrote it, on its line now when the branch kept or only moved it, and `[`
  goes back. On any other line `d` looks in the branch's code first and opens a deleted
  definition only when the branch has none. (#440)
- `d` in Go follows a table test: in `for _, tc := range []struct {…}{…}` and in a range over
  `tests := []struct {…}{…}`, `tc.name` lands on the field of the struct written in place,
  `name → struct{…}.name (via tc: struct{…})`, and so does the key `name:` of an element of
  the table. It read the loop from its `}{` line, so `tc` was not bound and `tc.name` jumped to
  a namesake elsewhere or offered every `name` of the project. (#330)
- `d` in Go proves a receiver whose type the standard library or a `go.mod` module declares:
  `wg.Add` on a `sync.WaitGroup`, `t.Errorf` through the `common` a `testing.T` embeds,
  `ctx.Err()` on the `context.Context` interface, `r.URL.Path` through `*http.Request`, `srv`
  from `httptest.NewServer(…)`, and a key of `sync.Pool{New: …}`, each read-only in GOROOT or
  the module cache. It offered every method of the name in GOROOT and the module cache, often
  hundreds and often without the field, and took a third of a second or more for it. (#334)
- The hidden characters a file can hold are on screen, in every file and in `--review`: the
  bidirectional controls behind "Trojan Source" (U+202A–U+202E, U+2066–U+2069, U+200E, U+200F,
  U+061C) and the zero-width U+200B, U+2060 and U+FEFF are drawn as their code, such as
  `<202e>`, on an amber of their own that no diff uses. The cursor steps over one in a press and
  Delete removes it; a ZWJ inside an emoji and a BOM at the start of a file stay as they are.
  (#401)
- `merl --reviews` prints your review sessions of the last 30 days, newest first: the branch,
  which round of it the session was, the files, hunks and lines under review, the active time
  and how much of it was on the review's files, and the excursions, the jumps with `d`, `u`, `D`,
  `s` or `o` from a file of the review out of it; then the median time of a first round and of a
  later one. merl notes every `--review` session in `~/.local/state/merl/reviews.tsv` on exit,
  next to `keys.tsv`, and shows nothing while you review. Only the time between presses counts,
  a gap longer than five minutes as five, so a review left open over lunch is not an hour of
  review; a session closed with `q` and nothing else is not noted, a `git switch` during a review
  ends its session and starts one for the branch now checked out, sessions older than 30 days
  are dropped, and `--tutor` and `--drill` note nothing. (#242)
- `p` shows a Markdown file rendered, in place of its source, and `p` again shows the source, at
  the same place both ways; Enter in the preview edits the source where it stands. Headings,
  emphasis, lists and task lists, quotes and GitHub alerts, tables in box drawing aligned as
  their `:---:` says, code blocks in the theme's colours, rules and footnotes render; links show
  their text, images their alt text. The preview is rendered from the open buffer, so a file an
  agent rewrites renders again, and it reflows to the pane: a table wider than the pane narrows
  its widest columns and wraps inside their cells instead of falling apart. Reading keys move a
  cursor row; `/`, `v`, `d` and `u` have no word or column to act on there and do nothing. In
  `--review` the diff stays on the source: `p` on a file of the review says `in review`. The
  tutor has a Markdown plan and a lesson for it. (#249)
- Short forms of the launch flags: `-r` for `--review`, `-b` for `--base`, `-t` for `--theme`,
  `-d` for `--drill` and `-k` for `--keys`. `merl -r feature -b origin/dev` is
  `merl --review feature --base origin/dev`. (#238)
- Inside a long function whose first line has scrolled off, that line stays pinned on top of
  the code with its line number, on a band of the cursor line's colour, so the screen always
  says which function this is: in a review, where `c` drops you in the middle of one, and
  everywhere else. A method pins its `impl` or `class` too, two lines at most; a loop or an `if`
  pins nothing. The code starts under the band, so no line hides behind it, and the pages,
  Ctrl+D and Ctrl+U move by the rows left under it. (#248)
- A line longer than merl draws (20 KB: a minified bundle, a one-line JSON dump) ends in a dim
  `…` right after its last drawn character, wrapped or not, so a cut line never reads as whole.
  (#283)
- In `--review`, `u` and `s` mark each row on a line the branch added or changed with the
  gutter's `▎`, in its colour, and leave an untouched line's row blank, so the readers a change
  did not reach stand out; the rows keep their order. `o` lists the review's files first, each
  with its panel letter, then the rest of the project as before. `review_list_marks = false` and
  `review_open_files_first = false` in `~/.config/merl/config.toml` turn either off. (#246)
- A macOS Intel binary, `merl-x86_64-apple-darwin.tar.gz`, ships with each release. (#394)
- `d` in Markdown (`.md`, `.markdown`, `.mdx`) follows the link under the cursor, on its text or
  its target: `[README](../README.md#languages)` opens `README.md` at its `## Languages` heading,
  `[below](#setup)` goes to a heading of the same file, `#L12` to a line, and a reference link
  goes through its `[label]: target` definition. A code span naming a file of the project,
  `` `src/search/kind.rs:30` ``, opens it; a bare name several files carry is a picker of them.
  A missing file or heading says so, and a link in a code block or a comment is not followed.
  `D` no longer lists the examples of a README's code blocks as declarations. (#421)
- GraphQL: `d` in a `.graphql`, `.graphqls` or `.gql` file lands on a `type`, an `interface`, an
  `input`, an `enum`, a `union`, a `scalar`, a `directive`, a fragment from its `...spread`, a
  named operation, a field (`email → User.email`) and an enum value; on the path of an
  `#import "./parts.graphql"` it opens that file. `extend type`, a selection, an alias, an
  argument and a `$variable` are no declarations. `D` lists the types, directives, fragments and
  named operations. (#419)
- `d`, `u` and `D` in Protocol Buffers (`.proto`): `d` finds a `message` (a nested one too), an
  `enum` and its values, a `service`, an `rpc`, a field and a `oneof`; `d` on the path of an
  `import` opens that file; a type qualified by its package, `billing.v1.Money` or
  `google.protobuf.Timestamp`, lands in that package's files, and the well-known types `protoc`
  installs are reached, read-only. `D` lists the messages, enums, services and rpcs. (#418)
- `d` in C and C++ on a parameter or a local lands on its declaration, `i → crc32::i (local)`,
  and it hides every function, macro, global and system header of the name: `link` in
  `link->node` jumped to POSIX `link()`, and a variable declared a few lines up said `no
  definition`. The innermost block that declares the name wins, a block closed before the cursor
  does not count, a `for (int i = …)` binds `i` in its loop, and a lambda reads on into the
  function around it; `a && b == c`, `x & FLAG` and a declaration inside a string bind nothing.
  In a C++ method a bare member, `return filename_;`, lands on its class's field. A value, a word
  followed by `->` or `.`, is never a struct, a `typedef` or a `using` alias, so `group->pel`
  no longer opens the system's `struct group`. (#378)

### Changed

- `d` in Java and Kotlin looks in the scope around the cursor first. A parameter, a lambda's
  parameter, a loop variable and a local of the blocks around it answer as `(local)`, where `d`
  said `no definition` or offered namesakes from other files: `directionParams →
  SortUtils.resolve.directionParams (local)`. A name the method's class declares, a field or a
  method, the members of its `companion object` and the properties of its primary constructor
  included, answers `via` the class, `scheduler → Use.scheduler (via Use)`, and one the class it
  extends declares, `via` that class, before the declarations of the name in the rest of the
  project. Kotlin's `it` and the implicit receivers of `with` and `apply` are not read. (#376)
- `d` in PHP on `$this->name`, `self::NAME`, `static::name()` and `parent::name()` reads the
  class the cursor is in, the traits it uses and the classes it extends, and lands on the one
  declaration, `open → BaseStorage::open (via $this: ImageStorage)`, where it offered every
  declaration of the name in the project: a picker for most, and a jump to another enum's case
  for `self::INVALID`. A parent from `vendor/` is read from its own file, and a member it does
  not declare is `no definition` rather than a namesake of the project. (#356)
- `d` in TypeScript and JavaScript reads fewer calls as declarations and finds more real ones.
  A call that passes a callback, `it("works", async () => {`, or wraps after its `(` and closes
  with `);` is no method, so `d` on it no longer says `at a declaration` over thousands of
  namesakes, and `type NodeSpec,` in a wrapped import list is no type alias. An optional method
  signature wrapped over lines, `onCodePathEnd?(` over `): void;`, and the fields of a class
  whose header wraps at a type argument, `implements Base<{` over `}> {`, are found by name.
  (#343)
- `d` in TypeScript and JavaScript on a bare name that the file declares jumps there, `local`,
  instead of opening a list of every namesake in the project: a `type Props`, a `function
  report` inside a rule's `create`, a `class Config`. A declaration at the top of the file counts
  wherever it stands, so a styled `const Container` at the bottom of a component is found from
  above it. Several declarations of the name in one scope, such as an `interface` beside a
  `namespace`, are a list of those alone. (#337)
- `merl -r BRANCH` reviews a branch another worktree has checked out, an agent's say, in that
  worktree, as `merl -r` started there would: nothing is fetched, switched or reset there, and its
  work not committed yet is part of the review. Before, merl exited with git's `already used by
  worktree`. (#396)
- In `merl --review` the lines the branch deleted are lines of the text, as they are on a GitLab
  or GitHub diff page: the cursor stands on them, and every move, Up, Down, the pages, `{` and
  `}`, Home and End, the words, goes through them as through the file's own lines, so a deletion
  taller than the pane is read line by line and the lines deleted at the end of a file are
  reached with Down. Shift+moves and `v` select them, Ctrl+C copies them as they were, and `/`
  finds text in them. `c` and `C` stand on the first line of a change, its first deleted line
  when it starts with a deletion. On a deleted line the status bar reads its number in the file
  the branch started from, negative: `-9:5`. Nothing edits a deleted line: typing on one, or on
  a selection that holds one, says `deleted`.
  `:12` and the gutter still count the branch's lines. For the selection to show on the red
  tint, eight themes take a selection colour a shade further from their background, in every
  file: rose-pine, rose-pine-moon, melange-dark, bamboo, cendre, ayu-light, jellybeans-light and
  neomodern-light. (#439, #279, #296, #408)
- `merl --review feature` reviews `feature`: the branch goes after a space, as the base does after
  `--base`, and `--review=feature` still works. A file after a bare `--review` is now read as the
  branch: `merl --review` opens on the first hunk, and `o` opens any file. (#238)
- `merl -r origin/feature`, the name as `git branch -a` or a merge request shows it, reviews
  `feature` as `merl -r feature` does, where git refused to switch to a remote branch. origin
  without that branch is an error, `merl: no branch feature on origin`, even when a local
  `feature` exists; offline, the local branch opens with `origin/feature not fetched`. A local
  branch literally named `origin/feature` is still that branch, and other remotes' prefixes are
  part of a local name, as before. (#271)
- `merl --review` paints the diff as GitHub does: the lines the branch deleted on a red tint,
  in their syntax colours instead of grey, the lines it added on a green one, and on a changed
  line the words that changed on a stronger tint, on the old line and on the new. A deleted line
  wraps like the text instead of ending in `…`. Where a block deletes a different number of lines
  than it adds, as when a comment goes in above the changed line, the lines still pair by what
  they have in common; GitHub and GitLab paint nothing there. The colours come from each theme's
  background, so every theme, a user's own included, has them. (#165)
- `d` on `Type::name` of a Rust type the project declares more than once lands in the type the
  file's `use crate::…` or `use super::…` names: `Cache::new` behind `use crate::store::Cache;`
  is the `new` of an `impl Cache` in `src/store.rs` or `src/store/mod.rs`, `via import`, where
  it was a picker of every `new` in the project, `by name`. Only a `use` at the top of the file
  counts, and a type of the name in the file itself, a name bound twice, a binary under
  `src/bin/` or a module with no `impl` of the type stay `by name`. (#227)
- `d` in C# on `Offer.Cut`, where `Offer` is an `enum` the project declares, lands on `Cut` in
  the enum's body, `via Offer`, where it found nothing: one member per line or several on one,
  with a value or an attribute. The enum has to be in a namespace the file sees, by its own
  namespace, a `using`, a `global using` of its project or the path written out
  (`Shop.Pricing.Offer.Cut`); a bare `Cut` still has no rule. (#466)
- `d` on a bare name in Rust lands on the item the file declares under it, `helper: in this
  file`, where it was a picker of every file's namesake: Rust sees another file's items only
  through a `use` or a path. The item counts where the cursor sees it: a `fn` nested in the
  function, the inline `mod` around the cursor or the file's top level, and the file's own items
  inside a `mod tests { use super::*; … }`. A name the function binds before the cursor, as a
  `let`, a parameter or a closure's, and a name a `use` imports stay as before. `Type::new` where
  the file declares `Type` and another crate a `Type` too lands in this file's
  `impl Type`, `via Type`. (#363)
- `merl --review` keeps the files marked viewed from one start to the next, per branch and base,
  in the repository's git directory, so a review in a worktree has them too. A file changed since
  it was viewed, on screen or between two starts, loses its tick, as on GitLab. A file that leaves
  the review for a while, as during a rebase stopped on a conflict, has its mark back when it
  returns. A review started on a detached HEAD, outside a rebase, keeps its marks only while it
  runs. The marks of a review untouched for 30 days are forgotten. (#240)
- The file panel of `merl --review` dims the line counts and `bin`, so the name reads first, and
  the bottom border gives the size of the branch, `3 files · +13 −1`. A long name of wide
  characters is cut to fit instead of pushing the counts off the panel.
  `review_panel_colours = false` in `~/.config/merl/config.toml` turns the dimming and the totals
  off. (#250, #450)
- On a file the branch did not change, the status bar of `merl --review` drops `hunk 0/0  file
  -/8` and reads as it does outside a review. (#286)
- `merl --review` folds a generated file, as GitHub and GitLab fold it: `c` stops on it once and
  shows a box instead of its text, with its name, its hunks and `+ −`; the next `c` goes on to
  the next file and ticks it viewed, and `C` comes back to it. Enter loads its diff, and `c` then
  walks its hunks; it stays loaded when the branch is reviewed again. Folded is what both forges
  fold: lock files such as `package-lock.json`, `pnpm-lock.yaml`, `poetry.lock`, `uv.lock`,
  `Cargo.lock` and `composer.lock`, `node_modules/`, minified scripts and their source maps, Go's
  `// Code generated … DO NOT EDIT.`, and paths `.gitattributes` marks `linguist-generated` or
  `gitlab-generated`. (#243)
- Enter in a list whose query matches nothing does nothing, as in VS Code's quick open: `o`,
  `D`, `T`, `s` and the lists of `d` and `u` stay open with the query, so Backspace fixes a typo
  instead of the query being lost. Esc still closes the list. `s` no longer closes on such an
  Enter with `no results for …`. (#288)
- With no file open, on the start screen and at the tutor's first lesson, the status bar no longer
  shows a cursor position: `demo/  [tree]` instead of `demo/  1:1  [tree]`. (#285)
- `d` in Java and Kotlin on an enum constant, `Offer.CUT`, lands on the constant in the body of
  the enum, `CUT → Offer.CUT (via Offer)`, instead of `no definition for CUT`, when the project
  declares one type of that name and it is an `enum`. (#457)
- A binary file (an image, a `.pyc`, a build artefact) opens on an empty pane with one centred,
  dimmed line, `binary file, not shown`, and no line number or cursor, instead of the text
  `binary file` as if it were the file's line 1. The status bar still says `read-only`. (#287)
- `d` in Python on a builtin says `next: builtin, no source` and stays put: a bare `next`, `map`
  or `ValueError` that nothing in the file binds, and a member of a value proven to be a builtin
  type, `replace: builtin, no source (via render() -> str)`. It opened a picker of every method
  of the name in the dependencies, or jumped to the only one, after a grep of all of them. A bare
  name nothing binds is no longer looked for among the methods outside either: only at the top
  of a module the file imports with `*`. (#336)
- `d` on a named argument lands on the parameter it names: `Basket(tariff=…)` on `__init__`'s
  `tariff`, `RefreshWindow(interval: 30, maximumAttempts: 1)` on the `init`'s `maximumAttempts`,
  `new self(name: …)` on the constructor's promoted `$name`, and a key of an object passed to a
  function, `<Tag size={2}>` or `const x: Opts = { weight: 1 }` on the key the parameter or the
  type declares. A callee with several declarations offers their parameters in a picker. (#316)
- `d` in Swift on a parameter, a closure's parameter, a `let` or `var` of the function you are
  in, or a name that `if let`, `guard let`, `while let`, `for`, `catch` or a `switch` case binds
  lands on where it is bound, `(local)`, as in Python, TypeScript and Go; a bare `catch` lands on
  its line for the implicit `error`. It searched the project by name: a picker of other types'
  properties and other functions' locals, or with one namesake a wrong jump, as a loop's
  `attempt` to a struct's property `attempt`. (#366)
- `d` in Ruby lands on a parameter, a block parameter or a local of the method you are in, as
  `user → SessionsController.user (local)`. It offered every method's `user = …` in the project
  or jumped to one. A call with no receiver, and `self.name`, lands on the method of the class it
  is made in, then of the modules the class includes and of its superclasses, before a namesake
  of another class: `track → SessionsController.track (via SessionsController)`. (#365)
- `d` in C# on a parameter, a lambda's parameter, a `foreach`, `for`, `catch` or `using`
  variable, an `out var`, a pattern variable or a local lands on its binding in the method you
  are in, `options → Refunds.Register.options (local)`, as in Python, TypeScript and Go. It
  searched the project by name, so it jumped to another method's local of the same name, or
  offered a picker of them, and a parameter had no definition. A primary constructor's
  parameters bind across the type's body, and a lambda's parameter only inside its lambda. (#345)
- `d` in Rust on a parameter or a local lands on what binds it in the block around the cursor,
  `config → Printer::hyperlink::config (local)`, where it jumped to a function of the same name or
  offered every file's `let` of it: a `let` and its patterns, an `if let`, a `while let`, a `match`
  arm, a `for`, a closure's parameters and the function's, wrapped over lines too. The nearest
  binding above the cursor wins, as Rust shadows: in `let x = x.trim();` the right-hand `x` is the
  earlier one. Another function's `let` is no longer offered for a name. (#353)

### Fixed

- `d` in Swift finds a function or an enum case declared with its name in backticks, as
  ``func `default`()`` or ``case `open` ``: it said "no definition", or jumped to a namesake
  elsewhere. (#463)
- `d` on a PHP `$variable` lands on its parameter or its assignment in the function you are in.
  It searched the project by the bare name, so `$weigh` jumped to a function `weigh()` and
  `$courier` to another method's local; a closure's `use (…)`, a `foreach` or `catch` target and a
  destructuring count too, and at the top of a file the file's own assignments. (#464)
- A find match keeps the text's own colours on its tint, as in VS Code. In a theme that tints
  matches without naming their text colour (github-light, vscode-light and -dark, koda, pencil
  and eight more) the matched letters were drawn in the background colour, 1.1:1 to 2:1 on the
  tint, and could not be read. (#480)
- `d` in Lua on a parameter or a `local` of the function you are in lands on it, `(local)`,
  where it jumped to a function of the same name in another module. A `local` inside another
  function, or behind a dot, is no longer offered, and a table key is not read as the local of
  its name. (#461)
- `d` in Elixir reads a name with its trailing `?` or `!`: on `ship!` it finds `def ship!` and
  not `def ship`, and on `Jason.encode!` no longer jumps to the project's own `def encode`. A
  qualifier behind an `alias` (`W` of `alias Shop.Warehouse, as: W`, `Tariff` of
  `alias Shop.Pricing.{Tariff, Coupon}`) and a module written out in full, a `defprotocol`
  included, lead to that module's function instead of a picker of every namesake, and a call
  such as `Shop.currency()` no longer offers the module attribute `@currency`. (#459)
- An edit key with nothing to take does nothing: Alt+Delete at the end of the file, Alt+Backspace
  at its start, Ctrl+X on an empty only line, an empty paste. Each was an undo step that changed
  nothing, so the next Ctrl+Z seemed to do nothing, and it cleared what Ctrl+Y would redo. (#455)
- Ctrl+Y after undoing a Tab over several lines puts the cursor where the Tab left it. It stood at
  the end of the last indented line. (#456)
- In a GitLab CI file, `d` on the value of `stage:` lands on that stage in the file's `stages:`
  list, flow or block form, and says `no definition` in a file without one. It jumped to the job
  named after the stage, `build:` for `stage: build`, which is how most pipelines name them.
  (#473)
- `d` in Java and Kotlin no longer lands on a local of another function or a `private`
  declaration of another file: `Modifier.height` jumped to a `val height` inside some function
  elsewhere, and `isBlank(s)` to a `private static` method of another class. A local answers
  only below it in its own block, never behind a `.` or a `::`, and a `private` declaration only
  in its own file; when one declaration is left that way, it is offered in the list rather than
  jumped to, since it was still found by name only. (#357)
- `d` in Java and Kotlin reads `Type::method` as `Type.method`: `Inner::getName` jumps to the
  `getName` of `Inner`, and `this::show` or `this.show` to the `show` of the class around the
  cursor, where they listed every method of that name in the project. A Kotlin extension is
  named by its receiver, so `Topic::asExternalModel` jumps to `fun Topic.asExternalModel()`
  among the extensions of other types, and `val Topic.testTag` declares `testTag`, no longer a
  second `Topic`. (#362)
- `d` in PHP reads `$x->name` and `$x?->name` as the member they are: a call finds the
  methods of that name, anything else the properties, in the project and then in `vendor/`, the
  `@method` and `@property` tags of a class's docblock included. It searched the bare word, so
  `$join->where(…)` on a Laravel query landed on a local `$where = […]` of an unrelated class,
  `$request->input(…)` on a property, and `vendor/` was never read. A chain broken before its
  arrows reads as one line, and a `.`, which concatenates in PHP, is no member access. (#348)
- `d` in PHP finds a typed class constant, `private const int LIMIT = 500;`, where it said
  `no definition`, and the `@property`, `@property-read`, `@property-write` and `@method` tags
  of a class's docblock, the way Laravel declares Eloquent columns: `$song->title` lands on the
  tag, `title → Song::title`. A `namespace …\Support;` line no longer answers `Support` in
  `use Illuminate\Support\Facades\Route;`, nor a class called like its last part: a segment
  of a qualified name finds only the namespace written up to it. (#344)
- `d` in Go finds a name declared inside a grouped `const (`, `var (` or `type (` block: an
  iota enum, `time.Hour`, `http.StatusOK`, a type of a `type (` block. It said `no definition`,
  or jumped to a namesake elsewhere. A field of a struct inside the block, and a `var (` block
  inside a function, still declare nothing of the package. (#326)
- `d` in Go on a key of a composite literal, `Address` in `Order{Address: addr}`, lands on the
  field of the literal's type, `Address → Order.Address (via Order{…})`, also for an element
  whose type is elided (`[]Item{{Name: "a"}}`) and a type of another package. It looked the key
  up as a bare name and jumped to a namesake type, method or function. A map's keys stay values;
  a literal whose type is not read (an anonymous struct, a type outside the project) offers what
  the name finds and never jumps to one. (#327)
- `d` in Go reads the locals and parameters above a label: gofmt writes `scan:` at the left
  margin of a function, and the scope walk took it for the function's end, so a local used
  below it gave a namesake from elsewhere or `no definition`. And on a name that
  `n, err := second()` declares again in its block, `d` lands on the first declaration, which
  the `:=` reuses, where it offered both lines. (#330)
- `d` in Go looks a bare name up where Go does: a local, a name of the file's own package, of a
  dot import, or a predeclared one (`len` lands in GOROOT's `builtin/builtin.go`). `pkg.X` is
  looked for in `pkg`'s directory only, since Go has no re-exports. It searched every package
  of the project, GOROOT and the module cache, so a name it missed jumped to a namesake of
  another package, a method or another function's local; now that is `no definition`. A
  `package x_test` file no longer sees the names of `package x`. (#332)
- `d` in TypeScript and JavaScript no longer offers another file's function locals: a
  `const`, `let`, `var`, `function` or `class` inside a function, a method or a block is out of
  sight there, in the project and in the dependencies. `Object.values(o)` jumped to a `const
  values` inside some other function, and `node.callee` to a `const callee` of another file. A
  method named by a string or a computed key, `"NewExpression:exit"(node) {`, binds its
  parameters, so `node` there is the parameter. (#339)
- `d` in TypeScript and JavaScript follows a barrel to the declaration: `import { Group } from
  "./models"`, where `models/index.ts` says `export { default as Group } from "./Group"` or `export
  * from "./helpers"`, lands on the class in `Group.ts`, where it fell back to the search by name
  and opened a list of every namesake, or jumped to the wrong one. A module that imports a
  default and exports it again, `export default Text;`, is followed to the module that declares
  it, where `d` stopped on that line. (#335)
- `d` in TypeScript finds a class or an interface whose type parameters prettier wrapped,
  `class User extends Model<` over its type arguments over `> {`: it was dropped as a wrapped
  call, so `d` said `no definition` or jumped to the one namesake left, a client-side model for
  the server's. The return type of an arrow, `): Node => ({`, is no longer read as its
  parameter, which hid the import of `Node`. (#331)
- `d` in JavaScript reads a `require` as an import. A name that `const { helper } =
  require("./m")` or `const Segment = require("./seg")` binds leads into the required module,
  where it stopped on the `require` line; `utils.helper` behind `const utils = require("./m")`
  finds `helper` there, `Segment.make` the `make` of the class that `module.exports = Segment`
  hands out, and `d` on `utils` itself lands on its `module.exports =` line. A `const` continued
  over several lines binds every name it declares, where the names after the first were found
  nowhere. `require("debug")("app")` returns something else and stays a local. (#328)
- `d` in Rust on `x.method()` where the type of `x` is not known lists the methods of that name
  in the project, the standard library and the dependencies the cursor can reach, the traits'
  first, where it jumped to a lone project namesake: `v.unwrap()` on an `Option` landed on a
  private `unwrap` of another crate, `n.clone()` on the project's `impl Clone for Error`, and
  `s.to_string()` said `no definition`. When every candidate is the method of one trait or an
  `impl` of it, `d` jumps to the trait's method, `clone → Clone::clone (via trait Clone)`. (#358)
- `d` in Python and Go follows a typed chain through a type whose module or package has a
  line shaped like its declaration inside a docstring or a raw string: `self.tariff.rate()`
  jumps to `Tariff.rate`. That line counted as a second declaration, so the chain broke and
  `d` offered every `rate` of the project. (#453)
- `d` in Ruby reads names as Ruby does. `empty?`, `save!` and the setter `name=` of `x.name = v`
  are methods of their own, so `fetch` no longer lands on `def fetch?`. `Const.meth` is a class
  method: `def self.meth`, a `def` in `class << self`, in an `extend self` or `module_function`
  module, or in the `class_methods` of a concern the class includes; `Const.new` finds
  `initialize`, and an instance method of the class, or a method of another class by name, is
  never the answer. `class A::B` declares `B`, not `A`, `A::B` in code is a path, and a
  superclass right of `<` is a use of the name. (#387)
- `d` in Ruby on a method of a value, such as `logger.info` or `items.each`, offers the one
  method of that name the project declares in a picker instead of jumping to it: the core and the
  gems are not read, so it may be theirs, and was in most of such jumps in a real project.
  `Const.meth`, `self.meth` and a bare call still jump. (#390)
- In `merl --review`, `c` or `C` after a `d`, `u` or `s` into a file the branch did not touch goes
  back to the hunk you left, and the next `c` goes on from there. It opened the first file of the
  review (`C` the last), and the way back was one `[` per jump. The hunk is found again by its
  place among its file's hunks, so an agent moving it meanwhile does not lose it. (#239)
- Enter on a row of `d`'s list, of `u`, `D` or `s` puts the cursor on the word the row is
  about, as a jump with one match does: the declared name for `d` and `D`, the use for `u`, the
  start of the hit for `s`. It went to the start of the line, so the next `d` or `u` asked
  about `def` or the indent until the cursor was walked onto the name. (#236)
- The status bar names a file outside the project from the root it came from, as the `d` picker
  does: `json/__init__.py` instead of the whole path to the interpreter. A Rust crate or a Go
  module keeps its own name there and in the picker, `serde-1.0.200/src/lib.rs`, so it never
  reads like the project's `src/lib.rs`. A path still too long for the pane is cut from the left,
  `…/json/__init__.py`, so the column, `read-only` and the reason `d` gave stay in sight; in a
  120-column pane they fell off the edge. (#235)
- `merl --tutor` and `merl --drill` no longer save a theme picked with `T` and Enter to
  `~/.config/merl/config.toml`: the theme lasts the session. A learner who pressed Enter in the
  task on Esc lost their own theme. (#278)
- Enter in the `T` picker on a theme of your own that does not load keeps the picker open with
  the load error and saves nothing. It saved the name, and every start after exited on the broken
  file. A configured theme that fails at start now names `config.toml` and the theme set there
  beside the cause, so the way back is in the message. (#277)
- In a line longer than merl draws (it shows the first 20 KB of a minified bundle or a one-line
  JSON dump), the cursor stays on the drawn part: `End`, `Ctrl+End`, the arrows, the word moves,
  `/` and a jump from `d`, `u` or `s` stop where it ends, and `Right` there goes on to the
  next line. They put the cursor at the real end of the line, past everything on screen, with a
  column in the status bar no drawn char had. (#284)
- `u` on a name with a hyphen in a Makefile, Terraform, a Dockerfile or YAML lists that name
  only: `db-main` no longer lists `db-main-2` or `db-main-replica`. In code, where `db-main-2` is
  a subtraction, the line is still listed. (#281)
- Ctrl+X on the last line of a file takes the line with its break, as on any other line and as in
  VS Code: the cursor goes up a line, at its column. It left an empty line behind. Ctrl+C and
  Ctrl+X on the last line copy it with its line break, so it pastes as a whole line like every
  other line's copy. A file of one line is still left with one empty line. (#282)
- `d` in Python on a name an import binds to a module of the project opens that module:
  `views` in `from shop import views`, in `import shop.views` or in `views.index`, `shop` in
  `import shop`, and `from . import views` too, a package at its `__init__.py`. It said `no
  definition for views`, or jumped to a function called `views` elsewhere. A comment inside a
  bracketed import, `a,  # noqa: F401`, no longer hides the name after it, so `d` on that name
  goes through the import instead of offering its namesakes. (#280)
- A long paste into `/` no longer freezes merl and then aborts it: the query holds up to 1,000
  characters, and a paste goes into a prompt or a list's query in one go, searched once. It went
  in one key at a time, compiling the query again at every character, and a query past the regex
  size limit aborted merl with the terminal left in raw mode. (#267)
- Scrolled into a line that wraps, `t`, the tree shown again or a resized terminal leave the
  cursor on its own line. It was drawn one row below the line the status bar names, and a letter
  typed after Enter landed on the line above the highlighted one. (#412)
- A named pipe (FIFO), a socket or a device in the project is not in the tree and not searched,
  so `u` and `D` no longer freeze merl and `s` no longer stalls on one, and `merl PIPE` exits
  with `not a regular file` instead of hanging before its first frame. (#405)
- A symbolic link to a directory is a directory in the tree, read from disk when you expand it,
  like an ignored one; its files open, read-only when they lie outside the project. The walk does
  not follow it, so the searches read what they did and a link to `..` pulls nothing in. It was
  a file row that said `Is a directory`. `merl --review` opens on the first file with a hunk, and
  `c` and `C` pass the link as they pass a submodule; a link first in the branch made merl exit.
  Ctrl+N refuses a path a link leads out of the project with `outside the project`; it created
  the file out there. (#404)
- Inside tmux with its default settings, Ctrl+C and Ctrl+X copy: the text goes to a tmux paste
  buffer and, on tmux 3.2 and newer, to the terminal's clipboard. tmux's default `set-clipboard
  external` dropped the copy, and the status said `copied` while nothing was copied. (#395)
- In SQL, `d` on a schema goes to its `CREATE SCHEMA`: `CREATE TABLE shop.tariffs` declares
  `tariffs`, and no longer counts as a declaration of `shop`. `d` on `public` in `public.orders`
  jumped to `CREATE TABLE public.orders`, and on a schema created once offered every object in it.
  (#471)
- In a shell script, `d` on a name a `local` (or a `declare` / `typeset` without `-g`) binds in
  the function around the cursor lands on that local, and a local of another function is no
  longer offered: it opened a picker of every function's local and the function of that name,
  and jumped to another function's local when it was the only match. (#470)
- In SQL, a common table expression is a declaration only inside its own statement, where it
  wins over a table of its name: `d` on the table in the CTE's own body, or anywhere else in the
  project, goes to the `CREATE TABLE`, and after the `AS (…)` to the CTE, instead of a picker of
  both. (#472)
- In Zig, `d` on a local or a parameter lands on it, `(local)`: a `const` or `var` inside a
  function is no longer offered anywhere outside that function, and a declaration without `pub`
  no longer from another file, so `cap` in one function stopped offering, or jumping to, the
  `cap` of another. (#469)
- The lesson panel of `merl --tutor` and `merl --drill` grows to its text wrapped at the pane's
  width, and the code above gets the rows that are left. At 80 columns six lessons were cut after
  two rows, in lesson 3 before the key it asks you to press. (#261)
- The Linux binaries run on glibc 2.17 and newer: the x86_64 one needed 2.39 and stopped at start
  on Ubuntu 22.04, Debian 12 and older, the aarch64 one 2.18. A release that would need more
  now fails before the Homebrew tap moves to it. (#394)
- `d` in Python no longer reads the words of a comment after a plain `import a, b  # c, d` as
  imports: `d` on a name that follows a comma there went through a made-up import. (#298)
- `d` in Go reads a raw string ending in a backslash, `` `\` `` or `` `C:\` ``, as ending at its
  backtick. It kept the string open, and every declaration after it in the file answered
  `no definition`. (#325)
- `d` in shell scripts, Makefiles, Dockerfiles, YAML, SQL and Terraform: a glob such as
  `rm -rf build/*` or a lone backtick in a comment no longer hides the rest of the file, where
  every declaration answered `no definition`. Each reads its own comments, and the shell, a
  Dockerfile and Terraform their heredocs. (#436)
- A symbolic link to a file that lies outside the project opens read-only, `outside the
  project`, as a file behind a directory link out does. It opened editable, and a save wrote the
  file out there. A link to a file inside the project stays editable. (#448)
- In `merl --review`, Enter on the panel row of a symbolic link to a directory opens nothing
  and leaves the file shown and the status bar as they were. It put the raw OS error with the
  whole path in the status bar, `…/alink: Is a directory (os error 21)`. (#449)
- `d` in Go on the blank identifier `_` answers `no definition for _` at once. It jumped to an
  earlier `_`, as if it were a local of that name; every `_` is a fresh discard. (#476)
- `d` in a Makefile no longer reads an assignment inside a recipe, `GO=$(GO) ./build.sh`, as a
  declaration of the variable: a recipe line is a shell command, and `d` on `$(GO)` jumps to the
  `GO ?= go` make knows instead of offering both. A tab-indented assignment inside an `ifeq`
  outside any rule still declares. (#477)
- `d` in PHP reads `#` in PHP code as a comment, as `//` is, save `#[`, which opens an
  attribute: a glob such as `# loads lib/*` no longer hides the rest of the file, where every
  declaration answered `no definition`. The `#` of the HTML, CSS or JS around `<?php … ?>`
  stays text. (#488)
- `d` in C# reads a verbatim string ending in a backslash, `@"C:\"`, as ending at its second
  `"`, and `@$"…"` as the verbatim string it is. It kept the string open, and every declaration
  after it in the file answered `no definition`. (#475)
- `d` in Rust reads a string that runs over several lines as a string, a raw `r#"…"#` included:
  a declaration-shaped line of a test fixture or a `--help` text inside one is no declaration,
  and `d` on a word inside a string says `no definition` at once, save on the `{name}` a format
  string captures. A word of prose was looked up as a name: `Choose` in an error message jumped
  to a `struct Choose`, and `to` or `with` searched every dependency for a picker of namesakes.
  A lifetime, `'a`, opens no string. (#346)
- `d` in Ruby reads `#` comments, heredocs (`<<~SQL`, `<<-'EOS'`), `=begin` blocks and what
  follows `__END__` as Ruby writes them: the SQL of a migration's heredoc and the old code of a
  `=begin` block declare nothing, and a comment holding an odd number of backticks no longer
  hides every declaration below it in the file. Ruby was read with the C family's `//`, `/* */`
  and backtick template, so `User#prepare!` in mastodon answered `no definition`. (#379)
- `d` in C++ reads a raw string, `R"( … )"`, `R"sql( … )sql"` or `u8R"( … )"`, as a string: a
  declaration-shaped line inside one, such as a banner holding `struct Basket {`, is no longer
  offered beside the real declaration. (#465)
- A file that will not open is named in the status bar as an open file is, from the project root,
  with the reason in a few words: `src/locked.txt: permission denied`. It was the absolute path
  and the OS text, `Permission denied (os error 13)`, and the path could push the reason off the
  line; a path still too long for the pane is cut from the left. (#403)
- `d` in Elixir reaches the dependencies in `deps/`, which `mix new` gitignores: `Jason.encode!`
  jumps to `deps/jason/lib/jason.ex`, read-only, where it said `no definition` or landed on a
  namesake of the project. A module's qualifier narrows the search to the dependency that
  declares the module, so `Phoenix.LiveView.assign` finds `phoenix_live_view`, not Plug's
  `assign`. (#437)
- `d` in C and C++ on a type name lands on its class or struct. It offered a picker of the
  class, every `class X;` forward declaration in other headers and every constructor, and C's
  `typedef struct X { … } X;` as two rows; a bare `X` now lands on `} X;`, `struct X` on the
  opening line. With the class declared once, `Status::Corruption(…)` resolves `via Status`
  again instead of offering every `Corruption`, and `struct DBImpl::Writer {` is found as
  `Writer`, in `d` and `D`. A forward declaration inside a class body, two classes of one name
  and a construction, `Status(…)`, keep their pickers. (#368)
- `d` in C and C++ on a function jumps to its definition instead of offering it beside its
  prototype, `add: by name, 1 definition, 1 prototype`, and on a global past its `extern`
  declaration; overloads and `#if` / `#else` variants keep their picker. A `static`, a `#define` or
  an unnamed `namespace` of another source file is no longer offered, and a `static` of the file
  on screen is its answer. A `#define X` under `#ifndef X` yields to any other declaration of
  `X`: `strcasecmp` in redis jumps to the system's instead of a Windows-only header. (#364)
- `d` in TypeScript and JavaScript on a name imported from a package that is not installed
  (a fresh clone, a package of a monorepo not bootstrapped) lands on its import line and says
  `via import mobx-react (not installed)`. It offered the project's namesakes as if one of them
  were the answer, or jumped to the only one. (#392)
- `d` in TypeScript and JavaScript on a name of a destructuring or a parameter list wrapped one
  name per line, as prettier writes them, lands on the line of the name, on the name, instead
  of the `const {` or `function Row({` above it, so a second `d` goes on from there. (#393)
- `d` in Rust on `x.name` with no `()` behind it lands on the field `name: T` of a struct, one
  row per struct, and when the project has none, on the `pub` fields of the standard library and
  the dependencies; it landed on a method or a local of the name. A word inside an attribute is
  the macro it names (`#[derive(Debug)]`, `#[test]`, `#[tokio::main]`) or declared nowhere
  (`#[cfg(test)]`, `#[allow(…)]`), never a project item called the same. `Mode::Auto`, and a
  bare `Auto` behind a `use Mode::*;`, land on the enum variant, which said `no definition` or
  landed on a struct of its name. (#370)
- `d` in a Makefile finds a variable set only by `CFLAGS += -Wall` or for one target,
  `release: VERSION := 1.0`, where it answered `no definition`. A plain `CFLAGS = -O2` stays
  the only answer where there is one. (#499)
- `d` on a named argument, an object literal's key or a JSX attribute no longer lands on
  whatever else is spelled so: `vm.followTopic(followedTopicId = "a")` in Kotlin jumped to another
  file's local `followedTopicId`, `context.report({ node: lastItem })` to the enclosing function's
  parameter `node`, `getMany(ids: …)` in PHP listed fifteen `$ids =` lines. What it names is looked
  for in the callee or the literal's type only; when that is outside the project or not found, the
  status line says `node: key` or `ids: argument label` and nothing opens. Python, TypeScript,
  JavaScript, Kotlin, Swift, C#, PHP and Ruby. (#315)
- `d` in C and C++ on `x->name` or `x.name` lands on the field `name` of a struct, union or
  class, where it landed on a function, a `#define`, a global or a type of the same name, or
  said `no definition`: in redis `n->data` jumped to a `#define data`, in leveldb `m->level` to
  a method `level()`. Several fields of one name are a picker. A called `x->name(…)` is a method
  or a function-pointer field, never a free function. When the project has no field of the name,
  the system headers are searched for fields only, so `st.st_size` still finds `struct stat`. In
  a C++ constructor's `: filename_(name)` the name lands on the class's own field. (#359)
- `d` in Python on a module's name opens the module at its first line, `repos: module
  app/repos.py`: a word in the path of an import line (`repos` in `from app.repos import
  UserRepo`, `json` in `import json`), and a name an import binds to a module outside the
  project (`serializers` behind `from rest_framework import serializers`, `json` in
  `json.dumps`). It jumped to any method of the name in the dependencies, landed `json` in the
  base interpreter's pip, or said `no definition`. (#333)
- `d` in Python no longer jumps to a namesake that cannot be the answer. `self.client` in a
  subclass of Django's `TestCase` offers only what project subclasses of the class set, and
  says `no definition` without one, where it jumped to any project class's `client`.
  `User.objects` with `User` a class imported from a dependency is a member of `User` there,
  never a module-level `objects` of another package. The one method of a name found outside the
  project is offered rather than jumped to when a field of that name is declared outside too:
  `m.return_value` on a `mock.Mock` jumped to anyio's `TaskHandle.return_value`. (#342)
- `d` in Swift on a type the project declares lands on its `class`, `struct` or `enum`, where it
  listed every `extension` of it beside the type (a picker of 24 for Alamofire's `AFError`). A
  type the project only extends, such as Foundation's `Data`, offers its extensions rather than
  jumping into one as if it were the type. And a `let` or `var` inside a function is no longer a
  candidate behind a `.` or in another function: `session.request` lands on the method, not in a
  picker beside a test's `let request`. (#371)
- `d` in Ruby no longer jumps to a local of another method. A local `name = …` is a candidate
  only in its own method or block, and `@name = …` only for `@name`, in its own class, the class
  reopened in another file included. Behind a dot, as in `x.name`, only a `def`, an `attr_*` or
  an `alias` of the name answers: `uri.scheme` went to some other method's `scheme = …`, and
  `@name = name` read as a declaration of the `name` on its right. (#383)
- `d` in C# no longer lands on a project namesake of something the project does not declare.
  `Task.Delay`, `HttpStatusCode.Created` and any member behind a type name the project declares
  nowhere say `no definition`, where they jumped to a property or method of the same name; a
  private member of another type, and a local or a local function of another method, are no
  longer offered, so `claims.Remove(…)` stays off a private `Remove` of a test mock. (#355)
- `d` in a Makefile finds a variable declared by `define NAME` … `endef`, behind `export` or
  `override`, and `D` lists it. (#468)
- `d` in a Makefile with unsaved edits no longer drops an assignment the edits moved onto a
  line that is a recipe line on disk. (#505)
- `u` in a Makefile marks as declarations the lines `d` counts: not an assignment inside a
  recipe, and a `+=` or target-specific line when nothing assigns the name plainly. (#504)
- `d` in C++ counts the qualifier written on a declaration's line: on `Drawer::Scanner` it lands
  on the body `struct Drawer::Scanner {`, not on the forward declaration in the class, and on
  `Tariff::describe` on the out-of-line `std::string Tariff::describe()`. (#508)
- `d` on a word its line declares elsewhere, the call in `let total = total(order)`, looks it up
  as on any other line instead of offering its namesakes as "at a declaration". (#317)
- Enter in `D` on a large project opens the row the list ranks first, even when pressed before
  the list has caught up with the query, and a name holding `$`, `^`, `!` or `'` is found as
  typed. (#293)
- A new file that cannot be made, and a save that fails, say why in a few words as a file that
  does not open does, without `(os error N)`. (#507)
- `d` in Elixir lands on a function's parameter or a local bound above the cursor, and a bare
  call, an `@spec` or a module attribute on its own module's declaration first. (#460)
- `d` in Lua follows `require` to the module's file and reads `mod.name`, `mod.T.name` and
  `T.name` in the table it names, instead of offering every function of that name. (#462)
- `d` in Go on a parameter used in a body written on its function's own line, `func cut(xs
  []int, n int) []int { return xs[n:] }`, lands on the parameter. It jumped to a package-level
  constant or variable of the same name. (#524)
- `d` in Python on a bare call, `next(steps)`, never offers a method of that name: a `def` in a
  class is reached through a value or the class. Where the file declares a module-level `def
  next`, `d` jumps there instead of offering it beside `Courier.next`. (#522)
- `d` offers what implements a member only on the name its line declares. On another
  occurrence of the word on that line, such as a function its one-line body calls, a parameter
  of the same name or a Go type in its signature, it offered the implementations too; it now
  looks that word up as on any other line. (#517)
- `d` in Swift on the name a `for`, an `if let`, a `guard let` or a closure's parameter declares
  answers as on a `let`: at a declaration, its namesakes elsewhere offered in a picker, and the
  line itself when it has none. It jumped to a namesake elsewhere, often a field of the same
  name. (#525)
- `d` in Ruby on a method's parameter names it by its method in the status line,
  `SessionsController.on_success.user (local)`, as a local of the method is named: it read
  `SessionsController.user`, the way a field would be. (#526)
- The viewed marks of a review, a theme that cannot be read or saved, a review that cannot be
  listed again and the drill's log say why in a few words when a file fails them, without
  `(os error N)`. (#516)
- `d` in TypeScript and JavaScript on a name inside an arrow function written on one line,
  `items.map(item => item * 2)`, lands on the arrow's parameter, `(local)`. It jumped to a
  module-level `const` of the same name. (#531)
- `d` in TypeScript finds a method whose parameter is typed by an inline type literal,
  `paint({ a }: { a: number; b: number }) {`: the `;` inside it read as the end of a call, so
  `d` on `paint` elsewhere said "no definition". (#528)

## [0.7.0] - 2026-09-25

### Added

- `merl --drill [N]` trains the keys you do not press: N tasks on the tutor's sample project, 20
  by default, each saying what to do and never which key. A task counts when it is done with its
  own key, an alias included; done another way, or with `?` opened, it is a miss, and the same
  task comes again at once with the key named, then once more unnamed three tasks later. The
  status bar shows each answer's time, `✓ 0.8 s`. The keys unused or missed in the last 30 days
  of real work (`merl --keys`) and those missed or slow in the drill come most often, the keys
  never drilled first; every answer goes to `~/.local/state/merl/drill.tsv` right away. On exit
  merl prints the session's misses and slow answers. The drill counts nothing in `--keys`. (#209)
- `merl --keys` has a `missed` column: how often in the last 30 days a key would have done what
  you did another way in half the presses, saving three or more. `s` or `D` typed for the word
  under the cursor was `d` on its declaration, `u` on a use; `o` to a file one to three stops
  away in the jump history was `[` or `]`; a held or fast-tapped arrow, Shift+arrow, Backspace
  or Delete was the paging, word or line key that lands in the same place; in a review, a run
  into the next hunk, or `o` to the next file after the last one, was `c` / `C`. Only keys that
  work where you were count: `}` types in edit mode. Nothing shows while you work, and
  `--tutor` counts nothing. (#210)
- `merl --keys` prints how often each key has been pressed, in the last 30 days and in all,
  and when it was last: strongest first, so the keys you never press sit right above the prompt.
  merl counts them as you work, `--review` included, and adds the session's numbers to
  `~/.local/state/merl/keys.tsv` on exit; typing counts nothing, and neither does `--tutor`.
  An alias counts as its key: Ctrl+E as `o`. (#207)
- Review: a file `c` has walked to the end gets a tick in the panel, the last file on the `c`
  that has nowhere left to go. `m` puts the tick on the open file, or the panel's row, and takes
  it off. A ticked file that changes on disk loses the tick, on screen, while the agent works.
  The ticks last for the session; `c` / `C` still stop in ticked files. (#162)

### Changed

- `d` on a TypeScript name imported from a package installed more than once lands in the copy
  Node loads: the nearest `node_modules` that has the package or its `@types`, and a farther one
  when the nearer lacks the imported path (`lib/extra`), unless the nearer maps its paths with
  `exports`, which is then looked for as before; pnpm's link is followed to the version it
  points at, whatever the store directory is called, and a copy of JavaScript alone is read
  with the nearest declarations further up. A workspace root's
  copy, a copy another package depends on and another version in pnpm's store are no longer
  offered beside it: a name only such a copy declares is found `by name`, no longer
  `via import`, and one the copy's entry exports under another name
  (`export { parseCookie as parse }`) is followed to its declaration. A module of Node's own, such as `buffer`, is looked for as
  before, whatever npm polyfill of that name is installed, and a `node:` import is never a
  project file: `node:util` is `@types/node`'s, not a `src/util.ts` under `"baseUrl": "src"`. A
  workspace package linked into `node_modules`, and an alias import such as `@/lib`, is the
  project's own: `d` finds the name in its source, `by name`, and no longer in an old published
  copy another package depends on; a name it only hands on from a dependency is found outside,
  `by name`. (#141)
- `--tutor` sets every lesson up on its own: the sample project is unpacked anew, which drops
  what the last lesson edited, and the lesson opens on the file, line and word it is about. A
  lesson done the way it asks leads straight into the next; one that wandered off is put back.
  The lessons are the tasks the key drill will ask, one per key: the four that repeated a key
  (`t` to hide the tree, `w` to wrap again, `d` in a Makefile and on a declaration) are gone, the
  last two as a sentence in the `d` lesson, which leaves 21. The sample project has a long
  `notes.json` and a wide `export.csv` for the keys that page and wrap. (#208)
- Ignored files are in the tree, dim, as in VS Code's Explorer: a `.env` no longer needs
  `merl .env` from the shell. An ignored directory such as `node_modules/` or `target/` is one
  row, read from disk only when it is expanded, and followed live only while it is. `o` offers the ignored files of the walked
  directories (`.env`, `config/local.yml`), dim and after the rest; `s`, `u` and `d` search what
  they searched before. (#157)
- `c` / `C` outside a review do nothing and no longer say `not in review mode`. (#162)
- `?` and the README key table list the keys under what they do: files and jumps, search,
  review, editing, selection, movement, panels, general, instead of one flat list. (#188)
- Opening another file no longer empties the undo history: each file keeps its own for the whole
  session, as a VS Code tab that stays open does. Fix a line, `d` to see what it calls, `[` back,
  and Ctrl+Z still takes the fix back; Ctrl+Y works the same. A file an agent wrote while you
  were in another one comes back with the write as one more step on top, as if it had been on
  screen. (#163)
- Search ignores case whatever letters the query has: `/`, `s`, `D` and `o` find `SameCancel`
  for `sameCancel`, where one capital used to make the whole query exact and find nothing. There
  is no switch; `u` still lists a word's uses in its exact case. (#174)

### Fixed

- `d` on a default import in the project lands on its module's `export default`, no longer on
  what the module exports under that name otherwise (`export { x as dlocal }`). (#141)
- Opening `/` again on a pattern that matches nothing in the file says `no match`, as typing it
  did, instead of `0/0`. (#174)
- `merl --review=feat` reads what the merge request shows. A local `feat` left from an earlier
  review was opened as it was, so a second review showed the old code, and the base stayed where
  this clone last fetched it, so what the branch took in from `main` looked like its own. Now the
  branch and the base are fetched together and the local branch is brought to what was pushed,
  after a force-push too. Your own commits are never rewritten: when the branch has diverged, or
  local changes are in the way, the status bar says `diverged from origin/feat` or `behind
  origin/feat`, and `origin/feat not fetched` when the fetch failed. (#181)
- A file named with `[ ]`, `*` or `?`, such as `app/[id].tsx`, shows its own changes in the
  gutter and in review; git read the name as a pattern, so `app/d.tsx`'s marks, ghosts and
  hunks showed up in it. (#221)
- With `diff.interHunkContext` in the git config, two edits a few lines apart are two changes
  again: the gutter no longer marks the unchanged lines between them, `c` stops on both, and
  the second one's deleted line is shown. (#220)
- A row that starts with `⚠️`, `✔️` or `➡️` is drawn in place after Ctrl+D and the other
  scrolls, not a cell late. (#206)
- `d` on a field rebound from itself, `this.submit = this.submit.bind(this)` or
  `self.model = self.model.to(device)`, answers instead of aborting merl on a stack overflow
  with the terminal left in raw mode. (#175)
- Tab over a selection of several lines indents each of them, in one undo step, instead of
  replacing them with one indent. (#176)
- `d` on a name inside a call wrapped onto the next lines (`cast(`, `make(`, `new(`) no longer
  aborts merl. (#178)
- Under `--tutor` and `--drill` the `?` list and the pickers stop above the task panel, so the
  task and its tick stay in sight. (#222)
- `d` and `D` outside the project walk a Python directory once when `sys.path` lists it twice,
  apart (a `PYTHONPATH` entry, a `.pth` file): every hit there was offered twice. In a Rust
  project the cargo registry is listed once per `d`, not once per package of `Cargo.lock`. (#152)
- `merl FILE:LINE:COL`, what rustc, tsc, eslint, ruff and clang print, opens on that line and
  column instead of saying no such file; the column counts chars and stops at the end of the line.
  `FILE:LINE:` and a whole grep line quoted as one argument, `FILE:LINE:text`, open on the line,
  and a file really called `a:12` still opens as itself. (#161)
- A file that is one long line — a minified bundle, a one-line JSON dump, a source map — opens
  at once instead of freezing merl for seconds: a line longer than the 20 KB merl draws of it is
  no longer given to the highlighter and is shown plain, as VS Code stops colouring past
  `maxTokenizationLineLength`. The lines around it keep their colours. A 700 KB one-line
  `app.min.js` drew its first frame in 0.03 s instead of 4.1 s, and ten arrow keys over a `/`
  match took 0.04 s instead of 1.9 s; the `T` preview and the picker rows that quote such a line
  parsed it too, and no longer do. (#184)
- A row with an emoji of several code points (`⚠️`, `✔️` or `❤️` with their U+FE0F, a skin tone as
  in `👍🏽`, a joined `👨‍💻`, a keycap `1️⃣`) keeps all its text. merl measured the emoji a char at a
  time, one cell short or two cells long, so a full row lost its last letter at the right edge,
  and the cursor and the status bar column were a cell off, with typing landing beside the bar.
  The arrows, Backspace and Delete now take such an emoji as one step instead of stopping inside
  it and deleting half. (#185)
- `merl FILE` for a file in no git repository opens at once. It took the file's directory as the
  project and walked everything below it first, and for `~/.zshrc` that is the whole home: 15.6 s
  and 1 GB before the first frame, now 0.08 s and 14 MB. There the project is the files next to
  the one opened: the tree, `o`, `s`, `u` and `d` see them and nothing below. `merl DIR`, plain
  `merl` and a file inside a repository open the whole project as before. (#182)
- A file that starts with a UTF-8 byte order mark, as Visual Studio writes C# files and many
  Windows tools write scripts and exports, keeps the mark as its first bytes. It was the first
  character of line 1, so a line added at the top went in front of it, and the file stopped
  compiling (`invalid non-printable character U+FEFF`); Delete at 1:1 deleted the mark, and Right
  stepped over nothing. A file without the mark never gains one. (#177)
- Review: every line a branch deleted at the end of a file can be read. Down, PgDn and Ctrl+D on
  the last line scroll on through them until the last one is on the bottom row, as Up already
  brought in the deleted lines above a line; the cursor stays on the last line and Up takes the
  view back to it. Before, the view stopped at the last line and only the deleted lines that fit
  under it were ever on screen. (#179)
- `d` into the standard library and the dependencies no longer runs a program the project ships.
  In a Python project it ran `.venv/bin/python` to read `sys.path`, so a repository or a branch
  under review could run whatever it committed there on a keypress; the venv is now read, and the
  standard library is the one of the interpreter it was made from. Rust and Go are asked from
  outside the project: a `rust-toolchain.toml` no longer picks the `rustc` that runs, and a
  `go.mod` asking for a Go that is not installed no longer freezes `d` while Go tries to download
  it and then leaves `d` without the standard library for the session. A toolchain that fails to
  answer is asked again on the next `d`. (#183)

## [0.6.0] - 2026-09-21

### Added

- Ctrl+N makes a new file from the code, from edit mode or from the tree. The prompt asks for a
  path from the project root and starts in the directory of the open file or of the selected
  tree row; Enter creates the file with the directories it needs and opens it for editing, and
  the tree and `o` have it at once. A file that is there is opened, never overwritten; a path
  out of the project is refused. (#23)
- `d` in Go reads a build tag of the project's own as a plain `go build` does: unset. Of a type
  declared twice, under `//go:build gogit` and `//go:build !gogit`, `d` goes to the one that is
  built instead of asking; `cgo`, `gc` and `go1.N` count as set, `//go:build ignore` files drop
  out. `GOFLAGS=-tags=…` and `CGO_ENABLED=0` in the environment are honoured, and from inside
  the file under the tag both declarations are still offered. (#137)
- `d` no longer offers a line inside an embedded literal as a declaration: `literal_lines` reads
  a Swift or C# `"""` block, a C# verbatim `@"…"` (where `""` is a quote, not the end) and a PHP
  heredoc, so the SQL a migration embeds stops answering `d`. (#17)
- The project is live: a file created, deleted or renamed while merl runs (by an agent in the
  next pane, a `git checkout`, a build) shows up in the tree, in `o` and in what `s`, `u`, `d` and
  `D` search within a moment, with no key and no restart. The tree cursor stays on its entry and
  on its screen row, expanded directories stay expanded, an open picker keeps its rows until it is
  reopened. `.gitignore` is respected as at startup (a new `node_modules/` adds nothing) and an
  edited one is picked up. A burst of changes is one walk, off the UI thread; on Linux ignored
  directories are not watched (#75).
- The review is live: `merl --review` can stay open next to an agent working on the branch. A
  file it touches for the first time appears in the panel, the counts and `file 3/12` follow
  every save, commit, rebase and `git switch` within a moment, and a file whose changes were
  reverted leaves (the open one stays open, without marks). Untracked files that are not ignored
  are part of the review: listed as `A` with every line added, and `c` walks into them; a branch
  with nothing but a new, unadded module opens now. The open file, the cursor and both scrolls
  stay where they are, the panel cursor keeps its file, and nothing opens on its own. When lines
  are written above the hunk being read, the cursor goes down with its text, so the hunk stays
  the current one and `c` goes on from it. `git` runs off the UI thread; `HEAD` and the refs are
  watched explicitly, also in a linked worktree (#76).
- `d` and `D` in Zig, over every `.zig` file. `d` finds `fn name(` behind `pub`, `export`,
  `extern "c"`, `inline` and `noinline`, and the `const` or `var` the language declares everything
  else with — a type (`const Ledger = struct {`, `const Status = enum {`,
  `const Value = union(enum) {`), an import, a constant, a global and a local alike. A struct field
  has no rule, as a C field has none, and neither has a `test`: a word inside its description
  declares nothing, so `d` can never land on one. Zig has no literal that runs over lines — a
  `\\` string ends with its line — so the markdown a `\\` block holds is read as code. `d` leaves the project for the standard library
  where `zig env` says it is. `D` keeps the declaration pattern every language shares, which
  already reads Zig's `fn` and `const`, and adds the two forms it has no word for: a function
  behind `inline` or `noinline`, and a `test`, listed under its description. A `build.zig.zon` is
  painted as Zig but has no rules: the data format declares nothing. (#17)
- `d` and `D` in Elixir, over every `.ex` and `.exs` file. `d` finds every `def` form — `def`,
  `defp`, `defmacro`, `defmacrop`, `defguard`, `defguardp`, `defdelegate`, written with parens,
  with `do` or with `, do:`, a trailing `?` or `!` included — a `defmodule` or a `defprotocol`
  under the namespace it is written with, a `defstruct` field in either form, and a module
  attribute where it is given a value (`@timeout 5_000`), the `defstruct` line itself, not the
  continuation lines of a struct written over several. Several clauses of one function are
  several declarations and all are offered. `@spec`, `@type` and the other attributes the
  language and the libraries everyone uses own — ExUnit's `@tag`, Mix's `@shortdoc` — are
  directives, not declarations: `@spec parse(t) :: t` is a promise about `parse`, not its
  definition. A line inside an `@moduledoc """` heredoc declares nothing, as one
  inside a Python docstring does not. `D` lists modules, protocols and every `def` form from a
  rule of its own, where the pattern every language shares knew `def` and nothing else of the
  family and read the `x` of an anonymous `fn x -> …` as a declaration. (#17)
- `d` and `D` in Lua, over every `.lua` file. `d` finds a function in each form the language
  writes one — `function name(`, `local function name(`, `function M.name(`, `function M:name(`,
  `M.name = function(` and the `name = function(` of a table of handlers — and a `local`, one of
  several on the line included. A field holding anything but a function has no rule on purpose:
  `limit = 10` in a table constructor and a re-assignment inside a body are the same line, so `u`
  lists the uses instead. A `[[ ]]` or `[==[ ]==]` long string and a `--[[ ]]` block comment
  declare nothing, as a Python docstring does not. `D` lists functions from rules of its own, so
  `function M.setup(` is listed as `setup` where the pattern every language shares called it
  `M`, and `local function` is listed at all. (#17)
- `d` and `D` in PHP, over every `.php` and `.phtml` file. `d` finds a `function` (returned by
  reference too), a `class`, `interface`, `trait` and `enum`, a `const` and a `define('X', …)`, an
  `enum` case, a property with the type it carries and a constructor parameter promoted to one —
  all behind their `#[Attribute]`s and modifiers — plus an assignment that opens a line. A
  `case X:` of a `switch`, a `$key => $value` pair and `$this->name = …`, which writes to a
  property declared elsewhere, are not declarations. `d` leaves the project for Composer's
  `vendor/`, which is gitignored and so outside the project walk the way `node_modules` is, and a
  `use Illuminate\Support\Str` in column zero binds `Str` to that path, since PSR-4 spells a
  namespace the way the file system does. `D` lists the types and `const`s from one rule of its
  own and the functions and methods from another — two rows, because the hit cap is counted per
  row and one shared row would let a big project's methods crowd its classes off the list — so the
  declaration pattern every other language shares is untouched and nothing is listed twice; a
  property, an `enum` case, a `define()` and a magic method (`__construct`, `__toString`, the
  language's hook rather than the project's) are left out. (#17)
- `d` and `D` in Swift, over every `.swift` file. `d` finds a `class`, `struct`, `enum`,
  `protocol`, `actor`, `typealias`, `associatedtype` and an `extension` of a type — where a
  project keeps its own members of one, often the only place — a `func` past its generic
  parameters, `init`, `init?`, `subscript` and `deinit`, a `let` or a `var`, and an `enum` case,
  alone or among several on a line, with the associated or raw value it carries; all of them
  behind their `@attributes` and any modifiers, `private(set)` and a backticked name included. A
  `case .open:` or a `case let .open(x):` of a `switch` is a pattern, not a declaration, and a binding made by `if let` or `guard let` has no
  rule, since it rebinds a name declared elsewhere. `d` leaves the project for `.build/checkouts`,
  where SwiftPM keeps a package's dependencies as source; the standard library ships compiled,
  with no `.swift` file to read. `D` lists the types, the functions and the extensions from a rule
  of its own, so the declaration pattern every other language shares is untouched and nothing is
  listed twice; a `let`, a `var`, an `init` and an `enum` case are left out, as what a type holds
  is in every other kind. (#17)
- `d` and `D` in C#, over every `.cs` and `.csx` file. `d` finds a `class`, `struct`,
  `interface`, `enum`, `record`, `record class`, `record struct` and `delegate` past the generic
  parameters they declare and behind their `[Attribute]` lists and modifiers, a `namespace` under its last part, a
  `using x =` alias, a constructor behind at least one access modifier — a bare `Invoice(n)` is a
  call — and a method, a property, an event, a field or a local, told from a call by the type
  before the name, so `public int X { get; }`, `public string Name => _name;` and
  `int IComparable.CompareTo(o)` all count. An enum member has no rule: `Open,` in an `enum` body
  and in a collection initialiser are the same line, so `u` lists its uses. `d` stays inside the
  project, since a NuGet package ships compiled assemblies and the runtime's own source is not on
  the machine. `D` lists the types and the members from rows of its own, so the declaration
  pattern every other language shares is untouched and nothing is listed twice; a field and a
  constructor are left out, as in every other kind. (#17)
- `d` and `D` in C and C++, which are one kind over every `.c`, `.h`, `.cc`, `.cpp`, `.cxx`,
  `.hpp`, `.hh` and `.hxx` file, so a header finds what a `.c` or a `.cc` defines and the other
  way round. In column zero, where neither language has statements, `d` reads a function, a
  prototype, a signature that wraps and an out-of-line `Type::name(` definition; indented, it
  takes a method or a function only when its body opens on the line, so `return compute(x);` and
  `if (check(x)) {` are calls. It also finds `struct`, `class`, `union`, `enum`, `enum class`,
  `namespace` — behind a template head, a storage specifier and an attribute or export macro,
  a template specialization included — a `typedef` in every form, `using x =`, a `#define`
  (function-like too) and a global. When a header declares a function the project defines
  elsewhere, both are offered. An enum constant has no rule — `NAME,` in an `enum` body and in an
  initializer list are the same line — and neither has a field, a local or a template parameter:
  `u` lists their uses. `d` leaves the project
  for the system headers (the SDK `xcrun` reports, `/usr/include`, `/usr/local/include`,
  `/opt/homebrew/include`). `D` lists functions, methods, types, `typedef`s, `using` aliases and
  `#define`s from rules of their own, so the declaration pattern every other language shares is
  untouched and nothing is listed twice; a prototype and a `typedef struct x {` opening are left
  out, so a function and a type are one row each. A `.h` file now highlights as C++ instead of
  the Objective-C bat's syntax set gives it. (#17)
- `w` stops wrapping the open file: long lines are cut at the edge of the pane, `›` and `‹`
  mark a line with more to the right or left, and the view follows the cursor sideways (End shows
  the end of the line, Home the start). For Markdown tables, CSV and minified files, which
  wrapping takes apart. It is kept per file until merl quits, works in edit mode too, the status
  bar says `nowrap`, and `.csv` / `.tsv` files open that way. The tutorial has a lesson for it
  (#51).
- Shift+Left / Right extend the selection by a char, the step that was missing between a word
  and a line.
- `v` selects the word under the cursor, pressed again the line, then the paragraph between blank
  lines; a selection made by hand grows the same way. The tutorial has a lesson for it.
- Ctrl+C copies the selection in navigation too, with no trip through edit mode. Without a
  selection it still quits. Cmd+C / Cmd+X do the same from a terminal set up to pass them on
  (one Ghostty line, in the README), and Cmd+C never quits.
- Alt+Backspace (Option+Backspace on a Mac) deletes the word before the cursor and Alt+Delete the
  word after it, in edit mode and in every prompt and picker query; in edit mode each is one undo
  step.
- The `/`, `s` and `:` prompts and every picker query are edited in place, with the buffer's
  keys: arrows, Alt+arrows by word, Home / End, Delete, and Shift, Alt+Shift or Ctrl+Shift with an
  arrow, or Shift+Home / End, to select, so a typed-over or Backspaced selection replaces the
  query. Ctrl+A, Ctrl+E, Ctrl+W and Ctrl+U work as in a shell. `/` and pickers refresh on every
  edit, so `now` becomes `func now` without retyping it. Ctrl+letter no longer types the letter
  into a prompt.
- `/` reopens with the active query in the prompt, selected, as Cmd+F in a browser: typing
  replaces it, an arrow or Home edits it, so `now` becomes `func now` after a few `n` too. Esc in
  navigation clears the pattern and the next `/` opens empty.
- `d` follows a chain through a Python `@property`, `@cached_property` or
  `@functools.cached_property` and a TypeScript getter that declare their return type, so
  `self.repos.users.get_one` in a FastAPI service reaches the repository. One without a return
  type is where the chain breaks, and the search by name answers. (#87)
- `d` on `super().store` in Python and `super.store` in TypeScript lands on what the method
  overrides: the lookup of `self` / `this` started one level up, `store → Archive.store (via super
  of ColdArchive)`, where it used to list every `store` by name. Under several Python bases it
  jumps only when the answer needs no method resolution order. (#100)
- `d` reads a name from the innermost scope that declares it: a local hides a module-level or
  package-level name, a closure's variable the one of the function around it, a block's the
  function's, where the two used to disagree and leave a picker. A Python parameter named like a
  module-level `def` is the parameter. Two declarations in one scope that disagree, and an inner
  one with no readable type, are still a picker. On the name itself `d` lists the declarations of
  that scope only. (#100)
- A loop variable has the type of an element where the collection's type is written:
  `for repo in repos` with `repos: list[UserRepository]`, `for (const repo of repos)` with
  `UserRepository[]`, `for _, repo := range repos` with `[]*UserRepository` or `map[K]T`, written
  as an annotation, as the return type of the function the collection came from, or as Go's
  `make([]T, …)` and `[]T{…}`: `DeleteUser → UserRepository.DeleteUser (via repos:
  []*UserRepository)`. The collection itself, keys and pairs stay by name. (#100)
- `d` takes one more hop on a call: a local assigned from a method of a receiver whose type is
  proven has the return type that method declares (`info := e.RequestInfo()`,
  `repo = self.depot.people()`); a Python function with no annotation whose every `return`
  constructs the same class returns it, as TypeScript's already did; and a chain may hang off the
  call that starts it, `make_uow().users.delete_user`, `pkg.New(x).Run`, `new Depot().people`. A
  call of a call is still by name. (#100)
- A cast tells `d` the type: Python's `cast(T, x)` / `typing.cast`, TypeScript's `x as T`, Go's
  `v, ok := i.(T)` and the variable of `switch v := x.(type)` inside a `case T:`, assigned to a
  name or with the member hanging off the cast, `(x as T).find`, `i.(T).Find`. A cast to a type
  the project does not declare, a `case` of several types and `default` stay by name. (#100)
- `d` in TypeScript reads what prettier and the language write around a member (#100): a class
  header wrapped over several lines, a list of type parameters ending in `> extends Base<K> {`
  or the clauses over a lone `{`, no longer hides `this`, `super`, the fields and the bases of the
  whole class; a member access broken in front of its dots, `return this.db` over
  `.selectFrom(`, is one chain; `repo!.find()` and `uow?.users.find()` are the plain access;
  `const { repo, audit: trail } = this` hands the fields on; `new Local.Tool()` finds the class
  inside a namespace of the same file; a class a module declares under one name and exports under
  another, `export { Hono as HonoBase }`, is found by the import of the new name.
- `d` on a TypeScript `#private` member takes the name with its `#`, on the `#` and on the name:
  `this.#addRoute(` lands on `#addRoute(`, where it used to say nothing or find the public
  `addRoute`. (#100)
- In a workspace `d` looks for a TypeScript dependency in the `node_modules` of every directory
  from the open file up to the project root, the nearest first, where it used to read
  `<root>/node_modules` alone. Each is walked once; a package's own copy is listed by its path
  from the root. (#100)
- `d` proves more Go receivers: a package-level `var` declared in another file of the package,
  in a `var (` block or below the cursor (`defaultRepo.DeleteUser`); a type behind `type X = Y`,
  which is `Y`, where `type X Y` stays a type of its own; and a type declared once per platform
  (`clock_windows.go` beside a `//go:build !windows` file), where the file the host's `go build`
  compiles counts. A build tag that is no platform, two files that disagree and a question asked
  from inside a file the host does not build stay a picker. (#100)
- `d` on a Go package qualifier, `db` in `db.Get`, lands on the import line of the open file,
  `db: via import code.gitea.io/gitea/models/db`, where it used to list every `db` of the project
  by name. (#100)
- `d` proves more in Python. `from repos import UserRepository as Users` types a receiver as
  `UserRepository`. A module of the project that imports a name without declaring it, a package's
  `__init__.py`, hands it on: its own module-level imports are followed, `from .labels import *`
  included, four modules deep (`Session: via import store/sessions.py`); two sources, a name the
  module also assigns and an import inside a function stay by name. `Limits.MAX_USERS`, an `Enum`
  member and a dataclass field are read in the class body or a class above it
  (`RED → Color.RED (via Color)`); an attribute a method assigns to `self` is an instance's and is
  not. A class header wrapped over several lines keeps its name for `self` and its bases for
  `d` on a base's method. (#100)
- `d` on `Depot::open` in Rust, C++ and PHP answers `open → Depot::open (via Depot)` where it
  listed every `open` by name: the path in front of the word is joined with `::` as those
  languages qualify a name. Modules in front of the type count when the path starts inside the
  project (`crate::`, `self::`, `super::`, a file or a directory called so). The name of a type
  is no proof of which type: the project has to declare it once, and a `use` of the file must
  not bind the path's first name outside the project (`io::Error::new` behind `use std::io;`).
  `Self::`, a type that does not declare the word and a value's `.method()` stay by name. (#129)
- `d` says how it found the target. After a jump the status line reads
  `delete_user → UserRepository.delete_user (by name, 1 match)` or `load: via import json`. Over
  a picker the status line and the title read `delete_user: by name, 2 declarations`, and each row
  starts with the class, interface or receiver the declaration sits in and why it is listed. A
  module lookup that falls back past the module an import names, or a value whose name only
  matches a module, says `by name`. (#69)
- `d` on `x.word` where `x` is a value (a local, a parameter, `self.repo`) collects every method
  of that name, from the project and from the standard library and dependencies, instead of
  stopping: Python `def` in a class, TypeScript methods and signatures (read from `.d.ts` outside
  the project), Go `func (r *T) Name(`. One candidate jumps, several open the picker. (#69)
- `d` on a word an import brings in from the project's own code, or on a member of that module,
  searches only the file or package the import names, and says so:
  `UserRepo: via import app/repos.py`, `Open: via import store/`. Python absolute and relative
  modules and packages, TypeScript relative files, `index` files and `tsconfig.json` `paths`,
  default, named and namespace imports, Go packages under the project's `go.mod`. An alias finds
  the name it imports (`UR` behind `from .repos import UserRepo as UR`). A module that
  only re-exports the word falls back to the search by name. An import of anything else goes to
  the standard library and the dependencies before the project's same-named declarations, so
  `json.dumps` behind `import json` no longer lands on a project `dumps`. (#73)
- `d` on `x.word` or `x.f.word` in Python, TypeScript and Go reads the type of the receiver from
  its declaration and looks for the member in that type and in what it extends or embeds:
  `self.repo`, `this.repo`, a Go receiver's field, a parameter or a local, annotated, constructed,
  handed a parameter, or assigned from a call whose function declares its return type (one hop).
  The status line names the link:
  `delete_user → UserRepository.delete_user (via self.repo: UserRepository)`,
  `via NewRepo() *UserRepository`. Declarations in scope that disagree, such as a variable
  shadowed inside a nested function, keep the search by name. (#83)
- `d` follows a chain such as `self.uow.users.delete_user` one field at a time, up to six names:
  each field is looked for in the type before it, in what that type extends, and in the Go structs
  it embeds. The status line lists the links,
  `via self.uow: UnitOfWork → users: UserRepository`. A chain that cannot be followed falls back
  to the search by name and says where it broke: `delete_user: by name, 2 declarations (chain
  broke at users)`. (#85)
- `d` on the declaration of a member of an interface, a protocol, an abstract or a base class
  offers what implements it: `send: implementations of Notifier.send, 3 declarations`. The first
  `d` on a call still lands on the declaration the receiver's type names, so the implementations
  are two presses away, as they are with gopls. Python and TypeScript walk the types that name the
  declaring one, four levels deep; for a Python `Protocol` and a Go interface an implementation is
  a member of that name taking as many parameters. Only the project is searched. (#88)
- `d` lands on a field. On `issue.PosterID`, `self.repo` or `this.config` it said `no definition`
  although the receiver's type was proven; each type of the hierarchy is now asked for a method,
  else a field, through base classes and Go embedded structs:
  `PosterID → Issue.PosterID (via issue: Issue)`. By name, the project's fields join the method
  candidates, and on a field's declaration the other fields and members of the name are offered
  as its namesakes. (#104)
- Twenty-three themes, taking the set to forty-seven. The families Vim and Neovim users run most
  and merl was missing: gruvbox, One Dark, GitHub, VS Code's Dark+ and Light+, Dracula with its
  light Alucard, Nord, Solarized, Oxocarbon, Sonokai, Material and nightfox itself. Plus the
  variants of the families already here: `tokyonight-night` and `tokyonight-storm`,
  `catppuccin-macchiato` and `catppuccin-frappe`. Every one is ported from its Neovim original;
  `docs/themes.md` says which themes ship and why.
- Forty-seven niche themes from the Vim and Neovim world, taking the set to ninety-four: iceberg,
  gotham, jellybeans, PaperColor, vague, miasma, lackluster, mellow, alabaster, bamboo, edge,
  moonfly, nightfly, srcery, e-ink, mellifluous, ayu, vesper, adwaita, neomodern, darkearth,
  token, koda, soviet, cendre, selenized, pencil and minischeme — each with its light variant
  where it has one.
- Themes of your own: a `.tmTheme` in `~/.config/merl/themes/` is offered in `T` after the
  built-in themes and loads under its file name, and one named after a built-in replaces it, which
  is how a shipped theme gets copied and edited. A broken file is an error naming its path, never
  a silent fall back: at startup merl exits with code 1, in `T` it says so and keeps the theme on
  screen. (#58)

### Changed

- The pickers move by Up / Down only: Ctrl+P / Ctrl+N, which doubled the arrows, are gone, so
  Ctrl+N means one thing everywhere. (#23)
- `c` / `C` outside review mode say `not in review mode`, the fact without the `merl --review`
  hint, as the other status messages do.
- The README is rewritten around what merl is for: the one editor you need when agents write the
  code. The workflow, a new demo recorded on gitea and install come first, then the argument in a
  few sentences and "What merl is not"; the keys show the daily dozen with the rest folded. The
  editing and navigation reference moved to `docs/editing.md` and `docs/navigation.md`, a review
  walked step by step to `docs/a-day-with-merl.md`, the theme details to `docs/themes.md`, and the
  `Cargo.toml` description says the same as the tagline. The demo, the review demo and the
  walkthrough GIFs are recorded terminal sessions (asciinema and agg), one `.steps` file next to
  each, re-recorded with `assets/tapes/record.py`. The walkthrough only reviews: a fix typed over
  a branch under review reaches no pull request, so the Enter / Esc demo sits in
  `docs/editing.md` (#72).
- A reload from disk no longer empties the undo history: it is one step of it, as in VS Code and
  Vim. After an agent writes the open file, Ctrl+Z takes back what it wrote, line endings and the
  final newline included, and then the edits made before it; Ctrl+Y replays both. The step holds
  only the lines that changed. The edits Ctrl+R drops after a conflict are one Ctrl+Z away.
  (#122)
- `u` lists the same hits in the order a reader wants them: the declarations of the word first,
  each row marked `declaration`, then the open file, then the rest of the project's code with the
  nearest directories first, and tests, mocks, fixtures, generated and vendored files last
  (`tests/`, `__tests__/`, `spec/`, `testdata/`, `mocks/`, `vendor/`, `test_*`, `*_test.*`,
  `*.spec.*`, `*_pb2.py`, `*.gen.go` and friends). The title says how the list splits:
  `Usages of delete_user: 1 declaration, 6 in code, 14 in tests`. The candidates `d` offers are
  demoted by the same table, so a copy of a declaration under `spec/` comes after the real one.
  (#81)
- No silent keys: a press that cannot act says why, in a word or two. `d` and `u` off a word
  say `no word`; `d` in a file whose kind has no rules says `no rules for .css` instead of a
  `no definition` that never looked; `/` shows `no match` or the match count (`3/17`) next to
  the query while it is typed, and `n` / `N` keep the count, which replaces `wrapped`; Esc no
  longer says `find cleared` with nothing to clear; a file deleted on disk is named
  (`clock.c gone`). The status bar says `read-only` before Enter is pressed, and `--review`
  without a `git` binary names git instead of a bare OS error (#82).
- Ctrl+C copies everywhere and never quits: outside edit mode too it copies the selection, or
  the current line without one, and the status line says how much (`copied 3 lines`). In a
  prompt or a picker it does nothing. Quitting is `q`. Ctrl+X stays an edit-mode key. (#78)
- The word jump moved from Shift+Left / Right to Alt+Left / Right (Option on a Mac), where every
  other editor has it. Esc b / Esc f, which Ghostty, iTerm and Terminal.app send for Option+arrow,
  are the same jump and no longer leave edit mode, a prompt or a picker.
- `s` shows its hits while you type: the result picker opens at once with the query as its input
  line and refreshes after each pause, Up / Down move in it and Enter jumps. Enter pressed before
  the hits arrive waits for them. The title counts the hits, and shows `Search (…)` until the
  query on screen is answered, so `0 hits` always means nothing was found. The open file's hits
  come first even when a short query stops at 5000, and Enter on a query that found nothing says
  `no results for …` however soon it is pressed. Narrowing is done by typing more of the query;
  the fuzzy filter over the results is gone. (#53, #107)
- `D` searches past its cap: on a project with more than 5,000 declarations the list is only the
  ones found before the cut, so the query no longer filters those rows — it greps the declaration
  patterns for a name that matches it, after a pause in the typing, as `s` does. A name declared
  in a file the cut never reached is found that way. The title says which list is on screen:
  `Symbols (first 5232, type to search all)`, then `Symbols (…)` while the grep runs and
  `Symbols (94 hits)` for its answer, `5000+` when the cut caught that one too. Under the cap
  nothing changes. (#79)

- `via import database/sql` lists that package and no longer `database/sql/driver`: outside the
  project a Go import is one directory, the standard library's right under GOROOT's `src`, so
  `errors` is not `github.com/pkg/errors`. A package that is not installed is `by name`, not `via
  import` of the directory above it. (#100)
- A Go parameter or named result found as `local` reads `Load.err`, as a local of the body does,
  not `Issue.err`, which named a field. (#100)
- A count behind a grep that stopped at its cap says `+` also when a filter made the list short
  afterwards (`Pick: via import example.com/lib, 1+ declarations`), and the one candidate left
  is offered, not jumped to. (#100)
- A Python parameter found as `local` reads `RecipeController.get_one.slug`, as a local of the
  body does, not `RecipeController.slug`, which named a field. (#100)

### Fixed

- `d` reads the return type of a function whose signature holds `"\\"`: the scan the rules pair
  brackets and drop comments with took the escaped backslash for an escape of the closing quote,
  so the string ran on to the next quote in the file. `d` on `save` in `windows_repo().save(1)`,
  for `def windows_repo(sep="\\") -> Repo:`, offered every `save` by name instead of going to
  `Repo.save`. A Rust lifetime `'a` and a C++ digit separator `1'000` no longer open a quote in
  that scan either; nothing `d` does in Rust or C reads it yet. (#151)
- A picker over thousands of rows no longer holds up the keys typed after it opens: every row
  queued a redraw of its own, so on a 6,000-file project `o` took over a second to show the first
  letter of the filter. `u`, `d` and `D` read the open file first, so a list cut at 5000 hits
  keeps that file's hits. (#53)
- `d` no longer takes merl down on a word standing behind a character outside ASCII. Three places
  read the name in front of the cursor from the byte index `rfind` gives and added one to it,
  which lands inside a wider character: `d` on `load` in `данные.load(x)`, or on `word` in
  `café().word`, panicked out of raw mode and left the terminal unusable until `reset`. The name
  is read by characters now; one written outside ASCII is still no name to the rules, so `d`
  falls back to the search by name. (#150)
- Review: the lines a branch deleted can be read. They were drawn in the line-number colour with
  the terminal's `dim` on top, which in the default theme and many others left an empty-looking
  block beside the red bar, and a blank page for a deleted file. They are now the theme's text
  colour greyed toward the background, at 4:1 contrast or better (in the few themes whose own
  text is softer than that allows, 85 % of the text colour), the same in every terminal. (#144)
- `d` no longer proves a module-level namesake for a name a TypeScript destructuring wrapped
  over several lines binds (`const {` / `  ledger,` / `} = deps;`): the statement is read whole,
  and out of a name whose type is written the field's type is the local's. (#131)
- With the cursor on an interface method, a class that implements a namesake interface of
  another file through a barrel (`export * from`, `export { Name } from`) is no longer listed as
  an implementation, and neither is a class for the constraint of a type parameter on a line
  of its wrapped header, `S extends Notifier,`. A class that imports the interface as
  `type Notifier,` on a line of a wrapped list is listed again: the line read as an alias of
  that name. (#100)
- A Python binding that does not start its line is a binding: `if fresh: ledger = A()`,
  `else: …`, `a = 1; ledger = A()`, `try: from m import ledger`, `first = ledger = A()`, and
  `if cold: self.ledger = A()` for a field. `d` did not read them, so a module-level `ledger` of
  another type was proven in their place and jumped to. The same behind the last line of a header
  wrapped over several lines, `        cold): ledger = A()`. (#131)
- `d` on `x.member` no longer crashes merl in a Python file that continues a string with a
  backslash at the end of a line: the scan for docstrings lost count of the lines there. (#100)
- A Python import in a docstring's example is no second source of the name, which made
  `Depends` in fastapi's `applications.py` a picker of two modules. (#100)
- Under a Python class header wrapped over several lines, `self.get()` no longer skips the class's
  own `get` for a base's: the methods were named after nothing, so the class looked empty. (#100)
- A standard-library or dependency file stays read-only when it changes on disk or Ctrl+R
  reloads it; the reload made it editable.
- A Go `const` whose value spells a name no longer declares it: `const csp = "… http://…"` hid
  the `net/http` import of its file, so `http.Server` went by name into the project. Found by the
  hand pass of #100.
- SIGTERM, SIGHUP (a closed terminal or tmux pane) and SIGINT from outside end merl as `q` does:
  unsaved edits are written and the terminal is restored, instead of a shell left on the
  alternate screen with merl's last frame. (#80)
- The word jump and the word selection stop at words in any script: in a Russian comment
  Alt+Left / Right skipped the whole line, since only ASCII letters counted as a word.
- Review: `c` / `C` stop only where there is a hunk. Binary files, mode changes and pure renames
  are walked past, with `skipped 94 files without hunks` in the status bar, and the review opens
  on the first file that has a hunk; the panel still opens them with Enter. In the panel a binary
  file says `bin` instead of `+0 −0`, and a long name is cut with `…` instead of losing its
  counts. (#77)
- `d` finds a Python `async def` and a TypeScript method signature with no body
  (`find(id: string): User;` in an interface, an abstract class, an overload or a `.d.ts`). (#69)
- Ctrl+F opened while editing no longer drops you into navigation, where the next letter was a
  command (`d` jumped, `q` quit): Enter keeps editing at the match and Esc where you were. The
  same for Ctrl+G and for a prompt or a picker closed with Esc. (#56)
- Go lookups outside the project skip `_test.go` files, `testdata` and nested modules such as
  GOROOT's `cmd`, which no import reaches. A relative import (`from . import views`, `./utils`)
  and a Go package whose name its path decorates (`gopkg.in/yaml.v3`, `go-sqlite3`) now bind the
  name they bring in. (#69)
- A TypeScript `import { type Foo } from 'lib'` binds `Foo`, not `type`, so `d` on `Foo` looks in
  `lib`. (#73)
- `d` finds a TypeScript method whose empty body sits on its own line, `close(): void {}`. (#83)
- `d` on a member of a chain that hangs off a call, an index or `?.`, such as
  `make_uow().users.delete_user`, no longer reads a local `users` as the receiver and jumps into
  that variable's type: the word is a member of a value whose type is not known. (#85)
- A Python import no longer counts as a declaration of the modules on its path: with
  `from .guild import Guild` in the file, a parameter `guild` handed on to `self.guild` keeps its
  type, and `d` on `self.guild.x` reads it instead of falling back to the search by name. (#85)
- Eight themes had the selection colour within a few points of the cursor line highlight, so a
  selection inside the cursor line was nearly invisible: rose-pine-moon, rose-pine-dawn, nordfox,
  nightfox, gruvbox-material-light and material-light move the selection a step along their own
  palette, solarized-light darkens it, dracula lightens the line highlight instead. The theme test
  now requires the two colours to be apart.
- Review: `c` / `C` no longer stop dead in front of a submodule, with every file after it out of
  reach: a submodule is walked past like a binary file and stays in the panel. A file that does
  not open is walked past too, and the status bar says why it did not open. (#117)
- `[` / `]` no longer stop dead at a history stop whose file was deleted or renamed, with every
  stop behind it out of reach: the stop is dropped, the walk goes on to the next one that opens,
  and the status bar says `hist2.py gone`. (#118)
- The autosave no longer recreates a file that was deleted or renamed on disk, which left a stale
  copy next to the file an agent had just renamed. Gone is changed on disk: the conflict is raised
  as for a modified file, only Ctrl+S writes the file back, and Ctrl+R lets the edits go. (#119)
- An unbound Alt+letter (Option+letter on a Mac) in edit mode does nothing. It used to leave edit
  mode without a word, so the rest of the word ran as commands and its `q` quit merl. (#120)
- The `s` picker titles a single match `Search (1 hit)`, not `1 hits`. (#121)
- The descriptions in the `?` overlay, and the one-line hint a pane too small for the welcome
  keys falls back to, take the theme's readable grey instead of its line-number colour, which
  themes choose to disappear: under 3:1 against the background in 67 of the 94. (#146)
- A file merl cannot write is `read-only` from the moment it opens or is reloaded with Ctrl+R.
  Enter was accepted and the refusal came a second later with the autosave, after the keystrokes
  had nowhere to go. merl asks by opening the file for writing, not by the permission bits, which
  lie both ways: root writes a 444 file, an ACL or a read-only mount refuses a 644 one. (#123)
- The silent wrong jumps of `d` found by the #68 acceptance pass. A second `d` on a declaration
  offers its namesakes instead of jumping to one. A parameter or a local hides an import of the
  same name, so `def handler(json): json.loads()` no longer goes into the standard library, and
  a qualifier that is a value keeps the search to members. A name imported from outside the
  project is looked up at the top level of its module; one imported from two modules
  (`try:` / `except ImportError:`) offers both. A Go generic function, nested type parameters and
  a TypeScript constructor parameter property are declarations; a line inside a raw string, a
  docstring or a block comment is none. `Outer.find` is looked up in what `Outer` declares before
  any method called `find`. (#102)

## [0.5.0] - 2026-09-16

### Added

- `merl --review[=BRANCH] [--base REF]`: code review inside merl. The branch's diff against its
  base is a lens over the real files: added lines get a green mark, deleted lines are drawn in
  place as grey ghosts, and `d`, `u`, `s` work straight from the diff. The panel lists the
  branch's files with `M` / `A` / `D` and `+n −m`; `c` / `C` walk the hunks and cross into the
  next file; `[` comes back from an excursion. A deleted file opens read-only from the base.
  With `--review=BRANCH` merl fetches and switches to it; the base defaults to `origin/HEAD`, then
  `origin/master`, `origin/main`, `origin/develop`. (#60)
- Themes of your own: a `.tmTheme` in `~/.config/merl/themes/` is listed in `T` after the built-in
  ones and loads under its file name, and one named after a built-in replaces it, so a shipped
  theme can be copied and edited. A broken file names its path — at startup merl exits with code 1,
  and in `T` it says so and keeps the theme already on screen.

### Fixed

- Starting a selection inside a wrapped line no longer flashes its other rows back to the plain
  background: the cursor line keeps its highlight under a selection. Only a cursor line none of
  whose text is selected still drops it, so that line does not pass for selected (#48, #62).

## [0.4.0] - 2026-09-16

### Added

- Edit mode. Enter turns the cursor into a text cursor, Esc turns it back. Inside, merl is a plain
  editor with VS Code habits: letters insert, Enter splits the line and keeps its indentation, Tab
  indents the way the file already does, Backspace and Delete join lines, typing over a selection
  replaces it. There is no save step: edits reach the disk `autosave_delay_ms` (default 1000, a
  new config key) after the last keystroke and at once on Esc, on switching files and on quit;
  Ctrl+S saves now. A file changed on disk under unsaved edits is a conflict, not a reload: the
  status bar says so, Ctrl+S keeps the buffer and Ctrl+R takes the disk. Files keep their tabs,
  CRLF and trailing newline through a save; binary, non-UTF-8 and mixed-line-ending files stay
  read-only. Edits that could not be saved keep merl on the file: another file does not open over
  them and the first `q` is refused. The tutorial gets an editing lesson. (#11)
- Ctrl+Z / Ctrl+Y undo and redo. A run of keystrokes on one line is one step, as VS Code groups
  typing; a cursor move, a line split or join, or leaving edit mode starts a new one. The history
  is per open file. The tutorial gets an "Undo" lesson. (#11)
- In edit mode Ctrl+C and Ctrl+X copy and cut the selection, or the whole line without one, to
  the system clipboard through OSC 52, which the terminal forwards even over ssh. Paste is the
  terminal's own (bracketed paste), inserted while editing and ignored otherwise. (#11)
- Git marks in the gutter, as in VS Code: green for added lines, blue for changed ones, red under
  a line where lines were deleted, read from `git diff -U0` after every load, save and reload.
  (#11)
- `d` follows into the standard library and dependencies when the project has no definition:
  `sys.path` of the project's interpreter (a compiled module lands in its `.pyi` stub), the Rust
  sysroot and the crates in `Cargo.lock`, `GOROOT` and the modules of `go.mod`, `node_modules`.
  The file's imports say which module a qualified word (`json.load`, `fs::read`) comes from.
  Files outside the project open read-only. (#42)
- `d` and `D` in Rust: `fn`, `struct`, `enum`, `union`, `trait`, `type`, `const`, `static`,
  `mod`, `macro_rules!` and `let` behind any `pub(..)` / `async` / `unsafe` / `extern` prefix;
  `impl` blocks are uses of the type, not definitions. (#25)
- `d` and `D` in TypeScript and JavaScript: `function`, `class`, `interface`, `type`, `enum`,
  `namespace`, `const` / `let` / `var` (so arrow functions assigned to a name), class and
  object-literal methods, behind any `export` / `default` / `declare` / `abstract` / `async`
  prefix. `.ts`, `.tsx`, `.js` and their module variants are searched together, so a `.tsx`
  component finds its types in `.ts`. (#31)
- `d` and `D` in Ruby. `d` finds `def`, `def self.name`, `class`, `module`, an assignment (a
  constant, an `@ivar`, a local), the names an `attr_accessor` / `attr_reader` / `attr_writer`
  line declares and an `alias` / `alias_method`, over every `.rb`, `.rake`, `.gemspec`,
  `.podspec`, `.rbi` and `.ru` file and `Rakefile`, `Gemfile`, `Vagrantfile` and friends; a
  trailing `?` or `!` is not part of the word, so `d` on `empty?` finds `def empty?`. `D` lists
  methods, classes and modules from a rule of its own, reading past the `self.` of a class method
  and the namespace of a `class Billing::Invoice`. Sorbet's `.rbi` files
  and `Dangerfile` now highlight as Ruby. (#17)
- `d` and `D` in Java and Kotlin, which are one kind: a `.kt` file finds the `.java` class it calls
  and the other way round, over every `.java`, `.kt` and `.kts` file. `d` finds Java's `class`,
  `interface`, `enum`, `record` and `@interface`, a method or constructor with a body, an abstract
  or interface method and a field, and Kotlin's `fun` (including an extension's receiver), `class`,
  `object`, `enum class`, `typealias` and `val` / `var`, behind annotations and the modifiers of
  either language. `D` lists them from rules of their own — Java's types and its methods, told from
  a call by the return type before the name, and Kotlin's `fun` (past an extension's receiver),
  types, `object`, `typealias` and `const val` — so the declaration pattern every other language
  shares is untouched and nothing is listed twice. (#17)
- `d` and `D` in SQL. `d` finds the `CREATE` of a table, view, index, function, procedure,
  trigger, type, schema, sequence, domain, extension, database, role or user — behind
  `OR REPLACE`, `TEMP`, `UNLOGGED`, `MATERIALIZED`, `UNIQUE` and `IF NOT EXISTS`, schema-qualified
  or quoted — and `WITH … AS (` common table expressions, across every `.sql`, `.psql`, `.pgsql`,
  `.mysql`, `.ddl` and `.dml` file; keywords ignore case. `D` lists the `CREATE`d objects under
  the name as written. `.psql`, `.pgsql` and `.mysql` now highlight as SQL. (#17)
- Highlighting for infrastructure files bat's set does not recognise by name: `.dockerignore` and
  `CODEOWNERS` (Git Ignore), `Containerfile` and `Dockerfile.*`, `*.jsonc`, systemd units and
  `.npmrc` (INI), `Procfile` and `yarn.lock` (YAML), `WORKSPACE` and `Tiltfile` (Starlark as
  Python). (#16)
- `d` and `D` in shell scripts. `d` finds `name()` and `function name`, an assignment behind
  `export` / `declare` / `local` / `readonly` / `typeset` (bare or `+=`) and an `alias`, across
  every `.sh`, `.bash`, `.zsh`, `.ksh` and shell dotfile (`.bashrc`, `.zshrc`, `.profile` and
  friends); `D` lists the functions, each once. (#17)
- `d` and `D` in Makefiles, Terraform, Dockerfiles and YAML. `d` finds Makefile targets and
  variables across every Makefile, the Terraform block behind `var.x` / `module.x` / `local.x` /
  `data.T.N` / `T.N` in the same directory, and Dockerfile stages, YAML anchors and block keys
  (compose services, CI jobs) in the same file. `D` lists targets, Terraform addresses, stages and
  anchors. A `-` is part of a word in these files. The tutorial gains a lesson on it. (#16)
- Twenty-one more themes, ported from their Neovim originals: Kanagawa Wave / Dragon / Lotus,
  Rosé Pine / Moon / Dawn, Everforest dark / light, Gruvbox Material dark / light, Catppuccin
  Mocha / Latte, Flexoki dark / light, Melange dark / light, Nordfox, Dawnfox, Dayfox, Tokyonight
  Day and Bluloco Light. `tools/port-theme.sh` ports a colorscheme in one command, and a test
  fails on a theme that paints code, YAML, Dockerfiles, Makefiles or TOML in too few colours. (#18)
- `T` picks a theme: the list repaints merl in the theme under the cursor as it moves, Enter keeps
  it and writes `theme` to `~/.config/merl/config.toml` (the rest of the file stays), Esc puts
  the old one back. Two new tutorial lessons teach it. (#18)

### Changed

- The file tree, `o` and project search include dotfiles (`.github/`, `.env`, `.dockerignore`);
  `.gitignore` still applies and `.git`, `.hg` and `.svn` are skipped. (#16)
- Dockerfiles use bat's `Dockerfile (with bash)` grammar: `RUN` lines are highlighted as shell and
  instruction arguments are no longer drawn in the default colour. (#16)
- All three themes colour the names infrastructure grammars emit: TOML keys and tables, INI
  sections, Terraform attributes, `.env` keys, Makefile and nginx variables, Dockerfile stages
  and image tags, YAML anchors and aliases. (#16)
- Long lines wrap between words instead of mid-word: a row ends after a space, and a word moves
  down whole. Only a word longer than the whole row (a URL, a call chain, a hash) is split where
  it stands, after `/ . , ; ) ] }` when it can. Rows after the first start under the text of the
  first, past the line's indentation and a list marker (`- `, `1. `), unless that takes more
  than half the pane.
- Up / Down, Shift+Up / Shift+Down, Ctrl+D / Ctrl+U and PgUp / PgDn move by screen rows, so a
  wrapped paragraph is walked row by row and half a screen is half of what the screen shows.
  Home / End, and Ctrl+Shift+Left / Right with them, stop at the start / end of the screen row
  first and go on to the line's on a second press, as in VS Code.

- A block cursor while navigating and a bar while typing and in every prompt, like vim, whatever
  the terminal's default shape is. (#41)
- `s>` project search looks for the text as typed, like `/`: `foo(` no longer fails as a bad
  pattern and `a.b` no longer matches `aXb`. There is no regex mode. (#52)
- `d` means definition: the whole-word fallback is gone, `u` lists uses. (#42)

### Fixed

- While text is selected the cursor line is highlighted in the gutter only, as in VS Code. A
  selection ending at the start of a line no longer looks like it takes that line, which Ctrl+C
  rightly leaves out. (#48)
- A `:` jump, a jump from a picker within the open file and a `/` search that moves the cursor
  drop the selection instead of stretching it to the new cursor; Esc on a search puts the
  selection back.
- A selection collapsed back onto its anchor selects nothing: Ctrl+C copies the line instead of
  an empty string, Backspace and Delete remove a char instead of marking the file changed, and a
  plain arrow moves.
- Ctrl+D / Ctrl+U and PgUp / PgDn only move the current history stop, so `[` after paging
  through a definition returns to the call site, not half a page back, and paging after `[` keeps
  the forward history. (#45)
- Quitting from the welcome screen or the `?` overlay left Ghostty and other xterm-like terminals
  without a cursor. (#46)
- Picking the open file in the `o` picker keeps the cursor instead of jumping to line 1. (#49)
- `d` finds a Kotlin `fun interface`. (#57)
- shokunin-light draws the selection in the theme's light blue instead of the cursor line colour.

## [0.3.0] - 2026-09-13

### Added

- `{` / `}` jump to the previous / next paragraph (blank line), like vim; in code that is the
  previous / next function without a parser. (#1)
- A welcome screen when merl starts without a file: the logo in the blues of the icon and the
  keys that work before a file is open. It shrinks to the keys alone, then to a one-line hint,
  when the pane is too small. (#9)
- `merl --tutor`: a vimtutor-style tutorial inside merl. Eighteen lessons over a sample Python
  project bundled in the binary, each one advancing when the key did what the lesson asked; the
  unpacked copy lives in a temporary directory and is removed on exit.

### Changed

- Find in file (`/`) matches literal text, as in VS Code: `migrator(` hits `Migrator()` instead
  of failing as an unclosed regex group. Smart case is unchanged; `s>` still takes a regex. (#5)
- A plain Left / Right on a selection collapses it to its start / end without moving further,
  as in VS Code; Up / Down still move from the cursor.
- The jump history now works like VS Code's: the current stop follows the cursor, so `[` goes
  back to where you were, not to where the last jump landed. A plain move farther than ten
  lines, Ctrl+D / Ctrl+U, `n` / `N` and find all add stops of their own; smaller moves update the
  current one. The history keeps the last fifty stops. Fixes #2.
- Enter in the tree on the file that is already open keeps the cursor where it is.

### Fixed

- A reload that shortened the file no longer crashes merl when a position taken before it is
  read back: Backspace to an empty `/` query, an arrow on a selection, `[` to an older stop.
  `[` onto a stop the file no longer reaches lands on the clamped line and keeps the forward
  history; a stop whose file is gone reports it and leaves the history alone.
- A line longer than 20 000 bytes (minified JS, single-line JSON) is wrapped the same way by
  the renderer and by the cursor arithmetic, so End no longer scrolls the line off the screen.
- Alt+letter over a picker, a prompt or the help only closes it; the letter is dropped instead
  of running a normal-mode binding (Alt+q used to quit).
- `u`, `d` and `s` search the open file even when the startup walk skipped it (hidden or
  ignored path opened by name).
- A result list cut at 5 000 hits says `(first 5000)` in the picker title.
- An invalid regex in `s>` is reported as `bad pattern`, not as `no results`.
- `?` scrolls with Up / Down when the terminal is too short for the whole list.
- The status bar says `no auto-reload` when no file watcher could be started, and `file gone`
  when the open file disappears from disk.
- Lines above a selection were painted with the selection background to the right edge.
- The usages, definitions and `s>` search pickers draw each hit with the syntax colours of the
  line it quotes, the same ones the code view shows after jumping there. Only the rows on
  screen are highlighted, so a picker over thousands of hits stays cheap. Fixes #7.
- A jump that went nowhere (`:` with the current line, for instance) erased the forward history.

## [0.2.0] - 2026-09-13

### Added

- Ctrl+D / Ctrl+U move half a screen, cursor and viewport together (vim/less style).
- A VS Code-style selection, painted with the theme's `selection` colour, that runs from where
  the first extending key was pressed to the cursor: Shift+Up / Shift+Down extend it by a line,
  Alt+Shift+Left / Right by a word, Ctrl+Shift+Left / Right to the start / end of the line (what
  Cmd+Shift+Left / Right does in VS Code, since Cmd never reaches a terminal program). Any other
  cursor move, Esc or opening a file clears it.

### Changed

- Shift+Up / Shift+Down no longer jump three lines; Ctrl+D / Ctrl+U cover fast movement.

### Fixed

- Go to definition finds annotated Python assignments (`NAME: Final[int] = ...`).
- Emptying the find query clears the previous highlights and returns to the anchor.

## [0.1.1] - 2026-09-12

### Fixed

- Symbol picker recognises `function` and declarations behind `export`, `pub`, `async` and similar prefixes (TypeScript, JavaScript, Rust `pub fn` were mostly missing).

## [0.1.0] - 2026-09-12

### Added

- Read-only file viewer with a line-number gutter and soft wrap at pane width.
- Syntax highlighting (syntect, bat syntax set) with tokyonight-moon, shokunin-light,
  shokunin-dark themes.
- CLI: `merl`, `merl DIR`, `merl FILE`, `merl FILE:LINE`, `--theme NAME`, `--version`.
- Project root resolution: the given directory, else the file's git toplevel, else its directory.
- Cursor movement: arrows, Shift+Up/Down (3 lines), Shift+Left/Right (word jump), PgUp/PgDn,
  Home/End, Ctrl+Home/Ctrl+End, with a sticky target column.
- Go to line via `:` or Ctrl+G; `q` and Ctrl+C quit, Esc closes the prompt.
- Status bar showing the path relative to the project root, the cursor position, and the focused pane.
- File tree in the left pane: `t` toggles it, Tab switches focus, Enter opens or expands,
  Left/Right collapse and expand; the tree reveals whatever file is opened.
- Fuzzy file picker (nucleo) on `o` / Ctrl+E, with matched characters highlighted.
- Find in file with smart-case regex: `/` or Ctrl+F searches as you type, `n` / `N` step through
  the matches with wraparound, and every match on screen is highlighted.
- Project search, go to definition (Python, Go), symbols and usages via ripgrep's library crates:
  `s`, `d` / F12, `D`, `u` / Shift+F12.
- Jump history: `[` and `]` walk back and forward through the positions a jump left behind.
- Config file `~/.config/merl/config.toml` with a `theme` key.
- Auto-reload: the open file is re-read when it changes on disk, keeping the cursor, the
  scroll position, the jump history and the find pattern.
- Help overlay on `?`, listing every binding; Esc in normal mode clears the find highlights.

[Unreleased]: https://github.com/Maksim-Burtsev/merl/compare/v0.12.1...HEAD
[0.12.1]: https://github.com/Maksim-Burtsev/merl/releases/tag/v0.12.1
[0.12.0]: https://github.com/Maksim-Burtsev/merl/releases/tag/v0.12.0
[0.11.0]: https://github.com/Maksim-Burtsev/merl/releases/tag/v0.11.0
[0.10.0]: https://github.com/Maksim-Burtsev/merl/releases/tag/v0.10.0
[0.9.0]: https://github.com/Maksim-Burtsev/merl/releases/tag/v0.9.0
[0.8.5]: https://github.com/Maksim-Burtsev/merl/releases/tag/v0.8.5
[0.8.4]: https://github.com/Maksim-Burtsev/merl/releases/tag/v0.8.4
[0.8.3]: https://github.com/Maksim-Burtsev/merl/releases/tag/v0.8.3
[0.8.2]: https://github.com/Maksim-Burtsev/merl/releases/tag/v0.8.2
[0.8.1]: https://github.com/Maksim-Burtsev/merl/releases/tag/v0.8.1
[0.8.0]: https://github.com/Maksim-Burtsev/merl/releases/tag/v0.8.0
[0.7.0]: https://github.com/Maksim-Burtsev/merl/releases/tag/v0.7.0
[0.6.0]: https://github.com/Maksim-Burtsev/merl/releases/tag/v0.6.0
[0.5.0]: https://github.com/Maksim-Burtsev/merl/releases/tag/v0.5.0
[0.4.0]: https://github.com/Maksim-Burtsev/merl/releases/tag/v0.4.0
[0.3.0]: https://github.com/Maksim-Burtsev/merl/releases/tag/v0.3.0
[0.2.0]: https://github.com/Maksim-Burtsev/merl/releases/tag/v0.2.0
[0.1.1]: https://github.com/Maksim-Burtsev/merl/releases/tag/v0.1.1
[0.1.0]: https://github.com/Maksim-Burtsev/merl/releases/tag/v0.1.0
