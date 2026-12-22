---
id: "3140"
title: "Temporal rendering in 3D: motion vectors for moving and skinned things, a jittered projection, history reprojection, temporal anti-aliasing and motion blur per object"
type: feature
milestone: "Engine: 3D"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: xhigh
status: todo
blocked_by: ["3121", "3110", "3124"]
nick_input: none
completed:
---

# 3140 — Temporal rendering in 3D

## Context

From the game-vocabulary list of 2026-12-13 (`docs/ROADMAP.md`, *A
game-vocabulary list*): a public list of about 400 terms that people
hand to an agent so a game looks and feels right. Nick, 2026-12-20: "we
need all of this ticketed", after the MVP. This ticket takes its terms:
TAA (Temporal Anti-Aliasing), Temporal Reprojection, Jitter, Motion
Vectors, Motion Blur, Per-Object Motion Blur.

3121 offers MSAA and FXAA, and blurs motion by the camera alone. Nothing
writes motion vectors, which temporal anti-aliasing, upscaling (3141),
denoising (2911) and motion blur per object all read.

## Nick input

None.

## Scope

**In:**
- A motion-vector target: each draw's previous transform (and previous
  bone matrices for skinned draws, from 3110) gives a screen-space
  velocity.
- A Halton jitter on the projection and a history buffer reprojected by
  the vectors, with neighbourhood clamping.
- `antialias: Taa { sharpness }` beside 3121's choices, and `MotionBlur
  { per_object: true }`.
- The previous frame's data is view state, kept out of the simulation
  and reset on a camera cut (a `cut` flag on the view).

**Out (do not do):**
- upscaling and dynamic resolution (3141);
- vendor upscalers (2931);
- 2D.

**Estimated size:** about 1,200 lines (code 700, tests 350, docs 150).

**Split:** past 1,000 lines, split off motion blur per object into a new
ticket.

## Implementation steps

1. Read 3121, 3110 and 3124's ADR and what they shipped (types, files,
   ADRs) before writing anything; where a name below differs from the
   shipped one, the shipped one wins.
2. Add the previous transforms and the velocity target.
3. Add jitter, history and the resolve.
4. Add motion blur per object.
5. Extend 3121's docs page.

## Acceptance criteria

- [ ] A still scene under `Taa` converges to the 16-sample reference
  within tolerance.
- [ ] A moving cube leaves no trail longer than the measured bound after
  8 frames.
- [ ] A camera cut shows no ghost of the old view.
- [ ] A spinning wheel blurs while the still car body does not.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the velocity of a translated and a skinned vertex; the Halton
  sequence.
- Snapshot / integration: converged and moving goldens.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
