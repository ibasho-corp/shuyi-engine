---
id: "4135"
title: "A scroll bar widget: a track, a thumb the pointer drags, arrows that step and a click on the track that pages"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-31
---

# 4135 — A scroll bar widget

## Context

1. **The request:** a request from the game Wurmvor Idle
   (https://github.com/ibasho-corp/wurmvor-idle), an idle game played
   with the pointer alone, as its owner decided (the game's pull request
   https://github.com/ibasho-corp/wurmvor-idle/pull/18, "Mouse only: no
   keyboard shortcuts"), whose pages hold lists and grids longer than
   the screen. Until this lands it draws a scroll bar beside each with
   hits of its own. The request is this engine ticket.
2. **The job:** a player who can't use a wheel or keys (a touch screen,
   a trackpad without scrolling, a mouse alone) sees how long a list is
   and where they are in it, and moves through it by dragging, stepping
   and paging with clicks.
3. *(No friction review: a missing feature.)*
4. **The generic shape:** the engine's long lists scroll by the keys,
   by the focus and by the wheel only. `ListCursor` keeps the focus in
   view (`crates/ui/src/widgets/list.rs`), `paint_scroll_marks`
   (`crates/ui/src/screens.rs`, about line 73) draws `▲` and `▼` where
   more is above or below, and 2409 (done) made the wheel scroll a list
   (`PointerInput::wheel`). 2409's Out left "Scroll bars and a click on
   a scroll mark" to 3234, whose `ScrollPanel` scrolls by the wheel and
   the focus and shows the same marks: it plans no bar. 3233 makes a
   `ScrollPanel`'s content follow a drag, not a bar's thumb. 4131's slot
   grid scrolls by the wheel and the keys. So no ticket plans a bar. A
   bar needs no layout of its own: given how many rows there are, how
   many show and the first shown, it says where its thumb is and what a
   click or a drag makes the first row.
5. **An example from another genre:** a city builder's list of
   buildings, a card game's collection, a chat log, a long credits or
   help page read with the mouse.

Amended 2026-12-22 (audit): says where the thumb is drawn for a given
first row, so that a dragged thumb stays under the pointer.

## Nick input

None.

## Open questions

- Q1 [technical] Is the bar a widget of its own or part of each list? | default: its own plain-data widget, which a list, a grid or a panel places beside itself | settled by agent: Scope, *Settled when written*
- Q2 [technical] How is the thumb dragged before 3233 lands? | default: from the held press (`PointerInput::pressed`, `down_at`, `at`, `released`), which exist | settled by doc: `crates/ui/src/input/pointer.rs`
- Q3 [look] How is the bar drawn in the glyph skin? | default: a column of `│` for the track, `█` for the thumb, `▲` and `▼` at its ends, in the panel's roles, the thumb in the focus role while held | settled by agent: taken as written; an arrow that can't move is dim, or `·` where colour alone may not show
- Q4 [technical] How small may the thumb be? | default: one cell, at least | settled by agent: Scope, *Settled when written*
- Q5 [technical] Where does a drag's state live between frames? | default: in the `ScrollBar`, which the screen keeps | settled by agent: Scope, *Settled when written*
- Q6 [technical] How does the thumb's cell map to the first row? | default: integer division, clamped | settled by agent: Scope, *Settled when written*

## Scope

**In:**
- `ScrollBar` in `crates/ui/src/widgets/scroll_bar.rs`: built from
  `total` rows, `shown` rows and the `first` row shown, with
  `ScrollBar::new(total, shown)` and `with_first`. It owns no list: the
  screen hands it the numbers each frame and reads back the first row.
- Its plain-data view, `ScrollBarView`: the thumb's start and length in
  track cells (one cell at least), whether each arrow can move, and
  whether the thumb is hovered or held. A glyph painter draws it in a
  given column `Rect` and records hits under the bar's `WidgetKey`: the
  up arrow, the track above the thumb, the thumb, the track below, the
  down arrow.
- `ScrollBar::point(pointer) -> Option<usize>`, the new first row: an
  arrow steps one row; a click on the track pages by `shown` rows
  towards the click; a press on the thumb drags it, the first row
  following the pointer's row until the release; the wheel over the
  bar scrolls one row a notch. The first row is clamped to
  `0..=total - shown`. A bar whose rows all show draws its track alone
  and takes nothing.
- The bar takes no keys and no focus: the list beside it keeps its keys
  and its focus (ADR-0134: the pointer beside the keys).
- Public types follow ADR-0039: `ScrollBar` is built with `new` and
  `with_` methods; `ScrollBarView` is `#[non_exhaustive]` plain data
  (kind 4) with a constructor for tests.
- **Either order with 3233:** if 3233 is done, the thumb is a
  `Hit::draggable` and follows `PointerInput::drag`; if not, follow the
  held press from `down_at` and `at` here, and 3233 moves the thumb onto
  its drag when it lands.
- **Either order with 3234:** if 3234 is done, `ScrollPanel` gains
  `with_bar()`, which draws a `ScrollBar` in its right column beside the
  child; if not, nothing to do (3234 offers the bar when it lands).
- **Either order with 4131:** if 4131 is done, `SlotGrid` gains
  `with_bar()`, a `ScrollBar` in its right column; if not, nothing to do
  (4131 offers the bar when it lands).
- **From 3230 (done, ADR-0266):** `ScrollBar` implements its widget
  contract.
- **From 2431 (done):** a held press on an arrow or on the track repeats
  its step by the pointer's repeat: the bar steps on `pointer.pressed`,
  then `PointerInput::repeats` more times each frame (a count, 0 or 1 in
  a frame on time), which the reader gives while the press stays on the
  hit area it began on.

- **Settled when written:**
  - The bar is a widget of its own over three numbers, so a list, a
    grid, a scroll panel or a game's own page place the same bar.
  - The thumb is one cell long at least, and its length is
    `track * shown / total` rounded up, in integers.
  - The screen keeps its `ScrollBar` between frames and sets its
    numbers each frame (`set_rows(total, shown)`, `with_first`); the bar
    holds a drag's grab offset (the thumb cell the press began on) while
    the press is held.
  - While dragging, the first row is
    `(thumb_start * (total - shown)) / (track - thumb_len)`, in
    integers, clamped; with `track == thumb_len` it is 0.
  - The thumb is drawn at
    `first * (track - thumb_len) / (total - shown)` rounded **up**, and
    at 0 when nothing is hidden. Rounded down, it would sit a cell above
    the pointer that drags it: 100 rows, 10 shown and a track of 8 give a
    thumb of 1, 90 hidden rows and 7 steps; a drag to cell 3 makes the
    first row 270 / 7 = 38, and 38 * 7 / 90 is 2.95. Rounding up undoes
    the drag's rounding down exactly while at least as many rows are
    hidden as the track has steps. With fewer, the thumb snaps to the
    nearest cell a row gives.
  - So on a long list the thumb leaves the top cell at first row 1, and
    may reach the last cell with rows still hidden. That is meant: the
    arrows say whether there is more.
  - The products are worked in 64 bits, so a long list can't overflow.
  - A click on the track pages by `shown` rows, as a desktop toolkit's
    does; holding the press repeats the page by `PointerInput::repeats`
    (from 2431, done).

**Out (do not do):**
- A bar across, for a panel scrolled sideways: a follow-up if a game
  asks.
- Putting the bar on the engine's own menus and screens (the level
  select, the options): they show every row or the marks, and scroll by
  the wheel.
- Layout (2329): the screen gives the bar its column.
- A smooth scroll by pixels: rows only.
- On the web, a thumb let go outside the page: the browser sends that
  release to no canvas today (4612 does it).

**Estimated size:** about 800 lines (code 350, tests 300, docs 150).

## Implementation steps

1. Read `crates/ui/src/widgets/list.rs` (`ListCursor`), `menu.rs` and its
   `glyph` and `pointer_tests`, `crates/ui/src/screens.rs`
   (`paint_scroll_marks`), `crates/ui/src/input/pointer.rs`, 3233, 3234
   and 4131.
2. Write `ScrollBar`, its view and `point`.
3. Write its glyph painter and hits.
4. Harness tests on a fixture screen with a long list beside a bar,
   snapshots, and a section in the book's UI chapter.

## Acceptance criteria

- [x] On a list of 100 rows with 10 shown, a click on the down arrow makes the first row 1; a click on the track below the thumb makes it 10; a drag of the thumb to the track's last cell makes it 90.
- [x] While `total - shown >= track - thumb_len`, a drag to any cell the
      thumb can start at paints the thumb at that cell; a first row of 0
      paints it at the track's top and one of `total - shown` at its end
      (a property test).
- [x] The first row never goes below 0 nor above `total - shown` by any click, drag or wheel (a property test).
- [x] A list whose rows all show paints a track alone and ignores clicks on it.
- [x] The thumb is one cell long at least on a list of 10,000 rows.
- [x] The list's keys and focus behave as before beside a bar (an existing list's Harness test passes with a bar added).
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the thumb's start and length at each first row; `point` for
  each hit.
- Property: the first row stays in range for any sequence of clicks,
  drags and wheel notches; the drag and the drawing agree on the cell.
- Integration (Harness): clicks and a drag on a fixture's bar.
- Snapshot: a bar at the top, the middle and the end of a list.

## Completion notes

- `ScrollBar`, `ScrollBarView` and `ScrollPart` in `widgets/scroll_bar.rs`,
  with its glyph painter and widget contract. `ScrollPart` and
  `ScrollBarView::hit` are beyond the Scope, so that a skin of a game's own
  can record the bar's hit areas.
- It is built `ScrollBar::new(total).with_shown(shown)`, not the Scope's
  `new(total, shown)`: two numbers side by side can be swapped unseen
  (ADR-0151, which the `api` job holds).
- `view` takes the column's height, which the thumb's place depends on. A
  column under 3 cells is a track alone. A hit's item carries the part and
  the track's length, which a drag needs.
- A thumb pressed and not moved moves nothing. A drag to the track's end
  always reaches the last row.
- 3233, 3234 and 4131 are not done: the thumb follows the held press, and
  `ScrollPanel` and `SlotGrid` offer the bar when they land.
- The chapter only names `ScrollBar` among the engine's widgets: the page is at
  its word cap (`tools/book-budget.ron`). The widget's rustdoc says how to use it.
- Skills: no change; no schema, template, format or problem code changed.

Follow-ups: none
