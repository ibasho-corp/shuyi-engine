# ADR-0240: A latency cell measured from one play reads that play's moment in the output's period, so the in-house output's own path is held apart

- **Status:** Accepted
- **Date:** 2026-12-18
- **Related tickets:** 3385, 4227
- **Extends:** ADR-0229 §1 (an `own` row also holds `path_ms`, the marker's latency less its wait for the callback, on Linux first)
- **Governs:** `tools/sound-parity/budget.ron`, `tools/sound-parity/capture.py`, `crates/app/examples/sound_probe.rs`

## Context

The sound gate's latency (`latency_ms`) is one play per probe run: the timed
workload plays its marker once, says the wall clock of the step, and `capture.py`
sets that against the marker's onset in the recording. That time has two parts:

- the play's **wait for the callback** that takes it, anywhere from nothing to one
  period of the output, as the play's moment falls within the period;
- the output's **path** from that callback to the sink: its buffer, the system's
  own, the recording.

A game's plays fall anywhere in the period, so on average a game hears the path and
half a period. The probe's do not: it plays the marker a fixed time after the play
that opened the output, a tick of 4 ms at a time, so within a job every run lands at
about the same moment, and the cell reads one moment's wait.

Ticket 3385 found what that does. Ticket 3370 (#915) built the output's stream on
its own thread after the open answers, a few milliseconds later than before. The
in-house Linux latency went from 14 to 18 ms (every PR and main run before 3370's,
2026-11-30 to 2026-12-13) to two clusters, 11 to 13 and 19 to 23 ms (every run on a
main with 3370), on the same runner image, kernel, PulseAudio and device. A scratch
calibration that logged the wait (run 50244476122) split it: the path was 9.30 to
9.57 ms in 107 of 108 runs, and the wait alone moved, 0.05 to 13.0 ms, one period of
588 frames. The 108th, 11.23 ms, was a play the callback took at once: over 1,035
runs every such play (wait under 3 ms) went 10.9 to 11.3 ms, and every other 9.4. The sound had not got later. Yet `old_new`'s latency cell failed about
one job in five, and a job whose runs fell on both sides of a callback had a spread
past its limit and was inconclusive, which fails after three attempts.

## Decision

1. **The probe says the wait.** On the in-house backend natively, the timed
   workload's marker play is followed by `taken_ms`: from the step's own moment,
   whose wall clock the latency counts from, to the callback that took the play,
   read from the mix's own stamp (`InHouse::taken_ms_since`,
   `crates/app/src/audio/in_house.rs`); negative when the callback took it before
   the play returned. Both count from one moment, so the path is the callback to the
   onset, whatever the play itself took. The play and its step are unchanged
   (`play_marker`, `crates/app/examples/sound_probe.rs`).
2. **`capture.py` writes the path.** A perf run with both `latency_ms` and
   `taken_ms` gets `path_ms`, the first less the second (`output_path`). quad-snd's
   probe and the browser's say no wait and get no path.
3. **An `own` row holds the path.** `own."linux-in-house".path_ms` is a
   `(max, max_spread)` limit in milliseconds, set by ADR-0229's rule from a 20-run
   calibration and judged by `own_cells` as any `own` metric is. The play's moment
   moves it by 1.8 ms at most, never a period: on Linux it is 9.4 ms, or 11.2 ms
   when the callback takes the play within 3 ms of it (91 of 1,035 runs), and its
   limit holds the second. So a longer buffer, a slower system path or a later first
   frame fails it however the period's phase lands.
4. **The cells that read one play's moment stay, set by their rule.** `latency_ms`
   in `performance`, `own` and `old_new` still compare what a play waited, and their
   limits and spreads are calibrated with the wait's whole range in them. A drift in
   them is read against `path_ms` and `taken_ms` before any limit moves.
5. **Other platforms follow** in ticket 4227: their probes already say `taken_ms`,
   so their `own` rows gain a path limit from a calibration of their own, and the
   gate's latency becomes a mean over the period rather than one moment's wait.

## Consequences

- A drift of the in-house latency on Linux is told apart at once: the path moving is
  the sound, the wait moving is where the probe's play landed.
- The phase-bound cells' limits are looser than the path's: they hold a whole
  period of the output's wait. The path's cell is the tight one.
- Each perf run of an in-house probe waits for its marker's callback, at most one
  period, before its settle: the step's wall clock is said before the wait, so the
  latency is the same.
- `capture.py` gains a metric that only the in-house native probe gives; the other
  rows ignore it.

## Alternatives considered

- **Raise `old_new`'s latency limit alone** — what the ticket's keep branch offered:
  the cell would pass, and say nothing of whether the next drift is the sound or the
  phase. The split costs a few lines and a cell.
- **Play the marker at a random moment** — the median becomes the mean a game hears,
  but on every platform and both backends at once (quad-snd's native blocks are 93
  ms), moving every latency limit of the gate; ticket 4227 takes that on with the
  other platforms.
- **Undo 3370's order** — 3370 took the output's open off the game's thread, which
  held a frame up to 3.3 s; and a phase put back would be the gate's luck, not the
  sound's speed.
- **Subtract the wait from the latency cells** — the wait is part of what a game
  hears, half a period on average, and quad-snd's side has no stamp to subtract.
