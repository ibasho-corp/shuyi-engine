---
id: "4160"
title: "A screen can save when the game is about to stop, whichever way it stops"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-31
---

# 4160 — A screen can save when the game stops

## Context

Found by the audit of 2026-12-21. A player who closes the window loses
what they did since the last save, unless the game's author found the
system hook. Little leads them to it:

- ADR-0024 §5 says a game saves on `Suspend`, `QuitRequested` and
  `LowBattery`. No skill and no template says so, and the book's
  chapter on saves
  (`site/content/learn/book/saves-and-settings.md`) names the hook only
  for `FocusLost` and for files.
- The hook is one plain function for the whole game
  (`SystemHook`, `crates/platform/src/app.rs:318`). `Screen` has no such
  method, so the screen that holds the run can't hear it. The game has to
  find that screen from outside with `game.screen_mut`.
- **A quit the game asks for itself calls nothing.** When a screen
  returns `Transition::Quit`, `App` sets its own `quit` with no call to
  the hook (`app.rs`, the `Running` arm of `run`). A game that saves only
  in the hook loses its state when the player picks Quit.

Wurmvor Idle spends a 71-line file on this
(`crates/game/src/session/system.rs`).

## Nick input

None.

## Scope

**In:**
- A method on `Screen` with an empty default, given `&mut self` and the
  `Ctx`, for "save now, the game may not run again". A name like
  `stopping`, not one that says quit, since a suspend may come back.
- It is called on every screen of the stack, top first, for `Suspend`,
  `QuitRequested`, `LowBattery` and `Transition::Quit`. Each cause calls
  it once. A quit after a suspend calls it again, because the player may
  have played in between.
- The game's own `on_system` hook still runs, after the screens.
- What a screen writes in it is on the disk before the program ends. A
  `Transition` or a new screen can't be returned from it.
- The headless harness sends each cause, so a game can test it.
- The book's saves chapter and the `shuyi-screen` skill show it, and one
  example that keeps a run uses it.
- **From 3043 (done):** a hidden or a left web tab sends `Suspend` in a
  frame run inside the browser's event, so it calls the method like any
  other. A test shows the method's write is in the storage when that one
  `App::frame` returns (as `a_save_on_suspend_is_kept_by_the_frame_that_read_it`
  in `crates/platform/src/app/tests.rs` does for the hook).
- **Either order with 4633** (the system ends the session): if 4633 is
  done, a test shows the method called for its `QuitRequested`. If not,
  nothing to do (4633 sends that same event).
- **From 3276 (done):** the engine saves nothing by itself on a stop. A
  game with slots calls `SaveSlots::autosave` in this method.
- **Either order with 3294:** if 3294 is done, `Holder` forwards the
  method to the screen it holds, and the probe lists it. If not, the
  template's `Flow` (`templates/shuyi-default/flow`) forwards it, and
  3294 adds it to `Holder`.

**Out (do not do):**
- Refusing the close to ask "save before quitting?". No game asks for it,
  and a save on close covers the loss.
- What to save, and slots: 3276.
- A crash. Nothing can be promised there.

**Estimated size:** about 400 lines (code 120, tests 180, docs 100).

## Implementation steps

1. The method on `Screen`, and one function on the stack that calls it on
   every screen.
2. Call that function from `App::on_system_event` for the three events, and
   where a `Transition::Quit` takes effect. Keep both paths on one function.
3. The harness, the flow's forwarding, the example, the book and the skill.

## Acceptance criteria

- [x] A headless test for each of the four causes: a screen's write is in
      the storage afterwards, and the method ran once.
- [x] A screen covered by the pause menu is called too.
- [x] A game with only an `on_system` hook sees the events it sees today.
- [x] A stage held by the template's `Flow` is called.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the stack calls every screen once, top first.
- Integration (`shuyi-platform`, headless): the four causes, a covered
  screen, a quit after a suspend, and a failed write that is logged and
  doesn't stop the others.

## Completion notes

Done as planned: `Screen::stopping` (empty by default), one function on the
stack that calls it on every screen, top first, and ADR-0295. The tests of
the four causes are `crates/platform/tests/it/stopping.rs`; the web's is
`a_screens_save_on_suspend_is_kept_by_the_frame_that_read_it`.

Deviations:

- **A quit is heard where the stack decides it**
  (`ScreenStack::apply_in`), not in `App`. A pop of the last screen quits
  too, and `App` would find no screen left to tell. That screen is told
  before it leaves.
- **`PageHost` (4132, done after this ticket was written) tells every page**,
  shown or not. The dialogue preview, the engine's other screen that holds
  one, doesn't: its scene is a writer's, no player's run.
- **The example that keeps a run is the book's garden**
  (`site/snippets/src/saves.rs`, `KeptGarden`): no game in `examples/` keeps
  one.
- The harness already sent the three system events (`Harness::system`), and a
  key or `Harness::act` plays the quit, so it gained only its doc.
- 4633, 3276 and 3294 aren't done: each now says what holds.
- A cap on the saves chapter's words was kept by cutting a few words of its
  level select section, and the page shows `keep_garden` alone.

The game was searched (`gh search code`) for `fn stopping`,
`SystemEvent::QuitRequested`, `Transition::Quit` and `dyn Screen`: no screen
of its has a method of that name, and its title quits with
`Transition::Quit`, which now tells its screens. With the empty default
nothing changes until a screen writes the method.

Follow-ups: none
Behaviour: shuyi-ui, shuyi-platform: a game's screens hear `Screen::stopping` on `Suspend`, `QuitRequested` and `LowBattery`, before the game's system hook, and as the game quits itself. It does nothing until a screen writes it.
Guides: none, this adds no direction, module or move.
Coordinated: no peer told, as the conductor asked for no messages. The diffs of 3616 (#1242) and 3257 (#1237), and 4163's branch, were read: they touch other lines of `app.rs`, `harness.rs`, `screen.rs` and the `shuyi-screen` skill, and merge in either order.
