# ADR-0241: A latency cell reads the mean over the output's period, six plays a run at moments drawn across it

- **Status:** Accepted
- **Date:** 2026-12-19
- **Related tickets:** 4227
- **Amends:** ADR-0240 §4 (the latency cells read a mean over the output's period, not one play's moment)
- **Extends:** ADR-0240 §2 (`taken_ms` and `path_ms` are the mean of a run's markers); ADR-0240 §3 (Windows' and macOS's `own` rows hold `path_ms` too)
- **Governs:** `crates/app/examples/sound_probe.rs`, `tools/sound-parity/capture.py`, `tools/sound-parity/budget.ron`

## Context

A play waits for the output's callback that takes it, anywhere from none to one
period as its moment falls, then goes the output's path to the sink (ADR-0240). A
game's plays fall anywhere in the period, so on average it hears the path and half a
period. Until this ADR the sound gate's timed workload played its marker once a run,
a fixed time after the play that opened the output, so within a job every run landed
at about one moment of the period, and each latency cell read that moment's wait:

- Ticket 3370 moved the moment on Linux by a few milliseconds, and the in-house
  latency went from 14–18 ms to 11–13 or 19–23 ms while the path stayed 9.30–9.57 ms
  (scratch calibration 50244476122). `old_new`'s latency cell failed about one job in
  five, and a job whose runs fell on both sides of a callback had a spread past its
  limit and was inconclusive (ticket 3385).
- So every `latency_ms` limit (`performance`, `own`, `old_new`, every platform, and
  quad-snd's too) held a whole period of the wait, from 13 ms in-house on Linux to
  93 ms on quad-snd natively: a drift of up to a period passed unexplained.
- ADR-0240 held the path apart on Linux alone, and left the rest to ticket 4227.

## Decision

1. **Six markers a run, spread over the period.** The probe's timed workload
   (`perf`, `play_markers` in `crates/app/examples/sound_probe.rs`) plays the marker
   `MARKERS` (6) times, one after another. The `n`th plays at `n` times
   `MARKER_EVERY`, plus a moment within `MARKER_SPREAD` (`marker_moments`): the spread
   is cut in six stretches, and each marker takes one, in an order and at a place
   within it drawn afresh each run (SplitMix64, seeded by the wall clock). The spread
   is one of quad-snd's native blocks (4,096 frames at 44,100 Hz, 93 ms), the longest
   period of any backend's output and many of every other's, and `MARKER_EVERY` is six
   of them, so each stretch lies at one place in quad-snd's blocks and the six moments
   cover a block evenly, a sixth each. Five blocks between stretches keep two markers
   at least `MARKER_APART` (0.45 s) apart, so a marker that waits a period less than
   the one before still starts after its 0.3 s of sound (a compile-time assertion
   holds it). The same on both backends, natively and in the browser, where a play
   falls on the frame past its moment.
2. **A run's latency is their mean.** Each marker's step says its wall clock, its
   moment (`at`) and, on the in-house backend natively, its wait (`taken_ms`, ADR-0240
   §1). `capture.py` finds each marker's onset as the first sound past the marker
   before and its sound (`marker_onsets`), and writes the run's `latency_ms` as the
   mean of the six latencies, `taken_ms` as the mean of the six waits, and `path_ms` as
   the first less the second. A marker unheard, or an onset before its own step or
   past the next marker's, is an underrun, never a latency. The row keeps each marker
   (`markers`), so a calibration sees the waits spread.
3. **The gate's cells are unchanged in code.** `performance`, `own` and `old_new` read
   each run's `latency_ms` as before; a job's median of means is the mean a game hears.
4. **Every latency limit is set again by its rule** over a 20-run calibration of this
   change (`calibrate_own`'s report, `latency_calibration`, in xtask's tests), with a
   `raises` entry for each that loosens. Windows' and macOS's `own` rows gain `path_ms`
   by ADR-0229's rule, as Linux's has.

## Consequences

- A latency cell reads the sound, not where in the period the probe's play landed: a
  change to when the stream starts no longer moves it, and a run's spread holds the
  runner's noise rather than a period, so the limits can be tighter.
- A drift of the path shows on every in-house platform, not Linux alone.
- Each perf run plays about 2.75 s longer (five more markers), on every platform and
  both sides of `old_new`: a few minutes a sound-parity job.
- The mean is of six samples of a sawtooth: its error is at most a few hundredths of a
  period on the in-house backends, and a few milliseconds on quad-snd's 93 ms blocks,
  which a job's median over its runs narrows further.
- `capture.py` and the probe change together: a probe of an older revision says one
  step, read as a run of one marker.

## Alternatives considered

- **One marker a run, at a moment drawn per run** — a job's median would be the
  period's median, but every run would still read one moment, so each job's spread
  would be a whole period, and the `performance` pairs' ratios as wide: the cells
  would stay as loose as before.
- **More markers closer together** — two markers nearer than the period and the
  marker's length overlap in the recording, and the onset of the second is lost.
  A shorter marker would change `corpus.rs` and every scenario's alignment.
- **Stretches at any spacing** — the first calibration of this change (run
  50455582119) began each stretch 0.55 s after the last: 7 ms a marker off quad-snd's
  block, so the six moments no longer covered it evenly. quad-snd's wait follows its
  block to 1.7 ms, and a run's mean moved by 9.6 ms from one run to the next on
  Linux, where the rule would have set its `performance` limit at 1.94. Whole blocks
  apart make its six moments a sixth of the block each.
- **A fixed lattice of moments** — an evenly stepped lattice aliases with some period
  (0.5125 s steps cover quad-snd's 93 ms in two clusters); moments drawn in stretches
  cover every period alike.
- **Subtract the wait from the latency** — the wait is part of what a game hears, and
  quad-snd's side has no stamp to subtract (ADR-0240).
