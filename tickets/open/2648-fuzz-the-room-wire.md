---
id: "2648"
title: "Fuzz the internet-facing room wire and director, with a canonical-bytes property and a MAX_SEATS const assert"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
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

**One form for each message is already tested, by hand-made loops.** In
`crates/net/src/room/wire/tests.rs`, `decodes_or_refuses` (line 472)
asserts that what decodes encodes back to the same bytes, and
`random_bytes_never_panic` and `mutations_of_valid_messages_never_panic`
(lines 485–523) run it on 100,000 random strings and 100,000 mutations of
21 fixed messages, whatever their names say. What they lack is generated
messages, and a failure that shrinks.

Amended 2026-12-22 (audit): the canonical-bytes proptest replaces those
two loops instead of joining them.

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
- Two proptests in `room/wire/tests.rs` in place of its two seeded loops
  and its two fixed round-trip tests.
- **Either order with 2646:** if 2646 is done, the churn test checks each
  `Busy` as its event is handled, and the fuzz driver does the same; if
  not, nothing to do (2646 adds it to both).
- **Either order with 4706:** if 4706 is done, add `room_messages` to the
  list in `scripts/fuzz-targets.sh`, with its `kept` line in the script's
  `seed`, in place of the matrix row and the `kept` line of `fuzz.yml`
  named here and in step 3; if not, add them in `fuzz.yml` as step 3
  says.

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
5. In `crates/net/src/room/wire/tests.rs`, two proptests of 2,048 cases
   each, named for the property (each message has one form):
   - a generated `ClientMsg` or `Frame::<Dots>`, encoded, with 0 to 3
     bytes changed, inserted or cut. With no edit, decoding must give the
     value back, `Ok(v)`; `decodes_or_refuses` alone would pass a valid
     message that is refused. With edits, `decodes_or_refuses`. Values
     stay within the wire's limits: seats below 8, at most 8 seats and
     wins, action lists of at most 255, stamp texts of at most 255 bytes,
     a catch-up of at most 600 steps (a few are enough);
   - arbitrary bytes, most of them starting with a real tag, through
     `decodes_or_refuses`.

   Then delete `byte`, the two loops, `every_frame_round_trips` and
   `every_client_message_round_trips`. Keep `frames()` and `msgs()` where
   other tests use them. Fewer strings a run than today's 200,000: the
   fuzz target makes up for it.
6. The const assert in `wire.rs`.

## Acceptance criteria

- [ ] `room_messages` runs in the fuzz job, and its stable replay runs
      in `cargo test -p shuyi-net` (the guard, `AGENTS.md` rule 14).
- [ ] Proptests in `room/wire/tests.rs`: every generated `ClientMsg` and
      `Frame` decodes to itself, and whatever decodes encodes back to the
      same bytes. The two seeded loops and the two fixed round-trip tests
      they replace are gone.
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
- Property: canonical bytes (generators as in step 5, arbitrary byte
  strings up to 600; properties: encode then decode is the identity on
  messages, and decode then encode on bytes that decode).

## Completion notes

*(Filled in by the session that completes the ticket.)*
