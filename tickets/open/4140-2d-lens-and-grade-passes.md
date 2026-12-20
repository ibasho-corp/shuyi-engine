---
id: "4140"
title: "More 2D screen effects: grading from a lookup picture, chromatic aberration, film grain, sharpening, lens distortion and a tilt-shift blur"
type: feature
milestone: "Engine: 2D effects"
tier: 2
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["3237"]
nick_input: none
completed:
---

# 4140 — More 2D screen effects

## Context

From the game-vocabulary list of 2026-12-13 (`docs/ROADMAP.md`, *A
game-vocabulary list*): a public list of about 400 terms that people
hand to an agent so a game looks and feels right. Nick, 2026-12-20: "we
need all of this ticketed", after the MVP. This ticket takes its terms:
Color Grading (in 2D), LUTs (in 2D), Chromatic Aberration (in 2D), Film
Grain, Sharpening, Lens Distortion, Depth of Field (DoF) (a 2D
tilt-shift), Vignette, Bloom, White Balance (in 2D), Screen-Space
Effects.

3237 and 2326 give 2D a CRT, bloom, a palette remap and a vignette.
Grading is a palette remap only, and the other lens looks exist for 3D
alone (3121, 3137).

## Nick input

None.

## Scope

**In:**
- Effect passes in 3237's chain: `Grade { lut, weight }` (a strip
  picture or 3136's `.cube` reader when it is there), `Temperature {
  kelvin, tint }`, `ChromaticAberration { strength }`, `Grain {
  strength, size, seed }`, `Sharpen { strength }`, `Barrel { k }` and
  `TiltShift { focus_y, band, blur }`.
- Each has a CPU reference, and grain is a function of pixel, seed and
  frame count so a replay matches.
- Each honours the reduced-motion and flashing settings where it moves.

**Out (do not do):**
- 3D (3136, 3137);
- a game's own passes (2327);
- bloom and vignette (they exist).

**Estimated size:** about 750 lines (code 400, tests 250, docs 100).

## Implementation steps

1. Read 3237 and 2326 and what they shipped (types, files, ADRs) before
   writing anything; where a name below differs from the shipped one,
   the shipped one wins.
2. Add each pass with its reference.
3. Add stock grades (warm, cold, sepia, night).
4. Extend the screen effects page.

## Acceptance criteria

- [ ] An identity lookup, and every pass at strength zero, change no
  pixel.
- [ ] The same frame and seed give the same grain.
- [ ] The sepia grade matches its golden on the window and the raster.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the lookup's interpolation; the barrel map.
- Snapshot / integration: a golden per pass.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
