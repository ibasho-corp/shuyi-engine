---
id: "3241"
title: "The capture mode compares a frame that fills the window with the raster, read from its render target"
type: infra
milestone: After MVP
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3241 — The capture of a filled frame

## Context

Split off 2333 at its step 7 (its PR passed about 600 counted lines
without it). 2333 made `shuyi-app` draw a `ScaleMode::Fit` frame at a
whole `draw_scale` into a render target (`Stretch` in
`crates/app/src/render/target.rs`), then stretch it into the window
(ADR-0140). When this was written, the captures of the `render` and
`web-render` jobs ran only at whole scales, so a mistake in the
render-target path (the picture upside down, the backdrop's viewport rows
on the target) would have passed CI.

3291 (done) closed that. `capture_fraction` in
`crates/app/examples/render_card.rs` draws the render card with
`ScaleMode::Fit`, fails if it comes out at a whole scale, and compares
every console pixel away from an edge with the raster's
(`card-fraction`). The card has a backdrop at zoom 2, so a flipped target
or a misplaced viewport moves such pixels. Both jobs run it.

The audit of 2026-12-22 proposes to close this ticket: 3291's
`card-fraction` capture covers what it was for, and nothing is blocked by
it. Dropped, not covered: the target's own pixels compared before the
stretch, a `Fit` entry in a capture plan
(`capture::window_layout` always takes the whole-scale layout, so a plan
of a game shown at a fraction can't run), and a half-size backdrop at a
fraction. Each is a ticket when a game needs it. The closing PR strikes
each criterion below (`(not done: dropped, 3291's card-fraction capture
covers it)`), and leaves ADR-0140's lines and 3242's Out line that name
this ticket pointing at 3291.

Amended 2026-12-22 (audit): says what 3291 already checks, and proposes
to close.

## Nick input

None.

## Scope

**In:**
- A capture plan may ask for `Fit` (how is this ticket's choice; a test
  of `Plan::parse` reads it), and the window is resized so the frame
  doesn't come out whole.
- That capture reads the render target's texture (its pixels before the
  stretch) and compares them with the raster at `draw_scale`, within the
  usual `Tolerance`; the stretched window is saved for a look only.
- Hello, Grid's plan (`examples/hello-grid/capture/frames.ron`) gains
  one capture in `Fit`, with a backdrop if hello-grid has a screen that
  shows one, so both the target's rows and the backdrop's viewport are
  covered, in the `render` and `web-render` jobs.

**Out:** `frame-png` and the raster stay at whole scales; the player's
pick (ticket 3240).

**Estimated size:** about 400 lines (code 200, tests 150, docs 50).

## Implementation steps

1. Read `capture.rs`, `readback.rs`, `render.rs`'s `Stretch`, and the
   plan format and its tests.
2. Let a plan ask for `Fit`; give `Stretch` a way to read its target's
   pixels under the `capture` feature.
3. Compare them with the raster at `draw_scale`.
4. Add the capture to hello-grid's plan; run both CI jobs.

## Acceptance criteria

- [ ] A `Plan::parse` test reads a `Fit` capture.
- [ ] CI's `render` and `web-render` jobs compare hello-grid's `Fit`
      capture with the raster and pass.
- [ ] A capture whose target is drawn upside down fails (checked once
      by hand with a flipped draw, written in the completion notes).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the plan's parse.
- Integration: the capture in both CI jobs.

## Completion notes

*(Filled in by the session that completes the ticket.)*
