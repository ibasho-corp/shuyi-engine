---
id: "2646"
title: "Stop idle_close_s = 0 closing occupied rooms, and refuse server configs that lock everyone out"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 2646 — Stop idle_close_s = 0 closing occupied rooms, and refuse server configs that lock everyone out

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (find all implicit invariants, prove them or find counterexamples).

- **The confirmed bug.** `Director::close_idle`
  (`crates/net/src/director.rs:636-649`) removes each room past the warm
  ones with `open.idle >= limit`, where `limit =
  steps(idle_close_s)`. An occupied room has `idle` reset to 0, so with
  `idle_close_s: 0` every non-warm room closes, players in it or not. A
  client in `Stage::In(_)` is then skipped (`director.rs:619`, `continue`):
  nobody tells the stranded players or drops them. **The
  counterexample:** `DirectorConfig::new().with_idle_close_s(0)
  .with_rooms_warm(0)`, one client joins a room, one step later the room
  is gone and the client still thinks it is in it (the finder's scratch
  run).
- **Configs that refuse everyone, with no error.**
  - `msgs_per_second: 0`: `client.msgs > budget` (`director.rs:500`) with
    a budget of 0 makes the first message, the `Hello`, a flood.
  - `rooms_max: 0`: every `Play` is answered `Busy`.
  - `max_conns`, `per_ip` and `max_msg_bytes` at 0 are read as 1 by
    their accessors (`crates/server/src/config.rs:141`, `147`, `153`),
    silently: one connection for the whole server, or every message
    refused. A `max_msg_bytes` below the largest message the server's own
    build sends (its `Hello`, or an `Input` sized from `G::ACTIONS`) also
    refuses players.
  - `Admission::take` (`crates/server/src/limits.rs:32-36`) inserts an
    entry with `or_insert(0)` before the `per_ip` check. Through
    `ServerConfig` `per_ip` is at least 1, so a refused address always
    had an entry already; the insert should still not depend on that.

Nick's deployed RON (2618) uses the defaults, so it is not affected.

## Nick input

None.

## Scope

**In:**
- `close_idle` closes only an empty room: `open.idle > 0 && open.idle >=
  limit.max(1)`.
- `ServerConfig::check()`, run by `from_ron` and `run`, refusing 0 for
  `msgs_per_second`, `rooms_max`, `max_conns`, `per_ip`, and a
  `max_msg_bytes` below the largest client message; the error names the
  field. `idle_close_s: 0` is accepted and documented as "close when
  empty".
- `Admission::take` leaves no entry for an address it refuses.
- The director churn test as a proptest over generated `DirectorConfig`s.

**Out (do not do):**
- 2640's TLS and cost guard and 2641's probes past `max_conns`: they
  touch the same limits but not these defects.
- Changing any default.

## Implementation steps

1. In `crates/net/src/director.rs`, change `close_idle`'s filter as
   above, and document `idle_close_s: 0`.
2. In `crates/server/src/config.rs`, add `pub fn check(&self) ->
   Result<(), ServerError>` and call it in `from_ron` and in `run`. The
   largest client message: the encoded `Hello` of the server's own
   `Made`, and an `Input` with every action of `G::ACTIONS` pressed.
   Check where `G` is known (in `run`).
3. In `crates/server/src/limits.rs`, look the count up first and insert
   only when the address is admitted.
4. In `crates/net/tests/director.rs`, turn the churn test into a
   proptest over `DirectorConfig`s (rooms 1 to 12, warm 0 to rooms,
   `idle_close_s` 0 to 3, `msgs_per_second` 1 to 40), running `check()`
   after each operation, with the current seed (2615) as a fixed case.

## Acceptance criteria

- [ ] With `idle_close_s: 0` and no warm rooms, an occupied room stays
      open and closes one step after it empties (fixed test from the
      counterexample).
- [ ] Each refused zero field (`msgs_per_second`, `rooms_max`,
      `max_conns`, `per_ip`) and a too-small `max_msg_bytes` give an
      error naming the field, one unit test each; the default config and
      the RON in `config.rs`'s doc pass `check()`.
- [ ] A limits test: a refused address leaves `by_addr` empty.
- [ ] The `DirectorConfig` proptest runs the churn test's `check()`
      invariants, edges included (the guard, `AGENTS.md` rule 14).
- [ ] The completion notes have a `Behaviour:` line for the new config
      refusals and a `Guard:` line naming the proptest.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and `shuyi-net`'s and `shuyi-server`'s clippy and tests pass locally.

## Tests required

- Unit: the stranded-player case; one refusal per field; the limits map.
- Property: the churn proptest over `DirectorConfig` (generator above;
  property: `check()` holds after every operation; fixed inputs: seed
  2615 with the defaults, and `idle_close_s: 0`, `rooms_warm: 0`).

## Completion notes

*(Filled in by the session that completes the ticket.)*
