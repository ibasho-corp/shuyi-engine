---
id: "2323"
title: "A text size the player picks: the game offers console sizes, the options screen switches between them, and a check that every screen fits each"
type: feature
milestone: "Engine: accessibility"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: in-progress
blocked_by: ["2209", "2018", "2392"]
nick_input: none
completed:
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
assume 80 columns don't, and the check here finds them.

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
  the game's list, written by hand like `text_speed`. 2314's enum option
  rows don't fit it: its values are an index into a list the game gives
  at run time, not an enum's `ALL`. **Either order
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
- **The check:** a harness helper, `harness::check_text_sizes(&mut
  Harness, screens)`, draws each named screen at every offered size and
  reports text cut off or drawn past the buffer, with 2209's
  fits-its-box check (`shuyi_assets::dialogue::lines_at_longest`),
  naming the screen, the size and the text key.
  **Either order with 2353:** if 2353 is done, build `check_text_sizes`
  on its walk (`shuyi_platform::harness::walk`: its `Stop` list and its
  cut finding) and run it at every offered size. If not, write the
  check so 2353 can reuse it, and 2353 moves it onto its walk.
  3001's text check runs at every offered size too.
- **The toy game** offers two sizes, and its tests run the check.
- **The guide**, `docs/accessibility.md` (created here, or by 2322 if it
  is done first): lay screens out from `buf.cols()` and `buf.rows()`,
  never from a constant.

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

**Split:** past 1,000 lines, split off the check (step 4, with `glyph_buffer/lost.rs` and the toy's second size) into a new ticket; the setting, the switch and the renderers stay.

## Implementation steps

1. Read `ConsoleSpec`, `GlyphBuffer::new`, `GameData`, `Settings` and the
   options rows, 2209's check, 2392's render card and 2018's plans. Check
   which of 2110, 2351, 2353 and 3001 are done.
2. Add `TextSize`, the default, the setting and its saved form.
3. Rebuild the buffer on a change; scale glyphs in `shuyi-app` and the
   raster, and text runs (2334). Add the capture at the second
   size.
4. Write the harness check (on 2353's walk if it is done) and run it on
   the toy game.
5. Write the guide section.
6. Run the gates.

## Acceptance criteria

- [ ] A game that doesn't override `text_sizes` draws the same frames as
      before (the existing snapshots don't change).
- [ ] The toy game at its second size draws every screen with no text
      cut, by the check; snapshots at both sizes are committed and
      reviewed with `frame-png`.
- [ ] A screen that draws at column 79 at every size fails the check,
      naming the screen and the size.
- [ ] Old saved settings load with size 0.
- [ ] With a one-bit screen in the platform's facts and size 1 saved, the
      frame has the first size's console and the options screen has no
      text size row.
- [ ] `shuyi-app` and the raster give the same pixels for a scaled
      glyph (2018's `render` job passes with a capture at the second
      size).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: cols and rows for each scale; the setting's saved form; a text
  run's advances and line height at each scale (2334's runs).
- Property: for any scale, every cell lies inside the logical frame.
- Snapshot / integration: the toy game's screens at both sizes; the
  check failing on a bad screen; the capture at the second size in
  2018's `render` job.

## Progress

- `origin/main` (with 4161 and 3230) and 4630's branch are merged in. The
  PR opens as a draft, `Waits on: #1182 (builds-on)` in its body.
- Step 1 (reading) is done, and Q3 to Q6 are settled.
- Step 2 is begun, its first two parts written with their tests, which
  pass, as do all of `cargo test -p shuyi-ui --lib` and the ticket lint.
  No other crate's tests and no gate have run.
  - **Clippy fails, fix first:** `large_enum_variant` on
    `shuyi_platform::headless::Presented`. `GlyphBuffer`'s two new fields
    (`glyph_scale`, `lost`) make its `Game` variant 247 bytes against 32,
    past the lint's difference of 200, and there was next to no room
    before. The buffer must not grow: put both behind a pointer it already
    has (`whole` or `runs`), keeping `lost` out of `PartialEq`, a watched
    buffer's notes across `clear`, and no allocation at scale 1 unwatched.
    Don't allow the lint. `cargo clippy -p shuyi-platform` shows it;
    `shuyi-ui` itself has no warning.
  - `frame/console/text_size.rs`: `TextSize::new(label, glyph_scale)`, and
    `TextSize::on(first) -> (ConsoleSpec, u8)`, the one place that works
    out the scaled console. It lowers a scale at which no cell fits.
  - `GlyphBuffer::with_glyph_scale` and `glyph_scale()`. **Nothing reads
    the scale yet**, though its doc comment says what it scales.
  - `glyph_buffer/lost.rs`: `watch_lost_text`, `lost_text() ->
    &[LostText]`, `cut_text` and `cut_styled`, for the check.
    `print_with` and `print_styled` note text past an edge. **No caller
    of `draw::cut` or `StyledText::cut` uses `cut_text` or `cut_styled`
    yet**: `draw.rs` (`panel`, `print_centered`, `print_cut`),
    `screens.rs` (two), `key_bindings/glyph.rs`,
    `dialogue/preview/glyph.rs`.
- **Next:** the rest of step 2: `GameData::text_sizes`,
  `Settings::text_size` (the field, `Default`, `Record`, `write`, `read`
  in `settings/saved.rs`), `OptionRow::text_size()`, `Ctx::glyph_scale()`.
  Then step 3 (`Game`, the renderers, caps, runs), 4, 5 and 6.
- Not run yet: `cargo xtask adrs-for` on the files edited, and
  `cargo xtask api` (`TextSize::new` and `LostText` are public). Not read
  yet: 2314's `RowValue` on `origin/t2314-option-rows-for-an-enum-setting`,
  for the note on what the second to land changes.

**The toy** (Q3, Q4; not yet tried in code): the toy's console is 40x20,
so scale 2 would leave 20x10, and hello-grid's 48x24 leaves 24x12: both
too small for the engine's options and key bindings screens. A knob of
the toy gives it an 80x40 console with sizes 1 and 2, whose second size
is the 40x20 its screens are laid out for. Without the knob it offers one
size, so no snapshot changes; hello-grid isn't touched.

**The check:** `check_text_sizes(start: impl Fn() -> Harness<G>, stops:
&[Stop<G>])`, not the Scope's `&mut Harness` (a deviation, to share
2353's `Stop` and its fresh start for each walk). For each stop and size:
a fresh Harness, the size set, `reach`, a finding if another screen is on
top, then the frame's `lost_text` and its runs with `TextRun::cut`. The
key comes from matching the text with `Lang::texts`, whose messages have
placeholders. `lines_at_longest` needs a box width the screens keep
private, so a text box too wide shows as text past an edge instead: a
second deviation.

**Design** (from the reading; only the parts named above are in code):

- `GlyphBuffer` gets `glyph_scale: u8` (1 by default; 0 counts as 1), a
  builder and a getter, carried in its hand-written `Clone` and
  `clone_from`. `Ctx` gives the same scale (a getter, set by `Game` with
  `ctx.console`), as 3230's `Widget::measure` sees no buffer. `blit` expects both buffers' cells to be the same size.
- The scaled spec: `cols = base.cols * cell_w / (cell_w * scale)`, rows
  the same way, each at least 1, and the cell sides times the scale. The
  frame can be up to a cell smaller than the first size's: say so in the
  docs.
- `raster.rs` and the app's `render.rs` (`draw_layers`) already stretch a
  glyph over its whole cell with nearest sampling, so cell glyphs grow by
  themselves. What doesn't: `GlyphStyle`'s `dx` and `dy`, the bold
  strikes' 1 px offset, and key caps (`frame/key_cap.rs`,
  `glyph_buffer/caps.rs`: ink, margin, 1 px edges).
- Text runs: `text::layout` and `measure` keep their signatures and get
  scaled forms (advances, kerning, offsets, line height, glyph sizes, the
  1 px outline, the shadow); `max_width` stays in pixels. Callers to
  move: `add_text_in`, `widgets/menu/text.rs` (`width`, `line_height`)
  and `widgets/text_label.rs` (`inside`'s 1 px outline and shadow, and
  `line_height`).
- `Game` keeps the console it started with (a front end may set
  `ctx.console` first: `crates/cli/src/toy.rs`,
  `game/onebit_flash_tests.rs`) and the size it applied. At the start and
  in `redraw`, only when the setting differs, it makes the new buffer
  (spec, scale, widths, key caps), sets `ctx.console`, and drops `look`
  and `stack_frame`, which hold frames of the old size. An index past the
  list is the first size. A frame that changes nothing must still
  allocate nothing (4119).
- One-bit: always the first console at scale 1; `OptionsScreen::rows`
  drops the row beside Fullscreen.
- `Settings` has a `pub(crate)` field, so a new field breaks no game. The
  engine saves its own settings since 4161, in `settings/saved.rs`.
- The capture: one more entry in the loop of
  `crates/app/examples/render_card.rs`, which CI's `render` job already
  runs, so `ci.yml` needs no change.
- The check: 2353 plans to share `Stop { screen, reach, skip }` and the
  cut finding with it (its clause on 2323): write that shape here.

**Coordinated:** told 2874, 4166, 4167, 4173 and 4603 before the first
edit. 4603 owns `crates/ui/src/input/`; this ticket has
`examples/hello-grid`. 4166 shares no file. 2874 also edits
`docs/README.md` (one row), where this ticket adds a row for
`docs/accessibility.md`. 4167 and 4173 edit other files of `crates/app`.
3230 (one widget contract) owns `crates/ui/src/widgets/**` and also edits
`crates/ui/src/ctx.rs` and `tools/exhaustive.ron`: 2323 lands after it and
writes against its contract. Its `Widget::measure(&self, ctx: &Ctx<G>, room:
Size) -> Size` gets only the `Ctx` and answers in the frame's units (cells
for the glyph skin); `paint` gets the buffer.
4161 (the engine saves its own settings) was told that it owns
`settings.rs`, `screens/options.rs` and `toy.rs` in `crates/ui/src/`, and
`examples/hello-grid/`, and lands first: 2323 writes against its saved
form. It was asked where a new engine setting is saved after its change:
read its ticket and its PR body before step 2, as the *Design* line on the
saved forms describes the code before it.
4630 (a frame rate line) edits `crates/ui/src/game.rs` and
`examples/hello-grid/` and lands first: its line must fit the second size.

## Completion notes

*(Filled in by the session that completes the ticket.)*
