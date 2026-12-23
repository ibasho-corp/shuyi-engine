---
id: "4188"
title: "A picture of a whole map has every tile under any skin, and point_px lands on the tile it names"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4188 — A picture of a whole map has every tile under any skin

## Context

`MapPicture::paint` (`crates/ui/src/grid/picture.rs:31`) paints a whole
grid map once into a buffer "just big enough", for a cinematic to pan over
or the scene camera to show. It works out the buffer's size alone, as
tiles × tile pixels rounded up to cells (`:56-64`), and never asks the
skin how much room it needs. Two results are wrong. Found by the audit of
2026-12-22 by reading and working out the numbers; not run.

1. **The last column is missing under a skin with side cells.**
   `GlyphStyle::view_tiles` (`grid/glyph/style.rs:162`) takes
   `2 * side_cells` off the area before it fits tiles. The toy's `ONE_BIT`
   skin has one side cell and its field is 10 × 8 tiles. The buffer is 20
   cells wide, the skin fits (20 − 2) / 2 = 9 tiles from cell 1, and
   column 9 with its units is not painted, with no error. A map one tile
   wide gets a 2-cell buffer, fits 0 tiles and is blank.
2. **`point_px` is off when the skin centres its tiles.**
   `SpriteSkin::grid` (`grid/sprite.rs:156`) splits left-over pixels
   evenly. Three 24-pixel tiles down are 72 pixels in a 5-row, 80-pixel
   buffer, so the first tile starts at y = 4, while `point_px` (`:81`)
   counts from 0. With 8 × 16 cells a pan aimed at a tile is off by up to
   3 pixels across and 7 down.

The tests use only the plain glyph skin and a sprite map that is a whole
number of cells; the 1 × 1 sprite map is checked for its size alone.

Who meets it: a game that shows a map picture with a one-bit skin, or with
tiles that aren't whole cells. In this repository only the toy calls
`paint` (`toy/grid.rs:597`), never with `ONE_BIT`, and `point_px` has no
caller but its tests. The worker searches the game for `MapPicture` and
`point_px` first and writes what it finds in the notes.

No earlier ticket fixed this; `tickets/done` has none on `MapPicture`'s
size.

## Nick input

None.

## Scope

**In:**
- `paint` asks the skin: it takes `skin.grid(scene, bounds).tiles` for the
  buffer it plans, and where that is short of `scene.size` it widens the
  buffer by the missing tiles' pixels, rounded up to cells, and asks again.
  `grid` is arithmetic, so this costs nothing. After a fixed number of
  rounds (64: a skin with more side cells than that is a bug) it gives
  `None`, never a cut map. This needs no new trait method, so a game's own
  skin is covered without an override.
- `MapPicture` gains `corner: (i32, i32)`, the first tile's top-left pixel
  in the picture: `skin.grid(..).corner` from `paint`, and the grid's own
  corner, `(0, 0)`, from `painted`. `point_px` adds it. The type is
  `#[non_exhaustive]`, so the field is additive.
- The docs of `paint` (when it gives `None`), `scene` (it may have a margin
  the skin keeps) and `point_px`.

**Out (do not do):**
- Taking the skin's margin off the picture.
- A tile-layer painter or chunks of a map (parked 2360).
- `painted`'s size: its caller gives the grid and paints by hand.

## Implementation steps

1. Write the failing tests first: the toy's field with `ONE_BIT` (its foe's
   and its last column's cells), a one-tile map with `ONE_BIT`, and
   `point_px((0.0, 0.0))` of the existing 1 × 1 sprite map, which must be
   (12, 16): 24 pixels wide, 4 pixels of margin above.
2. Split `painted`'s cell count into a private helper, and let `paint` loop
   over it as above. Keep the plain glyph skin's and whole-cell sprite
   maps' buffers as they are.
3. Add `corner`, and add it in `point_px`.
4. The property test below, and the docs.

## Acceptance criteria

- [ ] The toy's field under `ONE_BIT` shows all 10 columns with their
      units, in a buffer 22 cells wide.
- [ ] A map of 1 × 1 tiles under `ONE_BIT` is painted, and a scene of no
      tiles still gives `None`.
- [ ] For every tile of a picture, `point_px` of the tile is the middle of
      `skin.grid(scene, picture bounds).rect(tile)`.
- [ ] The existing tests of `picture.rs` pass unchanged, so a picture that
      was right keeps its size and its pixels.
- [ ] The property test is the guard for the class, any skin and any size
      (`AGENTS.md` rule 14), and the completion notes' `Guard:` line names
      it.
- [ ] A `Behaviour:` line: a picture under a skin with side cells is wider,
      and `point_px` moves by the skin's margin.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and `shuyi-ui`'s clippy and tests pass locally.

## Tests required

- Unit: step 1's three cases; a made-up skin that never fits its scene
  gives `None`.
- Property: `GLYPH`, `ONE_BIT`, a glyph style with 0 to 3 side cells, and
  the sprite skin at zooms 1 to 3 with tiles of 8 to 40 pixels a side, over
  maps of 1 to 20 tiles each way: every tile of the scene has a rectangle
  inside the picture, and `point_px` is its middle.

## Completion notes

*(Filled in by the session that completes the ticket.)*
