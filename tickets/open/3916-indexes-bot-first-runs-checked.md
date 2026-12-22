---
id: "3916"
title: "A dispatched run of the indexes bot whose pushes run out is seen starting one more run that finishes"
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

# 3916 — The indexes bot's dispatch whose pushes run out is seen working on `main`

## Context

3906 moved `docs/ROADMAP.md`'s `(done)` marks and its list *Left before
the release* to the adr-index bot on `main` (`.github/workflows/adr-index.yml`,
now named *Indexes*; ADR-0200 amends ADR-0182). Its PR could test the
code (the replay test, `roadmap --untouched`), not the workflow's runs
on `main`, which only exist after the merge. Its acceptance criteria 3
and 4 moved here: they need the run ids of real runs.

**Two of the three are seen (checked on 2026-12-21):**

- A merge: the push run 50882629754 (`d0ea6af3b`, green) wrote
  `ef9334b35`, *Indexes: refresh after d0ea6af*, by `shuyi-bot`, with
  4133's `(done)` mark. The bot's own push, run 50882866286, was skipped.
- The daily run: the `schedule` run 50799400515 (`4b8917204`) is green.

No dispatched run exists yet, so that is what is left.

The first release no longer waits for this ticket: Nick dropped the
process blockers and the cookbook from it on 2026-12-16
([`decisions.md`](../../docs/decisions.md), D-2026-12-16.4). It stays
open, `After MVP`.

## Nick input

None.

## Scope

**In:**
- A run dispatched on `main` with `tries: 0` (`gh workflow run
  adr-index.yml --ref main -f tries=0`) fails its `refresh` job with
  `exhausted`, and its `redispatch` job starts one run
  (`redispatched: true`) that writes the files, or finds nothing to
  write, and ends green, and dispatches nothing more.
- A fault found in it is fixed in this ticket's PR, with a test
  where `crates/xtask` holds the fault, or named as a new ticket when it
  is larger.

**Out (do not do):**
- Changing what the bot writes or the PR guard: 3906's.
- CI's runs on the bot's commits: 3905's.

**Estimated size:** about 40 lines (the completion notes and the run
ids), more only if a run finds a fault.

## Implementation steps

1. Dispatch with `tries: 0`; read the failed run and the redispatched
   one.
2. Put the two run ids in the completion notes.

## Acceptance criteria

- [x] On `main`, the bot's run writes the marks and the list after a
      merge, and `roadmap --check` passes after it (run 50882629754).
- [ ] A run dispatched on `main` with `tries: 0` fails, and its
      `redispatch` job starts one run that writes the files (or finds
      nothing to write) and ends green. The run ids are in the notes.
- [x] A scheduled run ends green (run 50799400515).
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
