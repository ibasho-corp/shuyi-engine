---
id: "3613"
title: "A turn game's history is bounded by checkpoints of the live state, and TimedTurns drives time as one advance command a frame, a long one spread over frames"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3613 — A turn game's history is bounded by checkpoints of the live state, and TimedTurns drives time as an advance command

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
- Q4 [technical] What does `TimedTurns` own? | default: no history; the sink and the merged record | settled by agent: Scope, *TimedTurns*
- Q5 [technical] (needs Q4) Is only the record merged? | default: yes, checked by a test assertion | settled by agent: Scope, *TimedTurns*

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

**TimedTurns**, `shuyi_ui::TimedTurns<R>`, beside `TickDriver`:

- built from `fn(steps: u32) -> R::Command`, it applies one advance
  command each frame with `FrameInput::ticks() > 0`;
- consecutive advances merge in its record, through a game-given
  `merge(a, b) -> Option<R::Command>` (`None`: keep both). A merged
  record replays to the same final hash as the unmerged run;
- commands from clicks pass through between advances, in order;
- **a long advance is spent over frames.** The game hands it the steps
  owed (2794's `AwayFor`, say) and a slice size. Each frame it applies
  slices until a time budget is used, and always at least one. With no
  clock (the Harness, tools, a replay) it applies one slice a frame, so
  those runs stay exact. Live ticks wait until the owed steps are
  spent. It reports the steps done and the total, for a progress bar.
  The budget is measured by the backend, never by the rules;
- it owns no history: it turns frames into commands for the game's
  command sink and keeps the merged record. The live state is applied
  each frame, and a debug assertion checks the merged record's replay
  hash in tests.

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

**Split:** split off `TimedTurns` with its long advance (steps 3–4, about
900 lines) into a new ticket before any code, and point 3614's
`blocked_by` at it.

## Implementation steps

1. Read `History` and its tests, `TickDriver`, and `FrameInput::ticks`.
2. Write `BoundedHistory` with its checked serde form, with property
   tests against a plain `History` of the same commands.
3. Write `TimedTurns` with its merge and its long advance; read Wurmvor
   Idle's `session/mod.rs` first.
4. Add a Harness test of `TimedTurns`, and a docs section "A turn game
   driven by time" in the book.

## Acceptance criteria

- [ ] For any commands and any `k`, `state_at(m)` of every point from
      `oldest()` on equals a plain `History`'s, and a point below it is
      `NoSuchPoint` (property test).
- [ ] Over 10,000 pushes with `k = 100`, a fixture that counts `apply`
      counts 0 from `push`, and the commands held never pass `2k`.
- [ ] Pushes and rewinds in any order keep both rules above, a rewind
      behind the checkpoint included (property test).
- [ ] Written and read through RON at any point, it equals the one
      written, and pushing on gives the same history as never saving. A
      form that breaks its rules is refused. A test in `shuyi-assets`,
      which has postcard, does one round trip through it.
- [ ] A `TimedTurns` record with merged advances replays to the same final hash as the unmerged run.
- [ ] A click's command between two advances is applied between them, in order (Harness test).
- [ ] On a fixture whose advances add up, 24 hours owed, cut into slices of any size, ends at the same hash as one advance of 24 hours (property test).
- [ ] While steps are owed, no live tick is applied, and done and total are read each frame (Harness test).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: pushes around `k` and `2k`; `k = 1`; a rewind to the base, to the
  checkpoint and just behind it; each refused form.
- Property: equality with a plain `History`; merge equivalence of
  replays.
- Integration: a Harness test of `TimedTurns` with clicks between
  advances.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
