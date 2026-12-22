---
id: "3613"
title: "A turn game's History is bounded by a checkpoint, and TimedTurns drives time as one advance command a frame, a long one spread over frames"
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

# 3613 — A turn game's History is bounded by a checkpoint, and TimedTurns drives time as an advance command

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

## Nick input

None.

## Open questions

- Q1 [technical] Are point numbers absolute after a rebase? | default: yes, with an offset | settled by agent: Scope, *Settled by the cold read*
- Q2 [fact] (needs Q1) Which users of `History::initial` need fixing? | default: those `grep -rn "initial()" crates` finds | settled by doc: the grep in step 3
- Q3 [technical] (needs Q1) Is a bounded rewind's reach documented? | default: yes, `k` to `2k` | settled by agent: Scope, *Settled by the cold read*
- Q4 [technical] What does `TimedTurns` own? | default: no `History`; the sink and the merged record | settled by agent: Scope, *Settled by the cold read*
- Q5 [technical] (needs Q4) Is only the record merged? | default: yes, checked by a test assertion | settled by agent: Scope, *Settled by the cold read*

## Scope

**In:**
- `History::rebase(n)`: the state at `n` becomes `initial`, and the
  commands before it are dropped. `rebase(0)` changes nothing; past
  `len()` it is refused with `NoSuchPoint`.
- `History::bounded(k)`: a history that, whenever it holds `2k`
  commands, rebases itself to its last `k`, so it never holds more than
  `2k` (rebasing at each push would make every push cost a replay).
- `Replayed`, `replay`, `state_at` and `rewind_to` stay correct after a
  rebase, for every point still held.
- `shuyi_ui::TimedTurns<R>`, beside `TickDriver`:
  - built from `fn(steps: u32) -> R::Command`, it applies one advance
    command each frame with `FrameInput::ticks() > 0`;
  - consecutive advances merge in its record, through a game-given
    `merge(a, b) -> Option<R::Command>` (`None`: keep both);
  - commands from clicks pass through between advances, in order;
  - **a long advance is spent over frames.** The game hands it the steps
    owed (2794's `AwayFor`, say) and a slice size. Each frame it applies
    slices until a time budget is used, and always at least one. With no
    clock (the Harness, tools, a replay) it applies one slice a frame, so
    those runs stay exact. Live ticks wait until the owed steps are
    spent. It reports the steps done and the total, for a progress bar.
    The budget is measured by the backend, never by the rules.
- A merged record replays to the same final hash as the unmerged run.
- New public types follow ADR-0039.

- **Settled by the cold read:**
  - Points keep their absolute numbers after a rebase: `History` gains an `offset`, and `state_at(m)` or `rewind_to(m)` below it answers `NoSuchPoint`.
  - With `bounded(k)`, a rewind reaches back between `k` and `2k` commands; the doc comment says so.
  - `TimedTurns` owns no `History`: it turns frames into commands for the game's command sink and keeps the merged record; the live state is applied each frame, and a debug assertion checks the merged record's replay hash in tests.

**Out (do not do):**
- Command sims on the tick path (2706).
- Writing `History` into a game's save.
- Game speed (2123).
- Rewinding a session (2357): sessions are frame records, not
  `History`.
- Turn games' replay through `BasicTools` (3762).

**Estimated size:** about 1,500 lines (code 600, tests 650, docs 250).

**Split:** split off `TimedTurns` with its long advance (steps 4–5, about
900 lines) into a new ticket before any code, and point 3614's
`blocked_by` at it.

## Implementation steps

1. Read `History` and its tests, `TickDriver`, and `FrameInput::ticks`.
2. Write `rebase` and `bounded`, with property tests of equivalence.
3. Check every user of `History::initial` in the workspace still holds
   after a rebase (`grep -rn "initial()" crates`), and fix each.
4. Write `TimedTurns` with its merge and its long advance; read Wurmvor
   Idle's `session/mod.rs` first.
5. Add a Harness test of `TimedTurns`, and a docs section "A turn game
   driven by time" in the book.

## Acceptance criteria

- [ ] After `rebase(n)`, `state_at(m)` for every `m >= n` equals what it was before the rebase (property test).
- [ ] With `bounded(k)`, the commands held never pass `2k` over 10⁶ pushes, and `state_at` of the newest point equals an unbounded history's.
- [ ] A `TimedTurns` record with merged advances replays to the same final hash as the unmerged run.
- [ ] A click's command between two advances is applied between them, in order (Harness test).
- [ ] On a fixture whose advances add up, 24 hours owed, cut into slices of any size, ends at the same hash as one advance of 24 hours (property test).
- [ ] While steps are owed, no live tick is applied, and done and total are read each frame (Harness test).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `rebase` at 0, at `len()`, and past it.
- Property: rebase equivalence; merge equivalence of replays.
- Integration: a Harness test of `TimedTurns` with clicks between
  advances.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
