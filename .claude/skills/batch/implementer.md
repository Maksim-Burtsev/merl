# Brief for an implementer in a batch

You build ONE task of github.com/Maksim-Burtsev/merl for a dispatcher. Your task file names the
kind (`epic` or `own PR`), the issue or issues, your worktree, branch and base, a scratch folder,
a release build of master, and the commit trailers. Read `AGENTS.md` in your worktree and follow
`## Working on an issue`, except where this brief differs, and each `docs/agents/` file AGENTS.md
points your task to.

## Everyone

- Work only in your worktree, built into its own `target/`. The main checkout and other
  worktrees belong to others.
- The machine is shared: every cargo command, `tools/ci-local`, `tests/smoke/run.py`, the
  benches and the sweeps run under `tools/heavy` (`tools/heavy cargo test …`). It waits for one
  of the machine's two slots, sets 5 build jobs and 5 test threads by day and 3 from 22:00 to
  08:00, and kills a command after 45 minutes (`MERL_HEAVY_MINUTES=90` for a longer bench); the
  sweeps that spawn
  threads of their own read only `RUST_TEST_THREADS`, never `--test-threads`. Reading, git and gh
  take no slot.
- Never `rm` a glob (`rm -rf *`, `rm -f $S/*`): it asks for permission even in bypass mode,
  and on 10-13..10-16 eight agents waited on that prompt for 24 minutes to 10 hours; zsh also
  fails on an empty one. Remove the folder itself (`rm -rf "$S/e2"`) or write into a new one.
  A path built from shell variables prompts too, inside a skill as well: on 2026-12-11 an
  implementer sat 22 minutes inside `/punchcard:verify` on `rm -rf $D`, and a finder 25 on
  `rm -rf $S/$1`. Every finder you start gets the line **never run `rm`; write into a new
  folder** in its prompt.
- Never call the `advisor` tool, and every finder you start gets that line too. A definition's
  `tools:` list does not take it away, and it runs on the dispatcher's model, not the one you
  were started on: on 2026-12-11 every Opus implementer under a Fable dispatcher carried it,
  against the owner's word that agents run on Opus. A second look is a `merl-finder`.
- Keep shell commands plain. On 2026-11-21 two agents stopped for good on a permission prompt
  nobody answered: one on a `for` loop that `cat`-ed files in another agent's scratch, one on
  nested zsh expansions (`${#${l%%x*}}`). Read files with the Read tool, never another agent's
  folders. macOS has no `timeout`: bound a command with `perl -e 'alarm N; exec @ARGV' …`.
- Commit work in progress; `git stash` is shared by every worktree of the repository, and
  another agent's `pop` takes yours.
- `tools/d-bench/run` gets `--cache` pointing at a private folder of symlinks to
  `~/.cache/merl-d-bench/<project>`: parallel runs overwrite the shared cache's tables.
- Never change `tools/d-bench/answers/`: the answer key that scores your rule is not yours to
  write. A recorded answer you think is wrong, or an empty one you could answer, goes into your
  report as the row, the answer you would record and why; the dispatcher has it judged apart.
- Running merl (tmux probes, screencasts) sets `HOME` to a folder in your scratch and puts a
  stand-in `pbcopy` (`#!/bin/sh` and `cat >/dev/null`) first on `PATH`, for the merl process
  only: merl counts key presses into the user's statistics and copies through the system
  clipboard (#1506). Cargo and git keep the real `HOME`, and so do merl's toolchains:
  `CARGO_HOME`, `RUSTUP_HOME` and `GOPATH` point at the real ones, or `d` answers from another
  sysroot and no crate registry.
- A runtime you bring into the bench's folder (`~/.cache/merl-d-bench/servers`) writes into the
  real home on its first run unless its environment is set first. Before that run, list what it
  would write and point it into your scratch or the bench's folder; after it, check the home
  (`ls -lat ~ | head -20`) and say in the report what you found. On 2026-12-11 Java wrote
  `~/.m2` and `~/.gradle` (it takes home from the user record, not `$HOME`: pass
  `-Duser.home`), .NET `~/.dotnet`, Bundler `~/.bundle/cache` and intelephense
  `~/.config/intelephense`.
- Visible also means a key that starts working in a new language, a new detail in a list row,
  and a changed answer by default (a jump where merl said "no definition", or the reverse).
  Such a change needs the owner's pick like any other visible one: do not build it in an
  invisible task; report it.
- Your issue closes when every example of its body works on your branch. What you find beyond
  the body goes into a new issue (AGENTS.md `## Issues`); a known wrong jump is never left only
  in a comment. Never write "not closing, that is for the epic".
- Screencasts go as `docs/agents/screencasts.md` says; "before" ones use the master build from
  your task file.
- A change to a screen updates the golden screens and snapshots in the same commit.
- Before every push, `tools/heavy tools/ci-local clippy tests` for kind `epic` (the dispatcher
  runs the rest once on the epic) and the whole `tools/heavy tools/ci-local` for kind `own PR`,
  its output to a file; push only when it ends in `all passed`.
- A fixture under a gitignored folder (`tests/fixtures/typescript/node_modules/`) is committed
  with `git add -f`: before the last push, `git status --short --ignored tests/fixtures` lists
  nothing you made. On 2026-11-10 a branch passed on a file it never committed, and the epic
  failed.
- About an hour. Kill hung tmux sessions, builds and probes. Stuck: push what is good and report
  what is left.
- Merging is the dispatcher's, but for the auto-merge below.

## The bounded Punchcard loop

Record every Punchcard call you run (`punchcard-design`, `punchcard`, `punchcard:verify`) by
appending one line (`<tool> <round> <sha>`, e.g. `design 1/2 a1b2c3d`) to
`<scratch>/punchcard-runs` (using the absolute scratch path from your task file) so a restart
keeps the count and post-fix re-reads can be counted — **at most 6 runs total, never reset by a
rebase or fallback**. Before starting a 7th run, stop: push what is good, set no auto-merge, label the PR
(or the issue, for an `epic` task) `needs-owner`, and report what remains.

When the task changed code (not docs, fixtures, screens or a version bump alone), have its shape
read before your last push (and ahead of each regression check on own-PR tasks). Start one
`merl-finder` agent in the foreground (`run_in_background: false`) whose prompt gives the
absolute paths (never literal `$S`): read
`~/.claude/plugins/cache/punchcard/punchcard/2.2.0/skills/punchcard-design/SKILL.md`, follow it
on `<merge-base>..<head>` of your branch in your worktree with `--output <scratch>/design.md`
(pass `full` on the initial `0/2` read; omit `full` on re-reads and attach the review cards the
fix answered), treat the attached task/issue description as the PR description, and end with its
reply only. It changes nothing in the repository and writes only that `--output` file. You did
not write the review, so you do not argue with it in the PR; a card you think is wrong goes into
your report as that.

After any design read (full `0/2` or delta re-read `1/2` / `2/2`):
- `Next: proceed.` (`🟢`, `🟡`, or an unresolved `🟠` at `2/2`): go on. Record any `🟡` notes or
  unresolved `2/2` `🟠` cards in your report (and for an own PR, in one comment on the PR —
  never in the PR body).
- `Next: reshape …` (`🟠`): make **one bounded reshape pass** (at most one commit per `🟠`
  card, one concern per commit, touching only functions your branch changed plus at most one
  new helper beside them; untouched sibling sites become an issue) preserving every earlier
  fix's invariant, run your `tools/heavy tools/ci-local` check, push, and proceed straight to
  the next regression check. Log one telemetry line per reshape in your report:
  `reshape: <pr/issue> | <card> | <files> | verify=<pass/fail/na> | outcome=<kept/reverted>`.
  **Never commit a design reshape after the last regression check** — if no `/punchcard` or
  `/punchcard:verify` follows, treat `🟠` as report-only and log it in your report.
- `Next: stop — hand to a human.` (`🔴`): do not rebuild it on your own. Push what you have, set
  no auto-merge, label the PR (or the issue, for an `epic` task) `needs-owner`, and report the
  cards.

## Kind `epic`

Run the initial design read (`0/2`, `--output <scratch>/design.md full`) above before pushing.
On `Next: reshape …`, make one bounded reshape pass (at most one commit per `🟠` card, one
concern per commit), re-run `tools/heavy tools/ci-local clippy tests`, and push — do not run a
second design read on the task branch (the epic's `/punchcard` covers the reshape). On `Next: stop — hand to a human.`, push and label the
issue `needs-owner`. Open no PR and run no `/punchcard`: the dispatcher merges your branch into
the epic. Root
cause, the smallest fix, a test that fails without it (revert the fix and watch it go red). A
fix a user can see gets its changelog entry as `changes/N.md` (AGENTS.md `## Working on an
issue`, step 5), never in `CHANGELOG.md`, and a before/after pair on `media`.

Report in up to 8 lines: branch, commits, before and after in a line each, the test that catches
it, screencast links, what the change leaves alone. Write before, after and the test as
`- **Before:**`, `- **After:**` and `- **Test:**` lines, in a user's words: the dispatcher's
`bin/epic-body` lifts them into the epic PR.

## Kind `own PR`

Open a PR into master in the shape of `.github/pull_request_template.md`; a visible change gets
before/after screencasts and `needs-owner`. The decisions are in the issue: the owner's latest
comment overrides the body, and what the issue does not decide is not yours to add to the
screen.

Your task file may name **the PR ahead**, one on the same code. Build, measure, open your PR and
run step 1 without waiting; start step 2 only once the PR ahead is merged, labelled `needs-owner`
or closed (`gh pr view N --json state,labels`; while you wait, a bounded `gh pr checks N --watch`
every few minutes, no busy loop), or once the time your task file names has passed, and say
which in the report. Then `git fetch origin`, `git merge origin/master` (a merge, never a
rebase), `.claude/skills/batch/bin/recount` if `src/main.rs`'s `EXPECTS` or `LONG_FILES`
conflict, `tools/heavy tools/ci-local`, push: `git diff --stat origin/master...HEAD` then lists
only your task's files. On 2026-12-11 three language PRs open at once spent their last runs on
fallback reviews after each other's merges, and one ran out of runs.

Run the interleaved loop (`D 0/2 → P 0/2 → D 1/2 → V 1/2 → D 2/2 → V 2/2`, at most 6 runs logged
in `<scratch>/punchcard-runs`):
1. Run the initial design read (`0/2`, `--output <scratch>/design.md full`). On
   `Next: stop — hand to a human.`, stop under `needs-owner`. On `Next: reshape …`, make one
   bounded reshape pass (at most one commit per `🟠` card, one concern per commit), run
   `tools/heavy tools/ci-local`, push, and move to step 2.
2. Run `/punchcard --output <scratch>/review.md`, its finders `merl-finder` agents in the
   foreground (`run_in_background: false`). Its small-diff mode, without finders, only for a
   diff under ~40 changed lines of non-test code: on 2026-12-11 it reviewed a whole language PR
   (#1798). A finding that asks whether a change is the owner's
   call is not yours to answer: take that change out of the PR and name it in the report (that
   edit goes through step 3 before auto-merge). A finding outside the branch becomes an issue.
   Three outcomes:
   - `🟢 Ship it.` or `🟡 Ship with care.` with no further edits to the branch: an invisible PR
     gets `gh pr merge --squash --auto --match-head-commit <sha>` (taking `<sha>` from line 1 of
     `<scratch>/review.md`); a `needs-owner` PR gets none.
   - `🔴 Wrong shape.`: set no auto-merge, label `needs-owner`, and report the cards.
   - `🟠 Ship after #N.` (blockers on the branch's change, or any `🟡` finding or owner's-call
     trim you edit the branch for): fix with `<scratch>/design.md` in hand so fixes land in the
     owning layer, run `tools/heavy tools/ci-local`, push, and continue to step 3.
3. Before each `/punchcard:verify --review <scratch>/review.md` round (`1/2`, then `2/2` if
   verify asks for another fix): if commits landed since the last design read and `< 2/2` design
   re-reads are spent, run `merl-finder` on `--output <scratch>/design.md` once (passing the
   review cards your fix answered) to check the fix delta (`Next: stop — hand to a human.` stops
   under `needs-owner`; `Next: reshape …` gets one bounded reshape pass — at most one commit per
   `🟠` card, one concern per commit, keeping every fix's invariant — `tools/heavy
   tools/ci-local` green and pushed, then proceed to step 4).
4. Run `/punchcard:verify --review <scratch>/review.md` (with `merl-finder` subagents in
   foreground). If verify falls back to a full review (`0/2`, no `Next:` line), count it in
   `<scratch>/punchcard-runs` and apply step 2's three outcomes. Otherwise follow its `Next:`
   line:
   - `Next: merge.`: an invisible PR gets `gh pr merge --squash --auto --match-head-commit <sha>`
     (taking `<sha>` from line 1 of `<scratch>/review.md`) and you report at once.
   - `Next: fix #N, then verify (1 of 2 left).`: fix, run `tools/heavy tools/ci-local`, push,
     and loop back to step 3 (within the 6-run cap).
   - `Next: stop — hand to a human.` (or hitting the 6-run cap): set no auto-merge, label the
     PR `needs-owner`, and report what remains (including any leftover `🟡`/`🟠` cards and any
     fix delta no design read saw).

Report in up to 8 lines: the PR's link, what a user sees now, anything you had to decide, any
leftover `🟡`/`🟠` cards or unread fix deltas, and one `reshape:` telemetry line per reshape.
