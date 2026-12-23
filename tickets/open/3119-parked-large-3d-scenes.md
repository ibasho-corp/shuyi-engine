---
id: "3119"
title: "Large 3D places: draws culled to the camera, distance levels of detail, one mesh drawn many times, chunks streamed in steps, and draw budgets per target"
type: feature
milestone: "Engine: 3D"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["3103", "3104", "3111"]
nick_input: none
completed:
---

# 3119 — Large 3D scenes

> **Unparked** (Nick, 2026-11-28, `docs/decisions.md`, *parity with the other engines is tier 2*): 3D moves to tier 2, the work that brings Shuyi to parity with the other engines. It starts when every id in `blocked_by` is done.

## Context

3103 culls back faces and draws every mesh it is given. The Bevy
coverage audit of 2026-11-28 (`docs/ROADMAP.md`, *Bevy's game
coverage*) found the 3D games that need more: open worlds and large
places of thousands of meshes (Bevy's `examples/large_scenes/`:
`bevy_city`, `bistro`, `caldera_hotel`), with frustum culling,
visibility ranges, instancing and streaming
(`crates/bevy_camera/src/visibility/`, `range.rs`;
`crates/bevy_camera/src/primitives.rs`; `examples/3d/visibility_range.rs`).
3343 (parked) skips 2D world items outside the camera and streams a
map's levels; nothing does it for 3D.

The view stays plain data with every draw in it: the painters cull and
pick levels, the rules never read the camera, and the snapshot text says
what the camera's pass left out. A view with draws taken out would lose
more than the camera's picture. 3104 paints its shadow map from the same
draws, so a tower behind the camera would lose its shadow on the ground in
view, and a mirrored camera could not show what stands behind the viewer.

Amended 2026-12-22 (audit): culling is per pass and leaves the view whole,
so shadows and mirrors keep their draws, and a posed mesh is no longer
culled by its bind pose.

## Nick input

None.

## Scope

**In:**
- **Bounds** (an Fx12 sphere and box) computed per mesh at load and
  stored with it (and in 3111's pack). A skinned or morphed draw is never
  culled by its bind pose alone: its sphere grows by `bounds_pad`, a
  percentage on the draw, 100 by default (a first value; step 2 tests it).
- **Culling per pass:** the view keeps every draw. One pure integer
  function in `shuyi_3d::view`, `visible(view, pass)`, gives the draws,
  billboards and instances a pass needs, and each painter asks it once
  per pass:
  - a camera's pass keeps what touches that camera's frustum;
  - the directional light's shadow map keeps the casters whose bounds,
    swept along the light's direction, touch the camera's frustum. A
    billboard with `casts_shadow` counts as a caster;
  - `MeshInstances` are tested one instance at a time.
- **Either order with 3117:** if 3117 is done, spot and point shadows and
  each cascade get a pass of their own here (what the light's own volume
  touches); if not, 3117 adds them.
- **Either order with 3134:** if 3134 is done, its mirrored camera asks
  `visible` with its own frustum; if not, 3134 does.
- **Snapshot text:** the draws the camera's pass leaves out are one line
  per mesh with their count, `culled`, so a large place stays readable.
- **Levels of detail:** `lods: [(max_distance, mesh)]` on a draw, picked
  by integer distance to the camera. Every pass of a view uses the
  camera's level, so a shadow matches its mesh. The last level may have no
  distance; past a last level that has one, nothing is drawn.
- **Instancing:** `MeshInstances { mesh, material, transforms }` as one
  draw, painted instanced by 3104 and looped by the raster.
- **Streaming:** a place split into chunks, each an asset group loaded
  in steps (ADR-0097, ADR-0128), loaded and dropped by the camera's
  distance with hysteresis.
- **Budgets:** draws and triangles per frame in the target profile
  (3017), counted in `limits` and `shuyi perf`.

**Out (do not do):**
- follow-ups written on 2026-12-20 for what the lines below leave out
  (`docs/ROADMAP.md`, *A game-vocabulary list*): 3148 (occlusion
  culling), 3149 (levels of detail made by `shuyi bake`, impostors),
  3150 (texture streaming), 3155 (terrain), 2930 (meshlets and
  GPU-driven drawing, research);
- occlusion culling and meshlets (until a measured scene needs them);
- 2D culling and level streaming (3343, parked);
- terrain generation.

**Estimated size:** about 1,500 lines (code 750, tests 500, docs 250).

**Split:** past 1,000 lines, split off streaming into a new ticket.

## Implementation steps

1. Read 3103, 3104, 3111, ADR-0097 and ADR-0128.
2. Compute and store bounds. Write `visible` with the camera's pass and
   the shadow pass, and call it in both painters. Sample 3102's arm clip
   at every key to test the padding.
3. Add levels of detail and instanced draws in both painters.
4. Add chunk streaming.
5. Add budgets; a bench scenario of a 10,000-mesh place per target.
6. Write the docs page.

## Acceptance criteria

- [ ] A mesh fully outside the frustum is counted `culled` in the snapshot
  text and the camera's pass doesn't submit it; one partly inside is
  drawn.
- [ ] In the `render` job, with the sun behind a tower that stands behind
  the camera, the tower's shadow lies on the ground in view, and the
  picture is pixel-equal to the one with culling off. (The raster paints
  no shadows yet, so this runs on the GPU painter.)
- [ ] At every key of the arm fixture's clip, no vertex is outside the
  draw's padded bounds.
- [ ] A draw at a distance past its first level uses its second mesh, and
  one past a last level with a distance is not drawn.
- [ ] 1,000 instances of one mesh are one draw call on the GPU painter
  (3341's counts).
- [ ] Walking through a streamed place keeps at most the profile's
  chunks loaded.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the frustum test, level picking, hysteresis.
- Property: over random scenes, the camera's pass keeps every draw whose
  bounds touch the frustum, and the shadow pass keeps every caster whose
  swept bounds touch it.
- Snapshot / integration: snapshot text; the bench scenario.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
