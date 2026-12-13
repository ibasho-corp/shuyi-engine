---
id: "3476"
title: "`shuyi solve`: the level solver from the contract and MCP, toward any goal on the state by JSON pointer, its line answered as a record and a script"
type: feature
milestone: After MVP
tier: 2
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3476 — `shuyi solve`

## Context

Found by the 2026-11-28 comparison with Arcane. Its TAS session's
`findInput({goal, maxFrames, inputs})` is a breadth-first search for the
shortest input that reaches any goal on the state, and a test or an
agent asks it directly.

Shuyi has the search, `shuyi_core::search::solve` (2112, done;
`crates/core/src/search.rs:384`), and teaches it in `skills/shuyi-test`
("Proving a level winnable", 2150). But:
- **Its goal is an outcome only**: `G: Fn(&R::Outcome) -> bool`. So "can
  the hero reach the door with the key?" or "can the score reach 10?"
  can't be asked.
- **Only Rust reaches it**, from a game's `check`. No op or MCP tool runs
  it. An agent that wants a question answered writes and compiles a test.
- **The eval grader can't check that a task's game can be won.**
  `box-pushing.ron` and `tic-tac-toe.ron` check the scene after scripted
  steps only.

## Nick input

None.

## Scope

**In:**
- **Core** (`crates/core/src/search.rs`, `no_std`):
  - `solve_where(start: &R, goal: impl Fn(&R) -> bool, limits) ->
    Answer<R::Command>`: the same search, with the goal on each state
    made (the start included). `solve` becomes a call of it, with
    `|r| r.outcome().is_some_and(&goal)`.
  - The module's rules (shortest first, `legal_commands` order, `Eq`
    confirms a hash) are unchanged and documented for both.
  - `Solver::new` gains a sibling, `Solver::new_where`.
- **The op `solve`** (`crates/cli/src/contract/solve.rs`):
  - `SolveInput { stage: Option<String>, start: Vec<GameArg>, goal:
    Vec<Expect>, outcome: Option<String>, states: Option<u32>, depth:
    Option<u32> }`.
  - `goal` pointers read the state's serde form (`serde_json::to_value`),
    as `scene --path` reads the scene's data.
  - `outcome` matches the outcome's serde variant name (`"Won"`).
  - At least one of `goal` or `outcome` is given, else `SH0001`.
  - Uses `shuyi_cli::expect` (`crates/cli/src/expect.rs`), which 3475
    (done) moved there from xtask: `Expect` and `holds`.
  - **Either order with 3472** (held keys, pointer and wheel steps):
    nothing passes between the two. `shuyi_cli::expect` is 3475's, and
    `solve` searches the rules' commands, never a script's steps.
  - `SolveOutput`:
    - `found`: `solved`, `exhausted` or `limit`;
    - `states`;
    - `commands` (each `Debug`, in words);
    - `record` (in the game's record format, from the game's tools, for
      `replay`), when solved.
  - Answers ok for `solved`, and not ok for `exhausted` (a verdict, no
    code). `limit` is ok with a limit line "not proved either way".
- `GameTools::solve(&self, input: &SolveInput) -> Result<SolveOutput,
  String>`, defaulting to `unsupported("solve", "solve")`.
  `contract::solve::turns(start, input, record)` does the work for any
  `R: TurnRules + Clone + Eq + Serialize`. Hello, Grid's tools and the
  grid stage's `Tools` wire it.
- `Op::Solve` everywhere the ops are listed, as 2527 lists them for
  `soak`; schemas and `versions.json`; MCP.
- **The eval grader** gains a check `Solves(goal: [...], outcome:
  Option<String>)` in `crates/xtask/src/eval/task.rs`, run through `cargo
  shuyi solve --json`. `box-pushing.ron` gains `Solves(outcome:
  Some("Won"))`.
- `skills/shuyi-test`'s "Proving a level winnable" gains the command and
  a goal on the state; `docs/contract.md`.

- **Either order with 3477** (Wins; written 2026-11-28 from the analysis of other engines): 3477 builds beside this ticket and its scope says what it takes from here. If 3477 is done, build on what it added where the two touch the same code, and don't make a second copy of it; if not, nothing to do (3477 does its part when it lands).

**Out (do not do):**
- Tick games: 2163 (its clause says how it joins this op).
- A side that forces a win against an opponent: that is a game-tree
  search (2113).
- Search over screens and menus (a session): states there don't compare.

**Estimated size:** about 1,100 lines (code 450, tests 450, docs 200).

**Split:** past 1,000 lines, split off the eval grader's `Solves` check
(the grader bullet) into a ticket of its own.

## Implementation steps

1. Read `search.rs`, `contract/replay.rs` (`turns`), `contract/playtest.rs`
   (stage options), and the grid stage's `tools.rs` (`prove_stage`).
2. Add `solve_where` and `Solver::new_where`; keep `solve`'s behaviour
   and its tests.
3. Write `contract/solve.rs`, the `GameTools` method, `Fake`'s field,
   `Op::Solve`, and the command line (`shuyi solve [--stage ID]
   [--goal /path=value]... [--outcome NAME] [--states N] [--depth N]`).
4. Wire Hello, Grid and the grid stage; add the grader check and the
   task line; update docs and skills.

## Acceptance criteria

- [ ] `solve_where` with a goal true at the start answers `Solved` with
      no commands, and with `goal = |s| s.hero == goal_tile` on Hello,
      Grid gives the same line as `solve` for `Won`.
- [ ] `cargo shuyi solve --goal /hero/x=10 --goal /hero/y=1` on Hello,
      Grid answers a shortest line and a record that `replay` runs.
- [ ] A goal no state reaches on a closed level answers `exhausted`,
      not ok.
- [ ] `--goal /nope=1` is `SH0005`, naming the keys there are.
- [ ] `box-pushing`'s reference passes its new `Solves` check.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `solve_where` on the fixture games of `search/tests.rs`.
- Integration: the op on Hello, Grid; MCP stdio; the grader on
  box-pushing.

## Completion notes
