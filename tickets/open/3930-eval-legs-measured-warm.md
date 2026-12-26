---
id: "3930"
title: "The eval's legs are measured on main's warm caches, its longest at 16 minutes or less, and tools/ci-jobs.ron's eval row from them"
type: infra
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: todo
blocked_by: ["3923"]
nick_input: none
completed:
---

# 3930 — The eval's legs are measured on main's warm caches, its longest at 16 minutes or less, and tools/ci-jobs.ron's eval row from them

## Context

3924 split CI's `eval` job into three legs (`eval (<i>/3)`, `cargo
xtask eval-reference --all --shard <i>/3 --with-template`), each with
its own rust-cache key `eval-<i>`. The old single job took 31.2 minutes
cold on PR #860.

3924's PR (#871) could measure the legs only cold. Nothing had saved an
`eval-<i>` cache yet, and pull requests' caches are evicted before
`main`'s survive (3923). Its first run (CI run 48734384941) logged "No
cache found" in each leg, and the legs took:

| Leg | Task | Job, min |
| --- | --- | --- |
| `eval (1/3)` | box-pushing | 18.5 |
| `eval (2/3)` | snake | 13.7 |
| `eval (3/3)` | tic-tac-toe | 8.8 |

Box-pushing's reference took 9.3 min of leg 1, its template 3.0 min, and
building xtask and making the games 3.7 min. 3924 set a goal of 16
minutes or less for the longest leg, expected only with `main`'s caches.
This ticket measures the legs with those caches, and 3924's last
acceptance criterion moves here.

The audit of 2026-12-22 proposes to close this ticket: CI's own runs
answer most of it, its ledger row and its rule for a leg over 16 minutes
go to 4206, and the leg's avoidable time goes to 4251.

- **The time.** `eval (1/3)` took 14.6, 15.0, 10.9 and 14.2 minutes in
  the four full runs the audit read (51173559694, 51185651728,
  51199492650, 51211440969; jobs API). The 15.0 is warm: its log says the
  cache was restored with a full match. Two other runs of the same two
  days took 19.8 and 21.0 (50884569941, 51167606219); their cache state
  wasn't checked. Three more pushes only to be timed would cost about
  1,170 runner minutes (three runs of about 390).
- **The ledger.** Every row of `tools/ci-jobs.ron` dates from 2026-12-01,
  not only `eval`'s. 4206 computes a critical path from them, so all of
  them are to be measured again there, not one here.
- **The slow leg.** On run 51185651728 the reference's checks took 533
  seconds: `Export linux` 139, `cargo test` 138, `Responds` 89, `Replay`
  87, `Web` 45, clippy 27, the rest 8. The template's `Check` took 135.
  `Responds` and `Replay` take under a second each in the tic-tac-toe
  leg. Box-pushing is graded in `site/tutorial/10-ship/`, a folder
  `crates/cli/build.rs` watches, so each write to its `dist/` probably
  rebuilds `shuyi-cli`: the cause 4251 fixes for `examples/`. If so, about
  175 seconds go with no new leg.

Amended 2026-12-22 (audit): the proposal to close it, with the times that
answer it; its scope is unchanged.

**Either order with 3965:** if 3965 is done, measure the legs on the keys it left them (their names may have changed); if not, on the `eval-<i>` keys (3965 may share or drop them later, from its own table).

**Either order with 4206:** if 4206 is done, every row of
`tools/ci-jobs.ron` was measured again there, `eval`'s too: nothing is
left here but the legs' times in the notes; if not, 4206 measures this
ticket's row again with the rest.

## Nick input

None.

## Scope

**In:**
- Once a push run of `main` has saved `eval-1`,
  `eval-2` and `eval-3` caches (`gh api
  "repos/ibasho-corp/shuyi-engine/actions/caches?ref=refs/heads/main"`),
  measure each leg over at least three runs that restored them.
- `tools/ci-jobs.ron`'s `eval` row (its longest leg) from those runs
  alone: `cargo xtask ci-jobs --measure --runs <n> --branch <this
  ticket's branch>`. A run counts only if it was pushed after `main`'s
  caches were saved, and all three `eval (<i>/3)` legs ran and succeeded
  with their rust-cache step logging a restored cache (each leg's log is
  checked). A failed leg's shorter time never enters the median. Push
  again until the branch's last `n` runs all count.
- Only the `eval` row changes: `--measure` rewrites every job's row and
  the header's `measured` date and `runs` count, all of which describe
  the other rows' earlier measure. The commit keeps `main`'s header and
  every other row as they are, and takes from `--measure` only the
  `eval` row's seconds. A `//` comment above that row records its own
  provenance: the date, the runs' ids and how many. `git diff
  tools/ci-jobs.ron` shows that row and its comment alone, and `cargo
  xtask ci-jobs --check` passes.
- The branch must make `eval` run: a ticket-only push is `docs` in
  `changes.yml` and skips it. Its first push changes `tools/ci-jobs.ron`
  (a `code` path today), or another of the eval's inputs if 3553's
  `eval` filter leaves the ledger out, before any run is counted.
- If the longest leg is over 16 minutes warm, a fourth leg would not help:
  three tasks over four legs leave each on a leg of its own. Instead, the
  slow leg's work is divided. Write a ticket (`write-ticket`) that grades
  the plain templates in a leg of their own, apart from the references'
  legs. `--template-only` won't do: it grades every check and counts the
  scenes' expected failures as a failed grade. That ticket adds a mode
  that grades only the templates, on `Check` and the scenes
  (`grade::Checks::CheckAndScenes`), held to
  `reference::template_holds`. Give it the measured times, and link it
  from the notes.

**Out (do not do):**
- The caches' policy: 3923.
- When `eval` runs: 3553.
- What the eval grades.

**Estimated size:** about 30 lines (the ledger's row and the notes).

## Implementation steps

1. Check `main`'s caches for the three `eval-<i>` keys.
2. Measure at least three runs, and write each leg's time in the
   completion notes, beside 3924's cold ones above.
3. Write `tools/ci-jobs.ron`'s `eval` row with `cargo xtask ci-jobs
   --measure --runs <n> --branch <this branch>` over those runs, and
   keep only that row's seconds, with its provenance in a comment above
   it (the header stays `main`'s).
4. Over 16 minutes: the ticket that divides the slow leg's work.

## Acceptance criteria

- [ ] Each leg's warm time over at least three runs is in the notes, and
      the longest is 16 minutes or less, or a ticket divides the slow
      leg's work.
- [ ] `tools/ci-jobs.ron`'s `eval` row is the measured longest leg, with
      a comment naming its runs, and neither the header nor any other row
      changed.
- [ ] The book's chapter is updated (2802), or the completion notes have
      a `Book:` line saying why not.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- CI: the measured runs.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
