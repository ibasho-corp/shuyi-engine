---
id: "3551"
title: "A release can't be tagged until the game that holds it, pinned to that exact commit, has reported green and this repository's own CI passed on it: cargo xtask game-green reads both"
type: infra
milestone: MVP
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: ["game#1426"]
nick_input: none
completed: 2026-12-01
---

# 3551 — A release waits for the game's green report

## Context

Nick decided on 2026-11-28 (`docs/decisions.md`, *the first release's
guards*, question 2 of 3528) that an engine release waits until Visions
of Shuyi, pinned to that exact commit, builds and passes its tests, and
that a machine checks it. His words: "Yes, machine-checked".

Why: since 2026-10-26 the game finds its own breaks when it moves its
pin (`shuyi-engine.rev`): within minutes for an API change, within 48
hours otherwise (the game's `engine-watch.yml`, started by this
repository's `notify-dependents.yml`, 2031). In three of its first five
pin moves the game needed a change. A version on crates.io can never be
replaced (`docs/releasing.md`), so a break found after a release needs a
new release.

**The two halves, linked both ways:**

- **game#1426** (the game repository,
  `github.com/ibasho-corp/visions-of-shuyi/blob/main/tickets/open/1426-the-engine-hears-when-the-game-is-green-at-its-pin.md`):
  when the game's CI passes on its `main`, it sets a commit status with
  the context `visions-of-shuyi` and the state `success` on the engine
  commit the game pins, in this repository. A red `ci-result` sets
  `failure`. This ticket waits for it: until the game reports, the check
  has nothing to read.
- **This ticket:** the release refuses a commit without that green
  status.

A status on a public repository is read with no token, so this side
needs no secret. The game's side holds the only credential (game#1426's
*Nick input*).

**2005 waits for this ticket.** 2005's release workflow
(`.github/workflows/release.yml`, not yet written) runs the check before
anything is published, and 2005's sign-off shows Nick the green status.

## Nick input

`None.` The token is the game's (game#1426's *Setup*).

## Scope

**In:**
- **`cargo xtask game-green <commit> [--repo <owner>/<name>]`**, in
  `crates/xtask/src/game_green.rs`. The repository defaults to
  `ibasho-corp/shuyi-engine`. It reads the commit's statuses
  (`gh api repos/<repo>/commits/<commit>/statuses`, GET only, which
  lists the newest first) and:
  - passes when the newest status with the context `visions-of-shuyi`
    is `success`, printing its date and its `target_url` (the game's
    run);
  - fails, naming why, when there is none ("the game hasn't reported on
    this commit: move its pin here and let its CI pass"), or when the
    newest is `failure`, `error` or `pending` (with its `target_url`);
  - resolves a tag or a branch to its commit first, so `v0.1.0` works.
  The reading of the JSON is a function apart from the `gh` call, so the
  tests feed it fixtures.
- **And this repository's own CI is green on the same commit**
  (`docs/decisions.md`, 2026-11-28: `main` has no required checks day
  to day, so only a release needs a green `main`). `game-green` also
  reads the commit's CI runs (`gh api
  repos/<repo>/actions/runs?head_sha=<commit>&event=push`, GET only) and
  passes only when the newest run of the `CI` workflow on it concluded
  `success`. `cancelled`, `skipped`, `failure` and no run each fail,
  naming the run's URL. `cancelled` is common on `main`: `ci.yml`
  cancels a run when a newer push starts, and 24 of the 30 runs on
  `main` before 2026-11-28 were cancelled. So the error says to re-run
  CI on that commit (`gh run rerun <id>`). `ci.yml` has no
  `workflow_dispatch` (it runs on `push` to `main` and on pull
  requests), and `gh workflow run --ref` takes a branch or tag, not a
  commit, so there is no manual run to accept: with no push run, the
  error says the commit was never pushed to `main` and a release is cut
  from one that was. The same output names both checks, the game's and
  ours.
- **The context's name** is one constant, `GAME_CONTEXT =
  "visions-of-shuyi"`, matching game#1426. A doc comment says that the
  game sets it, and links game#1426.
- **The release's checklist:** in `docs/releasing.md`, a section
  *Before a release*: the game moves its pin to the release commit, its
  CI passes on its `main`, and `cargo xtask game-green <commit>` passes.
  If 3459 is done, its smoke-test step is in the same section already:
  add this one beside it. If not, write the section with this step, and
  3459 adds its own.
- **2005's handoff:** add to 2005's Scope that its release workflow runs
  `cargo xtask game-green "$GITHUB_SHA"` as its first step, before
  `cargo publish`, and stops on a failure.
- `--help` text in `crates/xtask/src/main.rs`, and the docs map row for
  `cargo xtask` commands if it lists them (the `document` skill).

**Out (do not do):**
- The game's side, the status it sets and its token: game#1426.
- The release workflow itself: 2005.
- Waiting for any project other than the game. Other dependents (in
  `DEPENDENT_WORKFLOWS`) report nothing; a later ticket may add a list
  of contexts.
- A required status check on `main`. The status is read only at a
  release, never on a PR.

**Estimated size:** about 400 lines (code 160, tests 170, docs 70).

## Implementation steps

1. Read game#1426's completion notes for the context name and the
   states it sets. If they differ from *Context*, follow them, and say
   so in the notes.
2. Write `game_green.rs`: the pure reading of the statuses' JSON, then
   the command around `gh api`.
3. Wire it in `main.rs`, with its `--help` lines.
4. Write *Before a release* in `docs/releasing.md` (the clause with
   3459), and the line in 2005's Scope.
5. Run it on the commit the game pins today
   (`gh api repos/ibasho-corp/visions-of-shuyi/contents/shuyi-engine.rev`),
   and paste its output in the completion notes.
6. `cargo xtask ticket-lint`, then the `run-gates` skill.

## Acceptance criteria

- [x] `cargo xtask game-green <commit>` passes on a commit whose newest
      `visions-of-shuyi` status is `success`, and fails, saying why, on
      one with none, with `failure`, with `error` or with `pending`.
- [x] It fails a commit whose newest `CI` run concluded `cancelled`,
      `skipped` or `failure`, or that has none, naming the run and the
      re-run command, and passes only when both checks are green.
- [x] A tag resolves to its commit.
- [x] Run on the game's current pin, its output is in the completion
      notes.
- [x] `docs/releasing.md` has *Before a release* with this step, and
      2005's Scope runs it first in the release workflow.
- [x] The book's chapter is updated (2802), or the completion notes have
      a `Book:` line saying why not.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit, over JSON fixtures: no status; a `success`; a newer `failure`
  over an older `success`; `pending`; `error`; another context only;
  each giving the verdict and the message above.
- Unit, over runs' JSON fixtures: no run; a `success`; a newer
  `cancelled` over an older `success`; `skipped`; `failure`; a run of
  another workflow only.

## Completion notes

- **`cargo xtask game-green <commit> [--repo <owner>/<name>]`**
  (`crates/xtask/src/game_green.rs`). It resolves the reference
  (`gh api repos/<repo>/commits/<ref>`, so a tag or a branch works),
  then reads, GET only through a signed-in `gh` (no extra scope), every page (`--paginate --slurp`) of the commit's statuses and its
  push runs. `read_statuses` and `read_runs` read the JSON apart from
  the calls, and `run` takes the `gh` call as a function, so the tests
  feed fixtures to both and to the whole command (21 tests: every case
  of *Tests required*, plus a run still in progress, the newest chosen
  whatever the listed order, a tag resolved, a ref with a `#` encoded in the path, one red check of two, a
  reference that names nothing, and the arguments).
- **The game's half matched *Context*:** game#1426's notes give the
  context `visions-of-shuyi` and the states `success` and `failure`
  (never `pending` or `error`, which still fail here). `GAME_CONTEXT`'s
  doc comment links game#1426.
- **Our CI** is matched by the run's `path`
  (`.github/workflows/ci.yml`, with or without an `@<ref>` after it),
  not its name, which can change. A run still
  running fails with "wait for it". Every red conclusion
  names the run and its `gh run rerun <id> --repo <repo>`.
- `docs/releasing.md` has *Before a release* (3459 isn't done, so the
  section has this step alone; 3459's clause now says to add its step
  beside it). 2005's Scope runs `cargo xtask game-green "$GITHUB_SHA"`
  first in `release.yml`. The docs map's release row names the check.
- **Run on the game's pin** (`shuyi-engine.rev` =
  `4a7b556f837d0de9d864665bead5569b68412fa4`), 2026-12-01: the game is
  green there, and our CI isn't, its push run having been cancelled by
  a newer push. That is the case the check exists for:

  ```text
  the game: green at 4a7b556f837d0de9d864665bead5569b68412fa4, reported 2026-12-02T01:32:09Z (https://github.com/ibasho-corp/visions-of-shuyi/actions/runs/46787439848)
  error: our CI: its newest run on 4a7b556f837d0de9d864665bead5569b68412fa4 concluded `cancelled` (https://github.com/ibasho-corp/shuyi-engine/actions/runs/46230202302): run it again with `gh run rerun 46230202302 --repo ibasho-corp/shuyi-engine`, and run this once it passes
  game-green: 1 error(s)
  ```

  And on `main` (`d786b1cc`), a branch resolved to its commit, which
  the game hasn't pinned and whose CI was running:

  ```text
  main is d786b1cc686b3adbde28fb1473e5743622dcb1f0
  error: the game: the game hasn't reported on this commit (d786b1cc686b3adbde28fb1473e5743622dcb1f0, no `visions-of-shuyi` status): move its pin here and let its CI pass
  error: our CI: its run on d786b1cc686b3adbde28fb1473e5743622dcb1f0 is still `in_progress` (https://github.com/ibasho-corp/shuyi-engine/actions/runs/46787540336): wait for it, then run this again
  game-green: 2 error(s)
  ```

  The repository has no tag yet, so a tag's resolving is shown by the
  test `a_tag_resolves_to_its_commit_and_both_greens_pass`; `gh api
  repos/<repo>/commits/<ref>` takes a tag as it takes a branch.
- Deviations: none.
- Follow-ups: none
- Game: nothing to adopt, the game's side (game#1426) is done and
  this ticket only reads what it sets; no engine API changed.
- No break: `xtask` isn't published.
- Book: none, a check of this repository's releases, not something a
  game uses.
