---
id: "3101"
title: "3D space: Fx12, vectors, rotations and Angle16, the shuyi-3d crate, and the 3D perspective markers"
type: feature
milestone: "Engine: 3D"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: xhigh
status: todo
blocked_by: ["2139", "2184", "2003"]
nick_input: none
completed:
---

# 3101 — 3D space: fixed-point vectors, rotations and the `shuyi-3d` crate

> **For 0.4.0** (Nick, 2026-12-31, `docs/decisions.md`, D-2026-12-31.6): 3D up to a first small 3D game on the website's Examples page (3169) is in this release.

> **Unparked** (Nick, 2026-12-31, `docs/decisions.md`, D-2026-12-31.6): "by 0.4.0 we should have a first demo 3D game on our examples page". It was parked on 2026-12-21 (D-2026-12-21.4).

> **Sprint of 2026-12-15** (`docs/ROADMAP.md`, *The sprint of 2026-12-15*): the first ticket of the sprint's 3D slice (3101, 3102, 3103, then 4101 puts it in the window). It needs 2184's trait, not 1120's frame, so it starts on day one.

> **Unparked** (Nick, 2026-11-28, `docs/decisions.md`, *parity with the other engines is tier 2*): 3D moves to tier 2, the work that brings Shuyi to parity with the other engines. It starts when every id in `blocked_by` is done.

## Context

[ADR-0011](../../docs/adr/0011-3d-fixed-point-space-a-3d-view-in-the-frame-and-hd-2d-as-a-skin.md)
§1–§3. 3D is a module, `shuyi-3d`, and its simulation is in integers
like the 2D one (ADR-0003 §3). This ticket lays the ground every other
3D ticket stands on:

- `Fx12 = Fixed<12>` (20.12, one unit a metre) is the 3D number;
- vectors, rotations and a 16-bit angle, on a sine table `shuyi-core`
  already has;
- the crate, its metadata, its feature in `shuyi`, and the three 3D
  perspective markers (ADR-0011 §2, ADR-0009 §3).

It builds on 2139 (the numeric core, below), 2184 (the `Perspective`
trait, split out of 1120) and 2003 (the `shuyi` crate, module metadata, the catalog and
`cargo xtask check-modules`).

- **From 2139:** `Fixed<F>`, `Fx = Fixed<8>`, `fx::int` and
  `Angle::atan2` exist. `Fixed<const F: u32>` in `shuyi_core::fx` has
  its operators, conversions and serde written once for every `F`, and
  a generic `sqrt` on `isqrt_u64`; `fx::int` has `isqrt_u64`,
  `isqrt_u128` and `atan2_turn16` (CORDIC, its error bound documented);
  2139's ADR records the numeric core and leaves `Fx12` to this ticket.
  2139's golden table is `crates/core/tests/golden/fx.ron`, on 2116's
  `shuyi_assets::golden`. The 256-step `Angle` and its sine table (in
  units of 1/65 536, like this ticket's) are 2139's or 2335's.
- **From 3005 (done):** `shuyi-core`, `shuyi-ui` and `shuyi-platform`
  build without `std`. CI's `no-std` job builds them with
  `--no-default-features --target thumbv7em-none-eabihf`, runs `cargo
  xtask check-no-std` over them (`CRATES` in
  `crates/xtask/src/no_std.rs`) and runs their tests without `std`. The
  `run-gates` skill's no-std section runs the same lines. Add `-p
  shuyi-3d` to the target build there and in the skill, and `crates/3d`
  to `CRATES`; write the crate `no_std`-clean (below).
- **The sine table exists.** `shuyi_core::ease` keeps a quarter wave of 257
  entries in 1/65,536 (`QUARTER_SINE` in `crates/core/src/ease/tables.rs`),
  rebuilt by a test. Straight lines over 256 steps a quarter are off by at
  most (π/512)² / 8 = 4.7e-6, which is 0.02 of an `Fx12` step (1/4,096).
  ADR-0011 §3 asks for a 1,024-entry table of 3D's own, and ADR-0191 §4
  repeats it; `Fx12` can't show the difference, so this ticket amends both.

Amended 2026-12-22 (audit): `Angle16` reads the quarter sine `shuyi-core`
has, in place of a generated 1,025-entry table and an xtask command, and
the step that added a *building* status goes, since the catalog has one.

## Nick input

None.

## Scope

**In:**
- **`type Fx12 = Fixed<12>`** in `shuyi_core::fx`, beside 2139's
  `Fx = Fixed<8>`: one unit is a metre, a step is 1/4096 m. It uses
  2139's `Fixed<F>` as it is; `Fx` does not change.
- **The crate** `crates/3d` (`shuyi-3d`), following ADR-0009 §4:
  - `#![cfg_attr(not(feature = "std"), no_std)]` with `extern crate
    alloc`, and a `std` feature on by default;
  - a `draw` feature, empty here, filled by 3103;
  - `#![deny(clippy::float_arithmetic)]` on every module outside
    `draw`, so no float enters the simulation part;
  - its entry in `tools/layers.ron` (2015): `engine` and `outside` as
    built, `devices: false`, and `floats: true`, because the ban is per
    module outside `draw`, not in `lib.rs`;
  - metadata under `[package.metadata.shuyi]`: concern *Perspective*,
    answers first person, third person and top-down 3D; concern *World
    drawing*, answer full 3D, alternative `shuyi-diorama`; `serves`:
    `first-person`, `third-person`, `top-down-3d`. 2003's `ModuleInfo`
    takes them as `answers`, a list of `{ concern, answer }` pairs
    (ADR-0041 §2). If 3017 has landed,
    add `needs` with `three_d: software`; if not, 3017 adds it to
    every module that exists then;
  - the `3d` feature in the `shuyi` crate;
  - its row in `docs/modules.md` (2003 lists it as parked) set to
    building;
  - `crates/3d/README.md` in ADR-0009 §4's order: sections 1, 2 and 5
    in full, section 4 with a doc-tested snippet of the space types,
    and section 3 (cost) saying it is measured in 3108.
- **`shuyi_3d::space`**, all in `Fx12`:
  - `FxVec3`: add, sub, neg, scale, `dot` and `cross` (products in
    `i64`, sums of three in `i128`, rounded once), `length_squared`,
    `length`, `normalize` (zero stays zero);
  - `FxMat3` (rotation and scale): `IDENTITY`, `rot_x`, `rot_y`,
    `rot_z` from an `Angle16`, `from_axis_angle`, `scale`, `mul`,
    `mul_vec`, `transpose`;
  - `FxTransform { rot: FxMat3, pos: FxVec3 }`: `apply`, `compose`, and
    `inverse_rigid` (for transforms without scale; documented);
  - `FxQuat`: `from_axis_angle`, `mul`, `conjugate`, `rotate`,
    `to_mat3`, `nlerp(a, b, t)` and `renormalize`;
  - **one rounding rule for normalising**, written in the module docs:
    the length is `isqrt` of the `i128` squared length, and each
    component is divided by it rounding toward negative infinity, as
    `Fixed` division does.
- **`Angle16(u16)`** in `shuyi_3d::space`: 65 536 steps a turn, wrapping
  add and sub, `from_degrees(i32)`, `sin` and `cos` returning `Fx12`,
  and `atan2(y: Fx12, x: Fx12)` on `atan2_turn16`.
  - `ease`'s `QUARTER_SINE` moves to a module of `shuyi_core` both can
    read, as `[i32; 257]`, and `shuyi_core::fx::int` gains `pub const fn
    sin_turn16(angle: u16) -> Fixed<16>` beside `atan2_turn16`: the top 8
    bits of the angle within its quarter pick the entry, the low 6 bits
    interpolate in integers, and the other quarters follow by symmetry.
    `Angle16::sin` rounds it to `Fx12`.
  - `ease` keeps its own finer interpolation over the shared table, so its
    golden values don't move. The 256-step `Angle` keeps its 65-entry
    `QUARTER_WAVE`: a 2D game that uses `Angle` alone would otherwise carry
    1,028 bytes in place of 260.
  - The two ADRs above are amended, and the lines of
    `crates/core/src/angle.rs`'s docs that speak of 3101's table and of
    `ease`'s table as its own.
- **The markers** `FirstPerson`, `ThirdPerson` and `Overhead3D` in
  `shuyi_3d::perspective`, implementing
  `shuyi_core::perspective::Perspective` (2184, done), each a unit
  struct with `NAME` its catalog id (`first-person`, `third-person`,
  `top-down-3d`, as `docs/modules.ron` has them). 2184 keeps the 2D
  `Projection` on `Perspective2d`, so the 3D markers implement
  `Perspective` alone.

**Out (do not do):**
- `Fixed<F>`, `Fx`, `fx::int`, the generic `sqrt` and `Angle::atan2`
  (2139);
- meshes and their formats (3102);
- the 3D view and drawing (3103, 3104);
- collision (3105) and cameras (3106);
- slerp (`nlerp` is enough until a camera shows it isn't);
- the module's skill and example (3108).

**Estimated size:** about 1,300 lines (code 600, tests 450, docs 250). A guess from the scope, written when it was unparked (2026-12-31).

**Split:** past 1,000 lines, split off the quaternions and the perspective markers into a new ticket; the space and the angle stay.

## Implementation steps

1. Read 2139's ADR on the numeric core. Add `type Fx12 = Fixed<12>`
   and re-export it from `shuyi_core`.
2. Create `crates/3d`: `Cargo.toml` with the metadata and features, the
   README, its `tools/layers.ron` entry, the `3d` feature in
   `crates/shuyi`, and the catalog row. Run `cargo xtask check-modules`
   and `cargo xtask check-layers`.
3. Move `ease`'s quarter sine, write `sin_turn16` over it, then `Angle16`.
   Amend the two ADRs.
4. Write `FxVec3`, `FxMat3`, `FxTransform` and `FxQuat`, each with unit
   tests on hand-worked values.
5. Add the markers, with a unit test that each implements `Perspective`.
6. Add a golden table of `Fx12` and `shuyi_3d::space` operations in the
   crate's `tests/golden/` (`crates/3d/tests/golden/space.ron`), through
   2116's `shuyi_assets::golden` (a dev-dependency on `shuyi-assets`
   with `default-features = false, features = ["golden"]`, as `shuyi-core` has).
   Add `-p shuyi-3d` to the wasm32 `cargo test` of CI's `determinism`
   job, and to what the `run-gates` skill's *Golden tables* section says
   runs there.

## Acceptance criteria

- [ ] `sqrt` is the floor of the exact root for every non-negative input
      of `Fixed<12>` (property test).
- [ ] For all 65 536 angles (an exhaustive test): `sin² + cos²` is
      within 2 steps of 1; `sin` of a quarter turn is exactly 1; `sin`
      never decreases across the first quarter; and
      `atan2(sin a, cos a)` is within the documented bound of `a`.
- [ ] `ease`'s and `Angle`'s golden values don't change, and `shuyi-3d`
      holds no sine table.
- [ ] Rotation round trips hold within a documented bound (property
      tests): `q.conjugate().rotate(q.rotate(v))` returns `v`;
      `m.transpose().mul_vec(m.mul_vec(v))` returns `v`;
      `q.to_mat3()` agrees with `from_axis_angle` for the same axis and
      angle.
- [ ] After 1 000 random `FxQuat` products with `renormalize` every
      step, the length stays within 2 steps of 1 (property test).
- [ ] `Fx12` and `shuyi_3d::space` results match their golden table in
      CI's `test` and `determinism` jobs (x64, ARM64, wasm32).
- [ ] `shuyi-3d` builds with `--no-default-features`, and
      `clippy::float_arithmetic` finds nothing outside `draw`.
- [ ] `cargo xtask check-modules` passes, with the `3d` feature and the
      row set to building.
- [ ] `cargo xtask check-layers` passes with `shuyi-3d`'s entry.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Property: `sqrt` of `Fixed<12>`; rotation round trips; quaternion
  drift.
- Exhaustive: `Angle16` over every angle.
- Unit: hand-worked vectors, matrices and transforms; the markers.
- Determinism: the golden table of `Fx12` and `shuyi_3d::space`
  results, in CI's `test` and `determinism` jobs.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
