---
id: "1140"
title: "Networking, step 1: lockstep over TurnRules, with commit-reveal, on shuyi-net's transport"
type: feature
milestone: "Engine: networking"
tier: 2
model: opus-5.5 / gpt-6.1-sol
effort: xhigh
status: in-progress
blocked_by: ["2613", "2620"]
nick_input: none
completed:
---

# 1140 — Lockstep over TurnRules, on shuyi-net's transport

> **Unparked** (Nick, 2026-11-28, `docs/decisions.md`, *parity with the other engines is tier 2*): online play moves to tier 2, the work that brings Shuyi to parity with the other engines. It starts when every id in `blocked_by` is done.

## Context

ADR-0006 §1–§2 and §10. This is the first, cheap piece of networking.
It needs no real network and no server. It proves the determinism
contract: two copies of a turn-based game stay identical by sending only
commands, detect a desync by hash, and reconnect by replaying history.

It needs `TurnRules` (the game's ticket 1114), which is in this
repository (`crates/core/src/turn.rs`).

Nick's decision of 2026-11-25 (`docs/decisions.md`) unparked an online
example, trails, on real-time rooms (ADR-0155). That work needs the
transport half of this ticket and not lockstep, so the transport moved
to 2613: the crate `shuyi-net`, `Transport`, `PeerId`, `Channel`,
`NetEvent`, `NetStats` and `MemoryNetwork` are built there, and the
network's seeded faults in 2620. This ticket stays parked and keeps lockstep, its handshake,
commit-reveal, the messages' fuzz target and the debug channel, built
on 2613's crate.

## Nick input

None (technical). Scheduling: see above.

## Scope

**Estimated size:** about 3,000 lines (code 1,400, tests 1,200, docs 400).

**Split:** past 1,500 lines, split off steps 3 and 5 (commit-reveal and
the `net` debug channel) into a new ticket.

**Checked against the code (2026-12-13):**
- serde alone gives a command no bytes: the messages carry the game's
  command in RON (`ron`, which `shuyi-assets` and `shuyi-ui` already
  use), and their own fields beside it. ADR-0215 records it.
- 1116's tic-tac-toe lives in `shuyi-core`'s own tests
  (`crates/core/src/bots/tests.rs`), which no other crate reaches: the
  lockstep tests get a `TicTacToe` of their own behind `shuyi-net`'s
  `testing` feature, beside `room::testing::Dots`.
- `TurnRules` doesn't say whose turn it is: the session takes the game's
  `fn(&R) -> Seat`.
- A commitment hashed with FNV (`state_hash`'s) can be inverted: a
  commitment is SHA-256 (`sha2`, already in `Cargo.lock` through
  `shuyi-cli`), behind a `commit-reveal` feature, off by default
  (`AGENTS.md` rule 13).
- 2613's `NetStats` counts the whole transport (bytes and messages each
  way, lost, sent twice): no round trip, no channel, no peer, and
  `shuyi-net` has no clock for "a second". The `net` channel shows those
  totals; the round trip and the counts by peer and channel are a new
  ticket's.
- `changes.yml`'s `assets` doesn't count `crates/net/` yet: this ticket
  adds it.
- The stage screen of `hello-grid` plays no lockstep (that is a game's
  work), so the `hello-grid` test plays two `Stage`s in sessions in its
  `tests/it/`, not through the Harness's screens.
- 2854 (the book's online chapter) and 2855 (the skill's rooms) are
  open: the book has no online chapter to sit beside, and the skill
  gets lockstep alone.

**In:**
- A module `shuyi_net::lockstep` in 2613's crate `crates/net`. The
  lockstep messages need serde and RON, so add `serde` and `ron` to
  `shuyi-net`'s `outside` list in `tools/layers.ron` (2613 wrote it as
  `Only([])`); commit-reveal (`sha2`), the fuzz driver and the debug
  channel sit behind features of their own (below). No sockets in this
  ticket.
- **The transport is 2613's and 2620's** (both done before this
  ticket): `Transport`, `PeerId`, `Channel`, `NetEvent`, `NetStats`, and
  `MemoryNetwork` (2613) with `Faults` (2620: whole numbers, loss,
  duplicates and reordering in per-mille, delay in steps, replaceable
  between steps by `set_faults`). The
  lockstep session runs over any `Transport`; its tests use
  `MemoryNetwork`.
- **Lockstep:** `LockstepSession<R: TurnRules + Serialize>` has:
  - a handshake: each peer's `Made` from 2111, which holds the engine
    version, the game's stamp and `Bundle::fingerprint()`, compared
    with `Made::check` so a refusal names what differs; and the seed
    (`shuyi_core::Made`, done in 2111);
  - who may command when (the game says whose turn it is);
  - commands sent and applied in the same order on both sides;
  - a state hash before the first command and after each one, by
    `shuyi_core::state_hash` (ADR-0022 §4), the form `replay::turns`
    already gives, kept by the session and readable from it (2529
    reads them);
  - desync detection;
  - reconnect by replaying the history to a rejoining peer.
- **Commit-reveal (opt-in):** a helper for rolls that both peers
  contribute to, with a forfeit rule for a peer who doesn't reveal.
- Tests:
  - two toy games (tic-tac-toe from 1116) play over `MemoryNetwork`
    with faults and end identical;
  - a forced desync is reported with the first differing command;
  - a peer that disconnects and reconnects catches up;
  - **Either order with 2527:** if `shuyi_core::soak` exists, the toy
    game used here first passes `soak::play` over 20 seeds: the check
    on one machine that a game rebuilt from its saved history, as a
    reconnecting peer's is, plays on as the one never rebuilt does. If
    2527 isn't done, skip it.
- **Fuzzing the messages** (2020's harness): a driver in `shuyi-net`
  behind a `fuzz` feature, as `shuyi_assets::fuzz` does it. It decodes
  random bytes as every message the session reads from a peer: the
  handshake, a command, a state hash, the reconnect history. Add a
  target `fuzz/fuzz_targets/net_messages.rs` (`fuzz/Cargo.toml` gains
  `shuyi-net` by path, with `fuzz`) and a job leg in
  `.github/workflows/fuzz.yml` (`changes.yml`'s `assets` output counts
  `crates/net/`), and keep crash inputs in
  `crates/net/tests/fuzz-regressions/`, replayed by a stable test.
  **From 2020 (done):** the job is a matrix over the targets (add
  `net_messages` to its list and to the *Seed the corpus* step's cases),
  and `docs/formats.md`'s *Fuzzing* says what each target runs.

- Module duties (ADR-0009 §4): 2613 wrote the crate's metadata, README,
  catalog row and the `net` feature of the `shuyi` crate. Here: add
  lockstep to the README and to the metadata's `answers` (`online`,
  `lockstep`, whose status in `docs/modules.ron` becomes `ready`), and
  a `net` channel in the debug view (2315). The channel draws, so it sits behind `shuyi-net`'s own
  `debug` feature (an optional `shuyi-ui`). It shows each peer's round
  trip, loss and bytes a second per channel from `stats()`, the
  lockstep turn, whether the peers' hashes agree, and a desync banner
  (a `Note` label). **From 2315 (done):** add the channel here, with a
  `Channel` constant and a helper the game's screens call from
  `Screen::debug_draw` (ADR-0085 §10).
- **From 1134 (done):** drop 1140 from the `waits_for` of
  `skills/shuyi-net/SKILL.md` (`check-skills` fails on an id no longer
  in `tickets/open/`), and add to the skill what this ticket built:
  `LockstepSession` (the handshake, desync, reconnect) and
  commit-reveal, beside the rooms and quick play 2855 teaches there
  (`Transport` and `MemoryNetwork` are taught by 2855 too). Name the
  docs in words (a game reaches the engine's docs through its
  `AGENTS.md`, and `check-skills` fails a link that leaves the pack).
  Its worked example is not this ticket's: the later of 2529 and 1145
  writes it.
- **wasm32:** 2613 added `-p shuyi-net` to the wasm32 `cargo test` step
  of CI's `determinism` job, so the lockstep and message tests run
  there too. A test that needs threads or unwinding is ignored there,
  as in 2116's crates: `#[cfg_attr(target_os = "wasi", ignore = "…")]`.

**Out (do not do):**
- the transport and `MemoryNetwork` (2613, done first);
- real-time rooms on a server, bots and quick play (2614, 2615);
- real sockets (2616, 2617, 1142, 1143); the relay (1141);
- anything in our game (0053);
- lockstep over a tick game driven by commands, such as a real-time
  strategy game (the parked 2720, ADR-0015 §2). Keep the lockstep
  driver's turn exchange separate from `TurnRules`, so 2720 can reuse
  it for command turns;
- the tool contract driving several peers (`shuyi peers`, MCP tools per
  peer): 2529, over 2613's `MemoryNetwork` and this ticket's
  `LockstepSession`;
- building the check that machines of different kinds (x64, ARM64,
  wasm32) give the same hashes: 2116 built it, in CI's `test` job
  (x64, ARM64) and its `determinism` job (wasm32), and `shuyi-net`
  joined it in 2613. A lockstep test here runs
  both peers in one process;
- a typed refusal for a peer of another build: 2606 (parked, blocked
  by this ticket) adds `Refused` to `shuyi-net` and makes this
  handshake refuse such a peer with `Refused::OtherBuild { theirs }`.
  Here the handshake reports `Made::check`'s `Mismatch`, as above;
- voice chat (2910 researches it). **Either order with 2910:** if 2910
  is done, read its ADR and do any line it added to this scope for
  voice over the `Unreliable` channel; if not, nothing to do (2910
  builds on this ticket's `Transport`).

## Implementation steps

1. Read 2613's `crates/net` and ADR-0155; add `serde` to the crate and
   its `layers.ron` entry.
2. Write the lockstep session and its tests, with the soak if 2527 is
   done.
3. Write commit-reveal, with tests including the forfeit.
4. Write the messages' fuzz driver, target and kept inputs.
5. Add the `net` debug channel (ADR-0085).
6. Write lockstep's docs where the docs map (`docs/README.md`) puts
   them, beside 2854's online chapter. Lockstep between peers is for
   friends (ADR-0006 §4).
7. Update `skills/shuyi-net` (Scope).

## Acceptance criteria

- [ ] The property and integration tests above pass.
- [ ] A Harness test plays two copies of `hello-grid`'s `Stage` (a
      `TurnRules`) over `MemoryNetwork` with scripted commands and ends
      with equal hashes.
- [ ] Every file in `crates/net/tests/fuzz-regressions/` runs in `cargo
      test`, and `fuzz.yml` has the `net_messages` leg.
- [ ] The debug view has the `net` channel.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Property: lockstep under 2620's seeded faults (commands applied once
  and in order).
- Integration: toy and `hello-grid` lockstep, desync, reconnect.
- Fuzz: the kept inputs of the messages' driver, replayed on stable.

## Progress

- §0–§2: oriented, ticket checked against the code, estimate and split
  written, ADR-0215 reserved, peers told. Next: step 1 (serde and RON
  in `shuyi-net`, `layers.ron`).
- Steps 1–3: serde, RON and `sha2` in `shuyi-net` and `layers.ron`;
  `lockstep` (`Exchange`, `LockstepSession`, `wire`, `testing`),
  `reveal`, `debug` and the `fuzz` driver written; unit, doc and
  integration tests pass (the property test found a turn sent before its
  hello on a relinked pair: such a turn is now dropped). Next: step 4's
  fuzz target and kept inputs, then the `hello-grid` test.
- Step 4 and the `hello-grid` test: the `net_messages` target, its kept
  inputs and replay test, `fuzz.yml`'s leg, `changes.yml`, `formats.md`;
  `examples/hello-grid/tests/it/lockstep.rs` passes. Next: steps 6–7
  (README, ADR-0215, modules, the skill), then the API lists.

## Completion notes
