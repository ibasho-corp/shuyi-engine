---
id: "4044"
title: "quad-snd's perf decodes wait for its audio thread's frees, so macOS reads the injected slowdown of its Ogg decode as a doubling again"
type: bug
milestone: "Engine: in-house platform"
model: opus-5.5 / gpt-6.2-sol
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-17
---

# 4044 — quad-snd's perf decodes wait for its audio thread's frees, so macOS reads the injected slowdown of its Ogg decode as a doubling again

## Context

Found by ticket 4009. The judge `sound-parity / sound-parity` failed the
mandatory cell `macos slowdown:decode_ogg_ms` in 3 of 40 runs of two
calibrations, each with nothing else of macOS's failing:

| Calibration | Run | Detail |
| ----------- | --- | ------ |
| 49663325364 (3996's) | 2 | median ratio 1.412, spread 0.324 |
| 49724715213 (4009's) | 2 | median ratio 1.414, spread 0.519 |
| 49724715213 (4009's) | 7 | median ratio 1.459, spread 0.245 |

The cell (`crates/xtask/src/sound_parity.rs`, `performance_cells`) passes
when the `burn` side, which doubles each phase's work, reads above the
metric's `max_ratio` (1.29 for `macos` in `tools/sound-parity/budget.ron`)
**and** at least `MIN_SLOWDOWN` (1.5). These runs read 1.41 to 1.46: above
the limit, so a real slowdown of that size would still fail `perf:`, but
under the floor.

It is the case 3360 met on the same runner: the injected slowdown read as
little as 1.33 on file reads and 1.47 on quad-snd's WAV decode, so macOS holds
neither (`budget.ron`'s comment above `"macos"`). 3360 calibrated the Ogg
decode's least at 1.74, over 20 runs; 40 more runs found 1.41. The class is
every `slowdown:` cell of a platform on a shared virtual machine: the WAV
decode was the first, this is the second.

`tools/flaky.ron` lists the cell, naming this ticket.

## Nick input

None.

## Scope

**In:**

- Find why the doubled work reads as less than 1.5 here: the burn side's
  samples (`perf.jsonl`, side `burn`) against `a`'s in the three runs'
  artifacts (`sound-parity-run-2` and `-run-7` of 49724715213,
  `sound-parity-run-2` of 49663325364), and how many pairs each has.
- Fix it so the cell catches a doubling on macOS, or drop the metric from
  `macos` as 3360 dropped the WAV decode, if the samples show the runner
  can't hold it: either way for every `slowdown:` metric of `macos` and
  `macos-in-house` that the samples show reading under 1.5.
- `tools/flaky.ron`'s entry naming this ticket goes with the fix.

**Out (do not do):**

- Lowering `MIN_SLOWDOWN` for every platform.
- The macOS recorder's lost frames (4045).

## Implementation steps

1. Read the three runs' `macos/perf.jsonl`: each pair's `a`, `b` and `burn`
   for `decode_ogg_ms`.
2. Decide between more pairs, a longer decode per sample, or no `macos`
   Ogg row, and write the reason in `budget.ron`'s comment.
3. A 20-run calibration (`calibrate.yml`, `job=sound-parity`) with no
   `macos` or `macos-in-house` `slowdown:` cell failing.

## Acceptance criteria

- [x] The cause is named from the samples, and fixed or the metric
      dropped from `macos` with why.
- [x] A 20-run calibration with no macOS `slowdown:` cell failing.
- [x] `tools/flaky.ron` names no done ticket.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `sound_parity`'s tests, for any change to the cell.
- Integration: the 20-run calibration.

## Completion notes

**The cause, from the samples.** All 40 macOS jobs of the two calibrations,
not only the three that failed, each with nine pairs (so not too few pairs).
The probe doubles a phase by spinning as long again as it took, so a slowed
sample is twice that run's own work: the doubling read under 1.5 because the
slowed runs did their own Ogg decodes faster. Halved, they took 0.876 of the
`a` and `b` runs' (median of the 40 jobs; under 1 in 38), and their samples
were steady (398–468 ms in job 2 of 49724715213) where `a` ranged 222–438.
Not the runner's noise: quad-snd's WAV decode read 1.021 and the in-house
backend's Ogg and WAV decodes 0.999 and 0.993. quad-snd 0.2.8 decodes on the
caller's thread and hands the samples to its CoreAudio thread, which drops a
deleted sound at its next callback. So the eight WAV sounds were freed during
the Ogg decodes in the unslowed runs, and in the spin after the WAV decodes in
the slowed runs alone. The in-house decodes free nothing on another thread.

**The fix.** The probe waits 0.25 s, untimed, before each of quad-snd's decode
measures, on every side (`PERF_FREED`, `crates/app/examples/sound_probe.rs`).
The metric stays on `macos`: the runner holds it once the slowed runs see what
the others do. `budget.ron`'s comment above `"macos"` and the README's
*Performance* say why. No limit changed, and `MIN_SLOWDOWN` stays 1.5.
`slowdown:` cells on every platform now end with the slowed runs' own work
against the others' (`own_work` in `sound_parity.rs`): under 1 says the spin
changed what the measure sees, not that the pairs were noisy.

**The calibration.** Run 49969014837, 20 runs of `f87e8a39`: no macOS
`slowdown:` cell failed, and every macOS job passed. quad-snd's Ogg doubling
read at least 1.717 (before: 1.412), median 1.942 (1.792), its own work 0.947
of the others' (0.876). The least of each held macOS metric: quad-snd's Ogg
1.717 and CPU 28.5; the in-house WAV 1.718, Ogg 1.640 and CPU 16.1. The two
failed runs (7 and 15) failed `linux-in-house old-new:latency_ms`, which 3958
lists from calibrations before this change: the wait is not in the in-house
build, and latency is read before the decodes.

**Its residue.** The slowed runs' own Ogg work still reads a little under 1
(0.947): the 0.25 s may not cover every free on a busy runner. The tail is
now 1.72 against the floor's 1.5. No ticket: the cell names it if it grows.

4218 found the same cell in PR #1011's run, and its entry was this one's
(4219). This fix and its calibration are what 4218 asks for: its note says
so, and it moves to `done/` on its own.

Guard: every `slowdown:` cell, on every platform, fails a doubling read under 1.5, and its detail now says when the slowed runs' own work differs from the others'; `a_slowdown_cell_says_how_fast_the_slowed_runs_own_work_was` holds that on job 2's samples, and `the_gates_doubling_is_the_captures_burn` holds the gate's factor to `capture.py`'s `BURN`
Coordinated: 3377 (4044 lands first; 3377 merges main after, its calibration unaffected: its CPU is read over the playing window, before the decodes)
Coordinated: 3284, 2359, 3511, 4212, 3755, 4221, 3777 (no overlap)
Book: none, the sound gate's tooling changed, not the engine's API
Skills: none, no schema, template, format or problem code changed
Follow-ups: none
