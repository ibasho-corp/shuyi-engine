---
id: "3165"
title: "3D cloth, soft bodies and hair: point-and-constraint simulation on a mesh's vertices, pinned to bones and colliding with capsules, and hair as cards that move"
type: feature
milestone: "Engine: 3D"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: xhigh
status: todo
blocked_by: ["3110", "3116", "2701"]
nick_input: none
completed:
---

# 3165 — 3D cloth, soft bodies and hair

## Context

From the game-vocabulary list of 2026-12-13 (`docs/ROADMAP.md`, *A
game-vocabulary list*): a public list of about 400 terms that people
hand to an agent so a game looks and feels right. Nick, 2026-12-20: "we
need all of this ticketed", after the MVP. This ticket takes its terms:
Cloth Simulation, Soft Body, Hair / Groom, Secondary Motion.

2701 steps bodies of points and distance rules in fixed point for 2D
creatures. Nothing hangs a cape, wobbles a slime or moves hair in 3D.

## Nick input

None.

## Scope

**In:**
- `Cloth { mesh, pins, stretch, bend, wind }`: 2701's solver over
  `FxVec3`, constraints from the mesh's edges, pinned vertices following
  bones, collision against the skeleton's capsules; view-only by
  default, in the simulation on a flag.
- `SoftBody { mesh, pressure, shape_match }`: the same points with a
  volume or shape-matching rule.
- `HairCards`: strips of cards with a spring chain down each, shaded
  with an anisotropic highlight and alpha to coverage (3145).
- Budgets for points per view in the target profile.

**Out (do not do):**
- strand hair (2932's research);
- tearing;
- 2D cloth (4304).

**Estimated size:** about 1,300 lines (code 800, tests 350, docs 150).

**Split:** past 1,000 lines, split off hair cards into a new ticket.

## Implementation steps

1. Read 2701, 3110, 3116 and 3145 and what they shipped (types, files,
   ADRs) before writing anything; where a name below differs from the
   shipped one, the shipped one wins.
2. Lift the solver to three dimensions.
3. Add cloth with pins and capsule collision.
4. Add soft bodies.
5. Add hair cards.
6. Write the docs page.

## Acceptance criteria

- [ ] A pinned square of cloth hangs, settles and stretches no edge past
  the stretch bound.
- [ ] A cape on a running character does not pass through the leg
  capsules in the golden.
- [ ] The same seed and steps give the same points on wasm32.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: a distance and a bend constraint.
- Property: no edge exceeds its bound after the solver's passes.
- Snapshot / integration: the hanging cloth's hash.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
