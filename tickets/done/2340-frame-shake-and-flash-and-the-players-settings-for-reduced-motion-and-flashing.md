---
id: "2340"
title: "The player's settings for reduced motion, shake strength and flashing, and the frame's shake drawn by every painter"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.5 / gpt-6.1-terra
effort: high
status: done
blocked_by: ["2339", "4105"]
nick_input: none
completed: 2026-12-20
---

# 2340 — The player's settings for reduced motion, shake strength and flashing, and the frame's shake drawn by every painter

## Context

Found by the 2026-10-20 comparison with Bevy 0.20, Godot 4.7, Unity 6
and Unreal 5.8. Unity's Cinemachine Impulse shakes cameras when
something happens in the game
(<https://docs.unity3d.com/Packages/com.unity.cinemachine@3.1/manual/CinemachineImpulse.html>),
and Unreal has camera shakes. Godot and Bevy leave shake and flash to
the game's code. None of the four gives the player a setting for less
motion or no flashing. The web has `prefers-reduced-motion`, and WCAG
2.3.1 asks that nothing flash more than three times in any one second
(<https://www.w3.org/WAI/WCAG22/Understanding/three-flashes-or-below-threshold.html>).
Outside the benchmarks, Phaser's and HaxeFlixel's cameras have shake
and flash built in.

What Shuyi has today (checked 2026-10-21):

- No frame offset. `GlyphBuffer` (`crates/ui/src/frame/glyph_buffer.rs`)
  places cells on a grid and items on console pixels, and every painter
  draws it at its place.
- No flash of the whole frame. An `Overlay` has no opacity. 2339 adds
  the frame's veil: one colour over the whole frame at an alpha, drawn
  last by every painter, the one-bit renderer in a Bayer order.
- `Settings` (`crates/ui/src/settings.rs`): text speed, fullscreen, the
  theme, two volumes and the layout. Nothing about motion or flashing.
  Each game saves them in its own form (`GameSettings::to_ron`).
- `IdleMotion` (`crates/ui/src/ctx.rs:163-171`) is a switch the platform
  turns on (`Setup::ctx`, `crates/platform/src/app.rs:141`) and tests
  leave off. It isn't the player's. Game ADR-0059 expected "a later
  reduce motion option" to set it, but the platform writes that field
  and tests rely on it being off.
- Planned and parked: 2326's GPU screen passes, which drop a pass
  marked `flashing` when this ticket's `Settings::flashing` is off,
  wait for the wgpu renderer (3325); 1120's camera shake needs 1119;
  2722 asks for a visual novel's shake and flash through `Ctx::shake`
  and `Ctx::flash`; 1120's camera shake is scaled by the player's
  `shake_strength` (1120's either-order clause with 2340 says who ties
  them), and 2362 leaves that shake to 1120; 2359 holds a map's clock
  while idle motion is off.

Why it matters:

- **The game first.** The game shakes and flashes in its own code today,
  so parity needs nothing from here, and no game ticket asks. What it
  gains is a reduced-motion and a flashing setting its players can set,
  and one place to honour them. Moving its own code onto these is the
  game's choice after a pin bump.
- **Other 2D games.** A shake on a hit and a flash on a critical are one
  call each, on glyph, sprite and one-bit frames alike. Players who need
  less motion or no flashing get one setting for every game on the
  engine. The photosensitivity setting shouldn't wait for wgpu (2326).
- **The end goal** (2026-10-19, `docs/decisions.md`): one call, and
  `frame-png` shows it, on the Playdate too.

Graphics are a skin ([ADR-0002](../../docs/adr/0002-inherited-rules-layers-determinism-skins-actions-tests-licenses.md)
§4, `AGENTS.md` rule 9). Shake and flash change what is painted, never
what happened. A screen asks for them as it asks for a sound.

## Nick input

None.

## Open questions

- Q1 [fact] Does the grid template's saved form (`templates/grid/crates/game/src/settings.rs`) still exist? | default: no, templates are data since 2501 | settled by doc: 2501 (`templates/shuyi-default` holds no settings form; the blank game uses `()`)
- Q2 [fact] Does `frame-png` still paint with its own `Painter::render`? | default: no, it calls the raster's | settled by doc: crates/cli/src/frame_png.rs:796 (2332 moved it into `shuyi_ui::frame::raster`)
- Q3 [fact] Does the one-bit renderer already flip pixels under a veil whose shade flips? | default: yes | settled by doc: crates/ui/src/frame/onebit.rs:642 and onebit/reference.rs:69 (2339 drew it with `Pen::Flip`)
- Q4 [fact] Are 2314, 2351 and 2110 done? | default: no, so the `if not` branches hold | settled by doc: 2314, 2351 and 2110 are in `tickets/open/`
- Q5 [technical] Where do the playing shake and flash live? | default: in `Game`, beside the look playing, with `FrameShake` and the flash's start | settled by agent: Scope, *Asking*
- Q6 [fact] Does ADR-0230 already name the shake as a whole-frame field? | default: yes | settled by doc: ADR-0230 §3

## Scope

**Split at the size valve** (Implementation steps): steps 2–4 shipped
here; step 5 (*Asking*, *The rules in `Game`*, the photosensitivity
rules, playing a flash on the veil), the picture snapshots and the
clauses with 2749, 2738 and 2743's bump moved to 4153.

**In:**
- **The player's settings** (`crates/ui/src/settings.rs`), each put
  back by `Settings::restored`:
  - `motion: Motion`, `Full` (the default) or `Reduced`, with `ALL`,
    `key()` (`options.value.full`, `options.value.reduced`) and serde,
    as `TextSpeed` has;
  - `shake_strength: u8`, 0 (none) to 100 (the default): how strongly
    the frame shakes;
  - `flashing: bool`, on by default.
- **`Ctx::shows_idle_motion() -> bool`** (`crates/ui/src/ctx.rs`): idle
  motion on and `motion` `Full`. The docs of `IdleMotion` and of the
  `idle_motion` field say a screen's idle decoration reads this, and why
  the setting can't write the field (the platform sets it, and tests
  rely on it being off).
- **Option rows** (`crates/ui/src/screens/options.rs`):
  - `OptionRow::motion()`, a `RowValue::Choice` over `Motion::ALL`, as
    `OptionRow::text_speed` is. **Either order with 2314:** if done,
    built with `OptionRow::choice`, and `Motion` implements
    `ChoiceSetting`; if not, built by hand, and 2314 moves it;
  - `OptionRow::shake_strength()`, a `RowValue::Volume` slider, 0 to
    100;
  - `OptionRow::flashing()`, a `RowValue::Toggle`.
  - The toy's options screen (`toy::option_rows`, `crates/ui/src/toy.rs`)
    shows the three after `sound_volume`, and `ROWS` in
    `crates/ui/src/screens/options/tests.rs` gains them.
  - Their text (`options.row.motion`, `options.row.shake_strength`,
    `options.row.flashing`, `options.value.full`,
    `options.value.reduced`) goes in `crates/ui/src/toy/en.ron`.
    **Either order with 2351:** if the engine has built-in English, the
    English goes there.
- **Saved forms:** every `GameSettings` in the repository saves the
  three fields, and an old saved form without them reads the defaults
  (`#[serde(default)]`, as today):
  - the toy's (`crates/ui/src/toy.rs`);
  - the engine's `impl GameSettings for ()` (`crates/ui/src/settings.rs`,
    from 2511, which the blank template uses);
  - `examples/hello-grid/src/settings.rs`.

  (The grid template's form is gone since 2501, Q1.)
- **`shuyi_ui::frame::shake`** (`crates/ui/src/frame/shake.rs`,
  `no_std`, integers only):
  - `Shake { trauma: u16, max_px: u8 }`, what a screen asks for:
    `Shake::new(trauma)` (thousandths, 0 to 1000) with `max_px` at
    `DEFAULT_SHAKE_PX` (4, *tunable*), and `with_max_px(px)`.
  - `FrameShake`, the shake playing: its trauma, the largest `max_px`
    asked for since the trauma was last 0, and the time in ms (`u64`).
    - `add(shake)` adds the trauma, capped at 1000;
    - `advance(now_ms: u64)` lowers it by `SHAKE_DECAY_PER_S` (1000,
      *tunable*: a full shake lasts one second) for each second since
      the last call, in whole ms, never below 0;
    - `offset() -> (i32, i32)`: an amplitude of
      `max_px × trauma² / 1 000 000` whole console pixels. On axis `a`
      (0 for x, 1 for y) the offset is that amplitude times `n`,
      divided by 1000 and rounded toward zero, where `n` is
      `splitmix64(SHAKE_SEED ^ (a << 32) ^ (now_ms / 33)) % 2001`, less
      1000. So the direction changes about 30 times a second.
      `splitmix64` is `audio::splitmix64` (`crates/ui/src/audio.rs`),
      a re-export of `shuyi_core::rng::mix64` since 2114.
  - The same asks at the same times give the same offsets, in a replay,
    a test or `frame-png`.
- **`shuyi_ui::frame::flash`** (`crates/ui/src/frame/flash.rs`,
  `no_std`, integers only): `Flash { color: Rgb, strength: u8, ms: u16 }`,
  with `Flash::new(color, ms)` at strength 255 and
  `with_strength(strength)`. `Flash::alpha(self, elapsed_ms: u64) -> u8`
  is `strength × (ms − elapsed) / ms`, and 0 from `ms` on. A flash of
  0 ms shows nothing.
- **The frame:** `GlyphBuffer::set_shake(dx, dy)` and
  `shake() -> (i32, i32)`, in whole console pixels. Filling the whole
  buffer with a solid cell sets it back to `(0, 0)`, as it removes the
  backdrop and 2339's veil. A snapshot line `--- shake: dx,dy ---`
  (`crates/ui/src/frame/snapshot.rs`), after 2339's veil and transition
  lines, only when the shake isn't `(0, 0)`; the module doc lists it.
- **Every painter draws the frame moved by the shake:**
  - `shuyi-app` (`Renderer::draw`, `crates/app/src/render.rs:117`): the
    console's clear rectangle stays where it is; the layers and the
    backdrop's window move by the offset times the scale. What moves
    past the console's place is drawn over the black around it;
  - `frame-png`, which paints through the raster
    (`shuyi_ui::frame::raster::Painter::render`, 2332, Q2): the picture
    keeps its size. The layers and the backdrop's window
    move, what moves past an edge is cut off, and the edge left bare
    stays the clear colour;
  - the one-bit renderer (`onebit.rs` and `onebit/reference.rs`, kept
    equal): drawn at a `Place` moved from `Place::ORIGIN` by whole
    pixels, the edge left bare in the white ground. `render_changed`
    redraws the whole screen when the shake changed;
- **Flash, on 2339's veil:** while a flash shows, `Game` sets the veil
  to its colour at `Flash::alpha`, in place of any veil 2339's `compose`
  set. A newer flash replaces the one showing.
  - The one-bit renderer, and its reference, draw a veil whose colour's
    shade flips (2339 already does, Q3: this ticket tests it) (`shades.shape(color).flips`, as a rectangle's) by
    flipping the pixels it covers where `shows(alpha, x, y)`. So a flash
    in that colour shows whatever is under it, as a flipping rectangle
    does today.
  - **From 2389 (done):** the flash colour is a role whose pattern map
    says `invert: true` (2388), and the one-bit flash tests draw in
    `onebit::test_map`'s swatches (`Swatch::Invert` flips).
- **Photosensitivity, whatever the game asks** (in `Game`):
  - at most three flashes start in any one second; a flash asked for
    sooner is dropped (WCAG 2.3.1);
  - with the player's `flashing` off, a flash's strength is at most
    `GENTLE_FLASH` (64, *tunable*: a quarter).
- **Asking:** `Ctx::shake(&mut self, Shake)` and `Ctx::flash(&mut self,
  Flash)`, beside 2339's `Ctx::transition_look`. `Game` takes them each
  frame and plays them on `ctx.clock_s` in whole ms. After the stack is
  drawn (and 2339's `compose`), it sets the buffer's shake and, while a
  flash shows, its veil.
- **The rules in `Game`:**
  - idle motion off (every Harness): shakes and flashes asked for are
    dropped, as 2339 drops looks;
  - `Motion::Reduced`: no shake. 4105's `Wipe` and `Dissolve` play as a
    `Fade` of the same length, through their `through` colour or else
    the colour the frame is cleared to (`GameData::blank_cell`'s
    background). `Fade` and `Cut` play as asked;
  - `shake_strength` scales every shake's trauma
    (`trauma × shake_strength / 100`).
- **From 2359 (done):** move the places it changed (the toy field's
  `Field::update` and the doc of `MapScene::clock_ms`) from
  `ctx.idle_motion` onto `Ctx::shows_idle_motion()`, and add to its
  Harness test in `crates/ui/tests/it/grid.rs`
  (`the_fields_clock_holds_while_idle_motion_is_off`) that the clock
  stays 0 with idle motion on and the motion setting `Reduced`.
- **Either order with 2749 (parked):** if 2749 is done, its
  `BattleStage` asks for a `Ctx::shake` and a `Ctx::flash` on a hit
  cue, with a Harness test (idle motion on) that reads the `shake` and
  `veil` lines; if not, nothing to do (2749 does it, its clause says
  so).
- **Either order with 2753 (parked):** if 2753 is done, its camera's
  steps and turns are instant (as at `motion_ms` 0) while `motion` is
  `Reduced`, with a test that steps the clock; if not, nothing to do
  (2753 does it, its clause says so).
- **Either order with 2110:** if done, each saved form here that has a
  `VERSION` (the engine's `()` settings, the grid template's) raises it,
  keeps its old fixtures, adds `v<N+1>_*.ron` written by this build,
  and reads the old version through `Migrate::upgrade` with the new
  fields at their defaults, as its guard asks. If not, 2110's version 1
  holds these fields.
- **Either order with 2404 (parked):** both add settings to `Settings`
  and the saved forms. Whichever lands second follows the first's shape.
- **Either order with 2366 (parked):** it adds `Settings::sound_captions`
  and saves it in the toy's and hello-grid's forms. Whichever lands
  second follows the first's shape.
- **Either order with 2408 (parked):** it adds `Settings::vibration`
  and its row, and saves it in the same forms. Whichever lands second
  follows the first's shape.
- **Either order with 2738 (parked):** if 2738 is done, a lost life in
  `examples/bricks` (its `LifeLost` event) asks for a short
  `Ctx::shake`; if not, nothing to do (2738 does it).
- **Either order with 2743 (parked):** if 2743 is done, its
  `CrawlMotion` plays a step or turn at once (as at `motion_ms` 0)
  while the player's `motion` is `Reduced`, and its `Bump` on a
  refused step asks for a short `Ctx::shake`; if not, nothing to do
  (2743 does both).
- **Public types (ADR-0039):** the new public types follow it (`Shake`
  and `Flash` as config with `new` and `with_` methods, `Motion` as a
  setting's choices).
- **What changes for the game:** additive. `Settings` gains three
  public fields; no game can build it as a struct literal (`layout` is
  `pub(crate)`). A game that offers the rows saves the fields in its own
  form, in its PR that moves the pin; one that doesn't keeps the
  defaults. Say so in the PR.

- **Either order with 3277** (Floating text for every game; written 2026-11-28): 3277 builds beside this ticket and its scope says what it takes from here. If 3277 is done, build on what it added where the two touch the same code, and don't make a second copy of it; if not, nothing to do (3277 does its part when it lands).

**Out (do not do):**
- a world-layer camera's shake (1120), and shaking the world but
  not the UI;
- a sprite's own hit flash or shake (`Paint::Solid` today, 2337's
  `Paint::Tinted`, 2104's frame events);
- GPU screen passes (2326, parked). When it is unparked it reads this
  ticket's `Settings::flashing` and adds only its own `screen_effects`;
- reading the system's reduced-motion preference at first start
  (`prefers-reduced-motion` on the web, the desktop's own setting):
  2377, through 3053's platform facts;
- rumble (2408);
- captions (2366);
- checking a game's own painted frames for flashes (an analysis like
  the Harding test): research, if a game asks;
- moving the game's own shake, flashes and idle decoration onto these
  (the game's choice).

## Implementation steps

1. Read 2339's ADR and code, `settings.rs` (with 2511's
   `impl GameSettings for ()`), `options.rs`, `toy.rs`, `ctx.rs`,
   `game.rs`, `onebit.rs` and the two painters; 2110, 2314, 2332, 2351
   and 2359.
2. Add `Motion`, `shake_strength` and `flashing` to `Settings`, the
   saved forms, the three rows, their text, the toy's rows and
   `Ctx::shows_idle_motion`, with tests.
3. Write `shake.rs` and `flash.rs`, with tests.
4. Add the frame's shake, its snapshot line and the moved frame in every
   painter.
5. Add `Ctx::shake` and `Ctx::flash`, and play them in `Game`: the
   veil, the flipping veil on one-bit, the two photosensitivity rules, the
   idle-motion rule, `Motion::Reduced` and `shake_strength`.
6. Check that 2339's ADR names the shake as a whole-frame field like
   the veil, look only, drawn by every painter (2339 writes it so); add
   the line only if it doesn't.
7. Add the picture snapshots, and run the gates.

This ticket is near the size limit. If the diff passes about 600
changed lines (snapshots aside) before step 5, stop after step 4, write
the rest as a new After MVP ticket blocked by this one (the
`write-ticket` skill) with the acceptance criteria it takes, and say so
in the Completion notes.

## Acceptance criteria

- [ ] ~~With idle motion off, every existing test passes but the toy's
      list of option rows (`ROWS`), which gains the three rows on
      purpose. No existing snapshot changes. A shake or flash asked for
      leaves no offset and no veil.~~ (not done: moved to 4153, where a
      shake or flash can be asked for; here the toy's longer row list
      changed the tests that walk it and one snapshot, on purpose)
- [x] `FrameShake::offset` gives the same offsets for the same asks at
      the same times, never more than `max_px` on an axis, and `(0, 0)`
      once the trauma is 0 (property test).
- [x] One full shake's trauma reaches 0 after 1000 ms.
- [ ] ~~A fourth flash within one second is dropped, and with `flashing`
      off no veil alpha passes 64 (property test over random asks and
      times).~~ (not done: moved to 4153)
- [ ] ~~Under `Motion::Reduced` nothing shakes, and a `Wipe` or `Dissolve`
      draws the same frames as a `Fade` of the same length.~~ (not done:
      moved to 4153)
- [ ] ~~`shake_strength` at 0 gives no offset; at 50 it halves the
      trauma.~~ (not done: moved to 4153)
- [x] The toy, the engine's `()` settings and
      hello-grid save the three fields and read them back; a saved form
      without them reads the defaults.
- [x] The one-bit renderer and its reference give equal frames with a
      shake and with an invert veil.
- [ ] ~~Picture snapshots (`insta::assert_binary_snapshot!`, as
      `examples/hello-grid/tests/it/snapshot.rs` does) of the toy's
      frame shaken and flashing, and of a one-bit invert flash, are
      reviewed and committed.~~ (not done: moved to 4153, where the toy
      can ask for them)
- [x] 2339's ADR says the shake is a whole-frame field like the veil.
- [x] `shuyi-ui` still builds for `thumbv7em-none-eabihf`.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `add`, `advance` and `offset` at chosen times; `Flash::alpha`
  over its time; the three-per-second rule at its edges; the gentle cap;
  the Reduced mapping of each look; `Ctx::shows_idle_motion` for the
  four cases; each row stepping and toggling; each saved form, and an
  old one without the fields; `Settings::restored` putting the three
  back.
- Property: the shake and flash properties above.
- Snapshot / integration: a Harness test with idle motion on that asks
  for a shake and a flash and reads the `shake` and `veil` lines; one
  look test that reads pixels of the moved frame (`AGENTS.md` rule 9);
  the picture snapshots.

## Completion notes

Shipped steps 2–4 and stopped at the ticket's own size valve: the diff
was 684 counted lines (`cargo xtask pr-size`) before step 5. Step 5 and
what hangs on it went to 4153 (`Ctx::shake`, `Ctx::flash`, `Game`
playing them, the three-flashes rule, the gentle cap, `Motion::Reduced`
for shakes and looks, `shake_strength` scaling, the Harness test of the
`shake` and `veil` lines, and the picture snapshots).

What this PR adds:

- `Settings::motion` (`Motion::Full` or `Reduced`, with `ALL`, `key()`
  and serde), `Settings::shake_strength` (0 to `MAX_SHAKE_STRENGTH`,
  100) and `Settings::flashing`, put back by `restored`; the options rows
  `OptionRow::motion`, `shake_strength` and `flashing`, shown by the toy
  after its sound volume, with their English in the toy's `en.ron`;
  each saved in the toy's, the engine's `()` and hello-grid's forms, an
  old form reading the defaults and a strength past 100 reading 100.
- `Ctx::shows_idle_motion()`: idle motion on and the motion `Full`. The
  toy's field and `MapScene::clock_ms`'s doc read it (from 2359), and
  the Harness test checks the clock holds with the motion `Reduced`.
- `shuyi_ui::frame::shake` (`Shake`, `FrameShake`, `DEFAULT_SHAKE_PX`,
  `SHAKE_DECAY_PER_S`, `MAX_TRAUMA`) and `shuyi_ui::frame::flash`
  (`Flash`, `GENTLE_FLASH`, `FLASHES_PER_S`), `no_std`, integers only;
  the shake's offsets are frozen by a snapshot.
- `GlyphBuffer::set_shake` and `shake()`, a whole-frame field beside the
  veil (removed by a solid fill of the whole frame), the snapshot line
  `--- shake: dx,dy ---`, and the moved frame in every painter: the
  raster (which `frame-png` paints with), `shuyi-app`'s renderer, and
  the one-bit renderer and its reference (`render_changed` redraws the
  whole screen when the shake changed). Tests read the raster's moved
  pixels and compare the two one-bit renderers with shakes, an invert
  veil and both.

Deviations:

- The ticket was 60 days old. Q1–Q4 fixed it before the code: the grid
  template's saved form is gone (templates are data since 2501), so
  three forms take the fields, not four; `frame-png` paints through the
  raster since 2332, so its move is the raster's; the one-bit renderer
  already flipped the pixels under a veil whose shade flips (2339), so
  this PR only tests it with a shake.
- The toy's option list is three rows longer, so the tests that walk it
  by index or by `Down` presses (`rows_show_their_values`, two pointer
  tests, three in `tests/it/screens.rs`) changed with it, and the
  snapshot `options_with_the_language_row` shows the three rows and a
  scrolled list.
- 2314, 2351 and 2110 aren't done: the motion row is built by hand on
  `RowValue::choice`, its English is in the toy's `en.ron`, and 2110's
  version 1 will hold the fields.
- No either-order clause with a parked ticket applied (2749, 2753,
  2738, 2743, 2404, 2366, 2408 are parked), and 3277 isn't done.

Searched the game (`gh search code --repo ibasho-corp/visions-of-shuyi
'idle_motion'` and `'impl GameSettings'`): the game reads
`ctx.idle_motion` in its own screens and saves its own `ShuyiSettings`
form, so nothing of it changes; it keeps the defaults until its options
screen offers the rows. Game ADR-0059 expected a reduced-motion option
to set `idle_motion`: it is `Ctx::shows_idle_motion` instead, as the
platform owns that switch.

No break: `Settings` gains public fields, and no game can build it as a
struct literal (`layout` is `pub(crate)`).

Behaviour: shuyi-ui: the engine's `()` settings form writes three more fields, `motion`, `shake_strength` and `flashing`, and the toy's options screen shows three more rows after its sound volume.

Book: `site/content/learn/book/saves-and-settings.md` names the three settings, their rows and `Ctx::shows_idle_motion`.
Skills: `shuyi-animate` says idle decoration reads `ctx.shows_idle_motion()`.

Game: game#0093 (its switch to stop the idle motion can be `Settings::motion`, read through `Ctx::shows_idle_motion`).

Coordinated: no answer from the two sessions told (4062's and 4063's), whose files don't touch these.

Follow-ups: 4153
