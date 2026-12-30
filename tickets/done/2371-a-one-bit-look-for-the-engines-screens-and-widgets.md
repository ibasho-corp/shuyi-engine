---
id: "2371"
title: "A one-bit look for the engine's menus, questions, pop-ups and Options, picked by the screen, and a title, a footer and a height for a menu's frame"
type: feature
milestone: After MVP
tier: 0
model: opus-5.6 / gpt-6.2-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-12-30
---

# 2371 — A one-bit look for the engine's menus, questions, pop-ups and Options

## Context

A request from the game.

1. **The game ticket:** game#1184, which deletes the game's one-bit skins
   of this engine's screens once this lands
   (`github.com/ibasho-corp/visions-of-shuyi/blob/main/tickets/open/1184-the-engines-one-bit-look-replaces-the-games-one-bit-skins-of-engine-screens.md`).
   It is not a blocker of this one.
2. **The job in one sentence:** a game that runs on a one-bit screen gets
   the engine's own Options, Key bindings, Profiles and layout picker
   screens, and its menu, question and name entry widgets, drawn for
   that screen out of the box, instead of writing a painter for each.
3. **The friction numbers:** from the game's first sweep (game
   `docs/engine/friction.md`, the row "the Playdate front end … 17×",
   game#1153), whose outcome 4 said "choosing a screen's skin by target
   … revisit with engine 3001 and 3010"; 3001 closed on 2026-10-20 and
   the revisit never happened, which the game's retro of its last 50 PRs
   found (2026-10-22). Today the game paints this engine's screens in one
   bit with **617 production lines that name no game concept** (game
   ADR-0091: "the engine's screens painted by the game's"): a shared
   window, menu and question painter (251), Key bindings (155), Profiles
   (80), Options (74), name entry (57). It also copies this engine's menu
   skin for its own menus, because `widgets/menu/glyph.rs` `paint`
   hard-codes `BoxStyle::Single` and its `EngineColor` roles.
4. **The generic shape:** each engine screen and widget gets a second
   painter, `onebit`, beside `glyph`, for a one-bit target's ground and
   ink (white ground, black text, a double frame, the focused row as an
   inverted bar, what can't be chosen in a dotted role, a long list
   scrolled with `Scroll::Centered` and its `▲`/`▼` marks); a screen
   takes it by itself on a one-bit screen, and a game's own `painted_by`
   still wins. The widget
   painters take a **look** (box style, the roles of the frame, the
   focus bar, disabled text and the note rule) so that a game's own
   menus can use the same painter in either look. The game/engine
   boundary audit of 2026-11-03 (in the game) found that a game's own
   menus need two more things of the menu painter, or game#1184 keeps
   its copy of it (about 60 of its 90 lines): **a title and a footer set
   into the frame** (a round number in the top edge, a count left
   centred in the bottom one) and **the rows clamped to a height** (a
   menu taller than the space it opens in shows as many rows as fit,
   scrolled with `Scroll::Centered` around the focus, its `▲`/`▼` marks
   in the frame). `Scroll::Centered` is the rule: the game moves its
   one-bit lists onto it (game#1077) before game#1184 starts, and
   nothing here waits for that.
5. **Examples from games that aren't tactics:** a puzzle game on the
   Playdate needs its Options and Key bindings screens and a "Quit?"
   question; a farming game's one-bit handheld build needs Profiles and
   name entry. Each would write the same painters.

The game's platform facts already say which screen it is on:
`PlatformFacts::screen` (`ScreenColor::Color` or `OneBit`,
`crates/ui/src/platform_facts.rs`) is filled from the profile's display
colour, and `Ctx::key_caps` chooses by it.

Amended 2026-12-22 (audit): the look is chosen by the screen's colour,
with no new profile field; Key bindings already fits a small console,
while the layout picker and the name entry grid don't.

## Nick input

None.

## Scope

**In:**
- `crates/ui/src/widgets/menu/glyph.rs`, `widgets/ask/glyph.rs`,
  `widgets/name_entry/glyph.rs`: the paint functions take a `WidgetLook`
  (box style and roles), with `WidgetLook::GLYPH` (today's look; every
  existing snapshot unchanged) and `WidgetLook::ONE_BIT`.
- The one-bit look of `screens/options`, `screens/key_bindings`,
  `screens/profiles` and `screens/layout_picker`, sized for the one-bit
  frame (`frame/onebit.rs`, 400 × 240 pixels; the cells that fit at the
  one-bit font the frame draws with), using the widgets in `ONE_BIT`.
  **The screen painters take the same `WidgetLook`** (the redundancy sweep of 2026-11-28) and
  size themselves from the buffer, rather than each getting a second
  `onebit` painter. Options' `panel()` already fits the buffer and
  scrolls, and so does Key bindings' `Layout`: it narrows the panel,
  cuts long key names and scrolls its rows. Write a separate `onebit`
  painter only for a screen whose one-bit layout differs in structure,
  and say which in the completion notes.
- **The layout picker** paints fixed panels of 76 × 13 cells, one under
  the other (`screens/layout_picker/glyph.rs`), so two layouts need 76
  columns and 30 rows, and Hello, Grid's Playdate console is 50 × 15.
  Give it the smallest layout that fits 50 × 15: the focused layout's
  panel alone, its legend under the keys. Keep it small: a target with
  no keyboard, such as the Playdate, never opens this screen as its
  first-key screen. It has no `painted_by`, and this ticket adds none.
  If 4108 is done, the picker already narrows its panel, puts the legend
  under the keys, leaves the picture out where both don't fit, and
  scrolls with the focus: keep that layout and only make it fit 50 × 15.
- **The name entry's letter grid** doesn't fit either. `grid_height`
  (`widgets/name_entry/glyph.rs`) is 4 + 2 × 6 = 16 rows. On Hello,
  Grid's 50 × 15 Playdate console, `middle`
  (`screens/profiles/glyph.rs`) puts the box at row 0, so its last row of
  letters, with Done, is row 14, and the help line is painted on that
  same row. Add a compact form for any console too short for the tall
  one: one row per row of letters (a box of 10 rows), with the hit areas
  on the same step. `grid_height` is public and takes only the grid, so
  add a sibling that takes the room.
- **The default look:** `Ctx::widget_look()` gives `WidgetLook::ONE_BIT`
  where `ctx.platform.screen` is `ScreenColor::OneBit`, else
  `WidgetLook::GLYPH`, and the engine's default painters ask it. No
  field is added to the target profile, so its baked form and
  `pack::VERSION` don't change. A game that wants the glyph look on a
  one-bit screen gives its own painter with `painted_by`.
- Snapshots of every one-bit painter, as cells and as a one-bit frame
  (`frame/onebit.rs` `to_one_bit`).
- The menu painter's frame, in every look: `widgets/menu/glyph.rs` gets
  `size_in` and `paint_in`, which take a `MenuFrame` (`#[non_exhaustive]`
  with `MenuFrame::new()`, `with_title`, `with_footer`, `fitting(rows)`;
  `size` and `paint` stay and call them with `MenuFrame::new()`). The
  title is printed two cells in on the top edge, the footer centred on
  the bottom edge, each with a space either side and cut to fit; the
  window is at least as wide as each needs (its text plus 6). With
  `fitting(rows)`, a menu whose `shown` rows (plus its note rule and
  note) don't fit `rows` shows as many as do, the first by
  `Scroll::Centered` around the focus (as `ListCursor::window`
  computes it), with the `▲`/`▼` marks where the look puts them. A
  menu that fits keeps its own `first_shown`. Additive: no break.
- `docs/`: where screens and widgets are documented, a line on the one-bit
  look and how to pick it.

**Out (do not do):**
- The game's screens (its battle, title, lead select: the game's).
- A one-bit look for anything but these screens and widgets.
- The Playdate backend (3010; this ticket needs no device, only the
  one-bit frame).
- A theme file that restyles every engine screen: 3235, which builds on
  `WidgetLook` (a look file becomes one).

**From 3010 (done):** Hello, Grid (`examples/hello-grid`) runs on the
Playdate (`src/playdate.rs`, its console `PLAYDATE_CONSOLE` of 50 × 15,
its `Hello::one_bit_ctx`). Its Options screen there is the engine's
glyph options, painted through the pattern map, and cut off where they
don't fit 15 rows. This ticket moves it onto these painters, and
`docs/targets/playdate.md`'s line on the engine's screens goes with it.

**One look type, not two.** `PanelLook` (`frame/draw.rs`) already holds
a panel's `BoxStyle` and its border, title, text and background
colours. `WidgetLook` builds on it: its box style and frame roles are
what make the painter's `PanelLook`, and it adds only the focus bar,
disabled text and the note rule.

**From 2338 (done):** `PanelLook` has a `frame: Option<PanelFrame>`,
and no painter takes a frame argument: each asks
`ctx.panel_look(kind, look)` (3280), whose default puts on the game's
named frame (`GameData::nine_slice`'s `"panel"` or `"focus"`, through
`ctx::named_look`). Give `WidgetLook` a `framed` method passed on to the
`PanelLook` it makes, for a caller's own frame; `WidgetLook::ONE_BIT`
has none, and its painters keep the game's named frames off it (a
one-bit box draws its lines). The menu's note rule still leaves out its
joins when the look has a frame.

**Either order with 2355:** if 2355 is done, `MenuView` has `active`:
`WidgetLook::ONE_BIT` paints an inactive menu's focused item as an
ordinary row, with no focus bar and no note, as `GLYPH` does, and
`size` doesn't change with it, with a one-bit snapshot. If not, nothing
to do (2355 paints the inactive menu in every look, its clause says
so).

**Either order with 3201:** if 3201 is done, `screens/credits` is an
engine screen: give it a one-bit painter (and its `CreditsLayout` for a
50 × 15 console) with the others, picked by `WidgetLook::ONE_BIT`; if
not, nothing to do (3201 adds `credits::onebit` itself, its clause says
so). The game's credits screen moves to 3201 in game#1211, and its
Playdate credits (game#1046) use this painter if it exists.

**From 3230 (done, ADR-0266):** add `look: WidgetLook` to its
`PaintCtx` (a field of a `#[non_exhaustive]` type, so additive; default
`WidgetLook::GLYPH`), and the menu, question, name entry and pop-up
`Widget::paint` impls pass it to their painters, with a one-bit snapshot
of one widget painted through the contract.

**Either order with 3234:** if 3234 is done, give its widgets
(`Toggle`, `Choice`, `Slider`, `ScrollPanel`, `TabBar`, `Tooltip`) a
`WidgetLook`, with `ONE_BIT` and a one-bit snapshot each. If not,
nothing to do (3234 gives them a `WidgetLook`).

**Either order with 4108:** if 4108 is done, add the one-bit look to its
layout property's generator, and lower the size floor it keeps for any
screen this ticket makes fit; if not, give the picker its small layout
here (4108 starts from it and generates the one-bit look).

**The game's look as the reference:** the game's one-bit skins
(`crates/ui/src/screens/playdate.rs`, `options/playdate.rs`,
`key_bindings/playdate.rs`, `profile/playdate.rs`,
`widgets/name_entry/playdate.rs` in `ibasho-corp/visions-of-shuyi`) are a
working one-bit look for exactly these screens; their snapshots show
it. Read them for the layout, take nothing game-specific (the game's
palette names stay the game's; here the roles are `EngineColor`'s).

**Size:** if the change passes about 600 lines, split it: this ticket
keeps the widgets' `WidgetLook`, `MenuFrame` and the Options and question painters;
a follow-up (written in the same PR) takes Key bindings, Profiles, name
entry and the layout picker.

**From 3260 (done):** paint through `GlyphBuffer::panel`,
`GlyphBuffer::bar_label`, `Rect::centered_in` and
`widgets::list::window_for` rather than at each screen's own copy.

## Implementation steps

1. **Read** `widgets/menu/glyph.rs`, `widgets/ask/glyph.rs`,
   `widgets/name_entry/glyph.rs`, `widgets/list.rs` (`Scroll`), the four
   screens' `glyph.rs` and `view.rs`, `frame/draw.rs` (`panel`,
   `PanelLook`, `BoxStyle`), `frame/onebit.rs` and `frame/onebit/roles.rs`,
   `PlatformFacts::screen`, `Ctx::key_caps`, and the game's one-bit
   skins named above.
2. **`WidgetLook`** and the widget paints taking it; `GLYPH` keeps every
   snapshot. Then **`MenuFrame`** (`size_in`, `paint_in`): title,
   footer and `fitting(rows)`, in both looks.
3. **The screens in the one-bit look**, one screen at a time, each with snapshots: the look passed to the screen's painter, and a separate `onebit` painter only where the layout differs.
4. **`Ctx::widget_look()`**, asked by the screens' and widgets' default
   painters.
5. **Docs**.

## Acceptance criteria

- [x] Every existing glyph snapshot is unchanged.
- [ ] ~~In the painted 50 × 15 frame of the profiles' name grid, the word
      Done and the help line are both readable (a snapshot).~~ (not done:
      moved to 4646)
- [x] Options, the menu and the question each have a one-bit snapshot
      (cells and one-bit frame) that fits the one-bit frame.
- [ ] ~~So have Key bindings, Profiles, the layout picker and name
      entry.~~ (not done: moved to 4646)
- [x] A menu longer than its window scrolls with `Scroll::Centered` and
      shows `▲`/`▼` in the one-bit look (a test).
- [x] A menu painted with `MenuFrame::new().with_title(..).with_footer(..)`
      shows both in its frame, and is widened to fit them (snapshots in
      both looks).
- [x] A 12-item menu painted with `fitting(6)` and its focus on item 7
      shows the rows `ListCursor::window` gives under `Scroll::Centered`
      for that focus and room, with both marks (a test).
- [x] A fake game on facts whose `screen` is `OneBit` gets the one-bit
      Options screen without calling `painted_by`; with its own
      `painted_by`, that painter is used; on `Color`, the glyph look
      (tests).
- [x] No target profile and no `pack::VERSION` changes.
- [x] The gates `run-gates` asks for before a push pass; CI runs the rest.

## Tests required

- Snapshot: the one-bit painters.
- Unit: `WidgetLook` roles; `Ctx::widget_look()` on each `ScreenColor`;
  `MenuFrame`'s width with a title and footer, and its clamped rows.

## Completion notes

`WidgetLook` (`crates/ui/src/widgets/look.rs`) with `GLYPH` and `ONE_BIT`,
`Ctx::widget_look()`, `PaintCtx::look` with `with_look`, and `MenuFrame`
with `size_in` and `paint_in`. The menu, the question, the pop-up and
Options take a look; no separate one-bit painter was needed. ADR-0289 has
the choices. Hello, Grid's Playdate pictures show Options, its question and
a framed menu.

Deviations:
- **The ticket's own split was taken:** Key bindings, Profiles, name entry
  and the layout picker are 4646, which also takes the menu's text look
  (`menu/text.rs`).
- **What can't be chosen has a `×` before it.** The ticket asked for a
  dotted role alone. In Hello, Grid's picture such an item looked like the
  others: its pattern map, like every example's, draws `text_dim` as
  `text`, and `check` warns of a dithered text role. The mark needs nothing
  of the map (ADR-0289 §4).
- `PaintCtx::new` starts in the screen's look, not in `GLYPH`: a widget
  painted through the contract would otherwise be in the wrong look on a
  one-bit screen.
- `Start::harness_on` of Hello, Grid gives a one-bit target a one-bit
  `ctx.platform.screen`, as its backend does, so the title's Playdate
  picture was written anew with the double box.
- **Not this ticket's:** `main` failed clippy after 4627, 4632 and 4640,
  each of which lengthened `run` in `crates/app/src/lib.rs`. Claimed as
  `clippy-750b446a170f` and fixed here: the window's log lines are a
  function of their own. The saves chapter was 5 words over its cap the
  same way (`site-b5413d78ea84`): two of its sentences are shorter.

Behaviour: shuyi-ui: on a screen whose `ctx.platform.screen` is `OneBit`, the engine's menus, questions, pop-ups and Options are drawn in `WidgetLook::ONE_BIT`: double lines, all text in the `text` role but a disabled label, a `×` before what can't be chosen, no frame from `GameData::nine_slice`, and Options scrolled with the focus in the middle. A screen with colours is painted as before
Behaviour: shuyi-ui: `menu::glyph::look` and `ask::glyph::look` give a `PanelLook` whose title is in the `highlight` colour, not the text's; the engine's menus and questions print no title in it
Behaviour: shuyi-ui: the rule over a menu's note joins the border only in a box of single lines, so `menu::glyph::paint_with` with a double-lined look draws no `├` and `┤`

No break. The game paints its own menus with `menu::glyph` and its
questions with `ask::glyph` (`gh search code --repo
ibasho-corp/visions-of-shuyi 'menu::glyph'`, `'ask::glyph'`), and names no
`PaintCtx`.

Game: game#1184

Skills: `skills/shuyi-screen` says how a game's own menu takes the look.

Coordinated: 2438 (`crates/ui/src/ctx.rs`, `GameData::takes_pointer`); 3345
(`ctx.rs`, `Ctx::keep_awake`): whoever lands second merges `main`.

Follow-ups: 4646
