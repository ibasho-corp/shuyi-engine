---
id: "3275"
title: "Ready-made overlays: a pause menu (Resume, back to the title) and a run's end (how it ended, Again, the title), opened on focus loss by the engine"
type: feature
milestone: After MVP
model: opus-5.5 / gpt-6.1-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-11-29
---

# 3275 — A ready-made pause menu and a run's end

## Context

Found by 2921's research (`docs/research/2921-where-snakes-lines-go.md`).
`examples/snake/src/screens.rs` writes two overlays most small games write
in the same shape, 127 code lines with their helpers:

- `Pause` with `PAUSE_ITEMS` (57): over the stage, "Paused", Resume or
  back to the title, Up and Down between them, Confirm to choose, Cancel
  to resume, its help line; it pops with a choice the stage reads in
  `uncovered`.
- `Over` (53): over the stage, a title saying how the run ended, a line
  with the score, Confirm to play again, Cancel for the title.
- `dialog` (11), the box both draw in, and `Then` (6), the choice they
  pop with.

And `lib.rs`'s `ON_SYSTEM` (5) pushes the pause menu when the window
loses focus during a run (3245's hook). A platformer, a shooter, a puzzle
with a timer, a brick breaker (2738), a maze chase (2776) all write these.
The engine has a `Menu` widget (`crates/ui/src/widgets/menu.rs`) and ready
screens of rows a game gives (`crates/ui/src/screens/`: options, key
bindings, profiles), but no pause menu and no end of a run.

## Nick input

None.

## Scope

**In:**
- In `crates/ui/src/screens/`, two overlays generic over the game's
  `GameData`, each a plain-data view and a glyph painting (as the other
  ready screens are), and with pointer input as the `Menu` widget has:
  - `PauseMenu`: a title and two items (Resume, back to the title) on
    the `Menu` widget; it pops with `RunChoice::Resume` or
    `RunChoice::Title`; Cancel resumes.
  - `RunOver`: a title text and lines the game gives (snake: `over.died`
    or `over.filled`, and its score line), Confirm pops with
    `RunChoice::Again`, Cancel with `RunChoice::Title`.
  - `RunChoice { Resume, Again, Title }`, read with
    `ScreenResult::take::<RunChoice>()` as `Then` is today.
- Their text keys are the engine's (`pause.title`, `pause.resume`,
  `pause.quit`, `pause.help`, `over.help`), the help lines naming the keys
  through the keymap (`AGENTS.md` rule 8).
- A system hook for the short path that opens the pause menu over a
  named screen on `SystemEvent::FocusLost` (`BasicGame::pause_on_focus_lost
  ("stage")` or a `SystemHook` the engine gives), replacing snake's
  `ON_SYSTEM`.
- `examples/snake` moved onto them: `Pause`, `PAUSE_ITEMS`, `dialog`,
  `Then`, `Over` and `ON_SYSTEM` go; its screen snapshots
  (`tests/it/snapshots/it__screens__*.snap`) may change only in the
  overlays' layout, which the PR shows.
- Public types per ADR-0039 and ADR-0151.

**Either order with 2351:** if 2351 is done, the overlays' English goes
in the engine's own `crates/ui/lang/en/ui.ron`, beneath the game's; if
not, the `blank` template's `files/en.ron` and snake's gain the keys, and
2351 moves them with the engine's other keys.

**Out (do not do):**
- A pause that keeps the screen below running (2367, parked).
- A high-score table (3054, parked).

**Estimated size:** about 900 lines (code 400, tests 300, docs 200).

## Implementation steps

1. `RunChoice`, `PauseMenu` with its view, painting and tests.
2. `RunOver` with its view, painting and tests.
3. The focus-loss hook, with a Harness test (a `FocusLost` over the named
   screen pushes the menu; over another screen, nothing).
4. Move snake onto them; its playthrough and screens tests pass.
5. The book's chapter on screens, and `skills/` where a skill writes a
   pause menu by hand (`grep -rln "pause" skills`).

## Acceptance criteria

- [x] `examples/snake/src/screens.rs` has no `Pause`, `Over`, `dialog` or
      `Then`, and `lib.rs` no `ON_SYSTEM`.
- [x] Each overlay has a Harness test of its choices and a snapshot.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Harness: each choice of each overlay pops with its `RunChoice`.
- Snapshot: each overlay's view and its glyph picture.
- Harness: the focus-loss hook.

## Completion notes

What was done:

- `shuyi_ui::screens::run`: `RunChoice { Resume, Again, Title }`
  (`#[non_exhaustive]`), `PauseMenu` and `RunOver`, each an overlay with
  its choices on the `Menu` widget (keys and the pointer, with the menu's
  sounds), a plain-data view (`PauseMenuView`, `RunOverView`, kind 3 of
  ADR-0039) and a glyph painting (`glyph::paint_pause`,
  `glyph::paint_over`: a box in the middle of the console with the title,
  the lines, the menu's own box and the help line). Their text keys are
  constants of the module; the help lines name the player's Confirm and
  Cancel keys as `{confirm}` and `{cancel}` through the keymap
  (`key_name` of `ActionSet::for_ui`), so they work for a game whose
  actions aren't `UiAction`. `PauseMenu` and `RunOver` have private
  fields and are listed `private` in `tools/exhaustive.ron`.
- The focus-loss hook: `Start::pause_on_focus_lost(screen)`,
  `BasicGame::pause_on_focus_lost(screen)`,
  `App::set_pause_on_focus_lost` and `Harness::with_pause_on_focus_lost`.
  On `FocusLost` with that screen on top, `App` pushes a `PauseMenu`
  before the game's hook runs, through the new `Game::push`.
- `examples/snake` moved onto them: `Pause`, `PAUSE_ITEMS`, `dialog`,
  `Then`, `Over` and `ON_SYSTEM` are gone; `screens::over` builds the
  `RunOver` (its title by outcome, its score line), the stage reads
  `RunChoice`, and `game()` says `.pause_on_focus_lost("stage")`. Its
  `preview.png` was made again (`cargo shuyi frame-png --preview`), since
  its last frames show the end of a run.
- Tests: unit tests of each choice and the views, debug snapshots of
  both views and text snapshots of both pictures
  (`crates/ui/src/screens/run/tests.rs`); Harness tests of each choice by
  keys and by clicks, of the help lines, and of the focus-loss hook over
  the named screen, another screen and none
  (`crates/ui/tests/it/run_screens.rs`); snake's playthrough, focus and
  screens tests pass, its pause and over snapshots changed.
- Docs: the book's *Games and screens* (the engine's own screens) and
  *Saves and settings* (focus), the `shuyi-screen` skill, snake's
  README, `docs/platform-backends.md`'s `FocusLost` row, the template's
  English.

Deviations:

- **`RunOver` has a menu too** (play again, back to the title), where the
  ticket had Confirm and Cancel alone: the ticket asks for pointer input
  as the `Menu` widget has on both, and a screen with no rows has nothing
  to click. Confirm still plays again (the focus starts there) and Cancel
  still goes to the title. So it has two more keys than the ticket's
  list, `over.again` and `over.title`, and `over.help` reads "{confirm}
  choose · {cancel} title". Snake's over snapshot changes in its layout
  and in those words, not only its layout.
- **The help lines take `{confirm}` and `{cancel}`**, not the action
  names `{Confirm}` and `{Cancel}` snake used: an engine screen can't
  know a game's action names (the layout picker's first help line does
  the same). Snake's and the template's English say so.
- **The hook is `Start::pause_on_focus_lost(name)`**, not a `SystemHook`
  the engine gives: a `SystemHook` is a plain `fn` and can't hold the
  screen's name, so the name is kept on `Start` (and `App`) and the
  engine's part runs before the game's hook.
- **2351 isn't done**, so the English went in the template's
  `base/crates/game/files/en.ron` (the `blank` template has no file of
  its own), in snake's `files/en.ron` and in the toy's; 2351's clause
  now says what it moves.
- Size: 1,376 counted lines, past the 900 planned. It would have split
  cleanly at the focus-loss hook (`Start`, `App`, `Harness`, `BasicGame`,
  `Game::push` and its Harness tests) after the overlays.

No break: `Start` gains a public field, but it is `#[non_exhaustive]`;
every other change adds an item. Snake, an example no game depends on,
loses its `ON_SYSTEM` and `screens::{Pause, Over, Then}`, and its end of
a run now offers play again and back to the title on a menu.

Nothing in the game must change: `gh search code --repo
Zafnok/visions-of-shuyi` for `pause_on_focus_lost`, `FocusLost` and
`Game::push` finds only its done ticket 1246, its pins log and open
ticket 0928, which reads the `SystemHook` docs (still true).

Book: the *Games and screens* and *Saves and settings* chapters name the
new screens and `pause_on_focus_lost`.

Skills: `shuyi-screen` names the overlays, their keys and the hook.

Guides: none, a ready-made screen adds no direction, module or move.

Follow-ups: none
