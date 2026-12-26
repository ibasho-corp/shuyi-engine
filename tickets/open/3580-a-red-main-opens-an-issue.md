---
id: "3580"
title: A red main opens an issue, and the next session fixes main before its own ticket
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["4283"]
nick_input: none
completed:
---

# 3580 — A red main opens an issue, and the next session fixes main before its own ticket

## Context

Two PRs, each green on its own base, broke `main` once merged close
together four times: 2026 (#83 and #84), 2072, 2276 (#536 and #537) and
3550 (#666, #669 and #672). Each time `main`'s CI and every open PR's
went red until someone noticed (the survey in 3574). Nick declined the
rule that stops it before the merge, an up-to-date branch or a merge
queue, because it slows concurrent development (decision of
2026-11-28). So the guard is after the merge: the red is reported at
once, and fixed first.

`ci.yml` already runs on a push to `main`. Nothing reads its result.
`.github/workflows/dependabot-waiting.yml` (2057) shows the pattern: a
workflow keeps one issue, and `work-ticket` §1 checks it first.

**From 3755 (done):** a failure has a key and one owner, a claim ref on
`origin` (`cargo xtask fix`, `crates/xtask/src/fix.rs`; `run-gates`'
`reference/shared-failures.md`). So the issue names each failed job's
claim (the workflow comments `cargo xtask fix who <key>` for it, the key
from `cargo xtask fix key <gate> --from <its log>`, `<gate>` the name
`gates.rs`' table gives the job's failed step: a key starts with its
gate's name), and the rule in §1
is "claim it or wait on its owner" (`cargo xtask fix claim`, `fix
wait`), not "fix `main` first".

The retro of PRs #720–#830 (2026-12-04) found `main` red for about 27%
of the window, in six stretches. Nobody reported any of them until a
later PR tripped over it. Four came from two green PRs merged close
together, and two from a coverage flake (3910). This ticket joins the
first release (2005) with that. Two tickets go with it:

- 3905 gives every push to `main` a run of its own, so this ticket's
  issue can name the first red commit.
- 3906 moves the roadmap's generated parts to the bot on `main`, which
  removes the cause of two of the four races.

**From 3905 (done):** each commit on `main` has its own run, never
cancelled or replaced (ADR-0235). So the issue names the first red
commit (the oldest first-parent commit on `main` whose run failed after
a green one), and the workflow acts by commit order on `main`, not by
the order runs finish: a green run closes the issue only for a commit
newer than the red one. Both are this ticket's, each with a test on its
payload fixtures; 3905 left them here, as 3580 was not done.

**From 3955 (done):** the workflow watches `Pages` beside `CI` from
the start, as the Scope says, with a failed Pages run in its fixtures:
3955 landed first and left `Pages` to this ticket. `pages.yml` failed
on every push to `main` from 2026-12-05 to 2026-12-14, and nothing
reported it (3955's Context).

**Seen again, 2026-12-19 to 12-20.** Of the 44 CI runs on `main` from
2026-12-19 18:51 to 12-20 23:33 UTC, 43 failed `test (macos-latest)` at
one step, `install-tool.sh cargo-nextest`, before any test ran. The 44th
got past it and failed in the tests, a second break the first had hidden
(4245 fixed it). The first fix claim came about 24 hours after the first
red. Since 4202 a PR that sets `sound` runs no macOS tests, so `main`'s
run is what finds a macOS break. A comment for each red run would have
been 43 comments here, so a repeat changes the issue's text instead.

The first release no longer waits for this ticket: Nick dropped the
process blockers and the cookbook from it on 2026-12-16
([`decisions.md`](../../docs/decisions.md), D-2026-12-16.4). It stays
open, `After MVP`.

**Why 4283 comes first.** The issue names each failed job's key, read
from its log. Today `fix.rs` strips no colours (`ci.yml:33` forces them),
reads only cargo's `test … FAILED` (`fix.rs:168`) and otherwise hashes
the whole log (`fix.rs:95-102`), so many of those keys would match no
session's.

Amended 2026-12-22 (audit): 4283 is a blocker, and a run that only
repeats a reused run's verdict is not counted.

## Nick input

None.

## Scope

**In:**
- `.github/workflows/main-red.yml`, on `workflow_run` of CI and of
  Pages (`pages.yml`) completed on `main`: on a failure, it opens (or updates) one issue labelled
  `main-red`, naming the run, its failed jobs, the step each failed at
  and the commits since the last green run.
  - The same job failing at the same step again raises a count in the
    issue's text ("43 runs"), with no comment.
  - A job that failed before its tests has the line "no `<job>` tests
    have run on `main` since `<commit>`".
  - A different failing job or step changes the text, and adds one
    comment.

  On a success, it reads the latest completed run on
  `main` of the other watched workflow (`gh run list --workflow
  <file> --branch main --status completed --limit 1`). It closes the
  issue, with a comment naming both runs, only when that run is green
  too. Otherwise it comments that this workflow is green again and
  leaves the issue open. A bot's commit (`shuyi-bot`: the ADR index, and the
  roadmap's marks after 3906) is named as the cause only when the merge
  under it has a green run. When the merge's run failed too, or the
  merge has no run, the issue names the merge. Least permissions (`issues: write` only), pinned
  actions, and a clean zizmor audit.
  - A push to `main` may take an earlier run's results. When a failed
    run's `reuse` job failed, it repeats that run's verdict: the workflow
    adds nothing to the count and names the reused run's commit, not the
    bot's (a fixture).
- **Either order with 4707:** if 4707 is done, find, rewrite and close
  the issue through `scripts/keep-issue.sh` (an empty body closes it; the
  one comment on a new job or step is a call of its own); if not, write
  those steps here.
- `work-ticket` §1: before choosing a ticket, `gh issue list --label
  main-red --state open`; when open, claim its failure or wait on its
  owner (`cargo xtask fix who`, then `fix claim` or `fix wait`); the
  owner fixes `main` first (one small PR, titled for the issue, whose
  ticket is written with `write-ticket` as *A bug the game's pin move
  finds* says), and tells the user.
- `run-gates`, *When CI fails but local passes*: a failure that `main`
  has too is the issue's, not the PR's.

**Out (do not do):**
- The causes: the roadmap's race is 3906's, the coverage flake 3910's.
- Any ruleset or setting (Nick's decision of 2026-11-28).
- Reverting a merge automatically.

**Estimated size:** about 450 lines (workflow and script 200, fixtures and
tests 200, skills 50).

**Split:** two PRs' worth. If `main-red.yml` and its script with the
fixtures pass 300 lines, land them here and split off the `work-ticket`
and `run-gates` edits into a new ticket.

## Implementation steps

1. Write the workflow; test its script's choice of open, update or
   close on fixtures of the `workflow_run` payload and the other
   workflow's latest run (red or green), if the logic lives
   in a script (`scripts/` or `cargo xtask`).
2. Edit `work-ticket` §1 and `run-gates`, then `pwsh -File
   scripts/sync-agent-skills.ps1`.

## Acceptance criteria

- [ ] A failed CI run on `main` opens one `main-red` issue, and a green run closes it.
- [ ] Three runs that fail a job at its install step, then one that fails it in the tests, make one issue: a count of 3 with the "no tests have run" line, then the new step and one comment (a test on fixtures).
- [ ] A failed run whose `reuse` job failed leaves the count as it was, and the issue names the reused run's commit (a test on a fixture).
- [ ] A failed Pages run on `main` does the same, its issue naming the Pages run and its failed step (3955).
- [ ] A green run of one workflow doesn't close the issue while the other's latest run on `main` failed: with CI red and Pages green (or the reverse), the issue stays open.
- [ ] `work-ticket` §1 checks the issue before choosing a ticket.
- [ ] zizmor passes on the new workflow.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the choice of open, update or close, on payloads of a failed
  run with no issue, a failed run with one (the same step, another step),
  and a green run with one.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
