---
id: "4108"
title: "Every ready-made screen's layout holds as a property over console sizes and row counts, and Profiles and the layout picker no longer run off a small console"
type: bug
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4108 — Every ready-made screen's layout holds as a property over console sizes, and Profiles and the layout picker fit a small one

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (turn every bug we have ever fixed into a property test).

The Options panel's layout was fixed five times, each for one console
size and row count: 3210 and 3212 (rise only when the message wouldn't
fit, 22 to 25 lines on 100 by 32), 3225 (scroll at 30 lines), 3813 (the
title plate stays on screen) and game#1155 (the 48-cell small view).
Each left examples, not a property, and no screen under
`crates/ui/src/screens` has a proptest (`grep -rl proptest
crates/ui/src/screens` finds nothing).

The class is live in two screens. The first is Profiles.
`crates/ui/src/screens/profiles/glyph.rs:33` sets `PANEL_Y = 5`, and
line 49 builds `Rect::new(.., PANEL_Y, w, rows + 5)` with no clamp. The message goes at `panel.y + panel.h + 1`
and the help line at `height - 1`. With 3 rows (2 profiles and Add),
`h = 8` and the message lands on row 14: the help row of a 15-row
console. `examples/hello-grid/src/lib.rs:331` sets
`PLAYDATE_CONSOLE = ConsoleSpec::text(50, 15)`, and
`examples/hello-grid/src/screens.rs:97` opens `ProfilesScreen`, so
every 50 by 15 game that opens Profiles shows the overlap.

The second is the layout picker. `screens/layout_picker/glyph.rs` paints
each layout in a fixed panel of 76 by 13 cells (`PANEL_W`, `PANEL_H`)
from row 3, a row apart, with no clamp and no scroll. From those
constants (read, not run):

- on 48 by 24, `x` is `(48 - 76) / 2 = -14`: 14 columns are cut on each
  side, and the legend's text (panel column 62) starts on column 48, off
  the screen. The second panel spans rows 17 to 29 of 24, with the help
  line printed over it;
- on 100 by 32, a third layout, which the keymap file allows, starts on
  row 31, the help row: the focus sits on a panel the player can't see.

A first launch can't cancel this screen by a key. No example or template
here opens it, so the harm is to a game that does.

Key bindings already fits: its `Layout` narrows the panel and `window`
scrolls the rows (`screens/key_bindings/glyph.rs`), with tests at 48 by
24.

Options' `panel()` and `top_min()` (`crates/ui/src/screens/options/glyph.rs:106`)
are pure, so the property can call them directly. The dialogue
preview keeps its own 15-line copy of the scroll window, `first_shown`
(`crates/ui/src/dialogue/preview/glyph.rs:200`). The finder compared it
with `window_for(..).start` (`crates/ui/src/widgets/list.rs`) over
300,000 cases and found no difference, so it goes, under an equality
property.

Amended 2026-12-22 (audit): the layout picker gets a fix of its own, Key
bindings is no longer called a fixed panel, and Profiles keeps its first
row in the screen.

## Nick input

None.

## Scope

**In:**
- A `cfg(test)` module of layout properties over Options, Profiles, Key
  bindings and the layout picker.
- Profiles rises to its top and then scrolls, as Options does.
- The layout picker narrows its panels and scrolls them with the focus
  (step 4). With two layouts on 100 by 32 it is painted cell for cell as
  today.
- The dialogue preview's `first_shown` replaced by `window_for`.
- A source scan so a new screen's painter must join the property.
- A size floor for a screen that can't fit the generator's smallest
  consoles (20 by 8): a constant in the property, with what sets it. Key
  bindings' and the picker's are at or below 48 by 24.
- **From 2371 (done):** Options takes a `WidgetLook`
  (`paint_in_look`): generate `GLYPH` and `ONE_BIT` for it.
- **Either order with 4646:** if 4646 is done, generate the one-bit look
  of the other screens too, start from the small layout it gave the
  picker, and keep the size floors as it left them; if not, lay the picker
  out here (4646 builds on it, lowers the floors and widens the
  generator).
- **From 4643 (done):** the picker's layout of step 4 is there (`Places` in
  `layout_picker/glyph.rs`): narrowed panels, the legend under the keys or
  alone, the panels that fit from `window_for`, scroll marks and hit areas
  for the panels shown only, with tests on 40 by 20, 48 by 24 and 80 by 24.
  Put it under the property and keep what it holds. Profiles' help line may
  take two rows, its message still unclamped.
- **From 3293 (done):** the screens place their titled panels by
  `TitlePlate::rows_above` (`clear_of_plate` in `screens.rs`): generate a
  `TitlePlate` for the screens' plates and hold that rule, as
  `screens/plate_tests.rs` does for fixed reaches.
- **Either order with 4109:** if 4109 is done, add its options-row
  generator to this module's Options case; if not, nothing to do (4109
  adds its row property beside this module).
- **Either order with 4198:** if 4198 is done, Profiles keeps its first row
  in the screen, starts `window_for` from it, records its list with
  `GlyphBuffer::list_shown` and takes the wheel, as the other three screens
  do; if not, keep the first row in the screen all the same, and 4198 adds
  the wheel. A window that always starts from row 0 lets the pointer's
  hover drag the list.

**Out (do not do):**
- The label and arrow overflow inside Options' rows (4109).
- A grid cursor for Key bindings (2354).
- The one-bit look (2371, done; 4646).

**Estimated size:** about 1,300 lines (code 230, tests 970, docs 100).

**Split:** past 900 lines, split off Key bindings and the layout picker
(step 4, and steps 1 and 2 for those two screens) into a new ticket.

## Implementation steps

1. Add `crates/ui/src/screens/layout_props.rs` (`#[cfg(test)]`, declared
   in `screens.rs`). Generator: consoles `20..=200` by `8..=64`; `0..=60`
   rows with group starts; an optional `TitlePlate`; `1..=MAX_PROFILES`
   profiles; `1..=4` keyboard layouts; a focus index; an optional
   message. Paint Options, Profiles, Key bindings and the layout picker
   into a `GlyphBuffer`.
2. Properties, for each screen:
   - every border and label is inside the buffer, or the list scrolls
     and the focused row shows;
   - the message row is below the panel's bottom and above the help row;
   - a plate's top is `>= 0`;
   - Options' `y` never rises while its lines fit (3212), and never goes
     down as lines are added.
3. Fix Profiles (`profiles/glyph.rs`) the way Options does: the panel
   rises to a top minimum, then the rows scroll with the focus in view
   (`window_for` with `Scroll::KeepInView`), from a first row the screen
   keeps between frames.
4. Fix the layout picker (`layout_picker/glyph.rs`) with a `Layout`
   computed from the buffer's size, as `key_bindings/glyph.rs` does:
   - the panel is as wide as the console, up to 76 cells;
   - below 76 columns the legend goes under the keyboard picture, and
     the panel is as tall as both need. The picture needs a panel 47
     cells wide. Where the two don't fit, the picture is left out and
     the legend stays;
   - between the title and the help row it shows the panels that fit,
     from `window_for` with `Scroll::KeepInView` on the focused one, with
     `paint_scroll_marks` where more are hidden;
   - it records a hit area only for a panel shown, its item still the
     layout's place in `LayoutPickerView::layouts`.
5. Replace the dialogue preview's `first_shown` with
   `window_for(..).start`, and delete `first_shown` (about 15 lines). A
   proptest asserts the preview's first item equals the deleted
   function's answer, kept in the test as the oracle, over 10,000 cases.
6. Keep a `REGRESSIONS` table in the module, run as fixed cases: 22, 23,
   24 and 25 lines on 100 by 32 (3210, 3212); 30 lines (3225); the
   plates of 3813; the 48-cell small view (game#1155); 2 profiles on
   50 by 15; the picker with 2 layouts on 48 by 24 and with 3 on 100 by
   32.
7. Add a source-scan test: every `crates/ui/src/screens/*/glyph.rs` with
   a `fn paint` has an entry in the property's screen list.

## Acceptance criteria

- [ ] 2 profiles on 50 by 15: the message and the help line are on
      different rows, and the property passes over 256 cases per screen.
- [ ] The property fails on today's Profiles and on today's layout picker
      (checked before each fix).
- [ ] The picker with 2 layouts on 48 by 24, and with 3 on 100 by 32:
      whichever layout has the focus, its panel and its whole legend are
      on the screen above the help row, and no hit area belongs to a
      hidden panel. Its snapshots at 100 by 32 with 2 layouts are
      unchanged.
- [ ] Each size floor is a constant with a comment saying what sets it.
- [ ] The `REGRESSIONS` table's cases pass.
- [ ] `first_shown` is gone, and the preview's snapshots are unchanged.
- [ ] Guard (AGENTS.md rule 14): the layout property with its
      `REGRESSIONS` table, and the source scan that fails when a screen's
      `glyph.rs` paints and isn't in the property's list.
- [ ] The completion notes have a `Behaviour:` line for each screen fixed
      (Profiles rises and scrolls, and the picker narrows and scrolls, on
      a small console).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Property: the layout properties (steps 1 and 2); the preview window
  equality (step 5).
- Unit: the `REGRESSIONS` table; the source scan.
- Snapshot: Profiles on 50 by 15 and the picker on 48 by 24, before and
  after.

## Completion notes

*(Filled in by the session that completes the ticket.)*
