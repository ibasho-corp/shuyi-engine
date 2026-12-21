# ADR-0246: A game may take no controller: a statement on its data, keys alone on the Key bindings screen, and a target without a keyboard refused

- **Status:** Accepted
- **Date:** 2026-12-20
- **Related tickets:** 2429
- **Extends:** ADR-0025 §5–§6 (a game that takes no controller is refused on a target with no keyboard, and its button tables aren't checked); ADR-0237 §1 (the macro's `optional` flag)
- **Governs:** `crates/ui/src/ctx.rs`, `crates/ui/src/basic.rs`, `crates/platform/src/basic.rs`, `crates/ui/src/game.rs`, `crates/ui/src/screens/key_bindings.rs`, `crates/ui/src/input/fit.rs`, `crates/shuyi/src/action_set_macro.rs`, `crates/cli/src/contract/check.rs`

## Context

A game played with a mouse and keys, on the desktop and the web, has no
use for a controller: a management sim, a card game, an idle game
(Wurmvor Idle, which asked). Three places of the engine assumed every
game takes one:

- **The Key bindings screen** (`KeyBindingsScreen`) shows a controller
  side beside the keys, and holds the player until every required action
  has a key *and* a button. A game whose keymap file binds no buttons
  (`pad`, each action `[]`) traps its player there.
- **`shuyi::action_set!`** (ADR-0237) makes every action required. A
  shortcut that needs no binding at all (a city builder's "toggle grid")
  meant writing the whole `ActionSet` impl by hand.
- **`shuyi check --target`** (ADR-0025) passes a target with no table of
  buttons when it has a keyboard, and fails one without. It can't tell a
  game that forgot its table from one that will never have it.

Two facts shaped where the statement lives:

- **A game on the short path doesn't implement `GameData`.** `shuyi new
  --template blank` gives `pub type Data = BasicData<Action, Own>`: the
  engine's type, with the engine's impl. A constant of the trait
  (`const CONTROLLER: bool`) is fixed by that impl, and a game can't
  override it. The game that asked is on the short path.
- **The keymap loader knows no game.** `KeymapDef::from_source` is
  generic over the action set alone, and its `pad` table is complete:
  every action listed, `[]` for none.

## Decision

1. **The statement is a provided method of the game's data:**
   `GameData::takes_controller(&self) -> bool`, `true` by default
   (`crates/ui/src/ctx.rs`). A game with its own `GameData` overrides it.
   A game on the short path says it where it is built,
   `BasicGame::no_controller()` (`crates/platform/src/basic.rs`), which
   its `BasicData` then answers (`BasicData::no_controller`). It is
   written once, in the game's code: no keymap field, no `shuyi.ron`
   field.
2. **The engine's screens read one fact,** `Ctx::shows_controller()`:
   `false` only when the game takes no controller *and* the platform has
   a keyboard (`PlatformFacts::keyboard`). On a platform with no
   keyboard the buttons are all the player has, so they are shown
   whatever the game says; `check --target` refuses that target first
   (§5).
3. **Help text names keys.** `Game` keeps `Ctx::device` on
   `Device::Keyboard` while `shows_controller()` is `false`, whatever was
   pressed last. Every help line, key prompt and screen that reads the
   device follows, with no change of its own: the engine's screens that
   would print a button's name print the key.
4. **The Key bindings screen shows its keys alone**
   (`KeyBindingsScreen::is_keyboard_only`): no switch row, no button
   slots, and leaving asks only that every required action has a key.
   It is the mirror of the controller-only screen a platform with no
   keyboard gets (`is_controller_only`). The controller's saved buttons
   are left as they were.
5. **`check --target` refuses a target with no keyboard.**
   `GameControls::with_controller(false)` (`crates/ui/src/input/fit.rs`),
   which the game's tools call with what the game says (`BasicTools`
   does): `GameControls::fit` then skips the keymap's tables of buttons,
   passes a target whose profile has a keyboard, and fails one that
   hasn't with `FitRule::NoKeyboard`. It is a `Controls` problem in the
   target's report, as `NoLayout` is, and the answer carries a problem
   code of its own, `SH3027` (`no-keyboard`): a `TargetProblem` has no
   code, and the answer's is where a caller branches.
6. **The engine takes nothing away.** A button the keymap file still
   binds keeps acting in such a game; it is only never shown or asked
   for. The keymap file is unchanged: `pad` still lists every action.
7. **`action_set!` takes `: optional` and `: optional repeat`** after an
   action: `is_required` answers `false` for it, so the Key bindings
   screen lists it under *Optional* (`KeyBindingsScreen::all`) and never
   holds the player for it. The flags are written in that order only;
   anything else is a `compile_error!` naming the three forms. The six
   moves stay required.

## Consequences

- A game on either path states it in one line, and its player leaves the
  Key bindings screen with keys only.
- A game that states it and lists a console among its targets finds out
  from `check --target`, by a code, before an export.
- A game that says nothing sees no change: the default is `true`, and
  every existing snapshot holds.
- The statement is a value read at run time, not a constant of the type:
  the engine can't use it in a `const` or a `where` clause. Nothing needs
  to.
- A game that takes no controller still writes a `pad` table of `[]`s in
  its keymap file (the template's file already has one).
- A second statement of the same kind (a game played with the pointer
  alone, ticket 2432) is read at the same two places:
  `Ctx::shows_controller` and where the tools build `GameControls`.

## Alternatives considered

- **A `GameData` constant, `const CONTROLLER: bool = true`** (the
  ticket's first answer) — a game on `BasicData` can't set it, and that
  is the game that asked. Making it settable there means a type or const
  parameter on `BasicData`, `BasicGame` and `BasicTools`
  (`BasicData<Action, Own, false>`), read by no one at a glance.
- **An absent `pad` table in the keymap file means no controller** —
  implicit: a game that forgets the table loses its controller side with
  no word, and `check --target` passes a keyboard target either way. The
  loader is generic over the action set alone, so it can't ask the game
  whether the absence is meant. The file format would change for every
  game to say what one line of code says.
- **A field of `shuyi.ron`** — the tools would read it without the game,
  but the running game doesn't read `shuyi.ron`, and the screens need the
  fact at run time.
- **Dropping the buttons from the keymap of such a game** — more to
  build and to explain, for a button nobody is told about. A game that
  wants none writes `[]`.
- **A `code` on each `TargetProblem`** — a new field of the contract's
  output and a new contract version, for one rule. The answer's code says
  the same, and the report still names the target.
- **Any order of the macro's flags** (`repeat optional`) — two spellings
  of one thing in every game's source, and twice the arms.
