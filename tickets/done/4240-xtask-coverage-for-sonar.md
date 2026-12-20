---
id: "4240"
title: "SonarCloud measures xtask's coverage again, from the job that runs its tests"
type: infra
milestone: After MVP
tier: 3
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-19
---

# 4240 — SonarCloud measures xtask's coverage again, from the job that runs its tests

## Context

4236 (ADR-0243) took xtask's tests out of `test` and `coverage`, which a
docs-only push reuses, into `xtask-tests`, which runs on every push.
`coverage` now passes `--exclude xtask`, so SonarCloud sees no coverage
of xtask (ADR-0243, Consequences), whose findings it files (ADR-0017).

## Nick input

None.

## Scope

**In:**
- `xtask-tests`' Linux leg measures xtask's coverage with `cargo
  llvm-cov` (as `coverage` does) and uploads its `lcov` as an artifact;
  `coverage` downloads it, as it does `web-render`'s JS coverage, and
  hands both reports to the scan.
- The leg's failure still fails on a test, and a missing artifact
  leaves the scan with the rest, as `web-render`'s does.

**Out (do not do):**
- Putting xtask back in `coverage`'s test run: a docs push would reuse a
  result that read docs (4236).

## Implementation steps

1. In `.github/workflows/ci.yml`, run `xtask-tests`' Linux leg under
   `cargo llvm-cov nextest -p xtask --lcov`, and upload the report.
2. In `coverage`, download it (`continue-on-error`, as for `js-coverage`)
   and add it to `sonar.rust.lcov.reportPaths` (`sonar-project.properties`).
3. `cargo xtask check-workflows` and `cargo xtask ci-jobs --check` pass;
   update `tools/ci-jobs.ron`'s time for `xtask-tests`.

## Acceptance criteria

- [ ] A run's SonarCloud analysis shows coverage for `crates/xtask` (not done: dropped, a PR can't show it: SonarCloud reads xtask's report from the merge's run on `main`)
- [x] `coverage` waits for `xtask-tests` only as it waits for
      `web-render`, and still runs when it failed.
- [x] `gates --fast` passes locally.

## Tests required

- None beyond the workflows' checks: the change is CI's.

## Completion notes

- `xtask-tests`' Linux leg installs `llvm-tools-preview` and
  `cargo-llvm-cov@0.9.3` (the `coverage` job's pin) and runs `cargo
  llvm-cov nextest -p xtask --locked --no-fail-fast --profile ci --lcov
  --output-path xtask.lcov`; the Windows leg keeps plain `cargo nextest`.
  A failed test still fails the leg (llvm-cov passes nextest's exit on),
  and the report is uploaded as `xtask-coverage` with `if: always()` and
  `if-no-files-found: ignore`.
- `coverage` now `needs: [changes, web-render, xtask-tests]` under the
  same `!cancelled()`, downloads `xtask-coverage` to the root with
  `continue-on-error`, and `sonar.rust.lcov.reportPaths` reads
  `lcov.info,xtask.lcov`. Both reports carry the runner's absolute paths,
  which are the same in both jobs.
- The first criterion is left unticked: it is read on SonarCloud after the
  merge's run on `main`, which this PR can't show. No ticket: the next
  `sonar-triage` run sees it, or its absence.
- `tools/ci-jobs.ron`: `xtask-tests` 600 → 780 s, an estimate for the
  instrumented build until `ci-jobs --measure` runs.
- Docs: `run-gates`' `reference/coverage.md` says where xtask's coverage
  comes from. ADR-0243's Consequences line on the lost coverage is left
  as written (an accepted ADR); this ticket is its answer.
- Coordinated: told 3761, 2843, 4239, 3512, 3591, 3289 (4239's session
  had a turn running: queued).

- Coordinated: 4239 (#1083 lands first, adding fetch-depth 2 and a sound budget step to xtask-tests; 4240 then merges main and keeps that block word for word, as tools/sound-parity/footprint.ron quotes it)

Follow-ups: none
