---
id: "2274"
title: "A Tiled or LDtk map reads into the grid kit's GridMap, with its objects at whole tiles"
type: feature
milestone: "Engine: real time"
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: high
status: todo
blocked_by: ["1124"]
nick_input: none
completed:
---

# 2274 — A Tiled or LDtk map reads into the grid kit's GridMap

> **For 0.3.0** (Nick, 2026-12-31, `docs/decisions.md`, D-2026-12-31.4): turned sprites and Aseprite's and Tiled's files are in this release, after the new renderer and the phones.

> **Unparked** (Nick, 2026-11-28, `docs/decisions.md`, *parity with the other engines is tier 2*): real-time core moves to tier 2, the work that brings Shuyi to parity with the other engines. It starts when every id in `blocked_by` is done.

## Context

A blind-spot audit of the engine (2026-11-23) found that there is no
visual way to build a level: the engine's own `.map` format has no
writer, and the editor (2506, 2507) is parked.

1124 reads a Tiled or LDtk file into a `TileMap`: every layer, object
and property. A turn-based or grid game wants the grid kit's own map
from the same file:

- `shuyi_assets::grid_map::GridMap<T, F>` (`crates/assets/src/grid_map.rs`)
  is a name, a `Grid<T>` of terrain, `features: BTreeMap<Pos, F>` (the
  game's own `MapFeature` type, by tile), the legend it was written with
  and a `MapLook`. Everything in it is an integer or a string.
- Its one format, `MapText<T, F>`, is built by the game with its
  `MapFormat` and a function from a terrain id to its `T`, and
  registered by the game. `grid_map::print` writes a map back as `.map`
  text.
- The tileset (`crates/assets/src/tileset.rs`) picks each tile's picture
  from the terrain around it, so a map file only names terrain. An
  editor's tile is read for its terrain, not for its picture.

This ticket turns a `TileMap` into a `GridMap`. **From the audit of
2026-12-21:** it once read the files itself, because 1124 was parked. It
no longer does. 1124 has the one Tiled reader and the one LDtk reader,
and 1123 has Aseprite.

The game draws its maps in `.map` and keeps doing so (game ADR-0005
turns down Tiled maps for its own content). The formats here are new, so
nothing in the game changes.

## Nick input

None. Nick kept it at tier 2, after the first release (Nick, 2026-12-01, `docs/decisions.md`, *what 1.0 is for*): "the importers seem firmly tier 2".

## Scope

**In:**

- **`shuyi_assets::grid_map::import`** (a new module beside
  `grid_map.rs`), over 1124's `TileMap`:
  - `GridImport<T, F>`: built with `GridImport::new(format: MapFormat,
    terrain: impl Fn(&str) -> Option<T>)`, as `MapText::new` is, with
    `.layer(name)` (which tile layer is the terrain; the only one if not
    given) and `.objects(feature)`, a function from a map object to
    `Result<Option<F>, String>` (`None` skips it; without the function
    every object is skipped).
  - What `feature` gets is the object as 1124 keeps it (id, name, class,
    properties), with `at: Pos` (the tile that holds its centre) and its
    place and size in whole pixels.
  - **No fraction in a `GridMap`.** A place or a `float` property that
    isn't whole is an error naming the file, the layer and the object. So
    is a polyline, a polygon, a text object, or a place outside the map.
  - Two features on one tile is an error naming both objects. Every
    problem of a file is reported together, as `parse` does.
  - **The legend.** An imported map has no characters, and `print` needs
    them. Each terrain id gets its first letter if no other id has it,
    else the first free one of `A`–`Z`, `a`–`z`, `0`–`9`, in the ids'
    sorted order. More than 62 terrains is an error.
  - **The look.** The map's string properties `tiles` and `light` fill
    `MapLook`, checked against `MapFormat::looks` as `parse` checks a
    `.map`'s. Its `name` property is the name, else the file's stem.
- **`grid_map::TiledGrid<T, F>`** (behind 1124's `tiled` feature), a
  `Format` of `GridMap<T, F>` over 1124's Tiled reader: id `tiled`, extension `.tmx`. A tile's terrain id
  is its tileset tile's string property `terrain`, else its class. A tile
  with neither, an empty cell, or an unknown id is an error naming the
  file, the layer and the cell. Flips are dropped: terrain has no
  direction. An infinite or non-orthogonal map, or one past
  `MapFormat::max_size`, is refused with an error that says why.
- **`grid_map::LdtkGrid<T, F>`** (its `ldtk` feature), the same over
  1124's LDtk reader: id
  `ldtk`, extension `.ldtk`. The terrain layer is an IntGrid layer, and a
  cell's value gives that value's `identifier`. If 1124's `TileMap`
  doesn't keep IntGrid values and their identifiers, add them there. A
  file of several levels is an error saying to save one level per file.
  If 1124 moved its LDtk importer to a follow-up, ship Tiled here and
  give `LdtkGrid` to that follow-up.
- **Fixtures:** 1124's where they serve, else one Tiled map and one LDtk
  file of our own (CC0), painted alike, and a broken file of each. A
  golden row each (`map: tiled`, `map: ldtk`).
- **Docs:** rows for the two formats in `docs/formats.md`, and in
  `skills/shuyi-import-art/SKILL.md` how a grid game registers one and
  prints it with `shuyi import --print`. The skill's `waits_for` is
  1123's and 1124's to change.
- New public types are `#[non_exhaustive]` with a constructor
  (ADR-0039). The API only grows.

**Out (do not do):**
- Reading a `.tmx`, `.tsx` or `.ldtk` file any other way than through
  1124's readers.
- Aseprite and TexturePacker sheets (1123).
- Drawing an editor's own tile pictures, flips and animated tiles: the
  grid kit's tileset paints terrain (2360 and 2359).
- Typed map objects read by serde (2232).
- Writing `.map` back while keeping comments (2273), or a Tiled or LDtk
  writer. Isometric and hexagonal maps (2121).

**Estimated size:** about 800 lines (code 350, tests 350, docs 100),
fixtures and golden rows not counted.

## Implementation steps

1. Read `grid_map.rs`, `docs/formats.md`'s *Writing a format plugin*, and
   what 1124 shipped. Where a name above differs, the shipped one wins.
2. Write `grid_map::import`: `GridImport`, the legend, the look, and the
   objects-to-features step.
3. Write `TiledGrid`, then `LdtkGrid`, with their fixtures and errors.
4. Add the golden rows, the docs and the skill's text.

## Acceptance criteria

- [ ] The Tiled fixture and the LDtk fixture, painted alike, decode to
      equal `GridMap`s, and `grid_map::print` of each parses back to it.
- [ ] A tile whose terrain is its `terrain` property and one whose
      terrain is its class both read. A tile with neither, an empty cell
      and an unknown terrain id are each an error naming the file, the
      layer and the cell.
- [ ] An object lands on the tile holding its centre, a Tiled tile object
      (whose `y` is its bottom edge) included. A fractional place, a
      polygon, a fractional property and two features on one tile are
      each an error naming the object.
- [ ] A changed `.tmx` and a changed `.tsx` it reads both reload through
      `Hot<GridMap<..>>` (`Harness::change_file`).
- [ ] An LDtk file of two levels, an infinite Tiled map and a
      non-orthogonal one are each refused with an error that says why.
- [ ] A property test: random bytes never panic either format.
- [ ] `git grep` finds one parse of each editor's file in
      `crates/assets`, 1124's.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the legend's letters (a clash, more than 62), the look from the
  map's properties, the whole-pixel check at a half and at a large value.
- Property: random bytes never panic `TiledGrid` or `LdtkGrid`.
- Snapshot / integration: each fixture's `GridMap` printed as `.map`
  text, each broken fixture's errors, and the reload through the headless
  harness.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
