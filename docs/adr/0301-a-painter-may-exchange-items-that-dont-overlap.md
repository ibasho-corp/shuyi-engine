# ADR-0301: The window may draw an item earlier, with a batch like it, when nothing between them overlaps it

- **Status:** Accepted
- **Date:** 2026-12-31
- **Related tickets:** 4626 (this), 4185 (neighbors alike share a draw
  call), 3341 (draw calls counted in CI)
- **Extends:** ADR-0196 §2 (`items()` stays the draw order; a painter may
  exchange items that share no pixel)
- **Governs:** `crates/app/src/render/order.rs`, `crates/app/src/render.rs`

## Context

macroquad starts a draw call at each change of texture or material, and
the window's renderer drew a layer's items strictly in the frame's order.
A grid painted entry by entry (a back, a picture, a name, a count) changes
texture several times an entry: 225 draw calls for a page of 48, against
85 with its passes ordered by hand. A draw call costs about 8 µs of a
frame on a desktop: 1,000 added sprites went from 12.4 to 4.2 ms a frame
when 4185 made their 1,000 calls one.

## Decision

1. **`GlyphBuffer::items()` stays the draw order**: what a snapshot, a hit
   area, the raster and the one-bit renderers read. Only the window's
   renderer exchanges items, and only two that share no pixel, so the
   picture is the same to the pixel.
2. **The plan** (`render/order.rs`) is made for one layer of one buffer at
   a time. An item joins the last batch of its texture and blend if
   nothing drawn after that batch may overlap it. Otherwise it starts a
   batch. Nothing leaves its layer.
3. **Overlap is told by squares.** The console is cut into squares of 4 by
   4 pixels (8 or more on a console past 1280 × 720), each keeping the
   last batch that drew in it. An item can't join a batch before the last
   one of its squares. Items that share a square and no pixel are held to
   overlap: a join is missed, never made wrongly. An item's rectangle is
   `Item::visible`, whole console pixels that each become whole physical
   ones, so a mirrored, stretched or clipped sprite, or a half-step
   nine-slice's part, draws nowhere outside it.
4. **Fences.** An item that marks a mask or reads one depends on more than
   the pixels under it. Nothing moves across it, nor across a gizmo or a
   kind of item the renderer doesn't know.
5. **The work is bounded.** An item looks back over 32 batches, and a
   layer's items may take 196,608 squares together. Past that, the rest is
   drawn as it comes. A layer of one or two batches has no plan.

## Consequences

- A grid of 48 entries from four textures, painted entry by entry, is 4
  batches and not 192. A game needn't order its passes by hand.
- The plan costs a frame with nothing to gain, too. Medians for a layer,
  in the release profile, on an Intel Core Ultra 9 275HX; WebAssembly in
  wasmtime, the least of three runs of 1,000:

  | Layer | Batches before | After | Native | WebAssembly |
  | --- | ---: | ---: | ---: | ---: |
  | A page and 48 entries of 8 items, 320 × 180 | 193 | 5 | 7 µs | 9 µs |
  | The same, 1280 × 720 | 193 | 5 | 28 µs | |
  | The same, 1920 × 1080 (squares of 8) | 193 | 77 | 17 µs | |
  | 3,600 tiles of one sheet, 200 units of 7 | 201 | 19 | 40 µs | |
  | 4,000 items apart, a texture each | 4,000 | 4,000 | 135 µs | 259 µs |
  | 4,000 items of 8 pixels, a texture each | 4,000 | 4,000 | 113 µs | 272 µs |
  | 4,000 items in one place, two textures | 4,000 | 4,000 | 66 µs | 148 µs |

- Two entries closer than a square may keep batches apart, as at
  1920 × 1080 above.
- The raster draws in the plain order, so the render card holds the window
  to it, and a test draws random frames in both orders.
- A new way to draw an item outside its `visible` rectangle, or one that
  reads what is drawn, must be a fence.

## Alternatives considered

- **One atlas for font pages, outlines, recolored copies and pictures.** A
  similar gain for more work, and ADR-0136 §2 chose a texture an image.
- **A map of squares for each open batch.** Its cost grows with the
  batches an item looks back over. One map of the last batch answers for
  all of them.
- **Each batch's bounding box.** In a grid it soon covers the whole grid,
  and nothing joins.
- **Every rectangle drawn since.** Exact, and the square of the items.
- **Reordering in `GlyphBuffer`.** Every painter and snapshot would see
  it, for a gain only the window has.
