# ADR-0242: A frame's items are pushed as added and sorted once, when the frame is sealed

- **Status:** Accepted
- **Date:** 2026-12-19
- **Related tickets:** 4120 (this), 3292 (the push for items added in
  order), 3282 (draw order), 4118 (cuts in place), 1120 (world layers)
- **Amends:** ADR-0196 §2 (items are pushed and put in draw order at a seal, not inserted in it)
- **Governs:** `crates/ui/src/frame/glyph_buffer/sort.rs`,
  `crates/ui/src/frame/glyph_buffer.rs`,
  `crates/ui/src/frame/glyph_buffer/copy.rs`, `crates/ui/src/game.rs`

## Context

ADR-0196 §2 keeps a frame's items in draw order as they are added: each
goes where `draw_position` walks to, and a `Vec::insert` moves every
item after it. 3292 made an item that ranks no lower than every item of
its layer a push, so frames drawn in key order cost nothing more. A
frame drawn against key order still cost a walk and a move per item:
a top-down map drawn from its bottom row up, or units keyed by their
feet and added in any order, which is what ADR-0196's keys are for.
2,000 sprites added with falling keys took about 7 ms on Nick's machine
(ticket 4120's measure), a frame's whole budget at 60 Hz.

The painters, the snapshots, the one-bit renderer's diff and the hits
read `items()` as the draw order (ADR-0196's reasons stand); only the
time the order is made can move.

## Decision

1. **Every item is pushed.** `GlyphBuffer::place` (behind `add_overlay`,
   `add_sprite`, `add_painted`, `add_gizmo` and `blit`) appends. The
   buffer's `sort::Tails` (each layer's highest key, whether a gizmo is
   among the items, and whether every item was added in order) say, for
   each item added, whether it ranks no lower than every item of its
   layer before it; one that doesn't marks the items unsorted. `Tails`
   stays a function of the items alone (`Tails::of`), and stays 28
   bytes: the flags replace 3292's index of the first gizmo, so
   `GlyphBuffer` stays 224 bytes.
2. **`GlyphBuffer::seal` puts them in draw order**, when unsorted: the
   very order 3292's inserts gave, not a sort of each layer by key
   alone, since an item inserted out of order sat just before the next
   item of its layer, among the other layer's items as they were. It
   is computed as: an item added in order (a head) stays where it was
   pushed; every other item joins the group of the next item of its
   layer in stable key order; each layer's items, sorted stably by
   rank once, fall into groups each ending with a head, and the items
   are the heads in the order pushed, each after the rest of its group.
   Items in draw order are all heads, so sealing, adding and sealing
   again equals inserting each. O(n log n) for one stable sort per
   layer, nothing when every item came in order.
3. **Where the frame is sealed.** `Game::redraw` seals after the screens
   draw (before the screens' frame is kept for a transition look) and
   at its end. The `&mut` paths that need items in order seal first:
   `cut_items` (every `fill_rect` and `blit`), and `copy_from`'s cut and
   merge. A buffer drawn outside a game (a test, a tool, the render
   card) calls `seal` before it is read.
4. **Reading before the seal is a bug a debug build finds.**
   `GlyphBuffer::items()`, and `sprites()`, `overlays()`,
   `painted_sprites()` and `gizmos()` through it, debug-assert that the
   items are sealed. A copy's source (`blit`, `copy_from`) is read
   through `items()` too.
5. `sort::draw_position` stays, in tests only, as the reference the
   property test holds `seal` to.

## Consequences

- A frame drawn against key order costs a push per item and one sort:
  2,000 falling keys from about 6.9 ms to 0.33 ms (ticket 4120's
  notes). A frame drawn in order costs what it did after 3292.
- The order every painter, snapshot and hit sees is unchanged; the
  property test `sealing_gives_the_order_of_the_walk` holds it to the
  walk over random adds, gizmos, fills, blits and seals.
- A game that draws into a `GlyphBuffer` of its own, outside
  `Game::redraw`, adds keyed items out of order and reads them must
  call `seal` first: a debug build panics naming it, and a release
  build reads them in the order pushed.
- 4118's in-place cut runs on sealed items, as `cut_items` seals first.
- 1120's world layers seal through `GlyphBuffer::seal` when they land.

## Alternatives considered

- **One stable sort of all items by (layer, rank)**, as ticket 4120
  first wrote. It moves every `Under` item before every `Over` one,
  which no painter minds but every snapshot and `items()` reader sees:
  not the order ADR-0196 gives, which the ticket keeps.
- **A stable sort of each layer by rank, put back in the slots its
  items held.** An item inserted out of order took the slot before the
  item it went under, not the slot it was pushed in: the order differs
  when the other layer's items were added between them.
- **Sorting lazily in `items()`.** It takes `&self`; sorting there needs
  a cell around the list or a second sorted copy, against the 224-byte
  budget and every `&self` reader's borrow.
- **A list per layer.** The order across the layers (ADR-0196) would
  need a third list; out of 3292's scope then, and not needed for the
  cost here.
