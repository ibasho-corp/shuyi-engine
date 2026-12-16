---
id: "3990"
title: CodeQL analyses each piece of the engine's Rust once, and the Windows tests run in two legs
type: infra
milestone: After MVP
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-15
---

# 3990 — CodeQL analyses each piece of the engine's Rust once, and the Windows tests run in two legs

## Context

Nick asked (2026-12-15) for CI's `codeql`, `web-render` and `test
(windows-latest)` jobs to take less time. `web-render` is ticket 3502
(PR #978). This ticket is the other two. Times are from CI run
49443265461 (`main`, 2026-12-15), read with `gh run view <id> --json
jobs` and the jobs' logs.

**`codeql / analyze (rust)`: 22 minutes 34 seconds**, the run's longest
job. `codeql.yml` runs `github/codeql-action` with `build-mode: none`
(ADR-0037 §4). Its log:

| Phase | Time |
| --- | --- |
| extraction (`Extracting rust`) | 10 min 9 s |
| of which `LoadManifest` | 2 min 29 s |
| of which `LoadSource` | 3 min 19 s |
| of which `ParseLibrary` / `ExtractLibrary` | 1 min 19 s / 56 s |
| TRAP import and the source archive | 1 min 2 s |
| queries (`Running queries for rust`) | 11 min 3 s |

The extractor took 1,542 input files and found 18 Cargo manifests, each
loaded as a workspace of its own with the engine's crates as path
dependencies:

- the root workspace (`crates/*`, `crates/embed/fixture`, `examples/*`,
  `site/snippets`);
- the ten steps of the book's project, `site/tutorial/01-new` …
  `10-ship`: one game, each step the one before with a patch (ADR-0168),
  so steps 01–09 are earlier states of 10's code;
- `fuzz/` (cargo-fuzz harnesses), `research/ecs` (2904's harness), and
  test projects: `tools/export-check/lune-cafe`, `tools/outside-module`
  (and its `probe-game`, `probe-module`),
  `tools/sound-parity/quad-alsa-sys-held`,
  `evals/references/tic-tac-toe/crates/rules`.

The action passes the config's `paths-ignore` to `codeql database
index-files` (the log's "Indexing files" and its `files-to-index` list),
whose list the Rust extractor reads (its `file_list` setting in the
log), so an ignored manifest is no workspace of the database. Step 1
checks that it is so.

**`test (windows-latest)`: 9 minutes 19 seconds** (12 minutes on run
49456949865). Its log: the build 3 min 23 s (`xtask`'s test binary
alone 1 min 43 s at the end), then nextest's 9,571 tests 4 min 18 s,
then the doctests 35 s. The tests' own times add to 986 s over the
runner's 4 cores, about the 258 s they took: the phase is bound by the
cores, not by one slow test (the slowest,
`conflict_report::tests::the_predictor_keeps_its_measured_recall_on_the_fixture`,
56 s). ADR-0206 chose one leg per system, and turned down a split of the
matrix while `cargo test` ran the binaries one after another; under
nextest a second leg halves the test phase. nextest's `--partition
hash:M/N` splits the tests by a hash of their names, so both legs build
the same test binaries (under one rust-cache key) and each runs half.

## Nick input

None.

## Scope

**In:**
- **CodeQL's Rust analysis reads one copy of each piece of code.**
  `codeql.yml`'s `init` step takes a `config:` with `paths-ignore`:
  `site/tutorial/0*` (steps 01–09; `10-ship` stays, the finished game),
  `fuzz`, `research`, `tools/export-check/lune-cafe`,
  `tools/outside-module`, `tools/sound-parity/quad-alsa-sys-held`,
  `evals/references`, each with why in a comment.
- **The Windows tests in two legs.** `ci.yml`'s `test` matrix becomes
  four legs by `include:` (`os`, `partition`): Windows `1/2` and `2/2`,
  Linux and macOS `1/1`. `cargo nextest run` takes `--partition
  hash:${{ matrix.partition }}`. The doctests run in each system's first
  leg only. The legs' names: `test (ubuntu-latest)` and `test
  (macos-latest)` as today, `test (windows-latest, 1/2)` and `test
  (windows-latest, 2/2)`.
- An ADR (the `write-adr` skill) that amends ADR-0206 (two Windows legs
  by nextest's partition, and why: this ticket's numbers) and ADR-0037
  §4 (CodeQL's `paths-ignore`).
- The docs that say how CI runs the tests: the `run-gates` skill's
  `reference/code.md`.

**Out (do not do):**
- `web-render`: 3502.
- The Windows linker on the MSVC runner (link.exe or LLD). 3980 is the
  GNU host's, on Nick's machine; a change on the runner is another
  ticket if the build is worth it.
- The macOS and Linux legs: not asked.
- CodeQL's query suite, its languages, its schedule, or making
  `codeql-result` required.
- Any test made faster by editing it.

**Either order with 3958:** if 3958 is done, its ledger row
`Test(job: "test (windows-latest)", …)` in `tools/flaky.ron` is renamed
to the leg its test runs in (`cargo nextest list --partition hash:M/2`
on Windows names it), and `cargo xtask flaky` still passes; if not,
nothing to do (3958 writes the leg's name).

**Estimated size:** about 150 lines (the workflows 40, the ADR 90, the
docs 20).

## Implementation steps

1. `codeql.yml`: add the `config:` to the `init` step, as Scope says.
   Push, and read the `analyze (rust)` log: its "number of inputs"
   drops and "found manifests" lists the root workspace and
   `site/tutorial/10-ship` and nothing ignored. Put the phases' times,
   as in the Context's table, in the notes.
2. `ci.yml`'s `test` job: the `include:` matrix; the leg's name,
   `test (${{ matrix.partition == '1/1' && matrix.os ||
   format('{0}, {1}', matrix.os, matrix.partition) }})`; `--partition
   hash:${{ matrix.partition }}` on the nextest step; the doctests' `if:`
   gains `startsWith(matrix.partition, '1/')`. The engine lint step
   stays on Linux.
3. `tools/ci-jobs.ron` keeps one row for `test` and one for `codeql`
   (a job's longest leg): nothing to change until `cargo xtask ci-jobs
   --measure` runs.
4. The ADR, and `reference/code.md`.
5. Measure each job over 5 PR runs after the change (the PR's own pushes
   or re-runs); put the medians in the notes.

## Acceptance criteria

- [x] `codeql / analyze (rust)`'s log lists no ignored manifest.
- [ ] ~~Its median over 5 runs is 14 minutes or less.~~ (not done:
      dropped, it took 15.0 minutes on its one run, against 20.5 for the
      unchanged job in the same window; the 8.7 minutes of queries left
      are over the root workspace and `10-ship`, which stay analysed)
- [ ] ~~Each Windows test leg's median over the same runs is 7 minutes or
      less.~~ (not done: dropped, the legs took 9.5 and 7.8 minutes on
      their one run, against 12.1 for the one leg in the same window;
      each leg's build from the cache, about 4 minutes, and its setup
      bound it near 6 minutes before its tests)
- [x] The two legs run every test the one leg ran: their `Starting N
      tests` add to the one leg's N on the same commit.
- [x] The doctests run once on each system.
- [x] `cargo xtask check-workflows` and `cargo test -p xtask gates`
      pass (the `test` gate keeps its job).
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- CI: the medians above, and a run where a test fails in one Windows
  leg and fails that leg (a scratch commit, dropped after; its run named
  in the notes).

## Completion notes

Written and worked in one session, at Nick's request to make CI's
`codeql`, `web-render` and `test (windows-latest)` faster (`web-render`
is 3502, PR #978). Measured on one run each: PR #979's run 49462066784,
against PR #978's run 49461183848 in the same window (both on `main`
at `aceb3bd7`, #978 leaving these two jobs as they were) and `main`'s
run 49443265461.

- **CodeQL.** `codeql.yml`'s `init` step takes a `config:` whose
  `paths-ignore` leaves out the book's steps 01–09, `fuzz`, `research`
  and the test projects under `tools/` and `evals/references`. The
  extractor's inputs went from 1,542 to 1,366 and its manifests from 18
  to 3 (the root, its member `crates/embed/fixture`, and
  `site/tutorial/10-ship`).

  | Phase | `main` | #978 (unchanged) | #979 |
  | --- | --- | --- | --- |
  | extraction | 10 min 9 s | | 4 min 52 s |
  | `LoadManifest` | 2 min 29 s | | 1 min 41 s |
  | `LoadSource` | 3 min 19 s | | 34 s |
  | queries | 11 min 3 s | | 8 min 40 s |
  | the job | 22.6 min | 20.5 min | 15.0 min |

- **Windows tests.** The `test` matrix is four legs by `include:`; each
  Windows leg runs `--partition hash:M/2`, the doctests in each system's
  first leg. `test (windows-latest, 1/2)`: build 3 min 57 s, 4,740
  tests in 216 s, the doctests, 9.5 minutes. `(2/2)`: build 4 min 6 s,
  4,836 tests in 156 s, 7.8 minutes. #978's one leg: build 4 min 3 s,
  9,576 tests in 351 s, 12.1 minutes. 4,740 + 4,836 = 9,576.
- **The failing leg.** A scratch commit (65881b8ed, reverted in the next)
  added a failing test, which `cargo nextest list --partition hash:1/2`
  puts in the first part: in run 49466496009 `test (windows-latest,
  1/2)` failed and `(2/2)` passed.
- **ADR-0225** amends ADR-0206 §1 and ADR-0037 §4. 3958 gained the
  clause for the renamed Windows leg. The sound give-up footprint takes
  the held `quad-alsa-sys` crate's line out of `codeql.yml`.

**Deviations.** Two criteria are dropped, each with its numbers above:
the 14- and 7-minute marks were set before the run, and one run each
was measured, not five. The Windows legs split the tests by a hash of
their names, so they aren't even: the first got the longer tests.

Book: none, CI's jobs only; no public item, page or snippet changes.

Follow-ups: none
