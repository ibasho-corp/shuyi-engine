---
id: "4345"
title: "Seeded generators, part two: cellular caves, a drunkard's walk, and generate and test"
type: feature
milestone: "Engine: roguelikes"
tier: 0
model: sonnet-5.6 / gpt-6.1-terra
effort: high
status: todo
blocked_by: ["2119"]
nick_input: none
completed:
---

# 4345 — Seeded generators, part two: cellular caves, a drunkard's walk, and generate and test

> **For 0.4.0** (Nick, 2026-12-31, `docs/decisions.md`, D-2026-12-31.5): the roguelike example (2735) needs it.

## Context

Split from 2119 (its **Split:** line). 2119 wrote `shuyi_procgen::carve`
(`Cell`, `RoomRules`, `rooms`, `RulesError`, the corridor helper) and
`shuyi_procgen::regions` (`regions`, `repair`); these are the parts the
game doesn't wait for. A seed's maps are frozen (ADR-0185). The algorithms
are textbook ones (rot.js, libtcod, bracket-lib); nothing is copied.

## Nick input

None.

## Scope

**In:**
- Each generator here keeps 2119's rules, in `carve` (split it into
  `carve/` files past about 300 lines; it is past that already, so put
  each new generator in its own file): it takes `width: u16, height: u16`,
  its rules and `rng: &mut impl RandomSource`; returns a `Grid<Cell>`;
  leaves the outer ring `Solid`; gives an all-`Solid` grid for a width or
  height under 3 or rules that fail `check` (no draws), and never panics.
- **Cellular caves**, `caves(width, height, &CaveRules, rng) ->
  Grid<Cell>`:
  - each inner tile, row-major, takes one `roll_percent()` and starts
    `Solid` when the roll is below `fill_percent`;
  - then `steps` rounds, each computed from the round before, over the
    inner tiles only. A tile counts how many of its eight neighbours are
    `Solid` (a tile off the map counts as `Solid`):
    - an `Open` tile turns `Solid` at `solid_at` or more;
    - a `Solid` tile stays `Solid` at `stay_solid_at` or more, and opens
      otherwise;
  - the defaults: `CaveRules { fill_percent: 45, steps: 4, solid_at: 5,
    stay_solid_at: 4 }`;
  - the eight neighbours: `Grid::neighbors8` (from 2117, done; in-bounds
    only, so the neighbours it leaves out are off the map and count as
    `Solid`).
- **A drunkard's walk**, `walk(width, height, &WalkRules, rng) ->
  Grid<Cell>`:
  - one walker starts at `start`, or at `(width / 2, height / 2)` when
    it is `None`, and opens its tile. A `start` outside the inner tiles
    is moved to the nearest inner tile (each coordinate clamped);
  - each step rolls one of `Dir::ALL` with `roll_below(4)`. The walker
    moves only when the next tile is an inner tile, and opens it. A step
    that doesn't move still counts;
  - it stops when `open * 100 >= inner * open_percent` (`open`: the open
    tiles, `inner`: the inner tiles), or after `max_steps` steps;
  - the defaults: `WalkRules { open_percent: 40, start: None,
    max_steps: 100_000 }`.
- **Settings as data** (ADR-0009 §4), as `RoomRules`: `CaveRules` and
  `WalkRules` are serde with `deny_unknown_fields` and defaults, read
  through a raw form that checks, and have `check(&self) -> Result<(),
  RulesError>`. `fill_percent`, `solid_at`, `stay_solid_at`, `steps` and
  `open_percent` are `u8`, `start` is `Option<Pos>`, `max_steps` is
  `u32`. A percent over 100 and a neighbour count over 8 are refused,
  naming the field.
- **Generate and test** (`shuyi_procgen::batch`,
  `crates/procgen/src/batch.rs`): `generate_and_test(seeds: Range<u64>,
  make: impl Fn(u64) -> Result<Grid<T>, String>, test: impl Fn(&Grid<T>)
  -> Result<(), String>) -> Batch`. `Batch` holds the pass count, the
  first failing seeds with their reasons (at most a constant the module
  names), and the `state_hash` of each passing grid, in seed order. A
  `make` that fails is a failing seed with its reason, so a generator
  that can give up (2165's) plugs in. The test may be
  the level solver (2112, `solve`), so a generator is checked for "every
  floor can be won". The skill's worked example runs it over 100 seeds.
- **Golden rows** in `crates/procgen/tests/golden/carve.ron`: `caves seed
  1` to `caves seed 4` and `walk seed 1` to `walk seed 4`, the
  `state_hash` of the output for `SimRng::new(n)` on 48 × 32 with the
  default rules.
- **Public types (ADR-0039):** `CaveRules`, `WalkRules` and `Batch` are
  `#[non_exhaustive]`.
- **Docs:** the crate's `lib.rs` doc and README, and the `shuyi-procgen`
  skill, list them; its worked example of a batch runs over 100 seeds.

**Out (do not do):**
- `WeightedTable` (4346); wave function collapse (2165);
- terrain rules at run time, hex grids, prefabs, placing stairs and foes
  (2735), checking a level by search (2112), noise, field of view.

**Estimated size:** about 800 lines (code 300, tests 420, docs 80).

## Implementation steps

1. Read 2119's `carve`, `regions` and tests, and ADR-0185.
2. Write `caves`, then `walk`, with their rules and tests.
3. Write `generate_and_test` and `Batch` in `batch.rs`, with tests.
4. Bless the golden rows (`cargo xtask golden --bless`), write the docs.

## Acceptance criteria

- [ ] For random sizes from 0 × 0 to 64 × 64, random rules (passing
      `check` or not) and random seeds, neither generator panics, and each
      leaves the outer ring `Solid` (property test).
- [ ] The same seed gives the same grid, and the golden rows match
      natively and in the `determinism` job.
- [ ] `walk`: the open tiles form at most one region, and
      `open * 100 >= inner * open_percent` unless `max_steps` ran out
      (property test).
- [ ] `CaveRules` and `WalkRules` read from RON with the defaults for
      left-out fields, and each refused value gives an error naming its
      field.
- [ ] `generate_and_test` over seeds 0 to 99, with a test that refuses
      known seeds, lists exactly those with their reasons, counts the rest
      and holds one hash for each, and a second run gives an equal `Batch`.
- [ ] `cargo build -p shuyi-procgen --no-default-features --target
      thumbv7em-none-eabihf` passes.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: caves with `steps: 0` against a `ScriptedRng`, and one round of the
  private step function on a drawn 5 × 5 grid; a walk boxed in by a 5 × 5
  map, and a `start` on the outer ring; a `Batch` with no failure and one
  with more failures than it lists; each rules type from RON and its errors.
- Property: the criteria above; caves with `steps: 0` on 64 × 64 leave the
  inner tiles open within ten points of `100 - fill_percent`.
- Golden: the rows above.

## Completion notes

*(Filled in by the session that completes the ticket.)*
