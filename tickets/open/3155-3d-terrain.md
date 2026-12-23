---
id: "3155"
title: "3D terrain: a height picture drawn in tiles with levels of detail, ground layers blended by a splat picture, collision from the same heights, and sculpting by `shuyi bake`"
type: feature
milestone: "Engine: 3D"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: xhigh
status: todo
blocked_by: ["3105", "3115", "3119", "3144"]
nick_input: none
completed:
---

# 3155 — 3D terrain

## Context

From the game-vocabulary list of 2026-12-13 (`docs/ROADMAP.md`, *A
game-vocabulary list*): a public list of about 400 terms that people
hand to an agent so a game looks and feels right. Nick, 2026-12-20: "we
need all of this ticketed", after the MVP. This ticket takes its terms:
Landscape Layers, Landscape Sculpting, Terrain Blending, Height Maps,
Tessellation (terrain tiles by distance).

3119's Out excludes terrain generation, and 3107 takes heights from a
Tiled layer for HD-2D only. 3105 makes the `Heightfield` that shapes and
the character mover collide with, built from a mesh by casting rays down;
this ticket fills one from the terrain's own heights.

Amended 2026-12-22 (audit): 3105 is a blocker, since its `Heightfield` is
what this ticket fills, and the docs have a snippet in place of a change
to an example that no blocker brings.

## Nick input

None.

## Scope

**In:**
- A `terrain` asset kind: a 16-bit height picture, a splat picture and
  up to four of 3144's layers (more by tiles), as a format plugin with
  its golden row.
- Drawn as tiles with distance levels and stitched edges; normals from
  the heights; things placed on it may blend into the ground at their
  base.
- 3105's `Heightfield` built from the same asset with no ray casts, a
  height for each grid point, so what is seen is what is stood on.
- `shuyi bake --terrain`: heights from 2118's noise with erosion steps,
  or edits as data (raise, lower, smooth, flatten at a rect) applied in
  order, so an agent sculpts by writing lines.

**Out (do not do):**
- an in-window sculpting tool (the studio's);
- caves and overhangs;
- scattering things on it (4311).

**Estimated size:** about 1,400 lines (code 850, tests 350, docs 200).

**Split:** past 1,000 lines, split off the bake's generation and edits
(the fourth bullet) into a new ticket.

## Implementation steps

1. Read 3115, 3119, 3105 and 3144 and what they shipped (types, files,
   ADRs) before writing anything; where a name below differs from the
   shipped one, the shipped one wins.
2. Add the kind and its reader.
3. Draw the tiles with levels and stitching.
4. Wire the heightfield.
5. Add the bake.
6. Write the docs page, with a compiled snippet in `site/snippets/` that
   loads a small terrain, draws it and walks 3105's mover over it.

## Acceptance criteria

- [ ] No crack shows between tiles of different levels in the golden.
- [ ] A sphere cast straight down on the terrain (3105's `shape_cast`)
  stops on the drawn surface within one unit.
- [ ] Two bakes with one seed are byte-equal; a `flatten` edit yields a
  flat rect at its height.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: a tile's stitched indices; an edit's bounds.
- Snapshot / integration: goldens at two distances.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
