---
id: "4139"
title: "2D water and warped air: a reflecting water strip with ripples and a waterline, refraction and heat shimmer as distortion passes, and wet ground in the rain"
type: feature
milestone: "Engine: 2D effects"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["3237", "3264"]
nick_input: none
completed:
---

# 4139 — 2D water and warped air

## Context

From the game-vocabulary list of 2026-12-13 (`docs/ROADMAP.md`, *A
game-vocabulary list*): a public list of about 400 terms that people
hand to an agent so a game looks and feels right. Nick, 2026-12-20: "we
need all of this ticketed", after the MVP. This ticket takes its terms:
Water Reflections (in 2D), Refraction (in 2D), Ripples, Foam, Wet
Surfaces, Wetness / Rain Puddles (in 2D), Heat Shimmer, Depth-Based
Water Color (a 2D gradient), Underwater Fog (a 2D tint below the line).

4127 (done) gives masked ripples and a shore sheen, and animated water
tiles exist. 2370's Out leaves puddles and wet sprites to the game, and
heat shimmer is possible only as a pass a game writes itself (2327).

Amended 2026-12-22 (audit): the strip's flipped copy needs a render
target of its own, since 3264's view gives no picture to sample.

## Nick input

None.

## Scope

**In:**
- `WaterStrip { rect, tint, depth_tint, wave, foam_line }`: the frame
  above the line drawn flipped below it,
  displaced by a moving wave, tinted deeper with distance from the line;
  things below the line get the tint. 3264 draws a view as items through
  the backdrop's path and gives no picture to sample or flip, so the
  flipped, displaced copy needs a render target and a raster reference of
  its own.
- `Distort { rect or mask, strength, speed, kind: Refraction | Heat }`
  as a 3237 pass, with a CPU reference.
- `Wet { amount }` on a ground layer: a darker tint and a faint
  reflection of what stands on it, set by a 2370 ambience; puddles from
  a mask picture.
- Splash rings from positions a game gives, on 4127's ripples.

**Out (do not do):**
- 3D water (3153);
- liquid that flows (4310);
- swimming rules.

**Estimated size:** about 900 lines (code 500, tests 300, docs 100).

## Implementation steps

1. Read 3237, 3264 and 4127 and what they shipped (types, files, ADRs)
   before writing anything; where a name below differs from the shipped
   one, the shipped one wins.
2. Add the strip.
3. Add the distortion pass and its reference.
4. Add wet ground and puddles.
5. Write the docs page.

## Acceptance criteria

- [ ] A lamp above the line appears mirrored below it, joined at the
  line.
- [ ] `Distort` at strength zero changes no pixel.
- [ ] With `Wet` at zero the ground paints as before; a puddle shows
  only inside its mask.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the wave offset at its bounds.
- Snapshot / integration: goldens of the strip, of heat over a desert,
  and of a wet street.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
