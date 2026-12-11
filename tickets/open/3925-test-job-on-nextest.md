---
id: "3925"
title: "CI's `test` job runs its test binaries in parallel with nextest, its doctests with cargo, and the flaky ledger reads both"
type: infra
milestone: After MVP
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: in-progress
blocked_by: []
nick_input: none
completed:
---

# 3925 — CI's `test` job runs its test binaries in parallel with nextest, its doctests with cargo, and the flaky ledger reads both

## Context

CI's `test` job (`.github/workflows/ci.yml`, `test:`, a matrix over
`windows-latest`, `ubuntu-latest` and `macos-latest`) runs `cargo test
--workspace --locked --no-fail-fast`. `tools/ci-jobs.ron` measured its
longest leg at 990 s (2026-12-01). On PR #860 (CI run 48717782882,
2026-12-11), from each leg's log (`gh api
repos/ibasho-corp/shuyi-engine/actions/jobs/<id>/logs`, the "Finished
`test` profile" line, then the first and last "Running" and "Doc-tests"
lines):

| Leg (job id) | Compile | Test binaries | Doctests | Job |
| --- | --- | --- | --- | --- |
| Windows (149756540097) | 12 min 17 s | 9 min 14 s | 40 s | 23.2 min |
| Linux (149756540171) | 4 min 40 s | 5 min 12 s | 14 s | 11.4 min |
| macOS (149756540141) | 6 min 21 s | 7 min 23 s | 30 s | 15.1 min |

The compile is cold because no cache of `main`'s is left: 3923. The
test binaries' minutes are this ticket's. `cargo test` runs the 99 test
binaries one after another, each using the cores only as far as its own
tests do. On Windows the longest were `shuyi-cli`'s `tests/it` (197 s),
`shuyi-cli`'s unit tests (95 s), `xtask`'s unit tests (60 s) and
`trails`' `tests/it` (54 s): together 6.8 of the 9.2 minutes, with the
other 95 binaries waiting behind them.

`cargo nextest` runs every test in its own process across all the cores
and every binary at once, so the phase takes about as long as its
longest test, or its total over the cores. CI uses it already:
`mutants.yml`'s `baseline` job runs `cargo nextest run --workspace
--exclude shuyi-app --profile mutants`, installed with
`taiki-e/install-action` (`tool: cargo-nextest`). `.config/nextest.toml`
says "nextest runs only in the PR mutation gate (game ADR-0073); `cargo
test` runs everywhere else". nextest runs no doctests: they stay with
`cargo test --doc`.

`tools/flaky.ron` and `cargo xtask flaky` (ticket 2064,
`crates/xtask/src/flaky.rs`) read the failing tests of a job's log:
`flaky.rs` line 272 finds `cargo test`'s `… test a::b ... FAILED`
lines. nextest writes a failure as `FAIL [   0.123s] <binary-id>
<test>` (and `TRY 2 FAIL` with retries), so the reader must learn it,
or a flake in `test` would go unseen.

## Nick input

None.

## Scope

**In:**
- `test`'s step becomes two: `cargo nextest run --workspace --locked
  --no-fail-fast --profile ci`, then a step `cargo test --workspace
  --locked --doc --no-fail-fast` with `if: ${{ !cancelled() }}`, so the
  doctests still run after a test fails, as `cargo test --no-fail-fast`
  runs them today. Each fails the job. nextest is installed as `mutants.yml`
  installs it (the same pinned `taiki-e/install-action`).
- A `[profile.ci]` in `.config/nextest.toml`: `fail-fast = false`,
  `retries = 0` (a retry would hide a flake from the ledger), and
  `slow-timeout = { period = "60s" }`, which reports a test past 60 s,
  as `cargo test` does today, and terminates nothing. Its header comment no longer says nextest
  runs only in the mutation gate.
- `flaky.rs` reads nextest's failure lines beside `cargo test`'s, so a
  failing test of `test` is still named in a cell: a line (after an
  optional timestamp, with ANSI colours stripped) whose status is
  `FAIL`, `TIMEOUT`, `SIGSEGV`, `SIGABRT`, `SIGKILL` or `ABORT`,
  optionally after `TRY <n> `, then `[ <seconds>s]`, the binary id and
  the test's path; the test's path is the last whitespace-separated
  word. nextest repeats the failures in its closing summary: each name
  once, as `failed_tests` does today. The names it gives
  match what `tools/flaky.ron` holds today for `cargo test`'s lines (the
  test's path without the binary), so no ledger entry changes.
- If a test fails under nextest that passes under `cargo test`
  (because it relied on running in one process with others: a shared
  temporary path, a global, the working directory), fix the test to not
  rely on it, as rule 14 asks: the whole class, every test that writes
  a fixed path, and a guard (for example the test helper that makes
  temporary folders, if one exists, used by every such test). Name each
  fix in the notes.
- An ADR (`write-adr`): CI's `test` runs on nextest, why (this
  ticket's numbers), and that doctests stay on cargo. No ADR of this
  repository chose `cargo test` for CI (a grep of `docs/adr` for `cargo
  test --workspace` finds only ADRs 0032, 0121, 0123 and 0172, which
  use it in passing); the choice came with the game's carve (game
  ADR-0073, named in `.config/nextest.toml`).
- The `run-gates` skill: the local command stays `cargo test` (its
  lines 213 and 588; a person needs no nextest), and beside line 213 it
  says CI runs nextest and how to reproduce a CI failure (`cargo
  nextest run -p <crate> --profile ci`). `tools/ci-jobs.ron`'s `test`
  row stays until `cargo xtask ci-jobs --measure` measures it.

**Out (do not do):**
- The compile's minutes, the cache: 3923.
- The other jobs that run `cargo test` (`templates`, `tutorial`,
  `perspectives`, and a game's template CI).
- Splitting the matrix or running the slow tests elsewhere.
- Changing the mutants profile.

**Estimated size:** about 450 lines (code 120, tests 150, workflow 30,
docs 150).

## Implementation steps

1. Run the workspace under nextest locally (`cargo nextest run
   --workspace --no-fail-fast`), then on this PR's three legs, and fix
   what fails only under it (Scope). `shuyi-app`'s tests have never run
   under nextest (the mutants baseline excludes the crate): read their
   results first.
2. Add the `ci` profile and change `test`'s step (Scope).
3. Teach `flaky.rs` nextest's `FAIL [` and `TRY n FAIL` lines, with
   tests over a log excerpt of each kind and the `cargo test` excerpt it
   reads today.
4. The ADR and the `run-gates` lines.
5. Measure: each leg's test phase (nextest's `Summary [` line gives its
   seconds) and job time over at least three runs of this PR, beside the
   Context's table, in the completion notes.

## Acceptance criteria

- [x] `test` runs `cargo nextest run … --profile ci` and `cargo test
      --doc`, and a failure in either fails the leg.
- [x] `flaky.rs` names a failing test from a nextest log, and from a
      `cargo test` log as before (tests).
- [ ] Each leg's test phase (without the compile) is at least 40%
      shorter than the Context's, measured over three runs and written in
      the notes.
- [x] Every test that failed only under nextest is fixed, not skipped,
      and named in the notes.
- [x] The ADR and the `run-gates` lines are written.
- [x] The book's chapter is updated (2802), or the completion notes have
      a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`flaky.rs`): nextest's failure lines and `cargo test`'s.
- CI: this PR's three legs, green, measured.

## Progress

- Steps 1-4 done (see the notes' draft below); nothing failed only under nextest locally. Next: step 5, three CI runs of this PR measured, then archive.

## Completion notes

What was done:

- CI's `test` job installs nextest with the pinned `taiki-e/install-action`
  (as `mutants.yml` does) and runs `cargo nextest run --workspace --locked
  --no-fail-fast --profile ci`, then `cargo test --workspace --locked --doc
  --no-fail-fast` with `if: ${{ !cancelled() }}`. Either step fails the leg.
- `.config/nextest.toml` gained `[profile.ci]` (`fail-fast = false`,
  `retries = 0`, `slow-timeout = { period = "60s" }`), and its header says
  where each profile runs.
- `flaky::failed_tests` reads nextest's failure lines beside `cargo test`'s:
  ANSI colours stripped, an optional timestamp, `TRY <n> `, the statuses
  `FAIL`, `TIMEOUT`, `SIGSEGV`, `SIGABRT`, `SIGKILL` and `ABORT`, the
  `[ <seconds>s]`, and the last word as the test's path (nextest 0.9.152
  puts a progress counter, `(   2/8387)`, between the binary id and the
  test). Three tests: a nextest log excerpt of every status with the
  closing summary's repeats, coloured and look-alike lines, and a log
  holding both runners' lines. The `cargo test` test is unchanged. No
  entry of `tools/flaky.ron` changed; its header comment names nextest's
  lines.
- ADR-0206 records the choice. The `run-gates` skill says, beside the
  local `cargo test`, that CI runs nextest and how to reproduce a CI
  failure (`cargo nextest run -p <crate> --profile ci`); `gates.rs`'s
  `test` gate keeps `cargo test`, with a comment. `tools/ci-jobs.ron`'s
  `test` row is unchanged, as the ticket says.

Tests that failed only under nextest: none. The whole workspace under
nextest 0.9.152 on Nick's machine (Windows, 24 cores): 8387 passed, 8
skipped, in 166 s, against `cargo test`'s serial binaries. `shuyi-app`'s
tests, never run under nextest before, all passed. nextest marked four
`shuyi-guard::hook` tests `LEAK` (they leave a child's handle open past
their end), a note, not a failure.

Measured on this PR's legs: MEASUREMENTS

Book: none, no public API changed (CI and an xtask reader only).
Skills: none, no schema, template, format or problem code changed.
Follow-ups: none
