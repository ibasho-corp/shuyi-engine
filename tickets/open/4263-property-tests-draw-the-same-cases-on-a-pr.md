---
id: "4263"
title: "Property tests draw the same cases on every pull request, and a weekly job searches new ones"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4263 — Property tests draw the same cases on every pull request, and a weekly job searches new ones

## Context

About 200 `proptest!` blocks in 170 files test the engine (counted with a
search, 2026-12-22). Three pin their seed: `crates/core/src/tick/bytes/tests.rs`,
`crates/assets/src/anim/tests.rs` and
`crates/assets/src/format/builtin_tests.rs`. The others use proptest's
default, `RngSeed::Random`: new cases on each run. A PR runs them in several
jobs (`test`, `coverage`, `no-std`, `determinism`, `mutants`), so a rare
failure lands on whichever PR runs next, and a re-run hides it.

**It happened four times, and was fixed one test at a time:**

- 2285: a JPEG XL overflow, five days old, failed `determinism` on #642.
- 3404: a generated file name, `nul/a`, failed Windows on #446.
- 4106: `a_composite_shows_one_frame_whole_at_every_progress` drew a fade of
  0 ms. On 2026-12-15 it failed five runs by the audit's list of CI
  failures: `main`'s, and those of four PR branches. #996, one that it
  failed, had changed nothing in `crates/ui`.
- 2297 pinned one block and left the rest *Out*: "only this block's failures
  have landed on unrelated PRs. A ticket of its own if another does." This
  is that ticket.

**What proptest 1.12.0 does** (read in its source). On native targets it reads
`PROPTEST_RNG_SEED` and `PROPTEST_CASES` from the environment, and applies them
over each block's own config, `with_cases(n)` and a pinned seed included
(`src/test_runner/config.rs:20-149`, `src/sugar.rs:160`). On wasm32 that
function does nothing (`config.rs:152`), so there only a seed in the code
counts.

**Old seeds are no guard.** A line of a `proptest-regressions` file is a seed;
its `# shrinks to` text is a comment proptest never reads. When the strategy
changes, the seed draws another value. In
`crates/ui/proptest-regressions/frame/onebit/`, `speed_tests.txt` (330,693
bytes, 5 seeds) and `tests.txt` (42,333 bytes, 1 seed) came from the game in
October. `speed_tests.rs` has changed its strategies since: it prints wide
glyphs and has a `Repaint` edit, which no recorded buffer holds. A text
search prints their lines whole.

## Nick input

None.

## Scope

**In:**
- `PROPTEST_RNG_SEED`, one constant, in the top `env:` of each workflow that
  runs the workspace's tests: `ci.yml` and `mutants.yml` (a called workflow
  doesn't take its caller's `env`), and any other step 1 finds.
- A rule of `cargo xtask check-workflows` that keeps it there.
- A weekly job that runs the property tests with new seeds and files what
  fails.
- wasm32: a cheap try (step 5), and the three pinned blocks stay pinned.
- The two one-bit regression files, and a cap on such lines.

**Out (do not do):**
- Pinning local runs: they stay random, and find things.
- A `proptest_config` in each of the 200 blocks.
- Changing a strategy or a test's meaning. A block that fails under the
  chosen seed is a bug: fix it here if small, else file it. Never pick
  another seed to get past it (2297's rule).
- The 16 other regression files: whether their seeds still reproduce wasn't
  checked, and a seed that does is a cheap guard.
- Noticing that the weekly job didn't run: 3968.
- A game's own CI, in the template.

## Implementation steps

1. List the workflows whose `run:` has `cargo test`, `cargo nextest`,
   `cargo llvm-cov` or `cargo mutants` over the workspace's crates. Add
   `PROPTEST_RNG_SEED: 20261222` to the top `env:` of each, with a comment:
   the cases are the same on every run, so a failure is the PR's own; the
   random search is the weekly job's.
2. Run the affected crates' tests once with that variable set. Handle each
   failure as *Out* says.
3. `crates/xtask/src/workflows/`: a new rule beside `retries.rs`, for the
   repository's own workflows only (as rule 6 is), not the templates'. A
   workflow that runs one of those commands, and whose top `env:` lacks the
   variable or sets one that isn't a whole number, fails. The weekly search
   is exempt by name. Number it in the module doc of `workflows.rs`.
4. `.github/workflows/property-search.yml`, shaped like `long-run.yml`:
   weekly and by hand, Linux, `timeout-minutes: 90`. For 60 minutes it runs
   `cargo nextest run` again and again over the packages that have property
   tests (`shuyi-core`, `-assets`, `-ui`, `-platform`, `-sound`, `-net`,
   `-ecs`, `-procgen`, `-script`, `-alloc-count`, `snake`, `trails`), each
   pass with `PROPTEST_RNG_SEED` made from the run's id and the pass's
   number, printed first. It leaves `PROPTEST_CASES` alone: one number would
   lower the 10,000 cases of `fx/tests.rs` and make the 24 of
   `raster/tests.rs` far too many. A failure stops the loop and opens, or
   comments on, one issue labelled `property-search` with the seed, the
   failing tests and the run's link. Add it to `tools/ci-jobs.ron` if that
   file lists scheduled jobs.
5. wasm32: read what the pinned wasmtime's `run -S help` offers. If it can
   make a guest's random numbers the same on each run, set that in
   `determinism`'s runner and show it by two runs that draw the same cases.
   If not, change nothing and say in `ci.yml`'s comment that this job still
   draws at random, but for the three pinned blocks.
6. Delete `speed_tests.txt` and `tests.txt` of `frame/onebit`. For each of
   their six cases, read the comment and either write the smallest buffer
   that shows it as a named `#[test]`, or note that a fresh random case
   covers it. `cargo xtask check-paths` (`crates/xtask/src/paths.rs`) then
   fails a line over 4,000 bytes in a `proptest-regressions` file, saying to
   write the case as a test (the longest left is 3,682 bytes, in
   `frame/transition/tests.txt`).
7. `docs/formats.md`, *Fuzzing* ("The random search is this job's alone") and
   `run-gates`' *When CI fails but local passes*: a CI failure of a property
   replays locally with the same variable.

## Acceptance criteria

- [ ] Two runs of one commit with the variable set draw the same cases. Show
      it with a test planted for the check that fails on 1 value in 2,000:
      it gives one verdict in 10 runs with the variable, and both verdicts
      without it (counts in the notes; the test is not committed).
- [ ] Guard (`AGENTS.md` rule 14): `check-workflows` fails `ci.yml` and
      `mutants.yml` with the variable removed (unit tests on fixtures).
- [ ] `property-search.yml` ran once by hand on the branch: the passes it
      made in 60 minutes and its link are in the notes. A planted failure
      opens the issue with a seed that reproduces it locally.
- [ ] The three pinned blocks still set `RngSeed::Fixed`.
- [ ] `frame/onebit`'s two regression files are gone, each case has its line
      in the notes, and `check-paths` fails a longer line.
- [ ] The notes say what step 5 found.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the new workflow rule on a workflow with, without and with a broken
  value, on one that runs no tests, and on a template's.
- Unit: `check-paths` on a short and on an over-long regression line.
- CI: two runs of the PR, and the search by hand.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, a `Guard:` line, and always a `Follow-ups:` line
naming the tickets it leaves or saying `Follow-ups: none`.)*
