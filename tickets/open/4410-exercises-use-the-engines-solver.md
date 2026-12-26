---
id: "4410"
title: "The book's exercises search levels with the engine's solver, and `TurnRules::outcome` says it is asked at every check"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4410 — The exercises use the engine's solver, and `outcome` says what it costs

## Context

From the audit of 2026-12-22. Two small things about the box pusher, the
turn game a reader or an agent copies.

**A second solver.** `site/exercises/solve.rs` (66 lines) is a breadth-first
search over `TurnRules` with its own answer enum, visited set, parent links,
limit and path. `shuyi_core::solve` and `solve_keyed` do all of that and
answer the same three ways (`Solved`, `Exhausted`, `LimitReached`), also
with a shortest line. The copy drops a command the rules list and then
refuses (`solve.rs:44`), where the engine answers `SolveError::Refused`, a
bug in the rules. Its three callers (`04-push.rs:28`, `06-levels.rs:41`,
`09-test.rs:29`) repeat one key closure. Step 9's page teaches
`solve_keyed`, while its own exercise is checked by the copy.

**A win test that scans the map.** The puzzle's `outcome` is `self.boxes ==
self.targets()` (`site/tutorial/09-test/crates/game/src/rules.rs:191-193`),
and `targets()` walks every tile into a new `BTreeSet`. `check` asks
`outcome` first, `legal_commands` asks `check` four times, `apply` once,
and the solver asks once for each new state (`crates/core/src/search.rs:561-606`):
4 + b + up to b scans for each state it expands, b being the steps it
allows. On level 5 (63 tiles) with b = 3 that is up to 630 tile reads and
10 sets. Counted, not timed: no one knows how much of a solve it is.
Nothing in `TurnRules::outcome`'s doc (`crates/core/src/turn.rs:114`, "How
the game ended, once it has.") says it is asked that often. The grid
template and Hello, Grid keep their outcome in a field and don't have this.

The set comparison is also what the chapter teaches (`04-push.md:107-108`,
and the quiz at line 184), and it reads as plain English. So it changes
only if the time says so.

## Nick input

None.

## Scope

**In:**
- `site/exercises/solve.rs` goes; its three callers use the engine's
  solver.
- `TurnRules::outcome`'s doc says when it is asked and how to keep it cheap.
- The box pusher's `outcome`, only if step 1's measure passes its bar.

**Out (do not do):**
- The solver's hashing and its clone of the parent (2196 does it).
- The boxes' numbers in the board's scene (`Who::Box(n)` is a place in the
  sorted set, not an identity): nothing reads them.
- What an exercise asks, or its messages.

## Implementation steps

1. **Measure first.** On step 10, time
   `every_level_is_proved_winnable_and_its_line_wins_it` (median of 10, a
   dev build) with today's `outcome` and with
   `self.boxes.iter().all(|&at| self.tiles.get(at) == Some(&TARGET)).then_some(Won)`.
   If the second saves less than 30 % **or** less than 100 ms, leave the
   rules and the chapter as they are, put both numbers in the notes, and
   skip step 4.
2. The exercises. Steps 4 and 6 call `solve(&puzzle, |_| true,
   Limits::DEFAULT.with_states(LIMIT))`: their `Puzzle` is `Clone + Eq +
   Serialize` and counts no turn, so whole states are the same positions.
   Step 9 calls `solve_keyed`, since its `Puzzle` counts turns and has its
   `SearchKey`. `LIMIT` (200,000, which the messages print) moves to each
   file that names it. Map `Solved`, `Exhausted` and `LimitReached` to
   today's sentences, and an `Err` to one of its own.
   `solve` hashes the tiles with every state, so time step 6's check at the
   limit in a release web build, before and after. If it is more than
   twice as slow, keep the old search for steps 4 and 6 and say so.
3. `TurnRules::outcome`'s doc: a sentence saying that `check` usually asks
   it first, so a solver or a bot asks it several times for each state:
   answer from the pieces or a stored field, never by building a
   collection. Say the same in the `shuyi-perf` skill if its list of slow
   spots has a place for it.
4. If step 1 passed: change `outcome` in step 04, carry it through steps 05
   to 10 (`cargo xtask tutorial-steps --record`, then `--check`), and
   rewrite `04-push.md:107-108` and the quiz line. The text says why
   looking at the boxes is enough: `Puzzle::new` asks for as many targets
   as boxes, and a push never changes either.
5. ADR-0117's line 73 names the shared search helper: a short amendment.

## Acceptance criteria

- [ ] `site/exercises/solve.rs` is gone and `cargo xtask exercises` passes
      with the same numbers in its tests (9 moves, 2 moves, can't be won).
- [ ] **Guard:** none is needed for the solver, whose copy is deleted; a
      rule that refuses a listed command now fails an exercise with the
      engine's `Refused` text (a test of the mapping).
- [ ] `TurnRules::outcome`'s doc says how often it is asked.
- [ ] The notes give step 1's two times and what was decided.
- [ ] If the rules changed: a test asserts that both forms agree on every
      state reachable in the five levels, and no picture changed.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- The exercises' own tests, unchanged; the mapping of an `Err`.
- With step 4: the agreement test above, in step 04's tests.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
