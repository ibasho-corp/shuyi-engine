---
id: "4912"
title: "A moving game is aimed or steered with the mouse: a seat's input carries an angle, recorded and replayed"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4912 — A moving game is aimed or steered with the mouse: a seat's input carries an angle, recorded and replayed

> **For 0.3.0** (Nick, 2027-01-02, `docs/decisions.md`, D-2027-01-02.1).

## Context

Two of the browser games in [`docs/research/first-hour.md`](../../docs/research/first-hour.md) are steered or aimed with the mouse: a
tank shooter and the light-bike arena. Here `SeatInput`
(`crates/core/src/tick.rs`) holds actions only, so such a game can't be
recorded, replayed or played online. 1121 planned it with the sticks, behind
the world camera (1120). An angle needs neither.

## Nick input

`None.`

## Scope

**In:**
- `SeatInput` gains `aim: Option<Angle>` (`crates/core/src/angle.rs`), left out
  of a record that has none, so old records load.
- `TickDriver` takes it from the pointer and a point the screen names, such as
  where the player is drawn.
- Keys give the same angle, so pointing is never the only way.

**Out (do not do):**
- Sticks, dead zones and the pointer in world pixels: 1121 keeps them, and its
  stick fills this same field.
- Touch (2407).

**Estimated size:** about 600 lines (code 250, tests 250, docs 100).

## Implementation steps

1. `crates/core/src/tick.rs`: the field, its builder, and the byte form of a seat's input in `shuyi-net` where it has one.
2. `crates/ui/src/tick.rs`: `TickDriver::aim_from(point)`, and the angle in the next step's input. A pointer that hasn't moved keeps the last angle.
3. The primary button, held, counts as one action that the game names.
4. Without a pointer the angle is the last direction moved.
5. `skills/shuyi-input/SKILL.md`: an example of ten lines. 3610's line "Twin-stick aim is struck" says that the pointer's half is here.

## Acceptance criteria

- [ ] A record of 600 steps with a moving aim gives the same hash on desktop and wasm32.
- [ ] A headless script moves the pointer, and the shot goes there.
- [ ] A record made before this ticket loads and gives its old hash.
- [ ] The same game is playable with the keys alone.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the angle from a point and a pointer in all eight directions, and when both are equal.
- Integration: the record on both targets; an old record.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
