---
id: "4160"
title: "A screen can save when the game is about to stop, whichever way it stops"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: in-progress
blocked_by: []
nick_input: none
completed:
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
- **Either order with 3276:** if 3276 is done, its save on a stop moves
  into this method. If not, 3276 uses it.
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

- [ ] A headless test for each of the four causes: a screen's write is in
      the storage afterwards, and the method ran once.
- [ ] A screen covered by the pause menu is called too.
- [ ] A game with only an `on_system` hook sees the events it sees today.
- [ ] A stage held by the template's `Flow` is called.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the stack calls every screen once, top first.
- Integration (`shuyi-platform`, headless): the four causes, a covered
  screen, a quit after a suspend, and a failed write that is logged and
  doesn't stop the others.

## Progress

- Steps 1-3 written: `Screen::stopping`, the stack's and the game's, `App`'s three events, `PageHost`, `Flow`, the book, the skill, ADR-0295, tests. Next: run the tests, clippy, the gates, archive.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations, notes for Nick, and always a `Follow-ups:` line naming the tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:` line: what now fails if the problem comes back, or `Guard: none, <why>`. A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done: moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the heading drop what it moved out.)*
