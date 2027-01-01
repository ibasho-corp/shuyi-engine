---
id: "4638"
title: "The player may pick a language's wide font, and the space between lines of wrapped text"
type: feature
milestone: After MVP
tier: 0
model: sonnet-5.6 / gpt-6.1-terra
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2027-01-01
---

# 4638 — The player may pick a language's wide font, and the space between lines of wrapped text

## Context

A request from a game on the engine.

1. **The game ticket:** game#0261. It is not a blocker of this one.
2. **The job in one sentence:** a reader of Chinese, Japanese or Korean
   picks the letters they read best, and gives the lines room.
3. **No friction review:** a missing feature. The game can't do it on its
   side.
4. **The generic shape:**
   - An atlas may hold several wide sets, and a language names the one it
     draws from first (`LangInfo::wide_font`, ADR-0086). `Ctx::widths`
     (`crates/ui/src/ctx.rs`) reads that from the pack alone, so a setting
     can't pick another set.
   - Wrapped text has no space between its lines. A dense wide font at the
     cell's full height runs its lines together.
5. **An example from another genre:** a visual novel in Japanese offers a
   round and a square font, and a text adventure offers looser lines.

## Nick input

None.

## Scope

**In:**
- **The wide font, at run time.** `GameData` gains a provided method that
  answers which wide set to draw a language from, given the settings;
  `None`, the default, is the pack's own. `Ctx::widths` and the frame's
  follow it from the next frame. A name the atlas doesn't have is a
  warning, once, and the pack's own set.
- `Ctx::wide_fonts()` lists the sets the atlas has, for the game's options
  row.
- **The space between lines.** A `LineSpacing` in cells, 0 by default,
  which a game sets from its settings: that many empty rows between two
  lines of one wrapped text. The dialogue's text box, its glyph painter
  and the other places that paint a wrapped paragraph honour it. A text
  box of six rows then shows three lines at a spacing of 1, and pages by
  what fits.
- The pages are worked out again when either changes while a text box is
  open, and the page that holds the first letter shown stays.
- Snapshots at spacing 0 don't change.
- Additive, no dependency, and no font is added to the engine. The game's
  PR that moves the pin follows this one.

**Out (do not do):**
- The size of the text: 2323.
- Fonts that aren't a grid of cells, whose line height their file says.
- Fetching a font when it is picked: both sets are in the atlas.
- A narrow (Latin) font choice.

**Estimated size:** about 700 lines (code 260, tests 340, docs 100).

## Implementation steps

1. List every place that paints more than one line of wrapped text
   (`word_wrap`, `wrap_hanging`), and give them one helper that places
   line `n`.
2. The method for the wide set, and `CellWidths::in_lang` called with its
   answer.
3. The text box: lines a page from the rows and the spacing; paging again
   on a change.
4. ADR-0086 gets an amendment. The text skill and the book's chapter.

## Acceptance criteria

- [x] With two wide sets in a toy atlas, changing the setting draws the same text from the other set in the next frame.
- [x] A name the atlas lacks draws the pack's set and logs one warning.
- [x] A text box of 6 rows holds 6 lines at spacing 0 and 3 at spacing 1, with an empty row between.
- [x] Changing the spacing on page 3 of a long text shows the page that holds the letter page 3 started with.
- [x] Every snapshot of today passes unchanged.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the choice of the set, the lines a page, the page kept.
- Snapshot: a text box in each wide set, at spacing 0 and 1.

## Completion notes

`GameData::wide_font` and `GameData::line_spacing` are provided methods.
`Ctx::widths`, `Ctx::wide_fonts` and `Ctx::line_spacing` read them, and
`shuyi_ui::text::LineSpacing` places line `n`. The text box, its glyph
skin, the message log and the dialogue preview's Problems tab honour the
spacing; these are every place that paints more than one line of
`word_wrap`, `wrap_hanging` or `StyledText::wrap`. ADR-0321.

Deviations:

- A screen with a text box calls `TextBox::set_line_spacing` each update
  and copies `line_spacing()` into `TextView::spacing` (ADR-0321 §4).
  The toy, `hello-grid` and the dialogue skill's talk screen do.
- A set changes a glyph's shape and never a width, as the wide
  characters are every set's, so picking one never pages anew.
- The snapshot shows the cell each set draws from beside the text: a
  glyph buffer holds characters, not their shapes.
- Not looked at through the MCP session: at the defaults nothing on the
  screen changes, and no shipped example has two wide sets.

Book: updated (`site/content/learn/book/assets-and-formats.md`).
Skills: updated (`shuyi-dialogue` and its talk screen, `shuyi-screen`).
Behaviour: none at the defaults.
Game: game#0261
Coordinated: no peers told (the conductor's instruction)
Follow-ups: none
