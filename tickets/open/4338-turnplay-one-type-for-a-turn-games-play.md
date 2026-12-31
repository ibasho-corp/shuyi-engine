---
id: "4338"
title: "`TurnPlay` holds a turn game's play in one field: its state, commands, undo, events and a record that names the command being applied"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/core/src/history.rs", "templates/shuyi-default/stages/top-down-grid", "evals/references/tic-tac-toe", "skills/shuyi-debug-replay"]
---

# 4338 — `TurnPlay` holds a turn game's play

## Context

Found by the audit of 2026-12-22, by reading the code.

A game that steps in time has `TickDriver`, which runs its steps and keeps
a `TickRecord` (`crates/ui/src/tick.rs:266`). A turn game has `History`
(`crates/core/src/history.rs:36`), which keeps a first state and commands,
and nothing that ties it to the play. So each turn game writes the rest
again, and each leaves something out:

| Game | Pending command in the record | Crash record | Undo |
| ---- | ----------------------------- | ------------ | ---- |
| grid template (`top_down_grid.rs:55-75`, `237-319`) | yes | yes | no |
| tic-tac-toe reference (`evals/references/tic-tac-toe`) | yes | yes | no |
| Hello, Grid (`src/screens/stage.rs`) | yes | yes | no |
| the book's box pusher (`site/tutorial/10-ship/…/board.rs:206-231`) | no | no | yes |

The first three hold the same parts nearly word for word: a record type, a
`crash_record` function, the fields `seed`, `commands`, `pending` and
`events`, a `record()` that chains the pending command, and a `send()` that
sets `pending`, applies, clears it and pushes. ADR-0079 §4 asks that a turn
game's crash record hold the command being applied. Only a copied
convention does that. The box pusher missed it, so its crash reports hold
no play to replay.

The gain is one right convention for every new turn game, with undo, replay
and a crash record from one field. It is not fewer lines here: by reading,
about 120 leave the template and the reference, and about as many come into
the engine.

**Either order with 3762:** if 3762 is done, add
`BasicTools::with_turn_record(first)` over its `with_turn_replay`, which
needs only the function from the start to the first state, and move the grid
template onto it; if not, nothing to do (3762 reads a `TurnRecord` through
one function).

## Nick input

None.

## Scope

**In:**
- **`shuyi_core::TurnRecord<S, C>`**: `start: S`, `commands: Vec<C>`,
  `made: Option<Made>` (`#[serde(default)]`), serde, unknown fields
  refused. `S` is what the first state is made from: a seed, a level's
  number, a struct of the game's.
- **`shuyi_core::TurnPlay<S, R: TurnRules>`**, built over `History<R>`,
  no `std`, no I/O:
  - `new(start: S, rules: R)`, `state() -> &R`, `start() -> &S`,
    `commands()`, `len()`;
  - `send(command) -> Result<&[R::Event], R::Error>`: notes the command as
    pending, applies it, clears it, and keeps the command and its events
    when the rules took it. It gives back that command's events. A panic
    inside the rules leaves it pending;
  - `events() -> &[R::Event]`, every event still standing;
  - `undo() -> bool` and `rewind_to(n)`, which take the undone commands'
    events back too (it keeps where each command's events end, so no
    `R::Event: Clone` is needed);
  - `record(made) -> TurnRecord<S, R::Command>`, the pending command last.
- **Moved onto it:** the grid template's stage and its tests, the
  tic-tac-toe reference, and `shuyi-debug-replay`'s and
  `shuyi-stage-grid`'s text and worked examples. The screen keeps one
  field, `play`, and `crash_record` is one line.
- **The book's box pusher gets its crash record** in step 10, with
  `History` as chapter 05 teaches it: a pending command, `record()` and the
  hook (`BasicGame::crash_record`). Chapter 10 says why in a paragraph.
- The two types are `#[non_exhaustive]` or have private fields (ADR-0039),
  and join the core's prelude. A short ADR: what a turn game's record is.

**Out (do not do):**
- Hello, Grid: it shows the long form on purpose.
- Teaching `TurnPlay` in chapter 05: the chapter is about `History`.
- A bounded history (3613's `BoundedHistory`, done) or a rebase.
  `TurnPlay` hands out no `&mut History`, since a rebased one no longer
  matches its `start`.
- A turn game whose time moves by itself: 3616's `TimedTurns`.
- Old records: one of another build is refused by its `made` stamp already.

**Estimated size:** about 900 lines (code 220, tests 330, template and
reference 200, docs and the ADR 150).

## Implementation steps

1. `crates/core/src/turn_play.rs` with both types. `History::rewind_to`
   gives the state back, so `undo` costs a replay from the first state, as
   the book's does today. Say it in the doc comment.
2. Tests, with rules that panic on one command.
3. The template: `StageRecord` becomes `pub type StageRecord =
   TurnRecord<u64, Command>;`. Its field `seed` becomes `start`: change the
   tools' `replay`, the tests and the skills with it.
4. The tic-tac-toe reference, then its eval check.
5. The box pusher's step 10 and its chapter; re-record
   (`cargo xtask tutorial-steps`).
6. `plans.golden`, `cargo xtask template-lines`, the ADR, the skills.

## Acceptance criteria

- [ ] A rules panic inside `send` leaves a `record` whose last command is
      the one that panicked, and `shuyi replay --crash` stops on it, in the
      template, the reference and the box pusher.
- [ ] A refused command changes neither the state, the commands nor the
      events.
- [ ] After `undo`, `state()` equals the state before the last command, and
      `events()` holds none of its events.
- [ ] A record written with `TurnRecord` replays to the same state hash at
      every step.
- [ ] The core still builds with no `std` (CI's no-std build), and
      `cargo xtask check-layers` passes.
- [ ] `cargo xtask template-lines --check` passes with the grid's count
      lower than today's.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: each method; the panic; undo at the start.
- Property: for random commands and undos, `TurnPlay`'s state equals a
  plain replay of the commands left.
- Integration: the template's `tests/stage.rs`, and the reference's eval.

## Completion notes

*(Filled in by the session that completes the ticket.)*
