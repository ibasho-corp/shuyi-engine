---
id: "4636"
title: "The glyph grid looks up each terrain's colours once a paint, not once a tile"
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

- [x] A property over `any_scene`: the buffer painted equals the one painted with a lookup for each tile.
- [x] A count of the palette's lookups in one paint is at most two for each kind of terrain on the map.
- [x] The completion notes give the instruction counts before and after on each target, and the Playdate's idle map takes fewer.
- [x] Every glyph, one-bit and sprite snapshot is unchanged.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Property: equal buffers; if the dimming table is made, equal to
  `Rgb::scale` for every channel value.
- Unit: the count of lookups.

## Completion notes

- `draw_tiles_shown` keeps the two colours of each terrain it meets in a
  table on the stack, for that paint only, so a changed palette shows on
  the next frame and nothing is allocated. It holds 64 kinds (about 500
  bytes); a map with more looks the rest up at each tile, as before.
  `draw_terrain` is the same code with a table of none.
- The sprite skin's `tints` looks up a terrain's colour only for a tile
  that flashes.
- The dimming table was not made: only a fade calls `GlyphBuffer::dim`,
  so it could save nothing on an idle map.
- The ticket names `crates/ui/tests/it/alloc.rs`, which isn't there; the
  table is an array, so there is no allocation to count.
- Instructions, most in a frame, CI's `bench` job. Before is `main` at
  f5166b047; after is this pull request.

  | Scenario | Target | Before | After |
  | --- | --- | --- | --- |
  | idle-map | desktop, steam-deck, web | 457,083 | 352,193 |
  | idle-map | playdate | 1,039,598 | 932,685 |
  | idle-map-tiles | desktop, steam-deck, web | 531,936 | 471,108 |
  | idle-map-tiles | playdate | 836,551 | 786,727 |

Game: game#1472 moves the pin.

Book: none, every frame and every public item is the same.

Skills: none, no schema, template, format or problem code changed.

Follow-ups: none
