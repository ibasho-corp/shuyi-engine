---
id: "3146"
title: "Weather and age on 3D surfaces: wetness and puddles, snow that settles on what faces up, moss, and edge wear and grime from curvature and occlusion masks"
type: feature
milestone: "Engine: 3D"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["3144"]
nick_input: none
completed:
---

# 3146 — Weather and age on 3D surfaces

## Context

From the game-vocabulary list of 2026-12-13 (`docs/ROADMAP.md`, *A
game-vocabulary list*): a public list of about 400 terms that people
hand to an agent so a game looks and feels right. Nick, 2026-12-20: "we
need all of this ticketed", after the MVP. This ticket takes its terms:
Wear & Tear / Edge Wear, Weathering, Grime / Dirt Masks, Curvature Maps,
Wetness / Rain Puddles, Wet Surfaces, Snow Accumulation, Moss / Age
Layers, Procedural Materials.

2370 gives weather particles, an overlay and a sound; its Out leaves
puddles and wet surfaces to the game. No ticket lets a scene say that it
is raining and have the street look wet.

Amended 2026-12-22 (audit): puddles read 3143's height pictures, and the
masks are an import setting that a plain `shuyi bake` reads and `--check`
proves, not a flag.

## Nick input

None.

## Scope

**In:**
- `SurfaceState { wetness, puddles, snow, moss }` on a 3D view, each 0
  to 255 and settable over time by a game or by 2370's ambience: wetness
  darkens and smooths; puddles fill the low parts of a height map and
  reflect; snow and moss cover by the normal's up-facing and a noise.
  Puddles read the layer's `height` picture (3143, through 3144) and
  reflect whatever the view has: 3118's environment, 3133's probes or
  3135.
- A `masks` import settings section beside the mesh (ADR-0057: a typed
  section in its `.meta` file) makes a plain `shuyi bake` compute
  curvature and occlusion masks per vertex or into a texture; a
  `Worn { edge, grime }` layer uses them for chipped edges and dirt in
  creases.
- The state is view data: the rules never read it.
- **Either order with 2370:** if 2370 is done, an ambience may set the
  surface state; if not, 2370 adds that.

**Out (do not do):**
- footprints or tracks in snow;
- weather itself (2370, 3152);
- 2D wet sprites (4139).

**Estimated size:** about 1,050 lines (code 600, tests 300, docs 150).

**Split:** past 1,000 lines, split off the baked masks and the worn
layer into a new ticket.

## Implementation steps

1. Read 3144 and 2370 and what they shipped (types, files, ADRs) before
   writing anything; where a name below differs from the shipped one,
   the shipped one wins.
2. Add the view's state and the four effects in the layered shader.
3. Add the mask bake and the worn layer.
4. Write the docs page with a street dry, wet and snowed on.

## Acceptance criteria

- [ ] With `snow` at 255 an upward face is white and a wall is not.
- [ ] Puddles appear only where the height map is below the puddle
  level.
- [ ] A cube's baked curvature mask is bright on edges and dark on
  faces.
- [ ] A mesh changed after its bake fails `shuyi bake --check`, naming the
  file.
- [ ] The state hash is the same with and without surface state.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the coverage functions at their bounds.
- Snapshot / integration: the street's three goldens.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
