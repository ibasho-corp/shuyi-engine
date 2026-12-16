---
id: "4212"
title: "The first burst of merges after 3905 is seen with a finished CI run each, with its queue time and a warm Windows cache"
type: infra
milestone: MVP
tier: 1
model: sonnet-5.5 / gpt-6.1-terra
effort: low
status: todo
blocked_by: ["3905"]
nick_input: none
completed:
---

# 4212 — The first burst of merges after 3905 is seen with a finished CI run each

## Context

Ticket 3905 (ADR-0235) made every run of `ci.yml`, and of the workflows
it calls (`codeql`, `fuzz`, `mutants`), a concurrency group of its own
(`github.run_id`), so no push to `main` cancels or replaces another's.
Its PR could not check this: only pushes to `main` after its merge show
it. 3905's criterion "The completion notes list two or more merges of
one burst, each with a finished run on `main`, and the queue time
measured" moved here (the rule of 3957: a PR never ticks a check only a
run on `main` can make).

**From 3923 (done), through 3905:** a cancelled run of `main` saved no
cache, and on 2026-12-11 PR #873's `test (windows-latest)` built cold
(12 min 20 s of compiling). Once `main`'s runs finish, each saves its
jobs' caches.

## Nick input

None.

## Scope

**In:**
- Read-only. List the pushes from git, not from the runs, so a push
  with no run shows too: `git fetch origin main` then `git log
  --first-parent --format='%H %cI %s' origin/main`, from 3905's merge
  on. Find the first burst, two or more pushes to `main` within ten
  minutes of each other (the adr-index bot's `Indexes: refresh after
  <sha>` commits count). Match each push to its run with `gh run list
  --workflow ci.yml --event push --commit <sha> --json
  databaseId,conclusion`. Each must have one finished run (`success` or
  `failure`, not `cancelled`); a push with no run fails it as a
  cancelled run does. Write each push's commit and run id in the
  completion notes.
- The longest time a job of a pull request's run of `ci.yml` waited for
  a runner in that hour: for each PR run created in it, each job's
  `started_at` minus that job's own `created_at` (the moment it was
  queued, after its `needs` finished), from `gh api
  repos/{owner}/{repo}/actions/runs/<id>/jobs --paginate`. Not a job's
  start minus the run's `created_at`, which counts the jobs it needs
  (`ci-result` starts after them all). The largest, with its run id
  and job name.
- A pull request's Windows tests after the first green run on `main`
  since 3905's merge: `test (windows-latest, 1/2)` and `test
  (windows-latest, 2/2)` (ADR-0225 split the leg in two), each leg's
  compile time, the longer against #873's 12 min 20 s for the single
  leg it had then.
- If a push run of `main` after 3905's merge was cancelled, find what
  cancelled it (the run's log, the workflow's `concurrency`) and fix it
  here, with a case in `crates/xtask/src/ci_jobs.rs`' concurrency tests.

**Out (do not do):**
- Required checks, an up-to-date rule or a merge queue (Nick,
  2026-11-28).
- Timeouts and the cache policy: 3508.

## Implementation steps

1. Wait for a burst on `main` after 3905's merge, then read the runs.
2. Measure the queue time and the Windows test's compile time.
3. Write both in the completion notes.

## Acceptance criteria

- [ ] The completion notes list two or more merges of one burst on
      `main` after 3905's merge, each with a finished run (its id).
- [ ] The completion notes give the longest wait for a runner of a pull
      request's run in that hour, and a pull request's
      `test (windows-latest)` compile time after a green `main`.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Integration: the burst on `main` (read with `gh`).

## Completion notes
