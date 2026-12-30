---
id: "3373"
title: No hand-off the in-house sound's audio thread refuses is dropped or turned into an error, held by a test of behaviour
type: bug
milestone: "Engine: in-house platform"
tier: 0
model: opus-5.6 / gpt-6.2-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-12-28
---

# 3373 — No hand-off the in-house sound's audio thread refuses is dropped or turned into an error, held by a test of behaviour

## Context

Found by the retro of PRs #838–#941 (2026-12-14). No friction review: a
class of bug fixed one member at a time.

**The job:** whatever the game asks of the sound while the output isn't
calling back (a device waking, the output held) happens once it calls
back, in the order asked, and is never refused for want of room.

The game plays on this backend since game#1241 (game PR #1016,
2026-12-13), and since 3079 (done) it is the only one `shuyi-app` has. So
this ticket changes what the game gets (tier 0).

The in-house backend (`crates/app/src/audio/in_house.rs`) talks to the
audio thread through bounded hand-overs (lines 57–65): the mixer's
command ring (`COMMANDS`, 1,024 commands, `shuyi_sound::mix::queue::Remote`),
the boxes of jobs (`JOBS`, 64 away at once, `Engine::give`), and the
stream slots (`STREAMS`, 6). None of them drains while no callback runs:
3369 measured the first callback about 1.6 s after the output's open on a
Windows laptop quiet for a minute.

**This came back twice, and is the same class both times.**

- **3371** (#926) kept a stop, a pause, a resume or a volume the full
  command ring refused (`kept.rs`, `Engine::send`). It fixed the commands
  to a voice only, and it added a new member of the class: a play while
  a command is kept is refused, and said ("the sound queue is full: a
  sound was skipped", `QUEUE_FULL`, `Engine::may_play`).
- **3372** (#937), found by CodeRabbit on #926, kept a job that empties
  a place (`Job::Take`, `Job::Unsound`) while every box is away
  (`Engine::empty`, `emptying`). It fixed those two jobs only.

Neither fix held for the class, for two reasons. Each fixed the members
its report named. And each guard is a grep of the source that lists the
members it knew, so a new route passes it:
`every_command_to_a_voice_goes_through_what_keeps_it`
(`in_house/tests.rs`, `include_str!`) counts `remote.stop(`,
`remote.pause(` and four others; `every_job_that_empties_a_place_goes_through_what_keeps_it`
reads the lines naming `Job::Take(` and `Job::Unsound(`.

What the class still holds today:

- `effect` (lines 981–995, behind `load_sound`, `load_sound_file` and
  `add_sound`): a `Job::Sound` refused while every box is away is turned
  into an error, "the sound queue is full", and the sound isn't loaded.
- `start_stream` (lines 1000–1043): a `Job::Stream` refused the same way
  is "the sound queue is full", and the track doesn't play. A
  `play_stream` the full ring refused is said as "no voice is free", as
  `Remote::play_stream` answers `Full` for both.
- `play` of an effect (lines 1335–1355): refused while anything is kept
  (`may_play`), and a play the full ring refuses is said as "no voice
  is free: a sound was skipped".
- `seat` (lines 797–804) sends `Job::Start`, the mixer itself, straight
  to `self.jobs`, past `give`'s count. It is safe today, as nothing is
  away while the mixer is still here, but a refused `Start` would drop
  the mixer.
- A track started while every slot's stream waits on the audio thread
  (its voice stopped, not yet heard to end, `Engine::sweep`) is "no
  stream is free". Six track changes during one wake take the six
  slots, and the seventh track doesn't play until callbacks resume.

The order matters too. The callback runs every job that came before it
applies each command (`Inbox::apply_with`), so "a play sent after its
sound always finds it". A sound or a stream kept on this side while its
play goes through the ring would break that. So whatever is kept, and
whatever is sent after it, waits in one queue, in order.

A command a later ticket adds goes the same way: 3238 plans `Remote`
commands for the buses' effects, sent from this backend.

Amended 2026-12-22 (audit): the model test over the outbox is 3379's alone,
and step 1's example tests are the class guard this ticket leaves.

## Nick input

None.

## Scope

**In:**

- **One outbox** in `crates/app/src/audio/in_house/` (it takes over
  `kept.rs`), in front of the command ring and the boxes of jobs. Every
  hand-off goes through it, in the order the game asked: a command to a
  voice, a play of a sound or a track, a job (`Start`, `Sound`,
  `Stream`, `Take`, `Unsound`). It sends what it holds, oldest first, as
  far as the ring and the boxes have room, at each call that reaches the
  engine (`tidy`) and at the close of each frame (`frame(false)`), and
  it stops at the first refusal, so nothing overtakes what waits.
- **The outbox is the only way to the audio thread.** The module owns
  the `Remote`'s sending side and the `HandTo<Job>`, in private fields.
  The rest of `in_house.rs` reaches them only through its methods, so a
  new hand-off can't go round it without changing the module. Reading
  methods (`is_playing`, `reached`, `hold`, `publish`, reserving a
  place) stay reachable.
- **A play is kept too, and answers at once.** The voice is named on
  the game's side now (`Remote::free_voice`, private), so a play can
  have its `VoiceId` before it is sent. `shuyi-sound`'s `Remote` gains
  three additive methods: `reserve_voice()` (`free_voice`, then marked
  busy as `taken` does, with its entry in `plays` set to a "not sent"
  value), `play_reserved(voice, what, params)` (sends that voice's play,
  a sound's or a stream's, and sets `plays` from `commands.written()`
  as `taken` does now), and `release_voice(voice)` (frees a reserved
  voice whose play was never sent). `reached` answers false for a
  reserved voice whose play hasn't gone, and `is_playing` answers true.
  `play` and `play_stream` stay, built on the first two. A stop of a
  play still in the outbox drops the play and releases its voice. The player's clocks already wait for
  `reached` (3369), so a kept play starts its clock when it's heard.
- **What stays an error is a real limit, said as itself:** every voice
  busy ("no voice is free"), the bank full ("the bank of sounds is
  full"), and every stream slot held by a track still playing ("no
  stream is free"). A full ring or every box away is never said as one
  of them, and `QUEUE_FULL` and `may_play` go.
- **A track start waits for a slot on its way back.** When no slot is
  free but one is coming back (its stream's voice was sent a stop, or
  its play was refused, and its take hasn't come back), the start is
  kept in the outbox with its reserved voice and its feeding. It takes
  the first slot that comes back. A stop of a start still kept drops it
  and frees its voice, so a run of track changes during one wake keeps
  at most one start for each `Clip`.
- **Bounded by what it holds.** Each kept item holds a place reserved on
  this side (a voice, a bank place, a slot) or replaces an earlier
  command to its voice (`kept.rs`'s rules: a stop makes what waited for
  its voice moot, a pause or resume replaces one, a volume replaces
  one). So the outbox never holds more than `VOICES` plays and track
  starts, `SOUNDS` sounds and removals (`Unsound`), `STREAMS` streams
  and takes, one `Start`,
  and `KEPT` commands. Its storage is reserved once, in `sides`.
- **The mixer's own box** (`seat`) goes through the outbox, first. `seat`
  is called at the first play (`play` of an effect, `start_stream`);
  until then every job ran here, on the mixer (`give`'s `here` branch),
  so the outbox is empty and `Start` is its first item. A test holds it.
- **The frame's hold.** What the outbox sends goes into the ring as any
  command does, so inside `frame(true)`'s hold it is held with the
  frame's own plays, and `frame(false)` flushes the outbox before
  `remote.publish()`, as it flushes `kept` now.
- **Boxes away** (`Engine::away`) move into the outbox, which sends the
  boxes; `Engine::collect` (line 778) tells it each box that came back.
- The probe's `output` line keeps `kept` and `kept_most`, now counting
  everything the outbox kept (`tools/sound-parity/README.md` says what
  they mean).

**Out (do not do):**

- The sizes `COMMANDS`, `JOBS`, `STREAMS`, `VOICES`, `SOUNDS`.
- The queue in `shuyi-sound` growing on its own, or any wait on the
  audio thread: the outbox is on the game's side, and the callback still
  allocates and frees nothing.
- The game's pin: the game moves it past this on its own.
- The model test that generates sequences of hand-offs against an
  unbounded queue (3379 does it, over the outbox's `send` and `flush`).
  Without it, step 1's tests and the outbox's privacy are the class's
  guard, so step 1 covers every `Backend` call and every full hand-over.

**Either order with 3374:** if 3374 is done, remove the `known: "3373"`
mark from `budget.ron`'s `device_check` section, so its real-device
check fails on the track changes again; if not, nothing to do (3374
judges them in full).

**Either order with 4177:** if 4177 is done, `reserve_voice` takes which
part of the voices it reserves from (a sound's or a stream's), and the
outbox's bound counts both parts; if not, nothing to do (4177 splits the
voices, and gives `reserve_voice` its part).

**Either order with 4178:** if 4178 is done, the outbox sends the ramped
`stop_over`, `pause_over` and `resume_over` by the same replacing rules, and
a sound's `Unsound` job follows the end of its voices; if not, nothing to do
(4178 changes what the outbox sends).

**Estimated size:** about 1,200 lines (code 500, tests 600, docs 100).

**Split:** past 1,000 lines, split off step 5 (a track start that waits
for a slot on its way back) into a new ticket; the behaviour test's
stream-slot case moves with it.

## Implementation steps

1. **The tests first** (`crates/app/src/audio/in_house/tests.rs`, the
   backend with no device, whose callback the test calls, as the
   existing `fill_queue` and `every_voice_busy_and_boxes_away` helpers
   do). One test for each hand-over held full: the command ring full,
   every box away, every slot's stream waiting to be taken. Under each,
   call every `Backend` method of `shuyi_platform::audio::player::Backend`
   (`crates/platform/src/audio/player.rs`, line 92) that reaches the
   engine: `load_sound`, `load_sound_file`, `add_sound`, `play` of an
   effect and of a track (looped and not), `set_volume`,
   `set_playing_volume`, `stop`, `stop_playing`, `pause`, `resume`,
   `remove_sound`, `frame`. Assert that none answers an error, `None`
   or a warning while full. Then let the callback run and assert what
   each did, from the mix and the `Remote`: the sound loaded and heard,
   the stopped voice silent, the paused one held, the volume reached,
   the place freed. Each case fails on `main` as it stands (check it).
2. **`shuyi-sound`** (`crates/sound/src/mix/queue.rs`):
   `Remote::reserve_voice`, `Remote::play_reserved` and
   `Remote::release_voice`, with `play` and
   `play_stream` on top of them; `reached` and `is_playing` for a
   reserved voice as the Scope says. Unit tests beside the queue's.
3. **The outbox** (`crates/app/src/audio/in_house/outbox.rs`, from
   `kept.rs`): an ordered queue of commands, plays and jobs, its
   replacing rules and its bound; `send` and `flush` that stop at the
   first refusal. It owns the `Remote`'s sending side and the
   `HandTo<Job>`, and counts boxes away (`away`, from `Engine`).
4. **`in_house.rs`**: `effect`, `start_stream`, `play`, `seat`,
   `Engine::empty`, `stop_playing`, `pause`, `resume`,
   `set_playing_volume` and `remove_sound` go through the outbox. Remove
   `QUEUE_FULL`, `may_play`, `Engine::give`'s direct sends and
   `emptying` (the outbox holds it). The module's doc comment (lines
   8–16) says what the outbox does. The texts "the sound queue is full"
   and "a sound was skipped" appear only in `in_house.rs` and
   `in_house/tests.rs` (and done tickets): the tests that assert them
   (`a_play_is_refused_while_a_command_sent_before_it_is_kept`) are
   rewritten to the new behaviour; no doc or skill names them.
5. **A track start waiting for a slot** (Scope). The engine knows which
   slots are coming back from `live` and the outbox's takes.
6. **Delete the two grep guards**
   (`every_command_to_a_voice_goes_through_what_keeps_it`,
   `every_job_that_empties_a_place_goes_through_what_keeps_it`): step 1's
   tests and the outbox's privacy hold the class.
7. The probe's counts (Scope) and `tools/sound-parity/README.md`.

## Acceptance criteria

- [x] With the command ring full, with every box away, and with every
  slot's stream waiting, every `Backend` call that reaches the engine
  answers as it would with room, and what it asked is done once the
  callback runs, in order, by test.
- [x] `effect` and `start_stream` no longer answer "the sound queue is
  full", and no play is refused because a command waits.
- [x] A play kept in the outbox has its `VoiceId` at once; `reached` is
  false for it until the callback takes it, by test.
- [x] Seven track changes during one wake (no callback) leave the last
  track playing once callbacks resume, by test.
- [x] A full ring is never said as "no voice is free"; every voice busy
  still is, by test.
- [x] Only the outbox module holds the `Remote`'s sending side and the
  `HandTo<Job>`; the two `include_str!` guards are gone.
- [x] The outbox's bound holds: a test fills it with each kind of item
  past its limit and it holds no more than the Scope's sum.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `Remote::reserve_voice`, `play_reserved` and `release_voice`
  (`reached`, `is_playing`, a reserved voice not given twice, a
  released one given again); the outbox's order,
  replacing, bound and stop at the first refusal.
- Integration (`in_house/tests.rs`): step 1's tests, one for each
  hand-over held full, over every `Backend` call that reaches the engine.

## Completion notes

Every hand-off to the audio thread goes through one `Outbox`
(`crates/app/src/audio/in_house/outbox.rs`, which takes over `kept.rs`): a
command, a play, a track's start, a job, the mixer's own box. What has no
room waits there, in the order asked, and goes at any call that reaches the
engine and at each frame's close (`Engine::turn`). `Remote` names a voice
before its play is sent (`reserve_voice`, `play_reserved`, `release_voice`,
and `Playable`, what a reserved voice plays).

On `main` as it stood, `everything_asked_while_full` fails for each of the
three: the queue ("no voice is free" six times), the boxes (a load refused),
the slots ("no stream is free" twice).

Deviations:

- **A stream taken out of its slot goes ahead of what waits.** In strict order
  a track's start that waits for a slot would hold back the very take that
  empties it. It is safe: the take's voice is over, so nothing that waits is
  about it. All else keeps its order.
- **A real limit is counted by the tracks that go on playing**, not by the
  slots free: a start is kept only if fewer than `STREAMS` tracks play or
  wait, so each slot on its way back is promised once, and "no stream is free"
  is said when it would be with callbacks.
- **No command is ever pushed out past `KEPT`**, as `kept.rs` did: a command
  to a voice that is over isn't kept, and what waited for one goes when its
  place is given again, so the voices bound it.
- **The removal of a sound whose load still waits drops the load**, so the
  sounds and their removals hold to `SOUNDS` together.
- The `Remote` is reached from the tests alone, by a method built for them, to
  fill the queue and count the places free.

3374 isn't done, so there was no `known` mark to remove; its text, 4174's,
4177's and 4178's now say what holds.

Searched the game for `sound was skipped`, `sound queue is full` and
`voice is free`: it reads and tests none of these lines.

Size: 1,931 counted lines, the outbox replaces `kept.rs` whole (about 290 of them removed lines), and step 5, the split point, is one arm of the outbox's `deliver` and one count in the engine, finished and tested with it.
Guard: `whatever_has_no_room_nothing_asked_is_refused_and_all_of_it_happens` asks everything of the backend with the queue, the boxes and the slots each full, and hears it all done after; and the outbox owns the `Remote` and the boxes' `HandTo` in private fields, so a new hand-off can't go round it. 3379 adds the model test.
Behaviour: shuyi-app: a load, a play or a track's start while the output isn't calling back (a device waking, the output held) is kept and happens once it does, in the order asked, where before it was refused.
Behaviour: shuyi-app: "the sound queue is full" and "the sound queue is full: a sound was skipped" are no longer said, and "no voice is free" and "no stream is free" are said only of voices all busy and slots all needed by tracks that go on playing.
Book: none, `shuyi-sound`'s `Remote` is the backend's own side of the mixer, which no chapter teaches, and a game calls nothing new.
Skills: none, no schema, template, format or problem code changed.
Game: nothing to adopt, no API the game calls changed; its next pin move brings the outbox.
Coordinated: told 2323, 2354, 3230, 3848, 4161, 4167, 4630 and 4740 before the first edit; no file in common.
Follow-ups: none
