---
id: "4045"
title: "The macOS recording job fails when the runner's machine stops in each of a play's six recordings"
type: bug
milestone: "Engine: in-house platform"
model: opus-5.5 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4045 — The macOS recording job fails when each of six recordings loses frames

## Context

Found by ticket 4009. In calibration run 49724715213 (20 runs), the job
`sound-parity / sound-parity-macos` failed in runs 11 and 16, both in the
step "Record both backends", each on one play whose six recordings all lost
frames (`capture.py`'s `whole`, `MAC_TRIES`):

- run 16 (job 153176451286): "the recorder lost frames 3 times (the machine
  stopped 8 ms at frame 173568; the device's I/O overloaded at frame 174080;
  1036 frames at frame 174080), in each of 6 recordings";
- run 11 (job 153176451460): "the recorder lost frames 11 times (the device's
  I/O overloaded at frame 13312; the machine stopped 24 ms at frame 13312; …),
  in each of 6 recordings".

Both jobs warned of many other lossy recordings before the one that failed
(the machine stopping 8 to 80 ms). 3360 met this first: three plays in a row
lost frames in CI run 47042748318, and it raised macOS's tries from 3 to 6
(`MAC_TRIES`, `tools/sound-parity/capture.py`). Six held in 3996's 20-run
calibration (49663325364: no macOS recording job failed) and failed twice in
4009's: the stops come in bursts longer than six plays, so more tries move the
line without closing the class. The class is every recording on a runner
whose virtual machine stops: macOS's device loss (`write_mac_device_loss`)
retries the same way.

`tools/flaky.ron` lists the job, naming this ticket.

## Nick input

None.

## Scope

**In:**

- Read both jobs' logs: when the stops came, how long, and what else the
  job ran then (the step's timings, the other plays' warnings).
- Make a recording survive a burst of the machine's stops: waiting the burst
  out before the next try (a backoff measured from the logs), or recording
  around a stop where the frames lost are outside what the cell judges,
  for every play `whole` retries on macOS and for `write_mac_device_loss`.
- `tools/flaky.ron`'s entry naming this ticket goes with the fix.

**Out (do not do):**

- Judging a recording that lost frames (2047's rule stands).
- quad-snd's macOS Ogg slowdown cell (4044).

**Estimated size:** about 250 lines (code 100, tests 100, docs 50).

## Implementation steps

1. Read jobs 153176451286 and 153176451460's logs (`gh run view 49724715213
   --log --job <id>`): each warning's time and its stops.
2. Choose the fix from what they show, with a test in `capture_test.py`
   that a burst of lossy plays longer than the tries is outlasted.
3. A 20-run calibration (`calibrate.yml`, `job=sound-parity`) with no
   macOS recording job failing on lost frames.

## Acceptance criteria

- [ ] The bursts are measured from the two logs, and the fix sized from them.
- [ ] A 20-run calibration with no `sound-parity-macos` job failing on
      lost frames.
- [ ] `tools/flaky.ron` names no done ticket.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `capture_test.py`, a burst of lossy plays outlasted.
- Integration: the 20-run calibration.

## Completion notes
