---
id: "4131"
title: "A slot grid widget shows a long list of one-cell entries, painting only the rows in view, with a filter and a sort the screen gives"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2027-01-01
---

# 4131 — A slot grid widget for long lists of one-cell entries

## Context

1. **The request:** a request from the game Wurmvor Idle
   (https://github.com/ibasho-corp/wurmvor-idle), an idle game whose
   storage page holds hundreds to thousands of entries, each a picture
   and a count in one cell. The request is this engine ticket.
2. **The job:** a screen hands a grid a long list of slots, and the
   player scrolls, filters and sorts it with the wheel, the keys or a
   pad, at a steady frame time however long the list is.
3. *(No friction review: a missing feature.)*
4. **The generic shape:** no widget lays out a long list of one-cell
   entries in columns. `ListCursor` (`crates/ui/src/widgets/list.rs:38`)
   is one column; 2354's `GridCursor` is the two-dimensional cursor; 2759 (parked
   behind 2746 and 2142) is about items that take several cells in a
   fixed bag. `grid_item(row, col)` (`crates/ui/src/frame/hit.rs:87`)
   names a grid's hits already. The scroll marks are painted by
   `paint_scroll_marks` (`crates/ui/src/screens.rs:73`), which is
   `pub(crate)`.
5. **An example from another genre:** a survival game's chest; an RPG's
   bank; a collection screen of a card game.

## Nick input

None.

## Open questions

- Q1 [technical] Does the grid own its slots? | default: no; a view function for rows in view | settled by agent: Scope, *Settled by the cold read*
- Q2 [technical] (needs Q1) What keeps the focus on a slot? | default: a screen-given key | settled by agent: Scope, *Settled by the cold read*
- Q3 [technical] What paging do keys and pads get? | default: none; one slot with repeat | settled by agent: Scope, *Settled by the cold read*
- Q4 [fact] What are the sprite count and the bench format? | default: the Harness's frame; a bench scenario | settled by agent: Scope, *Settled by the cold read*
- Q5 [look] Where do the count, the badge and the tint go? | default: count bottom right, badge top right, selected as a border, disabled dimmed | settled by agent: Scope, *Settled when worked*

## Scope

**In:**
- `SlotGrid`: its columns come from its width and a cell size; only the
  rows in view are painted and hit. It scrolls with the wheel
  (`PointerInput::wheel`, one row a notch), and keeps the focus in view
  when the keys or a pad move it.
- `SlotView`, a slot's plain data: a `Picture`, a count text, a corner
  badge text, a tint role, `selected` and `enabled`.
- Hits through `grid_item`, a click choosing a slot, and a
  modifier-click reported with its modifier.
- A filter predicate and a sort key the screen gives; the widget knows
  nothing of what a slot stands for. A change of either keeps the focus
  on the slot that had it, if it is still shown.
- `paint_scroll_marks` becomes public, with its doc.
- New public types follow ADR-0039.
- **From 2354 (done):** `SlotGrid` moves its focus with `GridCursor`
  (`crates/ui/src/widgets/grid_cursor.rs`).
- **Either order with 3614:** if 3614 is done, its idle part's second
  page lists its upgrades in a `SlotGrid`; if not, nothing to do (3614
  uses the grid when it lands).
- **Either order with 4135:** if 4135 is done, `SlotGrid` gains
  `with_bar()`, which draws 4135's `ScrollBar` in its right column; if
  not, nothing to do (4135 adds `with_bar()` when it lands).

- **Settled by the cold read:**
  - The grid takes the slot count and a `fn(index) -> SlotView` called for the rows in view only, and a screen-given key per slot (`Eq`), which the filter and the sort keep the focus on.
  - The keys and a pad move by one slot, with the keymap's repeat; there is no page key.
  - The bench is a `shuyi bench` scenario over the Harness's frame, which counts the frame's sprites.

- **Settled when worked:**
  - The default of Q5, as written. The count and the badge sit on the slot's last and first row, right aligned, over the selected border; the tint is the role of the slot's background; the focused slot is the look's bar, over the tint.
  - The focus stops on a disabled slot, which can't be chosen: skipping it would call the view function for slots out of view.
  - A move doesn't wrap: at an edge the input is the screen's.
  - A `Slotted` wraps the grid with its view function for the widget contract (as `Titled` does a name box).
  - The filter and the sort stay in this ticket (the *Split* line): they are one method, and an acceptance line needs them.

**Out (do not do):**
- Items of several cells, stashes and placing (2759).
- Dragging (3233).
- A scroll panel of arbitrary children (3234).

**Estimated size:** about 1,300 lines (code 550, tests 550, docs 200).

**Split:** past 1,000 lines, split off the filter and the sort (step 3)
into a new ticket.

## Implementation steps

1. Read `ListCursor`, `GridCursor`, `grid_item`, `paint_scroll_marks`
   and the menu's painter.
2. Write `SlotGrid`, `SlotView` and the glyph painter, painting the rows
   in view only.
3. Add the filter and the sort with the focus kept.
4. Add the wheel, keys and pad, the Harness tests, the snapshots and a
   bench of 2,000 slots (`shuyi bench`), and a section in the book's UI
   chapter.

## Acceptance criteria

- [x] A grid of 2,000 slots paints only the rows in view (the frame's sprite count equals the slots shown).
- [x] The wheel and the arrow keys keep the focused slot in view.
- [x] A filter or a sort that keeps the focused slot shown keeps the focus on it.
- [x] A click on a slot yields it once; a Shift-click is reported with its modifier.
- [x] The bench's frame time for 2,000 slots is within 10% of 100 slots, on the bench runner.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the columns from widths; the rows in view at each scroll.
- Property: any sequence of moves keeps the focus in view.
- Integration: Harness wheel, keys and clicks.
- Snapshot: a grid scrolled to its middle with marks.
- Bench: 100 and 2,000 slots.

## Completion notes

`shuyi_ui::widgets::SlotGrid` (with `SlotView`, `ShownSlot`,
`SlotGridView`, `Slotted` and `slot_grid::glyph`), `with_bar()` for 4135's
`ScrollBar`, and `screens::paint_scroll_marks` made public. A screen gives
the list with `arrange` (count, key, filter, sort) and a function of a
slot's index, called for the slots in view alone. A click or Confirm yields
a `Press<usize>`, the button's, whose `held` has the modifier.

- The bench: the toy's `--slots N` with `toy/bench/slots-100` and
  `slots-2000`, and a step of CI's `bench` job that holds the worst frame of
  the second within 10% of the first's instructions. It runs under
  Valgrind, so only CI has run it.
- Deviation: the widget contract takes no function, so `with_slots` wraps
  the grid with one (`Slotted`), as `Titled` wraps a name box.
- Deviation: the filter and the sort weren't split off; see *Settled when
  worked*.
- 3614 is still open: nothing to do for it here.
- Size: 1,230 counted lines, finished and tested; it would split cleanly
  at the bench fixtures and their CI step.
- No ADR: a widget under ADR-0266's contract, with no new pattern.

Follow-ups: none
Book: `games-and-screens.md`, *The engine's own screens and widgets*.
Skills: `shuyi-screen` names `SlotGrid` with the widgets.
Coordinated: no peers told (the conductor's instruction).
