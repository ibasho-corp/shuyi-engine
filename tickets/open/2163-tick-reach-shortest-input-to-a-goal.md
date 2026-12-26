---
id: "2163"
title: "Reach in a tick game: a search for the input that brings a TickSim to a goal in the fewest steps, in shuyi-core and through `shuyi solve`"
type: feature
milestone: "Engine: real time"
tier: 2
model: opus-5.6 / gpt-6.2-sol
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
`crates/core/src/tick.rs:275`, 2137; snake, the maze chase 2776, the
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
  (`examples/snake/src/rules.rs:128`).

Three things differ from the turn solver (read from the code, not run):
- **Moves have different lengths.** A press lasts 1 step, a quarter
  second held 15. Breadth first by moves would answer one hold of 15
  steps where three presses, 3 steps, reach the same goal.
- **A sim may count its steps.** `Snake` keeps `step: u64`, so two of its
  running states at different steps are never equal, and the search
  never runs out of states. `search.rs` has `SearchKey` for this, but its
  supertrait is `TurnRules`, which a `TickSim` isn't.
- **What is down is part of the search, not of the sim.** What a move
  lets go of is the next step's `released` (`Move`'s docs,
  `SeatInput::releasing`). Two equal states, one reached with a key down,
  give different next inputs. A sim that reacts to releases (a jump cut
  short, a charged shot) would be searched under inputs no player gives.
  Only the private `Hands` in `bots/tick.rs`, behind the `bots` feature,
  tracks this today.

Amended 2026-12-22 (audit): the search is ordered by steps, compares a key
the game may give, and tracks the keys that are down, so a held action is
pressed once.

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
    second move type. Each step's input goes through `Hands`, which moves
    from `bots/tick.rs` to `tick.rs` as `pub(crate)`, outside the `bots`
    feature; the pilots use it from there.
  - `reach<S>(start: &S, record: TickRecord, moves: &[Move], goal: impl
    Fn(&S) -> bool, limits: Limits) -> Result<TickReach, HashError>`, for
    `S: TickSim + Clone + Eq + Serialize`. `record` is the start's empty
    record (`TickRecord::new(made, seed)`):
    - a search node is the sim's state and the actions down after its
      last step, sorted. The start has none down;
    - the frontier is ordered by total steps, then by the order made, so
      the line found has the fewest steps of any line of the moves;
    - a node counts as seen when it is taken from the frontier, not when
      it is made: a later line may reach it in fewer steps;
    - nodes are the same by `state_hash` and `Eq`, as in `solve`;
    - the goal is checked after every single step inside a move. A state
      that meets it ends its move there and joins the frontier at its own
      step count, and is the answer when it is taken;
    - `Limits::steps` (new field, additive; `with_steps`) bounds the
      line's steps, and `Limits::states` the nodes kept, waiting ones
      included. `Limits::depth` counts commands and isn't read here.
  - `reach_keyed`, the same with `key: impl Fn(&S) -> K`, `K: Serialize +
    Eq`, compared in place of the whole state. Its docs say what
    `SearchKey`'s do: the key holds everything the rules read, and leaves
    out a step counter. What is down is always compared too.
  - `TickReach::Reached { record: TickRecord, steps: u64, states: u32 }`,
    `Exhausted { states }` and `LimitReached { states }` (the name
    `Reach` is `shuyi_core::path`'s). The record, which `replay::ticks`
    runs, holds each step's input with its releases.
  - The same rules as `search.rs`'s module docs: luck is part of the
    state, and `Exhausted` proves nothing beyond the moves given.
- **Either order with 4324** (a held action is pressed once): if 4324 is
  done, the first step of each move is given through `SeatInput::after`
  with the last step's input, so a line never presses an action already
  down without its release, and a node keeps that last input (its presses
  and holds) in place of the actions down, since `after` treats a tap and
  a hold apart; if not, give moves as `Hands` in
  `crates/core/src/bots/tick.rs` does, and move onto `after` when 4324
  lands.
- **The op:** `contract::solve::ticks(start, record, moves, key, input)`
  beside 3476's `turns`. `SolveInput` gains `moves: Vec<MoveInput>` (an
  action name, `held` or `pressed`, and seconds; the game's action names
  through its `ActionSet`). A tick game's `GameTools::solve` calls it.
  The default moves are each action pressed once, then each held for a
  quarter second, plus a quarter second of no input.
- Snake's tools wire `solve` with a key that is the whole state but
  `step`: the mover's timer, the luck and the queued turns stay in it.
  `cargo shuyi solve --goal /score=1` answers the fewest steps to eat
  one.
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

**Estimated size:** about 1,150 lines (code 470, tests 510, docs 170).

**Split:** past 1,000 lines, split off the op and snake's wiring (step 5)
into a new ticket; the search in `shuyi-core` stays here.

## Implementation steps

1. Read `search.rs`, `tick.rs` (`TickRecord::push`, `replay`) and
   `contract/replay.rs` (`ticks`).
2. Move `Hands` to `tick.rs`; the pilots' tests pass unchanged.
3. Add `Limits::steps`.
4. Write `search/ticks.rs` and its tests over a fixture `TickSim`: a dot
   on a line that moves a tile a press or a tile every 5 steps held, with
   a wall, a door that opens when a button is let go, and an optional
   step counter.
5. Add `MoveInput` and `contract::solve::ticks`; wire snake.

## Acceptance criteria

- [ ] On the fixture, a goal three tiles away, reachable by one hold of 15
      steps or by several presses, is answered with the presses: the
      fewest steps, checked against a brute-force search.
- [ ] A goal behind the door that opens on `is_released` is reached, and
      the record replays through `replay::ticks` to a state the goal
      accepts.
- [ ] A state reached both with and without a key down keeps both: the
      line that needs the release is still found.
- [ ] With 4324 done, a line that repeats a held move presses it once.
- [ ] A goal behind a wall no move passes answers `Exhausted`. With the
      step counter on, `reach_keyed` with a key without it answers
      `Exhausted`, and `reach` answers `LimitReached`.
- [ ] On the fixture without the counter, `reach` and `reach_keyed` give
      the same steps for every goal.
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
