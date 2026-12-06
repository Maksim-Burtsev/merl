# Go-to-definition fixtures

The same small project in Python, TypeScript and Go, for the tests of `d` (#68). Each has:

- two methods with the same name in different classes: `UserRepository.delete_user` and
  `AuditLog.delete_user`;
- a shadowed variable: `repo` in `cleanup` is an `AuditLog`, and inside `purge` a
  `UserRepository`;
- a chain: `app.services.users.remove`;
- an interface with two implementations: `Notifier.send`, implemented by `EmailNotifier` and
  `SmsNotifier`;
- imports inside the project (step 5): `jobs` imports `repos` and the `store` package, which
  imports its `sessions` module relatively (and, in TypeScript, `jobs` reaches it through the
  `@/` alias of `tsconfig.json`). `fakes` declares a second `UserRepository` and a second
  `open_session` that the imports must not pick, `store` only re-exports `open_session`, and
  `sessions` has two classes with a `start` (Go: a function `Open` and a method `Session.Open`).
- receiver types (steps 2 and 3): `service` declares its fields by annotation, construction and
  constructor parameter, so `repo` and `audit` each lead to their own `delete_user`, and the
  `repo` of `cleanup` is shadowed inside `purge`. `factories` assigns receivers from calls: with a
  declared return type (`make_repo`, `NewRepo`, Go's first result of `NewAudit`), without one
  (`make_audit` / `makeAudit`, whose only `return` constructs an `AuditLog`), and through
  `connect()` / `store.Open()`, whose `Session` is declared in the `store` package. The receiver of
  `forget` has a type the rules cannot read.
- chains (step 4): `chains` has a `UnitOfWork` whose `users` and `audit` lead to their own
  `delete_user`, reached through a field of `Handler` (Go: through the embedded `*Deps`, promoted
  and by name). `box.item` is typed by a generic parameter, so that chain breaks at `item`.
  `folder.parent…` is followed for six names and breaks at the seventh. `make_uow().users` hangs
  off a call next to a local `users` of another type, which must not be read as its receiver.
  `Admin` reaches a `Registry` whose `users` is a `@cached_property` / a getter with a return type,
  a link, and whose `audit` overrides a typed one of `BaseRegistry` with none, so the chain breaks
  there rather than reading the base's type. Go has no properties, so `chains.go` has no such link.

- implementations (step 6): `impls` carries a `BaseJob` whose `run` two subclasses override and a
  third inherits, a `NightlyJob` a level below one of them, a `Sweeper` with a single
  implementation, and a `LoudNotifier` that implements the `Notifier` of `repos` from another file.
  Python's `Notifier` is a `Protocol` and Go's is an interface, so both are answered structurally:
  `WebhookNotifier` implements the protocol without naming it, and `Batch.send` / `Batch.Run` take
  one parameter too many to be an implementation of anything.

- fields (#104): `fields` has an `Issue` that extends a `Base` (Go: embeds it) and declares its
  fields in every form the rules read — a class-body annotation with a value and without, a
  constructor parameter handed on (TypeScript: of a constructor wrapped over several lines), a
  field assigned again in another method, `Title, Body string` — and a `Comment` sharing
  `poster_id` with it and alone declaring `body` (Python: under a docstring whose `Attributes`
  section spells `body : str`), for the search by name. `Issue` assigns the `audit` of `Base`
  again, which must not make it `Issue`'s; Python's `Issue.summary` is a field over a method of
  `Base`. `tally` / `Serve` hold a local of a field's name (an annotated local, an object
  literal's key, a `var` block) that is no field. Python's `Encoder` extends a class outside the
  project, so its `self.poster_id` is no other class's namesake (#342) and its nested `Options` is
  found as on master; `Point` declares `offset` first in a tuple. TypeScript's `Issue` binds `close` in its
  constructor, and `Issue.label` reads its fields inside `case …: {` blocks, which are no object
  literals, and inside the literal a `case …: return {` returns, which is one.

- `super` (#100): `supers` (Python and TypeScript; Go has no `super`) has an `Archive` whose
  `store` a `ColdArchive` and below it a `GlacierArchive` override, each calling `super`, a field
  and a method two levels up, `super` in a nested function (Python) and in an object literal's
  method (TypeScript), where it is not the class's, and in Python the cases of several bases: the
  first base declaring the member (`Mixed`), one base leading to it, a diamond whose `Right.flush`
  a walk by depth would pass (`Diamond`), and a first base outside the project (`Wire`). The
  `Tank` classes repeat the diamond and the outside base one level under the direct base, and
  add two bases leading to one declaration and an `ABC`; TypeScript's `ColdVault.open` narrows
  the return type of the `open` it calls through `super`.
- scopes (#100): `scopes` has a module-level (Go: package-level) `ledger` of one type and
  functions that declare their own of another: as a local, in a block inside a function that has
  one too, as an arrow function's parameter, read from a closure; one that declares none and reads
  the outer one; one whose inner `ledger` has no readable type; and the ambiguous ones: two
  branches of an `if` (Python), an `if` header and its body (Go), an arrow function's parameter on
  the cursor's line or on the line its statement started on (TypeScript). Python's `save` is a
  parameter named like a module-level `def`. `sibling` / `ScopedSibling` hold what must not leak:
  a callback and a loop in the `if` branch of an `else` (`try` of a `catch`), a callback on the
  line of an `if` and in front of a chained `.forEach(`; `documented` has an assignment in its
  docstring; `wrapped` an arrow whose line ends in `=>`.
- element types (#100): `elements` loops over collections whose type is written — an annotated
  parameter (`list[T]`, a quoted `tuple[T, ...]`, `T[]`, `ReadonlyArray<T>`, `[]*T`, `map[K]T`),
  the declared return type of `load_repos`, Go's `make`, a slice literal and a named `RepoList` — and over what hands
  out something else: a `dict`'s keys, a `Map`'s pairs, `for … in`, `enumerate`, a channel, a
  list assigned again with no type, two annotations that disagree. Each also calls a member on
  the collection itself. Since then the unknown receivers of Go's `Forget` and `Show` come from a
  channel, not a slice.
- calls (#100): `calls` has a `Depot` whose `people_repo` declares what it returns and whose
  `trail` constructs it in every `return` (Go: the first of two results), assigned to locals from
  a typed parameter and from one with no type; a `Source` interface whose method line declares
  the return type (TypeScript and Go); chains that hang off `open_depot()`, off the class itself
  and off Go's `store.Open()`; and what stays by name: a call of a call, Python returns that
  differ, a `return None` among them, a decorated function (the decorator on one line and over
  several), TypeScript overloads, a parameter named like the module's `open_depot`, two locals
  assigned from each other. `Yard` calls an inherited method and one on a field. Since then
  `make_uow().users.delete_user` in `chains` and Python's `make_audit()` in `factories` are
  proven.
- casts (#100): `casts` casts an untyped `found` to `UserRepository` and `AuditLog` in every
  form — `cast(T, x)`, `typing.cast("T", x)`, `x as T`, `x as unknown as T`, `v, ok := i.(T)`,
  `v := i.(T)` — assigned to a name and with the member hanging off the cast, and to what the
  project does not declare (`"Missing"`, `typing.Any`, `any`, `Partial<…>`, `fmt.Stringer`).
  `casts_own.py` declares a `cast` of its own, which is a function and no cast. Go has
  two type switches over a `v`, one after the other: a `case` of one type, from a block inside the
  arm too, a `case` of two types and `default`.
- TypeScript as it is written (#100, #131), in files of their own with no Python or Go twin:
  `headers` has classes whose header prettier wrapped — type parameters ending in
  `> extends Crate<K> {`, one of them with an arrow in it, the clauses over a lone `{` — a `Bin`
  whose type parameter is only constrained by `Sealable`, a function behind a wrapped `<…>` and a
  block of its own under a statement; `fluent` breaks member accesses in front of their dots, with
  a comment between two links, one at the end of the line above, a call of a call and a call
  closed on its own line; `optional` has `!.` and `?.` in every position; `privates` a `#addRoute`
  beside an `addRoute` and a subclass with a `#addRoute` of its own; `nest` a NestJS service with
  a wrapped, decorated constructor (hence `experimentalDecorators`), `const { repo } = this` in
  its forms, and classes behind namespaces of `nest_parts` and of the file itself, each with a
  namesake outside the namespace. `aliased` declares a `Trunk` it exports as `TrunkBase`, beside a `Trunk` inside a namespace and a
  re-export under a new name, and `aliased_use` extends and types by it. `shadowed` has a namespace `svc` and a
  function whose parameter `svc` is something else. `scopes` ends with destructurings wrapped over
  several lines: with a name commented out at the margin, behind a default, and a plain `const`
  closed by `} as T;`.

- Go (#100): `globals` reads package-level names that `globals_vars.go` declares (a `var`, a
  `var (` block, a list whose second name takes the value in its position), one declared below
  its use, one declared as two types under build tags, and locals that hide them; a `var` inside
  a function and a raw string's line declare nothing. `aliases` follows `type X = Y` through a
  second alias, another package and an alias declared in that package, next to a defined type
  with a method of its own. `platform` declares `Clock` once per platform (by file name and by
  `//go:build !windows`) and `Codec` under a tag that is no platform. `qualifiers` has an aliased
  import, a parameter of the alias's name, and `go-ledger`, whose path reads `ledger` while its
  package is `books` and `ledger` is a variable of `scopes`. `results` has a method with named
  results, a parameter and a local. After the review: `globals` also holds the locals the scope
  walk does not read (a header with a function-typed parameter, a receiver on one, a `var (`
  block in a function, a local handed on; the lines above a label since #330) and `globals_x_test.go`, the
  external test package importing under a variable's name; `platform` a `Timer` whose method is
  per platform, a `Gauge` under `windows && !slow`, a `Gate` no CI host builds and a `Meter`
  under a tag of its own, the last two used from `platforms_gate.go` (`//go:build gated`);
  `aliases` an alias with a method of its own over an embedded namesake; `qualifiers` a parameter
  behind a function-typed one and a field called like the import.
- type parameters named like a project type (#1439): `typescript/amphora_rack.ts`,
  `dart/lib/amphora_rack.dart` and `jvm/src/main/{java/amphora,kotlin/pithos,scala/krater}`
  declare generics whose parameter is called like the class beside them, a method re-declaring
  it inside a generic class, a bound naming the class, and the class used outside any generic.
  Shapes that declare no parameter answer the class or field (#1440 review): a javadoc or `//`
  comment under a generic method, `a < LOW || a > HIGH`, a `when` branch `a < size ->`, an
  anonymous `given Ordering[Krater] with`, a Rust `fn` nested in a generic `fn`, and Go's
  `type Buf [N + 1]byte` in `go/cart/bufs.go`.
- standard values beside a namesake (#1536): `basket/` holds one small project per language
  (Swift, TypeScript, Kotlin, C#, PHP, Dart; C++ is #1559), each a `Basket` with one method named like a
  standard one and a `totals` file calling that method on a local bound to a literal (`"a,b"`,
  `[]`, `<int>[]`, `[Int]()`) or to a standard constructor (`ArrayList<Int>()`,
  `mutableListOf<Int>()`, `new \ArrayObject()`), which is no jump to the `Basket`. Beside it, a
  `loud`/`tail` file per language calls the project's own extension of a standard type from
  another file (`extension String`, `@available(…) extension Array`, `fun String.shout()`,
  `extension Loud on String`, `this string`, `declare global { interface Array<T> }`) on such a
  local, and Groovy, Scala and a JS local written again (`x = load(id)`) call a project method:
  each is still a jump. `basket/loose/` (#1452) is PHP with no `composer.json` above it: its
  `Route` from an uninstalled package answers the `use` line, never `Other/Route.php`.
  `basket/kt/…/Tap.kt` (#1514) declares a generic receiver lambda (`T.() -> Unit`), which keeps
  every class-named Kotlin property in play, so it lives outside `jvm/`.
- namesakes the night epic of 2026-11-21 must not reach (#1610): `rust/src/flasks.rs`'s `stand`
  nests a `mod cuvette` beside the file-level `mod cuvette;`, `jvm/…/servings/Servings.kt` ends
  with two destructuring `forEach` lambdas on one line, and `jvm/…/tankards/Tankards.kt` declares
  `fun Tankard(size: Int)` beside `class Tankard`, so `Tankard(1) to Stein()` types nothing.
  `own-list/` is a C# project of its own, since its `List<T>` would turn every `List` row of
  `csharp/` and `basket/` into a picker; `jvm/…/plumes/`, `dart/lib/plumes/` and
  `swift/Sources/Shop/Plumes/` hold a project `List<T>`, a field read behind `other.` and a
  closure parameter that hides a function's. `own-any/` is a Rust crate of its own for the same
  reason: its `trait Any` would make every `dyn Any` of `rust/` the project's.

Each step of #68 adds the cases it resolves to the tests over these files. A later step can
change what `d` shows on a line here, but the files stay the same shape in all three languages.

## Annotated cases (#307)

Besides the `navigate_*.rs` tests above, every fixture carries cases whose answer is written in
the fixture itself: a line comment under the probed line, with a caret under the word.

```go
return Order{Address: addr}
//           ^ d: shop/order.go:12
```

One test, `d_answers_every_annotation_in_the_fixtures` (`src/app/tests/annotated.rs`), walks
every directory of `tests/fixtures` as a project, finds every annotation, puts the cursor on the
caret's column of the line above, presses `d` and compares. It reports every failure at once, as
`fixture/file:line: want …, got …` with the status line, the answer written in the grammar below
so it can be pasted. `cargo test annotation` runs it and the grammar's own test; it takes a
couple of seconds.

The grammar:

- The comment marker is the kind's own: `//`, `#`, `--` or `;`, and OCaml's `(*`, whose closing
  `*)` at the end of the line is not part of the answer. Nothing but whitespace stands
  before it on the line, and nothing but spaces between it and the caret.
- The caret's byte column is the column in the probed line, so an annotation is indented as its
  line is (a tab under a tab in Go). The probed line is the nearest line above that is no
  annotation or `status:` line, so several annotations stack under one line.
- `d: FILE:LINE` is a jump there, `FILE` from the fixture's root.
- `d: picker FILE:LINE, FILE:LINE` is a picker holding exactly these rows, in any order; `, …` at
  the end means at least these.
- `d: none` is nothing found (the status line starts with `no `, or names the label the word is:
  `name: argument label`, `name: key`); `d: !jump` is anything but a jump.
- `status: TEXT` on the line right under an annotation is optional: the status line contains TEXT.
- A known miss records today's answer and the wanted one: `d: none; want shop/order.go:12 (#NNN)`.
  Only the part before `; want` is checked, so the suite stays green; the wanted answer must
  parse and name its issue. The fix of #NNN flips the annotation to the wanted answer in its own
  PR.

Line numbers count the annotation lines too, so a line added in the middle of a file moves every
target below it: add cases at the end of a file, or in a new file.

### Where the cases live

The Python, TypeScript and Go projects above keep their lines, since the `navigate_*.rs` tests
pin them, so their annotated cases are a package of their own inside them: `python/shop/`,
`typescript/shop/`, `go/shop/` and `go/cart/`. Every other kind has a directory of its own
(`rust/`, `jvm/`, `ruby/`, `c/`, `csharp/`, `swift/`, `php/`, `lua/`, `elixir/`, `zig/`, `shell/`,
`sql/`, `make/`, `terraform/`, `docker/`, `yaml/`, `graphql/`, `proto/`, `css/`). Each is one small shop (a `Tariff` and a `Coupon` sharing `rate` and
`describe`, a `Courier`, `discount`, `weigh`, a basket that uses them) holding:

- two types sharing a method name, an import inside the project (aliased, of a module, of a
  package that hands the name on), a parameter that shadows an import and a local that hides a
  module-level name;
- a declaration-shaped line in every multi-line literal the kind has: a docstring, a raw or
  multi-line string, a template literal, a text block, a block comment;
- every declaration form of the kind's row of `docs/navigation.md`, each probed once;
- the known misses of #305's sub-issues for the language, as `; want … (#N)`.

The shop's names (`Tariff`, `Coupon`, `Courier`, `Basket`, `gross`, `weigh`, …) appear nowhere
else in a fixture: a namesake would change what the `navigate_*.rs` tests find by name (a `total`
method did).

The kinds with no types keep the shop's names and bend its shape to what they have. Zig forbids a
name that shadows another, so `zig/` has two functions' locals of one name and imports of one name
in three files instead. `shell/` declares `describe` in two files, as two plugins would, and a
`local` named like a function. `sql/` has a CTE named like a table, a schema-qualified and a quoted
name, and a `$$` function body. `make/` declares a target in two `.mk` files and a double-colon rule
twice, and sets variables only by `+=` or for one target. `terraform/` has a module whose
`var.region` is its own, a local named like an attribute of a `tags` map, and a heredoc. `docker/`
and `yaml/` are searched file by file, so each file probes the stages or jobs of its own and one of
another file; `yaml/ci/` lists its GitLab stages in the block form beside jobs named after them, or
not at all (#473). Each of these kinds also has a file that opens with a glob or a lone backtick
above a declaration, and a heredoc or a block scalar holding a declaration-shaped line: today's
answers there are the known misses of #436, and the globs inside quotes (`"parcels/*"`,
`["src/**/*.rs"]`) guard what already works.

The adversarial corners of #931 for PHP, Lua and Bash keep a tea set's names too. `php/src/Tea/`
has a `Kettle` and a `Teapot` sharing `pour` over a `Vessel`, a namesake `Kettle` in
`Shop\Tea\Stale` imported under an alias, `use function` of a `steep` the file's own namespace
also declares, a function `pour` beside the methods, `static::` and `parent::`, a trait's method,
a parameter named like a field, a local assigned twice, a closure's `use`, and a heredoc and a
block comment declaring what the files declare; `Kettle::card` names its members in the prose
of a heredoc and a nowdoc, which declares nothing, beside interpolated `{$this->…}`, `$var` and
`${var}`, and an escaped `\$var` that is text; `Kettle::sign` does the same in one-line quoted strings, beside a callable `[$other, 'pour']` that is still looked up (#1113); `Kettle::ledger` looks up the code after a string that closes a line below its quote, and a backslash-qualified class name in prose. `php/src/Tea/Infuse/` is the third
corner (#1126), its answers read from the code: `Ceremony` calls `format` and `count` on a
`DateTimeImmutable` and an `ArrayObject` beside `Leaf`'s namesakes, a builder chain over lines, a
call on a call's result, `$cup = $cup->steep()`, a destructured pair, and one behind a
`...$spread`, which has no class, a loop variable assigned again, a class imported under an alias
by a group `use`, an inherited and an overridden method, a `: self` step on a subclass, which
continues with the class declaring the method, as intelephense reads `self` (#1186), in a chain and stored in a local or a first-class callable (`selfBound`), a `: static` result stored in a local, a trait's method
chosen by `insteadof` and one renamed by `as`, an interface's method, an anonymous class's
method, an arrow function's capture, a first-class callable, an enum's case and method, a
function declared inside `if (!function_exists(..))`, and a string (prose: `d` says none, #1113), a `#` comment and a heredoc
declaring what the corner declares. `php/src/Tea/Grouped.php` holds grouped `use
Shop\Tea\Stale\{Kettle}` and `use function` lines inside a block comment, which import nothing.
`php/src/Tea/Rebound.php` binds a `Kettle $pot` again
before `$pot->pour()` (#1382): a second statement on the line, `$cup = $pot = new Teapot()`,
`??=`, `instanceof Teapot` in an `if` and as a `!` guard, a closure that does not capture it,
`use (&$pot)`, `extract()`, `${'pot'}`, `preg_match`'s out-parameter, `['pot' => $pot] =` and a
`foreach` header wrapped over lines each keep a picker holding `Teapot::pour`, while the
assignment's own right side, `instanceof Kettle` and a closure's `use ($pot)` keep `Kettle`.
So do the plain reads of `plainReads` (#1384's review): `$pot` in `str_replace`'s or
`preg_match`'s subject, `$m & $pot->lid`, a comment, a string, `==`, a named argument, an array
key or value, `$pot->lid = …` and a rebinding after the use; `str_replace`'s count slot and
`$alias = &$pot` keep the picker.
`lua/lua/tea/` has `local function pour` beside
`function M.pour` and `Kettle:pour`, a parameter named like a required module, `local n = n + 1`,
`local fact = function` against `local function fib`, `local later` assigned by `function
later()`, a loop variable hiding a local, and a long string and a block comment declaring names.
`lua/lua/shop/requires.lua` puts the cursor on `require` paths (#1061): modules of the project,
one whose last name is another directory's file, and one from outside. `lua/tea/spec.lua` binds
`local assert` and `local brew_global` at its top level, which the bare names of `lua/tea/cup.lua`
and `lua/tea/table.lua` must not reach (#1062), nor the key `assert = function` of a table
below a comment; its globals assigned in an `if` block and at the top level stay definitions (#1112).
`lua/tea/tray.lua` calls a bare `rinse` whose namesakes are `function S.rinse` in `saucer.lua` and
`spec.lua`'s `local rinse`, a picker of both.
`lua/jug/rebound.lua` (#1393) binds a `flask` typed `Flask` again on the cursor's own line before
the cursor: a closure's parameter, a loop variable, a `local` after `;`, in a `while` or before an
`until`, a reassignment and a closure's `self`. The name lands on its own line and its `glug` opens
the picker; the control rows (a read before the binding ends, a `do` block or a closure closed
before the cursor, a comment, a string) keep master's answer.
`lua/tea/infusion.lua` is the third corner (#1126), its answers read from the code, over
`gaiwan.lua`: `string.format`, `table.insert` and `("cup"):upper()` beside the module's `format`,
`insert` and `Gaiwan:upper`, which stay the standard library's (none) unless the project patches
it (`function string.steeped`, `string.decanted = function`) or binds the name (a parameter `string`); `tostring(v):upper()`
still jumps (#1207); a field of a required module, `pcall(require, ..)`, a builder over lines and
through a local, whose `return self` is not followed (#1208), `local gaiwan = gaiwan.Gaiwan.new(1)`,
whose receiver is read on its own line, `M.Gaiwan = Gaiwan` answered by the module's local,
`local a, b = b, a`, a `for` header over a parameter of its name, a subclass made by
`setmetatable({}, { __index = .. })` with an inherited and an overridden method, `self` in a
closure and in a `function(self)`, a call above the `local function` of its name (a global, so
none), a one-line string, a `--` comment and a `--[==[` block declaring names, and `goto continue`
(#1209).
`lua/tea/annotated.lua` reads LuaLS annotations (#1290): a field of the `Leaf` of `_meta/leaf.lua`
through a `---@param leaf? Leaf` and a local function's one `---@return Leaf?`, and the
`---@class` above `caddy.lua`'s module table, whose members an `__index` function makes; a
`Leaf[]`, a `Leaf|nil`, a `---@param` of another name, a parameter shadowed by a local, a
function passed as an argument and a second `---@return` answer nothing. `brand.lua`'s `define`
returns `setmetatable({..}, { __index = _M })`, so its result's `enable` is `_M`'s, while a
second value returned beside it and an `__index` of another table stay a picker; `typedefs.lua`
makes members by calls (`Schema.define {`, `Schema.define(`), and `x = x or 0` is none.
`shell/lib/tea.sh` and `shell/bin/tea.sh` have a variable and a function both named `pour`, used
as `$pour`, `${#pour}`, `(( pour++ ))` and as a command, `command steep`, case patterns named like functions, a
function declared twice, `for` and `read` variables, and two heredocs declaring functions.
`shell/bin/infuse` is a script with no extension, Bash by its `#!` line (#1056), and
`shell/NOTES`, with no `#!` line, holds a function-shaped line no lookup may find.
`shell/bin/brew.sh` assigns plain `name=` in a function twice, `+=` after `=`, a global above
the function, a heredoc line shaped like an assignment, and a variable named like a function
(#1057). `shell/test/shop.bats` loads `lib/warehouse.bash` and reads a variable another
`@test` assigns (#1058); `shell/lib/loader.sh` defines a `load` of its own and calls it beside
`lib/warehouse.bash`, so outside a `.bats` file, and on the word `load` in one, the call is
looked up. The end of `shell/bin/brew.sh` sources paths behind `$VAR/`, `${VAR}/` and
`$(dirname "$0")/`, a path a variable builds, the variable in front, and paths behind `$HOME`,
`${HOME}` and `~`, which share their tail with project files and must not open them (#1059).
`shell/bin/steeping.sh` and `shell/lib/infusion.sh` are the third corner (#1126), their answers
read from the code: the command `date` beside a variable `date=`, a function called in `$(..)`,
in a pipeline over lines and in a heredoc, `whisk=$(whisk 2)`, a `for` variable named like a
function, `read` in a `while` header, `read -ra`, `mapfile`, `printf -v`, `declare -n`, an
associative array, `${leaf:-..}`, a function declared in both arms of an `if`, a function named
in a `trap` string, a function declared in a function, `[[ -v ]]` and `unset`, `local leaf=$leaf`,
`export -f`, and a `: '..'` block and a quoted heredoc declaring functions. Its `glaze` reads a
variable in the `elif` and `else` branches of an `if` whose earlier branch assigns it, and after
the `fi` (#1270): inside the `if`, the assignment above it answers. `rinse` and `drain` read one in
the `else` of an `if` that follows an `if` or a loop already closed, whose assignment answers.
`sieve` reads one in a later arm of a `case` whose earlier arm `;;` ended: the assignment above
the `case` answers. `simmer` reads one after a `case` inside `$(..)`, and `decoct` in an arm of a
`case` inside a `while` loop, where an earlier pass ran the earlier arm: the nearest assignment
answers, as on master. `shell/bin/rebound.sh` (#1395) binds `mug` again earlier on the cursor's
line (a `local` in a one-line function, `for`, `while read`, `x=1;`, a subshell, a `case` arm,
`mapfile`), which answers with that line, and keeps the older assignment where the binding does
not reach the use: a `mug=z cmd` prefix, a plain read, a block or subshell closed earlier on the
line, a comment, a string, `mug=$(echo "$mug")`, `local mug=12 tea=$mug` and a `local` after
the use. The command `chai` under a `local chai=1` is the function. `eight` reads `mug` right
after an assignment whose value holds backticks, a `${…}` with a space, an escaped space, `$(…)`
or ends in a redirection, which answers with that assignment; `nine` puts the cursor on the target
of `mug=$((…))`, `mug+=1`, `… && mug=5` and `then mug=7;` under a `local mug=0`, which answers
with the `local`. `shell/bin/quoted.sh` (#1426) declares functions and a variable inside `"…"`
strings over lines (after `name=`, after `echo`, holding `$(printf 'x')` and `\"`), a `$'…'` one
holding `\'`, and an odd `"` inside a `'…'` over lines; none is a definition, and a function after
an escaped `\"` is. The code the shell runs inside `"$( … )"` and `sh -c "…"` over lines stays
code: `sencha` and `LEAF` answer with their assignments there.

Objective-C is a part of the C kind, so its cases are a corner of `c/` with names of their own:
`c/objc/` declares every form of #417 in `Repo.h` and `Repo.m` (a class, a protocol, a method by
each part of its selector, a property, a block property, the four `NS_ENUM` macros, a category, a
class extension, forward declarations, a declaration-shaped `/* */` block) and probes them all,
the refusals included, from `Profile.mm`. Its `Order` and `include/shop/warehouse.h`'s
`courier_cmp` take unnamed `const T` and `struct T` parameters, whose `T` is a type (#1276).
`objc/Rebound.m` (#1400) binds the global `crumb` again by a block parameter (`^(int crumb)`,
`^ (`, `^NSString *(`, nested, in a message argument) and by a braceless `for (id crumb in xs)`,
which answer with that binding, and keeps the global where the binding does not reach the use:
`for (crumb in xs)`, a loop or block closed or opened later on the line, `^{`, another
parameter, a block type's parameter name, a string, a comment and `a ^ (crumb)`.
`c/src/rebound.c` reads `struct terrine (*g)` as declaring `g` (#1400), and a call `deref(g)` as not.
`c/src/husk.c` and `husk.cc` (#1421) shape functions as definitions in a `//` comment, an
indented one, the line opening a `/* */` block and a string, which declare nothing, and one
beside its real definition, which `d` jumps to.
`rust/src/husks.rs` (#1425) writes a function and a struct after the inner `*/` of a nested
`/* /* */ */` comment and of a `/** /* */ */` doc comment, which declare nothing, and one beside
its real definition, which `d` jumps to.
`rust/src/sluices.rs` (#1497) calls methods a blanket impl (`impl<T: Lather> Sluice for T`) gives a
type that meets its bound: `d` lands on the impl's method, as rust-analyzer does. A bound the
project shows no impl of for the type (`b.soak()`) keeps the trait's declaration.
`php/src/Husk.php` (#1427) declares functions and a class inside `'…'` and `"…"` strings over
several lines, and `swift/Sources/Shop/Husk.swift` inside a nested `/* /* */ */` comment and a
`#if false` block. Neither declares anything; `d` jumps to the real definitions beside them and
to a function under `#elseif`.
`common-lisp/husk.lisp` (#1428) hides functions behind `#+nil`, `#+(or)` and `#-(and)`, which
declare nothing, and one behind `#+sbcl`, which stays live; `clojure/src/shop/husk.clj` discards
two forms with `#_ #_`, and `solidity/contracts/Husk.sol` holds functions in a string continued by
`\` at its line ends, then a `"C:\\"` string after which code is code again.
`jvm/src/main/kotlin/husk/Chaff.kt` and `jvm/src/main/scala/husk/Bran.scala` (#1423) hide a
class, a method, a value and namesakes of real ones in a nested block comment, which ends only at
its second `*/`, and a KDoc whose `src/**/*.kt` nests and closes again.

The adversarial corners of #931 keep a tea set's names, so the shop's stay unique: a `Kettle` and
a `Teapot` sharing `Pour` / `decant`, a namesake `Kettle` in another package or namespace, a
local or parameter named like an import or a field, and declaration-shaped lines in a string and
a comment. `go/rival/` adds `:=` redeclaring `err` and a `var`, method values and expressions, an
`if` header and a closure re-declaring a local, a promoted method and one an embedding type
overrides, an interface method, a function-typed field and a generic method, a `Kettle` type
local to a function and one local to an `if` block over the package's `Kettle` (#1470; `damper.go`
does the same with a `Damper`: its own name, its keyed literal and its fields), and its `twin`
package imported plainly and under an alias. `go/orm/` (#1072) chains method calls off
`GetEngine()`, on one line and one call per line: through `Join`, which returns a type of a
package outside the project, a `Filter.Or` namesake must not be jumped to; through `Where`, the
project's `Query.And` wins over `Filter.And`. `go/shop/rebound.go` (#1380) rebinds a `Tariff`
to a `Coupon` earlier on the cursor's line (an `if` and a `for` header, a block's `:=` and `var`,
a type switch, a `select` case), which stays a picker, and in a `switch` init over several lines,
which lands on `Coupon.Rate`; `t.Rate()` on the right of its own redeclaration stays `Tariff`'s.
`ReboundControls` keeps `Tariff`'s jump where the rebinding does not reach the use (#1384's
review): a block closed earlier on the line, a declaration after the use, the name in a comment
or a string, `==`, a struct field key and `t.Base = …`.
`csharp/src/Shop/Tea/` adds a partial class over
two files, `using static` beside a member of the same name, overloads, `base.`, an explicit
interface implementation, a lambda parameter hiding a local and a `using` alias of
`Shop.Tea.Stale`. `csharp/src/Shop/Pages/Till.razor` (#1088) is a Blazor component, read as a
class of its `@inject` fields, `@code` members and markup expressions: an injected `Kettle` that
only `_Imports.razor`'s `@using Shop.Tea.Stale` tells apart, a method named in an `@onclick`, and
an e-mail address, a text, a component tag, a `@formname` string and a Razor comment that name
nothing, nor do the declaration-shaped lines of markup after the `@code` block.
`c/include/tea/` and `c/src/tea/` add out-of-class definitions, a constructor's initializer list, overloads, ADL beside a global namesake, a qualified definition of
`stale::steep`, a `using` declaration, a namespace alias, a template and an `#if 0` block;
`caddy.cc` calls `scoop` from inside its namespace and from global code, each hiding the other,
and `caddy_use.cc` behind `using namespace caddy;`, where the picker stays (#944).
`leaf_alias.cc` passes an argument typed by a `using` alias named like `infuse::Leaf`, which
must neither pick an overload nor add a namespace. `dripper.hh` declares a pure virtual whose one
override is in `dripper.cc`'s other class: no prototype and definition of one function, so a
picker both ways (#1050).
`stale_again.cc` opens `namespace stale {` again and writes `using namespace stale;`, which
must not turn `stale::Kettle` into a picker, and has a `tray` that is a namespace in one place and
a class in another, where the picker stays (#1019); `wrap.cc` writes `tidy::Napkin` inside
`infuse`, where a `tidy` of its own and a global one are two namespaces, not one. `brew_line.cc`
(and `c/src/brew_line.c`) call a declared and defined function from a one-line function, whose
body holds no parameter (#1020); `brew.hh`'s prototype stays apart from the definition in
`brew_hidden.hh`, which the file does not include, and joins the one in `brew_impl.hh`, which it
does; an out-of-class `operator()` keeps its parameters.
`sieve.cc` reads the parameters of operators, in and out of their class, and a member of
the class inside an operator before a global namesake; a call inside a free operator in a namespace keeps its picker (#1029).
`strainer.cc` calls, behind `using namespace strainer;`, free functions of `strainer.hh` indented in
their namespace with parameters wrapped and `{` on its own line, one named like a member of `Mesh`
written the same way, which a call from outside the class cannot reach (#1548). Its `shake` and
static `tilt`, with no free namesake, are no answer from `pour`, while `Mesh::sluice` defined out of
the class still calls `shake` (#1562).
`infuser.cc` defines constructors inside their class, after `explicit`, over an initializer
list and a function-pointer parameter, and a destructor, each the answer on its own name, while
a construction with `new` inside a method and in a function still leads to the class (#1248).
`Steeper() : Steeper(500)` and `Ladle(ml, 1)` delegate to the one constructor taking that many
arguments; `Ladle(250)` has two, `Ladle(ml[0])` and `Tray(t)` pass one argument that may be the
implicit copy, so those keep master's answer. `Key::Key` defined out of class lands on the
declaration of its own overload (#1248). `Taper(Gills n)` is declared through `typedef int Gills;`, so
`Taper::Taper(int n)` lands on it, not on the definition of the other overload (#1552). `Nozzle(1)` lands on the one definition out of class, `Ewer(1)` on the declaration it
lacks. `Wisp(1, 2)` fits only its own constructor, `Pail("x")` a default parameter and `Gourd`'s
arguments hold a `<`: each keeps master's picker of the namesake classes (#1248).
Out of the class, `Spout::Spout() : Spout(500)` and `Cruet(1)` delegate the same way, and
`pot::Beaker::Beaker()` to the constructor of `pot`'s `Beaker`, not of the global namesake;
`Cruet(u)` may be the copy, `Flask(250)` fits two and `Flask("x")` from `Flask(int a)` could be
itself, so those keep master's answer (#1248). `Beaker()` inside `namespace pot` lands on the
definition spelled `pot::Beaker::Beaker()` outside it.
`c/src/tea/carafe.cc` delegates to classes of `c/include/tea/carafe.hh`: `Carafe(500)` in `pot` to
its definition beside it, `Carafe(1, 2)` and `Urn(1, 2)` to the global class's declarations, not
to `pot::Urn`'s definition; `Carafe(ml)`, `Decanter(250)`, `Jug(1)` and `Flagon(1)`, whose class
`carafe_twin.hh` writes again, keep master's answer (#1248).
`c/src/tea/gaiwan.cc` calls `ext::Gaiwan(a, 0)`, a base class outside the project, from
`Gaiwan::Gaiwan(int a)` and `ext::Kyusu(a, 0)` from a constructor inside `Kyusu`: a qualified call
names another class, so neither is a delegation and neither lands on the derived class's own
two-argument constructor; the project declares no `ext`, so both say "no definition" (#1552). `Tureen(1)` in a template class
lands on its declaration, as on master. `c/src/tea/chawan.cc` defines `matcha::Chawan::Chawan`
as `Chawan::Chawan` behind `using namespace matcha;`, where `Chawan(1)` lands, as on master;
`sado::Bowl`'s `Bowl(1)` stays on its declaration, not on the global `Bowl`'s definition beside
it, where master jumped (#1248).
`c/src/tea/trivet.cc` (#1336) reads `Reading()->Read()` in `Kettle::Boil` through the class's own
`Gauge* Reading()`, but not in `Hob::Simmer`, whose `Reading` would come from the dependent base
`Brazier<T>`, nor in `Cauldron::Stir` after `using pantry::Reading;`: both go through the
namespace's `Dial* Reading()`. `Trivet`'s nested `Stand` stays in the picker in
`trivet_platter.cc`, whose `Platter` derives from it through the alias `TrivetBase`.
`c/src/tea/steeping.cc` (#1336) reads `stoves[0]->sip()` through the element type of a
`std::vector`, `std::array`, `std::deque` or `std::span` named once, also through an alias (`Pot`),
behind `auto*` and inside a block whose own `stoves` hides the parameter. An array of vectors, a
pointer to one, a `std::map`, a field's subscript and a template parameter's element keep the
picker. In `later` the first `mugs[0]` is the parameter, not the lambda's `mugs` further on the
line; in `hidden` a block's `mugs` written with `decltype`, `typeof` or `alignas` keeps the picker
rather than typing the outer vector; in `handled` `->` after the subscript needs an element
written as a pointer, so `Grip`, whose `operator->` gives a `Lid*`, and its alias `Knob` keep the
picker, while `grips[1].rim` is `Grip`'s own.
`brew::Steep(80).sip()` types `Steep` by the declaration of `tea/steep.hh`, past a `static`
namesake in `steep.cc`, another translation unit; `brew::Pour`, whose namesake is `static` in this
file, keeps the picker.
`c/src/zl/` spells `static` as zlib does, `#define local static` in a header included through another
one, beside a macro for `extern` and one that is `static` in one branch of an `#ifdef` only, which
stay global (#1030).

The third corners of #1126 keep a tasting's names, `Cup`, `Mug` and `Stove` sharing `Sip` /
`sip`. `csharp/src/Shop/Tea/Infuse/` calls `StringBuilder` and `List<T>` members named like the
project's, a builder chained on one line and over lines, a call on a call's result and through a
`using` alias, `foreach`, `is Mug cup` and deconstruction binding a name a field also has, `cup =
cup.Refill()`, an inherited property, an interface default method, an extension method beside an
instance namesake, a local function, a primary constructor whose parameter a method's own
parameter hides, and declarations in a block comment, a raw interpolated string and `#if false`.
Its `Rounds.cs` (#1282) reads the element of a framework collection: a `foreach` over an awaited
call, a LINQ lambda's parameter and `FirstOrDefault()`; a `Dictionary`, `Aggregate`'s two
parameters, overloads returning two element types and a project extension named `Last` stay pickers.
Its `Served` (#1282) reads the element `Select` makes, through a project extension method or `new`,
of a `foreach` and of an indexer over `.ToList()`, and of an array that `Deserialize<T[]>(…) ??
Array.Empty<T>()` gives on both sides; `Doubtful`'s `??` with two element types and a `Select`
with a block body stay pickers. Its `Stacked` (#1301) calls `TrueForAll` on `Saucers : List<Cup>`,
which `List<T>` may declare before the project's extension of `Saucers`: a picker of the
extension; `Equated` calls `Tip` on `Tray : IEquatable<Tray>`, an interface, which declares nothing
that beats the extension: a jump. `Towered` calls `Topple` on `Tower : Saucers`, a project class
whose own base is `List<Cup>`: a picker; and `Rank` on `Grade : byte`, an enum, whose underlying type
is no base class: a jump.
Its `Checks.cs` (#1298) holds FluentValidation validators: the lambda of `RuleFor`, `RuleForEach`
and `When` in a class whose one base is `AbstractValidator<T>` takes `T` (`Cup`, and `Stove`
through `FluentValidation.AbstractValidator`), on one line or over two; a second lambda binding the
name on the line, `Include`, a qualified `platter.RuleFor`, a second base, a generic `T` and a class
of another base stay pickers. `JarValidator`'s `T` is a type the file's alias names, which that rule
does not read: a picker.
`csharp/src/Shop/Pantry/` (#1298) declares `Jar` in `Shop.Pantry` and `Shop.Pantry.Old`; a
`using Jar = Shop.Pantry.Old.Jar;` of the file sends `Jar` in a type's place to the old one, in
`Aliased.cs` with no namespace and in `Checks.cs` in `Shop.Tea.Infuse`. `Shadowed.cs` in
`Shop.Pantry`, whose own `Jar` comes before the alias, and `Boxed<Jar>`'s type parameter keep
master's picker.
`csharp/src/Shop/Rebound/` (#1383) hides a field `Flask x` or a parameter `Flask k` behind an
`Ewer` or a `Spill` that also has `Decant`: a lambda's or a `delegate`'s parameter, `foreach`,
`catch`, `using var` and a local in a block on one line, a property pattern `is Ewer { } x`,
switch-expression arms on one line and over lines, a query's `from x in` and a negated pattern
whose `if` exits. A use inside the binding's scope keeps its jump or a picker holding `Ewer` /
`Spill`; a use after the scope closed on the same line keeps a picker or lands on `Flask`.
`csharp/src/Shop/Spout/` (#1436) declares overloads of an inherited `Carafe.Pour(int)` in its
subclasses that a call cannot take: `Pour(int a, int b)` and `Pour(string s)`, so `this.Pour(1)`,
a bare `Pour(1)`, a typed receiver and `new Dipper().Pour(2)` reach `Carafe.Pour`, while a call the
overload takes stays on it, `Pour(long n)` keeps an `int` literal, and a class with no base keeps
its only overload.
`swift/Sources/Shop/Decant/` (#1436) declares overloads of an inherited `Flagon.decant(_:)` in
its subclasses that a call cannot take, `decant(into:)` and `decant(_ s: String)`, so
`self.decant(1)`, a bare `decant(2)`, a typed receiver and `Tankard().decant(2)` reach
`Flagon.decant`, also through a class that declares none; a call the overload takes stays on it,
a `true` that no level takes keeps the nearest, an `override` beside a `String` overload takes the
`Int` literal, a trailing closure keeps its own, a generic overload keeps a picker, and a base from
outside the project keeps the class's own.
`csharp/src/Shop/Bench/` (#1416) declares `Ignite` in `Burners` and in `Pilots`: `Hob.cs` names
`Pilots` in a `using static` inside a block comment and `Stove.cs` in a `global using static`
there, so `Ignite()` lands on the `Burners` the live `using static` opens. `Stool.cs`'s
`new Beaker()` lands on the one of `Shop.Pricing`, which a `global using` opens, not on the one of
`Shop.Lab`, whose `using` is commented out (#1452).
`csharp/src/Shop/Crest/Doors.cs` (#1452), in `Shop.Doors`, writes `[Authorize(Roles = …)]`,
`[Obsolete]` and `new Authorize()` beside an `Authorize` and an `Obsolete` declared in
`Shop.Stray`, which no `using` opens: with no namesake in scope they keep master's jump there
(annotated `want none`). `[ProjectAttr(…)]` and `[Local(…)]` land
on `ProjectAttrAttribute` and `LocalAttribute` of the `Shop.Crest` it opens, not on the
`ProjectAttr` of `Shop.Stray`, and their named arguments on the attribute's properties.
`csharp/src/Shop/Hearth/` (#1452) writes `new Brazier()`, `new Tongs()` and `new Poker()` beside
`Shop.Stray` namesakes: `Brazier` lands in the `Shop.Bellows` that `csharp/Directory.Build.props`
opens with `<Using Include>`, and `Tongs` and `Poker` in the `Shop.Wares` that `using Wares;`
opens inside `namespace Shop.Hearth`, block and file-scoped.
`csharp/src/Shop/Gates/Posts.cs` (#1452) holds two block namespaces, each with a `using` of its
own: in `Shop.Gates`, which opens `Shop.Crest`, `[ProjectAttr(…)]` lands on
`ProjectAttrAttribute`, while in `Shop.Gates.Back` the same attribute finds nothing, and
`new Hasp()` lands on the `Shop.Larder` class of `Gates/Kit.cs`, itself a file of two block
namespaces, only where `using Shop.Larder;` opens it.
`csharp/src/Shop/Goblets.cs`'s `Carafe` and `Jug` (#1438) call `x.Quaff()` in an `override` and in
explicit `ITip.Tip<T>` implementations, which inherit `where T : Goblet` unwritten: they keep
master's jump to `Goblet.Quaff`.
`csharp/src/Shop/Situlas.cs`, `swift/Sources/Shop/Situlas.swift` and `c/src/situlas.cc` (#1438)
declare type parameters named like the project's `Situla` in the shapes the earlier files lack:
an attribute with arguments on the header line, a `where` on another parameter, delegates,
records, local functions, a bound (`<Situla: Tippler>`), a Swift extension of the generic type,
and a C++ template list wrapped over lines, with a default, a pack, a `requires` line under it,
a template template parameter and an explicit specialisation, which means the project type.
`c/include/tea/cup.hh` and `c/src/tea/tasting.cc` do the same in C++ with `std::string` and
`std::vector` members, a builder over lines, `->` on a call, a range `for`, `dynamic_cast` in an
`if`, a structured binding, a lambda's parameter, plain capture and init-capture each hiding a
local, `using` and `typedef` aliases, `using namespace` in a function and a macro.
`go/infuse/tasting.go`, its answers gopls's, calls `strings.Builder`, `bytes.Buffer`, `os.File`
and `time.Time` members named like `Cup`'s, a builder over lines and on one line, calls on
calls' results, `cup := cup.Warm()` in a block, a `range` and a three-clause `for` binding a
parameter's name, a type switch, a comma-ok assertion, a struct and an interface embedded two
levels deep, an aliased import beside its `Cup` namesake, a dot import, a type parameter's
constraint (one grouped with another; a union, an interface literal and `any` are not read, so no jump), a named result, and declarations in a raw string, a block comment and a struct tag.
`c/src/lab/swirl.c` (over `c/include/lab/carafe.h` through `lab.h`, and `c/src/lab/funnel.c`)
does the same in C, its answers clangd's: `struct tm`, `div_t` and `struct timeval` members named
like a project struct's fields, `->` on a call and over lines, a function-pointer field beside a
function of its name, an anonymous union, a `for` and a block each redeclaring a parameter, a
local named like its struct tag, a macro declaring a function, designated initializers, a
compound literal, a `struct` tag beside a function of its name, `goto` to a label named like a
local, and declarations in a string, a comment and `#if 0`.
`c/src/rebound.cc` and `c/src/rebound.c` (#1387) bind a `Gourd g` again as a `Terrine` on the
cursor's own line (a block, a range-`for`, a lambda parameter, an `if` init and condition, a
`catch`), before and after the use, and keep `Gourd`'s jump where the rebinding does not reach
the use: a block closed earlier on the line, a lambda later on it, a `for` init that only reads,
a comment and a string. A `for` and an `if` init without a value, and a lambda capture `[g = Terrine()]`
with no parameter list, bind `g` too; a copy capture `[g]` and a `for` init that only calls `g.slosh()` keep `Gourd`.
A statement that calls a macro of the file whose body declares its argument (`DECLARE(Terrine, g);`, in C
`CDECLARE(struct terrine *, g);`, one over two lines) binds `g` to a type `d` does not read, so it offers a
picker; a macro that only reads its argument (`SHOW(g)`, `POKE(g, n)`, `RETURN(g.slosh())`, and through
`&x`, `*p`, `>> x` or `b > a`: `ZERO(g)`, `SHOWP(g)`, `READ(g)`, in C `CLOCK(g)`, `CMAX(g, h)`) keeps `Gourd`.
`rebound.c` also declares `g` through a `typedef` local to the function (#1400): `Tureen`, a
`Ladle` that hides the file's `Ladle` of `struct gourd`, and a pointer `Scoop` naming `struct
terrine`; the file's `Ladle` answers where the local one does not reach the declaration (another
function, a block closed earlier, a `typedef` after it).

`python/tea/` is the adversarial corner of #974 for Python, in a tea set's names: a `Kettle`
and a `Teapot` sharing `pour` over a `Vessel`, a namesake `Kettle` and `steep` in `tea.stale`,
a local hiding the imported `steep`, `global` and `nonlocal`, a comprehension variable named like
a module-level one, a class attribute beside an instance attribute of one name, `self.` and
`super()` in a subclass, a wrapping decorator, an import under `TYPE_CHECKING` and one in
`try`/`except ImportError`, a dataclass's fields, `match` captures (one named like an import),
two star imports of one name, and declaration-shaped lines in a docstring and an f-string. A
comprehension's iterable and a lambda's default read a module-level name. The `menu_*` modules
star-import `infuse` where the later-wins rule must give up (#980): a later module with
`__all__` (`listed`), one that mentions it without declaring it (`mentions`), an underscore
name, and a star import below the use or indented. `lamp.py` has a class attribute and a `def`
below it of one name, the `def` the answer: JavaScript's rule that a field shadows its method
(#1004) must stay out of Python.
`rebound.py` (#1399) binds `infuse`, imported, and `LEAVES` again by a one-line `def`'s
parameter (one with a default) or a local after `;`, by a comprehension and a lambda, and reads
them beside these on the line too: before the lambda, after the comprehension, in its first
iterable and after a lambda's body, where the outer binding wins; a top-level comprehension's
variable wins over a later module-level namesake.
`generic.py` (#1455) puts PEP 695 type-parameter lists on a `def` (with a bound, a constraint
tuple, a nested subscript, a one-line body), an `async def` with `*Ts` and `**P`, a method, a
`class` with and without a base and a `type` alias: the parameters read as without the list, and `T` lands on the list, unless a local rebinds it; a
function without a list keeps master's picker of the module-level `TypeVar`s. A parameter
annotated with a type parameter named like a project class (`def named[Cup](c: Cup)`, and the
class's `[Cup]` in a method) is no `Cup`, so `c.sip()` keeps the picker. `generic_default.py`
reads an imported `T` in a default value, which Python evaluates outside the list.
Its end (#1459) reads a generic def's return type (`make().sip()`), a constraint tuple as no base
(`class Box[T: (Cup, Mug)]:`, so `Box().sip()` is no `Cup`'s) and as no parameters (`pick(first=..)`
labels `first`). `generic_typevar.py` (#1459) has a module-level `Leaf = TypeVar("Leaf")` beside
defs and a class with their own `[Leaf]`: those land on the list, a local in the body still wins,
and a def without a list keeps the module's `Leaf`. A list wrapped over lines and a `type`
alias land on their own `[Leaf]` too, and a wrapped def's local or parameter still wins.
`generic.py` also has a `-> Cup` that names the def's own `[Cup]` (a picker, no jump), a parameter named
like the type parameter in a wrapped parameter list (lands on the parameter), and a constraint tuple
before a wrapped base list whose class body is still read (`Jar().lid.sip()`).
`pouring.py` is the third corner (#1126), its answers pyright's, over `brewer.py` and `spout.py`:
members of a `str`, a file, `os.path` and a `dict` beside `Strainer`'s namesakes, a builder over
lines and chains of calls beside `Infuser`'s, a renaming re-export, an import of the module under
an alias and a class alias `Machine = Brewer`, `brewer = brewer.leaves(2)` and `cup = cup.next`, a
loop over `dict.items()`, a walrus, a class body's own attribute beside a comprehension and a
method that skip it, `this` for `self` over an abstract base, a nested `def` and an `except … as`
hiding module names, and an import in both branches of an `if`, which pyright answers with the
`else` one and the code with both. Its `brew` beside `brewing.py`'s: a module's own top-level
function wins over another module's that it does not import. Its `mixed` loops over sums of lists:
of `str` methods and literals (builtin), and with a `list[Brewer]` operand (not). Its `Lab` assigns `kit` through `cls` in a `@classmethod`, and `Rig` assigns `rig` from `cls.kit_class()`, a class attribute its subclasses override: `self.rig` is the `kit_class` nearest the class in its MRO, `Both` a diamond whose first base would pass the override in a walk by depth, and a `MakerRig` whose attribute holds a function, not a class; `SelfTrial` reaches it through `self.kit_class()` in a plain method (#1099). Its `clean` assigns
a `for` loop's own target, `line = line.strip()`, whose right side is the loop's (#1154), beside
a `while` inside a `for` of the same name, whose right side is either. Its `twice` calls a `str`
method on a local set from one set from a `str` parameter (builtin, #1151).
`caddies.py` (#1339): a keyword of a Django `Caddy.objects.create(...)` lands on the model's
field, its own or an abstract base's, and stays an argument label for a class-body annotation,
a `self.` attribute, a method's local, a nested `Meta`'s attribute, `filter(...)` and a dotted
model.
`reaching.py` (#1339): a local a function assigns twice lands on the plain assignment right above
its read in the same block, also inside a `with`; it stays a picker past a branch, a loop that
assigns it after the read, a `try`'s `except`, a `with … as`, an `except … as`, a `del`, a `+=`,
a walrus, a `nonlocal`, on a wrapped line, inside a comprehension that binds it, in a one-line
nested `def` or a generator, which read it later, and at a
module's top level. It stays a picker too in a `while` condition whose body assigns it, past a
list target, a tuple, `for`, `import` or `case` target wrapped over several lines, a `; del` on
the assignment's line, a triple-quoted string between or as the assignment before an `else:`,
a `nonlocal` writer defined above both assignments, a one-line `import` and a `case` capture. `pouring.py`'s `brewer = brewer.leaves(2)` now lands its next read on that
line rather than offering the parameter too.

`markdown/` has no shop: Markdown declares nothing, and `d` there follows a link (#421).
`docs/notes.md` probes every form of link against the headings of `README.md` (two of one name,
a setext one, backticks and punctuation, an `<a id>`), code spans naming files (`mod.rs` is
carried by two), and links in a fence, a comment and the front matter. Its annotations start
with `#`, which Markdown reads as a heading: a `#^` right under a line is no heading but text, so
a reference definition below one needs a blank line to start its own block.

`graphql/` (#419) is a schema over two files and operations over two more: fields and enum values
beside selections, aliases and arguments of the same names, an `extend type`, a `"""` description
holding a type, fragment spreads and an `#import`.

`css/` (#415) has no shop: classes, ids, custom properties and Sass names are what it declares.
`src/styles.css` holds rules a class or an id of `src/Button.tsx` and `index.html` name, in the
selector shapes that style them and those that do not, a custom property with a theme's override,
`@keyframes`, `@property` and `@import`s; `scss/` `@use`s a module under an alias and under its
own name, `sass:math`, and a package of `node_modules/` (ignored, added with `git add -f`), and
composes classes with `&`; `less/` has a variable, a mixin called both ways and an `@import`.
Since #590 `src/Panel.tsx` takes classes from two CSS Modules, by a default and a named import,
each module declaring a `.container` the other must not answer for, and keeps TypeScript's answer
for a `styles` the import does not bind and for a plain `.css` import; `scss/legacy.scss` uses a
variable, a mixin and a function only `node_modules/` declares, beside a CSS built-in, a `sass:`
module's member and a placeholder it declares too, which it must not answer for; `sass/nav.sass`
writes indented rules with an `&` chain, a selector list and a comment that styles nothing,
which `index.html` names last.
Its annotations start with `//`, and with `#` in HTML, where they are text.

`proto/` lays its files out under a proto root, `proto/shop/v1/`, as buf does, with the well-known
types a project vendors under `third_party/`: its imports name paths from those roots, never from
the importing file. `shop.v1` and `billing.v1` each declare a `Money`, used unqualified and
qualified by each package, `.shop.v1.` absolute and `v1.` relative among them.

`cmake/` (#432) has a project's `CMakeLists.txt` over an `app/` it adds as a subdirectory and the
helpers, warnings and `Find` module it includes from `cmake/`: a function called in another case,
a target made through `${name}`, an alias and an imported target, a generator expression, each
refusal of the issue, and declaration-shaped lines in a bracket comment of each level, a bracket
argument and a quoted argument over lines.

`nix/` (#430) is a flake over a NixOS host that imports the shop's `lib/` through `../lib`: a
function by name, `let` bindings named `api` in two files (each stays in its own), a parameter
`pkgs` beside a `pkgs =` attribute of another file, a header over lines, a file and a directory
path, each refusal of the issue, and declaration-shaped lines in indented strings (one opened
after `//`, one holding the `'''`, `''$` and `''\` escapes), a `"…"`, a `/* */` and a `#` comment.

`haskell/` (#426) is a Cabal package whose `src/Shop/` modules import each other by module path,
one qualified (`C.weigh`), beside `Data.Map` from outside: a function with a signature and one
without, three equations of one function, two names on one signature, a class with a context and
its methods, an instance's methods, constructors on and under a `data` line, record fields, a
GADT, a type family, a pattern synonym, `go` in a `where` of two files (each stays in its own),
parameters, `do` and `let` bindings, case alternatives, each refusal of the issue, and
declaration-shaped lines in a nested `{- -}` comment and a quasi-quote.
`ocaml/` (#427) is a dune library: `money.ml` with its `money.mli`, a `cart.ml` calling
`Money.format_price` beside a local `prefix`, and `pricing.ml` declaring every form of the issue
(constructors on a `type` line, on `|` lines and in a GADT, record fields, `module type`, a
`sig … end = struct` module, a functor and its application, a class with a method), probed from
`basket.ml`: each refusal, a qualified call through two modules, a record field in a `with`
expression named like a function of the file, a local `acc` in two files (each stays in its own),
a polymorphic variant, declaration-shaped lines in a nested comment and a quoted string, `List.map`
beside a `let map` of the file, a module of the project that lacks the name, and in `receipt.ml` a
name of an `open`ed module used above the file's own namesake.
`fsharp/` (#427) is the issue's `Money.fs` and `Cart.fs` over a `Pricing.fs` in a namespace:
module lets behind their modifiers and an attribute, members of every kind, union cases, a record
over one line, an interface, a double-backticked name, `(*)`, and declaration-shaped lines in a
nested comment, a verbatim and a triple-quoted string, probed from `Courier.fs`.
`julia/` (#429) is a `Shop` package whose module includes `money.jl` and `tariff.jl`, with
scripts that `include` them by path: every declaration form of the issue (a `function`, one
`Base.show`, one-line methods with a return type and a `where`, `struct`, `mutable struct`,
`Base.@kwdef struct` with a default, `abstract type`, `primitive type`, `@enum`, `macro`,
`baremodule`, `const` and a column-zero global), `weigh!` beside `weigh`, a local `m` beside a
global `m` of another file and a local `total` beside the function `total`, `rate` both a method
and a field, a functor, each refusal, imports of a package that is not installed, and
declaration-shaped lines in a docstring, a nested `#= =#`, a backtick command over lines, a
regex and a raw string. A bare `show` in `basket.jl`, a function the project only extends
with `Base.show`, is a picker of that one method when no Julia is found (#1361), and so are
`isempty`, extended after `import Base: isempty` in `money.jl`, and `push!`, a `Base.push!`
whose signature runs over two lines in `test/runtests.jl` (#1363), and `length`, imported in
`Shop.jl` that includes `money.jl`, and `iterate`, named on the line below `import Base:`; `test`,
a function beside `using Test: @test`, is a jump (#1365). `Union{}(a...)` in `test/runtests.jl` is a
method of the empty union, not of `Union` (#1371), and `b.fun(x)` in `tariff.jl` calls the field
of `ByWeight`, not the test's function `fun` (#1372), while `lv.cut(x)`, `lv` a `const` bound to the
lowercase module `levies`, calls the module's function, not the field of `Levy`: only a local or
a parameter before the dot is a value. `err` in a `catch err` block is the variable `catch` binds,
and none past the block's `end` (#1375); a `let err` inside that block is the `let`'s (#1396).
`julia/src/rebound.jl` (#1396) binds a `flask` typed `Flask` again by an enclosing `let`, a
`let …;` before the cursor on its line and an assignment ended by `;`, and `swig` and `Flask`
beside the module's function and struct: each lands on that binding, `flask.sip` in the `let`
body keeps the picker, and the control rows (a closed `let`, a `let`'s right side, a keyword
argument, a comparison, a closed `for`, a comment, a string) keep master's answer.
`r/` (#422) is a package, `shop` in its `DESCRIPTION`, whose `R/` holds every declaration form of
the issue (a function with `<-` and `<<-`, a lambda, a backticked operator and replacement
function, an S3 method, `.onLoad`, a top-level `=`), an S4 generic with two methods beside
`setClass` and `setRefClass`, an R6 class with its methods and a field, a list of handlers, a
`.r` file and a `.Rprofile`; a `dplyr::filter` beside the project's `filter` and a `shop::` call of
its own; a `source()` path; each refusal (a wrapped call with named arguments beside a top-level
`=`, field and element writes, a replacement call, a formula, a right assignment, a `for`
variable); and declaration-shaped lines in a `"…"` and a `'…'` over lines, a raw string with
parentheses and one with dashes and brackets, and a comment.
`perl/` (#424) is a `lib/Shop/` of three packages and a `bin/report.pl` and `t/order.t` that
use them: a package read whole from either part, a method behind its class (`Shop::Order->new`),
a qualified sub and variable, a call on a value by name, `my $self` in three files (each stays in
its own) and in two subs of one file, a sigil change (`$args{total}` to `%args`, `$#items` to
`@items`), a `for my` loop, `state`, a signature, a constant of each form, Moose's `has`, 5.38's
`class`, `method` and `field`, each refusal of the issue, a `new` the package does not declare
(offered, never jumped to), and declaration-shaped lines in a heredoc, an indented heredoc, a
`q{…}` over lines, POD and after `__END__`. Carton's `local/lib/perl5`, ignored by a `.gitignore`
of its own and added with `git add -f`, holds the `File::Basename` an import reaches outside the
project.
`gdscript/` (#434) is a Godot project whose `project.godot` autoloads `globals/game_state.gd` as
`GameState`: the issue's table, a `class_name` with its `extends` on the line, an inner `class`, a
signal from `emit()` and `emit_signal("…")`, members, named and anonymous `enum`s, a local
`direction` beside a member `direction` of `actor.gd`, a `for` variable, a parameter and a lambda's,
an autoload's function and the autoload itself, `res://` paths in `preload` and `extends`, each
refusal (a node path, a dictionary key, `extends CharacterBody2D`) and declaration-shaped lines in
a `"""` string.
`solidity/` (#433) is a token and a basket over a library: the issue's `ShopToken` with its
`modifier`, `event`, `error` and constant, imports of `@openzeppelin/contracts` from a
`node_modules` the fixture's `.gitignore` ignores (added with `git add -f`), a relative import
aliased and as a qualifier, a remapped one through `remappings.txt` and one through
`foundry.toml` into `lib/`, every declaration form of the issue, parameters, named returns and
locals of a header over lines, and declaration-shaped lines in a NatSpec `/** */`, a `/* */` and a
`//` comment.
`solidity/contracts/Rebound.sol` (#1397) reads a name where a local or parameter of the same name
is in scope but is not what the cursor names: a named argument's key (`Crate({heft: heft})`, on
one line and over lines, which lands on the struct's field, and an event's, which keeps a picker),
and a name in its own declaration's initializer (`uint256 notch = notch + 1;`, a tuple, a `for`
header, a read before a same-line `;`), which opens a picker holding the state variable. Its controls
keep the local: the value after the key, a ternary's `: ` on one line and over lines, a Yul `:=`,
a read after the declaration's `;` on its line, and plain reads under a commented and a quoted
declaration.
`yaml/api/` (#435) is an OpenAPI description over two files and two JSON Schemas, for `d` on a
`$ref`: a pointer into the same file past a namesake key, one into another file (on each word of
the reference and on its punctuation), a whole file, an escaped path key, a quoted status code,
an item index, a `discriminator.mapping` value, an `$anchor`, a URL a file declares as its `$id`
and one none does, and the refusals: a `$ref` in a block scalar and in a comment, a flow-style
value and a missing key, which fall back to the YAML rules. A backtick in a description stands
above the anchor it must not hide. The `.json` files carry `//` annotations: the walk skips them
as JSONC comments, and the annotation test reads `.json` files though they have no kind.
`clojure/`, `emacs-lisp/`, `scheme/` and `common-lisp/` (#428) are a shop in each Lisp: every
defining form of the dialect, a namespace alias and a `:refer` (`money/format-price`, and
`str/join` of a namespace outside the project), a `let` binding named `total` beside a `(def total`
of another file, `empty?` beside `empty`, a `defmulti`, `cl-defgeneric` or `defgeneric` offered
with its methods, a `(comment …)` form, `#_`, `#;` and a nested `#| … |#`, a `(require …)` that
opens a file, each refusal of the issue, and declaration-shaped lines in a docstring.
`scheme/lib/rules.scm` and `common-lisp/generic.lisp` (#1344) bind a `let-values` formal, a
`syntax-rules` pattern variable (not its literal, not its macro's keyword, not past its rule)
and a `defgeneric` parameter, and call a name starting with `%`.
`common-lisp/rebound.lisp`, `emacs-lisp/shop-rebound.el` and `scheme/lib/rebound.scm` (#1401) bind a
name of a top-level function again by `dolist`, `dotimes`, `destructuring-bind`, `seq-let`,
`receive`, `guard`, `do`, `with-slots`, `cl-flet` or `symbol-macrolet`, and call the function
after the form closes, in a form binding other names, and beside a string of its name. They,
`scheme/rebound.rkt` and `clojure/src/shop/rebound.clj` also bind it by a Racket `for` clause,
an internal `define` or `define-values`, `case-lambda`, a rest-symbol `lambda`, `as->`, `catch`,
a `:let`, a `reify` or `defrecord` method, `if-let`, `cl-loop`, `condition-case` and
`handler-case`, and call it after a `#:when`, in a `condition-case` or `handler-case` body and in
an `if-let` else branch.
`clojure/src/shop/kettle.clj` and `stale.clj` (#1431) each define a `steep`: `brewer.clj` refers
the kettle's, `teapot.clj` and `infuser.clj` refer it and define their own (on one line, and with
the name under `(defn-`), and `strainer.cljc` refers it, and binds an alias, from both namespaces
in a reader conditional. `infuser.clj`, `common-lisp/kettle.lisp`, `scheme/kettle.rkt` and
`emacs-lisp/shop-kettle.el` also define a name on the line under its head, and under a head whose
next line names it only in a comment. What must keep master's answer: `ladler.clj` adds a
`defmethod` to the kettle's referred `ladle` and lands on its `defmulti`; `sifter.clj` refers a
`sieve` from outside the project and calls it as `(sieve [x y]`, which answers nothing, not with
`stale.clj`'s namesake; `scheme/checked.scm` names a `syntax-rules` pattern variable under a lone
`(define-record-type` of its template, and `scheme/queries/highlights.scm` is a tree-sitter query
whose `(module` has `(identifier)` under it: neither defines anything. `kettle.rkt` still finds an
indented `(define-syntax-rule` with its pattern on the next line.
`scheme/siphoning.rkt` (#1441) names `siphon`, the macro of `siphon.rkt`, in a comment, a string,
a block comment, the text of an `at-exp` `@list{…}` and as a method of `send`, which answer
nothing, binds it by `with-syntax`, and still finds it in `@racket[…]` and under `#;`; `siphoned.rkt`, a
`.rkt` with no `#lang`, names it in a comment too. The other
Lisps still look up a name from prose as master does: `scheme/decanting.scm`, a plain Scheme
file, names its `decant` in a comment and as a method of `send`, `emacs-lisp/shop-kettle.el` names its
functions in a docstring and a comment, `clojure/src/shop/kettle.clj` its `steep` in a docstring.
`starlark/` (#431) is a Bazel module, `shop`, with two packages and two `.bzl` files: every
declaration form (a `def`, a rule, a provider, an aspect, a repository rule, a module extension, a
transition, a plain value), names a `load` takes (one under an alias, one over several lines, one a
parameter shadows), labels to a target in every form (`:api`, `api`, `//api`, `@shop//api:api`,
`@//api`), to a source file and to a repository (`@rules_go`, `@bazel_gazelle` by its
`repo_name`), each refusal of the issue (a rule call, a keyword argument, a computed name, a load's
strings, `native.genrule`, a `select` key), and declaration-shaped lines in a docstring.
`tools/rebound.bzl` (#1399) is `tea/rebound.py` of Python in Starlark, over a loaded `weigh_parcel`.

`elixir/` ignores its `deps/` in a `.gitignore` of its own, as `mix new` writes it, and holds a
`deps/jason`, `deps/phoenix_live_view` and `deps/plug` added with `git add -f`: dependencies
the project walk does not reach, one whose module is no path and two declaring one name (#437). Its
Erlang (#425) is `src/shop_parcel.erl` over `include/shop_parcel.hrl` and `deps/ranch`: a module
called from `src/shop_depot.erl` and from Elixir's `lib/shop/report.ex`, records with a field on
the `-record` line and on the lines it wraps to, macros, types, clauses over lines, includes of
both kinds, each refusal of the issue, and declaration-shaped lines in a `"…"` and a `"""…"""`
beside a `%` comment holding `"""` and a `$"`. `lib/shop/seed.exs` calls a function in column zero,
which declares nothing. Its annotations start with `%`.

`typescript/tea/` is the adversarial corner of #974 for TypeScript, its answers tsserver's. A
`Blend` that is a type alias and a const, an interface `Vessel` and a namespace `Caddy` each
declared twice, an enum `Leaf` merged with a namespace, a function `steep` merged with one, a
default-exported `Kettle` imported under two names (one through a chain of `export *` and a
renaming re-export), `import type`, overloads of `boil`, destructured and renamed parameters
beside a module-level namesake, `this` in an arrow and in a `function` that declares `this:
Kettle`, generic constraints, optional chaining, and declaration-shaped lines in a JSDoc and a
template literal. `ladle.ts` holds where a constraint must not be read: the result of a
generic call, typed by its argument rather than the constraint, and a generic call taking a
callback, which declares no type parameter. `packaged.ts` types receivers by packages that are not
installed (`yjs`, `markdown-it`) beside project members of the same names, and calls a member
named like a top-level function and a class of the file (#1079); `cut.ts` reads a member named
like a local of another function. `migrate.ts` calls `changed()` on a `Revision` of `record.ts`,
whose base comes from the uninstalled `sequelize-typescript`, beside a type's `changed`, and reads
`isDevelopment` off the default export of `settings.ts`, typed `Record<…> & { … }` over several
lines, beside a class's getter of that name (#1079); `grown.ts` calls a member `Object.assign`
mixes into the prototype of a class whose bases reach that package, beside a namesake mixed into
another class. `keys.ts` puts keys of a type literal and of an object literal, at the start of
their lines, above a module-level `const` of each key's name: a type literal's key (`name: T;`) is its own
definition, an object literal's stays a key (#1273). The last key of a nested object literal
closed on its line (`locale: given.locale } };`) is a key too, two levels down under a quoted
key as well (#1291); an `interface`'s key is its own definition.
`crate.js` reads `hinge` off an untyped parameter, declared only
as a plain property of an interface in `node_modules/parcel-kit` (#1078). `rule.js` is an ESLint
rule whose visitors' `node` is the `@types/estree` interface the method names (#1078): an own
member, an inherited one, one the interface lacks (offered by name, as untyped), a nested
function's own `node` and a Babel-shaped `visitor` (both untyped), and a reassigned `node`, which
keeps its type as tsserver's does. A `CallExpression` visitor's `node` is the union alias
`SimpleCallExpression | NewExpression`: `callee`, which both declare from one base, jumps;
`optional`, declared by one, and `type`, declared by each apart, stay pickers. With
`@types/estree` installed, `rules/q.js`'s `callee` probes answer as tsserver does too.
`parents` in `rule.js` reads `node.parent`, which no estree interface declares: in an `ObjectPattern`
and a `"Property:exit"` visitor it jumps to the one `interface NodeParentExtension`, in
`node_modules/eslint` (#1337); a nested function's own `node` and a `Program` visitor's, whose
node has no parent, keep today's answer.
`patterns.js` narrows a JSDoc-typed `Pattern` union by its `type` tag (#1078), as tsserver does:
inside `switch (pattern.type)`'s `case "ObjectPattern":` after a `return;`, and in the
consequent of `property.type === "Property" ? property.value`, each of a `for…of` element's
inline union `AssignmentProperty | RestElement`. A case fallen into, a switch on another
member, a negated ternary, a callback inside the case and the code after the switch stay pickers.
`infusion.ts` is the third corner (#1126), its answers tsserver's: members of a string, a
`Promise` and a `Map` beside project namesakes (`Basket.trim`, `Basket.then`), a builder chain
over lines through a renaming re-export (`Strainer as Filter`), an inherited and an overridden
member of `strainer.ts`, a loop variable, a destructured local and an arrow parameter hiding
namesakes, `basket = basket.next`, a nested function called above its declaration, a type behind
`export * as mesh`, a dynamic `import()`, a call inside a template literal holding a declaration,
a commented-out declaration, and `this` in a class expression. `sieve.sift` on
`const sieve: Sieve = { sift: … }` is the interface's `sift`, as tsserver answers: a variable
with a written type answers from the type, not from its literal (#1498). `caddy.ts` and `tins.ts` hold std names the project shadows: a project
`Array` whose `from` is no builtin, a project `ReadonlySet`, and an imported outside `ReadonlySet`
whose member is "not installed", never "builtin".
`rebound.ts` (and `coffee/rebound.js`) rebinds a `u` typed by `urn.ts`'s `Urn` to a `Flask`, both
declaring `siphon` (#1337): earlier on the cursor's line (a destructuring and a `let` in a block
on one line, a `const` before a `return`), which stays a picker, and by a `var` hoisted from a
block, a `switch` case or below the use, which lands on `Flask.siphon`. A `var` of a nested
function, of a callback on one line and in a string hoists nothing. `controls` keeps `Urn`'s
jump where the rebinding does not reach the use (#1384's review): a block closed earlier on the
line, a block or a callback opened after the use, the name in a comment or a string, `==`, an
object key, `box.u = …` and a `for` body closed before the use; in `coffee/rebound.js` a `var`
below the use of a parameter, or of a `var` already assigned above, keeps the jump too.
`hoisting.ts` (and the end of `coffee/rebound.js`) hoists that `var` from an outer function into
an inner function or arrow that reads `u`, one or two levels up, above or below it; an inner
parameter, `let`, destructuring or `catch`, a sibling function's or method's `var` and one in a
string keep `Urn`'s answer or no jump, and an untyped `var u = x` gives a picker.

`typescript/linter/` is eslint's rule types in small (#1283): `rules/quiet.js` is a rule under
`@type {import('../types').Rule.RuleModule}`, whose `create(context)` takes `Rule.RuleContext`,
whose members come from an aliased `@lint/core` base, and whose `sourceCode` is `Options["Code"]`
of that base, filled by the `{ Code: SourceCode }` of the extends clause; `SourceCode` is a class
beside a namespace of its name. `rules/loud.js` holds what stays a picker: a rule with no `@type`,
a parameter `create` does not declare, a union `@type`, and a `const x = a.b` whose statement
goes on with `.getFirstToken(..)` on the next line, so `x` is no field. `token_store.js` declares
the namesakes. `rules/keyed.js` holds the rule's own keys (#1288): `create`, the `docs` of `meta`
(declared on `@lint/core`'s `RulesMeta`, through the unaliased `RuleDefinition` base) and the
listener `onCodePathStart` of the object `create` returns (its declared `RuleListener`); a key of
an untyped object, a key under a member typed by no interface, and a `return {` of a function
nested in `create` keep their answer of today in `rules/loud.js`.

`typescript/winnow/` is a name the file imports hidden by a local one (#1406): `hidden.ts` imports
the `Winnow` of `barn.ts` (`mill.ts` declares its namesake), and a method through `new Winnow()`
lands on a `class Winnow` declared in the function, and offers a picker under a `const Winnow =
class` or a parameter `Winnow`; a destructured `await import("./barn")` hides nothing. A local
`function Winnow` hides it too, for `new Winnow()`: its `this.sieveChaff =` (`hidden.ts`,
`threshed.js`) or `Winnow.prototype.sieveChaff =` (`sifted.js`) is the method, while `r: Winnow`
still names the imported type. `chaff.js` assigns `Winnow.prototype.sieveChaff` to the local
`Winnow` of another function, so the one without a method offers a picker. `patched.js` and
`repatched.js` patch the imported `Winnow.prototype` at the top level: that keeps the local
function's `this.sieveChaff`, and is no method of a local `function Winnow` that has none.

`typescript/glean/` holds two of the 2026-11-07 hunts. `field.js` and `probe.js` import the `Sheaf`
of `barn.ts` and declare a `function Sheaf` inside an `if`, `else`, `for`, `try` or one-line block
of the module (#1420): it is block-scoped there, so a `new Sheaf()` outside the block, above or
below it, and the method through it, land on the import, while the use inside the block lands on
the block's function. `stack.ts` and `stack.js` declare methods whose line ends in a `//` or a
`/* */` comment, or holds one between `{` and `}` (#1433), while the call `knot({ // …` in `stack.js` declares nothing. `hand.js` requires `helper` from `tool.js`: a `function helper()` line inside a template string or a block comment hides nothing, a real one below the use does.

`typescript/snifter/` declares methods whose body sits on their declaration line (#1454):
`Snifter.nose`, `breathe` and the `async swirl` that calls `this.nose()`, beside a `Flute.nose` of
the same shape, so a typed receiver lands on its class's method and an untyped one offers all
three; a class of that shape in a template string declares nothing. `tray.ts` types a local by the
`new` a one-line method returns, never by the `return` of the method below it, and `rack.ts`'s
one-line implementation under its overload signature leaves the jump to the signature. A one-line
getter is left as it was, beside its setter in `coffee/cezve.js`.

`typescript/gantry/dish.ts` (#1481) declares a class named `T` beside a `Dish<T>` whose `lid(): T`
and `pick<T>(x: T): T` return a type parameter: `d.lid().scour()` on a `Dish<Tub>`, on a `Mug
extends Dish<Tub[]>` and `d.pick(j).scour()` keep the picker, where they jumped to `T.scour`.

`typescript/brewery/` (#1494): `Decanter` and `Growler` implement `Vat`, each with a `tap`.
`pour.ts` casts with `<Decanter>v`, and checks `x: Decanter | Growler` with `instanceof`, whose
`else` lands on `Growler.tap`; the last `else` of an `else if` chain, a union of three and one
without the checked type keep the picker. In `label.tsx` `<Decanter>v` is JSX and types nothing.

`kylix/` (TypeScript, Rust, Swift, C#, PHP, Dart and Ruby, each in its own fixture) declares
classes whose whole body sits on their declaration line (#1486): `Kylix` alone in its file,
`Skyphos` (two members) and `Rhyton` above a multi-line `Kantharos` in another, each with a
`libate`, so `d` on `libate` through a value of each lands on its own class's, never on the
multi-line namesake.

`typescript/coffee/` is the adversarial corner of #999 for JavaScript, in `.js`, `.mjs` and
`.cjs`, its answers tsserver's with `checkJs`. A constructor function `Grinder` with methods on
`Grinder.prototype` and `this` in an arrow and a `function` inside them, `module.exports =`,
`exports.darken = function` and `exports.Roaster = class`, a destructured and renamed `require`,
an anonymous `export default function`, a getter, a class field beside a method of its name in
another class, in the same one (also static, named like a prefix of `static`, beside a static
method read through `this`, declared after the method, named `get`, inherited by a subclass, and
behind `super`, where the answer is the runtime's method: tsserver 6 answers the field, its
binder dropping a method declared after a field of its name), a one-line getter above its
setter (tsserver offers both; `d` jumps to the setter, which is no field), a `var` declared
twice, a function called above its declaration, a JSDoc `@typedef`, and declaration-shaped lines
in a template literal and comments.
Two probes guard what a rule for `exports.name =` or `Ctor.prototype.name =` must not take: a
`require`d module named like one of its `exports` properties (`glazing.cjs`), and a default
import named like a prototype method of the exported constructor (`firing.mjs`).
`kettle.mjs` exports as its default an instance bound to a `const` (#1008), and by name
another, `spare`, whose member `steaming.mjs` reads through its class (#1337). `sieve.cjs` assigns
to `exports.name` a value in parentheses, which declares nothing, an `async` arrow, an arrow with
a bare parameter and a named function behind `module.exports.`, read from `pouring.cjs` through a
destructured and a whole `require` (#1007). `mill.cjs` holds what a constructor function must
not declare (#1001): a function nested in its body, `Mill.grind` on the constructor itself and
`Grinder.burr`; beside a prototype member holding an arrow, an `async function` method, a class
extending `Grinder` and a JSDoc `{Grinder}` parameter. `scoop.js` declares a `var` again in a
`for`, in a nested function, in an arrow callback and in a template literal, and in another
function (#1003), in a promise chain's second callback, and in the next of two functions whose
bodies are not indented. `brew.cjs` names in JSDoc braces a `@typedef` of a string, a constructor
function and a class behind a `require`, and a `Kettle` the file does not import (#1002);
`dosing.js` holds braces JSDoc must not read: a code line continuing a product with `* f({ x })`,
an object literal after a one-line `/** @type {…} */`, and a word in braces in a plain comment.
`blooming.cjs` writes `exports.bloom = function` only in a block comment and a template literal,
then exports a named function behind `module.exports.bloom =`.
`hopper.cjs` is `module.exports = class Hopper extends Bin`, `Bin` itself `module.exports = class`
behind a `require` (#1076): `this.x` reads the class's own fields and the base's, and a namesake
field of `Roaster` stays out.
`ledger.js` declares several names in one `let` (#1077), without initializers and with a comma
inside one, beside a function `count` and another function's local `last` the later names must
not reach. Its `weigh` probes the declarations themselves (#1342): a parameter of a signature
over several lines and a name of a `let`, which stay where they are rather than reach those
namesakes. `scope/Panel.tsx`'s `Field` puts a variable `label` beside the hyphenated JSX
attributes `aria-label` and `data-label-for`, whose parts declare nothing.
`pulling.mjs`, `steamer.cjs` and `wand.cjs` are the third corner (#1126), their answers
tsserver's with `checkJs`: the shapes of `tea/infusion.ts` in JavaScript over `lever.mjs` and its
re-exports in `espresso.mjs`, a JSDoc `import("…")` type, `const self = this` and `const that =
this` in a constructor function and a prototype method, and a name re-exported by a
`...require("./roast.cjs")` spread in `module.exports = { … }`.

`swift/Sources/Shop/Tea/` is the adversarial corner of #982 for Swift, its answers sourcekit-lsp's.
A `Brewing` protocol whose extension gives defaults, a `Kettle` that overrides one and a `Teapot`
that does not, members of `Kettle` declared in extensions, a nested `Kettle.Lid` beside a
top-level `Lid`, computed properties, `pour` overloaded by argument label beside a top-level
`pour`, two `init`s of `Cup`, `self` and implicit `self` in closures (`[weak self]`, `guard let
self`, `[self]`), shorthand `guard let` and a capture list rebinding a parameter, `if let` over a
property, a one-line closure whose parameter is named like a property, and declaration-shaped
lines in a multi-line and a raw string.
`swift/Sources/Shop/Attributes.swift` (#1452) writes compiler attributes (`@available`,
`@discardableResult`, `@escaping`) beside project `func`s of their names, and `@MainActor` and
`@Published` beside types of their names in the `Core` target (`path: "Sources/swift-core"`),
which it does not import: all find nothing. `@Glow` lands on the property wrapper, not on a
`func Glow`, and `Stamping.swift`'s `@Stamped` on the one of `Warehouse`, which it imports.
A module is only what `Package.swift` declares (#1452 review): `Trunklet.swift` finds `@Wrap`
through `import Core` although its folder is `swift-core`, and `@Boxed` of `Warehouse`, which
`Core` re-exports with `@_exported import`; `Sources/Views/Lever.swift`'s `@Clamped` lands in
`Sources/Utils/`, folders no target declares, as Xcode groups are.
`swift/Sources/Shop/KeepLog.swift` calls free functions through a module `Package.swift` does not
name, only its folder `Sources/Kit/` (#1068): `Kit.record` jumps, `Kit.jot` offers its namesake
in `Diary` too, as the search by name does. `Larder.swift` returns an implicit `.x` from functions
returning `Self` (in a struct and in an extension of an outside type) and a generic `T`, which
the expected type must not read (#1069): each jumps by name, and says "no definition" with its
guard removed.
`swift/Sources/Shop/Gantry/` (#1481) has a `Perch: Gantry<Ewer>` whose inherited `first() -> T`
types `brim()` as `Ewer`'s, through `self.`, a bare call, a `Lofty: Perch` and a `Twin: Pair<Ladle,
Ewer>`'s second parameter; a base without arguments, a subclass's own `U`, a method's own `<T>`,
a base written with three arguments for two parameters and a field typed `T?` keep the picker; a
method and a computed property of an `extension Gantry` and a stored `load: T` type it too. `Dish<T>`
beside a project class named `T` pins the picker of `d.lid.scour()`, whose `lid: T` sits in an
`extension Dish` (it jumped to `T.scour`).
`swift/Sources/Shop/Infuse/` is the third corner (#1126), its answers sourcekit-lsp's: `Sencha`
declares `uppercased` and `append` beside a `String` and an `[Int]` local, a builder chain over
lines, members of a constructor's and a method's result, an override in the subclass `Gyokuro`,
a protocol extension's default beside a class's own, a class method reached through the subclass,
an extension of `StringProtocol`, `let sencha = sencha.steeped()`, a tuple in a `for` header and in
a `let`, `$0`, a `func` nested in another function beside a top-level namesake, a closure
parameter named like that function, `super` in an extension, a `typealias` in both arms of `#if`,
and a multi-line string and a block comment declaring what `Sencha.swift` declares. Where
sourcekit-lsp offers a non-final class's method with its override, the annotation takes the
declared type's method.
`swift/Sources/Shop/Glazing.swift` (#1272) puts the cursor on declarations named like a property
or a type of the project: a parameter on a continuation line of a wrapped signature (one behind a
closure default too), and a generic parameter of a class and of a function. Each answers as at a
declaration; a label on a wrapped call's continuation line still lands on its signature.
`swift/Sources/Shop/Faucets.swift` (#1072) calls a method with two overloads, both returning
`Faucet`, on a value an inherited method returns, and then `.pour` on the next line or the same
one: it lands on `Faucet.pour`, not `Cistern.pour`. Overloads that return two types (`either`)
keep the picker.
`swift/Sources/Shop/Arguments.swift` (#1286) passes an implicit member `.indexed` to an
initializer and a static method whose parameter is typed `Layout`, a type nested in two types:
each lands on its own callee's `Layout`. A generic parameter named `Layout`, two overloads whose
parameters take two types, and a ternary keep the picker; a parameter typed from outside the
project answers none, not the project's namesake. A memberwise init's `var lane = Lane.standard`
reads `Lane` from the struct's scope, the nested `Ticket.Lane`; a property whose value is a static
func's call (`Rush.make()`) keeps the picker. A method of a value whose type merl knows
(`cashier.file(.express)`) reads its parameter's `Lane` as the top-level one, which an extension
also opens; two overloads taking
two types, or a receiver merl cannot type, keep the picker.
`swift/Sources/Shop/Refresh.swift` (#1341) puts the cursor on a label inside an implicit `.init(`
handed to `Lease(…, span: .init(…))`, over two lines too: it lands on the `init` of `Lease.Span`,
the type the outer `init`'s `span:` parameter names. Overloads taking two types, a generic of the
class or of the `init`, a type nested in two namesakes, an alias, no label, a ternary, an array
literal and a call on a value (a closure's parameter shadowing a typed one) find nothing.
`swift/Sources/Shop/Overloads.swift` (#1341) calls overloads that differ only by the type of an
argument: a parameter, a local of a written type or built by a constructor, a constructor call and
a string literal, each taken by one overload while the others take a struct of another name. Two
numeric overloads for an integer literal, a protocol, a generic, two classes, an alias, the same
type twice and a comparison of two strings keep the picker. `swift/Sources/Shop/Wharf.swift` passes a
call followed by a property (`Wharf.berth(1).bale`, a static func, `Self`, an instance call, a
property an extension in another file declares): the call's written return type, then the
property's, types the argument. A generic return, an optional chain and a generic property keep
the picker.

`rust/src/tea/` is the adversarial corner of #982 for Rust, its answers rust-analyzer's. A
`Kettle` with an inherent `pour` beside the `pour` of two traits, `Pour` and `Spill`, which
`Teapot` implements in two modules, called as a method, by `Trait::pour` and by `<T as Trait>::`;
`self.pour()` in a trait's default method and on a generic bound; `Self` as a type and a path;
`Kettle` and `Teapot as Pot` re-exported by `pub use`; an import shadowed by a local closure, a
local and a parameter; a struct and its method declared by a `macro_rules!`; a closure parameter
named like a field; an inherent `impl` in another module; and a doc comment and a raw string
declaring what `cups.rs` declares.
`shadowed_by_item` declares a `fn steep` inside its body, hiding the imported `steep`, so the call
keeps the picker with the local one, and `Infuser::steep` is a method named like it, whose own
body's `steep(1)` still jumps to the import (#1410). `shadowed_by_later_item` and
`later_sibling_item` declare the item below its use, which Rust's whole-block scope still hides
the import from; `later_item_in_inner_block` and `later_item_in_closure` declare it in a block the
use is not in, `later_let` binds a `let` below, `body_item_not_in_signature` declares a type the
signature does not see, and `Ewer::steep` is a later method: those keep the import.
`rust/src/infusion.rs` (+ `infusion/leaves.rs`, `infusion/pantry.rs`) is the third corner (#1126),
its answers rust-analyzer's: std methods (`len`, `push`, `trim`) on `String`, `Vec` and `str`
values beside a project `Leaf` that declares them, a builder chain over lines, calls on a call's
result, a trait default overridden by `impl Steeper for Leaf`, a supertrait's default reached
through a bound, a trait implemented for `str`, `let leaf = leaf.trim()`, a loop header's tuple
pattern and a struct pattern, a glob import beside the file's own `fn gulp`, a function nested in
another, a closure parameter named like a function, an alias re-exported through `self::pantry`
(`Leaf as Sheet`), a `type Tin = Leaf`, a `{gulp}` inside `format!`, and a string and a block
comment declaring `gulp` and `finish`. `kind()` is imported under `#[cfg(unix)]` and
`#[cfg(not(unix))]` from two modules: rust-analyzer answers the host's arm, merl offers both.
Since #1044 `shadow_back_to_leaf` rebinds `leaf` to a `Leaf` through `unwrap`, which keeps its
jump, and `label_of` holds the `String` a `Leaf` method returns, which `Leaf::len` never answers.
`brew_note` binds `ref note` in a `Brew::Steeped { .. }` pattern and `steeped_notes` loops `for
note in &notes` over a `Vec<String>`: both hold a `String`, which `Leaf::len` never answers either.
`poured_note` binds `ref note` in an or-pattern of two `Pour` variants whose `note` is a `String`
in each, and `drip_note` binds `ref note` at the `String` place of the tuple variant `Drip::Slow`;
master jumped to `Leaf::len` on both. `kettle_note` binds `ref note` in `Kettle::Hot { .. }`, a
variant written on one line, where master jumped to `Leaf::len` too. `Canister` is a tuple struct:
`self.0` holds `leaves::Kettle`, a project alias of `Vec<u32>` named like the enum `Kettle`, so
its `len` is `Vec`'s, where master jumped to `Leaf::len`, and `self.1` holds a `Leaf`.
`poured_split` is `poured_note`'s or-pattern split over two lines, the second led by `|`, where
master jumped to `Leaf::len`.
`steeped_label` holds a `name.to_string()` in `text` and a `match` whose arms are `text.clone()`
and `n.to_string()` in `label`: both are a `String`, where master jumped to `Leaf::len`.
`heaped` matches into two fields of the same project struct, so `heap` is `Scoop`'s, not a picker
with `Dipper`'s; `restrung` calls `to_string` on a `String`, not a `str` (#1044).
`split_heap` binds `kept` in `let (kept, dipper) = spoons.split()`, a method returning a tuple, so
`heap` is `Scoop`'s, as it is when the pattern rebinds its head (`split_again`), when it nests a
tuple over a tuple literal (`split_nested`) or over a method returning a nested tuple
(`split_deep`), and when the literal hands the pattern's own name to another one
(`split_swapped`, read among the bindings above the line) (#1044). `split_dipped` rebinds `spoons` to a
`Dipper`, which has no `split`, before the tuple rebinds it again: the head is the nearest
binding, so it keeps the picker where reading the parameter jumped to `Scoop::heap`.
`rebuilt` and `recupped` start a `let` chain at a `String::from(..)`, a `Vec::<u32>::new()` and a
`Vec::with_capacity(2)`, so `len` is std's, where master jumped to `Leaf::len` (#1044).
`sifted` rebinds `spoons` in a tuple whose line holds a closure taking a `spoons` of its own: the
head is read among the bindings above the line, so `heap` is `Scoop`'s and the lookup ends.
`hashed` heads its chain at `hashbrown::HashMap::new()`: the path's root is not std's, so `len`
is not std's either and `d` answers by name, as master did.
`rust/tests/` holds Cargo's integration-test crates (#1302), each with a `Gauge` of its own:
`suite.rs` is the root of `checks.rs` and `kit.rs` (`mod checks; mod kit;`), `solo.rs` is a root
of its own, and `bench/main.rs` roots `bench/kit.rs`, so `crate::` leads each file to its own
`Gauge`. `common/mod.rs` is declared by two roots, so its `crate::kit::Gauge` keeps the picker.
`tests/meshes.rs` is rust0254's shape: `matcher.each(b"x, y", &mut caps, |caps| {` with `each` a
default method of a trait bounding its `F: FnMut(&Self::Captures)`, and `Mesh`'s `impl` naming
`type Captures = Caps;`, so `caps.get` is `Caps::get` beside `Grain::get`; the comma inside the
string does not move the argument. A closure on the cursor's own line, a parameter written with
a type, and a parameter of an unbounded `F` keep the picker.
`tests/rebound.rs` binds `held` again on the cursor's own line before the cursor (a `let`, a
`let … else`, a block's `let`, a one-line `match` arm) and through a project macro taking the
name (`sift!(held);`), all over an outer `held: Caps`: each keeps a picker holding `Grain::get`,
while the `let`'s own right side, the next arm, a closed block and std macros keep `Caps`.

`sql/migrations/` and `sql/numbered/` are diesel-style migration folders for #1064: a
`strainers` table created, re-created by a later `up.sql` and again by its `down.sql`, a
function and a trigger sharing a name, the same table read from a plain file outside any
migration, and `1_init` beside `10_more`, whose order is unclear and keeps the picker.
`pour_strainers` reads columns for #1063 through an alias and a table: one from a `CREATE TABLE`
body, one a quoted name, one an `ADD COLUMN`, one a `RENAME COLUMN … TO`, and none through a
derived table, a CTE named like a table, or an unknown alias.
`audit_ladles` creates an `audit.ladles` after `ladles`: a column through `FROM ladles l` stays
in `ladles`, one only `audit.ladles` has answers nothing, a bare one in `FROM audit.ladles` is
`audit.ladles`'s, and `ladles` itself offers both.
`touch_ladles` and `touch_strainers` create a trigger `touch` on two tables and a function
`scoop` with two signatures, one of them re-created: the two triggers and the two signatures
in effect stay a picker. `fill_ladles` reads bare columns
where SQL names one table: an `INSERT` column list, both sides of an `UPDATE`'s `SET`, a
one-table `SELECT` and its subquery, `ALTER TABLE` (`RENAME`, `DROP`, a `CHECK`), a trigger's
`UPDATE OF`, and `ADD COLUMN`s on the lines under their `ALTER TABLE`; and none where a second
table, a derived table, a function in `FROM`, an `AS` of the same name or a `REFERENCES` could
own the name.
`scrub_sifters` reads `NEW.` and `OLD.` columns for #1284 through the trigger below the function,
a statement's own CTE named `new` keeps them out, `drain` behind triggers on two tables answers
nothing, and `rinse`, whose trigger only `rinse_sifters` creates later, answers nothing either;
a trigger on `meshes` running `audit.scrub ()` is not `scrub`'s.

`sql/tea/` and `dart/lib/tea/` are the adversarial corners of #931 for SQL and Dart, in a tea
set's names. `sql/tea/` has a `kettles` in two schemas, a CTE with a column list and one
`AS MATERIALIZED` named like a table, a CTE inside a subquery whose name the table keeps after
it, an alias named like a table, an overloaded function, a view declared twice, a parameter
named like a table, a statement in a string over lines and in a comment, and tables after a
`'C:\\'` and an `E'it\'s'`. `dart/lib/tea/` has a
`Kettle` with named, redirecting and factory constructors and a `part`, a namesake `Kettle`
behind an import prefix, a `Teapot` sharing `pour` and a static `cold`, a parameter hiding the
prefix and one hiding a field, `super.` and a cascade, record and object patterns, a local
function, and declaration-shaped lines in a raw string, a nested `/* */` and a `///` comment.
`dart/lib/infuser.dart` (#1072) reaches `Leaf.unfurl` through a call and a getter of `Infuser`,
over lines and on one, beside a namesake `Bag.unfurl`; a generic method's `T` is no type to
follow, so `hold(Bag()).unfurl` does not jump.
`dart/lib/brew/ceremony.dart` is the third corner (#1126), its answers read from the code, over
`chawan.dart`, `old_chawan.dart` (a namesake `Chawan` behind a prefix) and `lib/brew.dart`, which
re-exports: `String.trim` and `StringBuffer.write` beside `Chawan`'s namesakes, which say none with
no SDK, while an `extension .. on String`, `on Iterable<T>` or `on Object` member is still found (one `on Duration` is not); `const Duration(..).inMinutes`
(#1218), a chain in a local's value and a top-level function's result (#1218), a chain over lines,
a cascade over lines (#1072), a loop variable named like a later local, a list pattern (#1219), an
object pattern in an `if case`, a mixin's, an interface's, an inherited and an overridden method,
named and unnamed extensions, a prefixed named constructor, a class through a re-exporting prefix
(#1221), `${..}` in a string beside a `'''` string and a `//` comment declaring names, a local
function, a class method that hides the top-level function of its name, an enum's value, field and
method, `call()` on a field, and a type parameter's bound (#1220).
`dart/lib/caddy.dart` (#1280) walks chains of names with no call (`shelf.caddy.scoop.heap()`,
`spare?.caddy.scoop`, one inside `${..}`) to the `heap` of `Scoop` or of `Spoon`; a method
named in the chain without a call is a tear-off, so `shelf.caddy.pick.call()` does not jump to
`Scoop.call`. `ladle` and `tongs` are fields read through their initializers, one with a declared
type and one a constructor call.
`dart/lib/tin.dart` (#1299) reads a field of the enclosing class by its bare name, in `$name` and
`${..}` interpolation and outside a string, beside a namesake in `Label`; a parameter of the field's
name keeps it, and a parameter declared on a line of its own stays where it is. `Caddie` loops
over a field made by a typed list literal, a field typed `List<Sprig>` and a parameter typed
`List<Weed>` to the element's `swirl`, while a loop over an untyped `[]` does not jump; `Urn`
reads a field `_Urn` makes with a constructor call. `dart/lib/lid.dart` (#1299) reads a constructor
parameter in its own initializer list, on the constructor's line and on the next, and a
`case final value?` binding, each beside a getter of that name the bare field rule must not take.
`dart/lib/vat/` (#1299) reads fields a `Child` inherits from a `Base` of another library: one
a top-level `pen` of `child.dart` shadows, a private `_ink` the child cannot see, and a `nib`
that types its receiver.
`dart/lib/flask.dart` (#1299) reads a local set from an awaited getter of `Pod<T>`, beside a
namesake `petal` in `Bloom` and `Thorn`: `Future<Bloom>`, `FutureOr<Thorn>`, and `Future<T>` /
`Future<T?>` whose `T` the `Future<Thorn>` handed to `Pod.of` decides. A getter returning
`dynamic`, a `T` from `Pod.wrap(T)` and one from a generic method's `Future<S>` do not jump.
`dart/lib/rebound.dart` (#1388) binds a typed `x` again where `d` reads it: on the cursor's own
line (a closure, a `for`-`in`, a one-line block), by a type pattern (`if (o case Ewer x)`,
`case Ewer x when …:`, a switch-expression arm) and by `is` promotion, which keeps a picker.
Its controls read the outer `x` after a closed closure, block, arm or `if`, and in a string;
a line that binds `x` twice keeps the picker, and `is` under `||`, `!(…)`, a string, a
non-exiting `is!` or an inner rebinding, a `case` arm closed before `case _:` and a field read
after a closed same-line pattern keep the outer jump.

`sql/steep/` is SQL's third corner (#1126): a `urns` that `INHERITS` a `samovars` and a
`cozies` made `LIKE` it (#1222), a view's column, output aliases with and without `AS` in an
`ORDER BY` (one without `AS` named like the table's `id` must not jump to it, nor one after a
`CASE … END`, while `DISTINCT spout` still does), `FROM ONLY` and `TABLESAMPLE`, a column alias
list, an `INSERT … ON CONFLICT … DO UPDATE SET … EXCLUDED. … RETURNING`, `CREATE INDEX ON` and
`COMMENT ON COLUMN` (#1223), a CTE's column and a `WINDOW` name (none, as #1063's decision A
says; #1228 asks whether they should jump), a `"Lid"` beside a `lid` (#1224), a `LANGUAGE sql`
parameter named like a column (#1225), and `CREATE`s in a `$$` string inside a `$body$` (#1226)
and inside a nested block comment (#1227). `steep/grades.sql` names a type like a column of its
table: after `::`, after `TYPE` and as an added column's type the name is the type, and in a
`CAST(.. AS ..)` too, while the column itself still jumps to the column. The end of
`steep/plpgsql.sql` holds `SET` field targets and `MERGE` lists outside plpgsql, a `tins` with a
column `tins` whose name before `SET tins.seal` is the table, and an UPDATE alias a subquery or a
CTE's outer query binds again to `urns`.
`steep/case.sql` (#1698) holds quoted names in another case than their definition: the column
`"leaf"` beside `CREATE TYPE "Leaf"`, an `INSERT` list's `"steeping"` beside `"Steeping"` (a
known miss, #1713), and `"ID"` and `"Id"` read in a table that has only `"id"`, all of which
answer nothing, beside the type `"Leaf"` and the column `"id"` in their own case; unquoted names
still match in any case, as on master: `tisanes` finds `Tisanes`, `::leaf` the type `"Leaf"`,
and `glaze` the only column of `"Ewer"`, `"Glaze"`. After them come the review's cases: `brass."trivet"`
beside a `brass."Trivet"` and a `copper."trivet"` (none, not the other schema's), a `RENAME TO "Cosy"`,
a table created in backticks, a quoted `"tisanes"` and `"Tisanes"` against `Tisanes`, a quoted
column found in an `INHERITS` parent, a quoted reference to an unquoted CTE in both cases, and
`"Gaiwan"` read in a `"Salver"` whose column is `"gaiwan"`: none, not the type `"Gaiwan"`.

`jvm/src/main/java/tea/` and `jvm/src/main/kotlin/brew/` are the adversarial corners of #961 for
Java and Kotlin, each in names of its own so the two do not answer for each other. `tea/` has a
`Kettle` whose field, constructor parameter and local share a name with a field of its base
`Vessel`, `this.` and `super.`, a static import beside a member of the same name, overloads by
arity and by type, a lambda parameter hiding a field (after `return` too, #1470), a nested `Lid` beside the package's `Lid`,
a `Cart` whose nested `Tray` with two constructors hides the package's `Tray` (#965),
a namesake `Kettle` in `tea.stale` imported over the package's own, and declaration-shaped lines
in a Javadoc and a text block. `brew/` has a `Samovar` whose property is initialized from a
constructor parameter of its name, an explicitly imported object function beside a member, a
nested and a top-level `Cosy`, a companion object, `it`, a lambda parameter and `this@Samovar`,
extension functions (one named like a member) with their implicit and labelled `this`, named and
default arguments, `when` subjects and smart casts, an import alias of `brew.stale.Samovar`, and
declaration-shaped lines in a KDoc, a raw string and a string template.
`tea/Colander.java` (#1452) writes the `java.lang` annotations `@Override`, `@Deprecated` and
`@SuppressWarnings` beside an `Override` and a `Deprecated` declared in `tea.stale`, which it does
not import: they find nothing, while `tea/stale/Brand.java`, in that package, lands on them. Its
`@Sieved(gauge = 5, pekoe = …)` lands each name on the element of the `@interface`, not on the
class's own `gauge()`.
`jvm/src/main/kotlin/gilded/Ledge.kt` (#1452) writes Kotlin's implicitly imported annotations
(`@Deprecated`, `@JvmStatic`, `@Suppress`, also after `@file:` and `@get:`) beside namesakes
declared in `gilded.stale`, which it does not import: they find nothing, while `stale/Seen.kt`,
in that package, `Starred.kt`, importing it with `.*`, and `Pinned.kt`, importing the one name,
land on them.

`jvm/src/main/java/getters/` holds chains of getters (#1071): an `Account` whose Lombok `spec`
and explicit `getMetadata()` lead to a `@Data` `Spec`, an interface `Meta` and a `@Getter`
field of `Owner`, beside a `Sender` declaring the same getters, a `getDisplayName()` that returns
a type outside the project, a chain off a call that is no getter (a picker of the explicit
getter and the Lombok fields) and a getter returning a type parameter. Its `Flow` (#1278) types
lambda parameters by their chain, and `Ticket`, a `@Data` class under a `@Deprecated(` over
several lines, is reached through a `.map(Ticket::from)` step, a `Collectors.toMap` lambda and a
`var` assigned from a call with a call in its arguments, beside an overloaded `Ticket::of`, a
`Ticket::label` returning an `Optional` and a `Draft` with no Lombok under a multi-line
annotation, whose field after a `@Getter` one over two lines is no getter. `jvm/src/main/java/chained/` (#1278)
chains the setters of two Lombok `@Accessors(chain = true)` classes: `setName` after
`setAddress(a)` is not `Address.name`, as if the setter returned its field's type, while
`getName` after `getAddress()` is. `getters/Town.java` passes a lambda to
`herald.<Notice>emit(..)`, whose receiver is read past its type arguments, beside an `emit` of
its own. `jvm/src/main/java/typeargs/`
calls `Specs.<Build, Map<String, ?>>single(..)` (#1074), whose declaration nests its type
parameters, beside an `Other.single` that a read by name would offer. `jvm/src/main/java/typeuse/`
(#1115) calls static methods of project types: one returning `@Nullable T`, one behind an
annotation with arguments the rules cannot read (a `Ledger` namesake must not be jumped to),
and a `Specs.single` named like the one of `typeargs`, in another package. `jvm/src/main/kotlin/ladle/`
calls through a type's name the extensions declared in another file: on its `Companion`
(`Ladle.dollop()`, `Ladle.brim`), on an `object`, and on an `object` written with its package
(`fun ladle.Spoon.scoop()`), which only the extension test of the owner's hits keeps a jump.
Its `Garnish.kt` (#1470) calls a bare `sprinkle()` whose namesake in `smears` is not imported,
and `jvm/src/main/scala/husk/Thresher.scala` calls a local `def` over a member of its name and
an object's `def` in another file: on one line, below it, inside its own body and in an `if` block.
`jvm/src/main/java/arity/`
calls methods on receivers `d` cannot type (#1075): one no namesake's parameters can take (all
are offered), two that fit, one of two by count, a varargs one, one on the line that closes a
text block, and a Kotlin extension called through its file class (`LoudKt.holler`);
`jvm/src/main/kotlin/named/` has two `Knob` overloads told apart by a named argument.
`jvm/src/main/kotlin/kwcafe/` calls a top-level `kwbrew` and a `Kwpot.kwbrew` with a named
argument (#1446); `Kwpot` has a Scala twin in the same package, so `pot.kwbrew` stays a picker,
while `Kwkettle`, declared once, types its receiver. `Neighbours.kt` holds what must not land on
the top-level function: a member called bare in its class or an extension, `with` blocks, a
receiver split over lines, overloads, a local function; `away/` calls it through an import and
without one, `far/Starred.kt` through `import kwcafe.*`. `Strays.kt` holds what the probe of the
callee knows and the label must not skip: a private function of another file, a local function
of another function, a `context(…)` receiver, a receiver ending the line above with a dot.
`Guards.kt` has an elvis before the call, a parameter named like a top-level function and a
callee whose parameters sit on lines of their own; `Shadowed.kt` imports a namesake over the
package's own.

`jvm/src/main/java/quern/` and `jvm/src/main/kotlin/press/` are the third adversarial corners
(#1126) for Java and Kotlin, their answers read from the code. `quern/` has a `Quern` extending
`Stone` and implementing `Turnable`, whose default `crank` it calls bare and through
`Turnable.super`, a `Hopper` in its own package beside one behind `import quern.parts.*`, a static
wildcard import whose `notch()` a parameter `notch` must not hide, `StringBuilder.append` and
`String.strip` beside a project `Spout` declaring both, a builder chain over lines, a local named
like a field and a method (`Hopper hopper = hopper()`), a loop variable hiding a field, type and
record patterns in `instanceof` and `case`, an anonymous class, an inner class and
`Quern.this`. `press/` has a `Cafetiere` extending `Carafe` and implementing `Lever`, a member
beside an extension of its name, a `String` local beside a project `trimIndent`, an extension on
`String`, a builder chain over lines, `with`, `let`, `apply` and `also`, `val plunge = plunge(2)`
and `var plunger = plunger`, destructuring in a `val` and a loop header, a star import beside a
same-package `Mesh`, an alias import of a function, a local function hiding a member inside an
object expression, and `this@Cafetiere` from an inner class.

`jvm/src/main/java/rebound/` and `jvm/src/main/kotlin/refill/` bind a name again over an outer one
of another type (#1381): a `Flask x` field, or a local `Flask z` / `val z = Cruet()`, hidden by a
local declared in the middle of the cursor's line, a parameter of an anonymous class's method on
one line, a `switch` pattern (`case Ewer x ->` and `case Ewer x:` over lines) and a negated
`instanceof` whose `if` returns. The one-line shapes keep a picker holding `Ewer.decant` /
`Phial.tipple`, the multi-line ones land on it, while a use before the declaration, a closed
block, the `else` after a block and a negated pattern whose `if` does not exit keep the outer
name's member. So does a `for` header written inside a string on the cursor's line.

`jvm/src/main/groovy/rebound/Workbench.groovy` (#1398) binds a `Gimlet c` field and a `def x`
field again where `d` is pressed on the name: a local ended by `;` earlier on the cursor's line
(`Auger c = …;`, `def x = 2;`, `def (a, x) = …;`), a typed closure parameter (`{ Auger c -> …`)
on the line and over lines, and `def (a, x) = …` on a line above. Each lands on its own line. A
plain read, a block or a closure (typed or not) closed before the cursor, a use before the
declaration, a declaration on a later line, in a comment or a string, the right side of
`def c = c.bore()` and `foo(c: 1)` keep the field.

`jvm/src/main/scala/rebound/` (#1389) binds the `x` field of a `Cup` again as a `Mug` where `d`
cannot read the new type: a `for` generator on the cursor's line, over lines in `for (…) {`,
`for … do` and `for { … } yield`, a `x = m` enumerator, `val (x, n) =`,
`given x: Mug`, `implicit val x: Mug` and a colon lambda `ms.foreach: x =>`. Each keeps a picker
of both `sip`s, and so does the arm after a `case x: Mug => …;` on its line, which itself lands
on `Mug.sip`; a closed `for`, a line after the block, a comment, a string, `val y = x` and a
generator on a later line keep `Cup.sip`. `val Tray(x) =` reads `case class Tray(m: Mug)` from
its own file and lands on `Mug.sip` (#1484). `Rebound.caseBody` presses `d` on `x` after a `;` in
the body of its `case x: Mug =>`, which lands on its own line; in `caseNext` a later `case _ =>`
ends it and `x` is the field again (#1398).

`jvm/src/main/scala/larder/` (#1484, #1494, #1502) has a `Hod` with `stow`, a `Creel` and a
`Coffer` extending it, each in its own file, and a `case class Bale(creel: Creel, coffer: Coffer)`
alone in `Bale.scala`. `Stowing` takes names out of a `val Bale(c, d) =` and a `case Bale(g, h) =>`,
a tuple of `new` values, a `pair() match { case (c, w) => }` over a written tuple return and a
`case Some(e) =>` over a subject written `Option[Creel]` or `Option[Hod]`, over lines and on one
line; each lands on its position's type. A tuple item that is no `new`, a tuple arm of the wrong
arity, a `Some(e)` over a subject that is no `Option`, an inner `v match` inside an arm of
`n match`, an inner one-line match after an outer arm and a name bound again in a later arm of the
same line keep a picker. `Bothy` reads a self type: `me.thaw()` in `trait Annex { me: Bothy =>`
lands on `Bothy.thaw`, while `me.warm()` and a `Lean` that declares `thaw` itself keep the
trait's own.

`jvm/src/main/scala/tureens/` (#1415) declares a `Tureen` with a `ladle` in two packages, `north`
and `south`, and imports one of them inside a block or an object body: `d` follows the import of
the cursor's own block, not the file's first, and after a block's `import tureens.north._`,
which it does not read as a wildcard, it does not jump. In `Quoted` an `import` line inside a
multi-line string binds nothing.
`Outside.scala` types a field, a parameter and a base class under the file's `import
tureens.south.Tureen` and calls `ladle` on them inside a block that imports the `north` one: the
type keeps the import of the line it is written on.

`Teapot.scala`, `Urn.java` and `Jug.kt` (#1389) call `this.` + a member their class shares with
the anonymous class they open on the same line (`new Percolator { … }`, `new Ewer() { … }`,
`object : Flagon() { … }`): that `this` is the anonymous class, so `d` opens the by-name picker;
`this.` after the anonymous class is closed keeps the class's own member.

`jvm/src/main/java/namesake/` and `jvm/src/main/kotlin/namesake/` (#1408) import a `Decanter`
from one package into a file whose `Cellar` declares a nested `Decanter` of its own: `aerate`
through a parameter, a field and a local typed `Decanter` inside `Cellar` lands on the nested
class's, and through a parameter of the `Rack` beside it, which the nested class does not reach,
on the imported one's. So does a type written outside the nested class's scope and read from a
class that has a nested `Decanter` too: `Sommelier` (`Tastevin` in Kotlin) reads a field and a
return type of `Magnum` (`Bung`) and, in Java, a `Jeroboam extends Decanter`; `Cooper.Inner`
(`Corkscrew.Inner`) reads its outer class's field.

`Brewery` (Kotlin) and `Stillhouse` (Java) (#1430) do the same for a member reached through the
type's name: `Funnel.strain()` on a nested `object Funnel`, `Ewer.brim()` on a nested class's
companion, `Funnel` and `.strain()` over two lines, and `Pipette.dropper()` on a nested static
class land on the nested type's member; a top-level `spill()` and a `Tapster` beside the class,
which the nested type does not reach, keep the imported one's.

`ruby/lib/tea/` is the adversarial corner of #982 for Ruby, its answers read from the code (no
Ruby here runs ruby-lsp). A `Kettle` opened in three files, a `Vessel` base with an
`attr_accessor` beside a local of its name, a `Pourable` mixin whose `pour` a `Teapot` overrides
and a `Fillable` one the `Kettle` extends, `def self.cold` beside an instance `cold`, `class <<
self`, `define_method(:whistle)`, `steep = steep() + 1` and `steep * steep()`, a block parameter
hiding a method on its own line and one hiding a parameter over lines, and a heredoc declaring
`descale`, `Teapot` and `whistle`.
`pouring.rb` is the third corner (#1126), its answers read from the code, over `samovar.rb`:
core methods of a `String` and a `Hash` beside `Strainer`'s namesakes, a refinement of `String`,
a builder over lines and a chain on one line beside `Infuser`'s, `cup = cup.next_cup`, `strength
= strength.to_i` beside a method `strength`, a block-local `|c; strength|`, `alias_method`, a
constant alias `Urn = Samovar`, `tap`, `&.`, `::Tea::Cup`, a `Struct` member, `module_function`,
`super` past an included module, interpolation in a string and a heredoc declaring `quick`, and a
class body's local read by `define_method`. Its `Guess` keeps the guesses out (#1159–#1163): a
parameter reassigned under `if`, a local assigned twice, a block's value before `.dig`, and
`super` inside `define_method`, each answered as master does. `glaze.rb` patches `String` five
ways (`String.include`, `String.prepend`, `String.class_eval`, `refine(String)` and a reopened
`class String`): each patched core method is the project's, never "builtin", while a `chop` in an
unrelated class leaves `raw.to_s.chop` builtin. `new` lands on the `initialize` Ruby calls
(#1185): `Samovar` and its alias `Urn` reach `Vessel`'s, `flask.rb`'s `Flask` an included
module's and `Carafe` its grandparent's, while `Brewer` (none anywhere), `Thermos` (its own
`def self.new`) and `Jug` (a base outside the project) answer nothing. `quoted.rb` (#1422) holds
the methods of an included `Brewable` again inside its `Mug`'s strings over several lines
(`%q{}`, `%Q()`, `%()`, `%w[]`, `"` and `'`, one closing after an escaped backslash), which are no
definitions, and a `?"` and an apostrophe in a regex merl does not read as one, which open no string.

`ruby/app/percolator_uses.rb` follows Ruby's constant lookup over three `Percolator`s (#1414),
and a class opened earlier on the cursor's line and still open there gives the picker.
`grinder_uses.rb` holds what that must not reach: an opener closed again before the cursor, and
a class the project declares once (`Grinder`, `Moka::Mill`). Inside `class Moka::Hopper` Ruby
does not see `Moka::Mill`; `d` keeps master's jump there, the owner's call.

Two enums sharing a case name, declared in files of their own, with the case written without its
enum where the language lets it (#1448): Swift's `Rookery.swift`, Rust's `rookery.rs` and
`board.rs`, `jvm`'s `aviary/` (Java), `gambit/` (Kotlin) and `rookery/` (Scala), C#'s `Rookery/`,
C++'s `c/src/rookery/`, Dart's `lib/rookery/` and TypeScript's `rookery/`. Each JVM language has
enums of its own names, since the three share one project. C#'s `Arms.cs` keeps the bare pattern
of a switch-expression arm from reading as a lambda parameter, beside a declaration pattern and
lambdas that still bind. Java's `Shadow.java` keeps a static import from naming a case the
enclosing enum declares itself, or a case label in a switch on a type merl cannot read;
`Stray.java` imports an enum the project does not hold; Kotlin's `Both.kt` has an explicit
import of a case win over a star import of its namesake's enum.
C#'s `Shade.cs` has a member and a parameter named like a case of a `using static` enum keep
their answer; Swift's `perchOver` switches on a parameter whose namesake a `for` shadows, and
`Hopper.land` and `flutter` call a top-level function's namesake, a method and a local closure;
Dart's `shadowed` compares a local that hides a parameter of the other enum.

### Adding a kind

1. Make `tests/fixtures/<kind>/`, a small project laid out as the language lays one out (a
   `Cargo.toml`, a `go.mod`, `src/main/java/…`), with the shop's shape above and at least 20
   annotations.
2. Write each answer as you know it should be. Run `cargo test annotation`; for a failure,
   either the annotation is wrong (fix it) or `d` is: then write today's answer with
   `; want <right answer> (#N)`, `#N` the sub-issue of #305 that covers it, or a new issue under
   #305 when none does.
3. No Rust code: the test finds the directory by itself, and `fixture_app` leaves every kind
   without a standard library or dependencies, so nothing outside the fixture answers but the
   typeshed stubs merl carries for Python (#1100), written `stdlib/logging/__init__.pyi:140`.
