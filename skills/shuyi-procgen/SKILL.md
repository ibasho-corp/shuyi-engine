---
name: shuyi-procgen
description: Use when someone asks for terrain, caves or floors made from a seed, or for noise, in a grid game. Covers the engine's procgen module, integer value and gradient noise with octaves, the same on every target; level generators are to come. Not for a level drawn by hand (shuyi-stage-grid) or random draws during play (the rules' SimRng).
license: MIT OR Apache-2.0
metadata:
  version: "1.0"
  waits_for: "2735"
---

# Maps from a seed

**Partly built.** The module is turned on with `cargo shuyi add procgen`,
and has noise today: `shuyi::procgen::noise`. Level generators and
weighted tables are still to come, and so is a worked example: until
then, build a map from noise as the steps below say, and tell the person
who asked for rooms and corridors that the engine has none yet.

## When to use it

- A map, a floor or a stretch of terrain made from a seed, so the same
  seed gives the same map to every player.
- Noise: heights, moisture, ore, where trees grow.

## When not to

- A level drawn by hand: a `.map` file (`shuyi-stage-grid`).
- A random draw during play (a hit, a loot roll): the rules' `SimRng`.
- Never float noise from another crate in the rules: it differs between
  machines, and the rules' crate refuses floats (`shuyi-gates`).

## What it has

- `Noise`: settings as data, a `kind` (`Value` or `Gradient`), a
  `period` in tiles (at least 1), `octaves` (1 to 8, default 1) and
  `gain_percent` (at most 100, default 50). Read it from the game's files
  with RON, or build it with `Noise::new`; both refuse a value out of
  range, naming the field.
- `noise.sample(seed, pos)`: one tile's sample, a `shuyi_core::Fixed<16>`
  in `-1..=1` (`Fixed::<16>::ONE` is 1). `.convert::<8>()` makes it an
  `Fx`.
- `noise.grid(seed, origin, width, height)`: a `Grid<Fixed<16>>` of
  samples.
- `Grid::map`: the samples turned into the game's own terrain.

A seed's samples never change in a later engine version: a game may keep
only the seed in a save, and rebuild the map from it.

## Steps

1. Turn the module on: `cargo shuyi add procgen`.
2. Put the settings in a file of the game's data, such as
   `(kind: Gradient, period: 12, octaves: 3)`, and read it as a `Noise`.
3. Make the map in the rules, from the run's seed:
   `noise.grid(seed, origin, width, height)`, then `.map(..)` each
   sample to a `TerrainId` by thresholds (water under
   `-Fixed::<16>::from_ratio(1, 4)`, say).
   A floor or a region of its own takes a seed of its own:
   `shuyi_core::rng::mix_at(run_seed, floor)`.
4. Test it: the same seed gives the same `Grid`, and the map holds what
   the game needs (a floor tile, a path from start to goal).
