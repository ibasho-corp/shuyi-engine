---
id: "3291"
title: "A frame shown at a fraction draws its half-transparent items as bright as at a whole scale"
type: bug
milestone: After MVP
tier: 0
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-04
---

# 3291 — A frame shown at a fraction keeps its half-transparent items' brightness

## Context

Found by reading while working 3287, not yet seen on screen: confirm it
first (step 1).

`shuyi-app`'s window draws a frame placed at a fraction of a pixel into
a render target at a whole scale, then stretches the target into the
window with linear filtering (`Stretch` in `crates/app/src/render.rs`,
ADR-0140). macroquad's default pipeline blends every channel alike,
alpha included (`quad_gl.rs`: `color_blend` set, `alpha_blend` none). A
half-transparent item drawn into the target (a sprite at opacity 128, a
painted picture's half-clear pixels) blends its colour correctly but
leaves the target's alpha at `a² + (1 − a)`, under 1. When the target is
drawn into the window, blended again over the black the window was
cleared to, those pixels come out darker by that alpha.

3287 met the same problem with a half-size backdrop's target and drew
that target with `opaque_material` (blending off, alpha written as 1).
The class: every texture of a render target the renderer draws into the
window. Today two: `Stretch`'s and the half backdrop's.

## Nick input

None.

## Scope

**In:**
- Draw `Stretch`'s target into the window with `opaque_material` (or
  keep the target's alpha at 1 another way), so a frame at a fraction
  shows each pixel as a whole scale shows it, filtered only by the
  stretch.
- A guard over the class: one function draws every render target's
  texture into the window, and a test (or a `cargo xtask` check) fails
  a `draw_texture_ex` of a target's texture made outside it.

**Out (do not do):**
- Changing ADR-0140's linear stretch.

## Implementation steps

1. Confirm: the render card (`crates/app/examples/render_card.rs`) in a
   window of a fractional scale, its opacity-128 sprites compared with
   the raster's picture stretched the same way, or read back from the
   target before and after the stretch. If it isn't so, close this
   ticket with what was seen.
2. Draw the target with the opaque material.
3. The guard.

## Acceptance criteria

- [x] A sprite at opacity 128 over a cell shows the same colour in a
      window at a fraction as at a whole scale (away from edges).
- [x] The guard fails a render target's texture drawn without the
      opaque path.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the guard.
- Snapshot / integration: the render card at a fractional scale, its
  half-transparent sprites' colours checked.

## Completion notes

Confirmed first (step 1): the render card at `ScaleMode::Fit` in a window
3.5 times its size, each console pixel whose eight neighbours share its
colour read from the window at its centre and compared with the raster's.
Before the fix 424 pixels were over the tolerance, worst 56 a channel,
the first at 27, 61: the row of sprites at opacity 128, and the card's
other half-clear pixels. After it, 0 (worst 1).

- `crates/app/src/render/target.rs` (new) holds every render target of
  the engine: `Target`, whose `RenderTarget` is private to the module,
  `Stretch` (moved from `render.rs`, now with its own opaque material),
  the opaque material, and the cameras that draw on a target.
  `Stretch::show` is the one draw of a target's texture, with the opaque
  material: the frame stretched at a fraction, a card's picture stretched
  (`backend.rs`'s `draw_centred`, through `Stretch::draw`) and the
  half-size backdrop's scene (3287's, which drew with the material
  itself before).
- The render card (`crates/app/examples/render_card.rs`) gains the
  capture `card-fraction`. Its window is 3.5 times the card, not 3: the
  whole-scale captures stay at 3 (letterboxed), and `Fit` takes 3.5. CI's
  browser check of the card moves to `--size 896x672` to match (the
  workflow and `crates/cli/web/README.md`).
- `docs/platform-backends.md` says a stretched texture is drawn opaque,
  and why.

Deviation: the guard is stricter than the ticket's "a `draw_texture_ex`
of a target's texture made outside" the one function: no file under
`crates/`, `examples/` or `templates/` but `render/target.rs` may name
`RenderTarget` or `render_target` (a camera's field included), so no
code outside can make, hold or draw a target at all. A text match on
`draw_texture_ex`'s argument would miss a target under another name.

Guard: `render::target::tests::only_this_module_names_a_render_target` fails any other file that names a render target; checked failing on a stray line in `backend.rs`. The render card's `card-fraction` capture (CI's `render` and `web-render` jobs) fails a stretch that darkens.
Behaviour: shuyi-app: a frame shown at a fraction (`ScaleMode::Fit`), and a card's picture so, show their half-transparent items as bright as at a whole scale; they came out darker before.
No break: `Stretch` and the new `Target` are crate-private; nothing public changed.
Book: none, no public item changed, and the book doesn't describe how a frame at a fraction is drawn.
Skills: none, no schema, template, format or problem code changed.
Guides: none, no direction, module or move added (a private module of `shuyi-app`).
Follow-ups: none
