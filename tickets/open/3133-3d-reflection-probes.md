---
id: "3133"
title: "3D reflection probes: local captures placed in a scene, box projection for rooms, and a blend between neighbouring probes"
type: feature
milestone: "Engine: 3D"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["3118", "3116", "3115"]
nick_input: none
completed:
---

# 3133 — 3D reflection probes

## Context

From the game-vocabulary list of 2026-12-13 (`docs/ROADMAP.md`, *A
game-vocabulary list*): a public list of about 400 terms that people
hand to an agent so a game looks and feels right. Nick, 2026-12-20: "we
need all of this ticketed", after the MVP. This ticket takes its terms:
Reflection Probes, Reflection Captures, Box-Projected /
Parallax-Corrected Cubemaps, Glossy Reflections, Fresnel, Specular
Highlights.

3118 gives a view one prefiltered environment cube and leaves blending
between probe volumes out. A shiny floor in a room then reflects the
sky. 3116 names neither Fresnel nor the specular term its `Pbr` implies.

Amended 2026-12-22 (audit): the capture of a scene into a cube is written
here, so 3115's scenes block this ticket.

## Nick input

None.

## Scope

**In:**
- `ReflectionProbe { pos, box, blend }` in a scene, captured by `shuyi
  bake` into prefiltered cubes (roughness in the mip chain) in the pack.
  The bake that captures a scene into a cube is written here; 3118
  prefilters a cube image only.
- Box projection: a probe with a box corrects the lookup so reflections
  line up with the room's walls.
- The painter blends the two nearest probes by their `blend` distances
  and falls back to the view's environment.
- 3116's docs page names the specular model: GGX with Schlick's Fresnel,
  and a reference test of both.

**Out (do not do):**
- probes captured at run time;
- screen-space reflections (3135);
- planar reflections (3134).

**Estimated size:** about 1,000 lines (code 550, tests 300, docs 150).

## Implementation steps

1. Read 3118 and 3116 and what they shipped (types, files, ADRs) before
   writing anything; where a name below differs from the shipped one,
   the shipped one wins.
2. Add the probe to the scene format and the bake.
3. Add projection and blending to the painter and the raster reference.
4. Write the docs.

## Acceptance criteria

- [ ] A mirror ball in a red room reflects red walls, not the sky.
- [ ] With a box, a reflected doorway lines up with the real one within
  2 pixels in the golden.
- [ ] Walking between two probes shows no pop: the blend weight is
  continuous in a test.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the box-projection lookup; Fresnel at 0 and 90 degrees.
- Snapshot / integration: goldens of the room.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
