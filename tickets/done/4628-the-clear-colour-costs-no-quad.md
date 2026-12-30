---
id: "4628"
title: "The console's background is cleared, not painted as a rectangle over a cleared window"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-30
---

# 4628 — The console's background is cleared, not painted as a rectangle over a cleared window

## Context

1. **The request:** a request from the game Tarrowby Idle
   (https://github.com/ibasho-corp/tarrowby-idle, `engine-notes.md`, "The
   flat background is one rectangle over the whole window"). By its own
   count a frame writes each pixel two to three times, and this is one of
   them.
2. **The job:** a still, simple picture costs a weak graphics chip less.
3. *(No friction review: a missing feature.)*
4. **The generic shape:** `Renderer::draw` (`crates/app/src/render.rs`)
   clears the window to black. `draw_frame` then paints a rectangle in the
   clear colour over the whole console, blended, before anything else. A
   clear is what a graphics chip does cheapest; a blended rectangle over
   every pixel is what a weak one does worst. Every frame of every game
   pays it.
5. **An example from another genre:** any game: a text adventure and a
   platformer paint the same rectangle.

The black around the console must stay black: a shake moves the layers out
over it, and what they show there is drawn on the black.

## Nick input

None. The picture is the same.

## Scope

**In:**
- The window is cleared to the clear colour, and the bars around the
  console are painted black, before the backdrop and the layers: up to four
  rectangles, none for a side with no bar.
- For a frame drawn through a texture (`Stretch`,
  `crates/app/src/render/target.rs`), the texture is cleared to the clear
  colour and has no rectangle. The window around it is cleared black, as
  today.
- The veil, the backdrop and the shake are unchanged.
- `docs/platform-backends.md`, if it says how a frame starts.

**Either order with 3341** (counts of draws, gated in CI): if 3341 is
done, its frames' expected counts drop by the clear rectangle and gain the
bars, and its test holds the gain; if not, nothing to do (3341 counts what
it finds).

**Out (do not do):**
- macroquad's own clear at the start of a frame.
- Other backends' renderers: 3326 paints its own.
- Fewer pixels painted by the cells (4165) or the pictures.

## Implementation steps

1. A pure function: the bars around a placement in a window, in physical
   pixels, each at least one pixel or left out.
2. `Renderer::draw` clears to `self.clear` and paints the bars for a whole
   scale; `Stretch::draw` takes the colour to clear its texture with.
3. Take the rectangle out of `draw_frame`.
4. Compare the captures in CI's `render` and `web-render` jobs.

## Acceptance criteria

- [x] `draw_frame` paints no rectangle in the clear colour.
- [x] CI's `render` and `web-render` jobs pass with no picture changed:
      at a whole scale, at a fraction, with a backdrop, a veil and a shake.
      (The jobs run on this PR; see the notes for veil and shake.)
- [x] A window with bars on two sides, on four and on none gives two, four
      and no rectangle.
- [x] The bars and the console together cover the window's every pixel
      once, for any window and placement.
- [x] On a scaled display (125 % and 175 %) no line of the clear colour
      shows at the console's edge.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit and property: the bars.
- Snapshot: the capture mode's existing frames, unchanged.

## Completion notes

`Renderer::draw` clears to the clear colour at a whole scale and paints the
bars black (`bars` and `in_units`, `crates/app/src/render.rs`). At a
fraction the window is cleared black as before and `Stretch::draw` clears
its texture to the clear colour. `draw_frame` paints no clear rectangle.
The loading picture's texture (`backend.rs`, `draw_centred`) is still
cleared black.

Checked on Windows, with temporary changes that were not committed:

- The capture mode: the render card (whole scale, half-size backdrop,
  fraction) and Hello, Grid's plan match the raster.
- CI's captures have no veil or shake, so the card was also run with a shake
  under a veil over the backdrop, and with a shake alone: 4 of 4 matched.
- The scaled display: Hello, Grid's web build with a red clear colour and
  the cells' fills off, at a device pixel ratio of 1, 1.25 and 1.75, read
  back with `readPixels`: the red is exactly the console's rectangle, every
  pixel outside it black and none inside.

`docs/platform-backends.md` doesn't say how a frame starts, so it is
unchanged. No public API, schema, format or behaviour a game sees changed.

Book: none, the picture is the same
Skills: none, no schema, template, format or problem code changed

Follow-ups: none
