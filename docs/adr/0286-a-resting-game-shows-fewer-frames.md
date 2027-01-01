# ADR-0286: A resting game shows fewer frames until input or steady motion

- **Status:** Accepted
- **Date:** 2026-12-30
- **Related tickets:** 3345 (this), 4627 (a lower rate without the focus),
  4629 (a repeated frame drawn from a kept texture), 3013 (the Steam
  Deck's power), 4167 (the web's frames)
- **Amends:** ADR-0050 §5 (the pacer paces to the lower of the cap and the rest rate, and "Off" waits at rest); ADR-0046 §7 (a record has the input latency, and the summary its spread)
- **Governs:** `crates/platform/src/app/rest.rs`,
  `crates/ui/src/frame_cap.rs`, `crates/app/src/pacing.rs`,
  `crates/app/src/pacing/web.rs`, `crates/ui/src/perf.rs`

## Context

A turn game sits still most of the time, and still ran, drew and painted
60 frames a second: heat and battery for a picture that doesn't change.
3013's budget for an idle battle map on the Steam Deck is 8 W.

- **An idle map isn't frozen.** Its water changes four times a second, so
  a rule that waits for a second of equal pictures never rests there.
- **Redrawing only on a change isn't open to us.** macroquad 0.4.16
  clears the window at the start of every frame, and its loop doesn't wait
  on the system's events. So a resting game shows frames less often, not
  never.
- **The frame hash can't tell.** It covers what happened, never the
  picture (ADR-0072).
- Slower frames make the first key press after a rest wait longer, and
  nothing measured how long a press takes to reach the screen.

## Decision

1. **The policy is the game's:** `GameSettings::REST`, a
   `shuyi_ui::frame_cap::Rest`. The default rests at 20 frames a second
   after 60 quiet frames; `Rest::NEVER` doesn't rest. `with_idle(after,
   fps)` adds a second rate for a game nobody touches, though its picture
   moves; none by default.
2. **`App` finds the rest** (`app/rest.rs`), so every backend rests alike
   and a test sees it with no window:
   - a frame is **quiet** when it read no input, no system event and no
     reload, no key, button or press is held, the debug view, the reload
     errors and the fullscreen flag are the last frame's, and no screen
     called `Ctx::keep_awake`;
   - a frame is **changed** when its glyph buffer, background or look is
     not the last frame's: `App` keeps a copy and compares;
   - the game **rests** once the last `after_frames` frames were quiet and
     at most half as many of them changed as the rest shows in that time
     (10 of 60 by default). With no cap a frame counts for its time at 60 a
     second, so a faster display neither rests sooner nor swings;
   - it **wakes** on a frame that isn't quiet, or on the third changed
     frame in a row, and the count starts again.
3. **Half, so the rate can't swing.** Motion in every frame of the rest
   rate would otherwise rest, wake and rest again.
4. **The rate is on the frame.** `Frame::rest` is the rate while at rest,
   never over the cap, the player's or a window without focus's
   (ADR-0285), whichever is lower. The pacer paces to the lowest of the
   three, and once it is `None` the next frame is due at once. `Pacing::resting` reports it.
   On the web `shuyi_frame_due` answers by the same pacer (ADR-0269).
5. **The game runs on at rest**, in fewer and longer frames: its clock, its
   fixed steps and its timers. The rest changes only when frames come, and a
   session record holds each frame's time, so it replays the same.
6. **A load never rests.** The errors of a failed one do, and so does a game
   paused without focus.
7. **`FrameRecord::input_us`** is on the record of the frame after one that
   read input: from the start of that frame to the start of this one, when
   its swap is over. It adds no clock read. `run --perf` sums it up as
   `input`. It leaves out what the input waited before a frame read it, at
   most the time between two frames, as macroquad gives an event no time.

## Consequences

- A still map or menu is drawn 20 times a second in place of 60, in every
  game, with nothing to set.
- An idle clip shows up to 50 ms late, and motion that starts by itself
  shows its first three frames at the rest rate. A screen that can't have
  that calls `keep_awake`.
- A map whose clips run out of step (`TilePhase::ByTile`) may change too
  often to rest.
- The first press after a rest waits up to 50 ms, and `input_us` shows what
  follows it.
- Each frame of a game that may rest costs a compare of its glyph buffer,
  and a copy when it changed, into memory it keeps.

## Alternatives considered

- **Wake at once on an event** (miniquad's `blocking_event_loop`): another
  loop for every platform. It waits until the measured latency asks for it.
- **A hash of the picture** in place of the copy: it reads every cell in
  each frame, where a compare stops at the first difference and takes about
  as long when there is none.
- **A rest found by each backend:** the rule would be written once a
  backend, and the Harness couldn't test it.
- **Rest only when nothing changes:** the idle battle map never would.
