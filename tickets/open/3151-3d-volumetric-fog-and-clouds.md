---
id: "3151"
title: "Volumes of air in 3D: fog lit through a froxel grid with shafts of light, volumetric clouds that shadow the ground, and dust and haze as presets"
type: feature
milestone: "Engine: 3D"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: xhigh
status: todo
blocked_by: ["3117", "3121", "3124", "3127"]
nick_input: none
completed:
---

# 3151 — Volumes of air in 3D

## Context

From the game-vocabulary list of 2026-12-13 (`docs/ROADMAP.md`, *A
game-vocabulary list*): a public list of about 400 terms that people
hand to an agent so a game looks and feels right. Nick, 2026-12-20: "we
need all of this ticketed", after the MVP. This ticket takes its terms:
Volumetric Fog, Froxel Fog, Height Fog, Exponential Height Fog, God Rays
/ Light Shafts, Crepuscular Rays, Volumetric Clouds, Cloud Shadows, Dust
/ Haze.

3117 has exponential and height fog and a `FogVolume { box, density }`;
ADR-0011 §7's light shafts are a radial blur from the sun. Neither lets
a spot light show its cone in mist or a cloud hide the sun.

Amended 2026-12-22 (audit): 3127 is a blocker, since the cloud layer casts
its cloud shadows.

## Nick input

None.

## Scope

**In:**
- `VolumetricFog { density, anisotropy, height_falloff, volumes }`:
  light and shadow gathered into a view-aligned froxel grid and marched
  once; real shafts where shadows cut the fog.
- `Clouds { coverage, height, thickness, wind, seed }`: a ray-marched
  layer from tiling noise made at load from the seed, lit by the sun,
  casting 3127's cloud shadows from the same field.
- `Dust` and `Haze` presets of the fog, and a profile fall back to
  3117's analytic fog, listed in `limits`.

**Out (do not do):**
- weather particles (3152);
- the sky's own scattering (3130);
- fluid smoke (4310).

**Estimated size:** about 1,250 lines (code 800, tests 300, docs 150).

**Split:** past 1,000 lines, split off the clouds into a new ticket.
The edge to 3127 goes with the clouds.

## Implementation steps

1. Read 3117, 3121, 3127 and 3124's ADR and what they shipped (types,
   files, ADRs) before writing anything; where a name below differs from
   the shipped one, the shipped one wins.
2. Build the froxel grid and the fog march.
3. Add the cloud layer and tie its shadows to 3127.
4. Add the presets and the fall back.
5. Write the docs page.

## Acceptance criteria

- [ ] A spot light in fog shows a cone, and a pole in the cone cuts a
  dark shaft.
- [ ] The same seed gives the same clouds; `coverage` zero gives a clear
  sky and no ground shadow.
- [ ] A profile without volumes paints 3117's fog and says so in
  `limits`.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the froxel index of a view-space point; the phase function's
  integral.
- Snapshot / integration: goldens of the cone, the shaft and the clouds.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
