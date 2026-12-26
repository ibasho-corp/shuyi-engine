---
id: "2172"
title: "A speed slowed by friction stops in both directions: Fx gains products that round toward zero, directions mirror, and F stays at 30 or less"
type: feature
milestone: MVP
tier: 1
model: opus-5.5 / gpt-6.1-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-12-04
---

# 2172 — A speed slowed by friction stops in both directions

## Context

The retro of PRs #720–#830 (2026-12-04) read #800 (2139), which wrote
the numeric core (ADR-0191): `Fixed<F>`, `Fx = Fixed<8>`, `FxVec2`,
`FxRect` and `Angle`. Every product and quotient rounds toward negative
infinity (ADR-0191 §2), and so do the direction functions. That makes
`Fx` arithmetic lopsided by sign:

- `Fixed::saturating_mul` (`crates/core/src/fx.rs:187`, which `*` calls)
  is `(a * b) >> F`. A speed of −1 raw slowed by a friction of 15/16
  (raw 240) is `-240 >> 8`, which is −1, at every step: it **never
  reaches 0**. The same speed going right, +1 raw, becomes 0 at the
  first step. A thing moving left or up creeps forever at 1/256 of a
  pixel a step, and one moving right or down stops. The module's own
  doctest shows the floor:
  `Fx::from_raw(-1) * Fx::from_ratio(1, 2) == Fx::from_raw(-1)`
  (`fx.rs`, module docs). `/` floors the same way (`saturating_div`).
- `Angle::sin_fx` and `cos_fx` (`crates/core/src/angle.rs:111`, `:117`)
  are the table's value `>> 8`, and `FxVec2::from_angle`'s `along`
  (`crates/core/src/fx/vec2.rs:145`) is `(trig * len) >> 16`. The table
  is symmetric (`sin(-a) == -sin(a)`), but the shift isn't. So a shot
  fired at an angle and one fired at its mirror get speeds that differ by
  a raw unit, and drift apart over the steps. `FxVec2::normalize` floors
  each part with `div_euclid` (`vec2.rs:141`), with the same effect.
- ADR-0191 §2 (line 45) says the floor is "one rule, so a value stepped
  forward and its mirror stepped back agree to the bit". For products
  that is false: `(-v) * k` is not `-(v * k)`. Its *Alternatives
  considered* weighs only rounding to the nearest against the floor, and
  never truncation toward zero, which is the rounding that keeps the sign
  symmetric.

A replay still matches, so no determinism test can catch this. What
breaks is how the game feels, and the first users are 1119's inertia
("it slows down when let go") and 1122's top-down controller
("acceleration, top speed and friction"). Both are tier 2. The types ship
in the first release (Nick, 2026-12-01, `docs/decisions.md`, *what 1.0
is for*: "One number type is in 1.0"). This is the last time the
rounding can change without breaking a game, and the change is cheap.

The retro found two smaller holes in the same PR:

- `Fixed<F>` says "`F` from 0 to 30" (`fx.rs:49`, ADR-0191 §1), and
  nothing enforces it. With `F = 31`, `ONE` is `1 << 31`, which is
  `i32::MIN`, a negative one, and `sqrt` wraps (its comment's bound,
  "below 2^31 for F ≤ 30", fails).
- `FxVec2` derives `PartialOrd` and `Ord` (`vec2.rs:25`), which order
  vectors by x and then by y. That order means nothing for a vector.
  `FxRect` derives neither. No code or open ticket orders `FxVec2`s or
  uses one as a map's key (`rg "BTree\w*<FxVec2|sort.*FxVec2"` over
  `crates` and `tickets/open` finds nothing).

No game uses these types yet. `gh search code --repo
ibasho-corp/visions-of-shuyi` for `FxVec2`, `sin_fx`, `from_angle` and
`shuyi_core::Fx` found nothing on 2026-12-04. The game pins
`81ff016feb4c4c5dc6edb73a4df526f7b4c24128`.

## Nick input

None.

## Scope

**In:**
- **Products that round toward zero**, written once for every `F` in
  `crates/core/src/fx.rs`:
  - `Fixed::mul_toward_zero(self, rhs) -> Self`;
  - `Fixed::div_toward_zero(self, rhs) -> Self` (it panics on 0, as `/`
    does).

  Both are worked in `i64`, round toward zero (Rust's `/` on `i64`) and
  saturate as `*` and `/` do. `FxVec2::scale_toward_zero(self, k: Fx)`
  scales each part with `mul_toward_zero`. The docs of `*` and `/` say
  that they floor, and point to these for a speed slowed by a factor.
  `*`, `/`, `floor_px`, `convert` and `from_ratio` keep the floor: the
  floor is still the rule for "which pixel is it in".
- **Directions mirror.** `Angle::sin_fx`, `Angle::cos_fx`, `along`
  (`FxVec2::from_angle`) and `FxVec2::normalize` round toward zero, so
  that `from_angle(-a, len)` is `from_angle(a, len)` with y negated, and
  `(-v).normalize(len)` is `-(v.normalize(len))`. `normalize` keeps its
  bound: its result is within 2 raw units of `len`. `sin` and `cos` in
  1/65,536 don't change.
- **`F` at most 30, checked when compiled.** An associated constant that
  asserts `F <= 30` (`const VALID: () = assert!(F <= 30, …)`), evaluated
  in each constant (`ZERO`, `ONE`, `MIN`, `MAX`) and in `from_raw`,
  `from_int` and `from_ratio`. Then `Fixed::<31>` fails to compile as
  soon as it is made. A `compile_fail` doctest shows it.
- **`FxVec2` drops `PartialOrd` and `Ord`.** `Angle` keeps its own:
  steps in a turn have an order, and it is `u8`'s. If a step of this
  ticket finds a real use for ordering vectors, keep the derive and say
  why in its docs and in ADR-0191's amendment.
- **A new ADR that amends ADR-0191** (the `write-adr` skill, step 5):
  it amends §2 (which products floor and which round toward zero, and
  why, with the friction example) and §4 (the `Fx` sine and cosine round
  toward zero). Its *Alternatives considered* weighs making `*` itself
  round toward zero against keeping the floor beside a second product.
  ADR-0191's `Status:` line names the new ADR. Its §2 claim about the
  mirror is not edited in place: the new ADR corrects it.
- **The golden table** `crates/core/tests/golden/fx.ron`: rows for the
  new products, re-blessed for the `angle`, `vec` and `normalize` rows
  whose values move. CI checks them on x64, ARM64 and wasm32.
- **The book:** *Positions and angles* in
  `site/content/learn/book/rules-as-commands.md` (around line 272,
  "Products and quotients round down") says which product to use to slow
  a speed, and `site/snippets/src/rules.rs` shows it.
- **Either order with 1122:** if 1122 is done, its top-down
  controller's friction and deceleration move onto `mul_toward_zero` or
  `scale_toward_zero`, its private toward-zero helper (if it wrote one)
  goes, and its property test of a speed slowed to 0 in both directions
  stays; if not, nothing to do (1122 slows speeds with this ticket's
  products).
- **Either order with 1119:** if 1119 is done, its example dot's inertia
  moves onto `scale_toward_zero`, its `tick.ron` is re-blessed, and a
  unit test checks that the dot stops when let go moving left and moving
  up; if not, nothing to do (1119 uses `scale_toward_zero` for its
  inertia).
- **Either order with 2173:** both amend ADR-0191 and edit its
  `Status:` line. If 2173 is done, name this ticket's ADR on that line
  beside 2173's, and keep its `Fixed<16>` noise compiling under `VALID`;
  if not, nothing to do (2173 names its ADR beside this one's).
- ADR-0039: the new functions are on types that are already exhaustive
  and listed `plain` in `tools/exhaustive.ron`; nothing new is listed.

**Out (do not do):**
- Changing `Lerp` for `Fixed<F>` or `FxVec2` (2109's rule: nearest,
  halves up, as `i32`'s).
- `Fx12` and 3D (3101).
- The arena (2170, done).
- The movers and friction themselves: 1122 and 1119.
- A lint against `*` on a speed: this ticket documents the choice.

**Estimated size:** about 900 lines (code 300, tests 400, docs 200).

## Implementation steps

1. `fx.rs`: `VALID` and its uses; `mul_toward_zero` and
   `div_toward_zero`; the docs of `*` and `/`; the module docs'
   *Rounding and saturation*.
2. `angle.rs`: `sin_fx` and `cos_fx` divide by 256 toward zero.
   `vec2.rs`: `along` and `scaled` (`normalize`) round toward zero;
   `scale_toward_zero`; drop `PartialOrd` and `Ord`.
3. Tests (below), then `cargo xtask golden --bless` for `fx.ron`, and
   read each moved row against the rule.
4. The new ADR and ADR-0191's `Status:` line; the book's section and
   snippet.
5. Settle the clauses with 1122 and 1119.

## Acceptance criteria

- [x] Each of `mul_toward_zero` and `div_toward_zero` equals the exact
      result rounded toward zero and clamped into `i32` (against
      `i128`), saturated results included (property test, 10,000 cases,
      `F` = 8 and 12).
- [x] `(-a).mul_toward_zero(b) == -(a.mul_toward_zero(b))` and the same
      for `div_toward_zero`, for every `a` other than `MIN` whose exact
      result fits `i32` both ways (a saturated pair is `MAX` and `MIN`,
      which `-` can't mirror; the test above covers it) (property
      test, `F` = 8 and 12).
- [x] A speed of −1 raw and one of +1 raw, each slowed by 15/16 with
      `mul_toward_zero`, are both 0 after one step; a speed of
      ±1,000 px a step slowed by 15/16 reaches 0 in both directions in
      the same number of steps (unit test).
- [x] For each of the 256 angles and lengths 1, 100 and 10,000 px,
      `from_angle(-a, len)` is `from_angle(a, len)` with y negated, and
      `sin_fx(-a) == -sin_fx(a)` (test).
- [x] `(-v).normalize(len) == -(v.normalize(len))` for every `v` with
      neither part `Fx::MIN`; the zero vector gives the zero vector, and
      for every other `v` the result's length is within 2 raw units of
      `len`'s absolute value (property test).
- [x] `Fixed::<31>::ONE` and `Fixed::<31>::from_raw(1)` fail to compile
      (a `compile_fail` doctest); `Fixed::<30>` compiles.
- [x] `FxVec2` implements neither `PartialOrd` nor `Ord`, or its docs
      say why it keeps them.
- [x] The new ADR amends ADR-0191 §2 and §4, and ADR-0191's `Status:`
      line names it.
- [x] `fx.ron` holds the new products' rows and passes in CI's `test`
      and `determinism` jobs.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] The completion notes have a `Breaking:` line for `FxVec2`'s
      dropped `Ord` (CI's `api` job), and a `Behaviour:` line for the
      moved values of `sin_fx`, `cos_fx`, `from_angle` and `normalize`.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: friction to zero in both directions; `F` = 30 at its edges.
- Property: sign symmetry and exactness of the toward-zero products;
  `normalize`'s symmetry and bound.
- Doctest: `compile_fail` for `F` = 31.
- Golden: `fx.ron` on x64, ARM64 and wasm32.

## Completion notes

What was done:

- `crates/core/src/fx.rs`: `Fixed::mul_toward_zero` and
  `Fixed::div_toward_zero` (in `i64`, Rust's `/`, saturating); the docs
  of `*`, `/`, `saturating_mul`, `saturating_div` and the module's
  *Rounding and saturation* send a speed slowed by a factor to them. A
  private `VALID` (`assert!(F <= 30, …)`) is evaluated by `ZERO`, `ONE`,
  `MIN`, `MAX`, `Default`, `from_raw`, `from_int`, `from_ratio` and
  `convert` (into its target), through one private `checked_f`; four
  `compile_fail,E0080` doctests (`ONE`, `from_raw(1)`, `convert::<31>()`
  and `default()`) and a doctest of `Fixed<30>` hold it. A value
  deserialized from a file isn't checked.
- `crates/core/src/angle.rs`: `sin_fx` and `cos_fx` are the table `/ 256`.
  `crates/core/src/fx/vec2.rs`: `along` (`from_angle`) and `scaled`
  (`normalize`) divide toward zero; `FxVec2::scale_toward_zero`; no
  `PartialOrd` or `Ord`, and its docs say why.
- Tests: the products toward zero against `i128` and their mirror
  (property, 10,000 cases, `F` = 8 and 12); friction from ±1 raw and
  ±1,000 px, and `*`'s creep kept as the floor's documented behaviour;
  `Fixed<30>` at its edges; the sine and `from_angle` mirrored over the
  256 angles at 1, 100 and 10,000 px (and across the half turn);
  `normalize`'s mirror, both ways, and its bound for a negative `len`.
- `crates/core/tests/golden/fx.ron`: 81 new rows (`fx i j toward zero
  * /`), and 205 rows moved: the `angle` rows below 0 (the sine of step
  255 is −6, not −7) and the `vec` rows whose small negative part now
  normalizes to 0 px, not −1. Each read against the rule. Natively on
  x64 here, and on wasm32 under wasmtime 49.0.3 here (`shuyi-core`'s
  `golden`, `fx` and `angle` tests); ARM64 in CI.
- ADR-0199 amends ADR-0191 §1, §2 and §4, and ADR-0191's `Status:` line
  names it. Its *Alternatives considered* weighs `*` toward zero, and
  rounding to the nearest.
- The book's *Positions and angles* says which product slows a speed and
  that directions mirror; its `fixed-point` snippet slows a speed going
  up to 0 with `scale_toward_zero`.

Deviations:

- The ticket's §1 amendment wasn't named in its scope (it lists §2 and
  §4); ADR-0199 also amends §1, where `F` from 0 to 30 is now checked.
- `VALID` is evaluated through one private `const fn checked_f`, which
  the four constants and three constructors call, rather than in each
  body. `convert` and `Default` (now written by hand, as `ZERO`) go
  through it too, past the ticket's list: the review found `convert`
  made a `Fixed<31>` unchecked.
- The mirrors of `from_angle` and `normalize` hold for every `len` but
  `Fx::MIN`, where a part of 2^31 raw saturates at `MAX` one way and is
  `MIN` the other; the docs, ADR-0199 and a test say so.

Clauses: 1119, 1122 and 2173 were open, so each "if not" branch held
here (nothing to do in this PR); their clauses now say what holds.

Searched the game (2026-12-04): `gh search code --repo
ibasho-corp/visions-of-shuyi` for `FxVec2`, `sin_fx`, `from_angle`,
`shuyi_core::Fx` and `mul_toward_zero`: no hits. The game pins
`81ff016f`, before the numeric core.

Breaking: shuyi-core: `FxVec2`: no longer implements `PartialOrd` or `Ord`; a game that sorts vectors or keys a `BTreeMap` by one picks the order it means

```migration
since: 0.1.0
what: FxVec2 has no order; sort or key by the order you mean.
old: impl Ord for FxVec2
new: no PartialOrd or Ord on FxVec2
before: |
  points.sort();
after: |
  points.sort_by_key(|p| (p.x, p.y));
find: ["points.sort()"]
```

Breaking: shuyi-core: `fx.ron` "angle NNN" and "vec I J length normalize angle" rows: `Angle::sin_fx`, `cos_fx`, `FxVec2::from_angle` and `normalize` round toward zero, so their values below 0 moved by a raw unit; a game's own golden table that holds them is re-blessed

```migration
since: 0.1.0
what: The Fx sine, from_angle and normalize round toward zero; re-bless a golden table that holds them.
old: Angle::sin_fx() == Fx::from_raw(sin() >> 8)
new: Angle::sin_fx() == Fx::from_raw(sin() / 256)
before: |
  assert_eq!(Angle::new(255).sin_fx().raw(), -7);
after: |
  assert_eq!(Angle::new(255).sin_fx().raw(), -6);
find: ["sin_fx().raw(), -7"]
```

Behaviour: shuyi-core: `Angle::sin_fx` and `cos_fx`, `FxVec2::from_angle` and `FxVec2::normalize` round toward zero, not down: a value below 0 that isn't whole is one raw unit nearer 0 than before, so a direction and its mirror are mirrors to the bit
Behaviour: shuyi-core: `Fixed<F>` with `F` past 30 fails to compile (E0080) as soon as a constant, `Default`, `from_raw`, `from_int`, `from_ratio` or a `convert` into it is used

Book: `site/content/learn/book/rules-as-commands.md`, *Positions and angles*, and its `fixed-point` snippet in `site/snippets/src/rules.rs`.
Skills: none, no schema, template, format or problem code changed, and the skill pack says nothing of `Fx`'s rounding.
Guides: none, no direction, module or move is added.

Follow-ups: none
