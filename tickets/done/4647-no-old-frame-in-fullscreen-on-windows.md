---
id: "4647"
title: "On Windows, a game in full screen never shows an old frame when an overlay opens over it"
type: bug
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: done
blocked_by: []
nick_input: sign-off
completed: 2026-12-31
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

- [ ] ~~The notes have PresentMon's present mode in full screen before,
      during and after the overlay, on the engine as it was, and say
      whether the guess held.~~ (not done: dropped, PresentMon needs an
      administrator; the notes have the desktop's own counts instead, and
      the guess held)
- [x] If it held: the same trial on the mend shows one mode throughout, a
      composed one, both for a full-screen start and after a switch while
      playing.
- [ ] If it held: a person saw no old frame, no flicker and no line at an
      edge with Win+Shift+S, a notification and Alt+Tab. (not done: it
      waits for the third sign-off of 4647 itself, which Nick gives before
      its pull request merges; the first two found old frames left)
- [x] If it held: a full-screen picture is the screen's size to the pixel,
      and a click in each corner reaches the cell drawn there.
- [x] **Guard:** a test fails if the window's rectangle or style in full
      screen is again the one the driver takes over (a popup of exactly the
      screen's size).
- [ ] ~~If it didn't hold: the finding is written, a ticket exists for the
      cause, and no code changed.~~ (not done: dropped, the guess held)
- [x] The notes list what nobody tried: a second screen, a scale, a chip.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5): it adds none.
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit, if the window is larger than the screen: its rectangle for one
  screen, a neighbor below, one to the right, both, and a screen at a
  negative place; and the picture's size back from it.
- Unit: the style asked for in full screen and on the way out.
- Manual, in the notes: step 1's table before and after, at two scales, and
  on two screens if there are two.

## Completion notes

**The guess held, on the machine that showed the bug** (Windows 11, an RTX
5090 laptop with an Intel chip, 240 Hz, 2560 × 1600 at 175 %). Hello, Grid,
release builds before and after, started in full screen with an empty save
folder. "Changes" are the display changes Windows announced
(`WM_DISPLAYCHANGE`), "desktop" the frames a second the desktop's compositor
completed (`DCompositionGetFrameId`; 240 when it composes all of them).
On the Intel chip, OpenGL's default there:

| Step | Before: changes, desktop | After: changes, desktop |
|---|---|---|
| it opens in full screen | 1, 41 | 0, 240 |
| a small topmost window opens, closes | 0 then 1, 223 then 74 | 0, 191 to 240 |
| a dim sheet over the screen opens, closes | 0 then 1, 176 then 64 | 0, 240 |
| the real snipping overlay opens, closes | 0 then 1, 215 then 49 | 0, 240 |
| F11 to a window, F11 back | 0 then 1, 240 then 67 | 0, 240 |

- In the driver's mode the desktop's copy of the game was black, or stuck
  hundreds of frames back: the old frames. Each change stopped the frames
  for 60 to 90 ms: the flicker.
- **NVIDIA** (the same trials, chosen for the process alone): no display
  change and 240 before and after, so no flicker was measured there. In a
  bare test window the desktop's count of its own presents stood still in
  full screen and ran once an overlay opened; with the mend it ran in full
  screen too. That is weaker evidence than Intel's.
- **What was tried**, in that bare window: another style at the same size
  (still taken, Intel after the first overlay), a non-client row past the
  screen (still taken), one or two rows below or columns on the right
  (composed on both chips). Two columns on the right were kept: neither
  OpenGL's rows nor the mouse move.
- **One old picture stayed after that mend:** the snipping overlay's still of
  the screen, about 0.1 s old, over a plain window too. These notes first said
  no program can change that. That was wrong: the next part does.
- **Found on the way and mended here,** as the picture had to be the
  screen's size: miniquad rounds the size down on a scaled display, so the
  screen's top row was never drawn at 175 % in full screen. In a window that
  rounding stays as it was.
- **Cost:** the bare window drew 120 to 240 frames a second on the Intel
  chip, where the driver's mode kept 240. Hello, Grid keeps its 60.

**The first sign-off (2026-12-31) didn't pass:** fewer old frames, but some,
with Win+Shift+S. So every way to the screen was measured, with a frame number
read back from it (a bare window at 240 Hz, the real shortcut and Esc):

| Window | The tool opens, twice | Other steps: alone, toast, sheet, covered, focus |
|---|---|---|
| first mend, Intel | back 25 and 30 frames | never back |
| first mend, NVIDIA | back 28 and 28 | back 1 or 2 frames, 16 times in 3 runs |
| a plain window, Intel | back 32 and 26 | not measured |
| a plain window, NVIDIA | not measured | back 1 or 2 frames, 12 times in 2 runs |
| layered, NVIDIA | not measured without the hold | never back, 5 runs |
| the picture held from the keys on, Intel | never back | |
| layered and held, NVIDIA | never back, two runs | |

**In the real game** (Hello, Grid in full screen, frame numbers on), the
shortcut and Esc twice, a dim sheet, a window over the whole screen that takes
the focus, F11 out and in, Alt+Tab away and back five times: 1008 numbers read
back on NVIDIA and 952 on Intel, none lower than the one before, no display
change.

- **The big step was the tool's still,** not the game's buffers: the tool takes
  it, and shows it about 0.1 s later over newer frames. The game now stands on
  its last picture from the keys on (`window/still.rs`), in every window.
- **The small steps were the game's own buffers** (NVIDIA): Windows changes
  between showing them itself and composing them. Every window is now layered,
  which Windows always composes. Waiting for the compositor after each swap
  gave no step either and costs a frame; a copying pixel format didn't help.
- **That hold was not enough:** see the second sign-off.

**The second sign-off (2026-12-31) didn't pass either,** with the snipping tool
only, on a computer at 100 % of its processor. The player's log has seven
openings: the game lost the focus 1.8 to 4.2 s after the keys. In the three slow
ones the hold had ended at its fixed 2 s, and hundreds of frames ran before the
still was taken over. Measured then, with every core busy, three openings:

| After S | What the tool does |
|---|---|
| 0.06 to 0.09 s | its process starts |
| 1.37 to 1.43 s | it makes its overlay, hidden |
| 1.44 to 1.50 s | **it takes the still** |
| 1.50 to 1.56 s | the game loses the focus |
| 1.59 to 1.66 s | the still shows, 32 to 36 frames back at 240 Hz |

- So the still is taken neither at the keys nor after the focus goes, but just
  before. The hold now goes by the tool's process and its overlay window, not by
  a time (`window/still.rs`): while it is coming, and a second once it is up.
- **In the real game,** with the real tool, its own process paused to make it
  slow, and the processor 72 to 99 % busy: the build of the second sign-off went
  back 6 and 7 numbers as a tool opened 4.7 s after the keys; the new one never,
  at 4.7 s (twice on each chip) and at 8.7 s (Intel). Without the pause it never
  did either, in nine openings of 1.6 to 2.2 s.
- **Cost:** the game stands while the tool opens and a second more: 2 to 3 s
  here, about 5 s for the slowest seen, 13 s at most if the tool hangs, 1 s for
  keys that open nothing. Its clock leaves that out. In a networked tick game 5 s
  of silence give the seat to the bot, so a slow tool can cost it.
- **Two clocks, found by CI:** Windows stamps a process's start with its precise
  clock, and the code read the coarse one, up to a tick behind: 46 of 200 starts
  seemed later than a reading taken after them. The hold was not misled, as it
  allows a second before the keys. Both are the precise clock now. The third
  sign-off's build is from before this change.

**Not tried by anybody:** a second screen (this machine has one), scales of
100, 125 and 150 % on a real screen (a test covers the arithmetic), an AMD
chip, a desktop NVIDIA card, Windows 10.

**Deviations:**
- PresentMon was not run: it needs an administrator. The compositor's own
  counts are above.
- The window always grows to the right, also with a screen there: a
  maximized window reaches past its screen the same way, and the region cuts
  it. So the tests have no neighboring screens to choose between.
- The size is changed before Windows applies it, in the backend's window
  procedure and a creation hook, as setting it back afterwards still let the
  driver take the window while the game loaded.

Size: 1,720 counted lines, not split: each part alone leaves old frames, as the first two sign-offs showed, so they are tried and merged as one; about a third is tests and notes
Guard: `a_window_that_fills_the_screen_is_never_exactly_the_screen` and
`a_real_window_opens_and_stays_wider_than_the_screen_and_cut_to_it` (the
rectangle, at its creation, at each move and after a switch);
`only_this_module_asks_macroquad_for_the_windows_size_and_camera` (every
reader of the size); the second also holds the window layered, in each mode;
`the_snipping_tools_still_is_never_older_than_the_screen` (every rate, and a
tool that takes up to 11 s);
`a_process_starts_between_the_times_read_around_it` (one clock for both)
Behaviour: shuyi-app: on Windows, a game in full screen stays in the desktop's composition: no flicker and no old frame of the game as an overlay opens, and perhaps a little more latency
Behaviour: shuyi-app: on Windows, while the snipping tool opens (Win+Shift+S, Print Screen), the game stands on its last picture until the tool has shown its still, and its clock leaves that time out
Behaviour: shuyi-app: on Windows, the game's window is a layered one, fully opaque, so Windows always composes it
Behaviour: shuyi-app: in a build with debug tools, `SHUYI_FRAMES=<file>` draws the frame's number and logs each picture shown
Behaviour: shuyi-app: on Windows on a scaled display, the game is told the screen's exact size in full screen (2560 × 1600, where it was 2558 × 1599 at 175 %)
Book: none, no public item changed
Skills: none, no schema, template, format or problem code changed
Coordinated: no peers told (the course's conductor asked for no messages)
Follow-ups: none
