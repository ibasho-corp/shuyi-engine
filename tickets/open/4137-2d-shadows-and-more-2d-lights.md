---
id: "4137"
title: "2D shadows and more 2D lights: occluders from sprites and tiles cast hard and soft shadows, and 2D gains directional and spot lights and emissive maps"
type: feature
milestone: "Engine: 2D effects"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["2328"]
nick_input: none
completed:
---

# 4137 — 2D shadows and more 2D lights

> **For 0.4.0** (Nick, 2026-12-31, `docs/decisions.md`, D-2026-12-31.4): the rest of the 2D effects is in this release, built on the new renderer.

## Context

From the game-vocabulary list of 2026-12-13 (`docs/ROADMAP.md`, *A
game-vocabulary list*): a public list of about 400 terms that people
hand to an agent so a game looks and feels right. Nick, 2026-12-20: "we
need all of this ticketed", after the MVP. This ticket takes its terms:
Directional Light (in 2D), Point / Spot / Rect / Area Lights (the 2D
spot), Shadow Maps (in 2D), PCF Soft Shadows (in 2D), Emissive Lighting,
Practical Lights, Rim Light (from a normal map), Tiled Lighting (more
lights in a 2D layer).

2328's Out sends shadows and occluders, and emissive maps, to a
follow-up if a game asks; 2120 and 2911 both point at that missing
follow-up. 2328 has ambient and point lights only, though its Context
cites Godot's DirectionalLight2D, and it caps a layer at 16 lights.

## Nick input

None.

## Scope

**In:**
- `occluder` on a sprite, a tile kind or a polygon: light stops there.
  Each shadowed light draws a 1D shadow map (the distance to the nearest
  occluder per angle), sampled hard or with a filter whose width grows
  with distance.
- `Light2::Directional { angle, height }` (long shadows by a sun's
  height) and `Light2::Spot { angle, cone, softness }`.
- `emissive` beside a sprite's `lit` maps: the parts that glow whatever
  the light, and feed 3237's bloom.
- The cap on lights per layer becomes a budget in the target profile,
  with the count of shadowed lights apart.
- A CPU reference for the goldens.

**Out (do not do):**
- bounced light (3278's research);
- what the rules can see (2120);
- 3D.

**Estimated size:** about 1,100 lines (code 650, tests 300, docs 150).

**Split:** past 1,000 lines, split off the two new light kinds into a
new ticket.

## Implementation steps

1. Read 2328 and 3228 and what they shipped (types, files, ADRs) before
   writing anything; where a name below differs from the shipped one,
   the shipped one wins.
2. Add occluders and the shadow map with its reference.
3. Add the two lights.
4. Add emissive maps and the budget.
5. Extend the lights page.

## Acceptance criteria

- [ ] A pillar between a torch and a wall leaves a shadow whose edges
  pass through the pillar's corners.
- [ ] With the soft filter, the shadow's edge is wider far from the
  pillar than near it.
- [ ] A sprite's emissive pixels are the same colour with the ambient
  light at zero.
- [ ] A layer without lights paints exactly as before.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the shadow map of one box.
- Snapshot / integration: goldens of each light and of a soft shadow.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
