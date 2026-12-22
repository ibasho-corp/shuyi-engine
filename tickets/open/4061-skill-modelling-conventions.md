---
id: "4061"
title: "Modelling conventions an agent can follow: bevels, weighted normals, smoothing, trim sheets, tiling textures and kits, in the Blender section of shuyi-import-art"
type: feature
milestone: "Engine: 3D"
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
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
  three sentences, then the single calls of Blender's API that do it
  headless, in prose and inline code, never a program (ADR-0227 §5: the
  scripts are the game's own, and `cargo xtask check-bpy` fails a fenced
  one). The terms are a bevel modifier and a weighted-normal modifier,
  auto-smooth by angle, decimate to a level of detail, UVs laid onto a
  trim sheet, and a kit of modular pieces on a grid, exported as named
  glTF nodes for 3115. The page also says how to check the result: the glTF import's own problems, 4008's sheet
  or a 3D frame.
- A size and scale convention: one unit is a metre, a door is two, with
  a figure to model beside. Pieces of a kit end on whole units, so two
  walls side by side meet with no gap.

**Out (do not do):**
- engine features;
- sculpting or character modelling;
- any Blender script, or a kit made by one, in the engine's repository:
  the bridge's ADR forbids it.

## Implementation steps

1. Read the `document` skill, the Blender section of
   `skills/shuyi-import-art/SKILL.md`, ADR-0227 and 3115.
2. Write the page.
3. Follow it once by hand outside the repository, and import the result:
   the completion notes say what it gave.
4. Run `cargo xtask check-bpy`, `docs-rules` and `check-links`.

## Acceptance criteria

- [ ] Every term this ticket takes has a heading with the calls that do
  it or a named step.
- [ ] The page says how to check a model, and names the glTF import and
  4008's sheet for it.
- [ ] `cargo xtask check-bpy` and `cargo shuyi check-skills skills` pass.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- None beyond the two checks above: the page is prose.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
