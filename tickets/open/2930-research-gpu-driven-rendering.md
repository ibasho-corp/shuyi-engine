---
id: "2930"
title: "Research: GPU-driven 3D rendering: indirect draws, meshlets and cluster culling, virtual geometry, hierarchical instances and levels, bindless resources, variable-rate shading and async compute"
type: research
milestone: "Engine: 3D"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: xhigh
status: todo
blocked_by: ["3124", "3148", "3149"]
nick_input: none
completed:
---

# 2930 — Research: GPU-driven 3D rendering

## Context

From the game-vocabulary list of 2026-12-13 (`docs/ROADMAP.md`, *A
game-vocabulary list*): a public list of about 400 terms that people
hand to an agent so a game looks and feels right. Nick, 2026-12-20: "we
need all of this ticketed", after the MVP. This ticket takes its terms:
Virtual Geometry (Nanite-style), Meshlets / Cluster Culling, GPU-Driven
Rendering, Indirect Draw, Hierarchical Instanced Meshes, HLOD
(hierarchical levels of detail), Instancing, Bindless Rendering, Variable Rate
Shading, Async Compute, Draw Call Batching (in 3D).

3119's Out leaves meshlets until a measured scene needs them, and 3115's
Out defers glTF instancing to 3119, which has no hierarchy. Nothing in
the repository mentions bindless resources, variable-rate shading or
levels of detail for whole districts. These are one design: who decides
what is drawn, the CPU or the GPU.

## Nick input

None.

## Scope

**In:**
- `docs/research/2930-gpu-driven.md`: a measured scene first (3148's
  bench grown to a million instances), then what each technique would
  buy on it, what wgpu offers today on each backend (multi-draw
  indirect, storage buffers, texture binding arrays, shading-rate
  support, compute queues) and what the web lacks.
- Bevy's meshlet and GPU-driven work and Unreal's Nanite as the
  references, with what is practical for an engine of this size.
- A verdict for each term: build now, build when a scene needs it (and
  which number says so), or never; an ADR; and the build tickets, the
  cheap ones first (indirect draws for instances, merged far levels made
  at bake).

**Out (do not do):**
- building it;
- 2D batching (3325, 3341);
- ray tracing (2911).

## Implementation steps

1. Read 3119, 3148, 3149, 3124's ADR and ADR-0136 and what they shipped
   (types, files, ADRs) before writing anything; where a name below
   differs from the shipped one, the shipped one wins.
2. Grow the bench and measure it.
3. Survey wgpu's features per backend.
4. Write the report, the ADR and the tickets.

## Acceptance criteria

- [ ] The report has the bench's numbers before any change, and a
  verdict for each term this ticket takes.
- [ ] The ADR names what a target needs for each technique, as
  capability names 3017 can hold.
- [ ] The build tickets exist and are linked.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- The bench itself, added to the perf job if it fits its budget.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
