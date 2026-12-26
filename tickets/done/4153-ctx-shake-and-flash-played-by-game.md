---
id: "4153"
title: "Ctx::shake and Ctx::flash, played by Game under the player's motion, shake and flashing settings"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.5 / gpt-6.1-terra
effort: high
status: done
blocked_by: ["2340"]
nick_input: none
completed: 2026-12-21
---

# 4153 — Ctx::shake and Ctx::flash, played by Game under the player's motion, shake and flashing settings

## Context

2340 stopped at its size valve (over 600 counted lines before its step
5) and left this part. What it shipped:

- the player's settings `Settings::motion` (`Motion::Full` or
  `Reduced`), `Settings::shake_strength` (0 to `MAX_SHAKE_STRENGTH`,
  100) and `Settings::flashing`, their option rows and saved forms, and
  `Ctx::shows_idle_motion`;
- `shuyi_ui::frame::shake` (`Shake`, `FrameShake`, `DEFAULT_SHAKE_PX`,
  `SHAKE_DECAY_PER_S`, `MAX_TRAUMA`) and `shuyi_ui::frame::flash`
  (`Flash`, `GENTLE_FLASH`, `FLASHES_PER_S`);
- the frame's shake, `GlyphBuffer::set_shake` and `shake()`, its
  snapshot line `--- shake: dx,dy ---`, drawn by every painter
  (`shuyi-app`, the raster that `frame-png` paints with, the one-bit
  renderer and its reference); the one-bit renderer already flips the
  pixels under a veil whose shade flips (2339).

Nothing asks for a shake or a flash yet: a screen has no call, and
`Game` plays neither. This ticket adds the calls and plays them, with
the photosensitivity rules, as 2340's Scope described
([ADR-0230](../../docs/adr/0230-screen-transition-looks.md) §3 names the
shake as a whole-frame field like the veil).

Graphics are a skin (ADR-0002 §4, `AGENTS.md` rule 9): shake and flash
change what is painted, never what happened. A screen asks for them as
it asks for a sound.

## Nick input

None.

## Scope

**In:**
- **Asking:** `Ctx::shake(&mut self, Shake)` and `Ctx::flash(&mut self,
  Flash)` (`crates/ui/src/ctx.rs`), beside `Ctx::transition_look`, kept
  until `Game` takes them (`take_shakes`, `take_flash`, crate-private).
- **Playing, in `Game::redraw`** (`crates/ui/src/game.rs`): `Game` keeps
  a `FrameShake` and the flash showing with its start in ms. Each redraw
  it advances the shake to `ctx.clock_ms()`, adds the shakes asked for,
  and after the stack is drawn and `compose_look` has run it sets the
  buffer's shake to `FrameShake::offset()` and, while a flash shows, the
  veil to its colour at `Flash::alpha(now − start)`, in place of any
  veil `compose` set. A newer flash replaces the one showing.
- **The rules:**
  - idle motion off (`IdleMotion::Off`, every Harness): shakes and
    flashes asked for are dropped, as looks are;
  - `Motion::Reduced`: no shake. A `TransitionLook::Wipe` or `Dissolve`
    asked for plays as a `Fade` of the same length, through its
    `through` colour or else the colour the frame is cleared to
    (`GameData::blank_cell`'s background). `Fade` and `Cut` play as
    asked;
  - `shake_strength` scales every shake's trauma
    (`trauma × shake_strength / 100`), 0 asking for none;
  - at most `FLASHES_PER_S` (3) flashes start in any one second: a flash
    asked for sooner is dropped (WCAG 2.3.1);
  - with `flashing` off, a flash's strength is at most `GENTLE_FLASH`.
- **Picture snapshots** (`insta::assert_binary_snapshot!`, as
  `examples/hello-grid/tests/it/snapshot.rs` does): the toy's frame
  shaken and flashing, through `Ctx::shake` and `Ctx::flash` with idle
  motion on, and a one-bit invert flash (a flash in a role whose pattern
  map says `invert: true`; `onebit::test_map`'s `Swatch::Invert`).
- **From 2340:** the either-order clauses it held move here:
  - **2749 (parked):** if done, its `BattleStage` asks for a
    `Ctx::shake` and a `Ctx::flash` on a hit cue, with a Harness test
    (idle motion on) that reads the `shake` and `veil` lines; if not,
    nothing to do (2749 does it).
  - **2738 (parked):** if done, a lost life in `examples/bricks` (its
    `LifeLost` event) asks for a short `Ctx::shake`; if not, nothing to
    do (2738 does it).
  - **2743 (parked):** if done, its `Bump` on a refused step asks for a
    short `Ctx::shake`; if not, nothing to do (2743 does it).
- **Public types (ADR-0039):** no new type; the two calls take 2340's
  `Shake` and `Flash`.
- **What changes for the game:** additive. Two new calls on `Ctx`.

**Out (do not do):**
- everything 2340's Out left out: a world camera's shake (1120), a
  sprite's own hit flash, GPU screen passes (2326), the system's
  reduced-motion preference (2377), rumble (2408), captions (2366),
  analysing a game's own frames for flashes, moving the game's own
  shake and flash onto these;
- changing what 2340 shipped (the settings, the rows, the painters),
  but for a bug found here.

**Estimated size:** about 700 lines (code 300, tests 350, docs 50).

## Implementation steps

1. Read 2340 (in `tickets/done/`) and what it shipped: `settings.rs`,
   `frame/shake.rs`, `frame/flash.rs`, `glyph_buffer/veil.rs`; and
   `game.rs`'s `start_look` and `compose_look`, ADR-0230.
2. Add `Ctx::shake` and `Ctx::flash` and their takes, with doc
   examples.
3. In `Game`: the `FrameShake`, the flash showing and the starts of the
   last flashes; the idle-motion rule; `shake_strength`; the two
   photosensitivity rules; `Motion::Reduced` for shakes and for looks
   (in `start_look`).
4. Tests, then the picture snapshots; the docs (the `document` skill:
   the book's chapter on the frame, the `shuyi-animate` skill or the one
   the docs map names).

## Acceptance criteria

- [x] With idle motion off, every existing test passes and no snapshot
      changes; a shake or flash asked for leaves no offset and no veil.
- [x] A fourth flash within one second is dropped, and with `flashing`
      off no veil alpha passes 64 (property test over random asks and
      times).
- [x] Under `Motion::Reduced` nothing shakes, and a `Wipe` or `Dissolve`
      draws the same frames as a `Fade` of the same length.
- [x] `shake_strength` at 0 gives no offset; at 50 it halves the trauma.
- [x] A Harness test with idle motion on asks for a shake and a flash
      and reads the `shake` and `veil` lines of the snapshot.
- [x] Picture snapshots of the toy's frame shaken and flashing, and of a
      one-bit invert flash, are reviewed and committed.
- [x] `shuyi-ui` still builds for `thumbv7em-none-eabihf`.
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the three-per-second rule at its edges; the gentle cap; the
  Reduced mapping of each look; the idle-motion drop; `shake_strength`
  at 0, 50 and 100.
- Property: the flash rules over random asks and times.
- Snapshot / integration: the Harness test reading the `shake` and
  `veil` lines; the picture snapshots.

## Completion notes

What this PR adds:

- `Ctx::shake(Shake)` and `Ctx::flash(Flash)`, with doc examples, kept
  until `Game` takes them (`take_shakes`, `take_flash`, crate-private).
  The shakes asked add up; of the flashes asked before a frame, the last
  plays. `IdleMotion::Off`'s doc says they are dropped too.
- `crates/ui/src/game/effects.rs`: `Game`'s `FrameShake`, the flash
  showing with its start, and the starts of the last three flashes.
  Each `redraw` advances the shake to `ctx.clock_ms()`, plays the asks
  under the rules, and after `compose_look` sets the buffer's shake and,
  while a flash shows, its veil in place of a fade's. The rules: idle
  motion off drops every ask and stops what played; `Motion::Reduced`
  shakes nothing (and stops a shake playing); each shake's trauma is
  scaled by `shake_strength / 100`, 0 asking for none; a flash starts
  only if fewer than `FLASHES_PER_S` started in the 1000 ms before it (a
  flash dropped, or one showing nothing, is no start; a clock gone back
  starts none); with `flashing` off a flash is at most `GENTLE_FLASH`.
- `start_look` under `Motion::Reduced`: a `Wipe` or `Dissolve` plays as
  a `Fade` of the same length, through its `through` colour or the
  blank cell's background; `Fade` and `Cut` as asked.
- The toy's dot stage asks for a full shake (6 px) and a white flash of
  120 ms at 160 as it stops, beside its sound, and the toy's `frame-png`
  takes `--dot` to start there.
- Tests: the rules' unit tests and a property test (no fourth flash in
  a second, no veil past 64 with flashing off, over random asks and
  times); `Game` tests of the Reduced looks (frame for frame against a
  fade), a flash over a fade and the idle-motion drop; a Harness test
  reading the `shake` and `veil` lines; a sheet of the toy's dot stop as
  `frame-png` paints it (`it__toy__dot_stop_shaken_and_flashing`) and a
  one-bit invert flash (`onebit_invert_flash`), both reviewed.

Deviations:

- The toy's `frame-png --every --count` (`ToyTools::frames`) and its
  one-bit `frame_one_bit` didn't turn idle motion on, though
  `GameTools::frames` says it plays "as `frame`", which does: a sheet
  showed no look, shake or flash. Fixed through one helper,
  `as_on_a_platform`, for all three; the toy is the only override of
  `frames`. The sheet test checks its first frame is `frame`'s. No
  golden changed.
- The one-bit picture is a `shuyi-ui` unit test (where `test_map` and
  `Swatch::Invert` live, `cfg(test)`), written as a PNG through a new
  dev-dependency, `png` 0.18 (already in the lock, MIT OR Apache-2.0;
  dev-dependencies are free in `tools/layers.ron`).
- The toy's palette is every engine colour at `[200, i, i]`, so its
  `@` is one shade off its paper and vanishes under any veil: the toy's
  flash is white, and the sheet shows the flash fading while the test
  measures the `@`'s box moved by the shake 150 ms in.
- `Shake` and `Flash` joined `shuyi::prelude`, beside `TransitionLook`
  and `Edge`: the book and the skill may name only prelude paths
  (`cargo xtask check-imports`), and a screen asks for them as it asks
  for a look. The Scope said "no new type"; none is new, two are
  re-exported.
- The docs went beside `Ctx::transition_look` in the book's screens
  chapter (*Shaking and flashing the frame*), not the frame chapter,
  which doesn't teach the looks. Every chapter was at its word cap, so
  `tools/book-budget.ron` raises the screens chapter's to 4,400, with
  why on its row; 4133 (#1108, merged first) had raised it from 4,200 to
  4,300 for its pop-up menu paragraph.
- 2749, 2738 and 2743 are parked and open: no either-order clause
  applied here; their clauses now say what holds.

Searched the game (`gh search code --repo ibasho-corp/visions-of-shuyi
'transition_look'`, `'TransitionLook'`, `'shake'`): it asks for no look
yet (its game#0813 plans wipes and dissolves) and shakes its battle
targets itself, which stays its own (Out).

Game: game#0813 (its screen transitions can ask for these with the looks; its battle's own shake stays its own).

No break: two new methods on `Ctx`, two names more in `shuyi::prelude`
(a game's own `Shake` or `Flash` beside a glob import of the prelude
still wins, as a glob yields to a named item); the toy's new constants
are behind its feature.

Behaviour: shuyi-ui: under the player's `Motion::Reduced` a `TransitionLook::Wipe` or `Dissolve` asked for plays as a `Fade` of the same length, through its `through` colour or else the colour the frame is cleared to.

Book: `site/content/learn/book/games-and-screens.md` (*Shaking and flashing the frame*) and `saves-and-settings.md` name the two calls and the rules.
Skills: `shuyi-animate` has a *Shake and flash* bullet.

Coordinated: 3612's course conductor (runs 3612, 4050, 4052): no file overlap; 4050 (#1103) shares only `Cargo.lock` (its `shuyi-alloc-count` dev-dependency of core, this PR's `png` of ui), which the PR merged second regenerates when it merges main.
Coordinated: 4133 (#1108; both add a `mod` line to `crates/ui/tests/it/main.rs` and a passage to `site/content/learn/book/games-and-screens.md`): either may land first. The PR merged second keeps both `mod` lines in alphabetical order and both passages; if #1108 lands first, this PR merges main and sets the page's `tools/book-budget.ron` row to cover both texts, with its reason.

Follow-ups: none
