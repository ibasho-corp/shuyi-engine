---
id: "3134"
title: "Planar reflections in 3D: a mirror or a still water plane redraws the scene from the mirrored camera into a picture"
type: feature
milestone: "Engine: 3D"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["3104", "3120"]
nick_input: none
completed:
---

# 3134 — Planar reflections in 3D

## Context

From the game-vocabulary list of 2026-12-13 (`docs/ROADMAP.md`, *A
game-vocabulary list*): a public list of about 400 terms that people
hand to an agent so a game looks and feels right. Nick, 2026-12-20: "we
need all of this ticketed", after the MVP. This ticket takes its terms:
Planar Reflections, Water Reflections (a flat plane).

No ticket draws a true mirror. 3120 already draws several 3D views in a
frame and a view into a picture.

Amended 2026-12-22 (audit): the mirrored camera culls with its own
frustum, and a reflection over the cap is counted in `limits`.

## Nick input

None.

## Scope

**In:**
- `PlanarReflection { plane, size, layers }` on a view: the painter
  draws the scene from the camera mirrored across the plane, clipped at
  the plane, into a picture a material samples by screen position.
- A cap of reflections per view in the target profile's `three_d_caps`
  (3017's rule), and `layers` to leave small things out.
- The software raster does the same, for the goldens.
- **Either order with 3119:** if 3119 is done, the mirrored camera asks
  its `visible` with its own frustum, so a thing behind the viewer shows
  in the mirror; if not, nothing to do (3119 adds the pass).

**Out (do not do):**
- curved mirrors;
- reflections of reflections;
- waves on the plane (3153).

**Estimated size:** about 750 lines (code 400, tests 250, docs 100).

## Implementation steps

1. Read 3104 and 3120 and what they shipped (types, files, ADRs) before
   writing anything; where a name below differs from the shipped one,
   the shipped one wins.
2. Add the mirrored camera and the clip.
3. Add the material input and the cap.
4. Write the docs page.

## Acceptance criteria

- [ ] A cube on a mirror floor shows its underside in the reflection,
  joined at the contact line.
- [ ] Nothing below the plane appears in the reflection.
- [ ] A second reflection over the cap is not drawn and is counted in the
  answer's `limits`.
- [ ] A cube behind the camera shows in a mirror in front of it.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the mirror matrix in `Fx12`.
- Snapshot / integration: the mirror golden.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
