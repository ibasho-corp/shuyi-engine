---
id: "4614"
title: "A game that can't open its window says so in a message box and in its log"
type: bug
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4614 — A game that can't open its window says so

## Context

Found by the audit of 2026-12-22, by reading the code. Nothing was run.

`run_app` (`crates/app/src/lib.rs:594-599`) calls
`macroquad::Window::from_config`, and everything that could tell anyone of
a failure is set up inside `run`, once the window exists: the log file and
the panic hook (`install_log`, line 611) and the crash reports
(`crash::install`, line 648).

miniquad 0.4.11 panics before that when it can't make the window or its
OpenGL context:

| System | Where | The panic |
| --- | --- | --- |
| Windows | `native/windows.rs:1172` | `Failed to load opengl32.dll.` |
| Windows | `native/windows/wgl.rs:228-279` | `WGL: failed to set pixel format for dummy context`, `WGL_ARB_pixel_format is required` |
| Windows | `wgl.rs:355`, `:385-458` | `usable_count > 0`, `WGL: Driver does not support requested OpenGL version` and its like |
| Linux | `native/linux_x11.rs:659` | `XOpenDisplay() failed!` |
| Linux | `lib.rs:471` | `X11 backend failed` (a library it opens itself is missing, which the launcher's check of ADR-0193 can't see) |

A PC on Microsoft's basic display driver or a virtual machine without its
video driver has only Windows' own OpenGL 1.1 and ends here; some remote
desktops may too. miniquad shows its window only after the context is
made, and a new game's release program has no console
(`templates/shuyi-default/base/crates/game/src/main.rs:5`). So the player
double-clicks the game and nothing happens at all, and there is no log and
no crash file to send.

ADR-0136 §3 and 3326 plan this message box for the winit backend alone,
which is parked. 0.1.0 ships the macroquad backend.

## Nick input

None.

## Scope

**In:**
- **The log first, on native.** `run_app` calls `install_log` before the
  window opens. It installs the panic hook too (`log_sink.rs:114`), so the
  panic's line is in `latest.log`. On the web the order stays as it is:
  that hook must chain miniquad's, which its start sets. A capture run
  keeps today's order (3388 changes what it does with files).
- **The failure caught, on native.** `run_app` runs `from_config` inside
  `catch_unwind`. A static flag, set on `run`'s first line, says whether
  the window opened. Caught with the flag unset, the panic is a start
  failure: `start_failure::tell`, then exit code 1. With the flag set, the
  panic goes on as it does today (`resume_unwind`).
- **`crates/app/src/start_failure.rs`:**
  - `message(title, panic, log_path) -> String`, pure. Three cases: no
    usable OpenGL, no display to open a window on, and a system library
    missing; and one for anything else. For the first: "<game> can't
    start: this computer's graphics driver doesn't offer the OpenGL it
    needs. Update the graphics driver. In a virtual machine or over a
    remote desktop the game may not run." Each ends with "Details:" and
    the log's path;
  - `tell(title, text)`: stderr always, then the dialog. Windows:
    `MessageBoxW` (winapi's `winuser`, on already). macOS: `osascript`,
    the text passed as an argument, never put into the script. Linux:
    zenity, kdialog, xmessage, in the launcher's order
    (`crates/cli/src/export/launcher.sh:36`).
- **No dialog** in a build with debug assertions, in a capture run, or
  with `SHUYI_NO_DIALOG=1`: a box nobody can click would hang an unattended
  run. CI's steps that start a release program, and `shuyi export --run`,
  set it.
- `docs/platform-backends.md`, `docs/targets/desktop.md` (*what a player
  sees when it can't start*, and the variable), and one line in the
  `shuyi-ship` skill.

**Out (do not do):**
- A software renderer, or asking for an older OpenGL.
- The winit backend (3326), which can call `tell`.
- A crash report file for this case: the log has the panic, and the
  storage's report needs a game that ran.
- The web page's own errors (3052).

## Implementation steps

1. Move `install_log` for native, and pass its `LogFilter` into `run`.
   Check that nothing it calls needs the window: `pacing::seconds` reads
   an `Instant` on native.
2. The flag, `catch_unwind` and the exit code. `run`'s own game panics are
   caught in `frame_or_crash` and exit with 101 as before.
3. `start_failure.rs`, with the table above as its tests' inputs, copied
   from miniquad's source.
4. The three dialogs. Try each that the session's machine can show, from
   a small example that calls `tell`.
5. Find every place that starts a release build with no capture plan
   (`rg 'export --run|--run' .github crates/cli/src`), and set the variable
   there.
6. Once by hand, a real failure. On Windows, a virtual machine or Windows
   Sandbox without a GL driver; on Linux, `DISPLAY` unset. Say in the
   notes what was seen, and what was not tried.

## Acceptance criteria

- [ ] **Guard:** a test's child process whose window can't open (Linux in
      CI, no `DISPLAY`) exits with 1, and leaves a `latest.log` with the
      panic's line and a stderr that holds the message.
- [ ] `message` gives the right case for each row of the table, and its
      general text for an unknown panic.
- [ ] With `SHUYI_NO_DIALOG=1`, in a debug build and in a capture run, no
      dialog program or call is reached (the choice is a pure function,
      tested).
- [ ] A panic in a running game still writes its crash report and exits
      with 101 (the existing tests).
- [ ] The web build installs its log and hook inside `run`, as before.
- [ ] The notes say what a real Windows failure showed, or that none was
      tried.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `message` over each known panic; when a dialog shows.
- Integration: the child process above, beside `tests/crash_hook.rs`.

## Completion notes

*(Filled in by the session that completes the ticket.)*
