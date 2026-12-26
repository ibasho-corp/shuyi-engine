---
id: "3149"
title: "Levels of detail made for you in 3D: a mesh's import settings ask for its levels and an octahedral impostor, `shuyi bake` derives them, and levels cross-fade by dither"
type: feature
milestone: "Engine: 3D"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["3119", "3111"]
nick_input: none
completed:
---

# 3149 — Levels of detail made for you in 3D

## Context

From the game-vocabulary list of 2026-12-13 (`docs/ROADMAP.md`, *A
game-vocabulary list*): a public list of about 400 terms that people
hand to an agent so a game looks and feels right. Nick, 2026-12-20: "we
need all of this ticketed", after the MVP. This ticket takes its terms:
Level of Detail, Mesh Simplification, Impostors, Octahedral
Impostors, Tree Impostors, Billboards, Dithered Level-of-Detail Transition,
Silhouette Detail.

3119 swaps `lods: [(max_distance, mesh)]` that an artist made. An agent
has no artist: it needs the levels made from the one mesh, and a far
tree drawn as a picture. 4008 renders sprite sheets from models offline,
for 2D.

`shuyi bake` turns a game's sources into one pack, and `shuyi bake
--check` proves the pack equal to them. A command of its own that writes
levels beside a mesh would fall outside that: when the model is exported
again, its levels would still come from the old one, and nothing would say
so. ADR-0057 has the place for such a choice: a `.meta` file beside the
source, or a `_folder.meta` for a folder, with a typed section per step.

Amended 2026-12-22 (audit): the levels and the impostor are import
settings that a plain `shuyi bake` reads and `--check` proves, in place of
flags of their own.

## Nick input

None.

## Scope

**In:**
- **An import settings section, `lods`** (ADR-0057), registered by the 3D
  module: `tree.glb.meta` holds `(lods: (levels: 3, error_mm: 8, impostor:
  true))`, and a `_folder.meta` sets a folder of trees. Its default is no
  levels and no impostor. Integers and bools only (ADR-0057 §9).
- **An asset kind, `MeshLods`**, read from the same glTF file: the levels'
  meshes and the impostor's atlas. It is `Bakeable`, like 3111's kinds, so
  the pack holds it under the mesh's path, and `Bake::check` derives it
  again from the source and compares. The bake command gains no flag.
- **The levels:** quadric-error simplification (our own code, or a crate
  under MIT or Apache-2.0 checked with `cargo deny`), keeping UV seams and
  the silhouette within the error. The result is the same bytes on every
  machine, or `--check` would fail on another one.
- **The impostor:** the mesh rendered by `shuyi_3d::raster` from the
  directions of an octahedral grid into an atlas of colour, normal and
  depth, drawn as a billboard that picks and blends the three nearest
  views.
- **Without a pack** (a development build) the levels are derived when the
  mesh loads. Step 5 times it on a 10,000-triangle mesh. Past 100 ms (a
  limit chosen here), such a build draws the full mesh at every distance
  and lists that in `limits` instead.
- `level_fade: Dither { band }` in 3119's draw: two levels, or the last
  level and nothing, cross-fade by a screen-door pattern.

**Out (do not do):**
- hierarchical levels for whole districts (2930);
- virtual geometry (2930);
- a cache of baked files (step 5's numbers say whether one is worth a
  ticket);
- simplifying skinned meshes.

**Estimated size:** about 1,300 lines (code 800, tests 350, docs 150).

**Split:** past 1,000 lines, split off impostors into a new ticket.

## Implementation steps

1. Read 3119 and 3111 and what they shipped (types, files, ADRs), and
   ADR-0057, before writing anything; where a name below differs from the
   shipped one, the shipped one wins.
2. Write the simplifier with its error bound.
3. Add the `lods` section and `MeshLods`, and bake it.
4. Add the dither fade, then the impostor and its draw.
5. Time the levels and the impostor of a 10,000-triangle mesh at load and
   in the bake, and write the numbers in the completion notes.
6. Document the section in `docs/formats.md`, *Import settings*.

## Acceptance criteria

- [ ] A 10,000-triangle sphere at half the triangles stays within the
  error bound of the original, and gives the same bytes on native and
  wasm32 (a row of the golden table).
- [ ] A plain `shuyi bake` of a game with a `lods` section puts the levels
  in the pack, and `BakeInput` has no new field.
- [ ] A mesh or its `lods` section changed after the bake fails `shuyi bake
  --check`, naming the file.
- [ ] An impostor of a tree seen from 16 directions is within tolerance
  of the mesh's silhouette at its switch distance.
- [ ] Mid-fade, each pixel shows exactly one of the two levels, and past
  the last level's band nothing is drawn.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: an edge collapse's quadric; the octahedral mapping round trip; a
  file's own section over its folder's.
- Snapshot / integration: goldens of a level and an impostor.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
