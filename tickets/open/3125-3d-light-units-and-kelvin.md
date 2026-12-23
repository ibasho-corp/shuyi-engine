---
id: "3125"
title: "3D lights in physical units: lux, lumens and candela on a light, a colour from a Kelvin temperature, and exposure that reads them"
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

# 3125 — 3D lights in physical units

## Context

From the game-vocabulary list of 2026-12-13 (`docs/ROADMAP.md`, *A
game-vocabulary list*): a public list of about 400 terms that people
hand to an agent so a game looks and feels right. Nick, 2026-12-20: "we
need all of this ticketed", after the MVP. This ticket takes its terms:
Physically Based Light Units (Lux, Lumens, Candela), Kelvin Color
Temperature, EV100 Exposure.

3103 and 3117 give a light an `Fx12` intensity with no unit, and 3121's
`exposure` is a plain number. Unity's HDRP and Unreal let an artist type
a bulb's lumens and a temperature and get a believable balance between a
lamp and the sun.

Amended 2026-12-22 (audit): the EV100 value is a new choice of 3121's
`Exposure` type.

## Nick input

None.

## Scope

**In:**
- A light's intensity may be written with a unit: `Lux` for a
  directional light, `Lumens` or `Candela` for point and spot lights.
  The asset loader converts to the painter's scale in integers; a bare
  number keeps today's meaning.
- `colour: Kelvin(2700)` beside an RGB colour, converted by a table in
  `shuyi-3d` (1,000 K to 12,000 K, checked against a published table).
- 3121's `Exposure` gains `Ev100(n)`; a scene lit in units and exposed
  in EV100 matches a reference picture.
- A docs page with the common values (candle, bulb, overcast sky, sun).

**Out (do not do):**
- auto exposure (3136);
- a physical camera's aperture and shutter (3138);
- 2D lights (2328 keeps 0 to 255).

**Estimated size:** about 750 lines (code 350, tests 250, docs 150).

## Implementation steps

1. Read 3117 and 3121 and what they shipped (types, files, ADRs) before
   writing anything; where a name below differs from the shipped one,
   the shipped one wins.
2. Add the unit enum and the conversions, with their table tests.
3. Add `Kelvin` and `Ev100`.
4. Write the docs page and one example scene.

## Acceptance criteria

- [ ] A 800-lumen point light and a 100,000-lux sun at `Ev100(15)` paint
  the fixture within the measured tolerance of its golden.
- [ ] `Kelvin(6500)` converts to white within 1 step of 255 per channel;
  1,000 and 12,000 are reached by a test each.
- [ ] A light with a bare number paints exactly as before.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: each conversion at its bounds.
- Snapshot / integration: the raster golden of the unit-lit scene.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
