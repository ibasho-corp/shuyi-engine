---
id: "3990"
title: CodeQL analyses each piece of the engine's Rust once, and the Windows tests run in two legs
type: infra
milestone: After MVP
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: in-progress
blocked_by: []
nick_input: none
completed:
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

- [ ] `codeql / analyze (rust)`'s log lists no ignored manifest, and its
      median over 5 runs is 14 minutes or less.
- [ ] Each Windows test leg's median over the same runs is 7 minutes or
      less, and the two legs run every test the one leg ran: their
      `Starting N tests` add to the one leg's N on the same commit.
- [ ] The doctests run once on each system.
- [ ] `cargo xtask check-workflows` and `cargo test -p xtask gates`
      pass (the `test` gate keeps its job).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- CI: the medians above, and a run where a test fails in one Windows
  leg and fails that leg (a scratch commit, dropped after; its run named
  in the notes).

## Progress

- Steps 1, 2 and 4 written: the CodeQL `paths-ignore`, the four-leg `test` matrix, ADR-0225, `reference/code.md`. Next: push, read the CodeQL log's manifests and the legs' test counts, measure.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
