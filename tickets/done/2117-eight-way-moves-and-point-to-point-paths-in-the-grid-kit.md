---
id: "2117"
title: "Eight-way moves with a corner rule, and point-to-point paths by A* with partial paths, in the grid kit; four-way stays the default"
type: feature
milestone: After MVP
model: opus-5.5 / gpt-6.1-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-12-12
---

# 2117 — Eight-way moves and point-to-point paths in the grid kit

## Context

Found by the 2026-10-20 comparison with Bevy 0.20, Godot 4.7, Unity 6
and Unreal 5.8, and the 2D engines GameMaker and Construct 3. Grid
paths with diagonals are built in elsewhere:

- Godot's `AStarGrid2D` has diagonal modes (always, never, at least one
  walkable, only if no obstacles), Manhattan, Euclidean, Octile and
  Chebyshev heuristics, jumping, and a partial path when the goal can't
  be reached
  (https://docs.godotengine.org/en/stable/classes/class_astargrid2d.html);
- GameMaker's `mp_grid_path` takes an argument that allows diagonal
  moves, and Construct 3's Pathfinding behavior finds grid paths with or
  without diagonals;
- on Bevy, crates such as `bevy_northstar` add grid A* with
  neighbourhoods of 4 to 26 directions.

What Shuyi has today:

- `crates/core/src/grid.rs`: `Pos`, `Dir` with four values
  (`Dir::ALL`), `Pos::manhattan`, `Pos::step` and `Grid::neighbors4`.
  Nothing knows a diagonal.
- `crates/core/src/path.rs`: `reachable` (a Dijkstra within a budget,
  with `Reach::path_to`) and `flow_field`, both through one private
  `search`. Its module docs say "Only the four grid directions
  ([`Dir`]) are steps", and `search` steps through `Dir::ALL`. Nothing
  searches from one tile to another and stops at the goal, and nothing
  answers "get as close as you can" when the goal can't be reached.
- In the grid kit's drawing, `path_overlays`
  (`crates/ui/src/grid/path.rs`) draws `MapScene::path` as straight
  legs between four-way neighbours, `steer`
  (`crates/ui/src/grid/steer.rs`) appends a tile only when
  `Pos::manhattan(end, to) == 1`, and `Cursor::step`
  (`crates/ui/src/grid/cursor.rs`) takes a `Dir`.

Planned work near it:

- 2709 (parked, real-time strategy) moves in eight directions at cost
  10 and 14 with no corner cutting, with an octile A*, but over a
  portal graph inside `shuyi_rts`, not in the grid kit;
- 2106 (parked) runs A* over a navigation mesh for free movers, and
  1122 (parked) moves free movers eight ways in `Fx`;
- 2119 (parked) counts a tile's eight neighbours with `Grid::neighbors8`
  if this ticket is done; 2735 (parked) moves its hero eight ways if
  this ticket is done;
- 2121 (parked, hex grids) is blocked by this ticket: it adds
  `Topology::Hex` as a third topology, and 2740 (parked) draws it;
- 2112 and 2113 search over game states, not tiles.

Why it matters:

- **The game first:** Visions of Shuyi moves four ways and needs none
  of this. So four-way stays the default, and every existing function
  keeps its signature and its results. Nothing changes for the game at
  its next pin bump.
- **Other 2D games:** many tactics and board games move eight ways (a
  king's step). Roguelikes do too; Nick added them on 2026-10-20
  (`docs/decisions.md`), parked until Visions of Shuyi launches, and
  this ticket is the grid kit's half that 2119 and 2735 build on when
  they are unparked. Any grid game wants "walk from here to there" in
  one call: a farming game's villager walking to the shop, a puzzle
  game's hint. Today a game writes A* itself, or runs a full
  `reachable` to read one path.
- **The end goal** (2026-10-19): an agent making a grid game finds
  `find_path` in the docs and needs one line.

Integers only. A diagonal's cost comes from whole-number weights the
game picks (10 and 14 for octile, 1 and 1 for a king's step) times the
tile's cost. No square roots and no floats (2015's float ban).

## Nick input

None.

## Scope

**In:**
- **`shuyi_core::grid`** (`crates/core/src/grid.rs`), additions only.
  `Dir`, `Pos::step` and `neighbors4` don't change:
  - `Dir8`: `Right`, `DownRight`, `Down`, `DownLeft`, `Left`, `UpLeft`,
    `Up`, `UpRight`, with `Dir8::ALL` in that order (clockwise from
    `Right`, as `Dir::ALL` is), `delta()`, `is_diagonal()` and
    `From<Dir> for Dir8`. The same derives as `Dir`. It is a closed set,
    so it stays exhaustive (2013's rule);
  - `Pos::step8(self, dir: Dir8) -> Pos` and
    `Pos::chebyshev(a, b) -> u32`;
  - `Grid::neighbors8(&self, pos)`: the in-bounds neighbours in
    `Dir8::ALL` order, with no corner rule (it knows no costs). 2119
    counts a tile's neighbours with it.
- **`Topology`**, in a new file `crates/core/src/path/topology.rs`,
  re-exported from `path` and the crate root:
  - `enum Topology { Square4, Square8(Diagonals) }`, `Square4` the
    default. `Topology`, `Diagonals` and `Corners` each derive `Debug`,
    `Clone`, `Copy`, `PartialEq`, `Eq`, `Hash`, `Serialize` and
    `Deserialize`. `Topology` is `#[non_exhaustive]`, because 2121
    (parked) adds hex grids as a third;
  - `Diagonals { straight: u32, diagonal: u32, corners: Corners }`, with
    two constants, `OCTILE` (10, 14, `BothOpen`) and `KING` (1, 1,
    `BothOpen`), and `with_straight`, `with_diagonal` and `with_corners`.
    No `new(straight, diagonal, corners)`: its two neighbouring `u32`s
    break ADR-0151 (settled by doc: ADR-0151 §1, a type with no field a
    game must choose starts from a constant). A
    weight of 0 counts as 1 wherever a weight is read, since a saved
    `Diagonals` can hold 0;
  - `Corners`: `BothOpen` (the `Default`: a diagonal step only when
    both straight tiles beside it are open, 2709's "no cutting
    corners"), `OneOpen` (at least one) and `Always`. A tile is open
    when the cost function answers `Some` for it. Four-way is
    `Topology::Square4`, so there is no `Never`;
  - `Topology::steps(self, from: Pos, open: impl Fn(Pos) -> bool) ->
    impl Iterator<Item = (Pos, u32)>`: each tile one step away that
    `open` answers `true` for, and the step's weight, in `Dir8::ALL`
    order. `Square4` gives only the straight steps, which is
    `Dir::ALL`'s order, each of weight 1. A diagonal also needs its two
    corner tiles open as its `Corners` rule says. Bounds are `open`'s
    job;
  - `Topology::step_weight(self, from, to, open) -> Option<u32>`: the
    weight of one step, or `None` when `to` isn't one step away, `open`
    answers `false` for it, or the corner rule forbids it, so it always
    agrees with `steps`. A game's rules check their own moves with it
    (a `Move(Dir8)` command, say);
  - `Topology::distance(self, a, b) -> u32`: the least total weight
    from `a` to `b` on an open map. `Square4` is Manhattan. `Square8` is
    `straight × (hi − lo) + min(diagonal, 2 × straight) × lo`, where
    `lo` and `hi` are the smaller and larger of `|dx|` and `|dy|`: that
    is Chebyshev with `KING` and octile with `OCTILE`. It saturates.
    Where `diagonal < straight`, two diagonals zig-zag past a straight
    step, so `straight` there is `min(straight, diagonal)`: still the
    formula above whenever `diagonal ≥ straight`, and never more than a
    path's cost otherwise (settled by agent, found by the lower-bound
    property test with weights 7 and 1);
- **The searches take a topology** (`crates/core/src/path.rs`):
  - `reachable_on(topology, width, height, start, budget, cost) ->
    Reach` and `flow_field_on(topology, width, height, goals, cost) ->
    Grid<Option<u32>>`. `reachable` and `flow_field` call them with
    `Topology::Square4` and keep their signatures;
  - the private `search` (renamed `dijkstra`, as `search` is now the
    generic A*) takes the topology and walks `Topology::steps`
    instead of `Dir::ALL`, with `open` as "in bounds and `enter` answers
    `Some`". A step costs its weight times what it costs today
    (`leave(a) + enter(b)`), checked: a cost past `u32::MAX` is no step,
    as now. So a corner tile is open when `enter` answers `Some`, which
    is right for both callers (`reachable`'s `enter` is the cost
    function; `flow_field`'s is `cost(pos).map(|_| 0)`). A corner of two
    in-bounds tiles is always in bounds;
  - with `Square4` every weight is 1, so every result is today's: every
    test in `crates/core/src/path/tests.rs` passes unchanged;
  - `Reach::path_to` works for every topology (it follows `prev`).
- **Point-to-point paths**, in a new file `crates/core/src/path/find.rs`,
  re-exported from `path` and the crate root:
  - `find_path(width, height, from, to, options: PathOptions, cost) ->
    Option<TilePath>`;
  - `PathOptions { topology, least_cost: u32, partial: bool }`, whose
    `Default` is four-way, a least cost of 1 and no partial path, with
    `with_topology`, `with_least_cost` and `with_partial` each returning
    a changed copy. `cost` is the cost function of `reachable`;
  - `TilePath { tiles: Vec<Pos>, cost: u32, reached: bool }`: the
    tiles from `from` to the last one, both included, and the cost as
    `reachable_on` counts it;
  - A* with the heuristic `least_cost × topology.distance(tile, to)`.
    `least_cost` is the least any tile costs to enter (1 for most
    games). With 0 the search is a Dijkstra that stops at the goal. A
    game whose tiles cost less than its `least_cost` still gets a valid
    path, but maybe not the cheapest; the docs say so;
  - deterministic: the queue is ordered by `(f, h, y, x)`, smallest
    first, where `f = g + h`, `h` saturates at `u32::MAX` and `f` is
    counted in `u64`, so it never overflows; a tile's
    predecessor changes only for a strictly cheaper `g`; each tile is
    expanded once. With `least_cost` at most every tile's cost the
    heuristic is consistent, so an expanded tile's cost is final. These
    rules go in the module docs beside the Dijkstra's. With `h = 0` and
    no goal, `(f, h, y, x)` is the Dijkstra's `(cost, y, x)`, so
    `find_path` may share `search`'s loop rather than copy it, as long
    as every result above holds;
  - it stops when `to` is expanded;
  - `None` when `from` is off the grid, or when `to` can't be reached
    and `partial` is off;
  - **a partial path:** with `partial` on and `to` out of reach (or off
    the grid), the path ends on the expanded tile nearest `to` by
    `topology.distance`, then the cheapest, then the smallest `(y, x)`,
    with `reached: false`. That may be `from` alone.
- **Docs:**
  - the module docs of `path.rs`: its *Rules* cover steps per topology,
    weights, the corner rule, A*'s order and partial paths, with a doc
    test of an eight-way `find_path` round a wall;
  - `crates/core/src/lib.rs`: its doc comment, and re-exports of
    `Dir8`, `Topology`, `Diagonals`, `Corners`, `PathOptions`,
    `TilePath`, `find_path`, `reachable_on` and `flow_field_on`;
  - `shuyi-core`'s row in `README.md` ("grid (four- or eight-way),
    paths, turns");
  - the docs of `MapScene::path` (`crates/ui/src/grid/scene.rs`) and
    `path_overlays` say they draw four-way steps. Docs only; drawing a
    diagonal is 2374's, under *Out*.
- **Public types (ADR-0039):** `Topology`, `Diagonals`, `Corners`,
  `PathOptions` and `TilePath` are `#[non_exhaustive]` (fields stay
  public to read), with the constructors, constants, `Default` and
  `with_*` methods above. `Dir8` stays exhaustive, a closed set.
- **A pinned path:** a unit test pins one eight-way `find_path` on a
  fixed map (its tiles and cost). CI's `test` job runs it on x64 and
  ARM64. **From 2116 (done):** its `determinism` job also runs
  `shuyi-core`'s tests on wasm32, so the test runs there too, with
  nothing more to add.
- **From 2004 (done)** (guides): add a paragraph to
  `docs/guides/top-down-grid.md`'s *What it uses*: four-way by default,
  eight-way with `Topology::Square8`, and `find_path`. Its Rust block is
  the `shuyi` crate's doc test: keep it passing, and drop `2117` from its
  `Tickets:` line.
- **Either order with 2709** (parked, RTS paths): if 2709 is done, make
  `shuyi_rts::paths` take its eight directions, step costs, corner rule
  and octile heuristic from `shuyi_core` (`Dir8`,
  `Topology::Square8(Diagonals::OCTILE)`, `Topology::steps`,
  `step_weight` and `Topology::distance`), delete its own copies, and
  keep its tests passing unchanged. If not, nothing to do (2709 takes
  them from `shuyi_core`).
- **What changes for the game:** nothing. New items only. Say so in
  the PR.

**Out (do not do):**
- drawing a diagonal step in the path arrow, steering the cursor in
  eight directions (a diagonal must be an action, and a Playdate's
  d-pad has four: the `input-actions` skill), and an eight-way choice
  in the grid template: 2374 does them, blocked by this ticket;
- jump-point search, inexact (weighted) heuristics, Euclidean distance,
  a cap on the tiles searched, and cached paths: each one when a
  measurement on a real map asks for it;
- a search that stops after a number of tiles expanded and resumes on
  the next call (work units): 2710 (parked, blocked by this ticket)
  adds it to `shuyi_core::path` under `flow_field_on`, so its flow
  fields stay one Dijkstra;
- hex grids (2121 and 2740, parked), field of view (2120, parked),
  level generators (2119, parked) and the roguelike example (2735,
  parked);
- paths for free movers (2106), eight-way free movers in `Fx` (1122)
  and routes over portals (2709);
- searches over game states (2112, 2113);
- changing `Dir`, `reachable`, `flow_field` or `neighbors4`.

**One generic search** (the redundancy sweep of 2026-11-28): the A* loop is
`pub fn search<N: Ord + Copy, C: Ord + Add<Output = C> + Copy +
Default>(start: N, goal: N, neighbours, heuristic) -> Found<N, C>`, with
`neighbours(n, g)` told the cost `n` is expanded at, in
`shuyi_core::path` (not at the crate root, where `search` is the level
solver's module). It is generic over the node and the cost; its queue is
ordered by `(f, h, n)`, so ties are broken by `N`'s order. `C::default()`
is the start's cost of nothing (settled by agent: `Add` alone has no
zero; `u32`, `u64` and `Fx` all give 0). `Found` (`#[non_exhaustive]`,
private fields) answers `reached`, `expanded` (in order), `cost` and
`path_to` of an expanded node, which a partial path needs. `find_path`
wraps it with its tiles ordered by `(y, x)` and its costs counted in
`u64`, so `f = g + h` never overflows and a path past `u32::MAX` is out
of reach as `reachable_on` counts it (settled by agent). The grid's
Dijkstra under `reachable_on` and `flow_field_on` stays its own loop
over a `Grid` (several sources, a budget, `leave` and `enter` costs),
renamed `dijkstra`. 2106's navigation mesh (fixed-point costs), 2709's
portal graph and 2744's automap route call `search` rather than writing
their own.

**The prelude** (settled by agent, ADR-0161): a game names nothing
deeper than a prelude, and `shuyi_core::prelude` holds the grid's
positions and paths, so the new items join it beside `reachable` and
`flow_field`.

**Either order with 2106 and 2744:** if one is done, move its own A*
onto `search`. If not, nothing to do (they call `search`, their clauses
say so).

## Implementation steps

1. Read `crates/core/src/grid.rs`, `crates/core/src/path.rs` and
   `crates/core/src/path/tests.rs` (its `Costs` maps and brute-force
   references), and ADR-0039.
2. Add `Dir8`, `Pos::step8`, `Pos::chebyshev` and `Grid::neighbors8`,
   with tests.
3. Write `Topology`, `Diagonals` and `Corners` with `steps`,
   `step_weight` and `distance`.
4. Make `search` take a topology, and add `reachable_on` and
   `flow_field_on`. Run the existing tests unchanged.
5. In `path/tests.rs`, add `brute_reach_on` and `brute_flow_on`: the
   brute-force references relaxed over `Topology::steps`. Leave
   `brute_reach`, `brute_flow` and the existing tests as they are, so
   they still run unchanged. Add the property tests below.
6. Write `find_path` and its tests.
7. Write the docs and re-exports, do the either-order items, and run
   the gates.

**Size:** about 600 to 750 changed lines with tests. If the diff runs
long, step 6 (`find_path`, `PathOptions`, `TilePath`, `find.rs` and
their tests) moves to a follow-up ticket of the same milestone (the
`write-ticket` skill), added to 2121's `blocked_by` (its hex paths use
`find_path`), and the completion notes say so.

## Acceptance criteria

- [x] Every existing test in `crates/core` passes unchanged, and
      `reachable` and `flow_field` are `reachable_on` and
      `flow_field_on` with `Topology::Square4`.
- [x] The costs of `reachable_on` and `flow_field_on` equal
      `brute_reach_on` and `brute_flow_on` for `Square4`, and for
      `Square8` with each `Corners` rule and both `OCTILE` and `KING`
      (property test).
- [x] With `Corners::BothOpen`, no path cuts a corner: both straight
      tiles beside every diagonal step of a `path_to` or `find_path`
      result are open (property test).
- [x] `find_path`'s cost equals `reachable_on(…, u32::MAX, …).cost(to)`
      whenever `least_cost` is at most every tile's cost, in both
      topologies, and its tiles are steps of the topology whose costs
      add up to its `cost` (property test).
- [x] With `partial` on and the goal out of reach, the path ends on a
      reachable tile with `reached: false`, and no reachable tile is
      nearer the goal by `topology.distance`. With the goal in reach,
      `partial` changes nothing and `reached` is `true` (property test
      against `reachable_on`).
- [x] The ties of a hand-made open room come out in the documented
      order, and the same call gives the same path twice.
- [x] On an open 100 × 100 map, in both topologies, `find_path` from
      corner to corner asks the cost function about fewer distinct
      tiles than `reachable_on` does (a cost function that records the
      tiles it is asked about).
- [x] `step_weight` agrees with `steps` for every pair of tiles within
      two steps of each other, and `distance` is never more than the
      cheapest path's cost when every tile costs 1 (property tests).
- [x] `shuyi-core` still builds for `thumbv7em-none-eabihf`, and has no
      float in the new code (2015's float ban passes).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `Dir8`'s deltas and order; `neighbors8` at a corner and in the
  middle; each `Corners` rule on a diagonal between two walls, one wall
  and none; `distance` for `Square4`, `KING`, `OCTILE` and a diagonal
  weight over twice the straight one; `find_path` from a tile to
  itself, from off the grid, to off the grid with and without
  `partial`, and with `least_cost` 0; the pinned path.
- Property: the criteria above, over the random `Costs` maps of
  `path/tests.rs`.
- Doc test: the eight-way `find_path` in the module docs.

## Completion notes

Done as scoped, in one PR:

- `shuyi_core::grid`: `Dir8` (closed, in `tools/exhaustive.ron` with
  its reason), `Pos::step8`, `Pos::chebyshev`, `Grid::neighbors8`.
- `path/topology.rs`: `Topology` (`Square4`, the default, and
  `Square8(Diagonals)`), `Diagonals` (`OCTILE`, `KING`, `with_*`),
  `Corners` (`BothOpen`, the default, `OneOpen`, `Always`), with
  `steps`, `step_weight` and `distance`.
- `path.rs`: the private Dijkstra (now `dijkstra`) walks the topology's
  steps; `reachable_on` and `flow_field_on`, which `reachable` and
  `flow_field` call with `Square4`.
- `path/find.rs`: the generic A* `search` (with its `Found`), and
  `find_path` with `PathOptions` and `TilePath`, partial paths
  included.
- Docs: `path.rs`'s module docs (the rules, with the eight-way doc
  test round a wall), `lib.rs` (its doc comment, the re-exports and the
  prelude), `README.md`'s row, `MapScene::path` and `path_overlays`
  (four-way steps; 2374 draws diagonals), `docs/guides/top-down-grid.md`
  (*Four-way or eight-way*, `2117` off its `Tickets:` line) and the
  skill pack's grid table (`skills/shuyi-stage-grid/SKILL.md`).
- Tests: the brute-force references `brute_reach_on` and
  `brute_flow_on` in `path/tests.rs`, and the new tests in
  `path/tests/eight.rs` and `path/tests/find.rs`: every criterion's
  property test, the unit tests the ticket lists, the pinned path
  (64, along the top row and down at the first diagonal that cuts no
  corner), and a guard that the searches ask the cost function about a
  tile once as they step onto it, never about one already expanded.

Deviations (each written into the scope above):

- `Diagonals` has no `new(straight, diagonal, corners)`: two
  neighbouring `u32`s break ADR-0151. It starts from `OCTILE` or `KING`
  with `with_straight`, `with_diagonal` and `with_corners`.
- `distance` with a diagonal lighter than a straight step: the ticket's
  formula then overestimates (two diagonals zig-zag past a straight
  step), so the heuristic wasn't admissible. The lower-bound property
  test found it at weights 7 and 1. `straight` there is
  `min(straight, diagonal)`; whenever `diagonal ≥ straight`, the
  ticket's formula is unchanged.
- `search` needs `C: Default` for the start's cost of nothing, and
  returns `Found`, which a partial path reads (its expanded nodes, their
  costs and paths). It lives at `shuyi_core::path::search`, not at the
  root, where `search` is the level solver's module.
- `find_path` counts `g` and `f` in `u64`, so `f` never overflows (the
  ticket asked `f` to saturate), and queues no step past `u32::MAX`:
  `search` tells `neighbours` the cost it expands a node at, so a goal
  past the limit can't end the search on a tie before a tile at the
  limit beside it is expanded (CodeRabbit found it on #903;
  `a_goal_past_u32_max_doesnt_end_the_search` pins it). With tiles
  cheaper than `least_cost`, a path near `u32::MAX` may then be missed:
  each tile is expanded once, maybe by a dearer way, and the docs say
  so.
- The new items joined `shuyi_core::prelude` beside `reachable` and
  `flow_field` (ADR-0161: a game names nothing deeper than a prelude).
  `PathOptions::DEFAULT` was added beside `Default`, for `const` items.
- One line in `path/tests.rs`, `use crate::grid::{Dir, Dir8};`: its
  tests reached `Dir` through `path.rs`'s imports, which no longer
  name it. No test changed.
- A crate-private `Topology::steps_by` hands the searches what the cost
  function answered, so four-way `reachable` and `flow_field` ask it
  about exactly the tiles they asked before, in the same order (the
  guard test above), and `find_path` asks once a tile too.

Either-order items: 2709, 2106 and 2744 are parked and not done, so
nothing moved; their clauses now say they call `search` and the
topology.

The game: searched its checkout (`D:\tactical-rpg`, `origin/main` at
`ebf98f30`) for each new name and for glob imports of the core's
prelude: it defines none of them and globs no core prelude, so nothing
in the game changes. `gh search code` was rate-limited at the time.

Size: 1,751 counted lines, step 6 (`find_path` and its tests, about
680 lines) was finished and tested past the split point, and the module
docs' eight-way `find_path` example this ticket asks for needs it.

Follow-ups: none
No break.
Book: none, the book names no path function (not `reachable` nor `flow_field` either); eight-way moves and `find_path` are in the guide (`docs/guides/top-down-grid.md`) and the skill pack's grid table, beside the grid kit's other searches.
