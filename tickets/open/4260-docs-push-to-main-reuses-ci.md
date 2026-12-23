---
id: "4260"
title: "A docs-only push to `main`, the index bot's commit first of all, takes the code jobs' results of the run before it"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4260 — A docs-only push to `main` takes the code jobs' results of the run before it

## Context

From the audit of 2026-12-22 (six auditors found it apart). Three
decisions add up to a cost none of them weighed:

- ADR-0182, 0200 and 0221: after most merges `shuyi-bot` pushes
  `Indexes: refresh after <sha>`, which changes only `docs/adr`,
  `docs/ROADMAP.md` and `docs/standing-rules.md`
  (`.github/workflows/adr-index.yml:153`).
- ADR-0235 (3905): no run on `main` is ever cancelled.
- `.github/workflows/changes.yml:192-202` asks `scripts/ci-reuse.sh
  decide` only on a pull request. On a push it overwrites what
  `ci_classify` found with `code=true`, and `crates`, `assets`,
  `trails_server` and `macos` too.

So a commit that changes five lines of `docs/ROADMAP.md` builds, tests
and exports everything again, on code its parent's run is testing.

Measured by the audit (the runs and jobs APIs, 2026-12-15 to 12-23):

- 72 of 188 pushes to `main` (38%) were docs-only by `ci-changes.sh`'s
  own list: the bot's, and merges of tickets and decisions.
- The 28 bot runs read took a median of 360 job-minutes. About 330 of
  them are jobs a reuse skips, and 28 are jobs that read docs
  (`xtask-tests`, `site`, `tickets`, `crew`).
- Of 65 finished docs-only runs, 60 ended with the verdict of the code
  push before them.

A pull request's docs-only push already does the right thing (3991,
ADR-0226): `changes` picks an earlier run, the code jobs skip, and the
`reuse` job waits for that run and fails on its failed jobs. This ticket
gives a push to `main` the same.

3905 and 3991 put it in their **Out** because the release check needs a
full run on the tagged commit. Nick's rule `D-2026-11-28.48`
([`decisions.md`](../../docs/decisions.md)): "A tag is refused unless this
repository's CI finished green on the tagged commit itself (a cancelled
or skipped run doesn't count)". It binds the tagged commit only, and the
Scope keeps it to the letter.

What it does not do: it makes no pull request faster by itself. Minutes
are free on a public repository; the gain is runners, and one red run
instead of two for each break.

## Nick input

None.

## Scope

**In:**
- `ci-reuse.sh decide` also serves a push to `main`, with the same walk
  over the branch's earlier push runs. On a push it never names a run to
  supersede.
- `changes.yml` calls it on both events and keeps today's all-`true`
  flags for a push that reuses nothing.
- **A full run stays one command away:** on a push, a run whose
  `github.run_attempt` is above 1 reuses nothing, so `gh run rerun <id>`
  runs every job on that exact commit. (`flaky-rerun.yml` re-runs failed
  jobs only, so it doesn't start `detect` again.)
- `cargo xtask game-green` refuses a run whose `reuse` job ran, and
  prints that command. Today it reads the run's conclusion alone
  (`read_runs`, `crates/xtask/src/game_green.rs:292`), so it would accept
  one.
- `check-workflows` rule 5 (`crates/xtask/src/workflows/reuse.rs`): the
  terms of `FALSE_ON_A_PR` are no longer false on every reuse.
- An ADR amending ADR-0226 §1 and ADR-0235's *Consequences*.
- `docs/releasing.md` step 2: how a reused run is refused, and its stale
  sentence "`ci.yml` cancels a run when a newer push starts" (untrue
  since 3905).

**Out (do not do):**
- Reusing a pull request's run on the merge, and a tests-only push:
  4705.
- A pull request that merges `main` into itself: 4264.
- The website, the game watcher and Scorecard on the bot's commit: 4294.
- Which code jobs a diff needs: 4201.
- What counts as docs (`ci_classify`).
- Skipping CI on the bot's commit with `[skip ci]`: the commit would have
  no verdict, and a ticket-only merge would gain nothing.

**Estimated size:** about 550 lines (code 200, tests 230, docs 120).

## Implementation steps

1. `changes.yml`: `HEAD_SHA`, `HEAD_REF` and `HEAD_REPO` come from the
   `pull_request` event and are empty on a push. Fall back to
   `github.sha`, `github.ref_name` and `github.repository`, and pass
   `github.run_attempt`. The push arm sets the five flags to `true` only
   when `decide` gave no run.
2. `ci-reuse.sh decide`: read `EVENT_NAME`; list `event=push` for a push
   (line 91 has `event=pull_request` written in). On a push print an
   empty `supersede=` whatever is going: ADR-0235's promise. On a push
   with `RUN_ATTEMPT` above 1, say so and reuse nothing. Update the
   script's header and `changes.yml`'s (its lines 37, 83 to 102 and the
   outputs' descriptions).
3. `workflows/reuse.rs`: drop `FALSE_ON_A_PR` and its use in
   `skips_on_reuse`. No job in `ci-result`'s `needs` has such a term
   today, so `JOBS` stays as it is.
4. `game_green.rs`: after a green run, read
   `actions/runs/<id>/jobs?per_page=100` (every page), and fail when a
   job named `reuse` has a conclusion other than `skipped`. The message
   says the run took another's results and gives `gh run rerun <id>`.
5. The ADR (`write-adr`), `docs/releasing.md`, and the header of
   `ci.yml`'s `reuse` job.

## Acceptance criteria

- [ ] `ci_reuse.rs` has a test for each, over a push: a docs push after a
      green, a red and a running code push reuses it; a chain of two docs
      pushes reuses the code run; a cancelled parent is passed over; a
      code push reuses nothing; an attempt above 1 reuses nothing.
- [ ] Guard: in every one of those tests `supersede` is empty, also with
      older push runs still going.
- [ ] Guard: a `game_green.rs` test refuses a green run whose `reuse` job
      succeeded, naming the re-run command, and passes one whose `reuse`
      was skipped.
- [ ] `check-workflows` fails a fixture whose job skips only on
      `github.event_name == 'push'` and is listed in `JOBS`.
- [ ] The first bot commit after the merge skips the code jobs, and its
      `reuse` job names the merge's run. Its job-minutes, against about
      360 before, are in the notes (added after the merge, or by the
      session that sees it). Target: under 70.
- [ ] The ADR says what a red parent does: the docs commit goes red too,
      and after the parent is re-run green, `gh run rerun <id> --failed`
      asks again.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and `xtask`'s clippy and tests pass locally.

## Tests required

- Unit: `ci_reuse.rs`'s fixtures above (the module's stub `gh` answers a
  second query, `branch=main&event=push`); `game_green.rs`; rule 5.
- Integration: the first docs-only push after the merge.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
