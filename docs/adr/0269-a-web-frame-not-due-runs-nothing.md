# ADR-0269: On the web the page asks whether a frame is due before it runs the game

- **Status:** Accepted
- **Date:** 2026-12-28
- **Related tickets:** 4167 (this), 3345 (a resting game), 3043 (the
  background), 4613 (the web's wheel and canvas), 4173 (the wait for the
  browser's word on the sounds), 3330 (the web build on wasm-bindgen)
- **Amends:** ADR-0050 §5 (its last sentence: a web frame that isn't due runs nothing, and holds no input); ADR-0076 §4 (the web's frames that read the system's events without the game are only those of ADR-0267's wait)
- **Governs:** `crates/app/src/pacing/web.rs`, `crates/app/src/pacing.rs`,
  `crates/cli/web/mq_js_bundle.js`, `tools/web-check/check.py`

## Context

On the web the browser's `requestAnimationFrame` sets the rate, and the
frame cap (ADR-0050) says which of its frames run the game. The pacer
answered inside the wasm's frame. By then macroquad's `begin_frame` had
cleared the canvas (macroquad 0.4.16, `src/lib.rs`), so a frame that
wasn't due painted the whole last frame again
(`App::present_again`): at a cap of 60 on a 144 Hz display, 84 paints a
second that showed nothing new. It had also taken macroquad's input, so
the backend held that input for the next frame that ran, by rules of its
own (`Held`), which had a bug (2422).

A canvas nobody draws to keeps its last picture, and miniquad's event
callbacks fill macroquad's queues whether or not a frame runs.

## Decision

1. **The page asks first.** `shuyi-app` exports `shuyi_frame_due() -> i32`
   on wasm (`pacing/web.rs`). The bundle's `animation()`, a local patch,
   calls it in each animation frame and calls the wasm's `frame()` only on
   a 1. It asks the browser for the next frame either way. A wasm without
   the export runs in every frame.
2. **It answers 1 while no loop paces:** before `run`'s loop starts, and
   in a program with a loop of its own (the capture mode). The pacer is a
   thread-local, as the question comes from outside the loop.
3. **A frame that runs is never refused.** `run` runs the game in every
   frame it is given. The pacer splits the question (`due`, which measures
   the browser's interval and moves nothing) from the frame that ran
   (`ran`, which moves the deadline), so a frame someone forces counts as
   one that was due.
4. **A cleared canvas forces the next frame.** Writing `canvas.width`
   clears the canvas, also when a fractional pixel ratio leaves the size
   the wasm sees as it was. The bundle sets `canvas_cleared` at each place
   that writes it, and the next animation frame runs.
5. **A frame that isn't due holds no input.** Keys, buttons, the wheel,
   drops and focus wait in macroquad's queues, as they do through a slow
   native frame. macroquad keeps only the last wheel event between two
   frames, so the backend adds up the wheel's events from the event queue
   (`Replay` in `keys.rs`), on every platform. `hold_input` and `Held` stay
   for the one wait whose frames run without the game: the browser's word
   on the sounds (ADR-0267 §3).
6. **What must go on whether or not the game runs** goes in the page's own
   scripts, not in the loop: the loop now runs on due frames only.

## Consequences

- On a display faster than the cap the extra paints are gone, and a lower
  rate (3345's rest) saves the painting too. At 60 Hz with a cap of 60
  nothing changes.
- A controller's button pressed and let go between two of the game's
  frames is missed, as on a desktop: the browser's gamepads are polled,
  and a skipped frame used to poll them.
- The pack's chunks are copied on due frames only. Each copy takes every
  chunk waiting, so a chunk waits one of the game's frames at most.
- The bundle has a second local patch to carry when it is re-vendored. A
  test in `shuyi-cli` fails when it is lost, or when the file writes the
  canvas's size at a place that sets no flag.
- `check.py due` (CI's `web-render` job) counts the paints of each frame
  and presses a key and a button between two of the game's frames.

## Alternatives considered

- **Keep the skip, and stop macroquad clearing the canvas** (a patched
  macroquad, or a WebGL context that preserves its buffer) — a patched
  crate to carry, or a copy of the buffer on every frame, and every
  skipped frame still holds input.
- **Decide in JS alone**, with the cap handed to the page — a second pacer
  beside the tested one, and the two would drift.
- **`setTimeout` until the due time in place of the browser's frames** —
  the frames would fall out of step with the display.
- **Compare the canvas's size in Rust to find a resize** — a fractional
  pixel ratio clears the canvas with the size unchanged in whole pixels.
