---
id: "3738"
title: "Invariants over a game's real rules: shuyi-core's search returns the shortest command line that breaks a state invariant, or that it holds within a bound, and a game names its invariants for it"
type: feature
milestone: "Engine: studio"
tier: 2
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3738 — Invariants over a game's real rules

## Context

Nick, in ticket 2925's session (`docs/decisions.md`, 2026-12-03):
Lauren Tan's formal verification. The report
(`docs/research/2925-skills-as-glue.md` §5) reads it in pstack
(`cursor/plugins` `ee0b0d82`, MIT). It checks the promise whose break
costs most and which tests seldom reach. It picks the tool by the
question, sees each property fail on a broken copy, and replays a
counterexample against the real code. Her checks run on a hand-written
model in a second language, which drifts from the code.

Shuyi's rules are pure and deterministic (ADR-0002), and
`crates/core/src/search.rs` already searches a `TurnRules` game
breadth-first, with `state_hash` dedup and `Limits`. Its result,
`Solve`, is `Solved`, `Exhausted` or `LimitReached`, never a pass on a
limit, and `SolveError::Refused` already reports a listed command the
game refused. Its goal is a predicate over an `Outcome` only. A
predicate over a **state** turns the same search into a checker of the
real rules: "the hero never stands in a wall", "hit points never pass
the maximum". A counterexample is then a command line that replays in
the game itself, so it can't drift.

## Nick input

None.

## Scope

**In:**
- **In `shuyi-core`'s `search`, beside `solve` and `solve_keyed`:**
  `check_invariant(start, invariant, limits)` and a keyed form.
  - `invariant` is `Fn(&R) -> bool` over states. A transition form,
    `Fn(&R, &R::Command, &R) -> bool`, covers before and after.
  - The keyed form's invariant takes `&R::Key`, not `&R`: a keyed
    search keeps only the first state of each key, so an invariant
    reading a field the key leaves out (a turn counter) could miss
    a break. The type makes that impossible; an invariant that needs
    such a field uses the plain form.
  - The invariant runs on every state's key as the state is made,
    before the duplicate check, so a key that compares equal to an
    earlier one but is a different value (a custom `Eq` grouping all
    hit points at or below zero) is still checked. A test covers that
    case.
  - It returns a new closed enum: `Holds { states }` (every state within
    the limits checked), `Broken { commands, states }` (the shortest
    line from the start to a state that breaks it), or
    `LimitReached { states }`, which is never a pass.
  - Errors are `SolveError`. It is `no_std`, like the module.
  - The new enum follows ADR-0039: it is exhaustive and listed in
    `tools/exhaustive.ron` as `closed`, as `Solve` is.
- **A bound for deeper runs:** `Limits::scaled(n)` in the `no_std`
  search, and `SHUYI_SEARCH_SCALE`, a whole number (default 1) that
  the std side reads and passes to it: a game's `Invariant` runner and
  the validator. This ticket owns reading the variable, and a test
  that a set value reaches the search. Whoever runs deeper sets it
  (Shuyi Crew's loop, crew#3742, may); nothing here waits on it.
- **A game's invariant, by name:** the game's rules crate exports
  `pub fn invariant_<name>(state: &State) -> bool`, and the std side
  runs the search on it by name. Shuyi Crew's acceptance checks and
  validator (crew#3710, crew#3714) may call it, with
  `SHUYI_SEARCH_SCALE=10` for a milestone; nothing here waits on them.
- A Learn page section on checking an invariant, and a line in the
  shipped skill pack.

**Out (do not do):**
- A second-language model (TLA+, Lean) or Kani: the report's §5 table.
- A `TickSim` game's invariant over generated inputs: a later ticket if
  a game needs it.
- Search bots, minimax and Monte Carlo search: 2113, which extends the
  same module. Keep one entry point per job.
- The studio's own protocols: crew#3739.

**Estimated size:** about 850 lines (code 400, tests 400, docs 50).

## Implementation steps

1. `check_invariant` and its keyed form, on `Solver`'s machinery; the
   result enum.
2. The scale variable.
3. Tests on a fixture `TurnRules` game with a planted wall bug, and
   without it.
4. The run by name.
5. Docs: the Learn page, the skill pack line.

## Acceptance criteria

- [ ] On the fixture game with the planted bug, `check_invariant`
      returns `Broken` with a shortest line of the expected length, and
      replaying the line reaches a state that breaks the invariant.
- [ ] Without the bug it returns `Holds` with its state count; with a
      limit too small, `LimitReached`, never `Holds`.
- [ ] Each new test is seen failing first: the completion notes name
      the planted break and its failing output.
- [ ] It builds `no_std` and passes on wasm32.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the three outcomes, the transition form, a refused command.
- Property: for random small grids, `Broken`'s line replays to a
  breaking state, and no shorter line breaks it (checked by a plain
  enumeration).

## Completion notes
