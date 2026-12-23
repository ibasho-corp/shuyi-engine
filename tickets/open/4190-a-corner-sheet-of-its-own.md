---
id: "4190"
title: "A corner layer with a sheet of its own plays only that sheet's clips and counts its cells in its own picture size"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4190 — A corner layer with a sheet of its own

## Context

2282 (done) let a corner layer name an image of its own
(`CornerLayer::image`, `image: "tiles/water-corners.png"` in a
`terrain-tiles` file), so a shore made by `cargo shuyi corners` is drawn as
it was written. Two places still treat its pictures as the tileset's.
Found by the audit of 2026-12-22 by reading; not run.

1. **Moving water makes its shore flicker.** `TileMotion`
   (`crates/ui/src/grid/motion.rs:71`) maps a still picture's rectangle to
   a clip. The key has no image. `from_set` checks that the set's picture
   is the tiles' and then drops the fact. `Ground::paint_corners`
   (`grid/sprite/ground.rs:175-189`) takes the layer's own image, and still
   passes the rectangle through that map. The book's own numbers collide:
   the water tile is at (24, 0), 24 × 24, in `tiles/terrain.png`
   (`frame-and-skins.md:246`), and in the made sheet mix `m` is at column
   `m % 8`, row `m / 8`, so mix 1 is also (24, 0, 24, 24). Give the water a
   clip and mix 1's shore picture plays it, showing whatever lies at the
   clip's other rectangles on the shore's sheet. Any moving still in the
   first 8 × 2 cells of the tileset but cell (0, 0) meets some mix this
   way when the tiles are the same size, which is what a recipe makes.
   2359 (done) sent every ground picture through the motion before 2282
   gave a layer its own image, and no test has both.

2. **A sheet of tall pictures can't be named.** The doc of
   `LayerDef::Corners::image` says its cells are "`size` (or `tile_px`)
   each" (`crates/assets/src/tileset/def.rs:140-142`). `Resolving::rect_in`
   (`:484-507`) always counts cells by `tile_px`, then sets the width and
   height to `size`. With `tile_px: (16, 16)`, `size: (16, 24)` and
   `at: (0, 1)` the doc means y = 24; the code takes y = 16, half of one
   picture and half of the next. It lies inside the image, so nothing is
   reported and wrong art is drawn. Rows at y = 24, 72 can't be named.
   `docs/formats.md:705-711` and the `tileset` module's doc side with the
   code. What decides it: `corners::sheet_rect` and `sheet_layer`
   (`crates/assets/src/corners.rs:228-252`) count a sheet's cells in the
   picture's own size, up to 256 pixels a side, so the same made sheet
   works when a game builds the layer in code and not from its file.

3. **A doc that sends an agent to a field no file has.** The
   `shuyi-animate` skill (lines 83 to 87) says to write a moving look's
   `motion: (lowest: …)` "in its data file". For a tile's clips that file
   is an `AnimationSet`, which refuses unknown fields.

## Nick input

None.

## Scope

**In:**
- **A clip moves pictures of one image.** `TileMotion` keeps the tileset's
  clips as now and, beside them, clips by image:
  `with_sheet(self, image: ImageId, motion: TileMotion) -> Self` ("the
  pictures of `image` move as `motion` says"). `new`, `insert`, `from_set`
  and `picture` keep their signatures and mean the tileset's image. A
  crate-private lookup takes the image a picture is drawn from, and every
  ground picture goes through it: own tiles, corner layers, tile layers and
  placed pictures. A layer whose `image` is the tileset's own counts as the
  tileset's. `is_empty` counts the sheets.
- **Cells of a layer's own image are its pictures' size:** `size`, or
  `tile_px` when left out. In the tileset's image they stay `tile_px`,
  whose grid is the tileset's. Terrain tiles, tile layers and `props` don't
  change.
- The three docs of point 2 say the same thing; the skill's sentence says
  that a tile's clips have no such field, and shows the one `if`:
  `with_motion` only where `ctx.platform.graphics.plays(lowest)`.

**Out (do not do):**
- A tier inside `TileMotion` or a `motion` field on `AnimationSet`: the
  caller's `if` is one line.
- A binary form of the format (3836 does it).
- Several images for a terrain's own tiles.

## Implementation steps

1. Search the game for `LayerDef`, `TerrainTilesDef`, `with_motion` and
   `TileMotion` at its pin. If a file of it has a corner layer with both
   `image` and `size` and a cell other than (0, 0), don't change the count:
   correct the field's doc instead, add an optional `cell: (w, h)`, and say
   so in the notes.
2. The failing tests: the ground's and the format's (below).
3. `TileMotion::with_sheet` and the lookup by image; `Ground::moving` and
   `moving_at` take the image.
4. `Resolving::mixes` and `rect_in` take the cell size beside the picture's
   size; `layer` gives `size` for a layer with an `image`.
5. The docs, the module's example file, and the two skills.

## Acceptance criteria

- [ ] With the toy's shore in an image of its own and a clip on the
      tileset's rectangle of mix 1, the shore's sprites are the same at
      clock 0 and 200. With the shared image they move, as today.
- [ ] `with_sheet` moves the shore's own pictures and leaves the tileset's
      still.
- [ ] `tile_px: (16, 16)`, an own `image`, `size: (16, 24)` and `at: (3, 1)`
      resolve to (48, 24, 16, 24); the same layer with no `image` to
      (48, 16, 16, 24).
- [ ] A sheet made from a 16 × 24 tile gives the same 15 rectangles through
      a `terrain-tiles` file and through `corners::sheet_layer`.
- [ ] A cell outside the layer's image is still an error naming the look
      and the layer.
- [ ] A test over all four kinds of ground picture checks that each is
      looked up with the image it is drawn from: the guard for the class
      (`AGENTS.md` rule 14), named in the `Guard:` line.
- [ ] Two `Behaviour:` lines: a layer's own sheet no longer plays a clip
      `insert`ed for the tileset (use `with_sheet`), and its cells are
      counted in `size`.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated: `shuyi-animate` as above, and `shuyi-import-art` where it says how a sheet's cells are counted.
- [ ] `gates --fast` and `shuyi-assets`' and `shuyi-ui`'s clippy and tests pass locally.

## Tests required

- Unit: `grid/motion/tests.rs` (`with_sheet`, `is_empty`, a later sheet of
  the same image); `grid/sprite/ground.rs` (the two shores, all four
  kinds); `tileset/def/tests.rs` (the rectangles, the error, the made
  sheet).
- The golden row of `terrain-tiles` doesn't move: the file's own value is
  unchanged.

## Completion notes

*(Filled in by the session that completes the ticket.)*
