---
id: "3127"
title: "3D shadow quality: filter kernels and PCSS soft shadows, blended cascades, depth and slope bias as data, contact shadows, capsule shadows and cloud shadows"
type: feature
milestone: "Engine: 3D"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["3117", "3121"]
nick_input: none
completed:
---

# 3127 — 3D shadow quality

## Context

From the game-vocabulary list of 2026-12-13 (`docs/ROADMAP.md`, *A
game-vocabulary list*): a public list of about 400 terms that people
hand to an agent so a game looks and feels right. Nick, 2026-12-20: "we
need all of this ticketed", after the MVP. This ticket takes its terms:
Shadow Maps, Cascade Blending, PCF Soft Shadows, PCSS (Percentage-Closer
Soft Shadows), Contact Shadows, Screen-Space Shadows, Capsule Shadows,
Cloud Shadows, Shadow Bias / Slope Bias.

3104 filters its one shadow map 2 × 2, and 3117 adds cascades and cube
shadows. 3117's Out excludes soft shadows (PCSS) and contact shadows
with no follow-up. No ticket lets a game set a bias, blends between
cascades, or shadows a character softly on targets too weak for a shadow
map.

## Nick input

None.

## Scope

**In:**
- `ShadowQuality { filter: Hard | Pcf(n) | Pcss { light_size }, bias,
  slope_bias, cascade_blend }` on a light.
- `contact: Some(length)`: a short screen-space ray march from the depth
  buffer.
- `CapsuleShadow` on a skeleton: capsules along chosen bones that darken
  the ground by an analytic test, for cheap soft character shadows.
- `CloudShadows { image, scroll }` on the directional light: a tiling
  picture moved by the view's time.
- Each is plain view data painted by `shuyi-app-3d` in a fixed order,
  with a CPU reference in 3103's raster where cheap and an entry in the
  target profile's `limits` (3017) otherwise.

**Out (do not do):**
- virtual shadow maps and distance-field shadows (2928's research);
- ray-traced shadows (2911);
- 2D shadows (4137).

**Estimated size:** about 1,200 lines (code 650, tests 400, docs 150).

**Split:** past 950 lines, split off capsule and cloud shadows into a
new ticket.

## Implementation steps

1. Read 3104, 3117 and 3121 and what they shipped (types, files, ADRs)
   before writing anything; where a name below differs from the shipped
   one, the shipped one wins.
2. Add the filter kernels, the bias fields and cascade blending.
3. Add contact shadows after 3121's depth passes.
4. Add capsule shadows and cloud shadows.
5. Write the docs page with a picture of each.

## Acceptance criteria

- [ ] With `Pcss`, a pole's shadow is sharper at its foot than at its
  tip in the golden.
- [ ] A slope at 80 degrees shows no acne with the default biases, and a
  test reaches the bias clamp at both ends.
- [ ] The seam between two cascades is not visible in the blended
  fixture.
- [ ] A capsule shadow appears under a character on a profile with no
  shadow maps.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the kernels, the capsule test.
- Snapshot / integration: raster goldens and render-job comparisons.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
