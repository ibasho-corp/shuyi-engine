---
id: "2173"
title: "One pixel rectangle and one clock for a clip, decided before animated tiles build on them: an ADR per concept, a clip's frame drawn as a sprite with no helper, and noise as `Fixed<16>`"
type: infra
milestone: MVP
tier: 1
model: opus-5.5 / gpt-6.1-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-12-04
---

# 2173 — One pixel rectangle and one clock for a clip, before animated tiles build on them

## Context

Found by the retro of PRs #720–#830 (2026-12-04).

On 2026-12-01 Nick said, of numbers, animation and maps: "I want to
consolidate all similar types we need before mvp so probably should be
1.0" (`docs/decisions.md`, *what 1.0 is for*). 2139 (#800) and 2170
(#823) quote it, and built one number type: `Fixed<F>`, `Fx`, `FxVec2`,
`FxRect` and `Angle`
([ADR-0191](../../docs/adr/0191-the-numeric-core-fixed-point-vectors-rects-and-angles.md)).
Nothing consolidated the similar types that were already there, and
2231 (#830), in 1.0 at tier 0, added two more seams. Checked on `main`
at 0839c3e5:

**Rectangles.**

| Type | Where | Fields |
| ---- | ----- | ------ |
| `ImageRect` | `crates/assets/src/image.rs:257` | `x`, `y`, `w`, `h`: `u32`, image pixels |
| `AtlasRect` | `crates/assets/src/font.rs:227` | the same four `u32`, atlas or font-page pixels |
| `Rect` | `crates/ui/src/frame/glyph_buffer.rs:134` | four `i32`, "a rectangle of cells" |
| `PxRect` | `crates/ui/src/frame/glyph_buffer.rs:203` | `pub type PxRect = Rect`: pixels, the same type as cells |
| `FxRect` | `crates/core/src/fx/rect.rs:25` | four `Fx` (#800) |

`ImageRect` and `AtlasRect` are one shape under two names, and a cell
rectangle and a pixel rectangle are one type.

**A clip's frame is not a sprite's `src`.** `AnimationClip<F = ImageRect>`
(`crates/assets/src/anim.rs:134`) gives `frame_at(&clip, elapsed_ms) ->
Option<&ImageRect>` (`anim.rs:260`). A `Sprite` takes
`Sprite::new(image: ImageId, src: PxRect, dest: PxRect, layer: Layer)`
(`glyph_buffer.rs:347`). The conversion is
`shuyi_ui::grid::sprite::src_rect` (`crates/ui/src/grid/sprite.rs:309`),
in the grid kit. `crates/ui/src/frame/slice.rs:24` writes its own
(`src_of`). `skills/shuyi-animate/SKILL.md:103-106` says "draw the
rectangle `frame_at` gives" with no word on the conversion. The skill
has no worked example yet (3759), so nothing compiles that path.

**A clip's time is one of several clocks.**
- `Ctx::clock_s: f64` seconds (`crates/ui/src/ctx.rs:470`).
- `FrameInput::dt() -> f32` seconds (`crates/ui/src/input/frame.rs:210`).
- `HurryClock::tick(dt: f32, ..)` (`crates/ui/src/hurry.rs:78`).
- `MapScene::clock_ms: u64` (`crates/ui/src/grid/scene.rs:62`).
- `frame_at(.., elapsed_ms: u64)`, with `ClipFrame::ms: u32`
  (`anim.rs:93`).
- The cinematic's `t_ms: u64` and `u32` lengths
  (`crates/ui/src/cinematic.rs:50-140`).
- `Millis(pub u64)` (`crates/platform/src/platform.rs:33`).
- The steps, with `shuyi_core::timer::ms_from_steps`.

The shuyi-animate skill's step 1 tells a screen to add up `input.dt()`
or read `ctx.clock_s`, both in seconds. Its step 2 then calls
`frame_at` in milliseconds. 2340 (After MVP) plans to play effects "on
`ctx.clock_s` in whole ms" (its Scope, about line 185), a third
conversion.

**Fractions.** A noise sample is an `i32` in `-ONE..=ONE`, `ONE = 1 <<
16` (`crates/procgen/src/noise.rs:33`, `sample` at line 271, `grid` at
line 297). It is converted by `noise::to_fx` (`noise.rs:370`, a shift),
which ADR-0191 §7 wrote. `Fixed<16>` is the same number as a type, and
`Fixed::convert` (`crates/core/src/fx.rs:163`) gives the `Fx`.

**Why before 2359.** 2359 (animated tiles and unit frames, tier 0, in
1.0) builds `TileMotion::picture(still: ImageRect, at: Pos, clock_ms:
u64) -> ImageRect` and `UnitClips` on these types, and paints through
`src_rect`. Nick also ruled that "breaks are fine after" 1.0. So the
point is not to spare a later break: it is the consolidation he asked
for before the first release, done before more code depends on the
duplicates.

**The game** (pinned at `81ff016feb4c4c5dc6edb73a4df526f7b4c24128`):
- `gh search code --repo ibasho-corp/visions-of-shuyi AtlasRect` finds
  `crates/content/src/font.rs`.
- `ImageRect` finds eight files or more (`crates/content/src/flipbook.rs`,
  `tileset/frames.rs`, `tileset/trees.rs`, `effect.rs`, `tileset.rs`,
  `crates/ui/src/frames/gauge.rs`, `map_view/sprite/moving.rs`).
- `PxRect` finds eight or more (`crates/ui/src/lib.rs`, `frames/gauge.rs`,
  `frames/cursor.rs`, `map_view/sprite/trees.rs`, …).
- `clock_s` finds `crates/ui/src/screen.rs`, `flow.rs`,
  `screens/world_map.rs`, `screens/camp.rs` and others.

So each move is a `Breaking:` line with a `migration` block (ADR-0038
§6, ADR-0169), and the game's pin move follows.

## Nick input

None. Nick decided that the types are consolidated before 1.0; which
type each concept keeps is technical.

## Scope

**In:**
- **An ADR** (the `write-adr` skill; it may amend ADR-0191 §7 and
  ADR-0039's table) that names, for each concept, the one type a game
  uses, and argues each other in one line, as ADR-0195 argues
  exhaustive types:
  - a picture's pixel rectangle (`ImageRect`, `AtlasRect`);
  - the frame's rectangles: whether `PxRect` stays an alias of the cell
    `Rect` or becomes a type of its own (the move itself is not in this
    PR; see **Out**);
  - a screen's clock for motion (`clock_s`, `dt`, `clock_ms`,
    `elapsed_ms`, `t_ms`, `Millis`), and which of them stay as what
    they are (a frame's `dt` for a skin's in-between, say) and why;
  - a fraction in `0..=1` or `-1..=1` (noise samples, `Angle::UNIT`'s
    table values), against ADR-0191's `Fixed<F>`.
- **From 2172 (done):** ADR-0199 amends ADR-0191, and ADR-0191's
  `Status:` line names it. This ticket's ADR is named on that line
  beside ADR-0199, and its `Fixed<16>` compiles under 2172's `F <= 30`
  check (`Fixed::VALID`).
- **One picture rectangle**: `AtlasRect` goes, and its users take
  `ImageRect` (or the reverse, as the ADR says). The font atlas's and
  the proportional font's RON files read the same keys, so no file
  changes. `tools/exhaustive.ron` loses the removed path.
- **A clip's frame is a sprite's `src` in one call**: a conversion in
  `shuyi-ui` from the picture rectangle to `PxRect` (`From<ImageRect>
  for Rect`, or what the ADR picks), used by `src_rect`, `slice.rs`'s
  `src_of` and the clip path. `src_rect` keeps its signature, so 2338
  and 2359 can call it (no alias question). A doc example on the
  conversion loads nothing, builds an `AnimationClip`, calls
  `frame_at`, and builds a `Sprite` from it, compiled by
  `cargo test --doc`. It is listed in `tools/doc-entry-points.ron` if
  the conversion is an entry point (ticket 2842).
- **One clock for a clip**: a screen reads the ADR's clock where it
  calls `frame_at`, with no unit conversion, and `MapScene::clock_ms`
  is the same type. If that is a new `Ctx` field (`clock_ms: u64`,
  kept beside `clock_s` by the platform as `clock_s` is kept), the
  headless runner and the Harness advance it as they advance `clock_s`.
  The other clocks move only as far as the clip path needs; the ADR
  says when the rest move.
- **Noise as `Fixed<16>`** (`shuyi-procgen`): `Noise::sample` returns
  `Fixed<16>`, `Noise::grid` a `Grid<Fixed<16>>`, `ONE` goes (a game
  writes `Fixed::<16>::ONE`), and `to_fx` goes (`.convert::<8>()`).
  Serde of `Fixed` is its raw `i32`, so the golden noise table's values
  don't change; if they do, the ADR says why.
- **The skill** (`skills/shuyi-animate/SKILL.md`): steps 1–2 and the
  *Animation clips* section use the one clock and the conversion. The
  `shuyi-procgen` skill uses `Fixed<16>`. The book's chapters that name
  any moved type follow (2802).
- **Either order with 3759:** if 3759 is done, its worked example's
  stage moves to the conversion and the clock in this PR, and CI's
  `skills` job passes; if not, nothing to do (3759 writes its stage on
  the types this ticket leaves).
- **Either order with 2735:** if 2735 is done, its floor-2 threshold
  (`ONE / 4`) moves to `Fixed::<16>::from_ratio(1, 4)` in this PR
  (`Fixed`'s `Div` takes a `Fixed`, not an integer); if not, nothing to
  do (2735 writes the threshold in the type the noise move leaves).
- **Public types** (ADR-0039): the picture rectangle and `Fixed<16>`
  stay `plain`. A new `Ctx` field follows `Ctx`'s kind as
  `tools/exhaustive.ron` lists it.
- **For the game:** a break. Each moved item gets a `Breaking:` line and
  a `migration` block whose `find` is what the game writes (the searches
  above). The game's PR that moves the pin follows.

**Out (do not do):**
- Making `PxRect` a type of its own across `shuyi-ui` (about 190 uses):
  if the ADR picks it, it is a follow-up ticket of this milestone and
  tier, added to 2005's `blocked_by`.
- `HurryClock`, the cinematic's clock and `Millis` moving to the ADR's
  clock, past what the clip path needs: the ADR names the follow-up.
- Animated tiles and unit clips (2359, which is blocked by this ticket).
- The shuyi-animate worked example (3759), effects on the clock (2340),
  and game speed and hit stop (2123).
- Rotated sprites and their pivot (2335).

**Estimated size:** about 1,300 lines (code 450, tests 300, the ADR
250, docs and migrations 300).

**Split:** past 900 lines, split off the noise move (`Fixed<16>`, its
skill and the 2735 clause) into a new ticket of this milestone and tier,
added to 2005's `blocked_by`. The new ticket is either order with this
one, not blocked by it (nothing here needs the noise move). The PR that
splits rewrites 2735's **Either order with 2173** clause to name the new
ticket, with the same two branches, and the new ticket carries the
clause above in its place.

## Implementation steps

1. Read ADR-0191, ADR-0039 and ADR-0195, `crates/assets/src/anim.rs`,
   `image.rs` and `font.rs`, `crates/ui/src/frame/glyph_buffer.rs`,
   `crates/ui/src/grid/sprite.rs`, `crates/ui/src/ctx.rs`,
   `crates/procgen/src/noise.rs`, and 2359's Scope.
2. Write the ADR and get the choice of each concept down first.
3. Merge the picture rectangles; run `cargo xtask api` locally to see
   the break, and write its `Breaking:` line.
4. Write the conversion and its doc example; move `src_rect` and
   `src_of` onto it.
5. Give a screen the clip's clock; move the skill's steps.
6. Move noise to `Fixed<16>` (or split it off at the **Split** line).
7. Write the migrations, update the skills and the book, and run the
   gates.

## Acceptance criteria

- [x] The ADR names one type for each of the four concepts, and argues
      each other type in a line.
- [x] `rg -n 'pub struct AtlasRect|pub struct ImageRect' crates` finds
      one of the two, and the font atlas and proportional font fixtures
      still load unchanged.
- [x] A doc example builds an `AnimationClip`, calls `frame_at`, and
      passes its result to `Sprite::new` with no helper from
      `shuyi_ui::grid`, and `cargo test --doc -p shuyi-ui` runs it.
- [x] A screen gets a clip's time without converting units: a Harness
      test advances a screen by `h.wait(0.5)` and reads the clock it
      passes to `frame_at` as 500 ms (or the ADR's type's equal):
      `crates/platform/tests/it/clip_clock.rs`.
- [x] `Noise::sample` returns `Fixed<16>`, and the golden noise table
      is unchanged, or the ADR says why it moved.
- [x] Each moved item has a `Breaking:` line and a `migration` block.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the conversion at the `u32` and `i32` limits (saturating as
  `side` does today); the font atlas and the proportional font read
  with the one rectangle; `Noise::sample`'s range in `Fixed<16>`.
- Property: `frame_at`'s rectangle, converted, equals `src_rect` of it,
  for any rectangle.
- Snapshot / integration: the golden noise table; every `frame-png`
  snapshot unchanged; the Harness test of the clock.

## Completion notes

What was done:

- **ADR-0198** names one type a concept and argues each other in a line.
  It amends ADR-0191 §7, ADR-0039's table and ADR-0185 §3, whose
  `Status:` lines name it.
- **One picture rectangle:** `AtlasRect` is gone; the font atlas, the
  proportional font, the BMFont reader, `shuyi font-atlas`,
  `shuyi text-font`, the raster backend and macroquad's renderer take
  `ImageRect`. `tools/exhaustive.ron` lost the path.
- **A clip's frame as a sprite's `src`:** `From<ImageRect> for Rect`
  (`crates/ui/src/frame/glyph_buffer.rs`), saturating at `i32::MAX`, with
  the doc example the criterion asks for. `src_rect` keeps its signature
  and calls it; `slice.rs`'s `src_of` is gone. It is not an entry point
  (a trait impl, not an item `tools/doc-entry-points.ron` can list), so
  that list is unchanged.
- **One clock for a clip:** `Ctx::clock_ms()`, a method computed from
  `clock_s` (`ease::millis`'s rounding, now shared as `millis_f64`), not
  a field, so `Game`, the headless runner and the Harness need no change.
  The toy grid screen fills `MapScene::clock_ms` from it, in place of its
  sum of each frame's rounded milliseconds (2% fast at 60 frames a
  second).
- **Noise as `Fixed<16>`:** `Noise::sample`, `noise::value` and
  `noise::gradient` return `Fixed<16>`, `Noise::grid` a
  `Grid<Fixed<16>>`; `noise::ONE` and `noise::to_fx` are gone. The golden
  noise table prints the raw values and didn't move.
- The shuyi-animate skill's *Animation clips*, tween and steps 1–2, the
  shuyi-procgen skill, the book's *Frame and skins* chapter (*A picture
  that moves*), `shuyi-procgen`'s README and crate docs, and `frame_at`'s
  docs follow.

Deviations:

- The ticket was a day old: nothing to re-check. Its technical choices
  were settled before the code, by agent, in ADR-0198: `ImageRect` stays,
  `PxRect` stays an alias (nothing left to move), the clock is a method,
  and `HurryClock`, the cinematic's seconds entries, `Millis` and the
  steps stay as they are, each argued in §3 (so no clock follow-up).
- ADR-0198 also moves `Angle::sin` and `cos` to `Fixed<16>` (§4), the
  other fraction the ticket named. That is 2176, blocked by 2172 (which
  rewrites their callers `sin_fx`, `cos_fx` and `along`, and was running
  in another session), and added to 2005's `blocked_by`.
- `cargo xtask api` failed locally on its base checkout
  (`target/api-base/crates/core/src/lib.rs` not found), before reading
  this change; CI's `api` job runs it.
- The **Split** line (past 900 lines) wasn't reached: `cargo xtask
  pr-size` counts the PR under it, so the noise move stays here.
- The either-order clauses: 2172, 3759 and 2735 were open, so their
  *if not* branches held here; their clauses now say what 2173 left
  (**From 2173 (done)**), and 2359's note too.

Follow-ups: 2176

Coordinated: 3741 (told of the files; no overlap answered)

Nick input: none.

Game: the game's next pin move, `crates/content/src/font.rs` (`AtlasRect`); searched with `gh search code --repo ibasho-corp/visions-of-shuyi` for `AtlasRect` (that file), `shuyi_procgen` and `noise::` (no use of the engine's noise: `crates/tools/src/sfx.rs` is its sound's noise), `src_of` (none), and `frame_at` and `clock_ms` (its own clocks, which build on, not break).

Book: `site/content/learn/book/frame-and-skins.md` gains *A picture that moves*.

Skills: `skills/shuyi-animate/SKILL.md` and `skills/shuyi-procgen/SKILL.md` updated.

Breaking: shuyi-assets: `font::AtlasRect`: removed; the font atlas's and the proportional font's rectangles are `image::ImageRect`.

```migration
since: 0.1.0
what: A font's pixel rectangle is the one picture rectangle, ImageRect.
old: shuyi_assets::font::AtlasRect
new: shuyi_assets::image::ImageRect
before: |
  use shuyi_assets::font::AtlasRect;
  let rect = AtlasRect { x: 0, y: 0, w: 8, h: 16 };
after: |
  use shuyi_assets::image::ImageRect;
  let rect = ImageRect { x: 0, y: 0, w: 8, h: 16 };
find: ["AtlasRect"]
```

Breaking: shuyi-procgen: `Noise::sample`, `Noise::grid`, `noise::value`, `noise::gradient`: a sample is a `Fixed<16>`, not an `i32`; `noise::ONE` and `noise::to_fx` are removed.

```migration
since: 0.1.0
what: A noise sample is a Fixed<16> in -1..=1; ONE is Fixed::<16>::ONE and to_fx is convert::<8>().
old: Noise::sample(..) -> i32, Noise::grid(..) -> Grid<i32>, noise::ONE, noise::to_fx(n)
new: Noise::sample(..) -> Fixed<16>, Noise::grid(..) -> Grid<Fixed<16>>, Fixed::<16>::ONE, n.convert::<8>()
before: |
  use shuyi_procgen::noise::{to_fx, ONE};
  let h: i32 = noise.sample(seed, pos);
  let water = h < -ONE / 4;
  let height = to_fx(h);
after: |
  use shuyi_core::Fixed;
  let h: Fixed<16> = noise.sample(seed, pos);
  let water = h < -Fixed::<16>::from_ratio(1, 4);
  let height = h.convert::<8>();
find: ["to_fx", "ONE / "]
```

Behaviour: shuyi-assets: a rectangle in a font atlas's or a proportional font's file with a key other than `x`, `y`, `w` and `h` is refused, as every other picture rectangle is.

Behaviour: shuyi-ui: `nine_slice_sprites` of a picture whose rectangle has a side past `i32` draws its sprites with that side at `i32::MAX`, where it drew none (no picture is that large).

Behaviour: shuyi-ui: the toy grid screen's `Field::clock_ms` is the game's clock (`ctx.clock_ms()`) at its last update, not its own sum of each frame's rounded milliseconds.
