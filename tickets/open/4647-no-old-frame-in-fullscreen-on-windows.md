---
id: "4647"
title: "On Windows, a game in full screen never shows an old frame when an overlay opens over it"
type: bug
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: in-progress
blocked_by: []
nick_input: sign-off
completed:
---

# 4647 — No old frame in full screen on Windows

## Context

1. **The request:** a request from the game Tarrowby Idle
   (https://github.com/ibasho-corp/tarrowby-idle), from a play session on
   2026-12-30. It has no ticket there.
2. **The job:** a player opens the snipping overlay (Win+Shift+S) over a
   game in full screen, and the game's picture stays as it is.
3. *(No friction review: a defect.)*
4. **The generic shape:** a desktop window in full screen on Windows, drawn
   with OpenGL, stays composed with the rest of the desktop, so an overlay,
   a notification or Alt+Tab changes nothing in how its frames are shown.
5. **An example from another genre:** a card game left open in full screen
   while its player answers a message.

**Seen, once, on one machine:** Windows 11, a laptop with an RTX 5090 and
an Intel chip, a 240 Hz screen, the engine at 0.1.0, the game in full
screen. Win+Shift+S made the picture flicker and showed frames from a
moment before.

**Read in the source** (miniquad 0.4.11, `src/native/windows.rs`):
- Full screen is a `WS_POPUP` window of exactly the primary screen's size:
  `set_fullscreen` (268–309) and `get_win_style` (312), and `create_window`
  (893) for a game that opens in it.
- Frames are shown with plain `SwapBuffers` (1287; 735 while a window is
  being resized) on a double-buffered format (`windows/wgl.rs:346`). The
  swap interval is 1 with vsync on (`crates/app/src/window.rs`,
  `conf_from`).
- `Macroquad::present` (`crates/app/src/backend.rs`) clears and draws the
  whole window in each frame, also while a game is paused without the
  focus. So the engine shows no old buffer of its own there.

**The likely cause, not proven here.** Drivers take an OpenGL window that
covers the screen exactly out of the desktop's composition, and an overlay
forces it back. Others report that behavior:
- [SDL issue 12791](https://github.com/libsdl-org/SDL/issues/12791)
  (Windows 11, an RTX 4090): a borderless OpenGL window of the screen's
  size goes into an exclusive-like mode at its first swap, with flicker. An
  SDL maintainer answers that the driver does it on purpose, for speed. It
  is about a flicker and slow Alt+Tab, not about old frames.
- Godot has two modes for this. Its
  [`DisplayServer` reference](https://github.com/godotengine/godot/blob/master/doc/classes/DisplayServer.xml)
  says that in `WINDOW_MODE_EXCLUSIVE_FULLSCREEN` opening another window or
  switching applications triggers a full-screen transition.

**What others do about it:**
- **Larger than the screen, and cut.** Godot's `WINDOW_MODE_FULLSCREEN`
  makes the window 2 pixels larger than the screen, down or to the right,
  on a side with no neighboring screen where there is one
  (`_get_screen_expand_offset`), and cuts the extra off with a window
  region (`_update_window_mouse_passthrough`), both in
  [`display_server_windows.cpp`](https://github.com/godotengine/godot/blob/b729a56c899680fdc5093270d727c5c8f31479a9/platform/windows/display_server_windows.cpp).
  Its OpenGL picture then had to be moved by those rows
  ([commit 763714e7e](https://github.com/godotengine/godot/commit/763714e7e41e0bab2d1d919572133c53bd4a7c72)).
  A border of the window's own was
  [visible at the screen's edges](https://github.com/godotengine/godot/issues/63500).
- **Another window style at the same size.** In the SDL issue,
  `WS_OVERLAPPED` in place of the popup style helped the reporter; another
  person says it doesn't on an Intel Arc.
- **One pixel smaller** put the taskbar over the window, in the same issue.

The issue also names presenting through DXGI, and a setting in NVIDIA's
control panel, "Prefer layered on DXGI Swapchain". That setting tests the
guess with no code (step 1).

**Next to ADR-0136.** The parked move to winit and wgpu (3325–3333)
replaces this window and its swap. This is the small mend before it. On
DX12 or Vulkan the same trial has to be run again, as nothing here says
how those present.

## Nick input

**Sign-off:** on the Windows laptop that showed it, start the game in full
screen, press Win+Shift+S five times, and Alt+Tab away and back five times.
Say whether an old frame or a flicker shows, and whether you see a line at
any edge of the screen. The worker asks for this twice at most: before the
mend, if it can't reproduce the problem itself, and after it.

## Scope

**In:**
- A reproduction first, and a finding that says whether the guess is right.
- **If it is right:** in full screen on Windows the window stays composed,
  for a game that opens in full screen and for one that switches while it
  runs. With:
  - no line or gap at any edge, and nothing drawn on a neighboring screen;
  - the picture the size of the screen, to the pixel: what the game is told
    (`DisplayInfo`), what the skin draws into and where the mouse points
    leave out any row the window has beyond the screen;
  - scaled displays right (100, 125, 150 and 175 %);
  - the way out of full screen as today: the same windowed size and place;
  - the taskbar hidden while the game has the focus.
- **If it is wrong:** the finding, in the completion notes and
  `docs/platform-backends.md`, and a new ticket for the cause found. No
  mend is guessed.
- The mend is on for every game, with no setting: a frame then goes through
  the desktop's composition, which may add some latency. Say so in
  `docs/targets/desktop.md`.
- A row in `crates/app/WORKAROUNDS.md`, *Removed by* 3326.
- A `Behaviour:` line. No API change is expected, and no game changes
  anything: Tarrowby Idle gets it by moving to the release that has it.

**Out (do not do):**
- Which monitor full screen fills, and where the window comes back: 4616.
  Take the rectangle `switch_fullscreen` fills on the day you work this,
  the primary screen's or 4616's.
- An exclusive full screen a player may choose: 3328.
- Presenting OpenGL through DXGI (`WGL_NV_DX_interop2`), or writing a
  driver's profile on the player's computer: if only that works, stop and
  write a ticket.
- winit, wgpu, DX12 and Vulkan: 3325–3333.
- Linux, macOS and the web.
- A fork of miniquad, or an issue or a PR on it (`AGENTS.md`, rule 12).

**Estimated size:** about 400 lines (code 200, tests 120, docs 80).

## Implementation steps

1. **Reproduce, with no change of code.** Run a small example in full
   screen on Windows, and read its present mode with Intel's
   [PresentMon](https://github.com/GameTechDev/PresentMon) before, during
   and after Win+Shift+S. Do it windowed too, and with the NVIDIA setting
   above both ways. The guess holds if the mode changes when the overlay
   opens in full screen, and the flicker goes where it doesn't change.
   Tools and settings on Nick's computer are his: ask before installing
   PresentMon or changing a driver's setting, and put each setting back.
   Without a machine that shows it, ask for the sign-off's first trial.
2. **If the guess fails,** test the other suspects, one change at a time:
   - the two chips: the same trial with the game set to each one in
     Windows' graphics settings;
   - what losing the focus starts: a game may save on `FocusLost` and lower
     its frame rate (`background_cap`; the game that asked does both, at 30
     frames a second). Try a game that does neither.

   Then write the finding and stop.
3. **Choose the mend by measuring,** the least code first: the style alone,
   then the window larger than the screen and cut by a region (2 pixels
   below, or on the right where a screen is below, as Godot does). Keep the
   first whose present mode stays composed on NVIDIA and on Intel. Say in
   the notes which chips were tried.
4. **Where it goes:** `crates/app/src/window/win32.rs`, on the window that
   `drops::miniquad_window` finds, after miniquad has answered
   `set_fullscreen`: it carries the request out later, so a call made at
   once would be undone. `Macroquad::switch_fullscreen` and the first frame
   of a full-screen start (`refresh_fullscreen`) both go through it, and
   leaving full screen takes the region off. If the window is larger, the
   rectangle comes from a pure function of the screens' rectangles, and
   everything that reads the window's size takes the picture's:
   `window_size`, `Platform::display`, the renderer, `capture.rs`, the
   cards, the errors and the pointer. OpenGL counts rows from the bottom, so
   rows added below move the picture up unless the viewport is shifted.
5. Repeat step 1 on the mend, then the sign-off.

## Acceptance criteria

- [ ] The notes have PresentMon's present mode in full screen before,
      during and after the overlay, on the engine as it was, and say
      whether the guess held.
- [ ] If it held: the same trial on the mend shows one mode throughout, a
      composed one, both for a full-screen start and after a switch while
      playing.
- [ ] If it held: a person saw no old frame, no flicker and no line at an
      edge with Win+Shift+S, a notification and Alt+Tab.
- [ ] If it held: a full-screen picture is the screen's size to the pixel,
      and a click in each corner reaches the cell drawn there.
- [ ] **Guard:** a test fails if the window's rectangle or style in full
      screen is again the one the driver takes over (a popup of exactly the
      screen's size).
- [ ] If it didn't hold: the finding is written, a ticket exists for the
      cause, and no code changed.
- [ ] The notes list what nobody tried: a second screen, a scale, a chip.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit, if the window is larger than the screen: its rectangle for one
  screen, a neighbor below, one to the right, both, and a screen at a
  negative place; and the picture's size back from it.
- Unit: the style asked for in full screen and on the way out.
- Manual, in the notes: step 1's table before and after, at two scales, and
  on two screens if there are two.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
