---
id: "4225"
title: "The Linux in-house sound's latency against quad-snd's is back under its limit with room, or its limit is calibrated again"
type: bug
milestone: "Engine: in-house platform"
model: opus-5.5 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4225 — The Linux in-house sound's latency against quad-snd's is back under its limit with room, or its limit is calibrated again

## Context

The sound gate's cell `linux-in-house old-new:latency_ms` (the in-house
backend's latency over quad-snd's, `tools/sound-parity/budget.ron`'s
`linux-in-house` row, `max_ratio: 0.64`) fails now and then:

- PR run 49174838642 (2026-12-13, `sound-parity / sound-parity`, step `The
  gate`): "median ratio 0.640, spread 0.055, 9 pairs";
- calibration 49726412012 (2026-12-16): job 1 of 17, 0.643;
- calibration 49859477896 (2026-12-16): jobs 1, 4, 6 and 10 of 20, 0.645
  to 0.654 (3999's notes; 3999 left Linux's sound as it was);
- calibration 50133805957 (2026-12-17): run 20, 0.649 (4045's notes).

When the limit was set (3032, over 20 runs), the ratio read **0.420 to
0.509**, and 0.64 was well past the worst. Readings of 0.640 to 0.654 are
not that noise: the Linux in-house latency rose against quad-snd's since
then (or quad-snd's fell), and the cell now sits on its limit.

`tools/flaky.ron` lists the cell, naming this ticket (3958).

**Either order with 3079:** if 3079 is done, quad-snd and the gate's
`old-new:` cells are gone (4222): do step 1 on the cell `linux-in-house
own:latency_ms` alone, and remove the entry.

## Nick input

None.

## Scope

**In:**
- Find when and why the ratio moved: the calibrations of `sound-parity`
  since 3032 (`gh run list --workflow calibrate.yml`) and the `main` runs'
  `matrix.json` artifacts give the ratio over time; the commits to
  `crates/app/src/audio/in_house/` and `tools/sound-parity/` between give
  the candidates.
- A change in the in-house backend that raised its latency is a
  regression: fix it here if it is small, else write a ticket and
  calibrate the limit meanwhile.
- A change in the measurement (the probe, the capture) or in quad-snd's
  side: calibrate the limit again (`calibrate.yml`, 20 runs), a quarter
  past the worst, as `budget.ron`'s other rows say, with the runs in its
  comment.
- Remove the cell's entry from `tools/flaky.ron`.

**Out (do not do):**
- Raising the limit with no calibration behind it.
- The gate's shape after quad-snd (4222).

**Estimated size:** about 300 lines (code 100, tests 100, docs and data
100).

## Implementation steps

1. Read the ratio over time (each `main` run's `sound-parity` artifact
   since 2026-11-29, `matrix.json`'s `linux-in-house` `old-new:latency_ms`
   cell) and find the day it moved.
2. Name the commit, and whether it changed the backend, the measurement
   or quad-snd's side.
3. Fix the regression, or calibrate the limit, as the Scope says.
4. Calibrate `sound-parity` once more (20 runs) on the result: the cell
   passes in all of them.
5. Remove the entry from `tools/flaky.ron`.

## Acceptance criteria

- [ ] The notes name the commit that moved the ratio, or say how the
      search ruled each candidate out.
- [ ] A 20-run calibration passes `linux-in-house old-new:latency_ms` in
      every run (its link in the notes), with the limit a quarter past
      its worst reading or the ratio back where 3032 measured it.
- [ ] `tools/flaky.ron` has no entry naming 4225.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Integration: the calibration runs.
- Unit: a regression test of the backend's latency, if step 2 finds a
  backend change.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
