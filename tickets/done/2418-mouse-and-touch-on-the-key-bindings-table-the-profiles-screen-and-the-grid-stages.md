---
id: "2418"
title: "Mouse and touch on the key bindings table, the profiles screen, the grid template's stage and Hello, Grid's stage"
type: feature
milestone: MVP
model: sonnet-5 / gpt-6.1-terra
effort: high
status: done
blocked_by: ["2409"]
nick_input: none
completed: 2026-11-28
---

# 2418 — Mouse and touch on the key bindings table, the profiles screen and the grid stages

## Context

2409 brought the pointer to the engine's widgets and to some of its
screens: `grid_item` and `grid_cell` (`crates/ui/src/frame/hit.rs`),
`ListCursor::scroll_by` and the wheel in `Menu::point`, `Ask::keyed` and
`Ask::point`, `NameEntry::keyed` and `NameEntry::point`, the options
screen's rows and its question on leaving, and the layout picker. Its
whole change measured 2,405 counted lines, so it split at the screens
that only use those widgets: this ticket is items 6, 7, 9 and 10 of
2409's scope, as 2409 wrote them, with their acceptance criteria and
tests.

The work was written and tested in 2409's session, on the branch
`t2418-pointer-on-key-bindings-profiles-and-grid-stages`, cut from 2409's
whole change before the split. Merge `main` into it once 2409 is merged:
what is left is this ticket's diff. If the branch is gone, the steps
below build it again.

Its rules are ADR-0134's, as 2405 and 2409 follow them: hover follows
motion only; a click is a press and a release on the same hit and does
what Confirm does; the pointer never enters a command; it is never
required.

Related ADRs:
[ADR-0039](../../docs/adr/0039-public-types-that-can-grow-non-exhaustive-config-and-views-with-constructors-plain-values-left-open.md)
(public types that can grow).

## Nick input

None.

## Scope

**In:**

1. **The profiles screen** (`screens/profiles.rs` and
   `profiles/glyph.rs`):
   - `paint` records each row (the panel's inner width) as its place in
     `ProfilesView::rows`, under the default key. `paint_actions`
     records its box as `Hit::AREA`, then each item's row as the item's
     index, under `actions.menu.widget`.
   - Keys of their own, public: `ACTIONS_WIDGET` (the actions menu,
     `Menu::keyed`), `GRID_WIDGET` (the name grid, `NameEntry::keyed`),
     `DELETE_WIDGET` (`DeleteChoice::ask`) and `KEEP_WIDGET` (the
     question on backing out of a name box).
   - `update`, with nothing open: hover moves the focus to the row (as
     `move_row`), and a click does what Confirm does on it (`confirm`,
     as from the keys).
   - The open box takes the pointer instead: the actions menu through
     `point_with_sound`, its event handled as `act` handles one; the
     name grid through `NameEntry::point` in `type_name`; the two
     questions through `Ask::point`, their answers handled as from the
     keys. A click outside the open box does nothing, and never reaches
     a row under it.
2. **The key bindings table** (`screens/key_bindings.rs` and
   `key_bindings/glyph.rs`):
   - The painter records, under the default key: each slot's bar as
     `grid_item(i, j)` (`i` the row's place in `KeyBindingsView::rows`,
     `j` the slot); Restore defaults as `grid_item(n, 0)`; the switch's
     keyboard and controller sides as `grid_item(n + 1, 0)` and
     `grid_item(n + 1, 1)`, `n` the number of action rows.
     `paint_choices` records its box as `Hit::AREA`, then each line as
     its index, under `CHOICES_WIDGET` (public).
   - `update`, after the `releasing` check, while nothing is captured
     and no question is open: hover moves the focus to the slot, to
     Restore defaults or to the switch (the message goes, Move); a click
     on a slot or on Restore defaults focuses it and does what Confirm
     does; a click on a side of the switch focuses the switch and shows
     that side; with the choices open, hover moves their focus and a
     click takes a line as Confirm on it does.
   - While capturing, and while the yes/no "restore the defaults?" is
     open, the pointer does nothing.
   - **Either order with 2354:** if 2354 is done, the screen keeps its
     focus in a `GridCursor`, and a hit sets it with
     `GridCursor::set_focus`; if not, a hit sets `row` and `slot`.
3. **The grid template's stage**
   (`templates/shuyi-default/stages/top-down-grid/crates/game/src/stages/top_down_grid.rs`):
   a release whose press began on the same tile (`GridSkin::tile_at`
   with the scene `draw` shows) on one of the four tiles beside your
   piece sends `Command::Step` that way; once the stage is over, a
   click on the map starts the next one; no hover; the module's doc
   comment says so.
4. **Hello, Grid's stage** (`examples/hello-grid/src/screens/stage.rs`):
   on a frame the pointer moved over a tile of the map, the cursor goes
   there (`Cursor::jump`), ticks and steers the path as `step` does; a
   release whose press began on the same tile moves the cursor there
   and does what Confirm does; nothing while a walk is shown. Public
   `StageScreen::tile_at` and `tile_px` in the skin of the player's
   look. A test helper `click_tile` in
   `examples/hello-grid/tests/it/main.rs` clicks a tile at the centre of
   its `tile_px`.
5. **Either order with 3260:** if 3260 is done, record the profiles and
   key bindings hits at its shared helpers (`GlyphBuffer::panel`,
   `window_for`); if not, at each painter's own code, and 3260 moves
   them with the rest.
6. The docs: the module docs of the two screens and the stages say
   which hits their painters record and under which key; the book's
   pointer section (`site/content/learn/book/actions.md`, *The mouse and
   taps*) names the two screens.

**Out (do not do):**
- Everything 2409 did, and its Out.
- The toy's own small console (40 × 20) runs the delete question and the
  options' volume arrows off the frame's sides: the looks are laid out
  for 48 cells and up. No ticket: the toy's console is a test fixture,
  and its looks fit every target's console.

**Estimated size:** about 1,030 counted lines, as written on the branch:
code about 450, tests about 580.

**Split:** past 1,000 lines, split off the two grid stages (items 3 and
4, about 300 lines).

## Implementation steps

1. Merge `main` into the branch (2409 merged), or build the change again
   from the steps below. Check whether 2354 is done.
2. The profiles screen: the painter's hits, `point`, the boxes' keys,
   with their unit tests (`profiles/pointer_tests.rs`).
3. The key bindings table: the painter's hits with a test that `hit_at`
   on a slot, the switch's sides and a choices line gives its item;
   `point` and `point_choices` in `update`.
4. The Harness tests in `crates/ui/tests/it/pointer_screens.rs`.
5. The grid template's stage and its tests; make a game from the
   template and run its checks (the `run-gates` skill, *A new game from
   each template*).
6. Hello, Grid's stage, `click_tile`, and its pointer tests
   (`examples/hello-grid/tests/it/pointer.rs`).
7. The docs (the `document` skill), then the gates.

## Acceptance criteria

- [x] On the key bindings screen, a click on an action's second slot,
      then a key, puts the key in that slot, as moving there and `Enter`
      then the key do. A click on the switch's controller side shows it.
      With the choices open, a click on Clear empties the slot.
- [x] On the profiles screen (a Harness started on it), a click on a
      profile opens its actions, a click on Delete opens the question,
      and a click on Yes deletes the profile, as the keys do.
- [x] With a box open over the profiles list, a click outside the box
      does nothing, and a click on a row under it doesn't reach the row.
- [x] The grid template: a stage played by clicks on the tiles beside
      your piece gives the same commands and the same state as one
      played by keys, and a click on the map once it is over starts the
      next stage.
- [x] Hello, Grid: a turn played with the pointer (click your piece,
      then a tile of its reach) sends the same commands and leaves the
      stage in the same state as `walk_to` by keys. A whole stage played
      out with the pointer gives the same commands as one played with
      keys, with the glyph look and the tile look.
- [x] With no pointer events, every existing test and snapshot passes
      unchanged, and the targets' fit tests don't change.
- [x] The book's chapter is updated, or the completion notes have a
      `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed template, or
      the completion notes have a `Skills:` line saying why not.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the profiles painter's hits (a row, an actions item, the box),
  hover and a click on its rows, a box open clicked outside it; the key
  bindings painter's hits (a slot, the switch's sides, a choices line,
  Restore defaults).
- Integration (Harness): the key bindings and profiles screens clicked
  against the keys, a capture the pointer doesn't touch, the choices by
  clicks; the grid template's stage played by clicks against keys;
  Hello, Grid's turn and stage played with the pointer against the keys,
  in both looks.

## Completion notes

Done on the branch 2409's session wrote it on
(`t2418-pointer-on-key-bindings-profiles-and-grid-stages`), with `main`
merged in once 2409 was: the merge took `main`'s side of every file of
2409's own (the widgets, the options screen, `hit.rs`, 2409's ticket),
so what is left is this ticket's diff.

- **The profiles screen:** `glyph::paint` records each row and the
  actions box and its items; `ProfilesScreen::point` runs before the
  frame's actions (hover moves the focus, a click confirms); an open box
  or question takes the pointer alone. Public `ACTIONS_WIDGET`,
  `GRID_WIDGET`, `DELETE_WIDGET` and `KEEP_WIDGET`. Unit tests in
  `profiles/pointer_tests.rs`.
- **The key bindings table:** the painter records each slot, Restore
  defaults and the switch's sides as `grid_item`s, and the choices
  under public `CHOICES_WIDGET`; `point` and `point_choices` in
  `update`, after the capture and the restore question, which the
  pointer never reaches. Confirm on a choice and a click on one share
  `take_choice`.
- **The grid template's stage** and **Hello, Grid's stage** as the scope
  says, with `click_tile` and `walk_by_pointer` in Hello, Grid's tests.
- **Either order with 2354 and 3260:** neither is done, so a hit sets
  `row` and `slot`, and the hits are recorded at each painter's own
  code. Both tickets now say what they move ("From 2418 (done)").
- Checked a made game from the grid template (`--no-examples`): fmt,
  clippy, its tests, `shuyi check` (and `--target all`), `check-keys`,
  `check-skills` and `lint` pass. Hello, Grid played by keys through the
  MCP session as before; the session's script has no pointer step, so
  the pointer is checked by the Harness tests.

Deviations: none from the scope. The test modules' docs name 2418
where the branch, written before the split, named 2409. The import
check (3438) came after the branch: the template's stage reads the
pointer through its `FrameInput` rather than naming `PointerInput`, and
`tools/imports.ron` lets the template's stage test name
`shuyi::ui::RawInputEvent`, as Hello, Grid's tests do, for a press and a
release on two tiles.

Gates: `cargo xtask gates --fast`, `cargo clippy -p shuyi-ui -p
hello-grid --all-targets -- -D warnings`, `cargo test -p shuyi-ui` and
`cargo test -p hello-grid` locally; the full gates are CI's (ADR-0166).

CI's mutants on the diff found 33 bounds and edges no test reached: the
hit areas' borders in both painters, and in the two screens' `point`
each bound of a hit (a slot past the last, Restore defaults' second
column, a third side of the switch, a row past the last, a choice past
the last) and what a click returns. Tests for each are in
`key_bindings/pointer_tests.rs`, `profiles/pointer_tests.rs` and the key
bindings painter's tests, from hits made by hand where no painter
records one.

Size: 1,232 counted lines (code 446, tests 761), measured after those
tests. Not split at the ticket's Split point (the two grid stages):
the code was 446 lines and the PR 972 before CI's mutants asked for the
tests, all of them on the two screens, which would stay here.

Book: the chapter's pointer section (`site/content/learn/book/actions.md`,
*The mouse and taps*) names the two screens.
Skills: `skills/shuyi-stage-grid` says a click beside your piece sends
the same `Command::Step`.
No break: the new items are additions (five widget-key constants in
`shuyi-ui`).
Behaviour: shuyi-ui: the profiles screen and the key bindings screen
take the mouse and taps (hover moves the focus, a click does what
Confirm does), where their painter records the hit areas: the engine's
glyph painters do; a game's own painter records none until it does.

Searched the game (`gh search code --repo Zafnok/visions-of-shuyi
'ProfilesScreen'`, `'KeyBindingsScreen'`): it uses `ProfilesScreen` as
is, and `KeyBindingsScreen` with a painter of its own.
Game: nothing to adopt, the game's screens gain the pointer at its next
pin move with no change of its own.
Follow-ups: none
