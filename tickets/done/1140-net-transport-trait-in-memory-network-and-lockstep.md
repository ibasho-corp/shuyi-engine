---
id: "1140"
title: "Networking, step 1: lockstep over TurnRules, with commit-reveal, on shuyi-net's transport"
type: feature
milestone: "Engine: networking"
tier: 2
model: opus-5.5 / gpt-6.1-sol
effort: xhigh
status: done
blocked_by: ["2613", "2620"]
nick_input: none
completed: 2026-12-13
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
  totals; the round trip and the counts by peer and channel are 2643's.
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

- [x] The property and integration tests above pass.
- [x] A test in `hello-grid`'s Harness suite (`tests/it`) plays two
      copies of `hello-grid`'s `Stage` (a `TurnRules`) over
      `MemoryNetwork` with scripted commands and ends with equal hashes
      (its stage screen plays no lockstep: see *Checked against the
      code*).
- [x] Every file in `crates/net/tests/fuzz-regressions/` runs in `cargo
      test`, and `fuzz.yml` has the `net_messages` leg.
- [x] The debug view has the `net` channel.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Property: lockstep under 2620's seeded faults (commands applied once
  and in order).
- Integration: toy and `hello-grid` lockstep, desync, reconnect.
- Fuzz: the kept inputs of the messages' driver, replayed on stable.

## Completion notes

Done on 2026-12-13.

- **`shuyi_net::lockstep`** (ADR-0215): `LockstepSession<R: TurnRules +
  Serialize>` over any `Transport`, and under it `Exchange<C>`, the turn
  exchange that knows no rules, for 2720 to reuse. The handshake
  (`Hello`, `Setup::check`) refuses another protocol, build (`Made::check`'s
  parts, as `Refusal::Build`), seed, number of seats or seat, on both
  ends. Each `Turn` carries its seat, its command (in RON) and the state's
  hash after it; a turn of the wrong seat, one the rules refuse, or
  another hash stops both ends at that turn (`Stop::Desync`, the end that
  found it telling the others with `Parted`). A peer that comes back, its
  session kept or a new one, says how far it is and is sent every command
  since. `hashes()` holds the hash before the first command and after
  each, as `replay::turns` gives them.
- **Commit-reveal** (`lockstep::reveal`, the `commit-reveal` feature):
  `Roll`, `Secret`, `Commitment`, SHA-256 (`sha2`); a wrong secret
  forfeits at once, and a seat that never reveals forfeits when the game's
  wait is over (`Roll::forfeit`: the seat the roll waits for).
- **The `net` channel** (`lockstep::debug`, the `debug` feature, which
  the front door's `net` turns on): the turn and seat, the peers, whether
  the hashes agree, `NetStats`' totals, and a banner once stopped.
- **The fuzz target** `net_messages` (`shuyi_net::fuzz::messages`, the
  `fuzz` feature), its leg in `fuzz.yml`, its three kept inputs replayed by
  `tests/fuzz.rs`, and `changes.yml`'s `assets` counting `crates/net/`.
- **Tests:** unit tests of the handshake's refusals, the messages, the
  exchange's order, a broken peer and a desync told; integration tests in
  `crates/net/tests/lockstep.rs` (12 seeds of tic-tac-toe under every
  fault, a property test of every command applied once and in order, a
  forced desync on either end, a peer back with its session or afresh,
  another build refused); `examples/hello-grid/tests/it/lockstep.rs`.
- **Docs:** ADR-0215; the crate's README (what it is for and not, its
  cost, how to start); the `shuyi-net` skill teaches lockstep and
  commit-reveal; `docs/modules.ron` marks lockstep ready;
  `docs/formats.md` (*Untrusted files*, *Fuzzing*).

Deviations:

- The ticket was checked against the code before any (its *Checked
  against the code*): RON beside serde, a `TicTacToe` of lockstep's own,
  a whose-turn function, SHA-256 for commitments, the `net` channel's
  totals only, `changes.yml`, and the `hello-grid` test in its `tests/it`
  rather than through the stage screen.
- The property test found that the in-memory network links a cut pair
  again under the same ids, so a peer may send a turn on the new link
  before its hello. Such a turn is dropped, not a broken protocol: the
  catch-up after the handshake sends it again. The case is kept as a test
  (`a_turn_played_on_a_relinked_pair_before_its_hello_comes_again_by_the_catch_up`),
  which fails without the fix.
- The review (CodeRabbit) found five real flaws, fixed with a test each:
  a peer could play a live turn as another seat (live turns now go as
  `Turn`, bound to the sender's seat, and a catch-up's as `Past`); a
  session started afresh could play before its catch-up (`my_turn` and
  `command` now wait until caught up, `CommandError::Waiting`); a desync
  told by a link whose hello hadn't passed stopped the match, and a
  seated link could say hello for another seat; a `Roll` read back could
  panic in `reveal` (it is now checked as it is read); and a state that
  wouldn't hash after `apply` returned `Ok` (now
  `CommandError::Unhashable`). The test of the afresh session fails
  without its fix. A roll's forfeit stays the waiting end's to declare:
  ADR-0215 says why. Its second pass found four more, fixed with tests:
  a first turn now waits for every other seat's hello, not one; the
  turn exchange's docs say to take the next turns after each event; a
  `Roll` read back must have its steps in seat order and its cheats
  exactly the seats whose secret isn't their commitment's; and a link
  whose queue is full is closed for its peer to come back, rather than
  stopping the match. Its third pass found four more, fixed with tests:
  a catch-up carries another seat's turn only up to what its sender's
  hello announced; an end stopped at a desync tells a peer that comes
  back; `Past` (the catch-up's message) is as long as `Turn`, so a turn
  that went live always fits a catch-up; and a `Roll` read back ends at
  its one cheat. Later passes: a stopped match closes a full link it
  would tell, and a command longer than the transport carries is refused
  before it is applied (`CommandError::TooLarge`), for which `Transport`
  gains a provided `max_message` (`None` by default; `MemoryNetwork`'s and
  the WebSocket client's say theirs, fixed while the transport lives); a
  command that doesn't encode is refused the same way
  (`CommandError::Unencodable`); every turn is held to one bound,
  `MAX_TURN` (16 KiB), played or received, so a peer with a smaller
  transport can still send again any turn it keeps; and bytes that aren't
  a message from a link not yet of the match close that link, not the
  match. Every end measures a turn alike, as it would send it again
  (`Exchange::turn_len`), and a driver of the exchange checks its command
  with `Exchange::admit` before applying it (`play` refuses what `admit`
  refuses); a desync is told to every linked peer, one whose hello
  hasn't come yet too.
- CI's mutants found 39 the tests didn't kill, most in code only doc tests
  reached (cargo-mutants runs none): unit tests now cover the debug
  channel, the test game, the getters and each error's text, and the
  exchange's duplicates, forks, seat takeover and broadcast.
- The soak over 20 seeds was skipped: 2527 isn't done. 2527 now has the
  line to add it.
- RON costs code: measured on Hello, Grid's web build (release, before
  `wasm-opt`), lockstep adds 201,324 bytes of `.wasm` over the in-memory
  network alone, about 159 KB of it RON's encoding and decoding of the
  messages. 2644 tries a binary form of the engine's own, and keeps it if
  it takes at least 100 KB away.

Notes for Nick: `cargo shuyi modules` and `shuyi new` now list lockstep
as ready, but no link between two players' machines exists yet: the
relay (1141) and LAN play (1143) are parked, and the engine's WebSocket
client reaches a server, not a peer. Today lockstep plays in tests, over
the in-memory network.

Size: 5,086 counted lines, the session, its messages, their fuzz target and the tests that prove them couldn't land apart; commit-reveal and the `net` channel were finished and tested before the split point was measured, and the review's fixes and the tests CI's mutants asked for belong to the code they test.

Follow-ups: 2643, 2644

Behaviour: shuyi-cli: `shuyi modules` and `shuyi new`'s *online* question list lockstep as ready, no longer parked (1140, 1141).

Book: none, the book has no chapter on online play yet; 2854 writes it, and its part 10 now names lockstep as built.

Game: game#0053, the game's multiplayer decision, which reads what the engine's networking has built. No code of the game links `shuyi-net` (searched the game for `shuyi-net` and `lockstep`: its copy of this skill and its docs only); its copy of the skill pack takes the new `shuyi-net` skill at its next pin.

Coordinated: told the sessions of 2107, 2117, 2141, 2171, 2334, 2401,
2415, 3369, 3417, 3475 and 3771 which files this ticket writes; 2107, 2117,
2171, 2334 and 3417 answered, below.

Coordinated: 2117 (both edit `tools/unestimated-tickets.txt`, each removing its own id, and `tools/exhaustive.ron`, each under its own crate; whoever lands second keeps both changes)
Coordinated: 2107 (both edit `tools/layers.ron`, `docs/modules.ron`, `docs/modules.md`, `tools/exhaustive.ron`, `tools/unestimated-tickets.txt` and `Cargo.lock`, each its own entries; whoever lands second merges main and keeps both)
Coordinated: 2171 (both add to `tools/exhaustive.ron`, each under its own crate; whoever lands second keeps both)
Coordinated: 3417 (both edit `docs/formats.md`, different sections; #904 lands first and 1140 merges main after it)
Coordinated: 2334 (both edit `tools/exhaustive.ron` and `tools/unestimated-tickets.txt`, each its own lines; whoever lands second keeps both)
