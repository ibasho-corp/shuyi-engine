# ADR-0241: A latency cell reads the mean over the output's period, six plays a run at moments drawn across it

- **Status:** Accepted
- **Date:** 2026-12-19
- **Related tickets:** 4227
- **Amends:** ADR-0240 §4 (the latency cells read a mean over the output's period, not one play's moment)
- **Extends:** ADR-0240 §2 (`taken_ms` and `path_ms` are the mean of a run's markers); ADR-0240 §3 (Windows' and macOS's `own` rows hold `path_ms` too)
- **Governs:** `crates/app/examples/sound_probe.rs`, `tools/sound-parity/capture.py`, `tools/sound-parity/budget.ron`, `crates/xtask/src/sound_parity.rs`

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
   the first less the second. An onset is its marker's from 50 ms before its step
   (`MARKER_EARLY`: quad-snd plays a marker taken at its block's edge at once, and the
   recording's start is a few milliseconds off the wall clock) up to, not including,
   0.45 s after it (`MARKER_APART`, the least two steps are apart). A marker unheard,
   or an onset outside that, is an underrun, never a latency. The row keeps each marker
   (`markers`), so a calibration sees the waits spread.
3. **The gate's cells read each run's `latency_ms` as before**, so a job's median of
   means is the mean a game hears. A run with no latency (a marker unheard) leaves its
   pair out of both sides: `performance` and `old_new` set each run against the other
   side's run of its own `pair` (`paired` in `crates/xtask/src/sound_parity.rs`), where
   they had zipped each side's values by position, so one missing value shifted every
   pair after it onto another's runs.
4. **Every latency limit is set again by its rule** over a 20-run calibration of this
   change (`calibrate_own`'s report, `latency_calibration`, in xtask's tests): calibration
   run 50490312851, whose 19 jobs that recorded passed every latency cell. A limit the
   rule would loosen that no job went past stays, as `budget.ron`'s rule says; a
   loosened one would need its `raises` entry. Windows' and macOS's `own` rows gain
   `path_ms` by ADR-0229's rule, as Linux's has.

## Consequences

- A latency cell reads the sound, not where in the period the probe's play landed: a
  change to when the stream starts no longer moves it, and a run's spread holds the
  runner's noise rather than a period, so the limits are tighter. Over calibration run
  50490312851 the in-house `own` spreads were at most 0.20 (Linux), 0.15 (Windows) and
  0.27 (macOS), against the 1.02, 1.52 and 1.82 one play a run needed, and `own`'s
  latency ceilings fell from 28, 40 and 27 ms to 21, 38 and 21.
- A drift of the path shows on every in-house platform, not Linux alone. Windows' has
  two values by its runner (about 15.5 ms and 24.4 ms), which its limit holds both of.
- Each perf run plays about 2.8 s longer (five more markers), on every platform and
  both sides of `old_new`: a few minutes a sound-parity job.
- The mean is of six samples of a sawtooth. On the in-house backends, whose periods
  (10 to 13 ms) the stretch holds several times over, a run's mean moved by 1.7 to 2.1
  ms from one run to the next (4.0 on Windows, across its two kinds of runner). On quad-snd natively the stretch is its one block, and
  the stretch that holds the point where its wait wraps puts its marker at either end
  of it: a run's mean moved by 7.1 ms on Linux (9.6 before the stretches lay whole
  blocks apart), so `linux-native`'s `performance` latency limits, which every job kept
  within, stay as they were. More markers would narrow it; quad-snd's rows leave with
  ticket 3079.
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
