# ADR-0179: macOS's sound evidence: a loopback device of our own on the runner, recorded through its input

- **Status:** Accepted
- **Date:** 2026-11-30
- **Related tickets:** 3348 (this), 3360, 3032, 2573, 3084
- **Extends:** ADR-0067 (macOS's evidence, on a loopback device of our own),
  ADR-0075 (macOS's evidence, as Windows' is)
- **Governs:** `tools/sound-parity/`, `.github/workflows/sound-parity.yml`,
  `crates/xtask/src/sound_parity.rs`

## Context

ADR-0067 lets a port's new sound support a parity claim only once its real output is
recorded and judged in CI, and ADR-0075 got Windows there with a virtual render
endpoint installed on the runner and recorded through the system's own loopback. A
hosted macOS runner (`macos-15`, Apple silicon, macOS 15.8) has two output devices,
and neither gives back what it plays:

- **"Apple Virtual Sound Device"**, the default, is the virtual machine's: an output
  at 48,000 or 96,000 Hz, and its input half is a separate device (a microphone).
- **"Null Audio Device"** is Apple's NullAudio sample driver
  (`com.example.apple-samplecode.NullAudio`), which the image installs. Its input
  gives zeros: 189,440 frames of them while `afplay` played noise to it (ticket 3348's
  scratch run 46371504550).

The usual virtual device on CI runners, BlackHole, is GPL-3.0, which ADR-0002 §8 denies.

macOS 14.2 added **Core Audio taps** (`AudioHardwareCreateProcessTap`), which record
what processes play without a device of their own. 3348 made one work on the runner:
the system asks a person before a process taps others' sound, and gives silence, not
an error, until then, so the job granted the audio capture service to the process
the system holds responsible for the job's, the runner's agent
(`/opt/hca/hosted-compute-agent`), in the permission database (TCC), which the
runner's disabled System Integrity Protection leaves writable. The tap recorded. But
**a tap low-passes what it taps**: noise written straight into a device's I/O came back
flat to 18 kHz, 13.6 dB down at 19–20 kHz and 43 dB down above 20.5 kHz at 44,100 Hz,
and at 48,000 Hz 3.3 dB down at 21 kHz and 39 dB at 23 kHz; a 1 kHz sine came back
at 80 dB SNR, not exactly. It was the same on both devices, from a tap of a device's
stream, a global tap and a tap of one process, in an aggregate device clocked by the
device or by the tap alone, with drift compensation on or off (scratch runs
46374395780 and 46376334338). The tap's engine converts what it taps, so no
recording through it is sample-exact, and the gate compares samples to within a
rounding step.

## Decision

**A loopback device of our own: Shuyi Loopback.** `tools/sound-parity/loopback/` is an
Audio Server plug-in, written from Apple's documentation of `AudioServerPlugIn.h`,
MIT OR Apache-2.0 as everything here is: one device with a stereo output stream and a
stereo input stream, 32-bit floats at 44,100 Hz alone, its clock the host's. The mix
the system writes to its output for a sample time goes into a ring, and the input
read at that sample time takes it out and leaves silence, so a moment nothing played
reads as exact zeros. It has no controls, so nothing scales what passes. One rate
alone means nothing on the way resamples: there is no 48,000 Hz to fall back to.

**Installed in the job, never shipped.** `install-loopback.sh` builds the bundle with
Xcode's `clang`, signs it ad hoc, copies it to `/Library/Audio/Plug-Ins/HAL` and
starts the sound server again, then waits for the device. It refuses to run outside
GitHub Actions: on a person's Mac it would put a device in every program's list. As
Scream on Windows (ADR-0075) and PulseAudio on Linux (ADR-0067), nothing of it is
linked or shipped.

**Recorded through the device's input.** `mac-record.m`, built in the job, makes the
loopback the default output (`mac-record use`) and writes its input as 16-bit stereo
on stdout (`mac-record record`), as `parec` does on Linux, through the documented
device interfaces of `AudioHardware.h`. Its first line on stderr says the device's
rate, which `capture.py`'s `DeviceRecorder` refuses unless it is the sink's 44,100 Hz,
and each later line a loss: a jump in the input's sample time, the device's I/O
overloaded, or its ring to the writer full. `capture.py` refuses a recording with one
and plays it again, as on Windows (ticket 2047). Reading a device's input needs the
microphone permission, which the runner image already grants the agent: nothing is
written to the permission database.

**Proven before anything is recorded.** `loopback_test.py` has `afplay`, the system's
own player and neither backend's, play two seconds of noise that differs by channel
through the loopback while `mac-record` records it, and fails unless every frame
comes back exactly between silences that are exactly zero. A recording the recorder
says lost frames is made again, up to three times, as every recording is (ticket
2047): the loopback's I/O overloads now and then on a runner. CI's `sound-parity-macos`
job runs it; `capture_test.py` holds its comparison to each fault it must catch.

**Our own code, not CPAL's.** CPAL 0.18.2 has a tap-based recording path of its own
(it imports `AudioHardwareDestroyProcessTap`, ADR-0142). Neither the recorder nor the
device uses CPAL, so the backend under test never records itself.

## Consequences

- macOS's evidence is real output, sample-exact, and needs no person. Each sound PR's
  macOS job spends a few seconds building and installing the device.
- The evidence stops at the sound server, as on the other systems: what the system
  mixed for a device, not what a speaker made. Nick's hearing on his M1 (3032) stays
  the device sign-off.
- A runner image or macOS release that stops loading the plug-in, or changes its
  interface, stops sound PRs until fixed: fail closed, as ADR-0067 wants. Its log
  says so (`install-loopback.sh` prints the sound server's lines when the device
  doesn't come).
- About 450 lines of C of an interface few read. They change only with Apple's.
- The harness's `macos` platform, its budget and its calibration are 3360's: 3348
  split there, as its ticket said to past 1,000 lines.

## Alternatives considered

- **The Null Audio Device's input:** zeros, measured.
- **A Core Audio tap:** works on the runner with the permission granted, but
  low-passes what it taps at every rate and arrangement tried, measured; it would
  have needed a TCC write as well.
- **BlackHole or another third party's driver:** GPL-3.0 or paid, denied by
  ADR-0002 §8 and the ticket.
- **A tap at 48,000 Hz with the corpus resampled to match:** the gate would then judge
  a resampler's output against another's, and the tap filters at 48,000 Hz too.
- **A paid runner with a sound card, or a Mac of our own:** a product decision and a
  cost, and the ticket rules out assuming one.
