---
id: "3162"
title: "3D ragdolls and physical animation: a skeleton handed to rigid bodies on a hit, powered joints that follow the animated pose, and a blend back to animation"
type: feature
milestone: "Engine: 3D"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["3161", "3110"]
nick_input: none
completed:
---

# 3162 — 3D ragdolls and physical animation

## Context

From the game-vocabulary list of 2026-12-13 (`docs/ROADMAP.md`, *A
game-vocabulary list*): a public list of about 400 terms that people
hand to an agent so a game looks and feels right. Nick, 2026-12-20: "we
need all of this ticketed", after the MVP. This ticket takes its terms:
Ragdoll, Physical Animation.

ADR-0010 §7 hands ragdolls to `shuyi-physics`, whose tickets scope none.

Amended 2026-12-22 (audit): spring chains on 3D bones went to 3165, whose
hair needs the same chain, so a tail no longer waits for rigid bodies it
doesn't use.

The animated pose the bodies follow is 3110's mix, sampled and
blended in `Fx12` in `shuyi-3d`'s pure part (3104's ADR amends ADR-0011 §4,
so rules may read it).

## Nick input

None.

## Scope

**In:**
- `Ragdoll::from_skeleton(skeleton, spec)`: a capsule per chosen bone
  and a limited joint between each pair, from a spec file or guessed
  from bone lengths.
- `drive: Free | Follow { stiffness, damping }`: free fall, or motors
  that pull each body toward the animated pose (a stagger, a hit
  reaction on one arm by a bone mask).
- `get_up`: the pose read back from the bodies and cross-faded into a
  clip chosen by which way the hips face.

**Out (do not do):**
- 2D ragdolls (4305);
- cloth, hair, and spring chains for tails and antennae, which need no
  rigid bodies (3165 does them);
- dismemberment.

**Estimated size:** about 950 lines (code 550, tests 260, docs 140).

## Implementation steps

1. Read 3161 and 3110 and what they shipped (types, files, ADRs) before
   writing anything; where a name below differs from the shipped one,
   the shipped one wins.
2. Build the ragdoll from a skeleton.
3. Add the drives and the blend back.
4. Write the docs page.

## Acceptance criteria

- [ ] A ragdoll dropped on a floor comes to rest with no joint past its
  limit.
- [ ] With `Follow` at full stiffness and no hit, the bodies track the
  clip within the measured bound.
- [ ] A run's state hash is equal on two runs.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the capsule fit of a bone; the facing test.
- Snapshot / integration: the drop's hash.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
