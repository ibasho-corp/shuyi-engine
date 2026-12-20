---
id: "3152"
title: "Particles in a 3D view: 2103's emitters placed in 3D and drawn as billboards with flipbook frames and a soft fade at surfaces, and rain and snow around the camera"
type: feature
milestone: "Engine: 3D"
tier: 2
model: opus-5.5 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["2103", "3104", "2370"]
nick_input: none
completed:
---

# 3152 — Particles in a 3D view

## Context

From the game-vocabulary list of 2026-12-13 (`docs/ROADMAP.md`, *A
game-vocabulary list*): a public list of about 400 terms that people
hand to an agent so a game looks and feels right. Nick, 2026-12-20: "we
need all of this ticketed", after the MVP. This ticket takes its terms:
Particle Systems (in 3D), Flipbook Textures, Soft Particles, Rain / Snow
Particles, Weather System, Impact Effects (in 3D), Smoke / Fire
Simulation (as particle looks).

2103's particles are 2D, and 3103 offers billboards only. No 3D ticket
has an emitter, so 2370's weather has nowhere to fall in a 3D game.

## Nick input

None.

## Scope

**In:**
- An `Emitter3` placement of 2103's emitter data: `FxVec3` position,
  velocity and acceleration, each particle still a function of the seed
  and the time.
- Drawn as camera-facing or velocity-stretched billboards, with a
  flipbook (frames across a sheet, blended between) and `soft:
  distance`: a fade where the quad meets the depth buffer.
- 2370's ambience in a 3D view: rain and snow emitted in a box that
  follows the camera, stopped by a height picture rendered from above so
  it does not fall indoors.
- 4104's juice presets may name a 3D emitter.

**Out (do not do):**
- particles that collide or attract (4308);
- particles on the GPU (4141);
- wet surfaces (3146).

**Estimated size:** about 1,100 lines (code 650, tests 300, docs 150).

**Split:** past 1,000 lines, split off the 3D weather (the third bullet)
into a new ticket.

## Implementation steps

1. Read 2103, 3103, 3104 and 2370 and what they shipped (types, files,
   ADRs) before writing anything; where a name below differs from the
   shipped one, the shipped one wins.
2. Add the 3D placement and the billboard draw.
3. Add flipbooks and the soft fade.
4. Add the weather box and its cover picture.
5. Extend the particles and ambience pages.

## Acceptance criteria

- [ ] The same seed and step give the same particle positions on every
  run and on wasm32.
- [ ] A smoke quad crossing a floor shows no hard line in the golden.
- [ ] Under a roof, no rain particle is drawn.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: a particle's position at a time, in `Fx12`.
- Snapshot / integration: goldens of an emitter and of rain at a
  doorway.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
