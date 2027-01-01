# ADR-0319: A game's own panels take the look too, painted with a pen that is told roles

- **Status:** Accepted
- **Date:** 2026-12-31
- **Related tickets:** 4651 (this), 4652 (rows in columns, on the pen), 3235
  (a look from a file)
- **Extends:** ADR-0289 §2 (one painter takes either look: a game's panels
  as well), §4 (the mark of what can't be chosen, in them); ADR-0176 (a kind
  of box for the game's own)
- **Governs:** `crates/ui/src/widgets/pen.rs`, `crates/ui/src/widgets/look.rs`

## Context

ADR-0289 gave the engine's widgets one painter for a color screen and a
black and white one. A game's own panel could take its box from a
`WidgetLook`, but nothing printed text by role. So its painter looked up
each color itself, and a game on both screens needed a second painter for
the other, alike but for the lines and the colors.

## Decision

1. **`PanelPen`** (`widgets/pen.rs`) is a panel being painted. `open` draws
   the box in `Ctx::widget_look()`, asked as the engine's boxes are, with
   the kind `PanelKind::Game`; `open_in` takes the look and the kind. Its
   methods print text, bars, rules and the focused row.
2. **It is told roles, never colors.** A `PenRole` is `Text`, `Highlight`,
   `Hint`, `Warning`, `Off`, or `Game(color)`, a color of the game's own
   set (`GameData::Colors`). `WidgetLook::color` resolves it.
3. **A color of the game's is text on a black and white screen.**
   `WidgetLook::game_colors` says whether the look has them. What such a
   color says needs a word or a sign too, as ADR-0289 §4 has it.
4. **What can't be chosen has the look's mark** before its text, and in the
   first column of a focused row that isn't enabled.
5. **Positions are the inside's, and nothing leaves it.** The first and the
   last column stay free, as in a menu: the first holds the mark. Text past
   the last is cut, and noted as lost for the tests that watch. Only a
   rule reaches the border, to join it.
6. **The game's hook comes last.** `focus_row` paints the bar, then what the
   caller prints on it, then asks `GameData::focus_row`, which paints over a
   finished row. So the row's text is given as a closure.
7. **`buffer` and `rect` are the way out**, for a picture or a hit area. The
   pen keeps nothing they paint inside.

## Consequences

- A panel of text, numbers and bars is one painter. One whose layout differs
  in structure stays two.
- A look from a file (3235) reaches a game's panels with no change to them.
- A `match` on `PanelKind` in a game sees one kind more, in its `_` arm. A
  game that frames every kind of box in `panel_look` frames its pen's too.
- The bar is one row tall. An entry wrapped over several rows is a
  `focus_row` for each, and the game's hook is asked for each.

## Alternatives considered

- **Methods on `GlyphBuffer` that take a look.** Each call would carry the
  context, the look, the box and the offset: what a painter repeats today.
- **A closure for every role's color.** The painter still names the box and
  marks what is off by hand, and that is what was forgotten.
- **`focus_row` as a call before the text.** The game's hook would paint
  under text printed later, or need a second call to end the row.
- **Pages described as data only.** 3235 and `.ui.ron` do that; a painter in
  code is still what a game with a layout of its own writes.
