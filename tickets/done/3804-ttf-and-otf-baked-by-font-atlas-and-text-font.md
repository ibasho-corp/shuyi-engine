---
id: "3804"
title: "TTF and OTF baked by the font tools: `font-atlas --px` for cells, and `text-font` for proportional fonts"
type: feature
milestone: After MVP
model: opus-5.5 / gpt-6.1-sol
effort: high
status: done
blocked_by: ["2224"]
nick_input: none
completed: 2026-12-01
---

# 3804 — TTF and OTF baked by the font tools: `font-atlas --px` for cells, and `text-font` for proportional fonts

## Context

Split from 2224 at its size valve (steps 6 to 8 of its plan). 2224 wrote
[ADR-0178](../../docs/adr/0178-text-off-the-cell-grid-proportional-fonts-and-text-runs.md)
and the proportional font kind: `shuyi_assets::font::ProportionalFont`,
its RON form (`ProportionalFontRon`, `proportional-font`) and BMFont's
text form (`font::bmfont::BmFont`, `bmfont`), both standard formats, and
`shuyi import <file>.fnt --print`. Its writer of the RON form is
`crate::text_font::font_ron` (`crates/cli/src/text_font.rs`), private
to `shuyi-cli` until this ticket's command uses it.

ADR-0178 §3 decides that TTF and OTF are read at tool time, never at
run time: `font-atlas` bakes one into cells, and a new `text-font`
command into a proportional font, each written as the engine's RON and a
PNG that the game checks in, as a BDF is today. §4 names the crates.

Most free and bought pixel fonts ship as TTF or OTF, not BDF. The end
goal (Nick, 2026-10-19, `docs/decisions.md`): an agent asked for a game
uses the font it finds, without hunting for a BDF or converting by hand.

What exists:

- `font-atlas` (`crates/cli/src/font_atlas.rs`) reads BDF only
  (`parse_bdf`, `read_font`) through `run(&RunOptions)`.
  `RunOptions` is `#[non_exhaustive]` (2086), so a new field is no
  break. `one_bit` refuses cells wider than 8 pixels, so `run` does too.
- **From 2350 (done):** `run` keeps the characters an `AtlasChars`
  wants (`AtlasChars::wants`: `ATLAS_RANGES`, the characters the game's
  text uses and the required set, never a combining mark); `RunOptions`
  carries it as `chars`.
- **From 2301 (done):** `--wide` (`RunOptions::wides`, each read with
  `read_font` and checked by `check_wide`).
- **From 2391 (done):** a picture is a `shuyi_assets::image::Image`,
  written with `crate::codec::encode_png(width, height, &rgba)`.
- `deny.toml` ignores RUSTSEC-2026-0192: `ttf-parser`, which reaches us
  through `fontdue` through macroquad, is unmaintained. Nothing here may
  bring it again.

## Nick input

None.

## Scope

**In:**

- **The crates**, in `crates/cli/Cargo.toml` only, each with
  `default-features = false`, only the features named (ADR-0004 §7) and a
  comment saying what it is for:
  - `skrifa` 0.48 (`std`): outlines, metrics and the character map. MIT
    OR Apache-2.0. It brings `read-fonts` 0.45 and `font-types` (MIT OR
    Apache-2.0), `bytemuck` (Zlib OR Apache-2.0 OR MIT), `foldhash` 0.2
    (Zlib), `once_cell` (MIT OR Apache-2.0), `yoke`, `yoke-derive`,
    `zerofrom` and `zerofrom-derive` (Unicode-3.0), `stable_deref_trait`
    (MIT OR Apache-2.0) and `synstructure` (MIT), all of which
    `deny.toml` allows (checked 2026-10-21 against its `allow` list; check
    again). `foldhash` 0.1 is already in the tree, so `cargo deny` warns
    of two versions: `multiple-versions` is a warning there, not an
    error;
  - `ab_glyph_rasterizer` 0.1 (`std`): coverage. Apache-2.0, no
    dependencies;
  - `write-fonts` 0.54 (`tables`), a dev-dependency for the fixture
    font: MIT OR Apache-2.0, the same `read-fonts` 0.45 as `skrifa`, and
    `kurbo`, `indexmap` and `log` (MIT OR Apache-2.0).
  - Not `fontdue` or `ab_glyph`: both bring `ttf-parser`. A crate's
    current version may have moved; take the newest that keeps the
    licenses and the shared `read-fonts`, and say so in the notes.
  - These are tools' crates, not a game's: no shipped game gets bigger,
    so no toggle (AGENTS.md rule 13).
- **`crates/cli/src/font_atlas/outline.rs`** (std):
  - `rasterize(bytes, px, smooth, wants: impl Fn(char) -> bool) ->
    Result<Outlines, String>`: each glyph of the font's character map
    that `wants` keeps, drawn unhinted at `px` pixels per em through
    `skrifa`'s `OutlinePen` into `ab_glyph_rasterizer`.
    `Outlines { line_height, baseline, glyphs: BTreeMap<char, Raster> }`
    and `Raster { left, top, w, h, advance, alpha: Vec<u8> }`, with
    `left` and `top` from the pen and the line's top. The metrics are
    rounded to whole pixels: the line height from ascent, descent and
    line gap, the baseline from ascent, an advance per glyph. A pixel
    half covered or more is opaque (255) and the rest clear; with
    `smooth`, the coverage is kept as alpha. Bytes that aren't a font
    are an error, never a panic.
  - The characters: for `font-atlas`, those its `RunOptions::chars`
    wants; for `text-font`, those `AtlasChars::default()` wants plus
    `--glyphs`.
- **Cells:** `read_font(path)` stays as it is, BDF only: Hello, Grid's
  test (`examples/hello-grid/tests/it/files.rs`) calls it, and the game
  may. A new `font_atlas::read_any(path, outline: Option<OutlineSize>,
  wants: &dyn Fn(char) -> bool) -> Result<(BitmapFont, Vec<char>),
  String>` reads by extension: `.bdf` through `read_font` (`wants`
  unused: a BDF is read whole, and `build_atlas` keeps what
  `AtlasChars` wants, as today), `.ttf` and `.otf` through `rasterize`
  with `wants` passed on, anything else refused naming the three it
  reads. `run` passes `|c| chars.wants(c)` for the fonts, and for a
  `--wide` font the characters `AtlasChars::wants_wide` keeps in its
  set. The `Vec<char>` lists the glyphs it cut. `OutlineSize { px: u16, cell: Option<(u32, u32)> }`
  (`#[non_exhaustive]`, with a constructor that takes no two neighbouring
  numbers, ADR-0151) comes from `font-atlas <font>... <out-dir> --px <n>
  [--cell <w>x<h>]`. A TTF or OTF without `--px` is refused with a
  message that asks for it. The cell is the widest advance of the glyphs
  `rasterize` kept (those `wants` keeps, so the game's text can widen
  it) by the line height, unless `--cell` says otherwise, which pins it; each glyph sits at its `left`
  and `top` in its cell. A glyph past its cell is cut, and the summary
  names it. It builds a `BitmapFont`, so `build_atlas`, `one_bit` and the
  RON header don't change (`one_bit` still refuses cells wider than 8
  pixels, as it does for a BDF). `run` reads every font through
  `read_any`, and `RunOptions` gains `outline: Option<OutlineSize>`.
  `--wide` reads its font through `read_any` too, with the wide cell as
  its `--cell`.
- **Proportional:** a new command, `text-font <font.ttf|.otf> <out-dir>
  --px <n> [--smooth] [--glyphs <chars>]` (`crates/cli/src/text_font.rs`,
  then a `pub mod`). It runs in a project, as `font-atlas` does, for the
  command its header names, but needs no part of `shuyi.ron`. It writes
  `<stem>.ron` (a `ProportionalFont`, with a header comment naming the
  source file and the command, as `atlas.ron`'s has, then `font_ron`'s
  body) and one page `<stem>_0.png`, white with the glyphs' alpha:
  - the page is 256 pixels wide, or as wide as the widest glyph;
  - glyphs go in code-point order, left to right, one pixel apart; a new
    row starts when the next glyph doesn't fit, one pixel below the
    tallest glyph of the row above;
  - a page taller than `MAX_SIDE` (4096, `crates/assets/src/image.rs`)
    is refused; more pages are a follow-up if a font needs them;
  - it fails if the font lacks a glyph of `--glyphs`;
  - the page is built as an `Image` (`Image::filled(width, height, [255,
    255, 255, 0])`, then each glyph's alpha) and written with
    `encode_png`.
- Usage lines for both in `crates/cli/src/lib.rs`, and `font-atlas`'s
  module doc and the book's chapter 3 (`site/content/learn/book/
  assets-and-formats.md`) say a TTF or OTF works with `--px`.
- **Fixtures, all our own** (no row in `THIRD_PARTY_ASSETS.md`):
  - a tiny TTF built in the tests with `write-fonts` (`pub(crate) fn
    fixture_ttf()` in `crates/cli/src/font_atlas/outline/tests.rs`, which
    `text-font`'s tests use too): 1,000 units per em, an ascent of 875, a
    descent of 125 and no line gap, and glyphs whose outlines are squares
    on a 125-unit grid: `A`, `B` and `?` 5 pixels wide with an advance of
    6, a space, `W` 10 pixels wide with an advance of 11, and `Ж` (outside
    `ATLAS_RANGES`). At `--px 8` the line is 8 pixels, the baseline 7, and
    each square one whole pixel. No font file is committed;
  - `text-font`'s reference outputs for the fixture at `--px 8`,
    committed in `crates/cli/src/text_font/`.
- `docs/formats.md`'s proportional-font paragraph and ADR-0178 §3
  already name these commands: check they still match.

**Out (do not do):**

- TTF or OTF read at run time (ADR-0178 §3: a follow-up if a game needs
  sizes chosen while it runs);
- kerning from a TTF's `kern` or `GPOS` tables, hinting, SDF and MSDF;
- text runs and fonts by id (2334);
- a proportional BDF (`DWIDTH`) as a text font;
- shipping any font: a game picks and licenses its own.

**Estimated size:** about 1,100 lines (code 550, tests 400, docs 150).

**Split:** past 1,000 lines, split off `text-font` (its command, page
layout, references and usage line) into a new ticket, keeping the
crates, `rasterize`, `read_any` and `font-atlas --px`/`--cell` here.

## Implementation steps

1. Read ADR-0178, `crates/cli/src/font_atlas.rs` (`RunOptions`, `run`,
   `read_font`, `build_atlas`, `one_bit`), `crates/cli/src/text_font.rs`,
   `crates/cli/src/lib.rs` (`font_atlas`, the usage text), and
   `crates/assets/src/font/proportional.rs`.
2. Add `skrifa`, `ab_glyph_rasterizer` and `write-fonts` (dev) to
   `crates/cli/Cargo.toml`. Run `cargo deny check` and `cargo tree -i
   ttf-parser`.
3. Write `fixture_ttf()` and `rasterize`, with their tests.
4. Write `read_any`, `OutlineSize`, `RunOptions::outline` and the flags
   of `font-atlas`.
5. Write `text-font`, make `text_font` a `pub mod`, and add the usage
   lines.
6. Run `text-font` on the fixture, look at the page, and commit the
   reference outputs.
7. Update the book's chapter 3 and `font-atlas`'s module doc.
8. Run the gates.

## Acceptance criteria

- [x] `text-font` on the fixture TTF writes a PNG and a RON byte-equal
      to the committed references. CI runs the tests on Windows, Linux
      and macOS, so the output is the same on all three.
- [x] The RON `text-font` writes loads through `Formats::standard()` as a
      `ProportionalFont` beside its page (test).
- [x] Each fixture glyph's opaque pixels are exactly the squares it was
      drawn with (a test of a look, reading pixels).
- [x] `read_any` on the fixture TTF at `--px 8` gives 11 by 8 cells;
      with `--cell 8x8` it cuts `W` and lists it; a TTF without `--px` is
      refused; a `.woff` is refused naming the three it reads (tests).
- [x] `font-atlas <fixture.ttf> <out-dir> --px 8 --cell 8x8` writes an
      atlas that `FontAtlasDef::from_source` accepts, and its summary
      names `W` as cut (test).
- [x] `rasterize` keeps `Ж` only when `wants` does (test).
- [x] `read_font` keeps its signature, and every BDF test and output is
      unchanged (Hello, Grid's `files` test among them).
- [x] `cargo deny check` passes and `cargo tree -i ttf-parser` shows
      only macroquad's path.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `rasterize` on bytes that aren't a font; the cell size from a
  TTF, with `--cell` and a cut glyph; `read_any` by extension, and
  without `--px`; `text-font` refusing a font that lacks a `--glyphs`
  character; a page that would pass `MAX_SIDE` refused.
- Snapshot / integration: the `text-font` references; the fixture's
  pixels; `font-atlas` on the fixture TTF.

## Completion notes

`font-atlas` reads a TTF or OTF with `--px <n>` (and `--cell <w>x<h>`),
and `text-font` bakes one into a proportional font, both through
`font_atlas::outline::rasterize` (`skrifa` draws each glyph unhinted into
`ab_glyph_rasterizer`). `read_font` is untouched; `read_any` sends a
`.bdf` to it and nothing else changes for a BDF. The fixture TTF is built
in the tests with `write-fonts`; no font file is committed.
`text-font`'s references are `crates/cli/src/text_font/fixture.ron` and
`fixture_0.png` (`SHUYI_BLESS=1 cargo test -p shuyi-cli --lib text_font`
rewrites them); I looked at the page: `,` `?` `A` `B` `W`, one pixel
apart.

Deviations:

- **Newer crates**, as the ticket allows: `skrifa` 0.50 and `write-fonts`
  0.56, which share `read-fonts` 0.47; `ab_glyph_rasterizer` 0.1.10.
  `write-fonts` also brings `arrayvec`, `euclid` and `polycool` (MIT OR
  Apache-2.0) through `kurbo`, in the tests only. `cargo deny check`
  passes; `cargo tree -i ttf-parser` shows only `fontdue` under macroquad.
- **Not `OutlinePen`:** `skrifa` 0.50 keeps its older API
  (`MetadataProvider`, `OutlinePen`, `outline_glyphs`) "so that existing
  code builds, and hidden from the documentation". `rasterize` uses the
  documented one: `skrifa::Font` for the metrics (`h_line`: `hhea`, or
  `OS/2`'s when the font asks) and the character map, and
  `ScalerFont::force_unhinted` drawing into a `PathSink`.
- **The fixture has a `,` too** (a left bearing of one pixel and a tail
  below the baseline), so a glyph's offset and the descent are tested,
  in cells and on the page. `Ж` is 7 pixels wide with an advance of 8,
  the space an advance of 3. The cell stays 11 by 8.
- **A glyph's raster is trimmed** to the pixels with any coverage, so a
  page's rects are tight.
- **Every other font drawn from outlines takes the first font's cell**
  (the extra fonts and `--bold`), as `--wide` takes twice its width:
  measured on its own, `BitmapFont::add` would refuse its size.
- `--cell` without `--px` is a usage error, and `--px`'s and `--cell`'s
  values aren't moved to the project's root as paths are when
  `font-atlas` runs in the game's tool program.
- `text-font`'s RON header names the size too: "Generated by `shuyi
  text-font --px 8` from fixture.ttf".
- `text_font` is a `pub mod` with `RunOptions` (`#[non_exhaustive]`),
  `run` and `PAGE_WIDTH`, as `font_atlas` has.
- **The compile budget** (`tools/compile-budget.ron`) goes from 159 to
  171: `cargo xtask compile-times --count-only` counts 12 more crates in a
  new game's tree, all in its tools (the file lists them). The ticket
  didn't name it.

Book: chapter 3 (`assets-and-formats.md`) says how `font-atlas --px` and
`text-font` read a TTF or OTF, and that nothing draws a proportional font
yet; 2334's clause now says to rewrite that sentence.
Skills: `shuyi-import-art`'s font atlas row says a TTF or OTF works with
`--px`; the proportional font's own row is 2334's (its **From 2224
(done)** clause).
Formats: `docs/formats.md`'s proportional-font paragraph names
`text-font`; ADR-0178 §3 and §4 already matched.

Behaviour: shuyi-cli: `font-atlas` reads a font by its extension: a
`.ttf` or `.otf` with `--px`, a `.bdf` as before, and refuses any other
(a BDF file named otherwise was read before).
Behaviour: shuyi-cli: `font-atlas`'s summary has a second line naming the
glyphs cut at their cells' edges, for a TTF or OTF.
Behaviour: shuyi-cli: `font_atlas::RunOptions` has `outline` (no break:
`#[non_exhaustive]`), and `shuyi text-font` is a new command.

No break. `gh search code --repo ibasho-corp/visions-of-shuyi` for
`font_atlas::RunOptions`, `read_font` and `text_font`: the game's
`crates/tools/src/game_tools/tests.rs` builds `RunOptions` with
`default()` and runs it on BDF fonts only, which `read_any` reads with
`read_font` as before, so its atlas test sees the same files.
Game: nothing to adopt, the game's fonts are BDF and its atlas is
unchanged.

No ticket: a page past 4,096 pixels is refused; more pages wait until a
font needs them (the ticket's **Scope**). No ticket: TTF read at run
time waits for a game that asks (ADR-0178 §3).

Size: 2,120 counted lines, not split at the ticket's valve: `text-font`
(its command, page layout, references and tests, about 600 of them) was
finished and tested before the count passed 1,000, and a split keeps
finished work (work-ticket §3). Most of the rest is tests (849).

Follow-ups: none

Nick input: none.
