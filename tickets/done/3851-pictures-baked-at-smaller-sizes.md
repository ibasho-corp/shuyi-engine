---
id: "3851"
title: "A picture's smaller sizes are made with an integer box filter, and drawing picks the closest"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2027-01-01
---

# 3851 — A picture's smaller sizes are made with an integer box filter

## Context

1. **The request:** a request from the game Wurmvor Idle
   (https://github.com/ibasho-corp/wurmvor-idle), an icon-driven idle
   game that draws one icon at 64, 32 and 16 pixels (a page, a list
   row, a badge). The request is this engine ticket.
2. **The job:** an icon drawn smaller than its source keeps its shape
   instead of dropping every other pixel.
3. *(No friction review: a missing feature.)*
4. **The generic shape:** the engine draws nearest-neighbour only, so a
   picture drawn at half size drops pixels. An integer box filter
   exists only for the window icon: `downscale`
   (`crates/cli/src/app_info.rs:248`, 3072). 3236 researches a smooth
   tier (filtering per image, fractional zoom); this is a smaller,
   exact step that keeps the pixel tier: sizes made ahead of time.
5. **An example from another genre:** an RPG's item icons in an
   inventory and a tooltip; a strategy game's unit portraits in a list
   and a panel.
6. **What the game does today:** it draws 16-pixel art at 1x and
   32-pixel art at 2x only (its `docs/architecture.md`, §15).

## Nick input

None.

## Open questions

- Q1 [fact] What does `downscale` do with alpha? | default: as it does; 3072's tests pin it | settled by doc: `crates/cli/src/app_info.rs:248`
- Q2 [fact] Where is the picture `.meta` read? | default: `crates/assets/src/image.rs` | settled by agent: Scope, *Settled by the cold read*
- Q3 [technical] (needs Q2) Where are the sizes kept, and what is measured? | default: the worker settles where first; the longer side | settled by agent: Scope, *Settled by the cold read*
- Q4 [technical] (needs Q2) A size not smaller than the source? | default: an error | settled by agent: Scope, *Settled by the cold read*

## Scope

**In:**
- A picture's `.meta` takes `sizes: (px: [16, 24, 32])`: the square
  sizes (the longer side) to make.
- The bake and the load make each size with the integer box filter,
  moved from `crates/cli/src/app_info.rs` into `shuyi-assets` (the
  window icon then calls the moved one).
- `ImageTable` picks, for a destination size, the smallest made size not
  under it (the source when none is), and draws it nearest-neighbour.
- The software raster and `frame-png` give the same pixels as the
  window.
- The bake's output is part of the pack's golden table, equal on
  wasm32.

- **Settled by the cold read:**
  - `downscale` works on RGBA; read its alpha handling in `crates/cli/src/app_info.rs` and keep it, as 3072's tests pin it.
  - `sizes` is a new optional field of the picture's `.meta` struct in `crates/assets/src/image.rs`.
  - The moved filter takes `(out_w, out_h)`: `downscale` always gives `size × size`, which squashes a picture that isn't square. The window icon calls it with a square. Settle first where the made pixels live: `ImageTable` holds only sizes by path, and an extra file in a pack fails `Bake::check` ("the pack has this file and the sources don't"), so the check must know derived files. A run from loose files makes a size on its first draw, not at start.
  - The destination size is the longer side of the draw rectangle.
  - A listed size at or above the source is an error naming the file.

**Out (do not do):**
- Bilinear or GPU filtering, fractional zoom (3236).
- Sizes that aren't smaller than the source.

**Estimated size:** about 900 lines (code 350, tests 350, docs 200).

## Implementation steps

1. Read `downscale` and 3072's tests, the `.meta` reader, the bake of
   pictures and `ImageTable`.
2. Move `downscale` into `shuyi-assets`, keeping 3072's tests passing.
3. Add the `sizes` setting, the bake and the load.
4. Add the pick in `ImageTable`, the raster and `frame-png` cases.
5. Add a line in the book's art chapter.

## Acceptance criteria

- [x] A 64-pixel picture with `sizes: (px: [32, 16])` drawn at 32 pixels shows the 32-pixel bake, equal pixel for pixel to `downscale`'s output.
- [x] Drawn at 20 pixels it uses the 32-pixel size; drawn at 64 it uses the source.
- [x] `frame-png` and the window give the same pixels for the case above.
- [x] A 64×32 picture at size 32 gives 32×16.
- [x] 3072's window icon tests pass after the move.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the pick at each boundary; the filter on a 2×2 and an odd
  size.
- Golden: a baked fixture's hash, on wasm32 too.
- Snapshot: `frame-png` of a picture at three sizes.

## Completion notes

A picture's `.meta` (or a folder's) takes `sizes: (px: [..])`.
`image::sizes` holds the box filter (the window icon's, which
`app_info::downscale` now calls), `ImageTable` reads the lists,
`Sprite::at_size` picks, and the window and the raster draw what it
picks. `Bake` adds each size at `<picture>@<size>` and `check` makes them
again. ADR-0329.

Where the ticket left a choice:

- Sizes apply to a sprite of the whole picture. A sheet's cell or a
  nine-slice's part draws from the picture.
- The rectangle is measured in the buffer's pixels, so no window scale or
  backdrop zoom changes the pick.
- A packed size keeps its source file's hash; one made from other bytes
  is made again.
- The raster (`frame-png`, capture) makes every listed size as it is
  built; the window makes one on its first draw.
- A one-bit picture has no sizes.
- `Renderer::set_sizes` is what a game with a renderer of its own calls.

The skip list: guides (no direction, module or move).

Behaviour: shuyi-assets: a `sizes` section in a `.meta` file, once an unknown section, is read, and `ImageTable::load` reports one that doesn't read or lists a size not under its picture.

Behaviour: shuyi-assets: `Bake::bake` adds a file at `<picture>@<size>` for each size a picture lists, and refuses a bundle with a file of its own at such a path.

Size: 1,516 counted lines, not split: the last 16 over the limit are tests and fixes that the review asked for, and they belong to the code they check.

Follow-ups: none
