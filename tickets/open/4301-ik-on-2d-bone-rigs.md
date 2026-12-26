---
id: "4301"
title: "Inverse kinematics on 2D bone rigs: two-bone and chain constraints on 2105's skeletons, and feet placed on the ground"
type: feature
milestone: "Engine: animation"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["2105", "2702", "2134", "2124"]
nick_input: none
completed:
---

# 4301 — Inverse kinematics on 2D bone rigs

## Context

From the game-vocabulary list of 2026-12-13 (`docs/ROADMAP.md`, *A
game-vocabulary list*): a public list of about 400 terms that people
hand to an agent so a game looks and feels right. Nick, 2026-12-20: "we
need all of this ticketed", after the MVP. This ticket takes its terms:
IK (Inverse Kinematics), Foot IK / Foot Placement, Control Rig
(constraints on an authored rig).

2105's Out lists IK constraints with no follow-up; 2134 points back to
it, 2159 points to 2702, and the DragonBones import (2216) refuses IK as
a follow-up of 2105 that does not exist. 2702's solvers serve procedural
limbs only.

Amended 2026-12-22 (audit): the DragonBones import became an either-order clause, and Spine's constraints left the scope.

## Nick input

None.

## Scope

**In:**
- `IkConstraint { bones, target, bend, mix }` on a 2105 rig, solved
  after the pose is mixed, by 2702's `reach_two_bone` and `reach_fabrik`
  (moved to where both can call them, if the layers ask).
- `FootPlacement`: 2124's cast down through the tile or shape collision
  under each foot bone; the foot rests on the ground and the hip lowers.
- **Either order with 2216:** if 2216 is done, its DragonBones reader
  turns the file's IK constraints into `IkConstraint`s and stops refusing
  them, with a hand-written fixture; if not, nothing to do (2216 reads
  them).

**Out (do not do):**
- Spine's constraints (2217, parked);
- 3D skeletons (3158);
- physics on bones (4303);
- transform and path constraints.

**Estimated size:** about 850 lines (code 450, tests 300, docs 100).

## Implementation steps

1. Read 2105, 2124, 2134 and 2702 and what they shipped (types, files,
   ADRs) before writing anything; where a name below differs from the
   shipped one, the shipped one wins.
2. Add the constraint and its solve step.
3. Add foot placement.
4. If the DragonBones import is there, read its constraints (Scope).
5. Extend the skeletal page.

## Acceptance criteria

- [ ] A two-bone leg reaches a target inside its length within one unit
  and keeps both bone lengths.
- [ ] On a slope each foot rests on the surface and the hip sits lower
  than on flat ground.
- [ ] `mix` zero leaves the pose untouched; the pose hash is equal on
  wasm32.
- [ ] If the DragonBones import is there, a fixture with one IK constraint
  loads, and its posed foot reaches the target within one unit.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: both bend directions, and a target out of reach.
- Property: bone lengths are kept.
- Snapshot / integration: the slope's pose hash.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
