---
id: "4633"
title: "Signing out or shutting the computer down lets a game save, as closing its window does"
type: bug
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2027-01-01
---

# 4633 — Signing out or shutting the computer down lets a game save, as closing its window does

## Context

1. **The request:** a request from the game Tarrowby Idle
   (https://github.com/ibasho-corp/tarrowby-idle, `engine-notes.md`, "The
   log doesn't say how a run ended", its part on signing out). It saves
   often, so it doesn't wait.
2. **The job:** a player shuts the computer down with the game open and
   loses nothing.
3. *(No friction review: a bug.)*
4. **The generic shape:** a game saves when it hears
   `SystemEvent::QuitRequested` (ADR-0024 §5), which comes from the
   window's close. When Windows ends the session it doesn't close windows:
   it asks each with `WM_QUERYENDSESSION`, tells it with `WM_ENDSESSION`,
   and ends the process when the window has answered. miniquad 0.4.11
   (`src/native/windows.rs`) handles only `WM_CLOSE`, so the default answer
   goes back at once and the game is ended in the middle of a frame. What
   was played since its last save is gone. macOS asks the application, and
   miniquad hands that on as the event. Linux and the Steam Deck send `SIGTERM` (a
   closed terminal, `SIGHUP`), which ends the process at once too.
5. **An example from another genre:** a role-playing game that saves on
   quit, left open overnight while Windows updates.

**This is read from the code.** Nobody has signed out with a game open to
see it: step 1 does. No earlier ticket fixed it: a search of `tickets/done`
for the messages, the signals and "sign out" finds only the room server's
own `SIGTERM` (2616).

## Nick input

None.

## Scope

**In:**
- **One path for every way the system ends a game:** it comes to the game
  as `QuitRequested`, its frames run until it has quit, and then the
  process ends. A game that saves on a close saves here with no change.
- **Windows.** The backend already has its own window procedure in front of
  miniquad's (`crates/app/src/drops/windows.rs`, ADR-0104). It answers
  `WM_QUERYENDSESSION` as today, yes. On a `WM_ENDSESSION` that says the
  session ends, it queues the event and keeps the game's frames running
  until the game has quit or 3 s (*Tunable*, under the 5 s Windows gives)
  have passed. One that says the shutdown was cancelled does nothing.
- **Linux:** `SIGTERM` and `SIGHUP` set a flag that the backend reads as
  the same event at its next frame. A second signal ends the program at
  once, as today. macOS gets the signals' half too, for a program started
  from a terminal.
- No game can hold the shutdown: `App` quits on the event whatever the game
  does (`crates/platform/src/app.rs`, `on_system_event`), and a save or a
  frame slower than the limit is cut off, as today.
- Rows in `crates/app/WORKAROUNDS.md`, `docs/platform-backends.md`, and an
  ADR (or an amendment of ADR-0104).
- **A dependency, on Linux and macOS only:** `signal-hook` (MIT or
  Apache-2.0; its `signal-hook-registry` is in `Cargo.lock` already), or
  `libc`'s calls in a file of our own. The worker picks, checks the license
  with `cargo deny`, and writes the size it adds to a game in the notes. It
  isn't a toggle: a game that loses saves is broken.

**From 4160 (done):** `Screen::stopping`, a screen's own "save now", is
called for every `QuitRequested`: a test shows it called for this event.

**From 4632 (done):** add "the system ended the session" as a cause of the
log's last line: a variant of `shuyi_platform::QuitCause` (or of the app's
`log_sink::End` if `App` doesn't hear of it) with its words there.

**Out (do not do):**
- Holding or cancelling a shutdown, or a message on Windows' "this app is
  preventing shutdown" screen.
- A kill, a power cut, a crash (3046).
- Saving by itself what the game doesn't save.
- **macOS's logout.** The game hears the event and saves, but macroquad
  cancels the close to let it (`quit_requested_event`), so miniquad answers
  `NSTerminateCancel` and macOS probably stops the logout too. Nothing is
  lost. If a Mac shows it, that is a bug ticket of its own.
- The web's closing tab (3043, done), and a console's or phone's suspend.
- The winit backend: 3327 hands its events over.

**Estimated size:** about 550 lines (code 260, tests 210, docs 80).

## Implementation steps

1. **See it.** No example or template saves on `QuitRequested`, so write a
   small one in `crates/app/examples` whose `on_system` writes a key to the
   storage; the tests use it too. In a release build, send its window `WM_QUERYENDSESSION` and `WM_ENDSESSION`
   from a small test program, and kill one with `SIGTERM` on Linux. Write
   what happened in the notes. If the key is there today, stop and say so.
2. Move the subclass out of `drops` into a module both uses share.
3. **Frames from inside the message.** Messages are read between frames, so
   no frame is running; guard against it all the same with a flag.
   miniquad draws from its own timer during a window's move
   (`WM_ENTERSIZEMOVE` starts it, `WM_TIMER` runs a frame). Start it the
   same way and read the window's messages until `run` says that it left
   its loop, after `save_at_quit` and `save_window`. If that proves wrong, `run` keeps the `App` where the handler
   can reach it and the handler runs `App::frame` with no drawing; say
   which in the ADR.
4. The signals: the flag, read in `Macroquad::system_events`.
5. The tests, the docs, the rows.

## Acceptance criteria

- [x] **Guard (Windows):** a test makes a window of miniquad's class with
      the backend's procedure, sends it the two messages, and the event is
      there and the handler returned within its time; with the shutdown
      cancelled there is no event.
- [x] **Guard (Linux):** a test in CI's `render` job, which has a display,
      starts the example, sends `SIGTERM`, and
      finds the save it writes on `QuitRequested`, with exit code 0. The
      same for `SIGHUP`. *(Written on Windows: this PR's CI is its first run.)*
- [x] With frames that never finish (a test's stand-in for a hung game),
      the handler returns within 4 s. *(Frames that go on and never quit. One
      frame that blocks is cut off by Windows, as today: see the notes.)*
- [x] The close button, Alt+F4 and a game's own quit are as before.
- [x] A dropped file is still read (the subclass's old tests pass).
- [x] The notes say whether somebody signed out of Windows with the example
      open and found its save, or that nobody has. An agent can't do it and
      go on, so the PR doesn't wait for it.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the time limit on a fake clock, one event for several messages, the
  flag.
- Integration: the two guards, on their own systems in CI.

## Completion notes

A sign-out, a shutdown, `SIGTERM` and `SIGHUP` now reach a game as
`QuitRequested`, once (`crates/app/src/session_end.rs`, ADR-0324). On
Windows the game's last frames run inside `WM_ENDSESSION`, from miniquad's
own timer, as step 3 planned.

**Seen (step 1),** with the example `stop_save` in a release build on
Windows 11, its window sent both messages by
`crates/app/tests/session_end.rs`: before the change `WM_ENDSESSION` was
answered in 16 ms with nothing saved. After it, in 59 ms, with the
screen's save (`Screen::stopping`), the hook's and the log's last line
written, and exit code 0. A `WM_CLOSE` saves and ends as before.

**Nobody has signed out of Windows, shut it down or restarted it with the
example open.** To do it: start
`cargo run --release -p shuyi-app --example stop_save` once to see the
folder it prints, close it, and delete the `p1-*.ron` files there, which an
earlier run wrote too. Start it again, sign out, and look for
`p1-screen.ron` in that folder.

**Not run here:** the signals, on Linux or macOS. The file was compiled and
linted against Windows' C library alone, where its `SIGTERM` half passed.
CI's `render` job runs the whole. macOS has no run with a window. No file
was dropped on a window by hand: that code moved unchanged.

Deviations:

- **A second signal ends the program when it is of the same kind.** systemd
  may send `SIGTERM` and `SIGHUP` one right after the other
  (`SendSIGHUP=`), and counting the `SIGHUP` as the second would lose the
  save.
- **No dependency:** the two calls are the C library's `signal`, declared in
  `session_end/unix.rs`. The standard library links it already, so a game
  grows by no crate.
- **A single frame that blocks isn't bounded by the 3 s**, as it runs on the
  thread that answers. Windows' own limit cuts it off.
- **A capture run hears the system too**, as it heard its window.
- **1,457 counted lines for the 550 estimated:** about 550 of them are the
  subclass moved out of `drops/windows.rs`, counted going and coming. That
  move is where it would have split.
- The log's cause is `log_sink::End::System`, as `App` doesn't hear which it
  was: `QuitCause` and the public API are unchanged.
- While looking for what systemd sends, a page of its LGPL source was
  fetched through a summarizing tool (rule 7). The answer held none of its
  code and nothing came of it; the fact above is from the manual page.

The game was searched (`gh search code`) for `QuitRequested` and `window was
asked to close`: its hook saves nothing on `QuitRequested` (its ticket 0092),
so it gains nothing until it does, and it tests neither line.

Follow-ups: none
Guard: `a_session_that_ends_runs_the_games_last_frames_before_the_answer` (Windows), `a_signal_asks_once_and_its_second_is_the_defaults` and, in CI's `render` job, `a_game_the_system_signals_saves_and_ends_well` (Linux)
Behaviour: shuyi-app: a sign-out, a shutdown or a restart of Windows sends the game `QuitRequested` and runs its frames until it has quit, for 3 s at most, where the process was ended with nothing said
Behaviour: shuyi-app: on Linux and macOS the first `SIGTERM` or `SIGHUP` sends `QuitRequested` and the program exits 0, where it was killed by the signal; a second of the same kind ends it at once
Behaviour: shuyi-app: the log's last line of such a run says `the system ended it (a sign-out, a shutdown or a signal)`
Guides: none, this adds no direction, module or move.
Coordinated: no peers told (the conductor's instruction)
