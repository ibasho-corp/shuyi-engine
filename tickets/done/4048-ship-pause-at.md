---
id: "4048"
title: "The ship bar's pause holds by a scene value, for a pause that is a mode of the screen in play"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.5 / gpt-6.1-terra
effort: low
status: done
blocked_by: []
nick_input: none
completed: 2026-12-16
---

# 4048 — The ship bar's pause holds by a scene value, for a pause that is a mode of the screen in play

## Context

1. **The game ticket:** game#1529
   ([`tickets/open/1529-the-ship-bars-pause-sees-the-battles-map-menu.md`](https://github.com/ibasho-corp/visions-of-shuyi/blob/main/tickets/open/1529-the-ship-bars-pause-sees-the-battles-map-menu.md)).
   Game ticket 1527 wrote its `play.ron`'s ship bar (4002), and its
   `pause` part fails (`SH2203`): the game pauses, but its pause menu is
   a mode of its battle screen, drawn over the map, so the top screen
   stays `"battle"`. Writing `pause_screen: "battle"` would pass without
   checking anything.
2. **The job:** check that play pauses when the pause is drawn over the
   screen in play rather than pushed as a screen of its own.
3. **Friction numbers:** no friction review: a missing feature. Making
   the game's pause a screen of its own would move several hundred lines
   of its map menu (its entries act on the battle: jump the cursor, end
   the turn, restart); this is about 30 here.
4. **The generic shape:** `ship.pause_at`, a JSON pointer into what `run`
   answers; the `pause` part holds when the pause steps leave
   `ship.pause_screen` on top, or leave `true` at `pause_at`.
5. **Another game:** a platformer whose pause dims the level and draws
   its menu in the stage's own view; a city builder whose pause is a
   speed setting of the map screen.

## Nick input

`None.` (Nick agreed to the engine change for game#1529, 2026-12-16.)

## Scope

**In:**
- `Ship::pause_at: Option<String>`, none by default; `check` refuses one
  that isn't a pointer, as for `hud` and `levels.at`.
- `pause` holds by the top screen or by `true` at `pause_at`; its failure
  says what it found there.
- `SH2203`'s explanation and hint, `docs/contract.md`'s example, the
  book's ship bar paragraph and the `shuyi-test` skill name it.

**Out (do not do):**
- Any other part of the bar.
- The template's `play.ron` (its stage pauses by a screen).

## Implementation steps

1. `crates/cli/src/contract/verify/ship.rs`: the field, its default,
   `check`, `pause`.
2. `ship/tests.rs`: a fixture that pauses in place.
3. The docs above.

## Acceptance criteria

- [x] A game whose pause sets a scene value passes `pause` with `pause_at`, and fails it without.
- [x] `false` or no value at `pause_at` fails, saying what was found.
- [x] A `pause_at` that isn't a pointer is a problem of the file.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `a_pause_in_place_holds_by_the_scene_at_pause_at`; the pointer
  check in `a_bar_that_cant_play_is_a_problem_of_the_file`.

## Completion notes

`Ship` gained `pause_at`; the `pause` part holds when the pause steps
open `pause_screen` or leave `true` at `pause_at`, and its failure names
the value found (`false`, or `missing`). The SH2203 page and hint, the
contract's `ship:` example, the testing chapter of the book and the
`shuyi-test` skill say so. No guide in `docs/guides/` covers the ship
bar.

No break: `Ship` is `#[non_exhaustive]` and read only from the file; the
field is additive and none by default, so every `play.ron` reads and
checks as before.

Follow-ups: none
Game: game#1529
Coordinated: local_a85ee968-a799-4bf3-a82f-3ff2d5e3525c, local_7aba6f21-bfee-464d-b57e-395d8bbc47e7, local_90fb2c1b-f245-4c4a-ab19-2dd7b711093e, local_5eab9ae3-c391-4bec-9a78-afa6b60f7288 told; no answer before the push
