# ADR-0198: One type per concept before 1.0: `ImageRect` for a picture's pixels, `PxRect` an alias of the frame's `Rect`, `Ctx::clock_ms` for a clip, and `Fixed<16>` for a fraction

- **Status:** Accepted
- **Date:** 2026-12-04
- **Related tickets:** 2173 (this), 2139 and 2170 (the numeric core,
  ADR-0191), 2231 (animation clips), 2359 (animated tiles, built on this),
  2176 (`Angle`'s sine as `Fixed<16>`), 2005 (the first release)
- **Amends:** ADR-0039 (its table: `ImageRect` is the one picture rectangle;
  `AtlasRect` is gone); ADR-0185 §3 (a sample's type, its bits unchanged; a
  sample is a `Fixed<16>`, and `noise::ONE` is gone; its bits are the same);
  ADR-0191 §7 (a noise sample is a `Fixed<16>`, and `to_fx` is gone)
- **Governs:** `crates/assets/src/image.rs`, `crates/ui/src/ctx.rs`,
  `crates/core/src/fx.rs`, `tools/exhaustive.ron`,
  `crates/ui/src/frame/glyph_buffer.rs`

## Context

On 2026-12-01 Nick asked that the similar types a game needs be
consolidated before 1.0 (`docs/decisions.md`, *what 1.0 is for*). 2139
built one number type (ADR-0191), but the types already there stayed
side by side, and 2231 added two more seams. On `main` at `d67df23f`:

- **Rectangles.** `ImageRect` (`shuyi_assets::image`) and `AtlasRect`
  (`shuyi_assets::font`) were the same four `u32` pixels of a picture
  under two names. The frame's `Rect` (`shuyi_ui::frame`) is four `i32`
  cells, and `PxRect` an alias of it in console pixels. `FxRect` is the
  simulation's, in `Fx`.
- **A clip's frame and a sprite.** `frame_at` gives an `&ImageRect`, and
  `Sprite::new` takes a `PxRect` `src`. The conversion was
  `shuyi_ui::grid::sprite::src_rect`, in the grid kit, and `slice.rs`
  wrote its own; a screen outside the grid kit had none.
- **Clocks.** A screen had `Ctx::clock_s: f64` seconds and
  `FrameInput::dt()`, `f32` seconds. `frame_at`, `MapScene::clock_ms`
  and the cinematic's `t_ms` are `u64` milliseconds. The shuyi-animate
  skill told a screen to add up `dt` or read `clock_s`, then call
  `frame_at` in milliseconds: a conversion each game wrote. The toy grid
  screen wrote one, adding each frame's rounded milliseconds, which runs
  2% fast at 60 frames a second (17 ms for each 16.7).
- **Fractions.** A noise sample was an `i32` in `-ONE..=ONE`, `ONE = 1 <<
  16`, turned into an `Fx` by `noise::to_fx`; `Angle::sin` and `cos`
  give an `i32` in 1/65,536 (`Angle::UNIT`). Both are ADR-0191's
  `Fixed<16>` without its type.

2359 builds animated tiles and unit clips on these types, so they are
settled before it.

## Decision

For each concept, the one type a game uses, and each other type in a
line. Before the first release a rename keeps no alias (ADR-0195 §3).

### 1. A picture's pixel rectangle: `shuyi_assets::image::ImageRect`

- **`ImageRect`** stays: four `u32`, `#[serde(deny_unknown_fields)]`,
  `plain` in `tools/exhaustive.ron`. `Picture`, `AnimationClip`,
  tilesets, nine-slices and fonts take it.
- **`AtlasRect`** goes: its fields, its keys in a file and its meaning
  were `ImageRect`'s. The font atlas's methods (`cell_rect`,
  `glyph_rect`, …) and `Glyph::rect` give an `ImageRect`; a font file
  reads the same `(x:, y:, w:, h:)` and now refuses an unknown key, as
  every other picture rectangle does.
- **`FxRect`** stays the simulation's rectangle, in `Fx` (ADR-0191): a
  picture is never in the rules.

### 2. The frame's rectangles: `Rect`, with `PxRect` an alias

- **`Rect`** (four `i32`) stays the frame's rectangle for cells and
  console pixels alike, and **`PxRect` stays an alias** of it: the name
  says the unit where a signature takes pixels (`Sprite::src`, `dest`,
  `clip`).
- A type of its own for pixels was weighed and lost (see *Alternatives*):
  no follow-up ticket.
- **The conversion from a picture's rectangle to a sprite's `src` is
  `From<ImageRect> for Rect`**, in `shuyi_ui::frame::glyph_buffer`. A
  side past `i32` becomes `i32::MAX`, as the grid kit's `side` does. A
  screen draws a clip's frame as `Sprite::new(image,
  Rect::from(*shown), dest, layer)`, with nothing from the grid kit.
  `src_rect` keeps its signature and calls it; `slice.rs`'s own
  conversion is gone.

### 3. A screen's clock for motion: `Ctx::clock_ms() -> u64`

- **`Ctx::clock_ms()`** is the one clock a clip plays on: `clock_s` to
  the nearest whole millisecond (`ease::millis`'s rounding), computed
  from it on each call, so the two never drift apart and nothing else
  advances it. Like `clock_s` it stands still while the debug pause
  holds. A screen keeps the clock its clip started at and passes the
  difference to `frame_at`. A method, not a field: a runner, the
  Harness or a test that sets `clock_s` moves it too.
- **`MapScene::clock_ms: u64`** is the same clock: a grid screen fills it
  from `ctx.clock_ms()`. The toy grid screen does, in place of its own
  sum.
- **`frame_at(.., elapsed_ms: u64)`** and **`ClipFrame::ms: u32`** stay:
  a time on the clock is `u64`, a frame's length `u32`, as the audio's
  and the cinematic's lengths are.
- **`Ctx::clock_s: f64`** stays the source, for a tween in floats
  (`ease_f32`, a blink) that wants seconds.
- **`FrameInput::dt() -> f32`** stays a frame's step, for what moves by
  integrating it: a skin's in-between (the cursor's glide, a walk's
  `t`).
- **`HurryClock::tick(dt: f32, ..)`** stays on `dt`: it runs faster
  while a key is held, so it is a clock of its own built from the
  frame's step, not a reading of the game's.
- **The cinematic's `t_ms: u64`** is already this clock's type. Its
  seconds entries (`Timeline::at(t: f32)`, `CinematicPlayer::at(t)`) stay,
  for a time kept in seconds: its own, or the music's (`MusicClock`).
- **`shuyi_platform::Millis(u64)`** stays the platform's wall clock,
  handed to `App::frame`: it runs through the debug pause and a load,
  so it is not the game's time.
- **Steps** stay a tick game's simulation time, and
  `shuyi_core::timer::ms_from_steps(step - start_step)` the one
  conversion to a clip's milliseconds (`frame_at`'s docs).

Nothing else moves, so no ticket follows this section.

### 4. A fraction in `0..=1` or `-1..=1`: `shuyi_core::Fixed<16>`

- **A noise sample is a `Fixed<16>`**: `Noise::sample`, `noise::value`
  and `noise::gradient` return one, and `Noise::grid` a
  `Grid<Fixed<16>>`. `noise::ONE` goes (a game writes
  `Fixed::<16>::ONE`), and so does `noise::to_fx` (`.convert::<8>()`,
  which rounds the same way, toward negative infinity). `Fixed` serializes
  as its raw `i32`, so the golden noise table (ADR-0185) doesn't move.
- **`Angle::sin` and `Angle::cos`** move to `Fixed<16>` too, and
  `Angle::UNIT` goes, in 2176 (this milestone and tier, in 2005's
  `blocked_by`): the sound code's and the cursor's callers are outside
  this ticket's scope.
- **`Fx` (`Fixed<8>`)** stays the number of a position, a speed or a
  length (ADR-0191); 16 fraction bits are for a value that never passes
  1, where 8 would lose its detail.

## Consequences

- A game writes one rectangle for a picture, one conversion to a
  sprite, one clock for a clip and one type for a fraction. The
  shuyi-animate skill's steps call `ctx.clock_ms()` and `Rect::from`.
- Each move is a break: `AtlasRect`, `noise::ONE` and `noise::to_fx`
  go, the noise functions return `Fixed<16>`, and a font file with an
  unknown key in a rectangle is refused. The game moves at its next pin
  (`AtlasRect` in its font code, no noise).
- A frame rectangle past `i32` in a nine-slice is now saturated, as the
  grid kit's always was, where `slice.rs` drew no sprite: no picture is
  that large (`MAX_SIDE`).
- The toy grid's clock reads the game's from its first update, not its
  own from zero: the same at its start, and no longer 2% fast.

## Alternatives considered

- **`AtlasRect` kept, `ImageRect` gone.** The picture types (`Picture`,
  clips, nine-slices, tilesets) and the game's eight files use
  `ImageRect`; fonts are the one user of `AtlasRect`.
- **`PxRect` a type of its own** (about 190 uses in `shuyi-ui`). It would
  catch a cell passed for a pixel, but every method of `Rect`
  (`intersect`, `contains`, `centered_in`) would be written twice, and
  every place that turns cells into pixels (a cell's `cell_px`) would
  convert between them; the console's two spaces meet in the same
  frame, and the alias's name already says which a field holds. The
  consolidation asked for fewer types, not more.
- **A `Ctx::clock_ms` field advanced beside `clock_s`.** Two numbers to
  keep in step in `Game`, the headless runner, the Harness and every
  test that sets `clock_s`; a sum of rounded frames drifts, and a field
  rounded from `clock_s` each frame is the method with a copy.
- **A `Duration` or a `Millis` newtype for the clip clock.** `frame_at`,
  `MapScene::clock_ms` and the cinematic already take `u64`
  milliseconds, and `core::time::Duration` is wider than a clip needs;
  a newtype would be a fourth spelling of the same number.
- **The noise left in `i32` with `ONE`.** It is `Fixed<16>` without the
  type, and `to_fx` a second name for `convert`.
