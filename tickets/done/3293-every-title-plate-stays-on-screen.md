---
id: "3293"
title: "Every engine box drawn with a title plate keeps the plate on the screen, guarded in this repository for each panel kind"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2027-01-02
---

# 3293 — Every engine box drawn with a title plate keeps the plate on the screen

## Context

Found by the retro of PRs #720–#830 (2026-12-04).

- **The last fix of this class:** 3813 (#828, done 2026-12-04) kept
  Options' title plate on the screen. The bug became possible inside the
  window: #737 (3280, 2026-11-30) let the engine's panels take the
  game's look by kind (`ctx.panel_look(PanelKind::Options, look)`), and
  with it a `TitlePlate` (`frame::draw`). The game's guard found it
  (game#1460,
  [`tickets/done/1460-window-frames-stay-on-screen-and-dont-overlap-their-neighbours.md`](https://github.com/ibasho-corp/visions-of-shuyi/blob/main/tickets/done/1460-window-frames-stay-on-screen-and-dont-overlap-their-neighbours.md)),
  not this repository's tests.
- **Why its fix doesn't hold for the class:** 3813 fixed one instance.
  Its `Guard:` line covers Options and leaves "the class's other members
  (key bindings, profiles, layout picker)" to the game's `frames::guard`.
  So this repository's CI checks one panel kind, against one game's
  plate. Its test plates Options alone: each hook gives a plate only
  `(kind == PanelKind::Options)` (`crates/ui/src/screens/options/glyph.rs:860`,
  `:867`, `:874`).
- **Where a plate is still cut today.** `GlyphBuffer::title_plate`
  (`crates/ui/src/frame/draw.rs:440`) puts the plate's top `text_top`
  picture pixels, at its zoom, above the title's row, and
  `GlyphBuffer::panel` draws one behind every title
  (`frame/draw.rs:351`). A plate is never pulled down (its rim would
  cross the title, as 3813 says). So:
  - **Key bindings** puts its titled panel on row 1
    (`screens/key_bindings/glyph.rs:49`, `PANEL: Rect::new(2, 1, 96, 29)`,
    and `:111`). A plate that reaches more than one row above its title
    (more than 16 console pixels on the PC console, as 3813's own
    `plated_three`, 24 pixels, does) is cut there.
  - **Profiles** (row 5, `screens/profiles/glyph.rs:33`) and the
    **layout picker** (from row 3, `screens/layout_picker/glyph.rs:26`)
    fit a plate of up to 5 and 3 rows. No test says so.
  - **The text box** draws its speaker's plate at its frame's top row
    (`dialogue/text_box/glyph.rs:163-165`), and the **name entry** a
    titled box (`widgets/name_entry/glyph.rs:45`), both at a rectangle
    the caller gives. A game that places either on row 0 has its plate
    cut, and the engine gives it no way to know how many rows to leave.
    The game works this out itself (its `crates/ui/src/frames.rs`,
    `place`: "a window keeps off the screen's top row (its title plate
    reaches above it)").
  - The menu and the question draw no title (`buf.panel(.., None)`,
    `widgets/menu/glyph.rs:145`, `widgets/ask/glyph.rs:104`), so they
    have no plate.
- **The game:** pinned at `81ff016f`. It gives every panel kind a frame
  and the same plate (`gh search code --repo ibasho-corp/visions-of-shuyi
  'TitlePlate'` finds `crates/ui/src/frames.rs`, `framed_with`). Its plate
  reaches less than a row, and its guard passes. A game with a taller
  plate isn't covered.

## Nick input

None.

## Scope

**In:**
- **One rule for the plate's reach.** Move 3813's computation (the
  private `top_min` in `screens/options/glyph.rs:106`: `text_top` × the
  slice's zoom, divided by the cell's height and rounded up) to one
  public place: `TitlePlate::rows_above(&self, spec: ConsoleSpec) -> u16`
  (or `PanelLook::rows_above`, which gives 0 without a plate). Options
  uses it in place of its own copy.
- **The engine's screens place their titled panels by it**: Options (as
  today), key bindings, profiles and the layout picker. A screen whose
  panel would put the plate above row 0 moves the panel down by the
  missing rows. Without a plate, or with one that fits, nothing moves, so
  the glyph look's snapshots and the game's stay as they are. If a screen
  can't move down (a console too short), the panel's text wins and the
  plate is cut, as 3813 decided for Options.
- **The boxes a caller places** (the text box, the name entry's typing
  box and grid): their docs say a box with a plate goes no higher than
  `rows_above` rows, and name the function. They draw where they are told.
- **The guard, over the class:** one test in `crates/ui` walks every
  `PanelKind`. A `match` with no `_` arm, inside the crate, makes a new
  kind fail to compile until the test handles it. For each kind:
  - a screen the engine places is painted in a look whose plate reaches
    one row, two rows and past its panel's resting row, with the most
    rows it takes (so it rises as high as it goes), on the PC console;
  - a box a caller places is painted at `rows_above` rows from the top;
  - a box with no title (menu, question) is asserted to draw no plate.

  In each case the plate's whole extent, computed from the title's row,
  `text_top`, the zoom and the plate's picture height (as `title_plate`
  lays it out), lies inside the buffer, and each of the plate's nine
  slices is drawn uncut (`clip == dest`). Checking only the sprites drawn
  isn't enough: a slice wholly off the screen leaves no sprite to fail
  (3813's lesson).
- ADR-0039: `rows_above` is a method, so it adds no type.
- **Either order with 4108:** if 4108 is done, use its layout
  property's generator for the screens' plates and add your cases to its
  `REGRESSIONS` table; if not, nothing to do (4108 generates the plates
  with this ticket's rule when it lands).
- **Either order with 4109:** if 4109 is done, generate a title plate
  over its Options rows property; if not, nothing to do (4109 adds the
  plate when it lands).
- **Either order with 4111:** if 4111 is done, its plate oracle takes
  this ticket's rule as its premise: keep it green; if not, nothing to do
  (4111 states this ticket's rule as its premise).

**Out (do not do):**
- Pulling a plate in at the screen's edge: its rim would cross the title
  (3813).
- A frame (`PanelFrame`) at the edge: `panel_border` already pulls it in.
- The game's side: game#1460's guard stays as it is. Its pin move needs
  no change unless it wants `rows_above` in place of its own reckoning.

**Estimated size:** about 450 lines (code 120, tests 280, docs 50).

## Implementation steps

1. Add `rows_above` (`crates/ui/src/frame/draw.rs`, beside
   `title_plate`) with a doc example. Make Options' `top_min` call it.
2. Key bindings (`screens/key_bindings/glyph.rs`, `Layout::new`),
   profiles and the layout picker: take the panel look before placing,
   and keep the title's row at or below `rows_above`.
3. The text box's and the name entry's docs name the rule.
4. The guard test (`crates/ui/src/frame/draw/tests.rs`, or a
   `tests/it/plates.rs`), with hooks that plate every kind, not Options
   alone.
5. The book's *Frame and skins* (`site/content/learn/book/frame-and-skins.md`,
   where 3813 wrote where a plated options panel stops) says the rule
   holds for every engine box, and names `rows_above` for a box a game
   places.

## Acceptance criteria

- [x] **Guard:** a test over every `PanelKind` (exhaustive `match`)
      fails when any engine box draws a title plate that the screen cuts.
      It is checked to fail when key bindings' panel stays on row 1 with
      a plate that reaches two rows.
- [x] Options places as it does today, with and without a plate:
      3813's test passes unchanged.
- [x] Without a plate, no checked-in snapshot changes.
- [x] `rows_above` has a doc example, and the text box's and the name
      entry's docs name it.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `rows_above` at reaches of 0, 1, 16, 17 and 56 console pixels,
  and at zooms of 1 and 8.
- Unit: the guard above, for every kind.
- Snapshot: none changed without a plate.

## Completion notes

- `TitlePlate::rows_above(spec)` is the one rule; `clear_of_plate`
  (`screens.rs`) places by it: Options (as before), key bindings (the panel
  moves down, its bottom stays, while one action still fits), profiles (its
  panel, its actions' box and the name boxes it opens), and the layout
  picker (its panels start lower, scrolling as before).
- The caller-placed boxes' docs name the rule: the text box (with its
  growth by replies), the name entry's two, and, beside the ticket's
  list, `MenuFrame::with_title` and `PanelPen::open`.
- The guard is `screens/plate_tests.rs`: every `PanelKind` through an
  exhaustive `match`, at reaches of 1, 2, 7 and 14 rows. Checked to fail
  with key bindings left on row 1 ("2 rows: a slice cut").

Deviations:

- The menu does draw a title when its caller gives one
  (`MenuFrame::with_title`), and `PanelPen` titles a game's panel; the
  guard holds both at `rows_above`, and the untitled menu draws no plate.
- The profiles screen places the name boxes itself, so they moved into
  the rule too. A box moved down stops over the help line.
- A box moved down by a plate may cover the title of the panel under it
  (the guard's 14-row case); the plate is drawn whole.
- 4108, 4109 and 4111 were open: their clauses on this ticket now say what
  holds.

Book: the *Frame and skins* chapter says the rule.
Skills: none, no schema, template, format or problem code changed.
Behaviour: shuyi-ui: with a title plate that reaches past a panel's resting row, the key bindings, profiles and layout picker screens, and the boxes the profiles screen opens, sit lower
No break: `TitlePlate::rows_above` is an addition.
Game: nothing to adopt, its plate reaches less than a row, so nothing moves.

Follow-ups: none
Guard: `no_engine_box_has_its_title_plate_cut_by_the_screen` walks every `PanelKind`
Coordinated: no peers told (the conductor's instruction)
