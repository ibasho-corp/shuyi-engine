# ADR-0206: CI's `test` job runs the tests on nextest and the doctests on cargo

- **Status:** Accepted
- **Date:** 2026-12-11
- **Related tickets:** 3925 (this), 3923 (the cold compile, the cache),
  2064 (the flaky ledger), 3593 (the ledger of job times)
- **Governs:** `.config/nextest.toml`, `.github/workflows/ci.yml`,
  `crates/xtask/src/flaky.rs`, `.claude/skills/run-gates/SKILL.md`

## Context

CI's `test` job, a matrix over Windows, Linux and macOS, ran `cargo test
--workspace --locked --no-fail-fast`. On PR #860 (CI run 48717782882,
2026-12-11), read from each leg's log, its phases were:

| Leg | Compile | Test binaries | Doctests | Job |
| --- | --- | --- | --- | --- |
| Windows | 12 min 17 s | 9 min 14 s | 40 s | 23.2 min |
| Linux | 4 min 40 s | 5 min 12 s | 14 s | 11.4 min |
| macOS | 6 min 21 s | 7 min 23 s | 30 s | 15.1 min |

`cargo test` runs the 99 test binaries one after another, each using the
cores only as far as its own tests do. On Windows four binaries
(`shuyi-cli`'s `tests/it` 197 s and its unit tests 95 s, `xtask`'s unit
tests 60 s, `trails`' `tests/it` 54 s) took 6.8 of the 9.2 minutes, and
the other 95 waited behind them.

`cargo nextest` runs each test in its own process, across all the cores
and every binary at once, so the phase takes about as long as its
longest test, or its total over the cores. CI used it already, in the
mutation gate only (`mutants.yml`'s `baseline` and shards, game
ADR-0073), installed by the pinned `taiki-e/install-action`. No ADR of
this repository chose `cargo test` for CI: the choice came with the
game's carve. nextest runs no doctests.

The flaky ledger (`tools/flaky.ron`, `cargo xtask flaky`, ticket 2064)
names a failing test of a job from its log, and read only `cargo test`'s
`test a::b ... FAILED`.

## Decision

1. **The tests on nextest.** CI's `test` job runs `cargo nextest run
   --workspace --locked --no-fail-fast --profile ci`, installed as
   `mutants.yml` installs it.
2. **The doctests on cargo.** A second step runs `cargo test --workspace
   --locked --doc --no-fail-fast`, with `if: ${{ !cancelled() &&
   steps.tests.outcome != 'skipped' }}`, so the doctests run after a
   failing test as they did under `cargo test --no-fail-fast`, and not
   when the tests never ran because a setup step failed. Either step
   fails the leg.
3. **The `ci` profile** (`.config/nextest.toml`): `fail-fast = false`;
   `retries = 0`, because a retried pass would hide a flake from the
   ledger; `slow-timeout = { period = "60s" }`, which reports a test
   past 60 seconds, as `cargo test` did, and ends nothing. The three
   `shuyi-cli::it` tests that play hello-grid through `shuyi` build the
   game's tools with the game's own features, which differ from the
   workspace's test build in 22 units (about 170 s on a Windows runner).
   Run together, one builds while the other two wait on cargo's lock,
   each holding a test thread (the first run of PR #872). They form a
   test group of one thread, `hello-grid-build`, with a high priority,
   so they start first and only one holds a thread at a time.
4. **The ledger reads both runners.** `flaky::failed_tests` reads
   nextest's failure lines (each status nextest 0.9.152 writes for a test
   that didn't pass: `FAIL`, `FAIL + LEAK`, `XFAIL`, `LEAK-FAIL`,
   `TIMEOUT`, `ABORT`, a signal, and their short forms after `TRY <n>`) beside `cargo test`'s,
   and names the test by its path without the binary, as the ledger's
   `Test` cells hold it.
5. **Locally `cargo test` stays.** The local gate (`gates.rs`'s `test`)
   and the `run-gates` skill keep `cargo test`; a person needs no
   nextest. The skill says how to reproduce a CI failure under nextest
   (`cargo nextest run -p <crate> --profile ci`).
6. **Every test passes in its own process.** A test that relied on
   sharing a process with others (a global, the working directory, a
   fixed temporary path) is fixed, never skipped. The guard is the `test`
   job itself: such a test fails there.

CI's other jobs that run `cargo test` (`templates`, `tutorial`,
`perspectives`, a game's template CI) keep it: their time is in the
compile.

## Consequences

- The test phase of each leg is bounded by its slowest test or by its
  total over the runner's cores, not by its slowest binaries in a row.
  The measured times are in ticket 3925's completion notes.
- Each test pays a process start; a binary of many fast tests costs a
  little more, which the parallelism repays many times over.
- CI and a local run use two runners: a test that depends on running
  alone, or on sharing a process, can pass under one and fail under the
  other. The `run-gates` skill names the reproduction.
- The doctests compile again in their own step (cargo builds them per
  crate whatever the runner), as they did inside `cargo test`.

## Alternatives considered

- **Keep `cargo test`, raise `--test-threads`** — the binaries still run
  one after another; the slowest four took 6.8 of 9.2 minutes on Windows
  whatever each binary's threads.
- **Split the matrix or move the slow tests elsewhere** — more runners
  for the same work, and the slow binaries still serialize within a leg
  (ticket 3925's **Out**).
- **nextest with retries** — a retried pass is green with no trace in
  the ledger, against ticket 2064's rule that a re-run is
  never a pass with no trace.
- **nextest locally too** — one more tool for every person, for the same
  tests; the local gates are `--fast` anyway (ADR-0166).
