---
id: "3901"
title: "Before the first release, shuyi-ui's growable types are under ADR-0039: its `open` types moved or argued"
type: infra
milestone: MVP
model: opus-5.5 / gpt-6.1-sol
effort: high
status: done
blocked_by: ["3556"]
nick_input: none
completed: 2026-12-05
---

# 3901 — Before the first release, shuyi-ui's growable types are under ADR-0039: its `open` types moved or argued

## Context

3556 (done) did ADR-0195's first part: the constructor check reads
`Result<Self, _>`, `Option<Self>` and `private` types, the deprecated
aliases are gone, and the errors, outputs, events and problems and the
contract's answers moved under ADR-0039. It split the rest one crate a
ticket, as its **Split** said, at 1,500 counted lines: this ticket is
`shuyi-ui`'s.

[ADR-0195](../../docs/adr/0195-every-exhaustive-type-moved-or-argued-before-release.md)
(amending ADR-0039's *When*): before a crate's first release, every
exhaustive public struct and enum is either **moved** under ADR-0039
(`#[non_exhaustive]` and a constructor that takes no two neighbouring
numbers, ADR-0151; or private fields with `#[must_use]` setters, kind 8)
or **argued** (`plain`, `closed` or `private` in `tools/exhaustive.ron`,
with a `//` comment above its line saying why it can't grow, in words a
reader can check). Nick's decision of 2026-11-14 (*no run of breaking
versions after the MVP*, quoted in 2005's Context) is why: each type
that ships exhaustive and grows later is a major version.

**The open types**, as `tools/exhaustive.ron` lists them under `open`
when 3556 merged: 125 paths, 75 names:

`ActionsView`, `AnswerView`, `AudioConfig`, `BoxStyle`, `Camera`,
`CameraLayout`, `Cards`, `ChoicesView`, `Colors`, `Cursor`, `CursorInk`,
`CursorLook`, `CursorStyle`, `DebugMenuView`, `DotStage`, `EngineColor`,
`FlashLook`, `GameHooks`, `GizmoItem`, `GlyphStyle`, `GroupView`, `Home`,
`KeyBindingsView`, `KeyCapView`, `KeyRole`, `Kit`, `LayoutPickerView`,
`LayoutView`, `LegendKeys`, `LegendRow`, `Lobby`, `MapPicture`,
`MenuItem`, `MenuItemView`, `MenuSound`, `Moment`, `NameRules`,
`OptionRow`, `OptionsView`, `Phase`, `Picker`, `Piece`, `PlasmaStage`,
`Portrait`, `Prefs`, `Profile`, `ProfileAction`, `ProfilesView`,
`Question`, `RangeLayer`, `RangeLook`, `RenderCard`, `RestoreView`,
`RowAction`, `RowGroup`, `RowView`, `ScaleMode`, `SceneCameraView`,
`ScreenHook`, `Scroll`, `Shade`, `SlotView`, `SuffixKind`, `SwitchView`,
`Talk`, `TextAsk`, `TextSpeed`, `ThreatLook`, `ThreatView`, `TileView`,
`Transition`, `ValueView`, `View`, `Walk`, `WalkSpeeds`.

Read the list again from the file when you start: a PR that grew a type
in between moved it already.

**What the sessions said** (3556's coordination, 2026-12-03):

- The game builds `MenuItemView { label, suffix, note, enabled, focused }`
  by literal (its `crates/ui/src/frames/tests.rs`, and
  `crates/ui/src/screens/battle/playdate/tests.rs`'s `item()`), and
  copies `Sprite` and `Overlay` values.
- `tools/outside-module/` (3518, #804) builds `GameHooks { debug:
  Some(ScreenHook { name, open }), .. }`: moving either changes its probe
  (`probe-game/src/lib.rs`); run its command
  (`tools/outside-module/README.md`).
- 3286 (#811, ticket only) adds `TileView::light`. **Either order with
  3286:** if 3286 is done, `TileView` has already moved under ADR-0039
  (leave it out); if not, move it here (a view a skin reads, ADR-0039
  kind 3), and 3286 adds `light` as an additive field. The game's literal
  (`crates/ui/src/map_view/glyph/tests.rs`) and destructure
  (`crates/ui/src/map_view/sprite.rs`) are the `find`s of whichever moves
  it.

**The focused row's hook returns nothing** (the retro of PRs
#720–#830, 2026-12-04, reading #821). 3288 gave `GameData::focus_row`
and `Ctx::focus_row` a `bool`, "whether it painted anything"
(`crates/ui/src/ctx.rs:254`, `:625`). Nothing reads it: every engine
skin drops it (`ctx.rs:644` in `focus_bar`, `widgets/menu/glyph.rs:97`,
`widgets/ask/glyph.rs:88`, `widgets/name_entry/glyph.rs:110`,
`screens/layout_picker/glyph.rs:165`, `screens/key_bindings/glyph.rs:453`
and `:528`, `screens/profiles/glyph.rs:142`). The engine paints its bar
before it asks, so the answer can't change what it paints. A return
value with no meaning is a contract the first release would have to
keep. The game, pinned at `81ff016f` (before 3288's `b0db3e26`), doesn't
implement the hook yet: `gh search code --repo
ibasho-corp/visions-of-shuyi 'focus_row'` finds its own
`frames::cursor::focus_row(..) -> bool` (`crates/ui/src/frames/cursor.rs:71`),
whose caller drops the `bool` too (`crates/ui/src/frames.rs:214`).
game#1453 adopts the engine's hook.

## Nick input

None. Nick decided on 2026-11-14 that a release brings no run of
breaking versions; how the types meet it is technical.

## Scope

**In:**

- Every `open` type of `shuyi-ui`, at each of its paths, moved or argued
  (ADR-0195), the errors and the answers first if any are left.
- Each constructor added follows ADR-0151, and each name is US-spelled
  (ADR-0170, `cargo xtask api-text --check`).
- `GameData::focus_row` and `Ctx::focus_row` return `()`, and their
  rustdoc (and `Ctx::focus_row`'s doc example) loses "returns whether it
  painted anything". `crate::toy`'s hook follows: its `FocusRowHook`
  type (`toy.rs:524`), the default `|_, _, _| false` (`toy.rs:771`) and
  `marked_focus` (`toy.rs:537`). This breaks the API: a `Breaking:` line
  with a `migration` block whose `before` is the hook with `-> bool` and
  whose `after` has no return type, and whose `find` is
  `FocusRow) -> bool` (in `before`, not in `after`), the signature the
  game's adoption (game#1453) writes if it lands first. `Ctx::focus_row`
  gets a `Breaking:` line and a `migration` block of its own, for a
  caller that reads the `bool`. At the game's pin `81ff016f`, which is
  older than 3288's `b0db3e26`, no game code calls `Ctx::focus_row`
  (`gh search code --repo ibasho-corp/visions-of-shuyi 'focus_row'`
  finds only the game's own `frames::cursor::focus_row`). Search again
  at the pin the PR sees. If no call reads the `bool`, the block's
  `what` says so and it has no `find`. If one does, `before` is that
  call (`let painted = ctx.focus_row(buf, &row);`), `after` is the
  plain call, and `find` holds the text that reads it (such as
  `= ctx.focus_row(` or `if ctx.focus_row(`).
- The book's chapter on public types and `skills/`' text on building
  engine types, where they show a type built by literal that now has a
  constructor (the `document` skill).

**Out (do not do):**

- The engine's own `_` arms beyond what the build needs: 2097.
- Splitting `shuyi-cli` into a contract crate: 3517.
- Traits (ADR-0039 kind 7) and struct-like enum variants (kind 6's last
  sentence).
- Pruning duplicate re-export paths: each path is moved or argued as it
  is.

**Estimated size:** about 2,400 lines (code 1,200, tests 700, data 300, docs 200), counted from the steps and doubled: about 50 types moved at about 20 lines each, the rest argued at a line or two.

**Split:** past 1,500 lines, finish the module in progress and open the PR; split the modules not yet done into a new ticket, `blocked_by` this one, milestone MVP, added to 2005's `blocked_by`.

## Implementation steps

1. For each name, at each of its paths: grep `tickets/open`
   (`grep -rnw '<Name>' tickets/open`): a ticket that adds a field or a
   variant now adds it to a `#[non_exhaustive]` type, and needs no change.
2. Decide moved or argued, by ADR-0039's kinds: a view, a config, an
   input, a report or a kind of thing grows; a value whose fields are its
   whole meaning, or a closed set, may be argued. Argue a type only with a
   reason a reader can check.
3. A moved type: `#[non_exhaustive]`, and a constructor when another crate,
   a template, an example, a snippet, a skill or a game builds it (ADR-0039
   kinds 2 to 4; ADR-0151 for its arguments, which `cargo xtask api`
   checks against `tools/constructors.ron`). Fix each literal and each
   exhaustive match in other crates, `templates/`, `examples/`,
   `site/snippets` and `skills/`, adding only the `_` arms the build needs
   (2097 checks the engine's own arms after the MVP).
4. Take each moved path out of the crate's `open` list, and move each
   argued one to its kind with its comment. At the end the crate's
   `open` list is gone.
5. `GameData::focus_row` and `Ctx::focus_row` (`crates/ui/src/ctx.rs`)
   return `()`; fix each engine caller and `crate::toy`'s hook. Drop the
   assertions on the returned `bool`, which no longer exists:
   `crates/ui/src/ctx/tests.rs:961` (`assert!(!c.focus_row(..))`) and
   `Ctx::focus_row`'s doc example (`ctx.rs:623`).
6. Write a `Breaking:` line and a `migration` block for every break of
   the public API a moved type makes, whether or not the game uses it
   today (one line per crate where one sentence covers them, as
   `tickets/README.md` allows). Then search the game at the pin the PR
   sees (`gh search code --repo ibasho-corp/visions-of-shuyi '<Name>'`,
   or a checkout's `git grep` at `origin/main`): each literal, each
   struct pattern without `..` (in a `let`, or an arm of a match that has
   a `_` arm too), and each match of a moved enum without a `_` arm, it
   writes is a `find` of its block. Code that still compiles after the
   move (a value built by a function, a pattern with `..`) is none.

## Acceptance criteria

- [x] `shuyi-ui` has no `open` list in `tools/exhaustive.ron`.
- [x] Each type that left `open` for `plain`, `closed` or `private` has a
      `//` comment above its line saying why (none did: all 75 moved).
- [x] Each moved type a game builds has a unit test building it through
      its constructor (so its mutants die).
- [x] `GameData::focus_row` and `Ctx::focus_row` return `()`. Only the
      assertions on the returned `bool` go (`ctx/tests.rs:961`, the doc
      example at `ctx.rs:623`). Every check of what the hook paints stays
      as it is: the default paints nothing (`buf.items()` stays empty),
      and each box's `marked_rows` and `marked_text` tests.
- [x] Completion notes: a `Breaking:` line with a `migration` block for
      each break a moved type makes, the game's literals and matches as
      its `find`s.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] All gates in the `run-gates` skill pass (locally `gates --fast` and the touched crates' clippy and tests; CI runs the rest, the `api` job included).

## Tests required

- Unit: one test per moved type that a game builds, building it through
  its constructor.
- Integration: `crates/ui/tests/it/growing_types.rs` (or the crate's own
  `tests/`) gains a case for a moved enum a game matches, with its `_`
  arm.

## Completion notes

**What was done.**

- **All 75 names moved, at 77 types and 125 paths** (`RowView` is three
  types): each is `#[non_exhaustive]` (ADR-0039 kinds 2, 3, 4 and 6).
  None is argued: each is a view, a config, a hook, an input, a choice of
  a setting, a kind of thing or a screen of the toy, and each can grow.
  `tools/exhaustive.ron` has no `open` list for `shuyi-ui`.
- **Who builds them, found by the compiler and by grep:** with all 77
  marked, `cargo check --workspace --all-targets --all-features` named
  13 literals (`TextAsk`, `AudioConfig`, `GameHooks` and `ScreenHook`, in
  `shuyi-platform`'s tests, `shuyi-ui`'s integration tests and
  hello-grid). A grep of `templates/`, `site/` (the tutorial's steps
  too), `skills/`, `tools/outside-module` and the CLI's fixtures found two
  more (the `shuyi-dialogue` skill's `MenuItemView`, the outside module's
  probe's `GameHooks`). The template's and the tutorial's `Piece` are
  their own types, and the flow template's `Transition` match has a
  catch-all. The outside module's tests pass with its command
  (`tools/outside-module/README.md`).
- **Constructors where a game builds a type**, each with a unit test
  that compares it with the literal it replaces, so each field's mutant
  dies: `TextAsk::new(prompt, max_chars)`, `ScreenHook::new(name, open)`,
  `MenuItemView::new(label)`, `Portrait::new(character, expression)`,
  `CameraLayout::new(window, text_box)`, `TileView::new(terrain)`,
  `RangeLayer::new(kind, tiles)`, `ThreatView::new(tile, enemies)`,
  `options::Question::new(key, yes)`, `AnswerView::new(answer, label)`,
  `ChoicesView::new(lines)`, the profiles screen's `RowView::new(kind,
  label)`, `ActionsView::new(title, menu)` and `ProfilesView::new(title,
  rows)`, `NameRules::new(max_chars)` with `with_digits`,
  `WalkSpeeds::with_fast` and `with_held` (after `WalkSpeeds::of`), and
  `AudioConfig`'s five `with_*_cue`. Those the game writes in a `const`
  (`AudioConfig`, `CameraLayout`, `NameRules`, `WalkSpeeds`, `Portrait`,
  `ScreenHook`, `Question`) are `const fn`. `GameHooks` is kind 4: its
  `Default`, then its fields assigned. No constructor takes two
  neighbouring numbers.
- **`MapPicture::painted` takes a `&Grid`**: its type became
  `#[non_exhaustive]`, so the check read it, and it took a tile's size
  and the map's size as two `(i32, i32)` a call could swap. The grid
  kit's `Grid` names both (`tile`, `tiles`), as its doc says it is for.
  The game calls it once (`crates/ui/src/cinematic.rs`).
- **Two constructors the check now reads** (their types became
  `#[non_exhaustive]`) take two neighbouring numbers by their meaning,
  and are listed in `tools/constructors.ron` with why:
  `GlyphStyle::new(dx, dy, bold)` (an x then a y) and
  `Camera::centered_on(target, map_w, map_h, view)` (a width then a
  height).
- **`growing_types.rs`** matches the four moved enums the game matches
  (`EngineColor`, `CursorStyle`, `SlotView`, `ValueView`), each with a
  `_` arm, from outside the crate.
- **`focus_row` returns nothing:** `GameData::focus_row`,
  `Ctx::focus_row`, `toy::FocusRowHook`, `toy::marked_focus` and the
  toy's default hook. Only the two assertions on the `bool` went
  (`ctx/tests.rs` and the doc example, which now checks that the
  default painted nothing); the checks of what the hook paints stay.
- **The docs:** the book's *Games and screens* chapter shows a debug
  hook set on the default hooks (a new `hooks` anchor in
  `site/snippets/src/screens.rs`, with a test) and says how the engine's
  growable types are built and matched; the `shuyi-animate` skill names
  `WalkSpeeds::of(..).with_fast(..).with_held(..)` for a `const`.
- **Settled what named this ticket:** 3286's *Either order with 3901*
  clauses now say `TileView` moved here (its `light` is additive), and
  3904 says `shuyi-ui`'s `open` list is gone.
- **The game's search** (step 6): `git grep` of the game's `origin/main`
  at `f22288e8` (2026-12-05), pinning the engine at `0839c3e5` (which
  has 3288's `b0db3e26`), each hit's import read to tell the engine's
  types from the game's own of the same name (its `Moment`, `View`,
  `Talk`, `Walk`, `Piece`, `Kit` and save `SlotView` are its own). Its
  literals, struct patterns without `..` and matches without `_` are
  the `find`s below.

**Deviations.**

- **The local `cargo xtask api` failed twice before comparing**
  ("`cargo` did not run (The directory name is invalid)", its base tree
  `target/api-base` gone mid-run), then ran through on the third try.
  It found `MapPicture::painted`, which a hand check of the constructors
  had missed (an `impl` block it didn't parse).
- **The game implements no `focus_row` and calls no `Ctx::focus_row`**
  at its pin, though its pin now has 3288: its hits are its own
  `frames::cursor::focus_row(ctx, buf, Rect, ..) -> bool`, which this
  ticket doesn't touch. So `Ctx::focus_row`'s block has no `find`.

Coordinated: 2176 told (`[shuyi-intent]`), no overlap answered.
Coordinated: 3084 (#852 changes one TOML line of `site/content/learn/book/games-and-screens.md`, this PR a paragraph and a snippet further down; whoever lands second keeps both). 3902's session (`shuyi-assets`, which also edits `tools/exhaustive.ron`) wasn't on `tickets peers`' list, its branch and title naming no ticket yet: the second of the two to land keeps the other's lines.

Game: game#1453 adopts the engine's `focus_row` hook; the game's PR that moves its pin to this change rewrites the literals and matches the `find`s name.

Follow-ups: none

Book: the *Games and screens* chapter shows the debug hook built with `ScreenHook::new` and says how growable types are built and matched.

Skills: none, no schema, template, format or problem code changed; the `shuyi-dialogue` example builds `MenuItemView::new`, and `shuyi-animate` names `WalkSpeeds`' `with_` methods.

Breaking: shuyi-ui: 75 public types are `#[non_exhaustive]`: `GameHooks`, `ScreenHook`, `Transition`; `audio::{AudioConfig, MenuSound}`; `cinematic::Moment`; `debug::DebugMenuView`, `debug::camera::{CameraLayout, SceneCameraView}`; `dialogue::{Portrait, View}`; `frame::{BoxStyle, EngineColor, GizmoItem, GlyphStyle}`, `frame::console::ScaleMode`, `frame::onebit::{Phase, Shade}`, `frame::raster::card::RenderCard`; `grid::{Camera, Cursor, CursorStyle, MapPicture, RangeLayer, ThreatView, TileView, WalkSpeeds}`, `grid::threat::Colors`, `grid::glyph::{CursorLook, FlashLook, RangeLook, ThreatLook}`, `grid::glyph::cursor::CursorInk`; `profiles::Profile`; `screens::key_bindings::{ChoicesView, GroupView, KeyBindingsView, RestoreView, RowGroup, RowView, SlotView, SwitchView}`; `screens::layout_picker::{KeyCapView, KeyRole, LayoutPickerView, LayoutView, LegendKeys, LegendRow}`; `screens::options::{OptionRow, OptionsView, Question, RowAction, RowView, ValueView}`; `screens::profiles::{ActionsView, ProfileAction, ProfilesView, RowView}`; `settings::TextSpeed`; `system_keyboard::TextAsk`; `toy::{Home, Lobby, Picker, Prefs, Talk}`, `toy::grid::{Cards, Kit, Piece, Walk}`, `toy::plasma::PlasmaStage`, `toy::tick::DotStage`; `widgets::{AnswerView, MenuItem, MenuItemView, NameRules, Scroll}`, `widgets::menu::SuffixKind`. A game builds them through their constructors (or `Default`, `DEFAULT` or `of`, then fields assigned), ends a struct pattern in `..`, and matches the enums with a `_` arm.

```migration
since: 0.1.0
what: An engine menu item a skin's test builds is made with MenuItemView::new(label), then its other fields assigned.
old: MenuItemView { label, suffix, note, enabled, focused }
new: MenuItemView::new(Label)
before: |
  let item = |label: &str, focused| MenuItemView {
      label: Label::Text(label.to_owned()),
      suffix: None,
      note: None,
      enabled: true,
      focused,
  };
after: |
  let item = |label: &str, focused| {
      let mut item = MenuItemView::new(Label::Text(label.to_owned()));
      item.focused = focused;
      item
  };
find: ["MenuItemView {"]
```

```migration
since: 0.1.0
what: The engine's menu sounds in a const start from AudioConfig::DEFAULT, each cue set by its own with_ method.
old: AudioConfig { move_cue, select_cue, cancel_cue, denied_cue, cursor_cue }
new: AudioConfig::DEFAULT.with_move_cue(..).with_select_cue(..).with_cancel_cue(..).with_denied_cue(..).with_cursor_cue(..)
before: |
  pub const AUDIO: AudioConfig = AudioConfig {
      move_cue: "menu_move",
      select_cue: "menu_select",
      cancel_cue: "menu_cancel",
      denied_cue: "menu_cancel",
      cursor_cue: CURSOR_MOVE,
  };
after: |
  pub const AUDIO: AudioConfig = AudioConfig::DEFAULT
      .with_move_cue("menu_move")
      .with_select_cue("menu_select")
      .with_cancel_cue("menu_cancel")
      .with_denied_cue("menu_cancel")
      .with_cursor_cue(CURSOR_MOVE);
find: ["AudioConfig = AudioConfig {"]
```

```migration
since: 0.1.0
what: The game's hooks start from GameHooks::default(), each hook made with ScreenHook::new(name, open).
old: GameHooks { first_key, debug, debug_screens } and ScreenHook { name, open }
new: GameHooks::default(), then its fields assigned; ScreenHook::new(&'static str, fn(&Ctx<G>) -> Box<dyn Screen<G>>)
before: |
  GameHooks {
      first_key: Some(ScreenHook {
          name: LayoutPickerScreen::NAME,
          open: |ctx| Box::new(layout_picker::first(ctx)),
      }),
      debug: Some(ScreenHook {
          name: DebugMenuScreen::NAME,
          open: |ctx| Box::new(debug::menu(ctx)),
      }),
      debug_screens: &debug::SCREENS,
  }
after: |
  let mut hooks = GameHooks::default();
  hooks.first_key = Some(ScreenHook::new(LayoutPickerScreen::NAME, |ctx| {
      Box::new(layout_picker::first(ctx))
  }));
  hooks.debug = Some(ScreenHook::new(DebugMenuScreen::NAME, |ctx| Box::new(debug::menu(ctx))));
  hooks.debug_screens = &debug::SCREENS;
  hooks
find: ["GameHooks {", "ScreenHook {"]
```

```migration
since: 0.1.0
what: The scene camera's layout in a const is made with CameraLayout::new(window, text_box).
old: CameraLayout { window, text_box }
new: CameraLayout::new(Rect, Rect)
before: |
  const LAYOUT: CameraLayout = CameraLayout {
      window: Rect::new(26, 4, 48, 14),
      text_box: Rect::new(62, 15, 24, 5),
  };
after: |
  const LAYOUT: CameraLayout = CameraLayout::new(Rect::new(26, 4, 48, 14), Rect::new(62, 15, 24, 5));
find: ["CameraLayout = CameraLayout {"]
```

```migration
since: 0.1.0
what: A dialogue portrait is made with Portrait::new(character, expression).
old: Portrait { character, expression }
new: Portrait::new(&CharacterId, &str)
before: |
  let (character, expression) = placed?;
  Some(Portrait {
      character,
      expression,
  })
after: |
  let (character, expression) = placed?;
  Some(Portrait::new(character, expression))
find: ["Some(Portrait {"]
```

```migration
since: 0.1.0
what: A grid scene's threat, range and tile are made with their constructors and read by field; a pattern of one ends in `..`.
old: ThreatView { tile, enemies }, RangeLayer { kind, tiles }, TileView { terrain, flashes, becomes }
new: ThreatView::new(Pos, Vec<Pos>), RangeLayer::new(RangeName, Vec<Pos>), TileView::new(Option<TerrainId>)
before: |
  let threat = threat.map(|ThreatView { tile, enemies }| (tile, enemies));
  scene.ranges.push(RangeLayer {
      kind: MOVE,
      tiles: vec![ranged],
  });
  let tile = TileView {
      terrain: terrain.map(TerrainId),
      flashes,
      becomes: becomes.map(TerrainId),
  };
after: |
  let threat = threat.map(|threat| (threat.tile, threat.enemies));
  scene.ranges.push(RangeLayer::new(MOVE, vec![ranged]));
  let mut tile = TileView::new(terrain.map(TerrainId));
  tile.flashes = flashes;
  tile.becomes = becomes.map(TerrainId);
find: ["ThreatView {", "RangeLayer {", "TileView {"]
```

```migration
since: 0.1.0
what: A skin's walk speeds in a const start from WalkSpeeds::of(normal), the others set by with_fast and with_held.
old: WalkSpeeds { normal, fast, held }
new: WalkSpeeds::of(f32).with_fast(f32).with_held(f32)
before: |
  pub const SPRITE_WALK: WalkSpeeds = WalkSpeeds {
      normal: SPRITE_WALK_TILES_PER_S,
      fast: SPRITE_FAST_WALK_TILES_PER_S,
      held: SPRITE_HELD_WALK_TILES_PER_S,
  };
after: |
  pub const SPRITE_WALK: WalkSpeeds = WalkSpeeds::of(SPRITE_WALK_TILES_PER_S)
      .with_fast(SPRITE_FAST_WALK_TILES_PER_S)
      .with_held(SPRITE_HELD_WALK_TILES_PER_S);
find: ["WalkSpeeds {"]
```

```migration
since: 0.1.0
what: A name's rules in a const are made with NameRules::new(max_chars), digits allowed by with_digits.
old: NameRules { max_chars, digits }
new: NameRules::new(usize).with_digits(bool)
before: |
  pub const NAME_RULES: NameRules = NameRules {
      max_chars: MAX_NAME_LEN,
      digits: false,
  };
after: |
  pub const NAME_RULES: NameRules = NameRules::new(MAX_NAME_LEN);
find: ["NameRules = NameRules {"]
```

```migration
since: 0.1.0
what: An options row's question is made with Question::new(key, yes).
old: options::Question { key, yes }
new: options::Question::new(&'static str, fn(&mut Ctx<G>) -> &'static str)
before: |
  RowAction::Ask(options::Question {
      key: Question::ResetTips.key(),
      yes: |ctx| reset(ctx),
  })
after: |
  RowAction::Ask(options::Question::new(Question::ResetTips.key(), |ctx| reset(ctx)))
find: ["options::Question {"]
```

```migration
since: 0.1.0
what: The views of the profiles, the key bindings and a question that a skin's test builds are made with their constructors, then their other fields assigned.
old: RowView { .. }, ProfilesView { .. }, ActionsView { title, menu }, AnswerView { answer, label, focused }, ChoicesView { lines, focused, slot }
new: RowView::new(RowKind, label), ProfilesView::new(title, Vec<RowView>), ActionsView::new(title, MenuView), AnswerView::new(T, label), ChoicesView::new(Vec<String>)
before: |
  let row = RowView {
      kind: RowKind::Add,
      label: "Add a profile".to_owned(),
      current: false,
      focused: false,
      enabled,
  };
  let view = ProfilesView {
      title: "Profile".to_owned(),
      rows: vec![row],
      current_mark: "in use".to_owned(),
      actions: None,
      typing: None,
      grid: None,
      leaving: None,
      deleting: None,
      message: None,
      help: "help".into(),
  };
  v.actions = Some(ActionsView {
      title: "Player 1".to_owned(),
      menu: menu.view(),
  });
  let answer = |answer, label: &str, focused| AnswerView {
      answer,
      label: label.to_owned(),
      focused,
  };
  view.choices = Some(ChoicesView {
      lines: vec!["Change".to_owned(), "Clear".to_owned(), "Swap".to_owned()],
      focused: 1,
      slot: 2,
  });
after: |
  let mut row = RowView::new(RowKind::Add, "Add a profile");
  row.enabled = enabled;
  let mut view = ProfilesView::new("Profile", vec![row]);
  view.current_mark = "in use".to_owned();
  view.help = "help".into();
  v.actions = Some(ActionsView::new("Player 1", menu.view()));
  let answer = |answer, label: &str, focused| {
      let mut view = AnswerView::new(answer, label);
      view.focused = focused;
      view
  };
  let mut choices = ChoicesView::new(vec!["Change".to_owned(), "Clear".to_owned(), "Swap".to_owned()]);
  choices.focused = 1;
  choices.slot = 2;
  view.choices = Some(choices);
find: ["RowView {", "ProfilesView {", "ActionsView {", "AnswerView {", "ChoicesView {"]
```

```migration
since: 0.1.0
what: A match of EngineColor, CursorStyle, SlotView or ValueView has a `_` arm, so a color, a style, a slot or a value the engine adds later is no break; here each match's last case becomes it.
old: "match color { EngineColor::Text => .., EngineColor::Bright => .. }"
new: "match color { EngineColor::Text => .., _ => .. }"
before: |
  match color {
      EngineColor::Text => UiColor::Text,
      // …
      EngineColor::Bright => UiColor::White,
  }
  match style {
      CursorStyle::Corners | CursorStyle::LargeCorners | CursorStyle::TileGlow => {}
  }
  match style {
      CursorStyle::Corners => "options.cursor.corners",
      CursorStyle::LargeCorners => "options.cursor.large_corners",
      CursorStyle::TileGlow => "options.cursor.tile_glow",
  }
  let text = |slot: &SlotView| match slot {
      SlotView::Empty => "-".to_owned(),
      SlotView::Bound(name) | SlotView::Capturing(name) => name.clone(),
  };
  let (value, adjustable) = match &row.value {
      ValueView::None => return,
      ValueView::Text { text, adjustable } => (text.clone(), *adjustable),
      ValueView::Volume { level, max } => (volume_text(*level, *max), true),
      ValueView::NumberBox { digits, .. } => (digits.clone(), false),
  };
after: |
  match color {
      EngineColor::Text => UiColor::Text,
      // …
      _ => UiColor::White,
  }
  match style {
      _ => {}
  }
  match style {
      CursorStyle::LargeCorners => "options.cursor.large_corners",
      CursorStyle::TileGlow => "options.cursor.tile_glow",
      _ => "options.cursor.corners",
  }
  let text = |slot: &SlotView| match slot {
      SlotView::Bound(name) | SlotView::Capturing(name) => name.clone(),
      _ => "-".to_owned(),
  };
  let (value, adjustable) = match &row.value {
      ValueView::Text { text, adjustable } => (text.clone(), *adjustable),
      ValueView::Volume { level, max } => (volume_text(*level, *max), true),
      ValueView::NumberBox { digits, .. } => (digits.clone(), false),
      _ => return,
  };
find: ["EngineColor::Bright =>", "CursorStyle::LargeCorners | CursorStyle::TileGlow", "CursorStyle::Corners =>", "SlotView::Empty =>", "ValueView::None =>"]
```

```migration
since: 0.1.0
what: The engine's other moved types are built through a function or Default and assigned, and a system keyboard's ask is made with TextAsk::new(prompt, max_chars); the game builds none of them.
old: TextAsk { prompt, text, max_chars }
new: TextAsk::new(prompt, u16), then ask.text assigned
before: |
  ctx.system_keyboard.ask(TextAsk {
      prompt: "Name".into(),
      text: String::new(),
      max_chars: 8,
  });
after: |
  ctx.system_keyboard.ask(TextAsk::new("Name", 8));
find: ["TextAsk {"]
```

Breaking: shuyi-ui: `grid::MapPicture::painted` takes the tile's size and the map's size in tiles as a `&Grid`, not as two pairs a call could swap.

```migration
since: 0.1.0
what: A map picture painted by hand takes its two sizes from a Grid, which names them.
old: MapPicture::painted((i32, i32), (i32, i32), ConsoleSpec, Cell, paint)
new: MapPicture::painted(&Grid, ConsoleSpec, Cell, paint)
before: |
  shuyi_ui::grid::MapPicture::painted(tile, scene.size, ctx.console, blank, paint);
after: |
  let grid = Grid::top_down(scene.origin, tile).with_tiles(scene.size);
  shuyi_ui::grid::MapPicture::painted(&grid, ctx.console, blank, paint);
find: ["MapPicture::painted(tile, scene.size"]
```

Breaking: shuyi-ui: `GameData::focus_row` and `Ctx::focus_row` return nothing (they returned whether the hook painted anything, which nothing read), and so do `toy::FocusRowHook` and `toy::marked_focus`.

```migration
since: 0.1.0
what: A game's focused-row hook returns nothing, since the engine paints its bar before it asks and no answer could change what it paints.
old: fn focus_row(&Ctx<Self>, &mut GlyphBuffer, &FocusRow) -> bool
new: fn focus_row(&Ctx<Self>, &mut GlyphBuffer, &FocusRow)
before: |
  fn focus_row(ctx: &Ctx<Self>, buf: &mut GlyphBuffer, row: &FocusRow) -> bool {
      frames::behind(ctx, buf, row.cells);
      true
  }
after: |
  fn focus_row(ctx: &Ctx<Self>, buf: &mut GlyphBuffer, row: &FocusRow) {
      frames::behind(ctx, buf, row.cells);
  }
find: ["FocusRow) -> bool"]
```

```migration
since: 0.1.0
what: Ctx::focus_row returns nothing; at its pin the game calls it nowhere, so no call of its reads the answer.
old: Ctx::focus_row(&self, &mut GlyphBuffer, &FocusRow) -> bool
new: Ctx::focus_row(&self, &mut GlyphBuffer, &FocusRow)
before: |
  let painted = ctx.focus_row(buf, &row);
after: |
  ctx.focus_row(buf, &row);
```
