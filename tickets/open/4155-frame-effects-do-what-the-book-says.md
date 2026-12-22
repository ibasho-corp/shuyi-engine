---
id: "4155"
title: "A shake, a flash and a transition look do what the book says"
type: bug
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4155 — A shake, a flash and a transition look do what the book says

## Context

The audit of 2026-12-21 read the frame effects that 4153 and the
transition looks added. Three of them don't do what their docs and the
book say. All three were checked in the code.

**1. A small shake never moves the frame.** `Shake::offset`
(`crates/ui/src/frame/shake.rs:127-140`) rounds towards zero twice: once
for the amplitude (`max_px * t * t / 1_000_000`), once for the offset
(`amplitude * (n - 1000) / 1000`). An amplitude of 1 pixel then moves
only when the hash gives an end of its range.

- The doc example of `Ctx::shake` (`crates/ui/src/ctx.rs:989-994`,
  `Shake::new(500).with_max_px(2)`) has an amplitude of 0. It never moves.
- The book's example (`site/content/learn/book/games-and-screens.md:136`,
  `Shake::new(600)`, at most 4 pixels) has an amplitude of 1. The audit
  counted 3,000 start times, and in 99.2% of them nothing moved.
- A full default shake stops moving after about 0.3 seconds. The docs say
  it takes a second to settle.
- A player's shake strength below 100% (`scaled`,
  `crates/ui/src/game/effects.rs:127`) makes each case worse.

**2. A flash during a fade shows the scene.** `effects.draw`
(`crates/ui/src/game/effects.rs:109-121`) replaces the frame's veil with
its own. When a fade is at its midpoint, the screen is covered while the
stage below is swapped. A flash then takes the cover away for its whole
length and shows the half-changed scene. It also makes the picture jump
from black to bright, for a player who turned flashes off too
(`GENTLE_FLASH`, `crates/ui/src/frame/flash.rs:27`). The test
`a_flash_shows_in_place_of_a_fades_veil_and_the_frame_shakes`
(`crates/ui/src/game/transition_tests.rs:353`) holds it that way.

**3. A new stage plays while it is still covered.** While a transition
look runs, screens get time and fixed steps but no input
(`crates/ui/src/game.rs:847-851`, ADR-0230 §2). In a real-time game the
new stage's enemies move for the whole look, before the player sees them
and while no key works. A direction held through the look is not seen as
a press after it, so the player must let go and press again.

Why tier 2: 4104 (presets of effects) tunes its looks on these three.

## Nick input

None.

## Scope

**In:**
- **The shake.** Compute the offset in fixed point and round once, to the
  nearest pixel. The offset stays a pure function of the shake and the
  time. The frozen snapshot
  (`the_offset_is_frozen.snap`) moves with it.
- **The flash over a fade.** The two veils combine into one: the fade's
  cover stays at least as dense as it was, and the flash is laid over it.
  With flashes off, no pixel changes by more than `GENTLE_FLASH` allows.
  The one-bit renderer does the same in its own terms.
- **The new screen waits.** By default, a new screen's fixed steps start
  when the look ends. A screen can ask to be played during it (a menu
  with a moving background), through a method of `Screen` with a default.
- **A held action.** An action still held when the look ends reaches the
  first step after it as a press. Other presses made during the look stay
  dropped. Queueing them stays rejected (ADR-0230).
- **The words.** ADR-0230 §2 and §3, the doc examples and the book's
  section say what the code does, with the shake's length as measured.
- `Behaviour:` lines for all three.

**Out (do not do):**
- New effects and presets (4104). A camera's own shake (1120).
- New transition looks, or a queue for presses.
- Reading a player's settings any other way than 2340's.

**Estimated size:** about 600 lines (code 220, tests 300, docs 80).

## Implementation steps

1. Read ADR-0230, `shake.rs`, `effects.rs`, and `Game::redraw` in
   `crates/ui/src/game.rs` (`compose_look`, then `effects.draw`).
2. Write the shake's lower-bound test first, see it fail, then fix
   `offset`.
3. Combine the veils, and replace the test that pins the old rule.
4. Hold the steps back during a look, and turn held actions into a press
   at its end.

## Acceptance criteria

- [ ] Over at least 1,000 start times, the doc example, the book's
      example and a full default shake each move the frame by one pixel or
      more, at a shake strength of 100, 70 and 50. No offset is above
      `max_px`. (The `Guard:`.)
- [ ] A shake of strength 0, or with reduced motion on, doesn't move.
- [ ] A flash at a fade's midpoint shows no pixel of the scene, in color
      and in one bit. With flashes off, the change between two frames is
      within `GENTLE_FLASH`.
- [ ] A new stage in a tick game has played 0 steps when the look ends. A
      screen that asks to be played during it has played them all.
- [ ] A direction held through the look moves the hero on the first step
      after it. A key tapped during the look does nothing.
- [ ] A replay recorded over a look plays back to the same hashes.
- [ ] ADR-0230 is amended, and the completion notes have the
      `Behaviour:` lines.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Property: the shake's lower and upper bound over start times, sizes and
  strengths.
- Unit: the combined veil for each pair of a fade's and a flash's color
  and density, at the ends and the middle.
- Scenario, through the headless harness: a transition into a tick stage
  with a held direction, a tapped key, and a flash at the midpoint.

## Completion notes

*(Filled in by the session that completes the ticket.)*
