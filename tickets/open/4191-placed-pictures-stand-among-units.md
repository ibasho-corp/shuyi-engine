---
id: "4191"
title: "A tall picture placed on a map tile can stand among the units: it hides the one behind it, and a range's tint doesn't cover it"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4191 — A tall placed picture can stand among the units

## Context

A map places pictures by hand on its tiles (`MapLook::props`: a lamp, a
signpost; 3247 and 2281, done). Each stands on its tile and may reach over
the tiles above. The sprite skin draws them as ground
(`Ground::paint_props`, `crates/ui/src/grid/sprite/ground.rs:258-279`): in
`Layer::Under` with the default sort key, before the units and before the
ranges' tints. So, for a lamp two tiles tall on tile (x, y):

- a unit on (x, y − 1), which stands behind the lamp, is drawn over the
  lamp's top as if it stood in front;
- when (x, y) is in a move range, the range's wash (the ground tile's own
  shape, 191 of 255 opaque) is drawn over the lamp's foot and hides most
  of it.

This was a stated choice: 3247's *Out* says placed pictures "are ground,
under every unit". The frame had no draw order by foot then. It has now
(3282, done): `SortKey::UNITS` with `y` the foot's row, which the book
tells a game to give each unit. This ticket adds the other choice, per
picture, and keeps ground as the default.

Without it a game that wants a tree to hide a villager draws its trees by
hand in its `UnitPainter`: their place, zoom, light, and the cut at the
view's edge, all of which `paint_props` already does. A farming game's
trees, a town's lamps and a dungeon's pillars all want it. Found by the
audit of 2026-12-22, by reading.

## Nick input

None: the default look doesn't change.

## Scope

**In:**
- **The format:** `PropAt` (`crates/assets/src/tileset/def.rs:82`) gains
  `standing: bool`, `false` when left out, with a `standing()` builder:
  `props: { "tree": (at: (4, 0), size: (16, 32), standing: true) }`. It is
  written out only when true, in the way `PropAt::size` is optional on the
  day, so a file without it reads and writes as before.
- **The look:** `Look` (`#[non_exhaustive]`) gains `standing:
  BTreeSet<String>`, the names of `props` that stand; `resolve` fills it.
- **The skin:** `paint_props` leaves standing pictures out. After the
  tints, a second pass draws them in `Layer::Over`, keyed
  `SortKey::UNITS.with_y(..)` at their foot (`Sprite::sorted_by_foot`),
  with the same place, light, clip parts and motion. Among equal keys the
  frame keeps the order added, so a unit on the picture's own tile is drawn
  over it.
- **The path's arrowhead** (`Layer::Over`, default key,
  `crates/ui/src/grid/path.rs:104`) would fall under every standing
  picture. The sprite skin keys it `SortKey::band(150)`, between the units
  and the effects, only when the scene places a standing picture, so no
  other frame changes. **From 3250 (done):** `grid::pieces` keys its
  pieces in `UNITS`, so a piece's head covers the arrowhead too. Key it
  also when the painter added an item in the `UNITS` band, and test it
  with the toy's `Tall`.
- **The contract with a game's painter**, in `UnitPainter`'s docs and the
  book: in a map with standing pictures, a unit is keyed
  `SortKey::UNITS` by its foot, and what lies over units (bars, marks) goes
  in `SortKey::EFFECTS`. An item left on the default key is drawn under
  every standing picture. That is why it is opt-in.
- **The toy:** `Cards` stays as it is, on the default key, so its
  snapshots don't move. A second painter beside it, `StandingCards`, keys
  each card `SortKey::UNITS` with its tile's foot row: the example of the
  contract above, and what the tests paint with.

**Out (do not do):**
- Sorting the pictures of corner and tile layers.
- Fading a picture that hides a unit, and picking a unit behind one.
- The glyph and one-bit skins: they draw no placed picture.
- Checking a map's names against its look (2290 does it).
- The rules: a placed picture never blocks a tile.

**Either order with 3250:** if 3250 is done, its pieces' items are keyed
`SortKey::UNITS` by their foot, with `order` for its "pieces between two
tiles come last" rule, and a test shows a piece behind and one in front of
a standing picture; if not, nothing to do (3250 keys them so).

**Estimated size:** about 450 lines (code 130, tests 230, docs 90).

## Implementation steps

1. Read ADR-0196 and ADR-0245 (sort keys and bands), 3247's notes, and
   `crates/ui/src/frame/glyph_buffer/sort.rs`.
2. `PropAt::standing`, `Look::standing`, `resolve`; the format's tests.
3. Split `paint_props` into a pass that takes which pictures it draws and
   the layer and key to give them. Both passes keep today's row order.
4. The arrowhead's key.
5. The toy's `StandingCards`, and a toy frame with one tree, a piece above
   it and a piece below it.
6. Docs: `docs/formats.md`'s *Terrain tiles*, the `tileset` module's file,
   `Look::props`, `UnitPainter`, the book's *Frame and skins* chapter, and
   the skills `shuyi-stage-grid` and `shuyi-import-art`.

## Acceptance criteria

- [ ] In the sealed frame, a unit on the tile above a standing picture
      comes before it, and one on its tile or the tile below comes after
      it (a test reads the items' order).
- [ ] A tinted tile's wash comes before the standing picture on it, and
      after a picture that doesn't stand, as today.
- [ ] A standing picture is cut at the view's edge and at the map's edge,
      lit, and moved by its clip exactly as one that doesn't stand: the
      same sprites but for layer and key (a property over random scenes
      and placements).
- [ ] The arrowhead, the cursor and the threat marks are over a standing
      picture.
- [ ] With no standing picture, every frame is the same as before: all
      existing snapshots and `ground.rs` tests pass unchanged.
- [ ] A `terrain-tiles` file without `standing` reads and is written back
      unchanged. If a golden or a binary-form row moves, the notes have the
      `Breaking:` line for it.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and `shuyi-assets`' and `shuyi-ui`'s clippy and tests pass locally.

## Tests required

- Unit: the format's field read, left out, written back; the order of a
  unit, a picture and a unit; the wash; the arrowhead.
- Property: a standing picture's sprites against a plain one's; and
  `every_tile_of_the_map_has_one_picture_of_its_own_and_none_spills` with
  some of its lamps standing.
- Snapshot: the toy's frame of step 5.

## Completion notes

*(Filled in by the session that completes the ticket.)*
