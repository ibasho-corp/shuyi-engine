---
id: "3144"
title: "Layered 3D materials: layers blended by vertex colour, by height or by a mask, triplanar mapping with no UVs, and sampling that hides a texture's repeat"
type: feature
milestone: "Engine: 3D"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["3116", "3143"]
nick_input: none
completed:
---

# 3144 — Layered 3D materials

## Context

From the game-vocabulary list of 2026-12-13 (`docs/ROADMAP.md`, *A
game-vocabulary list*): a public list of about 400 terms that people
hand to an agent so a game looks and feels right. Nick, 2026-12-20: "we
need all of this ticketed", after the MVP. This ticket takes its terms:
Layered Materials, Material Blending, Vertex Color Blending,
Height-Based Blending, Triplanar Mapping, Tileable Textures, Texture
Bombing / Anti-Tiling, Stochastic Texturing.

3116 blends a surface with what is behind it, never two materials on one
surface. Other engines give these as built-in kinds an agent names, so a
game writes no shader of its own for them. 3116's maps have no height;
3143 adds the `height` picture that the blend by height reads.

Amended 2026-12-22 (audit): 3143's height map blocks this ticket, and
3123's own shaders, which nothing here uses, no longer do.

## Nick input

None.

## Scope

**In:**
- `Material::Layered { layers: [..4], blend: VertexColour | Mask(id) |
  Height { contrast } }`: up to four `Pbr` layers mixed per pixel;
  height blending makes sand settle in the cracks of stone. The height is
  each layer's `height` picture (3143), read without its parallax march; a
  layer without one counts as flat, at half height.
- `mapping: Triplanar { scale, sharpness }` on a layer, for meshes with
  no UVs.
- `sampling: Stochastic`: hex-tile sampling that breaks the repeat
  (Heitz and Neyret's published method), with contrast kept.
- The software raster does the blends, and lists triplanar and
  stochastic in `limits` if too slow.

**Out (do not do):**
- wetness, snow and wear on top (3146);
- terrain's own layers (3155);
- a node editor for materials.

**Estimated size:** about 1,050 lines (code 600, tests 300, docs 150).

**Split:** past 1,000 lines, split off stochastic sampling into a new
ticket.

## Implementation steps

1. Read 3116 and 3143 and what they shipped (types, files, ADRs) before
   writing anything; where a name below differs from the shipped one,
   the shipped one wins.
2. Add the layered kind and its three blends.
3. Add triplanar mapping.
4. Add stochastic sampling.
5. Write the docs page.

## Acceptance criteria

- [ ] A plane painted red to green in vertex colour shows layer one at
  the red end and layer two at the green end.
- [ ] With `Height`, sand over stone shows in the low parts of the stone's
  height picture and not on its high parts; with no height picture on
  either layer the two mix evenly.
- [ ] A cube with no UVs shows the texture unstretched on every face.
- [ ] A 20 × 20 repeat of one tile shows no grid in the golden's
  autocorrelation test, under the measured bound.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the blend weights sum to one; the hex-tile weights.
- Snapshot / integration: a golden per feature.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
