---
id: "3358"
title: "A game paused and muted without focus holds its music in place, where the backend can pause"
type: bug
milestone: "Engine: in-house platform"
model: sonnet-5.5 / gpt-6.1-terra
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
backend can't pause". The in-house backend (3031, 3032) pauses in place, so
the music waits; quad-snd can only mute, so with it nothing changes. Found
with 3032's listening copy, but not 3032's: it is the same on both backends,
and on Windows.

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
- Suspend and focus together: a `SystemEvent::Suspend` while the focus is
  away, or the focus coming back while still suspended, must not resume
  early or hold twice. One count of who holds the audio (the system, the
  focus), resumed only when neither does; `Audio::suspend` already ignores a
  second call, and `resume` one while not suspended.
- **A sound played once waits with the rest.** On the in-house backend
  `suspend` stops the whole output (`Backend::hold_output` →
  `Output::suspend`, `crates/app/src/audio/in_house.rs`), so a cue played
  once that is sounding when the focus goes stops where it is and finishes
  once the focus is back, which the game's rule asks for ("everything
  continues where it stopped"). On quad-snd it plays out at the volume it
  started with, audible, as today: `Player::suspend` mutes only the sounds
  started with a handle, the music and the voice, and ADR-0077 says a sound
  already playing plays out, its volume set when it starts. Muting it there
  is out of scope (below). Looped sounds started before the focus loss are held with the rest,
  where today they stay audible (ADR-0077's *Consequences*).
- **A held copy keeps its place in its cue's copy count.** The player
  ends each copy of a cue at its start plus its file's length on the
  backend's clock (`Player::copies`, `crates/platform/src/audio/player.rs`,
  `retain(|_, (_, ends)| *ends > now)`), and that clock runs on while the
  game is away (`App`'s `Clock::restart` only drops the frame's step). So a
  copy held over a focus loss longer than its length would leave the count
  while it still waits to finish, and a new play of the same cue could start
  beside it past its `max_copies`. Two stores count copies, and both must
  hold: the player's `copies`, and the cue rules' own `Cues::sounding`
  (`crates/platform/src/audio/cues.rs`), which `Cues::apply` expires
  (`sounding.retain(|copy| copy.ends > clock)`) before `make_room` counts it
  against `max_copies`. While the audio is held, the ends in both move on by
  the same time held, as a held track's clock does (`held_at`), before
  either expires anything, on the backends that pause; on quad-snd, where
  nothing waits, they stay. How `App` learns whether its backend pauses (a
  fact the `Audio` reports, beside what `Player` keeps as `provided.mutes`)
  is the session's to choose.
- **The docs that say otherwise:** `Audio::suspend`
  (`crates/platform/src/audio.rs`) and `Player::suspend`
  (`crates/platform/src/audio/player.rs`) say "sound cues played once
  finish", which no longer holds where the backend stops its output: say
  what each kind of backend does.
- An ADR amending ADR-0077's *mute* rule (the `write-adr` skill): paused and
  muted holds the audio where the backend can, so the music waits; muted
  alone stays volume 0.
- `docs/platform-backends.md` (or where the docs map puts `App`'s
  lifecycle): the same, in a sentence.

**Out (do not do):**
- Making quad-snd pause (it can't; 3079 removes it, and since 3084 the
  in-house backend is the default), or muting its sounds already playing.
- The web's hidden tab and its own suspend (3043). **Either order with
  3043:** if 3043 is done, check its *Mute in background* row against this
  change and say in the notes whether its tests still hold; if not, nothing
  to do (3043 builds on whichever `App` it finds).
- Any Options row: the policy is the game's, with no player choice.

## Implementation steps

1. In `App`, keep who holds the audio (a small private type: the system's
   suspend, the focus) and call `suspend` / `resume` on its changes; drop
   the volume-0 `play` from the paused arm when paused and muted. On a
   resume, move the ends of `Player::copies` and of `Cues::sounding` on by
   the time held, where the backend paused.
2. Tests in `crates/platform` with a recording audio device: focus lost
   then regained calls `suspend` once and `resume` once; a system suspend
   inside a focus loss, and a focus loss inside a system suspend, resume
   only at the end; muted but not paused still sends `Gains::muted()`
   frames and never `suspend`.
3. A test on the in-house backend (`crates/app/src/audio/in_house/tests.rs`,
   null output): music held over a focus loss resumes at the position it
   had, not as far on as the time away.
4. The ADR, the doc sentence, and a `Behaviour:` line in the notes.

## Acceptance criteria

- [ ] Paused and muted without focus, the in-house backend's music resumes
      where it was (a test reads its position before and after).
- [ ] Suspend and focus in either order resume once, at the end (tests).
- [ ] Muted but not paused still plays at volume 0 (a test).
- [ ] On the in-house backend, a cue played once that is sounding at the
      focus loss finishes after the focus is back, not during (a test).
- [ ] A cue with `max_copies: 1` whose copy is held over a focus loss
      longer than its file follows its `when_full` rule for a play right
      after the focus is back, while the held copy still sounds (a test).
- [ ] `Audio::suspend`'s and `Player::suspend`'s docs say what happens to a
      sound played once on each kind of backend.
- [ ] With quad-snd, the behaviour is today's (its `suspend` mutes).
- [ ] An ADR amends ADR-0077's *mute* rule.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `App`'s holder over the event orders above.
- Integration: the in-house backend's music position across a focus loss.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
