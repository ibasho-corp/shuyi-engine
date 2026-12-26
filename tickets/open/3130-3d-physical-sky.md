---
id: "3130"
title: "A physical sky in 3D views: Rayleigh and Mie scattering, aerial perspective on far things, a star field and a moon, driven by the sun's direction"
type: feature
milestone: "Engine: 3D"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["3117", "3121"]
nick_input: none
completed:
---

# 3130 — A physical sky in 3D views

## Context

From the game-vocabulary list of 2026-12-13 (`docs/ROADMAP.md`, *A
game-vocabulary list*): a public list of about 400 terms that people
hand to an agent so a game looks and feels right. Nick, 2026-12-20: "we
need all of this ticketed", after the MVP. This ticket takes its terms:
Physical Sun & Sky, Physical Sky Atmosphere, Rayleigh Scattering, Mie
Scattering, Aerial Perspective, Sky Dome, Star Field / Night Sky,
Moonlight.

3117's sky is `Procedural { sun_dir, turbidity, colours }` or a cube.
Bevy's atmosphere and Unreal's Sky Atmosphere compute the sky from
scattering, tint distant hills by the air between, and turn to night by
themselves.

## Nick input

None.

## Scope

**In:**
- `Sky::Atmosphere { rayleigh, mie, ozone, planet_radius }` with lookup
  pictures (transmittance, multi-scatter, sky view) computed at load,
  after Hillaire's published method.
- Aerial perspective: far draws take the air's colour and loss by
  distance.
- `night: { stars: seed, density, moon: dir, phase }`: a star field from
  a seed and a moon disc that lights the scene as a second directional
  light.
- The sun and moon directions are data a game's clock may drive (2369's
  light cycle for 3D).

**Out (do not do):**
- clouds and fog volumes (3151);
- the sky lighting the scene (3131);
- a 2D sky (4138).

**Estimated size:** about 1,100 lines (code 650, tests 300, docs 150).

**Split:** past 950 lines, split off the night sky (the third bullet)
into a new ticket.

## Implementation steps

1. Read 3117 and 3121 and what they shipped (types, files, ADRs) before
   writing anything; where a name below differs from the shipped one,
   the shipped one wins.
2. Compute the lookup pictures and paint the sky.
3. Add aerial perspective to the fog step.
4. Add the night sky.
5. Write the docs page with a day in eight pictures.

## Acceptance criteria

- [ ] The sky at noon is blue overhead and pale at the horizon, and red
  at a sun 2 degrees up, within tolerance of the goldens.
- [ ] A hill 10 km away is bluer and paler than the same hill at 100 m.
- [ ] The same seed gives the same stars on every run.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: transmittance against a closed form on a vertical ray.
- Snapshot / integration: goldens at four sun heights.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
