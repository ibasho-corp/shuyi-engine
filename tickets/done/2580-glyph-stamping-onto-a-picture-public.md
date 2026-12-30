---
id: "2580"
title: "Glyph stamping onto a picture, public: glyph_tiles::stamp_glyphs with a rule for clear pixels"
type: feature
milestone: After MVP
tier: 0
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: done
blocked_by: ["2391"]
nick_input: none
completed: 2026-12-30
---

# 2580 — Glyph stamping onto a picture, public

## Context

A request from the game.

1. **The game ticket:** game#1226, which deletes the game's own stamper
   once this lands
   ([`1226-the-test-tileset-stamps-glyphs-with-the-engine.md`](https://github.com/ibasho-corp/visions-of-shuyi/blob/main/tickets/open/1226-the-test-tileset-stamps-glyphs-with-the-engine.md)).
   It is not a blocker of this one.
2. **The job in one sentence:** stamp a few font glyphs, blended by their
   coverage, at any place on a picture a tool is drawing.
3. **The friction numbers:** no friction review: found by the
   game/engine boundary audit of 2026-11-03. `glyph-tiles` was made "as
   the game's `test-tileset` does" (`crates/cli/src/glyph_tiles.rs`'s
   module doc), and the game still has its own copy (its
   `crates/xtask/src/test_tileset.rs:112-196`, about 60 production lines:
   `Canvas`, `stamp`, `stamp_at`, the same rounded integer `blend`),
   used by three of its tools. It can't call ours: `Tileset::set` and
   `stamp` are private, and 2391 keeps them private as functions over
   `Image`.
4. **The generic shape:** `pub fn stamp_glyphs(image: &mut Image, at:
   (u32, u32), glyphs: &[char], color: [u8; 3], atlas: &FontAtlasDef,
   atlas_image: &Image, clear: Clear) -> Result<(), String>`, glyphs side
   by side from `at`, each pixel blended by the atlas's alpha;
   `pub fn centered(origin, side, count, atlas) -> (u32, u32)`, where
   `render` puts them in a tile; and `Image::set_pixel`. `Clear` says
   what a clear pixel under a glyph becomes:
   - `Clear::Cover`: the glyph's color at its coverage (what `render`
     does today, so a piece drawn over the ground has soft edges);
   - `Clear::Keep`: it stays clear, only its color channels blend (the
     game's rule; its committed pictures depend on it).
5. **An example from a game that isn't tactics:** a card game's tool
   draws placeholder card faces, a rank glyph at two corners and a big
   suit glyph in the middle, before the art is bought.

## Nick input

None.

## Scope

**In:**
- In `crates/cli/src/glyph_tiles.rs`: `stamp_glyphs`, `centered` and
  `pub enum Clear { Cover, Keep }` (`#[non_exhaustive]`, ADR-0039: a
  rule may be added). It checks every glyph is in the atlas before
  drawing any, and fails with `the font has no '<glyph>'`.
- `render` calls them (`Clear::Cover`), so its pictures are unchanged;
  its error keeps its `tile {index}: ` prefix.
- `shuyi_assets::image::Image::set_pixel(&mut self, x, y, rgba: [u8; 4])`
  beside 2391's `pixel`: outside the picture it does nothing. No floats;
  it builds without `std`.
- Additive, no API break. The game's PR that moves the pin follows this
  one (game#1226).

- **Either order with 3494** (Does the art read? cargo shuyi art-sheet lays every picture at its shown size, on each palette background and baked one-bit for each target, in one PNG an agent looks at, and reports pictures that vanish, merge or crowd; written 2026-11-28 from the analysis of other engines): 3494 builds beside this ticket and its scope says what it takes from here. If 3494 is done, build on what it added where the two touch the same code, and don't make a second copy of it; if not, nothing to do (3494 does its part when it lands).

**Out (do not do):**
- Changing the blend, the centring or `render`'s pictures: every
  existing `glyph_tiles` test and Hello, Grid's tileset stay byte for
  byte.
- Filling a rectangle or drawing shapes; `stamp_glyphs` draws glyphs
  only.
- Moving any of it out of `shuyi-cli`.

## Implementation steps

1. Read `glyph_tiles.rs` and its tests as 2391 left them, and the game's
   `Canvas::stamp_at` (`crates/xtask/src/test_tileset.rs` at its
   `main`).
2. `Image::set_pixel` in `crates/assets/src/image.rs`, with tests.
3. In `glyph_tiles.rs`, lift the glyph loop out of `render` into
   `stamp_glyphs`; the private `stamp` takes the `Clear`; add `centered`
   from `render`'s `left`/`top` sums. Tests first for `Clear::Keep`.
4. **Measure:** about 40 production lines and 60 test lines.

## Acceptance criteria

- [x] Every `glyph_tiles` test passes unchanged.
- [x] On a clear pixel, `Clear::Cover` gives `[r, g, b, cover]` and
      `Clear::Keep` gives the blended color with alpha 0; on an opaque
      pixel the two give the same bytes.
- [x] A glyph the atlas lacks fails and leaves the picture as it was.
- [x] `Image::set_pixel` outside the picture changes nothing.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`glyph_tiles/tests.rs`): both `Clear` rules on clear and opaque
  pixels; glyphs past the picture's edge clipped; `centered` equals the
  tile placement `render` uses.
- Unit (`shuyi-assets`): `set_pixel` inside, on the last pixel, past
  each side.

## Completion notes

`shuyi_cli::glyph_tiles` has `stamp_glyphs`, `centered` and `Clear`
(`Cover`, `Keep`), `render` calls them with `Clear::Cover`, and
`shuyi_assets::image::Image` has `set_pixel`. The
`shuyi-import-art` skill says how a tool of a game's own stamps glyphs.

Deviations:

- The planned British spelling of `centered` is written the US way, as
  `cargo xtask api-text` asks of a public name.
- The private `stamp` keeps its arguments, so that every existing test
  passes unchanged; a private `stamp_as` beside it takes the `Clear`.
- The game's stamper moved from its `crates/xtask/src/test_tileset.rs` to
  its `crates/tools/src/test_tileset.rs`. Its `stamp_at` was read there:
  color channels blend and alpha is kept, which is `Clear::Keep`. It skips
  a glyph the font lacks, where `stamp_glyphs` fails.

Follow-ups: 3887 (text on store art, which 3493 had promised to follow
this ticket).

Game: game#1226

Book: none, the book says nothing of `glyph-tiles` or of drawing on a
picture from a tool.

No break. No behaviour change: `render`'s pictures and errors are as they
were.

Coordinated: 2152, 2247, 2314, 2329, 2436, 2437, 3393, 4174 and 4630 told
before the first edit; 2247 owns `crates/assets/src/image.rs` (agreed),
and this ticket's hunks there are disjoint from its. 2323, 3811 and 3848
had no live worker and were told nothing.
