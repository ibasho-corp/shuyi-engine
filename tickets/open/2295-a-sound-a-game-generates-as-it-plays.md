---
id: "2295"
title: "A sound a game generates as it plays: a sample source the mixer pulls each buffer, started and stopped by handle like a looped sound"
type: feature
milestone: After MVP
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 2295 — A sound a game generates as it plays

## Context

2249 (done) lets a game hand the audio queue samples it made at run
time, but its **Out** says "Streaming generated sound (a synth fed
every frame): a sound here is whole when it's added." The Bevy coverage
audit of 2026-11-28 (`docs/ROADMAP.md`, *Bevy's game coverage*) found
the games that need a sound with no end known in advance: synth and
tracker toys, sequencer puzzles, generative ambience, chiptune players.
Bevy lets a game stream its own samples through the `Decodable` trait
(`crates/bevy_audio/src/audio_source.rs`; `examples/audio/decodable.rs`).

The in-house mixer (3030, done) already pulls bounded chunks from a
`shuyi_sound::Source` (`crates/sound/src/source.rs`), which may report
no total length and an underrun. It is the only sound of `shuyi-app`
(quad-snd is gone, ADR-0252). So the missing piece is a way for a game's
screen to hand a source in and control it. The MIDI synth (2206)
and DOOM's music (2784) could then run on top of it.

What the code decides about the shape:

- `shuyi-ui` may name `shuyi-core` and `shuyi-assets` only
  (`tools/layers.ron`), and `shuyi-platform` doesn't reach `shuyi-sound`
  either. An edge to it would put the mixer's crate under every backend,
  the Playdate's too, so the request carries a small trait of
  `shuyi-ui`'s own, which `shuyi-app` wraps as a `Source`, as
  `AudioRequest::AddSound` carries `Samples` and not a `Pcm`.
- `AudioRequest` derives `Debug`, `Clone` and `PartialEq`
  (`crates/ui/src/audio.rs`), which a boxed trait object breaks.
- The headless `Speaker` mixes nothing: it records what it is asked
  (`crates/platform/src/headless.rs`). It can pull a generator's raw
  samples, but a fade, a group's volume and an underrun are only heard in
  the in-house mixer's tests.

Amended 2026-12-22 (audit): the request carries a factory of a small
`shuyi-ui` trait in place of a boxed `shuyi_sound::Source`, the mixed
results are tested in `shuyi-app`, and the quad-snd path is gone.

## Nick input

None.

## Scope

**In:**
- **`Generator`**, a trait in `shuyi_ui::audio` that a game writes:
  `rate(&self) -> u32`, `channels(&self) -> u16` (1 or 2) and
  `read(&mut self, out: &mut [i16]) -> usize`, which fills whole frames
  and says how many: 0 is its end. It writes integer samples and never
  reads a clock, so the same reads give the same samples.
- **`AudioRequest::StreamSound { id, source, group }`**, where `source`
  is a shared factory that opens a fresh `Generator` for each play, held
  in the `Shared` alias `SharedSamples` uses (`Arc`, or `Rc` without
  atomics; `crates/ui/src/audio/samples.rs`). Where it is an `Arc`, the
  factory is `Send + Sync` and what it opens is `Send`. Its `Debug` is
  written by hand, and two are equal when they are the same factory. So
  the request stays cloneable, and a replay starts from the same samples.
- It is stopped, faded, paused and has its volume set through 2344's
  handle requests by `id`, and it belongs to its group's volume (2342).
- **The in-house mixer** plays it as a stream: `shuyi-app` wraps the
  generator as a `shuyi_sound::Source` and hands it to the worker that
  feeds tracks (`Feeding`, `crates/app/src/audio/in_house.rs`), never to
  the audio callback, since a game's `read` may allocate. The browser has
  no worker: there the generator runs as the page asks for frames, and
  the docs say so. `STREAMS` (6 there) bounds how many play at once; a
  generator past it is refused with a logged line, as a track is.
- **A backend that can't** play a generator refuses it by a provided
  method of the player's `Backend` trait, `Err(Unsupported)` by default,
  as it does a rate; `docs/platform-backends.md` lists it.
- **The headless `Speaker`** opens the generator when it starts and keeps
  its first 4,096 raw samples, as `added_plays` keeps an added sound's.
- **What a player hears late:** the ring holds 4,096 frames
  (`FEED_FRAMES`), about 93 ms at 44.1 kHz (4,096 / 44,100), so a change
  of pitch is heard up to that much later. The docs say it.
- It belongs to the presentation side: the rules only emit events, and
  a screen turns them into requests (ADR-0063).

**Out (do not do):**
- the MIDI synth itself (2206 does it, on this ticket's `Generator`);
- live input from a microphone;
- effects on one sound: 3238's buses do that.

## Implementation steps

1. Read `crates/ui/src/audio.rs` and `audio/samples.rs`,
   `crates/platform/src/audio/player.rs`, `crates/app/src/audio/in_house.rs`
   (`start_stream`, `Feeding`), the mixer's stream path
   (`crates/sound/src/mix/stream.rs`), 2344's handles and 2249's queue.
2. Add `Generator`, the shared factory and the request.
3. Route it through the player to the backend's new method, and in
   `shuyi-app` wrap it as a `Source` that the worker feeds.
4. Record its raw samples in the headless `Speaker`.
5. Write the docs page and an example: a sine tone whose pitch follows
   a slider.

## Acceptance criteria

- [ ] A generator that yields a 440 Hz square wave, started twice, gives
  the headless `Speaker` the golden's first 4,096 raw samples both times.
- [ ] In `crates/app/src/audio/in_house/tests.rs`, over the mixer's
  output: stopping it by id with a fade ends it after the fade and drops
  the generator; a generator too slow to keep the ring full gives silence
  and then goes on, not a stop; and the group's volume scales it.
- [ ] A game's `read` is never called from the audio callback on native
  (a test that records the thread it runs on).
- [ ] `cargo xtask check-layers` passes with no new engine edge.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the request's equality and routing; the in-house mixer's fade,
  group volume and underrun.
- Snapshot / integration: the `Speaker` golden; a Harness run of the
  example.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
