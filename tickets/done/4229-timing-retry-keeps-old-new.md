---
id: "4229"
title: "A timing retry of the sound gate keeps every attempt's old-new comparison, as it keeps perf.jsonl's"
type: infra
milestone: "Engine: in-house platform"
model: opus-5.5 / gpt-6.2-sol
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-18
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

- [x] A retried in-house platform's artifact holds each attempt's old-new comparison, or the workflow says why the gate's verdict needs only the last and keeps the others.
- [x] A test fails if a retry truncates an earlier attempt's comparison.
- [x] The book's chapter is updated, or the completion notes have a `Book:` line saying why not.
- [x] `gates --fast` and the touched tests pass locally.

## Tests required

- Unit: the retry keeps the earlier attempt's `old-new.jsonl`.

## Completion notes

`capture.py` writes every timing file a `--perf-only` retry writes again
through one helper, `timings` (its list is `TIMINGS`: `perf.jsonl`,
`old-new.jsonl`, `decoders.jsonl`, `mixer.jsonl`). The rows go to
`<name>-partial.jsonl` line by line; once whole, the earlier file moves aside as
`<name>-attempt-N.jsonl` (N the first free number) and the new one takes its
name. The gate reads only `<name>`, so it judges the last attempt and the
artifact keeps each one before it; a run stopped part way truncates nothing
and leaves its rows apart in the partial file. The three retry loops of
`sound-parity.yml` (the gate job's, Windows' and macOS's) drop their
`mv perf.jsonl perf-attempt-N.jsonl`, as `capture.py` now does it, and the
gate step's comment and `tools/sound-parity/README.md`'s retry paragraph say
the one rule.

Deviations:
- The class is wider than the ticket named: on a row with no old probe
  (quad-snd's own rows, and an in-house row recorded alone, 3994) a retry
  wrote `decoders.jsonl` and `mixer.jsonl` again with `"w"` as well, and the
  workflow moved neither aside. All four go through `timings` (AGENTS.md
  rule 14).
- The move aside left the workflow for `capture.py`, so it holds on every
  job that runs `--perf-only`, not only in the three loops.

Guard: `capture_test.py`'s `KeptAttempts`: each of the `TIMINGS` writers run
three times keeps attempts 1 and 2 beside the last; an attempt that dies part
way leaves the earlier file whole; and three `--perf-only` runs of
`write_backends` (with and without the old probe) lose no file an earlier run
wrote, whichever writer wrote it. All three fail on the old `capture.py`.

Book: none, a CI tool of the engine's own sound gate; no public API or game-facing behaviour changed.

Coordinated: 4231 (#1052 changes `sound-parity.yml`'s Rust install lines, this PR its timing-retry loops: different lines, either lands first)
Coordinated: 3363 (#1045 changes `capture.py`'s probe reading and other README paragraphs, not the timing writers; #1045 lands first, this PR takes it at its merge of main)
Coordinated: 4227 (it changes `read_probe`, `sound_facts` and `one_perf`; this PR changes only the timing writers and the README's retry paragraph, and lands first)

Follow-ups: none
