---
id: "3358"
title: "A game paused and muted without focus holds its music in place, where the backend can pause"
type: bug
milestone: "Engine: in-house platform"
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3358 — A game paused and muted without focus holds its music in place

## Context

Nick, 2026-11-29, on his Mac with the game built against 3032's branch
(the in-house backend on): he clicked another window while music played,
came back, and the music had moved on as if it kept running silently.

That is what the engine does today. The game's policy is
`Background::KEEP_RUNNING.paused().muted()` (the game's
`crates/ui/src/settings.rs`, `impl GameSettings for ShuyiSettings`).
Without focus, `App` doesn't update the game and, muted, calls
`audio().play` each frame with `Gains::muted()` (`crates/platform/src/app.rs`,
the `Phase::Running(game) if paused` arm and `silent`): the music plays on
at volume 0. [ADR-0077](../../docs/adr/0077-a-background-policy-in-the-games-settings-paused-or-muted-without-focus-applied-by-app.md)
says so: "the music keeps its place" there means it isn't stopped or
restarted, not that it waits.

The game's rule says otherwise. Nick's decision of 2026-11-06 (the game's
`docs/design/options.md`, *Another window in front*): "It is **silent**
meanwhile: music, sounds and voices. The music keeps its place." and "When
the window has the focus again, everything continues where it stopped".

The engine already has what holds the music: `Audio::suspend` and
`Audio::resume` (`crates/platform/src/audio.rs`, 2394), which `App` calls on
`SystemEvent::Suspend` and `Resume`. They hold everything sounding (sounds
started with a handle, the voice, the music) and "pause, or mute where the
backend can't pause". Both `Backend`s this repository ships pause in place:
`InHouse` (`crates/app/src/audio/in_house.rs`) and the Playdate's `Speaker`
(`crates/playdate/src/audio.rs`). They differ in one thing: `InHouse` also
stops its whole output (`Backend::hold_output`), so a cue played once stops
too, while on the Playdate it plays out.

A plain system suspend has a fault of its own already, found by reading:
what holds the clocks moves only the tracks' and the voice's
(`Player::release_clocks`), so a copy the stopped output holds still leaves
its cue's copy count by the clock.

Amended 2026-12-22 (audit): quad-snd is gone (3079, ADR-0252), so its cases
are out, a held copy's place follows whether the output stops, not whether
the backend pauses, and a load that ends while the game is away or held is
covered.

## Nick input

None. The game's rule is Nick's decision of 2026-11-06; verified by tests on
the null and headless audio, not by a check after merge.

## Scope

**In:**
- `App`, `crates/platform/src/app.rs`: while the game is **paused and
  muted** without focus (`is_paused() && is_muted()`), hold the audio with
  `platform.audio().suspend()` on the frame it starts, and
  `platform.audio().resume()` on the first frame with the focus back, in
  place of playing each frame at volume 0. A game **muted but not paused**
  keeps today's volume-0 frames: its world goes on, so its music should too.
- **Paused but not muted still ticks the sound device.** The
  `Phase::Running(game) if paused` arm (`crates/platform/src/app.rs` lines
  1331-1341) calls `audio().play` only when muted, so with
  `KEEP_RUNNING.paused()` nothing calls `Player::poll` while the focus is
  away: a track still loading at the focus loss stays silent the whole
  time, though the policy says its sound goes on. When not muted, call
  `play(&AudioFrame::new(&[], &[], game.gains()), elapsed.now)` each frame
  there.
- **A voice line asked for and still loading when the audio is held** keeps
  its 0.3 s: `Voices::release_clock`
  (`crates/platform/src/audio/player/voice.rs` line 270) moves only the
  playing clip's end, so `asked`'s time stays, and a clip not ready at the
  first poll after the hold is dropped as late. Move `asked`'s time on by
  the time held too, before `voice_playing` is read in the first frame
  back.
- Suspend and focus together: a `SystemEvent::Suspend` while the focus is
  away, or the focus coming back while still suspended, must not resume
  early or hold twice. One count of who holds the audio (the system, the
  focus), resumed only when neither does; `Audio::suspend` already ignores a
  second call, and `resume` one while not suspended.
- **A sound played once waits with the rest where the output stops.** On
  `InHouse` a cue played once that is sounding when the focus goes stops
  where it is and finishes with the focus back, which the game's rule asks
  for ("everything continues where it stopped"). On a backend whose output
  goes on (the Playdate's) it plays out. Looped sounds started before the
  focus loss are held with the rest, where today they stay audible
  (ADR-0077's *Consequences*).
- **A held copy keeps its place in its cue's copy count.** The player
  ends each copy of a cue at its start plus its file's length
  (`Player::copies`, `crates/platform/src/audio/player.rs`), on a clock
  that runs on while the game is away. So a copy held longer than its
  length would leave the count while it still waits to finish, and a new
  play of the same cue could start beside it past its `max_copies`. Two
  stores count copies, and both must hold: the player's `copies`, and the
  cue rules' own `Cues::sounding` (`crates/platform/src/audio/cues.rs`),
  which `Cues::apply` expires before `make_room` counts it. The rule, for
  both: **where the output stopped, the ends move on by the time held,
  before anything expires; where it didn't, they stay.**
- **How the player learns it:** a second provided method on `Backend`
  beside `hold_output`, `holds_output(&self) -> bool`: `false` by default,
  `true` on `InHouse` when it has an output. `hold_output` keeps its
  signature, so nothing breaks. `PlayerDevice` calls `hold_output` after
  `Player::suspend`, so it passes the answer on to the player, and one
  provided method on `Audio` (`false` by default) passes it to `App`, whose
  `Cues` it is. Since `App` calls `suspend` for `SystemEvent::Suspend` too,
  this mends the copy count after a system suspend as well.
- A backend outside this repository that can't pause still mutes, as
  `Backend::pause`'s doc says.
- **The docs that say otherwise:** `Audio::suspend`
  (`crates/platform/src/audio.rs`) and `Player::suspend`
  (`crates/platform/src/audio/player.rs`) say "sound cues played once
  finish", which doesn't hold where the backend stops its output: say both
  cases.
- An ADR amending ADR-0077's *mute* rule (the `write-adr` skill): paused and
  muted holds the audio where the backend can, so the music waits; muted
  alone stays volume 0.
- `docs/platform-backends.md` (or where the docs map puts `App`'s
  lifecycle): the same, in a sentence.

**Out (do not do):**
- Stopping the Playdate's cues played once.
- The web's hidden tab: it sends `Suspend` and `Resume` (3043, done), which
  reach `App` like any other.
- The player's *Mute in background* row (4645). **Either order with
  4645:** if 4645 is done, check its row against this change and say in the
  notes whether its tests still hold; if not, nothing to do (4645 builds on
  whichever `App` it finds).
- Any Options row: the policy is the game's, with no player choice.

## Implementation steps

1. In `App`, keep who holds the audio (a small private type: the system's
   suspend, the focus) and call `suspend` / `resume` on its changes; drop
   the volume-0 `play` from the paused arm when paused and muted
   (`paused_and_muted_the_device_hears_silence_each_frame` in
   `crates/platform/src/app/tests.rs` changes with it).
2. `Backend::holds_output` and its way to `App`. On the first play after a
   resume, move the ends of `Player::copies` (in `release_clocks`) and of
   `Cues::sounding` on by the time held, where the output stopped.
3. Tests in `crates/platform` with a recording audio device: focus lost
   then regained calls `suspend` once and `resume` once; a system suspend
   inside a focus loss, and a focus loss inside a system suspend, resume
   only at the end; muted but not paused still sends `Gains::muted()`
   frames and never `suspend`.
4. A test on the in-house backend (`crates/app/src/audio/in_house/tests.rs`,
   null output): music held over a focus loss resumes at the position it
   had, not as far on as the time away.
5. The ADR, the doc sentence, and a `Behaviour:` line in the notes.

## Acceptance criteria

- [ ] Paused and muted without focus, the in-house backend's music resumes
      where it was (a test reads its position before and after).
- [ ] Suspend and focus in either order resume once, at the end (tests).
- [ ] Muted but not paused still plays at volume 0 (a test).
- [ ] Paused and not muted, a track and a voice clip that finish loading
      100 ms after the focus loss both start while the focus is away (a
      `PlayerDevice` over the tests' `Fake`, in an `App`). The comment and
      assertion at `crates/platform/src/app/tests.rs` line 815, which record
      today's silence as wanted, are changed.
- [ ] A clip asked for just before a hold of a minute, ready 0.1 s after
      the resume, still plays.
- [ ] On the in-house backend, a cue played once that is sounding at the
      focus loss finishes after the focus is back, not during (a test).
- [ ] A cue with `max_copies: 1` whose copy is held over a focus loss
      longer than its file follows its `when_full` rule for a play right
      after the focus is back, while the held copy still sounds (a test);
      and the same after a `SystemEvent::Suspend` and `Resume`.
- [ ] On a backend that pauses but doesn't stop its output, as the
      Playdate's, a copy that ended during the hold is out of the count
      after it (a test).
- [ ] `Audio::suspend`'s and `Player::suspend`'s docs say what happens to a
      sound played once on each kind of backend.
- [ ] An ADR amends ADR-0077's *mute* rule.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `App`'s holder over the event orders above; both copy counts over a
  hold, with an output that stops and one that doesn't.
- Integration: the in-house backend's music position across a focus loss.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
