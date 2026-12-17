---
id: "4044"
title: "quad-snd's macOS Ogg decode shows the injected slowdown as 1.41 now and then, under the gate's 1.5"
type: bug
milestone: "Engine: in-house platform"
model: opus-5.5 / gpt-6.2-sol
effort: medium
status: in-progress
blocked_by: []
nick_input: none
completed:
---

# 4044 — quad-snd's macOS Ogg decode shows the injected slowdown under 1.5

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

- [ ] The cause is named from the samples, and fixed or the metric
      dropped from `macos` with why.
- [ ] A 20-run calibration with no macOS `slowdown:` cell failing.
- [ ] `tools/flaky.ron` names no done ticket.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `sound_parity`'s tests, for any change to the cell.
- Integration: the 20-run calibration.

## Progress

- Steps 1–2: read all 40 jobs' macOS samples. Cause: the slowed runs' own Ogg
  decodes took 0.876 of the others' (quad-snd frees sounds on its audio thread,
  and the spin after the WAV decodes gave it the time). Fix: the probe waits
  before each quad-snd decode measure; the cell's detail names the own work.
  Next: fast gates, push, the 20-run calibration (step 3).

## Completion notes
