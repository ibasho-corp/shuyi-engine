---
id: "2648"
title: "Fuzz the internet-facing room wire and director, with a canonical-bytes property and a MAX_SEATS const assert"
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

# 2648 — Fuzz the internet-facing room wire and director

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (find all implicit invariants, prove them or find counterexamples).

`fuzz/fuzz_targets/` holds `formats.rs`, `net_messages.rs`, `pack.rs`
and `script.rs`. `net_messages` drives lockstep's `Message`s only
(`crates/net/src/fuzz.rs`). No target decodes a `ClientMsg` or a `Frame`
(`crates/net/src/room/wire.rs:358`, `464`) or drives the `Director`. Yet
`ClientMsg::decode` runs on every byte an internet client sends, inside
the server's single director task: it is the one surface strangers
reach.

The wire's roster bitmask (`wire.rs:640`, `humans & (1 << seat)` in a
`u8`) is right only while `MAX_SEATS` (`crates/core/src/tick.rs:49`) is
at most 8, and nothing checks that at compile time.

The director's invariants already live in the churn test's
`Churn::check` (`crates/net/tests/director.rs:357`); this target reuses
them, whatever lines they hold when it lands.

## Nick input

None.

## Scope

**In:**
- `shuyi_net::fuzz::room(data)` behind the `fuzz` feature: decode as
  `ClientMsg` and as `Frame::<Dots>`, and assert `encode(decode(b)) ==
  b` for every `Ok`.
- The same bytes fed to a `RoomClient`, and read as a script of
  `NetEvent`s for 4 peers against a `Director`, with the director
  invariants checked after each step.
- `fuzz/fuzz_targets/room_messages.rs`, its row in `fuzz.yml`'s matrix
  and `kept` list, and `crates/net/tests/fuzz-regressions/room/` replayed
  by `cargo test`.
- `const { assert!(MAX_SEATS <= 8) }` next to the roster bitmask.
- **Either order with 2647:** if 2647 is done, `check()` already holds
  its `Busy` line and the target gets it; if not, nothing to do (2647
  adds the line to `check()`).

**Out (do not do):**
- Lockstep's fuzz (2650 extends it).
- A canonical form for lockstep's `Message`s.

## Implementation steps

1. Move the churn test's director invariants into a `pub(crate)` or
   `fuzz`-feature `Director::check_invariants` in
   `crates/net/src/director.rs`, so the test and the fuzz driver share
   them; `Churn::check` calls it.
2. In `crates/net/src/fuzz.rs`, add `pub fn room(input: &[u8]) -> bool`:
   decode as `ClientMsg` and `Frame::<Dots>` (`crates/net/src/room/testing.rs`),
   check the round trip, feed the frames to a `RoomClient`, then read the
   bytes as events (connect, disconnect, message) for 4 peers against a
   `Director<Dots>`, calling `check_invariants` after each step.
3. Add `fuzz/fuzz_targets/room_messages.rs`, the matrix entry and the
   `kept crates/net/tests/fuzz-regressions/room` line in
   `.github/workflows/fuzz.yml`.
4. Add a replay test in `crates/net/tests/fuzz.rs` over that folder,
   seeded with one valid `Hello` and one `Input`.
5. Add the canonical round-trip proptest in
   `crates/net/src/room/wire/tests.rs`, and the const assert in
   `wire.rs`.

## Acceptance criteria

- [ ] `room_messages` runs in the fuzz job, and its stable replay runs
      in `cargo test -p shuyi-net` (the guard, `AGENTS.md` rule 14).
- [ ] A proptest in `room/wire/tests.rs`: every `ClientMsg` and `Frame`
      that decodes encodes back to the same bytes.
- [ ] `Churn::check` and the fuzz driver call one shared invariant check.
- [ ] Setting `MAX_SEATS` to 9 fails to compile (checked once by hand,
      said in the completion notes).
- [ ] The completion notes have a `Guard:` line naming the target.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and `shuyi-net`'s clippy and tests pass locally.

## Tests required

- Fuzz: `room_messages` and its replay.
- Property: canonical bytes (generator: arbitrary `ClientMsg`s and
  `Frame::<Dots>`s and arbitrary byte strings up to 600; property:
  decode then encode is the identity on bytes that decode).

## Completion notes

*(Filled in by the session that completes the ticket.)*
