---
id: "1126"
title: "Isometric: a projection for grid and free placement, depth sorting, picking, and a small isometric tactics example"
type: feature
milestone: "Engine: more styles"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: xhigh
status: todo
blocked_by: ["1125"]
nick_input: none
completed:
---

# 1126 — Isometric projection and example

> **Unparked** (Nick, 2026-11-28, `docs/decisions.md`, *parity with the other engines is tier 2*): grids and generation moves to tier 2, the work that brings Shuyi to parity with the other engines. It starts when every id in `blocked_by` is done.

## Context

This is ADR-0003 §6. `Projection::Isometric { w, h }` maps a tile to world
pixels on a 2:1 diamond, and back again for picking. It sorts by
`x + y`, then by height. The tactics kit works in tile coordinates, so
pathfinding, ranges and the cursor need no change. Only drawing and
picking go through the projection.

game ADR-0052's square corner autotiling stays a top-down feature. An
isometric skin draws one picture per tile.

Amended 2026-12-22 (audit): the isometric case is a variant of the grid
kit's `Projection`, and free placement for tick stages is a follow-up.

## Nick input

None.

## Scope

**In:**
- Add `Isometric` (and `SideView`, if it isn't there) as variants of the
  existing `shuyi_ui::grid::Projection` (`crates/ui/src/grid/layout.rs`,
  today `TopDown` alone), with their arms in `place` and `tile_at`, and a
  new depth key. No second `Projection` type. 1115 left a hook for this
  in the grid kit's math, and `Grid` already holds a `projection`.
  **From 2405 (done):** `Projection::tile_at`, `Grid::tile_at_px` and
  `GridSkin::tile_at` exist for the top-down grid. The isometric arm of
  `tile_at` picks the nearest diamond, so the pointer picks isometric
  tiles. 2405's round-trip property test (`tile_at_inverts_tile_px` in
  `crates/ui/src/grid/sprite/tests.rs`: every pixel of every drawn tile
  gives that tile) runs on the isometric skin too.
  ADR-0003 §6 and the open tickets 2318, 2740 and 2769 speak of
  `shuyi_ui::world::Projection`: the same PR changes the open tickets to
  `shuyi_ui::grid::Projection` (`grep -rn "world::Projection"
  tickets/open`) and records the home for the ADR.
  **Either order with 1127:** if 1127 is done, its `SideView` marker
  already has a `SideView { tile }` projection: keep it as the variant
  of this `Projection`, with its tests. If not, add
  `SideView { tile }` here, and 1127's marker uses it.
- An isometric grid skin: per-tile pictures, units y-sorted by depth,
  and a cursor drawn as a diamond.
- Example `examples/iso-skirmish/`: a 10×10 isometric map with
  height offsets as drawing only, four pieces, and the kit's turns and
  bots. It uses CC0 isometric art (for example Kenney's isometric packs).
- The `Isometric` perspective marker (ADR-0009 §3), whose projection is
  `Projection::Isometric`. The grid kit takes any marker.
  **From 2184 (done):** the marker is a unit struct in
  `shuyi_core::perspective` implementing `Perspective` (`NAME`
  `isometric`, its catalog id), listed in `tools/exhaustive.ron` beside
  `TopDownGrid`.
  **Either order with 1120:** if 1120 is done, `Perspective2d` is gone:
  add the marker alone, and the stage names its `Projection` value. If
  not, give the marker its `Perspective2d` impl in
  `shuyi_ui::frame::perspective` too, and 1120 removes it.
- Guides (ADR-0009 §5): write `docs/guides/isometric.md` in full.
  **From 2004 (done):** it is a planned page now: replace it, with its
  facts under the title (`docs/guides/README.md`, *Each guide*) set to
  `- **Status:** ready`, and move it under *Built* in the README;
  `cargo xtask check-modules` checks it.
- The new-game wizard (ADR-0013 §3–§4): set the `isometric` answer in
  `docs/modules.ron` (2003 put it there, parked) to ready, as
  `top-down-grid` is: `status: ready`, `tickets: []`. **From 2503
  (done):** add the part `stage-isometric` to the built-in template: a
  small isometric grid stage and its test, written as `docs/templates.md`'s
  *Stages* says; CI's `perspectives` job then builds its pairs.
- **The debug view (2318).** If 2318 is done, add the isometric
  projection to its `Gizmos::push_world`, with its test. If it isn't,
  2318 supports isometric layers itself.
- **Moving to a pointed place. Either order with 2761:** if 2761 is
  done, `PointMove` (`shuyi_action::point_move`) turns the pointer
  into tile space through this projection's world to tile on an
  isometric stage, before it picks the pointed place and the body
  there, with a Harness test that clicks a tile and walks to it. If
  not, nothing to do: 2761 picks through this projection.

**Out (do not do):**
- isometric autotiling;
- free placement on an isometric map for tick stages (a mover in
  tile-space `Fx`, drawn through the projection): a follow-up ticket this
  one writes (step 4), blocked by 1126, 1120 and 3610. The same PR adds
  it to the `blocked_by` of 2764 and 2769;
- isometric tile layers from Tiled maps through 2360's tile-layer item
  (tiles placed by `Projection::Isometric`, drawn back to front, culled
  through world to tile of the view's corners): a follow-up ticket,
  written when this lands (step 4). 2360's item draws orthogonal maps
  only and refuses an isometric one;
- real elevation rules;
- hex grids (2121, 2740, parked until after the launch): a hex map is
  another topology, not a projection of the square grid (2121's ADR
  amends ADR-0003 §6). If 2740 is done first, carry its
  `Projection::Hex` in `shuyi_ui::grid::Projection` unchanged, with
  its tests, and give it the depth key 2740 names (the row for pointy
  top; for flat top, the row, then 1 on a shifted column and 0 on the
  others);
- 3D.

## Implementation steps

1. Write the projection with property tests. `world_to_tile(tile_to_world(t))
   == t` for all tiles. Every world pixel inside a diamond picks that
   diamond.
2. Make the grid kit use it, 2405's `tile_at` included.
   The game's top-down snapshots must not change.
3. Build the skin and the example, with a Harness playthrough, a bot
   match and snapshots.
4. Write the two follow-up tickets (Out), isometric tile layers and free
   placement, with the `write-ticket` skill, and add the second to the
   `blocked_by` of 2764 and 2769.

## Acceptance criteria

- [ ] The projection property tests pass.
- [ ] The example's playthrough, bots and snapshots pass in CI. Its web
      build is on Pages.
- [ ] No snapshot of our game changes.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Property: the projection round trip and picking; 2405's tile round
  trip (`tile_at_inverts_tile_px`) on the isometric skin.
- Integration: the example.

## Completion notes
