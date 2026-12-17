---
id: "4045"
title: "The macOS recording job fails when the runner's machine stops in each of a play's six recordings"
type: bug
milestone: "Engine: in-house platform"
model: opus-5.5 / gpt-6.2-sol
effort: high
status: in-progress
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

## Open questions

- Q1 [fact] How long did the bursts last? | default: longer than six
  tries | settled by doc: jobs 153176451286 and 153176451460's logs
  (Completion notes): run 16's lasted 97 s or more (12 of the last 14
  recordings lost frames, at a play every 7 s, still going when the job
  failed), run 11's 27 s or more (the job's last six recordings, a play
  every 4.4 s); neither had ended.
- Q2 [technical] Wait the burst out, or record around a stop? | default:
  wait it out | settled by agent: Scope, *In*: a stop lands anywhere in
  a recording, at any of its frames (4 096 to 294 912 in the logs), so
  no part of a recording is safe to keep; a time window replaces the
  count.

## Scope

**In:**

- Read both jobs' logs: when the stops came, how long, and what else the
  job ran then (the step's timings, the other plays' warnings).
- Make a recording survive a burst of the machine's stops by waiting the
  burst out (Q2): after its six quick tries, a macOS play is recorded
  again, a pause between tries, while under a window of wall time from
  its first lossy recording sized from the logs, and under a budget for
  the whole step, for every play `whole` retries on macOS and for
  `write_mac_device_loss` (one `Patience`, `capture.py`).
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

## Progress

- Steps 1–2: logs read (Q1), `Patience` in `capture.py` for `whole` on
  macOS and `write_mac_device_loss`, tests in `capture_test.py` pass.
  Next: step 3, the 20-run calibration.
- Step 3, first calibration (50133805957): 19 of 20 macOS jobs passed;
  run 12 failed in `loopback_test.py`, whose three tries the fix had
  missed. It now waits bursts out too, and `DeviceRecorder` and
  `mac_device_loss` refuse a recording outside such a retry
  (`waits_bursts_out`). Next: a second 20-run calibration.

## Completion notes
