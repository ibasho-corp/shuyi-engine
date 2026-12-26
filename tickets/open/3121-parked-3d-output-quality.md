---
id: "3121"
title: "3D output quality: anti-aliasing, HDR colour with tonemapping and exposure, and three more named effects (motion blur by the camera, chromatic aberration, outlines)"
type: feature
milestone: "Engine: 3D"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["3103", "3104", "3124", "3227"]
nick_input: none
completed:
---

# 3121 — 3D output quality

> **Unparked** (Nick, 2026-11-28, `docs/decisions.md`, *parity with the other engines is tier 2*): 3D moves to tier 2, the work that brings Shuyi to parity with the other engines. It starts when every id in `blocked_by` is done.

## Context

3104 paints ADR-0011 §7's five named effects, and its **Out** leaves
"screen-space reflections, ambient occlusion and other effects not in
ADR-0011 §7". No ticket covers 3D anti-aliasing or tonemapping. The
Bevy coverage audit of 2026-11-28 (`docs/ROADMAP.md`, *Bevy's game
coverage*) found that modern-looking 3D games need them: clean edges,
HDR light with exposure, ambient occlusion, reflections, motion blur,
and outlines (which also give toon looks). Bevy has all of them
(`crates/bevy_anti_alias`, `crates/bevy_core_pipeline` tonemapping,
`crates/bevy_post_process` auto exposure and motion blur,
`crates/bevy_pbr/src/ssao`, `ssr`; `examples/3d/anti_aliasing.rs`,
`tonemapping.rs`, `ssao.rs`, `ssr.rs`, `motion_blur.rs`). Growing the
effect list amends ADR-0011 §7, so this ticket writes an ADR.

Ambient occlusion and reflections each have a ticket that names the
method (3128, 3135). A first version here, with no method and no test,
would only be reshaped there. Later tickets also grow this one's types:
exposure in EV100 (3125) and automatic (3136), temporal anti-aliasing and
blur per object (3140). So the types must take a new choice or a new field
without a break.

Amended 2026-12-22 (audit): ambient occlusion and reflections went to 3128
and 3135, motion blur gained its method and a test, and the ADR gained a
rule for effects that grow.

## Nick input

None.

## Scope

**In:**
- **Anti-aliasing:** a view gains `antialias: None | Msaa(4) | Fxaa`.
- **HDR and tonemapping:** `tonemap: { curve: Linear | Aces | AgX,
  exposure: Exposure }`, with `Exposure::Fixed(Fx12)` the only choice
  here, in the colour space 3227 decides.
- **Effects:** ADR-0011 §7's list grows by:
  - `MotionBlur { strength }`, by the camera alone: each pixel's place
    under the previous step's camera, rebuilt from its depth, gives the
    direction and length of the blur. View only;
  - `ChromaticAberration`;
  - `Outline { colour, width }`: an edge pass over depth and normals, the
    normals from the surface target 3124's ADR names.
- Each is plain data painted by 3104 in a fixed order. The raster does
  exposure and the curves. The effects are tested on the GPU painter, as
  3124's ADR says. A target profile (3017) names what runs, and what it
  can't is listed in `limits`.
- **Types that grow** (ADR-0039 §6): the anti-aliasing choice, the curve
  and `Exposure` are `#[non_exhaustive]` enums, and each effect with
  settings is a `#[non_exhaustive]` variant with a constructor.
- An ADR amending ADR-0011 §7 (the `write-adr` skill), with that rule for
  every later effect.

**Out (do not do):**
- follow-ups written on 2026-12-20 for what the lines below leave out
  (`docs/ROADMAP.md`, *A game-vocabulary list*): 3128 (ambient
  occlusion), 3135 (screen-space reflections), 3136 (auto exposure),
  3137 (lens effects), 3140 (temporal anti-aliasing, motion blur per
  object), 3141 (dynamic resolution, upscaling);
- 2D anti-aliasing (3236's research, question 8);
- auto exposure from the picture (exposure is data);
- depth of field and bloom (already in ADR-0011 §7).

**Estimated size:** about 1,100 lines (code 550, tests 350, docs 200).

**Split:** past 1,000 lines, split off the effects (the third bullet)
into a new ticket.

## Implementation steps

1. Read 3103, 3104, ADR-0011, ADR-0039 and the ADRs of 3227 and 3124.
2. Write the ADR.
3. Add anti-aliasing; then tonemapping and exposure.
4. Add each effect in order, with its test or its `limits` entry.
5. Write the docs page. In `docs/ROADMAP.md`'s game-vocabulary list, name
   3128 for ambient occlusion and 3135 for screen-space reflections, where
   it names this ticket.

## Acceptance criteria

- [ ] With `Fxaa` on, a fixture's edges match their golden within the
  measured tolerance.
- [ ] An exposure of 2 doubles linear values before the curve in the
  raster reference.
- [ ] An outline appears at depth edges and not on flat faces.
- [ ] Under `MotionBlur`, a camera that pans blurs a post along the pan,
  and a camera that stands still gives the picture without the effect.
- [ ] A target profile without `Outline` lists it in `limits`.
- [ ] A crate outside `shuyi-3d` builds each effect and an `Exposure`
  through constructors (a doc test).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the curves, effect ordering.
- Snapshot / integration: raster goldens of exposure and each curve; the
  `render` job's tests of anti-aliasing and the effects.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
