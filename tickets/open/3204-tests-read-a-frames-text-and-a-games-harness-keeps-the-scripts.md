---
id: "3204"
title: "Tests read a frame's text, find glyphs the font lacks, and a game's own Harness keeps the scripts"
type: feature
milestone: After MVP
tier: 0
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3204 — Tests read a frame's text, and a game's own Harness keeps the scripts

## Context

A request from the game.

1. **The game ticket:** game#1214, which deletes the game's copies once
   this lands
   (`github.com/ibasho-corp/visions-of-shuyi/blob/main/tickets/open/1214-tests-read-frames-through-the-engines-readers.md`).
   It is not a blocker of this one.
2. **The job in one sentence:** a test asks "what does row 31 say?",
   "is `LEVEL CLEAR` on screen?" or "does this frame draw a glyph the
   font lacks?" in one call, and a game that wraps the `Harness` with
   lookups of its own chains the engine's scripts on its wrapper.
3. **The friction numbers:** no friction review; found by the
   game/engine boundary audit of 2026-11-03. The game holds about 54
   copies of a 5-8 line `row`/`shows`/`text(buf, x, y, w)` helper over
   `GlyphBuffer::get`, and 7 copies of an 8-line "every glyph drawn is
   in the font" test (split `snapshot()` at `--- colours ---`, then
   `FontAtlasDef::glyph_rect`): about 350-420 test lines. Its Harness
   newtype re-declares 10 scripts as one-line forwarders (about 40
   production lines), only because `Harness::keys` and the others
   return `&mut Harness<G>`, which drops the wrapper's own methods from
   a chain. This repository has 14 such row readers of its own (Scope).
4. **The generic shape:** text readers on `GlyphBuffer` (`shuyi_ui`)
   and the same on the `Harness` for its current frame; a list of the
   glyphs a frame draws that a `FontAtlasDef` lacks; and a `Scripts`
   trait that gives a game's wrapper type the Harness's scripts,
   returning the wrapper.
5. **An example from a game that isn't tactics:** a puzzle game's test
   checks that row 2 reads `LEVEL CLEAR` after the last move; a farming
   game wraps the Harness with `crops()` and `with_rain()` and writes
   `h.keys("f").with_rain()`.

6. **Frame items too** (found by the 2026-11-28 comparison with Arcane):
Arcane ships `findDrawCalls`, `assertSpriteDrawn` and
`assertNothingDrawnAt` to its games' tests. Shuyi's tests read a frame's
items only through `GlyphBuffer::items()` (`crates/ui/src/frame/glyph_buffer.rs:776`)
or the snapshot's `--- overlays ---` section. So "is the coin picture
drawn over tile (5, 3)?" is a loop in every game's tests.

7. **Why a trait and a test.** This ticket first planned a macro over 16
scripts, kept in step by a doc comment. On 2026-12-22 the Harness has 33
scripts of that shape: 23 in `crates/platform/src/harness.rs` and 10 in
`harness/pointer.rs`. The list had fallen 17 behind before anyone wrote
the macro, so the guard is a test that compares the two lists.

Amended 2026-12-22 (audit): the scripts reach a wrapper through a trait
with a test that none is missing, and two more row readers go, with a test
that keeps them away.

## Nick input

None.

## Scope

**In:**
- `GlyphBuffer` (`crates/ui/src/frame/glyph_buffer.rs`): `row_text(y)`,
  `text_at(x, y, w)`, `rows()`, `shows(text)`, `glyphs_missing(font)`.
- `Harness` (`crates/platform/src/harness.rs`): the same five on
  `self.game().buffer()`.
- `Scripts` (`crates/platform/src/harness/scripts.rs`, in
  `shuyi_platform::harness`): a trait with an associated type `Game:
  GameData` and one required method, `fn harness(&mut self) -> &mut
  Harness<Self::Game>`. Each script is a provided method that calls the
  Harness's own and returns `&mut Self`. A game writes a three-line impl,
  and a test file that chains scripts on the wrapper imports the trait.
  The Harness's own methods stay as they are, so a plain `Harness` needs
  no import and nothing breaks.
- **The row readers in `crates/ui`, all 14 replaced:** `fn row` in
  `debug/tests.rs`, `debug/camera/tests.rs`,
  `dialogue/text_box/glyph/tests.rs`, `frame/draw/tests.rs`,
  `frame/glyph_buffer.rs` (its tests), `frame/glyph_buffer/copy_tests.rs`
  (it reads a missing cell as `?`: `text_at` reads a blank, so check its
  cases), `widgets/ask/tests.rs`, `widgets/menu/glyph.rs`,
  `screens/profiles/glyph.rs` and `widgets/name_entry/tests.rs` (the
  last two trim: keep `.trim()` at their call sites), `fn text` in
  `screens/key_bindings/glyph/tests.rs` and
  `screens/layout_picker/glyph.rs`, `fn glyphs` in
  `frame/glyph_buffer/caps_tests.rs`, and `fn glyphs` in
  `tests/it/cinematic.rs`, which is `rows()`. **From 3258 (done):** it
  tried 12 of them, and the ui's tests passed unchanged with `row_text` as
  step 1 defines it.
- `site/content/learn/book/testing.md` (*The Harness*) and
  `skills/shuyi-test/SKILL.md`: the readers, and that a test of what
  happened reads a view, the readers being for looks and end-to-end
  checks; the trait for a wrapper.
- Additive only: no API break. Expected size: about 220 production
  lines (readers 40, Harness 30, the trait 150: 33 documented methods of
  four or five lines), about 80 test lines removed.

- **Item readers** on `GlyphBuffer`, and the same on the `Harness` for
  its current frame:
  - `items_at(x: i32, y: i32) -> Vec<&Item>`: each item whose drawn part
    holds console pixel `(x, y)`, in drawing order. That is a sprite's or
    a painted sprite's `clip`, or an overlay's `rect`. Gizmos
    (`Item::Gizmo`) are left out: they are the debug view's.
  - `items_in(rect: PxRect) -> Vec<&Item>`: each item whose drawn part
    overlaps `rect` (`Rect::intersect`), in drawing order.
  - `sprites_of(path: &str) -> Vec<&Sprite>`: the sprites of the image
    whose `ImageId::path` is `path` (`images/coin.png`).
  - `nothing_drawn_in(rect: PxRect) -> bool`: no item overlaps `rect`,
    and every cell the rect touches (cells of `ConsoleSpec::cell_px`)
    holds `' '`.

  Additive. Expected size: about 90 production lines and 120 test lines
  more. This brings the ticket to about 310 production lines.

**Out (do not do):**
- Text runs, sprites and overlays: the readers read cells only.
- A check of text against the atlas in `shuyi check` (that is 2350's).
- The setters that say how a run is measured rather than play it:
  `keep_logs`, `set_clock`, `set_scopes`, `set_memory`,
  `set_heap_snapshots` and `set_present_hook`. A wrapper calls them on
  `harness()`.

## Implementation steps

1. `GlyphBuffer::row_text(&self, y: i32) -> String`: the glyph of each
   cell of row `y`, full width, untrimmed; empty for a row off the
   buffer. `text_at(&self, x, y, w: i32) -> String`: cells `x..x + w`,
   a cell off the buffer read as `' '`. `rows(&self) -> Vec<String>`.
   `shows(&self, text: &str) -> bool`: some row contains `text`.
2. `GlyphBuffer::glyphs_missing(&self, font: &FontAtlasDef) ->
   Vec<char>` (`shuyi_assets::font`): each distinct glyph a cell holds
   whose `font.glyph_rect` is `None`, in reading order.
3. `Harness::row`, `text_at`, `rows`, `shows`, `glyphs_missing`,
   delegating to the current frame's buffer.
4. `Scripts`: every `&mut self -> &mut Self` script of `Harness`, in
   `harness.rs` and `harness/pointer.rs`, but the six setters under
   **Out**. Each has a doc line linking the Harness's method; `act` takes
   `<Self::Game as GameData>::Action`. Its guard, a unit test: read the
   two files with `include_str!`, collect the `pub fn` whose signature
   ends in `-> &mut Self`, and fail for each that is neither a method of
   the trait nor in the test's list of the six, each with its reason.
5. Replace the 14 row readers, and add the test that keeps them away: it
   reads `crates/ui`'s sources and fails on a `fn row(`, `fn text(` or
   `fn glyphs(` whose first argument is a `&GlyphBuffer`. It matches whole
   names: `text_x(buf: &GlyphBuffer, ..)` in `widgets/name_entry/glyph.rs`
   is the painter's own. Update the book and the skill.

3b. Write the four item readers on `GlyphBuffer` with unit tests in
    `glyph_buffer/item_reader_tests.rs`, then the Harness delegates. The
    book's *The Harness* section and `skills/shuyi-test` step 5 get a
    line each. Text and item readers are for tests of a look (rule 9);
    a test of what happened reads the state.

## Acceptance criteria

- [ ] `GlyphBuffer::row_text`, `text_at`, `rows`, `shows` and
      `glyphs_missing` exist, with unit tests in `glyph_buffer.rs`.
- [ ] `Harness::row`, `text_at`, `rows`, `shows` and `glyphs_missing`
      exist.
- [ ] A test wrapper over `shuyi_ui::toy::game()`
      (`crates/platform/tests/it/harness.rs`) implements `Scripts` in
      three lines and compiles the chains `w.keys("…").own_method()` and
      `w.click_text("…").own_method()`.
- [ ] The scripts' test fails when a script is added to `Harness` and not
      to `Scripts` (checked once by hand, then removed).
- [ ] The row readers' test finds none in `crates/ui`, and fails on one
      put back.
- [ ] `items_at`, `items_in`, `sprites_of` and `nothing_drawn_in` exist
      on `GlyphBuffer` and `Harness`. Tests cover:
      - a sprite clipped by a panel: `items_at` inside its `dest` but
        outside its `clip` finds nothing;
      - an overlay under a sprite: both are found, overlay first;
      - an image path no sprite uses: `sprites_of` gives an empty list;
      - a rect touching one cell holding `'@'`: `nothing_drawn_in` is
        false.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: each reader on a small buffer (a row off the buffer, a span
  past its edge, a glyph missing twice listed once).
- Integration: the wrapper chain; `glyphs_missing` on a toy frame with
  a font lacking one glyph it draws.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
