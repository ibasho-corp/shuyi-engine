---
id: "2206"
title: "MIDI: the synth, cues that play a sequence with a bank, playback in shuyi-app, and a wizard part with an example"
type: feature
milestone: "Engine: MIDI music"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["2205", "2295", "2342", "2344"]
nick_input: sign-off
completed:
---

# 2206 — MIDI: the synth and playback

> **Unparked** (Nick, 2026-11-28, `docs/decisions.md`, *parity with the other engines is tier 2*): MIDI moves to tier 2, the work that brings Shuyi to parity with the other engines. It starts when every id in `blocked_by` is done.

## Context

[ADR-0014](../../docs/adr/0014-midi-music-sequences-and-a-sound-bank-in-a-module.md)
§3 and §4. 2205 reads `.mid` and `.sf2` files into a `Sequence` and a
`SoundBank`. This ticket makes them sound:

- a pure synth in `shuyi-midi` that renders samples, with no I/O and no
  clock;
- cues (ADR-0004 §6) that play a sequence with a bank, started and
  stopped by a `SoundId` handle like a looped sound cue (2344's
  `start_sound` and `stop_sound`);
- `shuyi-app` playing the synth through the engine's own mixer, as a
  sound generated while it plays (2295's `StreamSound`).

`shuyi-app` plays through `shuyi_sound`'s mixer
(`crates/app/src/audio/in_house.rs`); quad-snd is gone (3079, done). 2295
lets a game hand it a `Generator`, which fills interleaved `i16` frames as
it is asked and may have no end. A worker reads a stream ahead into a ring
of 4,096 frames (`FEED_FRAMES`), about 93 ms at 44.1 kHz. On the web there
is no worker: the page's one thread fills the ring inside the audio
callback.

The Playdate plays MIDI with its SDK's own synth; that is 3057
(parked), after this ticket and the Playdate's audio (3029), not here.

Amended 2026-12-22 (audit): the synth plays through 2295's streamed sound, in place of a path of its own through macroquad's audio.

## Nick input

**Sign-off:** listen to the example's music in the web build, and say
whether it is what you meant by MIDI sound.

## Scope

**In:**
- **`Synth`** in `shuyi_midi::synth`, over `rustysynth` (checked in
  2205): `Synth::new(&SoundBank, sample_rate)`, `play(&Sequence)`,
  `stop()`, `set_tempo_percent(u16)`, `mute_track(u16, bool)`, and
  `render(&mut self, left: &mut [f32], right: &mut [f32])`. No I/O, no
  clock, no `unsafe`.
- **The synth as a stream:** a type in `shuyi-midi` that owns a `Synth`
  and has `read(&mut self, out: &mut [i16]) -> usize`: whole interleaved
  frames, its floats rounded to `i16`, 0 at the end. A looping sequence
  loops inside it and never ends. The audio side owns it while it plays,
  so tempo and muting reach it through a small queue it empties at each
  `read`. `shuyi-midi` gains no edge to `shuyi-ui` or `shuyi-sound`.
- **Cues:** the cue manifest (ADR-0004 §6) gains a kind, `Sequence {
  sequence, bank }`, beside recorded files. Like a recorded music cue, a
  sequence cue takes an optional `group` (2258), `music` by default, and
  plays at its group's gain, ducking (2343) included. Logic starts and
  stops it by its `SoundId` (2344), and changes tempo and muting through
  cue commands, so logic stays deterministic. The Harness reports a
  started sequence cue like any sound (1129's `run` lists sounds
  started).
- **`shuyi-app`**, behind its own `midi` feature: it wraps that type as
  2295's `Generator`, and a sequence cue that starts plays a fresh one
  through 2295's stream path, in its group. The app fills no device
  buffer of its own. A change of tempo
  or muting is heard after what the ring already holds (up to 4,096
  frames): the README says so.
- **ADR-0014 amended:** §3 (the app feeds the mixer, not the device), §4
  (the tolerance is in `i16` steps) and its consequence that the synth
  runs on the audio thread, which holds only on the web.
- **Budgets:** the synth's cost lands on the feeding worker, and on the
  web inside the audio callback, so measure the web build too.
  **From 3008 (done):** measure the synth's cost with `shuyi bench` (a
  `.bench.ron` scenario, `docs/targets/README.md`), and record it in the
  README's cost section.
  Measure the memory of the largest fixture bank plus the synth too.
  If `crates/midi`'s `needs` hold a provisional `ram_bytes` (2205
  writes one, provisional until this ticket measures it), replace it
  with the measured number and drop "provisional". If they hold none,
  nothing to do: the README's cost section has the number.
- **The `shuyi-midi` skill** (`skills/shuyi-midi/SKILL.md`, which 2205
  writes in the skill pack's form): add playback to it: sequence cues,
  their tempo and mute commands, and `shuyi-app`'s `midi` feature. If
  its `waits_for` names this ticket, drop the id, and give the skill
  its worked example (`example.ron`, which CI's `skills` job runs) if
  that empties it. `check-skills` passes.
- **A template part** (**from 2501, done**): `music-midi` in
  `templates/shuyi-default/template.ron`, when `music` has `midi`
  picked, adds a short CC0 `.mid` of our own, a cue for it, and the bank
  line in `shuyi.ron` the README describes, as a `shuyi.ron` piece that
  `shuyi new` merges into the base's (`docs/templates.md`). **From 2502
  (done):** the wizard asks the catalog's concerns, so the part's `when`
  is `Picked("music", "midi")`, on 2205's `music` concern.
- **An example**, `examples/midi-music/`: a screen that plays a sequence
  and lets the player change its tempo and mute a track through actions
  (never keys: the `input-actions` skill). It has a Harness test, a
  replay test, and a `frame-png` picture (ADR-0009 §4).
- **The guides.** **From 2004 (done):** each ready direction guide's
  *What it uses* (`docs/guides/`, today `top-down-grid.md` alone) gains
  MIDI (`shuyi-midi`) as an option for music.

**From 2343 (done):** a rule that lowers `music` lowers a sequence cue
in `music` too, through the gains it already plays at (2343 multiplies
into them, ADR-0099): nothing to do here.

**Out (do not do):**
- a second way to stream a generated sound: 2295's is the one;
- the Playdate's MIDI through its SDK's synth (3057, parked, which
  this ticket unblocks);
- MIDI devices in or out;
- effects beyond what `rustysynth` gives (reverb, chorus);
- a music editor.

## Implementation steps

1. Write `Synth`, its `i16` stream and the offline render test.
2. Add the cue kind and its commands.
3. Play a sequence cue as a `Generator` in `shuyi-app`, behind the
   feature.
4. Measure the cost, native and web.
5. Write the example and its tests, and the wizard part.

## Acceptance criteria

- [ ] Reading the fixture sequence offline through the stream matches
      the checked-in sample hash on Linux, and is within the stated
      tolerance, in `i16` steps, on Windows, macOS and the web (ADR-0014
      §4).
- [ ] A looping sequence reads past its length with no gap, and a tempo
      or mute change sent between two reads is in the second.
- [ ] The example plays in the desktop and web builds, and its Harness
      and replay tests pass.
- [ ] A Harness run of the example lists the sequence cue as started.
- [ ] The README's cost section has the measured numbers, the web's
      among them, and the delay of a tempo change.
- [ ] `shuyi new demo --no-input --music midi` makes a game that builds
      and plays the template's sequence.
- [ ] Nick's sign-off is recorded in the Completion notes.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `Synth` controls (stop, tempo, mute) change the rendered
  samples as expected on the fixture.
- Snapshot: the offline render hash.
- Integration: the example's Harness, replay and `frame-png` tests; the
  game `shuyi new demo --no-input --music midi` makes.

## Completion notes
