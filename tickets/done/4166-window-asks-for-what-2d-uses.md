---
id: "4166"
title: The window and the web canvas ask the GPU only for what a 2D frame uses
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-28
---

# 4166 — The window and the web canvas ask the GPU only for what a 2D frame uses

## Context

Found by the audit of 2026-12-22, by reading `shuyi-app`, macroquad
0.4.16 and miniquad 0.4.11. Nothing was measured on a device. Three
defaults nobody chose cost every game GPU memory, and the first a resolve
of the whole window each frame.

**1. A window on Windows is probably multisampled by accident.**
`conf_from` (`crates/app/src/window.rs:102-129`) sets no `sample_count`,
so miniquad's default of 1 holds (`conf.rs:284`). On Windows,
`gl_choose_fbconfig` counts a pixel format with 0 samples as lacking
something when more than 0 are asked for
(`native/windows/wgl.rs:121`), so any multisampled format beats the plain
one. Ticket 3287 saw it without the cause: "a multisampled window (this
machine's GPU samples at a quarter and three quarters of a pixel)". On
Linux, GLX asks only above 1 (`linux_x11/glx.rs:473`), so it is safe; EGL
passes the number on as "at least" (`egl.rs:196`).

**2. The web canvas takes WebGL's defaults.** The vendored bundle calls
`canvas.getContext("webgl")` with no attributes, which means
antialiasing, alpha and depth on. Browsers usually give 4 samples.

The renderer draws rectangles on whole physical pixels, tests no depth,
and shows nothing of the page through the canvas, so none of it changes
the picture. By arithmetic, colour and depth-stencil at 2560 × 1600 are
4.1 M pixels × 8 bytes = 33 MB plain, 66 MB at 2 samples and 131 MB at 4.

**3. Each draw call's buffers are three times too big.** macroquad gives
each draw-call slot its own vertex buffer (10,000 × 40 bytes) and index
buffer (5,000 × 2 bytes), 410 KB, and keeps them for the run
(`quad_gl.rs:682-700`). Everything drawn here is quads: 4 vertices and 6
indices. The index limit ends a call at 833 quads, 3,332 vertices, so two
thirds of each vertex buffer can never be used. The first game's worst
frame had 58 draw calls (research 3034): 24 MB of buffers. With 4,096
vertices and 6,144 indices both fill up together at 1,023 quads: 176 KB a
slot, 10 MB for that frame, and slightly fewer calls. Most of that game's
frames have 1 to 7 calls, where it saves under 2 MB.

## Nick input

None.

## Scope

**In:**
- `sample_count: 0` in `conf_from`, but 1 on macOS, where miniquad hands
  the number to `setSampleCount`.
- `index.html` makes the canvas's context itself, before the bundle asks
  for it: `getContext("webgl", { antialias: false, alpha: false, depth:
  false, stencil: false })`. A later `getContext("webgl")` returns the
  same context, so the bundle stays as vendored. A row in
  `crates/app/WORKAROUNDS.md`.
- The draw-call capacities as named constants, used wherever a window
  opens.
- No public API changes. The picture stays the same.

**Out (do not do):**
- The double-size target of a half-size backdrop (3287, ADR-0052's rule
  of the raster): it stays, also where the window isn't multisampled any
  more.
- Depth or antialiasing for 3D (3104 and 3121): that painter asks
  for it then, or draws into a target of its own.
- Any claim about frame time before 3340 has a number.
- Joining draw calls (4185).

**Either order with 3341:** if 3341 is done, its counter's limits move
with the constants (a call is full at 6,138 indices or 4,092 vertices),
and its unit test of 833 and 834 quads becomes 1,023 and 1,024. Its
stress frames keep their counts: `text` is still 5 draw calls (3,200
glyphs at 1,023 a call are 4, and the clear rectangle). If not, 3341
builds its counter on these constants.

## Implementation steps

1. **See it first.** On the Windows machine and in a browser, find the
   sample count before the change: `gl.getContextAttributes()` and
   `gl.getParameter(gl.SAMPLES)` on the web; on Windows, `GL_SAMPLES`
   through a throwaway program, or the split pixels of 3287's half card
   drawn straight. Write both in the notes. If Windows shows 0 or 1, say
   so: the change is then a guard for other drivers.
2. `window.rs`: `sample_count: if cfg!(target_os = "macos") { 1 } else {
   0 }`, with a comment that names `gl_choose_fbconfig`.
3. `window.rs`: `DRAW_CALL_VERTICES: usize = 4_096` and
   `DRAW_CALL_INDICES: usize = 6_144`, and a function that wraps the
   miniquad `Conf` in `macroquad::conf::Conf` with them, `update_on: None`
   and `FilterMode::Linear`, as macroquad's own `From` does. Leave
   `conf_from`'s return type alone, since many tests read it. Use the
   function at both `Window::from_config` calls (`crates/app/src/lib.rs:554`
   and `598`).
4. Check that nothing hands `geometry` more than 4,096 vertices at once:
   it cuts the rest with only a warning. The backend's other shapes are
   `draw_text` (a quad a glyph) and `draw_rectangle_lines`.
5. `index.html`: make the context in a script before `load(...)`. The
   bundle's default is WebGL 1; if it is ever asked for WebGL 2, its
   `getContext("webgl2")` would give null, so say that in the comment.
6. The `WORKAROUNDS.md` row (`cargo xtask check-pins` reads its marker).

## Acceptance criteria

- [x] A unit test holds `conf_from`'s `sample_count` for each system.
- [x] A unit test ties the two capacities: both are full at the same
      number of quads (1,023), and names macroquad 0.4.16, so a bump checks
      it again.
- [x] A test in `crates/cli/src/web.rs` fails when the page doesn't make
      the context, with those attributes, before `load(...)`.
- [x] The `web-render` job checks that `getContextAttributes()` has
      `antialias`, `alpha` and `depth` false on a page it boots.
- [x] The render card matches the raster in the `render` and `web-render`
      jobs.
- [x] The notes give the sample count before and after on Windows and in
      Chromium, and the memory figures marked as arithmetic.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the configuration and the constants; the page's order of scripts.
- Integration: the render card on desktop and web; the attributes read by
  `tools/web-check/check.py`.

## Completion notes

**Done.** `conf_from` asks for 0 samples (1 on macOS); both places the
backend opens a window go through `macroquad_conf`, with 4,096 vertices
and 6,144 indices a draw call; `index.html` makes the canvas's context
without antialiasing, alpha, depth or stencil.

**Deviation.** With `alpha: false` alone, the web's window could not be
read back: macroquad copies it into an RGBA texture, which WebGL refuses
from a canvas with no alpha, so the render card failed (every pixel over)
and the live link's picture would have been empty. `index.html` also
makes that one copy, from the canvas, RGB. The vendored bundle is
unchanged; the row is in `crates/app/WORKAROUNDS.md`.

**Sample counts.**

| Where | Before | After |
|---|---|---|
| Windows (this machine's GPU), `GL_SAMPLES` | 2 (1 sample buffer) | 0 (no sample buffer) |
| Chrome 156, `gl.SAMPLES` | 4, with `antialias`, `alpha`, `depth` true | 0, all three false |

So Windows was multisampled by accident, as the ticket suspected.

**Memory, by arithmetic** (not measured), at 2560 × 1600: colour and
depth-stencil at 8 bytes a pixel a sample are 33 MB plain, 66 MB at 2
samples and 131 MB at 4. Windows goes from about 66 MB to 33 MB; the web,
with no depth, from about 131 MB to 16 MB of colour. A draw call's
buffers go from 410 KB to 176 KB: 24 MB to 10 MB for a frame of 58 calls.

**Checked by hand.** The render card on Windows: 3 of 3 captures passed, 0
pixels over. In Chrome, the card and the half card passed with 0 pixels
over; the third capture needs CI's window size, so `web-render` runs it.
No step hands `geometry` more than 4,096 vertices: the backend draws
quads, glyph by glyph, and `draw_rectangle_lines` (16 vertices).
`web-render`'s new check runs in CI: Playwright isn't installed here.

Follow-ups: none

Behaviour: shuyi-app, shuyi-cli: a window is asked for no multisampling and a draw call holds 1,023 quads instead of 833; a web page's canvas has no antialiasing, alpha or depth. The picture is the same.

Book: none, no page names the window's samples or the draw calls' buffers, and nothing a game uses changes.

Skills: none, no schema, template, format or problem code changes.

Coordinated: told 2323, 2874, 4167, 4173 and 4603 before the first edit. 4167 also edits `WORKAROUNDS.md`, `lib.rs`, `web.rs` and `check.py`, 4173 `check.py`, in separate places: whoever lands second merges `main`.
