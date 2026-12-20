---
id: "4304"
title: "2D cloth and soft bodies: sheets and blobs of 2701's points drawn as a textured mesh, pinned to a place or a bone"
type: feature
milestone: "Engine: procedural animation"
tier: 2
model: opus-5.5 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["2701", "2703", "2160"]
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

2701's distance and bend rules could hang a flag or wobble a slime, but
nothing builds the grid of points or draws a picture over it.

## Nick input

None.

## Scope

**In:**
- `Sheet::grid(w, h, spacing)` and `Blob::ring(n, radius, pressure)`
  builders over 2701's bodies, with pins (a point held at a place or on
  a bone).
- A view that draws a picture stretched over the points as 2160's
  deformed mesh.
- Collision of the points with tile and shape collision as 2701 offers
  it.

**Out (do not do):**
- tearing;
- 3D (3165);
- cloth that the rules of a game read by default (it is look-only unless
  asked).

**Estimated size:** about 800 lines (code 450, tests 250, docs 100).

## Implementation steps

1. Read 2701, 2703 and 2160 and what they shipped (types, files, ADRs)
   before writing anything; where a name below differs from the shipped
   one, the shipped one wins.
2. Add the two builders.
3. Add the mesh view.
4. Add a flag and a slime to the procedural example, and the docs.

## Acceptance criteria

- [ ] A pinned flag hangs and no edge is longer than the stretch bound
  after the solver's passes.
- [ ] A blob dropped on a floor flattens and returns to within 5 percent
  of its rest area.
- [ ] The points are equal on two runs and on wasm32.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the grid's constraint count.
- Property: the stretch bound.
- Snapshot / integration: the flag's golden.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
