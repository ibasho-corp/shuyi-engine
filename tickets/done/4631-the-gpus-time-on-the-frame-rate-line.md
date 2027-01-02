---
id: "4631"
title: "The frame-rate line shows how long the graphics chip took, in any desktop build"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: done
blocked_by: ["4630"]
nick_input: none
completed: 2027-01-02
---

# 4631 — The frame-rate line shows how long the graphics chip took, in any desktop build

## Context

1. **The request:** a request from the game Tarrowby Idle
   (https://github.com/ibasho-corp/tarrowby-idle, `engine-notes.md`, "One
   line with the frame rate and the GPU's time in a release build").
2. **The job:** tell a game held back by the graphics chip from one held
   back by the display, on the player's machine.
3. *(No friction review: a missing feature.)*
4. **The generic shape:** a game capped at 60 says `60 fps` whether its
   frame took the chip 1 ms or 15. The chip can time its own work
   (OpenGL's `GL_TIME_ELAPSED`), a few frames late. Nothing in the engine
   asks: 2382 plans it for the debug view on the parked wgpu renderer.
5. **An example from another genre:** a shooter's overlay with "GPU 7.2 ms".

**macroquad's own timer can't be used.** `macroquad::telemetry` times a
frame on request with miniquad's `ElapsedQuery`, but in miniquad 0.4.11
(`src/graphics.rs`) `is_available` always answers `false`, `get_result`
always 0, and `is_supported` is `unimplemented!()`. The GL functions it
would call are public in `miniquad::gl` on native. Each one that the driver
lacks panics when called.

## Nick input

None.

## Scope

**In:**
- **From 4630 (done):** the line is `Game::draw_frame_rate` in
  `crates/ui/src/game.rs`, which takes `Pacing::fps` once a second while
  `Settings::show_frame_rate` is on.
- A timer in a file of its own in `shuyi-app`, native only, over
  `miniquad::gl`'s query functions: a few queries used in turn, read when
  their result is ready, never waited for. With none free, the frame isn't
  timed.
- It is used only while the line is on (4630's setting), which the `Frame`
  tells the backend in a new field (`#[non_exhaustive]`, so additive). Off,
  no query is made.
- It runs only where the context is OpenGL 3.3 or newer, or names the
  extension `GL_ARB_timer_query`: read before the first call, since a
  missing function panics. Elsewhere the line is 4630's.
- `Pacing` gains `gpu_us: Option<u32>`: the mean of the last second's
  times, changed once a second, so a session record doesn't grow by a
  report a frame. It is read with a default, so older records load.
  Additive.
- The line reads `60 fps  gpu 2.3 ms`, or `60 fps` where the console is too
  narrow for both.
- `unsafe` named where it is: `crates/app/Cargo.toml`'s comment on
  `unsafe_code` and `lib.rs`'s crate docs. A row in
  `crates/app/WORKAROUNDS.md`: miniquad's `ElapsedQuery` gives no result.
- `docs/platform-backends.md`: where the number comes from, and that it is
  the drawing's time, without the wait for the display.

**Either order with 2382** (GPU times in the profiler, on wgpu): if 2382 is
done, the number comes from the renderer's `gpu_time`, and the backend asks
for timestamps in any build while the line is on; if not, this ticket's own
timer gives it, and 2382 puts its own in its place.

**Out (do not do):**
- The web: browsers round these times or refuse them.
- The debug view, the trace and times per pass (2382, 4143).
- Choosing a quality by the time (3141).
- A fix in miniquad.

## Implementation steps

1. The pure part: which query is free, which is read, the second's mean.
   Tested with a fake timer.
2. The GL part. macroquad draws most of a frame after our code returns, so
   the frame's draws have to be sent before the query ends: a camera change
   does it (`set_default_camera`), and `Stretch` relies on that today. The
   clear at the frame's start comes before our code and is left out. Only
   one such query may run at a time, so check that nothing turns on
   macroquad's own.
3. `Pacing`, the line, the docs.
4. By hand on Nick's PC, a release build of an example with a light frame
   and with a heavy one: the number grows with the load. Write both in the
   notes, with the frame rate on and off the timer.

## Acceptance criteria

- [x] With a fake timer giving 2,300 µs, the line reads
      `60 fps  gpu 2.3 ms`; with none, `60 fps`.
- [x] With the setting off, no query is made (a test counts the fake's
      calls).
- [x] A result that comes 3 frames late, and one that never comes, stop
      nothing.
- [x] On a context older than 3.3 without the extension, no GL query
      function is called.
- [x] In CI's `render` job a run of its own with the timer on (not one whose
      pictures are compared, since the time varies) reports either a time
      above 0 or none, and no error of GL.
- [x] A session record holds at most one report a second for it.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the turn of the queries, late and missing results, the mean, the
  version text read.
- Integration: the `render` job's run.

## Completion notes

- **What shipped.** While the player has the frame rate line on, a desktop
  build of any kind adds the graphics chip's time: `60 fps  gpu 2.3 ms`.
  The timer is `crates/app/src/gpu_time.rs` (which query is free, the
  second's mean, the version text; tested over a fake chip) and
  `gpu_time/gl.rs` (OpenGL's calls). `Frame::time_gpu` turns it on, and
  `Pacing::gpu_us` brings the number back.
- **By hand** (step 4), on Nick's Windows PC with other builds running, so
  the frame rates wobble: the new example `gpu_time` in a release build,
  no frame cap, vsync on, four seconds with the line off and four with it
  on. The number grows with the load:

  | See-through layers over the frame | Line off | Line on | The chip's time |
  |---|---|---|---|
  | 0 | 60 fps | 68 fps | 0.2 ms |
  | 400 | 73 fps | 87 fps | 12.2 ms |
  | 4,000 | 10 fps | 11 fps | 90.1 ms |

  No error of OpenGL's in any. The timer costs nothing that shows above
  the machine's noise.
- **Deviations.** OpenGL ES counts as having no timer: its extension has
  calls of other names, which miniquad doesn't load. A time of 0 is taken
  as none. The first time shows a second or two after the line is turned
  on, as both the mean and the line change once a second. A `Pacing`
  without a time is written as before, so records don't change.
- macroquad's own query stays off: only its `telemetry` turns it on, and
  nothing here calls that.
- Not seen: the line on macOS and on Linux with a real driver. CI's
  `render` job runs the example on Mesa's software OpenGL.
- 2382's clause on this ticket now says what holds.
- Skills: the `shuyi-screen` skill's line on the row names the time.
- Guides: none, this adds no direction, module or move.
- Coordinated: no peers told (the conductor's instruction)

Follow-ups: none

Behaviour: shuyi-app, shuyi-ui: on a desktop the player's frame rate line adds the graphics chip's time (`60 fps  gpu 2.3 ms`) where the console has room for it and the driver can tell.
