---
id: "2286"
title: "Corner sheets from bought kits: a recipe that reads a Tiled terrain set (the 3×3 patch and the quarter-tile kit split to 3803)"
type: feature
milestone: After MVP
model: opus-5.5 / gpt-6.1-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-11-30
---

# 2286 — Corner sheets from bought kits: a Tiled terrain set

## Context

A request from the game.

1. **The game ticket:** game#1405, the tileset importer's corner sheets
   from these recipes
   (`github.com/Zafnok/visions-of-shuyi/blob/main/tickets/open/1405-corner-sheets-from-the-engines-recipes.md`).
   It is not a blocker of this one.
2. **The job in one sentence:** turn a bought tile kit into the 15
   mixes of a corner layer, whether the kit is a Tiled tileset whose
   terrain set tags each tile's corners, a 3×3 patch of drawn edges
   around a centre, or a kit of quarter tiles (the RPG Maker layout:
   each tile made of four quarter cells, picked by which corners are
   inside).
3. **The friction numbers:** the game's third engine-friction sweep
   (game#1397, 2026-11-27): the game's importer
   (`crates/tools/src/tileset_import.rs`) keeps about 355 production
   lines for these three kit shapes:
   - the Tiled reader (`tags`, `parse_tsx`, `corner_terrains`, lines
     539–680) and the pick of a terrain's 16 corner tiles
     (`Sheet::corners`, 779–803);
   - the 3×3 patch (`PATCH`, 470–491, and `patch_layer`, 1618–1660);
   - the quarter kit (`Kit::quarters`, 436–461, `quartered`, 998–1019,
     `joined`, 1067–1092, and `quarters_layer`, 1580–1616).
   With these recipes the game would keep about 50 (its mapping file's
   choice of kit per layer), so the ratio is about 7×.
4. **The generic shape:** three more ways to `Make` a corner sheet in
   `crates/assets/src/corners/recipe.rs`, beside `Generated` and
   `Rotated` (2283, done):
   - `Tiled { tsx, terrain, pick }`: a `.tsx` file of the recipe's
     folder and the name of one terrain of its terrain set. The 16
     corner combinations are found from each tile's `terrain="a,b,c,d"`
     (older Tiled) or its Wang set's corner colours (newer Tiled).
   - `Patch { picture, origin, size }`: a 3×3 block of tiles (corners,
     edges, centre) with the inner corners beside it, cut into the 15
     mixes by a fixed table.
   - `Quarters { picture, origin, layout }`: a quarter-tile kit; each
     mix is built from four half-size cells chosen by which of its
     corners are inside.
   Each one yields the same `CornerSheet` that `Generated` and `Rotated`
   do, so a tileset's layer doesn't know which kind of kit drew it.
5. **Examples from games that aren't tactics:** a farming game on a
   bought Tiled tileset of tilled soil and grass; a top-down adventure
   on an RPG Maker-style quarter-tile water and cliff kit. Both want the
   same 15 mixes from the art they bought, with no hand-cut sheet.

## Nick input

None.

## Scope

**In:**
- The three `Make` variants, their RON spelling, their checks (a
  terrain name the `.tsx` doesn't have, a corner combination no tile
  has, a patch or kit outside its picture: each an error naming the
  file and what is missing), and their docs.
- A small, dependency-free reader of the part of a `.tsx` file the
  `Tiled` recipe needs: the image, the tile size and margins, terrain
  and Wang sets, and each tile's corners. Not a general XML parser.
- Reading the picture through the recipe's folder, as `Rotated` does.
- `Make` is already an enum that grows: say in the completion notes
  whether it is `#[non_exhaustive]` (ADR-0039); add the variants without
  breaking.

**Out (do not do):**
- Tiled or LDtk maps (`.tmx`, `.ldtk`): parked 1124 and 2274. This reads
  a tileset's corner tags only, not a map.
- Tile animations in a `.tsx`: parked 2359 and 2231.
- The game's use (game#1405) and its own tileset file format.
- Edge (side) Wang sets and mixed sets: corners only, the corner layer's
  model. A side-only set is an error naming the set.

**Estimated size:** about 900 lines (code 450, tests 350, docs 100).

**Split:** written whole, the three kits came to 1,922 counted lines;
`Patch` and `Quarters` (steps 4 and 5) moved to 3803, whose code is on
the branch `kits-full-wip`.

## Implementation steps

1. **Read** `crates/assets/src/corners.rs`, `corners/recipe.rs`
   (`Make`, `Generated`, `Rotated`, how a recipe reads its folder) and
   2283 in `tickets/done/`.
2. The `.tsx` reader: tags and attributes, entities unescaped, then the
   tileset's image and grid, terrain sets (older Tiled) and Wang sets
   with corner colours (newer Tiled). Cite the Tiled docs' field names in
   comments.
3. `Make::Tiled`: the 16 corner masks to tile indices (several tiles
   with one mask: `pick` chooses, 0 by default), then the 15 mixes cut
   from the image.
4. `Make::Patch`: the fixed table from each mix to its patch cells.
5. `Make::Quarters`: each mix's four quarter cells by the corners
   inside, joined into one tile.
6. Docs on `Make` and the corners chapter of the book; a doc example per
   variant.

## Acceptance criteria

- [x] A recipe test per variant, on a small test picture drawn in the
      test: the 15 mixes match a hand-built expected sheet pixel for
      pixel. (`Tiled` here; `Patch` and `Quarters` are 3803's.)
- [x] A `.tsx` with older `terrain=` tags and one with a Wang corner set
      give the same sheet for the same picture.
- [x] A missing terrain, a missing corner combination and a kit outside
      its picture each give one error naming the file and the missing
      piece.
- [x] Existing `Generated` and `Rotated` recipes and their tests are
      unchanged.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] All gates in the `run-gates` skill pass. (Locally: `gates --fast`
      and the two crates' clippy and tests; the rest is CI's.)

## Tests required

- Unit: the `.tsx` reader on both Tiled spellings, entities and
  margins; each variant's table.
- Property: every mix a recipe makes is the tile's size; a kit of one
  flat colour gives 15 flat tiles.
- Snapshot / integration: none.

## Completion notes

**Done:** `Make::Tiled { tsx, terrain, outside, pick }` in
`shuyi_assets::corners::recipe`, behind the `corners` feature. A small
reader of a `.tsx` (`corners/tsx.rs`, private): start tags and their
attributes (single or double quotes, the five named entities and numbered
ones, comments and declarations skipped, each tag's parent and line), then
the tileset's `tilewidth`, `tileheight`, `margin`, `spacing`, `columns`
(left out, Tiled's own count), its `<image source trans>`, older Tiled's
`<terraintypes>` and `<tile terrain>`, and newer Tiled's `<wangset
type="corner">` with its `<wangcolor>`s and `<wangtile wangid>`s (the
corners are the 2nd, 4th, 6th and 8th, from the TMX docs). The image is
read from the `.tsx`'s folder; `trans` pixels come out clear. A new
`Recipe::sheet_reading(text, picture)` reads the `.tsx`'s text;
`shuyi-cli`'s `corners::make` uses it, reading a `.tsx` as UTF-8.

`Make` was `#[non_exhaustive]` already (ADR-0039), so the new variant
breaks nothing; no new public type.

**Deviations:**
- **Split** at the size rule: written whole, with `Patch` and
  `Quarters`, the PR came to 1,922 counted lines, and those two could land
  apart. They are 3803, whose code and tests are written, on the local
  branch `kits-full-wip` (pushed beside this PR); the title says so.
- **`outside`**, a field the ticket didn't list: a mix's tiles are those
  whose corners not in `terrain` are all one other terrain, or none; with
  `outside: Some("grass")`, only that one. Without it a terrain beside two
  others (grass by soil and by water) has two tiles for each mix, and
  `pick` alone can't choose them consistently.
- **`pick` past the last tile is the last**, not an error, as the game's
  `Sheet::corners` does: a variant set where some mixes have one tile and
  others several still works.
- A tile whose other corners are two terrains is no mix's. A Wang set of
  `type` `edge` or `mixed` is an error naming the set (the ticket said
  side-only; a mixed set has sides too). A Wang set as Tiled wrote it
  before 1.5 (`wangid="0x…"`) is an error asking to save it in a newer
  Tiled.
- `Recipe::sheet(picture)` is kept as it was, and refuses a `Tiled`
  recipe naming `sheet_reading`, so no caller breaks.
- The `.tsx` reader is a recipe's input, not an asset format (as the
  recipe isn't, ADR-0160), so it isn't a `Format` and isn't in the fuzz
  registry; a property test reads any text and XML-ish text without a
  panic. No ADR: no new pattern beyond the ticket's.
- The ticket is 3 days old (2026-11-27): no check against newer code was
  due.

Book: `site/content/learn/book/frame-and-skins.md`'s corner paragraph.
Skills: `skills/shuyi-import-art/SKILL.md`.
Guides: none, no new direction, module or move (a recipe kind in an
existing module).

No break. `gh search code --repo Zafnok/visions-of-shuyi 'corners::recipe'`
finds only the game's copy of the import-art skill, no code (the game pins
`4a7b556f`); `Recipe::sheet` keeps its signature and what it makes.

- CI's mutants job lost three shards' runners to mutants of the reader's
  place sums that made a loop stand still while it grew a `String` or a
  `Vec`. The reader now moves forward by cutting what it read off the
  front (`split_once`, `strip_prefix`), so no single mutant stops a
  loop; capping a shard's memory, so such a mutant anywhere fails as a
  mutant, is 3587.

Follow-ups: 3803, 3587
Game: game#1405
