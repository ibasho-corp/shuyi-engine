# ADR-0296: Odd values in the core's helpers: a state hash may fail, odds above 1 are 1, a timer of 0 is 1

- **Status:** Accepted
- **Date:** 2026-12-31
- **Related tickets:** 4319
- **Amends:** ADR-0249 §1 (its last bullet: `den == 0` and `num > den` no longer panic); ADR-0155 §1 (a step's hash may fail, which ends the round)
- **Governs:** `crates/core/src/tick.rs`, `crates/core/src/timer.rs`, `crates/core/src/rng/binomial.rs`, `crates/net/src/room/`

## Context

Three helpers of `shuyi-core` misled when a value was unusual (the audit
of 2026-12-21):

- `TickSim::hash` returned a `u64`, while `state_hash` can fail. Every sim
  wrote `map_or(0, …)`, so two runs whose states couldn't be hashed agreed
  on 0 at every step, and a replay that went wrong passed.
- `binomial` is "that many `chance` calls", yet it panicked on odds above
  1 and on a denominator of 0, which `chance` answers.
- `Countdown::new(0)` was ready at once and never fired, while
  `Every::new(0)` counts 0 as 1. A cooldown upgraded down to 0 stopped
  what it timed.

## Decision

1. **`TickSim::hash` returns `Result<StateHash, HashError>`**, what
   `state_hash` returns, so a sim's body is `state_hash(self)`.
   - `tick::replay` gives `Result<Vec<StateHash>, ReplayError>`:
     `ReplayError::Made` for another build's record, `ReplayError::Hash`
     with the step and the error.
   - `shuyi_cli::contract::replay::ticks` gives `Result<ReplayRun,
     String>`, as `turns` does, and `shuyi replay` fails with the message.
   - A screen's `state_hash` stays an `Option`: `hash().ok()`.
2. **A room whose sim can't be hashed at a checked step ends the round as
   a draw.** It sends the step with no hash, then `RoundOver`, and lists
   a `RoundFailed` (round, step, error) in `Outbox::failed`, which
   `shuyi-server` logs. The frames' byte form doesn't change: a checked
   step with no hash is what says it.
3. **A `RoomClient` hashes its own sim at every checked step.** If that
   fails, `advance` returns `Advance::Failed` with the error, sends no
   resync (a catch-up would build the same sim) and goes on with the
   frames. If it doesn't fail and the step holds no hash, the sims differ:
   a resync, as for any mismatch.
4. **`binomial` takes any odds, as `chance` does.** A `den` of 0 gives 0
   and draws nothing. `num >= den > 0` gives `n`, with the draws of any
   other odds. Every valid odds' draws and values stay frozen as ADR-0249
   has them. `counts` still panics on a total above `u32::MAX`.
5. **A `Countdown` started with a length of 0 has a length of 1**, by
   `new` and by `restart`, so it fires on the next step, as an `Every` of
   0 does. `new_ready(0)` and the default stay ready with a length of 0,
   and the saved form is the same. `with_remaining(left)` sets another
   first wait; it is a method, as two numbers side by side in a
   constructor are easily swapped (ADR-0151).

## Consequences

- Each game's `TickSim::hash` changes its signature, a one-line change.
- A sim can no longer drop a failed hash without saying so.
- A broken game's room restarts its round every `HASH_EVERY` steps, with a
  line in the server's log each time, instead of playing on unchecked.
- Odds that are a bug (9 in 5) no longer stop a game at the call.

## Alternatives considered

- **A panic in `hash`**: it would end a server with every room in it.
- **The error in a new frame for the clients**: a change of the wire's
  protocol for what each client finds by hashing its own copy.
- **Closing the room**: its players would lose their seats for a state
  that may hash again in the next round.
- **Clamping odds above 1 in the caller**: `chance` doesn't ask for it,
  and a loop moved to `binomial` would then panic where it worked.
