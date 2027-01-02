---
id: "3999"
title: "The in-house Windows output keeps a 32 ms buffer, so the audio engine taking periods early no longer leaves an 8 ms hole"
type: bug
milestone: "Engine: in-house platform"
model: opus-5.5 / gpt-6.2-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-12-16
---

# 3999 — The in-house Windows output keeps a 32 ms buffer, so the audio engine taking periods early no longer leaves a hole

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
  rise by what that measures (`D-2026-12-16.7`).
- The class is every dry callback of the in-house Windows output, whatever
  cell it lands in.
- `tools/flaky.ron`'s entries naming this ticket go with the fix.

**Out (do not do):**

- Raising a latency limit or any tolerance, but the in-house Windows latency
  limits, by what the 32 ms buffer measures and no further (`D-2026-12-16.7`).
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

- [x] The cause is named from the recordings and the counts.
- [x] A 20-run calibration with no `windows-in-house` dry callback.
- [x] `tools/flaky.ron` names no done ticket.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: what counts a late callback, if one is added.
- Integration: the 20-run calibration.

## Completion notes

**The cause: the audio engine takes periods from the stream's buffer early.** Not
the thread, not the mix. Run 17's hole was 353 frames after the stream's last
fill: its buffer was the system's least, 970 frames (22 ms) at 44,100 Hz, filled
whole at each callback, and 970 + 353 = 1,323 frames, three of the engine's
10 ms passes, went before the next callback.

- **Counted** (`crates/sound-out/src/system.rs`): each Windows callback reads the
  sound the buffer still held as it came (its margin, from the room CPAL gives,
  `Dry::left`), every callback times its gap from the one before and how long it
  ran (`Pace`), and the least margin keeps the 16 callbacks before it (`Trail`).
  The probe's `output` line says them: `gap_most_ms`, `took_most_ms`,
  `margin_least_ms`, `margin_gap_ms`, `margin_took_ms`, `margin_trail`. Nothing
  waits on the audio thread: atomics and a `try_lock`.
- **Calibration 49726412012** (17 Windows jobs, before the fix): the longest
  callback ran 0.52 ms in 612 recordings, so not the mix; no gap between callbacks
  over 20.2 ms. Runners 1 and 18 had a margin of 1.99 ms (88 frames: two periods
  gone) in 57 of their 72 recordings, the other 15 runners never under 12.00 ms.
- **Calibration 49738004272** (17, with the trail): runner 3 the same, in 34 of
  36. Each trail is regular callbacks of 441 frames ~10 ms apart, then one ~10.7 ms
  after finding 882 frames gone, while CPAL's playback ahead (all sound written and
  unheard) moved about 1 ms: the device played on at its pace and the engine
  moved a period from the stream's buffer into its own pipeline early, giving the
  time back afterwards by skipping a pass (the ~20 ms gaps on the same runners). It did
  so 40 to 105 times a minute there, and never elsewhere. Three periods at once
  emptied the buffer. Only what is in the buffer when the engine pulls rides it
  out.
- **The decision** (`D-2026-12-16.7`): a buffer of 32 ms costs every Windows sound
  about 7 ms of latency, past the limits this ticket's **Out** kept. Asked, Nick
  chose it, a rhythm game's offset calibrating a steady latency away while a
  dropout leaves the music 8 ms late for the rest of the song.

**The fix.** The Windows stream asks WASAPI for a whole buffer of three passes and
2 ms (`WHOLE_BUFFER_MS`, `whole_buffer`: `Fixed(1411)` at 44,100 Hz). CPAL reports
a software stack's buffer range as one period, so the range isn't read; on
WASAPI a fixed size is the buffer, not a block as on Linux. The engine still calls
back each pass. `tools/platform-facts.ron` has the fact.

**Calibrations of the fix**, all at `ed61eb38`: 49859477896 (20 Windows jobs),
49887536267 (17), 49903014039 (20) and 49910719419 (40), 97 jobs and 3,492
`windows-in-house` recordings. No dry callback in any; the least margin anywhere
12 ms (a double pull now leaves 529 frames). Their macOS halves were cancelled
once Windows was read, to free a queue other sessions were waiting on, so they
have no judged matrix: these numbers are the gate's own, run over each Windows
artifact (`cargo xtask sound-parity gate --dir`), and the margins the probe's
lines.

**The latency it costs**, set by `budget.ron`'s rules over the 97 jobs (version
14, two `raises` entries, each with two jobs that crossed):

| Limit | Before the fix | After | Old limit | New limit |
| ----- | -------------- | ----- | --------- | --------- |
| `own.windows-in-house.latency_ms` median | 11.8 to 22.8 ms | 18.96 to 31.53 ms | 27 | 40 |
| `old_new.windows-in-house.latency_ms` ratio | 0.14 to 0.26 | 0.229 to 0.381 | 0.35 | 0.48 |

Both spreads stay (worst 0.446 of 1.52, 0.100 of 0.10).

**Deviations.**
- The scope's "a larger buffer only inside today's limits" couldn't fix the
  cause: Nick's decision raised the two Windows latency limits (Q4), folded into
  **In** and **Out**.
- `margin_trail` and its `Output::margin_trail` were added after the first
  calibration, to tell an early pull from a late wake.
- Two calibrations beyond the ticket's one: the first fix calibration saw
  `old_new` past 0.35 once, and the ledger needs two sightings.

Guard: `a_windows_buffer_holds_three_engine_passes` fails a Windows buffer that
can't hold three passes at any rate the device may run at, and the probe's
`dry_callbacks` and `margin_least_ms` in every `windows-in-house` recording (the
gate's `perf:underruns` names a dry callback) say how near any cell came.

Behaviour: shuyi-sound-out: on Windows a sound takes about 7 ms more from its play
to being heard (the stream keeps a buffer of 32 ms, from the system's least, about 22).

The game's music clock (game ADR-0037, "within an audio buffer, some tens of
milliseconds at most") holds as it is: searched the game for `dry_callbacks`,
`BufferSize` and `latency`.

Book: none, the three `Output` methods added (`callback_pace`, `least_margin`,
`margin_trail`) are a probe's readings, as `dry_callbacks` is, and the book names
none of them.

Skills: none, no schema, template, format or problem code changed.

No break: three methods added to `shuyi_sound_out::Output`, and the probe's
`output` line gains fields.

Follow-ups: none. The full judge of fix calibration 49859477896 (its other
three runs were cancelled after Windows, above) also failed
`linux-in-house old-new:latency_ms` in 4 jobs (0.645 to 0.654 against 0.64) and
`macos slowdown:decode_ogg_ms` in 2 (ledgered). The Linux cell failed before the
fix too (0.643, job 1 of calibration 49726412012), and this change leaves Linux's
sound as it was: its sightings went to 3958's table, which ledgers that cell.

Coordinated: 3994 (#997 lands first; this PR merges main after it, the README in
different paragraphs), 3998 (sound_probe.rs and flaky.ron, different hunks), 4009
(#1013: flaky.ron, footprint.ron and the README, different hunks; Scream's IVSHMEM
mode leaves its passes' timing as it was), 3963 (#1011: footprint.ron, different
quotes).
