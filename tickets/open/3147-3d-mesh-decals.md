---
id: "3147"
title: "More 3D decals: mesh decals laid on a surface, and decals that change the normal and roughness under them"
type: feature
milestone: "Engine: 3D"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["3123", "3124"]
nick_input: none
completed:
---

# 3147 — More 3D decals

## Context

From the game-vocabulary list of 2026-12-13 (`docs/ROADMAP.md`, *A
game-vocabulary list*): a public list of about 400 terms that people
hand to an agent so a game looks and feels right. Nick, 2026-12-20: "we
need all of this ticketed", after the MVP. This ticket takes its terms:
Decals, Deferred Decals, Mesh Decals.

3123 projects `Decal { image, box }` onto depth and changes colour only.
A bullet dent, a wet footprint or a painted road line also changes how
the surface shines, and a modeller's decal is often a small mesh floated
over the surface.

Amended 2026-12-22 (audit): 3104 paints forward, so the normal and
roughness maps must reach the surface before it is lit, which raised the
model and the effort.

## Nick input

None.

## Scope

**In:**
- `Decal` gains optional `normal` and `roughness` pictures (the type is
  `#[non_exhaustive]`, so additive).
- A material flag `decal: true` for a mesh drawn with a depth offset and
  no shadow, read from glTF by a name suffix or an extra.
- A sort order among decals, and a cap per view in the target profile.

**Out (do not do):**
- decals placed by the simulation's hits (a game does that);
- clustered decals;
- 2D.

**Estimated size:** about 580 lines (code 300, tests 200, docs 80).

## Implementation steps

1. Read 3123 and 3124's ADR and what they shipped (types, files, ADRs)
   before writing anything; where a name below differs from the shipped
   one, the shipped one wins.
2. Add the two maps. 3104 paints forward, so its colour is already lit:
   normal and roughness must reach the surface before the lighting,
   through the surface targets 3124's ADR names or read in the material
   shader, and in the raster before its lighting.
3. Add mesh decals and the order.
4. Extend the decals page.

## Acceptance criteria

- [ ] A puddle decal makes a rough floor mirror-like inside its box
  only.
- [ ] A mesh decal 1 mm over a wall shows no z-fighting at 50 m in the
  golden.
- [ ] A dent decal lit from the left and from the right shows its
  highlight on opposite sides.
- [ ] Two overlapping decals paint in their order.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Snapshot / integration: goldens of each.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
