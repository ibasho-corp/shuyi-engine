# ADR-0185: Roguelikes are served by shuyi-procgen, a module whose noise is in integers and whose seeds are frozen

- **Status:** Accepted
- **Date:** 2026-11-30
- **Related tickets:** 2118, 2119, 2120, 2735
- **Extends:** ADR-0009 §4 (a module's simulation part in integers, not
  `Fx`, where it needs no fraction finer than a tile), ADR-0143 (what a seed
  promises; a noise value or a generated map is frozen for its seed and
  settings too)
- **Governs:** `crates/procgen/`, `docs/modules.ron`, `tools/layers.ron`,
  `crates/cli/src/catalog.rs`

## Context

Nick added roguelikes to the kinds of game the engine serves on
2026-10-20 (`docs/decisions.md`), and moved grids and generation to tier
2 on 2026-11-28. A roguelike's floors come from a seed, so players who
share a seed share a dungeon. That holds only if the generation gives
the same map on every device, and keeps giving it after an engine
update.

Godot (`FastNoiseLite`), Unity (`Mathf.PerlinNoise`) and Unreal
(`FMath::PerlinNoise2D`, the PCG framework) have noise built in, and
Bevy's users take the `noise` crate. All of them work in floats. The
engine bans floats in a simulation (ADR-0002 §2, ADR-0032), so a game
can't use any of them in a seeded run that must replay the same natively
and on the web's wasm32.

ADR-0009 §4 says a module's simulation part is in `Fx`, the engine's
fixed point. `Fx` is ticket 2139's, an `i32` with 8 fraction bits, not
built yet (in 1.0 since Nick's decision of 2026-12-01); a turn game's
map needs none of it.

ADR-0143 froze the outputs of `SimRng` and of `mix64` and `mix_at`, the
engine's one SplitMix64.

## Decision

### 1. The `roguelike` answer, and who serves it

The *Kind of game* concern's `roguelike` answer is served by:

- **`shuyi-procgen`**, a module (`crates/procgen`, the `shuyi` crate's
  `procgen` feature): noise (2118), then level generators and weighted
  tables (2119);
- **the core's field of view** (`shuyi_core::sight`, 2120), since a turn
  game without generated maps uses it too;
- **an example and a template** (2735), which set the answer `ready`.

Until then the answer's status is `building`, a status added to the
catalog for this (`Status::Building` in `crates/cli/src/catalog.rs`):
its crate is begun and usable, its example not yet passing CI. `shuyi
new` doesn't count a building answer as one to pick between, as it
doesn't count a parked one.

### 2. A module, not the core

A game without generated maps would pay for noise in concepts to learn
(ADR-0009 §1). `shuyi-procgen` depends on `shuyi-core` and `serde` only,
builds without `std`, and carries the float ban in its `lib.rs`
(`tools/layers.ron`: `floats: false`, `devices: false`).

### 3. Integers, not `Fx`

A sample is an `i32` in `-ONE..=ONE`, with 16 fraction bits
(`noise::ONE = 1 << 16`). Positions are whole tiles, and a period is a
`u16` count of tiles. 16 bits keep a period of up to 65 535 tiles moving
at least one unit per tile, where `Fx`'s 8 bits stop at 256. `n >> 8`
converts a sample to `Fx` when 2139 lands.

The maths runs in `i64`. Every division is `div_euclid` by a positive
divisor, so it rounds toward negative infinity, as `Fx` will. Positions
wrap at the `i32` edges. There is no `usize` in the maths, so wasm32's
32 bits give the same values as 64. A lattice point's hash is the high
32 bits of `mix_at(seed, index)` (ADR-0143), no second mixer, where
`index` packs the coordinates' unsigned 32-bit forms, `x`'s above `y`'s:
`(u64::from(x.cast_unsigned()) << 32) | u64::from(y.cast_unsigned())`
(`x = 1`, `y = -1` give `0x0000_0001_FFFF_FFFF`).

### 4. What a seed promises

For the same seed and settings, a noise value, and later a generated
map, never changes. New behaviour comes as a new `NoiseKind` or a new
function, never in place of an old one: `NoiseKind` is
`#[non_exhaustive]` (ADR-0039), so adding one breaks no game. A change
that still moves a value, a bug fix, is a breaking change: its PR
carries a `Breaking:` line (ADR-0038) and blesses the golden tables in
the same PR (ADR-0143's rule, 2116's tables). The noise's table,
`crates/procgen/tests/golden/noise.ron`, is checked natively on x64 and
ARM64 and on wasm32 in CI's `determinism` job.

## Consequences

- A game keeps a seed, not a map: a save, a daily challenge or a shared
  run rebuilds the floor from it, on any device.
- A wrong value is fixed only as a break, so the noise is pinned by its
  golden table, unit tests at the lattice points and property tests of
  its range and its steps from one tile to the next.
- A free-moving world's noise waits for `Fx` (2139) and the real-time
  work on it: samples are at whole tiles.
- The catalog has a fourth status, `building`, which `shuyi modules`
  answers with: a client treats a status it doesn't know as unknown
  (`docs/contract.md`).

## Alternatives considered

- **Noise in `shuyi-core`.** Every game would carry it, and its words,
  in the core's documentation; most games never generate a map.
- **The `noise` crate.** Floats, so not the same on every target, and
  its values move with its versions.
- **`Fx` samples.** 8 fraction bits flatten a long period into steps,
  and `Fx` isn't built yet; a shift converts when it lands.
- **Wait for 2735's example to mark the answer at all.** `parked` would
  say the crate isn't started, and `ready` that an example passes; a
  game that turns it on today needs neither lie.
