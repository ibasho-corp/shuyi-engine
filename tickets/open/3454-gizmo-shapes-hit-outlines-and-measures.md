---
id: "3454"
title: "The debug view gains arrows, polylines, arcs and grids as gizmos, outlines the frame's hit areas, and shows a game's own named measurements beside its spans"
type: feature
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3454 — Gizmo shapes, hit outlines and a game's measurements

## Context

The debug view (2315, done; ADR-0085) draws shapes over the frame
(rectangles, lines, crosses, circles and labels) on channels turned on
from the debug menu. A shape has two types. A screen pushes a `Gizmo`
(`crates/ui/src/debug/gizmo.rs`) with `Gizmos::push`; `paint_gizmos`
(`crates/ui/src/debug/glyph.rs`) turns it into a `GizmoShape`
(`crates/ui/src/frame/gizmo.rs`), which lies inside the frame's `Item`
and so must stay `Copy` and small. A shape added to `GizmoShape` alone
would be out of a screen's reach. Frame
records (3063, done) keep spans a game marks with `Ctx::span`
(`crates/ui/src/ctx.rs`). The Bevy coverage audit of 2026-11-28
(`docs/ROADMAP.md`, *Bevy's game coverage*) found three debug aids
Bevy has that Shuyi lacks, each useful to any game while it is made:

- **more gizmo shapes**: arrows, polylines, arcs, grids
  (`crates/bevy_gizmos/src/arrows.rs`, `arcs.rs`, `grid.rs`;
  `examples/gizmos/2d_gizmos.rs`), for steering, paths and forces;
- **the hit areas shown**: every pickable area outlined, and what is
  under the pointer named (`crates/bevy_dev_tools/src/picking_debug.rs`;
  `examples/picking/debug_picking.rs`);
- **a game's own measurements**: named counters beside the engine's
  (`crates/bevy_diagnostic/src/diagnostic.rs`;
  `examples/diagnostics/custom_diagnostic.rs`): units alive, nodes a bot
  searched (3009), particles.

Amended 2026-12-22 (audit): the new shapes go on the `Gizmo` a screen
pushes and are painted as lines, so the frame's `Item` doesn't grow and
2336 no longer blocks.

## Nick input

None.

## Scope

**In:**
- **Gizmos:** `Gizmo::Arrow { from, to, head }`, `Polyline { points }`,
  `Polygon { points }` (closed, its outline only), `Arc { center,
  radius, from, steps }` (from a `shuyi_core` `Angle`, over that many of
  its 256 steps) and `Grid { origin, cell, count }`. `Gizmo` is
  `#[non_exhaustive]`, so they are additive (ADR-0039).
- **They are painted as lines.** `paint_gizmos` turns each into the
  `GizmoShape::Line`s it is made of (an arc into chords, with
  `Angle::sin` and `cos`), in its `GizmoRole`'s colour, and leaves out a
  line that misses the frame. `GizmoShape`, `Item`, the renderers and the
  snapshot's `gizmo … line` form don't change: 16 points of two `i32`s
  would add 128 bytes to every `Item` of every frame. ADR-0085 gets a
  short amendment saying so.
- **A hits channel:** outlines each hit of the frame's list (ADR-0134)
  and labels the widget key and item under the pointer. It is painted
  as a debug overlay, never in the frame's snapshot. The contract's
  scene answer may list the hits for agents.
- **Measurements:** `Ctx::measure(name, i64)` beside `Ctx::span`, in
  debug builds: values kept in the frame record, written to 2553's
  trace as JSON lines, shown by 2316's readout, with means and p99 by
  3063's spread. Output only: no update reads them, so hashes match
  with the tools on and off.

**Out (do not do):**
- world gizmos and level layouts (2318, parked);
- 3D gizmos (2320, parked);
- the frame profiler's graph (2325, parked), which reads measurements
  when it is unparked.

**Estimated size:** about 800 lines (code 350, tests 300, docs 150).

## Implementation steps

1. Read `debug/gizmo.rs`, `debug/glyph.rs` (`paint_gizmos`),
   `frame/gizmo.rs`, ADR-0085, `frame/hit.rs`, `ctx.rs`,
   `shuyi_ui::perf` and 2553's trace.
2. Add the five shapes to `Gizmo` and their lines to `paint_gizmos`.
3. Add the hits channel.
4. Add `Ctx::measure` to frame records, the trace and the readout.
5. Write the docs page.

## Acceptance criteria

- [ ] Each new shape, pushed from a fixture screen's `debug_draw`, gives
  its lines in the snapshot and matches its frame-png golden.
- [ ] `Item` is no bigger than before (`size_of`, before and after, in the
  completion notes).
- [ ] With the hits channel on, every hit of a fixture screen is
  outlined, and the label names the widget under a scripted pointer.
- [ ] A measurement appears in the trace's JSON lines and the readout.
- [ ] A record replayed with the tools on and off gives the same hashes.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: each shape's lines, and those off the frame left out; `measure`
  storage.
- Snapshot / integration: gizmo goldens; the hits overlay; a trace.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
