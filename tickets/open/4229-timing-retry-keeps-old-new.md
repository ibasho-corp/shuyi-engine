---
id: "4229"
title: "A timing retry of the sound gate keeps every attempt's old-new comparison, as it keeps perf.jsonl's"
type: infra
milestone: "Engine: in-house platform"
model: opus-5.5 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4229 — A timing retry keeps each attempt's old-new.jsonl

## Context

When a timing cell is `inconclusive`, `sound-parity.yml`'s step `The gate` moves the
platform's `perf.jsonl` aside as `perf-attempt-N.jsonl` and runs `capture.py ...
--perf-only --only <platform>` again. Its comment says every attempt's samples stay
in the artifact. They don't all: on an in-house row with the old probe beside it,
`write_backends` calls `write_old_new`, which opens `old-new.jsonl` with `"w"`, so the
retry truncates the first attempt's old-new comparison and writes a new one. The
uploaded evidence then has no trace of the first comparison, which may have passed,
and a retry stopped part way leaves a partial file.

Any `inconclusive` `own` or `perf` cell triggers it (since 3942 added the `own`
cells), and 3385 added `own:path_ms`. CodeRabbit's review of #1047 (3385) named it.

## Nick input

None.

## Scope

**In:**
- The gate's retry moves `old-new.jsonl` aside beside `perf.jsonl`
  (`old-new-attempt-N.jsonl`), or `capture.py` writes the new comparison to a new
  file and replaces the old one only once it is whole: one rule for both files, said
  in the workflow's comment and `tools/sound-parity/README.md`.
- `retry_test.py` or `capture_test.py` holds it: an attempt's comparison is never
  lost or left half written.

**Out (do not do):**
- When a cell is measured again: `retry.py`'s choice stays.
- quad-snd's removal: 3079.

**Estimated size:** about 120 lines (workflow 10, capture 20, tests 60, docs 30).

## Implementation steps

1. Move `old-new.jsonl` aside in `The gate`'s loop as `perf.jsonl` is, or write it
   whole before replacing it.
2. A test that an attempt's comparison survives the next.
3. Say it in the README's retry paragraph.

## Acceptance criteria

- [ ] A retried in-house platform's artifact holds each attempt's old-new comparison, or the workflow says why the gate's verdict needs only the last and keeps the others.
- [ ] A test fails if a retry truncates an earlier attempt's comparison.
- [ ] The book's chapter is updated, or the completion notes have a `Book:` line saying why not.
- [ ] `gates --fast` and the touched tests pass locally.

## Tests required

- Unit: the retry keeps the earlier attempt's `old-new.jsonl`.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
