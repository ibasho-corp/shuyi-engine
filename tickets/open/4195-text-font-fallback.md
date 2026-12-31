---
id: "4195"
title: "A text font falls back to other fonts for a character it lacks, and a frame says which characters no font could draw"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: in-progress
blocked_by: []
nick_input: none
completed:
---

# 4195 — Fallback fonts for text runs, and missing characters named

## Context

Found by the audit of 2026-12-22, read in the code.

A text run (`GlyphBuffer::add_text`, ADR-0178) draws in one proportional
font of the game's `FontTable`. `shaped`
(`crates/ui/src/frame/text.rs:176`) draws `?` for a character the font
lacks, and lists it in `TextLayout::missing`.

- **Nothing reads that list.** `add_text_in`
  (`crates/ui/src/frame/glyph_buffer/runs.rs:182`) drops it. The only
  reader is `frame/text/tests.rs`. No log line and no tool names the
  character.
- **`shuyi check` can't see it.** It checks a game's text against the cell
  atlas alone (`font::undrawn`, `crates/cli/src/contract/check.rs:170`).
  Ticket 2350 (done) made that promise for cells: "check fails on text it
  can't draw". Text runs don't keep it.
- **There is no way out for the game.** `Face` holds one font. A game with
  a title font of 95 ASCII glyphs shows `?` for each accent of a French
  pack, and nothing but `?` for a Japanese one, unless its code picks
  another font for the whole run.

The cell atlas already has the idea: `font-atlas` takes several fonts, and
a language names its wide set. Godot, Unity and web pages all let a font
name others to fall back to (general knowledge, not checked here).

**Who meets it:** a game that builds a `FontTable`. The engine's screens
draw in cells, and no template or example builds one today.

## Nick input

None.

## Scope

**In:**
- **Fallbacks on a face.** `FontTable` gains a method that gives the font
  `id` an ordered list of other fonts of the same table. `Face` gains
  `fallbacks`, private or additive (it is `#[non_exhaustive]`). Every
  public function that takes one `&Face` (`layout`, `measure`,
  `add_text`, `add_text_in`) keeps its signature and finds them there. The
  table shares its faces (`Rc`), so a fallback isn't a second copy of a
  font. A fallback's own fallbacks are not followed.
- **Shaping looks in order:** the font, then each fallback, then the
  font's `?`. `ShapedGlyph` gains which face its glyph is from. `shape`
  takes a font and not a face, so it stays as it is, for one font.
- **Lines fit what they hold.** Glyphs of two fonts sit on one baseline
  (`ProportionalFont::baseline`). A run's line height is the tallest of
  the faces it draws from, so a run that uses no fallback keeps today's
  layout to the pixel. No kerning between two faces.
- **The pages come from the right face.** `add_text_in` reads a glyph's
  page and outline page from the face the glyph is from.
- **The frame says what is missing.** `TextRun` gains `missing`, the
  characters no face could draw, each once. An empty list allocates
  nothing. The frame's snapshot prints it when it isn't empty.
- **A debug build logs each one once,** with the font's id and the text,
  from `Game` after it draws. A release build logs nothing.

**Out (do not do):**
- Naming them in `shuyi check` (4073 does it, from the drawn frames). A
  check of every text against every font would warn about each language
  whose text is drawn in cells.
- Fonts in the files of a game on the short path (4162 does it).
- An order of fallbacks for each language, and a field in `lang.ron` (4641
  does both, after this).
- Right-to-left and shaped scripts (2908, parked).

**Estimated size:** about 700 lines (code 250, tests 380, docs 70).

## Implementation steps

1. `crates/assets/src/font/table.rs`: hold the faces shared, add the
   fallbacks, and refuse an id the table lacks or a font as its own
   fallback, with a clear error.
2. `crates/ui/src/frame/text.rs`: one private helper gives a shaped
   glyph's `Glyph` from its face, and every reader in the file uses it.
3. `glyph_buffer/runs.rs`: pages by face, and `TextRun::missing`.
4. The log line, once for each font and character, kept in `Game`.
5. The book's part on text runs, with an ASCII font falling back to one
   with accents, and `skills/shuyi-screen`.

## Acceptance criteria

- [ ] A run of `Café` in an ASCII font with a fallback that has `é` draws
      `é` from the fallback's page, on the same baseline, with nothing
      missing.
- [ ] With no fallback it draws `?`, its `TextRun` lists `é`, and a debug
      Harness run logs it once over 60 frames.
- [ ] A run whose font has every character gives the same sprites and the
      same rectangle whether fallbacks are set or not (property test).
- [ ] An outline and a shadow follow the fallback's glyphs too, with and
      without an outline page.
- [ ] Every existing text snapshot is unchanged.
- [ ] CI's `api` job lists additions only.
- [ ] The timing test `crates/ui/tests/it/text_speed.rs`, run by hand
      before and after on an idle machine, is within its noise for a run
      with no fallback. The notes give both numbers.
- [ ] `shuyi-ui` still builds for `thumbv7em-none-eabihf`.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the order of two fallbacks; faces of different heights and
  baselines; wrapping across a change of face; an unknown fallback id.
- Property: fallbacks change nothing for text the font covers.
- Snapshot: a line in two faces, and one with a missing character.

## Progress

- Steps 1 to 4 done, with their tests; `cargo test -p shuyi-ui` passes.
  Next: the timing after, clippy, the book and the skill, the gates.

## Completion notes
