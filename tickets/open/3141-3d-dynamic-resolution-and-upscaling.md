---
id: "3141"
title: "Dynamic resolution and upscaling in 3D: the 3D view drawn smaller under load and rebuilt by a temporal upscaler of our own, with SMAA as a further choice"
type: feature
milestone: "Engine: 3D"
tier: 2
model: opus-5.5 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["3140"]
nick_input: none
completed:
---

# 3141 — Dynamic resolution and upscaling in 3D

## Context

From the game-vocabulary list of 2026-12-13 (`docs/ROADMAP.md`, *A
game-vocabulary list*): a public list of about 400 terms that people
hand to an agent so a game looks and feels right. Nick, 2026-12-20: "we
need all of this ticketed", after the MVP. This ticket takes its terms:
Dynamic Resolution, TSR (Temporal Super Resolution), SMAA, FXAA, MSAA.

No ticket lets a 3D view render below the window's size, so a weak
target has one choice: drop effects. The UI and 2D already draw at the
window's own size (3231).

## Nick input

None.

## Scope

**In:**
- `render_scale: Fixed(percent) | Dynamic { min, max, target_ms }` on a
  3D view: the scale follows the measured GPU time (2382) with
  hysteresis; the UI stays at full size.
- `upscale: Bilinear | Temporal`: a temporal upscaler of our own over
  3140's history and vectors.
- `antialias: Smaa` (the published method, MIT lookup pictures, named in
  `THIRD_PARTY_ASSETS.md`).
- The scale is view state and never reaches the simulation; capture mode
  pins it so goldens stay stable.

**Out (do not do):**
- FSR, DLSS, XeSS and frame generation (2931);
- 2D render scale (2333, 3240);
- variable rate shading (2930).

**Estimated size:** about 1,000 lines (code 600, tests 300, docs 100).

## Implementation steps

1. Read 3140, 3231 and 2382 and what they shipped (types, files, ADRs)
   before writing anything; where a name below differs from the shipped
   one, the shipped one wins.
2. Add the render scale and the controller.
3. Add the temporal upscaler.
4. Add SMAA.
5. Document the trade.

## Acceptance criteria

- [ ] Under a forced 2× GPU load the scale falls to `min` and returns
  when the load ends, without oscillating in the test's 200 frames.
- [ ] At 50 percent with `Temporal`, a still fixture is within tolerance
  of full size.
- [ ] Capture mode renders at the fixed scale whatever the load.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the controller's hysteresis at both clamps.
- Snapshot / integration: upscaled goldens.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
