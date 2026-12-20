---
id: "4240"
title: "SonarCloud measures xtask's coverage again, from the job that runs its tests"
type: infra
milestone: After MVP
tier: 3
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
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

- [ ] A run's SonarCloud analysis shows coverage for `crates/xtask`.
- [ ] `coverage` waits for `xtask-tests` only as it waits for
      `web-render`, and still runs when it failed.
- [ ] `gates --fast` passes locally.

## Tests required

- None beyond the workflows' checks: the change is CI's.

## Completion notes
