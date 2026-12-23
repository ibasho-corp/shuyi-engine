---
id: "3270"
title: "Eased transitions between a widget's states in the look file, and ease::Chase, a value that trails a moving target the same at any frame rate"
type: feature
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["3235", "2340"]
nick_input: none
completed:
---

# 3270 — Eased widget states and ease::Chase

## Context

`shuyi_core::ease` (2109, done) eases between fixed ends over a known
time. 3235 gives screens one look file, and its **Out** leaves "eased
transitions between a widget's states (normal, focused, disabled)".
The Bevy coverage audit of 2026-11-28 (`docs/ROADMAP.md`, *Bevy's game
coverage*) found two common looks that need more:

- **widgets that animate between states**: a button that eases its
  colour and grows a pixel on focus, items that slide in (Bevy's
  `examples/animation/animated_ui.rs`, `color_animation.rs`);
- **a value that chases a moving target**: a health bar that trails the
  real value, a cursor that glides to the focused widget, a follower
  that lags. A tween can't do it because the target keeps moving.
  Bevy's `smooth_nudge` does it frame-rate independently
  (`crates/bevy_math/src/common_traits.rs`;
  `examples/movement/smooth_follow.rs`).

Both are presentation, and reduced motion (2340) makes each a cut. A
transition is drawn from time alone. A chase is not: it is state a screen
keeps and steps by the frame's time.

**A chase over whole numbers must keep a fraction.** `Lerp` rounds an
integer to the nearest (`mix_wide`, `crates/core/src/ease.rs`). At a
200 ms half-life a 16 ms frame covers 1 − 2^(−0.08) = 5.4% of the gap, so
9 px from its target a bar would move 0.49 px, round to 0 and stay there.
At 8 ms frames it would stop 18 px away. Two types at hand are too coarse
to hold the value: `Fx` has 8 fraction bits, and a `Lerp` step's fraction
is in 1/65536, about 0.8% off for a 1 ms step at a 1,000 ms half-life.

Amended 2026-12-22 (audit): `Chase` keeps its position and the time since its target last moved, in place of a step over any `Lerp` type that would stop short of the target.

## Nick input

None.

## Scope

**In:**
- **`ease::Chase`** in `shuyi_core::ease`, a value with a half-life in
  milliseconds:
  - it holds the place it started from as an `i64` in 1/65536 of a unit,
    its target (an `i32`), and the milliseconds since the target last
    moved;
  - `step(&mut self, target, dt_ms)` adds the time. When the target moved,
    the place it is at becomes the start, and the time starts over;
  - the place is the target less `2^(−elapsed / half_life)` of the gap,
    from the `exp2_down` that is already there, private, with its `EXP2`
    table. No new table. While the target holds still, frames of any
    length that add up to the same time give the same place exactly;
  - `value()` is the place rounded to a whole unit, for painting. It is
    the target once less than half a unit is left. After 40 half-lives
    the place is the target itself, which also keeps `exp2_down`'s shift
    in range;
  - a point on the screen is two of them. A half-life of 0 is a cut.
- **An `f32` twin** in `shuyi_ui::ease` for skins: one stateless step
  over `f32`, where nothing rounds to a stop.
- **Transitions in the look file:** per role, `transition: (ease:
  OutCubic, ms: 120)`. A widget's paint reads the time its state
  changed from the screen's own clock and eases colour (`Rgb` `Lerp`),
  a pixel offset and an inset with 2109's `Tween`. Only (previous
  state, changed at) is stored.
- **Reduced motion:** with 2340's setting on, both cut to the end.

**Out (do not do):**
- keyframed tracks of any value (2364, parked);
- springs and overshoot (2109's docs decline them);
- the camera's own smoothing (2362, parked; it may reuse `Chase`).

## Implementation steps

1. Read `crates/core/src/ease.rs`, 3235's look file and 2340's setting.
2. Write `Chase` over `exp2_down`, then the `f32` twin.
3. Add `transition` to the look file and ease the widget paint.
4. Honour reduced motion.
5. Write the docs page: a trailing health bar and a button that eases
   on focus. It says a chase is state the screen steps each frame.

## Acceptance criteria

- [ ] For gaps of 1 to 1,000 and half-lives of 50 to 1,000 ms, with the
  target still: frames of 1, 8, 16 and 33 ms give the same `value()` at
  every time they share, within one unit of the exact curve at that time
  (property test).
- [ ] With a target that moves every frame, the place stays between where
  it was and the target, and never stops short once the target holds
  still.
- [ ] `value()` is the target 11 half-lives after the target last moved,
  for a gap of 1,000 (1,000 / 2^11 is under a half), and stays there.
- [ ] A frame-png 60 ms into a 120 ms focus transition equals its
  golden picture.
- [ ] With reduced motion on, the first frame after a state change
  shows the end state.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `Chase` at its bounds (a half-life of 0, the widest gap, the
  longest time), the look file's parsing.
- Property: the frame split; a monotone approach.
- Snapshot / integration: frame-png goldens mid-transition; a golden
  row of `Chase` on wasm32.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
