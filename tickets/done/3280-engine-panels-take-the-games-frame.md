---
id: "3280"
title: "Engine panels and the text box take the game's frame by kind, and a frame drawn at 1.5x"
type: feature
milestone: After MVP
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-11-30
---

# 3280 — Engine panels and the text box take the game's frame by kind, and a frame drawn at 1.5x

## Context

1. **The game ticket:** game#1433
   (<https://github.com/Zafnok/visions-of-shuyi/blob/main/tickets/open/1433-the-engines-screens-the-dialogue-box-and-portraits-in-frames.md>),
   split from game#1381 on 2026-11-29. game#1381 frames every window the
   game paints itself; game#1433 frames the ones the engine paints, and
   waits on this ticket.
2. **The job in one sentence:** a game draws the options screen, the key
   bindings, the profiles screen, the layout picker, the dialogue text box
   (with its speaker's name on a plate) and the question box in picture
   frames of its own, a different picture for some of them, and draws one
   picture frame at one and a half times its pixels.
3. **No friction review:** a missing feature. It is the part of 2338
   that 3249 left ("every engine panel and text box asking for it"),
   carved out because the game needs it now, plus a zoom 2338 doesn't
   plan.
4. **The generic shape:**
   - Every engine skin that draws a box builds a `PanelLook` and draws
     it with `GlyphBuffer::panel` (its frame and title plate come with
     it, 3249). The options screen (`screens/options/glyph.rs`, `paint`),
     the key bindings (`screens/key_bindings/glyph.rs`, `paint` and the
     box at line 523), the layout picker (`screens/layout_picker/glyph.rs`,
     `paint_panel`) and the menu widget's `paint` build their look
     themselves; the text box (`dialogue/text_box/glyph.rs`,
     `paint_frame`), the question widget (`widgets/ask/glyph.rs`,
     `paint`), the name boxes (`widgets/name_entry/glyph.rs`, `paint_box`)
     and the profiles screen (`screens/profiles/glyph.rs`, `paint` and
     `paint_actions`) call `draw_box` (checked at engine `4a7b556`, the
     game's pin). None can take a caller's frame, so a game's picture
     look stops at the engine's screens.
   - A game decides each box's look: a hook on `GameData` that takes
     which engine box it is (a kind) and the look the skin built, and
     gives back the look to draw. The default gives it back unchanged, so
     every game that sets nothing draws exactly as today.
   - `NineSlice::zoom` is whole console pixels per picture pixel
     (`scale()`, `u32`). A frame drawn at 1.5x has corners 1.5 times
     their picture's size at a window scale of 2: a 34-pixel border is
     51 console pixels there (102 screen pixels); the size at other
     scales is in Scope (3 screen pixels per picture pixel).
5. **An example from a game that isn't tactics:** a farming game's
   options and its shopkeeper's text box in wooden frames, the text box's
   speaker on a brass plate, and the character portraits beside it in a
   larger ornate frame drawn at 1.5x so its carving reads at the size of
   the font.

## Nick input

None.

## Scope

**In:**
- **A panel kind:** `shuyi_ui::frame::draw::PanelKind`, `#[non_exhaustive]`
  (ADR-0039): `Options`, `KeyBindings`, `LayoutPicker`, `Profiles`,
  `TextBox`, `Question`, `NameEntry`, `Menu`. Its doc names the skin that
  draws each.
- **The hook:** `GameData::panel_look(ctx, kind: PanelKind, look:
  PanelLook) -> PanelLook` (or the shape the engine's `GameData` hooks
  use), default `look`; `Ctx::panel_look(kind, look)` calls it.
- **Every engine box asks:** the skins in Context item 4 pass their look
  through the hook before drawing. The ones that call `draw_box` today
  draw through `GlyphBuffer::panel` instead, with the same lines and
  colours when the hook changes nothing (their snapshots unchanged). The
  text box puts its speaker's name in the panel's title, so a game's
  `TitlePlate` sits behind it. The menu widget's `paint` passes
  `Menu`; `paint_with` keeps a caller's look as it is.
- **A frame at 1.5x, on whole screen pixels.** One rule decides the
  size: every picture pixel of the frame is drawn as the same whole
  number of screen pixels `n`, the nearest to 1.5 times the window
  scale, a tie rounding down, and never less than 1: `n` is 1 at scale
  1 (the font's pixel), 3 at scale 2, 4 at scale 3 (4.5 rounds down), 6
  at scale 4. The frame is `n / scale` times its picture: exactly 1.5 at
  even scales (2, 4, …), 1 at scale 1 and 4/3 at scale 3. So a border of `b`
  picture pixels is `b × n` screen pixels at every scale (a 34-pixel
  border: 34 at scale 1, 102 at scale 2, 136 at scale 3), and no column
  of the picture is wider than another.
- **Where that is decided:** console pixels can't hold `b × n / scale`
  at every scale (34 × 4 / 3 isn't whole), so the corners' and edges'
  sizes are worked out in screen pixels where the scale is known: the
  backend (`shuyi-app`'s `draw_sprite` or a frame pass before it), and
  `frame-png` and the one-bit renderer the same way. A zoom in
  `NineSlice` says "1.5x" (a half-step zoom, a ratio, or the shape the
  review picks; additive under ADR-0039); `nine_slice_sprites` still
  lays the parts in console pixels for the frame's place, with the
  rule above in its doc for how big a part is drawn.
- **No remainder:** only the corners and the edges' thickness are whole
  picture pixels times `n`. The edges' length and the middle fill what
  the corners leave, stretched or tiled as `EdgeFill` and `CenterFill`
  say, a cut last tile clipped as today, so the frame always meets the
  panel's outer edge (its outset) exactly.
- **A panel narrower (or shorter) than its two corners:** the corners
  are cut on their inner side as `nine_slice_sprites` cuts them today
  (`kept`: the low corner keeps `min(its size, max(len − high, (len +
  1) / 2))`, the high one the rest), at their `n`-pixel size, with no
  edge or middle between them. Each corner stays anchored at its own
  outer corner, so the frame still meets the outer edge exactly; a
  corner never overlaps the other or reaches past the panel.
- The toy game (`examples/` or the test `ToyCtx`) frames one engine
  panel through the hook, so the engine's tests show it.
- A short ADR note, or an addition to ADR-0163: engine boxes ask the
  game for their look by kind.

**Out (do not do):**
- 2338's tiled pictures (`tiled_sprites`), `src_rect`'s move and the
  menu's note rule: 2338 keeps them. **Either order with 2338:** if 2338
  is done first, keep its `GameData::nine_slice` and `Ctx::panel_frame`
  for the frame, and add the kind and the `GameData::panel_look` hook
  (a `PanelFrame` can't set `PanelLook::plate`, so the text box's
  speaker plate needs the look-level hook either way); if not, 2338
  builds on this ticket's hook instead of a second one.
- Any picture, frame data or the game's frame names: the game's.
- A frame for the map, the cursor or gauges.

**Estimated size:** about 700 lines (code 350, tests 300, docs 50).

**API:** additive only (a new enum, a defaulted `GameData` method, a
`NineSlice` constructor or field under `#[non_exhaustive]`). If the
review finds a break, each gets a `Breaking:` line in the completion
notes. The game's PR that moves the pin (game#1433) follows this one.

## Implementation steps

1. `PanelKind` and the `GameData`/`Ctx` hook, default identity, with
   their docs.
2. The options, key bindings and layout picker skins pass their looks
   through it.
3. The text box, the question widget, the name boxes and the profiles
   screen draw their boxes with `GlyphBuffer::panel` and a look through
   the hook; the speaker's name becomes the text box's panel title.
4. The menu widget's `paint` asks with `Menu`.
5. The 1.5x zoom on `NineSlice` and in `nine_slice_sprites`; the
   backend's whole-screen-pixel rule for a sprite drawn at 1.5 times its
   picture.
6. The toy's framed panel, the ADR note, the book's page on frames.

## Acceptance criteria

- [x] With no hook set, every engine screen's and widget's snapshot is
      unchanged.
- [x] A test game's hook frames the options screen, the key bindings, the
      layout picker, the profiles screen, the text box (its speaker on the
      title plate), the question widget and the name boxes, each told
      apart by its kind (a test per kind reads the buffer's sprites).
- [x] A 1.5x frame's 34-pixel border is 34 screen pixels at scale 1,
      102 at scale 2 (51 console pixels) and 136 at scale 3; every
      picture pixel is drawn the same whole width at each scale (a
      backend test at scales 1, 2, 3 and 4).
- [x] A 1.5x frame meets its panel's outer edge exactly at every scale:
      the edges and the middle take what the corners leave, and on a
      panel narrower than its corners the corners are cut on their
      inner side with nothing between them (a test, one cell wide too).
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the hook's default; each kind reaching the hook; `n` for
  scales 1 to 4; the 1.5x corners and edges.
- Snapshot / integration: every engine screen's and widget's snapshot
  unchanged with no hook; the framed toy panel; the backend's
  screen-pixel widths at scales 1, 2 and 3.

## Completion notes

What was done:

- `PanelKind` (`shuyi_ui::frame::draw`, non-exhaustive, eight kinds)
  and `GameData::panel_look(kind, look)`, default `look`, asked through
  `Ctx::panel_look`. Every engine box asks before it draws: the options,
  key bindings (its panel and its choices box), layout picker and
  profiles screens (its panel and its actions box), the text box, the
  question widget, the name boxes and the menu's `paint`. The boxes that
  called `draw_box` draw through `GlyphBuffer::panel` with the same lines
  and colours: no snapshot changed.
- What each box shows (its rows, text, replies, headings, marks) prints
  on the background of the look the game gave it, so a hook that
  changes `bg` leaves no patches of the engine's panel colour; the
  focus bar keeps its own.
- The text box draws its box as a panel and prints the speaker's name
  where it always was (three cells in), with the look's `TitlePlate`
  behind it (`GlyphBuffer::title_plate`).
- The question and name entry widgets only took a palette:
  `ask::glyph::paint_in`, `name_entry::glyph::paint_typing_in` and
  `paint_grid_in` take the `Ctx` and ask; the palette versions keep the
  engine's look (`ask::glyph::look` and `name_entry::glyph::look` say
  which). The engine's screens call the `_in` ones.
- The 1.5x frame: `NineSlice::half_step` (`with_half_step`), and
  `half_step_zoom(zoom, scale)` for the size rule (1, 3, 4, 6 screen
  pixels a picture pixel at scales 1 to 4). `nine_slice_sprites` makes
  one sprite a part for such a slice, each with its `SliceBand`
  (`Sprite::band`); `Sprite::on_screen(scale)` lays a part out in
  screen pixels by the slice's own rule, the corners cut on their inner
  side by `kept` as before. `shuyi-app`, `frame-png`'s raster and the
  one-bit renderer and its reference draw a banded sprite through it.
  `blit` moves a band with its sprite; the snapshot text shows a band.
- The toy: `Toy::with_panel_look`, `toy::framed_by_kind` (every kind in
  its own tile of the card, the text box's speaker plated too),
  `toy::framed()`, `toy::framed_tiles` and `toy::kind_tile`; a test per
  kind reads the sprites, and the framed menu has a snapshot.
- ADR-0176 (extends ADR-0163, amends its section 5); the book's
  *The frame and skins* chapter; ticket 2338's either-order clause now
  says what 3280 did.

Deviations:

- The ticket gave the hook as `(ctx, kind, look)` "or the shape the
  engine's hooks use": it is `GameData::panel_look(&self, kind, look)`,
  as the other `GameData` hooks are.
- The text box's speaker is not passed as the panel's `title`: the panel
  sets a title two cells in, and the text box has always set it three
  in, so it prints the name itself and puts the plate behind it as a
  panel would. Its snapshots stay unchanged.
- Ticket 2224's four criteria moved to 3804 had ticked boxes, which
  the ticket lint 3554 added (#730) refuses; the two merged into `main`
  together, and every PR's `tickets` job failed on them. This PR
  unticks them, its only change to 2224.
- The palette-only widget painters got `_in` twins rather than a new
  signature, so nothing breaks.

Size: 1,546 counted lines, not split: it was 1,344 when the PR opened,
and the review's fixes (each box's text on its look's background) and
the tests for the mutants CI found took it past 1,500 on the open PR.
The hook and the 1.5x zoom could have been two PRs (steps 1 to 4 and
step 5); game#1433 needs both before its one pin move, and a split now
would reopen a reviewed PR for 29 lines.

Breaking: none. `Sprite::band` and `NineSlice::half_step` are new fields
of `#[non_exhaustive]` structs, `GameData::panel_look` has a default,
and the rest is new items.

Behaviour: shuyi-ui: the profiles screen's and the name boxes' titles
are cut to their box (`GlyphBuffer::panel`'s rule, the border keeping a
line and its corner each side); before, a title too long for its box
ran over the border. A title that fits draws as before.

Searched the
game (`gh search code --repo Zafnok/visions-of-shuyi`) for `panel_look`
(no hit), `paint_typing`, `paint_grid` and `ask::glyph::paint`: its own
screens call the palette painters, which keep the engine's look.

Book: the chapter *The frame and skins* says how a game frames the
engine's boxes by kind and draws a frame at 1.5x.

Skills: none, no schema, template, format or problem code changed.

Game: game#1433 moves the pin and frames the engine's screens.

Follow-ups: none
