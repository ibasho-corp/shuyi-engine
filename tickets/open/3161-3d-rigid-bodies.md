---
id: "3161"
title: "3D rigid bodies: shuyi-physics over rapier3d as an optional module, with bodies, shapes, joints and queries, beside 3105's own collision"
type: feature
milestone: "Engine: 3D"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: xhigh
status: todo
blocked_by: ["3105", "1128"]
nick_input: none
completed:
---

# 3161 — 3D rigid bodies

## Context

From the game-vocabulary list of 2026-12-13 (`docs/ROADMAP.md`, *A
game-vocabulary list*): a public list of about 400 terms that people
hand to an agent so a game looks and feels right. Nick, 2026-12-20: "we
need all of this ticketed", after the MVP. This ticket takes its terms:
Rigid Body Physics (in 3D), Debris (bodies that settle).

3105's Out leaves rigid bodies and rapier3d to a module of its own, and
ADR-0011 lists it as not ticketed yet. 1128 puts rapier2d behind
`shuyi-physics`.

## Nick input

None.

## Scope

**In:**
- A `dim3` feature of `shuyi-physics` over `rapier3d` (Apache-2.0,
  checked with `cargo deny`), off by default (rule 13); the notes say
  how much bigger a game gets.
- Bodies (dynamic, kinematic, fixed), 3105's shapes mapped to colliders,
  the joints rapier offers (fixed, revolute, prismatic, spherical, rope,
  spring), and ray and shape queries.
- Determinism as 1128 states it for 2D: rapier's `enhanced-determinism`,
  with the cross-platform hash test on wasm32; the simulation's own
  state stays in `Fx12` and the conversion is at the module's edge.
- A line in `tools/layers.ron`.

**Out (do not do):**
- ragdolls, vehicles and destruction (3162, 3163, 3164);
- replacing 3105's mover;
- soft bodies (3165).

**Estimated size:** about 1,200 lines (code 700, tests 350, docs 150).

**Split:** past 1,000 lines, split off the joints into a new ticket.

## Implementation steps

1. Read 1128, 3105 and ADR-0010 and what they shipped (types, files,
   ADRs) before writing anything; where a name below differs from the
   shipped one, the shipped one wins.
2. Add the feature and the body and collider mapping.
3. Add joints and queries.
4. Add the determinism test and the layers line.
5. Write the docs page and a stack-of-boxes example.

## Acceptance criteria

- [ ] A stack of ten boxes comes to rest and its state hash is equal on
  the desktop and on wasm32.
- [ ] With the feature off, no `rapier3d` crate is in the build (`cargo
  tree`).
- [ ] `cargo xtask check-layers` passes.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the shape mapping.
- Snapshot / integration: the stack's hash after 600 steps, in the
  golden table.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
