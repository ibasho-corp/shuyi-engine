---
id: "2701"
title: "Procedural animation: bodies of points and rules, stepped in fixed-point, in a shuyi-procanim crate"
type: feature
milestone: "Engine: procedural animation"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: xhigh
status: todo
blocked_by: ["1122", "2003", "2139"]
nick_input: none
completed:
---

# 2701 — Procedural animation: bodies of points and rules

> **Unparked** (Nick, 2026-11-28, `docs/decisions.md`, *parity with the other engines is tier 2*): animation moves to tier 2, the work that brings Shuyi to parity with the other engines. It starts when every id in `blocked_by` is done.

## Context

Nick, 2026-10-16 (`docs/decisions.md`): a module for "procedural
animation like rain world has", with "different primitives" from a
normal physics and animation system.
[ADR-0010](../../docs/adr/0010-procedural-animation-bodies-limbs-and-strips.md)
sets the design. This ticket is its §1, §2 and §6: the crate, bodies
stepped in `Fx`, and creatures as RON. Limbs are 2702, drawing is 2703,
and the example is 2704. The module follows ADR-0009 §4.

ADR-0010 describes Rain World's methods from memory. Before starting,
check them against Joar Jakobsson's talks on Rain World's animation, and
write what differs in the Completion notes. Copy nothing from the game:
no names, creatures, art, or numbers taken from its files.

A `Distance` error can grow: with Verlet integration a correction carries
on as velocity. Two equal points of rest length L, stretched by 8 px,
stiffness 0.5, one iteration, no damping: after each step the gap is
L + 4, L, then L − 2, so the error goes from 0 to 2 px. The criteria
below ask for what does hold.

Amended 2026-12-22 (audit): `Distance` has the ADR's `stiffness`, and
"errors never grow", which is false, became two properties and one
hand-worked test.

## Nick input

None.

## Scope

**In:**
- **From 2139 (done):** `Fx::sqrt`, `FxVec2::length`,
  `length_squared` and `normalize`, and `Angle::atan2` and
  `Angle::acos`, are 2139's.
- **The crate** `crates/procanim` (`shuyi-procanim`), following
  ADR-0009 §4:
  - a `view` feature, empty here, filled by 2703;
  - the metadata from ADR-0010 §1 (concern: bodies and motion; answer:
    procedural animation; alternatives; serves);
  - the `procanim` feature in the `shuyi` crate;
  - **From 2003 (done):** the `shuyi-procanim` row in `docs/modules.md`
    and the `procedural` answer in `docs/modules.ron` exist, parked:
    set both to building. **From 2118 (done):** the catalog's
    `Status::Building`, named `building`, is there, in the `modules`
    schema and both docs' status lines;
  - the README's first two sections (what it is for, what it is not
    for). 2704 finishes the rest.
- **`Body`** (ADR-0010 §2):
  - points with a position, a previous position, a radius and an
    inverse mass;
  - the rules `Distance` (with its `stiffness` and its rope form), `Bend`
    and `Pin`;
  - `push(point, force)`;
  - `step(&mut self, level: &TileCollision)`: move, satisfy the rules
    `iterations` times in the order added, then collide each point as a
    circle;
  - `hash()` over every point's bits;
  - a text dump, one line per point;
  - a seed (`u64`), given when a body is made from its `BodyDef`, so
    two creatures of one file move a little differently (ADR-0010 §4).
    Nothing here reads it; 2702's gait seeds its RNG with it and the
    step.
- **`BodyDef` in RON**: points by name, rules naming points, damping,
  gravity and iterations.
  - It is checked with file and line: unknown point names, lengths ≤ 0,
    `min > max`.
  - It goes through the format registry (2201, ADR-0007) as asset kind
    `body`.
- **Measure the rest jitter** (ADR-0010 §2): hang a 6-point chain from a
  pin for 600 steps, then report the largest per-step movement of any
  point. If it is over 1/256 px, add a rest threshold to `BodyDef` and
  show that the jitter is gone. Write the numbers in the Completion
  notes.

**Out (do not do):**
- limbs and gaits (2702);
- drawing (2703);
- the example game (2704);
- collision with boxes (2704 adds it if the example needs it);
- code over a store: `Body` and `BodyDef` are plain values stepped by a
  function, naming neither `Arena<T>` nor `shuyi-ecs`'s `World` (2904's
  ADR), and a game keeps its bodies in whichever store it uses.

## Implementation steps

1. Create the crate, its metadata, its feature in `shuyi`, the README's
   start, and the catalog's building status.
2. Write `Body` and `step`, with unit tests on hand-made bodies: a
   pendulum, a rope, and a box of four points with diagonals.
3. Write `BodyDef`, its format plugin, and error fixtures.
4. Do the jitter measurement.

## Acceptance criteria

- [ ] A pinned point never moves, over random pushes (property test).
- [ ] After `step`, no point's circle overlaps a solid tile, starting
      from any position outside solids (property test, 10,000 cases).
- [ ] A body made at rest, touching no tile, with every rule satisfied
      (each `Distance` length is the one the engine computes with
      `FxVec2::length` for its two points), never moves with no gravity
      or pushes (property test).
- [ ] Two points under one `Distance` rule, started stretched by up to
      its length, with no gravity or pushes and damping at or below a
      stated factor, end within a stated error after a stated number of
      steps (property test). The three numbers are measured and written
      in the Completion notes.
- [ ] The two points of the Context's example are at the hand-worked
      positions after each of three steps, which pins the order: move,
      then rules (unit test).
- [ ] Two runs with the same pushes give the same hash list.
- [ ] Each bad RON fixture gives an error naming the file and line.
- [ ] `cargo xtask check-modules` passes.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Property: pins, collision, a body at rest, a stretched pair settling,
  determinism.
- Unit: the hand-made bodies; the three hand-worked steps; the RON
  errors.
- Snapshot: the text dump of the rope after 120 steps.

## Completion notes
