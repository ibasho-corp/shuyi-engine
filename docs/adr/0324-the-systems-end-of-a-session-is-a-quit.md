# ADR-0324: The system's end of a session reaches the game as a closed window does

- **Status:** Accepted
- **Date:** 2027-01-01
- **Related tickets:** 4633
- **Extends:** ADR-0024 §5 (what sends `QuitRequested` on a desktop); ADR-0104 §1 (the subclass answers `WM_ENDSESSION` too, from a module of its own) and §4 (when the subclass may go: Decision 5)
- **Governs:** `crates/app/src/session_end.rs`, `crates/app/src/session_end/`, `crates/app/src/subclass.rs`

## Context

A game saves on `SystemEvent::QuitRequested` (ADR-0024 §5, ADR-0295),
which came from the window's close alone. A system that ends a session
closes no window:

- **Windows** asks each window with `WM_QUERYENDSESSION`, then sends
  [`WM_ENDSESSION`](https://learn.microsoft.com/en-us/windows/win32/shutdown/wm-endsession).
  With `wParam` true, the session can end any time after every application
  has returned from it. An application may take
  [5 seconds](https://learn.microsoft.com/en-us/windows/win32/shutdown/shutdown-changes-for-windows-vista)
  over it; then the player may end it. miniquad 0.4.11 handles neither, so
  the default answer went back at once.
- **Linux** sends `SIGTERM`, and a closed terminal `SIGHUP`. Both end a
  process that has no handler. systemd may send
  [both, one right after the other](https://man7.org/linux/man-pages/man5/systemd.kill.5.html)
  (`SendSIGHUP=`).
- **macOS** asks the application, which miniquad hands on as the event.

## Decision

1. **One event.** Each of them asks `session_end`, and the next frame hears
   `QuitRequested`, once a run however often the system asks. `App`, the
   screens and the game's hook can't tell it from a closed window. Only
   the log's last line says so (`log_sink::End::System`): `App` isn't
   told, so `QuitCause` stays as it is. A macOS sign-out that comes as a
   close, with no signal, doesn't ask `session_end`: it is a closed window
   in the log too.
2. **Windows: the last frames run inside the message.** The subclass of
   ADR-0104, now `crates/app/src/subclass.rs`, answers a true
   `WM_ENDSESSION` once the game's loop has ended, its saves and its log
   written, or after 3 s (*Tunable*). The frames come from the timer
   miniquad draws from while its window is moved: it is sent
   `WM_ENTERSIZEMOVE`, which starts that timer, and only the timer's
   messages are read. `WM_QUERYENDSESSION` keeps the default's yes, and a
   false `WM_ENDSESSION` does nothing.
3. **A frame is never run inside a frame.** The loop's future is wrapped
   (`session_end::watched`), which knows when it runs and when it has
   ended. A message that comes inside a frame asks, and returns.
4. **Linux and macOS: the C library's `signal`**, declared in
   `session_end/unix.rs`. The handler sets an atomic and puts that
   signal's default back, so a second of the same kind ends the program at
   once, and one `SIGTERM` with one `SIGHUP` is no second. A signal the
   program was started to ignore stays ignored.
5. **The subclass goes when miniquad does both of its jobs.** ADR-0104 §4
   removes it once miniquad reads drops well. It now also needs a miniquad
   that lets a game end before `WM_ENDSESSION` is answered: with drops
   alone mended, only the drops' half goes.

## Consequences

- A game that saves on a close saves at a sign-out, with no change.
- No game can hold a shutdown: `App` quits on the event whatever the game
  does.
- **One frame that blocks isn't cut off by the 3 s**: it runs on the
  thread that answers. Windows' own 5 s cut it, as before. The 3 s bound
  a game whose frames go on and never quit.
- The player's input waits while the last frames run.
- It rests on what miniquad does at `WM_ENTERSIZEMOVE` and `WM_TIMER`. A
  miniquad that changes it makes the wait end at 3 s with nothing saved;
  the row in `crates/app/WORKAROUNDS.md` says what to check.
- A program with a console that is closed, and Ctrl+C, still end at once.
- On macOS the sign-out itself may be cancelled, as macroquad cancels the
  close to let the game save.

## Alternatives considered

- **Running `App::frame` from the handler**: `run` would have to keep the
  `App` in a static, and its end (the session's save, the window's record,
  the log) would be written twice.
- **Answering no to `WM_QUERYENDSESSION` and quitting after**: it shows the
  player a screen that says the game blocks the shutdown.
- **`signal-hook`**: a dependency for two calls. The standard library
  already links the C library that has them.
- **Any second signal ends the program**: a system that sends both would
  lose the save.
