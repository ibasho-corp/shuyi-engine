---
id: "4212"
title: "The first burst of merges after 3905 is seen with a finished CI run each, with its queue time and a warm Windows cache"
type: infra
milestone: MVP
tier: 1
model: sonnet-5.5 / gpt-6.1-terra
effort: low
status: done
blocked_by: ["3905"]
nick_input: none
completed: 2026-12-16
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

- [x] The completion notes list two or more merges of one burst on
      `main` after 3905's merge, each with a finished run (its id).
- [x] The completion notes give the longest wait for a runner of a pull
      request's run in that hour, and a pull request's
      `test (windows-latest)` compile time after a green `main`.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Integration: the burst on `main` (read with `gh`).

## Completion notes

Read on 2026-12-17 (UTC) with `gh`; no code changed.

**The burst.** `git log --first-parent origin/main` from 3905's merge
on: the first two or more pushes within ten minutes of each other are
3905's own merge and the two after it. Each has one finished push run
of `ci.yml`:

| Push (UTC) | Commit | Run | Conclusion |
|---|---|---|---|
| 17:20:57 | `ec486eac9` [3905] (#1008) | 49857922732 | success |
| 17:21:39 | `d2f29ae1e` [3963] (#1011) | 49858077662 | failure |
| 17:25:44 | `b4656eec5` Indexes: refresh after d2f29ae | 49858958882 | success |

All three ran to the end side by side (49858077662 finished last, at
20:26:34). The push just before 3905's merge, `33466530c` (17:20:40),
finished too (49857863258, success); the one before it, `2cc19ce93`
(17:19:59, run 49857711696), was the last cancelled, under the old
rule, by `33466530c`'s run. Every one of the 23 pushes to `main` from
`ec486eac9` to `3c026f530` has exactly one push run, and none was
cancelled, so nothing here needed a fix in `ci.yml` or `ci_jobs.rs`.

**Queue time.** The five pull-request runs of `ci.yml` created from
17:20:57 to 18:20:57: 49858974257, 49859296151, 49861505502,
49867000840 and 49868130980, 208 jobs that ran (skipped ones left out),
each job's `started_at` minus its own `created_at` (checked: the run
49861505502's `ci-result` was created at 17:43:33, after its needs, not
at the run's start). The longest: **1 h 55 min 32 s** (6,932 s), run
49859296151 (a Dependabot actions PR), job `sound-parity / sound-macos
(macos-15)`, queued 17:28:53, started 19:24:25. Every long wait is a
macOS job (the next: 6,017 s, `test (macos-latest)` of 49858974257);
the longest Linux job waited 557 s and the longest Windows job 122 s.
The macOS runners were the bottleneck while three `main` runs and five
PR runs each wanted them; 4202 (one macOS job per PR) is the open
ticket that cuts that demand. No ticket: no new one written, as 4202
covers it.

**Warm Windows cache.** The first green push run of `main` after 3905's
merge to finish was 49858958882 (18:26:06). The first PR run created
after it with Windows tests is 49877268335 (#1017, 18:52:46; the one
before, 49873191908, ran none). Both legs restored
`v0-rust-test-Windows_NT-x64-00c7dc9e-60acf370` with a full match and
compiled only the workspace's 25 crates, no third-party one:

- `test (windows-latest, 1/2)` (job 153703235299): `Finished` in 5 min 10 s;
- `test (windows-latest, 2/2)` (job 153703235352): `Finished` in 4 min 04 s.

The longer, 5 min 10 s, against #873's 12 min 20 s for the single cold
leg: 7 min 10 s less, 42 % of it.

Coordinated: 3377, 4220, 3284, 2359, 3511 and 4044 told (one read-only
ticket file); 3377's session held the message mid-turn.
Follow-ups: none
Book: none, a CI measurement; no public API or page changed
Skills: none, no schema, template, format or problem code changed
