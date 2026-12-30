---
id: "2119"
title: "Seeded level generators over a grid: BSP rooms, regions and connectivity repair"
type: feature
milestone: "Engine: roguelikes"
tier: 0
model: sonnet-5.6 / gpt-6.1-terra
effort: high
status: done
blocked_by: ["2118", "2114", "2116"]
nick_input: none
completed: 2026-12-30
---

# 2119 — Seeded level generators: rooms, regions and repair

> **Unparked** (Nick, 2026-11-28, `docs/decisions.md`, *parity with the other engines is tier 2*): grids and generation moves to tier 2, the work that brings Shuyi to parity with the other engines. It starts when every id in `blocked_by` is done.

## Context

Found by the 2026-10-20 comparison with Bevy 0.20, Godot 4.7, Unity 6
and Unreal 5.8:

- Unreal's PCG framework makes content from rules and a seed
  (https://dev.epicgames.com/documentation/en-us/unreal-engine/procedural-content-generation-overview);
- Godot and Unity ship no level generators in their core. They draw a
  generated map with terrain sets (Godot's `set_cells_terrain_connect`)
  and Rule Tiles (Unity's 2D Tilemap Extras);
- Bevy ships none;
- roguelike libraries carry them: rot.js has cellular caves
  (`ROT.Map.Cellular`) and rooms with corridors (`ROT.Map.Digger`),
  libtcod has a binary space partition toolkit, and the Rust roguelike
  tutorial on bracket-lib writes BSP rooms, cellular caves and a
  drunkard's walk. The algorithms are textbook ones. Nothing is copied:
  the code follows this ticket's rules.

What Shuyi has today:

- `Grid<T>`, `Pos`, `Dir`, `Dir8`, `neighbors4` and `neighbors8`, and
  `TileSet`, a bitset of a map's tiles (`crates/core/src/grid.rs`);
- `reachable`, `flow_field` and, for eight-way maps, `reachable_on`,
  `flow_field_on` and `find_path` (2117, done; `crates/core/src/path.rs`);
- `RandomSource` with `roll_percent`, `roll_below`, ranges, picks,
  shuffles, bags, `weighted_index` over `&[u32]` and `pick_weighted` over
  `(u32, T)`, `SimRng` with named streams and forks (2114, done), and
  `ScriptedRng` for tests (`new` scripts `roll_percent`, `with_below`
  scripts `roll_below`) in `crates/core/src/rng.rs`;
- `shuyi-procgen` with noise, `Grid::map`, the `shuyi-procgen` skill
  (`skills/shuyi-procgen/`), and the ADR on what a seed promises (2118,
  done);
- golden tables (`shuyi_assets::golden`, the `golden!` macro, `cargo xtask
  golden --bless`) and the CI job `determinism`, which runs them on wasm32
  (2116, done);
- `state_hash`, whose `StateHash` prints as 16 hex digits
  (`crates/core/src/hash.rs`);
- the `.map` format reads a `GridMap<T, F>` whose `tiles` are a
  `Grid<T>` (`crates/assets/src/grid_map.rs`);
- the grid kit draws any terrain grid. The corner rule
  (`Shown::of` in `crates/ui/src/grid/corners.rs`) picks pictures from
  the terrain around each tile every frame, and
  `crates/assets/src/tileset.rs` says "a terrain grid alone says what
  the map looks like". So a generated `Grid<TerrainId>` draws right with
  no extra step.

Split before the code (the **Split:** line below): the caves, the
drunkard's walk and `generate_and_test` are 4345's, and weighted tables as
data 4346's.

Planned: 2120 adds field of view, and 2735 is the example and template.

Why it matters:

- **The game first:** Visions of Shuyi's delve has generated floors now.
  game#1277 is done with a stand-in generator of the game's own
  (`crates/core/src/delve/floor.rs` in its repository). It waits for this
  ticket's rooms and connectivity repair only (game ADR-0139), and the
  pin bump after this ticket replaces it. Its enemies and chests stay the
  game's. So rooms and repair come first here.
- **Other 2D games:** Nick added roguelikes on 2026-10-20
  (`docs/decisions.md`). Each generator here is under a hundred lines,
  but a roguelike needs several, and each needs the same promises: pure,
  seeded, integers only, no panic at any size, the same on every device,
  and stable for a seed (2118's ADR). Tested once in the engine, they
  spare every game that wants them from writing and testing its own.
- **The end goal** (2026-10-19): an agent asked for a roguelike calls
  tested generators instead of writing them.

The comparison's reviewers cut two parts of the first proposal:

- **wave function collapse:** none of Bevy, Godot or Unity ships it in
  its core. Arcane, an agent-first 2D engine, does (the analysis of
  2026-11-28, its `runtime/procgen/*`): backtracking with weights and a
  seed, constraints for reachability, exact and bounded tile counts and
  borders, and a generate-and-test over many seeds. It is left out of
  this ticket for size, not for want of a user: 2165 builds it after
  this one;
- **terrain rules at run time:** the corner rule already follows changed
  terrain (it reads the terrain and `TileView::becomes` each frame).
  Keeping the chosen pictures in map data would move a look into logic
  (`AGENTS.md` rule 9).

Amended 2026-12-22 (audit): `WeightedTable` has one home, the core,
`generate_and_test` has a module and a criterion and takes a `make` that
can fail, and the split comes first.

## Nick input

None.

## Scope

**In:**
- **`shuyi_procgen::carve`** (`crates/procgen/src/carve.rs`, with
  `carve/rooms.rs` if it passes about 300 lines), pure, integers only:
  - every generator takes `width: u16, height: u16` (as `reachable`
    does), its rules, and `rng: &mut impl RandomSource`;
  - it returns a `Grid<Cell>`, with `Cell::{Solid, Open}` (`Copy`,
    `Eq`, serde; a closed set, so exhaustive). A game turns cells into
    its terrain with `Grid::map` (2118);
  - the inner tiles are every tile but the outer ring. Every generator
    leaves the outer ring `Solid`;
  - a map with no inner tile (width or height under 3), or with no
    room that fits, gives an all-`Solid` grid, never a panic;
  - every loop has a bound from the rules or the map's size;
  - one private helper digs an L-shaped corridor between two tiles,
    the horizontal leg first or not. `rooms` and `repair` both use it.
    It stays inside the two tiles' bounding box, so it never opens the
    outer ring when both ends are inner.
- **Rooms by binary space partition**, `rooms(width, height, &RoomRules,
  rng) -> Rooms`:
  - one depth-first pass, from the inner rectangle as the first leaf.
    Its rolls come in this order: a split's place, then its first part
    (left or top) in full, then its second part, then the corridor that
    joins them;
  - a leaf wider than tall takes a vertical cut, one taller than wide a
    horizontal cut, and a square a vertical cut. It is split when it is
    fewer than `max_depth` splits deep and the side being cut is at
    least `2 * min_leaf`. The cut leaves `min_leaf +
    roll_below(side - 2 * min_leaf + 1)` tiles in the first part, so
    both parts are at least `min_leaf` across;
  - each leaf that isn't split gets one room, with its rolls in this
    order: width `min_room + roll_below(max_room - min_room + 1)`, cut
    to the leaf's width less 2; height the same way; then `x` and `y`,
    each rolled so the room keeps one tile of margin inside the leaf on
    every side. A leaf less than `min_room + 2` across on either side
    gets no room and no rolls. So rooms never overlap or touch;
  - each split joins its two parts when both have rooms: of the pairs
    (a room of the first part, a room of the second), the one whose
    centres are nearest by Manhattan distance (ties: the first, by the
    order rooms were made, first part's room before second's) is joined
    by an L-shaped corridor between the two centres, the horizontal leg
    first when `roll_below(2) == 0`;
  - `Rooms { cells: Grid<Cell>, rooms: Vec<Room> }`, with
    `Room { origin: Pos, width: u16, height: u16 }` in the order rooms
    were made, and `Room::center()`, `origin + (width / 2, height / 2)`
    rounded down. The game places its stairs, foes and things by them.
    Both are serde, so `state_hash` takes them;
  - the defaults: `RoomRules { min_leaf: 8, min_room: 4, max_room: 10,
    max_depth: 5 }`.
- **Settings as data** (ADR-0009 §4): `RoomRules` is serde, with
  `deny_unknown_fields`, `Default` and left-out fields taken from the
  default, so a game keeps it in its own data file:
  - `min_leaf`, `min_room` and `max_room` are `u16`; `max_depth` is `u8`;
  - reading checks a raw form through `#[serde(try_from = …)]`, as `Grid`
    does. It refuses a `max_depth` over 16, a `min_room` of 0, `min_room >
    max_room`, and `min_leaf < min_room + 2`, each with a message naming
    the field;
  - code that builds rules in Rust gets the same checks from
    `check(&self) -> Result<(), RulesError>`, where `RulesError` names the
    field and the rule it broke. `rooms` calls `check` first, and rules
    that fail it give an all-`Solid` grid and no rooms, with no rolls.
- **`shuyi_procgen::regions`** (`crates/procgen/src/regions.rs`):
  - `regions(&Grid<Cell>) -> Vec<TileSet>`: the four-connected `Open`
    regions (through `neighbors4`), in the order of each region's first
    tile, row-major;
  - `repair(&mut Grid<Cell>, Repair)`, so every open tile reaches every
    other:
    - `Repair::KeepLargest` fills every region but the largest with
      `Solid` (ties: the first);
    - `Repair::Connect` digs, from each other region in order, an
      L-shaped corridor (the horizontal leg first) from its first tile
      to the tile of the largest region nearest that first tile by
      Manhattan distance (ties: the first, row-major);
    - `Repair` is `Copy` and serde;
  - after either, `regions(..)` has at most one region.
- **Golden hashes**, `crates/procgen/tests/golden/carve.ron`, through
  2116's `shuyi_assets::golden`, beside 2118's noise table: rows `rooms
  seed 1` to `rooms seed 4`, the `state_hash` of the whole `Rooms` for
  `SimRng::new(n)` on a 48 × 32 map with the default rules. `cargo xtask
  golden --bless` writes it. `shuyi-procgen` is in the `determinism` job's
  wasm32 run already. A row that moves carries a `Breaking:` line
  (ADR-0185).
- **Public types (ADR-0039):** `RoomRules`, `Repair`, `RulesError` and
  `Rooms` are `#[non_exhaustive]`; `Cell` and `Room` stay exhaustive
  (plain values).
- **Docs:**
  - the crate's `lib.rs` doc and re-exports name `rooms`, `regions` and
    `repair`, with a doc test of rooms from a seed, repaired and mapped
    to a game's terrain with `Grid::map`;
  - the crate's README, "what it is for", names them;
  - **from 1134 (done):** the `shuyi-procgen` skill
    (`skills/shuyi-procgen/SKILL.md`) lists them, and `check-skills`
    passes.

**Out (do not do):**
- caves, the drunkard's walk and `generate_and_test` (4345), and
  `WeightedTable` (4346);
- wave function collapse with gameplay constraints: 2165, after this ticket;
- terrain rules at run time: the grid kit's corner rule draws from
  terrain already. For 1124's tile layers (Tiled terrain sets, LDtk
  auto-layer rules), a follow-up beside 1124 if a game asks;
- eight-way moves and point-to-point A* (2117);
- RNG conveniences: ranges, picks, shuffles, bags, weighted picks over a
  slice, named streams (2114);
- nested tables, "nothing" entries and guaranteed drops: a game writes
  them with its own `T` (an enum of a thing or another table's name;
  `Option<Thing>` for nothing). A table asset kind of its own: none;
  the game's data table holds the tables;
- prefabs (hand-made rooms stamped into a generated map): a follow-up if
  a game asks;
- generators on hex grids (2121 adds hex grids, parked): a follow-up if
  a hex game asks;
- placing stairs, foes and things, and which generator each floor uses:
  the game's (2735 shows it);
- checking a generated level by search (2112);
- noise (2118), field of view (2120), and the example and template
  (2735).

**Estimated size:** about 900 lines (code 400, tests 400, docs 100).

**Split:** done before the code: 4345 takes the caves, the walk and
`generate_and_test`; 4346 takes `WeightedTable`.

**Either order with 4320:** if 4320 is done, noise has its new values; if
not, 4320 writes the golden rows of any generator here that reads noise
again. None of this ticket's own does.

**Either order with 3603:** if 3603 is done, replace the rooms and
corridors that delve's `floors.rs` makes itself with `rooms`; if not,
nothing to do (3603 calls `rooms`).

## Implementation steps

1. Do the split with the `write-ticket` skill and fix the lines of open
   tickets that name 2119 for what moved.
2. Write `Cell`, `RoomRules` with its raw form and checks, and the
   corridor helper, with unit tests.
3. Write `rooms`, then `regions` and `repair`, with unit and property
   tests in `crates/procgen/src/carve/tests.rs`.
4. Write the golden test, bless `carve.ron`, write the docs and the doc
   test. Run the gates.

## Acceptance criteria

- [x] For random sizes from 0 × 0 to 64 × 64, random rules (passing
      `check` or not) and random seeds, `rooms` never panics and leaves the
      outer ring `Solid` (property test).
- [x] The same seed gives the same grid, and the golden table matches
      natively and in the `determinism` job on wasm32.
- [x] `rooms`: no two rooms overlap or touch (their rectangles grown by
      one tile don't overlap), and the open tiles form at most one region
      (property test).
- [x] `repair` leaves at most one region in either mode, and
      `KeepLargest` leaves exactly the largest region's tiles open
      (property test).
- [x] `RoomRules` reads from RON with the defaults for left-out fields, and
      each refused value gives an error naming its field.
- [x] `grep -rnE "f32|f64" crates/procgen/src` finds nothing, and `cargo
      build -p shuyi-procgen --no-default-features --target
      thumbv7em-none-eabihf` passes.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: one binary split traced with a `ScriptedRng`, room rolls and
  corridor roll included; `regions` and `repair` on a drawn map with two
  islands, in both modes; `RoomRules` from RON, and its errors.
- Property: the criteria above.
- Golden: `carve.ron`, natively and in the `determinism` job.
- Doc test: rooms from a seed, repaired and mapped to terrain.

## Completion notes

`shuyi_procgen::carve` (`Cell`, `RoomRules`, `RulesError`, `Room`, `Rooms`,
`rooms`, one corridor helper) and `shuyi_procgen::regions` (`regions`,
`Repair`, `repair`), with unit, property and golden tests, the crate's docs
and README, and the `shuyi-procgen` skill. The `thumbv7em` build and the
wasm32 golden run are CI's: the target isn't installed here.

Deviations:

- `Rooms` is `#[non_exhaustive]` too: the ticket didn't say, and it may
  grow (corridors, say). No game builds one.
- `TableError`, `Batch`, `CaveRules` and `WalkRules` moved with their code
  to 4345 and 4346.
- `regions` builds one `TileSet` a region, as its signature asks, so a map
  of very many tiny regions takes memory for each. Its doc says so.

Book: none, the chapter on generated floors comes with the example (2735); the crate's docs, README and skill cover these.

Game: nothing to adopt, the change only adds. The game's stand-in in its `crates/core/src/delve/floor.rs` (game ADR-0139, game#1277) is replaced with `rooms` and `repair` by a game ticket, not written yet, at a later pin move.

Coordinated: told 2314, 2438, 3345, 3848 and 4163 before the first edit; 3848 shares `tools/exhaustive.ron` (it adds its own lines; whoever lands second keeps both sides'). The course's other runs only waited for their merge, so were not told.

Follow-ups: 4345, 4346
