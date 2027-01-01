---
id: "3850"
title: "A sheet of equal cells is cut into named pictures by a sheet.ron beside it"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-31
---

# 3850 — A sheet of equal cells is cut into named pictures

## Context

1. **The request:** a request from the game Wurmvor Idle
   (https://github.com/ibasho-corp/wurmvor-idle), an icon-driven idle
   game whose art comes from bought and free 2D packs: hundreds of icons
   on sheets of equal cells, with no metadata. The request is this
   engine ticket.
2. **The job:** a game names the cells of an icon sheet once, in a small
   file beside it, and every icon is a picture by name, without cutting
   the sheet into files.
3. *(No friction review: a missing feature.)*
4. **The generic shape:** `AtlasSpec` (`crates/assets/src/atlas.rs:433`)
   reads "every image directly inside its folder", one picture per
   file. 1123 imports Aseprite and TexturePacker sheets, and 1124 Tiled
   and LDtk tile sets: each a tool's own metadata. A plain grid sheet,
   the commonest shape of a bought pack, has none, and nothing reads it.
5. **An example from another genre:** a roguelike's tile sheet of 16×16
   cells; a platformer's item icons from a free pack.

The game also has sheets that are no single grid: its kit, cards and
portraits files map names to `(x, y, w, h)` on a sheet
(`crates/game/src/skin/art.rs`), the shape of a UI kit or a hand-packed
sheet.

Amended 2026-12-22 (audit): a name in `sheet.ron` may be a rectangle as
well as a cell.

## Nick input

None.

## Open questions

- Q1 [technical] What are the fields' types? | default: `u32` pixels; a list or a map | settled by agent: Scope, *Settled by the cold read*
- Q2 [fact] How is a file matched by its full name? | default: a name rule, added if missing | settled by agent: Scope, *Settled by the cold read*
- Q3 [technical] (needs Q2) How are the pictures named? | default: `<folder>/<name>`, `#` in paths | settled by agent: Scope, *Settled by the cold read*

## Scope

**In:**
- A `sheet.ron` format of the atlas kind, following ADR-0007 (a
  `Format`, its fuzz-style test, a determinism fixture as a row in
  `shuyi_assets::golden` named `atlas: sheet.ron`, and its entry in
  the fuzz registry as `docs/formats.md`'s *Fuzzing* says, ADR-0172).
  Its fields: `image`, `cell: (w, h)`, `origin: (x, y)` (where the
  first cell starts), `gap: (x, y)` (between cells), both (0, 0) when left
  out, the names
  (by row-major list, or by name to `(col, row)` or to a rectangle
  `(x: , y: , w: , h: )` in pixels), and `skip_empty`. `cell` may be left
  out when every name is a rectangle.
- Errors, each with the file and line: a named cell or rectangle outside
  the image, a rectangle 0 wide or high, a named cell or rectangle that is
  empty (every pixel transparent), and a name used twice.
- `AtlasSpec.recursive: bool` (default `false`), so an atlas may read
  the images of nested folders. `AtlasSpec` may grow (ADR-0039).
- `PictureSetDef` values may name `sheet.ron#name`.
- `cargo shuyi import --print` lists a sheet's names.
- A worked example in the `shuyi-import-art` skill.

- **Settled by the cold read:**
  - `origin` and `gap` are pairs of `u32` pixels, so a sheet whose rows and columns are spaced apart differently reads too (the game Wurmvor Idle has read its packs with these four fields, `SheetDef` in its `crates/game/src/skin/picture.rs`); the names are a list (row-major) or a map of name to `(col, row)` or to a rectangle; `skip_empty` skips empty cells in a row-major list.
  - The format is matched by its file name `sheet.ron` (a name rule beside the extension rules); if the registry has no name rule yet, add one, as ADR-0007's `Format` allows a format to say what it reads.
  - A sheet's pictures are named `<sheet folder>/<name>` beside the loose images; `#` splits a file from a name in `sheet.ron#name`.

**Out (do not do):**
- Aseprite and TexturePacker sheets (1123); Tiled and LDtk (1124).
- Trimming or rotating cells.

**Estimated size:** about 1,100 lines (code 450, tests 450, docs 200).

**Split:** past 1,000 lines, split off `AtlasSpec.recursive` and the
`import --print` line into a new ticket.

## Implementation steps

1. Read `crates/assets/src/atlas.rs`, `crates/assets/src/picture_set.rs`,
   ADR-0007 and `docs/formats.md`.
2. Write the `sheet.ron` format and its errors.
3. Add its golden row and fuzz entry.
4. Add `recursive`, the `PictureSetDef` names and `import --print`.
5. Write the skill's worked example and a line in the book's art
   chapter.

## Acceptance criteria

- [x] A fixture sheet of 8×4 cells with a `sheet.ron` gives 32 pictures by name, equal pixel for pixel to cutting it by hand.
- [x] A named cell outside the image, an empty named cell and a duplicate name are each an error naming the file and line.
- [x] One fixture sheet with a grid part and free rectangles gives each picture by name; a `sheet.ron` of rectangles only reads with no `cell`.
- [x] A rectangle off the image or 0 wide is an error naming the file and line.
- [x] With `skip_empty`, empty cells in a row-major list are skipped, not named.
- [x] `PictureSetDef` resolves `sheet.ron#name`.
- [x] The golden row `atlas: sheet.ron` is equal on wasm32 (CI's `determinism` job).
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: each error; `origin` and `gap` arithmetic, unequal in x and y.
- Property: any in-bounds grid gives `cols × rows` cells, each inside
  the image.
- Fuzz-style: the format's decode on arbitrary bytes (ADR-0007).
- Golden: the fixture's `state_hash`.

## Completion notes

`sheet.ron` is read by `shuyi_assets::atlas::SheetRon`, an atlas format found by its
file name (`Format::file_names`, new, beside the extension rules). Its id is
`sheet.ron`, so its golden row is named as this ticket says. `atlas.ron` gained
`recursive` and packs a folder's sheets beside its loose images. A picture set
value `file#name` resolves to the sheet's image and `NamedPicture::rect`, new.
`import` reads an atlas and lists its names.

Choices and deviations:

- A sheet of cells alone must come out even: each side is whole cells and gaps,
  with nothing left over, or one more gap or the origin's margin. A map with any
  rectangle is free of this.
- A sheet read alone keeps one pixel clear round each picture, on the smallest
  power-of-two page that holds them.
- A name has no `#` or `/`.
- `recursive` and the `import --print` line stayed in this ticket: written and
  tested before the split point was measured.
- The book's chapter is `assets-and-formats.md`, where art is told. No guide
  changed: no direction, module or move.

Game: searched the game's code for `sheet.ron`, `NamedPicture` and `AtlasSpec`.
It names `NamedPicture` through an alias and builds none as a literal.

Follow-ups: none

Behaviour: shuyi-assets: `atlas.ron` cuts a `sheet.ron` in its folder instead of ignoring it
Behaviour: shuyi-assets: `Formats::standard()` has a second atlas format, `sheet.ron`
Behaviour: shuyi-cli: `import` reads `atlas.ron` and `sheet.ron` as the atlas kind
