# ADR-0196: A frame keeps its items in draw order, by a sort key on each sprite and rectangle

- **Status:** Accepted
- **Date:** 2026-12-03
- **Related tickets:** 3282 (this), 1120 (cameras and world layers, built
  on this key), 2392 (the render card), 3250 (the grid kit's piece
  painter, which adds its pieces in order and doesn't need this)
- **Governs:** `crates/ui/src/frame/glyph_buffer/sort.rs`,
  `crates/ui/src/frame/glyph_buffer.rs`, `crates/ui/src/frame/hit.rs`,
  `crates/ui/src/frame/snapshot.rs`

## Context

A frame's items (`shuyi_ui::frame::Item`: rectangles, sprites, painted
pictures, gizmos) sit in two layers, `Under` and `Over` the glyphs, and
were drawn in the order a skin added them. A skin that wanted "lower on
screen in front" had to add its items already sorted, and two pieces of
code drawing into one layer couldn't agree on an order. Nick made draw
order part of the first release (decision of 2026-12-01). Every other 2D
engine sorts: Godot's `z_index` and Y-sort, Bevy's `Transform` z, Unity's
sorting layer and order in layer.

Four painters draw a frame's items: the raster (`frame::raster`, which
`frame-png` uses), the window's renderer in `shuyi-app`, the one-bit
renderer and its reference. Each walks `GlyphBuffer::items()` once per
layer. Whatever sorts must not let them disagree, and should not sort once
per painter.

## Decision

1. **A sort key.** `SortKey { z, y, order }`, three `i32`s compared in that
   order, a plain value (ADR-0039 kind 1). `Sprite` and `Overlay` carry a
   `sort` field; `Sprite::new` and `Overlay::new` keep their arguments and
   give `SortKey::DEFAULT` (all zero). `Sprite::foot` is the bottom row of
   its `base`, else of its `dest`, and `Sprite::sorted_by_foot` sets the
   key's `y` to it. A painted picture's key is the default; a gizmo has
   none and is drawn over every keyed item of `Over`.
2. **The frame is kept sorted, not sorted when drawn.** Each item is
   inserted where it is drawn: after every item of its layer that ranks no
   higher, before those that rank higher (`glyph_buffer::sort::draw_position`,
   the one place the order is decided). `add_overlay`, `add_sprite`,
   `add_painted`, `add_gizmo` and `blit` all go through it, and cutting an
   item keeps its parts in its place. So `items()` is the draw order, as
   its documentation always said, and the painters keep drawing it in
   order: none of them sorts, and all draw the same sequence. A frame whose
   items all have the default key keeps them in the order added, and draws
   as before.
3. **A layer stays a hard band.** A key sorts inside one layer; cells stay
   between the two.
4. **What is clicked is what is drawn.** A hit area may belong to an item
   (`Hit::drawn_as(layer, sort)`, recorded with `GlyphBuffer::add_hit`). It
   is inserted among the hits of items recorded since the last hit of no
   item by its item's layer and key, so `hit_at`, still the last hit
   holding the point, gives the item drawn on top. A hit of no item (a
   menu's row) stays over everything recorded before it, as before: a menu
   painted over a keyed map keeps its clicks.
5. **Snapshots.** An item's line ends with ` sort=z,y,order` only when its
   key isn't the default, so no older snapshot changes.

## Consequences

- A skin keys its units by their feet and adds them in any order; the
  render card's twenty sorted sprites (so the window is
  held to the raster in CI) and a `frame-png` picture of them check it.
- Adding an item costs a scan back from the end to the last item of its
  layer that ranks no higher, past every item of the other layer added
  since and every gizmo of its own: next to nothing for items added in key
  order, layer by layer (most frames), up to the frame's length for one
  added far out of order or the first of a layer after many of the other,
  and an `Over` item added after gizmos also shifts them. A frame holds
  hundreds of items, so this is cheap at that size; drawing costs the same.
- A one-bit target applies a rectangle whose shade flips the pixels under
  it after everything else, whatever its key, as it did before keys.
- A default-keyed `Over` item added after keyed `Over` units is drawn
  under them: a health bar beside units needs a band above theirs. The
  book says so.
- The order a snapshot lists items in is the draw order, so a keyed item
  is listed where it is drawn, not where it was added.
- Cameras (1120) may break this API when they come; nothing here prepares
  for them (decision of 2026-12-01).

## Alternatives considered

- **One stable sort called by each painter**, as the ticket first planned.
  Four painters would each sort (or share a cache that every mutation must
  clear), the one-bit renderer's "what changed" diff and the snapshot
  would still read the order added, and `items()` would stop being the
  draw order. Keeping the list sorted needs one function and no cache.
- **Sorting across both layers.** It would let a key move a picture past
  the glyphs, which the layers exist to forbid.
- **Sorting the hits by key like the items.** A menu's hits, recorded with
  no key, would then fall under any unit with a key above the default,
  and a click on the menu would pick the unit under it.
