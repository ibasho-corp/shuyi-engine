---
id: "3996"
title: "Each Windows sound stream starts with a pass of silence, which the system may fade, so an Ogg marker keeps its 0.95"
type: bug
milestone: "Engine: in-house platform"
model: opus-5.5 / gpt-6.2-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-12-16
---

# 3996 — Each Windows sound stream starts with a pass of silence

## Context

Calibration run 49484649929 (20 runs of commit `2c119742`, ticket 3942's
branch) failed three `sound-parity` judges on Windows scenario cells. 3942's
change runs after the scenarios are recorded (`write_perf`, after
`write_run`), so these are the recordings as `main` makes them:

- runs 12 and 15: `windows-in-house scenario:ogg_44k` and `repeat:ogg_44k`,
  "missing marker: its best match has correlation 0.948 on the left and
  0.951 on the right, under 0.95". The same numbers in two runs: a phase
  that comes back, not noise. `budget.ron`'s `marker_correlation` is 0.95,
  set from a worst of 0.975 (the browser through an Ogg file).
- run 17: `windows-in-house scenario:stream_gapless` ("loop.wav differs by
  8441 at frame 52786 of 66150, over 2 (pass 3)", repeat 2.244 dB apart),
  and quad-snd's `windows scenario:wav_48k` ("no sound starts within 100 ms
  of 500 ms").

`ogg_44k`'s two cells, seen twice, are in `tools/flaky.ron` naming this
ticket (the ledger's rule: a second sighting gets an entry), so CI runs a
run they fail again; the run-17 cells, seen once, are not. The artifacts are `sound-parity-run-12`,
`-15` and `-17` of that run (fetch them by artifact id: `gh run download`
can return an earlier attempt's).

## Nick input

None.

## Scope

**In:**

- Find, from those runs' recordings, why the in-house Ogg marker correlates
  at 0.948 on one channel: the resampler, a block boundary landing in the
  marker, or the marker's Ogg encoding. Fix the cause in the backend or the
  probe; the 0.95 limit stays unless the cause is the comparison itself,
  shown on the recordings.
- Find whose the `stream_gapless` difference at the loop's third pass is
  (the probe's `state` and `streams` lines say whether a stream stalled),
  and the quad-snd onset miss, and fix them. One that can't be fixed here
  gets a new open ticket of its own (`write-ticket`), and its
  `tools/flaky.ron` entry, with its measured rate, names that ticket: the
  ledger fails an entry whose ticket is done, so none may name this one
  once it is.
- `ogg_44k`'s entries in `tools/flaky.ron` go when its cause is fixed.
- A guard over the class: a calibration of 20 runs with no Windows scenario
  cell failing, named in the completion notes.

**Out (do not do):**

- Lowering `marker_correlation` or any tolerance to pass.
- The timings and `own` limits (3942).

**Estimated size:** about 500 lines (code 150, tests 250, docs 100).

## Implementation steps

1. Download `sound-parity-run-12`, `-15` and `-17` of run 49484649929 by
   artifact id; read `windows-in-house/run-*/ogg_44k.pcm` and `.jsonl`
   against the oracle (`cargo xtask sound-parity corpus --oracle`).
2. Reproduce the 0.948 correlation in a unit test of
   `crates/xtask/src/sound_parity/compare.rs` on the recording's marker,
   then fix its cause.
3. The same for `stream_gapless` and `wav_48k`.
4. Dispatch a 20-run calibration (`calibrate.yml`) and name it.

## Acceptance criteria

- [x] The cause of each failure is named, from the recordings.
- [x] A test reproduces the marker's 0.948 and passes after the fix.
- [x] A 20-run calibration with no Windows scenario cell failing, or each
      remaining one with a new open ticket of its own, which its
      `tools/flaky.ron` entry names with its rate; no entry names 3996.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the marker's correlation on the recorded signal.
- Integration: the 20-run calibration.

## Completion notes

All three failures were read from the recordings of calibration run
49484649929, every run's artifact fetched by id. Runs 12's, 15's and 17's
second artifacts (attempts 2 and 3) are byte for byte the first attempt's
recordings judged again, so the sightings are three, not six.

**`ogg_44k`'s 0.948: Windows' audio engine faded the stream's first pass.**
In runs 12 and 15, `windows-in-house/run-0/ogg_44k.pcm` is equal, sample for
sample, to run 15's clean `run-1` everywhere but its first 441 frames: those
rise from nothing to full, a smooth curve (least squares: -0.0103 + 0.2127 x
+ 0.8047 x², x the frame over 441), exactly one 10 ms pass of the engine. The
sound began at the stream's first frame, as every scenario's does on this
backend: the probe asks for it before the stream starts, and CPAL fills the
whole buffer at its first callback (`first_sound_from_open_ms` equals
`first_callback_from_open_ms` in every run). Not the resampler (the endpoint
is 44,100 Hz), nor a block boundary, nor the encoding: the decoded Ogg marker
correlates at 0.975 and 0.977 whole, and the fade takes 0.027 off. Over all
720 `windows-in-house` recordings of the 20 runs, 3 had a faded first pass:
these two, and run 20's `copies`, which passed at 0.973 because its marker is
a WAV's. So the fade hits any scenario, and only the Vorbis marker falls
under 0.95 of the marker checks. A waveform held exact fails on it at once:
PR #979's run 49611088816 (`main`'s sound code, reported by its session)
failed `ogg_44k` at 0.948 in attempt 1, and `loop_gapless` in attempt 2,
"loop.wav differs by 13711 at frame 0 of 66150 (pass 1)": its `run-0` has
the same fade on the first 441 frames (0.088 of full at frame 110, 0.296 at
220) and every frame after them exact. PR #988's run 49650066281 failed
`loop_gapless` with the same words and numbers (reported by its session):
a gain of 0 at frame 0 leaves the difference at `loop.wav`'s first sample,
13711. No ledger entry was added for `loop_gapless`, as this fix removes its
cause and an entry would have to name this ticket. No faded start in any quad-snd Windows recording, whose stream
runs before the marker. A test on Nick's machine (Windows 11, a real device)
was inconclusive, its device's own processing changing the level of every
burst, so the fact is recorded as seen on the runner's virtual endpoint
(`tools/platform-facts.ron`).

The fix, in `shuyi-sound-out`: every stream the output builds, the first
and each one built again after a device loss or move, writes `LEAD_MS` of
silence before its mix (10 ms on Windows, one engine pass; none elsewhere,
where no recording showed a fade), so whatever the engine does to the first
pass falls on silence. The mix is delayed by it, never cut. The 0.95 limit
stays.

**`stream_gapless` at pass 3: the in-house output's buffer ran dry.** Run
17's `run-1` is the loop sample for sample, then 353 frames (8 ms) of zeros
ending on a pass boundary, then the loop again from the frame it stopped at.
The probe's lines: no stall (`loop.wav` `stalled: 0`, never under 3,072 frames
ahead), no rebuild, and `dry_callbacks: 1`, the only dry callback in the 720
recordings. 3089's gap, rarer since its raised thread. A larger buffer trades
the latency limits 3942 set, Out here: ticket 3999, with its ledger entries.

**quad-snd's `wav_48k` onset: its 4,096-frame buffer.** The tone came 103 ms
late against the marker, whole. Over the 40 Windows quad-snd recordings, a
second sound is 0, 10, 83, 93 or 103 ms late: 93 ms is quad-snd's
`BUFFER_FRAMES` of 4,096 at 44,100 Hz, 10 ms an engine pass. quad-snd's
output, not this ticket's backend: ticket 3998, with its ledger entry.

**Deviations.**

- The fix is in the backend, not the probe: a game's first sound after its
  output opens, or after a device change, had the same fade.
- `tools/flaky.ron`'s `Cell` guard reads the Rust sources, where the scenario
  `ogg_44k` isn't named: the platform fact's guards are its three tests.

Guard: `a_windows_stream_starts_with_one_engine_pass_of_silence` (a Windows
stream's lead is a whole engine pass) and
`a_stream_starts_with_silence_and_then_the_whole_mix` hold every stream the
output builds; `the_ogg_marker_with_its_first_pass_faded_is_ci_s_0_948_and_a_pass_of_silence_keeps_it`
reproduces CI's 0.948 and 0.951 from the committed Ogg file and the measured
fade; and the 20-run calibration below.

Calibration: run 49663325364, 20 runs of commit `79c86fea`. In the 19 runs
judged, no Windows cell failed, and none of the 646 in-house Windows
recordings with sound has a faded start (before the fix: 3 of 720, and the
two PR runs above), and no callback ran dry. The fade was rare enough
(about 1 recording in 240) that 0 in 646 is evidence, not proof: the
mechanism above is the rest. Run 3 has no verdict: its Windows job hung in
"Move the default endpoint while music streams" and died 73 minutes in with
no log, as PR #974's had (reported by its session), a second sighting: ticket
4009, with a `Job` entry in `tools/flaky.ron`. The other failures were not
Windows': `macos-in-house repeat:loop_gapless` (2.237 dB, run 15) and
quad-snd's `macos slowdown:decode_ogg_ms` (run 2), first sightings left as the
ledger's rule says, and `linux-in-house old-new:latency_ms` (run 9), which
3958 lists. No entry of `tools/flaky.ron` names 3996.

Behaviour: shuyi-sound-out: on Windows, every stream the output builds (the
first, and each after a device loss or move) starts with 10 ms of silence
before the mix, so a sound asked for as the output opens starts 10 ms after
where it did, and whole.

No break. The game: `gh search code --repo ibasho-corp/visions-of-shuyi
"LEAD_MS"` and `"first pass"` find nothing of this; the game tests no
output's first frames.

Sound parity: none, the gates, their cells and their limits are unchanged:
the change adds a test of the comparator on a recorded fade.

Book: none, no public API changed; the fact is in `tools/platform-facts.ron`.
Skills: none, no schema, template, format or problem code changed.

Coordinated: told the sessions of 3987, 4007, 3990, 3994, 3376, 3975, 2338,
3995, 3980 and 4105 (`[shuyi-intent]`).
Coordinated: 3376 (#992 changes `system.rs`, `rules.rs` and `platform-facts.ron`
elsewhere in them; #992 lands first, and this branch merges `main` after it).
Coordinated: 3990 (its run 49611088816 showed the fade twice more, above).

Follow-ups: 3998, 3999, 4009
