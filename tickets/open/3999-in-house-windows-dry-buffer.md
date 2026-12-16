---
id: "3999"
title: "The in-house Windows output's buffer still runs dry once in about 700 CI recordings, an 8 ms hole in the sound"
type: bug
milestone: "Engine: in-house platform"
model: opus-5.5 / gpt-6.2-sol
effort: high
status: in-progress
blocked_by: []
nick_input: none
completed:
---

# 3999 — The in-house Windows output's buffer still runs dry now and then

## Context

Found by ticket 3996 in calibration run 49484649929 (20 runs of commit
`2c119742`). Run 17's judge failed `windows-in-house scenario:stream_gapless`,
"loop.wav differs by 8441 at frame 52786 of 66150, over 2 (pass 3)", and its
`repeat:` cell, 2.244 dB apart. In `windows-in-house/run-1/stream_gapless.pcm`
the loop is equal to the file sample for sample up to 52,786 frames after the
marker; then come 353 frames (8 ms) of digital zero, ending on a pass of the
audio engine (a multiple of 441 frames into the recording); then the loop goes
on from the very frame it stopped at, 353 frames late to the end. Nothing was
lost: the output played nothing for 8 ms, then went on.

The probe's lines say whose. The `streams` and `state` lines name no stall
(`loop.wav` `stalled: 0`, its feeder never under 3,072 frames ahead), no
rebuild and no error; the `output` line says `dry_callbacks: 1`, and the
other run's 0. So a callback found the device's buffer empty: CPAL's thread,
raised to "Pro Audio" since 3089, came too late once. Of all 720
`windows-in-house` recordings of the 20 runs, this is the only one with a dry
callback.

It is 3089's gap come back, rarer: 3089 counted dry callbacks, raised the
thread and kept the system's own buffer (about 20 ms), as `old_new` held the
in-house latency to 0.35 of quad-snd's. 3942 has since given the in-house
backend limits of its own (`budget.ron`'s `own`). PR 368's gap was 353 frames
too. `tools/flaky.ron` lists the cells seen, naming this ticket.

## Nick input

None.

## Open questions

- Q1 [fact] Does a larger device buffer cost the measured latency, or is latency
  counted to the callback? | default: it costs it, latency is read from the
  recording | settled by doc: tools/sound-parity/capture.py:1051 (`latency_ms` is
  the marker's onset in the recording less the step's wall time, so it includes
  what waits in the device's buffer)
- Q2 [fact] How large is the buffer CPAL's WASAPI stream gets, and how long may a
  callback be late? | default: about 22 ms, two passes | settled by doc: the
  run-17 recording, its hole 353 frames = 441 − (970 − 2 × 441): a buffer of
  970 frames at 44,100 Hz, filled whole at each callback, left 88 frames after
  two passes with no commit (`buffer_size_to_duration` asks 0 for
  `BufferSize::Default`, cpal 0.18.2 `host/wasapi/device.rs`)
- Q3 [technical] How is a callback's lateness counted without a wait on the audio
  thread? | default: the buffer's margin from the room CPAL gives, the gap between
  callbacks' starts and each callback's run, as atomics and a `try_lock` |
  settled by agent: `crates/sound-out/src/system.rs` (`Dry::left`, `Pace`,
  `Stats::paced`)
- Q4 [product] (needs Q1, Q2) The cause is the Windows audio engine pulling
  periods from the buffer early (40 to 105 times a minute on 1 or 2 runners in
  17, three periods once in about 2,000 recordings), not the thread or the mix.
  Only a buffer of about 32 ms (from 22) rides out three, and it makes every
  Windows sound about 10 ms later, past the latency limits this ticket's **Out**
  keeps: take it, keep 22 ms and the rare gap, or let a game choose? | default:
  32 ms, the limits raised by what it costs, measured | settled by nick:
  2026-12-16: Windows sound takes a buffer of about 32 ms, so the audio engine's
  early pulls never cut it

## Scope

**In:**

- Find why the raised thread was late: the job's other load at that
  moment, what the callback did (its `mix_peak`, the stream's feeder), or the
  buffer's size against a VM's scheduling. Each output callback's lateness,
  where it can be counted without a wait on the audio thread, is a way.
- Fix it in `shuyi-sound-out` or the in-house backend. The cause is the
  audio engine pulling periods early (Q4), which only a larger buffer rides
  out: the Windows stream keeps 32 ms, and the in-house Windows latency limits
  rise by what that measures (`D-2026-12-16.1`).
- The class is every dry callback of the in-house Windows output, whatever
  cell it lands in.
- `tools/flaky.ron`'s entries naming this ticket go with the fix.

**Out (do not do):**

- Raising a latency limit or any tolerance, but the in-house Windows latency
  limits, by what the 32 ms buffer measures and no further (`D-2026-12-16.1`).
- The stream's first pass (3996 starts every Windows stream with a pass of
  silence), and quad-snd's onset (3998).

**Estimated size:** about 400 lines (code 150, tests 150, docs 100).

## Implementation steps

1. Read run 49484649929's run-17 artifact (`sound-parity-run-17`, by id
   16862038441) and the jobs' logs around the recording.
2. Make the cause countable if it isn't (a callback's lateness in the
   `output` line), and run a calibration to see it.
3. Fix it, inside the latency limits.
4. Dispatch a 20-run calibration (`calibrate.yml`) and name it: no dry
   callback in any `windows-in-house` recording.

## Acceptance criteria

- [ ] The cause is named from the recordings and the counts.
- [ ] A 20-run calibration with no `windows-in-house` dry callback.
- [ ] `tools/flaky.ron` names no done ticket.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: what counts a late callback, if one is added.
- Integration: the 20-run calibration.

## Completion notes

## Progress

- Step 2 (countable): the `output` line gains `gap_most_ms`, `took_most_ms`,
  `margin_least_ms`, `margin_gap_ms`, `margin_took_ms`; tests pass. Next: the
  calibration that reads them on CI's runners.
- Calibration 49726412012 (17 Windows jobs): no dry callback; the longest callback
  ran 0.52 ms (not the mix); runners 1 and 18 had a margin of 1.99 ms (88 frames,
  two passes gone between callbacks ~10.6 ms apart) in 57 of 72 recordings, the
  others never under 12.00 ms. Added `margin_trail` (the 16 callbacks before the
  least margin). Next: calibration 2, to read whose lateness it is.
- Calibration 49738004272: on runner 3 every near miss's trail is a callback on
  pace finding 882 frames gone while the playback-ahead moved ~1 ms: the engine
  pulls periods early. Nick chose a 32 ms buffer (D-2026-12-16.1); the Windows
  stream asks `Fixed(1411)` (`WHOLE_BUFFER_MS`), flaky.ron's entries gone. Next:
  the fix's calibration, then the latency limits from it.
- Fix calibrations 49859477896 (20 Windows jobs) and 49887536267 (17): no dry
  callback in 1,332 recordings, least margin 12 ms; own latency medians 18.96 to
  29.64 ms (`own` max 27 -> 38 by the rule, two+ sightings), `old_new` ratio up
  to 0.352 in one job (0.35): a third calibration, 49903014039, for its second
  sighting. Next: the budget's `old_new` raise, notes, PR.
