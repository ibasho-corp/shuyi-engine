---
id: "2163"
title: "Reach in a tick game: a breadth-first search for the shortest input that brings a TickSim to a goal, in shuyi-core and through `shuyi solve`"
type: feature
milestone: "Engine: real time"
tier: 2
model: opus-5.5 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["3476"]
nick_input: none
completed:
---

# 2163 — Reach in a tick game

## Context

Found by the 2026-11-28 comparison with Arcane, whose TAS
`findInput({goal, maxFrames, inputs})` runs on its real-time games: "can
the player reach X within N frames?". Shuyi's tick games (`TickSim`,
`crates/core/src/tick.rs:208`, 2137; snake, the maze chase 2776, the
arcade template part 2787) have no search. They have pilots and a
playtest since 2164.
An agent asked for a platformer or a maze chase can't prove a level can
be finished, nor say how fast.

A `TickSim` takes any `TickInput`, so it needs no list of legal moves.
The search needs:
- a small set of **moves**: inputs held for some steps, which the caller
  gives;
- `Clone + Eq + Serialize` on the state, to dedupe as 2112's solver
  does. Snake's `Snake` already derives them
  (`examples/snake/src/rules.rs:151`).

## Nick input

None. Nick unparked real-time verification on 2026-11-28 (tier 2).

## Scope

**In:**
- `shuyi_core::search::ticks` (`crates/core/src/search/ticks.rs`,
  `no_std`):
  - **From 2164 (done):** `shuyi_core::tick::Move { input: SeatInput,
    steps: u32 }` exists, with `Move::new` and `Move::input_at` (a press
    on the first step, its held actions on each later one). The search
    reuses it, one seat's input given as `TickInput::one`, and makes no
    second move type.
  - `reach<S>(start: &S, moves: &[Move], goal: impl Fn(&S) -> bool,
    limits: Limits) -> Result<Reach, HashError>`, for `S: TickSim +
    Clone + Eq + Serialize`:
    - breadth first over sequences of moves;
    - states deduped by `state_hash` and `Eq`, as `solve`;
    - the goal checked after every single step inside a move, so the
      line ends on the first step that reaches it;
    - `Limits::depth` counted in moves, plus `Limits::steps` (new
      field, additive; `with_steps`) on the total steps.
  - `Reach::Reached { record: TickRecord, steps: u64, states: u32 }`,
    `Exhausted { states }` and `LimitReached { states }`. The record is
    a `TickRecord` (`Made` from the caller, the start's seed) that
    `replay::ticks` runs.
  - The same rules as `search.rs`'s module docs: luck is part of the
    state, and `Exhausted` proves nothing beyond the moves given.
- **The op:** `contract::solve::ticks(start, moves, input, made)` beside
  3476's `turns`. `SolveInput` gains `moves: Vec<MoveInput>` (an
  action name, `held` or `pressed`, and seconds; the game's action names
  through its `ActionSet`). A tick game's `GameTools::solve` calls it.
  The default moves are each action pressed once, then each held for a
  quarter second, plus a quarter second of no input.
- Snake's tools wire `solve`: `cargo shuyi solve --goal /score=3` answers
  the fewest steps to eat three.
- **Either order with 2776:** if 2776 is done, the maze chase's tools
  wire `solve` and its tests prove the first pellet can be reached; if
  not, nothing to do (2776's Out sends any engine API it lacks to a
  ticket, and this is it: add a line to its completion notes when it
  lands).
- **Either order with 2572:** if 2572 is done, `maze-chase.ron` gains
  3476's `Solves` check with a goal on the pellets eaten; if not,
  2572 adds it when it lands.
- `skills/shuyi-stage-field` or the arcade skill (2787), and
  `docs/contract.md`.

**Out (do not do):**
- Bots and `playtest` for tick games: 2164.
- The soak of tick sims: 2549 (parked).
- Search over analog input (1121, parked).

**Estimated size:** about 900 lines (code 380, tests 380, docs 140).

## Implementation steps

1. Read `search.rs`, `tick.rs` (`TickRecord::push`, `replay`) and
   `contract/replay.rs` (`ticks`).
2. Write `search/ticks.rs` and its tests over a fixture `TickSim` (a dot
   on a line with a wall and a door that opens after a held button).
3. Add `Limits::steps`.
4. Add `MoveInput` and `contract::solve::ticks`; wire snake.

## Acceptance criteria

- [ ] On the fixture, the door's goal is reached with the least total
      steps, and the record replays through `replay::ticks` to a state
      the goal accepts.
- [ ] A goal behind a wall no move passes answers `Exhausted`.
- [ ] `cargo shuyi solve --goal /score=1` on snake answers a record
      `cargo shuyi replay` runs with no difference.
- [ ] The search's answer is the same on every target (a golden row in
      the core's table, checked on wasm32 by CI's `determinism` job).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit and property: `reach` on the fixture; any line found replays to
  the goal.
- Integration: snake through the op.

## Completion notes
