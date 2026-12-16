---
id: "3996"
title: "The Windows sound recordings fail 3 calibration runs in 20 on scenarios no change touched"
type: bug
milestone: "Engine: in-house platform"
model: opus-5.5 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3996 — Windows sound scenarios fail 3 runs in 20

## Context

Calibration run 49484649929 (20 runs of commit `2c119742`, ticket 3942's
branch) failed three `sound-parity` judges on Windows scenario cells. 3942's
change runs after the scenarios are recorded (`write_perf`, after
`write_run`), so these are the recordings as `main` makes them:

- runs 12 and 15: `windows-in-house scenario:ogg_44k` and `repeat:ogg_44k`,
  "missing marker: its best match has correlation 0.948 on the left and
  0.951 on the right, under 0.95". The same numbers in two runs: a phase
  that comes back, not noise. `budget.ron`'s `marker_correlation` is 0.95,
  set from a worst of 0.975 (the browser through an Ogg file).
- run 17: `windows-in-house scenario:stream_gapless` ("loop.wav differs by
  8441 at frame 52786 of 66150, over 2 (pass 3)", repeat 2.244 dB apart),
  and quad-snd's `windows scenario:wav_48k` ("no sound starts within 100 ms
  of 500 ms").

`ogg_44k`'s two cells, seen twice, are in `tools/flaky.ron` naming this
ticket (the ledger's rule: a second sighting gets an entry), so CI runs a
run they fail again; the run-17 cells, seen once, are not. The artifacts are `sound-parity-run-12`,
`-15` and `-17` of that run (fetch them by artifact id: `gh run download`
can return an earlier attempt's).

## Nick input

None.

## Scope

**In:**

- Find, from those runs' recordings, why the in-house Ogg marker correlates
  at 0.948 on one channel: the resampler, a block boundary landing in the
  marker, or the marker's Ogg encoding. Fix the cause in the backend or the
  probe; the 0.95 limit stays unless the cause is the comparison itself,
  shown on the recordings.
- Find whose the `stream_gapless` difference at the loop's third pass is
  (the probe's `state` and `streams` lines say whether a stream stalled),
  and the quad-snd onset miss, and fix them. One that can't be fixed here
  gets a new open ticket of its own (`write-ticket`), and its
  `tools/flaky.ron` entry, with its measured rate, names that ticket: the
  ledger fails an entry whose ticket is done, so none may name this one
  once it is.
- `ogg_44k`'s entries in `tools/flaky.ron` go when its cause is fixed.
- A guard over the class: a calibration of 20 runs with no Windows scenario
  cell failing, named in the completion notes.

**Out (do not do):**

- Lowering `marker_correlation` or any tolerance to pass.
- The timings and `own` limits (3942).

**Estimated size:** about 500 lines (code 150, tests 250, docs 100).

## Implementation steps

1. Download `sound-parity-run-12`, `-15` and `-17` of run 49484649929 by
   artifact id; read `windows-in-house/run-*/ogg_44k.pcm` and `.jsonl`
   against the oracle (`cargo xtask sound-parity corpus --oracle`).
2. Reproduce the 0.948 correlation in a unit test of
   `crates/xtask/src/sound_parity/compare.rs` on the recording's marker,
   then fix its cause.
3. The same for `stream_gapless` and `wav_48k`.
4. Dispatch a 20-run calibration (`calibrate.yml`) and name it.

## Acceptance criteria

- [ ] The cause of each failure is named, from the recordings.
- [ ] A test reproduces the marker's 0.948 and passes after the fix.
- [ ] A 20-run calibration with no Windows scenario cell failing, or each
      remaining one with a new open ticket of its own, which its
      `tools/flaky.ron` entry names with its rate; no entry names 3996.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the marker's correlation on the recorded signal.
- Integration: the 20-run calibration.

## Completion notes
