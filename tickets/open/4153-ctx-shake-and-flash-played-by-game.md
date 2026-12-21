---
id: "4153"
title: "Ctx::shake and Ctx::flash, played by Game under the player's motion, shake and flashing settings"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.5 / gpt-6.1-terra
effort: high
status: in-progress
blocked_by: ["2340"]
nick_input: none
completed:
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

- [ ] With idle motion off, every existing test passes and no snapshot
      changes; a shake or flash asked for leaves no offset and no veil.
- [ ] A fourth flash within one second is dropped, and with `flashing`
      off no veil alpha passes 64 (property test over random asks and
      times).
- [ ] Under `Motion::Reduced` nothing shakes, and a `Wipe` or `Dissolve`
      draws the same frames as a `Fade` of the same length.
- [ ] `shake_strength` at 0 gives no offset; at 50 it halves the trauma.
- [ ] A Harness test with idle motion on asks for a shake and a flash
      and reads the `shake` and `veil` lines of the snapshot.
- [ ] Picture snapshots of the toy's frame shaken and flashing, and of a
      one-bit invert flash, are reviewed and committed.
- [ ] `shuyi-ui` still builds for `thumbv7em-none-eabihf`.
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the three-per-second rule at its edges; the gentle cap; the
  Reduced mapping of each look; the idle-motion drop; `shake_strength`
  at 0, 50 and 100.
- Property: the flash rules over random asks and times.
- Snapshot / integration: the Harness test reading the `shake` and
  `veil` lines; the picture snapshots.

## Progress

- Steps 2–3: `Ctx::shake`, `Ctx::flash` and their takes; `game/effects.rs`
  plays them under the rules, `start_look` maps looks under
  `Motion::Reduced`; unit and property tests pass. Next: the Game-level
  Reduced test, the toy's dot asking on a stop, the Harness test, the
  pictures, the docs.

## Completion notes

*(Filled in by the session that completes the ticket.)*
