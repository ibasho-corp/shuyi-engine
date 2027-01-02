# ADR-0332: A game may be played with the pointer alone: a statement on its data, no action that needs a key, and a target without a pointer refused

- **Status:** Accepted
- **Date:** 2027-01-02
- **Related tickets:** 2432
- **Amends:** ADR-0134 §7 (under the statement the pointer is required and the keys are not); ADR-0246 §2, §4 and §5 (such a game takes no controller either, its Key bindings screen holds nobody, and `check --target` asks for no keyboard); ADR-0288 (the two statements together are refused)
- **Governs:** `crates/ui/src/ctx.rs`, `crates/ui/src/basic.rs`, `crates/platform/src/basic.rs`, `crates/ui/src/input/bindings.rs`, `crates/ui/src/input/fit.rs`, `crates/ui/src/screens/key_bindings.rs`, `crates/ui/src/storage/bundle/engine.rs`, `crates/cli/src/contract/verify/ship.rs`

## Context

ADR-0134 §7 puts the pointer beside the keys and never requires it. A game
whose every screen is played by clicking (an idle game, a point-and-click
adventure, a solitaire) still had to bind the six moves:

- `UiAction` says each of the six is required, and a game that plays with
  it can't mark one optional;
- the Key bindings screen holds the player while a required action has no
  key, and saved keys that leave one unbound go back to their defaults;
- `check --target` refuses a phone for having no keyboard, though a touch
  screen plays the game.

ADR-0246 and ADR-0288 set the pattern for such a statement: a provided
method of `GameData`, with builders on `BasicData` and `BasicGame`, as a
game on the short path can't override a method or a constant of the
engine's data.

## Decision

1. **The statement** is `GameData::is_pointer_only(&self) -> bool`, `false`
   by default, said on the short path with `BasicGame::pointer_only()`
   (`BasicData::pointer_only()`). The reader and the builder differ in
   name, as `takes_controller` and `no_controller` do.
2. **No action needs a key.** `ActionSet::is_required` stays the action's
   own fact. One helper, `keys_required(action, pointer_only)`
   (`crates/ui/src/input/bindings.rs`), joins the two, and the running
   engine asks it, never `is_required` alone:
   - the Key bindings screen never blocks leaving, and
     `KeyBindingsScreen::all` lists every action as optional;
   - the repair of saved keys and buttons keeps an unbound action as saved;
   - the hint to unfold the crank doesn't show.

   The keymap file may bind each action to `[]`, which the loader already
   takes.
3. **It takes no controller either:** `Ctx::shows_controller()` is `false`
   on a platform with a keyboard, whatever `takes_controller` says.
4. **`check --target` asks for a pointer.**
   `GameControls::with_pointer_only(true)`: `fit` checks no key, no button
   and no screen's declaration. A target whose profile has `input.pointer`
   or `input.touch` passes; any other fails by `FitRule::NoPointer`, about
   `targets."<id>"`. It has no problem code of its own, as `TouchOnly` has
   none.
5. **Both statements together are refused:** `BasicGame::data` doesn't
   load, naming `pointer_only` and `no_pointer`, and `fit` fails every
   target by `NoPointer`, for a game with a `GameData` of its own.
6. **The ship bar's `rebinding` waiver needs the statement.**
   `Controls::is_pointer_only()` carries it to `verify --complete`, whose
   `settings` part fails with `SH2214` when a game that doesn't say it
   waives its key bindings screen.
7. **A file of saves** is judged with the statement by
   `bundle::engine_checks_of(&game)`. `engine_checks(&keymap)`, which knows
   only the keymap, judges as before.

## Consequences

- One line, and a game for the mouse and for fingers ships with an empty
  keymap and passes on a phone.
- The engine takes nothing away: a key the file binds, and the fixed keys,
  still act.
- A game with its own `GameTools` passes the statement to its
  `GameControls` itself; `BasicTools` does it for the short path.
- A game with keys that waived `rebinding` now fails `verify --complete`
  until it gives its key bindings screen.
- Nothing checks that each screen records hits: a game's screens are its
  own.

## Alternatives considered

- **A `GameData` constant** (the ticket's first answer): a game on
  `BasicData` can't set it (ADR-0246).
- **`is_required` answering `false`:** the action set knows no game, and
  one set may serve two games.
- **A flag on `engine_checks`:** it breaks every caller for a fact the
  game's data already holds.
- **Reading an empty keymap as the statement:** a forgotten table would
  say it too.
