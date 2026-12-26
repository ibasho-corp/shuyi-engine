---
id: "2650"
title: "Turn lockstep's one-message fuzz into a scripted fuzz of the Exchange, assert its invariants after every event, and let a seat's next hello replace what it claimed to have"
type: infra
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 2650 — Turn lockstep's one-message fuzz into a scripted fuzz of the Exchange

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (find all implicit invariants, prove them or find counterexamples).

`crates/net/src/fuzz.rs:41-73`: `once` builds a fresh 2-seat
`LockstepSession` of tic-tac-toe at turn 0 and sends one `Hello` plus one
fuzzed message. So the fuzzer never reaches the `Exchange`'s
history-dependent branches (`crates/net/src/lockstep/exchange.rs`): a
catch-up after played turns, a peer that leaves and comes back, a turn
past `MAX_AHEAD` (`exchange.rs:16`, `448`) after others.

**The counterexample (a trust gap, not a crash):** `greet`
(`exchange.rs:363-386`) sets `heard` to `max(heard, hello.have)`, and
nothing lowers it. One `Hello` with `have: u32::MAX` keeps `caught_up()`
(`exchange.rs:156-158`) false for the rest of the match, even after that
seat comes back with an honest `Hello`. Lockstep is documented as for
friends (`crates/net/src/lockstep.rs:24`, ADR-0006 §4), so this is a
stated-trust gap, not a security bug.

**The claim must outlive the link.** A `Hello` goes out on connecting,
and the `Past` turns only after the other end's `Hello` is read. So a
session that starts afresh can hear `have: 2`, then lose the link before
those turns come. If the claim left with the peer, that session would be
caught up at turn 0, play a new turn 1, and the match would stop at a
desync when the peer came back (ADR-0215 §3 forbids this). So a claim is
dropped only by the same seat's next `Hello`.

Amended 2026-12-22 (audit): a peer's claim no longer leaves with it (only
its seat's next hello replaces it), and the script can restart a session.

## Nick input

None.

## Scope

**In:**
- The fuzz bytes read as a script over a 3-seat turn game pre-played N
  turns: `Connected`, `Disconnected`, `Message(bytes)`, an honest play,
  and a restart (an end's session replaced by a fresh one), with a
  `MemoryNetwork` step between.
- A fuzz-only `Exchange::check_invariants`, called after every event.
- One claim per seat in place of `heard_from` and `heard`: the seat's
  next `Hello` replaces it, and a disconnect leaves it.
- Script length 1 replays as the current `once`, so the kept
  regressions (`crates/net/tests/fuzz-regressions/`) still replay.

**Out (do not do):**
- The room wire (2648) and rollback (1147).
- Making lockstep safe against strangers.

**Estimated size:** about 900 lines (code 450, tests 350, docs 100).

## Implementation steps

1. In `crates/net/src/lockstep/exchange.rs`, replace `heard_from` and
   `heard` with `claims: BTreeMap<Seat, u32>`. `greet` inserts or
   replaces `hello.seat`'s claim with `hello.have`; `forget` leaves the
   map alone. `caught_up()` is: every other seat has a claim, and
   `turn()` is at least every claim. Its doc says that a seat that lies
   and never comes back still holds the match.
2. Add `#[cfg(any(test, feature = "fuzz"))] pub fn check_invariants`:
   `hashes.len() == played.len() + 1`; `ahead` within `MAX_AHEAD`;
   `claims` holds only other seats of the match; `played` append-only
   (compare with a copy kept by the driver, reset by a restart); `stop`
   sticky once set.
3. In `crates/net/src/fuzz.rs`, add a script reader: the first byte picks
   N pre-played turns of a 3-seat turn game (a `testing` game; add one
   if only tic-tac-toe's 2 seats exist); each following chunk is an
   event. After each, call `check_invariants` on every end, and assert
   that honest ends share hash prefixes. An honest play happens only
   where `caught_up()` allows it.
4. Keep `messages(input)` replaying a one-event script exactly as
   `once` did, so the three kept inputs still pass.
5. Add a 64-case proptest over the same script generator in
   `crates/net/tests/lockstep.rs`.

## Acceptance criteria

- [ ] A seat that claimed `have: u32::MAX` and left still holds
      `caught_up()` false; when it greets again with a true `have`,
      `caught_up()` becomes true (fixed test).
- [ ] A session started afresh whose only peer said `have: 2`, the link
      cut before any `Past` arrived, is not caught up: `my_turn()` is
      false and `command` answers `Waiting`. After the pair is linked
      again, both ends have equal hashes (fixed test).
- [ ] With 3 seats: seat 1 greets having played a turn that is still on
      its way from seat 0 to this end, then seat 1 leaves. When the turn
      arrives, this end is caught up and plays on (fixed test).
- [ ] The fuzz target reads scripts and calls `check_invariants` after
      every event; the kept regressions still replay (the guard,
      `AGENTS.md` rule 14).
- [ ] A 64-case proptest over the script generator passes in `cargo
      test -p shuyi-net`.
- [ ] The completion notes have a `Behaviour:` line (a seat's next hello
      replaces its claim) and a `Guard:` line naming the fuzz target and
      the proptest.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and `shuyi-net`'s clippy and tests pass locally.

## Tests required

- Unit: the three fixed cases above.
- Property: the script proptest (generator: N in 0..8 pre-played turns,
  up to 32 events of the five kinds; property: the invariants hold and
  honest ends share hash prefixes; fixed inputs: the three kept
  regressions and scripts of the three fixed cases).
- Fuzz: `net_messages` with scripts.

## Completion notes

*(Filled in by the session that completes the ticket.)*
