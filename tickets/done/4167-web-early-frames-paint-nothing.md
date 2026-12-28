---
id: "4167"
title: On the web, a browser frame the game isn't due for paints nothing
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-12-28
---

# 4167 — On the web, a browser frame the game isn't due for paints nothing

## Context

Found by the audit of 2026-12-22, by reading. Counted from the pacer's
rule; no time was measured.

On the web the browser's `requestAnimationFrame` sets the rate. On a
frame before the cap's due time, `run` (`crates/app/src/lib.rs:664-670`)
calls `platform.hold_input()` and `app.present_again(..)`, which paints
the whole last frame again: every fill, glyph and sprite. It has to:
macroquad's `begin_frame` cleared the canvas before our code ran
(macroquad 0.4.16, `src/lib.rs:401-410`).

| Display | Rate asked | Paints a second today | After |
| ------- | ---------- | --------------------: | ----: |
| 60 Hz | 60 (the default cap) | 60 | 60 |
| 120 Hz | 60 | 120 | 60 |
| 144 Hz | 60 | 144 | 60 |
| 60 Hz | 20 (3345's rest) | 60 | 20 |

So there is no gain at 60 Hz with today's cap. On a faster display about
half the paints go. For 3345, whose rest skips frames the same way, it is
what makes a resting page save any painting at all.

The skip also carries an input path of its own: `Held` in
`crates/app/src/pacing.rs`, `hold_input`, `open_press`, and the pointer's
`set_press_kept` and `kept_taken_back`. It had a bug (2422), and 2424
plans a property test over it.

A canvas nobody draws to keeps its last picture, and miniquad's event
callbacks fill macroquad's queues between frames whether or not a frame
runs, as they do in a slow native frame. So the decision can be made
before the wasm frame starts: the bundle's `animation()` calls
`wasm_exports.frame()` and asks for the next one, and one condition there
is enough.

## Nick input

None.

## Scope

**In:**
- An export of `shuyi-app` on wasm, `shuyi_frame_due() -> i32`, that asks
  the pacer. It answers 1 while the game's loop hasn't started, and in a
  capture run.
- A local patch of `crates/cli/web/mq_js_bundle.js`: `animation()` calls
  `frame()` only when the export is missing or answers 1, or when the
  canvas was cleared. It asks for the next animation frame either way. As
  3307's patch: a README note, a `crates/app/WORKAROUNDS.md` row, a test.
- `frame()` always runs a game frame. A frame someone forces (3043's hide
  event) is never refused.
- The held-input path goes: the skip branch, `hold_input`, `Held`,
  `open_press`, `KeptPress` and what uses them.
- The wheel is summed from the event queue (step 4).
- ADR-0050 §5 and `docs/platform-backends.md` (*The frame cap*) say it.
- A `Behaviour:` line for `shuyi-app`: a controller's button pressed and
  let go between two game frames is missed, as on native today. Today a
  skipped frame still polls it.

**Out (do not do):**
- Removing `App::present_again`: it is public, and the capture mode uses
  it (`crates/app/src/capture.rs:182`).
- A rest rate, or a slower background (3345, 3043).
- A cheaper repeated frame on native: 3345's.
- The browser's clock (3068).

**Either order with 3345:** if 3345 is done, its rest rate goes through
`shuyi_frame_due` instead of the skip, and its web test counts paints; if
not, 3345's step 5 hands the pacer the rest rate and holds no input.

**Either order with 3043:** if 3043 is done, `run` drops the check that
let a lifecycle code past the skip, and its test of a forced early frame
still passes; if not, 3043 needs no such check.

**Either order with 4613** (the web's wheel read by our own script, and
the canvas sized by our own `fit()`): if 4613 is done, its script already
sums the wheel, so step 4's sum serves native alone, and `fit()` sets step
3's flag where it writes the canvas's size; if not, step 4 sums both, and
4613 takes the web's part over and sets the flag.

**From 4173 (done):** `vet_sounds` in `crates/app/src/lib.rs` waits for the
browser's word on the sounds and calls `hold_input` in each frame of that
wait. So `hold_input`, `Held` and what they need stay for that wait alone,
and only the skip branch goes.

**Either order with 2424:** if 2424 is done, its property goes with the
code it tests, and the PR says so; if not, 2424 is closed by this PR as no
longer needed.

**Estimated size:** about 650 lines, half of them removed (code 300,
tests 280, docs 70).

## Implementation steps

1. Move the web's `Pacer` out of `run`'s locals into a `thread_local` in a
   new `crates/app/src/pacing/web.rs`, with the export beside it. It is an
   `#[unsafe(no_mangle)]` function, so it takes the `unsafe_code` allowance
   as `pads/web.rs` does, and `Cargo.toml`'s comment names the file.
2. Split `Pacer::web_frame`: `web_due(now)`, which measures the browser's
   interval and answers, and `ran(now)`, called by the frame that runs. A
   forced frame then counts as one that ran.
3. The bundle's patch. **A resize must force the next frame:** the bundle
   sets `canvas.width`, which clears the canvas, and the page would stay
   black until the next due frame (50 ms at a rest rate of 20). It sets it
   in `resize()` and in its set-window-size import. With a fractional DPI
   `resize()` clears even when the size didn't change, so Rust can't tell
   by comparing sizes: set a flag in the bundle at each place that writes
   `canvas.width`, and clear it when `frame()` runs.
4. **The wheel.** macroquad keeps only the last wheel event's delta
   between two frames (`mouse_wheel_event` assigns it,
   `src/lib.rs:562-566`), and `PointerReader` reads that. With fewer frames
   more is lost, and a trackpad would scroll slower. Sum the deltas from
   the event queue instead: `Replay` in `crates/app/src/keys.rs` gains
   `mouse_wheel_event`, and `Reading`'s `wheel` and `wheel_x` take the sum.
   This helps a slow native frame too.
5. Remove the held-input path. Search `crates/app/src` for each name.
6. Check what else a skipped frame did: `pack_file::pump()` runs at the
   top of the loop, so it now runs on due frames only. Confirm that the
   pack still loads at the same pace while the loading card shows.
7. The web check (below), then the docs and the ADR's amendment.

## Acceptance criteria

- [x] In the `web-render` job, on a page whose game has a cap of 30 and a
      60 Hz animation loop, a count of the page's `drawElements` calls is
      above 0 in frames that run and 0 in the others. (The check that keeps
      the gain.)
- [x] In the same job, a key and a mouse button pressed and let go between
      two game frames each reach the game, in order.
- [x] A resize between two game frames is painted on the next animation
      frame.
- [x] Three wheel events between two frames scroll by their sum.
- [x] Pacer tests: 60 of 120 and of 144 browser frames a second are due at
      a cap of 60, all at 60 Hz, and a forced frame moves the deadline as a
      due one does.
- [x] A test in `shuyi-cli` fails when the bundle's patch is lost, and the
      page still runs with a wasm that lacks the export.
- [x] No name of the held-input path is left in `crates/app/src`, but for
      what 4173's wait uses.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the pacer's due answer and forced frames, on its fake clock; the
  summed wheel; `merge`'s existing tests, unchanged.
- Integration: the page checks above, as a mode or a step of
  `tools/web-check/check.py`.

## Completion notes

Done 2026-12-28. The page asks `shuyi_frame_due` in each of the browser's
animation frames and runs nothing on a 0. Counted by `check.py due` on
Hello, Grid's release page at a cap of 30 under a 60 Hz loop: 30 of 60
frames ran and painted, and the other 30 made no draw call and no clear.
On a copy whose loop doesn't ask, all 60 ran. On a copy without
`canvas_cleared`, the frame after a resize painted nothing.

Deviations:

- **The held input stays for 4173's wait.** 4173 is done and lands first,
  so `hold_input`, `Held`, `open_press` and `KeptPress` stay, used by
  `vet_sounds` alone. Only the skip branch and `Pacer::web_frame` go.
- **2424 stays open**, as the code its property tests is still there. Its
  text says what is left of it.
- `check.py due` counts every draw call miniquad makes
  (`drawElementsInstancedANGLE` too, by which macroquad draws) and every
  clear, not `drawElements` alone.
- It presses the arrow key and the right mouse button, bound to Confirm in
  the saved keys, as the title's menu plays a frame's actions in order: the
  two pressed together give the picture they give frames apart, and another
  one in the other order.
- The wheel's sum has a unit test, not a page check.
- 3043's *Either order with 4167* clause is left as it is, and holds as
  written: pull request 1173 rewrites the same lines, and waits on its merge.

`pack_file::pump()` runs on due frames only. `Stream::pump` takes every
chunk waiting, so a chunk waits one of the game's frames at most, and the
pack loads at the pace it is fetched. No time was measured.

Guard: CI's `web-render` step *A frame that isn't due paints nothing*
(`check.py due`, and a copy that never asks must fail), and
`the_page_asks_whether_a_frame_is_due_before_it_runs_the_game` in
`shuyi-cli`, which also fails on a new write of the canvas's size that sets
no flag.

Behaviour: shuyi-app: on the web a controller's button pressed and let go between two of the game's frames is missed, as on a desktop; a skipped frame used to poll it. Keys, mouse buttons, touches, dropped files and focus changes still reach the next frame that runs, in order.

Behaviour: shuyi-app: every wheel event of a frame counts, on every platform, not the last alone, so a trackpad or a fast wheel scrolls further in a slow frame than it did.

Behaviour: shuyi-app: a web frame before the cap's due time draws nothing, and the page keeps its last picture; after a resize the next frame runs the game even if it isn't due.

No break: no public item changed.

Game: nothing to adopt, the pin's new `shuyi web` brings the page's script with the wasm that answers it. The game's code was searched (`gh search code`) for `present_again`, `frame_cap`, `mq_js_bundle` and `Wheel`: it calls none of them, takes the script from the engine's shell, and reads no wheel itself.

Book: none, the book's chapters name the frame cap as a setting, and what a game sees of it doesn't change.

Skills: none, no schema, template, format or problem code changed.

Coordinated: told 2151, 2233, 2323, 2874, 3230, 4161, 4166, 4173, 4316 and 4603.
Coordinated: 4173 (it lands first; this ticket is based on its branch and keeps `hold_input` and `Held` for its `vet_sounds`).
Coordinated: 4166 (each has its own places in `lib.rs`, `web.rs`, `check.py`, `WORKAROUNDS.md` and the web README; it lands first, and this one merges `main`).
Coordinated: 4161 (the saved form `check.py due` writes, `(frame_cap:Fps(30))`, stays readable).

Follow-ups: none
