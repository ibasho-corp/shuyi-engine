---
id: "2798"
title: "Idle games: a deterministic large-number type, and an incremental example with a prestige reset"
type: feature
milestone: "Engine: examples"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2027-01-02
---

# 2798 — Idle games: a large number and an example

> **For 0.2.0** (Nick, 2026-12-31, `docs/decisions.md`, D-2026-12-31.3): unparked; 3614, a request of the game Wurmvor Idle, waits on it. Split from 2794, whose other half, the time away, is done.

## Context

Idle, incremental and clicker games count past `i64` (1e300 and more),
compound generators and reset with a prestige. The Bevy coverage audit of
2026-11-28 (`docs/ROADMAP.md`, *Bevy's game coverage*) found no ticket
for them. Bevy has no idle example.

Numbers in a simulation are integers (ADR-0002), so the big number is an
integer mantissa and exponent. **From 2794:** `Ctx::away_since` gives a
load's time away as an `AwayFor`, which the game's command carries
(ADR-0275).

## Nick input

None.

## Scope

**In:**
- **`BigNum`** in `shuyi-core`: an integer mantissa and an integer
  exponent, normalised, with add, subtract, multiply, divide, compare,
  integer powers and serde; no floats. It follows ADR-0039. Formatting
  (short scales and scientific) is the text layer's, through the language
  pack.
- **An example** in the gallery on the turn path (one command per
  second of play from 2115's timers): generators, upgrades, a prestige
  reset kept in the save, the time away spent in slices, painted by a
  skin; a bot playtest reports the time to each milestone.
- **Either order with 3386:** if 3386 is done, add its `Away` (time
  missed while the game runs) to the example's gains; if not, nothing to
  do (3386 adds it when it lands).
- **From 4129 (done):** a language's `numbers.ron` and one integer
  formatter write numbers (ADR-0302). Add `BigNum` as an `Arg` and an
  `ArgRef` of its own, which `Numbers::write` formats in every style,
  `::compact-short` with its scientific notation past the last suffix
  among them.

**Out (do not do):**
- the time away at a load: 2794;
- an idle template part: 3614, which waits for this ticket.

**Estimated size:** about 800 lines (code 350, tests 300, docs 150).

## Implementation steps

1. Read `crates/core/src/away.rs`, 2115's timers and the language pack's
   number formatting.
2. Write `BigNum` with its tests.
3. Write the example and its bot.
4. Write the docs: the idle guide (`docs/guides/idle.md`) names both, and
   no longer says this ticket is parked.

## Acceptance criteria

- [x] `BigNum` arithmetic agrees with a big-integer reference within its
  mantissa's precision (property test), and equals on wasm32.
- [x] A record of the example replays to the same hash.
- [x] 1.5e303 formats as the language pack says in English.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: each operation's edge cases (zero, negatives, overflow of the
  exponent).
- Property: against a reference; normalisation.
- Snapshot / integration: the example's replay hash and playtest.

## Completion notes

- **`BigNum`** (`crates/core/src/bignum.rs`, ADR-0330): 18 decimal digits
  and a power of ten, in integers, cut toward zero, stopping at about
  10^1,000,000,000. Property tests hold it against a reference on digit
  vectors, and `crates/core/tests/golden/bignum.ron` pins its values.
- **`Arg::Big` and `ArgRef::Big`** in `shuyi-assets`, written in every
  style: as an integer up to 36 digits (`::compact-short`: up to the
  language's last suffix), then `1.5e303` with the language's decimal
  mark.
- **`examples/embers`**, the gallery's idle game on the short path: four
  makers, bellows, a reset that keeps coals, one screen around a `Menu`.
  It saves every half minute and on leaving, plays a time away ten
  minutes a frame (`ctx.away_since` at a load, `input.away()` while it
  runs), and its `playtest` prints the seconds to 1e3, 1e6, 1e9, 1e19
  embers and to the first reset for two bots, judged by `playtest.ron`.
- **On wasm32:** both golden tables and the property tests run in CI's
  `determinism` job, which has a new step for Embers. Not run locally, as
  `run-gates` says.
- Deviation: one command a frame, not one a second. `TimedTurns` (3616,
  written after this ticket) sends an advance each frame, and the rules
  move once each whole second of them, so how the time was cut never shows.
- A `BigNum` among a `MessageLog`'s saved arguments becomes its text, as
  other arguments without a form of their own there do.
- The guide `docs/guides/idle.md` names both; `kind/idle` stays `planned`
  until 3614's template part.

Size: 2,586 counted lines, not split: the example is the number type's first user and its replay test, and both were finished and tested together.
Follow-ups: none.
Breaking: none. `Arg` and `ArgRef` are `#[non_exhaustive]`.
Behaviour: none for a game that doesn't use `BigNum`.
Coordinated: no peers told (the conductor's instruction)
