---
id: "3158"
title: "Inverse kinematics on 3D skeletons: two-bone reach, a look-at, and feet placed on the ground from collision casts"
type: feature
milestone: "Engine: 3D"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["3110", "3105"]
nick_input: none
completed:
---

# 3158 — Inverse kinematics on 3D skeletons

## Context

From the game-vocabulary list of 2026-12-13 (`docs/ROADMAP.md`, *A
game-vocabulary list*): a public list of about 400 terms that people
hand to an agent so a game looks and feels right. Nick, 2026-12-20: "we
need all of this ticketed", after the MVP. This ticket takes its terms:
IK (Inverse Kinematics), Foot IK / Foot Placement, Procedural Animation
(on 3D rigs).

3110's Out lists inverse kinematics with no follow-up. 2702 solves
two-bone and FABRIK chains for procedural 2D limbs.

The pose it starts from is 3110's mix, sampled and blended in `Fx12` in
`shuyi-3d`'s pure part (3104's ADR amends ADR-0011 §4, so rules may read
it).

## Nick input

None.

## Scope

**In:**
- `IkPass` after the mix: `TwoBone { root, mid, tip, target, pole }`,
  `LookAt { bone, target, limit }` and `Chain` (FABRIK), in `Fx12`, each
  with a weight.
- `FootPlacement { feet, ray_length, pelvis }`: casts down through 3105
  under each foot, lifts the foot and tilts it to the surface, and
  lowers the pelvis so the lower foot reaches.
- Deterministic: the solvers run in the simulation when a game's rules
  read the pose (a hand on a ledge), or in the view only when they do
  not; the flag is on the pass.

**Out (do not do):**
- full-body solvers and control rigs (2932);
- 2D rigs (4301);
- ragdolls (3162).

**Estimated size:** about 1,000 lines (code 550, tests 350, docs 100).

## Implementation steps

1. Read 3110, 3105 and 2702 and what they shipped (types, files, ADRs)
   before writing anything; where a name below differs from the shipped
   one, the shipped one wins.
2. Port 2702's solvers to `Fx12` in three dimensions, sharing code where
   the types allow.
3. Add foot placement.
4. Add the docs page and the third-person example's stairs.

## Acceptance criteria

- [ ] A two-bone arm reaches a target inside its length within two
  units, and points at one outside it without stretching.
- [ ] On a stair, each foot rests on its step and the pelvis drops by
  the lower step's height.
- [ ] A weight of zero leaves the mixed pose untouched.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: two-bone at full stretch, folded, and with the pole on each
  side.
- Property: bone lengths are kept.
- Snapshot / integration: the stairs' pose hash.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
