# ADR-0175: The level solver compares a key a game gives, and a search stopped at its limit is a warning in `check`

- **Status:** Accepted
- **Date:** 2026-11-29
- **Related tickets:** 2161 (2112, 2150)
- **Governs:** `crates/core/src/search/`, `crates/core/src/search.rs`,
  `crates/assets/src/error.rs`, `crates/cli/src/contract/check.rs`

## Context

`shuyi_core::search` (ticket 2112) is a breadth-first level solver. It
skips a state it has seen before by hashing the whole state
(`state_hash`) and confirming with `Eq`. Every game the engine makes keeps
a turn counter in its state, because `play` reads it (`Sides::turn`) for
its turn limit: the grid template's stage and the book's box pusher both
do. Two states equal but for their turn are then different states, so
the search keeps a state per place and turn and never learns that it has
been somewhere before. The book's level 5 took 165 280 states to find a
30-step line, more than `Limits::DEFAULT`'s 100 000, and the book taught
`with_states(1_000_000)` as the workaround. A level a piece can walk
forever never exhausts.

The grid template's `prove_stage` turned `Solve::LimitReached` into a
`ContentError`, so `cargo shuyi check` failed a stage whose search ran
out of states, though nothing in its files was wrong. Its stage also has
luck: the wanderer steps where the stage's `SimRng` picks, every turn, so
two arrivals at one place have different luck to come and are different
states for real. No key helps it.

`check`'s answer had no warnings for content: `CheckOutput` held
`errors`, and `ok` was `errors.is_empty()`. Only `check --target` had
warnings (`target::Level::Warning`).

## Decision

1. **A key the game gives.** `shuyi_core::search::SearchKey: TurnRules`
   has `type Key: Serialize + Eq` and `fn search_key(&self) -> Self::Key`.
   `Solver::keyed(start, goal, limits)` and `solve_keyed(start, goal,
   limits)` hash `search_key()` with `state_hash` and compare keys with
   `==`, where `Solver::new` and `solve` hash and compare the whole state.
   `Solver` holds both as `fn` pointers (`hash` and `same`), so
   `Solver<R, G>` keeps its parameters, and the slicing (3009) and the
   pool (3344) that name it don't change.
2. **The key's contract**, in the module docs: two states with equal keys
   have the same legal commands, children and outcome, because the
   search keeps the first and skips the other. A turn limit `outcome`
   reads belongs in the key, and so does an RNG the rules draw from. A
   part that never changes within one search (a level's tiles) may be
   left out. The key's maps and sets are ordered, as `state_hash` needs.
   Breadth first keeps the first arrival at each key, a shortest one, so
   the line found is still a shortest line.
3. **A game whose luck moves every turn keeps `solve`.** Its key would
   differ at every step. The grid template's `prove_stage` does.
4. **A warning in content.** `shuyi_assets::ContentError` gains `pub
   warning: bool`, false from every constructor, and `as_warning()`
   (additive, ADR-0039). `contract::check` splits `GameTools::check`'s
   list: warnings go to `CheckOutput::warnings` (`#[serde(default)]`),
   and `ok`, whether the font atlas is checked, the "whole file" limit
   and the text's verdict read the errors alone. The text prints each
   warning as `warning: <problem>` after the errors. The added field
   breaks no client (`cargo xtask contract`), so `contract::VERSION`
   stays at 62 with a new fingerprint line (ADR-0150).
5. **A search stopped at its limit is a warning.** It proves nothing
   either way, so the grid template's `prove_stage` marks
   `Solve::LimitReached` `as_warning()`; `Solve::Exhausted` is a proof
   and stays an error.

## Consequences

- A game with no luck searches each place once: the book's levels are
  proved within `Limits::DEFAULT`, and its `with_states(1_000_000)` is
  gone. A fixture walker on an open 20 × 20 map reaches a goal 30 steps
  away in at most 400 states; whole-state search needs over ten times
  that, and a walker that can't reach its goal never ends without a key.
- A wrong key is a wrong answer, not an error: a key that leaves out
  something the rules read makes the search skip a state that differs,
  and it may miss the only line, or call a winnable level `Exhausted`.
  The contract is in the trait's and the module's docs; nothing checks
  it.
- `keep` computes `search_key()` for the new state and for each kept
  state of the same hash, so a key that clones (the boxes' set) costs a
  clone per comparison. Kept states are still kept whole, for their
  lines and the unkeyed `Eq` check (2161's **Out**).
- `check` can answer `ok` with problems listed. A game that wants
  warnings to fail reads `warnings` itself; a `check --strict` is not
  built.
- Only a game's `check` makes warnings: the loaders' `ContentErrors`
  never set the flag.

## Alternatives considered

- **A second type parameter on `Solver` for the key** (`Solver<R, G, K>`)
  — it changes the type that 3009 implements `Think` for and 3344 pools,
  for no gain over a `fn` pointer.
- **Always compare without the turn** (the engine reads `Sides::turn`
  and zeroes it) — the engine can't take a field out of a game's state,
  and a game whose `outcome` reads its turn limit would be searched
  wrong.
- **A key for the grid template's stage** (its place and the wanderer's,
  without the RNG) — wrong: the RNG decides where the wanderer goes next,
  so two states with that key have different children.
- **Raising `Limits::DEFAULT`** — it moves the wall, keeps the search
  growing with the depth, and bounds the memory less (2161's **Out**).
- **A `check --strict` that fails on warnings** — no game asks for it
  yet (2161's **Out**).
