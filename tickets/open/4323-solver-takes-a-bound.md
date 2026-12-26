---
id: "4323"
title: "The level solver takes a bound on the moves left, so a puzzle's far win is found in fewer states and a lost position is dropped"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["3476"]
nick_input: none
completed:
---

# 4323 — The level solver takes a bound on the moves left

## Context

From the audit of 2026-12-22. `shuyi_core::search::Solver`
(`crates/core/src/search.rs:426-607`) is a plain breadth-first search:
its queue is a `VecDeque<u32>` taken in the order the states were made.
It can't learn that a state is far from the goal, or that it can never
reach it (a box pushed into a corner). So a puzzle bigger than the
book's runs into `Limits::DEFAULT`, 100,000 states, and `check` can only
warn. ADR-0175 records a small level that took 165,280 states before it
had a key.

A* is the usual cure: the game gives a lower bound on the commands still
needed, and the search takes the states in the order of line so far plus
bound. `shuyi_core::path::search` (`crates/core/src/path/find.rs`) does
it for tiles. No open ticket gives the solver a bound (`tickets/open`
searched for heuristic, bound, admissible and best-first).

How much it saves is not known. Counted by hand for one case: on an open
30 x 30 room whose state keeps its turn, a goal 58 steps away takes about
900 x 58 / 4 = 13,000 (place, depth) pairs breadth first, and at most 900
places lie on shortest lines, so about 14 times fewer. No box puzzle was
counted. Step 1 is the cheap trial that keeps or kills this ticket.

3476 comes first: it adds the goal on a state (`solve_where`,
`Solver::new_where`) and the `solve` operation, whose callers get the
bound here.

## Nick input

None.

## Scope

**In:**
- **`solve_toward(start, goal, left, limits)`** and `Solver::toward`,
  with keyed forms, beside `solve`. `left: Fn(&R) -> Option<u32>` is a
  lower bound on the commands still needed from a state, `None` when the
  goal can't be reached from it. Such a state is not kept.
- **The rules, in the module docs:**
  - States are taken in the order (depth + bound, bound, index), whole
    numbers only, from a structure whose order is fixed (buckets, or a
    `BTreeMap` of queues), so the answer is the same on every target.
  - **The goal is accepted when a state is taken**, not when it is made:
    the first goal made may not be on a shortest line.
  - **A shorter way to a state replaces the longer one.** When a kept
    state not yet expanded is made again at a smaller depth, its state,
    depth, parent and command are replaced and it is queued again; a
    stale queue entry is skipped. Today's `Store::keep` never lowers a
    depth.
  - Among equally short lines the one found may differ from `solve`'s.
- **A wrong bound is an error where it can be seen**, a new
  `SolveError::Bound { line }` (the enum is `#[non_exhaustive]`): on any
  edge, those into a state seen before too, a child's bound more than one
  below its parent's; or a goal state whose bound isn't `Some(0)`. The
  docs say what stays unseen: a `None` for a state that could still win
  and is never reached another way.
- `solve`, `solve_keyed` and their answers stay as they are.
- **The contract:** 3476's `contract::solve::turns` gets a sibling, or an
  optional argument, that takes the bound. The book's box pusher uses
  it: each box's walk to its nearest target (a `flow_field` from the
  targets), summed, and `None` for a box off target in a corner.
- An ADR (the `write-adr` skill), a line in `skills/shuyi-test` (*Proving
  a level winnable*) and in the book's testing chapter.

**Out (do not do):**
- `check_no_dead_ends`: it must make every state.
- How states are hashed, kept and freed: 2196. Refused states: 2182.
- The grid template, whose walled-off goal is 4516's.
- A bound the engine guesses for a game.

**Estimated size:** about 900 lines (code 300, tests 400, docs 200).

## Implementation steps

1. **The trial, before any API.** In a scratch test, write the search
   above over the book's `Puzzle` with the bound above. Count the states
   for levels 1 to 5 (`site/tutorial/10-ship/crates/game/files/levels/`),
   for two harder levels drawn for the trial, and for the open 30 x 30
   room, with `solve_keyed` and with the bound. **Stop when** the harder
   levels need more than a third of the states: write the table in the
   completion notes and close the ticket as not worth its API.
2. Read 3476's `solve_where` and the `Store` as it is then. Write the
   queue, the lowered depth and the checks.
3. The keyed forms and `SolveError::Bound`.
4. The contract's caller and the box pusher.
5. The ADR and the docs.

## Acceptance criteria

- [ ] The completion notes have step 1's table.
- [ ] Property: on random small grids and box puzzles, `solve_toward`
      with a right bound gives the verdict and the line length `solve`
      gives, plain and keyed, and its line replays to the goal.
- [ ] A bound of 0 for every state gives `solve`'s verdict and length.
- [ ] A test where a state is first made by a longer line gets the
      shorter line; it fails when the replacement is taken out.
- [ ] A bound that drops by two on an edge, and one that isn't 0 on the
      goal, are `SolveError::Bound` with a line that replays.
- [ ] **The check that keeps the gain:** a test pins the states made on
      one of step 1's harder levels, at most a third of `solve_keyed`'s.
- [ ] Slices of 1, 7 and `u32::MAX` states give one answer.
- [ ] It builds `no_std` and passes on wasm32.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the errors, a start that is the goal, a start whose bound is
  `None` (`Exhausted`, no state expanded), both limits.
- Property: the comparison with `solve`; the slices.
- Integration: the box pusher's levels through the contract.

## Completion notes

*(Filled in by the session that completes the ticket.)*
