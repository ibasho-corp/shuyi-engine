# ADR-0199: `Fx` products that round toward zero beside the floor, directions that mirror, and `F` held at 30 or less

- **Status:** Accepted
- **Date:** 2026-12-04
- **Related tickets:** 2172 (this), 2139 (the numeric core), 1119 (the
  dot's inertia), 1122 (the top-down controller's friction), 2173 (also
  amends ADR-0191)
- **Amends:**
  [ADR-0191](0191-the-numeric-core-fixed-point-vectors-rects-and-angles.md)
  §1 (`F` from 0 to 30 is checked when compiled), §2 (which products floor
  and which round toward zero; its claim about the mirror is corrected here)
  and §4 (the `Fx` sine and cosine round toward zero) (speeds slowed by a
  factor use products that round toward zero, beside the floor of `*` and
  `/`; the `Fx` sine, `from_angle` and `normalize` round toward zero and
  mirror; `F` past 30 fails to compile; `FxVec2` has no order)
- **Governs:** `crates/core/src/fx.rs`, `crates/core/src/fx/vec2.rs`

## Context

ADR-0191 §2 rounds every product and quotient of `Fixed<F>` toward
negative infinity, and says this is "one rule, so a value stepped forward
and its mirror stepped back agree to the bit". For a sum that holds. For
a product it doesn't: `(-v) * k` is not `-(v * k)`.

The retro of PRs #720–#830 (2026-12-04) measured what that does to a
game. A speed slowed by friction is multiplied by a factor below 1 each
step. With a friction of 15/16 (`Fx` raw 240):

- a speed of +1 raw is `240 >> 8`, which is 0: it stops at the first
  step;
- a speed of −1 raw is `-240 >> 8`, which is −1, at every step: it never
  stops.

A thing moving left or up creeps for ever at 1/256 of a pixel a step,
and one moving right or down stops. A replay still matches, so no
determinism test catches it; the game feels wrong. 1119's inertia ("it
slows down when let go") and 1122's top-down controller ("acceleration,
top speed and friction") are the first users.

The directions have the same lopsidedness. `Angle::sin_fx` and `cos_fx`
were the table's value `>> 8`, and `FxVec2::from_angle` was
`(trig · len) >> 16`. The table is symmetric (`sin(-a) == -sin(a)`), the
shift isn't: the sine of step 1 was 6 raw and that of step 255 was −7. A
shot fired at an angle and one fired at its mirror got speeds a raw unit
apart, and drifted apart over the steps. `FxVec2::normalize` floored each
part with `div_euclid`, with the same effect.

The retro found two smaller holes beside it. `Fixed<F>` says `F` from 0
to 30 and nothing held it: with `F = 31`, `ONE` is `1 << 31`, which is
`i32::MIN`, and `sqrt` overflows. And `FxVec2` derived `PartialOrd` and
`Ord`, which order vectors by x and then by y, an order that means
nothing for a vector, while `FxRect` derived neither.

The types ship in the first release (Nick, 2026-12-01, *what 1.0 is
for*). No game uses them yet: `gh search code --repo
ibasho-corp/visions-of-shuyi` for `FxVec2`, `sin_fx`, `from_angle` and
`shuyi_core::Fx` found nothing on 2026-12-04. This is the last time the
rounding can change without breaking a game.

## Decision

### 1. Two products that round toward zero, beside the floor

`Fixed<F>` gains, written once for every `F`:

- `mul_toward_zero(self, rhs) -> Self`: `(a · b) / 2^F` in `i64`, Rust's
  `/`, which rounds toward zero, saturating at `MIN` and `MAX`;
- `div_toward_zero(self, rhs) -> Self`: `(a << F) / b` in `i64`, the same
  rounding and saturation. It panics on 0, as `/` does.

`FxVec2::scale_toward_zero(self, k: Fx)` scales each part with
`mul_toward_zero`. So `(-a).mul_toward_zero(b)` is
`-(a.mul_toward_zero(b))` wherever both fit `i32`, and a speed slowed by
a factor below 1 reaches 0 in the same number of steps going either way.

**A speed slowed by a factor** (friction, drag, a deceleration, inertia)
**uses these.** The docs of `*`, `/`, `saturating_mul`, `saturating_div`
and `FxVec2`'s `* Fx` say so.

`*`, `/`, `from_ratio`, `convert`, `floor_px` and `sqrt` keep the floor:
it is still the rule for "which pixel is it in", where a value just
below 0 lies in pixel −1, and the one rule ADR-0191 §2 wanted for
positions.

### 2. Directions round toward zero, and so mirror

`Angle::sin_fx` and `cos_fx` divide the table's 1/65,536 by 256 toward
zero; `FxVec2::from_angle` is `(trig · len) / 65,536` toward zero; and
`FxVec2::normalize` divides `part · len · 2^32` by the length (in 1/2^32
of a raw unit) toward zero. Then:

- `sin_fx(-a) == -sin_fx(a)` and `cos_fx(-a) == cos_fx(a)`;
- `from_angle(-a, len)` is `from_angle(a, len)` with y negated (and
  `from_angle(HALF - a, len)` with x negated), for every `len` but
  `Fx::MIN`;
- `(-v).normalize(len) == -(v.normalize(len))` for every `v` with
  neither part `Fx::MIN` and every `len` but `Fx::MIN`.

Each holds where the results fit `i32`. At `len = Fx::MIN` a part of
2^31 raw saturates at `Fx::MAX` one way and is `Fx::MIN` the other, and
`-` can't take one to the other: `from_angle(Angle::new(192), Fx::MIN)`
points down at `Fx::MAX`, while its mirror is `Fx::MIN`. The
saturation stays (ADR-0191 §2); the docs and a test name the case.

`normalize` keeps ADR-0191 §3's bound: the result's length is within 2
raw units of `len`'s absolute value. `sin` and `cos` in 1/65,536 don't
change; `atan2` still finds each of the 256 angles back from
`sin_fx · k` and `cos_fx · k`.

### 3. `F` at most 30, checked when compiled

`Fixed<F>` has a private associated constant `VALID: () = assert!(F <=
30, …)`. Each constant (`ZERO`, `ONE`, `MIN`, `MAX`), `Default`,
`from_raw`, `from_int`, `from_ratio` and `convert` (of the type it
converts into) evaluate it, so a `Fixed::<31>` made in code fails to
compile (error E0080); `compile_fail` doctests hold each way in, and a
unit test works `Fixed<30>` at its edges. A value deserialized from a
file isn't checked: serde builds it from its raw `i32`, and nothing in
the engine reads a `Fixed<31>`.

### 4. `FxVec2` has no order

`FxVec2` drops `PartialOrd` and `Ord`. No code or open ticket orders
vectors or keys a map by one (`rg "BTree\w*<FxVec2|sort.*FxVec2"` over
`crates` and `tickets/open`, 2026-12-04). A game that needs an order
picks the one it means (by length, by angle, by row) with `sort_by_key`.
`Angle` keeps its own: steps in a turn have an order, `u8`'s. `Fixed<F>`
keeps its: numbers have one.

### 5. The golden table

`crates/core/tests/golden/fx.ron` holds the products toward zero at
every pair of its edge values, and its `angle` and `vec` rows moved with
the sine, `from_angle` and `normalize` (205 rows). CI checks it on x64,
ARM64 and wasm32, as before.

## Consequences

- A speed slowed by friction stops going left and up as it does going
  right and down, and a shot and its mirror fly as mirrors.
- A game has two products to choose between. The floor is the default,
  `*`; the docs of `*` and the book's *Positions and angles* name the
  other for a speed slowed by a factor. A speed slowed with `*` still
  creeps left: this ADR documents the choice, and no lint finds it.
- The values of `sin_fx`, `cos_fx`, `from_angle` and `normalize` moved
  by a raw unit where they are below 0 and not whole. No game used them.
- `FxVec2` in a `BTreeMap` key or a `sort()` no longer compiles: a break
  of the public API, before the first release.
- A `Fixed<31>` that compiled before fails now; none existed.

## Alternatives considered

- **Make `*` itself round toward zero** — one product, and a speed
  slowed with `*` would stop both ways. It lost because `*` is also how
  a position is scaled and a fraction of a pixel is taken, where the
  floor is the rule ADR-0191 §2 chose for "which pixel is it in": a
  value scaled to just below 0 must lie in pixel −1, as `floor_px` and
  `>>` say. With `*` toward zero, `x * k` and `(x * k).floor_px()` would
  follow two rules, and `*` would disagree with `from_ratio`, `convert`
  and `floor_px`. Two named products keep each rule where it means
  something; the docs of `*` send a speed to the other.
- **Round to the nearest** — symmetric too, with ties away from zero,
  but ±1 raw slowed by 15/16 (0.94) rounds back to ±1 for ever, and so
  does ±1 slowed by 1/2 (a tie): friction never stops a slow thing, in
  either direction. Toward zero takes a speed slowed by any factor
  below 1 at least one raw unit closer to 0 each step.
- **A lint against `*` on a speed** — the rules can't tell a speed from
  a position by type; this ADR documents the choice instead (the
  ticket's *Out*).
- **Keep the floor on the directions** — `from_angle` would stay
  lopsided by a raw unit, which a shot fired at an angle and its mirror
  would show after a few hundred steps.
- **Keep `FxVec2`'s order for a map's key** — nothing uses it, and a
  vector's lexicographic order is a trap for a reader who takes `<` as
  "shorter". A game that needs a key uses the raw pair, `(v.x, v.y)`.
