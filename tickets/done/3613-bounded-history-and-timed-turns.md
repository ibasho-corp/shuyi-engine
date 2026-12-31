---
id: "3613"
title: "A turn game's history is bounded by checkpoints of the live state"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-12-30
---

# 3613 — A turn game's history is bounded by checkpoints of the live state

## Context

1. **The request:** a request from the game Wurmvor Idle
   (https://github.com/ibasho-corp/wurmvor-idle), an idle game on the
   turn path, played for months, whose time moves on its own. The
   request is this engine ticket.
2. **The job:** a turn game that runs for months keeps a bounded
   history, and a turn game whose time moves by itself needs no
   hand-written glue from frames to commands.
3. *(No friction review: a missing feature.)*
4. **The generic shape:** `History<R>` (`crates/core/src/history.rs:36`)
   keeps `initial` and every command since; `state_at(n)` replays from
   `initial`. A game played for months on the turn path grows it
   without bound, and `state_at` grows slower with it. A time-driven
   turn game also writes the same glue each time: read the frame's steps
   (`FrameInput::ticks()`, `crates/ui/src/input/frame.rs:250`) and send
   the game's advance command, while clicks send other commands
   between. The tick path has `TickDriver` (`crates/ui/src/tick.rs:266`)
   for its frames; the turn path has nothing like it.
   Hours at once are worse. One command for a night away freezes the
   frame that applies it. Wurmvor Idle's `crates/game/src/session/mod.rs`
   sends `CatchUp` commands of `SLICE_STEPS = 36_000` steps (ten
   minutes) until about 8 ms of the frame are used, one a frame where
   there is no clock, and its `engine-notes.md` lists "No catch-up runner
   for hours of simulated time".
5. **An example from another genre:** a real-time-with-pause management
   game on the turn path; a long strategy campaign with a turn timer.

One command can hold ten minutes of simulation, so dropping old commands
must not replay any: a push that replayed the last `k` would be the
frozen frame this ticket removes. The bound therefore keeps a clone of
the live state as a checkpoint, in a type of its own, so `History`, its
signatures and its saved form don't change.

Amended 2026-12-22 (audit): the bound no longer replays commands inside
a push, and it is a new type beside `History` instead of a break of it.

## Nick input

None.

## Open questions

- Q1 [technical] Are point numbers absolute after old commands are dropped? | default: yes, with an offset | settled by agent: Scope, *The bounded history*
- Q2 [fact] (needs Q1) Which users of `History::initial` need fixing? | default: none, `History` doesn't change | settled by doc: crates/core/src/history/tests.rs
- Q3 [technical] (needs Q1) Is a bounded rewind's reach documented? | default: yes, `k` to `2k` | settled by agent: Scope, *The bounded history*
- Q4 [technical] What does `TimedTurns` own? | default: no history; the sink and the merged record | settled by agent: 3616, Scope
- Q5 [technical] (needs Q4) Is only the record merged? | default: yes, checked by a test assertion | settled by agent: 3616, Scope

## Scope

**In:**

**The bounded history**, `shuyi_core::history::BoundedHistory<R>`:

- `BoundedHistory::new(initial, k)`, `k` at least 1. It holds a base
  point, the state there, the commands since, and at most one checkpoint
  (a point and its state).
- `push(command, after: &R)`: `after` is the live state the command just
  made. When `k` commands are held, it keeps a clone of `after` as the
  checkpoint. When `2k` are held, the checkpoint becomes the base, the
  `k` commands before it are dropped, and a clone of `after` is the next
  checkpoint. So a push never applies a command: its worst cost is one
  clone, every `k` pushes.
- Points keep their absolute numbers. `state_at(n)` and `rewind_to(n)`
  answer `NoSuchPoint` below the base; past the end each does what
  `History`'s does. A rewind reaches back between `k` and `2k` commands,
  and the doc comment says so. `oldest()` gives the base point.
- `rewind_to(n)` drops a checkpoint whose point is past `n`.
- `replay()` runs from the base.
- **Saving.** It is `Clone`, `PartialEq` and serde, the checkpoint
  included, so the first drop after a load replays nothing. Reading
  refuses a form that breaks the rules above (`k` of 0, `2k` commands or
  more, a checkpoint missing or at another point). No field is skipped
  when writing, so formats that don't describe themselves (postcard)
  read it too. The docs say a save holds up to two states.
- `History` and its methods stay as they are.

**TimedTurns** moved to 3616, before any code, as **Split** said.

New public types follow ADR-0039.

**Out (do not do):**
- Command sims on the tick path (2706).
- Writing a history into a game's save: the type is serde, and the game
  saves it.
- Game speed (2123).
- Rewinding a session (2357): sessions are frame records, not
  `History`.
- Turn games' replay through `BasicTools` (3762).

**Estimated size:** about 1,500 lines (code 600, tests 650, docs 250).

**Split:** `TimedTurns` with its long advance (steps 3–4, about 900
lines) was split off into 3616 before any code, and 3614's `blocked_by`
points at it.

## Implementation steps

1. Read `History` and its tests, `TickDriver`, and `FrameInput::ticks`.
2. Write `BoundedHistory` with its checked serde form, with property
   tests against a plain `History` of the same commands.
3. (`TimedTurns`: 3616.)

## Acceptance criteria

- [x] For any commands and any `k`, `state_at(m)` of every point from
      `oldest()` on equals a plain `History`'s, and a point below it is
      `NoSuchPoint` (property test).
- [x] Over 10,000 pushes with `k = 100`, a fixture that counts `apply`
      counts 0 from `push`, and the commands held never pass `2k`.
- [x] Pushes and rewinds in any order keep both rules above, a rewind
      behind the checkpoint included (property test).
- [x] Written and read through RON at any point, it equals the one
      written, and pushing on gives the same history as never saving. A
      form that breaks its rules is refused. A test in `shuyi-assets`,
      which has postcard, does one round trip through it.
- [ ] ~~A `TimedTurns` record with merged advances replays to the same final hash as the unmerged run.~~ (not done: moved to 3616)
- [ ] ~~A click's command between two advances is applied between them, in order (Harness test).~~ (not done: moved to 3616)
- [ ] ~~On a fixture whose advances add up, 24 hours owed, cut into slices of any size, ends at the same hash as one advance of 24 hours (property test).~~ (not done: moved to 3616)
- [ ] ~~While steps are owed, no live tick is applied, and done and total are read each frame (Harness test).~~ (not done: moved to 3616)
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: pushes around `k` and `2k`; `k = 1`; a rewind to the base, to the
  checkpoint and just behind it; each refused form.
- Property: equality with a plain `History`.
- `TimedTurns`' tests: 3616.

## Completion notes

`shuyi_core::history::BoundedHistory<R>` (also at the crate's root and in
its prelude) keeps a game's latest commands behind a checkpoint of the
live state: `new(initial, keep)`, `push(command, &after)`, `state_at`,
`rewind_to`, `replay`, `oldest`, `latest`, `commands` and `keep`.
`History`'s API and saved form didn't change; its `replay` now shares one
private function with the new type.

Deviations:

- `TimedTurns` is 3616's, as **Split** said; 3614 waits on it, and 2357,
  2794 and 4338 name it.
- The Scope's `k` is called `keep`, in the code and in the saved form. A
  `keep` of 0 counts as 1 in `new`, as `Every`'s period does; a saved 0
  is refused.
- `latest()` gives the newest point's absolute number, which `len()`
  would have said badly of a list that drops its start.
- A rewind uses the reach up: just after one, fewer than `keep` commands
  may be held. The doc comment says so.
- A state that skips a field when saved can't have it put back after a
  load, as `History::initial_mut` lets a game do: 3617.
- The book's chapter 5 was at its word cap, so it names the type in one
  sentence, and the tested example is in the rustdoc.

No break. The game's code was searched for `BoundedHistory` (no hit) and
`History::` (its own `BattleHistory` over `History::from_parts`, which is
as it was).

Skills: none, no schema, template, format or problem code changed.

Follow-ups: 3616, 3617

Coordinated: told 3445 and 3547 before the first edit; no overlap answered
