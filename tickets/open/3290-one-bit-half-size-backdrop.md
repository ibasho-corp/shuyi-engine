---
id: "3290"
title: "The one-bit renderer draws a half-size backdrop at half size, its shades kept"
type: feature
milestone: "Engine: Playdate"
tier: 0
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3290 — The one-bit renderer draws a half-size backdrop at half size

> **After 0.2.0 and 0.3.0** (Nick, 2026-12-31, `docs/decisions.md`, D-2026-12-31.2): the Playdate ships later than the releases lined up so far. A game asks for this ticket (game#1461), and the request was questioned (D-2026-12-30.5).

## Context

1. **From 3287 (done):** a backdrop may be drawn at half size
   (`BackdropScale::Half`, `GlyphBuffer::set_backdrop_scaled`): the
   raster (`crates/ui/src/frame/raster.rs`, `draw_backdrop`) draws the
   scene at 1:1 into a picture twice the window's size and keeps the
   top-left pixel of each 2 × 2 block; the window
   (`crates/app/src/render.rs`) does the same through a render target.
   The one-bit renderer (`crates/ui/src/frame/onebit.rs`, `draw`, and
   its plain twin `onebit/reference.rs`) draws a `Half` backdrop at 1:1
   from the same origin instead (`Backdrop::whole_offset`), pinned by
   `a_half_size_backdrop_is_drawn_1_to_1_from_its_origin` in
   `onebit/tests.rs`. The game wants the Playdate (decision of
   2026-10-15), and its tutorial's tip pictures (game#1461) use `Half`.
2. **Why 3287 left it:** the raster's reduction does not carry over.
   - Its shades are 8 × 8 patterns fixed to the screen's pixels
     (`Shade`, `Pen`, ADR-0026, ADR-0089), and a painted picture's
     dither is the Bayer matrix at the screen's pixels (`dither_row`).
     Keeping every second pixel of a scene drawn at 1:1 keeps every
     second pixel of each pattern too: the 50% checker (`GREY`, black
     where `x + y` is even) comes out all one colour, and every other
     pattern changes.
   - A scratch twice the window's size is a second `Frame` (12,480
     bytes) or more: the module says nothing in it allocates, and the
     Playdate's game stack is 64 KiB by default
     (`crates/playdate/src/stack.rs`, `DEFAULT_BYTES`).
   - `render_changed` redraws 8 × 16 tiles; a scratch's patterns must
     stay anchored to the window, not to the redrawn region, or a
     partial redraw differs from a whole one.
3. **The generic shape:** a one-bit target shows a frame at half size
   in a window with the same shades as at 1:1 (a grey stays a grey).
4. **Another game that would want it:** any one-bit game with a
   picture-in-picture, a replay thumbnail or a small preview of a level.

## Nick input

None.

## Scope

**In:**
- `onebit::draw` and `reference::render` draw a `Half` backdrop at half
  size: window pixel `(x, y)` shows the scene where the raster's
  reduction takes it (scene drawn at 1:1, pixel `(2x, 2y)` of a window
  twice the size, from `2 × scene_offset(1)`), but each colour is drawn
  in its shade **at the window pixel**, so patterns and dithers are the
  screen's, as at 1:1. One way that works with the renderer's pens: draw
  the scene four times into a scratch (one pass a class of window
  pixels, `x mod 8 < 4` or not, `y mod 8 < 4` or not), with each
  shade's rows remapped so that its even scratch pixels hold the
  screen's pattern bits for that class (`Shade` rows and `dither_row`
  remapped alike), and copy each pass's class of pixels out. The
  session may pick another way that keeps the properties below.
- No allocation: the scratch is a caller-provided buffer or a tiled
  scratch of bounded size; its size is stated, and the Playdate's bench
  build (`cargo xtask playdate --bench`) still fits its stack.
- `render_changed` still equals `render` (the existing property test
  covers a `Half` backdrop).
- The 1:1 stand-in and its test go, and the doc lines that describe it
  change: `onebit.rs`'s module doc, `BackdropScale::Half`'s and
  `Backdrop::scene_offset`'s docs, `whole_offset` (`backdrop.rs`), and
  the `shuyi-screen` skill's *A frame shown small*.

**Out (do not do):**
- The raster's and the window's half size: 3287, done.
- Other fractions or smoothing (3236's research).

**Either order with 3264:** if 3264 is done, its views are drawn by the
function that draws a backdrop, so a `Half` view becomes half size with it:
the one-bit exception 3264 left in its tests and docs goes; if not, nothing
to do (3264 draws its views by that function).

**Estimated size:** about 700 lines (code 300, tests 300, docs 100).

## Implementation steps

1. A test first: a `Half` backdrop of a scene filled with each test
   shade shows the same pattern bits in the window as a 1:1 backdrop of
   the same shade; a glyph's pixels are the raster's reduction's.
2. The scratch and the four passes (or the chosen way) in
   `onebit.rs`'s `draw`; the same in `reference.rs`, plainly.
3. `render_changed`: a `Half` backdrop's window is marked as today; the
   result equals `render`.
4. Remove the 1:1 stand-in and `Backdrop::whole_offset` if nothing else
   uses it; the docs and the skill's sentence about the one-bit target.

## Acceptance criteria

- [ ] At `Half`, every shade's pattern shows in the window as it does at
      1:1 (checked for each `Base` pattern and `GREY`).
- [ ] At `Half`, which scene pixel each window pixel shows is the
      raster's reduction's (a glyph and a sprite checked against
      `raster::Painter` at scale 1, black for dark, white for light).
- [ ] `render`, `reference::render` and `render_changed` agree on a
      frame with a `Half` backdrop (the property tests).
- [ ] The renderer allocates nothing; the bench build runs on the
      device's stack.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: each shade's pattern through a `Half` window; a glyph's pixels.
- Property: `render` equals `reference::render` and `render_changed`
  with `Half` backdrops of random scenes, windows and even origins.
- Snapshot / integration: the one-bit picture of the half render card
  (`raster::card::build_half`) at the Playdate's size, as a PNG to
  review.

## Completion notes
