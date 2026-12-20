---
id: "3143"
title: "Depth and fine detail on 3D surfaces: height maps with parallax occlusion mapping, and detail normal and detail colour maps that repeat up close"
type: feature
milestone: "Engine: 3D"
tier: 2
model: opus-5.5 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: ["3116"]
nick_input: none
completed:
---

# 3143 — Depth and fine detail on 3D surfaces

## Context

From the game-vocabulary list of 2026-12-13 (`docs/ROADMAP.md`, *A
game-vocabulary list*): a public list of about 400 terms that people
hand to an agent so a game looks and feels right. Nick, 2026-12-20: "we
need all of this ticketed", after the MVP. This ticket takes its terms:
Normal Maps, Detail Normal Maps, Roughness Maps, Height Maps, Parallax
Occlusion Mapping (POM), Detail Textures, Albedo / Base Color.

3116's Out excludes parallax mapping and names no follow-up, and nothing
adds a second, finer map that hides a stretched texture up close.

## Nick input

None.

## Scope

**In:**
- `height: Some { image, scale, steps }` on a material: parallax
  occlusion mapping with a step count from the view angle, and
  self-shadow as an option.
- `detail: Some { normal, colour, scale, fade }`: maps tiled at their
  own scale, blended in near the camera.
- A profile without them lists them in `limits` and paints the base
  maps.

**Out (do not do):**
- real displacement of the mesh (2929);
- 2D normal maps (2328);
- terrain layers (3155).

**Estimated size:** about 650 lines (code 350, tests 200, docs 100).

## Implementation steps

1. Read 3116 and what they shipped (types, files, ADRs) before writing
   anything; where a name below differs from the shipped one, the
   shipped one wins.
2. Add the height march and its raster reference.
3. Add the detail maps.
4. Extend the materials page.

## Acceptance criteria

- [ ] A brick wall seen at 20 degrees shows mortar hidden behind brick
  in the golden.
- [ ] Detail weight is zero past `fade` and one at the camera, with a
  test at each end.
- [ ] A material with neither paints as before.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the march on a step-shaped height.
- Snapshot / integration: near and far goldens.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
