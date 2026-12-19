---
id: "4118"
title: "fill_rect cuts sprites in place: no new item list per fill and no Vec per edge sprite"
type: feature
milestone: After MVP
tier: 2
model: opus-5.5 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4118 — fill_rect cuts sprites in place: no new item list per fill and no Vec per edge sprite

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (100x faster).

Every frame starts with a fill over the whole buffer, and a fill over
sprites rebuilds the item list:

- `crates/ui/src/game.rs:1143`: each redraw clears the frame with
  `self.buffer.fill_rect(self.buffer.bounds(), blank)`.
- `crates/ui/src/frame/glyph_buffer.rs:1132-1157`: `cut_items` allocates
  `Vec::with_capacity(self.items.len() + 3)` and copies every item once
  any item meets the hole.
- `subtract` (`glyph_buffer.rs:625`) returns a `Vec<Rect>` for each sprite
  on the hole's edge; `copy.rs` and `draw.rs` call it too.

The finder's synthetic scene of 3,686 sprites: a fill meeting items costs
96-117 us, 14 menu fills 300-490 us, the steady frame 550 us. At a typical
40x22-tile map (about 900 sprites) the fills cost about a quarter of
that, still several hundred microseconds on the web or the Playdate.

No open ticket names `cut_items` except 2335 and 2336, which add item
kinds that pass through it.

**Either order with 3221:** if 3221 is done, use its `shuyi-alloc-count`
dev-dependency in `shuyi-ui` for the guard below; if not, add it here and
3221 reuses it.

**From 3292 (done):** the buffer keeps `sort::Tails` beside its items
(each layer's highest key and where the gizmos start), and every list a
cut rebuilds goes back through `GlyphBuffer::set_items`, which recomputes
them. The in-place cut keeps them true too: a cut only removes or splits
items, so recomputing after it is enough. `place` asserts in tests that
they are the items' own, so a cut that forgets fails the crate's tests.

**From 4120 (done):** items are pushed and sorted once at a seal
(ADR-0242); `cut_items` calls `self.seal()` before it looks at any item,
so an in-place cut works on items in draw order, as the cut needs (an
item cut keeps its place). Keep that call ahead of the in-place cut;
`Tails::of` now also recomputes whether the items are sorted, which a
cut leaves true.

**Either order with 2335:** if 2335 is done, its rotated sprites go
through the in-place cut like any sprite (the reference test covers
them); if not, 2335 adds its item kind to this ticket's reference test.

**Either order with 2336:** if 2336 is done, its shapes go through the
in-place cut (the reference test covers them); if not, 2336 adds its item
kind to this ticket's reference test.

## Nick input

None.

## Scope

**In:**
- `cut_items` compacts in place: one read/write pass from the first item
  the hole meets; the pieces a cut sprite splits into go into a reused
  scratch `Vec` on the buffer and are merged at the end.
- `subtract` returns `([Rect; 4], u8)`; `copy.rs` and `draw.rs` callers
  follow.
- A fill covering the whole buffer clears `items` and the runs, keeping
  their capacity.
- Item order, text runs' cut flags and the overhang rule unchanged.

**Out (do not do):**
- Sorting keyed items: 4120 (done).
- Making `Item` smaller: 4122.
- Cloning the frame: 4119.

## Implementation steps

1. `glyph_buffer.rs`: before the change, copy today's `cut_items` into
   `glyph_buffer/tests.rs` as `cut_items_reference` (test-only).
2. `subtract(r, hole) -> ([Rect; 4], u8)`; update the callers in
   `glyph_buffer/copy.rs` and `frame/draw.rs`.
3. `cut_items`: find the first item meeting `rect`; from there, a read
   index and a write index; an item kept is moved to the write slot; a
   cut sprite writes its first piece in place and pushes the rest to
   `self.cut_scratch`; at the end, splice the scratch pieces back at
   their order positions (each piece remembers the index of the item it
   came from) and clear the scratch.
4. `fill_rect`: when `rect` contains `self.bounds()`, `items.clear()` and
   the runs' `clear()`, then fill the cells.

## Acceptance criteria

- [ ] **Guard:** a property test against `cut_items_reference` (random
      items of every kind, holes, overhangs and text runs): identical
      `items()` and `texts()` after each fill.
- [ ] **Guard:** a `shuyi-alloc-count` test: a whole-buffer clear and a
      fill over 1,000 items, after one warm-up fill, allocate nothing.
- [ ] Every existing snapshot of `shuyi-ui` and the examples is unchanged.
- [ ] Lines: the completion notes count the lines of `cut_items` and
      `subtract` before and after.
- [ ] The cost of one fill meeting items, and of a steady frame of the
      3,686-sprite scene, before and after, is in the completion notes
      (a timed test loop, median of 100).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Property: the reference comparison; fixed cases for a hole inside one
  sprite (four pieces), a hole meeting a text run's edge, and an
  overhanging sprite.
- Unit: `subtract` over the existing `subtract_cases`.
- Alloc-count: as the guard says.

## Completion notes

*(Filled in by the session that completes the ticket.)*
