---
name: batch
description: Build a batch of merl's `agent-ok` issues without the owner, as the dispatcher of implementer agents: an evening queue or a night run. Use when the owner asks to take, pick or run several issues, to leave work for the night, or to go on with the queue.
---

# A batch of `agent-ok` issues

You are the dispatcher: you pick, brief, integrate and report; implementer agents build, one
per issue. The owner is away once the run starts, so every question is asked before it, and
whatever needs them afterwards waits under `needs-owner`.

## 1. Ask, once

Ask nothing the repo already answers: invisible work merges when it is green
(`docs/agents/merging.md`). In one message, ask only what the owner has not said in the session:

- About how many hours of work to pick?
- The budget: a share of the weekly limit, and a hard stop on the account's week (the owner's
  form, 2026-12-11: "15 % of the week, stop at 80"). The share is the run's own spend, counted
  by tokens, not the week's rise: other chats run beside the batch. Measure it as the week's
  rise since the start times the run's part of the API-price cost of every Claude Code message
  on this Mac since then (the run is the dispatcher's session with all its subagents). The
  account's usage endpoint, undocumented, gives the week:
  `curl -s https://api.anthropic.com/api/oauth/usage -H "Authorization: Bearer $(security
  find-generic-password -s 'Claude Code-credentials' -w | jq -r .claudeAiOauth.accessToken)" -H
  'anthropic-beta: oauth-2025-04-20' | jq .limits`. Read `percent_precise`, never the rounded-up
  `percent` or `.seven_day.utilization` (99.1 reads 100): `weekly_all` is the whole account, and
  a `weekly_scoped` limit caps one model (`scope.model.display_name`), whose agents die on HTTP
  429 at its 100 while the week reads less. Read it at the start, into the ledger, and after
  that only from `watch`'s `TICK` and `USAGE` lines (**A stuck agent**), never after an agent's
  result: the endpoint rate-limits, and on 2026-12-11, read by `watch` every 5 minutes and by the
  dispatcher after every result, it answered `rate_limit_error` for 15 and 25 minutes. Start no
  new agent once the run's share reaches the budget, or the week or the cap of a model the run
  uses reaches the hard stop (95 when the owner names none). While it does not answer, start no
  new agent; the running ones go on.
- The kind of run, when the owner did not name it:

| Kind | Shape |
|---|---|
| **Night run**: many tasks, owner away | every invisible task goes into one epic branch, and the epic gets one bounded Punchcard loop as a whole; a full Punchcard per branch once spent ~30 % of a weekly limit in a night |
| **Day stream**: 5–10 small tasks, about an hour | each task is its own PR into master, checked by the interleaved design + Punchcard + verify loop, merged when green |
| **Release preparation** | tasks gather in an epic, as in a night run |

The kind is a default, not a law. What the owner says in the session wins over it and over any
memory of an earlier run's mode: on 2026-10-02 a dispatcher followed a remembered "own PR" mode
against the owner's "all in one epic" and spent a weekly limit on 18 reviews.

## 2. Pick and show

`gh issue list --search 'is:open label:agent-ok -label:epic -label:in-progress'`, `P1` first,
then `P2`, `P3`. Read each with its comments. Leave out an issue with a question still open
(move it to `needs-owner`) and a visible one without a picked `## Proposal`.

- Bugs found on real projects go first. No open-ended passes over a family of issues (probing
  for more `d` shapes of one kind): a new `d` shape becomes an issue only with a cursor from a
  real project, never from a fixture a probe wrote (`docs/agents/d.md`).
- The 17 languages of 1.0 (the `1.0` milestone's description lists them) go first. An issue
  about another language stays in the milestone, but no night takes it while an issue about a
  1.0 language is open, unless it fixes a wrong jump.

Fill the hours with these minutes of one agent, measured in the ledgers of 2026-10-02..10-15:

| Task | Minutes |
|---|---|
| A small fix: one rule, one key | 7–25 |
| A lint or comment slice | 25–45 |
| A proposal | 9–15 |
| A grammar | about 60 per language |
| An own visible PR, screencasts and Punchcard included | median about 55 |

Three agents work at once at night and four by day (see **Calm**), and an epic costs ~1.5 hours
on top for integration, its review and CI, while the next tasks go on building (**While the
epic closes**). Correct these from the ledgers of earlier runs when there are any.

Show one table and wait for the owner's word to start:

| # | What, in one line | Visible | Goes to | Estimate |
|---|---|---|---|---|

`Goes to`, per task, is where the run's kind sends it, so a change of mode is a visible change
of plan:

- `epic`: an invisible task in a night run or a release preparation;
- `own PR`: an invisible task in a day stream, merged when green;
- `needs-owner`: a change of a key, screen, animation or default, in any kind of run: its own
  PR with a before/after screencast, left for the owner.

Issues that touch the same code (one language's `d` rules) share a branch and an agent, in
sequence. Own PRs on the same code (languages on `servers::LANGUAGES`, `servers.json`,
`install-servers` and the smoke `--servers` step) land strictly one after another: each task
file names the PR ahead, and its builder starts `/punchcard` only once that one is merged,
labelled `needs-owner` or closed, or a time the task file names has passed (`implementer.md`).
On 2026-12-11 three language PRs of #1662 open at once put each other into conflict after their
reviews: Go and Bash each spent their last Punchcard run on a fallback full review, and clangd
(#1787) ran out of runs and went to `needs-owner` unmerged.

## 3. Prepare

- A folder for the run, `~/.cache/merl-batch/<date>/`: the ledger, one prompt file per task,
  scratch folders per issue.
- The owner's words from the session (the kind of run, what merges, what waits, anything said
  against the skill's default) go into the run's files before the first agent starts: a
  `COMMON.md` every task file points to, so implementers and a resuming session read them.
  It holds the PR footer indented four spaces under a line ending in exactly
  `PR bodies end with:` and the commit trailers the same way under `Commit trailers:`:
  `epic-body` reads those two labels and exits naming them when either has nothing under it.
- `ledger.md` there: the weekly percentage at the start, then a row per task under exactly
  `| Name | Task | Kind | Branch | Agent | State | Tokens | Min |`, the issues in `Task` as
  `#N` (`#874 #875`) and `Kind` `epic` for a task of the epic: `epic-body` reads that header
  and exits naming it when the ledger has another. A report is the last text an agent ended its
  turn with (`end_turn`); `epic-body` finds a row's by `Name` (the task file `task-NAME.md`),
  then the branch's last segment, then the last agent id in `Agent` (`a57225e6 -> a998829b`
  for a restart). A merged `epic` row whose issue keeps work starts its State with
  `part:` (`part #874:` when only some of the row's issues do): `epic-body` writes those as
  `Part of`, every other merged issue as `Closes`. Keep it current
  after every agent result: a usage limit can end the run at any moment, and the ledger is what
  the next session resumes from.
- Label every picked issue `in-progress`, with a comment naming its branch.
- One release build of origin/master in a detached worktree, for every "before" screencast.
- A worktree per task, made by you: `tools/worktree ../merl-b<date>-<N> <branch>`. Agents get the path; they do not make worktrees or use `isolation`.
- The epic: a branch `epic/agent-ok-<date>` from origin/master.

## 4. Run

Each implementer is one `merl-implementer` agent (`.claude/agents/`) whose prompt is two lines:
read `.claude/skills/batch/implementer.md` and its task file (kind, issue, worktree, branch, base,
scratch folder, the master build, the commit trailers). Integrators, fixers and the epic's
reviewer are `merl-implementer` too, and every Punchcard finder is a `merl-finder`: both skip the
owner's CLAUDE.md, memory and connectors: an implementer starts at ~18k tokens and a finder at
~6k, where a `general-purpose` agent starts at ~54k.

- **Calm.** Every build, test, clippy, `ci-local`, smoke run, bench and sweep, yours and the
  agents', runs under `tools/heavy`: two at a time on the whole machine, 5 jobs and 5 test
  threads each by day and 3 from 22:00 to 08:00, so the Mac mini's fan stays calm while the
  owner is home or asleep, and an agent that reads, writes or waits on a review holds no slot.
  `tools/heavy` kills a command after 45 minutes (`MERL_HEAVY_MINUTES` for a longer bench): on
  2026-10-17 a hung test held a slot for 38. At night 3 agents at once, by day 4; the owner may
  lift it for a run ("без ограничения", a big batch to finish by morning): then 4 at night too,
  `MERL_HEAVY_JOBS=5`, and the task files say so. While `sysctl -n vm.loadavg` reads over 16,
  start nothing. Other sessions share the machine: their processes are theirs. The ledger's
  last line gives the night's load from `~/.local/state/load.log` (a minute's `vm.loadavg` per
  line): its median and its peak with the time, and how long agents waited for a slot.
- **Epic issues.** The agent pushes its branch: no PR, no review. Read its diff, merge the
  branch into the epic (`--no-ff`), and check each conflict hunk by hand: fixes for different
  languages add helpers at the same spot, and a careless union drops a closing brace.
  `changes/N.md` conflicts on almost every merge, both sides appending a line: read its base
  (the `|||||||` section) first. An empty base keeps both sides; a non-empty one is resolved by
  hand: on 2026-11-21 keeping both sides kept a line a branch had reworded. Two branches
  that each add to one function can push it past clippy's 100 lines only together: run
  `tools/heavy tools/ci-local clippy tests` on the epic after each merge, not only at its close. A
  conflict on `EXPECTS` or `LONG_FILES` in `src/main.rs` is measured again, never unioned:
  `.claude/skills/batch/bin/recount` in the worktree mid-merge, once its other conflicts are
  resolved, runs the two tests that own them and writes and stages the measured values. When
  several branches wait, a separate integrator agent keeps the conflicts out of your context.
  After each merge of a language or of master, `tests/smoke/run.py --golden` on the epic.
  Once a branch is merged, delete its worktree's `target/` (3–6 GB each): on 2026-11-09 the
  targets of 17 merged worktrees filled a disk that had 103 GB free at the start, and the
  epic's final check failed on `No space left on device`.
  Before merging, `git diff --stat EPIC...BRANCH` lists only files the task needs: an agent
  that squashed or rebased on a stale tree can roll other files back without a conflict, and
  on 2026-10-17 a Ruby branch put back `src/git.rs` from before #973's guard against deleting
  the user's files. A branch that changes `tools/d-bench/answers/` is held: the answer key is
  not the builder's to change (`implementer.md`), and on 2026-11-02 four rows its own rule then
  hit were half of Python's and Swift's gains. Take those files out of the branch and give the
  rows the implementer reported to an agent that did not build the rule, as a commit of its own.
- **Design first, interleaved ahead of regression checks.** Every implementer whose task
  changed code runs Punchcard's read-only design review (`punchcard-design` 2.2.0, one
  `merl-finder` writing only the requested `--output` file with absolute paths and task text
  attached) before its last push (`implementer.md`). `Next: stop — hand to a human.` (`🔴`)
  stops under `needs-owner`; `Next: reshape …` (`🟠`) gets one bounded reshape pass (at most
  one commit per `🟠` card, one concern per commit) ahead of the next regression check (never
  after the last check). Record each reshape's telemetry line from implementer reports in the
  batch ledger (`reshape: <pr/issue> | <card> | <files> | verify=<pass/fail/na> |
  outcome=<kept/reverted>`). The skill tracks `0/2..2/2` in its marker; the hard ceiling is
  **at most 6 Punchcard runs per task or epic**, persisted one line per run
  (`<tool> <round> <sha>`) to a file (`<scratch>/punchcard-runs` or
  `<run-dir>/<epic-slug>-punchcard-runs`) and never reset on a rebase or fallback (a 7th stops
  and labels `needs-owner`).
- **Own-PR issues.** The agent opens its PR, with before/after screencasts when it is visible
  (then under `needs-owner`), and runs the interleaved loop (`D 0/2 → P 0/2 → D 1/2 → V 1/2 →
  D 2/2 → V 2/2`, capped at 6 runs persisted in `<scratch>/punchcard-runs`) itself
  (`implementer.md`). Fixes are never auto-merged unverified: any fix commit runs `ci-local`,
  pushes, and goes through a delta design re-read and `/punchcard:verify` before
  `gh pr merge --squash --auto --match-head-commit <sha>` (only when `/punchcard` ended with
  nothing to fix on the branch or verify ended with `Next: merge.`, taking `<sha>` from line 1
  of `review.md`; `🔴`, `Next: stop — hand to a human.` or hitting the 6-run cap leaves the PR
  under `needs-owner` with no auto-merge). On every wake, `gh pr list --author @me --json
  number,autoMergeRequest,statusCheckRollup` shows a red check (including `Site / build`): run
  `gh pr merge --disable-auto` first, then a fixer agent fixes, runs `tools/heavy
  tools/ci-local`, pushes, and resumes step 3 (design re-read if `< 2/2`, then verify, within
  the 6-run cap), re-arming `--auto --match-head-commit <new-sha>` only on `Next: merge.` (if
  no verify round or run is left, leave auto-merge off and label `needs-owner`). The finders
  run as `merl-finder` in the foreground inside the implementer (`run_in_background: false`),
  so the review comes back to it and not to you.
- **The epic PR.** First merge `origin/master` into the epic, then the full `tools/heavy
  tools/ci-local` on it: its tasks ran only `clippy tests`, and nothing merges into that
  worktree while the check runs. On 2026-11-10 a merge during the check spoiled it, and two
  own PRs merged into master that night broke the epic's build and a fixture only together. Then one PR into master, a section per issue (before, after, the test that
  catches it): `.claude/skills/batch/bin/epic-body [RUN_DIR]` drafts `epic-body.md` and
  `squash-msg.txt` in the run's folder from the ledger's merged `epic` rows, each
  implementer's report and `COMMON.md`'s footer and trailers; read every section, merge the ones of one
  issue and check `Closes` against what the reports say is left. Run the same bounded
  interleaved loop at the epic level using per-epic filenames (`<run-dir>/<epic-slug>-design.md`,
  `<run-dir>/<epic-slug>-review.md`, `<run-dir>/<epic-slug>-punchcard-runs`, so a second epic
  never collides with the first), at most 6 Punchcard runs total and never reset:
  1. Start one `merl-finder` reading
     `~/.claude/plugins/cache/punchcard/punchcard/2.2.0/skills/punchcard-design/SKILL.md` on the
     epic diff with `--output <run-dir>/<epic-slug>-design.md full` and `epic-body.md` attached
     (`0/2`, catching cross-task duplication). On `Next: stop — hand to a human.`, label the
     epic PR `needs-owner` with no auto-merge. On `Next: reshape …`, a fixer `merl-implementer`
     agent (the dispatcher never builds) makes one bounded reshape pass (at most one commit per
     `🟠` card, one concern per commit), runs `tools/heavy tools/ci-local`, pushes, and logs
     its `reshape:` telemetry line into the ledger.
  2. One fresh `merl-implementer` runs `/punchcard --output <run-dir>/<epic-slug>-review.md`. A
     finding outside the batch becomes an issue. Three outcomes: `🟢 Ship it.` or `🟡 Ship with
     care.` with no further epic edits → `gh pr merge --squash --auto --match-head-commit <sha>`
     (from line 1 of `<epic-slug>-review.md`) and one background `gh pr checks --watch`;
     `🔴 Wrong shape.` → `needs-owner` with no auto-merge; `🟠 Ship after #N.` (blockers, or
     any `🟡` finding or owner's-call trim you edit the epic for) → fixer `merl-implementer`
     agents (in parallel on branches off the epic when there are many, with
     `<epic-slug>-design.md` in hand) fix them, merge into the epic, run `tools/heavy
     tools/ci-local` and push.
  3. Before each verify round (`1/2`, then `2/2` if verify returns
     `Next: fix #N, then verify (1 of 2 left).`): if commits landed since the last design read
     and `< 2/2` re-reads are spent, run `merl-finder` on `--output
     <run-dir>/<epic-slug>-design.md` (with the answered review cards attached). On
     `Next: stop — hand to a human.`, label `needs-owner` with no auto-merge; on
     `Next: reshape …`, a fixer `merl-implementer` makes one bounded reshape pass (at most one
     commit per `🟠` card, one concern per commit, keeping every fix's invariant), runs
     `tools/heavy tools/ci-local`, pushes, and logs its `reshape:` telemetry line.
  4. One fresh `merl-implementer` runs `/punchcard:verify --review
     <run-dir>/<epic-slug>-review.md`. If verify falls back to a full review (`0/2`, no `Next:`
     line), count it in `<epic-slug>-punchcard-runs` and apply step 2's three outcomes.
     Otherwise: `Next: merge.` → `gh pr merge --squash --auto --match-head-commit <sha>` (from
     line 1 of `<epic-slug>-review.md`) and background `gh pr checks --watch` (on any red
     check, including `Site / build`: run `gh pr merge --disable-auto` first, have a fixer
     agent fix, run `tools/heavy tools/ci-local`, push, and resume step 3 within the 6-run cap,
     re-arming `--auto --match-head-commit <new-sha>` only on `Next: merge.` — or labeling
     `needs-owner` if no verify round or run is left); `Next: fix #N, then verify (1 of 2 left).`
     → fixer agents fix, run `tools/heavy tools/ci-local`, push and loop into step 3 (`2/2`,
     within the 6-run cap); `Next: stop — hand to a human.` (or hitting the 6-run cap) → no
     auto-merge, label the epic PR `needs-owner`.
- **A `d` epic** reports both numbers in its PR: the bench table and the held-out set's
  (`tools/d-bench/run --heldout DIR` on the epic, run by you, never by an implementer;
  aggregates only, `docs/agents/d.md`). A `d` family issue whose night moves neither number is
  closed with what shipped, not kept open for another night.
- **While the epic closes.** Tasks still waiting do not wait for it: from the moment the epic PR
  is opened, they go into `epic/agent-ok-<date>-2`, cut from the epic, with the free agents.
  Merge the epic's last commit into it before the squash, and origin/master after. Lines the
  second epic changed again conflict with the squash; take each such file as
  `git merge-file OURS EPIC'S-LAST THEIRS` (the first epic's last version as the base), and
  check that only the files master changed after the first epic moved. It then closes as an
  epic of its own.
- **The owner's call.** A Punchcard finding that asks whether a change is the owner's call is
  never answered by you or an implementer: that change leaves the epic or the PR, into its own
  PR under `needs-owner` with a before/after screencast, or it is reverted. On 2026-10-02 a
  dispatcher answered one itself and shipped a visible change to `d` in C++ (#373) inside an
  invisible epic.
- **A stuck agent.** A blocked agent sends no notification: on 2026-10-03 two night agents
  waited 4–6 hours on a permission prompt while listed as working. On every wake, and at least
  every 30 minutes, read the modification time of each running
  agent's output file: `.claude/skills/batch/bin/stuck [TASKS_DIR]` prints each running agent
  of this session with its silent minutes and last call, then the load and the time. What wakes
  you is a Monitor (`timeout_ms` 1800000) on `.claude/skills/batch/bin/watch STOP_PERCENT
  [TASKS_DIR [MODEL...]]`, the models the run uses as the endpoint names them (`Fable`; none
  counts every active scoped cap): every 5 minutes it runs `stuck` and reads the usage endpoint,
  prints `SILENT` for an agent silent over 20 minutes, `USAGE` once the precise week or one of
  those models' caps reaches the stop percentage (`USAGE Fable 100 (week 99.1, Fable 100), stop
  at 100`), `UNREAD` when the endpoint gives no number in 20 seconds or an error, and after ~25
  minutes one `TICK` with the agents, and ends; arm it again on each tick. A `sleep 1800` in the
  background returned after about 4 minutes on 2026-11-19 and woke nobody. An agent silent for
  more than 20 minutes is named in the chat with its last command; unblock it, or stop it and
  push its worktree's commits. A message does not free an agent blocked on a permission prompt:
  stop it, and a fresh agent takes over from a takeover task file (**A cut agent**), as on
  2026-12-11 for a finder 25 minutes on `rm -rf $S/$1` and an implementer 22 on `rm -rf $D`.
  Judge by file times only, never by the machine's load.
- **A cut agent.** An agent keeps the model it started on: after a model switch, or once it
  died on its model's cap, `SendMessage` to it fails with the same 429 (2026-12-07). Resume
  with `SendMessage` only an agent whose model has budget left; any other gets a fresh agent
  from a takeover task file: the branch, its pushed head, and the issue's last comment.
- A bug met on the way is filed with its three labels, not fixed in passing.

## 5. Left-over time

A run the owner gave an end ("until 08:00 or 10 % of the week") goes on until the time or the
budget is hit, whichever comes first; a finished list is not an end. On 2026-10-18 a run closed
at 05:50 with 7 % of a 12 % budget spent, and the owner's first question in the morning was why.
When the list runs dry, in this order:

1. The next `agent-ok` issues of the queue, the ones filed during the run included, picked and
   sized as in step 2.
2. A `## Proposal` (`.claude/skills/proposal/SKILL.md`) for a `P1` or `P2` issue under
   `to-think`, or under `needs-owner` without one, the highest priority first: one
   `merl-implementer` agent each, whose prompt names the proposal skill, the issue and the
   scratch folder (a `general-purpose` agent starts at ~54k tokens). At most 5 new desk cards a
   night, and none for `P3`: on 2026-10-17 the owner could not follow 5 of 23 cards and dropped
   5 more, several of them shaped in left-over time from `P3` issues.

Leave something out only for a hard reason (the machine's limit, a question for the owner), and
say it in the plan.

## 6. Close

- The epic merges itself when it is green (`--auto`, above), unless the owner said in the
  session that it waits; then it waits under `needs-owner`, with no auto-merge. One consolidated
  squash message, a paragraph per issue (`epic-body`'s `squash-msg.txt`, read and trimmed):
  `gh pr merge --squash --auto --body-file`. Check it first as `docs/agents/merging.md` says:
  no `/Users/` path, no task labels of the run, no words glued together.
- Once the epic is on master, `.claude/skills/batch/bin/refresh-prs [-n] [RUN_DIR]` merges
  origin/master into each open `needs-owner` PR the ledger names (a merge, not a rebase:
  reviews link to the commits), pushes the clean ones and lists the conflicting ones; each of
  those goes to an agent that resolves it, regenerates screens and snapshots, and runs
  `tools/ci-local` before its push. `-n` merges without pushing.
- Remove the worktrees and local branches of everything merged or handed over as a PR, the
  master build included. Take `in-progress` off whatever was not finished, with a comment on
  what is left.
- With every PR pushed and no agent running, `.claude/skills/batch/bin/clean-builds [RUN_DIR]`
  deletes the run's build output: each cargo `target` dir (3–10 GB) under the run's folder and
  this session's `/private/tmp` folder. The ledger, task files, logs and reports stay, and a dir a process still has open is left and named. On
  2026-10-18 runs that never did this had left ~100 GB and filled the disk.
- No push notification: the owner comes for the result. The last message's first line is the
  verdict (merged, waiting for the owner, not done) and the one link the owner opens first: the
  owner reads the morning on the phone and should not have to ask whether the run is done.
- Then one table, in the owner's language: merged (issue, one line), waiting for
  the owner (link, what to look at), not done (why, what is left), then the weekly percentage
  and the tokens used, and the hours, against the budget and the estimate.
