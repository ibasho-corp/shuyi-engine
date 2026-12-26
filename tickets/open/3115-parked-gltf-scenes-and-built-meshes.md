---
id: "3115"
title: "glTF scenes as 3D levels and meshes a game builds: the node tree flattened with extras as placements, shape primitives and a mesh builder in Fx12, and 3D lines"
type: feature
milestone: "Engine: 3D"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["3102", "3103"]
nick_input: none
completed:
---

# 3115 — glTF scenes and meshes a game builds

> **Unparked** (Nick, 2026-11-28, `docs/decisions.md`, *parity with the other engines is tier 2*): 3D moves to tier 2, the work that brings Shuyi to parity with the other engines. It starts when every id in `blocked_by` is done.

## Context

3102 loads meshes, materials, skeletons and clips from glTF, and its
**Out** leaves "glTF's node tree and scenes (a level with many placed
meshes)", saying to write a ticket if 3108 needs one. No ticket gives a
game a mesh builder or shape meshes, and 3107 would write a private one for
its terrain (one mesh per chunk of tiles). The Bevy coverage audit of 2026-11-28 (`docs/ROADMAP.md`,
*Bevy's game coverage*) found the 3D games these leave out: levels made
in Blender with spawn points and doors, voxel and procedurally built
worlds, and 3D board games built from primitives. Bevy loads glTF
scenes with node extras (`crates/bevy_gltf/src/assets.rs`;
`examples/gltf/load_gltf_extras.rs`), builds shape meshes
(`crates/bevy_mesh/src/primitives/dim3/`; `examples/3d/3d_shapes.rs`,
`generate_custom_mesh.rs`) and draws lines (`examples/3d/lines.rs`).

Amended 2026-12-22 (audit): the split into two tickets is due at pickup, not
past a line count, and the claim that the 3D labyrinth builds its own
meshes is gone (it places glTF ones).

## Nick input

None.

## Scope

**In:**
- **A scene kind,** `level.glb#scene/Main`: nodes flattened in file
  order into `{ name, world FxTransform, mesh, material override,
  extras }`, floats to Fx12 by bits as 3102 does. Extras parse into a
  small typed map the game reads as its own placements (spawn points,
  triggers, doors), as 1124 reads map objects. A text dump and hash; a
  fuzz target and a golden row (ADR-0007).
- **Static collision** from named nodes into 3105's static meshes.
  **Either order with 3105:** if 3105 is done, build them; if not,
  nothing to do (3105 reads collision nodes from this kind).
- **Shapes:** `shuyi_3d::mesh::shapes` (cuboid, sphere, cylinder,
  capsule, cone, torus, plane) building 3102's `Mesh` in Fx12 with
  normals and texels, equal on every target.
- **A mesh builder:** push vertices, triangles and quads with per-vertex
  colours, for voxel chunks, procedural levels and a skin's terrain.
- **Lines:** `Line3 { points, colour, width }` items in the 3D view,
  painted by both painters.
- A game rebuilds a mesh from its state in the view layer, never in the
  rules.

**Out (do not do):**
- glTF instancing extensions (3119);
- scenes that inherit other scenes (2294 does it for ECS scenes);
- editing a level in the engine.

**Estimated size:** about 1,500 lines (code 700, tests 550, docs 250).

**Split:** past 1,000 lines, split off shapes, the builder, lines and the
view-layer rebuild into a new ticket. The estimate is past that already, so
step 1 does it before any code: about 750 lines each. The new ticket waits
on 3102 and 3103 alone, takes this one's three criteria on the sphere, the
cube and `Line3`, and takes this one's place in the `blocked_by` of 3107
and 3156, which need the builder and not the scenes.

## Implementation steps

1. Read 3102's loader, 3103's view, 3105's static meshes and 1124. Write
   the split's ticket (`write-ticket`), fix the edges it names, and cut
   this ticket's title, scope and criteria to the scenes.
2. Add the scene kind, its flattening and extras.
3. Add collision nodes as the clause says.
4. In the split's ticket: the shapes and the builder; then `Line3` in both
   painters.
5. Write the docs page: a level with doors from extras.

## Acceptance criteria

- [ ] A fixture `.glb` with three placed meshes and a spawn point loads
  to its golden dump, equal on wasm32.
- [ ] A sphere of radius 1 has every vertex at distance 1 within one
  Fx12 unit.
- [ ] A builder-made cube equals the `cuboid` shape's mesh.
- [ ] A `Line3` appears in the raster's frame-png golden.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: flattening, extras, each shape.
- Property: fuzzing the scene loader.
- Snapshot / integration: golden rows; frame-png.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
