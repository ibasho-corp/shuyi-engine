---
id: "4652"
title: "A list of rows with aligned columns and a heading, measured in cells"
type: feature
milestone: After MVP
tier: 0
model: sonnet-5.6 / gpt-6.1-terra
effort: high
status: done
blocked_by: ["4651"]
nick_input: none
completed: 2027-01-01
touches: ["crates/ui/src/widgets.rs", "crates/ui/src/widgets/pen.rs", "crates/ui/src/widgets/text_columns.rs", "crates/ui/src/widgets/text_columns/", "skills/shuyi-screen/SKILL.md", "site/content/learn/book/frame-and-skins.md"]
---

# 4652 — A list of rows with aligned columns and a heading, measured in cells

## Context

Found by an audit of the game's code on 2026-12-31, read at the game's `main`
`d3f0d2e92`, which builds on engine 0.1.0. Line counts leave out blank lines
and comments.

1. **The game ticket:** none yet. The game's follow-up deletes its copies
   once its pin has this.
2. **The job in one sentence:** a screen shows rows of a few facts each, the
   facts lined up under their headings, with one row in focus.
3. **The friction numbers:** no friction review. The game places each column
   by a constant and prints it by hand, in about eight painters: the save
   list, the save import list, the results tally, the preparations lists and
   both shops among them (`crates/ui/src/screens/save/glyph.rs`,
   `save_import/glyph.rs`, `results/glyph.rs`, `preparations/glyph.rs`,
   `battle/glyph/shop.rs`, `battle/playdate/shop.rs`). The audit estimates 230
   to 280 net lines gone. Other places line text up with `format!("{x:<9}")`,
   which counts characters: a wide character takes two cells, so a
   Chinese row is out of line.
4. **The generic shape:** columns with a width and a side, over rows of text.
   `ListCursor` and `Menu` (`crates/ui/src/widgets/`) move the focus and scroll,
   and a `MenuItem` has a label and one suffix. Nothing lines up more than that.
   `Table` in `shuyi-assets` is a file of data rows, so this takes another
   name.
5. **An example from a game that isn't tactics:** a racing game's results
   (place, name, time, gap).

## Nick input

None.

## Scope

**In:**
- **`TextColumns`** (`crates/ui/src/widgets/text_columns.rs`): a list of `TextColumn`s, each
  a width (`Cells(n)`, `Fit` its longest text, or `Fill` the room left), a
  side (left or right) and an optional heading. `TextColumns::measure(rows, width,
  widths)` gives each column's place, counting cells with `CellWidths`. When
  the room is too small, the `Fill` columns give way first, then the last
  `Fit` ones, and text is cut with `cut`.
- **`TextColumnsView`**: the `TextColumns`, the `WidgetKey` its hits are recorded
  under (as `MenuView::widget`), the rows (each a list of `ColumnCell`s and
  `enabled`), the focused row if any, and the first row shown. A `ColumnCell`
  is a text and a `PenRole` (4651). A row may be one text across every
  column (an empty slot, an error).
- **Painting** through the pen: `PanelPen::columns(y, rows_shown, &view)`
  paints the heading, the rows, the focus bar and the scroll marks, in either
  look.
- **Input stays with `ListCursor` or `Menu`:** the view takes their focus and
  their window. Each row records a hit as a menu's rows do.
- **Either order with 3276:** if 3276 is done, its slots screen paints its rows
  with this, its snapshot unchanged or the change named in the notes; if not,
  3276 uses it when it lands.
- Additive only: no API break. The game's PR that moves the pin follows.

**Out (do not do):**
- Sorting, filtering or resizing by the player.
- A grid of one-cell entries: 4131.
- A picture in a cell: the painter draws it over the row, from the place
  `measure` gives.
- A node in `.ui.ron`: 4653 does it.

**Estimated size:** about 850 lines (code 350, tests 400, docs 100).

## Implementation steps

1. `measure`, as a pure function, with its property tests.
2. The view and its painting on the pen, in both looks.
3. The hits and the scroll marks.
4. The docs, and `skills/shuyi-screen`.

## Acceptance criteria

- [x] A list with wide characters lines up in cells.
- [x] One painter call gives the list in both looks.
- [x] A row that spans the columns, a disabled row and a focused row each have a snapshot.
- [x] Clicking a row gives the same index as moving the focus to it.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: each width kind; the order in which columns give way; an empty list.
- Property: for any columns, rows and width, no two columns overlap and none
  leaves the width.
- Snapshot / integration: a results list in both looks, one row in wide text.

## Completion notes

`shuyi::ui::widgets` has `TextColumns`, `TextColumn`, `ColumnWidth`, `ColumnSide`, `ColumnPlace`, `ColumnRow`, `ColumnCell`, `TextColumnsView` and `PanelPen::columns`. No ADR: it is one more widget on ADR-0319's pen.

- `measure` takes the rows and the room. `Cells` columns, which the Scope's order didn't cover, give way last, from the last, so no column ever leaves the room.
- The scroll marks are in the free column right of the inside, `▲` on the heading row if there is one. With no heading and one row shown, `▼` covers `▲`.
- A `Menu` of one item for each row moves the focus; `Menu::point` takes the rows' hits.
- A cell of role `Off` in an enabled row has the look's mark before it, as the pen's `text` does. A disabled row has one mark, in the first column.
- `pen.rs` got crate-private helpers (`unmarked`, `mark_off_row`, `margin_mark`, `row`); its painting is unchanged and its tests and snapshots pass.
- 3276 was not on `main`: 4656 moves its slots screen's rows.
- Guides: none, no new direction, game module or move.

No break.
Follow-ups: 4656
Coordinated: no peers told (the conductor's instruction)
