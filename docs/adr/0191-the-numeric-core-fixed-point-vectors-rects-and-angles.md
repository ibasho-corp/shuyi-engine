# ADR-0191: The numeric core: `Fixed<F>` with `Fx = Fixed<8>`, wide squares and lengths, one angle and one sine table, and `atan2` by CORDIC

- **Status:** Accepted
- **Date:** 2026-12-03
- **Related tickets:** 2139 (this), 2170 (the arena, split off it), 1119
  (real time), 2335 (rotated sprites), 2701 (procedural animation), 3101
  (3D), 2109 (`Lerp`), 2118 (noise)
- **Amends:** ADR-0003 §3 (the numbers are this ADR's types) and §4 (the
  arena is 2170's, on ADR-0189 §8) (the numbers are `Fixed<F>` with `Fx =
  Fixed<8>`, squares and lengths wide, one `Angle` in `shuyi_core::angle`;
  the arena is 2170's); ADR-0011 §3 (`Fixed<F>` is written here, and 3101
  adds only `Fx12`; `Fixed<F>`, its square root and `atan2_turn16` are
  written; 3101 adds `Fx12`, `Angle16` and 3D)
- **Governs:** `crates/core/src/fx.rs`, `crates/core/src/angle.rs`,
  `crates/core/src/fx/`

## Context

`AGENTS.md` rule 5 bans floats in a simulation, and `shuyi-core` and a
game's rules crate deny them (ADR-0032). Until now a game had no number
to write a position, a speed or a direction in: ADR-0003 §3 named
`shuyi_core::Fx`, `FxVec2` and a 256-step sine table, and none existed.
The maths was planned in four tickets: 1119 (`Fx`, `FxVec2`, sine and
cosine), 2701 (square roots, lengths, `atan2`, `acos`), 3101 (turning
`Fx` into `Fixed<8>` of a generic `Fixed<F>`) and 2335 (`Angle` and its
table). Writing `Fx` first and making it generic later would change a
public type after the first release, which `docs/decisions.md`
(2026-11-14) rules out; Nick put the numbers before the release
(2026-12-01).

A blind-spot audit (2026-11-23) measured a hole in 1119's plan: with 8
fraction bits in an `i32`, a squared length held in `Fx` overflows past
about 2,896 px (`sqrt(2^31 / 256)`), less than one 1080p screen.

## Decision

### 1. `Fixed<const F: u32>`, and `Fx = Fixed<8>`

`shuyi_core::fx::Fixed<F>` is an `i32` counting 1/2^`F`, `F` from 0 to
30, `#[repr(transparent)]`, serialized as its raw `i32`. `type Fx =
Fixed<8>`: 1/256 of a pixel, ±8,388,607 px. The operators, rounding and
functions are written once for every `F`; 3101 adds `Fx12 = Fixed<12>`
without changing `Fx`. `from_px` and `floor_px` live on `Fixed<8>`
alone, since only it is in pixels.

### 2. Products in `i64`, rounding toward negative infinity, saturation

- `*` and `/` are worked in `i64` and floor (`>>`, and a floor division),
  as do `from_ratio` and `convert` to fewer bits. One rule, so a value
  stepped forward and its mirror stepped back agree to the bit.
- A result outside `i32` saturates at `MIN` or `MAX`: `+`, `-`, unary
  `-`, `*`, `/`, `abs`, `from_int`, the conversions. A thing that runs
  off the end stays at the end instead of wrapping to the far side.
  `wrapping_add` wraps for a caller that wants it; `checked_mul` and
  `checked_div` say `None`.
- Division by zero panics, as integer division does; `checked_div`
  returns `None`.
- `sqrt` is the floor of the exact root, `isqrt_u64(raw << F)`; a
  negative value gives 0.

### 3. Squares, dots and lengths are wide

`FxVec2::dot` is an `i128` and `length_squared` a `u64`, in raw units
squared (1/65,536 px²): each square is at most 2^62 and their sum at
most 2^63. `length` is `isqrt_u64` of it, exact for every vector and
saturating only past 8,388,607 px. `distance` works the difference in
`i64` (33 bits) and its square in `u128`. `normalize(len)` works the
length to 1/2^32 of a raw unit, so its result is within 2 raw units of
`len`. `dot`, `length_squared` and `distance_squared` aren't `Fx`,
because an `Fx` can't hold them; `length` and `distance` are `Fx`, each
the floor of the exact root, and `Fx::MAX` past it.

### 4. One angle and one sine table, in `shuyi_core::angle`

`Angle(u8)`, 256 steps a turn, clockwise on the screen (y down), with
2335's quarter-wave table of 65 values in 1/65,536 (`Angle::UNIT`). This
ADR writes the module as 2335's scope lists; 2335 adds the sprite on it.
`sin_fx` and `cos_fx` shift the table to `Fx` (floored), with no table
of their own. `shuyi_core::ease` keeps its finer private table for its
curves' bounds (2109). 3101's `Angle16` and its 1,025-entry table are
3D's and come with 3101.

### 5. `atan2` by CORDIC, written once

`fx::int::atan2_turn16(y: i64, x: i64) -> u16`: the angle in 1/65,536
of a turn. The point is folded into the first eighth and scaled so the
larger part has 41 bits, then 16 CORDIC rounds in vectoring mode on
`i64`, with the arctangents written out as integers in 1/2^32 of a turn
(a test checks each against `f64`). Its error is at most 0.82 of a
65,536th (measured at 65,536 points between the steps round a circle);
half of it is the last rounding. `Angle::atan2` rounds it to the
nearest of 256 steps (halves up), and `Angle::acos(c)` is
`atan2(sqrt(1 − c²), c)` worked in 1/2^24. 3101's 3D `atan2` builds on
the same function.

### 6. Public types

`Fixed<F>`, `FxVec2`, `FxRect` and `Angle` are values that never grow
(ADR-0039 kind 1): exhaustive, public fields where they have them, and
listed as `plain` in `tools/exhaustive.ron`. `FxRect` keeps its left
and top edges in and its right and bottom ones out, as `PxRect` does; a
width or height of 0 or less is empty.

### 7. `Lerp` and noise

`Lerp` for `Fixed<F>` is `i32`'s on the raw value (nearest, halves up),
so a tween of an `Fx` moves as a tween of an `i32`; `FxVec2`'s is per
part. `shuyi_procgen::noise::to_fx` turns a noise sample (1/65,536) into
an `Fx` with `>> 8`.

### 8. The arena

The arena ADR-0003 §4 names, with ADR-0189 §8's terms (an `Id<T>` as
one `u64`, generation high; a dump holding the free slots; iteration in
id order; no trait shared with `World`), is ticket 2170's: it was split
off this one at its size valve, and is in the first release beside it.

## Consequences

- A tick game has its numbers: positions, speeds, rectangles and angles
  that are the same bits on every platform, with lengths that don't
  overflow at a screen's size.
- 1119, 2701, 2122, 2106, 2711 and 1122 take these types instead of
  writing them; 3101 adds `Fx12` and 3D on the same `Fixed<F>`.
- Saturation costs a compare on each operation, and hides an overflow
  that wrapping would show as a jump. A game that wants to know asks
  `checked_mul` or `checked_div`.
- `Fx`'s range is ±8,388,607 px. A game that needs more asks for a
  64-bit type in a new ticket.

## Alternatives considered

- **`Fx` alone now, generic later (1119's plan)** — changes a public type
  after the release (decisions, 2026-11-14).
- **Wrapping arithmetic, as `i32` in release builds** — a position that
  overflows jumps across the world; saturating keeps it at the edge, and
  `wrapping_add` stays for the caller who wants wrapping.
- **Rounding to the nearest** — needs a bias per operation and makes the
  floor of a negative position (which pixel it is in) a second rule;
  the floor is one rule and matches `>>` and `div_euclid`.
- **Squares in `Fx`** — overflow past about 2,896 px (the audit).
- **An `atan2` from a table and a division** — a table fine enough for
  65,536 steps is kilobytes on the Playdate; CORDIC is 16 constants and
  shifts.
- **A crate (`fixed`, `cordic`)** — `fixed` is generic over `typenum`,
  and its default operators don't saturate as this ADR's do; the code
  here is a few hundred lines, with no dependency.
