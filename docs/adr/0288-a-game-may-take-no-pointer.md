# ADR-0288: A game may take no pointer: a statement on its data, every pointer event left out, and a bare touch screen refused

- **Status:** Accepted
- **Date:** 2026-12-30
- **Related tickets:** 2438
- **Amends:** ADR-0134 §7 (a game may leave the pointer out whole); ADR-0246 (a third statement of its kind, and a second rule of `check --target` beside `NoKeyboard`)
- **Governs:** `crates/ui/src/ctx.rs`, `crates/ui/src/game.rs`, `crates/ui/src/basic.rs`, `crates/platform/src/basic.rs`, `crates/ui/src/input/fit.rs`

## Context

ADR-0134 §7 has the pointer never required, so every game gets it. A game
played with keys or a controller alone (a rhythm game, a roguelike on the
keys) can't switch it off: a click ends the wait of "press any key",
picks a row of an engine menu and turns the cursor into a hand, and the
game's own screens then answer no click. A game on the engine undid the
click in its own code (a row of its friction list).

ADR-0246 set the pattern for a game's statement about its input: a
provided method of `GameData`, with builders on `BasicData` and
`BasicGame` for a game on the short path, which can't override a method
of the engine's data.

## Decision

1. `GameData::takes_pointer(&self) -> bool`, `true` by default, with
   `BasicData::no_pointer()` and `BasicGame::no_pointer()`.
2. Under it `Game` leaves out every pointer event at the start of a
   frame's update, before anything reads it: `PointerMoved`,
   `PointerLeft`, `PointerDown`, `PointerUp`, `Wheel`, `WheelX`, and the
   `Down` and `Up` of a mouse button's key (ADR-0213). The match that
   sorts them names every variant of `RawInputEvent`, so a new one is
   sorted before it compiles. No screen, module or keymap action hears
   them; a session record keeps what the platform sent.
3. `GameControls::with_pointer(false)`: on a target with a touch screen,
   no keyboard and no table of buttons, `fit` reports
   `FitRule::TouchOnly` in place of `NoLayout`. It is a `Controls`
   problem like the others, with no problem code of its own: the table
   it asks for is the one `NoLayout` asks for.

## Consequences

- One line, and a mouse does nothing in the game.
- A button of a mouse that a keymap file binds acts no more in such a
  game.
- The engine still records hit areas: they cost what they did, and
  nothing reads them.
- The system's cursor still shows over the window; hiding it stays the
  game's.
- A game that takes no controller and no pointer is played with its keys.
- A game played with the pointer alone (ticket 2432) refuses both
  statements together.

## Alternatives considered

- **Screens check the statement** — each screen, and each a game writes,
  would have to; one filter covers them all.
- **The backend sends no pointer events** — every backend and the Harness
  would read the game's data, and a session record would differ by it.
- **A keymap or `shuyi.ron` field** — the reasons of ADR-0246.
