---
id: "2190"
title: "Make Pos arithmetic total, lint core's unguarded arithmetic, and test atan2_turn16's bound off one radius"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 2190 — Make Pos arithmetic total, lint core's unguarded arithmetic, and test atan2_turn16's bound off one radius

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (find all implicit invariants, prove them or find counterexamples).

`Pos` arithmetic in `crates/core/src/grid.rs` assumes coordinates stay
small, and nothing states or checks it:

- `Pos::manhattan` (`grid.rs:96-98`) is `a.x.abs_diff(b.x) +
  a.y.abs_diff(b.y)`, an unchecked `u32` addition. **The
  counterexample:** `Pos::manhattan(Pos::new(0, 0), Pos::new(i32::MIN,
  i32::MIN))` panics in debug and returns `0` in release.
- `Pos::step` and `Pos::step8` (`grid.rs:102-113`) compute `self.x + dx`
  unchecked: `Pos::new(i32::MAX, 0).step(Dir::Right)` panics in debug and
  wraps in release.
- The root `Cargo.toml`'s `[profile.release]` (line 86) keeps overflow
  checks off, so debug and release give different answers in the
  deterministic core.
- `rollout::pick` (`crates/core/src/bots/rollout.rs:482`) computes
  `(best - mean)`, safe only because every root command is scored before
  the `i64::MIN` sentinel reaches it.

Grids are `u16` by `u16`, so only a `Pos` decoded from a command or a
replay reaches the edge: the impact is low, but it is a debug/release
divergence in core. `Topology::distance` (`crates/core/src/path/topology.rs:184`)
already saturates; `Pos` should match it.

`atan2_turn16` (`crates/core/src/fx/int.rs`) is tested only round one
circle (`crates/core/src/angle/tests.rs:125`); its error bound and mirror
law are not checked over arbitrary points.

Amended 2026-12-22 (audit): `Pos` also gets saturating operators, its
distances take `self`, and the directions get compass aliases.

## Nick input

None.

## Scope

**In:**
- `manhattan`, `step` and `step8` saturate; the doc says a position never
  wraps.
- Full-`i32` proptests over `Pos`.
- **`Pos` adds like the vector its aliases promise** (`Vec2`, `IVec2`,
  `Point`, 3413): `Add`, `Sub`, `Neg`, `AddAssign`, `SubAssign`,
  `Add<(i32, i32)>`, `From<(i32, i32)>` and `From<Pos> for (i32, i32)`,
  all saturating, as `FxVec2` (`crates/core/src/fx/vec2.rs:177-207`) and
  `Angle` have theirs. `manhattan` and `chebyshev` take `self` first:
  `Pos::manhattan(a, b)` still compiles and `a.manhattan(b)` starts to.
  Doc aliases `East`, `South`, `West` and `North` on `Dir`'s variants,
  with their rows in `site/data/engine-terms.toml`. The kit's sums at
  `crates/ui/src/grid/glyph/style.rs:248` and `grid/scene.rs:479` and
  `:528` use the operators.
- `#![warn(clippy::arithmetic_side_effects)]` on `grid.rs`, `path/` and
  `tick/` (about 24 sites), each site made checked, saturating, wrapping
  or `#[expect(clippy::arithmetic_side_effects, reason = "…")]` stating
  its bound.
- `rollout::pick` uses `best.saturating_sub(mean)`.
- A proptest of `atan2_turn16` over random `i64` pairs.
- **Either order with 2374:** if 2374 is done, its diagonal steps go
  through the saturating `step8` and its new sites keep the lint; if
  not, nothing to do here (2374 meets the lint when it lands).

**Out (do not do):**
- A Kani job (the merged lead's other half was dropped: the proptests
  below cover it).
- Turning overflow checks on in the release profile.

## Implementation steps

1. In `crates/core/src/grid.rs`, write `manhattan` as
   `a.x.abs_diff(b.x).saturating_add(a.y.abs_diff(b.y))`, and `step` and
   `step8` with `saturating_add` on each coordinate. Same for
   `neighbors4` and `neighbors8` if they add. Document the rule on `Pos`.
2. Add `#![warn(clippy::arithmetic_side_effects)]` at the top of
   `grid.rs` and of the `path` and `tick` modules; fix or `#[expect]`
   each site it finds, with a reason that names the bound. The lint flags
   operators on user types too: put `Pos` in
   `arithmetic-side-effects-allowed` in `clippy.toml`, with why (it
   saturates).
3. In `crates/core/src/bots/rollout.rs`, use `best.saturating_sub(mean)`
   and add a test that feeds `i64::MIN` as a mean.
4. Add the proptests (below) in `crates/core/src/grid.rs`'s tests and
   `crates/core/src/angle/tests.rs`.

## Acceptance criteria

- [ ] `Pos::manhattan(Pos::new(0, 0), Pos::new(i32::MIN, i32::MIN))`
      returns `u32::MAX` in debug and release (a fixed test).
- [ ] `Pos::new(i32::MAX, 0).step(Dir::Right)` returns `Pos::new(i32::MAX,
      0)`, tested.
- [ ] A doc test has `pos + dir.delta()` and `a.manhattan(b)`, and the
      full-`i32` proptests cover `+`, `-` and negation.
- [ ] The full-`i32` proptests pass: `manhattan` symmetric, at least
      `chebyshev`, nonzero for distinct points short of saturation;
      `step`, `step8`, `neighbors4` and `neighbors8` never panic.
- [ ] The module-level `arithmetic_side_effects` lint is on in `grid.rs`,
      `path/` and `tick/`, and CI's clippy with `-D warnings` passes (the
      guard, `AGENTS.md` rule 14).
- [ ] `rollout::pick` with an `i64::MIN` mean does not panic, tested.
- [ ] The `atan2_turn16` proptest over random `i64` pairs checks the
      0.82 bound against `f64::atan2` and the mirror law.
- [ ] The completion notes have a `Behaviour:` line (positions saturate)
      and a `Guard:` line naming the lint and the proptests.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and `shuyi-core`'s clippy and tests pass locally.

## Tests required

- Unit: the two edge cases above; `rollout::pick` with `i64::MIN`.
- Property: `Pos` over the full `i32` range (generator: `any::<i32>()`
  pairs; the properties above; fixed inputs: `(0, 0)` against
  `(i32::MIN, i32::MIN)` and `(i32::MAX, 0)` stepped east).
- Property: `atan2_turn16` over `any::<i64>()` pairs, against `f64`
  `atan2` in the test (tests may use floats).

## Completion notes

*(Filled in by the session that completes the ticket.)*
