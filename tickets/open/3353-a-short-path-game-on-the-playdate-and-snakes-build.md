---
id: "3353"
title: "A game on the short path runs on the Playdate: BasicGame's one-bit look and its pack from the .pdx, and Snake's Playdate build"
type: feature
milestone: "Engine: Playdate"
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["2739"]
nick_input: none
completed:
---

# 3353 — A short-path game on the Playdate, and Snake's build

> **After 0.2.0 and 0.3.0** (Nick, 2026-12-30, `docs/decisions.md`, D-2026-12-30.4): the Playdate ships later than the releases lined up so far. No game asks for this ticket; if one does, the request is questioned first (D-2026-12-30.5).

## Context

The end goal (Nick, 2026-10-19, `docs/decisions.md`): an agent makes a
snake game "with a web build, a Playdate build and the other targets".
2739 wrote `examples/snake` on the short path (`BasicGame`, ADR-0036);
its 50 × 15 console fits the Playdate's screen, its keymap has the
Playdate's buttons, its `palette@onebit.ron` passes `check --target
playdate`, and `shuyi.ron` lists `playdate`. It doesn't build for the
Playdate: the short path can't run there.

What a game adds for the Playdate (`docs/targets/playdate.md`, *What a
game adds*, 3010): a library without `std` that reads a baked pack from
`shuyi_playdate::pack()`, `shuyi_playdate::main!(start)`, and a look with
`Look::with_one_bit`. Hello, Grid does it all by hand (`src/playdate.rs`,
and `OneBit`, `one_bit_bake`, `one_bit_files`, `one_bit_ctx_of` and
`look` in its `src/lib.rs`).

What the short path has already: `shuyi_ui::basic` and
`shuyi_platform::basic` build without `std` (the `no-std` gate builds
both crates for `thumbv7em`), `BasicGame::new` takes any `Layer`,
`Pack::into_layer` makes one, and `BasicData::formats` reads the kinds
`BasicData::bake` bakes. What it lacks:

- `BasicGame::start`'s look is `Look::new(&data.font, &data.images)`
  (`look` in `crates/platform/src/basic.rs`), with no one-bit part, so
  the Playdate's backend shows "This game has no one-bit look"
  (`crates/playdate/src/display.rs`);
- `BasicData` (`crates/ui/src/basic.rs`) holds no pattern map and no
  font's one-bit rows (`font/atlas_1bit.bin`);
- `BasicGame::start` loads all at once (`Start::new`), not in steps;
- `BasicTools::bake` (`crates/cli/src/basic.rs`) ignores its target, and
  `BasicData::bake` leaves each picture as its own PNG bytes. Only Hello,
  Grid's `one_bit_bake` (`bake().under_as("", OneBitFile)`) makes them
  one-bit, which is what the device draws. Snake's only picture is its
  font's, so its export would pass while a short-path game with sprites
  (Trails has `tile.png`) shipped pictures the Playdate can't draw;
- `BasicTools` offers the pattern check (`one_bit`), but neither
  `frame_one_bit` nor `session_on`, so `frame-png --target playdate` is
  refused, and `bench` on `playdate` would count frames that skip the
  conversion the device does. No game on `BasicTools` has a bench
  scenario today.

**From 3390 (done):** `BasicGame::start` uses `Start::in_steps`, with a
wait for the streamed pack (`Arrivals::whole`) and then the whole load as
one step (`once_arrived`, `crates/platform/src/basic.rs`): split that step
into a file a step and keep the wait before it.

Amended 2026-12-22 (audit): the scope starts from what already builds
without `std`, bakes pictures one-bit, shares one one-bit look with Hello,
Grid, and gives `BasicTools` its one-bit frame and session.

## Nick input

**Sign-off:** run `cargo shuyi export playdate --run` in `examples/snake`
with the Playdate SDK installed, and say whether the snake plays in the
Simulator.

## Scope

**In:**
- **One type for a one-bit look**, in `shuyi_ui::frame::onebit`: the
  pattern map, the font's one-bit rows and the pictures' bundle, built
  from a bundle, its formats and the palette. Hello, Grid uses it, and its
  own `OneBit` and the code that fills it in `one_bit_ctx_of` go.
- **`BasicData`'s one-bit look**: when its bundle has
  `palette@onebit.ron` and `font/atlas_1bit.bin`, it holds that type, and
  `BasicGame`'s look adds `Look::with_one_bit` from it. A game without
  them is as today.
- **The one-bit bake**: `BasicData::one_bit_bake` and
  `BasicGame::one_bit_bake`, the usual bake with every picture under
  `OneBitFile`. `BasicTools::bake` uses it for a target whose display is
  one-bit, and the formats it registers (`Bake::register`) are registered
  when the pack is read too, as `Hello::one_bit_files` does.
- **The load in steps**: `BasicData` reads a file a step, and
  `BasicData::load` is all the steps, so the two can't differ.
  `BasicGame::start` loads through `Start::in_steps` (ADR-0097). The pack
  from `shuyi_playdate::pack()` is kept for as long as the game runs.
- **`BasicTools::frame_one_bit` and `BasicTools::session_on`**, for a game
  made `with_one_bit`: the frame as the target's display shows it, its
  sprites from the one-bit bake's pictures; and the session with the
  present hook Hello, Grid's `session_on` uses. Without the one-bit files
  both stay unsupported, as now.
- **Either order with 3394:** if 3394 is done, `BasicTools::session_on`
  sets `shuyi_platform::headless::one_bit_hook` with the game's one-bit
  look, not a hook of its own that runs `to_one_bit`; if not, nothing to do
  (3394 moves it onto `one_bit_hook`).
- **What a short-path game adds** in `docs/targets/playdate.md`: a
  `playdate` feature, its `src/playdate.rs` of a few lines, and its
  one-bit files.
- **Snake's Playdate build**: its `playdate` feature and `src/playdate.rs`,
  `font/atlas_1bit.bin` (made by `cargo shuyi font-atlas`), `shuyi export
  playdate` building it; CI's `no-std` gate builds its library for
  `thumbv7em-none-eabihf` as Hello, Grid's is
  (`crates/xtask/src/gates.rs`, the `no-std` gate's steps, and ci.yml's
  job); its README's *Targets* says it runs there. The eval's
  `unmeasured` Playdate entry for snake (`evals/tasks/snake.ron`) points
  here: drop it if an export of it can be checked, else keep it.
- A `frame-png --target playdate` snapshot of snake's title.

**Out (do not do):**
- The template's own Playdate part (2504).
- Sound on the Playdate for a short-path game, beyond what
  `GameTools::audio` already gives: a ticket if the export warns.
- Hello, Grid's sprites in `frame-png --target playdate` (3073 does it).
- What `bench` reports for a game that offers no conversion.

**Estimated size:** about 1,400 lines (code 750, tests 400, docs 250).

**Split:** past 1,000 lines, split off snake's build (its feature, its
`src/playdate.rs`, the gate and the README) into a new ticket.

## Implementation steps

1. Read `docs/targets/playdate.md`, ADR-0062, ADR-0097, Hello, Grid's
   `src/playdate.rs`, `src/loading.rs` and `Hello::one_bit_ctx_of`, and
   `BasicGame` and `BasicData`.
2. The shared one-bit look, used by Hello, Grid first (its tests and
   snapshots don't change), then by `BasicData` and `BasicGame`'s look;
   tests with a bundle that has the files and one that doesn't.
3. The one-bit bake in `BasicData`, `BasicGame` and `BasicTools::bake`;
   a test over a fixture with one coloured sprite.
4. The load in steps, and a test that builds a `BasicGame` from a baked
   pack's layer.
5. `BasicTools::frame_one_bit` and `BasicTools::session_on`.
6. Snake's build, the gate, the docs.
7. Run `shuyi export playdate` (and `--run` where the SDK is), and the
   gates.

## Acceptance criteria

- [ ] A game on the short path with the one-bit files paints its frames
      on a one-bit display (`frame-png --target playdate` and the
      Playdate backend's display test).
- [ ] A short-path fixture with one coloured sprite: its pack baked for
      `playdate` holds a one-bit picture at the sprite's path, and the
      Playdate backend's display test draws it. Its pack for `desktop`
      holds the PNG as before.
- [ ] Hello, Grid has no one-bit look type of its own, and its one-bit
      snapshots are unchanged.
- [ ] `BasicTools::session_on("playdate", …)` on Snake converts each frame
      it presents (a test), and a game without the one-bit files answers
      unsupported.
- [ ] `cargo build -p snake --lib --no-default-features --features
      playdate --target thumbv7em-none-eabihf` passes in the `no-std`
      gate.
- [ ] `shuyi export playdate` builds snake's `.pdx`; the PR says whether
      it plays in the Simulator.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `BasicData`'s one-bit part read or absent; the look with it; the
  one-bit bake of a sprite; the converted session.
- Integration: snake's one-bit title as a snapshot; its data from a
  baked pack equals its data from `files/`.

## Completion notes

*(Filled in by the session that completes the ticket.)*
