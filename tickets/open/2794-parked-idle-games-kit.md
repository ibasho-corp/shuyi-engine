---
id: "2794"
title: "Idle games: a deterministic large-number type, the time away handed to the rules as one command, and an incremental example with a prestige reset"
type: feature
milestone: "Engine: examples"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 2794 — Idle games

> **Unparked** (Nick, 2026-11-28, `docs/decisions.md`, *parity with the other engines is tier 2*): genre packs moves to tier 2, the work that brings Shuyi to parity with the other engines. It starts when every id in `blocked_by` is done.

## Context

Idle, incremental and clicker games count past `i64` (1e300 and more),
compound generators, reset with a prestige, and give the player what
was made while the game was closed. The Bevy coverage audit of
2026-11-28 (`docs/ROADMAP.md`, *Bevy's game coverage*) found no ticket
for them. Bevy has no idle example; its real clock and low-power loop
make one (`crates/bevy_time/src/real.rs`, `examples/window/low_power.rs`).

The one idle game on the engine is Wurmvor Idle
(https://github.com/ibasho-corp/wurmvor-idle). It needs the time away and
not the big number: its crates have no such type. Until the engine gives
it the time, its `crates/game/src/clock.rs` (159 lines) reads the wall
clock itself, and its `engine-notes.md` lists it under "No wall time for
a game" and "No catch-up runner for hours of simulated time". So the two
halves of this ticket are two pieces of work (*Split* below).

Two rules shape it here: the core reads no clock (ADR-0002), and
numbers in a simulation are integers. So the time away is read by the
backend and handed in as a command, and the big number is an integer
mantissa and exponent.

## Nick input

None.

## Scope

**In:**
- **`BigNum`** in `shuyi-core`: an integer mantissa and an integer
  exponent, normalised, with add, subtract, multiply, divide, compare,
  integer powers and serde; no floats. Formatting (short scales and
  scientific) is the text layer's, through the language pack.
- **Time away:** when a save loads, the backend computes the whole
  seconds since it was written and the game gets one command,
  `AwayFor(seconds)`, capped by game data. A clock set back gives 0. A
  replay with the same command gives the same hash; the core never reads
  the clock. One fact, not one long frame: a game spends the hours in
  slices over several frames (3613's `TimedTurns`), and the docs page
  says so. Wurmvor Idle's `session/mod.rs` is the case to fit: it spends
  a load's hours in slices of ten minutes, and it must be able to drop
  `clock.rs`'s reading at load.
- **An example** in the gallery on the turn path (one command per
  second of play from 2115's timers): generators, upgrades, a prestige
  reset kept in the save, painted by a skin; a bot playtest reports the
  time to each milestone.
- `BigNum` follows ADR-0039.

- **Either order with 3386:** if 3386 is done, link its docs page "Time the game missed" from this ticket's docs page, and add its `Away` (time missed while the game runs) to the example's gains; if not, nothing to do (3386 does both when it lands).
- **Either order with 4129:** if 4129 is done, add `BigNum` as an `Arg` that its `::compact-short` and scientific styles format from the language pack; if not, format `BigNum` in English with a short scale and scientific notation as this ticket says, and 4129 moves it onto the pack's styles when it lands.

**Out (do not do):**
- cloud saves and checks against clock cheating (a save's clock is the
  player's own);
- notifications while the game is closed;
- an idle template part: 3614, which waits for this ticket.

**Estimated size:** about 1,200 lines (code 550, tests 450, docs 200).

**Split:** past 1,000 lines, so before any code, into two tickets. This
one keeps *Time away* (about 400 lines), which a game waits for, and
drops the rest from its title and heading. A new ticket takes `BigNum`, the example and
the clause with 4129 (about 800 lines). The same PR points 4129's
mentions at the new ticket and adds it to 3614's `blocked_by`; 3386's
clause on `AwayFor` stays here, and its words on the example move.

## Implementation steps

0. Split the ticket as *Split* says, and work *Time away* here.
1. Read `crates/core/src/save.rs`, 2115's timers and the language pack's
   number formatting.
2. Write `BigNum` with its tests.
3. Add the time-away command at load in the backend.
4. Write the example and its bot.
5. Write the docs page.

## Acceptance criteria

- [ ] `BigNum` arithmetic agrees with a big-integer reference within its
  mantissa's precision (property test), and equals on wasm32.
- [ ] A save loaded 3,600 seconds later gives `AwayFor(3600)`, capped
  at the game's limit; one loaded on a clock set back gives 0.
- [ ] A record of the example replays to the same hash.
- [ ] 1.5e303 formats as the language pack says in English.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: each operation's edge cases (zero, negatives, overflow of the
  exponent).
- Property: against a reference; normalisation.
- Snapshot / integration: the example's replay hash and playtest.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
