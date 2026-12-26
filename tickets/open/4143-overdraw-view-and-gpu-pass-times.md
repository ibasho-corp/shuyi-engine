---
id: "4143"
title: "Where a frame's GPU time goes: a time per render pass in the profiler, and a count of how often each pixel is drawn, with a picture of it"
type: feature
milestone: "Engine: debug view"
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["2382", "2331", "3341"]
nick_input: none
completed:
---

# 4143 — Where a frame's GPU time goes

## Context

From the game-vocabulary list of 2026-12-13 (`docs/ROADMAP.md`, *A
game-vocabulary list*): a public list of about 400 terms that people
hand to an agent so a game looks and feels right. Nick, 2026-12-20: "we
need all of this ticketed", after the MVP. This ticket takes its terms:
GPU Profiling, Frame Budget, Overdraw Reduction, Draw Call Batching
(seen per pass).

2382 times the whole frame on the GPU from a pair of timestamps per pass,
which it keeps inside `shuyi-gpu`; this ticket shows them. Nothing shows overdraw: how many times one
pixel is drawn in a frame, the usual cost of 2D layers and particles.

The two halves need different things:

- **The overdraw count** needs no GPU and none of `blocked_by`. The
  software painter (`Painter`, `crates/ui/src/frame/raster.rs`) draws the
  same quads as the renderer, and each pixel it writes goes through
  `mix`. It is behind shuyi-ui's `raster` feature, which `shuyi-cli` and
  the capture builds turn on, and a game's window doesn't.
- **The times per pass** need all of `blocked_by`. 2382 itself is blocked
  by 2325 and 3326, which are parked, so this half can't start while they
  are.

Amended 2026-12-22 (audit): the overdraw count has its rules and is a
picture from `frame-png`, not a view in the window, and it may be split
off, since it needs none of the blockers. The times per pass are the
timestamp pairs 2382 already reads, shown.

## Nick input

None.

## Scope

**In, the overdraw count:**
- `Painter::overdraw(&GlyphBuffer) -> Overdraw`: the pixels drawn, the
  frame's pixels, the average in thousandths, and a picture that tints
  each pixel by its count. `Overdraw` is `#[non_exhaustive]` (ADR-0039).
  A game's test may hold a frame to a cap with it.
- What counts:
  - each pixel of the frame that a cell's fill, a rectangle, a sprite, a
    painted picture, a gizmo or a glyph covers, once for each. A clear or
    masked texel counts too, as the GPU shades it;
  - a veil, once over the whole frame;
  - not the first clear, nor a cell the painter skips because it is in
    the clear colour, nor what falls outside the frame;
  - a backdrop's scene, by the frame's pixels its window covers. The copy
    of that window into the frame doesn't count: it is the painter's own
    way of clipping.
- `frame-png` gets a mode that writes the picture and prints the average.

**In, the passes:**
- The timestamp pair 2382 reads for each pass, matched to its node's name
  in 2331's graph, shown in 2325's profiler as a stacked bar and returned
  by `shuyi perf`.
- Draw calls per pass, in 3341's `DrawCounts`, filled by the wgpu
  renderer (3341 fills them for today's renderer only).

**Out (do not do):**
- fixing what it finds;
- an overdraw view in the running window: it would put the software
  painter in every debug build, or need a render pass of its own;
- CPU profiling (2325);
- consoles' own profilers.

**Estimated size:** about 650 lines (code 350, tests 200, docs 100).

**Split:** the overdraw count (steps 1 and 2, about 300 lines) can be
done before the rest. To do so, move it to a ticket of its own with an
empty `blocked_by`.

## Implementation steps

1. Count in the painter: its writes go to a count for each pixel instead
   of a colour, through the same code that paints, so the two can't
   differ on what is drawn.
2. Add the `frame-png` mode and its page in the book.
3. Read 2382, 2331, 2325 and 3341 and what they shipped (types, files,
   ADRs); where a name here differs from the shipped one, the shipped one
   wins.
4. Expose the pairs 2382 already reads, each with its node's name. Add
   the draw calls per pass, and document both.

## Acceptance criteria

- [ ] Three full-screen rectangles over a clear frame give 3.000. The
  same with a veil gives 4.000.
- [ ] A sprite with half its texels clear counts whole. One half off the
  frame counts half.
- [ ] A blank frame in the clear colour gives 0.
- [ ] Each pass's time lies inside the frame's GPU span (gaps and overlap
  mean the sum need not equal it).
- [ ] A backend without timestamp queries shows the passes without
  times, and says why.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the overdraw count on the frames above, and on a backdrop.
- Snapshot / integration: the overdraw picture of one frame; `shuyi
  perf`'s output shape.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
