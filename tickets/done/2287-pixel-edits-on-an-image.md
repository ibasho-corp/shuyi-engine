---
id: "2287"
title: "Pixel edits on an Image: crop, a grid cell, blit and alpha over, flip, key out a colour, recolour, tint by brightness, HSV and halve"
type: feature
milestone: After MVP
tier: 0
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-30
---

# 2287 — Pixel edits on an Image

## Context

A request from the game.

1. **The game ticket:** game#1406, the art importers on these edits
   (`github.com/ibasho-corp/visions-of-shuyi/blob/main/tickets/open/1406-importers-on-the-engines-image-edits.md`).
   It is not a blocker of this one.
2. **The job in one sentence:** cut, copy, mirror and recolour the
   pixels of a bought picture while importing it, without writing the
   pixel loops again in every importer.
3. **The friction numbers:** the game's third engine-friction sweep
   (game#1397, 2026-11-27). `shuyi_assets::image::Image` has only
   `filled`, `pixel` and `info`, so each of the game's five importers
   rolls its own buffer and loops, about 200 production lines in all:
   - `crates/tools/src/portrait_import.rs`: a `Picture {width, height,
     rgba}` that repeats `Image` (124–149), its `crop`, and
     `split_sheet` cutting grid cells (171–199);
   - `title_art.rs`: `type Picture = (u32, u32, Vec<u8>)` (line 102);
   - `tileset_import.rs`: `Sheet::tile` (a grid cell with a key colour),
     `mirrored`, `paired` (alpha over), `tint` and `brightness`,
     `recolour` by colour pairs, `halved`, and three hand blits;
   - `battler_import.rs`: `key_out` (375–386), `to_hsv`/`to_rgb`
     (388–428) and a hue-range `recolour` (430–451);
   - `map_sprite_import.rs`: grid cells, mirror and re-layout
     (303–343).
   With these edits the game keeps about 30 lines of calls: about 7×.
   The engine has private copies of the same edits too: `Page::blit`
   (`atlas.rs`), the copy loop in `corners::rotated` (`corners.rs`),
   `copy` and an exact integer alpha over, `over`
   (`corners/recipe.rs`), a whole-picture `copy` in shuyi-cli
   (`frame_png/sheet.rs`), and a `crop` in each of the corners' two test
   files.
4. **The generic shape:** methods on `Image` (or a small `image::edit`
   module over it), each pure, each returning a new `Image` or editing
   in place:
   - `crop(rect) -> Image`, `cell(col, row, size) -> Image` (a grid
     cell, with an optional margin and spacing);
   - `blit(&src, x, y)` (copy the whole of `src`), `blit_part(&src, rect,
     x, y)` (copy a rectangle of it) and `over(&src, x, y)` (alpha over);
   - `flip_x()`, `flip_y()`;
   - `key_out(rgb)` (one colour becomes transparent);
   - `map_colours(&[(from, to)])`, and a `map_pixels(f)` for the rest;
   - `tint_by_brightness(rgb)` (a grey picture tinted, keeping its
     light and dark);
   - `to_hsv`/`from_hsv` for one pixel, and a hue-range recolour on top;
   - `halve()` (every 2×2 block to one pixel, the alpha-weighted mean).
5. **Examples from games that aren't tactics:** a platformer importing
   a bought character sheet (cut its frames, key out the magenta
   background, mirror the left-facing walk); a farming game recolouring
   one crop's sprite into three seasons.

Amended 2026-12-22 (audit): the corner recipes' and the frame sheet's
private copies move onto these edits too, and `over` keeps the recipes'
arithmetic.

## Nick input

None.

## Scope

**In:**
- The edits above, in the assets crate (no new dependency), with docs
  and doc examples.
- `Image::over` is `corners/recipe.rs`'s `over`, moved and given an
  offset. Its arithmetic stays: the alpha is `a + b(255 − a) / 255`, each
  channel rounded to nearest once. The checked-in corner sheets depend
  on it.
- `crop` takes an `ImageRect` and checks it with `ImageInfo::holds`.
  `cell` is a `crop`; `ImageRect::cell` has an origin but no spacing, so
  `cell` works out its own rectangle when a spacing is given.
- **The engine's private copies go:** `Page::blit`, `rotated`'s copy loop,
  `recipe.rs`'s `copy`, the copying half of `Recipe::cut`, and
  `frame_png/sheet.rs`'s `copy` call `blit` or `blit_part`, and the two test
  `crop`s call `Image::crop`. `quarters` copies each quarter straight from
  the picture. `cut`'s check and its message, with the recipe's file and
  line, stay: `copy` reads a pixel outside its source as clear while
  `blit` clips, so each caller still checks its rectangle first.
  By count this removes about 55 lines.
- Kept as they are: `corners::put` (`generate` sets single pixels with it),
  `corners::turn` (one user), and `sheet.rs`'s `index` (`draw_text` uses
  it).
- New methods on an existing public type are additive (ADR-0039).

**Out (do not do):**
- a colour picker (3269). **Either order with 3269:** if 3269 is done,
  move its integer HSV conversion here and have the picker call it; if
  not, nothing to do (3269 uses this ticket's conversion).
- Edits at run time on the screen (rotation, tint and blend modes of
  sprites): 2335 and 2337. These are offline edits of a picture's bytes.
  So `crates/ui/src/frame/raster.rs`'s private `texel` and `blend`, which
  draw at run time, stay.
- Resizing by any factor but a half, and filtering. Colour quantising and fitting to a palette are 3801's (`palette::fit`). **Either order with 3801:** if 3801 is done, `map_colours` stays as written here and 3801's fitting calls `Image::map_pixels`; if not, nothing to do here (3801 calls `map_pixels` once this lands, or walks `rgba` itself).
- The game's use (game#1406).

## Implementation steps

1. **Read** `crates/assets/src/image.rs`, `atlas.rs` (`Page::blit`),
   `corners.rs`, `corners/recipe.rs` and shuyi-cli's
   `frame_png/sheet.rs`.
2. Write each edit with a test, starting with `crop`/`cell`/`blit`,
   which the others build on. Move `over` rather than writing a second.
3. Move the engine's private copies onto them.
4. Docs: one module doc listing the edits, as a recipe ("cut a sheet's
   frames, key out its background").

## Acceptance criteria

- [x] Each edit has a unit test on a small picture built in the test,
      checked pixel for pixel.
- [x] `crop` or `cell` outside the picture is an error (or `None`), not
      a panic; `blit`/`over` past the edge clip.
- [x] `halve` of a 2×2 block with one transparent pixel weights the
      mean by alpha.
- [x] The atlas, corner and frame-sheet tests pass with no golden or
      checked-in picture changed.
- [x] No other whole-picture or rectangle copy of an `Image`, and no
      other alpha over, is left in `crates/assets/src` or
      `frame_png/sheet.rs`.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: each edit.
- Property: `flip_x` twice is the picture; `crop` of the whole picture
  is the picture; `key_out` of a colour not in it changes nothing.
- Snapshot / integration: none.

## Completion notes

The edits are methods on `Image` in `shuyi_assets::image::edit`, with `CellGrid`
(a sheet's cell size, margin and spacing) and `Hsv`, `to_hsv`, `from_hsv`. The
engine's private copies call them.

Deviations (the signatures the ticket sketched):
- The names are spelled `map_colors` and `recolor_hues`: the API's text is US
  English (ADR-0170).
- `crop` and `cell` return `Option<Image>`; places are `(x, y)` tuples.
- `cell` takes `(column, row)` and `impl Into<CellGrid>`, so a plain size works and
  no call takes two neighbouring numbers (ADR-0151).
- The hue-range recolour is `recolor_hues((from, to), f)`, `f` changing each
  `Hsv` in the range. A hue is in hundredths of a degree, so every colour goes to
  HSV and back unchanged.
- `map_colors`, `tint_by_brightness` and `recolor_hues` leave clear pixels as
  they are, as the game's importers do. `halve` rounds an odd side up.
- `Recipe::inside` holds `cut`'s check, for `quarters`, which copies straight from
  the picture. The Tiled recipe's clear colour is now `key_out`.

Book: none, the edits are for a tool of a game's own, which no chapter follows, and the assets chapter is at its word cap; the `image::edit` docs list them with examples.
Skills: none, no schema, template, format or problem code changes.
No break and no behaviour change: every item is new. The corner, atlas and frame-sheet pictures are unchanged.
Game: game#1406 moves the pin and its importers onto these.
Follow-ups: none
