---
id: "4748"
title: "CI plays Hello, Grid in three jobs through the reusable playtest workflow, and the split's real run is checked"
type: infra
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["4573"]
nick_input: none
completed:
---

# 4748 — A real run of the split playtest

## Context

4573 gave the reusable `playtest.yml` its `jobs` input
([ADR-0299](../../docs/adr/0299-a-playtests-part-leaves-its-job-as-a-report.md)).
Its tests run the workflow's scripts over saved reports, and compare one
job's end with three's. They run no job on GitHub, as 4573 was worked
overnight with no run to be started. CI's own `playtest` job calls the
workflow with one job, so nothing yet runs the split for real. What the
tests can't show:

- the artifacts' upload and download, by their names and paths;
- `playtest` running after a `play` job that failed or ran out of time;
- a caller's job that needs the workflow's, when `play` was skipped
  (`jobs: 1`);
- how long three jobs take beside one.

## Nick input

None.

## Scope

**In:**
- `.github/workflows/ci.yml`'s `playtest` job passes `jobs: 3`, or a second
  call does, by what the first run costs; `tools/ci-jobs.ron` follows.
- On the pull request's branch, one run each, then taken out: a part whose
  command fails, and one past its `timeout-minutes`. Each must fail
  `playtest`, naming the part.
- What a run shows wrong in `playtest.yml`, fixed here with a test.

**Out (do not do):**
- Another way to split, or a shared build (ADR-0299).

## Implementation steps

1. Set `jobs: 3` in the call in `ci.yml`, push, and read the run: the
   `play` jobs, the artifacts, the summary beside the last run of one job.
2. Check that `ci-result` and what needs `playtest` ran as before, with
   `jobs: 3` and without.
3. The two failing runs, then take them out.
4. Decide between `jobs: 3` in the one call and a second call.

## Acceptance criteria

- [ ] The notes link a run with `jobs: 3` and give its wall time beside one job's.
- [ ] The notes link a run where a failed part, and one out of time, fail `playtest` naming the part.
- [ ] CI runs the split on every pull request that changes `playtest.yml`.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Integration: the runs above.
- Unit: a test in `crates/cli/src/contract/playtest/tests/workflow.rs` for each fix.

## Completion notes

*(Filled in by the session that completes the ticket.)*
