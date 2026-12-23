---
id: "3148"
title: "Occlusion culling in 3D: draws hidden behind others are skipped by a hierarchical depth test, and a draw may have a far distance past which it is not drawn"
type: feature
milestone: "Engine: 3D"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["3119"]
nick_input: none
completed:
---

# 3148 — Occlusion culling in 3D

## Context

From the game-vocabulary list of 2026-12-13 (`docs/ROADMAP.md`, *A
game-vocabulary list*): a public list of about 400 terms that people
hand to an agent so a game looks and feels right. Nick, 2026-12-20: "we
need all of this ticketed", after the MVP. This ticket takes its terms:
Occlusion Culling, Hi-Z Occlusion, Distance Culling, Frustum Culling,
Overdraw Reduction.

3119 culls to the camera's frustum and swaps levels of detail by
distance. Its Out leaves occlusion culling until a measured scene needs
it, with no ticket. A city or an interior is the measured scene.

Amended 2026-12-22 (audit): occlusion culls the camera's pass only, and
the test must pay for its own frame time or be off by default.

## Nick input

None.

## Scope

**In:**
- A bench scene first: a city block where most draws are hidden, with
  its frame time recorded before any change.
- A CPU hierarchical depth buffer from the scene's marked occluders
  (software, small, in integers), tested against each draw's bounds;
  `occluder: true` on a mesh.
- The occlusion test takes draws out of the camera's pass only (3119's
  `visible`): a hidden draw still casts its shadow and still shows in a
  mirror.
- `max_distance` on a draw and on `MeshInstances`, with a fade band.
- The debug view (2320) shows what was culled and why.
- Opaque draws sorted front to back.

**Out (do not do):**
- GPU occlusion queries and meshlets (2930);
- portals and rooms authored by hand;
- 2D (3343).

**Estimated size:** about 1,000 lines (code 600, tests 300, docs 100).

## Implementation steps

1. Read 3119 and what they shipped (types, files, ADRs) before writing
   anything; where a name below differs from the shipped one, the
   shipped one wins.
2. Build the bench and record it.
3. Write the depth buffer and the test.
4. Add distance culling and the sort.
5. Add the debug overlay and the docs.

## Acceptance criteria

- [ ] In the bench, draws submitted fall by more than half and the
  picture is pixel-equal to the unculled one, in random scenes with a
  shadow-casting sun too, and the bench's frame time, the test's own cost
  included, is below the recorded one, or occlusion is off by default
  with the numbers in the notes.
- [ ] A thing seen through a gap one pixel wide is never culled (a
  conservative test).
- [ ] A draw past `max_distance` plus the band is not submitted.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the conservative rasterization of an occluder.
- Property: for random scenes, culled pictures equal unculled ones.
- Snapshot / integration: the bench.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
