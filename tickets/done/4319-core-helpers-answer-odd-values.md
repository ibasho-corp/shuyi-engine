---
id: "4319"
title: "A failed state hash is reported, bulk odds follow chance, and a timer of 0 fires on the next step"
type: bug
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-12-31
touches: ["crates/core/src/tick.rs", "crates/core/src/rng", "crates/core/src/timer.rs", "crates/net/src/room", "crates/cli/src/contract/replay.rs"]
---

# 4319 — Core helpers answer odd values

## Context

Found by the system audit of 2026-12-21. Three small helpers of
`shuyi-core` mislead when a value is unusual.

- **A failed hash reads as 0.** `TickSim::hash`
  (`crates/core/src/tick.rs:283`) returns a bare `u64`, and `state_hash`
  can fail. So Snake (`examples/snake/src/rules.rs:374`), Trails
  (`examples/trails/src/rules.rs:494` and `:670`), the toy
  (`crates/core/src/toy.rs:155`) and the book's snippet
  (`site/snippets/src/rules.rs:290`) write `map_or(0, …)`. If a state
  can't be hashed, every step's hash is 0, and a replay that went wrong
  passes. The audit found no state in the repository that fails today.
- **Bulk odds above 100% crash.** `chance(9, 5)` is `true`
  (`crates/core/src/rng/tests.rs:63`). `binomial` is "that many chance
  calls", and it panics on the same odds
  (`crates/core/src/rng/binomial.rs:52`). ADR-0249 records the panic. Its
  ticket, 3612, gave "as `chance`" as the reason, which isn't so.
- **A timer of 0 never fires.** `Countdown::new(0)` is ready at once and
  `advance` never says it fired (`crates/core/src/timer.rs`).
  `Every::new(0)` counts 0 as 1. A cooldown that upgrades bring down to 0
  stops the weapon. Wurmvor Idle writes `.max(1)` around four of its
  countdowns.

## Nick input

None.

## Scope

**In:**
- **The hash.** `TickSim::hash` returns what `state_hash` returns, so a
  sim's body is one call. `tick::replay`, `shuyi replay` and the rooms of
  `shuyi-net` pass the failure on with its message. No `map_or(0` stays
  in the examples, the toy or the book.
- **The odds.** `binomial` gives `n` when `num >= den > 0`, and 0 when
  `den` is 0, as `chance` does. Valid odds keep their golden values and
  their draws. Odds above 1 draw as odds of 1 do, and a `den` of 0 draws
  nothing, as in `chance`. ADR-0249 is amended. `counts` still panics above `u32::MAX`, as its doc says.
- **The timer.** `Countdown::new(0)` and `restart` count a length of 0 as
  1. `new_ready` and the default stay ready. A new constructor takes the
  length and what is left. The saved form doesn't change, and a saved
  length of 0 still reads.
- `Breaking:` and `Behaviour:` lines with a `migration` block.
- **Either order with 4315:** if 4315 is done, its texts of `Countdown`
  and `Every` still read and write the same; if not, nothing to do (4315
  pins them as they are).
- **Either order with 4314:** if 4314 is done, its lockstep helper for
  tick games passes a failed hash on with its message; if not, nothing to
  do (4314 writes the helper over the new signature).

**Out (do not do):**
- Fields a state skips when it is written (2188).
- What a state hash covers, and `state_hash` itself.

**Estimated size:** about 500 lines (code 200, tests 220, docs 80).

## Implementation steps

1. The hash's signature, then every impl the compiler names.
2. The odds, with the property test first.
3. The timer, then the examples and the book's page that names it.
4. ADR-0249's amendment and the notes' lines.

## Acceptance criteria

- [x] A sim whose `Serialize` refuses makes `tick::replay` and
      `shuyi replay` fail with the message, and a room ends its round with
      an error, never with a matching 0.
- [x] `git grep "map_or(0, |hash|"` finds nothing.
- [x] `binomial(n, 9, 5)` is `n` and `binomial(n, 1, 0)` is 0.
- [x] The golden values of `binomial` don't change.
- [x] `Countdown::new(0)` fires on the next step, once.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- The guards. The hash's type is its own: a sim can't drop a failure
  without saying so. For the odds, a property test up to 256 tries, odd
  odds included, that `binomial` equals that many `chance` calls. For
  the timer, a property test that `Countdown` and `Every` first fire on
  the same step for every length from 0.
- Unit: a sim that refuses to serialize, through each caller.

## Completion notes

Done as planned, with the choices recorded in ADR-0296 (it amends ADR-0249
§1 and ADR-0155 §1, as an accepted ADR is never edited).

- **The hash.** `TickSim::hash` returns `Result<StateHash, HashError>`.
  `tick::replay` gives a new `ReplayError`, `replay::ticks` a `Result`. A
  room whose sim can't be hashed sends the step with no hash, ends the
  round as a draw and lists a `RoundFailed` in `Outbox::failed`, which
  `shuyi-server` logs; its client's `advance` returns `Advance::Failed`.
  The frames' bytes don't change. `HashError` joins the core's prelude.
- **The odds and the timer** as the Scope says. `restart` also makes the
  length itself 1, so a bar of `elapsed` over `length` divides by 1.

Deviations:

- The constructor that takes the length and what is left is
  `Countdown::new(length).with_remaining(left)`: ADR-0151 refuses two
  neighbouring numbers in one constructor.
- The game was searched (`gh search code --repo ibasho-corp/visions-of-shuyi`
  for `TickSim`, `tick::replay`, `Countdown`, `binomial(`, `replay::ticks`,
  `RoomClient`): its code uses none of them, only its copies of the skills
  and its pin notes name them.

Saves, replays and golden tables: every golden table is unchanged. A save
reads as before. A record replays the same unless its rules start a
`Countdown` of 0, or called `binomial` with odds that panicked.

Guard: `TickSim::hash`'s own type, `up_to_256_tries_any_odds_count_as_that_many_chances` and `a_countdown_and_an_every_of_one_length_first_fire_on_the_same_step`
Follow-ups: none
Coordinated: none told, as the conductor asked for no messages between runs
Skills: none, no schema, format or problem code changed, and the skills name no signature that did

Breaking: shuyi-core: `TickSim::hash` returns `Result<StateHash, HashError>`: a game's sim returns `state_hash(self)` as it is, and a caller handles the error. A `StateHash` prints as its sixteen hex digits with `{}`, not `{:016x}`.

```migration
since: 0.1.1
what: A sim's hash may fail, so it returns what state_hash returns.
old: "TickSim::hash(&self) -> u64"
new: "TickSim::hash(&self) -> Result<StateHash, HashError>"
before: |
  fn hash(&self) -> u64 {
      state_hash(self).map_or(0, |hash| hash.0)
  }
after: |
  fn hash(&self) -> Result<StateHash, HashError> {
      state_hash(self)
  }
find: ["fn hash(&self) -> u64", "map_or(0, |hash| hash.0)"]
```

Breaking: shuyi-core: `tick::replay` gives `Result<Vec<StateHash>, ReplayError>`: a game that read the `Mismatch` matches `ReplayError::Made`, and one that read a hash's number takes its `.0`.

```migration
since: 0.1.1
what: A replay says when a state can't be hashed, beside a record of another build.
old: "tick::replay(..) -> Result<Vec<u64>, Mismatch>"
new: "tick::replay(..) -> Result<Vec<StateHash>, ReplayError>"
before: |
  let Err(mismatch) = tick::replay(&mut sim, &record, &made) else { return };
after: |
  let Err(tick::ReplayError::Made(mismatch)) = tick::replay(&mut sim, &record, &made) else { return };
find: ["let Err(mismatch) = tick::replay("]
```

Breaking: shuyi-cli: `contract::replay::ticks` gives `Result<ReplayRun, String>`, as `turns` does: a game's `GameTools::replay` returns it as it is. A game on `BasicTools::with_replay` changes nothing.

```migration
since: 0.1.1
what: Replaying a tick game's record fails when a state can't be hashed.
old: "replay::ticks(..) -> ReplayRun"
new: "replay::ticks(..) -> Result<ReplayRun, String>"
before: |
  Ok(replay::ticks::<Action, _>(&record.file, sim, &ticks, outcome))
after: |
  replay::ticks::<Action, _>(&record.file, sim, &ticks, outcome)
find: ["Ok(replay::ticks::<"]
```

Behaviour: shuyi-core: `RandomSource::binomial` no longer panics: `num` above `den` gives `n` with the draws of odds of 1, and a `den` of 0 gives 0 with no draw; every other odds' values and draws are the same
Behaviour: shuyi-core: `Countdown::new(0)`, and `restart` of a length of 0, count it as 1: the timer isn't ready at once, fires on the next step and has a length of 1, so a game that starts one steps, hashes and replays differently from there; `new_ready(0)`, the default and every other length are the same, and saves read as before
Behaviour: shuyi-net: a room whose sim can't be hashed ends the round as a draw and lists it in `Outbox::failed`, and its client's `advance` returns `Advance::Failed`; both matched on a 0 before
Behaviour: shuyi-server: a round that ended so is an error line in the log
