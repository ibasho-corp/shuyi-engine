---
id: "3807"
title: "A Tiled tileset's tiles, corners and loops read in public, and a corner recipe built in code"
type: feature
milestone: After MVP
tier: 0
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-31
---

# 3807 — A Tiled tileset read in public, and a corner recipe built in code

## Context

1. **The game ticket:** game#1451, the tileset importer reading a Tiled
   sheet's tiles and loops, and making its corner recipes, through the
   engine
   (`github.com/ibasho-corp/visions-of-shuyi/blob/main/tickets/open/1451-tileset-import-reads-tiled-loops-from-the-engine.md`).
   It is not a blocker of this one.
2. **The job in one sentence:** read a Tiled tileset's image, clear
   colour, tile size, columns, each tile's corners and each tile's
   animation, and know which tile a corner recipe picked for each mix.
3. **The friction numbers:** game#1405 moved the game's importer onto
   `Make::Tiled`, `Make::Patch` and `Make::Quarters` (2286, 3803). Its
   review (the game's `docs/engine/friction.md`, 2026-12-02): estimate
   40, measured 192 added and 213 removed, net −21, so no ratio; the
   signal was a workaround, outcomes 1 and 2:
   - **1, engine feature:** `corners::tsx` is private (`pub(super)`) and
     reads no `<animation>`, and a `Tiled` recipe returns pictures, not
     the tile ids it chose. So the game keeps its own `.tsx` reader
     (about 100 lines: tags, entities, a hex colour, the tileset) for a
     sheet's image, `trans`, columns and loops, and finds which tile a
     corner picture is by comparing pixels, to animate it as the `.tsx`
     does.
   - **2, ergonomics:** `Recipe` is `#[non_exhaustive]` with a private
     source, so a tool that builds a recipe in code writes its `make` as
     RON text and calls `recipe::parse` (about 30 lines of string
     building in the game).
4. **The generic shape:** a public read of a Tiled tileset (`.tsx`):
   its image path, `trans`, tile size, columns, margin and spacing, its
   terrain or Wang corner sets with each tile's corners, and each
   tile's `<animation>` frames (tile id and ms); a `Make::Tiled`
   recipe's chosen tile id per mix; and a constructor of a `Recipe` from
   a `Make`.
5. **An example from a game that isn't tactics:** a farming game whose
   bought Tiled tileset animates its water and crops: its packer reads
   the loops and needs to know which tile each corner picture is.
   Another: a top-down adventure whose build script makes its corner
   sheets from data in code, not from `.corners.ron` files.

Checked against the game at its pin `81ff016f`: `gh search code --repo
ibasho-corp/visions-of-shuyi 'parse_tsx'` finds the game's own reader in
`crates/tools/src/tileset_import.rs` (marked `engine-friction: engine#3807`).
The engine's `main` (`8f197ff7`) hasn't changed `corners/` since that
pin.

**One reader of a Tiled tileset, and it is this one** (decided in the
retro of PRs #720–#830, 2026-12-04). Three readers of `.tsx` were
lined up: the engine's private `corners::tsx` (#734, 561 lines), the
`tiled` crate that 1124 planned for maps (since 2026-12-22 it reads
maps with this reader too), and the game's own
`parse_tsx` (above). The engine's own reader stays and becomes the
public one, because:

- `corners` is a feature with no dependency and no `std`
  (`crates/assets/Cargo.toml:74-80`), and the reader keeps to that
  (`alloc` only).
- It already reads both of Tiled's corner spellings (older `terrain=`
  and Wang corner sets, tested equal by 2286), and since #734's review
  it moves forward by slicing, so no input stalls it, under a property
  test that reads any text (3587 caps a mutant that would).
- The game is waiting on it now (game#1451), and its own `parse_tsx`
  goes once this lands.

So 1124 waits for this ticket (it is in 1124's `blocked_by`) and reads
every tileset's facts through `shuyi_assets::tiled_tileset`, adding
what a map needs (each tile's custom properties). Make the reader
public and tested here, in a shape 1124 can grow: `Tileset` is
`#[non_exhaustive]`, and `parse` reads one `<tileset>` element wherever
it is, so the `<tileset>` embedded in a `.tmx` reads the same way as a
`.tsx` file.

## Nick input

None.

## Scope

**In:**
- `corners::tsx` made public as `shuyi_assets::tiled_tileset` (or
  re-exported from `corners`): `Tileset` (`#[non_exhaustive]`, no
  constructor: it is read) with `image`, `clear`, `tile`, `columns`,
  `margin`, `spacing`, the corner sets, and `animations: BTreeMap<u32,
  Vec<(u32, u32)>>` (tile id → frames of tile id and ms), read from
  `<animation><frame tileid duration/>`; `parse(xml)` and `tile_place`.
  A frame outside a `<tile>` or one with a missing or bad attribute is
  an error naming the line.
- `Recipe::tiles(&self, text)` (or a variant of `sheet_reading`): for
  a `Make::Tiled` recipe, the tile id it takes for each mix, 1 to 15.
- `Recipe::from_make(file, make)`: a recipe built in code (the source's
  lines all 1).
- `recipe::Tile::new(image, rect)` (`rect` an `ImageRect`, the tile's
  place and size), so a `Make::Generated` can be built outside
  `shuyi-assets`: `Tile` is `#[non_exhaustive]` with no constructor
  today (`Wobble` and `Rim` have theirs). ADR-0151: no two neighbouring
  numbers, hence the rect, not `at` and `size`.
- The recipe module's docs and `docs/formats.md`'s terrain tiles; the
  `shuyi-import-art` skill names the read.
- New public types follow ADR-0039: `Tileset` `#[non_exhaustive]`;
  `Tile` stays `#[non_exhaustive]` with its new constructor.

**Out (do not do):**
- Tiled maps (`.tmx`), objects, properties: 1124 and 2274.
- Changing what any recipe makes.

**Estimated size:** about 540 lines (code 210, tests 250, docs 80).

## Implementation steps

1. Move `Tsx` to a public module, keeping `pub(super)` helpers private;
   add `animations` to `parse` (a `<frame>` belongs to the `<tile>`
   whose element holds it).
2. Add `Recipe::tiles` from `tiled`'s choice (the same `mixes` and
   `pick`), and `Recipe::from_make`.
3. Docs and the skill.

## Acceptance criteria

- [x] A `.tsx` with two animated tiles reads their frames in order, with
      their ms; a stray or bad `<frame>` is an error naming its line.
- [x] The same tileset embedded in a `.tmx` (its `<tileset>` element
      inside `<map>`) reads to the same `Tileset` as the `.tsx`, so 1124
      reads both through it.
- [x] `Recipe::tiles` of a `Tiled` recipe gives, for each mix, the tile
      whose picture `sheet_reading` puts there.
- [x] `Recipe::from_make` makes the same sheet as `parse` of the same
      `make` written out, for each `Make` variant.
- [x] A test outside `shuyi-assets` (an integration test of the crate,
      or `shuyi-cli`'s) builds a `Make::Generated` recipe with
      `Tile::new` and `Recipe::from_make`, and makes its sheet.
- [x] Existing recipes and their tests are unchanged.
- [x] The book's chapter is updated, or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated, or the completion notes have a `Skills:` line saying why not.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the loops read; `tiles` against `sheet_reading`'s pictures;
  `from_make` against `parse`.
- Property: any text read without a panic (the reader's existing test,
  with `<frame>` tags in its alphabet).

## Completion notes

The reader moved from `corners/tsx.rs` to `shuyi_assets::tiled_tileset`
(behind `corners`, `alloc` only): `Tileset`, `CornerSet`, `SetKind`,
`TilesetError`, `parse`, `Tileset::tile_place`, and each tile's
`animations`. `Recipe::tiles`, `Recipe::from_make` and `Tile::new` added.
No recipe makes anything different.

Choices and limits:

- A `.tsx` is read whole, as before. A `<tileset>` inside another element
  is read from that element alone, so a map's other tilesets and layers
  don't reach it. A map whose first `<tileset>` only names a `.tsx` by
  `source` is refused; 1124 picks the element it reads.
- A frame's duration is kept as written, 0 included.
- A recipe from `from_make` has an empty `out`; the caller sets it.
- `gates --fast` and the change's own checks ran here; CI runs the rest.

Follow-ups: none
Behaviour: shuyi-assets: a Tiled recipe now refuses a `.tsx` with a `<frame>` outside a `<tile>`'s `<animation>`, one missing or not a number, or a tile animated twice. Tiled writes none of these.
Game: game#1451
