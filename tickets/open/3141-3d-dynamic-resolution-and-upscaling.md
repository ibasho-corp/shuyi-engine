---
id: "3141"
title: "Dynamic resolution and upscaling in 3D: the 3D view drawn smaller under load and rebuilt by a temporal upscaler of our own, with SMAA as a further choice"
type: feature
milestone: "Engine: 3D"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["3140"]
nick_input: none
completed:
---

# 3141 — Dynamic resolution and upscaling in 3D

## Context

From the game-vocabulary list of 2026-12-13 (`docs/ROADMAP.md`, *A
game-vocabulary list*): a public list of about 400 terms that people
hand to an agent so a game looks and feels right. Nick, 2026-12-20: "we
need all of this ticketed", after the MVP. This ticket takes its terms:
Dynamic Resolution, TSR (Temporal Super Resolution), SMAA, FXAA, MSAA.

No ticket lets a 3D view render below the window's size, so a weak
target has one choice: drop effects. The 3D view draws into an offscreen
target of its own (3104), so that target alone can shrink; the cells and
2D layers over it are the rest of the frame and keep their size.

**The controller needs a time every player's build has.** 2382's GPU time
is a debug tool: a build without debug tools never asks for timestamp
queries (`shuyi_ui::DEBUG_TOOLS`, `crates/ui/src/lib.rs`), and WebGL 2, a
weak target this is for, probably gives none at all (ADR-0136 §9). A
controller that reads only that time would never move in a shipped game.
So it runs on the time between presented frames, which every backend
knows, and a GPU time makes it better where there is one.

Amended 2026-12-22 (audit): the scale follows the frame time in every
build, a GPU time is an improvement and no longer the only source, and the
false claim about 3231 is gone.

## Nick input

None.

## Scope

**In:**
- `render_scale: Fixed(percent) | Dynamic { min, max, target_ms }` on a
  3D view. Only the view's own target changes size.
- **The controller**, a pure function from a window of times to a scale:
  - on the frame time: it goes down a step when more than a set share of
    the window's frames missed the target, and up a step after a longer
    window with none. When a step up brings the misses back, it steps down
    and doubles the wait before the next try, so it doesn't swing;
  - a frame time doesn't say whether the CPU or the GPU was slow. When a
    step down doesn't lower the misses, the controller takes it back and
    stops trying for a while, and the docs say so;
  - on a GPU time, it compares that time with `target_ms` directly.
- **Either order with 2382:** if 2382 is done, its timer also runs, in any
  build, while a view has `Dynamic`, and the controller reads
  `GpuTime::Measured` where one comes (`NoTimer`, `Unsupported` and
  `Pending` leave it on the frame time); if not, 2382 adds that.
- `upscale: Bilinear | Temporal`: a temporal upscaler of our own over
  3140's history and vectors.
- `antialias: Smaa` (the published method, MIT lookup pictures, named in
  `THIRD_PARTY_ASSETS.md`).
- The scale is view state and never reaches the simulation; capture mode
  pins it so goldens stay stable.

**Out (do not do):**
- FSR, DLSS, XeSS and frame generation (2931);
- 2D render scale (2333, 3240), and UI at the window's own size (3231);
- variable rate shading (2930).

**Estimated size:** about 1,100 lines (code 650, tests 350, docs 100).

**Split:** past 1,000 lines, split off SMAA into a new ticket.

## Implementation steps

1. Read 3140 and 3104 and what they shipped (types, files, ADRs) before
   writing anything; where a name below differs from the shipped one, the
   shipped one wins.
2. Write the controller, tested on lists of times. Then add the render
   scale and feed the controller from the backend.
3. Add the temporal upscaler.
4. Add SMAA.
5. Document the trade.

## Acceptance criteria

- [ ] With no GPU time at all, a list of frames twice as long as the target
  brings the scale to `min`, and it returns to `max` when the frames are
  short again. A scale on the edge of the target doesn't swing between
  two steps in the test's 200 frames.
- [ ] A load that a smaller view doesn't help leaves the scale where it
  was.
- [ ] The controller is fed in a build without debug tools (a test of the
  backend with `DEBUG_TOOLS` off).
- [ ] At 50 percent with `Temporal`, a still fixture is within tolerance
  of full size.
- [ ] Capture mode renders at the fixed scale whatever the load.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the controller at both clamps, the longer wait after a failed step
  up, and the step taken back when it didn't help.
- Snapshot / integration: upscaled goldens.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
