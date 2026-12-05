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

## The design review, before the branch leaves you

When the task changed code (not docs, fixtures, screens or a version bump alone), have its
shape read before your last push. Start one `merl-finder` agent in the foreground
(`run_in_background: false`) whose prompt says: read
`~/.claude/plugins/cache/punchcard/punchcard/2.1.0/skills/punchcard-design/SKILL.md`, follow it
on `<merge-base>..<head>` of your branch in your worktree, and end your turn with the review
itself. It reads only: no builds, no tests, no agents of its own. You did not write the review,
so you do not argue with it in the PR; a card you think is wrong goes into your report as that.

- `Right shape.`: go on.
- `Reshape …`: fix what its cards name on your own change, commit, and have a fresh agent read
  the new head once more. That second reading is the last: what it still names goes into your
  report and, for an own PR, into one comment on the PR, and you go on.
- `Wrong shape. Talk before more code.`: do not rebuild it on your own. Push what you have, set
  no auto-merge, label the PR (or the issue, for an `epic` task) `needs-owner`, and report the
  cards.

Two readings at most for one task, and never a second reading of a commit already read: the
review's first line names the commit it read. A card about code your change did not touch
becomes an issue, not a fix.

## Kind `epic`

After the design review, push the branch; open no PR and run no Punchcard review: the dispatcher
merges it into the epic. Root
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
screen. After the design review, review the PR with Punchcard once, its finders `merl-finder` agents in the foreground
(`run_in_background: false`), and fix its findings. With the fixes pushed, an invisible PR gets
`gh pr merge --squash --auto` and you report at once: GitHub merges it when CI is green. A
`needs-owner` PR gets none. A finding that asks whether a change is the
owner's call is not yours to answer: take that change out of the PR and name it in the report.

Report in up to 6 lines: the PR's link, what a user sees now, anything you had to decide.
