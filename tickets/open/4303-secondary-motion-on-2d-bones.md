---
id: "4303"
title: "Secondary motion on 2D bones: spring chains that trail, swing and settle on a 2105 rig, for hair, tails, capes and antennae"
type: feature
milestone: "Engine: animation"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: ["2105", "2701"]
nick_input: none
completed:
---

# 4303 — Secondary motion on 2D bones

## Context

From the game-vocabulary list of 2026-12-13 (`docs/ROADMAP.md`, *A
game-vocabulary list*): a public list of about 400 terms that people
hand to an agent so a game looks and feels right. Nick, 2026-12-20: "we
need all of this ticketed", after the MVP. This ticket takes its terms:
Secondary Motion, Follow-Through, Physical Animation (in 2D), Hair /
Groom (2D strands as bone chains).

2105's Out lists physics on bones with no follow-up. 2701 steps bodies
of points in fixed point for procedural creatures. The DragonBones and
Spine formats both carry such chains.

Amended 2026-12-22 (audit): the wind is an either-order clause with 4313,
and 3D chains are 3165's.

## Nick input

None.

## Scope

**In:**
- `SpringChain { bones, stiffness, damping, gravity, wind }` on a rig:
  the chain's bones follow a 2701 body pinned at the chain's root, after
  the animated pose.
- Look-only by default (in the view's state); `in_rules: true` puts it
  in the simulation.
- **Either order with 4313:** if 4313 is done, a chain reads the wind at
  its own place on each step, by a flag, and a flag's lean joins 4313's
  golden; if not, nothing to do (4313 wires it).

**Out (do not do):**
- cloth sheets (4304);
- ragdolls (4305);
- 3D (3165 does it).

**Estimated size:** about 700 lines (code 350, tests 250, docs 100).

## Implementation steps

1. Read 2105 and 2701 and what they shipped (types, files, ADRs) before
   writing anything; where a name below differs from the shipped one,
   the shipped one wins.
2. Bind a body's points to a chain of bones.
3. Add the look-only and in-rules modes.
4. Add an example character with a tail and the docs.

## Acceptance criteria

- [ ] A chain on a character that stops keeps moving, overshoots and
  settles within the damping's steps.
- [ ] With stiffness at its maximum the chain equals the animated pose.
- [ ] The same steps give the same angles on wasm32.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: one spring's step at both ends of stiffness.
- Snapshot / integration: the tail's angles over a stop.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
