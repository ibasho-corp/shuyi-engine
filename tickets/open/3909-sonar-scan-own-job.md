---
id: "3909"
title: "Coverage runs beside `web-render` again: the SonarCloud scan is a short job of its own that reads both coverage files"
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

The retro of PRs #720–#830 (2026-12-04) found that #826 (ticket 3598,
the web shell's JS coverage) made `coverage` wait for `web-render`.
`.github/workflows/ci.yml:1773` now reads `needs: [changes,
web-render]` (`ci.yml:1881` on 2026-12-14), because the job's SonarCloud
scan reads the JS coverage that `web-render` uploads (`js-coverage`,
`ci.yml:676` on 2026-12-14). The scan is one
step. The `cargo llvm-cov` run before it, which takes 11 to 20 minutes,
waits for `web-render` too, though it needs nothing from it.

These are CI's two longest code jobs. `tools/ci-jobs.ron` gives
`web-render` 1657 seconds (line 51) and `coverage` 671 (line 26). On
#826's own run, `web-render` ran 06:36:16–07:01:52 UTC on 2026-12-04, and
`coverage` started at 07:01:55 and ended at 07:21:46. On that run, the
critical path went from about 26 minutes (`web-render` alone) to about
46. #775 (3593) had just cut the job count. Its ledger check (`cargo
xtask ci-jobs --check`, ADR-0188) judges each job's own length and
cannot see a chain like this.

Only the scan needs both files. A job of its own, after both, keeps the
JS coverage and costs a scan's minute or two instead of 20.

**Either order with 3910:** if 3910 is done, the scan's
`continue-on-error` and its warning step are in `coverage`. Move them
into the new `sonar` job unchanged, and leave the corrupt-profile retry
in `coverage`. If not, nothing to do (3910 puts them in `sonar` if this
is done).

**Measured again on 2026-12-11** (PR #860, CI run 48717782882):
`web-render` ended at 05:35:16, 31.7 minutes in; `coverage` started at
05:35:19 and ran 14.6 minutes ("Generate coverage report" 10.5, the
Clippy report 1.8, the scan 1.6). That chain, about 46 minutes, was the
run's critical path.

**From 3502 (done):** the tutorial's ten web builds left `web-render`
for a job of their own, `web-tutorial`. On PR #978's run 49461183848
(2026-12-15) `web-render` took 11.2 minutes and `coverage` started 11.5
minutes in, against 22.3 and 23.5 on `main`'s run 49443265461; the
chain ended 33.5 minutes in. `web-render`'s steps left (the examples'
boots, the packed export, the plan, the render card) take about 10
minutes, so `coverage` still waits that long.

**Measured again on 2026-12-14** (the retro of PRs #838–#941):
`coverage` still waits, `ci.yml:1881` reading `needs: [changes,
web-render]`. Of the 46 full PR runs (runs that ran `test
(windows-latest)`) that succeeded from 2026-12-12 18:00 UTC, after the
batch of CI-speed PRs (3923, 3925, 3932 and others), `coverage` was the
last job to finish in 29 (`sound-parity / sound-parity` in 13). The
batch cut the median runner minutes of a full run from 400 to 341
(15%), but its median wall time only from 57 to 55 minutes (49 full runs
before 2026-12-11 19:00 against those 46; each run's `createdAt` to
`updatedAt`, its jobs from the jobs API): this chain is what holds it.

**Either order with 4206:** if 4206 is done, the coverage job's chain is one more chain its critical-path check reads; if not, nothing to do.

**Either order with 4207:** if 4207 is done, `web-render`'s loop also holds the `NOTICES.txt` needle checks; keep them when moving coverage; if not, 4207 moves them into `web-render`.

## Nick input

None.

## Scope

**In:**
- `coverage` gets `needs: changes` and `if:
  needs.changes.outputs.code == 'true'`. It writes `lcov.info` and
  `clippy.json` as today, and uploads them as the artifact
  `rust-coverage`. It runs no scan.
- A new job `sonar`: `needs: [changes, coverage, web-render]`, `if: ${{
  !cancelled() && needs.changes.outputs.code == 'true' }}`. It checks out
  with `fetch-depth: 0` (the scan reads the history), downloads
  `rust-coverage` and `js-coverage` (each `continue-on-error`, as today's
  JS download is), and runs the same `SonarSource/sonarqube-scan-action`
  pin under the same `SONAR_TOKEN` condition. `timeout-minutes: 10`. It
  builds nothing: no Rust toolchain, no cache.
- `ci-result`'s `needs` gains `sonar`. `tools/ci-jobs.ron` gets a `sonar`
  row with an `alone` reason (ADR-0188: it waits for two jobs no host
  shares). `gates.rs` moves the scan from the `coverage` gate's
  `ci_only` text to a `sonar` gate (ci-only), so
  `every_ci_job_is_a_gate_with_its_filter` passes.
- The comments above `coverage` (`ci.yml:1873-1878` on 2026-12-14) and the `run-gates`
  skill's *Coverage and SonarCloud* section say which job does what.

**Out (do not do):**
- What SonarCloud reads (`sonar-project.properties`), and the JS tests
  themselves (3598, done).
- The corrupt-profile retry and the scan's outage handling: 3910.
- `web-render`'s own length.

## Implementation steps

1. Edit `ci.yml`'s `coverage` job as the Scope says, with an
   `actions/upload-artifact` step at the same pin `web-render` uses
   (`if: always()`, `if-no-files-found: ignore`).
2. Add the `sonar` job after `coverage`, with its pinned actions,
   `permissions` no wider than `coverage`'s, and its comment.
3. `ci-result`'s `needs`, the ledger row, and the gate in
   `crates/xtask/src/gates.rs`. Run `cargo xtask ci-jobs --check` and
   `cargo test -p xtask`.
4. The `run-gates` section. Then `pwsh -File
   scripts/sync-agent-skills.ps1`.
5. On the PR's own run, read the start and end of `web-render`,
   `coverage` and `sonar`, and the SonarCloud analysis for the PR (both
   the Rust and the JS coverage shown). Put both in the notes.

## Acceptance criteria

- [ ] On a code PR's run, `coverage` starts within a minute of `changes`
      and before `web-render` ends (times in the notes).
- [ ] `sonar` runs after both and scans with the Rust and the JS
      coverage; SonarCloud shows both for the PR (link in the notes).
- [ ] A failed `web-render` still lets `sonar` scan the Rust coverage.
- [ ] `cargo xtask ci-jobs --check` and `cargo test -p xtask` pass;
      zizmor passes on `ci.yml`.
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
