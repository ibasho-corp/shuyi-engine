# ADR-0289: One painter per widget, in a look of roles that the screen's colours pick

- **Status:** Accepted
- **Date:** 2026-12-30
- **Related tickets:** 2371 (this), 4646 (the screens left), 3235 (a look
  from a file)
- **Extends:** ADR-0026 (what the engine's own boxes ask of a pattern map); ADR-0176 (the look a box asks the game about starts from a `WidgetLook`); ADR-0266 (`PaintCtx` carries the look)
- **Narrows:** ADR-0231 (a game's named frames go on no box of the one-bit look)
- **Governs:** `crates/ui/src/widgets/look.rs`,
  `crates/ui/src/widgets/menu/glyph.rs`, `crates/ui/src/widgets/ask/glyph.rs`,
  `crates/ui/src/widgets/popup/glyph.rs`, `crates/ui/src/screens/options/glyph.rs`

## Context

The engine's painters named their box lines and palette roles in code, for
a screen with colours. On a black and white screen the pattern map drew
those roles (ADR-0026), and what only a colour said was lost: the focused
value, a warning, an item that can't be chosen. The first game wrote 617
lines of one-bit painters for this engine's screens, and a copy of its
menu painter to change the lines of its box.

A pattern map can't bring those back for text. Text in a dither is hard to
read, so `check` warns of a text role that isn't black on white or white
on black, and every example's map draws `text_dim` as it draws `text`.

## Decision

1. **`WidgetLook`** (`widgets/look.rs`) is plain data: a box's lines, a
   palette role for each part, how a long list follows its focus, and a
   mark for what can't be chosen. It holds no colour. `GLYPH` is the look
   there was; `ONE_BIT` has double lines, one role for all text, and
   `Scroll::Centered`. It makes the `PanelLook` of its boxes, so there is
   no second type for a box.
2. **One painter takes either look.** A painter for one bit alone is
   written only for a screen whose layout differs in structure.
3. **The screen's colours pick it:** `Ctx::widget_look()` reads
   `PlatformFacts::screen`. No field joins the target's profile. A screen's
   `painted_by` wins over it, and a widget painted through the contract
   takes `PaintCtx::look`, which starts as the screen's.
4. **No meaning rests on a pattern.** In `ONE_BIT` an item that can't be
   chosen has a `×` in the empty cell before its label (`off_mark`), under
   the focus bar too, so nothing gets wider and any pattern map shows it.
   Its role stays `TextDim`, for a map that dots it.
5. **A one-bit box keeps its lines.** The frames a game names (ADR-0231)
   are pictures of its colour skin, so `ONE_BIT` leaves them off. A frame
   the caller gives (`WidgetLook::framed`), or that the game's own
   `panel_look` picks, stays.
6. **`MenuFrame`** says what a menu's box holds besides its items, in
   either look: a title, a footer, and the most rows it may take.

## Consequences

- A game on a one-bit screen gets the engine's menus, questions, pop-ups
  and Options with no painter of its own, and its own menus with
  `menu::glyph::paint_in`.
- A one-bit font needs `×`, beside the lines and the `▲` and `▼` the
  painters draw already.
- A new painter takes its lines and roles from the look. One that names
  `BoxStyle::Single` or a role itself is right on one screen only.
- Key bindings, Profiles, name entry and the layout picker still name
  theirs, until 4646.

## Alternatives considered

- **A second painter, `onebit`, for each screen.** Two layouts to keep
  equal, where only the lines and the roles differ.
- **A field in the target's profile.** It would say again what the
  display's colour says, and change the baked profile.
- **A dotted `text_dim` in each pattern map.** `check` warns of it for a
  good reason, a game's subtitles are in that role too, and a game that
  forgets it has a menu that lies.
- **The label in brackets or struck through.** Brackets widen the menu, and
  a line through letters eight pixels wide hides them.
