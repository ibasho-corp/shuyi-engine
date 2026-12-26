# ADR-0178: Text off the cell grid: proportional fonts as a kind of their own, BMFont read directly, TTF and OTF baked by the tools, and text runs of shaped glyphs

- **Status:** Accepted
- **Date:** 2026-11-29
- **Related tickets:** 2224 (this: the ADR, the kind and its formats),
  3804 (TTF and OTF baked by `font-atlas` and `text-font`), 2334 (text
  runs and fonts by id), 2908 (parked: right-to-left and shaped scripts),
  2350 (the characters an atlas keeps), 2301 and 2303 (wide cells)
- **Extends:** ADR-0003 §5 (its last line replaced, after ADR-0163: a game
  may draw text and UI off the cells); ADR-0004 §2 (the Fonts row: TTF and
  OTF through the tools, BMFont read directly); ADR-0007 §3 (TTF and OTF
  baked by the tools, an exception as BDF is; BMFont read directly)
- **Amends:** ADR-0163 (its text, kept on glyph cells, may be drawn off the
  cells too)
- **Governs:** `crates/assets/src/font/proportional.rs`,
  `crates/ui/src/text.rs`, `crates/ui/src/frame/glyph_buffer.rs`,
  `crates/assets/src/font/`

## Context

Every engine of the comparison of 2026-10-20 (Bevy, Godot, Unity,
Unreal, GameMaker, Defold, Construct) loads TrueType and OpenType fonts
and draws proportional text anywhere on the screen. Godot and Defold
read BMFont files too, and most free and bought pixel fonts ship as TTF,
OTF or BMFont, not BDF. A 2D game's score, its "+100" over an enemy, a
title or a name tag is text off any grid, in the font its developer has.

What Shuyi has:

- `shuyi_assets::font::FontAtlasDef`: one atlas of fixed cells and a map
  from `char` to cell index. A glyph is found by its place in a grid,
  and 2301 and 2303 shaped that grid for wide cells and wide sets.
- `font-atlas` reads BDF only. ADR-0004 §2's Fonts row says so, which
  already makes fonts the exception to ADR-0007 §3 ("a game never has to
  convert a common file before using it").
- ADR-0003 §5 ends "Menus, text boxes and help bars stay glyph cells in
  every style (game ADR-0038 §3)": the game's own rule, copied into the
  engine. ADR-0163 already lets a panel's border be a picture, and keeps
  its text in cells.
- The frame's items are `Item::Rect` and `Item::Sprite`. `Item` is
  `Copy + Eq + Hash`, and every painter draws sprites: `shuyi-app`,
  `frame-png`, the one-bit renderer, and the Playdate and GBA backends
  after them.
- `fontdue`, which macroquad brings, brings `ttf-parser`, which is
  unmaintained (RUSTSEC-2026-0192, ignored in `deny.toml`).
- Since 2222, pages made in memory have a place: an atlas page is a
  painted picture of the frame (ADR-0157), which `shuyi-app` uploads
  when first drawn.

Nick (2026-10-14, `docs/decisions.md`): a name about glyphs "is
underselling our 2D capabilities". On 2026-10-20 he put the features most
2D games expect after the MVP. The end goal (2026-10-19) is an agent that
makes a game with the font it finds, without hunting for a BDF.

## Decision

### 1. Text and UI off the grid are allowed

This replaces what ADR-0163 left of ADR-0003 §5's last line. A game may
draw text and UI anywhere in console pixels: text runs (2334), sprites
and rectangles. The engine's own widgets keep their glyph look by
default, and no engine screen changes. "Menus stay glyph cells" stays
the game's rule (game ADR-0038 §3), which the game keeps by not drawing
otherwise.

### 2. A proportional font is a kind of its own

`font::ProportionalFont` (`crates/assets/src/font/proportional.rs`),
beside `FontAtlasDef`, not a generalisation of it. A cell font finds a
glyph by its place in a grid, which 2301 and 2303 reshaped for wide
cells; a proportional font finds it by a rectangle on a page. ADR-0019
§1 makes each kind a type, so each keeps its own checks.

```rust
#[non_exhaustive]
pub struct ProportionalFont {
    pub line_height: u16,   // one line's top to the next, in pixels
    pub baseline: u16,      // a line's top to its baseline
    pub pages: Vec<String>, // the pages' file names, beside the font file
    pub glyphs: BTreeMap<char, Glyph>,
    pub kerning: BTreeMap<(char, char), i16>, // added to the advance
}
#[non_exhaustive]
pub struct Glyph {
    pub page: u16,
    pub rect: AtlasRect,    // in its page, in pixels
    pub offset: (i16, i16), // from the pen and the line's top to the rect
    pub advance: u16,
}
```

It is `no_std` and integers only, and has a binary form for the pack
(ADR-0023 §6). `problems(required)` and `page_problems(page, w, h)` check
it as `FontAtlasDef`'s `problems` and `image_problems` do.

### 3. Its formats

- **Read directly** (standard formats, ADR-0007 §3):
  - `font::ProportionalFontRon` (`proportional-font`, `.ron`): the
    engine's own text form, the source of truth;
  - `font::bmfont::BmFont` (`bmfont`, `.fnt`, sniffing `info `): the
    AngelCode BMFont text form, which most bitmap-font tools export.
  Both name their pages by file name, find each beside the font file
  (`AssetPath::sibling`), and check its PNG header. The pages are PNG
  files the platform reads like any picture.
- **At tool time:** TTF and OTF, through `font-atlas` (cells) and
  `text-font` (proportional), written as the engine's RON and a PNG that
  the game checks in, as a BDF is today. This extends ADR-0004 §2's
  Fonts row ("BDF, TTF and OTF through `font-atlas`; TTF and OTF through
  `text-font`; BMFont's text form read directly"), and is an exception to
  ADR-0007 §3 as BDF already is. Why not at run time:
  - a pixel font is drawn at one size, chosen when it is made;
  - a baked file sits at its source's path (ADR-0023 §2), so the pack
    can't turn a TTF into page pictures beside it;
  - the web build, the Playdate and the GBA never carry an outline
    parser or a rasterizer.

  A run-time TTF format is a follow-up, if a game needs sizes chosen
  while it runs: its pages would be painted pictures, as an atlas's are
  (ADR-0157).
- BMFont's binary and XML forms, and the Playdate's own `.fnt` (which
  `BmFont`'s sniff tells apart), are follow-ups if a game asks.

### 4. The crates of the tools

In `shuyi-cli` only, each with `default-features = false` and only the
features named (ADR-0004 §7). Ticket 3804 adds them:

- `skrifa` (`std`) for outlines, metrics and the character map, MIT OR
  Apache-2.0, with `read-fonts` and `font-types`;
- `ab_glyph_rasterizer` (`std`) for coverage, Apache-2.0, with no
  dependencies;
- `write-fonts` (`tables`), a dev-dependency that builds the fixture
  font in the tests, MIT OR Apache-2.0.

Not `fontdue` or `ab_glyph`: both bring `ttf-parser`. `zeno` (MIT OR
Apache-2.0) was the other rasterizer considered.

### 5. Fonts by id (built by 2334)

`FontTable` in `shuyi_assets::font`, like `ImageTable`; `FontId`, `Copy`
like `ImageId`. Each font's pages resolve to `ImageId`s at
`AssetPath::sibling` of the font's path. `GameData::fonts()` returns an
empty table by default.

### 6. Text in the frame (built by 2334)

A text run is laid out into ordinary `Sprite` items, each tagged with
its run, and a `TextRun` record in the `GlyphBuffer` that the snapshot
prints as one line. There is no new `Item` variant:

- `Item` is `Copy + Eq + Hash`, so it can't own the run's string;
- every painter already draws sprites.

The colour is `Paint::Solid`, or the page's own colours with
`Paint::Image`. An outline is the glyph drawn one pixel away in eight
directions; a shadow is one copy at an offset.

### 7. A run is shaped glyphs, not characters

So a shaper or right-to-left text (2908) can come later without breaking
2334's API. Layout turns a string into a list of
`ShapedGlyph { glyph: GlyphRef, cluster: u32, advance: i32, offset: (i32, i32) }`:

- **`GlyphRef`** names a glyph of the font. It is opaque (its field is
  private) and `Copy + Eq + Hash`. Today it holds the glyph's `char`,
  since every glyph of a BMFont or a baked font has one. A shaped font's
  glyphs may have none (a ligature, a joining form), so a later
  `GlyphRef` can hold an index into the font instead.
- **`cluster`** is the byte offset in the run's text of the characters
  the glyph came from, so a caret, a hit test or a cut maps back to the
  text without assuming one glyph per `char`.
- **`advance` and `offset`** are in pixels, with the kerning already in
  the advance. Positions come only from them, never from the text's
  order, so a later pass may reorder or merge glyphs.
- **Characters become glyphs in one function**: the font's character
  map, then its kerning, through `ProportionalFont::glyph(char) ->
  Option<GlyphRef>`, `ProportionalFont::get(GlyphRef) -> Option<&Glyph>`
  and `ProportionalFont::kerning(GlyphRef, GlyphRef) -> i16`. Layout
  never reads `glyphs` or `kerning` by `char` itself. A shaper replaces
  that one function.
- `ProportionalFont` and `Glyph` are `#[non_exhaustive]`, so a table of
  glyphs with no character, and kerning between them, can be added
  without a break. `kerning` stays keyed by `(char, char)` in the file,
  as BMFont writes it.

### 8. Out

Rasterising at run time, SDF and MSDF, a shaper itself, right-to-left
text (2908), emoji, and kerning read from a TTF's `kern` or `GPOS`
tables. Styled spans are 2347's, in cells; spans in a run are 2334's to
decide.

## Consequences

- A game uses a BMFont as it finds it, and a TTF or OTF after one
  command, with no hunt for a BDF.
- Two font kinds to keep. They share `AtlasRect` and the page check, and
  nothing else: what a cell font does (wide sets, bold faces, ink boxes,
  cell widths in the glyph buffer) has no meaning for text runs, and a
  proportional font's kerning and offsets none for cells.
- A pixel font is baked at one size. A game that wants another size bakes
  another font, or waits for the run-time follow-up.
- The game changes nothing: it stays all glyph cells by its own rule, and
  `FontAtlasDef` and `read_font` are untouched.
- The pack's version moves for the new kind's binary form.

## Alternatives considered

- **Generalise `FontAtlasDef` to rectangles.** It would carry two
  meanings in one type: every cell-font field (columns, wide sets, bold
  cells) would be empty or wrong for a proportional font, and every
  renderer of cells would have to refuse half of it.
- **Read TTF at run time now.** It needs an outline parser and a
  rasterizer in every build, web and handhelds included, for fonts that
  are drawn at one size, and today's only parser in the tree is the
  unmaintained `ttf-parser`.
- **A new `Item::Text` in the frame.** `Item` is `Copy + Eq + Hash` and
  owns no string, and every painter would need a new case; sprites are
  drawn by all of them already.
- **Runs of characters** (a glyph per `char`, placed in text order). It
  is simpler today, and a shaper or right-to-left text would break every
  caller of the layout later.
- **`fontdue` or `ab_glyph`.** Both bring `ttf-parser`.
