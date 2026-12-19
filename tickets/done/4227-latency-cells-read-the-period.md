---
id: "4227"
title: "The sound gate's latency is a mean over the output's period, and Windows' and macOS's in-house paths are held apart as Linux's is"
type: infra
milestone: "Engine: in-house platform"
model: opus-5.5 / gpt-6.2-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-12-19
---

# 4227 — The sound gate's latency over the whole period

## Context

Ticket 3385 found that the gate's latency (`latency_ms`) is one play per probe
run, and so one moment's wait for the output's callback: the probe plays its marker
a fixed time after the play that opened the output, so within a job every run lands
at about the same moment of the period. Ticket 3370 moved that moment on Linux by a
few milliseconds, and the in-house latency went from 14–18 ms to 11–13 or 19–23 ms
while the output's path stayed 9.30–9.57 ms (scratch calibration 50244476122).
`old_new`'s latency cell failed about one job in five, and a job whose runs fell on
both sides of a callback was inconclusive.

ADR-0240 split the latency on Linux: the in-house probe says how long the marker
waited for its callback (`taken_ms`), `capture.py` writes the rest as `path_ms`, and
`own."linux-in-house".path_ms` holds the path, which a play's moment moves by 1.8
ms at most, never a period. The
other cells still read one moment's wait, on every platform:

- Windows' and macOS's in-house probes already say `taken_ms` (it is native, not
  Linux's), and `capture.py` already writes their `path_ms`, but `budget.ron` has no
  limit for it, so nothing holds their paths apart.
- Every `latency_ms` cell (`performance`, `own`, `old_new`, on every platform and
  for quad-snd too) is one moment's wait plus the path. Their limits and spreads hold
  a whole period of the wait, so a drift of up to a period passes unexplained, and a
  job straddling a callback is inconclusive.

## Nick input

None.

## Open questions

- Q1 [technical] Spread the marker across a job's runs (one play a run, each at another moment), or within each run (several plays, the run's latency their mean)? | default: within each run | settled by agent: Scope, *The timed workload's latency*: within each run, so each run already reads the mean and the runs' spread stays narrow; one play a run would make every job's spread a whole period
- Q2 [technical] How many markers a run, how far apart, and at which moments? | default: six, at least 0.45 s apart, each at a moment drawn in its own sixth of 100 ms | settled by agent: `MARKERS`, `MARKER_APART`, `MARKER_SPREAD`, `MARKER_EVERY` and `marker_moments` in `crates/app/examples/sound_probe.rs`: six, each in its own sixth of a stretch one quad-snd block long (93 ms), the stretches six blocks apart, so the moments cover quad-snd's block evenly; the marker sounds 0.3 s and the next may wait a period less, so five blocks (0.46 s) keep each onset past the last marker's sound; drawn afresh each run, so no two runs sample the period alike
- Q3 [fact] Does the gate's code read one marker anywhere? | default: no, it reads each run's `latency_ms` | settled by doc: `crates/xtask/src/sound_parity.rs` `performance_cells`, `own_verdict` and `old_new_cells` read `metrics.latency_ms` of each row; only `capture.py` finds onsets
- Q4 [technical] An ADR? | default: yes, ADR-0240 §4 says the cells read one play's moment | settled by agent: a new ADR extends ADR-0240 (§4 and §5), which stays accepted

## Scope

**In:**
- `own."windows-in-house".path_ms` and `own."macos-in-house".path_ms`, by ADR-0229's
  rule over a 20-run calibration of the branch, each with its comment.
- The timed workload's latency over the output's period: the probe plays the marker
  at moments spread over more than the longest period of any backend (quad-snd's
  native blocks are 4096 frames, 93 ms), so a job's median is the mean a game hears,
  not one moment's luck; `capture.py` and the gate read it so. Every latency limit
  the change moves is set again by its rule, with a `raises` entry where one loosens.
- The comments above the latency rows say which part they hold.

**Out (do not do):**
- Linux's `path_ms` row: 3385 set it.
- Removing quad-snd or `old_new`: 3079.
- Making the sound faster.

**Estimated size:** about 500 lines (probe and capture 120, tests 80, budget and
comments 200, docs 100).

## Implementation steps

1. Calibrate the branch with Windows' and macOS's `path_ms` read from `perf.jsonl`
   (`calibrate_own` in xtask's tests), and add their `own` rows.
2. Spread the marker's moment over the period in the probe (both backends, natively
   and in the browser), and have each job's latency be over all of them.
3. Calibrate 20 runs, set every latency limit the change moved by its rule, with
   `raises` entries and `version` raised.
4. Rewrite the latency rows' comments.

## Acceptance criteria

- [x] `own."windows-in-house".path_ms` and `own."macos-in-house".path_ms` exist, each from a named 20-run calibration.
- [x] A job's latency cells read plays spread over the whole period, and none of the 20 runs has a latency cell inconclusive for a spread that straddles a callback.
- [x] Every loosened limit has a `raises` entry (`cargo xtask sound-parity budget --base origin/main` passes).
- [x] The book's chapter is updated, or the completion notes have a `Book:` line saying why not.
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `capture_test.py` for the spread moments and how a job's latency is read
  from them.
- Integration: the 20-run calibration.

## Completion notes

**A run's latency is the mean of six markers over the output's period** (ADR-0241,
which amends ADR-0240 §4). The probe's timed workload plays the marker six times
(`MARKERS`, `play_markers`, `marker_moments` in `crates/app/examples/sound_probe.rs`),
on both backends, natively and in the browser. Each marker plays at a moment drawn
afresh each run in its own sixth of a stretch one quad-snd block long (4,096 frames,
93 ms). The stretches begin six blocks apart, so the moments cover quad-snd's block
evenly and the in-house periods (10 to 13 ms) several times over, and two markers are
at least 0.45 s apart (a compile-time assertion holds it). Each marker's step says its
wall clock, its moment and, on the in-house backend natively, its wait for the
callback. `capture.py` finds each onset past the marker before and its 0.3 s of sound
(`marker_onsets`), and writes the run's `latency_ms` and `taken_ms` as the six
markers' means and `path_ms` as their difference. It keeps each marker in the row
(`markers`) and counts gaps from the last marker's onset. A marker unheard, or an onset
more than 50 ms before its step or 0.45 s after, is an underrun, never a latency. The
gate's own code is unchanged. `capture_test.py`'s `Markers` tests the onsets, the
means, the unheard markers and a marker heard early, and holds `capture.py`'s
`MARKERS` and `MARKER_APART` equal to the probe's. `calibrate_own` in xtask's tests
now also reports `path_ms` and every `performance` and `old_new` latency limit by its
rule (`latency_calibration`).

**The calibration** is run 50490312851: 20 runs of `035e5e1ae`, this branch with main
merged. Job 8's Linux job stopped at the flaky `shuyi-app` test
`a_track_run_dry_by_a_burst_of_the_mix_is_heard_again` (4223's, in `tools/flaky.ron`)
before it recorded anything, so 19 jobs recorded. Every latency cell of those 19 passed
under the old limits. The only failure among them, job 15's `macos-in-house
perf:decode_wav_ms`, is not a latency cell. Judged again here with the new budget
(`cargo xtask sound-parity perf` over each job's artifacts), every latency and path cell
of the 19 passes.
- `own."windows-in-house".path_ms` is `(max: 31, max_spread: 0.41)`: medians 15.52 to
  24.76 ms, spread at most 0.201. The path has two values by runner, about 15.5 ms in
  five jobs and 24.4 ms in the rest, as Windows' old-new latency ratio does.
- `own."macos-in-house".path_ms` is `(max: 14, max_spread: 0.19)`: medians 9.76 to
  11.18 ms, spread at most 0.091.
- Every other latency limit moves to its rule, and each one tightens. The `own`
  latency spreads fall from 1.02, 1.52 and 1.82 to 0.40, 0.30 and 0.55 (Linux, Windows,
  macOS). `old_new`'s Linux ratio falls from 0.81 to 0.59.
- `linux-native`'s `performance` latency limit (1.20, 0.46) stays. Every job kept
  within it, and the rule would loosen it to 1.38 and 0.91: quad-snd's wait follows
  its block to 1.7 ms, but the stretch holding the point where its wait wraps lands
  either end, so a run's mean still moves about 7 ms. Linux's old-new latency spread
  (0.29) stays for the same reason: the rule would loosen it to 0.43, and no job went
  past it. Nothing loosened, so there is no `raises` entry, and `version` is 16.

Deviations:
- The stretch is exactly one of quad-snd's blocks, not "more than the longest period"
  (Scope). The first 20-run calibration (run 50455582119, `f916c7c26`) spread the
  markers 0.55 s apart over 100 ms. That drifted 7 ms a marker against quad-snd's block,
  and the rule would have loosened `linux-native` to 1.94. Lying whole blocks apart
  makes the six moments a sixth of the block each, and cut its run-to-run noise from
  9.6 to 7.1 ms.
- The two-run check before it (run 50445414520) refused a third of quad-snd's Linux
  runs as a marker unheard: a marker taken at its block's edge reads up to about 5 ms
  before its step. `capture.py` now takes an onset from 50 ms before its step.
- Merged with 3363 (#1045): its `skipped` refusal counts its window from the last
  marker's onset (`last_marker`), and its 512-frame cycles still from the recording's
  first sound, as its session asked. Otherwise the markers' silences, which end on a
  cycle, would have refused every macOS timing. `capture_test.py`'s `Skipped` now plays
  six markers before everything, and tests both.
- Linux's `path_ms` row is untouched (**Out**), though this calibration reads it at
  8.57 to 9.50 ms.
- From CodeRabbit's review of #1063, three changes:
  - The gate's `performance` and `old_new` cells, and the calibration helpers, now
    match each side's runs by their `pair` (`paired`, `paired_by` in
    `crates/xtask/src/sound_parity.rs`). They had zipped each side's values by
    position, so a run with no value shifted every pair after it onto another's runs.
    A run with no latency became likelier once an unheard marker gave one.
    `a_run_without_a_value_leaves_its_pair_out_of_both_sides` holds it.
  - `skipped` counts the markers the probe said it played (`markers_played`), not
    always six, so an older probe's one-marker timing keeps its window.
  - The ADR and the README state the onset window as the code takes it: 50 ms before
    the step up to, not including, 0.45 s after.
- 1,044 counted lines, past 1,000 with the review's fixes. It would split cleanly at
  the gate's pairing by `pair` (`paired`, its test and the calibration helpers' use of
  it), which stands apart from the markers; it stays here, as the markers made the
  missing values it guards against likelier.

Book: none, the change is the sound gate's probe, capture and budget, which no
game-facing chapter names; `tools/sound-parity/README.md`'s latency paragraph says it.
Skills: none, no schema, template, format or problem code changed.
Behaviour: none a game sees; the probe is an example the sound gate builds.
No break. Nothing in the game changes: `gh search code --repo
ibasho-corp/visions-of-shuyi 'sound-parity'` finds only its pin notes, ticket 1241 and
its xtask's path to `tools/sound-parity/quad-alsa-sys-held`, which this leaves alone.
Game: nothing to adopt, the game neither builds the probe nor reads the gate.
Coordinated: 3363 (#1045 landed first; this ticket's merge moves `skipped`'s window to
the last marker and keeps its cycles from the first sound, as agreed); 4229 (#1053
landed first; no shared lines, `one_perf`'s signature kept); 4228 (separate functions
of `capture.py`, whoever lands second merges); 4231, 4232, 4223 (told, no overlap).
Follow-ups: none
