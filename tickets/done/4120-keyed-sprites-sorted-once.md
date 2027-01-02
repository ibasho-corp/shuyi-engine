---
id: "4120"
title: "Out-of-order keyed sprites are sorted once per frame, not inserted with a memmove each"
type: feature
milestone: After MVP
tier: 2
model: opus-5.5 / gpt-6.2-sol
effort: medium
status: done
blocked_by: ["3292"]
nick_input: none
completed: 2026-12-19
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

## Open questions

- Q1 [technical] Does one stable sort by `(layer rank, rank)` give
  today's order? | default: yes | settled by agent: no; 3282's inserts
  leave the layers interleaved as added, and an item out of order sits
  just before the next item of its layer, so `seal` rebuilds that order
  (step 2, ADR-0242 §2)
- Q2 [technical] Where does the sorted flag live, with `GlyphBuffer` at
  224 bytes? | default: in `sort::Tails` | settled by agent: `Tails`
  trades 3292's first-gizmo index for a gizmo flag and the sorted flag,
  28 bytes as before (step 1, ADR-0242 §1)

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
2. `fn seal(&mut self)`: when unsorted, the order 3282's inserts gave:
   each layer's items sorted stably by rank once, each item added out of
   order joined to the next item of its layer, the rest where they were
   pushed (Q1). A plain sort by `(layer rank, rank)` would move every
   `Under` item before the `Over` ones.
3. `Game::redraw` calls `seal()` after the screens draw; `cut_items`,
   `copy` and any `&mut` reader that needs order call it first.
4. `items()`: `debug_assert!(self.sorted)`.

## Acceptance criteria

- [x] **Guard:** a property test against today's `draw_position` walk
      (kept test-only): random items, keys, gizmos, blits and fills give
      the same `items()` order after `seal()`.
- [x] **Guard:** a counting test: 2,000 descending keys do O(n log n)
      comparisons (under `2 * n * log2(n)`) and no `Vec::insert`.
- [x] Every snapshot is unchanged.
- [x] The time to add 2,000 descending-keyed sprites, before and after,
      is in the completion notes (a timed test loop, median of 20).
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Property: the reference order; fixed cases for equal keys (stable),
  one key out of order at the start, and fills between keyed sprites.
- Counting: comparisons and inserts.

## Completion notes

**What was done.** Every item is pushed. `sort::Tails` keeps each
layer's highest key, whether a gizmo is among the items, and whether
every item was added in order; an item that ranks below one of its
layer before it (or a keyed `Over` item after a gizmo) clears that flag.
`GlyphBuffer::seal` (public) puts the items in draw order when the flag
is clear, in one stable sort per layer and one pass (`sort::seal`), and
gives exactly the order 3282's inserts gave. `Game::redraw` seals after
the screens draw (before the screens' frame is kept for a transition
look) and at its end; `cut_items` (every `fill_rect`, `blit`) and
`copy_from` seal before they cut or merge. `items()`, and the
`sprites()`, `overlays()`, `painted_sprites()` and `gizmos()` built on
it, debug-assert the buffer is sealed; `blit` and `copy_from` read their
source through `items()`. `sort::draw_position` is kept for tests only,
as the reference. ADR-0242 amends ADR-0196 §2.

**The time to add 2,000 sprites with falling keys** (release build of
`shuyi-ui`'s tests on Nick's machine, Windows, a temporary timed test
not committed, median of 20, three runs): before, each inserted where
the walk puts it (3292's path for an item out of order), 6.74, 6.98 and
6.92 ms; after, pushed then sealed, 0.347, 0.330 and 0.333 ms. The
after-runs left out `place`'s test-only check that the tails are the
items' own (it recomputes them at every add, O(n) each), which no
shipped build has.

**Deviations.**
- Step 2's `sort_by_key(|i| (layer_rank(i), rank(i)))` gives a
  different order from today's (Q1): it moves all `Under` items before
  the `Over` ones, and the property test fails on it (checked by
  putting it in). `seal` rebuilds 3282's order instead; ADR-0242 §2
  says how, and why the slot-keeping sort loses too.
- The ticket's In names a "per-layer watermark": it is `Tails`'
  per-layer top key, which 3292 already kept; the flag is beside it.
- The render card (`frame::raster::card`, which builds a frame outside
  a game with its sprites out of key order) seals its frame.
- 3292's tests of walk counts (`keyed_items_after_the_gizmos_compare_with_none_of_them`,
  `an_item_out_of_order_walks_from_the_first_gizmo_not_over_them`) now
  check that nothing is looked at as items are added, and the order
  after the seal.

Coordinated: local_0fa0b8f9-c297-4b3b-aeb2-e4379fd072d1 (4118, told
`cut_items` seals first; ticket 4118 notes it), local_80ce921a-ea6a-4006-9260-5872e176f99a (4232),
local_2f12a4b6-9802-41bf-ae16-a41caaac411a (4223), local_d63c41ad-5418-4395-a8b0-4911e051cbd4 (4119),
local_48263dc6-e8cc-4063-bbdb-a28aeae62abd (4227), local_49269c08-fb7d-4c58-96b8-08b313d21cc1 (4010),
local_120e0cd2-c85b-4d7b-b4aa-96089d9e8e44 (4121), local_0d8b68e7-0062-4e18-9572-3dda6ff84d65 (4228)
told.
Coordinated: 4119 (its PR #1055 lands first and replaces the derived
`Clone`; `Tails` stays `Copy` and carries the sealed flag, and the seal
after the screens draw goes before its `keeps_stack_frame` block).
Coordinated: 4118 (its in-place cut keeps `cut_items`' leading
`self.seal()`; a whole clear may reset the tails to their default).
Coordinated: 4121 (adds a run's sprites through `place` as before: no
change).

No break: `GlyphBuffer::seal` is an addition, every other changed item
is private.

Behaviour: shuyi-ui: a `GlyphBuffer` drawn outside `Game::redraw` with
keyed items added out of key order must be `seal`ed before `items()`,
`sprites()`, `overlays()`, `painted_sprites()` or `gizmos()` read it,
or before it is the source of a `blit` or `copy_from`: a debug build
panics there, a release build reads them in the order added. Frames a
game draws are sealed by `Game::redraw`.

The game's code keys no sprite
yet (`gh search code --repo ibasho-corp/visions-of-shuyi` for
`with_sort`, `sorted_by_foot` and `SortKey`: only its copy of the
`shuyi-screen` skill and its ticket 1411).

Book: `site/content/learn/book/frame-and-skins.md` says when the frame
is sealed and that a buffer drawn by hand seals before it is read.
Skills: `skills/shuyi-screen/SKILL.md` says the same in a line.
Guides: none, no new direction, module or move.

Game: nothing to adopt, the game keys no sprite yet; its ticket 1411,
which will, draws through `Game::redraw`.

Guard: `sealing_gives_the_order_of_the_walk` (a property test of random
adds of both layers, gizmos, fills, blits and seals, against the walk
kept test-only), `descending_keys_are_sorted_once_in_n_log_n` (2,000
falling keys: no walk, so no insert, and fewer than `2 n log2 n`
comparisons), `place`'s check in tests that the tails are the items'
own, and the debug assertion in `items()`.

**CI's reuse.** The book fix (a push under `site/` only) reused the
earlier run's `test` and `coverage` failures of xtask's
`the_book_s_pages_pass`, which reads the book: ADR-0226's classifier
calls the book docs. The next push (rustdoc in `sort.rs` that named
tickets, reworded) is under `crates/`, so CI ran again. 4236 fixes the
class: every file a code job's tests read is classed code, with a guard.

Follow-ups: 4236
