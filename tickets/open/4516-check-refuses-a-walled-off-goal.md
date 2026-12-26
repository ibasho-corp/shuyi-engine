---
id: "4516"
title: "A grid game's `check` fails a walled-off goal at once, and its level proof searches on a key without the map"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4516 — A grid game's `check` fails a walled-off goal at once, and its level proof searches on a key without the map

## Context

From the audit of 2026-12-22 (four auditors found it apart). A game made
with `shuyi new --template grid` proves its stage winnable in `cargo
shuyi check`: `prove_stage`
(`templates/shuyi-default/stages/top-down-grid/crates/game/src/stages/top_down_grid/tools.rs:104-125`)
runs the engine's level solver over whole `Stage`s. Two things are wrong.

1. **A goal nobody can reach passes `check`.** The template's own test
   map `WALLED_OFF` (`#@..#.>#`, `tests/stage.rs:215`) puts a wall
   between your piece and the goal. `check` answers ok, with the warning
   "the stage isn't proved winnable on seed 0: the search stopped at
   100000 states", and `tests/stage.rs:310-322` pins that answer. The
   state holds its turn and its `SimRng`, so a piece that can still walk
   makes new states for ever. An agent that draws a wall across its map
   gets the slowest answer and a pass. `cargo test`
   (`the_shipped_stage_is_proved_winnable`) and `cargo shuyi verify` (the
   winning scenario) do fail on such a map, so only `check` misleads.
2. **Each state made hashes the whole map.** `Store::keep`
   (`crates/core/src/search.rs:374`) hashes every child, and `Stage`
   serializes `map: Grid<TerrainId>`
   (`crates/rules/src/lib.rs:131-139`), 9 bytes a tile
   (`crates/core/src/hash.rs:167-179`). Counted from the form, not
   timed: about 980 bytes a state on the shipped 12 x 8 map and about
   9,300 on a 32 x 32 one, the format's largest (`lib.rs:42`). What moves
   (hero, wanderer, rng) is about 70. The rules crate also builds at
   opt-level 0 in the dev profile.

Ticket 2161 (done) made a stopped search a warning
([ADR-0175](../../docs/adr/0175-the-level-solver-compares-a-key-and-a-stopped-search-is-a-warning.md)
§5), which is right for a stage that is only too big. It gave the
provable case the same answer. §3 kept `solve` here because "its key
would differ at every step". That is true of how many states there are,
and misses what each one costs. The key the ADR rejected left the RNG
out; the one below keeps it.

A game grown from this template that drops the wanderer gains more: with
the turn out of the key it finds each place once, so a level that can't
be won ends in a proof, not in the limit.

## Nick input

None.

## Scope

**In:**
- **A flood fill before the search** in `prove_stage`:
  `shuyi::core::prelude::reachable(width, height, stage.hero(), u32::MAX,
  |p| stage.open(p).then_some(1))`. When it doesn't hold `stage.goal()`,
  the answer is one `ContentError` on `MAP`, not a warning, naming both
  tiles: "the stage can't be won: no way on foot from your piece at
  (1, 1) to the goal at (6, 1)". It is a proof, because your piece only
  steps onto open tiles and the terrain never changes. The doc comment
  says so, and that a game whose rules open doors or dig must drop the
  check or treat such tiles as open.
- **`impl SearchKey for Stage`** in the template's rules crate, key
  `(Pos, Pos, SimRng)`: hero, wanderer, rng. Take the state apart with
  every field named and no `..` (`let Self { map: _, goal: _, turn: _,
  outcome: _, hero, wanderer, rng } = self;`), so a field added later
  doesn't compile before its author decides. Its doc comment says why
  each left-out field may go: map and goal never change in a search, the
  outcome follows from the two places but for its turn number, and the
  goal below ignores that number.
- **`prove_stage` calls `solve_keyed`.**
- **An ADR** (the `write-adr` skill) superseding ADR-0175 §3: a key also
  saves hashing and comparing the parts that never change, so a game
  whose luck moves every turn may have one, with its RNG in it.
- **The four texts that repeat §3:** `crates/core/src/search.rs:58-60`,
  `tools.rs:93-98`, `skills/shuyi-test/SKILL.md:289-291` and
  `site/content/learn/book/testing.md:232-233`.
- **The `check` row of the template's `crates/rules/AGENTS.md:28`**,
  which says a search stopped at its limit is an error: it is a warning.
- **Either order with 3762** (turn games on `BasicTools`): if 3762 is
  done, `prove_stage` is the function given to `with_check` and changes
  the same way; if not, 3762 moves it with this ticket's lines in it.

**Out (do not do):**
- A faster hash, a flat table, fewer states kept: 2196.
- A search ordered by a bound on the moves left: 4323.
- `check_no_dead_ends` for the template: its luck moves every turn, so it
  could only answer `LimitReached`.
- `examples/hello-grid` and the book's box pusher (already keyed).

## Implementation steps

1. Time `cargo shuyi check` on a fresh grid game with three maps: the
   shipped one, `WALLED_OFF`, and an open 32 x 32 room with the goal in
   the far corner (median of 5, dev build). Keep the numbers.
2. Write the flood fill and its message, then the key and `solve_keyed`.
3. Move the tests of `tests/stage.rs`:
   - `check_passes_a_stage_its_search_cant_finish_with_a_warning`
     becomes a failing `check` on `WALLED_OFF`, with the new message;
   - `a_search_stopped_at_its_limit_is_a_warning` keeps `FAR` alone;
   - `a_piece_walled_in_alone_can_never_win` uses a goal out of reach
     too, so it gets the new message. Keep `Exhausted` covered by a map
     whose goal is in reach and can't be won, such as the corridor
     `#@&>#`, where the one step is onto the wanderer.
4. The ADR, the four texts, the `AGENTS.md` row. Bless
   `crates/cli/src/template/plans.golden`.
5. Time step 1's maps again.

## Acceptance criteria

- [ ] **Guard:** `check` on `WALLED_OFF` is `ok: false` with one error on
      `stage.map` that names both tiles, and no state is searched.
- [ ] `check` on `FAR` with a limit of 200 states still passes with the
      warning, and proves it within the default limits.
- [ ] A map in reach that can't be won still gives "every line among …
      states was tried".
- [ ] A test holds `solve` and `solve_keyed` to the same `Solve`, state
      count included, on the shipped map and on `FAR`; `play.ron` is
      unchanged.
- [ ] The completion notes have step 1's and step 5's times. The 32 x 32
      room's `check` is not slower than before; no factor is promised.
- [ ] No text says a game with luck gains nothing from a key
      (`rg "differ at every step"` over `crates skills site templates`).
- [ ] The notes have a `Behaviour:` line for a new game's `check`.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit (rules crate): two stages apart only in turn have equal keys; two
  apart in the RNG don't.
- Integration: the grid part's `tests/stage.rs`, run on a fresh
  `shuyi new --template grid` game.

## Completion notes

*(Filled in by the session that completes the ticket.)*
