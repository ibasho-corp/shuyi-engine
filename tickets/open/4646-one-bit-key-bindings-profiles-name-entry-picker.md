---
id: "4646"
title: "The one-bit look of Key bindings, Profiles, name entry and the layout picker, each fitting a 50 × 15 console"
type: feature
milestone: "Engine: Playdate"
tier: 0
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4646 — The one-bit look of the screens 2371 left

> **After 0.2.0 and 0.3.0** (Nick, 2026-12-31, `docs/decisions.md`, D-2026-12-31.2): the Playdate ships later than the releases lined up so far. A game asks for this ticket (game#1184), and the request was questioned (D-2026-12-30.5).

## Context

Split off 2371 (done), as that ticket's size line said. 2371 added
`WidgetLook` (`crates/ui/src/widgets/look.rs`), `Ctx::widget_look()`,
`PaintCtx::look` and `MenuFrame`, and moved the menu, the question, the
pop-up and Options onto them
([ADR-0289](../../docs/adr/0289-one-painter-a-look-of-roles-picked-by-the-screens-colours.md)).
Three screens and a widget still name their lines and roles in code, so on
a black and white screen they wear their colour look through the pattern
map:

- `crates/ui/src/screens/key_bindings/glyph.rs`,
- `crates/ui/src/screens/profiles/glyph.rs`,
- `crates/ui/src/screens/layout_picker/glyph.rs`,
- `crates/ui/src/widgets/name_entry/glyph.rs`.

**The game ticket:** game#1184, which deletes the game's one-bit skins of
this engine's screens. It needs this ticket for Key bindings (155 lines of
the game's), Profiles (80) and name entry (57); it is no blocker of this one.

**In one sentence:** a player on a black and white handheld can rebind
buttons, pick a profile and spell a name on the engine's own screens.

**A game that isn't tactics:** a farming game's one-bit handheld build
needs Profiles and name entry; a puzzle game on the Playdate needs Key
bindings.

## Nick input

None.

## Scope

**In:**
- Each of the four painters takes a `WidgetLook`, as
  `screens/options/glyph.rs` does: a `paint_in_look` beside `paint`, which
  passes `ctx.widget_look()`. Its boxes come from `WidgetLook::panel` and
  `WidgetLook::over` through `WidgetLook::asked`, and its text from the
  look's roles. The questions over a screen take the same look
  (`ask::glyph::paint_in_look`).
- **A row that does nothing** (a disabled row of Profiles, a slot of Key
  bindings that can't be changed) shows the look's `off_mark` before its
  label, as a menu's item does (ADR-0289 §4).
- **The menu's text look** (`crates/ui/src/widgets/menu/text.rs`), which
  paints a menu in text runs: a sibling of `paint` that takes the look's
  roles, and a mark before what can't be chosen in the one-bit look, in
  the padding, so `size` doesn't change.
- **The contract:** name entry's `Widget::paint` passes `paint.look`.
- **Key bindings** already narrows its panel, cuts long key names and
  scrolls: it only takes the look, and its `scroll`.
- **The layout picker** paints fixed panels of 76 × 13 cells one under the
  other, and Hello, Grid's Playdate console is 50 × 15. Give it the
  smallest layout that fits 50 × 15: the focused layout's panel alone, its
  legend under the keys. It has no `painted_by`, and this ticket adds none.
- **The name entry's letter grid** is `grid_height` = 4 + 2 × 6 = 16 rows.
  On 50 × 15, `middle` (`screens/profiles/glyph.rs`) puts the box at row 0,
  so its last row of letters, with Done, is row 14, where the help line is
  painted. Add a compact form for a console too short for the tall one:
  one row per row of letters (a box of 10 rows), its hit areas on the same
  step. `grid_height` is public and takes only the grid: add a sibling that
  takes the room.
- Snapshots of each in the one-bit look, as cells and as Hello, Grid's
  Playdate picture (`examples/hello-grid/tests/it/onebit.rs`).
- `docs/targets/playdate.md`'s line on the engine's own screens goes.

**Out (do not do):**
- The game's screens.
- A look from a file: 3235.
- The labels cut in Options' rows: 4109.

**Either order with 4108:** if 4108 is done, the picker already narrows its
panel, puts the legend under the keys and scrolls with the focus: keep that
layout, only make it fit 50 × 15, generate the one-bit look in its layout
property, and lower the size floors of the screens this ticket makes fit;
if not, give the picker its small layout here (4108 starts from it).

**From 4643 (done):** the picker narrows its panel, puts the legend under
the keys (or leaves the keys out) and shows the panels that fit, and Key
bindings puts the slots under the labels at 40 columns. Start
from `Places` and `Layout` there. On 50 × 15 a legend of ten lines still
doesn't fit one panel.

**Either order with 3201:** if 3201 is done, give `screens/credits` the
look with the others if it doesn't take it; if not, nothing to do (3201
paints with the look itself).

**Either order with 3235:** if 3235 is done, the four painters already take
a `WidgetLook`, made from its look file over `WidgetLook::GLYPH` on every
screen: keep that way in, start from `ONE_BIT` on a black and white screen,
and add what is left here (the row marks, the menu's text look, the layouts
that fit 50 × 15 and the pictures); if not, give them the look here, and 3235
reads its file into it.

**Either order with 4116:** if 4116 is done, the public
`name_entry::glyph::paint_typing` and `paint_grid` are gone: only the
painters that take a `Ctx` get the look; if not, they keep
`WidgetLook::GLYPH`, and 4116 removes them.

**Estimated size:** about 950 lines (code 370, tests 540, docs 40).

## Implementation steps

1. Read ADR-0289, `widgets/look.rs`, `screens/options/glyph.rs` and its
   one-bit tests, then the four painters and their views.
2. Name entry: the look, then the compact grid.
3. Profiles, with the name boxes and questions over it.
4. Key bindings.
5. The layout picker's small layout, then its look.
6. Hello, Grid's pictures, and the docs.

## Acceptance criteria

- [ ] Every existing glyph snapshot is unchanged, but one of a name grid
      that didn't fit its console.
- [ ] In the 50 × 15 frame of the profiles' name grid, the word Done and
      the help line are both readable (a snapshot).
- [ ] Each of the three screens and name entry has a one-bit snapshot
      (cells and one-bit frame) that fits the one-bit frame.
- [ ] A row that does nothing, and a disabled item of the text look, is told apart in the one-bit look without its
      colour (a test).
- [ ] On facts whose `screen` is `OneBit` each screen takes the one-bit
      look by itself, and `painted_by` still wins (tests).
- [ ] A click on a letter of the compact grid picks that letter (a test).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Snapshot: the four in the one-bit look, and their Playdate pictures.
- Unit: the compact grid's height at the last room it doesn't fit and the
  first it does; its hit areas; the look each screen picks.

## Completion notes

*(Filled in by the session that completes the ticket.)*
