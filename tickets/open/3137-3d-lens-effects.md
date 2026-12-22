---
id: "3137"
title: "3D lens effects: lens flares and anamorphic streaks, bokeh depth of field, film grain, lens distortion and sharpening"
type: feature
milestone: "Engine: 3D"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["3121"]
nick_input: none
completed:
---

# 3137 — 3D lens effects

## Context

From the game-vocabulary list of 2026-12-13 (`docs/ROADMAP.md`, *A
game-vocabulary list*): a public list of about 400 terms that people
hand to an agent so a game looks and feels right. Nick, 2026-12-20: "we
need all of this ticketed", after the MVP. This ticket takes its terms:
Lens Flare, Anamorphic Flare, Depth of Field (DoF), Bokeh, Film Grain,
Lens Distortion, Sharpening, Bloom, Chromatic Aberration, Vignette.

ADR-0011 §7 and 3121 have bloom, vignette, a blurred depth of field and
chromatic aberration. None draws a flare, shapes the blur into bokeh, or
adds grain, distortion or sharpening.

## Nick input

None.

## Scope

**In:**
- ADR-0011 §7's list grows by `LensFlare { ghosts, halo, streak }`
  (image-based, from the bright pass bloom already makes; `streak` gives
  the anamorphic line), `FilmGrain { strength, size, seed }`,
  `LensDistortion { k1, k2 }` and `Sharpen { strength }`.
- `DepthOfField` gains `bokeh: { blades, rotation }`: bright points blur
  into the aperture's shape.
- Grain is a function of the pixel, the seed and the view's frame count,
  so a replay paints the same grain.
- The ADR amending §7 that 3121 writes gains these, or a new one
  supersedes it.
- Each is plain view data painted by `shuyi-app-3d` in a fixed order,
  with a CPU reference in 3103's raster where cheap and an entry in the
  target profile's `limits` (3017) otherwise.

**Out (do not do):**
- 2D versions (4140);
- a physical camera driving them (3138);
- lens dirt pictures beyond one optional image on the flare.

**Estimated size:** about 1,000 lines (code 550, tests 300, docs 150).

## Implementation steps

1. Read 3104, 3121 and ADR-0011 and what they shipped (types, files,
   ADRs) before writing anything; where a name below differs from the
   shipped one, the shipped one wins.
2. Amend the ADR.
3. Add each effect in the fixed order, with its reference or `limits`
   entry.
4. Extend the docs page.

## Acceptance criteria

- [ ] A bright lamp draws ghosts mirrored through the screen's centre
  and a horizontal streak with `streak` on.
- [ ] An out-of-focus point light is a hexagon with `blades: 6`.
- [ ] The same frame and seed give the same grain; the next frame
  differs.
- [ ] `LensDistortion` of zero changes no pixel.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: effect ordering; the distortion map.
- Snapshot / integration: a golden per effect.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
