---
id: "3868"
title: "font-atlas makes an atlas from a font with cells over 8 pixels wide, keeps the picture within 2048 pixels where it can, and finds a named wide font from any folder"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/cli/src/font_atlas.rs", "crates/cli/src/font_atlas/outline_tests.rs", "crates/cli/src/lib.rs", "site/content/learn/book/assets-and-formats.md"]
---

# 3868 — font-atlas takes wider cells, bigger sets and a named wide font

## Context

Found by the audit of 2026-12-22, by reading the code. Three faults of
`shuyi font-atlas` (`crates/cli/src/font_atlas.rs`), the first the one a
new game meets.

**1. A font wider than 8 pixels makes no atlas at all.** `run` always
calls `one_bit(&atlas.def, &atlas.image)?` before it writes anything, and
`one_bit` refuses `cell_w > 8`. So a 10 × 20 bitmap font, or a TTF whose
widest advance is 9 pixels or more, ends in "the one-bit atlas holds
cells up to 8 pixels wide, not 11", and neither `atlas.png` nor
`atlas.ron` is written. Only a one-bit target reads `atlas_1bit.bin`; in
this repository only `examples/hello-grid` names it. The rest of the tool
allows cells up to 128 pixels (`in_cells`). The book's TTF section
(`site/content/learn/book/assets-and-formats.md`, *Most pixel fonts come
as a TTF*) says the cell is measured from the font and never names the
limit. Two tests pin the refusal: `outline_tests.rs`
(`font_atlas_on_a_ttf_writes_an_atlas_that_loads_and_names_the_cut_glyph`)
and `lib.rs` (`font_atlas_draws_a_ttf_at_px_in_cells_pinned_by_cell`).
3804 (done) added TTF fonts and left the refusal as it was.

What this does not change: the grid layer and `ConsoleSpec::text` use
cells of 8 × 16. A wider atlas is for a game with a console of its own
size, or for text drawn from the atlas.

**2. A large set makes a picture no one can load.** The atlas always has
`COLUMNS` = 32 columns, and `run` never checks its height. At 16 pixels a
row, `image::MAX_SIDE` (4096) is 256 rows, or 8,192 cells, and a wide
glyph takes two. Past it, `run` prints success and the picture is refused
when the game loads it. The web profile's `max_texture_side` is 2048:
4,096 cells. `text-font` refuses a page past `MAX_SIDE`; `font-atlas`
doesn't. Only a game with a very large Chinese or Japanese text reaches
this.

**3. `--wide ja=<font>` breaks from a subfolder.** When the plain `shuyi`
runs on a project with a `game`, from a folder other than the root and
without `--no-text`, `from_the_root` (`crates/cli/src/lib.rs`) rewrites
the arguments. It knows `--px` and `--cell`, and takes every other word
for a path. So `--wide ja=w.bdf` becomes `--wide <folder>/ja=w.bdf`, and
`WideFont::parse` reads that as the unnamed set with a path that isn't
there. An absolute `ja=C:/fonts/w.bdf` breaks the same way. Two named
sets both become the unnamed one, and the answer is the usage text. 2303
(done) added named sets and didn't touch `from_the_root`.

## Nick input

None.

## Scope

**In:**
- With cells over 8 pixels wide, `run` writes `atlas.png` and `atlas.ron`,
  removes an `atlas_1bit.bin` left in the folder from before, and says so
  in one line: `font-atlas: no atlas_1bit.bin: its cells are over 8 pixels
  wide, and a one-bit target draws at most 8`. `one_bit` itself keeps its
  refusal, and so does the one-bit renderer
  (`crates/ui/src/frame/onebit.rs`, `Font::new`).
- The number of columns is chosen for the whole atlas, bold face
  included: 32 while the picture is at most 2048 pixels tall, then 64,
  128 and so on while the width stays at most 2048. If none fits, the
  smallest number of columns whose picture is within `MAX_SIDE` on both
  sides, with a line saying it is too big for the web's 2048. If none
  does, a failure that names the size and writes nothing.
- `from_the_root` moves only the path of `--wide`'s value and keeps the
  set's name.
- The book's TTF section says what a wider cell means.

**Out (do not do):**
- Another format for the one-bit atlas, or wider cells on a one-bit
  target.
- Packing glyphs of different widths: `text-font` does that.
- A change to `atlas.ron`: it already carries `columns`, and its readers
  use it (`FontAtlasDef::cell_rect`).

An atlas that fits today comes out byte for byte the same. A
`Behaviour:` line says that a wider font no longer fails.

## Implementation steps

1. `run`: call `one_bit` only when `def.cell_w <= 8`; else remove the
   stale file and add the line to the summary.
2. Give `build_atlas_with_sets` and `add_bold` the column count through a
   private function (`add_bold` reads `def.columns`). The public
   functions keep their signatures and 32 columns. The rule that a wide
   glyph never splits across a row uses the same count.
3. `run` tries 32, 64, 128 … and keeps the first atlas, bold face
   included, that meets the rule above.
4. While there, share the loop that writes a glyph's pixels into the
   picture: `build_atlas_with_sets` and `add_bold` hold the same eight
   lines.
5. `WideFont::to_arg`, beside `parse`, and `from_the_root` using both.
   `corners` calls `from_the_root` too and has no `--wide`: its arguments
   must come out as they do now.
6. Change the two tests that pin the refusal, then the book.

## Acceptance criteria

- [ ] The 11-pixel fixture TTF at `--px 8` writes `atlas.png` and
      `atlas.ron` that `FontAtlasDef::from_source` reads, no
      `atlas_1bit.bin`, and the summary says why. A stale
      `atlas_1bit.bin` in the folder is gone.
- [ ] An atlas of 6,000 made-up wide glyphs in 8 × 16 cells is at most
      2048 pixels on each side, and `problems` and `image_problems` are
      empty, with a bold face and without.
- [ ] A set that fits no picture of 4096 pixels a side fails with the
      size, and writes nothing.
- [ ] Every checked-in atlas made by the tool comes out byte-equal.
- [ ] **Guard:** a test runs `from_the_root`, then `WideFont::parse`, on
      `ja=w.bdf`, `ja=<absolute>` and `w.bdf`, and gets the same set and
      the moved path. A second test lists every option of `font-atlas`
      that takes a value and fails for one that `from_the_root` has no
      rule for.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the column choice at and past each limit; wide glyphs at a row's
  end with 64 columns; the bold face after them.
- Integration: `run` on the fixture TTF and on a made-up wide font.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.)*
