---
id: "3372"
title: The in-house sound keeps a job that empties a place, refused while every box is away, and hands it over later
type: bug
milestone: "Engine: in-house platform"
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3372 — The in-house sound keeps a job that empties a place, refused while every box is away, and hands it over later

## Context

Found in the review of 3371's PR (#926), by CodeRabbit. No friction review:
a problem found reading the code.

**The job:** a track or a sound the game is done with gives its place back,
however busy the sound output was when it was told.

The in-house backend (`crates/app/src/audio/in_house.rs`) hands jobs to the
audio thread in boxes (`Job`, `Engine::give`), at most `JOBS` (64) away at
once; the callback sends each back to be freed, and `Engine::done` frees the
place a job emptied (`Remote::release_stream`, `Remote::release_sound`).
`give` refuses a job while every box is away, which happens while no callback
runs: before a device's first callback (3369 measured about 1.6 s after the
open), or while the output is held. Two jobs that empty a place are then lost,
and the place with them:

- `InHouse::start_stream`: when `remote.play_stream` is refused, the stream
  already went to its slot (`Job::Stream`), and `let _ =
  engine.give(Job::Take(stream, None))` drops a refused take. No `Live` entry
  is kept, so `Engine::sweep` never tries again: the slot of `STREAMS` (6)
  stays taken for the run, and its source stays in the mixer.
- `Backend::remove_sound`: a refused `Job::Unsound` is said ("the sound
  queue is full: a sound removed stays in memory") and never sent again: the
  bank's place stays taken and the sound in memory.

`Engine::sweep` already keeps a refused take of a stream whose voice ended
(it pushes the `Live` back): the class is every job that empties a place,
and these two are the members that don't. 3371 made a start wait while a
command is kept (`Engine::may_play`), so it doesn't add to this, but didn't
fix it.

A farming game that plays its title track while the device wakes, finds the
output's voices busy and lets the track go, has one stream fewer for the rest
of the run; after six, no music plays.

## Nick input

None.

## Scope

**In:**
- Every job that empties a place (`Job::Take`, `Job::Unsound`) that `give`
  refuses is kept in `Engine`, in order, and given again at each `tidy` and each frame's close,
  until it goes: its place is freed when it comes back (`Engine::done`), as
  now.
- `remove_sound` no longer says a sound stays in memory: it is removed once
  a box comes back, and nothing is logged while its job waits.
- The kept jobs need no bound of their own: each place has at most one job
  that empties it, so they are at most `STREAMS` + `SOUNDS`.
- A kept `Take` holds its slot until it comes back: a track's start meanwhile
  finds no slot (`reserve_stream`) and says "no stream is free", as now.

**Out (do not do):**
- `JOBS`, `STREAMS` or the bank's size.
- Jobs that fill a place (`Job::Sound`, `Job::Stream`): a refused one frees
  its place at once already (`effect`, `start_stream`).

## Implementation steps

1. A test first (`crates/app/src/audio/in_house/tests.rs`, the backend with
   no device, whose callback the test calls: `backend()`, `left`). Play one
   sound and call the callback once, so the mixer is seated; play `VOICES`
   looped copies so that no voice is free; then `add_sound` (or
   `load_effect`) without calling the callback until `JOBS - 1` boxes are
   away. A track's play then sends its `Job::Stream` in the last box, is
   refused a voice, and its `Take` is refused too. Likewise a
   `remove_sound` with every box away. Each place must come back (a new
   `reserve_stream`, a new `reserve_sound` of that place) after: a callback,
   which sends the boxes away back; a call that gives the kept job; a second
   callback, which runs it; and a call that collects it.
2. A `VecDeque<Job>` of refused emptying jobs in `Engine`, beside `kept`
   (`crates/app/src/audio/in_house/kept.rs` is typed to voice commands, and
   stays so). `start_stream` and `remove_sound` push the refused job there
   in place of dropping it; `tidy` and the close of a frame (`frame(false)`,
   which a game's loop calls each frame whatever it plays) give what waits,
   oldest first, stopping at the first refusal; `tidy` before `sweep`.
3. A guard test over the class, a source scan as 3371's
   `every_command_to_a_voice_goes_through_what_keeps_it` is: no
   `give(Job::Take` or `give(Job::Unsound` in `in_house.rs` whose result is
   dropped (`let _ =`, or a refusal only said).

## Acceptance criteria

- [ ] A stream whose start is refused while every box is away gives its slot back once a box returns, by test.
- [ ] A sound removed while every box is away leaves the bank once a box returns, by test.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the kept jobs' order.
- Integration: the backend's refused stream start and sound removal with
  every box away and a late callback.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
