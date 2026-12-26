---
id: "3123"
title: "A game's own 3D materials and decals: WGSL material functions over the standard lit inputs with a fallback, and images projected onto meshes"
type: feature
milestone: "Engine: 3D"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["3116", "2327", "3124"]
nick_input: none
completed:
---

# 3123 — A game's own 3D materials, and decals

> **Unparked** (Nick, 2026-11-28, `docs/decisions.md`, *parity with the other engines is tier 2*): 3D moves to tier 2, the work that brings Shuyi to parity with the other engines. It starts when every id in `blocked_by` is done.

## Context

3116 gives 3D materials fixed shading models. 2327 (parked) lets a game
write WGSL effect passes and 2D sprite materials. The Bevy coverage
audit of 2026-11-28 (`docs/ROADMAP.md`, *Bevy's game coverage*) found
two 3D surface looks no ticket mentions: a game's own material shader
(animated water, a stylised look; Bevy's
`crates/bevy_pbr/src/extended_material.rs`,
`examples/shader/extended_material.rs`, `examples/3d/animated_material.rs`),
and decals that project an image onto meshes for marks, footprints and
signs (`crates/bevy_pbr/src/decal`; `examples/3d/decal.rs`,
`clustered_decals.rs`).

Amended 2026-12-22 (audit): a light can run a game's material function too,
and `Decal` may grow.

## Nick input

None.

## Scope

**In:**
- **Custom materials:** `Custom { shader, params, fallback }`, a WGSL
  fragment function over 3116's standard lit inputs, with parameters as
  data, following 2327's asset and parameter design and its hot reload.
  Only the GPU painter runs it; the raster draws the fallback material
  and lists it in `limits`; target profiles (3017) say which targets run
  it.
- **Decals:** `Decal { image, box: FxTransform, order }` in the 3D view
  as plain data, projected onto depth in integers by the raster as the
  reference and by a box pass on the GPU, capped per target and counted
  in `limits`. Rules keep marks as state; the view builds decals. `Decal`
  is `#[non_exhaustive]` with a `new` (ADR-0039), so 3147's maps are
  additive.
- **A light function:** the same material function on a light, given the
  light's direction and time, set in a field this ticket adds to the light.
  Only the GPU painter runs it; the raster draws the plain light and lists
  it in `limits`.

**Out (do not do):**
- follow-ups written on 2026-12-20 for what the lines below leave out
  (`docs/ROADMAP.md`, *A game-vocabulary list*): 3124 (the vertex stage
  and compute), 3147 (mesh decals, normal and roughness decals), 3153
  (water);
- vertex shaders and compute;
- clustered decals with normal and roughness maps.

**Estimated size:** about 1,200 lines (code 600, tests 370, docs 230).

**Split:** past 1,000 lines, split off the light function (the third bullet)
into a new ticket.

## Implementation steps

1. Read 3116, 2327, 3104, 3017 and 3124's ADR, which says which painter
   runs a game's 3D shader.
2. Add the custom material kind and its fallback path.
3. Add decals in both painters.
4. Write the docs page: water and footprints.

## Acceptance criteria

- [ ] A custom material on a target without the GPU painter draws its
  fallback and appears in `limits`.
- [ ] A decal on a floor appears in both painters' pictures, matching
  within the measured tolerance.
- [ ] A light function changes a light over time in the GPU painter's
  picture; the raster draws the plain light and lists it in `limits`.
- [ ] An edited shader reloads in a running debug build.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: parameter parsing, the decal box.
- Snapshot / integration: raster goldens; render-job comparisons.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
