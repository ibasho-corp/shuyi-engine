---
id: "4141"
title: "Particles on the GPU: the wgpu renderer draws an emitter's particles instanced and steps stateful ones in compute, equal to the CPU's picture"
type: feature
milestone: "Engine: 2D effects"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["2103", "3325", "4308"]
nick_input: none
completed:
---

# 4141 — Particles on the GPU

## Context

From the game-vocabulary list of 2026-12-13 (`docs/ROADMAP.md`, *A
game-vocabulary list*): a public list of about 400 terms that people
hand to an agent so a game looks and feels right. Nick, 2026-12-20: "we
need all of this ticketed", after the MVP. This ticket takes its terms:
GPU Particles, Instancing (of 2D quads), Async Compute (compute for
particles).

2103's Out defers GPU particles to the wgpu renderer (3325), which
scopes no particles. So the deferral lands nowhere.

## Nick input

None.

## Scope

**In:**
- 2103's pure particles evaluated in the vertex stage from the emitter's
  data and the time: one instanced draw per emitter, no upload per
  particle.
- 4308's stateful, look-only particles stepped in a compute pass where
  the target has compute, with depth-buffer collision as an option; a
  CPU fall back elsewhere.
- The raster reference stays the truth: a render job compares both
  within the tolerance.
- A count budget per target profile, and the count in 3341's CI numbers.

**Out (do not do):**
- particles in the rules (they stay on the CPU);
- 3D (3152 draws through the same path when 3124 lands);
- a module graph on the GPU.

**Estimated size:** about 950 lines (code 550, tests 300, docs 100).

## Implementation steps

1. Read 2103, 3325, 4308 and 3341 and what they shipped (types, files,
   ADRs) before writing anything; where a name below differs from the
   shipped one, the shipped one wins.
2. Evaluate the pure kind in the vertex stage, with the comparison job.
3. Add the compute step and its fall back.
4. Add the budget and the docs.

## Acceptance criteria

- [ ] A 100,000-particle emitter draws in one call (3341's count).
- [ ] The GPU's frame is within tolerance of the raster's for the
  fixture emitters.
- [ ] On a target without compute, the stateful kind runs on the CPU and
  says so in `limits`.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Snapshot / integration: the comparison job; the draw-call count.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
