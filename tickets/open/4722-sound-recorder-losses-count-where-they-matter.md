---
id: "4722"
title: "A sound recording that ended early fails its timing, and one nobody reads repeats nothing"
type: bug
milestone: "Engine: in-house platform"
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4722 — The sound gate's lost frames count where they are read

## Context

From the audit of 2026-12-22, read in `tools/sound-parity/capture.py`. No CI
run was found where either fault happened.

**A short recording passes as one with no gaps.** `sound_facts` (line 1304)
counts gaps over `range(window.start, min(window.stop, len(samples) // 2))`.
Frames that are missing at the end aren't counted, so `underruns` is 0. Two
recorders can end early and say nothing:

- **Windows:** `Loopback.pump` (`wasapi.py:340`) catches an `OSError`,
  keeps it in `failure` and ends its thread. `LoopbackRecorder.stop` (line
  273) reads the losses and never `failure`. `move_and_listen` (line 1920)
  does read it, so the case is known.
- **Linux and the browser:** `Recorder.stop` (line 232) ends `parec` and
  never asks whether it had already gone.

macOS refuses a recorder that didn't end as told (line 338). What is lost is
one timing's evidence of gaps. Natively the probe's own `stalled_frames`
still counts a feeder that fell behind.

**A loss in a recording nobody reads repeats the work.** `write_decoders`
and `write_mixer` (lines 1512 and 1530) time work that makes no sound, and
delete the recording. But each run starts a recorder and waits for it. On
Windows and macOS `Metered.play` (line 950) wraps every order in `whole`,
and a recorder that lost frames raises `LostFrames` whatever the order. So:

- on Windows, three such tries end the job;
- on macOS each is charged to the job's ledger, and a second play that
  loses six in a row gives the runner up (4228).

A full platform run makes 99 recordings: 38 of scenarios, 29 of timings, 10
of the reference, 11 of decodes and 11 of mixes. The last two kinds, 22 of
them, are read by nobody.

2047, 3360 and 4045 (done) each made losses louder for one recorder. None
gave the length of a recording a check, which covers all of them.

## Nick input

None.

## Scope

**In:**
- **`sound_facts` refuses a short recording.** Fewer frames than
  `everything_plays(onsets[-1]).stop` is an error that says how many are
  missing. A whole one always has them: the window ends 3.1 s after the last
  marker, and the probe plays and drains for about 4 s after it.
- **The check runs where the play is made again.** `one_perf` calls
  `sound_facts` after `player.play` returned. Make the check inside the
  play, so a short timing is recorded again under each player's patience.
  `Native.play` retries scenarios only, and `Browser.play` nothing: give
  both a retry for a recording that ended early, and for that alone. A
  timing that has gaps of its own is still never played again.
- **Each recorder says so when it ended by itself.** `LoopbackRecorder.stop`
  raises `LostFrames` on `failure`, and on a pump still alive after its
  join. The `parec` recorder polls its process before it ends it. macOS's
  class inherits `Recorder.stop` and must keep its own `SystemExit`, so put
  the poll in a method it doesn't inherit.
- **`decoders` and `mixer` run with no recorder.** Players get a play that
  records nothing, for those two orders.

**Out (do not do):**
- **The reference run keeps its recorder.** `own:cpu_ms` divides by it, and
  its limits were measured with a recorder running in both runs: without
  one, `own` would have to be calibrated again. A loss there isn't made
  again, unless macOS says the machine stopped (`stopped_ms`), which is why
  a ratio may be off.
- The patience and its numbers (4045, 4228), and a step the runner played
  late (4258).
- The cells and scenarios themselves: 4702. (4222, done, made the timed runs one side,
  nine, and records a failed scenario once more with `--again`, through the same `play`.)

## Implementation steps

1. The three failing tests first, below. Each passes silently today.
2. The recorders, then the length check and the two retries.
3. The play with no recorder. In the browser it keeps `stream_gone` where an
   order has it today.
4. `tools/sound-parity/README.md`, where it says what is recorded again.

## Acceptance criteria

- [ ] **Guard:** a `marked_recording` that ends 1 s after its last marker
      fails, and one that ends just past the window passes.
- [ ] A `parec` that exited before the stop, and a loopback with a
      `failure`, each raise `LostFrames`. macOS's exits stay a `SystemExit`.
- [ ] With a recorder that always loses frames, `write_decoders` and
      `write_mixer` start one probe for each run on Windows and macOS, and
      macOS's ledger isn't touched.
- [ ] `test_a_timing_counts_its_own_gaps_and_isnt_played_again` still
      passes.
- [ ] The pull request's sound matrix passes on the four platforms. Expected
      saving: 22 times the two fixed waits of 0.5 s, about 11 s a platform.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and `python3 tools/sound-parity/capture_test.py` pass
      locally.

## Tests required

- Unit (`capture_test.py`): the cases above, for `Native`, `Windows`, `Mac`
  and `Browser`. The tests' fake process and fake loopback gain a `poll`
  and a `failure`.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, a `Follow-ups:` line and a `Guard:` line.)*
