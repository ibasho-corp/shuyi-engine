---
id: "2649"
title: "Prove room and client agreement against hostile inputs: every Step decodes to what the room stepped with, and every client's hash matches"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 2649 — Prove room and client agreement against hostile inputs

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (find all implicit invariants, prove them or find counterexamples).

`crates/net/tests/rooms.rs` has 7 fixed-seed example tests (lines
236-552). The finder found `proptest` only in `form/tests.rs`,
`tests/faults.rs` and `tests/lockstep.rs`: nothing generates room
traffic. Room and client agreement rests on invariants nobody states or
checks:

- `keep` and `keep_ids` (`crates/net/src/room/host.rs:597`, `606`) cap a
  client's input lists and drop ids at or past `G::ACTIONS`.
- `wire::fit` (`crates/net/src/room/wire.rs:291`), used by
  `put_inputs` (`wire.rs:562`), silently trims inputs to fit the frame;
  it must never change inputs the room itself made, or a client steps
  with different inputs than the room.
- The roster and seat bytes must decode to what was encoded.
- The server's `Clock::due` (`crates/server/src/hub.rs:236`) must
  conserve steps: the steps run plus the steps skipped equal the steps
  due.

## Nick input

None.

## Scope

**In:**
- A proptest in `crates/net/tests/rooms.rs` over scripts of joins,
  leaves, resyncs and `Input`s with hostile `ActionId`s.
- An exhaustive test of the roster and seat bytes.
- A `Clock::due` conservation proptest in `shuyi-server`.
- A `debug_assert!` that `fit` never changes a room-made input.

**Out (do not do):**
- Fuzzing the wire bytes (2648).
- Changing `keep` or `fit`'s behaviour; if a property fails, the fix is
  in this ticket only when it is a few lines, otherwise a new bug ticket.

## Implementation steps

1. In `crates/net/tests/rooms.rs`, a generator of scripts: up to 3
   `RoomClient`s joining, leaving and asking resyncs, and `Input`s whose
   lists hold duplicates, ids at or past `G::ACTIONS`, and up to 400
   entries. Run a `Room` (through `Host`) and the clients over a seeded
   faulty `MemoryNetwork` (`delaying_network`).
2. Assert after each step: every `Frame::Step` the room sends decodes to
   exactly the `TickInput` it stepped with; every id in it is below
   `ACTIONS`; every client's hash equals the room's, and no client is
   `Desynced`.
3. In `crates/net/src/room/wire/tests.rs`, encode and decode every roster
   byte and seat byte pair (256 × 9 = 2,304 cases) and assert the round
   trip.
4. In `crates/server/src/hub.rs`'s tests, a proptest that `due`'s run
   steps plus skipped steps equal the steps due over any elapsed series.
5. In `wire::fit`, `debug_assert!` that a room-made input comes out
   unchanged (pass a flag or check at the room's call site).

## Acceptance criteria

- [ ] The rooms proptest passes 64 cases in `cargo test -p shuyi-net`,
      with the three assertions of step 2 (the guard, `AGENTS.md` rule 14).
- [ ] The exhaustive roster and seat test covers 2,304 cases.
- [ ] The `Clock::due` proptest passes in `cargo test -p shuyi-server`.
- [ ] The `debug_assert!` is in place and the existing tests pass with it.
- [ ] The completion notes have a `Guard:` line naming the proptests.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and `shuyi-net`'s and `shuyi-server`'s clippy and tests pass locally.

## Tests required

- Property: the rooms script (generator and properties above; fixed
  inputs: an `Input` of 400 copies of `ActionId(ACTIONS)` and a
  join-leave-join on one seat).
- Exhaustive: roster and seat bytes.
- Property: `Clock::due` conservation.

## Completion notes

*(Filled in by the session that completes the ticket.)*
