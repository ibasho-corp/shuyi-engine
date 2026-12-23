---
id: "3153"
title: "A 3D water surface: Gerstner waves, colour by depth, foam on crests and at the shore, flow maps for rivers, and ripples where something touches it"
type: feature
milestone: "Engine: 3D"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: xhigh
status: todo
blocked_by: ["3123", "3124"]
nick_input: none
completed:
---

# 3153 — A 3D water surface

## Context

From the game-vocabulary list of 2026-12-13 (`docs/ROADMAP.md`, *A
game-vocabulary list*): a public list of about 400 terms that people
hand to an agent so a game looks and feels right. Nick, 2026-12-20: "we
need all of this ticketed", after the MVP. This ticket takes its terms:
Gerstner Waves, Foam, Shoreline Waves, Flow Maps, Depth-Based Water
Color, Water Reflections, Ripples.

3123's docs promise a water example a game writes itself as a fragment
material; its Out excludes the vertex stage, so the surface cannot move.
Unity and Unreal ship a water kind.

**The height a boat needs is not the wave formula at the boat's place.** A
Gerstner wave moves a grid point sideways as well as up, so the point
drawn over (x, z) started somewhere else on the grid. The formula put at
(x, z) gives another point's height. With a wave 1 m high at a steepness
of 0.8, points move up to 0.8 m sideways, so a boat could sit visibly off
the water. A test that gives both sides the same grid point passes all the
same. The rules must undo the sideways move first.

Amended 2026-12-22 (audit): the rules' height undoes the waves' sideways
move, the painted height has a tolerance a GPU can meet, and rules and
picture share one clock; 3121 no longer blocks this.

## Nick input

None.

## Scope

**In:**
- `Material::Water { waves: [Gerstner; 4], shallow, deep, clarity, foam,
  flow }`: the vertex stage displaces a grid by the waves, a function of
  the grid point and the time.
- **`wave_at(waves, xz, time) -> Fx12`** in `shuyi-3d`'s pure part, for a
  game's rules (buoyancy): the height of the surface over that world
  point. It finds the grid point that moved there by a Newton solve in
  `Fx12` with a fixed number of steps, then takes that point's height.
  Repeating the plain formula is not enough: each pass shrinks the error
  only by about the steepness, so at 0.8 a 0.8 m offset is still up to
  0.8 × 0.8⁴ ≈ 0.33 m after four.
- **A cap on steepness:** the data check refuses waves whose steepnesses
  add up to more than 0.8. At 1 the surface folds and a point has no
  single height.
- **One clock:** the water's time is the step's, in whole milliseconds,
  put on the view by the stage. The rules call `wave_at` with that time.
  **Either order with 3112:** if 3112 is done, its `blend` also blends the
  water's time between the last two steps, so a boat and its water stay
  together; if not, 3112 adds that.
- Colour and opacity by the depth of the scene behind; foam where the
  crest is steep and where the depth is small; a flow map that moves the
  normals along a river.
- `ripples`: up to a fixed count of rings from positions a game gives.
- Reflections from 3133, 3134 or 3135, whichever the view has.

**Out (do not do):**
- below the surface, refraction, caustics and an ocean spectrum (3154);
- fluid simulation (4310);
- 2D water (4139).

**Estimated size:** about 1,300 lines (code 800, tests 350, docs 150).

**Split:** past 1,000 lines, split off flow maps and ripples into a new
ticket.

## Implementation steps

1. Read 3123 and 3124's ADR and what they shipped (types, files, ADRs)
   before writing anything; where a name below differs from the shipped
   one, the shipped one wins.
2. Write the displacement and `wave_at` in `shuyi-3d`. Measure the solve's
   error against its number of steps at the steepest waves allowed, and
   pick the number from that. Then write the vertex-stage twin of the
   displacement, and measure how far its height is from the rules' on
   lavapipe: a GPU's `sin` and the straight lines between grid points both
   add error.
3. Add colour, foam and flow.
4. Add ripples.
5. Write the water page.

## Acceptance criteria

- [ ] For random grid points, times and waves up to the cap, the point the
  displacement gives, (x, y, z), has `wave_at((x, z))` within a measured
  bound of y, no looser than 40 units of `Fx12` (about 1 cm). The same
  test fails with the formula put at (x, z) directly.
- [ ] The painted height at the test's grid spacing is within a measured
  tolerance, stated in millimetres, of the rules' height.
- [ ] Waves whose steepnesses add up to more than 0.8 are refused by the
  data check, naming the file.
- [ ] Water is clear at the shore and `deep` coloured past the clarity
  depth.
- [ ] A river's foam drifts along its flow map's direction between two
  frames.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the Gerstner sum; `wave_at` equal on native and wasm32.
- Property: `wave_at` against displaced points, as above.
- Snapshot / integration: goldens of a lake and a river.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
