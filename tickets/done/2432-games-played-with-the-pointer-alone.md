---
id: "2432"
title: "A game may be played with the pointer alone: it says so, its actions need no key, and check --target asks the target for a pointer"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2027-01-02
---

# 2432 — A game may be played with the pointer alone

## Context

1. **The request:** a request from the game Wurmvor Idle
   (https://github.com/ibasho-corp/wurmvor-idle), an idle game made with
   `shuyi new --template blank`, on the desktop and the web, which its
   owner decided is played with the pointer alone: no keyboard shortcut,
   no key path, no controller (the game's pull request
   https://github.com/ibasho-corp/wurmvor-idle/pull/18, its decision
   "Mouse only: no keyboard shortcuts"). It has no game ticket that
   waits on this: the request is this engine ticket.
2. **The job:** a game whose every screen is played by clicking says so
   once, and the engine stops asking it for keys: no action needs a key
   bound, and `shuyi check --target` judges a target by whether it has a
   mouse or a touch screen, not a keyboard.
3. *(No friction review: a missing feature.)*
4. **The generic shape:** today every game is keys (or buttons) first,
   and the pointer works beside them (ADR-0134 §7: "the pointer is never
   required"). Three places hold that a game needs keys:
   - `UiAction`'s ready-made `ActionSet`
     (`crates/assets/src/keymap/action_set.rs`, about lines 186–245)
     answers `is_required() == true` for each of the six moves ("The six
     must keep a key: the game can't be played without one"). A game that
     plays with `UiAction` as its set can't make one optional, and 2429's
     `optional` flag only reaches a game's own `action_set!` enum.
   - What "required" enforces: the Key bindings screen won't let the
     player leave with a required action unbound
     (`SlotTable::unmapped_required`, `crates/ui/src/input/bindings.rs`
     about line 115, used by `KeyBindingsScreen::leave`); a saved layout
     left with a required action unmapped goes back to its defaults
     (`bindings.rs`, about line 516); `controls_fit`
     (`crates/ui/src/input/fit.rs`, `ScreenActions::required`, about line
     80) fails a screen whose required action has no input on the target
     (`FitRule::Unreachable`); and the crank hint (`crates/ui/src/game.rs`,
     `draw_crank_hint`).
   - `GameControls::fit` (`fit.rs`, about lines 432–465) passes a target
     with no button table only if its profile has a keyboard, and fails
     it with `FitRule::NoLayout` otherwise. A target's profile already
     says whether it has a pointer and a touch screen (`targets/*.ron`,
     `input: (pointer: true, touch: …, keyboard: …)`; `TargetProfile`'s
     `input`), and so does the running game (`PlatformFacts::pointer` and
     `touch`, `crates/ui/src/platform_facts.rs`). Nothing reads them to
     judge a game.

   So a game played only by the pointer must still bind the six moves to
   keys, and `check --target android` refuses it for having no keyboard,
   though a touch screen plays it. This ticket adds one game-level
   statement, "played with the pointer alone", that the engine reads in
   those places.
5. **An example from another genre:** a point-and-click adventure; a
   solitaire or a mahjong game; a city builder or a card game played
   with the mouse on the desktop and with a finger on a tablet.

**Checked in the game** (Wurmvor Idle at engine `aec2415`, its pull
request 18's branch): its action set is the engine's
`pub use shuyi::prelude::UiAction as Action`
(`crates/game/src/stages.rs:9`), and its keymap binds the six moves to
the default keys only because the engine requires it.

Amended 2026-12-22 (audit): says what this ticket does beside the keymap
checks and the repair that keeps rebound keys, in either order.

## Nick input

None.

## Open questions

- Q1 [technical] Where does the statement live, and in what form? | default: a provided method `GameData::is_pointer_only`, with the builders `BasicData::pointer_only` and `BasicGame::pointer_only` | settled by agent: Scope, *Settled when worked*
- Q2 [technical] Does the statement change `ActionSet::is_required`? | default: no; the engine asks a helper that reads both | settled by agent: Scope, *Settled when written*
- Q3 [fact] Does the keymap loader refuse a required action listed with no key? | default: no, `[]` leaves it unbound; only an action missing from a complete file is refused | settled by doc: `crates/assets/src/keymap.rs`, about line 1452
- Q4 [technical] (needs Q1) What does `check --target` read? | default: the profile's `input.pointer` or `input.touch` | settled by agent: Scope, *Settled when written*
- Q5 [technical] (needs Q1) How does `GameControls` learn the statement? | default: a builder method `with_pointer_only(bool)` beside `with` | settled by agent: Scope, *Settled when written*

## Scope

**In:**
- A game-level statement that the game is played with the pointer
  alone: `const POINTER_ONLY: bool = false;` on `GameData`
  (`crates/ui/src/ctx.rs`), a provided constant a game overrides. A
  short ADR (`write-adr`) amends ADR-0134 §7: under the statement the
  pointer is required and the keys are not.
- Under it, **no action needs a key**: one helper,
  `fn keys_required<G: GameData>(action: G::Action) -> bool`
  (`action.is_required() && !G::POINTER_ONLY`), replaces the bare
  `is_required()` in `SlotTable::unmapped_required` (the flag passed in,
  as `bindings.rs` isn't generic over the game), the saved layout's
  repair (`PlayerKeys::from_ron`, whose table falls back to the defaults
  when `unmapped_required` isn't empty), `ScreenActions::required` and `draw_crank_hint`. The keymap
  file may bind the six moves to `[]` (the loader already accepts it).
  `ActionSet` and `UiAction`'s impl are unchanged.
- Under it, **`shuyi check --target`** (`GameControls::fit`) skips the
  button tables and the per-screen required-action rules, and fails a
  target whose profile has neither `input.pointer` nor `input.touch`
  with a new `FitRule::NoPointer` (`FitRule` is `#[non_exhaustive]`),
  reported as a `Controls` problem as `NoLayout` is. `GameControls`
  learns the statement where it is built from the game.
- The statement is written once in the game's code and nowhere else: no
  keymap field, no `shuyi.ron` field.
- The ADR, the `shuyi-input` skill, the book's input chapter and
  `docs/contract.md`'s `check --target` section.
- **From 2429 (done):** a game that takes no controller says so with a
  provided method, `GameData::takes_controller(&self) -> bool` (`true`
  by default), not a constant `CONTROLLER`
  ([ADR-0246](../../docs/adr/0246-a-game-may-take-no-controller.md)): a
  game on the short path (`shuyi new --template blank`) has the engine's
  `BasicData` for its data and can't override a constant of a trait it
  doesn't implement, so it says `BasicGame::no_controller()`
  (`BasicData::no_controller`, `crates/ui/src/basic.rs`,
  `crates/platform/src/basic.rs`). The same holds for this ticket's
  statement: a constant `POINTER_ONLY` can't be stated on the short
  path, so build it as 2429 built its own, a provided method with
  `BasicData`'s and `BasicGame`'s builders, and re-settle Q1 and
  *Settled when written*'s first point so. Under the pointer-only
  statement the game takes no controller either. The engine reads that
  at two places, which this ticket changes, and its ADR amends ADR-0246:
  - `Ctx::shows_controller()` (`crates/ui/src/ctx.rs`), the one fact the
    screens read: `Game` keeps `Ctx::device` on the keyboard while it is
    false, and the Key bindings screen shows its keys alone
    (`KeyBindingsScreen::is_keyboard_only`);
  - `GameControls::with_controller` (`crates/ui/src/input/fit.rs`),
    which the tools call with the game's answer
    (`BasicTools::controls`, `crates/cli/src/basic.rs`):
    `GameControls::fit` then checks no buttons and returns early, with
    `FitRule::NoKeyboard` on a target that has no keyboard (the answer's
    code `SH3027`). A pointer-only game must not be refused for the
    keyboard it doesn't need: `FitRule::NoPointer` takes that rule's
    place there.
- **Either order with 3614:** if 3614 is done, its guide
  (`docs/guides/idle.md`) says how a game states `POINTER_ONLY`; if not,
  nothing to do (3614 writes that line when it lands).
- **Either order with 4051:** if 4051 is done, add a provided
  `Controls::pointer_only()` (`crates/ui/src/input/fit.rs`, answered by
  `GameControls`, read by `verify` through `GameTools::controls`), and
  make 4051's waiver of `rebinding` refused (its code) for a game
  that doesn't state `POINTER_ONLY`; if not, nothing to do here (4051
  adds both when it lands).
- **Either order with 4604** (an update keeps the player's rebound
  keys): if 4604 is done, the saved layout's repair goes action by action
  and no longer resets the table: pass `keys_required` to it in place of
  `is_required`; if not, change the fallback as written here, and 4604
  keeps that test in its own repair.
- **Either order with 2427:** if 2427 is done, `GameControls::fit` skips
  its `FitRule::NoKey` (a required action with no key in a layout) under
  the statement; if not, nothing to do (2427 skips it).

- **Settled when worked** (ADR-0332; it wins over `POINTER_ONLY` and
  `G::POINTER_ONLY` in the text above and below):
  - The statement is the provided method `GameData::is_pointer_only(&self)
    -> bool`, `false` by default, as *From 2429* asks: a game on the short
    path says `BasicGame::pointer_only()`.
  - The helper takes the statement, not the game:
    `keys_required(action, pointer_only)`.

- **Settled when written:**
  - The statement is a `GameData` constant, as 2429 settled for
    `CONTROLLER`: explicit, read by the engine screens through `Ctx`'s
    game data and by `check --target` through `GameControls`, with no
    file to parse.
  - `is_required` stays the action's own fact; the statement is the
    game's, so a helper joins them. No action set is rewritten.
  - `GameControls` learns it by a builder method,
    `GameControls::with_pointer_only(bool)` (beside `new` and `with`,
    `crates/ui/src/input/fit.rs` about line 364), which the game's tools
    call with `G::POINTER_ONLY` where they build it.
  - A target is playable when its profile has a pointer or a touch
    screen (`TargetProfile`'s `input.pointer`, `input.touch`); its
    keyboard and buttons don't count.

- **Either order with 2438** (a game that takes no pointer): if 2438 is
  done, `check` refuses a game that says both, naming the two statements;
  if not, nothing to do (2438 adds that refusal).
- **From 2438 (done):** the other statement is
  `GameData::takes_pointer` (`false` under `BasicGame::no_pointer`),
  which `GameControls::with_pointer` carries to `check --target`
  ([ADR-0288](../../docs/adr/0288-a-game-may-take-no-pointer.md)).

**Out (do not do):**
- Making each engine screen usable by the pointer alone: 4134, done (the Back
  mark, the yes/no answers, the volume box).
- The ship bar's `settings` and `menus` parts for such a game: 4051.
- Hiding the engine's help lines that name keys: they are text keys in
  the game's language file, which a pointer-only game words without
  keys.
- The fixed keys (`ActionSet::fixed_keys`, plain `Escape` cancels): they
  stay.
- Checking that every screen of such a game records hits: a game's
  screens are its own.
- A keymap's fixed and shadowed keys (2427 does them).
- Swipes and several touches (2407, 2416).

**Estimated size:** about 1,000 lines (code 400, tests 400, docs 200).

**Split:** past 900 lines, split off the `check --target` rule
(`FitRule::NoPointer` and its docs) into a new ticket.

## Implementation steps

1. Read ADR-0134, ADR-0025, `crates/ui/src/input/fit.rs` and its tests,
   `crates/ui/src/input/bindings.rs`, `crates/ui/src/screens/key_bindings.rs`
   (`leave`, `is_controller_only`), `crates/ui/src/platform_facts.rs`
   and 2429.
2. Write the ADR.
3. Add `GameData::POINTER_ONLY` and `keys_required`, and use it at each
   site above.
4. Teach `GameControls` the statement, and add `FitRule::NoPointer` to
   `GameControls::fit`.
5. Tests, then the skill, the book and `docs/contract.md`.

## Acceptance criteria

- [x] A game with the statement and a keymap binding the six moves to `[]` loads, runs, and leaves its Key bindings screen (a Harness test).
- [x] The same game without it is held on the Key bindings screen by its first unbound required action, as now.
- [x] A saved layout of such a game with an action unbound is kept as saved, not reset to its defaults.
- [x] `shuyi check --target android` on a pointer-only game passes the controls (the profile has touch), and on a target whose profile has neither pointer nor touch it fails with `NoPointer`.
- [x] `shuyi check --target` on a game without the statement gives the same problems as before (the existing tests pass unchanged).
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `keys_required` for each pair of `is_required` and the
  statement; `controls_fit` and `GameControls::fit` on profiles with and
  without a pointer, a touch screen and a keyboard.
- Integration: the Harness test above; the saved layout kept.

## Completion notes

- **The statement:** `GameData::is_pointer_only`, said on the short path
  with `BasicGame::pointer_only()` (`BasicData::pointer_only()`).
- **No key needed:** `keys_required` is asked by the Key bindings screen
  (leaving, each row's mark, and `KeyBindingsScreen::all`, which lists
  every action as optional), the repair of saved keys and buttons, and the
  crank hint. `Ctx::shows_controller` is `false` for such a game on a
  platform with a keyboard.
- **`check --target`:** `GameControls::with_pointer_only` and
  `FitRule::NoPointer`, about `targets."<id>"`, with no problem code of its
  own, as `TouchOnly` has none.
- **Both statements (2438):** `BasicGame` with `pointer_only` and
  `no_pointer` doesn't load, so `check` names both; `GameControls::fit`
  refuses every target for a game with its own `GameData`.
- **4051 (done):** `Controls::is_pointer_only`; `verify --complete` fails
  `settings` with `SH2214` when a game that doesn't say it waives
  `rebinding`. `check` can't: it reads `play.ron` without the game.

Deviations:

- `ScreenActions::required` and `controls_fit` are unchanged: `fit` returns
  before them, so nothing there reads the statement.
- Added: `bundle::engine_checks_of(&game)`. The check of a file of saves
  repairs saved keys as loading does, and would have called such a game's
  keys unreadable. `engine_checks(&keymap)` knows no game and is unchanged.
- The methods are `is_pointer_only`, not `pointer_only`, so that the
  reader and the builder on `BasicData` don't share a name.

The engine's first game: searched its code for `not_ours` and
`engine_checks`, with no hit, and it states nothing new: nothing in it
changes.

Behaviour: shuyi-cli: `verify --complete` fails `settings` with `SH2214` for a game that waives `rebinding` in `ship.not_ours` and doesn't say `BasicGame::pointer_only` (or `GameData::is_pointer_only`)

Size: 946 counted lines, past the split at 900: the `check --target` rule was finished and tested, and is what the statement is for

Guides: `docs/guides/idle.md` says how a game states it.

Coordinated: no peers told (the conductor's instruction)

Follow-ups: none
