---
id: "3297"
title: "The menu's text look: a menu drawn in text runs, off the cell grid"
type: feature
milestone: After MVP
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: ["2334"]
nick_input: none
completed: 2026-12-13
---

# 3297 — The menu's text look: a menu drawn in text runs, off the cell grid

## Context

Split from 2334 by its size clause. **From 2334 (done):** fonts by id
(`GameData::fonts`), the layout (`shuyi_ui::frame::text`) and text runs
in the frame (`GlyphBuffer::add_text`). ADR-0178 §1 lets an engine widget
be drawn off the grid; each widget has a glyph look painting a plain-data
view, and `crates/ui/src/widgets/menu/glyph.rs` says "Another look is
another `paint` of the same view (game ADR-0054)". This ticket adds the
menu's second look, in pixels. Engine screens keep the glyph look.

**From 3296 (done):** `GlyphBuffer::add_text_in` draws a run clipped to
a rectangle, and `widgets::TextLabel` draws a label in one (its outline
and shadow inside it): a row whose label must not spill past the box
can use either.

## Nick input

None.

## Scope

**In:**

- `widgets::menu::text` (`crates/ui/src/widgets/menu/text.rs`), beside
  `menu::glyph`. It draws the same `MenuView` in pixels, with the face of
  `style.font` from `ctx.game.fonts()`; `style` gives the font, the
  outline, the shadow and the layer, and the look sets each run's colour,
  width and alignment:
  - `size(ctx, view, style: &TextStyle) -> (i32, i32)`: the widest label
    with its suffix, or note, plus 4 pixels on each side, by one
    `line_height` per shown item plus 4 pixels above and below, plus one
    line for the note when any item has one. As in the glyph look, it
    doesn't change as the focus moves or the menu scrolls. A font the
    table lacks gives `(0, 0)`;
  - `paint(ctx, view, buf, at: (i32, i32), style: &TextStyle)`, which
    draws nothing for a font the table lacks:
    - a `Panel` rectangle (an `Overlay` in `style.layer`) of that size
      behind it;
    - each shown item a run in `Text`, or `TextDim` when disabled, and its
      suffix a second run 4 pixels after it, in `glyph::suffix_color`,
      each run clipped to the box (`GlyphBuffer::add_text_in`);
    - the focused item's row (the box's width by one line) a `Focus` bar
      (the `Border` colour for a disabled one), with its runs in `Panel`,
      as in the glyph look;
    - a two-pixel `Text` bar along the box's top or bottom edge where
      items are scrolled out (`more_above`, `more_below`), in the
      padding, clear of the runs;
    - the focused item's note in a run under the items.
- **From 2405 (done):** `menu::text::paint` records the same hits as
  `menu::glyph::paint` (`crates/ui/src/frame/hit.rs`): its box as
  `Hit::AREA`, then each shown item's row (its pixel rectangle) as the
  item's index, under the view's `widget` key (`MenuView::widget`), with
  a test that `GlyphBuffer::hit_at` on a row's pixel gives its item.
- **Either order with 2355:** if 2355 is done, `menu::text::paint`
  paints a `MenuView` with `active: false` with no `Focus` bar and no
  note, as the glyph look does, and `size` doesn't change with it; if
  not, 2355 does it when it adds `active`.
- **Either order with 2338:** if 2338 is done and the game has a panel
  frame (`Ctx::panel_frame(BoxStyle::Single)`), the text look draws it
  over its `Panel` rectangle with `GlyphBuffer::nine_slice`, in
  `style.layer`, before the items. If not, it is a plain rectangle, and
  2338 adds the frame when it lands.

**Out (do not do):**

- changing the look of any engine screen, or the game's;
- anything 2334's **Out** lists.

## Implementation steps

1. Read `crates/ui/src/widgets/menu/glyph.rs`, its tests and
   `crates/ui/src/frame/text.rs`.
2. Write `menu::text` with its snapshot tests, on the tests' font
   (`crates/ui/src/frame/text/test_font.rs`) in the toy's `fonts`.
3. Record the hits, with their test.
4. The either-order parts whose tickets are done.
5. A reference PNG of the look (`frame-png`, as
   `insta::assert_binary_snapshot!`).
6. Run the gates.

## Acceptance criteria

- [x] The menu's text look has a snapshot and a reference PNG, and the
      glyph look's snapshots don't change.
- [x] `hit_at` on a row's pixel gives its item.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `size` with and without a note, scrolled, and with a font the
  table lacks.
- Snapshot / integration: the look's snapshot (focused, disabled,
  scrolled), the hits, and its reference PNG.

## Completion notes

- `widgets::menu::text` (`crates/ui/src/widgets/menu/text.rs`): `size`
  and `paint` as the scope says, with the hits of the glyph look in
  pixels (the box as `Hit::AREA`, each row shown as its item). Tests in
  `menu/text/tests.rs`: `size` with and without a note, scrolled and
  with a font the table lacks; two look snapshots (focused, disabled,
  suffixes, a note; a focused disabled item, scrolled); the hits; the
  suffix's colours and place.
- The reference PNG is `frame_png::tests::the_menus_text_look_matches_its_reference`
  in `shuyi-cli` (`menu_text_look.png`), in a palette of its own: the
  toy's is shades of one colour, which shows nothing of the look.
- Settled by agent, written into the scope: the gap between a label and
  its suffix is 4 pixels (the padding); the focused row's bar is the
  box's full width by one line, as is its hit area; the scroll bars lie
  in the top and bottom padding, so they never cover a run; each run is
  clipped to the box. Every rectangle (the panel, the focus bar, the
  scroll bars) is drawn before every run, so no bar covers a run's
  shadow or outline that reaches past its row (CodeRabbit on #931). Widths come from `text::measure`, so an outline
  or a shadow in `style` widens the box.
- The either-order parts: 2355 and 2338 are open, so the look has no
  `active` and draws a plain rectangle. Their clauses now say
  "**From 3297 (done):**" and do it.
- Docs: the book's *The frame and skins* says the menu has a text look;
  `MenuView`'s doc names both looks.
- Follow-ups: none
- Coordinated: told the 12 sessions `cargo xtask tickets peers` listed (3952, 2420, 2644, 3785, 3773, 2177, 3819, 2179, 3790, 3781, 3371, 3787), late: after the code was written, before the push. None works in `widgets/menu` or `frame_png`.
- Breaking: none. An addition: `shuyi_ui::widgets::menu::text::{size, paint}`.
- Book: `site/content/learn/book/frame-and-skins.md` names the new look.
- Skills: none, no schema, template, format or problem code changed.
