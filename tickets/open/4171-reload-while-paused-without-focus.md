---
id: "4171"
title: "A game paused without focus still takes the files changed on disk, so a hot reload shows beside the editor"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4171 — A game paused without focus still reloads its files

## Context

Found by the audit of 2026-12-22, by reading.

Run `cargo shuyi run --watch` on a game with
`.background(Background::KEEP_RUNNING.paused())`, as `examples/snake` and
`examples/trails` have it. Save a palette, a text or a picture in the
editor. Saving happens in another window, so the game has no focus and is
paused by its own setting. The window beside the editor keeps the old
look, and shows no error for a broken file, before someone clicks it.
Hot reload fails in the very case it is for.

The cause is in `App::run` (`crates/platform/src/app.rs`). `tell_changed`
is called only in the arm that updates the game (`:1353`). The arm for a
game paused without focus (`:1331-1341`) drops the input and presents the
last frame. On the desktop, `Platform::changed_files` is what runs the
folder's poller and says which pictures to make again
(`crates/app/src/backend.rs:773`), so nothing at all is read.

A game that keeps running without focus, the default, reloads fine. 2220
and 2242 (done, hot reload) and 3093 (done, the background policy) each
work, and nobody tried the two together.

## Nick input

None.

## Scope

**In:**
- **The paused arm asks for the changed files** as the running arm does,
  under the same condition (debug tools on, or a folder watched in every
  build). When some changed, it hands them to the game's modules, reads
  the font's widths again (`use_look_widths`), marks the reload in a
  session record (`recorder.reloaded()`), and draws the game again
  (`Game::redraw`), with no update, no input and no time passed.
- **One helper for both arms** holds those steps, so they can't drift
  apart again.
- **The docs:** `docs/platform-backends.md`, *What one frame does* (step 3
  says what a paused frame calls); the doc of `Platform::changed_files`
  ("once a frame while the game runs"); and a line in
  [ADR-0077](../../docs/adr/0077-a-background-policy-in-the-games-settings-paused-or-muted-without-focus-applied-by-app.md)
  §2, which says a paused game's last frame is presented again: a file
  reload draws it anew.
- A `Behaviour:` line.

**Out (do not do):**
- A **suspended** game (a console's sleep): nothing runs, as today.
- The debug view's own pause (ADR-0153): its frames run the other arm and
  reload already.
- Playing a sound the reload asks for: the requests wait for the next
  running frame.
- How often the folder is looked at.

## Implementation steps

1. Write the guard test, and see it fail.
2. Take the steps of the running arm (`:1353-1360`) into one function over
   the platform, the game, the look and the recorder; call it from both.
3. In the paused arm, call `game.redraw()` when files changed. A reload
   that asks for a restart (`Ctx::restart`) draws by itself; a second
   drawing is harmless.
4. Look at what `redraw` starts: a transition, a shake or a flash asked
   for and not begun would begin on a clock that stands, and hold its
   first look while the game stays paused. If that shows, draw the frame
   without starting them, and say so.
5. The docs and the ADR's line.

## Acceptance criteria

- [ ] **Guard:** on the headless platform, a game with the paused policy
      gets `FocusLost`, then `change_file` on its palette, then one frame.
      The frame shown differs from the one before, `App::ticks` is 0, and
      no screen updated.
- [ ] The same with a broken file: the frame holds its error
      (`Frame::reload_errors`), and a good save takes it away, all without
      focus.
- [ ] A changed own part starts the game over while it is paused, and the
      first screen is shown.
- [ ] A paused game with debug tools off and no watched folder never asks
      `changed_files` (`HeadlessPlatform::changed_asks` stays as it was).
- [ ] The test `paused_without_focus_the_game_runs_nothing_and_shows_its_last_frame`
      passes unchanged.
- [ ] A session record of the paused reload says when it reloaded, as one
      of a running game does.
- [ ] The completion notes have the `Behaviour:` line and a `Guard:` line.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and `shuyi-platform`'s clippy and tests pass locally.

## Tests required

- Unit (`crates/platform/src/app/tests.rs`): the criteria above.
- By hand: `cargo shuyi run --watch` on Snake, its palette saved from the
  editor; the completion notes say what was seen.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line.)*
