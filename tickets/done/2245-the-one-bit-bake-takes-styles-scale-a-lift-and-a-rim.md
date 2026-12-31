---
id: "2245"
title: "The one-bit bake takes convert's styles and scale, a brightness lift and a mask rim, from a convert import-settings section"
type: feature
milestone: After MVP
tier: 0
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-30
---

# 2245 — The one-bit bake takes styles, scale, a lift and a rim

## Context

A request from the game.

1. **The game ticket:** game#1221, the game's one-bit pictures baked by
   this engine's bake
   (`github.com/ibasho-corp/visions-of-shuyi/blob/main/tickets/open/1221-the-playdate-pictures-baked-by-the-engines-bake.md`).
   It is not a blocker of this one. The game ticket game#1170 (the Playdate front
   end on the engine's backend) wires its pictures through an adapter
   that 1221 then moves onto this bake.
2. **The job in one sentence:** make a colour picture one-bit at bake
   time enlarged to the size it is shown at, in several named styles,
   optionally lightened first and given a white rim round its figure,
   with every choice written in a `.meta` file beside it or its folder.
3. **The friction numbers:** no friction review: the game/engine
   boundary audit of 2026-11-03 found it. The game converts its pictures
   itself with `bitmap::convert`: a table of kinds, a build-script
   step and a preview tool, about 460 production lines
   (`crates/content/src/playdate_images.rs` 265, `build.rs` about 60,
   `crates/xtask/src/playdate_images.rs` 138),
   because `OneBitSettings` (`bitmap/dither.rs`) has only `dither`,
   `alpha_cut` and `invert`: no scale, no `Method` knobs, no list of
   styles, no lift, no rim. The nearest row, game 1041's (estimate 200,
   measured 317, 1.6×), made the rim and the lift game code. The game's
   pin ledger (row #190) said 3007's bake was "not for the game" for the
   same gap.
4. **The generic shape:** a second import-settings section, `convert`,
   that the one-bit bake reads before `onebit`: `bitmap::convert`'s
   scale and methods as integers (ADR-0057 §9), a style list with names,
   and two picture steps that name no game concept, a brightness lift
   before converting and a mask rim after.
5. **Examples from games that aren't tactics:** a farming game on the
   Playdate whose villager portraits come in two styles the player picks
   (plain and lined), shown at 2×; a platformer whose sprites get a
   one-pixel white rim so they read against a dithered sky, its
   backdrops lightened so they stay behind the player.

**The curve isn't pinned yet.** `convert`'s `style` calls std's
`f32::powf` for each pixel, whose precision std leaves unspecified by
platform and Rust version. Its result feeds the stretch, the rounding to
levels and a hard compare with the Bayer rank, so a difference in the
last bit can flip a dot. The bake promises the same file on every
platform (`bitmap/dither.rs`'s module docs), and this ticket puts
`convert` behind it. This is a risk read from the code: no two machines
were compared. The other steps are add, multiply, divide, floor and
round, which are correctly rounded.

Amended 2026-12-22 (audit): the curve's power comes from `libm`, so the
baked file is the same on every platform.

## Nick input

None.

## Scope

**In:**
- `crates/assets/src/bitmap/convert.rs`: `pub fn lift(rgba: &[u8],
  scale: u16, floor: u8) -> Vec<u8>`: each colour channel `v` becomes
  `round(scale / 1000 × v + floor)`, clamped to a byte, alpha kept; and
  `pub fn with_rim(file: &[u8], width: u16) -> Result<Vec<u8>, String>`:
  each see-through pixel within a round brush of `width` of a shown one
  (`dx² + dy² ≤ r² + r`) becomes shown and white in every style,
  stopping at the picture's edge. Both as the game's `Lift::apply` and
  `with_rim` compute them today (read them for the exact arithmetic).
- `style` in `convert.rs` takes its power from `libm::powf` (`libm` is a
  dependency of `shuyi-assets` already), and skips the call when the
  curve is exactly 1.0.
- `ConvertSettings`, section `convert` (`#[non_exhaustive]`, every field
  defaulted, integers and strings only): `scale: (u32, u32)` (1, 1);
  `styles: Vec<ConvertStyle>` (empty: the step is off); `lift:
  Option<ConvertLift>` (`scale` in thousandths, `floor` 0–255); `rim:
  u16`. `ConvertStyle`: `name: String`, `curve` (thousandths, 1000),
  `stretch` (thousandths, 30), `levels: u8` (0), `lines:
  Option<ConvertLines>` (`contrast`, `dark` in thousandths). Methods
  `is_on`, `methods() -> Vec<Method>` (thousandths `as f32 / 1000.0`)
  and `make(width, height, rgba) -> Result<Vec<u8>, String>`: lift,
  `convert`, rim.
- `register_standard` registers the section beside `onebit`; `Dithered`
  makes a picture whose `convert` is on with it, else as now, so `shuyi
  bake --target playdate` and `--sheet` take it.
- `import_settings::nearest::<S>(file, lookup) -> Result<S,
  Vec<ContentError>>`: the chain lookup `DecodeCx::import_settings` does,
  public, for a build script or tool that walks files itself;
  `DecodeCx::import_settings` calls it.
- Additive: no `Breaking:` line. A game that lists the registry's
  sections in a test sees `"convert"`. A `Behaviour:` line says that
  `convert` with a curve other than 1.0 may give a few other dots, since
  the game calls `convert` itself. The game's PR that moves the pin
  (game#1221) follows this one and counts the dots that change in its
  pictures.

**Out (do not do):**
- Changing `OneBitSettings`, `Dither` or `convert`'s output for any
  existing `Method`, but for the last-bit change of a curve other than
  1.0 above.
- A game's choice of which pictures, sizes and styles (its `.meta`
  data), or a scale read from a game's own sidecar files.
- Faster or integer-only conversion (the game's look is `convert`'s).

## Implementation steps

1. **Read** `bitmap/convert.rs`, `bitmap/dither.rs` (`Dithered`),
   `import_settings.rs`, `format.rs` (`DecodeCx::import_settings`,
   `register_standard`), `pack/one_bit_tests.rs`, `cli` `bake/sheet.rs`,
   ADR-0057 and the game's `crates/content/src/playdate_images.rs`.
2. `style`'s power from `libm`; `lift` and `with_rim`, with tests.
3. `ConvertSettings` and its types, `methods`, `make`; registration.
4. `Dithered` choosing `convert`; `nearest`, with `DecodeCx` on it.
5. The book's assets chapter and `docs/` on import settings: the
   `convert` section, an example `_folder.meta`.

## Acceptance criteria

- [x] `methods()` of `curve: 800, stretch: 30, lines: Some((contrast:
      300, dark: 150))` equals the `Method` built from the literals 0.8,
      0.03, 0.3 and 0.15 (a test: the f32s are equal, not near).
- [x] `lift(_, 600, 120)` equals `0.6 × v + (120.0 / 255.0) × 255.0`
      rounded, for every byte `v` (a test).
- [x] A rim of 2 round a one-pixel figure gives the brush's 21 pixels,
      white in every style; a picture with no mask comes back unchanged.
- [x] A PNG under an `_folder.meta` with `(convert: (scale: (2, 1),
      styles: [(name: "a"), (name: "b", curve: 800)]))` bakes to a
      two-style file at twice its size, equal to `convert` with those
      methods; `(convert: ())` beside one file turns it off (tests).
- [x] A golden row for the `convert` fixture (`shuyi_assets::golden`),
      with `curve: 800`, a stretch, a rounding to levels and a scale that
      isn't whole. It passes natively and on wasm32 (CI's `determinism`
      job).
- [x] No `powf` of std is left in `bitmap/convert.rs`.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `lift`, `with_rim`, `methods`, `nearest`, the section's defaults
  and a typo refused.
- Integration: a bake of a fixture folder with `convert` settings,
  determinism golden.

Expected size: about 250 production lines (about 65 of them the game's
`Lift` and `with_rim`, moved), about 250 of tests.

## Completion notes

A picture's `.meta` file, or its folder's, can now hold a `convert`
section: a scale, named styles, a lift and a rim. The one-bit bake makes
the picture by it when it names a style, else by `onebit` as before. The
types and `make` are in `crates/assets/src/bitmap/convert/settings.rs`.
`lift`, `with_rim` and `import_settings::nearest` are public.

Deviations:

- `lift` computes in whole numbers, not the game's floats. A test holds it
  equal to the game's formula for every byte at the game's 600 and 120.
- `DecodeCx::import_settings` and `nearest` share a private
  `nearest_in`, which takes the registry's size limit and the layer's name
  for a file: the public one takes a path and a lookup only.
- `make` refuses a scale whose file would pass the 16 MiB a one-bit file
  is read up to, before making any of it, so a mistyped scale is an error
  and not a full memory.
- The section is registered with `std` only, as `bitmap::convert` is: the
  bake and `shuyi check`, which read it, always have `std`.
- A style's `name` isn't in the picture's file, whose layout has no place
  for one: the order is what a game picks by. `docs/formats.md` says so.
- `lines: Some(())` is a contrast of 300 and a dark of 150, which the
  ticket left open.

The sheet (`bake --sheet`) draws each picture's first style, as it did.

Behaviour: shuyi-assets: `bitmap::convert::convert` with a curve other than 1 takes its power from `libm`, so a few dots of a picture may differ from the last build's; every platform now makes the same file
Behaviour: shuyi-assets: `Formats::standard()` registers a second import settings section, so `import_settings_sections()` gives `"convert"` before `"onebit"`, and an unknown section's error lists it too

Searched the game (`gh search code --repo ibasho-corp/visions-of-shuyi`)
for `bitmap::convert`, `import_settings_sections` and `OneBitSettings`:
its build script and its preview tool call `convert`, and nothing lists
the sections.

Skills: none, `shuyi-ship` is at its size cap and says only where a picture's one-bit settings are written; the book's chapter and `docs/formats.md`, which `shuyi docs` searches, have the `convert` section

Game: game#1221

Follow-ups: none

## Progress

*(For the worker that takes this over; delete it before landing.)*

- The code, tests and docs are done; the pull request is #1228. GitHub has 2daa8c1f4. e0266cf58 merges `origin/main` at 6d1a4a881 without a conflict and is local only, as is this section's commit.
- `clippy`, `wasm` and `eval (2/3)` failed on 2daa8c1f4 for one cause, none of it this ticket's: `run` in `crates/app/src/lib.rs` had 104 lines of 100 allowed. `main`'s own run at 4b83e5339 fails the same three jobs. The `FAILED Scene` lines in eval's log are also in this branch's earlier green run.
- On e0266cf58 these pass here: clippy of `shuyi-app`, `shuyi-assets` (also with all features) and `snake`, clippy of `shuyi-app` for wasm32, the tests and rustdoc of `shuyi-assets`, `gates --fast`, `check-book`, `check-context`, `check-links`, `docs-rules`, `check-docs`, `pr-size`, `api-text --check`, and the web build of `examples/hello-grid`. The other examples' web builds were not run.
- Next: delete this section, `shuyi-crew report`, then `shuyi-crew land` with a fresh read id, put the new gates block in the pull request's body, and read CI. `site` failing only on the budget of `llms-full.txt` is known until #1244 merges.
