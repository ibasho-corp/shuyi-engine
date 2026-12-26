---
id: "3372"
title: The in-house sound keeps a job that empties a place, refused while every box is away, and hands it over later
type: bug
milestone: "Engine: in-house platform"
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-13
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

- [x] A stream whose start is refused while every box is away gives its slot back once a box returns, by test.
- [x] A sound removed while every box is away leaves the bank once a box returns, by test.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the kept jobs' order.
- Integration: the backend's refused stream start and sound removal with
  every box away and a late callback.

## Completion notes

`Engine` in `crates/app/src/audio/in_house.rs` keeps a queue, `emptying`, for the
jobs that empty a place (`Job::Take`, `Job::Unsound`). `Engine::empty` puts a job
at the back of that queue and gives what waits, oldest first, stopping at the
first refusal (`give_emptying`). `tidy` gives what waits (before `sweep`), and so
does the close of a frame (`frame(false)`). `give` now hands a refused job back
(`Result<(), Job>`) instead of a `bool`. `start_stream`'s take when no voice is
free and `remove_sound`'s removal go through `empty`. A kept removal logs nothing
now: the line "a sound removed stays in memory" is gone.

Deviations:
- `Engine::sweep`'s take of an ended stream also goes through `empty`, and its
  `Live` is dropped once its feeding is stopped, where before it pushed the `Live`
  back to try again at the next sweep. Every member of the class now takes the
  same path, and the guard reads one name for all of them.
- The tests count free places by reserving every one and freeing them again
  (`free_sounds`, `free_streams`): `SoundId`'s index is private, so a new
  `reserve_sound` can't be compared with the place removed.

Tests: `a_tracks_slot_refused_its_take_while_every_box_is_away_comes_back_later`
and `a_sound_removed_while_every_box_is_away_leaves_the_bank_later` (integration),
`the_jobs_that_empty_a_place_are_given_oldest_first_and_stop_at_a_refusal` (unit,
the order), and the guard below.

Guard: `every_job_that_empties_a_place_goes_through_what_keeps_it` reads `in_house.rs`, and fails on any `Job::Take(` or `Job::Unsound(` made anywhere but in a call to `Engine::empty`, so a `give` whose refusal is dropped or only said can't come back.

Behaviour: shuyi-app (`in-house-sound`): a sound removed while every hand-over box is away leaves the bank once a box comes back, where before it stayed in memory for the rest of the run.
Behaviour: shuyi-app (`in-house-sound`): the warning "the sound queue is full: a sound removed stays in memory" is no longer logged.
Behaviour: shuyi-app (`in-house-sound`): a track whose start finds no voice, with every hand-over box away, gives its stream slot back once a box comes back, where before the slot stayed taken for the rest of the run.

The game's code has no match for the warning or for `remove_sound` (`gh search code`): its pin notes say it makes no sounds at run time.

No break.

Book: none, no public item changed; the book says nothing of the backend's
hand-over of jobs.

Skills: none, no schema, template, format or problem code changed.

Guides: none, no direction, module or move added.

Nick input: none.

Follow-ups: none
