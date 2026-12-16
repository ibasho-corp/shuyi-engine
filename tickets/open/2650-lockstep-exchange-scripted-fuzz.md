---
id: "2650"
title: "Turn lockstep's one-message fuzz into a scripted fuzz of the Exchange, assert its invariants after every event, and fix heard never going down"
type: infra
milestone: After MVP
tier: 2
model: opus-5.5 / gpt-6.2-sol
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
`forget` (`exchange.rs:550`) never lowers it. One `Hello` with `have:
u32::MAX` keeps `caught_up()` (`exchange.rs:156-157`) false for the rest
of the match, even after that peer leaves. Lockstep is documented as for
friends (`crates/net/src/lockstep.rs:24`, ADR-0006 §4), so this is a
stated-trust gap, not a security bug, but a peer that leaves should take
its claim with it.

## Nick input

None.

## Scope

**In:**
- The fuzz bytes read as a script over a 3-seat turn game pre-played N
  turns: `Connected`, `Disconnected`, `Message(bytes)` and honest plays,
  with a `MemoryNetwork` step between.
- A fuzz-only `Exchange::check_invariants`, called after every event.
- `heard` recomputed from the peers still present, so a peer's claim
  goes with it.
- Script length 1 replays as the current `once`, so the kept
  regressions (`crates/net/tests/fuzz-regressions/`) still replay.

**Out (do not do):**
- The room wire (2648) and rollback (1147).
- Making lockstep safe against strangers.

**Estimated size:** about 900 lines (code 450, tests 350, docs 100).

## Implementation steps

1. In `crates/net/src/lockstep/exchange.rs`, keep each peer's `have` in
   a map by `Seat`; `heard` becomes the max over present peers; `forget`
   removes the peer's entry. Document it on `caught_up`.
2. Add `#[cfg(any(test, feature = "fuzz"))] pub fn check_invariants`:
   `hashes.len() == played.len() + 1`; `ahead` within `MAX_AHEAD`;
   distinct seats in `heard_from`; `played` append-only (compare with a
   copy kept by the driver); `stop` sticky once set.
3. In `crates/net/src/fuzz.rs`, add a script reader: the first byte picks
   N pre-played turns of a 3-seat turn game (a `testing` game; add one
   if only tic-tac-toe's 2 seats exist); each following chunk is an
   event. After each, call `check_invariants` on every end, and assert
   that honest ends share hash prefixes.
4. Keep `messages(input)` replaying a one-event script exactly as
   `once` did, so the three kept inputs still pass.
5. Add a 64-case proptest over the same script generator in
   `crates/net/tests/lockstep.rs`.

## Acceptance criteria

- [ ] After a peer whose `Hello` claimed `have: u32::MAX` disconnects,
      `caught_up()` becomes true once the others are caught up (fixed
      test).
- [ ] The fuzz target reads scripts and calls `check_invariants` after
      every event; the kept regressions still replay (the guard,
      `AGENTS.md` rule 14).
- [ ] A 64-case proptest over the script generator passes in `cargo
      test -p shuyi-net`.
- [ ] The completion notes have a `Behaviour:` line for `heard` and a
      `Guard:` line naming the fuzz target and the proptest.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and `shuyi-net`'s clippy and tests pass locally.

## Tests required

- Unit: the `have: u32::MAX` case.
- Property: the script proptest (generator: N in 0..8 pre-played turns,
  up to 32 events of the four kinds; property: the invariants hold and
  honest ends share hash prefixes; fixed inputs: the three kept
  regressions and the `u32::MAX` `Hello`).
- Fuzz: `net_messages` with scripts.

## Completion notes

*(Filled in by the session that completes the ticket.)*
