---
id: "4101"
title: "Parked: The 3D slice in the window: 3103's software raster drawn as a picture each frame in shuyi-app, so a 3D view shows before the GPU painter"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: blocked
blocked_by: ["3103"]
nick_input: none
completed:
---

# 4101 — The 3D slice in the window

> **Parked** (Nick, 2026-12-16, `docs/decisions.md`, D-2026-12-16.6): genre coverage waits until Shuyi Crew and Shuyi Studio are fully ready, so the sprint of 2026-12-15's free movement, its action kit and its 3D slice pause. Nobody starts it until Nick unparks it. Whoever unparks it sets `status: todo` and drops `Parked:` from the title.

## Context

Part of the sprint of 2026-12-15 (`docs/ROADMAP.md`, *The sprint of 2026-12-15*; [decision of 2026-12-14](../../docs/decisions.md#2026-12-14-a-one-week-sprint-toward-agent-made-games-that-look-finished)).

Nick asked for a 3D slice in the sprint. The 3D chain's GPU painter,
3104, waits on 3017 (target capabilities), which is parked. 3103 gives
a 3D view as plain data and an integer software rasterizer for
frame-png. This ticket shows that same raster in the window, uploaded
as a picture each frame at a low resolution and scaled up whole, the
way early 3D games drew in software. The result looks like a retro 3D
game and is the same pixels in tests and on screen.

## Nick input

`None.`

## Scope

**In:**
- shuyi-app draws a frame's 3D view by running 3103's rasterizer into
  a picture of the view's size (for example 320 by 180) and drawing
  it, scaled by a whole number, where the view sits in the frame.
- A size budget in pixels, not in time, so every build behaves alike:
  a view's picture is at most a set number of pixels (320 by 180 by
  default), and a larger view is drawn at that size and scaled. Debug
  builds also time the raster in the perf trace (ADR-0046: timing is in
  debug builds only).
- The web build draws it the same way.
- A test scene: a room of meshes (a checked-in glTF: 4007 runs a game's
  Blender scripts, and the engine keeps none, ADR-0227) with a camera turning; frame-png and the window draw
  the same pixels (2018's render job).

**Out (do not do):**
- The GPU painter (3104). Lights past 3103's. Textures past 3103's.

**Estimated size:** about 700 lines (code 300, tests 200, docs 200).

## Implementation steps

1. Draw 3103's raster into a picture in `crates/app/src/render.rs` and upload it each frame.
2. Add the size budget, and the trace span in debug builds.
3. Add the test scene to the render card (2392) and the web build.

## Acceptance criteria

- [ ] The test scene's window picture equals its frame-png picture pixel for pixel (an exact comparison in 2018's render job, not the render card's tolerance).
- [ ] The scene runs on the web build.
- [ ] A view larger than the budget is drawn at the budget's size (unit test).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

The render job; a budget unit test; the web build's smoke test.

## Completion notes

*(Filled in by the session that completes the ticket.)*
