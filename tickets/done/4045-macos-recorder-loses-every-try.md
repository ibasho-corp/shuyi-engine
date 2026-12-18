---
id: "4045"
title: "The macOS recording job fails when the runner's machine stops in each of a play's six recordings"
type: bug
milestone: "Engine: in-house platform"
model: opus-5.5 / gpt-6.2-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-12-17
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
  the whole step, for every play `whole` retries on macOS, for
  `write_mac_device_loss` and for `loopback_test.py` (one `Patience`,
  `capture.py`).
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

- [x] The bursts are measured from the two logs, and the fix sized from them.
- [x] A 20-run calibration with no `sound-parity-macos` job failing on
      lost frames.
- [x] `tools/flaky.ron` names no done ticket.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `capture_test.py`, a burst of lossy plays outlasted.
- Integration: the 20-run calibration.

## Completion notes

**The bursts** (jobs 153176451286 and 153176451460 of calibration run
49724715213):

- Run 16: lossy recordings all through the step, the machine stopping
  8 to 85 ms, about one every 30 to 60 s; from 06:52:34 on, 12 of the
  last 14 recordings lost frames, one every 7 s, until the play in its
  sixth try failed at 06:54:11: 97 s or more, not ended.
- Run 11: three minutes with none, then from 07:00:36 the job's last six
  recordings, one every 4.4 s: 27 s or more, not ended.
- The stops fell anywhere in a recording (frames 1 536 to 307 712), so
  no part of one is safe to keep: the fix waits the burst out (Q2).

**The fix.** `Patience` (`tools/sound-parity/capture.py`): after six
quick tries a macOS play is recorded again 15 s apart while under 300 s
from its first try (`MAC_WINDOW_S`, three times run 16's burst), and one
step spends at most 900 s on such tries, both backends' plays together
(`MAC_BUDGET_S`; run 16's step took 18 minutes, the job may take 90).
`whole`, `write_mac_device_loss` and `loopback_test.py` share it, and a
macOS recording made outside such a retry is refused at once
(`waits_bursts_out`, in `DeviceRecorder` and `mac_device_loss`).
`tools/flaky.ron`'s entry is gone.

**Calibrations** (`calibrate.yml`, `job=sound-parity`, 20 runs each):

- 50133805957, on the first fix: 19 of 20 `sound-parity-macos` jobs
  passed; run 12 failed in `loopback_test.py`, which still had its own
  three quick tries (a burst lost all three in 13 s). That is the
  deviation below.
- 50160650942, on the fix that covers it: 20 of 20 passed, with 3 to 32
  lossy recordings made again in each job. In run 9 one play lost frames
  in all six quick tries (22:44:27 to 22:45:04) and its seventh, after
  the 15 s pause, came back whole: the job 4045's runs 11 and 16 failed
  as.
- Other failures in them, none on macOS or lost frames:
  - 50133805957's gate (`sound-parity / sound-parity`): run 10
    `linux-in-house` `perf:latency_ms` and `own:latency_ms`
    inconclusive; run 11 `linux-in-house` `own:cpu_ms` and
    `own:latency_ms` inconclusive; run 14 `windows` `perf:decode_wav_ms`
    failed (ratio 1.070); run 20 `linux-in-house` `old-new:latency_ms`
    failed (ratio 0.649).
  - 50160650942's gate: run 4 `linux-in-house` `perf:latency_ms` and
    `own:latency_ms` inconclusive; run 6 `linux-in-house`
    `perf:decode_ogg_ms` inconclusive and `windows` `perf:latency_ms`
    failed (ratio 1.105); run 17 `linux-native` `perf:cpu_ms` failed
    (ratio 1.055); run 18 `linux-in-house` `own:cpu_ms` failed (0.763
    of the reference's), and `repeat:loop` and `fault:loop` "missing
    marker" (correlation 0.895 and 0.903, under 0.95).
  - 50160650942's run 1, `sound-parity-windows`:
    `audio::in_house::tests::a_track_run_dry_by_a_burst_of_the_mix_is_heard_again`.
  - 3958 already lists that test and `old-new:latency_ms`. No ticket:
    the timing cells are the gate's flakes, which 4222 reshapes, and
    the loop's missing marker was seen once; each is listed here with
    its run, for them.

**Deviations:**

- The first fix covered `whole` on macOS and `write_mac_device_loss`,
  as the ticket's scope named, and missed `loopback_test.py`, a third
  macOS recorder; the first calibration found it. The scope now names
  it, and the guard is at the recorder, not a list of callers.
- CI's `sound-give-up` failed on this PR as on `main` since #1034:
  the give-up chain removed `xtask`'s `sha2`, which `fix.rs` (3755)
  now uses too. Claimed as the shared failure
  `sound-give-up-db5a07f9ec39` (`cargo xtask fix`) and fixed here, in
  the same `footprint.ron`: the chain keeps `sha2` and rewrites its
  comment. Checked by applying the chain in a scratch worktree, then
  running CI's steps after it: `xtask` builds, its tests pass, and
  nothing of the sound gate is left.

Guard: `DeviceRecorder` and `mac_device_loss` refuse a recording no
`outlasted` with a window makes (`waits_bursts_out`), so any macOS
recording, in any script, retried with quick tries alone fails on its
first run; `capture_test.py`'s `EveryMacRecording` holds the refusal,
and `Burst` that a burst longer than the tries is outlasted, a longer
one fails in bounded time, and the step's budget is shared.

Follow-ups: none

Book: none, a CI tool's retries, nothing a game uses.

Skills: none, no schema, template, format or problem code changed.

No break. No game-facing change: `capture.py` is the sound gate's CI
tool, shipped in no game.

Coordinated: no peers (`cargo xtask tickets peers` listed none to tell).
