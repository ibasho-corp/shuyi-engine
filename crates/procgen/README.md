# shuyi-procgen

Makes terrain and floors from a seed, for grid games: noise, and rooms joined by corridors. It has no
cave or drunkard's-walk generator and no weighted tables yet.

Its `noise` module is value and gradient noise with octaves, in integers only, so the same seed and
settings give the same samples on every target, the web's wasm32
included, and in every later version of the engine
([ADR-0185](../../docs/adr/0185-shuyi-procgen-roguelikes-and-noise-in-integers.md)).
Players who share a seed share a map. A game reads its `Noise` settings
from a text file, samples a rectangle of tiles as a `Grid<Fixed<16>>`, and
turns the samples into its own terrain with `Grid::map`. It is built for
the top-down grid, and claims that direction once its example (2735)
passes CI.

Its `carve` module makes floors of `Cell::Solid` and `Cell::Open`: `rooms`
splits the map and puts a room in each part, joined by corridors, so every
room reaches every other. `regions` lists a map's open regions, and `repair`
keeps the largest alone or connects them. `Grid::map` turns the cells into the
game's terrain. A seed gives the same floor in every later version too.

## What it is not for

- **Hand-made levels.** A level drawn by hand is a `.map` file, read by
  `shuyi-assets` (the `shuyi-stage-grid` skill).
- **Field of view.** What a piece sees on the grid is the core's
  (`shuyi_core::sight`, 2120): a turn game without generated maps uses it
  too.
- **Worlds without a grid.** Samples are at whole tiles, and a period is
  in tiles. A free-moving world's noise waits for the engine's fixed
  point (2139) and the real-time work on it.

The rest of this page, what it costs and how to start, comes with its
example (2735).
