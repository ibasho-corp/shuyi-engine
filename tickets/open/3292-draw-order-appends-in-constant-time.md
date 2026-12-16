---
id: "3292"
title: "Adding an item to the frame doesn't scan the other layer's items: draw order appends in constant time"
type: bug
milestone: MVP
tier: 1
model: opus-5.5 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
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

- [ ] Adding an item that ranks no lower than its layer's last walks no
      item (a test counting comparisons, or the benchmark).
- [ ] The property test: the same order as the walk on every input.
- [ ] Every snapshot unchanged.
- [ ] The PR states the instructions of the interleaved frame before and
      after.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Property: the fast path against the walk.
- Unit: the state kept through `blit`, `fill_rect` and a clear.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
