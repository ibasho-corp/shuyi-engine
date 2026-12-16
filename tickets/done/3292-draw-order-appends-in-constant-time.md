---
id: "3292"
title: "Adding an item to the frame doesn't scan the other layer's items: draw order appends in constant time"
type: bug
milestone: MVP
tier: 1
model: opus-5.5 / gpt-6.2-sol
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-16
---

# 3292 — Draw order appends in constant time

## Context

1. **The game ticket:** game#1472
   (`github.com/ibasho-corp/visions-of-shuyi/blob/main/tickets/open/1472-the-playdate-cursor-sweep-under-budget-after-the-draw-order-fix.md`),
   which takes the Playdate cursor sweep out of the game's `KNOWN_OVER`
   once this is pinned. The game's pin move to `0839c3e5`
   (game PR #986, 2026-12-04) put the Playdate's `battle-cursor-sweep`
   over its frame budget: its costliest frame from 1,987,119 to
   2,011,667 instructions (+1.2%, budget 2,000,000), `battle-attack`'s
   from 2,638,457 to 2,736,166 (+98k), while the idle battle stayed at
   about 1.80 M. Nick chose to merge the pin with the sweep marked known
   and fix it after (2026-12-04), as with 3219 on 2026-11-17.
2. **The job:** drawing a frame with a few hundred sprites, glyphs and
   rectangles costs about what it did before draw order existed, when
   every item takes the default key.
3. **No friction review:** a cost an engine change added to every
   frame.
4. **The generic shape:** 3282 (PR #822) keeps a frame's items in draw
   order as they are added: `GlyphBuffer::place` calls
   `glyph_buffer::sort::draw_position`, which walks `items` backwards
   from the end, **skipping every item of the other layer**, until it
   finds one of its own layer that ranks no higher, then `Vec::insert`s.
   A frame that adds `Under` and `Over` items in turn (a map's units
   over, then a menu's focus bar under; a cursor's marks) pays a walk
   over the other layer's tail on each add. With every key the default,
   the answer is always "at the end".
5. **Another game:** a farming game's field (crops `Under`, the farmer
   and tools `Over`, a tooltip's box `Under` again) draws the same
   interleaved frame every step.

**Either order with 4118:** if 4118 is done, keep its in-place cut when changing how items are added; if not, 4118 keeps this ticket's append order.

## Nick input

None (his choice to fix after is recorded above).

## Scope

**In:**
- `place` puts an item at the end without walking when it ranks no
  lower than the last item of its layer (the common case: every
  default key, and keys added in order). Keep what that needs (the
  rank of each layer's last item, or each layer's last index) in
  `GlyphBuffer` and keep it true through every path that changes
  `items` (`place`, `blit`, cutting by `fill_rect` and the clears).
  Only an item that must go before an earlier one of its layer walks,
  and then only its own layer's items if that can be done cheaply.
- The order every painter, `items()`, a snapshot and `hit_position`
  see is unchanged.
- A number in the PR: the instructions of a frame that interleaves the
  layers (a micro-benchmark, or the engine's bench), before and after.
- **Either order with 3221:** a keyed `Over` item placed after the debug
  view's gizmos (which rank above every keyed item: `Item::sort` gives a
  gizmo `None`) walks every gizmo, since the layer's last item is one.
  If 3221 is done, start that walk at the first gizmo here all the same
  (3221's clause leaves it to this ticket while 3292 is open); if not,
  start it here too, and 3221 then finds it done. Either way, with the
  comparison-counting test showing at most one item compared for each of
  1,000 keyed `Over` items placed after 100 gizmos, in the same order as
  the walk.

**Out (do not do):**
- Splitting `items` into one list per layer if that changes `items()`'
  order or any painter (a bigger change; if it's the better fix, a
  ticket of its own).
- Sort keys on painted pictures (3289).

No API change: `GlyphBuffer`'s fields are private.

## Implementation steps

1. A micro-benchmark (or test-side counter) of a frame of ~300 items
   alternating `Under` and `Over`, default keys: instructions before.
2. The fast path in `place`, the state it needs, and that state kept
   through the other paths that edit `items`.
3. A property test against `draw_position` as it is: random items of
   both layers, random keys and gizmos, random `blit` and `fill_rect`;
   the same `items()` order either way.
4. Instructions after; note both in the completion notes.

## Acceptance criteria

- [x] Adding an item that ranks no lower than its layer's last walks no
      item (a test counting comparisons, or the benchmark).
- [x] The property test: the same order as the walk on every input.
- [x] Every snapshot unchanged.
- [x] The PR states the instructions of the interleaved frame before and
      after.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Property: the fast path against the walk.
- Unit: the state kept through `blit`, `fill_rect` and a clear.

## Completion notes

**What was done.** `GlyphBuffer` keeps `sort::Tails` beside its items:
each layer's highest key and the index of the first gizmo (gizmos are
all `Over`). `place` asks `Tails::place`: an item that ranks no lower
than every keyed item of its layer (every default key, keys added in
order, a gizmo) goes before the gizmos if they are of its layer, else at
the end, and compares with no item. Any other walks back from the first
gizmo, never over the gizmos, so 3221's clause is done here. Every list
that is rebuilt (the cut of `fill_rect`, `blit` and the clears, the cut
of many cells, `place_all`'s merge) goes back through one
`GlyphBuffer::set_items`, which recomputes the tails; `show_frame_of`
clones them with the items; `fade` and `drop_bare_runs` change no rank.
In tests, `place` asserts that the tails are the items' own, so any path
that leaves them stale fails the crate's tests at its next placement.

**The instructions, before and after** (Callgrind, x86-64 Linux release
build under WSL, a micro-benchmark outside the repository: a 40 x 22
frame cleared with `fill_rect` then given 300 overlays, default keys,
100 frames counted; per frame):

| Frame | Before | After | Change |
|---|---:|---:|---:|
| 300 items, `Under` and `Over` in turn | 164,925 | 151,580 | -8.1% |
| runs of 30 `Over` then 30 `Under` | 165,638 | 152,696 | -7.8% |
| 150 `Over`, then 150 `Under` | 163,355 | 152,093 | -6.9% |
| 100 gizmos, then 300 keyed `Over` in order | 1,581,177 | 670,916 | -57.6% |

The rest of each frame is the clear's cut (`subtract`'s `Vec`s, 4118)
and the items' copies. In the last frame what is left is `Vec::insert`
moving the 100 gizmos up for each keyed item.

**Deviations.**
- The walk the ticket describes was already amortised constant for
  default keys: an item of the other layer is skipped once, by the next
  add of its layer, never again. What it cost was the work of each step
  (two matches and a key comparison per item looked at); the fast path
  makes it one key comparison. The walk that grew with the frame was a
  keyed `Over` item after gizmos, which compared every gizmo each time:
  that one is gone.
- To keep `GlyphBuffer` at 224 bytes (`shuyi-platform`'s `Presented`
  is under clippy's `large_enum_variant`, with 2 bytes to spare; the
  tails take 28), two private fields shrank: `cells` is a `Box<[Cell]>`
  (never resized) and the glyph styles a `Styles` that boxes its map at
  the first style and keeps the box when emptied (equal by contents).
  The map is boxed as a one-field struct, since clippy's
  `box_collection` assumes a box is to put the map on the heap, and here
  it is for the buffer's size. No allocation is added to a steady frame.
- An item out of order still walks the other layer's items between it
  and the first gizmo: skipping them would need a list per layer, which
  the ticket's **Out** excludes. 4120 sorts those once a frame.
- Step 1's benchmark is a program in the session's scratchpad (not
  committed), with the test-side counter `rebuilds::walked` in the crate.
- ADR-0196's *Consequences* say adding an item walks past every gizmo of
  its layer; that is no longer so. No ADR: the order, the API and the
  cost bound it gives (at most the frame's length) are unchanged.

Coordinated: local_7aba6f21-bfee-464d-b57e-395d8bbc47e7 (3999), local_560364c0-1194-4617-8aa6-1fe7414184dd (3905), local_90fb2c1b-f245-4c4a-ab19-2dd7b711093e (3842), local_cf8277db-0189-4054-8a20-72b788fd4c80 (3998), local_310c7c18-c3e0-4c99-b19c-cc5f263ad331 (2197), local_5eab9ae3-c391-4bec-9a78-afa6b60f7288 (4009), local_bc87c374-59eb-44b1-8672-30734c9c4168 (3963) told; no overlap answered.

No break: every changed item is private. No `Behaviour:` line: the
order `items()`, every painter, a snapshot and the hits see is the same
(the property test, and every snapshot test unchanged).

Book: none, no public item or behaviour changed.
Skills: none, no schema, template, format or problem code changed.
Guides: none, no new direction, module or move.

Game: game#1472 moves the pin to this change and takes the Playdate
cursor sweep out of `KNOWN_OVER`.

Guard: `placing_goes_where_the_walk_puts_it` (a property test of random
adds of both layers, gizmos, fills and blits, each placement against the
walk), `place`'s assertion in tests that the tails are the items' own
(every path that edits the items, in every test of the crate), and the
walk counts of `items_added_in_order_walk_none_whatever_the_layers` and
`keyed_items_after_the_gizmos_compare_with_none_of_them`.

Follow-ups: none
