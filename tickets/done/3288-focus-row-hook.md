---
id: "3288"
title: "The game paints the focused row of the engine's boxes"
type: feature
milestone: After MVP
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-03
---

# 3288 — The game paints the focused row of the engine's boxes

## Context

1. **The game ticket:** game#1453
   (<https://github.com/ibasho-corp/visions-of-shuyi/blob/main/tickets/open/1453-the-picture-looks-menu-cursor-on-the-engines-own-screens.md>).
   game#1382 gave the game's own lists a menu cursor in its picture look
   (a picture bar behind the focused row, its text recoloured, a hand
   sprite pointing at it, nudging in time). The engine's own screens and
   widgets still paint their focused row as a bar of cells, and the game
   can't reach it: 3280's `GameData::panel_look` (ADR-0176) gives a box
   its look but has no part for a focused row.
2. **The job in one sentence:** a game draws the focused row of the
   engine's options, key bindings, layout picker, profiles, question,
   name entry and menu the way it draws its own lists' cursor.
3. **No friction review:** a gap in 3280's hook, found when the game's
   cursor reached every list but the engine's.
4. **The generic shape:** every engine skin that paints a focused row as
   a bar hands it to the game afterwards: `GameData::focus_row(ctx, buf,
   row)`, with a `FocusRow` (which box, its cells, the box's background,
   whether it is enabled). The hook takes the whole `Ctx`, so the look
   can follow the settings, the graphics tier and the clock (a pointer
   that moves). By default it paints nothing and the engine's bar stays.
5. **An example from a game that isn't tactics:** a JRPG-style farming
   game whose menus point at the chosen row with a hand or a sword, and
   wants the same pointer on the engine's options and key bindings; a
   visual novel whose choices sit on a picture ribbon.

## Nick input

None (game#1453: Nick's OK for this engine PR, 2026-12-03).

## Scope

**In:**
- `FocusRow` beside `PanelKind` (`frame::draw`), kind 2 of ADR-0039.
- A defaulted `GameData::focus_row(ctx, buf, row) -> bool` and
  `Ctx::focus_row`, which the engine's skins call after each focused bar:
  the options' focused row; the key bindings' restore row, its
  keyboard/controller switch, its focused slot and its choices box; the
  layout picker's focused panel's title; the profiles' focused row and
  action; the question's focused answer (`paint_in`); the name grid's
  focused letter (`paint_grid_in`); the menu's focused item (`paint`).
- The palette-only painters (`ask::glyph::paint`,
  `name_entry::glyph::paint_grid`) and the menu's `paint_with` ask no
  one, as for `panel_look`: a game's own menu paints its own focus.
- The toy's hook (`Toy::with_focus_row`, `toy::marked_focus`,
  `marked_rows`, `marked_text`), a test per box, and the book's line.

**Out (do not do):**
- The game's answer and its pin move (game#1453 follows this PR).
- The debug tools' screens and the dialogue preview (tools, not a
  player's screens).
- Settings for `panel_look` (3283).

**API:** additive: a new type, a defaulted trait method, a `Ctx` method
and toy helpers. The game's PR that moves the pin (game#1453) follows
this one.

## Implementation steps

1. `FocusRow` and the hook, with its `Ctx` method.
2. Each skin hands its focused bar over.
3. The toy's hook and a test per box; the book.

## Acceptance criteria

- [x] Each engine box above hands its focused row to the game, with its
      kind and cells (a test per box reads the toy's sprite on it).
- [x] A game that sets nothing draws as before (every snapshot
      unchanged; the options test compares the cells with and without
      the hook).
- [x] The palette-only painters and the menu's `paint_with` hand nothing
      over (tests).
- [x] The book's chapter is updated (2802).
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Snapshot / integration: a test per box with the toy's marking hook;
  the existing snapshots unchanged.

## Completion notes

Done as scoped. The engine's skins paint the bar of cells as before and
then call `Ctx::focus_row`; a crate-private `Ctx::focus_bar` does both
for the sites that paint with `bar_label`. The widgets whose painter
takes only a palette (`ask`, `name_entry`'s grid) and the menu's
`paint_with` now return the focused cells to their `Ctx` twin, which
hands them over. The layout picker has no rows: its focused panel's
title (`► name`) is what it hands over.

No ADR: this is ADR-0176's hook pattern (a box asks the game by kind)
applied to the focused row, not a new decision.

Skills: none changed: no schema, template, format or problem code.
Guides: none: no direction, module or move.
Game: game#1453 adopts it (answers the hook and moves the pin, in a
session of its own).
Follow-ups: none in the engine; game#1453 answers the hook and moves the
pin.
