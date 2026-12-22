---
id: "3145"
title: "Light through 3D surfaces: subsurface scattering in screen space, two-sided foliage with backlit leaves and alpha to coverage, and skin and eye materials"
type: feature
milestone: "Engine: 3D"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["3116", "3117", "3121"]
nick_input: none
completed:
---

# 3145 — Light through 3D surfaces

## Context

From the game-vocabulary list of 2026-12-13 (`docs/ROADMAP.md`, *A
game-vocabulary list*): a public list of about 400 terms that people
hand to an agent so a game looks and feels right. Nick, 2026-12-20: "we
need all of this ticketed", after the MVP. This ticket takes its terms:
Subsurface Scattering (SSS), Screen-Space Subsurface Scattering,
Translucency, Two-Sided Foliage Shading, Foliage Translucency, Leaf
Backlighting, Alpha-to-Coverage, Skin Shading, Eye Shading.

3102 gives a material `double_sided` and alpha blending. Nothing lets
light pass through a leaf, an ear or a candle, and a character's face
and eyes look like plastic without it.

## Nick input

None.

## Scope

**In:**
- `Material::Subsurface { colour, radius }`: a separable screen-space
  blur of the diffuse light by a burley profile; `Skin` is a preset of
  it with two specular lobes.
- `Material::Foliage { transmission }`: two-sided, lit from behind by
  the light's far side, with `alpha: Coverage` (alpha to coverage under
  MSAA, dithered otherwise).
- `Material::Eye { iris, ior, sclera }`: a refracted iris under a clear
  cornea with its own highlight.
- Fall backs: wrap lighting where the profile lacks the blur pass,
  listed in `limits`.

**Out (do not do):**
- hair (3165);
- transmission through glass (3142);
- ray-traced translucency (2911).

**Estimated size:** about 1,100 lines (code 650, tests 300, docs 150).

**Split:** past 1,000 lines, split off the eye material into a new
ticket.

## Implementation steps

1. Read 3116, 3117 and 3121 and what they shipped (types, files, ADRs)
   before writing anything; where a name below differs from the shipped
   one, the shipped one wins.
2. Add the subsurface kind and the blur.
3. Add foliage and alpha to coverage.
4. Add the eye material.
5. Write the docs page.

## Acceptance criteria

- [ ] A thin slab lit from behind glows in its subsurface colour on the
  camera's side.
- [ ] A leaf between the sun and the camera is brighter than one lit
  from the front.
- [ ] A cut-out leaf's edge under 4× MSAA has more than two coverage
  levels.
- [ ] The eye's iris shifts under the cornea as the view turns, within
  tolerance of the golden.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the profile's kernel sums to one.
- Snapshot / integration: a golden per material.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
