---
id: "3142"
title: "More physically based materials in 3D: clear coat, anisotropy, sheen, iridescence and transmission from glTF's extensions, on a named GGX model that keeps its energy"
type: feature
milestone: "Engine: 3D"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["3116"]
nick_input: none
completed:
---

# 3142 — More physically based materials in 3D

## Context

From the game-vocabulary list of 2026-12-13 (`docs/ROADMAP.md`, *A
game-vocabulary list*): a public list of about 400 terms that people
hand to an agent so a game looks and feels right. Nick, 2026-12-20: "we
need all of this ticketed", after the MVP. This ticket takes its terms:
PBR (Physically Based Rendering), Metallic / Roughness Workflow, GGX /
Microfacet BRDF, Multi-Scatter Energy Compensation, Clear Coat,
Anisotropy, Sheen, Thin-Film Iridescence, Transmission, Translucency.

3116's Out excludes clearcoat, anisotropy, transmission and the other
`KHR_materials_*` extensions and names no follow-up; its `Pbr` names no
reflectance model. Car paint, brushed metal, cloth, soap bubbles and
glass each need one.

Amended 2026-12-22 (audit): the model is 3116's, to which this ticket adds
multi-scatter compensation, and the new fields are of its `Pbr` variant.

## Nick input

None.

## Scope

**In:**
- 3116's model gains a multi-scatter compensation lookup, tested by a
  white furnace. 3116's docs and reference state the model, GGX with a
  height-correlated visibility term; where 3116 shipped without naming
  it, this ticket does.
- `Pbr` gains optional `clear_coat`, `anisotropy`, `sheen`,
  `iridescence` and `transmission` (with `ior` and `volume`), read from
  `KHR_materials_clearcoat`, `_anisotropy`, `_sheen`, `_iridescence`,
  `_transmission`, `_ior` and `_volume`. 3116's `Pbr` variant is
  `#[non_exhaustive]` (ADR-0039 §6), so the fields are additive; step 1
  checks it shipped so, and without it they are a break with a
  `Breaking:` line.
- Transmission samples the opaque scene behind, blurred by roughness.
- A profile lists the lobes it lacks in `limits`, and the material falls
  back to plain `Pbr`.

**Out (do not do):**
- subsurface and skin (3145);
- refraction through water (3154);
- ray-traced transmission (2911).

**Estimated size:** about 1,150 lines (code 650, tests 350, docs 150).

**Split:** past 1,000 lines, split off transmission into a new ticket.

## Implementation steps

1. Read 3116 and 3102 and what they shipped (types, files, ADRs) before
   writing anything; where a name below differs from the shipped one,
   the shipped one wins.
2. Write the model's reference and the furnace test.
3. Add each lobe with its glTF reader and golden.
4. Write the docs page with the Khronos sample models' expected look
   described, not shipped.

## Acceptance criteria

- [ ] A white rough sphere in a white furnace loses under 2 percent of
  its energy at every roughness.
- [ ] A clear-coated rough ball shows a sharp highlight over a broad
  one.
- [ ] A glTF using an extension the profile lacks loads, with one
  warning naming it.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: each lobe's value at normal incidence.
- Snapshot / integration: a golden per lobe.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
