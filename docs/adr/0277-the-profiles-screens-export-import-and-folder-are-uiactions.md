# ADR-0277: The profiles screen's export, import and open folder are `UiAction`s a game maps

- **Status:** Accepted
- **Date:** 2026-12-30
- **Related tickets:** 3254 (this)
- **Extends:** ADR-0036 §3 (three more `UiAction`s out of `ALL`)
- **Governs:** `crates/assets/src/keymap/action_set.rs`,
  `crates/ui/src/screens/profiles.rs`

## Context

The engine's profiles screen can export a profile as a file, open the
game's import screen and open the folder of the saves (3254). Each needs
an action a player presses. A screen of the engine's can only react to a
`UiAction`: it can't know a game's own actions, and no engine code names
a key (`AGENTS.md` rule 8).

The `input-actions` skill allows a new `UiAction` only when every game's
widgets need it. These three are needed only by a game that turns the
feature on, but every game with profiles that offers save files would
need them, and the alternative is worse (below).

## Decision

1. `UiAction::Export`, `UiAction::Import` and `UiAction::OpenFolder`.
   `UiAction`'s own `ActionSet` names them, makes them neither required
   nor rebindable, maps each to itself and keeps them out of `ALL`
   (ADR-0036 §3), so no keymap file has to name one.
2. A game maps its own actions onto them (`ActionSet::ui`), with
   whatever keys, rebinding rules and buttons it likes.
3. The profiles screen declares one only when the game turned its part
   on and the platform has files (ADR-0060), and names its key in the
   help line. A game that maps none of them gets no action for it.

## Consequences

- Adding a variant is additive: `UiAction` is `#[non_exhaustive]`.
- A game on `UiAction` itself, or on actions `shuyi::action_set!` writes,
  can't press them: the macro gives a game's own actions no `ui`. It
  writes the `ActionSet` by hand for them.
- Another engine screen that exports or imports a file reacts to the
  same three.

## Alternatives considered

- **The builders take the game's actions** (`exporting("name",
  Action::Export)`): no new variant, but every screen with such a part
  grows its own action argument, the game repeats it where it builds the
  screen, and the screen's declared actions no longer come from the one
  `ui` mapping that `check --target` reads.
- **Entries in the profile's menu**, no key at all: the add row has no
  menu, and opening the folder is not a thing done to a profile.
