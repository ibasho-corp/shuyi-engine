---
id: "4304"
title: "2D cloth and soft bodies: sheets and blobs of 2701's points drawn as a textured mesh, pinned to a place or a bone"
type: feature
milestone: "Engine: procedural animation"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["2701", "2703", "3262"]
nick_input: none
completed:
---

# 4304 — 2D cloth and soft bodies

## Context

From the game-vocabulary list of 2026-12-13 (`docs/ROADMAP.md`, *A
game-vocabulary list*): a public list of about 400 terms that people
hand to an agent so a game looks and feels right. Nick, 2026-12-20: "we
need all of this ticketed", after the MVP. This ticket takes its terms:
Cloth Simulation (in 2D), Soft Body (in 2D), Squash & Stretch (a body
that deforms).

2701's distance and bend rules could hang a flag, but nothing builds the
grid of points or draws a picture over it. A slime needs more: none of
2701's three rules (`Distance`, `Bend`, `Pin`) keeps an area, so a ring
of distances can fold flat and stay so.

Amended 2026-12-22 (audit): the picture is drawn with 3262's triangles, not 2160's rig meshes, and a new area rule holds a blob's shape.

## Nick input

None.

## Scope

**In:**
- **An `Area { points, area, stiffness }` rule** on 2701's `Body` and
  `BodyDef`, in `Fx`: it pushes the points of a closed ring outward or
  inward by the error of the area they enclose. `BodyDef` checks it with
  file and line, as it checks the other rules (fewer than three points,
  an unknown point, an area of 0 or less). A new ADR amends ADR-0010 §2,
  whose list of rules it joins.
- `Sheet::grid(w, h, spacing)` and `Blob::ring(n, radius, pressure)`
  builders over 2701's bodies. `pressure` scales the blob's `area`: 1
  holds the area the ring was made with.
- A pin holds a point at a place the game gives, each step if it moves.
  So a cape hangs from a bone by giving the bone's position; nothing here
  needs a bone rig.
- A view that draws a picture stretched over the points, as 3262's
  textured triangles.
- Collision of the points with tile and shape collision as 2701 offers
  it.

**Out (do not do):**
- tearing;
- meshes on bone rigs (2160);
- 3D (3165);
- cloth that the rules of a game read by default (it is look-only unless
  asked).

**Estimated size:** about 950 lines (code 520, tests 300, docs 130).

## Implementation steps

1. Read 2701, 2703 and 3262 and what they shipped (types, files, ADRs)
   before writing anything; where a name below differs from the shipped
   one, the shipped one wins.
2. Add the area rule and its ADR.
3. Add the two builders.
4. Add the mesh view.
5. Add a flag and a slime to the procedural example, and the docs.

## Acceptance criteria

- [ ] A pinned flag hangs and no edge is longer than the stretch bound
  after the solver's passes.
- [ ] A blob dropped on a floor flattens and returns to within 5 percent
  of its rest area, and is never left folded (its points still run the
  same way round).
- [ ] A ring under the `Area` rule alone, started at up to half off its
  area, with no gravity or pushes, ends within a stated error after a
  stated number of steps. The numbers are measured and in the completion
  notes. (With `Distance` rules beside it the two pull against each
  other, so the error may grow for a step.)
- [ ] The points are equal on two runs and on wasm32.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the grid's constraint count; the area rule's RON errors.
- Property: the stretch bound; the area rule alone.
- Snapshot / integration: the flag's golden.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
