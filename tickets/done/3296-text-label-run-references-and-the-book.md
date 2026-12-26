---
id: "3296"
title: "Text runs on screen: a text label, a run on the render card, reference pictures, and the book"
type: feature
milestone: After MVP
model: sonnet-5 / gpt-6.1-terra
effort: high
status: done
blocked_by: ["2334"]
nick_input: none
completed: 2026-12-13
---

# 3296 — Text runs on screen: a text label, a run on the render card, reference pictures, and the book

## Context

Split from 2334 at its size. **From 2334 (done):** fonts by id
(`shuyi_assets::font::{FontTable, FontId, Face}`, `GameData::fonts`, the
toy's `pub fonts`), the layout (`shuyi_ui::frame::text`: `TextStyle`,
`Shadow`, `TextAlign`, `ShapedGlyph`, `shape`, `layout`, `measure`), and
runs in the frame (`GlyphBuffer::add_text`, `texts()`, `TextRun`,
`TextRunId`, `Sprite::text`, the cut and blit rules and the snapshot
line). ADR-0178 §5–§7 decide them. The tests' font is
`crates/ui/src/frame/text/test_font.rs`: its page's pixels (each glyph's
rectangle solid) are for this ticket to make, for the pictures below.

What 2334 left, here:

- a widget that draws a label as a run in a rectangle, which 2329, 2330,
  3235 and 2722 build on;
- the render card (`shuyi_ui::frame::raster::card`, 2392) without a run;
- no reference picture of runs from the raster or the one-bit renderer:
  2334's tests read the records and the sprites, not pixels;
- the book and the `shuyi-import-art` skill without proportional fonts.

## Nick input

None.

## Scope

**In:**

- `widgets::TextLabel { label: Label, style: TextStyle }`
  (`crates/ui/src/widgets/text_label.rs`, `#[non_exhaustive]`, built by
  `TextLabel::new(label, style)`), with `paint(&self, ctx, buf, rect:
  PxRect) -> Option<TextRunId>`: the label in the player's language
  (`Ctx::label`) at the rect's top-left, `max_width` the rect's width and
  `max_lines` as many lines as fit its height (each the style's own if
  smaller), its sprites clipped to the rect: a glyph wider than the rect,
  which `max_width` still places, is cut at its edge
  (`GlyphBuffer::add_text_in`, `add_text` with a clip rectangle; settled
  by agent: `add_text` clips only to the buffer), and the run is `cut`.
  An outline and a shadow are drawn inside the rect too: the glyphs' box
  is the rect less what they reach past it, as `measure` counts it
  (settled by agent: otherwise every outlined label would be cut). The face is
  `ctx.game.fonts().get(style.font)`; a font the table lacks draws
  nothing. **Either order with 2329:** if 2329 is done, `TextLabel`
  implements 3230's `Widget` contract, its `measure` in pixels, with
  `measure`; if not, 2329 does it.
- **Either order with 2330:** if 2330 is done, its `Text` node takes an
  optional `font` (an id in `GameData::fonts`) and is drawn as a
  `TextLabel`; if not, 2330 adds the field.
- **Either order with 3235:** if 3235 is done, add an optional `font:
  "id"` to each look in `UiLook` (`*.look.ron`), used by a `Text` node
  under that look that names no `font` of its own; if not, 3235 adds it.
- **Either order with 2722 (parked):** if 2722 is done, its `vn.ron`
  `layout` takes an optional `font`, and `VnSkin` draws the text box, name
  box and choices as `TextLabel`s in pixel rectangles when it names one,
  the reveal still wrapped once, on the full text; if not, 2722 does it.
- **The render card:** a run with an outline and a shadow on
  `shuyi_ui::frame::raster::card`, in the card's atlas through
  `FontTable::insert_cells` (the atlas's picture added to the card's
  image table and `images`). The card's text snapshot gains its line.
- **Reference pictures:** a `frame-png` PNG of runs, as
  `insta::assert_binary_snapshot!` (as
  `examples/hello-grid/tests/it/snapshot.rs` does), in
  `crates/cli/src/frame_png/tests.rs`: plain, outlined, shadowed, centred
  in a width, and in the tiny cell atlas (`tiny_atlas`) through
  `insert_cells`. And a test of the one-bit renderer
  (`crates/ui/src/frame/onebit.rs`) that an outlined run's pixels are
  right.
- **The book:** chapter 2 (`site/content/learn/book/frame-and-skins.md`)
  gets a short section on text runs (`GlyphBuffer::add_text`,
  `TextStyle`, fonts by id), its code in `site/snippets/`. Chapter 3
  (`site/content/learn/book/assets-and-formats.md`) and the
  `shuyi-import-art` skill's table of files
  (`skills/shuyi-import-art/SKILL.md`) get the proportional font: a
  `BMFont` `.fnt` and its pages, or the RON form, named by id, loaded
  with `FontTable::load`, beside the font atlas's row.

**Out (do not do):**

- the menu's text look (3297);
- anything 2334's **Out** lists.

**Estimated size:** about 750 lines (code 280, tests 320, docs 150).

## Implementation steps

1. Read ADR-0178, `crates/ui/src/frame/text.rs`,
   `crates/ui/src/frame/glyph_buffer/runs.rs` and
   `crates/ui/src/widgets/menu/glyph.rs`.
2. Add `TextLabel` with its unit tests, then the either-order parts whose
   tickets are done.
3. Add the run to the render card; accept its snapshot's new line.
4. Write the `frame-png` reference and the one-bit test.
5. Write the book's section and its snippet, chapter 3's rows and the
   skill's.
6. Run the gates.

## Acceptance criteria

- [x] `TextLabel` draws its label in the player's language in its
      rectangle, cut to the lines that fit, and nothing for a font the
      table lacks.
- [x] The render card has a run with an outline and a shadow.
- [x] A `frame-png` reference PNG of runs is committed and reviewed:
      plain, outlined, shadowed, centred in a width, and in the cell font
      through `insert_cells`.
- [x] The one-bit renderer draws an outlined run with the right pixels.
- [x] The book's chapters 2 and 3 and the `shuyi-import-art` skill name
      text runs and proportional fonts.
- [x] Every other existing snapshot and reference PNG is unchanged.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `TextLabel` in a rect too short for its lines, in a rect
  narrower than a glyph (the glyph cut at the rect's edge), and with a
  font the table lacks.
- Snapshot / integration: the card's snapshot; the `frame-png` reference;
  the one-bit render.

## Completion notes

- `widgets::TextLabel` (`crates/ui/src/widgets/text_label.rs`):
  `TextLabel::new(label, style)` and `paint(ctx, buf, rect)`, the label
  in the player's language, wrapped to the rect's width, cut to the
  lines its height holds (the style's own `max_width` and `max_lines`
  kept if smaller), clipped to it; a font the table lacks, or a rect too
  small for a line, draws nothing. Six unit tests: a key in the player's
  language, a rect too short for its lines, one narrower than a glyph, a
  font the table lacks, a rect under a line, and an outline and a shadow
  kept inside the rect.
- `GlyphBuffer::add_text_in`: `add_text` with a clip rectangle, the run
  `cut` where it clips; `add_text` calls it with the buffer's bounds.
- The render card has a run in its atlas made a text font with
  `FontTable::insert_cells`: `#o -|Z` (its `Z` the fallback), gold, a
  black outline and a red shadow 2 right and 1 down, at (66, 158). The
  atlas's picture joins the card's table and `images` as
  `card/font_atlas.png`. The snapshot gained its one line; a test reads
  the run's record and its pixels.
- `frame-png` reference: `text_runs_match_their_reference` in
  `crates/cli/src/frame_png/tests.rs`, `text_runs.png` (plain,
  outlined, shadowed, centred in 88 pixels, and the cell font through
  `insert_cells`), looked at before accepting. Its proportional font is
  made in the test (boxes on a 24 × 8 page): `test_font.rs` is
  `shuyi-ui`'s, behind `cfg(test)`, out of the CLI's reach.
- One-bit: `an_outlined_run_draws_its_glyphs_and_its_outline` checks
  every pixel of `AV`, white with a black outline, on a grey ground;
  `test_font::page_bits` is the page's one-bit pixels.
- The book: chapter 2's *Text off the grid* with the `text_run` and
  `test_text_run` snippets; chapter 3 says how fonts are named, loaded
  (`FontTable::load`) and handed in, and the cell atlas joined; the
  `shuyi-import-art` skill's table has the proportional font's row.
- Deviations, settled by agent and written into the scope first: a
  label's outline and shadow are drawn inside its rect (the glyphs take
  what is left), else every outlined label would be cut; the clip is a
  new `add_text_in` rather than a field of `TextStyle`, so a style stays
  what a run looks like and not where.
- Either-order parts: 2329, 2330, 3235 and 2722 are not done, so each
  does its part; their clauses now say what holds (**From 3296**), and
  3297 notes `add_text_in` and `TextLabel`.
- Nothing in the game must change: `gh search code` for `raster::card`
  and `add_text` in the game finds nothing; the API only grows.
- Told 3772, 3774, 2419, 2643, 2171, 3370, 3773, 2141 and 2107. 2141
  and 2171 edit other snippet files: no overlap.
- Coordinated: 2643 (both add to `frame-and-skins.md`, in different
  sections; whoever lands second merges `main` and keeps both)

Follow-ups: none

No break.
