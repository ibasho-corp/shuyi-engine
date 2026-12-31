---
id: "3909"
title: "Coverage runs beside `web-render` again: the SonarCloud scan is a short job of its own that reads the three coverage files"
type: infra
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3909 — Coverage runs beside `web-render` again

## Context

CI's `coverage` job (`.github/workflows/ci.yml:2117`) has `needs:
[changes, web-render, xtask-tests]`. Only its last step, the SonarCloud
scan, needs those two jobs: it reads the web shell's JS coverage
(`js-coverage`, from `web-render`, 3598) and xtask's (`xtask-coverage`,
from `xtask-tests`' Linux leg, 4240). The `cargo llvm-cov` run before it
needs nothing from them, and waits all the same. `sonar-project.properties`
names the three files the scan reads: `lcov.info`, `xtask.lcov` and
`target/web-check/js-coverage.lcov`.

The retro of PRs #720–#830 (2026-12-04) found the chain when #826 made it.
Measured since:

- 2026-12-14, the 46 full PR runs that succeeded from 2026-12-12 18:00
  UTC: `coverage` was the last job to finish in 29.
- 2026-12-22, over 4 runs: `web-render` took 15.7 minutes at most and
  `coverage` 17.5, of which 13.9 was the report. So the chain is up to
  about 33 minutes (15.7 + 17.5, an upper bound: the two maxima need not
  come from one run). The scan step took 1.6 minutes (one run).

With the scan in a job of its own, the chain is the longer of the two jobs
plus the scan's job, about 19 to 20 minutes (estimated from the same
times). The next chain is `export-linux` then `bench`, about 31 minutes at
most in those runs, so a run's whole time falls by a few minutes until
that one is cut too. A PR that runs the sound gates waits for them longer
than for either.

CI's job ledger (`cargo xtask ci-jobs --check`, ADR-0188) judges each
job's own length and can't see a chain.

**Either order with 3910:** if 3910 is done, the scan's
`continue-on-error` and its warning step are in `coverage`. Move them
into the new `sonar` job unchanged, and leave the corrupt-profile retry
in `coverage`. If not, nothing to do (3910 puts them in `sonar` if this
is done).

**Either order with 4206:** if 4206 is done, the coverage job's chain is one more chain its critical-path check reads; if not, nothing to do.

**Either order with 4207:** if 4207 is done, `web-render`'s loop also holds the `NOTICES.txt` needle checks; keep them when moving coverage; if not, 4207 moves them into `web-render`.

**The Clippy report goes, not moves.** `coverage` also runs
`cargo clippy --message-format=json > clippy.json` for the scan
(`ci.yml:2139-2141`). The `clippy` job (`ci.yml:128`) lints the same
workspace and targets with more features under `-D warnings`, so the
report of a green run is empty. The saved log of PR run 51211440969 shows
the scan importing LCOV and never naming Clippy (read by the audit). The
step took 45.6 s in that one run; dropping it shortens a run only while
`coverage` ends last.

Amended 2026-12-22 (audit): the scan's job also waits for `xtask-tests`
and downloads xtask's coverage, which the ticket was older than; the
Clippy report is dropped; and the facts for running the Linux tests once
are kept for its own ticket.

## Nick input

None.

## Scope

**In:**
- `coverage` gets `needs: changes` and `if:
  needs.changes.outputs.code == 'true'`. It writes and uploads `lcov.info`
  only, as the artifact `rust-coverage`. It runs no scan and downloads
  nothing. The step `Generate Clippy report for SonarCloud` and the line
  `sonar.rust.clippy.reportPaths` (`sonar-project.properties:12`) are
  deleted.
- A note in ADR-0017 section 1 (line 39), which says the job writes a
  Clippy JSON report.
- A new job `sonar`: `needs: [changes, coverage, web-render,
  xtask-tests]`, `if: ${{ !cancelled() && needs.changes.outputs.code ==
  'true' }}`. It checks out with `fetch-depth: 0` (the scan reads the
  history). It downloads `rust-coverage` and `xtask-coverage` to the root
  and `js-coverage` to `target/web-check/`, each `continue-on-error` as
  today's downloads are, with a `::warning::` that names one that is
  missing. It runs the same `SonarSource/sonarqube-scan-action` pin under
  the same `SONAR_TOKEN` condition. `timeout-minutes: 10`. It builds
  nothing: no Rust toolchain, no cache.
- `ci-result`'s `needs` and the `reuse` job's `JOBS` list gain `sonar`.
  `tools/ci-jobs.ron` gets a `sonar` row with an `alone` reason (ADR-0188:
  it waits for three jobs no host shares). `gates.rs` moves the scan from
  the `coverage` gate's `ci_only` text (line 737) to a `sonar` gate
  (ci-only), so `every_ci_job_is_a_gate_with_its_filter` passes.
- The words that say `coverage` scans say `sonar`: the comments above
  `coverage`, `web-render`, `web-tutorial` and `xtask-tests` in `ci.yml`,
  `sonar-project.properties`' first line, and the `run-gates` skill
  (`SKILL.md`'s table and `reference/coverage.md`).

**Out (do not do):**
- What SonarCloud reads (`sonar-project.properties`'s settings), but for
  the Clippy report's line, which goes; and the JS tests themselves (3598,
  done).
- The corrupt-profile retry and the scan's outage handling: 3910.
- `web-render`'s own length.
- **Running the Linux tests once.** A ticket of its own, which step 6
  writes. The `sonar` job here is right either way.

### The follow-up's facts: the Linux tests run once

Read on 2026-12-22. `test (ubuntu-latest)` runs `cargo nextest run
--workspace --exclude xtask` (`ci.yml:225`); `coverage` runs `cargo
llvm-cov --workspace --exclude shuyi-app --exclude xtask` (`ci.yml:2138`);
the mutants `baseline` runs `cargo nextest run --workspace --exclude
shuyi-app --profile mutants` (`mutants.yml:153`). The shards need only
`plan`, so `baseline` gates nothing. xtask already has the merged form
(`ci.yml:2207`).

The change:
1. The ubuntu leg of `test` runs `cargo llvm-cov nextest --no-report
   --workspace --exclude xtask --locked --no-fail-fast --profile ci`. A
   separate report step writes `lcov.info`, so a corrupt profile never
   fails the tests. `coverage` goes.
**From 3547 (done):** the shards' `pr` job runs only when
`needs.baseline.result == 'success'`: the new input's change lets it be
`skipped` too.

2. `mutants.yml` gets a boolean `baseline` input, default true, so games
   (3547) and dispatched runs keep it. `ci.yml` passes false, only on a
   run where `test` runs. `mutants-result` already accepts a skipped job.
3. The baseline alone proves that the tests pass under the 4 GiB cap
   (`mutants.yml:59-60`). Set that runner variable on the ubuntu leg's
   nextest step only, not on the doctests or the lint step.

What Linux loses, to state:
- Leave `SHUYI_WORKSPACE_TESTS` unset on this leg, because llvm-cov builds
  in another folder. 4251's guard test `on every leg` then drops ubuntu.
- `a_fight_draws_fast` is ignored under `cfg(coverage)`, so it runs only
  on Windows and macOS.
- The doctests and `shuyi lint` no longer reuse the test build: move them
  to `checks`, or count the cost.
- xtask's mutants take their unmutated proof from `xtask-tests`, which has
  no cap.

Its first step, on a scratch PR: time the merged leg, and measure the disk
and merge time of one `.profraw` per test process (try the `%8m` pool).
Drop the plan past about 20 minutes.

Gain, an estimate from the auditors' means (`test` 10.1 minutes,
`coverage` 13.4, `baseline` 12.7): about 36 job-minutes become about 21,
so about 15 are saved on a PR with mutants and 5 to 8 without, less with
4251's rebuild gone. ADR-0206 and ADR-0017 need an amending ADR; ADR-0207
§2 names the baseline.

## Implementation steps

First, filter the project's issues in SonarCloud by external Clippy rules.
If any exist, find which run made them before deleting the report.

1. Edit `ci.yml`'s `coverage` job as the Scope says, with an
   `actions/upload-artifact` step at the same pin `web-render` uses
   (`if: always()`, `if-no-files-found: ignore`).
2. Add the `sonar` job after `coverage`, with its pinned actions,
   `permissions` no wider than `coverage`'s, and its comment.
3. `ci-result`'s `needs`, `reuse`'s `JOBS`, the ledger row, and the gate
   in `crates/xtask/src/gates.rs`. Run `cargo xtask ci-jobs --check`,
   `cargo xtask check-workflows` and `cargo test -p xtask`.
4. The comments (the one above `coverage` still names a Clippy report),
   ADR-0017's note and the `run-gates` pages. Then `pwsh -File
   scripts/sync-agent-skills.ps1`.
5. On the PR's own run, read the start and end of `web-render`,
   `coverage` and `sonar`, and the SonarCloud analysis for the PR. Put
   both in the notes.
6. Write the follow-up ticket (`write-ticket`) from *The follow-up's
   facts*, with `blocked_by` 3909, 3910 and 4251.

## Acceptance criteria

- [ ] On a code PR's run, `coverage` starts within a minute of `changes`
      and before `web-render` ends (times in the notes).
- [ ] `sonar` runs after `coverage`, `web-render` and `xtask-tests`, and
      its log names `lcov.info`, `xtask.lcov` and `js-coverage.lcov`.
- [ ] SonarCloud shows the engine's, xtask's and the JS coverage for the
      PR, each as before, and the same issue count (link in the notes).
- [ ] The `coverage` job's log has no `Checking` lines, and no file names
      `clippy.json`.
- [ ] The follow-up ticket for running the Linux tests once is filed.
- [ ] A failed `web-render` or `xtask-tests` still lets `sonar` scan the
      engine's coverage, with a warning naming the missing file.
- [ ] `cargo xtask ci-jobs --check`, `cargo xtask check-workflows` and
      `cargo test -p xtask` pass; zizmor passes on `ci.yml`.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `gates.rs`'s `every_ci_job_is_a_gate_with_its_filter` and
  `ci_jobs.rs`'s ledger check pass with the new job.
- Integration: the PR's own CI run (step 5).

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
