---
id: "4293"
title: "The book's CI checks build each game once: `tutorial-tries` step by step, and the exercises in the tutorial's job"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4293 — The book's CI checks build each game once

## Context

From the audit of 2026-12-22. Four runners check the book's project on
every code PR: `tutorial (1/2)`, `tutorial (2/2)`, `exercises` and
`tutorial-tries` (`.github/workflows/ci.yml:927-1021`). They build the same
things again and again.

**`tutorial-tries` builds 63 games where 37 do.** `run`
(`crates/xtask/src/tries.rs:264-292`) walks the tries in name order. Every
copy shares one target folder and one package name, so `switch_to`
(`:438`) marks the whole copy changed whenever the last build was of
another copy (ticket 2822), and cargo builds the game again. Counted from
`site/tutorial/tries.toml`: 44 tries, 26 with edits, 11 unedited games (ten
steps and the book's). Name order makes 63 switches; each unedited game
first and then each edited copy makes 11 + 26 = 37, 41 % fewer.

**Each of the book's pictures makes the next one build again.** `frame`
writes the PNG into the copy's folder (`:518`). For the book's game that
folder is the package itself, and `site/snippets/build.rs` prints no
`rerun-if-changed`, so cargo watches every file of the package and the new
PNG makes the build script stale. The audit read about 4.3 s for each such
frame in a CI log, against 0.2 to 0.6 s for a step's, whose PNG lands above
`crates/game`. In the new order 11 of the book's frames share one build.

**28 needless `cargo update` runs.** `prepare` (`:477-489`) moves each
copy's lock "as CI's `tutorial` job does". That job runs the checked-in
locks `--locked` now (`ci.yml:912-917`), so they are current.

**Two jobs build the whole xtask to run light commands.** `usage.txt` marks
neither `exercises` nor `tutorial-tries` `| engine`, so `cargo
xtask-process` runs both (ADR-0236). In one run's log the full xtask took
49 s in `exercises` and 155 s in `tutorial-tries`, which had no cache.

**`exercises` builds the engine again** in `target/exercises-build`
(`exercises.rs:41`), for copies of the steps the `tutorial` legs have just
built. ADR-0188 kept the steps in two legs so that they never set the run's
length. Its ledger, `tools/ci-jobs.ron`, now has `web-render` at 1,657 s,
beside 175 s a tutorial leg, 280 s for `exercises` and 486 s for
`tutorial-tries`.

## Nick input

None.

## Scope

**In:**
- `tries.rs`: the order, the PNG's place, and no `cargo update`.
- `exercises.rs`: the build folder is `CARGO_TARGET_DIR` when it is set,
  as `Renderer::with_target` does, and `target/exercises-build` otherwise.
- `ci.yml`: both commands run through `cargo xtask-process`; the ten steps
  and then the exercises run in one `tutorial` job; the `exercises` job
  goes.
- A short ADR amending ADR-0188 §2 (one leg, with the measured time) and
  ADR-0117 (the exercises run in the `tutorial` job).

**Out (do not do):**
- Merging `tutorial-tries` into the same job: about 37 builds more would
  take it past ADR-0188's 12 minutes.
- Which jobs share a cache key (3965 does it).
- The steps' web builds (4295 does it).
- Pictures of tries that edit only data files, drawn with no build: no
  tool reads files from disk here yet.

**Either order with 4270** (a job that needs no engine calls the light
xtask, held by `check-workflows`): if 4270 is done, take these jobs' rows
out of its rule's table; if not, nothing to do (4270 writes none for them).

**Either order with 4296:** if 4296 is done, `prepare` takes each copy's
lock from its `lock_from_root`, and the job derives each step's lock first
as 4296 left it; if not, copy the step's lock with its folder, and 4296
changes both.

## Implementation steps

1. Write down the four jobs' minutes from three recent PR runs (`gh run
   view <id> --json jobs`), with whether each logged `No cache found`.
2. In `tries.rs`, add a pure `plan(&BTreeMap<&String, &Try>) ->
   Vec<Copy>`, each `Copy` with the frames it draws: first each source in
   step order with every try's `before`, then each edited copy with its
   `after`. `run` draws them in that order, keeps the bytes by try name,
   then calls `keep` in name order, so messages and files stay as today. A
   failed frame still reports its try and the rest still run.
3. `frame` writes to `target/tutorial-tries-png/<try>-<file>`, outside
   every copy.
4. `prepare` drops the `cargo update`; correct its doc comment.
5. Try the book's copy with the steps' `[profile.*]` tables in
   `book_manifest` in place of the root's (the root's dev profile has
   line tables and a `strip`, a step's has neither). Keep it only if
   `cargo build -v` in one target folder then shows the engine's crates
   fresh for the second of the two games. Otherwise leave it and say which
   feature or version differs.
6. `ci.yml`: both commands through `cargo xtask-process`; one `tutorial`
   job with all ten steps, then `cargo xtask-process exercises` with `if:
   ${{ !cancelled() }}`. Keep each copy's `own_build` setting (2836).
7. Remove the `exercises` job from `ci-result`'s `needs` (`ci.yml:2643`),
   the `reuse` job's `JOBS` (`:2633`) and `tools/ci-jobs.ron`. The
   `exercises` gate in `gates.rs:691` names the CI job `tutorial`. Grep
   `exercises` in `.github/`, `site/README.md` and the `run-gates` skill
   for the rest.
8. If the job passes 12 minutes on a run with no cache, go back to two
   legs, each running its own steps' exercises (the command takes step
   names).

## Acceptance criteria

- [ ] **Guard:** a unit test over the real `tries.toml` asserts that
      `plan` names each copy once, and its length is the sources used plus
      the edited tries (37 today).
- [ ] A test asserts that the PNG's path is under no copy's folder.
- [ ] `cargo xtask tutorial-tries --check` passes with no picture changed.
- [ ] `ci.yml` has no `exercises` job, and an exercise's check broken on a
      scratch commit fails `tutorial`, naming the step.
- [ ] In the `tutorial` job's log the exercises compile no engine crate.
- [ ] The notes give the jobs' minutes before and after. Target: at least
      4 runner-minutes less over the four jobs on runs of the same cache
      state (an estimate: about 2 to 4 for the tries, the rest for one
      engine build and one runner's setup).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `plan` on a small list (two steps, an edited try between two
  unedited ones) and on the real one; `exercises`' build folder with and
  without `CARGO_TARGET_DIR`.
- The existing `needs_touch` tests stay: the switches that remain need it.
- CI: the job's own run, and the scratch commit above.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
