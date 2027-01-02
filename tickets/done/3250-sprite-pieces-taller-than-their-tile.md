---
id: "3250"
title: "A sprite piece painter in the grid kit: pictures taller than their tile, standing on its foot, drawn by row and never over the piece above"
type: feature
milestone: After MVP
tier: 0
model: opus-5.6 / gpt-6.2-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2027-01-01
---

# 3250 — A sprite piece painter in the grid kit

## Context

A request from the game.

1. **The game ticket:** game#1411, which moves its sprite skin's unit
   painting onto this once it lands
   (`github.com/ibasho-corp/visions-of-shuyi/blob/main/tickets/open/1411-the-sprite-skins-units-on-the-kits-piece-painter.md`).
   It is not a blocker of this one.
2. **The job in one sentence:** stand each piece's picture on its tile,
   with its feet on the tile's foot and its head over the tile above.
   Draw the top row first. Never draw it over a piece standing on that
   tile above. Let it glide between two tiles while it walks, with an
   outline in its side's colour and a fade or a flash over it.
3. **The friction numbers:** these come from the game's third
   engine-friction sweep (game#1397, `docs/engine/friction.md`).
   - **Where:** the game's `crates/ui/src/map_view/sprite/units.rs`, at
     the game's pin `230080d`.
   - **Measured:** 292 production lines (code, without docs or tests), of
     which 162 are generic: `unit_dest`, `outline_dests`, the three
     opacities, `offset_px`, `Place`, `toward`, `place` (the clip mask)
     and `paint_pictures`.
   - **Estimate:** about 140 lines for what the game would keep: the
     lookup of a piece's picture, the side colours, the effect marks and
     the HP bar.
   - **Ratio:** 2.1×, with a signal: the kit's `UnitPainter` is
     implemented, but every generic step under it is the game's own
     code.
   - **Outcome:** 1, tactics kit.
   - The game's first sweep (1153) logged "a sprite outline is four
     sprite items" as an accept row; that stays as it is, and this
     ticket keeps four items.
4. **The generic shape:** `grid::pieces` in `shuyi_ui`, a painter of
   pictures standing on grid tiles. Each piece gives:
   - its tile;
   - its offset while between two tiles (in tiles, `-1..=1` each way);
   - its picture rectangle (the image, the source rect and its size);
   - an outline colour or none;
   - a paint (as is, or dimmed);
   - a fall share and a flash share in `0..=1`.

   The painter does the geometry, the row order, the clip mask and the
   sprite items. It knows nothing of what a piece is: no side, health
   or class.
5. **Not a tactics example:** a farming game's villagers on a tile map
   are taller than a tile and walk between tiles. They need the same
   row order and the same "never over the head of the one standing
   behind". A top-down RPG's party following a leader is the same. The
   **clip** rule is tactics-shaped, because it assumes one piece to a
   tile. So the painter lives in the grid kit (ADR-0063 §5's test:
   "another grid-tactics game would want it unchanged").

The kit has today:
- `UnitPainter` (`crates/ui/src/grid/skin.rs:295`);
- the toy's `Cards` (`crates/ui/src/toy/grid.rs`): one centred 16 × 16
  card per piece, which needs none of this.

Neighbouring tickets:
- engine#2359 (done) is about frames as data (idle and walk clips,
  `UnitClips`), not painting. This ticket takes a frame already picked.
  **From 2359 (done):** `PieceLook::picture` may come from its clip at
  the scene's clock (`UnitClips::idle_frame(scene.clock_ms)`, or a
  `TileMotion` for a still picture).
- **From 3282 (done):** every sprite carries a `SortKey`
  (`crates/ui/src/frame/glyph_buffer/sort.rs`, ADR-0196), and the book
  tells a game to key what stands on the ground
  `with_sort(SortKey::UNITS).sorted_by_foot()`. A sprite given no key is
  in the `GROUND` band, under every unit. So a painter that only added
  its sprites in row order would draw all its pieces under a tree or a
  wall a game keys as the book says, one standing behind them too, and a
  test with pieces alone would still pass. The pieces are keyed.

Amended 2026-12-22 (audit): pieces are keyed in the `UNITS` band by their
feet's row, so scenery stands before and behind them.

## Nick input

None. The clip rule is the game's look (game tickets 0039 and 0436);
this ticket moves it unchanged and makes it a choice that is on by
default.

## Open questions

- Q1 [fact] Does `PieceArt` (an image, a source rect, its size) exist already? | default: yes, `shuyi_assets::image::Picture` | settled by doc: ADR-0198
- Q2 [technical] How does a caller of `place` turn the clip off, and give the strip under the feet? | default: `place` takes the `PieceOptions`, which hold `foot_px` | settled by agent: the Scope's `place` and `PieceOptions`
- Q3 [technical] What does a band of `SortKey::DEFAULT` mean? | default: no key at all, as a keyed row would put the pieces over what is added after them | settled by agent: the Scope's `PieceOptions`

## Scope

**In:**
- `PieceLook` (`#[non_exhaustive]`, built by
  `PieceLook::new(tile: Pos, picture: Picture)` with setters):
  - `offset: (f32, f32)`;
  - `outline: Option<Rgb>`;
  - `paint: Paint`;
  - `fall: f32` (`0..=1`; anything that isn't a number counts as 0);
  - `flash: Option<(Rgb, f32)>`.

  `Picture` (`shuyi_assets::image`) is the image and the source rect,
  whose size is the picture's. `PieceLook` is a new public type that may
  grow, per ADR-0039 and ADR-0151.
- `pieces::foot_dest(art_size, tile: PxRect) -> PxRect`: centred
  across, feet on `tile`'s foot, less a `foot_px` the caller gives (the
  strip a game keeps for a bar). This is the game's `unit_dest`.
- `pieces::outline_dests(dest) -> [PxRect; 4]`: one pixel up, down, left
  and right.
- `pieces::offset_px(offset, tile_px) -> (i32, i32)`: whole pixels, a
  tile at most each way, 0 for anything that isn't a number.
- `pieces::toward(tile, offset) -> Pos`: the tile a piece walks to.
- `pieces::opacities(look) -> Opacities { picture, outline, flash }`,
  with these rules, moved from the game:
  - the picture fades as the piece falls;
  - the outline is gone by half way through the fall;
  - the flash is at full strength, then fades out with the picture.
- `pieces::place(grid, pieces: &[PieceLook], index, PieceOptions) -> Option<Placed>`:
  - `Placed` is `{ tile: PxRect, row: i32, open: Vec<PxRect>, under:
    bool }`, `#[non_exhaustive]`.
  - It applies the clip mask, moved from the game unchanged: in each
    column the piece's pixels are in, plus one on each side, nothing is
    drawn above its feet's row where another piece stands on the tile
    just above.
  - The tile a walking piece is on and the tile it walks to don't count.
  - The side columns are cut with their neighbour.
- `pieces::paint(grid, pieces, buf, PieceOptions)`:
  - A piece is painted whole before the next: its four outlines, its
    picture, then its flash, as the game's painter does. All of a piece's
    sprites have one key, so that order holds (equal keys keep the order
    added): the `UNITS` band, `y` the bottom console pixel of the row its
    feet are in (`Placed::row`), and `order` 0 for a piece standing, 1 for
    one between two tiles. So the row rule, and "between two tiles come
    last in their row", come from the key.
  - Each sprite's `base` is its piece's tile, as the game sets it, so a
    menu drawn over a piece takes its head away too.
  - Each is cut to `place`'s `open` parts.
  - `PieceOptions` (`#[non_exhaustive]`, with a constructor): `clip:
    bool`, `true` unless set, turns the clip mask off for a game that
    wants heads over heads; `band: SortKey`, `SortKey::UNITS` unless set,
    and with `SortKey::DEFAULT` no key, for a game whose layer keys
    nothing; `foot_px: i32`, 0 unless set, the strip under the feet.
- **Either order with 4191:** if 4191 is done, its standing placed
  pictures are in the `UNITS` band too: a test shows a piece behind one
  and a piece in front of it; if not, key the pieces as above all the
  same, and 4191 adds that test.
- No API break: additions only. The game's PR that moves the pin follows
  this one (game#1411). It needs one change with it: a mark the game
  draws over its pieces in the same layer with no key (an HP bar, an
  effect mark) is under them now, and takes `SortKey::EFFECTS`. Say so in
  the completion notes. A snapshot of keyed pieces gains ` sort=` words.

**Out (do not do):**
- picking the frame from a facing and a walking sheet's columns:
  the game's sheets are its own layout (frames as data are engine#2359);
- HP bars, effect marks and their bounce, side colours: the game's;
- changing the frame's sort keys (3282, done: this ticket uses them);
- glyph and one-bit skins: they don't draw pictures taller than a cell.

**Estimated size:** about 700 lines (code 250, tests 350, docs 100).

## Implementation steps

1. Read the game's `crates/ui/src/map_view/sprite/units.rs` at the pin
   (`unit_dest`, `outline_dests`, `offset_px`, `toward`, `place`,
   `paint_pictures`) and its tests in the same file. They are the
   behaviour to keep, case by case.
2. Write `crates/ui/src/grid/pieces.rs` and re-export it from
   `grid.rs`.
3. Port the clip-mask cases as unit tests: a piece under another, a
   piece gliding sideways under two, the walking piece's own two tiles,
   the top row of the view, and a piece half out of the view.
4. Add a `pieces` demo to the toy grid's sprite skin
   (`crates/ui/src/toy/grid.rs`): a 16 × 24 picture on 16 × 16 tiles,
   two pieces in one column.
5. Book: a section in the grid kit chapter. Correct ADR-0196's
   *Related tickets* line, which says this painter doesn't need the key.

## Acceptance criteria

- [x] `pieces::place` gives the game's `place` results on the game's
      test cases (ported as `place_*` unit tests).
- [x] With `PieceOptions::clip` off, every piece's `open` is the whole
      view.
- [x] A piece with `fall` at NaN paints as if standing.
- [x] Pieces paint by their feet's row, and a piece between two tiles
      paints after those standing in its row, whatever order they are
      given in (a test reads the sprite items' order).
- [x] A prop keyed `SortKey::UNITS` by its foot, one row in front of a
      piece, is drawn over it, and one a row behind under it, added before
      or after the pieces.
- [x] Each piece's outlines, picture and flash stay together in the
      items, in that order.
- [x] Cells filled over a piece's tile leave none of its head showing.
- [x] The toy's sprite skin shows two tall pieces in one column, the
      lower one's head not over the upper one's feet (a frame snapshot).
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] All gates in the `run-gates` skill pass. (The fast ones and the touched crate's; the rest run in CI.)

## Tests required

- Unit: `place`, `offset_px`, `toward`, `opacities`, the paint order,
  with props among the pieces.
- Property: `place`'s `open` parts are inside the view and don't overlap.
- Snapshot / integration: the toy's frame with two tall pieces.

## Completion notes

`shuyi_ui::grid::pieces`: `PieceLook`, `PieceOptions` (both also in
`grid`, so in `shuyi::prelude::grid`), `Placed`, `Opacities`, and
`foot_dest`, `outline_dests`, `offset_px`, `toward`, `opacities`, `place`
and `paint`. Additions only.

- The toy has `Tall` (a 16 × 24 picture), `small_tiles` and `Field::tall`:
  two tall pieces in one column, with a snapshot.
- Deviation: no `PieceArt`. It would be `shuyi_assets::image::Picture`
  again (ADR-0198: one type per concept).
- Deviation: `place` takes the `PieceOptions`, as the clip is theirs, and
  they hold `foot_px` too, which `paint` needs.
- Deviation: with `band` at `SortKey::DEFAULT` the pieces carry no key.
  With a row in it, a bar added after them with no key would be under
  them. They are added in draw order either way.
- `toward` treats an infinite offset as none, as `offset_px` does; the
  original took a step.
- What a game changes as it adopts this: a mark it draws over its pieces
  in the same layer with no key (a health bar, an effect mark) is under
  them now, and takes `SortKey::EFFECTS`. A snapshot of keyed pieces gains
  ` sort=` words.
- The path's arrowhead, which the sprite skin adds with no key, is under
  a keyed piece where they meet (a head reaching over the arrowhead's
  tile). 4191 owns the arrowhead's key, and now covers this case.
- 4191 isn't done: it adds the test of a piece behind and in front of a
  standing placed picture. Here the test uses a prop keyed by its foot.
- The original was read on its repository's default branch: 230080d is its
  engine pin, not a commit there.
- No guide changed: this adds no direction, module or move.

Follow-ups: 4191
Game: game#1411
Coordinated: no peers told (the conductor's instruction)
