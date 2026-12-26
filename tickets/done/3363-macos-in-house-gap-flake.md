---
id: "3363"
title: "The macOS in-house sound's underruns cell fails on a gap nobody owns: it is found, fixed where it starts, and guarded"
type: bug
milestone: "Engine: in-house platform"
tier: 2
model: opus-5.5 / gpt-6.2-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-12-18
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
- The Intel leg of `sound-macos`: 3359 (done) took it out.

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

- [x] The completion notes say whose the gap of run 47208743491 was, from
      its recordings, with the frames.
- [x] A test fails on a gap of that shape reaching `old-new:underruns`
      unowned (checked once with the fix taken out), and is named on the
      `Guard:` line.
- [x] No gap with `dry_callbacks` or `stalled_frames` is refused by a
      widened refusal (a `capture_test.py` case, if the chain was the
      cause).
- [x] 20 calibration runs on the fix show no
      `macos-in-house old-new:underruns` failure.
- [x] `tools/flaky.ron` holds no entry for 3363 at the end.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit (Python): `tools/sound-parity/capture_test.py`, the shape found
  refused and a backend's own gap kept (if the chain was the cause).
- Unit (Rust): the new count in `shuyi-sound-out` or the in-house
  backend (if the backend was the cause).
- CI: one `calibrate.yml` dispatch of 20 runs.

## Completion notes

**Whose the gap was: the system's.** Core Audio ran the playing process's
I/O late and wrote nothing from the cycle it missed to where it took the
process up again, mid-cycle. The recorder runs in a process of its own,
so it saw no loss. Run 47208743491's `perf-new-7-gap.pcm` (attempt 1,
artifact 15776379759), frames counted from its onset (frame 85,276),
against attempt 1's other in-house timings of the same workload
(`perf-b.pcm` starts its workload on the same cycle):

- 43,520 to 43,748 (cycle 85's first 228 frames): exact zeros where sound
  was due. That sound is lost.
- 43,748 to 44,032: the rest of cycle 85, the right sound at the right
  time.
- 44,032 to 44,772 (cycle 86 and 228 frames of 87): exact zeros. After
  them the stream goes on 12 frames past where it stopped, 728 frames
  late, to the recording's end.

The zeros start on the playing process's cycles but end off them, which
is why `dropped` (whole cycles only) passed them. The output's ring never
held under 3,072 of its 4,096 frames, and no stream stalled. The play
before pair 7's, 7 s earlier, lost 792 frames to an I/O overload, amid a
burst of the runner's machine stops. The probe's `output` line (`xruns`,
`took_most_ms`) wasn't kept in a timing's row, so pair 7's overload count
is unknown; it is kept now.

**The rate.** Every `sound-parity-macos` job of CI and `calibrate.yml`
from 2026-12-03 to 2026-12-17 (598 jobs; 2 runs' job lists couldn't be
read: HTTP 502) and the recordings their timings kept:

- The same unowned gap failed `macos-in-house old-new:underruns` twice
  more, in calibration run 49738004272 (3999's), runs 7 and 13, with no
  ticket: 1,224 and 1,300 frames of zeros from a cycle's start, ending
  200 and 276 frames into a cycle, the sound after them 636 frames late
  and on time.
- quad-snd's timings had the same shape (run 48854251082, `perf-old-3`:
  552, 1,496 and 300 frames, each with one edge on its cycles), so it
  isn't the in-house backend's code.
- Every other gap a timing kept since 3360's refusals (12 in
  47048824905 to 47066589433) was whole cycles, which `dropped` now
  refuses, or 22 to 24 whole cycles (255 to 278 ms) from 3360's third
  calibration, before the recorder's watchdog refused the machine's stops.

**The fix** (`tools/sound-parity/capture.py`):

- `skipped`: a macOS timing whose recording has exact zeros while
  everything plays (the window `sound_facts` counts, now
  `everything_plays`) that begin or end on the playing process's cycle,
  counted from its onset, 64 frames to 16 cycles long, is recorded again
  as one that lost frames. Over the 131 timings' recordings downloaded, it
  matched the four unowned gaps and every whole-cycle one `dropped`
  matched, and no clean timing. Without the window it matched the
  silence after quad-snd's marker in every timing; scenarios aren't
  looked at, as their own silences start on cycles.
- `output_owns`, in place of `output_dry`: no gap the in-house backend
  says is its own is refused, by `dropped` or `skipped`. That means its
  buffer ran dry, a callback was silent for the mix's lock, a callback
  ran its whole period, or a stream stalled. Before, a stalled stream's
  whole cycles of nothing were refused. Over 648 kept scenario plays on
  the runner no callback was silent and the slowest ran 1.65 ms of its
  11.61 ms period, so these say nothing on a system's lateness.
- A timing's row keeps the output's `silent_callbacks`, `xruns` and
  `took_most_ms`; its log line names them. `perf:underruns` and
  `old-new:underruns` (`crates/xtask/src/sound_parity.rs`,
  `OutputSaid`) name them beside a gap, and a silent callback makes the
  gap the output's.

**Calibration run 50227763334** (20 runs of `sound-parity` on
`de4d2650`, branch `scratch/3363-calibrate`): no
`macos-in-house old-new:underruns` or `perf:underruns` failure in the 19
matrices. Run 11 made none: its recording job failed (below), and its
kept timings have no gap. No timing logged a gap in any of the 20 jobs.
`skipped` refused 4 recordings (1,632, 92, 1,376 and 996 frames), all in
run 11, amid about 470 the recorder refused there; `dropped` refused 5.
Other failures, none an `underruns` cell:

- run 11, `sound-parity-macos`: quad-snd's `decoder-speed:ogg` read
  inconclusive twice, and its third recording of the timings met a burst
  of the machine's stops that outlasted 4045's 300 s ("in each of 16
  recordings over 297 s"). That is 4045's class come back: 4228.
- run 12: `linux-in-house old-new:latency_ms` (3385's) and
  `macos-in-house perf:decode_wav_ms` (ratio 1.479).
- run 14: `macos-in-house slowdown:decode_wav_ms` (the injected slowdown
  read 1.475). No ticket for these: the timing cells are the gate's
  flakes, which 4222 reshapes, as 4045's notes say of theirs.

**Deviations:**

- The ticket placed the cell at about lines 680–689 of
  `sound_parity.rs`; it is now at 785 and on. The cell, the metrics and
  `dropped` were as it said.
- The cause was the chain's, and the refusal widened as the ticket's
  first branch says. The cells naming the output's other counts goes past
  that branch. It is the second branch's "the cell's detail names it",
  which a gap that still reaches the cell needs.
- `dropped`'s exemption widened with `skipped`'s (`output_owns`), as the
  third criterion asks of any refusal.
- Run 11's job failure got its own ticket, 4228, rather than a fix here
  (`work-ticket` §3, scope creep).

Guard: `capture_test.MacPlayer.test_a_timings_nothing_from_a_cycles_edge_is_recorded_again` (fails with the refusal taken out, checked once) and `capture_test.Skipped.test_run_47208743491s_gap_is_found_and_dropped_doesnt_see_it`, which builds run 47208743491's gap, both run by the `sound-parity-macos` job; `test_nothing_from_a_cycles_edge_the_output_says_it_left_is_counted` holds that no gap the backend owns is refused.
Follow-ups: 4228
Book: none, no public API changed: a CI tool's refusals and a cell's detail.
Skills: none, no schema, template, format or problem code changed.
Coordinated: 3958 (its `tools/flaky.ron` entries; this PR's entry nets to nil), 3359 (its README row; this ticket's line 116 taken at whichever merge is second), 3385 (lands after this on `capture.py`, writing against `read_probe`'s shape)
Coordinated: 4202 told; no overlap
