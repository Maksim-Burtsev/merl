# Merging

- Bug fixes, refactors, tests and docs that change nothing a user sees with default settings:
  merge your own PR and close its issue without asking. Work behind a hidden setting that is off
  by default counts as invisible. A changed answer by default waits for the owner as the next
  bullet says, also when the issue names it as `Wanted` or the owner already picked the option.
  Once `/punchcard` ends with nothing to fix on the branch (`🟢 Ship it.` or
  `🟡 Ship with care.` with no further commits) — or, after any fix commit, `/punchcard:verify`
  ends with `Next: merge.` (`AGENTS.md` step 8) — push and run
  `gh pr merge --squash --auto --match-head-commit <sha>` with the `<sha>` from line 1 of the
  review file: GitHub merges it when the required checks are green (`check (ubuntu-latest)`,
  `check (macos-latest)`, and `Site / build` once added to ruleset #23263909 — until then, also
  check `Site / build` is not failing before leaving a PR on auto-merge), and nobody waits on
  CI. On a red check after auto-merge is armed: run `gh pr merge --disable-auto` first, fix,
  run `tools/ci-local`, push, and resume `AGENTS.md` step 8 (design re-read if `< 2/2`, then
  `/punchcard:verify`, within the 6-run cap); re-arm `--auto --match-head-commit <new-sha>`
  only on `Next: merge.` (if no verify round or run is left, leave auto-merge off and label
  `needs-owner`).
- A change the user has to learn (a new or changed key, screen, animation or default, and also
  a key that starts working in a new language, a new detail in a list row, or a changed answer
  by default, such as a jump where merl said "no definition" or the reverse): leave the PR open
  with the before/after screencasts, add the `needs-owner` label and name it in your status
  line. Never ask "can I merge?" in chat.
- The owner's comment `ok` on a PR merges it through `.github/workflows/owner-ok.yml`, at the
  commit it was given to; a push after it needs a new `ok`. Any other owner comment is a brief.
- The README and any other text in the owner's voice: open a draft PR with the `needs-owner`
  label and leave it to the owner.
- An issue holding a question only the owner can answer carries one of two labels until the
  answer is written into it:
  - `needs-owner`: the options are on the table (a recommendation, a before/after screencast
    from a prototype, the owner's earlier questions answered) and the owner only has to pick.
  - `to-think`: nobody has shaped it yet; the owner thinks it through before it is worked on. An
    agent that shapes one into a proposal (`.claude/skills/proposal/SKILL.md`) moves it to
    `needs-owner`.

  Once the decision is in the issue, the label goes and `agent-ok` comes, if nothing is left to
  ask. `is:open label:needs-owner` is the owner's queue of picks, PRs included;
  `is:open label:to-think` is the list to think over.
- `release-blocker`: an issue or PR the next release waits for: a crash, lost data, a regression
  since the last tag, a core flow (`--review`, `d`, editing) broken. Label it when you file or
  triage one; the owner may take it off. A `release-blocker` PR under `needs-owner` is the one
  the owner reads first.

`master` takes squash merges of PRs only, with the required checks in ruleset #23263909 green
(`check (ubuntu-latest)`, `check (macos-latest)`, and `Site / build` once added there); nobody
can push to it directly or bypass the required checks. Before a merge or `--auto`, read the squash commit's message
(`--body-file` when you write it): no `/Users/` path, no internal task labels (a batch's task or
branch names), no words glued together. A branch behind master merges as it is: a queue of
green PRs goes in at once, and CI on the push to master catches two changes that break only
together. A red master is fixed before the next merge.

- A PR that conflicts with master gets no CI at all on a push. Merge `origin/master` into the
  branch, resolve, push: a merge keeps the commits a posted review links to, and the squash keeps
  it off master.
- In a stack, never `gh pr merge --delete-branch` a PR another one is based on: GitHub closes the
  upper PR for good. Merge the base, rebase the next branch onto `origin/master`, force-push,
  `gh pr edit --base master`. CI runs only for PRs into master, so push a new commit if it does
  not start after the retarget.
