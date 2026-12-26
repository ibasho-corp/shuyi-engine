---
id: "2161"
title: "The level solver dedupes on a key the game gives, and the template's check warns instead of failing when a search hits its limit"
type: feature
milestone: MVP
model: opus-5.5 / gpt-6.1-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-11-29
---

# 2161 — The solver dedupes on a key; a limit warns

## Context

2112 (#641) built the level solver, `shuyi_core::search`
(`crates/core/src/search.rs`), and 2150 (#654) taught it in the book's
project. A retro of PRs #489–#680 (2026-11-28) found that it fails the
games it was built for.

- **It dedupes on the whole state.** `Solver::keep`
  (`search.rs`, about line 314) hashes the state with `state_hash` and
  confirms with `Eq`. The module docs admit the cost (lines 41–44): "A
  state that keeps its turn number is never equal to a state of another
  turn", so the states kept grow with the depth, and a level a piece can
  walk forever never runs out of states.
- **Every game the engine makes keeps its turn.** The grid template's
  stage does (`templates/shuyi-default/stages/top-down-grid/crates/rules/src/lib.rs`,
  `Stage::turn`), and so does the book's puzzle
  (`site/tutorial/09-test/crates/game/src/rules.rs`, its `turn` field),
  because `play` reads it for its turn limit.
- **The template's stage has luck too.** Its wanderer steps where
  `self.rng.index(..)` picks, every turn (`Stage::wander`, lines
  210–224), so its `SimRng` moves on each step, and a key without the
  turn still differs at every step: two arrivals at the same place have
  different luck to come. Leaving the luck out of a key would be wrong
  (the children differ). So a key helps the book's puzzle, which has no
  luck, and not the template's stage, whose fix is the warning.
- **So `cargo shuyi check` fails a bigger map that can be won.** The
  template's `prove_stage`
  (`templates/shuyi-default/stages/top-down-grid/crates/game/src/stages/top_down_grid/tools.rs`,
  lines 85–112) turns `Solve::LimitReached` into a `ContentError` on
  `files/stage.map`, and `Tools::check` (line 230) runs it with
  `Limits::default()`. An error fails `check`, so a stage the search
  can't finish within 100 000 states fails the game's gates although
  nothing in its files is wrong.
- **The book teaches the workaround.** `LineBot::new`
  (`site/tutorial/09-test/crates/game/src/tools.rs` and
  `10-ship/…/tools.rs`, line 46) uses `Limits::DEFAULT.with_states(1_000_000)`,
  and the chapter (`site/content/learn/book/box-pusher/09-test.md`,
  lines 121–124) explains it: level 5's 30-step line takes 165 280
  states. `LineBot::new` runs the whole search on each bot it makes:
  once per playtest plan (`playtest_plan`, line 189, clones it for each
  try) and once per level in `tests/tools.rs`.
- The test skill says the same (`skills/shuyi-test/SKILL.md`, lines
  181–187: "For `Exhausted` and `LimitReached`, `check` returns a
  `ContentError`"), and so does `site/content/learn/book/testing.md`
  (line 212).

The fix has two halves. A game without luck says which part of its
state the search compares (its position without the turn), so the
search finds each place once; and a search that stops at its limit
proves nothing either way, so it is a warning, not an error.

`check`'s contract has no warnings for content today:
`crates/cli/src/contract/check.rs` builds `CheckOutput { errors, targets }`
and answers `ok` only when `errors` is empty. Only `check --target` has
warnings (its `Level::Warning`, lines 288–306).

`grep -rnw` over `tickets/open` for `Solver`, `solve`, `SearchKey`,
`LimitReached`, `prove_stage` and `LineBot`: 3009 implements `Think` for
`Solver<R, G>` and 3344 runs it on its pool. This ticket keeps the type
`Solver<R, G>` with the same parameters, so neither changes. 2113's
minimax and MCTS search other trees and dedupe nothing.

## Nick input

None.

## Scope

**In:**
- **The key**, in `shuyi_core::search`: a trait
  ```rust
  pub trait SearchKey: TurnRules {
      /// What the search compares: everything `legal_commands`, `apply`
      /// and `outcome` read, nothing they don't (a turn counter). Its
      /// maps and sets are ordered (`BTreeMap`, `BTreeSet`), as
      /// `state_hash` needs: a `HashMap` or `HashSet` can compare equal
      /// and hash differently.
      type Key: Serialize + Eq;
      fn search_key(&self) -> Self::Key;
  }
  ```
  with `Solver::keyed(start, goal, limits)` and `solve_keyed(start, goal,
  limits)` for `R: SearchKey`. `Solver` already holds its hash as a `fn`
  pointer (`hash: fn(&R) -> Result<StateHash, HashError>`); the keyed
  constructor sets it to hash `search_key()`, and a second `fn(&R, &R) ->
  bool` field compares the keys in place of `==`. So `Solver<R, G>` keeps
  its parameters, and `Solver::new` and `solve` keep today's whole-state
  dedupe.
- The module docs: the rule "A state that keeps its turn number" becomes
  "use `solve_keyed`", and a rule says the key's contract: two states
  with equal keys must have the same legal commands, children and
  outcome, so a turn limit read by `outcome` must be in the key. Breadth
  first keeps the first, shortest, arrival at each key, so the line found
  is still a shortest one.
- **A warning in `check`:**
  - `shuyi_assets::ContentError` (`#[non_exhaustive]`) gains `pub
    warning: bool`, false from every constructor, and `#[must_use] pub
    fn as_warning(self) -> Self`. Additive (ADR-0039).
  - `check` (`crates/cli/src/contract/check.rs`) splits `GameTools::check`'s
    list: the warnings go to a new `CheckOutput::warnings: Vec<Problem>`
    (`#[serde(default)]`), and `ok`, `loaded` (whether the atlas check
    runs) and the text's verdict read the errors alone. The text prints
    each warning as `warning: <file>: <message>`. The schema
    (`crates/cli/schemas/check.output.json`) is regenerated.
  - Every other reader of `GameTools::check`'s list (`grep -rn
    "\.check()" crates/cli/src`: `bench.rs`, `contract/run.rs`, the
    bake's and the export's checks) passes a list of warnings alone.
- **The grid template:** `prove_stage` keeps `solve` (its stage's luck
  is part of what the search must compare, so it gets no key), and
  `Solve::LimitReached` gives a warning on `MAP` ("the stage isn't
  proved winnable on seed 0: the search stopped at N states");
  `Exhausted` stays an error. Its doc comment (lines 85–91) says why:
  the turn and the wanderer's luck make every state new.
- A `Behaviour:` line in the completion notes: `shuyi-cli`: `check`
  answers `ok` with a warning a game's `check` marks with
  `ContentError::as_warning`; and one for the grid template: a stage
  the search can't finish is a warning.
- **The book's project:** the puzzle implements `SearchKey` without its
  turn; `LineBot::new` calls `solve_keyed` with `Limits::DEFAULT`, and
  the `with_states(1_000_000)` line and its comment go. Edit
  `09-test`'s folder, record it with `cargo xtask tutorial-steps
  --record 09`, and remake the later steps with `--write`
  ([ADR-0168](../../docs/adr/0168-the-book-projects-steps-made-from-the-first-and-a-patch-each.md)).
- The docs, in their homes (the `document` skill): the chapter
  `09-test.md` (its "Why `with_states(1_000_000)`?" paragraph becomes
  why the puzzle gives a key), `testing.md`'s solver passage,
  `skills/shuyi-test/SKILL.md` (a limit is a warning; the key),
  `docs/contract.md`'s `check` row (its `warnings`), and an ADR for the
  key hook and the warning (the `write-adr` skill).
- No new public type is left exhaustive; `SearchKey` is a trait.

**Out (do not do):**
- Keeping fewer states in memory (the search still keeps each kept
  state for its parents and the `Eq` check of the unkeyed path).
- A `check --strict` that fails on warnings.
- Warnings in the loaders' own `ContentErrors`: only a game's `check`
  makes them here.
- Slicing (3009) and the pool (3344): the type they build on keeps its
  parameters.
- Changing `Limits::DEFAULT`.

**Estimated size:** about 1,000 lines (code 400, tests 350, docs 250).

**Split:** past 1,000 lines, split off the warning in `check` (the
`ContentError` flag, `CheckOutput::warnings` and their docs) into a new
ticket, with `prove_stage` keeping its error until it lands.

## Implementation steps

1. `crates/core/src/search.rs`: `SearchKey`, the keyed constructor and
   `solve_keyed`, the second `fn` field, the module docs' rules.
2. Tests in `crates/core/src/search/tests.rs` (below).
3. `crates/assets/src/error.rs`: `warning` and `as_warning`.
4. `crates/cli/src/contract/check.rs`, `contract.rs` and the schema:
   `warnings`; the other readers of the list.
5. The grid template's `tools.rs` and its `tests/stage.rs`.
6. The book's project: `09-test`, recorded, then the steps after it
   written again.
7. The chapter, `testing.md`, the test skill, `docs/contract.md`, the
   ADR.

## Acceptance criteria

- [x] A fixture with no luck whose state counts its turn, on an open
      map of at least 20 × 20 free cells with its goal 30 steps away:
      `solve` with `Limits::DEFAULT` answers `LimitReached`, and
      `solve_keyed` answers `Solved` with a 30-command line in at most
      as many states as the map has free cells.
- [x] `solve_keyed`'s line is the same as `solve`'s on every existing
      solver fixture that has no turn in its state, and its `states`
      count is no larger.
- [x] Two states with equal keys and different turns are kept once:
      `states` counts one.
- [x] The book's puzzle's level 5 is solved by `LineBot::new` within
      `Limits::DEFAULT`; no step of `site/tutorial/` calls `with_states`.
- [x] The grid template's shipped stage still proves winnable within
      `Limits::default()`, as `the_shipped_stage_is_proved_winnable`
      says.
- [x] A stage whose search stops at its limit (the walled-off test with
      `with_states(200)`, and a reachable stage with
      `with_states(200)`) gives a warning: `shuyi check` on a new grid
      game with that map answers `ok`, `warnings` holds the message on
      `files/stage.map`, and `errors` is empty.
- [x] A stage that can't be won (`a_piece_walled_in_alone_can_never_win`)
      still fails `check` with its error.
- [x] `check`'s JSON for a game with no warnings has `"warnings": []`,
      and an answer without the field still parses.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`search/tests.rs`): the keyed fixture solved where the unkeyed
  one hits its limit; equal keys kept once; the keyed and unkeyed lines
  equal on the existing fixtures; slicing a keyed `Solver` by 1, 7 and
  unlimited gives the same answer.
- Unit (`check.rs`): a warning leaves `ok` true and goes to `warnings`;
  an error with a warning fails; the atlas check still runs when the
  list holds warnings alone.
- Integration: the template's `tests/stage.rs` (the warning, the error,
  the bigger stage); the book's `tests/tools.rs` over every level at the
  default limits.

## Completion notes

What was done:

- `shuyi_core::search`: `SearchKey` (`type Key: Serialize + Eq`,
  `search_key`), `Solver::keyed` and `solve_keyed`. `Solver` holds a
  second `fn` pointer, `same`, beside `hash`, so `Solver<R, G>` keeps its
  parameters; `Solver::new` and `solve` keep the whole-state dedupe. The
  stepping methods now need only `R: TurnRules + Clone` (the `Eq +
  Serialize` bound moved to `new`), so a keyed state needn't be `Eq` or
  `Serialize` itself. `SearchKey` and `solve_keyed` are at the crate's
  root and in its `prelude`, beside `solve`. The module docs say the key's contract, that a
  part that never changes in one search (a level's tiles) may be left
  out, and that breadth first keeps the first, shortest, arrival.
- Tests (`search/tests.rs`): a `Walker` fixture with a turn and no luck;
  the existing `both` helper now also checks `solve_keyed` (and keyed
  with one hash for every state) equal to `solve` on every Counter and
  Maze case and the maze property; equal keys kept once; slicing a keyed
  solver by 1, 7 and `u32::MAX`, and in the maze property.
- `ContentError::warning` and `as_warning`; `CheckOutput::warnings`
  (`#[serde(default)]`), the text's `check: OK, N warning(s)` and
  `warning: <problem>` lines; the schema regenerated. `cargo xtask
  contract` finds no client break, so `contract::VERSION` stays 62 with a
  new fingerprint line.
- The grid template: `prove_stage` keeps `solve`, and `LimitReached` is a
  warning; its doc comment says why (the turn and the wanderer's luck).
  Its `tests/stage.rs`: the walled-off and a reachable 16 × 8 stage at
  `with_states(200)` give the warning, `check` on the game with the
  walled-off map laid over its files answers `ok` with the warning, and
  the walled-in piece still fails `check`.
- The book: the puzzle implements `SearchKey` (where the player stands
  and the boxes), `LineBot::new` calls `solve_keyed` with
  `Limits::DEFAULT`; edited in `09-test` and `10-ship` alike, recorded
  with `--record 09` and `--record 10` (`10-ship.patch` is unchanged).
  The chapter, `testing.md`, the `shuyi-test` skill, `docs/contract.md`
  and ADR-0175.

Deviations:

- **The first criterion's fixture can't hit 100 000 states.** One walker
  whose state counts its turn keeps at most the cells it can reach at
  each turn, so a goal 30 steps away on an open 20 × 20 map is found by
  `solve` in a few thousand states, under `Limits::DEFAULT`. The test
  shows the same fact at a lower limit: `solve` with
  `with_states(10 × cells)` answers `LimitReached`, `solve` at the
  default needs over ten times the keyed search's states, and
  `solve_keyed` answers `Solved` with a 30-command line in at most 400
  states (the same line as `solve`'s). The default limit itself is shown
  on the same walker with its goal out of reach: `solve` answers
  `LimitReached { states: 100 000 }`, `solve_keyed`
  `Exhausted { states: 400 }`; and on the book's level 5, which `solve`
  took 165 280 states for and `LineBot` now proves at the default.
- **No other reader of `GameTools::check`'s list.** The ticket's grep
  for `.check()` in `crates/cli/src` matches script and input checks
  (`bench.rs`, `bench/long.rs`, `run.rs`); the bake reads its own load
  errors and the export calls `check::targets`. Only `contract::check`
  reads the game's list, so nothing else changed.
- **The warning's file is `stage.map`**, the template's `MAP`, as its
  error was; not `files/stage.map`.
- The `check` test runs the real `Tools` on the map laid over the game's
  files (`BasicGame::over`), through `shuyi_cli`'s `check`, the operation
  `shuyi check` calls, rather than the binary on a new folder; the
  reachable stage passes `check` at the default limits, so only the
  walled-off one shows the warning there.

Search of the game: `gh search code --repo Zafnok/visions-of-shuyi`
for `shuyi_core::search`, `CheckOutput` and `ContentError`: the game
uses neither the solver nor `CheckOutput`, and builds `ContentError`s
with its constructors, which set `warning` false. Nothing in the game
must change.

No break: `SearchKey`, `solve_keyed`, `Solver::keyed`, the new field of
the `#[non_exhaustive]` `ContentError` and `CheckOutput` are additions.

Behaviour: shuyi-cli: `check` answers `ok` with a warning a game's `check` marks with `ContentError::as_warning`; it lists it in `warnings` (`[]` when there is none), and the text says `check: OK, N warning(s)` and prints a `warning: <file>: <message>` line after the errors
Behaviour: the grid template: a stage the level search can't finish within its limit is a warning on `stage.map`, not an error; a stage that can't be won is still an error

Book: the box pusher's chapter 9 (`09-test.md`) teaches the key in place of `with_states(1_000_000)`, and `testing.md` the key and the warning.
Skills: `skills/shuyi-test/SKILL.md` says the key, and that a limit is a warning.

Nick input: none.

Follow-ups: none
