---
id: "1122"
title: "Parked: Collision and movement kit: tile collision, boxes, pixel-stepping movers and triggers"
type: feature
milestone: "Engine: real time"
tier: 2
model: opus-5.5 / gpt-6.2-sol
effort: high
status: blocked
blocked_by: ["1119"]
nick_input: none
completed:
---

# 1122 — Collision and movement kit

> **Parked** (Nick, 2026-12-16, `docs/decisions.md`, D-2026-12-16.6): genre coverage waits until Shuyi Crew and Shuyi Studio are fully ready, so the sprint of 2026-12-15's free movement, its action kit and its 3D slice pause. Nobody starts it until Nick unparks it. Whoever unparks it sets `status: todo` and drops `Parked:` from the title.

> **Sprint of 2026-12-15** (`docs/ROADMAP.md`, *The sprint of 2026-12-15*): the pure kit only, with no camera, so it starts the day 1119 lands. The top-down controller, the `stage-top-down` part and the stage-field example moved to 3610.

> **Unparked** (Nick, 2026-11-28, `docs/decisions.md`, *parity with the other engines is tier 2*): real-time core moves to tier 2, the work that brings Shuyi to parity with the other engines. It starts when every id in `blocked_by` is done.

## Context

ADR-0004 §4. Free movement and platformers need collision that is exact
under replay, so it uses `Fx` (1119), not floats. Movers step one pixel
at a time and stop at what they hit (the TowerFall and Celeste way). That
way they never tunnel through a wall and never overlap something they
then have to be pushed out of.

## Nick input

None.

## Scope

**In:**
- `shuyi_core::collide`:
  - `TileCollision` (solid, empty, one-way-up), built from a `Grid` and a
    rule per tile id;
  - `Aabb`;
  - a uniform-grid broad phase;
  - `Mover::move_x` / `move_y`, which keep the fractional remainder, step
    one pixel at a time, and return what they hit;
  - `Trigger` enter and leave events;
  - `CollisionLayers { layer: u32, mask: u32 }`, bits: the layers a
    thing is in and the layers it meets. `CollisionLayers::DEFAULT` is
    layer `1`, mask `u32::MAX`. Every box the broad phase holds, every
    `Trigger`, every `Mover`, and each `TileCollision` (one value for
    all its tiles) carry one. Two things meet when
    `a.layer & b.mask != 0 && b.layer & a.mask != 0`, the rule of
    rapier's `InteractionGroups` (1128). A mover stops only at what it
    meets, a trigger reports only what it meets, and the broad phase
    pairs only what meets. A game that sets none gets the same
    behaviour as with no layers;
  - every box in the broad phase has an id that a mover's hit and a
    trigger's event name, and the broad phase can list the boxes of one
    cell in id order (2124's queries walk its cells).
- The top-down controller, the `stage-top-down` template part and the
  stage-field skill's worked example are 3610's (split out for the
  sprint of 2026-12-15, so this kit needs no camera).
- Property tests:
  - a mover never ends inside a solid tile or box whose layers it
    meets;
  - moving by `a` then by `b` equals moving by `a + b` when nothing is
    in the way;
  - the same inputs give the same positions;
  - with every layer `DEFAULT`, the same moves give the same positions
    and hits as with layers ignored;
  - a mover never stops at a box or tile whose layers it doesn't meet,
    and a trigger never reports one.
- **Either order with 1124:** if 1124 is done, add a function beside
  its `TileMap` (in `shuyi-assets`, which reaches `shuyi_core`; the core
  can't reach it) that builds a `TileCollision` from a named tile layer
  and a rule per tile id, tested on 1124's Tiled fixture. If 1124 isn't
  done, 1124 adds it.
- **From 2877 (done):** the `movers` answer of the bodies concern in
  `docs/modules.ron` is this kit's movers alone, named "movers" with
  1122 its one ticket (2231's clips are under `flat`'s tickets): set it
  to ready when the kit lands.
- **Either order with 2122:** 2122 adds a second dot to 1119's tick
  example, patrolling a curve, beside the dot that walks this kit's
  room. If 2122 is done, keep that patrol and its snapshot as they are
  when the room goes in (a follower meets no wall); if not, nothing to
  do (2122 puts its patrol in the room).
- The `shuyi-stage-field` skill (`skills/shuyi-stage-field/SKILL.md`)
  gets a section on this kit, and its `waits_for` (today `"1119 1120
  1122"`) loses 1122 and names 3610 instead, so `check-skills` still has
  an open ticket to wait on; its worked example is 3610's.
- **Either order with 2728** (investigation hotspots, parked): if 2728
  is done, nothing to do: world hotspots on this ticket's `Trigger`s
  are a parked follow-up blocked by this ticket, which 2728's
  Completion notes name; if not, nothing to do (2728 builds them on
  this ticket's `Trigger`s).

**Out (do not do):** slopes; the platformer controller (1127); rigid
bodies (1128); queries that move nothing: segment casts, point and
overlap queries, and mover probes (2124); code over a store. The kit is
plain values and pure functions that name neither `shuyi_core::arena`
(`Arena<T>`, `Id<T>`) nor `shuyi-ecs`'s `World` or `Entity` (the kit
rule of 2904's ADR). The broad phase gives each box its own id (the
`BoxId` 2124 reads), `Trigger` events name boxes by that id, and a game
maps it to its things in whichever store it uses.

## Implementation steps

1. Write the types and the movers with unit tests on hand-drawn maps.
2. Add the property tests.
3. Use them in the tick example from 1119: the dot walks a little room.

## Acceptance criteria

- [ ] The property tests pass with 10,000 cases.
- [ ] The example room's replay hash is stable across runs and builds.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit and property, as above.

## Completion notes
