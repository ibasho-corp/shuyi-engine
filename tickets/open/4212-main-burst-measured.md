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
- Read-only, with `gh run list --workflow ci.yml --branch main --event
  push --limit 100 --json databaseId,conclusion,headSha,createdAt`:
  find the first burst after 3905's merge, two or more pushes to `main`
  within ten minutes of each other (the adr-index bot's `Indexes:
  refresh after <sha>` commits count). Each must have a finished run
  (`success` or `failure`, not `cancelled`). Write each push's commit
  and run id in the completion notes.
- The longest time a pull request's run of `ci.yml` waited for a runner
  in that hour: for each PR run that started in it, its jobs'
  `started_at` minus the run's `created_at` (`gh run view <id> --json
  jobs,createdAt`); the largest, with its run id.
- A pull request's `test (windows-latest)` after the first green run on
  `main` since 3905's merge: its compile time, against #873's 12 min 20 s.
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
