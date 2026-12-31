---
id: "4636"
title: "The glyph grid looks up each terrain's colours once a paint, not once a tile"
type: feature
milestone: After MVP
tier: 0
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4636 — The glyph grid looks up each terrain's colours once a paint, not once a tile

## Context

A request from a game on the engine.

1. **The game ticket:** game#1472. It is not a blocker of this one.
2. **The job in one sentence:** an idle map costs a small device less of
   its frame.
3. **The numbers** (no friction review): on that game's one-bit idle map,
   638 colour lookups by name cost 298,001 of the frame's 1,812,132
   instructions, 16 %, against a budget of 2,000,000. 616 of them are the
   terrain's: 308 tiles, two colours each. The map has 9 kinds of terrain,
   so 18 lookups would do.
4. **The generic shape:** `GlyphStyle::draw_tiles_shown`
   (`crates/ui/src/grid/glyph/style.rs`) calls `draw_terrain` for each
   tile, and again for what a tile becomes. Each call finds two colours by
   name in the palette. The sprite skin's `tints`
   (`crates/ui/src/grid/sprite/ground.rs`) finds one for every tile, even
   with no flash.
5. **An example from another genre:** a roguelike's 80 × 40 dungeon with
   five kinds of floor.

3221 planned this inside its part B, "only if it takes at least 3 % off
`idle-map`". The numbers above answer that, and 3221 now leaves it to this
ticket.

## Nick input

None.

## Scope

**In:**
- A table from `TerrainId` to its two colours, filled as terrains are met
  and kept for one paint. `draw_tiles_shown` uses it for a tile's terrain
  and for what it becomes. It allocates nothing in a steady frame, as
  `crates/ui/tests/it/alloc.rs` checks.
- `tints` finds a terrain's colour only for a tile that flashes.
- The dimming of a colour (`GlyphBuffer::dim`) may use a table of 256
  values for the paint's factor, if step 1 shows it saves anything.
- The public `draw_terrain` keeps working by itself, with its own lookups.
- **Either order with 3221:** if 3221 is done, its steady-frame counts are
  taken again with the table; if not, 3221 leaves these two lookups alone.
- **Every frame is the same,** in all three skins. No break to the public
  API, no dependency. The game needs only its pin moved.

**Out (do not do):**
- The rest of 3221's *Work the ground does twice*.
- Drawing only the tiles that changed.
- A palette that finds a name faster: it would help every caller, and is a
  ticket of its own if this one shows lookups still matter.

## Implementation steps

1. Read `idle-map`'s and `idle-map-tiles`' instruction counts from CI's
   `bench` job before the change, the Playdate's among them.
2. The table, then `tints`, then the dimming if it pays.
3. The counts after, in the completion notes.

## Acceptance criteria

- [ ] A property over `any_scene`: the buffer painted equals the one painted with a lookup for each tile.
- [ ] A count of the palette's lookups in one paint is at most two for each kind of terrain on the map.
- [ ] The completion notes give the instruction counts before and after on each target, and the Playdate's idle map takes fewer.
- [ ] Every glyph, one-bit and sprite snapshot is unchanged.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Property: equal buffers; if the dimming table is made, equal to
  `Rgb::scale` for every channel value.
- Unit: the count of lookups.

## Progress

- Table, `tints` and tests done; shuyi-ui tests and clippy pass. Dimming
  table not made (nothing dims on the idle map). Next: docs, PR, CI's
  `bench` counts (before, main's f5166b047: idle-map 457,083 desktop,
  1,039,598 playdate; idle-map-tiles 531,936 and 836,551).

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
