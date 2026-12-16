# ADR-0225: CodeQL reads each piece of the engine's Rust once, and the Windows tests run in two legs

- **Status:** Accepted
- **Date:** 2026-12-15
- **Related tickets:** 3990
- **Amends:** ADR-0206 §1 (the Windows leg's tests in two partitions); ADR-0037 §4 (CodeQL ignores the copies and test projects)
- **Governs:** `.github/workflows/codeql.yml`, `.github/workflows/ci.yml`

## Context

Read from CI run 49443265461 (`main`, 2026-12-15); ticket 3990's
Context has the tables.

- `codeql / analyze (rust)` took 22.6 minutes, the run's longest job:
  10 minutes of extraction and 11 of queries. With `build-mode: none`
  the Rust extractor loads each Cargo manifest it finds as a workspace
  of its own, the engine's crates again under each: 18 of them, of
  which ten are the steps of the book's project (each the next one's
  code at an earlier step, ADR-0168) and seven are harnesses and test
  projects (`fuzz`, `research/ecs`, four under `tools/`, an eval's
  reference game). None ships.
- `test (windows-latest)` took 9 to 12 minutes: a 3.4-minute build,
  then 9,571 tests in 4.3 minutes, whose own times add to 986 seconds
  over the runner's four cores. ADR-0206 turned down splitting the
  matrix while `cargo test` ran the binaries one after another, so a
  second leg would have waited on the same slow binaries. Under nextest
  the phase is bound by the cores, and a second leg halves it.

## Decision

1. **CodeQL's `paths-ignore`** (`codeql.yml`'s `init` step, a `config:`):
   `site/tutorial/0*` (the steps before `10-ship`, which stays),
   `fuzz`, `research`, `tools/export-check/lune-cafe`,
   `tools/outside-module`, `tools/sound-parity/quad-alsa-sys-held` and
   `evals/references`. The action hands the list to `codeql database
   index-files`, whose file list the Rust extractor reads, so none of
   them is a workspace of the database. A new workspace outside the
   root's is analysed until it is added here, with why.
2. **Two Windows legs.** `ci.yml`'s `test` matrix is four legs by
   `include:`: Windows `1/2` and `2/2`, Linux and macOS `1/1`. Each runs
   `cargo nextest run … --partition hash:<partition>`, so each builds
   every test binary (one cache key) and runs the tests whose names hash
   to it. The doctests run in each system's first leg. The legs are
   named `test (windows-latest, 1/2)`, `test (windows-latest, 2/2)`,
   `test (ubuntu-latest)` and `test (macos-latest)`.

## Consequences

- CodeQL no longer reports a finding in code that only an ignored path
  holds: an earlier step of the book, a fuzz harness, a test project.
  The engine's crates, its examples and the finished tutorial game are
  analysed as before.
- A second Windows runner builds the workspace again; the build is
  under four minutes from the cache, and the runner minutes of a public
  repository cost nothing.
- A flaky test's ledger row names the leg its test runs in.

## Alternatives considered

- **A CodeQL leg per workspace, or a narrower query suite:** more
  runners for the same work, or fewer checks of the engine's code.
- **`paths` listing what to analyse:** a new engine crate would need
  adding by hand, where a new test project analysed by mistake costs
  only time.
- **A nextest archive built once and run in two legs:** the test
  binaries are gigabytes on Windows, and uploading them costs about
  what a build from the cache does.
- **More test threads than cores:** the tests that spawn `cargo` and
  `git` would wait on each other's I/O, and the timing tests could
  flake; not measured.
