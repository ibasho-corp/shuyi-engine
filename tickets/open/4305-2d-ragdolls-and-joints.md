---
id: "4305"
title: "2D ragdolls: shuyi-physics gains its joints, a 2105 rig is handed to rigid bodies on a hit, and the pose blends back into a clip"
type: feature
milestone: "Engine: more styles"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["2105", "1128"]
nick_input: none
completed:
---

# 4305 — 2D ragdolls

## Context

From the game-vocabulary list of 2026-12-13 (`docs/ROADMAP.md`, *A
game-vocabulary list*): a public list of about 400 terms that people
hand to an agent so a game looks and feels right. Nick, 2026-12-20: "we
need all of this ticketed", after the MVP. This ticket takes its terms:
Ragdoll (in 2D), Physical Animation (in 2D), Rigid Body Physics (its
joints).

ADR-0010 §7 hands ragdolls to `shuyi-physics` (1128), which builds only
the joints its test scene needs and leaves the rest to this ticket.

**The joints could be a ticket of their own.** They need only 1128, while
the ragdoll needs 2105's bone rigs too. 4307's side-view car wants the
joints and nothing of a rig, and is blocked by this ticket for them. The
audit proposes a new ticket, blocked by 1128 alone, that takes the first
Scope bullet, step 2, the limits criterion and the unit test of each
joint. When it is filed, it replaces 1128 in this ticket's blockers and
this ticket in 4307's.

Amended 2026-12-22 (audit): joints gain motors, the animation states (2134) are no longer a blocker, the joints are marked as a ticket to split off, and their description is shared with 3161.

## Nick input

None.

## Scope

**In:**
- `shuyi-physics` exposes rapier2d's joints as data: revolute with
  limits and a motor, prismatic with a spring and a motor, fixed, rope
  and spring.
- **Either order with 3161:** if 3161 is done, map its joint description
  (kind, stiffness, damping) to 2D, with 2D's axis and limits; if not,
  define that description here for both dimensions, and 3161 adds 3D's
  axes, limits and kinds.
- `Ragdoll::from_rig(rig, spec)`: a capsule or box per chosen bone and a
  limited revolute joint between each pair.
- `drive: Free | Follow { stiffness }` (`Follow` sets the joints'
  motors), and a blend back from the bodies' pose into a clip with 2105's
  `Pose::mix`.

**Out (do not do):**
- 3D (3162);
- vehicles (4307);
- soft bodies (4304);
- picking the clip to blend into by a state (2134).

**Estimated size:** about 900 lines (code 500, tests 300, docs 100).

## Implementation steps

1. Read 1128 and 2105 and what they shipped (types, files, ADRs)
   before writing anything; where a name below differs from the shipped
   one, the shipped one wins.
2. Add the joints, with rows for a jointed scene in 1128's golden table.
3. Build the ragdoll and the drives.
4. Add the blend back.
5. Write the docs page.

## Acceptance criteria

- [ ] A revolute joint never passes its limits in a 600-step swing.
- [ ] A motor turns a revolute joint, and moves a prismatic one, to its
  target and holds it there.
- [ ] A ragdoll dropped on a floor comes to rest, and its hash is equal
  on the desktop and wasm32.
- [ ] With `Follow` at full stiffness the bodies track the clip within
  the measured bound.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: each joint's mapping.
- Snapshot / integration: the drop's hash in the golden table.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
