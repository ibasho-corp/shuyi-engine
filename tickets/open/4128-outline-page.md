---
id: "4128"
title: "An outlined text run on a font with an outline page draws 3 sprites a glyph, not 10"
type: feature
milestone: After MVP
tier: 2
model: opus-5.5 / gpt-6.2-sol
effort: high
status: in-progress
blocked_by: []
nick_input: none
completed:
---

# 4128 — An outlined text run on a font with an outline page draws 3 sprites a glyph, not 10

## Context

**From 4121 (done):** split off at 4121's `Split:` point. 4121 made
`add_text_in` (`crates/ui/src/frame/glyph_buffer/runs.rs`) look each
glyph's page and source rectangle up once, before the passes; this
ticket is the rest of its scope: the outline page.

An outlined glyph is 10 sprite items today: the shadow, the glyph in the
outline's colour at the eight places one pixel away (`AROUND`), and the
glyph. Every painter (the raster, `crates/ui/src/frame/raster.rs`, and
`shuyi-app`'s `crates/app/src/render.rs`) draws 10 quads a glyph.

The union of the eight shifted copies of a glyph whose alpha is only 0
or 255 is the glyph's mask dilated over its 8 neighbours (the centre
not included), so one sprite of that mask, one pixel bigger all round,
paints the same pixels as the eight: `Paint::Solid` replaces the
colour, and an opaque pixel laid over an opaque pixel of the same colour
changes nothing. A font with partial alpha would differ where the copies
overlap, so it keeps the eight passes.

What 4121 found in the code, which shapes the design:
- The engine has no glyph pixels when it loads a font: `FontTable::insert`
  (`crates/assets/src/font/table.rs`) reads only the `ImageTable`, which
  holds each picture's size, and `shuyi-assets` does no I/O. So the
  outline page is made by the `text-font` tool
  (`crates/cli/src/text_font.rs`) and checked in like any page; a font
  from elsewhere (a `BMFont`) has none and keeps the eight passes.
- The tool lays glyphs out **one pixel apart** from `(0, 0)` (`layout`
  in `text_font.rs`), and the tests' font has them touching
  (`crates/ui/src/frame/text/test_font.rs`). A glyph's outline reaches
  one pixel past its rectangle on every side, so two neighbours' outlines
  would share a pixel, and a glyph at `x = 0` would need `x = -1`. A page
  with an outline page lays glyphs **two pixels apart with a one-pixel
  margin**, so each glyph's rectangle grown by one fits the page and
  meets no other.

## Nick input

None.

## Open questions

- Q1 [technical] Must an outline page be its page's size? | default: yes, `checked` names one that isn't, so a grown rectangle checked against the page fits the outline page | settled by agent: Scope item 1
- Q2 [technical] Which glyphs does the grown-rectangle check skip? | default: one with no pixels (a space, `0 × 0` at `(0, 0)`, which layout never draws), and a pair of the same rectangle (one picture under two characters) | settled by agent: Scope item 1
- Q3 [technical] Is the check applied to a font without outline pages? | default: no, only to a page that has one: the tests' font and every `BMFont` have touching glyphs and must keep loading | settled by agent: Scope item 1
- Q4 [fact] Does a binary pack form of `ProportionalFont` change with the field? | default: no | settled by doc: `crates/assets/src/fuzz.rs:202` (only the fuzz registry names the kind; no pack form serializes it)

## Scope

**In:**
1. `ProportionalFont` gains `outline_pages: Vec<String>` (`#[serde(default)]`,
   so every file still loads): page `n`'s outline page is
   `outline_pages[n]`, beside the font file like a page. A glyph's outline
   is its `rect` grown by one pixel on each side, at the same place on
   its page's outline page. `problems` names an outline page list whose
   length isn't the pages' (when not empty), and `page_problems`, for a
   page with an outline page, a glyph whose grown rectangle leaves the
   page or meets another glyph's (a glyph with no pixels has none, and two
   glyphs of the same rectangle don't meet). The RON form's `checked`
   reads each outline page as it reads a page, and names one whose size
   isn't its page's.
2. `Face` gains the outline pages' `ImageId`s, found by
   `FontTable::insert` in the image table as the pages are (a missing
   one is an error, as a missing page is).
3. `add_text_in`: for a run with `style.outline`, a glyph whose page has
   an outline page adds one sprite (the grown rectangle on the outline
   page, at the glyph's place moved by `(-1, -1)`, `Paint::Solid` in the
   outline's colour) in place of the eight. The order stays: every
   shadow, every outline, every glyph.
4. `text-font`: without `--smooth`, it checks the page's alpha is only 0
   or 255, lays the glyphs out two apart with a one-pixel margin, and
   writes `<stem>_0_outline.png` (the dilated mask, white) and the
   `outline_pages` line. With `--smooth`, or any other alpha, it writes
   neither, and the run keeps the eight passes.
5. `Face` is `#[non_exhaustive]` already; the new field is additive.
   `ProportionalFont` is `#[non_exhaustive]`; the field is additive.

**Out (do not do):**
- Changing how an outline looks on a pixel font.
- Caching layouts across frames.
- Building the outline page when a font loads: the engine has no pixels
  then (see Context).
- An outline page for a `BMFont` or the cell atlas.

**Estimated size:** about 900 lines (code 450, tests 350, docs 100).

## Implementation steps

1. `crates/assets/src/font/proportional.rs`: `outline_pages`, its
   problems, its RON form (the tool's `FontBody` in `text_font.rs`
   writes it when not empty).
2. `crates/assets/src/font/table.rs`: `Face::outlines` (one
   `Option<ImageId>` a page) found by `insert`; `insert_cells` gives none.
3. `crates/ui/src/frame/glyph_buffer/runs.rs`: 4121's resolved sources
   gain the outline's page and rectangle; the outline pass adds one
   sprite for a glyph that has it, eight for one that hasn't.
4. `crates/cli/src/text_font.rs`: the binary check, the spaced layout,
   the dilation (`out[x, y] = any of mask[x - dx, y - dy]` over
   `AROUND`), the outline page's file.
5. The raster painter and the app's painter need no change: the outline
   page is a page like any other.

## Acceptance criteria

- [ ] **Guard:** a pixel-equality test: the raster (`Painter::render`)
      of today's 8-pass draw equals the outline page's draw, over
      property-generated binary glyph masks, colours and clips.
- [ ] **Guard:** an outlined run on a font with an outline page adds
      exactly 3 sprites a glyph (shadow, outline, glyph); on one without,
      10.
- [ ] `text-font` writes no outline page with `--smooth`, and one equal
      to the dilated mask without it.
- [ ] Every snapshot is unchanged.
- [ ] `add_text` for the 434-character outlined paragraph
      (`crates/ui/tests/it/text_speed.rs`, 4121's measure, its font
      given an outline page), before and after, is in the completion
      notes.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Property: the outline page's draw equals the 8-pass draw on binary
  masks; fixed cases for a 1-pixel glyph, a glyph touching its cell's
  edge, and a clip through the outline.
- Unit: the binary-alpha check; the spaced layout; the sprite counts; a
  font whose grown rectangles meet is a problem; an old font file
  without `outline_pages` still loads.

## Completion notes

*(Filled in by the session that completes the ticket.)*
