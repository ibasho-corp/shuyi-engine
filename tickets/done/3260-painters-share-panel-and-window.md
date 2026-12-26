---
id: "3260"
title: "The screens' glyph painters share the panel, a focus bar, Rect::centered_in and one scroll window"
type: infra
milestone: After MVP
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-11-29
---

# 3260 — The screens' glyph painters share the panel, a focus bar, `Rect::centered_in` and one scroll window

## Context

The redundancy sweep of 2026-11-28 found that the engine's screen and
widget painters hand-draw what `GlyphBuffer::panel` and
`ListCursor::window_by_heights` already do:

- **Hand-drawn boxes.** Seven production `draw_box`, fill and title
  sites outside `frame/`: `screens/profiles/glyph.rs` ×2,
  `widgets/ask/glyph.rs`, `widgets/name_entry/glyph.rs`,
  `dialogue/text_box/glyph.rs` and `debug/glyph.rs` ×2.
- **The focus bar.** The focused `' label '` bar is written at about 7
  sites: `options/glyph.rs` 187, `profiles` 122 and 151,
  `key_bindings/glyph.rs` 319, `ask` 76, `name_entry` 74 and the
  preview.
- **Centring.** Centring is hand-written in `profiles`' `middle()` and
  in `ask`. `name_entry/glyph.rs:17` has a private `centred_in`. The
  game's sweep (game#1397) counted 20 copies of the same `centred_in`
  in the game.
- **Scroll windows.** A "keep the focus in view" window is computed
  three more times:
  - options' `first_shown` (about 96–105);
  - the dialogue preview's `first_shown` (about 199–213);
  - key_bindings' `Scroll`, `scroll` and `shown` (about 224–279);

  beside `ListCursor::window_by_heights` (`widgets/list.rs:164`).

About 115 lines go. More valuable: 2338 (picture frames), 2371 (one-bit
looks) and 2409 (pointer input) each edit these painters. After this
ticket each of them changes one place, not seven.

## Nick input

None.

## Scope

**In:**
- **Painters call `buf.panel(rect, &PanelLook, title)`** in place of
  hand-drawn boxes, where the cells come out the same.
- **`bar_label`**, a helper for the focused label bar.
- **`Rect::centered_in(outer, w, h)`**, public and additive. The game's
  copies can use it.
- **A stateless `window_for(heights, focus, room, scroll)`** pulled out
  of `ListCursor::window_by_heights`, which keeps its behaviour. Options
  and key_bindings use it (key_bindings with its group gaps as heights).
  So does one scroll-marks painter.
- **Behaviour:** none. Every glyph snapshot stays byte-equal. A site
  whose cells would change keeps its own code.
- **Either order with 2338 and 2371:** if they are done, move whatever
  they added at these sites onto the shared helpers. If not, nothing to
  do (they call the helpers, as their own clauses say). **From 2409
  (done):** it added hit areas at these sites (the options rows and
  their arrows, the question's box and answers, the name grid's cells,
  the layout picker's panels): they move onto the helpers with the rest,
  each `hit_at` test unchanged.
- **From 2418 (done):** it added hit areas to the profiles and key
  bindings painters, at each painter's own code: move them onto the
  helpers with the rest, each `hit_at` test unchanged.

**Out (do not do):**
- Moving profiles' `paint_actions` onto `menu::glyph::paint_with`: its
  padding differs, so its snapshot would change.
- The dialogue preview's upward fill. Its rule differs, so it keeps
  `first_shown`.

**Estimated size:** about 450 lines changed (about 280 removed, 170
added).

## Implementation steps

1. Add `Rect::centred_in` and `bar_label` with unit tests.
2. Replace the box, bar and centring sites, one screen at a time, with
   the snapshots green.
3. Extract `window_for`, then move options and key_bindings onto it.

## Acceptance criteria

- [x] Every glyph snapshot in `crates/ui` is unchanged (`git diff
      --exit-code` on the snapshot files after the tests).
- [x] `grep -rn "draw_box" crates/ui/src --include=*.rs` finds no call
      outside `frame/`, apart from sites the completion notes list with
      their reason.
- [x] `window_by_heights`' unit tests pass unchanged.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `centered_in` (odd and even sizes, larger than the outer),
  `bar_label`, and `window_for` against `window_by_heights` on the same
  cases.
- The snapshots are the regression suite.

## Completion notes

What was done:

- **New helpers, all additive.**
  - `Rect::centered_in(outer, w, h)`. A box larger than `outer` hangs
    out of it on each side.
  - `GlyphBuffer::bar_label(x, y, label, fg, bar)`. It returns the cells
    written, as `print` does.
  - `widgets::list::window_for(heights, focus, room, scroll, first)`.
    `ListCursor::window_by_heights` now calls it and keeps its window in
    the cursor.
  - A crate-private `screens::paint_scroll_marks` for the `▲`/`▼`
    marks.
- **Boxes.** Eight sites now call `buf.panel`: profiles (×2), the
  question, the name boxes, the text box, the debug camera (×2), and
  the run's pause and end dialogs (`screens/run/glyph.rs`, which the
  sweep missed). The text box sets its speaker's name one cell further in
  than a panel's title, so it calls `panel` with no title and prints the
  name itself. `grep -rn "draw_box" crates/ui/src --include=*.rs` finds
  no call outside `frame/`.
- **Focus bars.** `bar_label` paints the focused label at options,
  profiles (×2), key bindings' Restore defaults and its switch, the
  question's answers, the name grid's cells and the preview's tabs.
- **Centring.** Profiles' `middle()`, the question's box, the run
  dialogs' box and the name boxes' text and grid rows use
  `Rect::centered_in`. The name boxes' private `centred_in` is now
  `text_x`, a one-line call to it.
- **Scroll windows.** Options (`shown`) and key bindings (`window`, in
  place of its `Scroll`, `scroll` and the move in `shown`) call
  `window_for` with one line per console row. For key bindings, that
  includes the blank rows between groups. Both paint their marks with
  `paint_scroll_marks`. The dialogue preview keeps its `first_shown`, as
  **Out** says.
- **Hit areas** (2409, 2418) are recorded as before. Each `hit_at` test
  passes unchanged. The question records its box after the panel, not
  before; the cells are the same.
- **Snapshots:** every ui test passes and no snapshot file changed
  (`git status` after `cargo test -p shuyi-ui --all-features`).
  `window_by_heights`' own tests are unchanged and pass.
- Tests added: `centered_in_splits_what_is_left_the_odd_cell_right_and_below`,
  `a_bar_label_is_the_label_with_a_space_either_side_in_the_bar`,
  `window_for_is_window_by_heights_without_the_cursor` (every focus,
  down then up, both scroll rules, rooms 0–19, against the cursor), and
  `window_for_with_no_window_kept_puts_the_focus_on_the_last_row`, plus
  a doc test each.

Deviations:

- **`centered_in`, not `centred_in`.** ADR-0170 spells identifiers the
  US way, so the ticket's text was corrected before the code. Tickets
  2338 and 2371 name the new spelling.
- **`window_for` takes a fifth argument, `first`.** `Scroll::KeepInView`
  needs the window's last first row. A painter that keeps none passes 0.
  The ticket's four-argument form couldn't give the cursor's behaviour.
- **Key bindings' heights are one per console row**, not one per group
  with its gap. With a gap folded into the heading's height, a window
  whose top row is a heading (its gap hidden) would have moved by a row,
  and the snapshots would have changed.
- **A key bindings panel with no list rows** (the last inner row above
  the first list row) now puts its marks where the window rule says. The
  old rule moved the list one row further. No row shows in such a panel
  either way, and no test or snapshot has one.

Follow-ups: none

Behaviour: shuyi-ui: the profiles screen's panels and the name boxes now cut a title too long for the box with `…`, as every other `panel` does. Before, such a title ran over the border's right corner. A title that fits looks the same.

Book: the chapter "Frame and skins" (`site/content/learn/book/frame-and-skins.md`) names the three helpers.

Skills: none, no schema, template, format or problem code changed.

Game: nothing to adopt. The change is additive. The game's own `centred_in` copies (counted by game#1397, done; `gh search code --repo Zafnok/visions-of-shuyi 'fn centred_in'` finds `crates/ui/src/widgets/name_entry/playdate.rs`) keep working, and can call `Rect::centered_in` once the pin passes this change.

Nick input: none.
