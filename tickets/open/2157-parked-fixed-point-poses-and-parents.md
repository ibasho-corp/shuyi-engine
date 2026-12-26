---
id: "2157"
title: "Poses and parents in fixed point: Pose2 composed and inverted, and a parent table resolved in order, for things carried by other things"
type: feature
milestone: "Engine: real time"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: ["2139", "2005"]
nick_input: none
completed:
---

# 2157 — Poses and parents in fixed point

> **Unparked** (Nick, 2026-11-28, `docs/decisions.md`, *parity with the other engines is tier 2*): real-time core moves to tier 2, the work that brings Shuyi to parity with the other engines. It starts when every id in `blocked_by` is done.

## Context

In a free-placement game things ride on other things: a turret on a
tank, a rider on a mount, a held weapon, a moon around a planet. Each
child has a position, angle and scale relative to its parent, and the
game needs it in world space each step, and the other way round (world
to local, for an aim). Bevy does this with `Transform`,
`GlobalTransform` and propagation down the hierarchy
(`crates/bevy_transform/src/`; `crates/bevy_math/src/isometry.rs`;
`examples/transforms/*.rs`). The Bevy coverage audit of 2026-11-28
(`docs/ROADMAP.md`, *Bevy's game coverage*) found no ticket for it:
2139 gives vectors and angles but no composed pose, and 2105 resolves
bones inside a rig only.

Here it is a pure table in `shuyi-core`, with no ECS and no change
detection: the simulation calls `resolve` each step, and a view reads
the result. 2105's bones and 2701's bodies may reuse it.

**From 2904 (done):**
[ADR-0189](../../docs/adr/0189-an-opt-in-ecs-of-our-own-beside-the-arena.md)
§7 makes this the one transform kit for both stores, a kit by its §4:
generic over the id, it names no `Arena`, `Id<T>`, `World` or `Entity`.
An arena thing keeps `parent` and `local` as fields and the step calls
`resolve`; `shuyi-ecs` runs it from one system, 2168, over 2153's
`ChildOf`. The order is parents before children, by (depth, id), so a
child reads its parent's pose of this step even when the parent was
spawned after it. The sketch is `research/ecs/src/sketches/transforms.rs`
(53 code lines for the kit, with tests).

The angles are done: `shuyi_core::Angle`, with its sine table and
`rotate`, is in `crates/core/src/angle.rs`, written by 2139. The roadmap
puts this ticket after 0.1.0 (`docs/ROADMAP.md`, the platformers row of
*Bevy's game coverage*), so 2005 blocks it.

Amended 2026-12-22 (audit): 2005 replaces rotated sprites as the blocker,
and the inverse's test names its range and tolerance.

## Nick input

None.

## Scope

**In:**
- `Pose2 { pos: FxVec2, angle: Angle, scale: Fx }` in `shuyi_core`,
  beside 2139's numbers, with `then`, `inverse`, `apply(FxVec2)` and
  `apply_inverse`, worked in `i64` inside so composition never
  overflows within the documented range; angles through
  `shuyi_core::Angle` and its `rotate`.
  - `parent.then(local)` is `local` placed in `parent`, as the sketch's
    is: a point goes through `local` first.
  - `scale` is above 0. `inverse` rounds `1 / scale` to the nearest
    1/256, and divides the position by the scale itself, not by that
    rounded inverse.
  - The docs give the limits of an inverse in 1/256: the scale 7 has the
    inverse 37/256, and 7 × 37/256 is 259/256. `a.inverse().then(a)`
    multiplies the position by the rounded inverse and can miss by up to
    1/512 of it (about 2 px at 1,000 px). So going from the world to a
    pose's own space uses `apply_inverse`, which divides by the scale.
- `Parents<K>`, generic over the id (`K: Ord + Copy`): a plain table of
  (child, parent, local `Pose2`), checked acyclic and sorted when built,
  by (depth, id), so the order never depends on the order the game
  listed them in, and `resolve(&roots, out: &mut [Pose2])` in table
  order, deterministic and allocation-free. A parent the table doesn't
  hold (a despawned thing) counts as none: its child is a root where it
  stands.
- serde on both, and both in the world's hash when a game stores them.
- `Pose2` is a plain `Copy` struct with public fields; `ParentsError` is
  `#[non_exhaustive]` (ADR-0039).

**Out (do not do):**
- the `shuyi-ecs` system over this table and 2153's relations: 2168,
  blocked by this ticket (ADR-0189 §7: no ECS transform hierarchy of
  its own);
- 3D poses (3101, parked);
- interpolating poses between steps for drawing (2361, parked).

## Implementation steps

1. Read `crates/core/src/fx.rs`, `fx/vec2.rs` and `angle.rs`, and the
   sketch.
2. Write `Pose2` and its operations with doc examples.
3. Write `Parents` with its build check and `resolve`.
4. Write the docs page: a turret on a tank.

## Acceptance criteria

- [ ] For a scale from 1/4 to 4 and a position within 16,384 px of the
  origin on each axis, `a.then(a.inverse())` has the angle `ZERO`, a
  position within one pixel of the origin and a scale within 2/256 of 1
  (property test). The bounds were worked out by hand from the rounding,
  not run: if the test disproves one, the docs and this box give the
  true bound.
- [ ] In the same range, `a.inverse().then(a)`'s miss is within the bound
  its docs give (property test).
- [ ] `resolve` equals a brute-force fold of each chain.
- [ ] A cycle fails the build with `ParentsError`; a child listed
  before its parent is sorted after it, and a child of a parent not in
  the table resolves as a root.
- [ ] Golden values of a three-level chain are equal on native and
  wasm32.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: each operation, the build check.
- Property: inverse and composition laws; resolve against the fold.
- Snapshot / integration: a golden row on wasm32.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
