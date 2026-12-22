---
id: "3916"
title: "The indexes bot's first runs after 3906 are checked on `main`: a merge, a dispatch whose pushes run out, and the daily run"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: todo
blocked_by: ["3906"]
nick_input: none
completed:
---

# 3916 — The indexes bot's first runs after 3906 are checked on `main`

## Context

3906 moved `docs/ROADMAP.md`'s `(done)` marks and its list *Left before
the release* to the adr-index bot on `main` (`.github/workflows/adr-index.yml`,
now named *Indexes*; ADR-0200 amends ADR-0182). Its PR could test the
code (the replay test, `roadmap --untouched`), not the workflow's runs
on `main`, which only exist after the merge. Its acceptance criteria 3
and 4 moved here: they need the run ids of real runs.

The first release no longer waits for this ticket: Nick dropped the
process blockers and the cookbook from it on 2026-12-16
([`decisions.md`](../../docs/decisions.md), D-2026-12-16.4). It stays
open, `After MVP`.

## Nick input

None.

## Scope

**In:**
- After the first merge on `main` that moves a ticket to `done/` without
  touching `docs/ROADMAP.md`, the *Indexes* run of that push writes the
  ticket's `(done)` mark (and the list, if 2005 waited for it) in one
  commit `Indexes: refresh after <short sha>` by `shuyi-bot`, and its
  last step (`adr-index --check`, `roadmap --check`) passes. The bot's
  own push starts no second run (`refresh` is skipped on it).
- A run dispatched on `main` with `tries: 0` (`gh workflow run
  adr-index.yml --ref main -f tries=0`) fails its `refresh` job with
  `exhausted`, and its `redispatch` job starts one run
  (`redispatched: true`) that writes the files, or finds nothing to
  write, and ends green, and dispatches nothing more.
- The first `schedule` run ends green.
- A fault found in any of them is fixed in this ticket's PR, with a test
  where `crates/xtask` holds the fault, or named as a new ticket when it
  is larger.

**Out (do not do):**
- Changing what the bot writes or the PR guard: 3906's.
- CI's runs on the bot's commits: 3905's.

**Estimated size:** about 40 lines (the completion notes and the run
ids), more only if a run finds a fault.

## Implementation steps

1. Find the first *Indexes* run on `main` after 3906's merge that wrote
   `docs/ROADMAP.md` (`gh run list --workflow adr-index.yml`), and the
   commit it pushed. Check the marks of the PRs merged since 3906, and
   that no run followed the bot's own push.
2. Dispatch with `tries: 0`; read the failed run and the redispatched
   one.
3. Wait for the first scheduled run (04:41 UTC) and read it.
4. Put the three run ids in the completion notes.

## Acceptance criteria

- [ ] On `main`, the bot's run writes the marks and the list after a
      merge, and `roadmap --check` passes after it (the run id is in the
      notes).
- [ ] A run dispatched on `main` with `tries: 0` fails, and its
      `redispatch` job starts one run that writes the files (or finds
      nothing to write) and ends green. The run ids are in the notes.
- [ ] The first scheduled run ends green (its id is in the notes).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- None new unless a run finds a fault in `crates/xtask`: then a unit
  test of that fault.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
