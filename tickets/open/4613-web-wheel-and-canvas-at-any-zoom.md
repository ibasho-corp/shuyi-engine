---
id: "4613"
title: "On the web, one click of the wheel scrolls one row and the picture stays sharp at any zoom and display scale"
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

# 4613 — The web's wheel and canvas hold at any zoom

## Context

Found by the audit of 2026-12-22, by reading. The web build was measured
and checked at 100 % zoom and one device pixel per CSS pixel alone
(`tools/web-check/check.py:369` sets `device_scale_factor=1`). Two things
are wrong at any other ratio: a browser zoomed to 110 or 150 %, and
Windows' display scales of 125 and 150 %.

**1. The wheel.** The bundle (`crates/cli/web/mq_js_bundle.js`) sends
`mouse_wheel(-e.deltaX, -e.deltaY)` and never reads `deltaMode`. The
engine divides by a fixed 100 (`NOTCH`, `crates/app/src/pointer.rs:63`),
and `Notches::turn` keeps what is left over. What the code shows:

- a click worth less than 100 scrolls nothing by itself. 2413 measured
  100 in Chromium on Windows at 100 % zoom, and nothing else;
- miniquad's `mouse_wheel` takes whole numbers (`i32`), so a trackpad's
  step under 1 is dropped, not summed;
- a wheel set to scroll a page at a time (`deltaMode` 2) sends 1, a
  hundredth of a row.

What is expected and not measured: Chromium gives CSS pixels, so a click
would be about 91 at 110 % zoom and 67 at 150 %. Then the first click does
nothing, and at 150 % three clicks (66 each, cut to a whole number: 198)
scroll one row.

**2. The canvas.** The bundle's `resize()` makes the canvas
`clientWidth * devicePixelRatio` wide. `clientWidth` is a whole number of
CSS pixels, but the box is `100vw`, which needn't be. In a window 1,903
device pixels wide at 125 % the box is 1,522.4 CSS pixels, `clientWidth`
is 1,522, and the canvas gets 1,902 pixels for a box of 1,903. The browser
stretches the picture by one pixel, which smears pixel art that
`ScaleMode::Integer` had put on whole pixels. The same happens to the
height.

**3. Maybe the pointer.** `mouse_relative_position` multiplies by the
live ratio, while the canvas is sized only at the start and on the
window's `resize` event. Where the ratio changes and that event doesn't
come (a window moved to another monitor, say), every click would land
beside the pointer. Chromium is said to send the event then. Nobody tried
Firefox or Safari, so this part is checked first, and fixed only if it is
real.

3330 (parked) would replace all of this code with the `wasm-bindgen`
build. This ticket is for the page 0.1.0 ships.

## Nick input

None.

## Scope

**In:**
- **The measurement** (step 1), in the completion notes as a table.
- **The wheel read by our own script.** `crates/cli/web/mouse.js` listens
  for `wheel` on the canvas and hands the sum since the last read over in
  hundredths of a click, sideways too. `crates/app/src/pointer/web.rs` puts
  it into `Reading::wheel` and `wheel_x`, in place of macroquad's
  `mouse_wheel()`, as it does for the side buttons. The plugin's version
  goes up by one in both files. How a `WheelEvent` becomes hundredths:
  - by lines (`deltaMode` 1): the lines a click is, as measured (3 is
    said to be usual);
  - by pages (`deltaMode` 2): one click for each event, by its sign;
  - by pixels: by what the measurement shows is steady at every zoom.
    Candidates: `deltaY * devicePixelRatio` over its value at 100 %, or
    the older `wheelDeltaY`, said to be 120 a click.
- **The canvas's exact size.** An engine function `fit()` sets the
  canvas's `width` and `height` from a `ResizeObserver` on
  `device-pixel-content-box`; where a browser lacks that box, from
  `Math.round(rect.width * devicePixelRatio)` of
  `getBoundingClientRect()`. If the size differs, it calls
  `wasm_exports.resize`. It takes the place of the bundle's
  `window.onresize` once the game has started. A box of 0 by 0 (a hidden
  pane) changes nothing.
- **The pointer's scale** is `canvas.width / rect.width`, not the ratio, so
  the pointer and the picture agree in every frame. The bundle's global
  function is replaced from outside, as 2435 does with its key table.
- `WORKAROUNDS.md`'s row on `-deltaY`, the comment on `NOTCH`, and
  `crates/cli/web/README.md`.
- **From 4167 (done)** (a frame the game isn't due for runs no wasm): the
  backend adds up the wheel's events of a frame (`Replay` in
  `crates/app/src/keys.rs`); on the web this script's sum takes its place.
  `fit()` sets the bundle's `canvas_cleared` where it writes the canvas's
  size, so that the next frame runs.

**Out (do not do):**
- Counting a small first step as a whole click. A light touch on a
  trackpad would then move a row. It needs recordings of trackpads first.
- A plain mouse on macOS, whose steps the system speeds up and slows
  down: note what is known. It is a follow-up if someone records it.
- The wheel on Windows, macOS and Linux.
- Listening again for each change of the ratio (`matchMedia`), unless step
  1 shows a browser that needs it.
- Changing the vendored bundle.

## Implementation steps

1. **Measure first.** A page in the scratchpad that logs each
   `WheelEvent`'s `deltaY`, `deltaMode`, `wheelDeltaY` and
   `devicePixelRatio`, and each `resize`. In Chromium and Firefox on
   Windows, at zooms of 100, 110, 125 and 150 %, turn the wheel three
   clicks: Win32's `mouse_event` with `MOUSEEVENTF_WHEEL` and 120 sends a
   real one from PowerShell. Log too whether a zoom sends `resize`. If a
   click is 100 at every zoom, drop the wheel's part and say so.
2. `mouse.js` and `pointer/web.rs` for the wheel. The turning of an event
   into hundredths is one pure JS function, so js-tests can call it.
3. `fit()` and the pointer's scale, in an engine script of their own.
4. The tests, `check.py` at other ratios, the docs.

## Acceptance criteria

- [ ] The notes have the table of step 1 with each browser's version.
- [ ] **Guard**, js-tests: at ratios 1, 1.1, 1.25 and 1.5 the recorded
      event of one click gives one click's hundredths; an event by lines
      and one by pages give one click each; ten events of 0.5 pixels add
      up to one of 5; two events before a read give their sum.
- [ ] **Guard:** `check.py boot` runs Hello, Grid at `device_scale_factor`
      1.25 and 2 with an odd viewport width and height. `canvas.width` and
      `height` equal the box's device pixels (the observer's own numbers),
      and a mouse event at the box's middle reaches the wasm at the
      canvas's middle.
- [ ] At a ratio of 1 the picture and the wheel are as before.
- [ ] `git diff` on `crates/cli/web/mq_js_bundle.js` is empty.
- [ ] A `Behaviour:` line for `shuyi-app` says how the wheel changed.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `pointer.rs`'s wheel tests with the web's new unit;
  `crates/cli/src/web.rs`'s comparison of the plugin's functions and
  version with the Rust side.
- Browser: the js-tests and the two ratios above.

## Completion notes

*(Filled in by the session that completes the ticket.)*
