---
id: "3738"
title: "Invariants over a game's real rules: shuyi-core's search returns the shortest command line that breaks the invariants a game's soak already states, or that they hold within a bound, and shuyi soak runs it"
type: feature
milestone: "Engine: studio"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["2527"]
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
game refused. `check_no_dead_ends` (2171, done) makes every reachable
state without stopping at a goal, over the same private `Store`. Both ask
only about an `Outcome`. A question about each **state** turns the search
into a checker of the real rules: "the hero never stands in a wall", "hit
points never pass the maximum". A counterexample is then a command line
that replays in the game itself, so it can't drift.

2527 gives a game one place to state such rules, `fn(&R) -> Vec<String>`
(what is wrong with a state, empty when nothing is), with
`Stage::invariants` in Hello, Grid and the grid template, and the `soak`
operation that checks them on random play. This ticket checks the same
function on every state the search reaches. So a game writes "never in a
wall" once.

A keyed search also rests on a promise nothing checks today: two states
with equal keys must have the same legal commands, children and outcome
(`crates/core/src/search.rs:52-60`; ADR-0175's Consequences say "nothing
checks it"). This ticket checks it too.

Amended 2026-12-22 (audit): it reads 2527's invariants and runs through
`soak`, in place of functions found by name, which Rust can't do, and an
environment variable; and `check_key` tests the keyed search's promise.

**Either order with 2196:** if 2196 is done, build `check_invariant` and
its keyed form on the `Store` it leaves (its fast hash, and kept keys in
a keyed search); if not, nothing to do (2196 moves them with the other
searches).

## Nick input

None.

## Scope

**In:**
- **In `shuyi-core`'s `search`, beside `solve` and `solve_keyed`:**
  `check_invariant(start, invariant, limits)` and a keyed form.
  - `invariant` is `Fn(&R) -> Vec<String>`, 2527's shape. A transition
    form, `Fn(&R, &R::Command, &R) -> Vec<String>`, covers before and
    after, for a game's own tests.
  - The keyed form's invariant takes `&R::Key`, not `&R`: a keyed
    search keeps only the first state of each key, so an invariant
    reading a field the key leaves out (a turn counter) could miss
    a break. The type makes that impossible. So a game's
    `Stage::invariants` drives the plain form only, and the keyed one is
    for a test that writes its invariant over the key.
  - The invariant runs on every state (in the keyed form, its key) as it
    is made, before the duplicate check (before `Store::keep`, not on
    `Kept::New`), so a key that compares equal to an
    earlier one but is a different value (a custom `Eq` grouping all
    hit points at or below zero) is still checked. A test covers that
    case.
  - It returns a new closed enum: `Holds { states }` (every state within
    the limits checked), `Broken { commands, states, why }` (the shortest
    line from the start to a state that breaks it, and what the
    invariant said), or
    `LimitReached { states }`, which is never a pass.
  - Errors are `SolveError`. It is `no_std`, like the module.
  - The new enum follows ADR-0039: it is exhaustive and listed in
    `tools/exhaustive.ron` as `closed`, as `Solve` is.
- **`check_key(start, limits)`,** beside it, for `R: SearchKey + Clone +
  Eq + Serialize` with `PartialEq` on `R::Command` and `R::Outcome`:
  - it explores **whole** states (the unkeyed `Store`), groups them by
    `search_key()`, and compares each new state with the first of its
    key: the outcome, the legal commands, and the key of each command's
    child;
  - a difference answers with both command lines and what differed.
    Otherwise the answer is "no difference among N states to depth D",
    never a proof, since a state with a turn counter never repeats;
  - it must not search by key: a keyed search expands only the first
    state of each key, and never reaches the depth where the keys go
    wrong;
  - its answer's type follows ADR-0039 as above. A line in
    `skills/shuyi-test/SKILL.md` beside `solve_keyed` says to run it.
- **One way to run it: `shuyi soak --exhaustive <states>`**, a field
  `exhaustive: Option<u32>` of 2527's `SoakInput`, the most distinct
  states to keep:
  - after its random plays, the soak runs `check_invariant` from the
    first seed's start with the game's own invariants, through a helper
    beside `soak::turns` that the game's `GameTools::soak` calls. The
    helper asks `Eq` of the state, and `turns` doesn't, so a game that
    leaves the search out still builds;
  - the answer gains its result: `holds`, `broken` with the invariant's
    lines, the step and the record in the game's format, or `limit
    reached`, with the states made. `broken` fails the answer. `limit
    reached` leaves `ok` to the random plays, and `limits` says nothing
    was proven;
  - `limits` says too that luck is part of the state, so the result is
    for that seed;
  - Hello, Grid and the grid template pass their `Stage::invariants`;
  - a deeper run gives a larger number, and the answer's input says what
    ran. Shuyi Crew's checks (crew#3710, crew#3714, crew#3742) may do so;
    nothing here waits on them. Search its repository for
    `SHUYI_SEARCH_SCALE`, the variable this ticket first planned, and say
    in the notes what must change there.
- A Learn page section on checking an invariant, and a line in the
  shipped skill pack's soak section.

**Out (do not do):**
- A second-language model (TLA+, Lean) or Kani: the report's §5 table.
- A `TickSim` game's invariant over generated inputs: a later ticket if
  a game needs it.
- Search bots, minimax and Monte Carlo search: 2113, which extends the
  same module. Keep one entry point per job.
- The studio's own protocols: crew#3739.

**Estimated size:** about 1,050 lines (code 500, tests 490, docs 60).

**Split:** past 1,000 lines, split off `check_key` into a new ticket.

## Implementation steps

1. Read `crates/core/src/search.rs` (`Store`, `Graph`) and 2527's
   `soak.rs` in the core and in `crates/cli/src/contract/`. If 2527 split
   its operation off, add that ticket to `blocked_by` first.
2. `check_invariant` and its keyed form, on `Store`; the result enum.
3. Tests on a fixture `TurnRules` game with a planted wall bug, and
   without it.
4. `exhaustive` on `soak`: the input, the answer, the helper, the flag,
   the schemas and `docs/contract.md`; Hello, Grid and the template.
5. `check_key` on the unkeyed `Store`, with its fixture walker.
6. Docs: the Learn page, the skill pack lines.

## Acceptance criteria

- [ ] On the fixture game with the planted bug, `check_invariant`
      returns `Broken` with a shortest line of the expected length, and
      replaying the line reaches a state that breaks the invariant.
- [ ] Without the bug it returns `Holds` with its state count; with a
      limit too small, `LimitReached`, never `Holds`.
- [ ] Hello, Grid's one `Stage::invariants` is read by both the random
      plays and the search: with a wall bug planted in the test, `soak`
      finds it both ways, and the search's record replays to it.
- [ ] `soak --exhaustive` with too few states says `limit reached` in its
      answer and its `limits`.
- [ ] On a fixture walker whose door opens on turn 10, with the turn
      left out of its key, on a map whose keyed search ends before turn
      10, `check_key` names the difference. With the turn in the key it
      finds none.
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
