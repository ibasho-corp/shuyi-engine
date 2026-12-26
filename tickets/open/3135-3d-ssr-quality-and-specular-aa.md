---
id: "3135"
title: "Better screen-space reflections in 3D: a hierarchical depth march, rays spread by roughness, a fall back to probes, and specular anti-aliasing"
type: feature
milestone: "Engine: 3D"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["3121", "3133"]
nick_input: none
completed:
---

# 3135 — Better screen-space reflections in 3D

## Context

From the game-vocabulary list of 2026-12-13 (`docs/ROADMAP.md`, *A
game-vocabulary list*): a public list of about 400 terms that people
hand to an agent so a game looks and feels right. Nick, 2026-12-20: "we
need all of this ticketed", after the MVP. This ticket takes its terms:
Screen-Space Reflections (SSR), Hi-Z SSR, Stochastic SSR, Hybrid
Reflections (SSR + RT Fallback) (the fall back to probes), Glossy
Reflections, Specular Anti-Aliasing.

3121 leaves screen-space reflections to this ticket, which adds the
`Reflections` effect whole, following the growth rule of 3121's ADR. A
plain linear march is slow, mirror-sharp on rough floors, and leaves
holes where the ray leaves the screen.

Amended 2026-12-22 (audit): the `Reflections` effect itself is added here,
no longer by 3121.

## Nick input

None.

## Scope

**In:**
- `Reflections { quality: Linear | HiZ, glossy: bool }`: a march over a
  depth mip chain; with `glossy`, ray directions spread by roughness
  from a blue-noise picture and resolved over neighbours.
- A missed ray falls back to 3133's probes, blended by confidence at the
  screen's edge.
- Specular anti-aliasing: roughness widened from the normal's change
  across a pixel, so a bumpy shiny surface does not sparkle.

**Out (do not do):**
- ray-traced reflections as the fall back (2911);
- temporal accumulation (3140 offers it; this ticket works without);
- 2D.

**Estimated size:** about 950 lines (code 550, tests 300, docs 100).

## Implementation steps

1. Read 3121 and 3133 and what they shipped (types, files, ADRs) before
   writing anything; where a name below differs from the shipped one,
   the shipped one wins.
2. Build the depth chain and the march.
3. Add the glossy spread and the probe fall back.
4. Add specular anti-aliasing to 3116's shading.
5. Extend 3121's docs page.

## Acceptance criteria

- [ ] A march that leaves the screen shows the probe, with no hard edge,
  in the golden.
- [ ] A floor of roughness one half reflects a blurred pole; roughness
  zero a sharp one.
- [ ] A far bumpy plane's highlight energy changes less than the
  measured bound between two adjacent frames of a slow pan.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the depth-chain march against a linear march on a fixture.
- Snapshot / integration: goldens at three roughnesses.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
