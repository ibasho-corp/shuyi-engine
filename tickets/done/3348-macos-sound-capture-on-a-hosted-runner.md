---
id: "3348"
title: "A route to record macOS's sound on a hosted runner: a loopback device of our own, proven sample for sample in CI"
type: infra
milestone: "Engine: in-house platform"
model: opus-5.5 / gpt-6.1-sol
effort: xhigh
status: done
blocked_by: ["3032"]
nick_input: none
completed: 2026-11-30
---

# 3348 — A route to record macOS's sound in CI

## Context

2573's rule (ADR-0067) is that a port's new sound output can't support a parity
claim until its real output is recorded and judged, and 3032 was to make a route
work on a suitable runner "or remain blocked there with the old backend". 3032 built
and tested the in-house backend on Apple silicon and Intel runners and checked its
oldest macOS (`sound-macos` in `.github/workflows/sound-parity.yml`,
`tools/sound-parity/mac-floor.sh`), but recorded nothing: `macos` is `Blocked` in
`tools/sound-parity/budget.ron`, and `cargo xtask sound-parity port-ready macos`
refuses. 3084 can't make the in-house backend macOS's default until it passes.

What 3032's runs found about the hosted runners (the step *What this runner offers
as sound* prints them, CI run 45135973272):

- `macos-15` (Apple silicon, macOS 15.8.2): the default output is "Apple Virtual
  Sound Device", 2 channels at 48,000 Hz; beside it Apple's "Null Audio Device", 2 in
  and 2 out at 44,100 Hz, not the default.
- `macos-15-intel` (macOS 15.7.9): "Null Audio Device" alone, the default in and out,
  at 44,100 Hz. Intel Macs aren't supported
  ([decision of 2026-11-29](../../docs/decisions.md#2026-11-29-macs-from-the-m1-on-no-older-macs)),
  so this runner is only a clue about the null device.
- System Integrity Protection is off on both, so the runner's permission database can
  be written to, as the runner images do for their own tools.
- The in-house probe opened the default device on both and played (its log's
  `silent_because` was `null`).

Whether the "Null Audio Device" gives back on its input what its output plays is not
known: find out before writing a device of our own.

The way Windows was solved ([ADR-0075](../../docs/adr/0075-in-house-sound-output-cpal-beside-quad-snd-a-worklet-fed-by-messages-and-a-virtual-endpoint-for-windows-evidence.md)):
a virtual render endpoint installed on the runner, and the system's own loopback
recorded. On macOS the usual virtual device on CI runners is GPL-3.0, which ADR-0002
§8 denies (2573: no denied capture drivers).

**From 3032 (done):** 3320's per-track stall counts hold macOS once it records:
no stalled frame in its calibration runs (the probe's `streams` line,
`stalled_frames` in a timing's metrics, which fail both `underruns` cells), and the
`sound-feed` thread either raised without rights a player lacks or its ring sized to
the measured margin (`lowest_margin`). `shuyi_sound_out::raise_worker` says false on
macOS; an app's main thread there already runs at the user-interactive QoS class,
so "above the game" would need more than a QoS class (a Mach time-constraint policy,
which the output's own thread already has). On Linux the ring was enough: in CI run
46301060422 it never held fewer than 3,328 of its 4,096 frames.

## Nick input

None. A paid runner or a new legal duty would be a product decision; don't assume one.

## Scope

**In:**
- A capture route on a hosted `macos-15` (Apple silicon) runner, recording what the
  default output plays at 44,100 Hz, 16-bit stereo, as `capture.py`'s other
  platforms do. Candidates, in the
  order to try:
  1. the "Null Audio Device" as the default output, if its input returns what it
     plays, set to 44,100 Hz as Windows' endpoint is;
  2. a Core Audio process tap (`AudioHardwareCreateProcessTap`, macOS 14.2 and later)
     on the probe's process, with the tap's permission granted on the runner;
  3. an Audio Server plug-in of our own: an output device whose samples a matching
     input device gives back, written from Apple's `AudioServerPlugIn.h`
     documentation, MIT OR Apache-2.0, built and installed in the job, never shipped.
- `capture.py macos` (and `--new-probe`, `--only`, `--take-device` if a device can be
  taken away), the probe's CPU and memory on macOS, `macos` and `macos-in-house` as
  `Captured` and `NewBackend` in `budget.ron` with limits calibrated from
  `calibrate.yml` runs named beside them, and `port-ready macos` passing.
- An ADR for the route.

**Out (do not do):**
- A third party's GPL or paid driver.
- Making anything the default (3084).
- Intel runners or an Intel `macos` cell: Macs are Apple silicon alone (decision of
  2026-11-29; 3359 removes the Intel runner from `sound-macos`).

**Estimated size:** about 1,200 lines (code 700, tests and CI 300, docs 200) with a
plug-in of our own; about 500 with a tap.

**Split:** past 1,000 lines, the plug-in and its install land first, with a CI step
proving a tone played to it comes back, and the harness's `macos` platform second.

## Implementation steps

1. Try the null device's loopback, then the tap, then the plug-in.
2. Prove a known tone round-trips sample-exactly, as `install-endpoint.ps1` did.
3. Add `capture.py macos`, then the budget's rows, then calibrate.

## Acceptance criteria

- [ ] ~~quad-snd's and the in-house backend's real output on macOS are recorded in CI and
      every `macos` and `macos-in-house` cell is mandatory and passes.~~ (not done: moved
      to 3360 at the ticket's split: the route is here, proven in CI; both backends were
      recorded through it on the scratch branch, below, and 3360 records them in CI.)
- [ ] ~~`cargo xtask sound-parity port-ready macos` passes, and CI's step that expected it
      to fail is gone.~~ (not done: moved to 3360 with the recordings; `macos` stays
      `Blocked`, naming 3360.)
- [x] No denied or paid driver is installed. (Shuyi Loopback is our own, MIT OR
      Apache-2.0, built in the job; nothing of a third party's.)
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Integration: a known signal through the route, compared sample for sample; the
  fault fixtures caught on macOS's recordings as on the others.

## Completion notes

**What was done.** The three candidates were tried in the ticket's order, on hosted
`macos-15` runners (macOS 15.8.2, image `macos-15-arm64` 20261118), in scratch runs of
a branch never merged (`scratch/3348-mac-tap`):

1. **The Null Audio Device's loopback: no.** It is Apple's NullAudio sample driver
   (`com.example.apple-samplecode.NullAudio`, in `/Library/Audio/Plug-Ins/HAL`), and
   its input gave 189,440 frames of exact zeros while `afplay` played noise to it as
   the default output at 44,100 Hz (run 46371504550).
2. **A Core Audio tap: records, but never sample-exact.** The system asks a person
   before a process taps others' sound and gives silence meanwhile; granting
   `kTCCServiceAudioCapture` in both TCC databases to the process it holds
   responsible, `/opt/hca/hosted-compute-agent` (`launchctl procinfo`), made the tap
   record, and TCC's log showed it allowed. But noise written straight into the null
   device's I/O came back flat to 18 kHz, 13.6 dB down at 19–20 kHz and 43 dB above
   20.5 kHz; at 48,000 Hz 3.3 dB down at 21 kHz and 39 dB at 23 kHz; a 1 kHz sine at
   80 dB SNR. The same on both devices, through a tap of the device's stream, a global
   tap and a mixdown of one process, in an aggregate clocked by the device or by the
   tap alone, with drift compensation on or off (runs 46374395780, 46376334338).
3. **An Audio Server plug-in of our own: yes.** Shuyi Loopback
   (`tools/sound-parity/loopback/`): one device, a stereo output and a stereo input,
   32-bit floats at 44,100 Hz alone, the host's clock, no controls; the mix written
   for a sample time comes back on the input at that time, and leaves silence.
   `install-loopback.sh` builds it, signs it ad hoc, installs it and starts the sound
   server again (refusing outside GitHub Actions). `mac-record.m` makes it the default
   output and writes its input as `parec` writes a monitor, saying its rate and each
   loss; `capture.py`'s `DeviceRecorder` reads it and refuses a recording with a loss.
   `loopback_test.py` has `afplay` play two seconds of noise that differs by channel
   through it: all 88,200 frames came back exactly, between exact silences (run
   46377844321). CI's new `sound-parity-macos` job does the same on every sound PR,
   recording again, up to three times, a round trip the recorder says lost frames, as
   `capture.py` does every recording (`whole`, 2047): the PR's first run lost 1,024
   frames to an overload of the loopback's I/O,
   and `capture_test.py` holds the comparison to each fault it must catch (silence, a
   level, a channel swap, a lost frame, sound around the signal, a cut end) and the
   recorder's refusal of a loss. The route's decision is
   [ADR-0179](../../docs/adr/0179-macos-sound-evidence-a-loopback-device-of-our-own-on-the-runner.md).

Reading a device's input needs the microphone permission, which the runner image
already grants the agent: nothing is written to TCC on this route.

**Both backends recorded through it** (scratch run 46377844321, commit 12d83567, the
harness's `macos` mode of `capture.py` from the scratch branch): the gate, run by hand
on those recordings with `budget.ron` marking macOS recorded and Linux's limits
borrowed, passed 94 of 119 cells. quad-snd's scenario, repeat and fault cells all
passed but `ogg_44k`, whose oracle the hand-run lacked; the in-house backend's all but
`ogg_48k` and both `underruns` cells, which its feeder's stalls fail (music stalled
512 to 1,024 frames in most timed plays, the output's buffer never dry). Six
recordings lost frames to an overload of the loopback's I/O and were made again. 3360
has all of it, and that `macos` mode, finished and tested in that run, is on the branch
`stack/3360-the-sound-gates-record-macos`, stacked on this one, unchanged, for 3360's PR (a split keeps
finished work, 3554).

**Deviations**

- **Split at the ticket's `Split:` line.** The route alone is 1,334 counted lines,
  and the harness's `macos` mode, its CI and the budget's rows add about 500 more on
  the scratch branch, past the 1,000 the line names, so the plug-in, its install and
  the CI step proving a tone comes back land here, and the harness's `macos`
  platform, its budget and its calibration are 3360. The first two acceptance boxes
  went with them, struck above, and the title says the route alone. 3084 now waits on
  3360 too. `budget.ron`'s `macos` stays `Blocked`, naming 3360, and CI's step that
  expects `port-ready macos` to fail stays until 3360 records.
- **No `capture.py macos` here.** Only the recorder it will use (`DeviceRecorder`) and
  the device's name (`MAC_DEVICE`).
- **`sound-macos` lost its step *What this runner offers as sound*,** which 3032 left
  for this ticket's try: `sound-parity-macos` prints the runner's devices now.
- **`_typos.toml` accepts `numer`,** the field of macOS's `mach_timebase_info_data_t`
  the loopback reads its clock with.
- The ticket was a day old: nothing to check against the code.

**What it is written from.** The plug-in is our own code against the interface
`AudioServerPlugIn.h` declares and Apple's documentation of it; the recorder against
`AudioHardware.h`'s. No file of another project is copied: Apple's NullAudio sample
was read about only for what its device does (its input is silence), and BlackHole
(GPL-3.0) was neither read nor used.

Follow-ups: 3360

Book: none, no public API changed.

Skills: none, no schema, template, format or problem code changed.
