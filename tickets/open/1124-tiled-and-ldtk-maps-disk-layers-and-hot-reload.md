---
id: "1124"
title: "Tiled maps, read by the engine's own tag reader, as a format that reloads with the rest"
type: feature
milestone: "Engine: real time"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["2231", "3807"]
nick_input: none
completed:
---

# 1124 — Tiled maps

> **For 0.3.0** (Nick, 2026-12-31, `docs/decisions.md`, D-2026-12-31.4): turned sprites and Aseprite's and Tiled's files are in this release, after the new renderer and the phones.

> **Unparked** (Nick, 2026-11-28, `docs/decisions.md`, *parity with the other engines is tier 2*): real-time core moves to tier 2, the work that brings Shuyi to parity with the other engines. It starts when every id in `blocked_by` is done.

## Context

ADR-0004 §1–§2. Developers draw maps in Tiled or LDtk. An importer
produces one `TileMap` per file:

- tile layers: a `Grid` of tile ids per tileset;
- object layers: named boxes, points, polylines and polygons with
  properties;
- the map's own properties.

What each object keeps is enough for 2232 to read it into a game's own
types.

**One reader of Tiled's files.** ADR-0004 §2 chose the `tiled` crate for
maps, and this ticket reverses that choice. 3807 makes the engine's own
tag reader (`crates/assets/src/tiled_tileset.rs`) the one reader of every
tileset, embedded ones too. With the crate beside it, each `<tileset>`
would be parsed twice, with a test that the two agree. The crate also
needs `std`, and hands places over as `f32`, which this ticket would
have to round bit by bit. Our reader is `alloc` only and always moves
forward, and a number written in the file goes from its text to `Fx`.

The reader is not enough as it is. `tags()` gives start tags with the
*name* of their parent, and skips text and end tags. So it can't read
`<data>`, nor rebuild elements nested in elements of their own name (a
class property inside a property, a group inside a group). This ticket
also writes what the crate gave for free: the encodings of `<data>`,
infinite maps' chunks, templates and group layers (Scope).

**LDtk is a ticket of its own**, blocked by this one (*The LDtk part*,
below): it shares the `TileMap` and nothing of the reading.

Folders on disk are bundle layers since 2207 (`shuyi_app::read_folder`;
a game's mods first: game#1012 and game#1014). Hot reload of every asset kind is 2220's
(done); the maps here reload through it with no extra
code, because they are formats.

Amended 2026-12-22 (audit): Tiled is read by the engine's own reader instead of the `tiled` crate, and LDtk leaves for a ticket of its own.

## Nick input

None.

## Scope

**In:**
- `shuyi_assets::tilemap::TileMap`, an asset kind (`AssetKind`,
  ADR-0019 §1), and the Tiled importer as a `Format` of it (ADR-0007,
  ADR-0019; `docs/formats.md` says how to write one), registered with
  `Formats::register_standard`, with its id, its extension `.tmx`, its
  limit and a property test that random bytes never panic it. Its
  fixtures are made with Tiled. It is behind a feature `tiled` of
  `shuyi-assets`, off by default, as 2203's formats are.
- **The reader.** Move `tiled_tileset.rs`'s tag reader into a private module that
  `shuyi_assets::tiled_tileset` (3807) and the map importer share, and
  make it give a stream of events: a start tag with its attributes and
  line, text (unescaped, `CDATA` too), and an end. `tags()` stays, over
  that stream, so the corner recipes don't change. It keeps moving
  forward by slicing, under 3807's property test.
- **Every tileset is read by `shuyi_assets::tiled_tileset`** (3807): an
  external `.tsx` through the TMX format's `DecodeCx`, and a `<tileset>`
  embedded in the `.tmx`, alike. Add to it what it lacks (each tile's
  custom properties); don't write a second one.
- **What a `.tmx` may hold**, each with a fixture:
  - `<data>` as `<tile>` elements, CSV or base64, plain or compressed
    with zlib or gzip. Inflate with `miniz_oxide`, which `Cargo.lock`
    has already through `flate2`, as an optional dependency of the
    `tiled` feature (check its license with `cargo deny` and add its
    line to `tools/layers.ron`), never past the bytes the layer's size
    needs. zstd is an error that names Tiled's *Tile Layer Format*
    setting (ADR-0004 §7 keeps its C code out);
  - an infinite map's `<chunk>`s, joined into one grid with its origin;
  - a template (`.tx`) of an object, read through `DecodeCx`;
  - group layers, nested ones too: a layer takes the sum of its groups'
    offsets and the product of their opacity and parallax, and is hidden
    if one of them is;
  - a string property written as text, over several lines.
- **Objects keep what a game needs to type them** (2232 reads them): the
  editor's id (Tiled's object id, as text), the name, the class (which
  TMX writes as `type` or, in some versions, `class`), the place as a
  point or a box in `Fx`
  pixels of its level (ellipses, polygons and polylines as their
  bounding box and their shape kind), and the custom properties with
  their editor types: `bool`, `int` (`i64`), `float` (as `Fx`),
  `string`, `color`, `file`, `object` (the referenced object's id;
  0 is none), `enum` (its type's name and the value), and a
  class-typed property (its members, nested). A tile object and a
  template instance keep the
  class and properties they inherit, their own winning (Tiled's rule).
- **No float in a `TileMap`.** A number with a fraction (a place, a
  point of a polyline, a `float` property, a layer's offset or
  parallax) becomes an `Fx`, rounded to the nearest 1/256, a tie toward
  negative infinity. It is read from the file's decimal text (an
  exponent included) with integers, never through a float. A
  value outside `Fx` is an error naming the file, the layer and the
  object.
- **Polylines and polygons.** Object layers keep polylines and polygons
  (Tiled `polyline` and `polygon` objects), each as its points in
  `Fx` pixels of its level, beside boxes and points.
- **ADR-0004 §2's row *Tile maps*** changes in the same PR: Tiled's files
  read by the engine's own reader, and object layers with polylines and
  polygons (the `write-adr` skill says how an accepted ADR is
  changed).
- **Either order with 2122:** if 2122 is done, add one function beside
  `TileMap` that turns a polyline object into
  `shuyi_core::curve::Curve::lines(points, false)` and a polygon into
  `Curve::lines(points, true)`, tested on a fixture made in Tiled. If
  2122 isn't done, 2122 adds it.
- **Levels:** a `TileMap` holds a list of levels, each with its
  identifier, place, size and its layers under it. A Tiled map is one
  level at (0, 0). LDtk's several levels then add no field.
- **Nothing a painter needs is dropped (2360 draws it).** `TileMap`
  keeps, and its text dump prints:
  - each tile's flips (the GID's horizontal, vertical and
    diagonal bits, the diagonal being a transpose done first);
  - each tile layer's opacity (0 to 255), offset in pixels, parallax
    factor per axis (1 moves with the camera), and whether it is shown;
  - each tileset's image, tile size, columns, margin and spacing;
  - the map's orientation (orthogonal, isometric, staggered or
    hexagonal), and for a staggered or
    hexagonal map Tiled's stagger axis (`x` or `y`) and stagger index
    (`odd` or `even`), and for a hexagonal one its hex side length.
    2121 and 2740 leave Tiled hex maps here: these give 2121's
    `HexLayout` (*Hex maps* below). A small hexagonal fixture made in
    Tiled shows them in the dump.
- **Tile animations.** Tiled's per-tile `<animation>` in a TSX tileset
  (`<frame tileid duration>`) is kept, one `AnimationClip<u16>` of tile
  ids (2231) per animated tile, in the tileset the map reads; the
  importer never drops it (2360 draws it). A frame's `duration` is its
  `ms`, and a frame's tile id past 65,535 is an error naming the tileset
  and the tile.
  The loops come from 3807's `Tileset::animations` (a blocker), turned
  into the clips here.
- **Tile properties.** Each tileset keeps its tiles' custom properties
  with their editor types, as an object's are kept, and the text
  dump prints them. 2709 reads an integer terrain class from one.
- **Terrain for RTS paths. Either order with 2709:** if 2709 is done,
  add `TerrainGrid::from_layer(&map, layer, property)` to
  `shuyi_rts::paths`, which reads a tile layer whose tiles carry an
  integer custom property (for example `terrain`) into a `TerrainGrid`,
  tested on a fixture map made in Tiled. If 2709 isn't done, nothing to
  do: 2709 adds it.
- **Rooms for the camera. Either order with 2362:** if 2362 is done,
  add `Rooms::from_map(&TileMap, layer: &str)`, one room per box in that
  object layer. If 2362
  isn't done, 2362 adds it. `Rooms::from_world` goes with `MapWorld`
  (*The LDtk part*).
- **Hex maps. Either order with 2121:** if 2121 is done, add one
  function beside `TileMap` that gives a hexagonal map's
  `shuyi_core::hex::HexLayout`: the stagger axis gives its orientation
  (`y` is `Pointy`, `x` is `Flat`) and the stagger index its offset
  (`odd` is `Odd`, `even` is `Even`); any other map gives `None`. Test
  it on a hexagonal fixture made in Tiled. If 2121 isn't done, 2121
  adds it.
- **Either order with 1122:** if 1122 is done, add a function beside
  `TileMap` that builds 1122's `TileCollision` from a named tile layer
  and a rule per tile id, tested on the Tiled fixture. If 1122 isn't
  done, 1122 adds it.
- **From 2220 (done):** a test shows a changed `.tmx` reloading through
  `Hot<TileMap>`, including a change to a TSX tileset it reads, through
  the headless backend's script (`Harness::change_file`).
- `shuyi-cli import <map> --print` prints the map as our text.
  **From 1129 (done):** `import` tries only the kinds that
  `Importers::standard()` lists (`crates/cli/src/contract/import.rs`),
  so registering the format isn't enough. Add
  `kind_with_text::<TileMap>` there (and the tileset
  kind if it is one), summed up in a line, with `--print` writing the
  map's text dump, as 2231 does for `AnimationSet`. That file's module
  doc says `import` needs no change for these importers: correct it.
- **Either order with 4075** (`import`'s errors, the likely kind first):
  if 4075 is done, give this format a place in its choice of the
  likely kind; either way take Tiled out of `import`'s limit
  (`crates/cli/src/contract/import.rs`, about line 921).
- **The skill pack. From 1134 (done):** in the
  `waits_for` of `skills/shuyi-import-art/SKILL.md`, the LDtk ticket's
  id takes 1124's place, and
  the skill's part on Tiled says what this ticket built:
  the map format and `shuyi import <map> --print`.
- **Either order with 2719:** if 2719 is done, its RTS example's map
  is made in code and stays so: nothing to do. If not, nothing to do
  either: 2719 draws that map in Tiled or LDtk.
- **2274 comes after this one** and builds the grid kit's `GridMap` from
  this ticket's `TileMap`, so keep what it reads: a tile's class and its
  properties.
- **Size.** If the PR passes about 1,000 changed lines (not counting
  fixtures and snapshots), the parts for 2121, 2122, 2362 and 2709 are
  left to those tickets (their clauses then add them), then templates
  (`.tx`) go to a follow-up ticket and are an error naming the object.
  Nothing else the importer keeps is cut to fit.

**The LDtk part: a ticket of its own.** It leaves this one before the
code starts, in a ticket-only PR or as step 1, `blocked_by: ["1124"]`.
Move this list there whole:
- The `.ldtk` importer, a second `Format` of `TileMap`, behind a feature
  `ldtk = ["dep:serde_json"]` (`shuyi-assets` has that dependency
  already, for `json`). Its serde structs are written by hand and hold
  only the fields read here, so no generated schema is vendored.
- It keeps every level: identifier, `iid`, world position (`worldX`,
  `worldY`) and size, with its layers. Objects are its entities: the
  `iid`, the identifier as the class, the fields with their types,
  `EntityRef`, arrays and points among them, and a `PointPath` or
  `PointPathLoop` as a polyline or a polygon too. A tile keeps its `f`
  flip bits and its custom data, a layer its opacity, offset and
  parallax (0 moves with the camera there: converted to Tiled's), an
  IntGrid layer its values with their identifiers. LDtk has no tile
  animations, and `docs/formats.md` says so.
- LDtk's fractions come from JSON as `f64`: the importer rounds the
  float's exact value to `Fx` with integer operations on its bits, by
  this ticket's rule for a tie.
- `MapWorld`, a small kind (each level's file or identifier, position
  and size), with two JSON formats: the `.ldtk` file's levels, and
  Tiled's `.world` file (its `maps` list, not its regular-expression
  `patterns`). `Rooms::from_world(&MapWorld)` for 2362, one room per
  level. Both kinds in `import`'s list.
- 2274's `LdtkGrid`, so 2274 ships its Tiled half alone.
- Its acceptance: a fixture of two levels keeps their world positions, an
  object of every field type and both paths; the layers both editors
  drew alike dump alike; a `.world` fixture loads as a `MapWorld`; random
  bytes panic neither format; and `shuyi-import-art`'s `waits_for` drops
  it, with the worked example if the list is then empty.

The PR that writes it adds it to the `blocked_by` of 2232 and 2318
(both read LDtk maps, and 2318 `MapWorld`), and moves the LDtk words of
2274's title, scope and criteria to it. In 2360 its criterion on LDtk
fixtures, and in 2362 and 3343 `MapWorld`, become either-order clauses
with it.

**Out (do not do):**
- LDtk, `.world` files and `MapWorld` (the ticket above);
- disk layers (done in 2207: `shuyi-app` reads a folder into a layer; only
  `shuyi-app` touches files, game ADR-0004);
- mods' folder and load order (1014); the web build's disk layers (none
  on the web);
- drawing the map: 2360;
- streaming a world's levels around the camera (3343): every level loads
  whole here;
- typed map objects, the game's types written to the editors, and
  checking objects against them (2232);
- the `Curve` type and its follower (2122), the camera's rooms and
  their rule (2362), and RTS terrain and paths (2709).

## Implementation steps

1. If no ticket holds the LDtk part yet, write it (Scope), and point the
   tickets it names at it.
2. Turn the tag reader into the shared event stream, with `tags()` over
   it and every corner recipe's test unchanged.
3. Write `TileMap` (levels, objects with their properties, polylines and
   polygons, and what a painter needs) and the Tiled importer with the
   tile animations, with fixtures.
4. Add `<data>`'s encodings, chunks, group layers and templates.
5. Change ADR-0004 §2's row.
6. If 2121, 2122, 2362 or 2709 is done, add the hex layout, the curve
   function, the rooms or `TerrainGrid::from_layer`.
7. Add the map reload test through its headless
   script.
8. Update the `shuyi-import-art` skill as *The skill pack* says.

## Acceptance criteria

- [ ] Each fixture imports to its expected `TileMap` (a snapshot of its
      text dump). The
      fixtures include flipped tiles, a layer with opacity, offset and
      parallax, and an animated tile, which the dump shows.
- [ ] One map saved as XML tiles, CSV, base64, zlib and gzip dumps alike
      five times, and as zstd it is an error that names the setting. Data
      that inflates past its layer's size is an error, with no allocation
      past that size.
- [ ] An infinite map, nested group layers, a template instance and a
      class property nested in another each dump as expected.
- [ ] A fixture keeps an object of every property type, with an
      object reference.
- [ ] A fixture keeps a polyline and a polygon with their points, and
      ADR-0004 §2's row says so. If 2122 is done, they
      turn into `Curve`s.
- [ ] `crates/assets` has one reader of Tiled's XML, and `Cargo.lock` has
      no `tiled` crate.
- [ ] The LDtk part is an open ticket blocked by 1124, and 2232, 2274,
      2318, 2360, 2362 and 3343 name it.
- [ ] A staggered or hexagonal Tiled fixture's dump shows its stagger
      axis and index. If 2121 is done, a hexagonal one gives its
      `HexLayout`.
- [ ] A fraction at a tie rounds toward negative infinity, and a value
      outside `Fx` is an error naming the file, the layer and the
      object.
- [ ] If 2362 is done, `Rooms::from_map` reads a fixture.
- [ ] The Tiled fixture's tileset has a tile with an `int` property,
      which the dump shows. If 2709 is done, `TerrainGrid::from_layer`
      reads a layer of that fixture into the expected terrain grid.
- [ ] A broken fixture names the file and the place in it.
- [ ] `shuyi-cli import` reads the Tiled fixture as a `TileMap`, and
      `--print` prints its text dump with no limit saying the kind has
      no writer.
- [ ] A changed map and a changed tileset reload.
- [ ] `shuyi-import-art`'s `waits_for` no longer lists 1124, and
      `check-skills` passes.
- [ ] `cargo deny check` passes, and the WASM build passes with the
      `tiled` feature.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Fixture and snapshot tests as above.
- Unit: each property type; the class and properties a tile object and
  a template instance inherit; a decimal text to `Fx` (at a tie, with an
  exponent, past `Fx`); the reader's events over nested elements; each
  flip bit; a tile animation's clip.
- Integration: map reload through 2220's script.

## Completion notes
