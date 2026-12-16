---
id: "4120"
title: "Out-of-order keyed sprites are sorted once per frame, not inserted with a memmove each"
type: feature
milestone: After MVP
tier: 2
model: opus-5.5 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: ["3292"]
nick_input: none
completed:
---

# 4120 — Out-of-order keyed sprites are sorted once per frame, not inserted with a memmove each

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (100x faster).

`crates/ui/src/frame/glyph_buffer/sort.rs:95-108`: `draw_position` walks
back from the end of the item list to find where a keyed item belongs,
and the caller inserts it there, moving every later item. Sprites added
in descending key order (a top-down map drawn from the bottom row up, or
a y-sort drawn in any order) make the frame O(n^2): the finder measured
2,000 descending-keyed sprites at 5.2-9.6 ms.

3292 (the blocker) makes an item that ranks no lower than its layer's
last item an append (its lines 54-60), which fixes in-order frames; a
descending sequence stays quadratic after it. This extends 3292, so it
waits for it.

**From 3292 (done):** the buffer keeps `sort::Tails` (each layer's
highest key, where the gizmos start) and asserts in tests, at each
`place`, that they are the items' own; every rebuilt list goes through
`GlyphBuffer::set_items`. The watermark here takes their place or keeps
them true; `GlyphBuffer` stays 224 bytes (the clippy lint on
`shuyi-platform`'s `Presented` holds it).

**Either order with 1120:** if 1120 is done, its world layers' sort uses
the seal added here; if not, 1120 seals through it when it lands.

## Nick input

None.

## Scope

**In:**
- Every item is appended; each layer keeps a sorted watermark; an
  out-of-order key marks the buffer unsorted.
- One stable sort by `(layer rank, rank)` restores the order at a seal
  point: at the end of `Game::redraw`, and lazily in the `&mut` paths that
  need order (`fill_rect`'s cut, `copy`).
- `items()` debug-asserts the buffer is sealed.

**Out (do not do):**
- Changing which order items end in (it must equal today's).
- In-place cuts: 4118.

## Implementation steps

1. `glyph_buffer.rs`: a `sorted: bool` (or per-layer watermark) field;
   `add` appends and clears it when the key is lower than the layer's
   last.
2. `fn seal(&mut self)`: `items.sort_by_key(|i| (layer_rank(i), rank(i)))`
   (stable) when unsorted.
3. `Game::redraw` calls `seal()` after the screens draw; `cut_items`,
   `copy` and any `&mut` reader that needs order call it first.
4. `items()`: `debug_assert!(self.sorted)`.

## Acceptance criteria

- [ ] **Guard:** a property test against today's `draw_position` walk
      (kept test-only): random items, keys, gizmos, blits and fills give
      the same `items()` order after `seal()`.
- [ ] **Guard:** a counting test: 2,000 descending keys do O(n log n)
      comparisons (under `2 * n * log2(n)`) and no `Vec::insert`.
- [ ] Every snapshot is unchanged.
- [ ] The time to add 2,000 descending-keyed sprites, before and after,
      is in the completion notes (a timed test loop, median of 20).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Property: the reference order; fixed cases for equal keys (stable),
  one key out of order at the start, and fills between keyed sprites.
- Counting: comparisons and inserts.

## Completion notes

*(Filled in by the session that completes the ticket.)*
