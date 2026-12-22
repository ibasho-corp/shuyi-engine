---
id: "3153"
title: "A 3D water surface: Gerstner waves, colour by depth, foam on crests and at the shore, flow maps for rivers, and ripples where something touches it"
type: feature
milestone: "Engine: 3D"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: xhigh
status: todo
blocked_by: ["3123", "3121", "3124"]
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

## Nick input

None.

## Scope

**In:**
- `Material::Water { waves: [Gerstner; 4], shallow, deep, clarity, foam,
  flow }`: the vertex stage displaces a grid by the waves (a function of
  position and the view's time); the height is also a pure `Fx12`
  function a game's rules may call for buoyancy.
- Colour and opacity by the depth of the scene behind; foam where the
  crest is steep and where the depth is small; a flow map that moves the
  normals along a river.
- `ripples`: up to a fixed count of rings from positions a game gives.
- Reflections from 3121, 3133 or 3134, whichever the view has.

**Out (do not do):**
- below the surface, refraction, caustics and an ocean spectrum (3154);
- fluid simulation (4310);
- 2D water (4139).

**Estimated size:** about 1,200 lines (code 750, tests 300, docs 150).

**Split:** past 1,000 lines, split off flow maps and ripples into a new
ticket.

## Implementation steps

1. Read 3123, 3121 and 3124's ADR and what they shipped (types, files,
   ADRs) before writing anything; where a name below differs from the
   shipped one, the shipped one wins.
2. Write the wave function in `shuyi-3d` and its vertex-stage twin,
   tested equal at sample points.
3. Add colour, foam and flow.
4. Add ripples.
5. Write the water page.

## Acceptance criteria

- [ ] The rules' wave height at a point and time equals the painted
  height within one unit of `Fx12`.
- [ ] Water is clear at the shore and `deep` coloured past the clarity
  depth.
- [ ] A river's foam drifts along its flow map's direction between two
  frames.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the Gerstner sum; determinism on wasm32.
- Snapshot / integration: goldens of a lake and a river.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
