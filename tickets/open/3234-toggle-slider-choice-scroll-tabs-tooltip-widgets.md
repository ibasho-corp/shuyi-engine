---
id: "3234"
title: Toggle, slider, choice, scroll panel, tab bar, tooltip and image are standalone widgets a screen places
type: feature
milestone: After MVP
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["3230"]
nick_input: none
completed:
---

# 3234 — Toggle, slider, choice, scroll panel, tab bar, tooltip and image are standalone widgets

## Context

A blind-spot audit of the engine (2026-11-23) found that the in-game UI
has menus, but not the basic controls other engines ship with. Godot,
Unity's UI Toolkit, Defold and egui all have a checkbox, a slider, a
drop-down or stepper, tabs, a scroll area and a tooltip.

What exists today, checked in the code:

- `crates/ui/src/widgets/` holds four widgets: `ask`, `list`
  (`ListCursor`), `menu` and `name_entry` (`widgets.rs`).
- A toggle, a choice and a volume slider exist only as kinds of an
  options row: `RowValue::Toggle`, `RowValue::Choice` and
  `RowValue::Volume` in `crates/ui/src/screens/options.rs` (from line
  103), with `fn` getters and setters over `Ctx`. Their stepping is
  private to that screen (`stepped`, `stepped_index`, `stepped_volume`),
  and so is their look (`volume_text` and `paint_row` in
  `screens/options/glyph.rs`). A screen other than Options, or a
  `.ui.ron`, can't place one.
- 2330's `.ui.ron` widget list is `Text`, `Menu`, `Meter`, `TitledBox`,
  `Question`, `TextBox` and `Slot`. A game's own control can only be a
  `Slot` closure.
- No ticket plans a scroll panel for any content. 2329's Out says
  "scrolling containers" and leaves menus to `ListCursor` (2307, done).
  2409's Out says scroll bars have no ticket. 3201's credits roll their
  own scroll.
- No ticket plans a tab bar, a tooltip or an image node. 2355's Out
  leaves shoulder buttons between tabs as "a follow-up if a game asks",
  because no `UiAction` exists for them (`crates/assets/src/keymap/action_set.rs`).
- `GlyphBuffer::blit` (`crates/ui/src/frame/glyph_buffer.rs`) copies a
  whole buffer, clipped to the target. It cannot copy a window of the
  source, which a scroll panel needs.

Games that would write these by hand: a farming game's shop with tabs
for seeds and tools, a settings sub-page of a platformer with a toggle
for screen shake, a puzzle game's help text longer than the screen, a
card game's tooltip on a card's keyword.

This ticket builds them on the widget contract of 3230, so layout
(2329), focus (2355), hits (2405), the look and the accessibility
description (2322, parked) see each one. A screen places them from Rust.
2330's `.ui.ron` gets a node for each, whichever ticket lands second.

Amended 2026-12-22 (audit): the look file (3235) and the `.ui.ron`
bindings, a ticket 3235 files, are now two things, and 4154's knob page
uses this `Slider`.

## Nick input

None.

## Scope

**In:**
- **Lifted out of the options screen**, in `crates/ui/src/widgets/`,
  each with a plain-data view and a glyph painter as `menu` and `ask`
  have:
  - `Toggle`: on or off. Left turns it off, Right on, Confirm flips it
    (today's `RowValue::Toggle` rule).
  - `Choice`: one of several values, given as text keys. Left and Right
    step and stop at the ends, Confirm goes round (today's
    `RowValue::Choice` rule, and `stepped`).
  - `Slider`: an `i32` value between a `min` and a `max`, moved by a
    `step` (Left and Right). The volume is a `Slider` from 0 to
    `MAX_VOLUME` by `VOLUME_STEP`. Its blocks are today's volume
    painter.
  - `OptionsScreen`'s rows build these widgets and draw them. Every
    snapshot of the options screen stays unchanged. `RowValue` keeps
    its constructors and fields, so no game changes (no break). The
    volume row's number box (`NumberBox`) stays in the options screen.
- **New widgets:**
  - `ScrollPanel`: one child laid out at its own height (2329's `Fit`)
    and shown through the panel's rectangle. The child is painted into a
    buffer of its own and copied in through a new
    `GlyphBuffer::blit_window(other, src: Rect, dest_x, dest_y)`, which
    copies only `src`. Its items and hits are offset and clipped the same
    way. When the focus moves to a child out of view, the panel scrolls
    it in (the `Scroll::KeepInView` rule of `ListCursor`). The pointer's
    wheel (`PointerInput::wheel`) scrolls it by one row per notch. It
    shows `▲` and `▼` marks when more is above or below.
  - `TabBar`: a row of tab names (text keys) and the page of the chosen
    tab. Left and Right on the bar change the tab. Two new `UiAction`s,
    `PrevPage` and `NextPage` (shoulder buttons), change it from
    anywhere on the screen. As ADR-0036 says, a new `UiAction` stays
    out of `UiAction::ALL`, so no keymap file must name it. A click on a
    tab chooses it (a `Hit` per tab).
  - `Tooltip`: a text key on any widget. It shows beside the widget
    while the widget has the focus or the pointer is over it, after a
    delay counted in frames (no clock). It stays on the screen, by
    4133's placement beside a hit (done, `widgets/popup.rs`), not a second
    one. The same rule works with a pad and with a mouse.
  - `Image`: a picture from the game, named by text in the file. It is
    resolved through a new `GameData::ui_image(&self, name: &str) ->
    Option<UiImage>` (an `ImageId` and its source rectangle), with a
    default of `None`. An unknown name is an error from `shuyi check`.
    It measures as its picture's size and is drawn as an `Item::Sprite`.
- **Either order with 2330:** if 2330 is done, add the nodes below and
  `DocScreen::set_value` here. If not, 2330 adds them, and the criteria
  that name a `.ui.ron` move to it.
- **`.ui.ron` nodes** (with 2330 done) in 2330's format: `Toggle`, `Choice`, `Slider`,
  `ScrollPanel(child)`, `TabBar(tabs: [(label, page)])`, `Image(name)`,
  and an optional `tip: "text.key"` on any widget node. A value comes
  from the game's code through `DocScreen` by the node's `id` (a
  `set_value` beside 2330's `set_arg`). A change comes back in the
  `ScreenResult` as `(id, value)`. Every label is a text key, and no
  field names a key (AGENTS.md rule 8).
- Each widget implements all of 3230's contract (measure, input, focus,
  paint, hits, describe). Its description gives its role: a toggle a
  check box, a slider a slider with its value.
- Every new public type follows ADR-0039: `#[non_exhaustive]` with a
  constructor, since each may grow fields. `UiAction` is already
  `#[non_exhaustive]`, so its two new variants are additive.
- **Either order with 3233:** if 3233 is done, carry its drag on the
  options screen's volume row over to the `Slider` this ticket lifts,
  and build the scroll panel's bar drag (if it draws a bar) on
  `PointerInput::drag`; if not, nothing to do (3233 puts the drag on the
  `Slider`, and on the scroll panel's bar if it draws one).
- **Either order with 4135:** if 4135 is done, `ScrollPanel` gains
  `with_bar()`, which draws 4135's `ScrollBar` in its right column
  beside the child; if not, nothing to do (4135 adds `with_bar()` when it
  lands).
- **Either order with 4134:** if 4134 is done, the options screen's
  volume row opens its box, holding the volume with its pointer hits,
  from the `Slider`'s click as 4134 does from `OptionsScreen::point`;
  if not, nothing to do (4134 builds that on the `Slider` when it
  lands).
- **Either order with 3235:** if 3235 is done, each new widget's painter
  takes its look from the look file through its `WidgetLook`, with a
  snapshot under a test look; if not, nothing to do (3235 covers them in
  the look file). Binding the toggle, slider and choice nodes to a
  game's values is the ticket 3235 files. Either way
  `DocScreen::set_value` stays.
- **Either order with 4154:** if 4154 is done, the rows of its knob page
  become this ticket's `Slider`; if not, nothing to do (4154 uses the
  `Slider` when it lands).
- **From 2371 (done):** each new widget's painter takes a `WidgetLook`
  (`PaintCtx::look` through the contract) and has a one-bit snapshot.
  What can't be used shows the look's `off_mark`, not a colour alone
  (ADR-0289 §4).
- **From 2409 (done):** the options screen's pointer handling of its
  rows (`OptionsScreen::point`: a row clicked does what Confirm does,
  its `◄` and `►` what Left and Right do, hits `grid_item(i, 0..=2)`)
  moves into `Toggle`, `Choice` and `Slider`, with its tests
  (`screens/options/pointer_tests.rs`, `tests/it/pointer_screens.rs`)
  unchanged.

- **Either order with 4132:** if 4132 is done, its `GlyphBuffer::blit_window` is there, written to this ticket's name and signature: use it; if not, write it here, and 4132 uses this one when it lands.

**Out (do not do):**
- The widget contract itself: 3230.
- Dragging and drop targets: 3233 (see the clause above).
- Bindings to game data, visibility rules and repeated rows in a
  `.ui.ron`: the ticket 3235 files; the look file: 3235.
- Text fields and the shared editing core: 3232.
- The options screen's typed number box (`NumberBox`): it stays as it
  is.
- 2314's enum rows: they build `RowValue::choice`, which stays and now
  draws a `Choice`. Nothing to settle between the two.
- 3201's credits: they roll with time, not with a scroll panel.
- The inventory's tabs of 2759 (parked): it may use `TabBar` once it is
  unparked.
- A drop-down list that opens over the screen: a `Choice` steps in place.
  Write a ticket when a game asks.
- A scroll bar to click and drag: 4135 (the clause above).

**Estimated size:** about 2,200 lines (code 1,100, tests 800, docs 300).

**Split:** past 1,000 lines, split off steps 5–7 (the scroll panel, the
tab bar and the tooltip, with their `.ui.ron` nodes and the two
`UiAction`s) into a new ticket, and keep the lifted toggle, choice and
slider and the image node here.

## Implementation steps

1. Read 3230's contract as it landed, 2329's `layout` module, 2330's
   `UiDoc` and `DocScreen` if it is done, and `widgets/menu.rs` with its `view.rs`
   and `glyph.rs`, which are the pattern for a widget.
2. Write `widgets/toggle.rs`, `widgets/choice.rs` and
   `widgets/slider.rs`. Each has its state, a view, a glyph painter and
   the contract. Move `stepped`, `stepped_index` and `stepped_volume`
   from `screens/options.rs`, and the volume painter (`volume_text` and
   the slider's part of `paint_row`) from `screens/options/glyph.rs`.
3. Make `OptionsScreen` rows build and draw these widgets. Run the
   options snapshots and tests (`screens/options/tests.rs`): none may
   change.
4. Write `widgets/image.rs`, `UiImage` and `GameData::ui_image`, and the
   `Image` node with its `shuyi check` error.
5. Write `GlyphBuffer::blit_window`, with its hits offset and clipped,
   then `widgets/scroll_panel.rs`: lay out the child at `Fit`, paint it
   into its own buffer, copy the window in, keep the focused child in
   view, scroll with the wheel and show the marks.
6. Add `UiAction::PrevPage` and `UiAction::NextPage` (the
   `input-actions` skill; outside `ALL`), then write
   `widgets/tab_bar.rs`.
7. Write `widgets/tooltip.rs`: the delay in frames, and 4133's placement
   and flip at the screen's edge.
8. With 2330 done, add the `.ui.ron` nodes to its format, `DocScreen::set_value`, and
   the `(id, value)` in its `ScreenResult`. Add one example screen in
   `examples/` that uses every new widget from a `.ui.ron`.
9. Re-export the widgets from `widgets.rs`, and update the docs that
   2330 and the widget pages name (the `document` skill).

## Acceptance criteria

- [ ] `Toggle`, `Choice`, `Slider`, `ScrollPanel`, `TabBar`, `Tooltip`
      and `Image` are public in `shuyi_ui::widgets`, and each implements
      3230's contract.
- [ ] Every snapshot of the options screen is unchanged, and
      `RowValue`'s constructors keep their signatures.
- [ ] A `Slider` from 0 to 100 by 5 at 100 stays at 100 on Right, and at
      0 stays at 0 on Left. A `Slider` from 0 to 10 by 3 at 9 goes to 10
      on Right (the max, not 12).
- [ ] A `Choice` at its last value stays there on Right, and goes to the
      first on Confirm.
- [ ] A `ScrollPanel` 5 rows high over a child 12 rows high shows rows
      0–4. When the focus moves to a widget on row 8, it shows rows 4–8.
      Two notches of the wheel down from the top show rows 2–6, and the
      wheel never scrolls past row 7 as the first row shown.
- [ ] `blit_window` copies only its source rectangle. A sprite or a hit
      that is half inside it is cut at the window's edge, and one fully
      outside is dropped.
- [ ] A `TabBar` of three tabs goes from the third tab to the first on
      `NextPage`, and from the first to the third on `PrevPage`. A click
      on the second tab chooses it.
- [ ] A game whose keymap maps no `PrevPage` or `NextPage` still loads
      its keymap file unchanged.
- [ ] A `Tooltip` shows after its delay in frames, and not before. One on
      a widget at the screen's right edge is drawn to its left, fully on
      the screen.
- [ ] An example screen shows every new widget, built in Rust.
- [ ] With 2330 done: an `Image` node with a name `GameData::ui_image`
      doesn't know fails `shuyi check`, naming the file and the node path,
      and the example's screen is built from a `.ui.ron` that passes it.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: each widget's actions (Left, Right, Confirm, the page actions);
  `blit_window` at each edge, with sprites, painted pictures and hits;
  the tooltip's placement at all four edges; each new `.ui.ron` node's
  parse and its errors.
- Property: for any child height, panel height, focus and number of
  notches, the focused child is in view after the move and the first row
  shown is between 0 and child height minus panel height. For any
  slider's `min`, `max`, `step` and actions, the value stays between
  `min` and `max`.
- Snapshot / integration: the options screen's snapshots unchanged; a
  snapshot of each new widget's glyph look; a harness test that drives
  the example screen by actions only (tabs, a toggle, the slider, a
  scroll) and reads its `ScreenResult`; a harness test of the same screen
  by the pointer.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
