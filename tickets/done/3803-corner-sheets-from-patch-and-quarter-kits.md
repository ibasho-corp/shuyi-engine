---
id: "3803"
title: "Corner sheets from bought kits, continued: recipes that cut a 3×3 patch and a quarter-tile kit"
type: feature
milestone: After MVP
model: opus-5.5 / gpt-6.1-sol
effort: high
status: done
blocked_by: ["2286"]
nick_input: none
completed: 2026-11-30
---

# 3803 — Corner sheets from a patch and a quarter-tile kit

## Context

Split from 2286 at its size valve. 2286 made a corner sheet from a Tiled
tileset (`Make::Tiled`, the `.tsx` reader). It was written with this
ticket's two kits too, and came to 1,922 counted lines; these two could
land apart, so they are here. A request from the game.

1. **The game ticket:** game#1405, the tileset importer's corner sheets
   from these recipes
   (`github.com/ibasho-corp/visions-of-shuyi/blob/main/tickets/open/1405-corner-sheets-from-the-engines-recipes.md`).
   It is not a blocker of this one.
2. **The job in one sentence:** turn a bought kit drawn as a 3×3 patch of
   edges round a centre, or as quarter tiles joined the RPG Maker way,
   into the 15 mixes of a corner layer.
3. **The friction numbers:** the game's third engine-friction sweep
   (game#1397, 2026-11-27) counts about 355 lines in the game's importer
   (`crates/tools/src/tileset_import.rs`) for the three kits of 2286; of
   them, the patch (`PATCH` and `patch_layer`, about 65) and the quarter
   kit (`Kit::quarters`, `quartered`, `joined`, `quarters_layer`, about
   110) are this ticket's.
4. **The generic shape:** two more ways to `Make` a corner sheet in
   `crates/assets/src/corners/recipe.rs`, beside `Generated`, `Rotated`
   (2283) and `Tiled` (2286), each yielding the same sheet:
   - `Patch { image, origin, size, inside }`: a 3×3 block of tiles (the
     blob's outside corners, edges and middle) from `origin`, and its four
     inside corners: left out, a hole of 2×2 tiles beside it (columns 3
     and 4 of rows 0 and 1), or their four top-lefts given (the game's
     kits have them in a 3×3 block of their own, elsewhere). Two across
     (`#..#`, `.##.`) are two outside corners, one drawn over the other.
   - `Quarters { image, origin, size, layout }`: each mix joined from four
     half-size cells chosen by the corners inside. `layout: RpgMaker` is
     the RPG Maker autotile of 2×3 tiles; `layout: Cells(outer, across,
     down, inside, middle)` names, by quarter, the tile each kind of
     quarter is from (the game's kit, `kit: (outer, across, down,
     inside)`, is one).
5. **Examples from games that aren't tactics:** a top-down adventure on
   an RPG Maker-style quarter-tile water and cliff kit; a farming game
   whose bought cliffs are a 3×3 patch.

## Nick input

None.

## Scope

**In:**
- The two `Make` variants and `recipe::Layout` (`#[non_exhaustive]`,
  ADR-0039; no constructor, read from RON as `Tile` is), their RON
  spelling, their checks (a patch, inside corner or kit cell outside its
  picture, with the recipe's line; a quarter kit's odd side), and their
  docs (the recipe module's, one example each).
- The code is written: branch `kits-full-wip` (commit "WIP: 2286 with
  all three kits") holds it and its tests, on top of 2286's tree. Take
  `Patch`, `Quarters`, `Layout`, `PATCH`, `INSIDE`, `over`, `four`,
  `four_or_none`, `Recipe::patch` and `Recipe::quarters` from there, and
  their tests in `corners/kit_tests.rs`.

**Out (do not do):**
- A cliff's face below a quarter kit, its shadow, and terrains it skips
  (the game's `face`, `Shadow`, `skip`): the game's.
- Tiled recipes: 2286.

**Estimated size:** about 750 lines (code 300, tests 400, docs 50).

## Implementation steps

1. Read `crates/assets/src/corners/recipe.rs` (2286's `Tiled`,
   `sheet_of`, `copy`, `cut`) and the `kits-full-wip` branch's diff
   against it.
2. `Make::Patch`: the table from each mix to its patch cell; two across
   as one outside corner over another (`over`, source-over in integers).
3. `Make::Quarters`: a picture's quarter `p` is quarter `p ^ 3` of a
   cell, chosen by the tile `p` and its neighbours toward the point
   (across `p ^ 1`, up or down `p ^ 2`, diagonal `p ^ 3`). RPG Maker's
   quarters, in quarters of its 4×6 block, for a tile quarter `q` (`qx =
   q & 1`, `qy = q >> 1`): outside corner `(3qx, 2 + 3qy)`, edge across
   `(2 − qx, 2 + 3qy)`, edge down `(3qx, 4 − qy)`, inside corner `(2 +
   qx, qy)`, middle `(2 − qx, 4 − qy)`.
4. Docs: the recipe module's examples, the book's corner paragraph
   (`site/content/learn/book/frame-and-skins.md`), `docs/formats.md`'s
   terrain tiles, the `shuyi-import-art` skill.

## Acceptance criteria

- [x] A recipe test per variant, on a small test picture drawn in the
      test: the 15 mixes match a hand-built expected sheet pixel for
      pixel (the RPG Maker one from the formula in step 3, not the
      table).
- [x] A `Cells` layout of RPG Maker's cells gives the same sheet as
      `RpgMaker`.
- [x] A patch, an inside corner or a kit cell outside its picture each
      give one error naming the recipe's file and line and the picture.
- [x] Existing recipes and their tests are unchanged.
- [x] The book's chapter is updated, or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated, or the completion notes have a `Skills:` line saying why not.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: each variant's table; the blend of one picture over another.
- Property: every mix is the tile's size; a flat kit gives flat tiles
  (a quarter kit's out quarters clear).

## Completion notes

`recipe::Make` has two more variants, `Patch { image, origin, size,
inside }` and `Quarters { image, origin, size, layout }`, and
`recipe::Layout` (`RpgMaker`, `Cells { outer, across, down, inside,
middle }`) says where a quarter kit's quarters are. Both are read from
RON as the other recipes are, and make the same sheet. The code is
`kits-full-wip`'s ("WIP: 2286 with all three kits"), taken as it was:
`PATCH`, `INSIDE`, `over`, `four`, `four_or_none`, `Recipe::patch`
and `Recipe::quarters`. The rest of that branch's diff against `main`
is 2286's earlier text (review fixes 2286 made later), so none of it
was taken.

- Tests (`corners/kit_tests.rs`): a patch's 15 mixes against a sheet
  built by hand from its tiles, with `inside` left out and given; the
  blend of one pixel over another (opaque, clear, half over opaque,
  half over half), read through a patch's two across; an RPG Maker
  autotile against a sheet built from step 3's formula
  (`rpg_maker`), not from `Layout::cells`'s table; a `Cells` layout of
  RPG Maker's cells giving the same sheet; a patch, an inside corner and
  a kit's cell outside the picture, an empty tile, an odd quarter kit,
  and `inside` or a cell list not of 4 places. A property test makes a
  patch's sheet (any side, odd too) and a quarter kit's (even sides) from
  a flat kit: every picture is the tile's size and flat, a quarter
  kit's out quarters clear.
- Docs: the recipe module's two examples (the doc test that parses every
  example now counts 5), `corners`'s module docs, `docs/formats.md`'s
  terrain tiles, the book's corner paragraph
  (`site/content/learn/book/frame-and-skins.md`), the
  `shuyi-import-art` skill and the `corners` feature's comment.
- Deviation: the WIP's one property test over all three kits used square
  even tiles. 2286's Tiled property test, since made any `w × h`, stays
  as it is (criterion "existing recipes and their tests are
  unchanged"), and the patch and quarter kit have a property test of
  their own, with sides apart and a patch's odd.

Book: `frame-and-skins.md`'s corner paragraph has both recipes.
Skills: `shuyi-import-art` names both recipes.
Behaviour: none; two new `Make` variants (it is `#[non_exhaustive]`)
and a new `Layout` type, no break. `gh search code --repo
ibasho-corp/visions-of-shuyi 'recipe::Make'` finds no match on it.
Game: game#1405 adopts the two recipes and drops its importer's patch
and quarter kit.
Follow-ups: none
