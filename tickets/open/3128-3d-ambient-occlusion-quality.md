---
id: "3128"
title: "3D ambient occlusion with a named method: horizon-based GTAO, bent normals, specular occlusion and micro-shadowing from a material's occlusion map"
type: feature
milestone: "Engine: 3D"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["3121", "3116"]
nick_input: none
completed:
---

# 3128 — 3D ambient occlusion with a named method

## Context

From the game-vocabulary list of 2026-12-13 (`docs/ROADMAP.md`, *A
game-vocabulary list*): a public list of about 400 terms that people
hand to an agent so a game looks and feels right. Nick, 2026-12-20: "we
need all of this ticketed", after the MVP. This ticket takes its terms:
Ambient Occlusion (AO), SSAO, HBAO+, GTAO, Horizon-Based Occlusion, Bent
Normals, Specular Occlusion, Micro-Shadowing, Skylight Occlusion.

3121 leaves ambient occlusion to this ticket, which adds the effect and
its method. HBAO+ is NVIDIA's own library and is not used; the published
horizon-based and GTAO methods are implemented here.

Amended 2026-12-22 (audit): the `AmbientOcclusion` effect itself is added
here, no longer by 3121.

## Nick input

None.

## Scope

**In:**
- `AmbientOcclusion { method: Ssao | Gtao, radius, strength }`: a new
  effect of ADR-0011 §7's list, following the growth rule of 3121's ADR,
  with `Gtao` the default where the profile allows.
- The pass also writes a bent normal, and image-based and sky light
  (3118, 3131) are sampled along it and scaled by the occlusion
  (skylight occlusion).
- Specular occlusion from the occlusion and roughness, and
  micro-shadowing of direct light from 3116's occlusion maps.
- A CPU reference of the horizon search on the raster's depth, for the
  goldens.

**Out (do not do):**
- ray-traced and distance-field ambient occlusion (2911, 2928);
- baked occlusion (3116 has it);
- 2D.

**Estimated size:** about 900 lines (code 500, tests 300, docs 100).

## Implementation steps

1. Read 3121 and 3116 and what they shipped (types, files, ADRs) before
   writing anything; where a name below differs from the shipped one,
   the shipped one wins.
2. Write the horizon search and its reference.
3. Add bent normals and the two occlusion terms to the lighting.
4. Add the docs page.

## Acceptance criteria

- [ ] A box on a floor darkens the contact line and not the open floor,
  within tolerance of the golden.
- [ ] A shiny sphere in a cave shows no sky reflection where the bent
  normal is blocked.
- [ ] A profile without the effect lists it in `limits`.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the horizon integral against a closed form on a step.
- Snapshot / integration: goldens with each method.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
