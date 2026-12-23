---
id: "4186"
title: "The software raster visits only the pixels that land in the picture, fills by rows, and reads an atlas sprite from its page in place"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4186 — The software raster visits only the pixels that land in the picture, fills by rows, and reads an atlas sprite from its page in place

## Context

Found by the audit of 2026-12-22 (four auditors). Every picture an agent
or a test sees without a window (`frame-png`, MCP `frame_png`, `clip`,
`compare`, PNG snapshots) is painted by `Painter::render` in
`crates/ui/src/frame/raster.rs`. It is also the reference every backend's
pixels are held to ([ADR-0052](../../docs/adr/0052-the-raster-is-the-reference-picture-backends-are-checked-against-it-in-ci-on-software-gl-through-a-capture-mode.md)),
so no pixel of it may change.

What it does today, read in the code and not timed:

1. **A painted picture is copied whole for each item that shows it.**
   `draw_painted` (line 445) calls `of_painted`, which allocates a `Vec`
   and writes the whole picture as RGBA, whatever part `src` shows. A
   sprite of a run-time atlas is such an item, and its picture is the whole
   page (`crates/ui/src/frame/atlas.rs`). 100 sprites of 16 × 16 from a
   1024 × 1024 page copy 100 × 4 MB to paint 25,600 pixels. An indexed or
   one-bit page is converted a pixel at a time.
2. **Pixels off the picture are visited.** `fill_as` (147) and `blit_as`
   (497) walk the whole destination, and only `mix` (127) drops what is off
   the picture. Items are clipped to their own buffer, so this matters for
   a backdrop's scene larger than its window: `MapPicture` and the
   cinematic pan hand over a whole map. A 64 × 48 map of 24-pixel tiles at
   zoom 2 and scale 2 is 6,144 × 4,608 = 28.3 million pixels a layer, for
   a window of 1,280 × 960 = 1.2 million (23x more than land in it).
3. **Solid fills go pixel by pixel** through a call with two conversions, a
   bounds check, a read and a blend. `Blend::Alpha` at alpha 255 is exactly
   the colour, so a row can be written at once.
4. **The texel under a pixel is worked out for each pixel of each row**,
   though the source column depends only on the column; a transparent texel
   is blended too, which changes nothing.

The gain differs by picture. Point 1 is the largest factor and no example
or template draws an atlas sprite today, only tests, the render card and
the docs do, so it is for the games that follow the book's atlas section.
Point 2 is for pans and the debug scene camera. An ordinary frame gains
only from 3 and 4, by an amount nobody has measured. The window isn't
affected: it uploads a page once per revision.

## Nick input

None.

## Scope

**In:**
- Today's per-pixel loops kept as the tests' reference, as
  `crates/ui/src/frame/onebit/reference.rs` is for the one-bit renderer.
- Painted pictures read in place; destinations cut to the picture; solid
  fills by rows; a veil of alpha 0 returning at once; `draw_backdrop`'s
  copy (264-269) and `one_bit_picture` (64) by rows.
- The source column table and the skipped transparent texels, if step 6's
  measurement asks for them.
- `of_painted` stays public and unchanged. Nothing breaks.

**Out (do not do):**
- Any change of a pixel, of the sampling rule or of a blend rule.
- A new kind of drawing: rotated sprites are 2335's. It goes through the
  general loop first.
- Building the painter once (4017), encoding (4016).
- Reusing a clip's picture when the frame didn't change: a game's picture
  closure (`Headless::with_picture`) may read more than the frame, so an
  equal frame doesn't prove an equal picture.
- Threads or SIMD.
- One rectangle for a run of cells of one background (4165 does it).
- How often a page is compared or hashed (4184 does it).

**Either order with 4165:** if 4165 is done, step 4's skip of a cell that
misses the picture is done for each of its rectangles, and for each glyph;
if not, nothing to do (4165 skips by rectangle).

**Estimated size:** about 700 lines (code 250, tests 400, docs 50).

## Implementation steps

1. **Measure.** Add `crates/ui/tests/raster.rs` with an ignored `timing`
   test in the manner of `crates/ui/tests/fill.rs:62-123` (it needs the
   `raster` feature: `#![cfg(feature = "raster")]`, or say in
   `Cargo.toml` how the workspace's test build turns it on). Medians of 30
   renders, in `--release`, of: (a) an 80 × 40 console of text with filled
   backgrounds at scale 2; (b) the same at scale 4; (c) a 64 × 48 map of
   24-pixel tiles as a backdrop at zoom 2 behind a 640 × 480 window at
   scale 2; (d) 100 atlas sprites of 16 × 16 from a 1024 × 1024 RGBA page.
2. **The reference.** Move today's `mix`, `fill_as`, `texel`, `blit_as`
   and `draw_painted` as they are into `raster/reference.rs`, under
   `#[cfg(test)]`, with a `render` that uses them. Add the property test
   that compares it with `Painter::render`; it passes trivially at first.
3. **Painted in place.** Give `blit_as` a texel source, `enum Texels<'a> {
   Image(&'a Image), Painted(&'a Painted) }`, whose `at(x, y)` clamps as
   `texel` does (an empty picture is transparent) and reads
   `Painted::rgba_at`. `draw_painted` passes the picture.
4. **Cut to the picture.** In `fill_as` and `blit_as`, work out the first
   and last row and column that land on `out`, and loop over those, with
   `dx` and `dy` still counted from the destination's own corner so the
   sampling formula is untouched. Skipping an off-picture pixel is safe for
   masks: `Masks::mark` ignores it and `shows` decides only its own pixel
   (`raster/masks.rs`). In `draw_layers`, skip a cell whose rectangle
   misses `out`; a glyph's rectangle includes its style offset, its bold
   strikes and its second cell when wide.
5. **Rows.** `Blend::Alpha` at alpha 255 writes each row with one repeated
   4-byte pattern. `draw_backdrop` at full size copies rows with
   `copy_from_slice` and alpha set to 255; at half size it keeps its loop.
   `one_bit_picture` writes one row and copies it `scale − 1` times. The
   veil returns at once when its alpha is 0.
6. **Measure again.** If blits are still more than half of (a)'s time,
   build the source columns once per call into a small `Vec` with the same
   `f32` formula, and skip a texel whose alpha is 0 when `how` is `None`.
   If not, leave them out and say so in the notes.

## Acceptance criteria

- [ ] `Painter::render` and the reference give equal bytes over random
      frames: scales 1 to 4, full and half backdrops at zoom 1 to 3 with
      offsets off the window, shakes, veils, all three blends, opacities,
      brightness, flips, each `Masking`, wide and bold glyphs, and painted
      pictures of each kind with a partial `src` and one past the
      picture's edge.
- [ ] Every golden picture is unchanged, the render card's among them.
- [ ] **Guard:** a test counts the pixels `fill_as` and `blit_as` visit (a
      `#[cfg(test)]` counter): a rectangle and a sprite of 10,000 × 10,000
      pixels over an 8 × 8 picture visit at most 64 each.
- [ ] **Guard:** rendering 100 atlas sprites from one large page allocates
      less than one page in all, counted with `shuyi-alloc-count` as
      `crates/ui/tests/fill.rs` counts.
- [ ] (d) is at least 10 times faster and (c) at least 5 times faster than
      in step 1. (a) and (b) are no slower. All eight numbers are in the
      completion notes.
- [ ] `cargo build -p shuyi-ui --no-default-features --features
      raster,parts` still builds for the `no_std` target CI checks.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Property: the fast painter equals the reference, as the first criterion
  says. The existing `a_painted_picture_draws_as_a_sprite_of_its_pixels`
  always shows the whole picture, so it doesn't cover the clamp.
- Unit: the visited-pixels counter; the veil at alpha 0; a one-bit picture
  at scales 1 and 3.
- Integration: `crates/ui/tests/raster.rs`, the allocation count, and the
  ignored `timing`.

## Completion notes

*(Filled in by the session that completes the ticket.)*
