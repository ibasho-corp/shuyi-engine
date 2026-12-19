---
id: "4128"
title: "An outlined text run on a font with an outline page draws 3 sprites a glyph, not 10"
type: feature
milestone: After MVP
tier: 2
model: opus-5.5 / gpt-6.2-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-12-19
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
- Q4 [fact] Does a binary pack form of `ProportionalFont` change with the field? | default: no | settled by doc: `crates/assets/src/pack/tests.rs:754` (it does: the pack pins every engine kind's binary form, so the pack format is version 32; the first lookup, `crates/assets/src/fuzz.rs:202`, missed it)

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

- [x] **Guard:** a pixel-equality test: the raster (`Painter::render`)
      of today's 8-pass draw equals the outline page's draw, over
      property-generated binary glyph masks, colours and clips.
- [x] **Guard:** an outlined run on a font with an outline page adds
      exactly 3 sprites a glyph (shadow, outline, glyph); on one without,
      10.
- [x] `text-font` writes no outline page with `--smooth`, and one equal
      to the dilated mask without it.
- [x] Every snapshot is unchanged. (Every frame's: a run in a font
      without outline pages adds the same sprites in the same order. The
      pack's two binary-form snapshots change with its version: see the
      `Breaking:` lines.)
- [x] `add_text` for the 434-character outlined paragraph
      (`crates/ui/tests/it/text_speed.rs`, 4121's measure, its font
      given an outline page), before and after, is in the completion
      notes.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Property: the outline page's draw equals the 8-pass draw on binary
  masks; fixed cases for a 1-pixel glyph, a glyph touching its cell's
  edge, and a clip through the outline.
- Unit: the binary-alpha check; the spaced layout; the sprite counts; a
  font whose grown rectangles meet is a problem; an old font file
  without `outline_pages` still loads.

## Completion notes

What was done:
- `ProportionalFont::outline_pages` (`#[serde(default)]`), written by
  `font_ron` only when not empty; `Glyph::outline_rect` (the rect grown
  by one pixel each side; `None` for a glyph with no pixels or at the
  page's top or left edge). `problems` names an outline list that isn't
  one a page; `page_problems`, on a page with an outline page, a glyph
  whose outline leaves the page or meets another's (a sweep over the
  grown rectangles sorted by their left edge). The RON form's and
  `BMFont`'s `checked` read each outline page as a page, name one not its
  page's size, and place each outline problem at its glyph's line.
- `Face::outlines` (one `Option<ImageId>` a page), found by
  `FontTable::insert` beside the font; a missing one is named with the
  pages; `insert_cells` gives `[None]`.
- `add_text_in`: every shadow, then one outline sprite (the grown rect
  on the outline page, from a pixel up and left) for each glyph that has
  one, then the eight passes for the glyphs that haven't, then every
  glyph. A run in a font without outline pages adds its sprites in the
  order it did, so no snapshot changed.
- `text-font` without `--smooth`, and only if every glyph's alpha is 0
  or 255: lays the glyphs out two apart from `(1, 1)` (`layout`'s
  margin), writes `<stem>_0_outline.png` (the page dilated over
  `AROUND`) and the `outline_pages` line. With `--smooth`: as before.
  The fixture is blessed: `fixture.ron`, `fixture_0.png` and the new
  `fixture_0_outline.png`.
- Guards: `crates/ui/src/frame/raster/outline_tests.rs` paints both draws
  with `Painter::render` and compares them, over generated binary masks
  (1–3 glyphs of up to 5 × 5, overlapping advances), text, colours, a
  shadow, places and clips, plus the fixed cases (a 1-pixel glyph, at the
  corner too; glyphs touching their rectangle's edges; a clip through the
  outline, and of one outline pixel), and the sprite count (a shadowed,
  outlined run of 3 glyphs: 30 sprites without an outline page, 9 with).
  Moving the outline sprite one pixel fails four of the five.

`add_text` for the 434-character outlined paragraph (`text_speed.rs`,
release, the median of 100), its font laid out two apart so it can have
an outline page, timed both ways in one run, five runs on a machine
other sessions were building on: eight passes 79.7–332.9 µs (183.8,
187.5, 268.5 typical), an outline page 40.5–123.4 µs (41.1, 102.5,
117.3). The sprites it adds: 10 a glyph before, 3 after. The eight-pass
row is 4121's path: a font without outline pages takes it unchanged.

Deviations:
- Q4 was settled wrong at first: the pack pins each engine kind's binary
  form (`the_binary_form_of_every_engine_kind_is_pinned_by_the_pack_version`),
  so `pack::VERSION` is 32, and two golden values changed. Found by the
  tests, before the push.
- `checked` also reads the outline pages' files and sizes (Q1), which
  the scope's item 1 now says.
- The sprite-count guard lives with the pixel guard in
  `raster/outline_tests.rs` (one fixture for both), not in
  `glyph_buffer/text_tests.rs`.

Where it would split cleanly (1,159 counted lines, past 1,000): the
engine side (the font's field and checks, `Face::outlines`,
`add_text_in` and the pixel guard) in one PR, `text-font` writing the
outline page in a second.

Breaking: shuyi-assets: pack format `VERSION` 32 (a proportional font's binary form holds its outline pages): a game bakes its packs again; a version 31 pack is refused.

```migration
since: 0.1.0
what: The pack format is version 32 (a proportional font holds its outline pages), so a pack baked before is refused.
old: pack format version 31
new: pack format version 32
before: |
  cargo shuyi bake   # a pack of version 31
after: |
  cargo shuyi bake   # bake again: a pack of version 32
```

Breaking: shuyi-assets: golden values `proportional font: proportional-font` and `proportional font: bmfont`: a game whose golden table holds a proportional font blesses it again (`cargo xtask golden --bless`).

```migration
since: 0.1.0
what: A proportional font's golden value covers its outline pages, so a golden table holding one changes.
old: a golden table's proportional font value of before
new: the same font's value with its outline pages
before: |
  cargo xtask golden   # fails: "proportional font" changed
after: |
  cargo xtask golden --bless
```

Behaviour: shuyi-cli: `text-font` without `--smooth` lays the glyphs two pixels apart from `(1, 1)` (the page a pixel or two bigger), writes `<stem>_0_outline.png` beside the page and names it in `outline_pages`, and its summary says "and its outline page"; a font baked again needs its outline page in the image table, or `FontTable::insert` names it missing
Behaviour: shuyi-ui: an outlined run in a font with an outline page adds 3 sprites a glyph (shadow, outline, glyph), not 10; the pixels are the same
Behaviour: shuyi-assets: a font's checks name an outline list that isn't one a page, an outline page missing, not a PNG or not its page's size, and a glyph whose outline leaves the page or meets another's on a page with an outline page

The game: `gh search code --repo ibasho-corp/visions-of-shuyi` for
`ProportionalFont`, `text-font`, `proportional font` and `add_text`
finds no code (only its skill copy, `docs/engine/pins.md` and its open
tickets 1386 and 1449, which plan a baked lettering font), and no golden
table holding a proportional font: only the pack's re-bake reaches it.

Book: chapter 3 (`assets-and-formats.md`) says what `text-font`'s
outline page is and that it goes in the image table; chapter 4
(`frame-and-skins.md`) that an outline is then one sprite.
Skills: `shuyi-import-art`'s font row names the outline page.
Formats: `docs/formats.md`'s proportional-font entry says what an
outline page is, what it must fit, and when `text-font` writes one.
Guides: none, no new direction, module or move.

Coordinated: told 4233, 4118, 4119, 4120, 4227, 4010 and 4228 of the
files (runs.rs, the font files, text-font, the book, formats.md, the
import-art skill).
Coordinated: 4119 (4119, #1055, lands first: `TextRun` and `Runs` in
`runs.rs` get a hand-written `Clone`; this ticket adds no field to
either, only `add_text_in`'s private `Source`, so its merge is clean)

Nick input: none.

Follow-ups: none
