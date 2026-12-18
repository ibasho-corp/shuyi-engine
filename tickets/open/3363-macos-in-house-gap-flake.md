---
id: "3363"
title: "The macOS in-house sound's underruns cell fails on a gap nobody owns: it is found, fixed where it starts, and guarded"
type: bug
milestone: "Engine: in-house platform"
tier: 2
model: opus-5.5 / gpt-6.2-sol
effort: high
status: in-progress
blocked_by: []
nick_input: none
completed:
---

# 3363 — The macOS in-house sound's underruns cell fails on a gap nobody owns

## Context

From the retro of PRs #720–#830 (2026-12-04). In CI run 47208743491,
attempt 1 (#815's PR, which changed no sound code and ran the matrix only
because it touched `tools/sound-parity/footprint.ron`), the judge
`sound-parity / sound-parity` failed one mandatory cell:
`macos-in-house old-new:underruns`, "2 gaps while everything played; the
output's buffer never ran dry; no stream stalled". #815's author re-ran
`sound-parity-macos` by hand (attempt 2), which passed, and wrote it down
as a first sighting. No ticket and no `tools/flaky.ron` entry followed
(`rg macos-in-house tickets/open tools/flaky.ron` finds nothing).
**Seen:** once in the 5 judgments of the matrix that CI made from
2026-12-03 13:00 UTC (after #802 brought macOS in) to 2026-12-04, counted
with `gh api .../actions/runs/<id>/jobs?filter=all`, all attempts; the
job lists of 3 runs in that window couldn't be read (a server error).

The cell (`crates/xtask/src/sound_parity.rs`, about lines 680–689) sums
the `underruns` metric of the in-house side's timings and fails on any
gap. Its detail says neither of the backend's own causes happened: the
output's buffer never ran dry (`dry_callbacks`, 3089) and no stream
stalled (`stalled_frames`, 3320). The gap is then the recording chain's,
which should have been refused and recorded again, or the backend's in a
way nothing counts yet.

**This class came back.** The sound gates have failed on gaps that
weren't the backend's before, each fixed for the instance seen:
- 2047 (the Windows recorder lost frames) and 2049 (a packet of silence
  mid-sound taken as evidence) on Windows;
- 2048 (quad-snd's ALSA underruns and runner noise on Linux);
- 2050 and 3088 (the web backend lost the start of a recording);
- 3089 (a real gap in the Windows in-house output, fixed by raising its
  thread, the output's dry callbacks counted so a gap says whose it is);
- 3360 (macOS joins the gates): it found the loopback's dropouts, "whole
  cycles of 512 frames of exact zeros amid sound", and made
  `capture.py`'s `dropped` (`tools/sound-parity/capture.py`, about line
  364) refuse a recording with them unless the in-house output said its
  buffer ran dry (about line 702). It found too the machine's stops
  (`stopped_ms`, the recorder's watchdog) and the cycles played again a
  period late (`replayed`).

Each fix refused one shape of gap. A gap of another shape still reaches
the cell and fails a PR that changed no sound. `dropped` matches only a
run of exact zeros whose length is a whole number of 512-frame cycles,
between `MAC_CYCLE` and `DROPPED_CYCLES` cycles, with loud sound within
`REPLAY_FRAMES` on both sides. A shorter, uneven, quieter-edged or longer
gap passes it.

**The evidence is kept.** A timing with a gap keeps its recording as
`perf-<side>-<pair>-gap.pcm` (3360). Run 47208743491's artifacts hold
attempt 1's: `sound-parity-macos` (artifact 15776379759) and the judge's
`sound-parity` (artifact 15781188419, its `matrix.json`). Both expire on
2027-03-03.

## Nick input

None.

## Scope

**In:**
- **Meanwhile, a ledger entry:** `tools/flaky.ron` gets
  `Matrix(platform: "macos-in-house", check: "old-new:underruns")` with
  ticket `"3363"`, `seen: "2026-12-03"`, `rate: (failed: 1, runs: 5)` and
  its run, so CI's
  flaky re-run takes a recurrence alone while this is worked. It goes in
  this ticket's first commit, and its last removes it (the ticket lint
  fails an entry whose ticket is done).
- **Find whose the gap is:** download the two artifacts
  (`gh run download 47208743491 -n sound-parity-macos`, by id if the
  attempt is ambiguous), and read each `*-gap.pcm`: where the gap is,
  how long, whether it is exact zeros, whether its edges fall on the
  device's 512-frame cycles, and what the recorder's log and the probe's
  `output` line say at that time (`stopped_ms`, xruns, `ahead_us`).
- **Fix the class where it starts:**
  - **the recording chain's** (a loopback or machine dropout of a shape
    `dropped`, `replayed` and the watchdog don't match): widen the
    refusal to the shape found, by what the recording shows and never by
    allowing gaps in the cell, so such a play is recorded again. Then
    check the refusal against all of a calibration's recordings: it must
    match no gap that is the backend's, which a gap with `dry_callbacks`
    or `stalled_frames` is;
  - **the backend's** (a gap the output and the feeder don't count): make
    `shuyi-sound-out` or the feeder count it, as 3089 did for the dry
    buffer, and fix it, so the cell's detail names it.
- **The guard,** whatever the cause: a test that fails if a gap of the
  shape found reaches the cell unowned again. For the chain, a case of
  `capture_test.py` with a synthetic recording of that shape. For the
  backend, a test of `shuyi-sound-out` or `crates/app/src/audio/in_house`
  that counts it.
- **Confirm:** one `calibrate.yml` dispatch of `sound-parity` (20 runs)
  on the fix, with no `macos-in-house old-new:underruns` failure, the run
  ids in the completion notes.

**Out (do not do):**
- Allowing gaps in `old-new:underruns` or `perf:underruns`, or making
  the cell optional (`AGENTS.md`, rule 6).
- The loopback driver and its install (3348's), unless the recordings
  show a fault of it. Then the fix and why go in the PR.
- When the matrix runs and the Linux leg's shape: 3908.
- The Intel leg of `sound-macos`: 3359.

**Estimated size:** about 500 lines (code 150, tests 200, data and docs
150). A fault in the backend may double it.

## Implementation steps

1. Add the `tools/flaky.ron` entry (*Scope*); run `cargo xtask flaky` and
   `cargo xtask ticket-lint`.
2. Download the artifacts and analyse the gap recordings (*Scope*); write
   the findings, with frame numbers, in the completion notes.
3. Search the calibration runs of 3360 (47036426504, 47042748318,
   47048824905, 47055870250, 47066589433) and later CI runs' kept
   `*-gap.pcm` for the same shape, to give the rate.
4. Fix the class (*Scope*) and write the guard test first, failing on
   the shape found.
5. A `calibrate.yml` dispatch on a scratch branch; read its 20 matrices.
6. Remove the `tools/flaky.ron` entry; update
   `tools/sound-parity/README.md`'s list of what a recording is refused
   for, or the backend's docs for the new count.

## Acceptance criteria

- [ ] The completion notes say whose the gap of run 47208743491 was, from
      its recordings, with the frames.
- [ ] A test fails on a gap of that shape reaching `old-new:underruns`
      unowned (checked once with the fix taken out), and is named on the
      `Guard:` line.
- [ ] No gap with `dry_callbacks` or `stalled_frames` is refused by a
      widened refusal (a `capture_test.py` case, if the chain was the
      cause).
- [ ] 20 calibration runs on the fix show no
      `macos-in-house old-new:underruns` failure.
- [ ] `tools/flaky.ron` holds no entry for 3363 at the end.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit (Python): `tools/sound-parity/capture_test.py`, the shape found
  refused and a backend's own gap kept (if the chain was the cause).
- Unit (Rust): the new count in `shuyi-sound-out` or the in-house
  backend (if the backend was the cause).
- CI: one `calibrate.yml` dispatch of 20 runs.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*

## Progress

- Step 1: the `tools/flaky.ron` entry is in.
- Steps 2-4: the gap is the system's (Core Audio ran the playing process's I/O late:
  exact zeros from a cycle's edge, ending mid-cycle), in both backends' timings: run
  47208743491, calibration 49738004272 (runs 7 and 13), run 48854251082 (quad-snd).
  `capture.py`'s `skipped` refuses it in a macOS timing unless the backend owns it
  (`output_owns`); the cells name the output's silent callbacks, overloads and
  slowest callback. Next: the calibration dispatch on a scratch branch.
- Step 5: calibration run 50227763334 dispatched on `scratch/3363-calibrate`
  (de4d2650). Agreed with peers, for the PR body: 3958 (its `tools/flaky.ron`
  entries; this PR's entry nets to nil), 3359 (its README row and this ticket's
  line 116 taken at whichever merge is second), 3385 (lands after this on
  `capture.py`, writing against `read_probe`'s shape). Next: read the 20 matrices.
