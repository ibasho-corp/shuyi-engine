---
id: "4227"
title: "The sound gate's latency is a mean over the output's period, and Windows' and macOS's in-house paths are held apart as Linux's is"
type: infra
milestone: "Engine: in-house platform"
model: opus-5.5 / gpt-6.2-sol
effort: high
status: in-progress
blocked_by: []
nick_input: none
completed:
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

- [ ] `own."windows-in-house".path_ms` and `own."macos-in-house".path_ms` exist, each from a named 20-run calibration.
- [ ] A job's latency cells read plays spread over the whole period, and none of the 20 runs has a latency cell inconclusive for a spread that straddles a callback.
- [ ] Every loosened limit has a `raises` entry (`cargo xtask sound-parity budget --base origin/main` passes).
- [ ] The book's chapter is updated, or the completion notes have a `Book:` line saying why not.
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `capture_test.py` for the spread moments and how a job's latency is read
  from them.
- Integration: the 20-run calibration.

## Progress

- Steps 2 (probe and capture): the probe plays six markers at spread moments, `capture.py` reads each one's onset and a run's latency and wait as their mean (`capture_test.py`'s `Markers`); `calibrate_own` reports `path_ms` and every latency limit by its rule. Next: push, and the 20-run calibration (steps 1 and 3 from it).
- Two-run check (calibration run 50445414520): every platform's markers read as meant, but a third of quad-snd's Linux runs were refused as a marker unheard: its markers taken at a block's edge read up to about 5 ms before their step. `capture.py` now takes an onset from 50 ms before its step to 0.45 s after (`MARKER_EARLY`, `MARKER_APART`). Next: the 20-run calibration.
- First 20-run calibration (run 50455582119, `f916c7c26`): every in-house latency spread fell (Linux own 0.19, Windows 0.33, macOS 0.25, against 1.02, 1.52 and 1.82), but quad-snd's Linux row would have loosened to 1.94: its wait follows its 93 ms block to 1.7 ms, and the stretches 0.55 s apart drifted 7 ms a marker against it, so a run's mean moved 9.6 ms. The stretches now begin six blocks apart, one block long. Main merged (3363's `skipped` counts its window from the last marker, its cycles from the first sound). Next: a second 20-run calibration of that, and the limits from it.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
