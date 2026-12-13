---
id: "3371"
title: The in-house sound keeps a stop its full command queue refused, and sends it once there is room
type: bug
milestone: "Engine: in-house platform"
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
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

- [ ] A stop sent while the queue is full is applied once the audio thread
  drains it, by test.
- [ ] A pause and a resume the same.
- [ ] No kept command is overtaken by one sent after it, by test.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the kept queue's order and bound.
- Integration: the in-house backend's stop, pause and resume with a full queue
  and a late callback.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
