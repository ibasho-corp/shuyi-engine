---
id: "2323"
title: "A text size the player picks: the game offers console sizes, and the options screen switches between them"
type: feature
milestone: "Engine: accessibility"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: done
blocked_by: ["2209", "2018", "2392"]
nick_input: none
completed: 2026-12-30
---

# 2323 — A text size the player picks

> **Unparked** (Nick, 2026-11-28, `docs/decisions.md`, *parity with the other engines is tier 2*): accessibility moves to tier 2, the work that brings Shuyi to parity with the other engines. It starts when every id in `blocked_by` is done.

## Context

Found by the 2026-10-20 comparison with Bevy 0.20 and Godot 4.6 (Bevy's
`UiScale`, Godot's content scale and theme font sizes). The Game
Accessibility Guidelines and Microsoft's Xbox Accessibility Guidelines
(XAG 101) both ask that players can make text bigger.

Shuyi draws text in a console: `cols × rows` cells of `cell_w × cell_h`
logical pixels (`ConsoleSpec`, `crates/ui/src/frame/console.rs`). The
game picks one with `GameData::console()` (game ADR-0070 §6), and the
console is scaled to fit the window (game ADR-0012). The player has no
say in the console. The window may show the logical frame at a whole or
a fractional scale (2333's `ScaleMode`). `glyph_scale` here sizes the
cells inside the logical frame and stays whole either way; under `Fit`,
glyphs are still drawn with nearest sampling into the whole-scale
picture that 2333 then smooths. 3001's check makes sure a target's
smallest text is big enough; that is the developer's floor, not the
player's choice.

Bigger text in the same window means bigger cells, so fewer of them.
Screens that lay out by the buffer's size keep working; screens that
assume 80 columns don't, and 4643's check finds them.

Sound captions (2366, parked) are drawn in cells by
`sound_captions::paint`, which reads the buffer's width and height, so
they follow the text size with no work here.

There is a third renderer, `shuyi_ui::frame::onebit`, for one-bit screens.
It takes a cell's size from the buffer's spec but a glyph's from the
font, so bigger cells alone would only spread the same small glyphs
apart. Its frame is always 400 × 240 pixels, where 8 × 16 cells at scale
2 leave 25 × 7 of them: too few for a screen of text. So a one-bit
screen keeps the game's first size.

Amended 2026-12-22 (audit): said what a one-bit screen does, which the
ticket left out: it offers no sizes.

## Nick input

None.

## Open questions

- Q1 [fact] Are 2110, 2351, 2353 and 3001 done? | default: only 3001 | settled by doc: tickets/open and tickets/done on 2026-12-28 (3001 is done, the other three are open: the *if not* branch of each clause holds)
- Q2 [technical] Where does the glyph scale live, as `ConsoleSpec` is exhaustive and games build it by literal? | default: on `GlyphBuffer`, readable from `Ctx` too, with `ConsoleSpec` unchanged | settled by agent: *Progress*, *Design*
- Q3 [technical] Which is "the toy game", `crates/ui/src/toy.rs` or `examples/hello-grid`? | default: hello-grid offers the two sizes a player sees (row, snapshots, capture), and the toy gets a knob for unit tests | settled by agent: `crates/ui/src/toy.rs` (*Progress*, *The toy*); this ticket's Scope says "the toy's `en.ron`" for it
- Q4 [technical] (needs Q3) How do hello-grid's screens fit scale 2, where its 48x24 console leaves 24x12 cells? | default: lay them out from the buffer (wrapped or shorter help, a narrower text box), held by the check | settled by agent: they don't have to, hello-grid keeps one size (*Progress*, *The toy*)
- Q5 [technical] What does "3001's text check runs at every offered size" need? | default: every size is a whole multiple of the first, so a doc line (`text_px` is the smallest size offered) and a small test in `crates/cli/src/contract/target/tests.rs`, recorded as a deviation | settled by agent: the default
- Q6 [technical] Does the options screen leave the row out when the game offers one size? | default: yes, as on a one-bit screen | settled by agent: the default

## Scope

**In:**
- **`GameData::text_sizes(&self) -> Vec<TextSize>`**, defaulted to one
  size, `self.console()`, so nothing changes for a game that doesn't
  offer more (the game's PR that moves the pin needs no change).
  `TextSize { label: text key, glyph_scale: u8 }`: the font is drawn
  at a whole-number scale (1, 2 or 3), cells grow by that scale, and
  `cols` and `rows` shrink to what fits the same logical frame. Sprites
  and rectangles, placed in pixels, don't move.
- **The setting:** `Settings::text_size: u8`, an index into the game's
  list, saved with the engine's settings (old saves read as 0).
  **Either order with 2110:** if it is done, each versioned settings
  form that gains the field (2110 versions 2511's `()` form and the grid
  template's) raises its `VERSION`, reads the old version by
  `Self::deserialize` in `Migrate::upgrade`, and adds a `v<N>_*.ron`
  fixture beside the old ones, which must still read (its saves test
  fails otherwise); if not, 2110's version 1 has it. A row
  `OptionRow::text_size()` for the options screen: a choice row over
  the game's list, written by hand on `RowValue::choice`. **From 2314
  (done):** `OptionRow::choice` doesn't fit it: it takes a `&'static`
  slice of values, and these are an index into a list the game gives at
  run time. **Either order
  with 2351:** if it is done, the row's own text keys get their English
  in the engine's `crates/ui/lang/en/ui.ron`; if not, in the toy's
  `en.ron`, and 2351 moves them. The labels of the sizes the game
  offers (`TextSize::label`) stay the game's.
- **Switching:** when the setting changes, `Game::frame` makes a new
  `GlyphBuffer` with the new spec on the next frame. Screens draw from
  their state each frame, so they redraw at the new size.
- **The renderers:** `shuyi-app`'s `render.rs` and the raster
  (`shuyi_ui::frame::raster`, 2332) draw a glyph at `glyph_scale` with
  nearest-neighbour sampling, with the same pixels: a capture at the
  second size, on 2392's render card or in a hello-grid plan, compared
  by 2018's `render` CI job.
- **One-bit screens** (`ctx.platform.screen`, `ScreenColor`): the game
  runs at its first size whatever the saved setting says, and the options
  screen leaves the row out, as it leaves Fullscreen out where there is
  no window (`OptionsScreen::rows`). The one-bit renderer doesn't change.
  A game there makes its text bigger with its own `console()`.
- **Text runs (from 2334, done):** a run keeps its position, and its
  glyphs, advances, line height, and outline and shadow offsets grow by
  `glyph_scale`, so text placed in pixels grows with the cells. The
  check covers runs too (`TextRun::cut`).
- **Text that doesn't fit:** a watched buffer notes the text printed past
  an edge or cut through it (`GlyphBuffer::watch_lost_text`,
  `lost_text`), which the check reads. The check itself, a Harness helper
  that draws each screen at every offered size, is 4643's.
- 3001's text check holds at every offered size.
- **The toy game** offers two sizes to the tests that ask for them.
- **The guide**, `docs/accessibility.md` (created here, or by 2322 if it
  is done first): lay screens out from `buf.width()` and
  `buf.height()`, never from a constant.

**Out (do not do):**
- sizes that are not whole numbers (pixel fonts blur);
- per-element sizes, such as only the dialogue bigger;
- changing the game's own screens (the game's tickets, after the check
  shows which ones);
- text sizes on one-bit screens (a follow-up if a game asks: the glyphs
  of `frame/onebit.rs` and `onebit/reference.rs` then grow with the
  cells);
- a second cell font in the atlas (a follow-up if a game asks). A
  sharper big font for text off the grid is a proportional font drawn
  as a text run (2224, 2334);
- a console that grows by whole cells when the window's shape changes
  (an aspect policy like Godot's `expand`, found by the 2026-10-20
  comparison): 2376 (parked), after this ticket and 2333, reusing
  this ticket's new buffer for a new console size and 2333's `place`.

**Estimated size:** about 1,900 lines (code 900, tests 750, docs 250).

**Split:** taken: the check is 4643. `glyph_buffer/lost.rs` and the toy's second size, finished and tested, stay.

## Implementation steps

1. Read `ConsoleSpec`, `GlyphBuffer::new`, `GameData`, `Settings` and the
   options rows, 2209's check, 2392's render card and 2018's plans. Check
   which of 2110, 2351, 2353 and 3001 are done.
2. Add `TextSize`, the default, the setting and its saved form.
3. Rebuild the buffer on a change; scale glyphs in `shuyi-app` and the
   raster, and text runs (2334). Add the capture at the second
   size.
4. ~~The harness check~~ (4643).
5. Write the guide section.
6. Run the gates.

## Acceptance criteria

- [x] A game that doesn't override `text_sizes` draws the same frames as
      before (the existing snapshots don't change).
- [x] Snapshots of the toy's options screen at both sizes are committed
      and reviewed.
- [ ] ~~The toy game at its second size draws every screen with no text
      cut, by the check.~~ (not done: moved to 4643)
- [ ] ~~A screen that draws at column 79 at every size fails the check,
      naming the screen and the size.~~ (not done: moved to 4643)
- [x] Old saved settings load with size 0.
- [x] With a one-bit screen in the platform's facts and size 1 saved, the
      frame has the first size's console and the options screen has no
      text size row.
- [x] `shuyi-app` and the raster give the same pixels for a scaled
      glyph (2018's `render` job passes with a capture at the second
      size).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: cols and rows for each scale; the setting's saved form; a text
  run's advances and line height at each scale (2334's runs).
- Property: for any scale, every cell lies inside the logical frame.
- Snapshot / integration: the toy's options screen at both sizes; the
  capture at the second size in
  2018's `render` job.

## Completion notes

- **What shipped.** `GameData::text_sizes` and `TextSize`
  (`crates/ui/src/frame/console/text_size.rs`), `Settings::text_size`,
  `OptionRow::text_size()` with the key `options.row.text_size`, and
  `Game::sync_text_size`, which makes the frame's buffer again when the
  size changes. `Ctx::text_sizes`, `Ctx::glyph_scale` and
  `GlyphBuffer::glyph_scale` say what is in force. Bold strikes, key caps
  and text runs grow with the cells.
- An index past the list is the first size. The row shows only where there
  are two sizes or more, and never on a one-bit screen.
- **Looked at:** the toy's options screen at both sizes, as the committed
  text snapshots. At 40 columns its volume bars lose their number and
  `Right-handed` is cut: the options screen's values start in a fixed
  column. 4643's check finds it and its scope fixes it.
- **Moved out:** the check that every screen fits each size, to 4643 (the
  size). `GlyphBuffer::watch_lost_text`, `lost_text`, `cut_text` and
  `cut_styled` are ready for it. Two changes from this ticket's words are
  in its scope: `check_text_sizes` takes a start function and 2353's
  stops, not one Harness, and it leaves out `lines_at_longest`, which
  needs a box width the screens keep private.
- **Deviations:** hello-grid keeps one size; the toy offers two only when
  asked (`Toy::with_two_text_sizes`), so no earlier snapshot changes for
  this. 3001's check needed no code: each size is a whole multiple of the
  first, held by `a_bigger_text_size_has_no_problem_the_first_has_not`.
  The guide says `buf.width()` and `buf.height()`, as `GlyphBuffer` has no
  `cols()`.
- A short-path game (`BasicGame`) offers one size until 4644.
- **For whoever lands second:** 2314 (#1189) and 4162 (#1213) also edit
  the options rows or `settings/saved/tests.rs`. The second takes in the
  `text_size` field of the saved text, after `show_frame_rate`, and the
  Text size row, which `OptionsScreen::rows` drops for one size.
- **The render card** at scale 2 (`card::build_large`) matches the raster in a
  real window on Windows, 4 of 4 captures, run on this branch.
- Guides: none, this adds no direction, module or move.
- Game: nothing to adopt, the default is the console's own size, and a
  search of the game for `text_size` finds nothing.
- Coordinated: 3345 (one paragraph of the book's saves page too, at its
  word cap: the second to land merges, and cuts as many words as it adds)
- Coordinated: 4185 (`crates/app/src/render.rs`: the bold strikes stay
  `buf.glyph_scale()` pixels apart)
- Coordinated: 2110 (its settings part is its ticket 4344, which puts
  `Settings::text_size` in version 1, so its file is left alone here)
- Coordinated: told 2874, 3447, 3811, 3848, 3852, 4163, 4166, 4167, 4173
  and 4603; each overlap is additive, and the second to land merges
- **After merging `main`:** `TextLabel` is a widget there (1194), so it
  measures at `Ctx::glyph_scale` as it paints. The profiles and level
  select screens have a snapshot at the large size; the profiles' help
  line is cut there (4643). `shuyi-app`'s `run` passed clippy's 100 lines
  on `main` itself, so two of its log lines moved to `log_opened`.

Size: 1,552 counted lines, finished and tested under 1,500 until `main` made `TextLabel` a widget that measures; its scale and the tests that hold it belong to this size, and the ticket's one split (4643) is taken.

Follow-ups: 4643, 4644

Behaviour: shuyi-ui: the settings' saved text has `text_size` after `show_frame_rate`. A record written before reads 0.
