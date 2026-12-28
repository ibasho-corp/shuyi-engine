---
id: "4167"
title: On the web, a browser frame the game isn't due for paints nothing
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: in-progress
blocked_by: []
nick_input: none
completed:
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

- [ ] In the `web-render` job, on a page whose game has a cap of 30 and a
      60 Hz animation loop, a count of the page's `drawElements` calls is
      above 0 in frames that run and 0 in the others. (The check that keeps
      the gain.)
- [ ] In the same job, a key and a mouse button pressed and let go between
      two game frames each reach the game, in order.
- [ ] A resize between two game frames is painted on the next animation
      frame.
- [ ] Three wheel events between two frames scroll by their sum.
- [ ] Pacer tests: 60 of 120 and of 144 browser frames a second are due at
      a cap of 60, all at 60 Hz, and a forced frame moves the deadline as a
      due one does.
- [ ] A test in `shuyi-cli` fails when the bundle's patch is lost, and the
      page still runs with a wasm that lacks the export.
- [ ] No name of the held-input path is left in `crates/app/src`, but for
      what 4173's wait uses.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the pacer's due answer and forced frames, on its fake clock; the
  summed wheel; `merge`'s existing tests, unchanged.
- Integration: the page checks above, as a mode or a step of
  `tools/web-check/check.py`.

## Progress

Done: the pacer, the export, the bundle's patch and the wheel (b7e5397fa);
4173's branch (7ef7bfb46) merged in, and `hold_input` and `Held` kept for
its wait alone; `check.py due`, its `ci.yml` step, the `shuyi-cli` guard,
ADR-0269, the README, `WORKAROUNDS.md` and `docs/platform-backends.md`.
`stream.pump` takes every chunk waiting, and only `resize()` and
`sapp_set_window_size` write the canvas's size.

Next: the tests, `check.py due` on a fresh page, `gates --fast`,
`docs-rules`; close 2424, hand over to 3345, 3043, 4613; the notes; the PR,
based on 4173's branch until that is merged. 4166 (#1171) lands before too.

Local browser: PLAYWRIGHT_BROWSERS_PATH at a folder holding this machine's
Chromium 1255 under the name `chromium_headless_shell-1259`.

Coordinated: told 2151, 2233, 2323, 2874, 3230, 4161, 4166, 4173, 4316 and
4603.
Coordinated: 4173 (lands first; this ticket keeps `hold_input` and `Held` for
its `vet_sounds`, and is based on its branch).
Coordinated: 4166 (separate places in `lib.rs`, `web.rs`, `check.py`,
`WORKAROUNDS.md` and the web README; whoever lands second merges `main`).
Coordinated: 4161 (the saved form `check.py due` seeds stays readable).

## Completion notes

*(Filled in by the session that completes the ticket.)*
