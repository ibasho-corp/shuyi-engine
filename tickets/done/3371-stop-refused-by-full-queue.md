---
id: "3371"
title: The in-house sound keeps a stop its full command queue refused, and sends it once there is room
type: bug
milestone: "Engine: in-house platform"
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-13
---

# 3371 — The in-house sound keeps a stop its full command queue refused, and sends it once there is room

## Context

Found in the review of 3369's PR (#897). No friction review: a problem found
reading the code.

**The job:** a sound the game stops stays stopped, however busy the sound
output was when it was told.

The in-house backend (`crates/app/src/audio/in_house.rs`) sends its commands
through the mixer's queue (`shuyi_sound::mix::queue::Remote`, 1,024 commands,
`COMMANDS`), which the audio thread drains at each callback. A command the
queue has no room for is refused with `Full`, and the backend drops what it
refused: `stop_playing` does `let _ = engine.remote.stop(voice)`, and
`pause`, `resume` and `set_playing_volume` (`fade_to`) the same. The player has let go of the
playback by then (`Player`'s handled sounds, its copies, a track stopped), so
nothing sends the stop again: a looped sound plays on, and the game can't stop
it. A pause and a resume are lost the same way, and worse, unseen: `pause`
answers `Ok` whatever the queue did, so the player doesn't fall back to muting,
and a `PauseSounds` sent again finds the sound paused already and sends nothing.
A loop then sounds under a menu that holds it, and a lost resume leaves a voice
silent that the player says is playing.

The queue fills only while no callback drains it: before a device's first
callback, which 3369 measured at about 1.6 s after the output's open on a
Windows laptop idle a minute, and which its stall watch now waits up to 2 s
for (`FIRST_CALL`); or while the output is held. A game that sends a volume
change to several handled sounds each frame sends hundreds of commands in
that time.

A farming game that fades its rain loop out over the first second of its
title screen, and stops it, has the same problem on a machine whose sound
woke late.

## Nick input

None.

## Scope

**In:**
- Every command whose loss leaves a sound playing that the game stopped, or
  paused, or that keeps a stale state: `stop`, `pause` and `resume`. A refused
  one is kept in the
  backend, in order, and sent before anything else at the next call that
  finds room (the next frame's close at the latest), so that nothing the game
  sent after it overtakes it.
- A volume change refused may be dropped when a later one for the same voice
  is sent; the latest is the one kept.
- The kept commands are bounded (the voices, `VOICES`, at most a few each):
  past that, the oldest volume changes go first, never a stop.

**Out (do not do):**
- The queue's size.
- The counted copies' cap while a device wakes (the cue rules count a copy
  from its request: one more copy may sound during a wake; no ticket, it ends
  with the wake).

## Implementation steps

1. A test first (`crates/app/src/audio/in_house/tests.rs`, the backend with
   no device, whose callback the test calls): fill the queue with volume
   changes, stop a looped sound, then let the callback run; the sound must be
   silent after the callback that takes the stop.
2. Keep refused commands in `Engine` (a small queue of words beside `remote`),
   sent at `frame(false)` and before each new command while any is kept.
3. A `stop` of a voice whose later `play` reused its place sends nothing: the
   mixer's generation check already makes it a no-op; keep it so.
4. The probe's `output` line counts the commands kept and their most at once.

## Acceptance criteria

- [x] A stop sent while the queue is full is applied once the audio thread
  drains it, by test.
- [x] A pause and a resume the same.
- [x] No kept command is overtaken by one sent after it, by test.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the kept queue's order and bound.
- Integration: the in-house backend's stop, pause and resume with a full queue
  and a late callback.

## Completion notes

- `crates/app/src/audio/in_house/kept.rs`: a queue of the commands to a voice
  that the mixer's queue refused (`Kept`: stop, pause, resume, a volume's fade),
  oldest first. `Engine::send` sends a command after what waits, or keeps it;
  `Engine::flush` sends what waits as far as there is room, at each `tidy` (so
  before each play) and at `frame(false)`, before the frame's commands are
  published. `stop_playing`, `pause`, `resume` and `set_playing_volume` go through
  it, so a command is never sent past one kept before it.
- Only the last word for a voice is kept: a stop drops what waited for its voice
  and anything sent for it after; a pause or resume takes the place of the voice's
  kept pause or resume; a volume, of its kept volume. Past `KEPT` (`VOICES` × 2),
  the oldest volume change goes, then the oldest pause or resume; a stop never.
- Step 3: a kept stop goes before any play sent after it (`tidy` flushes first), and the
  mixer's generation check makes a stop of a voice whose place was played again a
  no-op; a test holds it.
- A play waits its turn like any command sent after a kept one (`Engine::may_play`, from the
  review of #926): while anything is kept, a sound's or a track's play is
  refused and said ("the sound queue is full: a sound was skipped"), as one
  the full queue refused was before, so that it never overtakes a kept stop
  should the queue find room between the flush and the play. A track's play
  is refused before it takes a stream slot.
- The probe's `output` line has `kept` (commands kept) and `kept_most` (the most
  at once); `tools/sound-parity/README.md` says what they mean.
- Deviation: volume changes are kept too, as the scope's bound implies (it drops
  the oldest ones past the bound), though the ticket's *In* names only stop,
  pause and resume.
- Tests: the queue's order, its replacing and its bound (`kept::tests`); the
  backend's stop, pause and resume with a full queue and a late callback, a
  command sent after a kept one, and a stale stop (`in_house/tests.rs`). Each of
  the backend's tests was checked to fail with keeping stubbed out, and the order
  tests with a command sent past what waits.

Guard: `every_command_to_a_voice_goes_through_what_keeps_it` fails if the backend sends a command to a voice straight to the mixer's queue, past the kept queue; the stop, pause, resume and order tests fail if a refused command is lost or overtaken
Behaviour: shuyi-app (`in-house-sound`): a stop, pause, resume or volume change sent while the sound's command queue is full (before a device's first callback, or while the output is held) now applies once the queue has room, instead of being lost
Behaviour: shuyi-app (`in-house-sound`): a play while such a command still waits is refused, and logged "the sound queue is full: a sound was skipped"
Breaking: none (the `in-house-sound` backend is outside the API gate; `InHouse::output_kept` is new, under `sound-probe`)
Book: none, nothing a game calls changed: the backend keeps what it used to lose
Skills: none, no schema, template, format or problem code changed
Nick input: none
Follow-ups: 3372 (a job that empties a stream slot or a bank place, refused while every box is away, is lost with its place: found in #926's review, there before this ticket)
