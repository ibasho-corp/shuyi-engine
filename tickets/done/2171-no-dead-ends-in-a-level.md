---
id: "2171"
title: "No dead ends: shuyi-core's search proves that from every state a level can reach, the goal can still be reached, or returns the shortest line into a proven dead end"
type: feature
milestone: After MVP
tier: 2
model: opus-5.5 / gpt-6.1-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-12-12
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

- [x] On the fixture with the trapping corner, `check_no_dead_ends`
      with `goal = won` returns `DeadEnd`. Its line is the shortest one
      that pushes the box into the corner. Replaying it on the start
      gives a state with no outcome from which `solve` returns
      `Exhausted`.
- [x] With the corner opened, it returns `Live` with its state count
      (opened by a second goal in it: see the deviations).
- [x] A level winnable from the start (`solve` says `Solved`) that has
      a dead end beside the winning line returns `DeadEnd`, which shows
      the new check catches what `solve` cannot.
- [x] A state with an outcome the goal refuses (a loss) is never
      reported as a dead end. A state with no outcome and no listed
      command is one.
- [x] With a depth limit that cuts the search, a dead end whose every
      descendant was made is still reported (`DeadEnd`, `cut` above 0).
      With no such dead end, the answer is `LimitReached`, never `Live`.
- [x] On a fixture where one branch at depth 1 reaches only cut states
      and a proven dead end lies at depth 2, the answer is `DeadEnd`
      with the depth-2 line and `cut` above 0: the depth-1 state, which
      may be a dead end too, is not reported.
- [x] The keyed form gives the same answer as the plain one on a
      fixture whose key leaves out its turn.
- [x] Each new test is seen failing first: the completion notes name
      the planted break and its failing output.
- [x] It builds `no_std` and passes on wasm32.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] All gates in the `run-gates` skill pass.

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

## Completion notes

**What was done.** `shuyi_core::search` gains `check_no_dead_ends` and
`check_no_dead_ends_keyed` (re-exported at the root and in the prelude)
and the closed enum `Liveness<C>` (`Live`, `DeadEnd { commands, states,
dead, cut }`, `LimitReached`) with `states()`. A forward pass makes every
reachable state breadth first and keeps, for each, its line and the
states with a command into it; a backward pass marks every state that
reaches an accepted ending or a cut state; each unmarked state with no
outcome is a proven dead end, and the first made is reported. The
solver's state store (hashing, the plain and keyed comparison, the
lines) moved out of `Solver` into a private `Store` both searches use;
`Solver`'s answers are unchanged, and its tests pass as they were. The
module docs have a *Dead ends* section with the rules. `Liveness` is
listed `closed` in `tools/exhaustive.ron`, with its reason. The book's
testing page has a section *Proving a level has no dead end*, its code in
two tested snippets (`site/snippets/src/testing.rs`), and the
`shuyi-test` skill a paragraph after the level solver's.

**Tests** (`crates/core/src/search/tests/dead_ends.rs`): a box pusher
fixture (`TRAP`, a room whose lower row's left corner traps the box,
won by Down, Right, Right; `OPENED`, the same with a goal in the corner),
a game on a graph given as data (`Net`) for the limits, and the solver
tests' counter. Every unit test checks the plain answer against the
keyed one, both with every state given one hash, and a second run from
the same start. The property test checks random walled rooms up to 4 × 3
inside, with one or two boxes and a random depth limit, against an
oracle that runs `solve` from every reachable state: the answer's kind,
its state, dead and cut counts, that the line replays into a proven dead
end from which `solve` is `Exhausted`, and that no shorter line reaches
a proven one (with no cut, the proven ones are every dead end). The
expected counts in the unit tests were worked out by hand from the
fixtures (the trap's 7 + 7 + 7 + 1 = 22 states, 7 dead; the opened
room's 16), before the code ran.

**Each new test seen failing first**, under eight planted breaks in
`search.rs`, each restored after (`cargo test -p shuyi-core --lib
search::tests::dead_ends`):

1. Cut states not counted as live (`matches!(mark, Mark::Accepted)`):
   6 failed: `a_cut_with_no_dead_end_proven_is_never_live`,
   `a_dead_end_whose_every_descendant_was_made_is_proven_past_a_cut`,
   `a_child_the_state_limit_keeps_out_cuts_its_parent_and_the_rest_go_on`,
   `a_state_that_reaches_only_cut_states_is_never_reported`,
   `a_keyed_check_of_a_state_that_counts_its_turns_answers_as_a_plain_one`,
   `a_check_agrees_with_solving_from_every_state`.
2. A refused ending counted dead (`mark != Accepted && mark != Cut`):
   3 failed: `a_dead_start_is_reported_with_an_empty_line`,
   `a_cut_with_no_dead_end_proven_is_never_live`,
   `an_ending_the_goal_refuses_is_never_a_dead_end_and_a_state_with_no_command_is_one`.
3. The last dead end reported, not the first (`dead.next_back()`):
   4 failed: `a_state_that_reaches_only_cut_states_is_never_reported`,
   `a_dead_start_is_reported_with_an_empty_line`,
   `a_corner_that_traps_the_box_is_a_dead_end_beside_the_winning_line`,
   `a_check_agrees_with_solving_from_every_state`.
4. No edge kept into a state seen before: 5 failed:
   `a_cut_with_no_dead_end_proven_is_never_live`,
   `a_goal_in_the_corner_leaves_no_dead_end`,
   `a_corner_that_traps_the_box_is_a_dead_end_beside_the_winning_line`,
   `a_keyed_check_of_a_state_that_counts_its_turns_answers_as_a_plain_one`,
   `a_check_agrees_with_solving_from_every_state`.
5. A hash error read as a full store: 1 failed:
   `a_state_that_fails_to_serialize_is_a_hash_error`.
6. A refused command skipped (`continue`): 1 failed:
   `a_listed_command_the_game_refuses_is_an_error_with_its_line`.
7. `Liveness::states` gives 0 for `DeadEnd`: 1 failed:
   `every_liveness_counts_its_states`.
8. A check of one state never `Live` (`cut > 0 || states == 1`): 3
   failed: `a_start_already_won_is_live`,
   `an_ending_the_goal_refuses_is_never_a_dead_end_and_a_state_with_no_command_is_one`,
   `a_check_agrees_with_solving_from_every_state`.

Each failing line read `test search::tests::dead_ends::<name> ...
FAILED`, and the run `test result: FAILED. <n> passed; <m> failed`. The
property test's shrunk counterexamples from those runs are kept in
`crates/core/proptest-regressions/search/tests/dead_ends.txt`, as the
repository keeps the others.

**Deviations:**
- "The same level with the corner opened" is the level with a second
  goal in its corner (`OPENED`), won when every box is on a goal. In a
  box pusher every walled end is a corner, so opening one only moves the
  trap; a goal there makes the corner a win instead.
- The state limit, which the ticket left open: when a new state would
  pass it, the check makes no new state, marks the state being expanded
  cut, and goes on expanding the states already kept (the solver stops at
  once). So a dead end every child of which was kept is still proven,
  within the same memory bound. Tested by
  `a_child_the_state_limit_keeps_out_cuts_its_parent_and_the_rest_go_on`.
- The keyed criterion: the keyed check of `TRAP` with a turn counter
  gives the plain check's answer on `TRAP` without one (a plain check of
  the counting state never repeats a state, and answers `LimitReached`;
  the test shows that too).
- The tests are in `search/tests/dead_ends.rs`, a child module of
  `search/tests.rs`, to keep each file short.
- The book's snippets use the garden, the chapter's game: its player can
  always walk on and its turn and luck change every step, so it answers
  `LimitReached`, and the section says why and which games the check
  proves. The box pusher's chapters are this ticket's **Out**.
- No ADR: the solver it sits beside (2112) has none of its own, and the
  one rule this adds (a cut state might win, so it marks its ancestors
  live) is in the module's docs.
- Passes on wasm32: the search tests ran under wasmtime on
  `wasm32-wasip1` locally, as CI's `determinism` job runs them.

Size: about 1,300 counted lines against the 900 estimated; it would
split cleanly with the property test and its oracle in a second PR. It
stays one PR: under 1,500, and the oracle is the acceptance's proof.

Follow-ups: none
Breaking: none. Additive: `Liveness`, `check_no_dead_ends`,
`check_no_dead_ends_keyed` in `shuyi-core`, at the root and in the
prelude. `gh search code --repo ibasho-corp/visions-of-shuyi` for
`Liveness` and `check_no_dead_ends` finds nothing, so no name collides
with the game's.
Behaviour: none: `Solver`, `solve` and `solve_keyed` give the answers
they gave (their tests unchanged).
Book: updated, `site/content/learn/book/testing.md`, *Proving a level has
no dead end*.
Skills: updated, `skills/shuyi-test/SKILL.md`.
Nick input: none.
Coordinated: 2117 (both add names to `crates/core/src/lib.rs`'s re-exports and prelude and a reason block to `tools/exhaustive.ron`'s shuyi_core `closed` list; additive on both sides, whoever lands second merges main and keeps both, sorted)
Coordinated: 2141 (PR #900 adds `pub mod sequence`, a re-export and a prelude name to `crates/core/src/lib.rs`; whoever lands second keeps both)
Coordinated: 3475 (both edit `skills/shuyi-test/SKILL.md`; this ticket's paragraph ends *Proving a level winnable*; whoever lands second keeps both)
Coordinated: 2107 (both add to `tools/exhaustive.ron`, 2107 in a new shuyi_ecs block; no clash expected)
Coordinated: 2334 (both add a block to `tools/exhaustive.ron`, 2334 under another crate's lists; no clash expected)
Coordinated: 1140 (both add to `tools/exhaustive.ron`, 1140 under shuyi_net; no clash expected)
Coordinated: 2643 (both add to `tools/exhaustive.ron`, 2643 under shuyi_net; no clash expected)
Coordinated: 3773 (both edit `skills/shuyi-test/SKILL.md`, in different sections; whoever lands second keeps both)
Coordinated: 3296 (both edit `site/snippets/`; this ticket only `src/testing.rs`; whoever lands second keeps both)
Coordinated: 3774 (both edit `site/content/learn/book/testing.md`; this ticket adds one section after *Proving a level winnable*; whoever lands second keeps both)
Coordinated: 2177 (both edit `crates/core/src/lib.rs`, 2177 a `pub mod quest` line; whoever lands second keeps both)
Coordinated: 2178 (may add to `tools/exhaustive.ron` under shuyi_assets; no clash expected)
