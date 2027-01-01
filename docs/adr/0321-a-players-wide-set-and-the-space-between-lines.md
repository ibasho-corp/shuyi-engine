# ADR-0321: The player's wide set over the pack's, and empty rows between the lines of wrapped text

- **Status:** Accepted
- **Date:** 2027-01-01
- **Related tickets:** 4638
- **Extends:** ADR-0086 §5 (the game may pick a wide set over the pack's)
- **Governs:** `crates/ui/src/ctx.rs`, `crates/ui/src/text/spacing.rs`,
  `crates/ui/src/dialogue/text_box.rs`

## Context

ADR-0086 lets a language pack name the wide set it draws from first. A
player who reads Chinese, Japanese or Korean may want another face of
the same language, and a dense face at the cell's full height runs its
lines together (ticket 4638).

Which characters are wide is the union of every set, so the set chosen
changes a glyph's shape and never a width.

## Decision

1. `GameData::wide_font(settings, lang)` is a provided method: `None`,
   the default, is the pack's own set. `Ctx` keeps the widths with the
   picked set for the language shown, so `Ctx::widths` can still lend
   them. It asks again after a change of settings or language, and before
   every drawing, and allocates only where the answer changed.
2. A name the atlas lacks is warned of once a name and is the pack's
   own. `CellWidths` carries the atlas's set names for that check and for
   `Ctx::wide_fonts`. Until the platform hands the atlas's widths over,
   nothing is picked and nothing is warned of.
3. `LineSpacing` is a count of empty rows between two lines of one
   wrapped text, and the one place that says which row a line is on.
   `GameData::line_spacing(settings)` is a provided method, none by
   default.
4. A `TextBox` is told its spacing by its screen
   (`set_line_spacing`), and its `TextView` carries it to the skin, so
   the box that pages and the skin that paints can't disagree. On a
   change the box shows the page with the line its old page started with.
   The message log and the dialogue preview read `Ctx::line_spacing`
   themselves; neither spaces two entries apart.

## Consequences

- A game with a text box of its own calls `set_line_spacing` and copies
  `line_spacing()` into its view; one that does neither stays unspaced.
- A box with fewer rows than the spacing needs still shows a line a page.
- Wrapping, widths and the dialogue's content checks don't change, as
  they count lines, not rows. Text in proportional fonts keeps its font's
  line height.

## Alternatives considered

- **A setting of the engine's own** in `Settings`: a saved field and an
  options row every game would carry, where a game may want one, and
  under its own name and values.
- **The skin reading `Ctx::line_spacing`** for the text box: the box
  pages earlier, in `update`, and a box never told would paint past its
  frame.
- **Rebuilding every language's widths** with the picked set: work on
  each change for languages not shown.
