---
id: "4616"
title: "On Windows, Fullscreen fills the monitor the game is on, and the window never ends up off the screen"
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

# 4616 — On Windows, the window stays on its monitor

## Context

Found by the audit of 2026-12-22, by reading `shuyi-app` and miniquad
0.4.11. Nothing was run.

**1. Fullscreen jumps to the main monitor.** miniquad's `set_fullscreen`
(`src/native/windows.rs:268-309`) always calls `SetWindowPos` with 0, 0,
`SM_CXSCREEN` and `SM_CYSCREEN`: the primary monitor.
`Macroquad::switch_fullscreen` (`crates/app/src/backend.rs:297`) adds
nothing on the way in. A player with two screens who moved the game to the
second one sees it jump to the first, over their other work, each time.

**2. Coming back can lose the window.** On the way out, `Place::leaving`
(`crates/app/src/window.rs:265`) returns the place kept on the way in,
unchecked. If that monitor was unplugged or the laptop undocked while the
game filled the screen, the window comes back where no monitor is. The
player hears the game and sees nothing. This is rare.

**3. The first window may hide its last rows.** A new game's window is
784 by 784 (`crates/app/src/lib.rs:1436` tests it), and `conf_from`
(`window.rs:102`) compares it with nothing. The same is true of a size
kept from a larger monitor. On a screen about 800 pixels high, the taskbar
or the screen's edge may cover the last rows, where the engine's screens
name the keys. Windows itself is said to limit such a window to about the
screen's size, so how much is hidden isn't known: step 1 measures it.

3044 (done) left these out because miniquad gives no facts of the
monitors, and 3326 and 3328 plan them for the winit backend, which is
parked. But `shuyi-app` already asks Windows itself
(`window/win32.rs`), and winapi's `winuser` is on.

## Nick input

None.

## Scope

**In:**
- **`window/win32.rs`** gets:
  - `monitor() -> Option<Monitor>`: the rectangle and the work area of the
    monitor the window is on (`MonitorFromWindow` with
    `MONITOR_DEFAULTTONEAREST`, then `GetMonitorInfoW`);
  - `on_a_monitor(place, size) -> bool` (`MonitorFromRect` with
    `MONITOR_DEFAULTTONULL`).
- **Into fullscreen:** `switch_fullscreen` reads the monitor's rectangle
  first, calls `set_fullscreen(true)`, then asks for that size and then
  that position. miniquad carries requests out in order, as the way out
  already relies on.
- **Out of fullscreen:** `Place::leaving` is told whether the kept place is
  on a monitor. If not, the window is centred, as one that opened
  fullscreen is.
- **The first window, only if step 1 shows rows hidden:** on the first
  windowed frame, a pure function `inside(outer, work) -> Option<Rect>`
  says where a window that sticks out of its monitor's work area goes,
  moved first and made smaller only where it must be. It runs once a
  start, never in a capture run or for `open_window`.
- `docs/platform-backends.md`, *The window and the cursor (desktop)*: the
  sentence on where leaving fullscreen puts the window (line 714), and
  which monitor it fills.
- A `Behaviour:` line.

**Out (do not do):**
- A game that opens in fullscreen opens on the main monitor, as today:
  the window's record holds no monitor. 3328 plans its version 2.
- Linux and macOS, a minimum size, a chosen scale: 3328.
- A change to the vendored crates or to the record's format.

## Implementation steps

1. **Measure the first window.** A small example opens a window as tall as
   the screen less 10 pixels, with no change of the display's settings,
   and prints `GetWindowRect`, the client area and `rcWork`. That is the
   case of a 784 window on an 800 screen. Write the numbers in the notes.
   If no more than the window's border sticks out, leave that part out,
   and say so.
2. `win32.rs`'s two functions, each `unsafe` call with its `// SAFETY:`.
   miniquad makes the process aware of the system's scale before it opens
   the window, so all of these answer in the same pixels.
3. `Place`: `entering` and `leaving` stay pure. `leaving` takes the answer
   of `on_a_monitor` as an argument.
4. `switch_fullscreen`.
5. By hand, on a machine with two monitors (Nick's, if it has two; else
   say it wasn't tried): fullscreen on each one, and back; then on the
   second one unplugged, or turned off in Windows' settings, while
   fullscreen.

## Acceptance criteria

- [ ] **Guard:** `Place::leaving` with its place on no monitor centres the
      window in the picture; with it on one, a negative x included, it
      gives the place back.
- [ ] **Guard:** the requests `switch_fullscreen` makes on the way in, as a
      list built by a pure function, are the mode, the size, the position,
      with the numbers of a monitor at (-1920, 0) of 1920 by 1080.
- [ ] The notes have step 1's numbers, and what was decided from them.
- [ ] If the first window's part is kept: `inside` answers nothing for a
      window within the work area, moves one that only sticks out, and
      shrinks one that is too large.
- [ ] The notes say what the two-monitor trial showed.
- [ ] The record's text is unchanged.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `Place`, the list of requests, `inside`.
- Manual: the two monitors, in the notes.

## Completion notes

*(Filled in by the session that completes the ticket.)*
