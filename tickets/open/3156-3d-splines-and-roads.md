---
id: "3156"
title: "Curves in 3D and what follows them: 2122's curves in three dimensions, a mesh swept along a curve, and roads and rivers laid on terrain"
type: feature
milestone: "Engine: 3D"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["2122", "3115", "3155"]
nick_input: none
completed:
---

# 3156 — Curves in 3D and what follows them

## Context

From the game-vocabulary list of 2026-12-13 (`docs/ROADMAP.md`, *A
game-vocabulary list*): a public list of about 400 terms that people
hand to an agent so a game looks and feels right. Nick, 2026-12-20: "we
need all of this ticketed", after the MVP. This ticket takes its terms:
Spline Tools, Road Generation.

2122 bakes 2D curves in fixed point and its Out says no 3D ticket has
curves. Fences, rails, rivers, roads and camera paths all follow one.

## Nick input

None.

## Scope

**In:**
- `Curve3` in `shuyi-3d`: 2122's kinds over `FxVec3`, baked to points by
  arc length, with a frame (tangent and up) at each.
- `sweep(curve, profile)` in 3115's mesh builder: a cross-section or a
  repeated mesh along the curve.
- `Road { curve, width, material, shoulder }`: flattens 3155's terrain
  under it as a bake edit, lays a strip mesh, and joins at crossings
  marked in the data.
- A mover may follow a `Curve3` at a speed.

**Out (do not do):**
- a road network generated from nothing (4311's rules may place curves);
- traffic;
- editing curves in a window (the studio's).

**Estimated size:** about 1,100 lines (code 650, tests 300, docs 150).

**Split:** past 1,000 lines, split off roads into a new ticket.

## Implementation steps

1. Read 2122, 3115 and 3155 and what they shipped (types, files, ADRs)
   before writing anything; where a name below differs from the shipped
   one, the shipped one wins.
2. Add `Curve3` and its frames.
3. Add the sweep.
4. Add roads over terrain.
5. Write the docs page.

## Acceptance criteria

- [ ] Points baked at equal arc length are equally spaced within one
  unit.
- [ ] A fence swept round a closed curve meets itself with no gap.
- [ ] The terrain under a road is within the road's tolerance of the
  curve's height.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: arc length of a line and a quarter circle.
- Property: baked points lie on the curve within the error bound.
- Snapshot / integration: a road's golden.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
