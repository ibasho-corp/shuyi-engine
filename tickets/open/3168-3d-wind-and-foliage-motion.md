---
id: "3168"
title: "Wind moves 3D foliage: 4313's wind bends grass and trees in the vertex stage by baked pivots and weights, grass is drawn by the thousand, and it parts around what walks through"
type: feature
milestone: "Engine: 3D"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["3124", "3119", "4313", "3145"]
nick_input: none
completed:
---

# 3168 — Wind moves 3D foliage

## Context

From the game-vocabulary list of 2026-12-13 (`docs/ROADMAP.md`, *A
game-vocabulary list*): a public list of about 400 terms that people
hand to an agent so a game looks and feels right. Nick, 2026-12-20: "we
need all of this ticketed", after the MVP. This ticket takes its terms:
Foliage Wind Animation, Vertex Wind, Pivot Painter, Grass Instancing,
Grass Interaction, Wind System (in 3D), Ground Cover.

3123's Out excludes the vertex stage and 2370's Out excludes wind that
bends grass. 3119 draws `MeshInstances` that never move.

Amended 2026-12-22 (audit): 3145 is a blocker, and the pivots are asked for
in the mesh's import settings, not by a bake flag.

## Nick input

None.

## Scope

**In:**
- `Material::Foliage` (3145) gains `wind: { trunk, branch, leaf }`: the
  vertex stage bends by 4313's wind, using per-vertex pivots and weights
  baked by a plain `shuyi bake` from a `pivots` import settings section
  beside the mesh (ADR-0057, as 3149's `lods`; from the mesh's hierarchy or
  from vertex colour), the idea Unreal calls pivot painter.
- `GrassField { density, blade, area, seed }`: blades made in the vertex
  stage from 3119's instances, culled by distance with a dithered fade.
- `Benders`: up to a fixed count of spheres a game gives each frame;
  grass leans away from them.
- View only: the rules never read a blade.

**Out (do not do):**
- 2D sway (4313);
- placing the grass by rules (4311);
- cutting grass.

**Estimated size:** about 1,050 lines (code 650, tests 250, docs 150).

**Split:** past 1,000 lines, split off the grass field into a new
ticket.

## Implementation steps

1. Read 3124's ADR, 3119, 3145 and 4313 and what they shipped (types,
   files, ADRs) before writing anything; where a name below differs from
   the shipped one, the shipped one wins.
2. Add the `pivots` section and its bake.
3. Add the wind in the vertex stage.
4. Add the grass field and the benders.
5. Write the docs page.

## Acceptance criteria

- [ ] With the wind at zero no vertex moves.
- [ ] A mesh changed after its bake fails `shuyi bake --check`, naming the
  file.
- [ ] A tree's trunk sways less than its leaves, and a leaf turns about
  its own pivot in the golden pair.
- [ ] Grass within a bender's radius leans away from its centre.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the bend function at zero and full wind.
- Snapshot / integration: two frames of a tree and a field.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
