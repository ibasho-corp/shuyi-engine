---
id: "4061"
title: "Modelling conventions an agent can follow: bevels, weighted normals, smoothing, trim sheets, tiling textures and kits, in the Blender section of shuyi-import-art"
type: feature
milestone: "Engine: 3D"
tier: 2
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["3115"]
nick_input: none
completed:
---

# 4061 — Modelling conventions an agent can follow

## Context

From the game-vocabulary list of 2026-12-13 (`docs/ROADMAP.md`, *A
game-vocabulary list*): a public list of about 400 terms that people
hand to an agent so a game looks and feels right. Nick, 2026-12-20: "we
need all of this ticketed", after the MVP. This ticket takes its terms:
Bevel / Chamfer Edges, Weighted Normals, Smoothing Groups, Silhouette
Detail, Kitbashing, Modular Assets, Trim Sheets, Tileable Textures,
Texture Atlases, Mesh Simplification (a decimate step), Mipmapping
(texel density).

These terms are how a model is made, not what the engine draws.
`skills/shuyi-import-art/SKILL.md` has a 'Models from Blender' section
for headless scripts that write `.glb` files (4007, done), and says
nothing of how to make a model that looks right.

## Nick input

None.

## Scope

**In:**
- A reference page in `skills/shuyi-import-art/`: each term in two or
  three sentences, then the Blender Python that does it headless (a
  bevel modifier and a weighted-normal modifier, auto-smooth by angle,
  decimate to a level of detail, UVs laid onto a trim sheet, a kit of
  modular pieces on a grid exported as named glTF nodes for 3115), and
  how to check the result with the sprite-sheet render (4008) or a 3D
  frame.
- A size and scale convention: one unit is a metre, a door is two, with
  a reference figure in the kit.
- A small example kit (a wall, a corner, a door, a floor) made only by
  the page's scripts, so the page is tested.

**Out (do not do):**
- engine features;
- sculpting or character modelling;
- shipping any model not made by the scripts.

## Implementation steps

1. Read the `document` skill, the Blender section of
   `skills/shuyi-import-art/SKILL.md`, ADR-0227 and 3115.
2. Write the page and its scripts.
3. Make the kit with them and load it.
4. Run `cargo xtask docs-rules` and `check-links`.

## Acceptance criteria

- [ ] Every term this ticket takes has a heading with a script or a
  named step.
- [ ] The kit builds from the scripts alone in the skill examples gate
  (skipped with a message where Blender is absent, as 4007's are).
- [ ] Two walls of the kit placed side by side meet with no gap.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- The skill examples gate on the kit's scripts.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
