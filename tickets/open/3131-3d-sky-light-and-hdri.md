---
id: "3131"
title: "The sky lights a 3D scene: a sky light captured from the view's sky as it changes, and environment light from .hdr and .exr pictures"
type: feature
milestone: "Engine: 3D"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["3118", "3130"]
nick_input: none
completed:
---

# 3131 — The sky lights a 3D scene

## Context

From the game-vocabulary list of 2026-12-13 (`docs/ROADMAP.md`, *A
game-vocabulary list*): a public list of about 400 terms that people
hand to an agent so a game looks and feels right. Nick, 2026-12-20: "we
need all of this ticketed", after the MVP. This ticket takes its terms:
Sky Light, HDRI Environment Lighting, Image-Based Lighting (IBL),
Emissive Lighting (the sky as a light).

3118 bakes one environment cube per view from a cube image,
ahead of time. So a sky that changes through a day (3130) never changes
the light, and no reader takes the `.hdr` or `.exr` pictures that
environment libraries ship.

Amended 2026-12-22 (audit): 3118 bakes from a cube image only, not from a
scene.

## Nick input

None.

## Scope

**In:**
- `SkyLight { source: Sky | Environment(id), intensity, refresh }`: the
  sky's irradiance (spherical harmonics) and a small specular cube
  recomputed over several frames when the sun moves.
- `.hdr` (Radiance RGBE) and `.exr` (scanline, uncompressed and ZIP) as
  format plugins that load an equirectangular picture into 3118's
  environment kind, each with a fuzz-style test and a golden row. A
  crate, if used, is MIT or Apache-2.0 and checked with `cargo deny`;
  behind a cargo feature (rule 13), with its size in the notes.

**Out (do not do):**
- probe volumes (3118, 3132);
- occlusion of the sky light (3128);
- HDR output to the display (3227).

**Estimated size:** about 950 lines (code 550, tests 300, docs 100).

## Implementation steps

1. Read 3118, 3130 and 3121 and what they shipped (types, files, ADRs)
   before writing anything; where a name below differs from the shipped
   one, the shipped one wins.
2. Add the two formats with their tests.
3. Add the time-sliced capture and `SkyLight`.
4. Write the docs page.

## Acceptance criteria

- [ ] A grey ball under a sunset sky is lit orange from the sun's side
  and blue from the other.
- [ ] Moving the sun changes the ball's light within `refresh` frames,
  and a still sun recomputes nothing (counted).
- [ ] A truncated `.hdr` or `.exr` is a problem code.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the RGBE decode; the harmonics of a constant sky.
- Property: neither reader panics on arbitrary bytes.
- Snapshot / integration: the ball under three skies.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
