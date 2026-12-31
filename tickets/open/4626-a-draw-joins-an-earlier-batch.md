---
id: "4626"
title: A sprite joins an earlier batch of its texture and blend when nothing drawn between them overlaps it
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: in-progress
blocked_by: ["4185"]
nick_input: none
completed:
---

# 4626 — A sprite joins an earlier batch of its texture and blend when nothing drawn between them overlaps it

## Context

1. **The request:** a request from the game Tarrowby Idle
   (https://github.com/ibasho-corp/tarrowby-idle), found in its ticket
   0738. The game doesn't wait for this: it ships with its page painted
   in passes, ordered by hand.
2. **The job:** a screen's grid of pictures and letters is cheap to draw
   without ordering its passes by hand.
3. *(No friction review: a missing feature. The numbers are below.)*
4. **The generic shape:** let a sprite draw join an earlier batch of the
   same texture and blend when nothing drawn between them overlaps it.
5. **An example from another genre:** a farming game's shop, a card
   game's collection, a level picker: each entry a back, a picture, a name
   and a count, painted entry by entry, as a widget is written.

**Why it costs today.** `Renderer::draw_items` (`crates/app/src/render.rs`)
draws a layer's items strictly in order (ADR-0196), and macroquad starts a
new draw call at each change of texture or material. Each font page,
outline page, recolored copy and additive glow is a texture or a material
of its own, so a grid painted entry by entry changes several times an
entry. 4185 (done) joins only neighbors, and leaves reordering out.

**What was measured** with `shuyi-app` 0.1.0: the draw calls of a whole
frame, a page with a grid of 48 trays (a back, a picture, a name of one or
two lines, a count, some with a pulsing glow). The first row was counted;
the others were simulated on the same frames' quads.

| | Painted tray by tray | Ordered in passes by the game |
| --- | ---: | ---: |
| today | 225 | 85 |
| this ticket's reordering alone | 91 | 66 |
| one shared atlas alone | 64 | 65 |
| both | 52 | 52 |

**What was not measured:** what the reordering costs on the processor. This
ticket measures it, and limits how far back a draw looks.

**Why the pixels stay the same:** only draws that share no pixel change
places. `draw_items` places each item at a whole number of physical pixels
a console pixel (a half-scale backdrop goes through a target of twice its
size), so two items whose `Item::visible` rectangles share no console pixel
share no physical one.

## Nick input

None.

## Scope

**In:**
- Inside one layer of one buffer, the renderer draws the items in a
  planned order: an item joins the last earlier batch of its texture and
  way of blending, if no item drawn after that batch began, and outside it,
  overlaps the item. Otherwise it starts a new batch, as today.
- A fixed limit on how far back an item looks, so that the plan's cost
  grows with the number of items and not with its square.
- A measurement of the plan's cost, and the limit chosen from it.
- An ADR (the `write-adr` skill) extending ADR-0196: `items()` stays the
  draw order, and a painter may exchange items that don't overlap.

**Out (do not do):**
- Any change to `GlyphBuffer::items`, sort keys, hit areas or snapshots.
  The order a game sees is the one it has now.
- Moving an item to another layer, or across the glyphs between the two.
- Reordering in the software raster or the one-bit renderers: they have no
  draw calls, and the raster in the plain order is what checks this.
- One shared atlas for font pages, outline pages, recolored copies and
  pictures. It is the alternative: more work for a similar gain (the table
  above), and ADR-0136 §2 chose one texture an image. Pictures a game packs
  itself (2222, done) already share a page.
- A public API, or a switch a game sets. Nothing changes for a game but the
  number of draw calls.

**Either order with 3341:** if 3341 is done, add a `grid` frame to its
stress example (48 entries painted one by one, as in *Acceptance criteria*),
lay the sprites of its `interleaved` frame so that each overlaps the one
before it, which keeps that frame's count, and lower Hello, Grid's `draws`
budget if its count fell. If not, 3341 does all three.

**Estimated size:** about 900 lines (code 350, tests 400, docs 150).

## Implementation steps

1. **The plan**, a private module `crates/app/src/render/order.rs`: a pure
   function over plain data, with no window. Its input is a list of draws,
   each a visible rectangle (`PxRect`, console pixels) and either a batch
   key or "a fence". Its output is the order to draw them in, written into
   buffers the renderer keeps, so a steady frame allocates nothing (3221).
2. **The key** is what makes macroquad start a new call, known before a
   texture is made: the texture (an `ImageId` with its `Recolour`, a
   painted picture's id, or none for a plain rectangle) and the material
   (`material_for`).
3. **The fences:** an item that marks a mask, or is drawn inside one or on
   its edge, is a fence, since it depends on more than the pixels under it.
   Nothing moves across a fence. So is a kind of item the plan doesn't know.
4. **The overlap test.** Comparing with a batch's bounding box is not
   enough: in a grid, each batch's box soon covers the whole grid, and
   nothing would join. Comparing with every rectangle drawn since is the
   square cost to avoid. The default: each open batch keeps a coarse map of
   the squares of the frame its items touch (8 × 8 console pixels to begin
   with), and an item is held to overlap a batch when they share a square.
   That can only miss a join, never make a wrong one.
5. **The limit:** an item looks back over at most a fixed number of batches
   (32 to begin with), then starts a new one. A constant, with the
   measurement of step 7 in its comment.
6. **Drawing.** `draw_items` builds the plan for its layer, then draws the
   items in that order through `draw_rect`, `draw_sprite` and
   `draw_painted`, unchanged. A layer whose items make one or two batches
   already skips the plan.
7. **Measure the cost**, in the release profile, natively and on the web:
   the plan's time and `paint_us` before and after, for the grid frame, for
   a large tile map from one sheet, and for a frame of 4,000 items where
   nothing can join (the worst case). Choose the square's size and the
   limit from it. If the grid frame's `paint_us` doesn't fall, or the worst
   case adds more than 0.3 ms on the machine used (this ticket's own
   threshold, not a measured one), lower the limit. If no limit meets both,
   don't ship it: close the ticket with the numbers, and say whether the
   shared atlas is worth a ticket.
8. **Docs:** the ADR, and a paragraph where the book speaks of what a frame
   costs: painting entry by entry is fine, and what still starts a draw
   call.

## Acceptance criteria

- [ ] In the plan's tests, 48 entries side by side, each a back, a picture,
      a name and a count from four textures, painted entry by entry, are 4
      batches and not 192.
- [ ] A draw that overlaps one drawn after the batch it would join doesn't
      join it, and nothing crosses a fence.
- [ ] A matching batch one place past the limit isn't joined, and one at
      the limit is.
- [ ] A frame with a grid, overlapping sprites of several textures, added
      and multiplied items and a mask matches the raster, which draws in the
      plain order, in the `render` and `web-render` jobs.
- [ ] A steady frame's plan allocates nothing after its first frame.
- [ ] The completion notes give step 7's numbers and the machine, and the
      constants' comments say where they come from.
- [ ] No snapshot, golden table or public API listing changes.
- [ ] The ADR is written and linked from ADR-0196.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the plan over the cases above: a grid, an overlap, a fence, the
  limit, an empty layer, a layer of one batch.
- Property: for any list of draws, the plan is a permutation of it; any two
  draws whose rectangles overlap keep their order; no draw crosses a fence;
  the batches are never more than in the plain order.
- Integration: the render card gains the frame named above, desktop and
  web.

## Progress

- Steps 1 to 6: `render/order.rs` and `draw_items` written. Next: its
  tests, the render card's frame, the ADR, the docs.

## Completion notes

*(Filled in by the session that completes the ticket.)*
