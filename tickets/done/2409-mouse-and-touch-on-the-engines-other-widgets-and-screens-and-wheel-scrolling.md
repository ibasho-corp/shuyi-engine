---
id: "2409"
title: "Mouse and touch on the engine's other widgets and screens, and wheel scrolling: questions, the options rows, the name grid and the layout picker"
type: feature
milestone: MVP
model: sonnet-5 / gpt-6.1-terra
effort: high
status: done
blocked_by: ["2405"]
nick_input: none
completed: 2026-11-28
---

# 2409 — Mouse and touch on the engine's other widgets, and the wheel

## Context

2405 (done) brought the pointer to turn games and to the engine's
menus:

- pointer events at the platform boundary (`RawInputEvent`'s
  `PointerMoved`, `PointerLeft`, `PointerDown`, `PointerUp` and
  `Wheel`). `shuyi-app` sends them from the mouse and touches (2413,
  done). This ticket's tests drive the pointer
  through the Harness;
- hit areas a painter records in the frame
  (`crates/ui/src/frame/hit.rs`: `WidgetKey`, `Hit`, `Hit::AREA`, and
  `GlyphBuffer::hit`, `hit_cells` and `hit_at`), the top screen's only;
- `PointerInput` on `FrameInput` (`at`, `moved`, `pressed`, `released`,
  `down_at`, `over`, `clicked`, `wheel`);
- the menu: `Menu::keyed`, `Menu::point` and `point_with_sound`, and
  the hits `menu::glyph::paint` records;
- grid maps: `Projection::tile_at`, `Grid::tile_at_px` and
  `GridSkin::tile_at` (`crates/ui/src/grid/layout.rs` and `skin.rs`);
- the Harness's `point`, `click`, `click_text`, `wheel` and
  `leave_pointer`.

Its ADR (ADR-0134) sets the rules this ticket follows: hover follows
motion only; a click is a press and a release on the same hit and does
what Confirm does; a touch is a pointer with no hover; the pointer
never enters a command; and it is never required.

2405 left the engine's other widgets and the wheel out, and named this
ticket in its Out. Its split valve (step 9) also moved Hello, Grid's
stage here (item 10). With 2405 done, these still take no pointer:

- Hello, Grid's stage (`examples/hello-grid/src/screens/stage.rs`): the
  cursor moves with the keys only.

- `Ask` (`crates/ui/src/widgets/ask.rs`), the question over a screen.
  Its painter (`ask/glyph.rs`, `paint`) draws its answers in a line and
  records nothing. The options, profiles and key bindings screens open
  one.
- The options screen's rows (`crates/ui/src/screens/options.rs`,
  painted by `options/glyph.rs`, `paint_row`), with the `◄` and `►`
  round a focused value the cursor changes.
- The profiles screen (`crates/ui/src/screens/profiles.rs`): its list
  (`profiles/glyph.rs`, `paint_row`), and its actions menu, which
  `paint_actions` paints from the `MenuView` itself, not through
  `menu::glyph::paint`, so 2405's menu hits don't reach it.
- The name grid, `NameEntry` (`crates/ui/src/widgets/name_entry.rs`,
  painted by `name_entry/glyph.rs`, `paint_grid`).
- The key bindings table (`crates/ui/src/screens/key_bindings.rs`,
  painted by `key_bindings/glyph.rs`): its slots, Restore defaults, the
  keyboard / controller switch and the controller side's choices.
- The layout picker (`crates/ui/src/screens/layout_picker.rs`). Its
  painter (`layout_picker/glyph.rs`) draws one panel per layout and no
  `MenuView`, so the screen's `Menu`, which is never drawn, gets no
  hits.
- The grid template's stage (`templates/grid/crates/game/src/stage.rs`):
  each direction key sends `Command::Step`, and nothing reads the
  pointer.
- The wheel: 2405 reads it into `PointerInput::wheel`, and nothing uses
  it. `ListCursor` (`crates/ui/src/widgets/list.rs`) moves its window
  only with the focus; done 2307 left "Pointer or wheel scrolling
  (1121)" out.

No engine list scrolls today. The options and profiles panels grow to
fit their rows (`panel` in `options/glyph.rs` and in
`profiles/glyph.rs`; at most `MAX_PROFILES` profiles), the key bindings
panel reaches down to the message, and no engine menu calls
`Menu::showing`. So the wheel reaches a `Menu` a game shows with fewer
rows than it has, and a game's own list through the new
`ListCursor::scroll_by`.

**Who uses it.** Every game played with a mouse on a PC or the web, and
with taps on a phone's browser (2407, parked): a card game's "Discard
this card? Keep · Discard", a farming game's shop list scrolled with
the wheel, a puzzle game's options, a player's name spelled by taps.
The hits each painter records also give the accessibility tree its
bounds (2322, parked) when it lands.

Related ADRs:
[ADR-0025](../../docs/adr/0025-controls-fit-screens-declare-actions-targets-have-button-tables-and-the-harness-holds-back-the-rest.md)
(controls fit),
[ADR-0038](../../docs/adr/0038-the-public-api-gate-a-listing-diff-and-semver-checks-on-every-pr-and-a-breaking-line-for-each-break.md)
(the `Breaking:` line) and
[ADR-0039](../../docs/adr/0039-public-types-that-can-grow-non-exhaustive-config-and-views-with-constructors-plain-values-left-open.md)
(public types that can grow).

## Nick input

None.

## Scope

**In:**

1. **Grid items** (`crates/ui/src/frame/hit.rs`, `no_std`):
   - `grid_item(row: usize, col: usize) -> u32`: the item of a cell in
     a widget of rows and columns, the row in the high 16 bits and the
     column in the low 16;
   - `grid_cell(item: u32) -> Option<(usize, usize)>`: its inverse,
     `None` for `Hit::AREA`.

   The name grid, the key bindings table and the options rows use
   them, and so can a game's grid of cells.
2. **The wheel scrolls** (`crates/ui/src/widgets/list.rs` and
   `menu.rs`):
   - `ListCursor::scroll_by(&mut self, rows: i32, rows_shown: usize,
     enabled: impl Fn(usize) -> bool) -> bool`. A positive `rows`
     shows later rows, a negative one earlier rows. It does nothing and
     gives `false` for 0 rows, or for a list that fits in `rows_shown`.
     - Under `Scroll::KeepInView` the window's first row moves by
       `rows`, clamped as `window` clamps it. If the focus is now
       outside the window, it moves to the nearest row inside it that
       `enabled` accepts: the window's first such row when the window
       moved down, its last when it moved up. If the window holds no
       such row, nothing moves. It gives whether the window or the
       focus moved. The next `window(rows_shown)` gives the moved
       window.
     - Under `Scroll::Centered` the focus steps `rows` rows that way,
       one `step(forward, false, enabled)` at a time, stopping at the
       ends, and the window follows it as `window` places it. It gives
       whether the focus moved.
   - `Menu::point` (2405) takes the wheel. On a frame with `wheel` not
     0 and the pointer over this menu (`over` holds its key), a menu
     `showing` fewer rows than it has calls `scroll_by(-wheel, rows,
     ..)` with the rows its focus may stop on. A notch away from the
     player (a positive `wheel`) shows earlier rows, as in a browser.
     `point_with_sound` plays Move when the focus moved. A menu that
     shows all its rows ignores the wheel.
3. **`Ask` takes the pointer** (`widgets/ask.rs`, `ask/view.rs` and
   `ask/glyph.rs`):
   - `Ask::keyed(self, widget: WidgetKey) -> Self`, and `AskView`
     gains `widget: WidgetKey`, which `view` sets. A screen gives each
     question a key other than its rows'.
   - `glyph::paint` records the box as `Hit::AREA`, then each answer
     (its name and the space either side) as its index, under
     `view.widget`.
   - `Ask::point<V>(&mut self, pointer: Option<&PointerInput>, audio:
     &mut AudioQueue<V>) -> Option<T>`:
     - on a frame the pointer `moved` over an answer of this question,
       the focus goes there, with Move when it moved;
     - a click on an answer moves the focus there and gives that
       answer, as Confirm does. Its sound stays the screen's, as for
       `handle`;
     - a click anywhere else gives nothing: a question is closed by
       its answers or by Cancel.
   - A yes/no (`Ask::yes_no`) shows no answers, only the line naming
     its keys. It records only its box and ignores the pointer.
4. **`NameEntry` takes the pointer** (`widgets/name_entry.rs` and
   `name_entry/glyph.rs`):
   - `NameEntry::keyed(self, widget: WidgetKey) -> Self`, and
     `GridView` gains `widget: WidgetKey`, which `view` sets.
   - `paint_grid` records its box as `Hit::AREA`, then each cell (its
     label and the space either side) as `grid_item(row, col)`, under
     `grid.widget`.
   - `NameEntry::point<G: GameData>(&mut self, pointer:
     Option<&PointerInput>, ctx: &mut Ctx<G>) -> NameEvent`: hover
     moves the focus to the cell, with Move when it moved; a click on a
     cell moves the focus there and does what Confirm does on it
     (`confirm`: a letter, a space, Delete or Done, with their sounds).
   - The typing box (`NameBox`) takes no pointer: it is typed.
   - **Either order with 2354:** if 2354 is done, `NameEntry` keeps its
     focus in a `GridCursor`, and a hit sets it with
     `GridCursor::set_focus`; if not, a hit sets `NameEntry`'s own `at`,
     and 2354 carries the pointer onto `GridCursor` when it moves
     `NameEntry` (its Out says so).
   - **Either order with 2346:** if 2346 is done, the grid shows one
     page at a time, with a Page cell. Each page's cells and its Page
     cell record their hits as the other cells do, and a click on Page
     turns the page as Confirm does, with a unit test in the toy's
     debug language (two pages). If not, nothing to do: 2346's new
     cells take the pointer as the other cells do (its Out says so).
5. **The options screen** (`screens/options.rs` and `options/glyph.rs`):
   - `paint_row` records, under the default key, the row (the panel's
     inner width) as `grid_item(i, 0)`, `i` its place in
     `OptionsView::rows`, then the `◄` and `►`, when they are shown, as
     `grid_item(i, 1)` and `grid_item(i, 2)`.
   - `update` reads the pointer before the frame's actions, while no
     box or question is open:
     - hover moves the focus to the row, as `move_row` does (the
       message goes, Move);
     - a click on a row focuses it and does what Confirm does there
       (`confirm`, as from the keys, not a controller);
     - a click on `◄` or `►` does what Left or Right does (`change`).
   - The question asked on leaving (`LeaveChoice::ask`) is keyed and
     takes the pointer through `Ask::point`. Its answer is handled as
     `answer_leave` handles one from the keys. The yes/no questions and
     the volume box take none.
   - A click that opens a box, a question or a screen ends the frame's
     input, as a Confirm key does.
6. **The profiles screen** (`screens/profiles.rs` and
   `profiles/glyph.rs`):
   - `paint_row` records each row (the panel's inner width) as its
     place in `ProfilesView::rows`, under the default key.
     `paint_actions` records its box as `Hit::AREA`, then each item's
     row as the item's index, under `actions.menu.widget`.
   - `update`, with nothing open: hover moves the focus to the row (as
     `move_row`), and a click does what Confirm does on it (`confirm`).
   - The open box takes the pointer instead, each under its own key:
     - the actions menu is `Menu::keyed` and takes it through
       `point_with_sound`; its event is handled as `act` handles one
       from the keys;
     - the name grid is keyed and takes it through `NameEntry::point`;
       its event is handled as `type_name` handles one;
     - the two questions (`DeleteChoice::ask`, and the one on backing
       out of a name box) are keyed and take it through `Ask::point`.

     A click outside the open box does nothing, and never reaches a
     row under it.
7. **The key bindings table** (`screens/key_bindings.rs` and
   `key_bindings/glyph.rs`):
   - The painter records, under the default key:
     - each slot's bar as `grid_item(i, j)`, `i` the row's place in
       `KeyBindingsView::rows` (the screen's `row`) and `j` the slot;
     - Restore defaults as `grid_item(n, 0)`, and the switch's
       keyboard and controller sides as `grid_item(n + 1, 0)` and
       `grid_item(n + 1, 1)`, `n` the number of action rows: the
       screen's `restore_row` and `switch_row`.

     `paint_choices` records its box as `Hit::AREA`, then each line as
     its index, under a key of its own.
   - `update`, after the `releasing` check, while nothing is captured
     and no question is open:
     - hover moves the focus to the slot, to Restore defaults or to the
       switch (the message goes, Move);
     - a click on a slot or on Restore defaults focuses it and does
       what Confirm does (`confirm`: a capture, the choices, or the
       question);
     - a click on a side of the switch focuses the switch and shows
       that side (`show`);
     - with the choices open, hover moves their focus and a click takes
       a line, as Confirm on it does (`answer_choice`).
   - While capturing, and while the yes/no "restore the defaults?" is
     open, the pointer does nothing: the slot waits for a key or a
     button, and the question for its keys.
   - **Either order with 2354:** if 2354 is done, the screen keeps its
     focus in a `GridCursor`, and a hit sets it with
     `GridCursor::set_focus` (the switch is one cell there, so a side's
     hit focuses that cell, then shows the side); if not, a hit sets
     `row` and `slot`, and 2354 carries the pointer onto `GridCursor`
     when it moves the screen (its Out says so).
8. **The layout picker** (`screens/layout_picker.rs` and
   `layout_picker/glyph.rs`): `paint` records each layout's panel as
   its index, under the default key, which is the key of the screen's
   `Menu`. `update` calls `self.menu.point_with_sound(input.pointer(),
   &mut ctx.audio)` before the keys and handles its event as theirs:
   hover focuses a panel, and a click chooses its layout.
9. **The grid template's stage**
   (`templates/grid/crates/game/src/stage.rs`), by 2405's rule that the
   pointer sends only the command a key would also send:
   - a release whose press began on the same tile (`down_at` and `at`
     give the same tile through `GLYPHS.tile_at(&scene, AREA, px)`,
     with the scene `draw` shows) on one of the four tiles beside your
     piece sends `Command::Step` that way, as that direction's key
     does. A click on any other tile does nothing;
   - once the stage is over, a click on the map does what Confirm does
     (the next stage);
   - no hover: the stage has no cursor;
   - the module's doc comment says so.
10. **Hello, Grid's stage. From 2405 (done):** its step 9 moved the
    stage here (its completion notes say so), with its item 7 stage
    bullets, their tests and its Hello, Grid acceptance criterion.
    `GridSkin::tile_at` and its property test landed in 2405. The stage
    (`examples/hello-grid/src/screens/stage.rs`) uses `tile_at` with the
    skin of the player's look (`with_skin`), after the walk check in
    `update`, where the actions are read:
    - on a frame the pointer moved over a drawn tile on the map, the
      cursor goes there (`Cursor::jump`), ticks as `step` does, and
      steers the path as `step` does (`steer` already takes a jump);
    - a release whose press began on the same tile (`down_at` and `at`
      give the same tile) moves the cursor there and does what Confirm
      does (`confirm`);
    - nothing while a walk is shown, as for the keys;
    - the rule (ADR-0134): the pointer never enters a command. Only the
      command a key would also send (`Command::Move`) reaches the
      rules, so a run played with the pointer and one played with keys
      give the same record.

    A test helper in `examples/hello-grid/tests/it/main.rs` clicks a
    tile at the centre of its `tile_px` in the look's skin
    (`map::GLYPHS` or the game's `sprite_skin()`), beside `walk_to`.
11. **Either order with 2759** (parked, the inventory grid of shapes):
    if 2759 is done, its grid widget already takes the pointer (2405
    was done first): its painter's cell items move onto `grid_item(row,
    col)` under its key, with a test that `hit_at` on a cell's pixel
    gives `grid_item` of that cell, and its click tests pass unchanged;
    if not, nothing to do (2759 uses `grid_item` and takes the pointer
    itself, as its clause with 2409 says).
12. **Either order with 3230:** if 3230 is done, `Ask`'s and
    `NameEntry`'s `Widget::handle` pass `WidgetInput::pointer` to
    `Ask::point` and `NameEntry::point`, and their `Widget::key`
    returns the key `keyed` sets, with a test each; if not, nothing to
    do (3230 routes them when it lands, its clause says so).
13. **Either order with 3234:** if 3234 is done, put the pointer on its
    `Toggle`, `Choice` and `Slider` widgets, which the options rows now
    draw, instead of on the rows; if not, nothing to do (3234 moves this
    ticket's row pointer handling into the widgets).
14. **Never required.** Every widget and screen here takes the same keys
    as before. No action is bound to the pointer, so `controls_fit`
    (`crates/ui/src/input/fit.rs`) and every target's fit test don't
    change.
15. **Public types** (ADR-0039): the new functions and methods are
    additive. **From 2082 (done):** `AskView` and `GridView` are
    already `#[non_exhaustive]`, built with `AskView::new(text,
    answers)` and `GridView::new(title, spelled, rows, focus)`; their
    new fields start empty in `new`. A painter whose signature changes
    is a new function beside the old one.
16. No new dependency.

**For the game:** additive. `AskView` and `GridView` gain a field
(**from 2082 (done):** both are `#[non_exhaustive]`), and the game's
screens behave as before with no pointer.

**Out (do not do):**
- The pointer on the typing box (`NameBox`), on the options' volume box
  and on a yes/no question: keys answer them.
- The wheel on a list that shows every row: it does nothing. The
  options, profiles and key bindings screens don't scroll, so the
  wheel does nothing there.
- Scroll bars and a click on a scroll mark (`▲`, `▼`): 3234, whose
  scroll panel shows the marks and sends a bar the pointer drags to
  3233. Dragging, and drag and drop (the volume bar among them): 3233,
  which waits for this ticket.
- Mouse buttons other than the primary: 2415. The pointer as a game
  action, and the pointer in `TickInput`: 1121 (parked).
- Swipes and several touches at once: 2407 (parked).
- Hello, Grid's title and end menus, the debug menu and the toy's
  lobby: 2405 did them.
- The toy's grid screen (`crates/ui/src/toy/grid.rs`), which 2405 also
  left out: Hello, Grid shows the grid part.
- `shuyi-app` reading the real mouse and touches, and trying the
  desktop and web builds by hand: 2413 (done).
- Moving the focus between widgets of one screen: on each screen here
  one widget takes the input at a time.
- A new ADR: these are 2405's rules applied to more widgets.

**Either order with 3260:** if 3260 is done, paint through
`GlyphBuffer::panel`, `bar_label`, `Rect::centred_in` and `window_for`
rather than at each screen's own copy. If not, change the sites as
planned, and 3260 moves them onto the helpers.

## Implementation steps

1. Read 2405 as it landed: its ADR, `frame/hit.rs`, `input/pointer.rs`,
   `Menu::point`, `GridSkin::tile_at`, the Harness helpers, and its
   completion notes. Read `widgets/list.rs`, `ask.rs` and
   `name_entry.rs` with their painters, the four screens with their
   painters and tests, `crates/ui/tests/it/screens.rs`, the grid
   template's `stage.rs` and `tests/it/main.rs`, and Hello, Grid's
   `screens/stage.rs`, `skin.rs` and `tests/it/main.rs`. Check whether
   2354, 2346, 2759, 3230 and 3234 are done.
2. Write `grid_item` and `grid_cell`, with their test.
3. Write `ListCursor::scroll_by` with its unit and property tests, then
   the wheel in `Menu::point`.
4. `Ask`: `keyed`, `AskView::widget` and `AskView::new`, the painter's
   hits and `point`, with their tests. Then `NameEntry` the same way.
5. The options screen, the profiles screen, the key bindings table and
   the layout picker, one at a time: the painter's hits with a test
   that `hit_at` on a pixel gives the item, then `update`, then the
   Harness test.
6. The grid template's stage and its tests. Make a game from the
   template and run its checks, as the `run-gates` skill's "A new game
   from each template" says (`templates/` isn't in the workspace).
   Then Hello, Grid's stage (item 10) and its pointer tests, with the
   tile-clicking helper.
7. The docs (the `document` skill): the module docs of `ask`,
   `name_entry` and `list`, and of the four screens, say which hits
   their glyph painters record and under which key, so a game's own
   painter (`painted_by`) records the same.
8. Run the gates.

## Acceptance criteria

- [x] `ListCursor::scroll_by`: under `KeepInView` one notch moves the
      window one row and the focus follows into it when the window
      leaves it; under `Centred` the focus steps; a list that fits
      gives `false`.
- [x] A `Menu` showing 3 of its 10 rows scrolls one row a notch with
      the pointer over it, and not with the pointer over another widget
      or with no pointer.
- [x] In the toy, through the Harness, from a click on the lobby's
      Options row: a click on the Colors row changes it as `Enter` on
      it does; a click on `►` of the focused music volume raises it by
      `VOLUME_STEP` (clicked on a 100 × 32 frame in the options' unit
      tests: on the toy's 40-cell console the `►` is past the frame's
      edge); leaving with a change and clicking Keep keeps it. The
      settings and the sounds are those the keys give.
- [x] A click on the options' layout row, then on the second layout's
      panel, leaves the second layout in use, as `Down Enter` in the
      picker does.
- [ ] ~~On the key bindings screen, a click on an action's second slot,
      then a key, puts the key in that slot, as moving there and
      `Enter` then the key do. A click on the switch's controller side
      shows it.~~ (not done: moved to 2418)
- [ ] ~~On the profiles screen (a Harness started on it), a click on a
      profile opens its actions, a click on Delete opens the question,
      and a click on Yes deletes the profile, as the keys do.~~ (not done: moved to 2418)
- [x] A still pointer never takes a focus back from the keys: with the
      pointer still over an answer, a row or a cell, a key moves the
      focus and it stays there (for `Ask`, `NameEntry` and the options
      rows).
- [ ] ~~With a box open over the profiles list, a click outside the box
      does nothing, and a click on a row under it doesn't reach the
      row.~~ (not done: moved to 2418)
- [x] "Al" spelled by clicks on A, l and Done gives `NameEvent::Done`
      with the name "Al".
- [ ] ~~The grid template: a stage played by clicks on the tiles beside
      your piece gives the same commands and the same state as one
      played by keys, and a click on the map once it is over starts the
      next stage.~~ (not done: moved to 2418)
- [ ] ~~Hello, Grid: a turn played with the pointer (click your piece,
      then a tile of its reach) sends the same commands and leaves the
      stage in the same state as `walk_to` by keys. A whole stage
      played out with the pointer gives the same commands as one played
      with keys, with the glyph look and the tile look.~~ (not done: moved to 2418)
- [x] With no pointer events, every existing test and snapshot passes
      unchanged, and the targets' fit tests don't change.
- [x] `shuyi-ui` still builds for `thumbv7em-none-eabihf`.
- [x] `cargo xtask api` reports no break of `AskView` or `GridView`.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit:
  - `grid_item` and `grid_cell` give each other back, and
    `grid_cell(Hit::AREA)` is `None`;
  - `scroll_by` under `KeepInView`: the window moves and stops at both
    ends, the focus follows in from either edge, it skips disabled
    rows, and a window of disabled rows moves nothing. Under
    `Centred`: steps, and stops at the ends. A list that fits, and 0
    rows, give `false`;
  - the wheel in `Menu::point`;
  - `Ask::point`: hover, a still pointer, a click on an answer, a click
    outside the box, a yes/no ignoring the pointer, and two questions
    told apart by their keys;
  - `NameEntry::point`: hover, a letter, Delete and Done clicked;
  - each painter's hits: `hit_at` on a pixel of an answer, a cell, an
    options row and its arrows, a profiles row, an actions item, a
    slot, the switch's sides, a choices line and a layout panel gives
    its key and item;
  - the profiles screen with a box open, clicked outside it.
- Property: after any `scroll_by` and then `window`, the focus is in the
  window and the window is in the list, for any length, scroll rule,
  rows shown, notches and disabled rows.
- Integration (Harness): the toy's options, layout picker, key bindings
  and profiles screens clicked against the keys; the grid template's
  stage played by clicks against keys; Hello, Grid's turn and stage
  played with the pointer against the keys, in both looks; the existing
  key-only tests unchanged.

## Completion notes

Done, split (see *Deviations*): items 1 to 5, 8, 11 to 16 here; items
6, 7, 9 and 10 moved to **2418**.

- `grid_item` and `grid_cell` (`crates/ui/src/frame/hit.rs`), exported
  from `shuyi_ui::frame`. The cell at both `u16::MAX` is `Hit::AREA`
  (documented): no widget has that many.
- `ListCursor::scroll_by`, with unit tests and a property test. A list
  that fits (`len <= rows_shown.max(1)`) and 0 rows give `false`.
  Under `KeepInView` it first asks for the window, so a cursor whose
  window was never asked for scrolls from the right place.
- The wheel in `Menu::point` (and so `point_with_sound`, which plays
  Move when the focus moved).
- `Ask::keyed`, `Ask::widget`, `Ask::point`, `AskView::widget`;
  `ask::glyph::paint` records the box and each answer. A yes/no records
  its box alone and ignores the pointer.
- `NameEntry::keyed`, `NameEntry::widget`, `NameEntry::point`,
  `GridView::widget`; `paint_grid` records the box and each cell as
  `grid_item(row, col)`.
- The options screen: `paint_row`'s hits (`grid_item(i, 0)` the row,
  `1` and `2` the arrows shown), `OptionsScreen::point` before the
  actions; the question on leaving is keyed `LEAVE_WIDGET` (public,
  `WidgetKey(1)`) and answered by `Ask::point` through the same code as
  the keys (`leave_with`). The yes/no questions and the volume box take
  no pointer.
- The layout picker: each panel is its index under the menu's key, and
  `update` hands the pointer to `point_with_sound` before the keys.
- Tests: unit tests beside each widget and screen
  (`*/pointer_tests.rs`), the painters' `hit_at` tests, and the Harness
  in `crates/ui/tests/it/pointer_screens.rs`.
- Docs: the module docs of `list`, `ask`, `name_entry`, the options
  screen and the layout picker, and their glyph painters, say which hits
  they record and under which key; the book's *The mouse and taps*
  (`site/content/learn/book/actions.md`) and the `shuyi-input` skill's
  rule 9.

**Deviations:**

- **Split.** The whole change measured 2,405 counted lines
  (`cargo xtask pr-size`), and the screens that only use the widgets can
  land apart. The profiles screen (item 6), the key bindings table
  (item 7), the grid template's stage (item 9) and Hello, Grid's stage
  (item 10), with their acceptance criteria and tests, are ticket 2418,
  written and tested in this session on the local branch
  `t2418-pointer-on-key-bindings-profiles-and-grid-stages`. This PR is
  1,500 counted lines, with the tests CI's diff mutants asked for.
- **The grid template moved** since the ticket was written (35 days
  old): it is the `top-down-grid` stage of `templates/shuyi-default`
  (`stages/top-down-grid/crates/game/src/stages/top_down_grid.rs`), not
  `templates/grid/crates/game/src/stage.rs`. 2418 names the new path.
- **The volume's `►` on the toy's console.** The toy's console is 40 ×
  20, and the options look is laid out for 48 cells and up, so a volume's
  `►` (and the bar's end) is past the frame's right edge there. The
  Harness test clicks the volume's `◄` and the Colors row's `►`; the
  options screen's unit tests click the volume's `►` on a 100 × 32
  frame. No ticket: the toy's console is a test fixture; every target's
  console fits the look.
- 2354, 2346, 2759, 3230 and 3234 are open, so their *if not* branches:
  a hit sets `NameEntry`'s own `at`, the grid has no pages, `grid_item`
  waits for 2759, the widgets' `handle` doesn't route the pointer yet,
  and the pointer is on the options rows. Each of those tickets now
  says, as **From 2409 (done)**, what it does with it; 3260's clause
  too.

Follow-ups: 2418

No break: `AskView` and `GridView` are `#[non_exhaustive]` and gain a
field `new` sets; every other change is a new item. Searched the game
(`gh search code --repo Zafnok/visions-of-shuyi` for `AskView`,
`GridView`, `LeaveChoice`, `point_with_sound`, `OptionsView`): it builds
its views with `new`, paints its own Playdate looks of the options and
profiles (no pointer there), and uses `LeaveChoice` only in its options
tests.

Behaviour: shuyi-ui: `Menu::point` and `point_with_sound` scroll a menu
`showing` fewer rows than it has by the wheel, with the pointer over it
(a notch away from the player shows earlier rows).

Behaviour: shuyi-ui: `LeaveChoice::ask()` is keyed `LEAVE_WIDGET`, so
its `AskView::widget` is `WidgetKey(1)`; a test comparing the options'
`leaving` view to one built with `AskView::new` sees that field differ.

Behaviour: shuyi-ui: the options screen and the layout picker take the
pointer, and `ask::glyph::paint`, `name_entry::glyph::paint_grid`,
`options::glyph::paint` and `layout_picker::glyph::paint` record hit
areas (`GlyphBuffer::hits`); snapshots don't show them.

Book: `site/content/learn/book/actions.md`, *The mouse and taps*: the
screens and widgets the pointer works on, `Ask::point` and the wheel.

Skills: `skills/shuyi-input/SKILL.md`, rule 9: `Ask::point`,
`NameEntry::point`, `ListCursor::scroll_by` and `grid_item`.
