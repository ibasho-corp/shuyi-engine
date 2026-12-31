# ADR-0295: Every screen on the stack is told to save as the game stops

- **Status:** Accepted
- **Date:** 2026-12-31
- **Related tickets:** 4160
- **Amends:** ADR-0018 (a quit, and a pop of the last screen, now tell the screens); ADR-0024 §5 (the screens save before the game's hook)
- **Governs:** `crates/ui/src/screen.rs`, `crates/ui/src/game.rs`, `crates/platform/src/app.rs`

## Context

ADR-0024 §5 gave a game one hook for the system's events and named the
three where it saves: `Suspend`, `QuitRequested` and `LowBattery`. Two
things kept games from saving there:

- the hook is one function for the whole game, so it had to find the
  screen that holds the run from outside;
- a quit a screen asks for (`Transition::Quit`) reached no hook, so a game
  that saved only there lost the run when the player picked Quit.

## Decision

- **`Screen::stopping(&mut self, ctx)`**, empty by default, means "save
  now: the game may not run again". It returns nothing, so no screen can
  open, close or refuse anything from it. The name doesn't say quit, as a
  suspended game may come back.
- **`ScreenStack::stopping(ctx)`** calls it on every screen, top first,
  covered ones too. It is the one function every cause goes through.
- **The causes, once each:**
  - `App` calls `Game::stopping` on `Suspend`, `QuitRequested` and
    `LowBattery`, after its own part and before the game's hook;
  - `ScreenStack::apply_in` calls it where the quit is decided: on
    `Transition::Quit`, and on a pop of the last screen, before that
    screen leaves. After it, `App` would find an empty stack.
- After a quit nothing calls it again. A stop after a resume does, as the
  player may have played in between.
- **The hook is unchanged:** it hears the events it heard, and still none
  for a quit the game asks for.
- **A screen that holds others hands it on.** `PageHost` tells every page,
  shown or not, and the template's `Flow` tells its stage. The dialogue
  preview doesn't: what it plays is a writer's scene, no player's run.
- A write that fails is the screen's to log. The engine doesn't see it, and
  goes on to the next screen.

Storage is synchronous on every backend, so what a screen wrote is kept
when `App::frame` returns. On the web that frame runs inside the browser's
event.

## Consequences

- The screen that holds the run saves it, in one method, for every way the
  game stops. A hook is left for what no screen holds.
- `ScreenStack::apply`, the stack alone with no context, still tells
  nobody.
- A screen that wraps another and doesn't forward `stopping` loses its
  save silently, as with `covered`.
- A crash calls nothing.

## Alternatives considered

- **A new `SystemEvent` for the game's own quit.** Every hook would hear an
  event it doesn't know, and the run would still have to be found from
  outside.
- **`App` calling it when it sees the game has quit.** A quit by a pop of
  the last screen leaves no screen to tell by then.
- **Returning a `Transition`, to ask "save before quitting?".** The system
  doesn't wait on a suspend, and a save covers the loss.
