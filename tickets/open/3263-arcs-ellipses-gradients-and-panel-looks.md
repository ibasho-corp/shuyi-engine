---
id: "3263"
title: "More drawn shapes: arcs, sectors, rings, ellipses and rounded rectangles with opacity, and gradient fills, borders and drop shadows for panels without art"
type: feature
milestone: After MVP
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["2336", "2335"]
nick_input: none
completed:
---

# 3263 — Arcs, ellipses, gradients and panel looks

## Context

2336 draws lines, circles and polygons. Its **Out** leaves "curves,
arcs, ellipses and rounded rectangles", a thick ring, and opacity on
shapes. The Bevy coverage audit of 2026-11-28 (`docs/ROADMAP.md`,
*Bevy's game coverage*) found the games these leave out:

- stealth games with vision cones, radar sweeps, cooldown pies, and
  tactics games with translucent range rings (Bevy's `CircularSector`,
  `Annulus`, `Ellipse`, `Capsule2d`: `crates/bevy_shape/src/dim2.rs`;
  `examples/2d/2d_shapes.rs`, `mesh2d_arcs.rs`);
- art-free games with gradient skies, heat maps and bars that shade
  from green to red (`crates/bevy_color/src/oklaba.rs`,
  `color_gradient.rs`);
- polished UIs built from generated panels with rounded corners,
  borders, drop shadows and gradients instead of nine-slice art
  (`crates/bevy_ui_render/src/box_shadow.rs`, `gradient.rs`;
  `examples/ui/styling/borders.rs`, `box_shadow.rs`, `gradients.rs`).

Every renderer must draw the same pixels, as 2336's ADR requires, so
each rule is an integer test at pixel centres emitted as runs.

**Opacity is settled in code.** An `Overlay` has `opacity: u8` and
`blend: Blend`, and every renderer blends it by the integer rules of
`shuyi_ui::frame::blend` (2337, done). Shapes take the same two fields.

**Runs overlap today.** `crates/ui/src/frame/shape.rs` says a circle's
runs may overlap where the octants meet, which is harmless only because
they are painted opaque. 2336 lets its filled circles and its outlines
overlap too. Blended, such a pixel would darken twice.

Amended 2026-12-22 (audit): no longer blocked by 3227, whose ADR says nothing of a ramp's mix space; shapes take `blend` beside `opacity`, and a see-through shape covers each pixel once.

## Nick input

None.

## Scope

**In:**
- **Shapes**, beside 2336's in `crates/ui/src/frame/shape.rs`:
  `Arc { center, radius, start: Angle, sweep: Angle, width }`,
  `Sector`, `Ring { center, outer, inner }`, `Ellipse { center, rx, ry
  }` and `RoundedRect { rect, radius }`, filled or outlined. Angles use
  2335's integer `Angle` and sine table; sectors test the two edges as
  half-planes, ellipses use the midpoint rule.
- **Opacity and blend** on every shape, 2336's included: `opacity: u8`
  and `blend: Blend`, full and `Alpha` by default, drawn as an
  `Overlay`'s in each renderer.
- **Each pixel once:** `for_each_run` gives no pixel twice, for every
  kind. The emitters that overlap change (2336's circles, filled and
  outlined, and its polygon outlines, whose edges share corners), and
  the opaque pixels stay the same. No allocation while drawing, as 2336
  asks.
- **Gradient fills:** a `ColorRamp` of up to 8 stops from palette roles,
  sampled at a `u16` position through an integer table, its stops mixed
  in Oklab. A short ADR (the `write-adr` skill) says so. It decides only
  how a ramp's colours are made: each is an ordinary `Rgb`, blended as
  any other. `Fill::Linear { from, to, ramp }` and
  `Fill::Radial { center, radius, ramp }` on shapes and overlay
  rectangles. The one-bit renderer dithers each stop's role.
- **Panel looks:** per-side border widths and colours on a rounded
  rectangle, and a hard-edged offset drop shadow, which 3235's look file
  may name.
- Snapshot text lists each as plain data. New types follow ADR-0039
  (2336 makes its shape types `#[non_exhaustive]` where they may grow,
  so new kinds are additive; if one isn't, the completion notes get a
  `Breaking:` line).

**Out (do not do):**
- anti-aliased edges and blurred shadows: 3236's research (question 8)
  and its smooth tier;
- the frame's own colour space, blending space and alpha (3227 does it);
- curves (a skin draws them as 2336's lines);
- gradients along a line (stroke gradients).

**Estimated size:** about 1,500 lines (code 700, tests 650, docs 150).

**Split:** past 1,000 lines, split off gradient fills and panel looks
into a new ticket.

## Implementation steps

1. Read 2336's and 2335's ADRs and code, and `frame/blend.rs`.
2. Make 2336's overlapping emitters give each pixel once, its snapshots
   and pictures unchanged.
3. Add the five shapes with a per-pixel reference for each in the
   tests, then their runs; then opacity and blend through every renderer.
4. Write the ramp's ADR, `ColorRamp` and the fills; then borders and the
   shadow.
5. Add snapshot text and goldens.
6. Write the docs page: a vision cone and a gradient health bar built
   from plain view data.

## Acceptance criteria

- [ ] Each new shape's runs equal its per-pixel reference (property
  test over random sizes and angles).
- [ ] For every kind of shape, 2336's included, filled and outlined: at
  opacity 128 each covered pixel equals one `Blend::mix` over the
  ground, and at full opacity the picture is the one it was (property
  test).
- [ ] A 90-degree sector covers exactly the pixels of a quarter of the
  filled circle of the same radius.
- [ ] A ring with `inner == outer` draws nothing; a sector with a sweep
  of a full turn equals the filled circle.
- [ ] A ramp sampled at 0 and at the end gives its first and last stop
  exactly, and the same colours on wasm32 (a golden row).
- [ ] Frame-png, the one-bit renderer and `shuyi-app`'s capture (2018)
  agree on a fixture of every shape and fill, within ADR-0052's
  tolerance.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: each shape's edge cases, ramps, borders, the shadow.
- Property: runs against references; each pixel covered once.
- Snapshot / integration: goldens in each renderer; the capture.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
