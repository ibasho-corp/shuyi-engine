---
id: "3476"
title: "`shuyi solve`: the level solver from the contract and MCP, toward any goal on the state by JSON pointer, its line answered as a record and a script"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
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
`crates/core/src/search.rs`), and teaches it in `skills/shuyi-test`
("Proving a level winnable", 2150). But:
- **Its goal is an outcome only**: `G: Fn(&R::Outcome) -> bool`. So "can
  the hero reach the door with the key?" or "can the score reach 10?"
  can't be asked.
- **Only Rust reaches it**, from a game's `check`. No op or MCP tool runs
  it. An agent that wants a question answered writes and compiles a test.
- **The eval grader can't check that a task's game can be won.**
  `box-pushing.ron` and `tic-tac-toe.ron` check the scene after scripted
  steps only.

There are two searches. `solve` compares whole states. `solve_keyed` and
`Solver::keyed` compare each state's `SearchKey`, for a state that keeps
its turn number: such a state never equals one of another turn, so
`solve` on a level that can't be won usually runs to its limit instead of
ending `Exhausted`. The book's box pusher keeps its turn and has a key
(`site/tutorial/10-ship/crates/game/src/rules.rs`). Hello, Grid and the
grid template keep their turn and their luck, and have no key.

An outcome has no one JSON form: the box pusher's is the unit struct
`Won`, which serde_json writes as `null`, and Hello, Grid's is
`Won { turn }`. Both are named by their `Debug` text up to its fields, as
`outcome_name` in `crates/cli/src/contract/playtest.rs` counts them.

Amended 2026-12-22 (audit): the op also searches by key and matches an
outcome by its `Debug` name, and only a found line passes `Solves`.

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
  - `Solver::new` gains a sibling, `Solver::new_where`, and the keyed
    search the same two: `solve_where_keyed` and `Solver::keyed_where`.
    Their docs say that such a goal may read only what the key holds: the
    search keeps the first state of each key and skips the rest.
- **The op `solve`** (`crates/cli/src/contract/solve.rs`):
  - `SolveInput { stage: Option<String>, start: Vec<GameArg>, goal:
    Vec<Expect>, outcome: Option<String>, states: Option<u32>, depth:
    Option<u32> }`.
  - `goal` pointers read the state's serde form (`serde_json::to_value`),
    as `scene --path` reads the scene's data.
  - `outcome` is the outcome's whole `Debug` text or its name up to its
    fields (`"Won"` for `Won` and for `Won { turn: 12 }`). One shared
    function, `outcome_matches`, built from `outcome_name` and moved where
    3477's scenarios can call it too.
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
  `R: TurnRules + Clone + Eq + Serialize`, and `turns_keyed` for an `R`
  with a `SearchKey`. The engine can't tell whether a `goal` pointer reads
  something the key leaves out, so a keyed search with a `goal` that ends
  `exhausted` carries a limit line saying so. Hello, Grid's tools and the
  grid stage's `Tools` wire `turns`.
- **Either order with 3762:** if 3762 is done, this ticket adds a
  `BasicTools` builder method for `solve` and the grid stage uses it; if
  not, the grid stage's own `Tools` wires it, and 3762 adds the method
  and moves it.
- `Op::Solve` everywhere the ops are listed, as 2527 lists them for
  `soak`; schemas and `versions.json`; MCP.
- **The eval grader** gains a check `Solves(goal: [...], outcome:
  Option<String>)` in `crates/xtask/src/eval/task.rs`, run through `cargo
  shuyi solve --json`. It passes only on `found: solved`: `limit` fails
  it, with "not proved either way". `box-pushing.ron` gains
  `Solves(outcome: Some("Won"))`, and its prompt says that `cargo shuyi
  solve --outcome Won` must find a line for level 1, since a prompt names
  every fact a check reads (`evals/README.md`). The task's reference is
  the book's last step, so steps 09 and 10 wire `turns_keyed` and are
  re-recorded (`cargo xtask tutorial-steps`).
- **Either order with 4043:** if 4043 is done, `solve`'s few lines in
  `site/tutorial/10-ship` come on top of the count its criterion set, and
  the notes give both; if not, 4043 leaves them out of its count.
- `skills/shuyi-test`'s "Proving a level winnable" gains the command and
  a goal on the state; `docs/contract.md`.

- **Either order with 3477** (a `play.ron` scenario can replay a winning
  record): if 3477 is done, `solve`'s `record` is one that `verify` can
  write into such a scenario, tested on Hello, Grid; if not, nothing to do
  (3477 reads a solver's record when it lands).

**Out (do not do):**
- Tick games: 2163 (its clause says how it joins this op).
- A side that forces a win against an opponent: that is a game-tree
  search (2113).
- Search over screens and menus (a session): states there don't compare.

**Estimated size:** about 1,350 lines (code 550, tests 550, docs 250).

**Split:** past 900 lines, split off step 5 (the grader's `Solves` check,
the prompt's sentence and the book's steps 09 and 10) into a new ticket.

## Implementation steps

1. Read `search.rs`, `contract/replay.rs` (`turns`), `contract/playtest.rs`
   (stage options), and the grid stage's `tools.rs` (`prove_stage`).
2. Add `solve_where`, `solve_where_keyed` and their `Solver` forms; keep
   `solve`'s and `solve_keyed`'s behaviour and their tests.
3. Write `contract/solve.rs`, the `GameTools` method, `Fake`'s field,
   `Op::Solve`, and the command line (`shuyi solve [--stage ID]
   [--goal /path=value]... [--outcome NAME] [--states N] [--depth N]`).
4. Wire Hello, Grid and the grid stage; update docs and skills.
5. The grader's check, the task's line and prompt, and the book's steps
   09 and 10.

## Acceptance criteria

- [ ] `solve_where` with a goal true at the start answers `Solved` with
      no commands, and with `goal = |s| s.hero == goal_tile` on Hello,
      Grid gives the same line as `solve` for `Won`.
- [ ] `cargo shuyi solve --goal /hero/x=10 --goal /hero/y=1` on Hello,
      Grid answers a shortest line and a record that `replay` runs.
- [ ] On the grid stage's map with the piece walled in alone
      (`a_piece_walled_in_alone_can_never_win` in its `tests/stage.rs`),
      `--outcome Won` answers `exhausted`, not ok. On its map with the
      goal walled off, where the piece can still walk, it answers `limit`
      with its limit line.
- [ ] On a fixture whose state keeps its turn, `turns_keyed` answers
      `exhausted` for a level that can't be won, where `turns` answers
      `limit`.
- [ ] `--outcome Won` matches an outcome that is a unit struct and one
      that is `Won { turn }`.
- [ ] `--goal /nope=1` is `SH0005`, naming the keys there are.
- [ ] `box-pushing`'s reference passes its new `Solves` check, and a copy
      of it whose level 1 has its target walled in fails it.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `solve_where` and `solve_where_keyed` on the fixture games of
  `search/tests.rs`; `outcome_matches`.
- Integration: the op on Hello, Grid; MCP stdio; the grader on
  box-pushing.

## Completion notes
