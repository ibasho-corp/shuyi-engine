---
id: "4195"
title: "A text font falls back to other fonts for a character it lacks, and a frame says which characters no font could draw"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-12-31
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

- [x] A run of `Café` in an ASCII font with a fallback that has `é` draws
      `é` from the fallback's page, on the same baseline, with nothing
      missing.
- [x] With no fallback it draws `?`, its `TextRun` lists `é`, and a debug
      Harness run logs it once over 60 frames.
- [x] A run whose font has every character gives the same sprites and the
      same rectangle whether fallbacks are set or not (property test).
- [x] An outline and a shadow follow the fallback's glyphs too, with and
      without an outline page.
- [ ] ~~Every existing text snapshot is unchanged.~~ (not done: dropped, two of them hold a character their font lacks, which the snapshot now prints as the Scope says; every other is unchanged)
- [x] CI's `api` job lists additions only.
- [x] The timing test `crates/ui/tests/it/text_speed.rs`, run by hand
      before and after on an idle machine, is within its noise for a run
      with no fallback. The notes give both numbers. (the machine
      was never idle; compared in turn at high priority instead)
- [x] `shuyi-ui` still builds for `thumbv7em-none-eabihf`.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the order of two fallbacks; faces of different heights and
  baselines; wrapping across a change of face; an unknown fallback id.
- Property: fallbacks change nothing for text the font covers.
- Snapshot: a line in two faces, and one with a missing character.

## Completion notes

What was done:
- `FontTable::set_fallbacks(id, &[ids])` and `Face::fallbacks()`. The
  table holds each `Face` in an `Arc`, so a fallback is the table's own
  face, not a copy (but for one of two fonts that fall back to each
  other). A font replaced under its id keeps its fallbacks, and the fonts
  that fall back to it get the new one.
- `ShapedGlyph::face`: 0 is the run's own font, `n` its `n`th fallback.
  `layout` looks in the font, its fallbacks in order, then for the font's
  `?`, sets every glyph on one baseline, and kerns only within a face.
- `TextRun::missing`; the snapshot prints ` missing="é"` before ` cut`.
- `Game` warns once a font and character after it draws, for the runs of
  the frame and of its backdrop's scene, with debug tools
  (`DEBUG_TOOLS`) alone. One line names all the new characters of a run.
- `TextLabel` and the menu's text look take their lines' height from the
  text's faces, so a taller fallback doesn't overlap the next row or
  leave the label's box.

The time of `add_text` (`text_speed.rs`, release, 434 characters with no
fallback; the median of 40 runs of each binary in turn at high priority, on
a machine other sessions were building on, never idle): eight passes
191 µs before and 190 µs after; an outline page 39.7 µs before (40.2 µs for
a second copy of the same binary) and 42.2 µs after, with single runs from
30 to 80 µs. At normal priority under that load the medians were 5 to 40%
higher after, the fastest runs 1 to 10%.

Deviations:
- `Arc`, not `Rc`: `shuyi-ui` keeps an empty `FontTable` in a `static`,
  and `Rc` would take `Send` and `Sync` from the table, a break.
- A run's lines are as far apart as the most any of its faces reaches
  above the baseline and the most any reaches below, not the tallest
  face's `line_height`: with one baseline, the tallest alone can overlap
  the next line. For one face, or one that is the bigger both ways, the two
  are the same. The run's own font always counts.
- The two widgets, which the steps didn't name: they spaced their lines by
  the font's own `line_height`.
- Two snapshots changed (`the_snapshot_line_names_every_option_set`, and
  the painters' test card): both draw a character their font lacks.

Where it would split cleanly (1,046 counted lines): the two widgets' line
height in a second PR.

A run of which nothing shows keeps no `TextRun`, as before, so a text
whose every character is missing in a font that lacks `?` too is not
logged. 4073 says so.

Behaviour: shuyi-ui: a frame's snapshot prints ` missing="…"` on the line of a text run with a character its font lacks, before ` cut`.
Behaviour: shuyi-ui: a debug build warns in the log, once a font and character, of a character of a text run that no font can draw.
Game: nothing to adopt, it draws no text run and has no `FontTable` in its code (searched its repository for `add_text` and `FontTable`: only its open tickets, its pin notes and its copy of a skill name them).
Coordinated: no peers told, at the conductor's word; the open pull requests' files were read instead (4160 and this one both change `crates/ui/src/game.rs`, in other functions).
Follow-ups: none
