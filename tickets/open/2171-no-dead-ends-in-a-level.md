---
id: "2171"
title: "No dead ends: shuyi-core's search proves that from every state a level can reach, the goal can still be reached, or returns the shortest line into a proven dead end"
type: feature
milestone: After MVP
tier: 2
model: opus-5.5 / gpt-6.1-sol
effort: high
status: in-progress
blocked_by: []
nick_input: none
completed:
---

# 2171 — No dead ends in a level

## Context

Nick asked (2026-12-03) whether formal verification earns its cost in
game development. Five research agents read the papers and industry
reports. Their answer: for pure, sequential code, proofs cost 3 to 23
lines of proof per line of code and find a few percent more bugs than
property tests and fuzzing do. There are two exceptions. One is the order
of events in concurrent protocols (ticket crew#3739). The other is the
**dead end**: a reachable state from which the goal can no longer be
reached. A softlock, an unwinnable level the game doesn't announce, a
box pushed into a corner.

No random method can show that a dead end is absent. Random play, a
fuzzer and a playtester all follow the lines they happen to draw, and
the property is "for every state reached, some line still wins". Only
a search of every reachable state can prove it. In the research, CTL
model checking of a Super Metroid segment found softlocks that are hard
to see by eye (Mawhorter and Smith, FDG 2021). CBMC proved a toy
adventure game free of dead ends in seconds, reusing the game's own step
function. Developers in the Steam patch-note study (Truelove et al.,
ICSE 2021) call testing every sequence of actions in every context
"combinatorially impossible". Bugs are also costly to find: in one
observed study, locating and understanding a bug took 178 of 188
debugging minutes, so a shortest line into the dead end is worth having.

`crates/core/src/search.rs` (ADR-0175) already searches a `TurnRules`
game breadth first, with `state_hash` dedup, a `SearchKey` and `Limits`.
It proves a level **can** be won from the start: `solve` stops at the
first winning line. A level that can be won along one line can still
have a dead end beside it. The box-pusher tutorial
(`site/tutorial/09-test`) and the top-down grid stage's `prove_stage`
check only that the level can be won. This ticket adds the other half:
the level can still be won **wherever the player has got to**.

## Nick input

None.

## Scope

**In:**
- **In `shuyi-core`'s `search`, beside `solve` and `solve_keyed`:**
  `check_no_dead_ends(start, goal, limits)` and
  `check_no_dead_ends_keyed`, both with `goal: Fn(&R::Outcome) -> bool`,
  as `solve` takes.
  - **A dead end** is a reachable state with no outcome (the game has
    not ended) from which no state whose outcome the goal accepts can be
    reached. A state with an outcome is an ending, never a dead end:
    the game has told the player. So `goal = |_| true` asks "can the
    game always still end?" (a softlock check). `goal = won` asks "can
    the level always still be won, unless the game has already said it
    is lost?"
  - **How:** a forward breadth-first pass makes every reachable state,
    as `solve` does but without stopping at the goal. It keeps each
    state's parent and command (for the line) and its children's
    indices. A backward pass then marks every state that can reach an
    accepted ending, or that can reach a state the limits cut, since a
    cut state might win. Every state left unmarked is a **proven** dead
    end, even when the limits cut elsewhere.
  - It returns a new closed enum, `Liveness<C>`:
    - `Live { states }`: every reachable state was made, and none is a
      dead end;
    - `DeadEnd { commands, states, dead, cut }`: the shortest line from
      the start into a **proven** dead end (the first in breadth-first,
      `legal_commands` order, so it is the same every run); `dead`, how
      many dead-end states were proven; and `cut`, how many states the
      limits cut. When `cut` is 0 the line is the shortest into any dead
      end. When it is more, a shorter line may lead into a state that
      reaches only cut states: that state is unproven either way, so it
      is never reported, and the docs say so;
    - `LimitReached { states }`: no dead end proven, but a limit cut
      the search. It is never a pass.
  - Errors are `SolveError`, as for `solve`: `Hash`, and `Refused` with
    its line. It is `no_std`, like the module.
  - `Liveness` follows ADR-0039: it is exhaustive and listed in
    `tools/exhaustive.ron` as `closed`, as `Solve` is.
  - The module's rules apply unchanged and its docs say so: the keyed
    form's key holds everything the rules read; every command is the
    searcher's, so for a game with an opponent `Live` means "some line
    of play still reaches the goal"; luck is part of the state;
    `Live` proves no dead end only among the listed commands.
- A section in the Learn book's testing page
  (`site/content/learn/book/testing.md`), beside the level solver, and
  a line in the shipped skill pack where the solver is.

**Out (do not do):**
- An invariant over states ("the hero never stands in a wall"): 3738,
  which adds `check_invariant` to the same module. The two share no
  type and land in either order.
- The detective pack's own no-dead-ends check (2731): it searches its
  case graph, an abstraction of the story assets, not a `TurnRules`
  game.
- Random legal play with a reload at every step (2527), and search
  bots (2113).
- A `TickSim` game: a tick game's states don't form a small finite
  graph. A later ticket if a game needs it.
- A sliced form stepped a slice at a time, as `Solver` is. A game calls
  this from its `check`, not from a frame.
- An acceptance-line kind for it in `design/accept/` (crew#3710's): wait for
  a game that asks.
- The top-down grid stage's `prove_stage`: its wanderer's luck makes
  every state new (its own docs say so), so it would only ever answer
  `LimitReached`.
- The box-pusher tutorial's chapters. The book is tested step by step,
  and a new tool there is its own change.
- TLA+, Kani or any second-language model.

**Estimated size:** about 900 lines (code 400, tests 400, docs 100).

## Implementation steps

1. In `crates/core/src/search.rs`, a forward pass that keeps every
   state's parent, command and children. Reuse `Solver`'s state store
   and its hashing, and its plain and keyed comparison.
2. The backward pass over the reversed edges, from accepted endings and
   cut states. Then pick the first unmarked state without an outcome,
   in the order states were made, and rebuild its line from the parents.
3. `Liveness<C>`, its `states()`, the two public functions, and the
   re-exports where `Solve` and `solve_keyed` are exported (`shuyi_core`
   and its prelude).
4. Tests in `crates/core/src/search/tests.rs` on a fixture: a tiny box
   pusher with a corner that traps a box, and the same level with the
   corner opened.
5. `tools/exhaustive.ron`, the Learn page section, the skill pack line.

## Acceptance criteria

- [ ] On the fixture with the trapping corner, `check_no_dead_ends`
      with `goal = won` returns `DeadEnd`. Its line is the shortest one
      that pushes the box into the corner. Replaying it on the start
      gives a state with no outcome from which `solve` returns
      `Exhausted`.
- [ ] With the corner opened, it returns `Live` with its state count.
- [ ] A level winnable from the start (`solve` says `Solved`) that has
      a dead end beside the winning line returns `DeadEnd`, which shows
      the new check catches what `solve` cannot.
- [ ] A state with an outcome the goal refuses (a loss) is never
      reported as a dead end. A state with no outcome and no listed
      command is one.
- [ ] With a depth limit that cuts the search, a dead end whose every
      descendant was made is still reported (`DeadEnd`, `cut` above 0).
      With no such dead end, the answer is `LimitReached`, never `Live`.
- [ ] On a fixture where one branch at depth 1 reaches only cut states
      and a proven dead end lies at depth 2, the answer is `DeadEnd`
      with the depth-2 line and `cut` above 0: the depth-1 state, which
      may be a dead end too, is not reported.
- [ ] The keyed form gives the same answer as the plain one on a
      fixture whose key leaves out its turn.
- [ ] Each new test is seen failing first: the completion notes name
      the planted break and its failing output.
- [ ] It builds `no_std` and passes on wasm32.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the three outcomes, a dead start (empty line), a start that is
  already an accepted ending (`Live`), a refused command (`Refused`
  with its line), and the same answer twice from the same start.
- Property: on random small grids with boxes and walls,
  `check_no_dead_ends` agrees with a brute-force oracle that runs
  `solve` from every reachable state. `DeadEnd`'s line replays to a
  state from which `solve` returns `Exhausted`. With no limit cutting
  the search (`cut` is 0), no shorter line reaches a dead end; with a
  cut, no shorter line reaches a proven one.

## Progress

- Steps 1–4: `Store` pulled out of `Solver`, `Graph` (forward and
  backward pass), `Liveness`, the two functions and their re-exports;
  tests in `search/tests/dead_ends.rs`, 14 new, each seen failing under a
  planted break. Next: step 5 (book section, skill line), then gates.

## Completion notes
