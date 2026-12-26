---
id: "2529"
title: "Several peers in one headless run: shuyi peers with network faults, a desync report, and MCP tools per peer"
type: feature
milestone: "Engine: networking"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["1140", "1133"]
nick_input: none
completed:
---

# 2529 — Several peers in one headless run

> **Unparked** (Nick, 2026-11-28, `docs/decisions.md`, *parity with the other engines is tier 2*): online play moves to tier 2, the work that brings Shuyi to parity with the other engines. It starts when every id in `blocked_by` is done.

## Context

Found by the 2026-10-20 comparison with Bevy 0.20, Godot 4.7, Unity 6
and Unreal 5.8. Each of the big three lets a developer run several
copies of a networked game at once, make the network worse on purpose,
and watch what happens:

- Godot 4.7: Debug > Customize Run Instances starts several copies,
  each with its own arguments; the debugger has a network profiler.
- Unity 6: Multiplayer Play Mode runs virtual players beside the
  editor
  (`docs.unity3d.com/Packages/com.unity.multiplayer.playmode@latest/`),
  and the Multiplayer Tools' network simulator adds delay and loss.
- Unreal 5.8: Play In Editor runs a server and several clients with
  network emulation (lag, loss); Gauntlet runs sessions of several
  processes; Networking Insights shows the traffic.

What Shuyi has today:

- The tool contract runs **one** game. `contract::session::Session`
  (`crates/cli/src/contract/session.rs`) is one game headless;
  `Headless<G>` drives one `Harness<G>`. ADR-0022 §3: "The MCP server
  (1133) keeps one between calls." No operation in `docs/contract.md`
  starts more than one game.
- `replay::first_difference` (`crates/cli/src/contract/replay.rs`)
  finds the first step where two runs' state hashes differ, for
  records. Nothing compares live peers.

What is planned:

- 2613 (unparked by Nick's decision of 2026-11-25, for the online
  example trails): `shuyi-net`, `Transport::stats()`, and
  `MemoryNetwork`; 2620 gives it seeded `Faults`, in per mille,
  replaceable between steps. Loss, reordering and duplicates touch
  `Unreliable` messages only. A delay, a stall (one direction of a link
  held for some steps) and a cut (the link closed under both ends) touch
  every message. 1140
  (done): `shuyi_net::lockstep::LockstepSession` with its handshake,
  desync detection and catch-up, on 2613's crate; its `hashes()` (the
  hash before the first command and after each, `replay::turns`' form),
  `played()` and `desync()` are what this ticket reads. Only Rust tests
  reach them.
- 2614 and 2615 (unparked with 2613): a server-authoritative tick
  `Room` with bots in empty seats, 2621's `RoomClient`, and a quick-play
  `Director`, all sans-IO over any `Transport`, with a state hash every
  15 steps checked by each client.
- 1145 (open): two Harness `hello-grid` games and a relay in one
  process, as a Rust integration test. ADR-0006's Consequences: "Two
  Harness games play a match against each other in CI."
- 1133: an MCP server over stdio whose session keeps "one headless
  game running".
- 1134 (done): the `shuyi-net` skill, `skills/shuyi-net/SKILL.md`,
  waits for this ticket and 1145 (its `waits_for`). 1140 (done) taught
  it `LockstepSession` and commit-reveal, but before this ticket an
  agent runs lockstep only from Rust tests.

So an agent asked for an online turn game cannot play both sides, cut a
link, or see a desync without writing Rust.

Why it matters:

- **The game first.** Visions of Shuyi's ticket 0053 (game#0053)
  decides whether it gets an online mode. If it does, ADR-0006 makes it
  lockstep plus a relay, and the first check of that mode is two copies
  playing each other over a bad network. This ticket makes that one
  command.
- **Other 2D games.** Any turn game played online (a card battle, a
  board game, tactics) gets the same check.
- **The end goal** (`docs/decisions.md`, 2026-10-19): the most
  AI-friendly 2D engine. An agent drives multiplayer through the same
  contract and MCP tools it already uses.

It is best done before 1145, so 1145's online mode and the `shuyi-net`
skill can use it, but either order works (the `hello-grid` bullet
below).

**What a bad network is, for these games.** Lockstep sends every message
on `Channel::Reliable` (both sends in
`crates/net/src/lockstep/exchange.rs`), and so do the rooms and their
clients. So `loss=20,reorder=10` plays a lockstep match exactly as a
delay alone, and an "ok" under it would say nothing about loss. What such
a link really has are stalls and cuts, with the catch-up after them.
`crates/net/tests/lockstep.rs` tests both, links a cut pair again after
each step, and found a real bug that way.

Amended 2026-12-22 (audit): the run injects stalls and cuts, says how many
happened, and its follow-up tickets are ordinary ones, not parked.

### The design, in short

- **A new operation, `peers`.** `run`'s answer is one game's
  (`RunOutput`), and each operation has one input and one answer
  schema (`contract::schemas()` pairs them per `Op`). So several peers
  are an operation of their own whose answer holds one `RunOutput` per
  peer. Whatever `run`'s answer carries (3040's log lines, 2356's
  command events), each peer's answer carries too.
- **`shuyi-cli` never depends on `shuyi-net`.** ADR-0009 §4: "No
  default crate depends on a module." The contract defines plain data
  (`NetConditions`, `NetStats`) and a trait, `Peers`. `shuyi-net`
  implements it behind its own `tools` feature (ADR-0009 §4: a part
  that pulls in a heavy layer sits behind the module's own feature), the
  way `hello-grid`'s `tools` feature pulls in `shuyi-cli` today
  (`examples/hello-grid/Cargo.toml`). A game turns `shuyi-net/tools` on
  only from its own `tools` feature, so `shuyi-cli` is never linked into
  a game's binary (ADR-0002 §1).
- **Peers run in rounds.** The peer whose step it is plays one key,
  one button group or one frame of waiting. Every other peer then runs
  as many frames with no input, and the network moves on that many
  steps. Peers stay within two frames of each other, and the same input
  gives the same answer every time.
- **A desync reuses `replay`'s form.** Each peer's turn hashes are
  compared with peer 0's over the turns both have applied (both lists
  cut to the shorter), by the comparison `replay::first_difference`
  makes. The answer names the peer, the first differing turn and both
  hashes.

## Nick input

None.

## Scope

**In:**
- **`replay::first_differing(a: &[String], b: &[String]) ->
  Option<Difference>`**, factored out of `replay::first_difference`,
  which calls it with each run's step hashes. Its tests stay as they
  are.
- **`crates/cli/src/contract/peers.rs`**, the operation:
  - `PeersInput { start: Vec<GameArg>, peers: u32, net: NetConditions,
    steps: Vec<PeerStep>, frames: u32 }`, with `serde(default)` and
    `deny_unknown_fields` as `RunInput` has. Every peer starts with the
    same `start` options.
  - `PeerStep { peer: u32, step: Step }` (`frame_png::Step`).
  - `NetConditions { seed: u64, delay: u16, stall: u16, stall_steps:
    u16, cut: u16, loss: u16, reorder: u16, duplicate: u16 }`. Every
    chance is per mille (0 to 1,000), as `Faults` has them: whole percent
    is too coarse for a cut, whose tests use 8 to 30 per mille a step,
    and two units in one struct would be a trap. `delay` and
    `stall_steps` are in frames (one network step a frame, at most 600);
    a `stall` above 0 with no `stall_steps` is refused. The default is a
    perfect network with seed 0. No floats.
  - `FaultCounts { stalls: u32, cuts: u32 }`: how many the network made.
    `MemoryNetwork` counts them (`stalls()`, `cuts()`, new).
  - `NetStats`: what 2613's `Transport::stats()` gives, each channel's
    counts among it, copied field by field into a contract type with
    `JsonSchema`. Whole numbers only.
  - `Seat { peer: u32, count: u32 }`: which peer a game is starting.
  - `PeersInput::check`: 2 to `MAX_PEERS` (8) peers, every step's
    `peer` below `peers`, every step passes `Step::check`, and `frames`
    at most `run::MAX_IDLE_FRAMES / peers`.
  - **From 2568 (done):** call
    `game::check_start(game.frame_options(), &input.start)` at the top
    of the `peers` operation, failing with `codes::WRONG_ARGUMENTS`, and
    keep `Host::start`'s call ahead of its peers path.
  - `PeersOutput { peers: Vec<PeerOutput>, faults: FaultCounts, desync:
    Option<Desync> }`;
    `PeerOutput { peer: u32, run: RunOutput, net: NetStats, turns: u32
    }`; `Desync { peer: u32, at: Difference }`, where `at.step` is the
    turn and `at.hashes` are peer 0's and that peer's, each as
    `StateHash`'s text (sixteen hex digits, as `ReplayStep::hash` has
    it).
- **The `Peers` trait**, in the same module, object-safe:
  - `count(&self) -> u32`;
  - `session(&self, peer: u32) -> &dyn Session` and
    `session_mut(&mut self, peer: u32) -> &mut dyn Session`;
  - `advance(&mut self, steps: u32)`: the network moves on;
  - `set_net(&mut self, net: &NetConditions) -> Result<(), String>`: new
    fault rates from the next step on;
  - `stats(&self, peer: u32) -> NetStats`, and `faults(&self) ->
    FaultCounts`;
  - `turn_hashes(&self, peer: u32) -> Vec<StateHash>`: the state's hash
    before the first command, then after each command, in
    `replay::turns`' form, so turn numbers match `shuyi replay`'s
    steps.
- **`GameTools::peers(&self, options: &[GameArg], count: u32, net:
  &NetConditions) -> Result<Box<dyn Peers>, String>`** in
  `crates/cli/src/game.rs`, defaulting to `unsupported("peers",
  "peers")`: "the game's tools don't offer peers (GameTools::peers)".
- **The driver**, three functions, so MCP reuses the first two:
  - `peers::play(peers: &mut dyn Peers, steps: &[PeerStep], frames:
    u32)`:
    - each step is cut into pieces: a `Keys` or `Pad` step token by
      token; a `Wait` into frames of `min(left, FRAME_DT)` as
      `Harness::wait` plays them (at least one frame); a step of any
      other kind (2356's command step, if it exists) whole;
    - each piece is one round: its peer plays it (`Session::play` of a
      one-step `Script`). The frames it took are that peer's
      `frame_count` after less before, never computed from the step.
      Every other peer idles that many frames (`Session::idle`), then
      `Peers::advance` by that many;
    - then `frames` rounds of one idle frame each and `advance(1)`;
  - `peers::compare(peers: &dyn Peers) -> (Option<Desync>,
    Vec<String>)`: each peer's turn hashes against peer 0's, by
    `first_differing` over both lists cut to the shorter. The first
    peer that differs is the desync. Its limits: "peer N is K turn(s)
    behind peer 0: the turns after T weren't compared";
  - `peers::peers(game: &dyn GameTools, input: &PeersInput) ->
    Answer<PeersOutput>`: checks the input, starts the peers, plays,
    compares. It is `ok` when there is no desync. Its limits: each
    peer's `run::limits_of`, prefixed `peer N: `; `compare`'s; always
    "the network is in memory: real sockets and their timing aren't
    tried"; and a rate that did nothing, so an `ok` never claims it:
    - `loss`, `reorder` or `duplicate` asked for, and no peer sent an
      `Unreliable` message: "loss, reorder and duplicate touch Unreliable
      messages only, and none was sent";
    - `stall` or `cut` asked for, and none happened: "no link was cut:
      play more frames, or another seed".
- **The CLI:** `shuyi peers <n> [--net
  seed=7,delay=3,stall=30,stall_steps=6,cut=8] [--peer <i>] [steps]
  [--frames N] [the game's options] [--json]`. `--peer i` sends the
  steps after it to peer `i` (peer 0 until the first one). `--net`
  takes any of `NetConditions`' fields, comma-separated, by the same
  names as in JSON; the usage says the chances are per mille.
  `peers::parse_args`, `peers::usage` and `peers::text` follow `run`'s
  (`crates/cli/src/contract/run.rs`), and the text says the stalls and
  cuts.
- **Problem codes** (2509 is an MVP ticket, so it is done first): the
  codes `run`'s and `playtest`'s sites have. A refused input
  (`PeersInput::check`, `parse_args`, a bad `--net`) is `SH0001`;
  `GameTools::peers` left at its default is `SH3001`; any other error
  of the game's is `SH3002`. A desync is a verdict (`ok: false`), not
  an error, and has no code.
- **Wiring:** `Op::Peers` (`peers`) in `Op::ALL`, `Op::name`,
  `Op::runs_the_game` and `contract::schemas()`; an arm in
  `contract::dispatch::dispatch`; `usage_of` and `answer`
  (`contract/cli.rs`); `flags.rs`; `description` and the access table in
  `mcp.rs`, and `mcp/outputs.rs`; the ops listed in
  `crates/cli/src/lib.rs`'s usage and in `contract.rs`'s module docs.
- **`FakePeers`** in `crates/cli/src/contract/fake.rs`: N
  `FakeSession`s, a count of network steps, and hashes the test sets.
- **The schemas:** `peers.input.json` and `peers.output.json`
  generated, and their line added to
  `crates/cli/schemas/versions.json` (`docs/contract.md`, *The
  schemas*). A new operation keeps `contract::VERSION` (ADR-0150).
- **`shuyi-net`'s `tools` feature** (`crates/net/Cargo.toml`: optional
  `shuyi-cli`, `shuyi-ui` and `shuyi-platform` with `harness`; a
  dev-dependency on `shuyi-ui` with `toy` for the integration test),
  with `shuyi_net::tools::MemoryPeers<G: GameData>`:
  - `MemoryPeers::start(count, net, peer, hashes)`, where `peer: impl
    Fn(Seat, MemoryEndpoint) -> Result<Headless<G>, String>` starts
    one peer's game with its transport (the game decides from the seat
    who hosts), and `hashes: impl Fn(&Harness<G>) -> Vec<StateHash>`
    reads the game's `LockstepSession` hashes (for example through
    `Harness::screen`);
  - it builds one `MemoryNetwork` from `NetConditions` (2620's fault
    settings) and implements `Peers` over it. Nothing in `tools` uses
    floats;
  - `advance` calls `MemoryNetwork::connect` after each step on every
    pair it linked at the start, and on no other: a cut pair stays cut
    until it is linked again, and `connect` does nothing to an open or a
    closed one;
  - `tools/layers.ron` (2015's `check-layers`): `shuyi-net`'s `engine`
    list gains `ui`, `platform` and `cli`;
  - `crates/net/README.md` names the feature.
- **Rooms in a run (2614, 2615).** Peers in one headless run may also
  be the `RoomClient`s (2621) of a tick game, with 2614's `Room` (or 2615's
  `Director`) on one more endpoint of the same `MemoryNetwork`, so an
  agent checks a room game such as trails (2789) the way it checks
  lockstep. The desync report reuses the room's hash check: each
  client's hash at every 15th step against the room's, compared with
  `replay::first_differing`, naming the peer and the first differing
  step. Rooms take a `delay` and a `stall`, and refuse a `cut` above 0,
  saying so: a cut client comes back as a new `RoomClient`
  (`crates/net/tests/rooms.rs`), which the game would have to make. The
  room's own tests cover cuts.
- **MCP, over 1133's session** (`shuyi mcp`; the last step, see *Size
  and the split*):
  - the `peers` operation is an MCP tool like every operation (1133),
    with no code of its own here;
  - `start` takes an optional `peers` (2 to 8) and `net`; with them the
    session holds the game's `Peers` instead of one `Session`. `reset`
    starts the same peers again with the same conditions;
  - `step`, `scene`, `frame_png` and `events` take an optional `peer`
    (0 when absent). `step` plays through `peers::play`, so every peer
    keeps up;
  - a new `net` tool: with a `NetConditions`, it changes the fault
    rates (`Peers::set_net`). Its `seed` must be the session's, since
    the faults' random stream keeps going; another seed is an error. It
    always answers the conditions, the stalls and cuts so far, each
    peer's `NetStats` and turns, and `peers::compare`'s desync if there
    is one;
  - on a session of one game, a `peer` other than 0 and the `net` tool
    answer an error that names `start`'s `peers`. MCP's refusals are
    `SH0001`.
- **`hello-grid`, in either order with 1145:** if 1145 is done (its
  online mode exists), `examples/hello-grid/src/tools.rs` offers
  `GameTools::peers` through `MemoryPeers`, its `tools` feature turns
  on `shuyi-net/tools`, and a CI test runs *the online check* on it. If
  1145 isn't done, 1145 does that.
- **The online check**, the one command a game with an online turn mode
  runs in CI (1145, 2550 and 2551 use it too): `cargo shuyi peers 2
  --net seed=N,delay=2,stall=30,stall_steps=6,cut=8 --peer 0 <steps>
  --peer 1 <steps> --frames 600 --json`, with steps that play a turn from
  each seat. It passes when the answer is `ok`, both peers have the same
  `turns`, above 0, and `faults.cuts` is at least 1. At 8 per mille a
  link is cut about 5 times in 600 steps (600 × 8 / 1,000 = 4.8); `N` is
  a seed that does. With no steps and no `--frames` the network hardly
  moves, and the check would prove nothing.
- **The `shuyi-net` skill. From 1134 (done):** drop 2529 from the
  `waits_for` of `skills/shuyi-net/SKILL.md` (`check-skills` fails on
  an id no longer in `tickets/open/`), and add a section on `peers`
  (`--net`, `--peer`, the desync answer, and the MCP tools if step 9
  keeps them) and `MemoryPeers`. If 1145 is done too, `waits_for` is
  then empty: drop it, and write the skill's worked example,
  `skills/shuyi-net/example-lockstep.ron` (beside 2855's
  `example.ron` for rooms; two `hello-grid` peers through
  `peers`, with seeded stalls and cuts, which CI's `skills` job runs). The
  runner, `crates/xtask/src/skills.rs`, makes a fresh `shuyi new` game
  for each example, and this one runs on `hello-grid`: give `Example`
  a field naming an example of the engine's to run in, in the same PR.
  If 1145 isn't done, 1145 writes it.
- **Docs:**
  - `docs/contract.md`: the `peers` row in *The operations*, the
    `peers` row in *What a game gives*, and a short *Peers* section
    (rounds, the network's faults, the desync, the limits, and the MCP
    tools if step 9 adds them);
  - the networking page the docs map names (`docs/README.md`): how a
    game offers peers, with `MemoryPeers`.
- **For the game:** additive. `GameTools` gains a defaulted method, so
  the game's tools still build. `Op` gains a variant and the `Op::ALL`
  slice an entry. **From 2086 (done):** `Op` is `#[non_exhaustive]`,
  so `Op::Peers` is no break. 2010 is done, and 2013 is an MVP ticket,
  so it comes first: the new public types follow 2013's ADR. The game's PR that moves the pin follows this one.
- **Size and the split:** the operation, its driver, the wiring and
  their tests are about 490 changed lines; `MemoryPeers` and its
  integration test about 220; the docs about 60; MCP about 150
  (estimated). With MCP that is more than one PR. So MCP is the last
  code step (step 9). It stays in this PR only if the diff, fixtures and
  snapshots aside, is under 600 changed lines when step 9 starts.
  Otherwise step 9 writes a follow-up ticket with the `write-ticket`
  skill instead: tier 2, `status: todo`, `blocked_by: ["2529"]`, never
  `Parked:` (nobody starts a parked ticket), holding the MCP bullets
  above. Agents can still run `peers` through MCP as an
  operation tool.

**Out (do not do):**
- Real sockets, the relay, the LAN, Steam and lobbies (1141–1145). A
  relay or a referee inside the run (1141, 1146) is 2550's, after
  this ticket.
- Tick games: rollback (1147) and command turns (2720) build their own
  sessions, and neither ticket adds them to `peers`. `peers` drives
  turn games' lockstep and 2614's tick rooms (In) only; another tick
  game in `peers` is a follow-up if a game asks.
- The `net` channel drawn in the debug view (round trip, loss, bytes
  per channel, the lockstep turn, hash agreement). It comes with the
  networking module, over 2315's debug view (1140 adds it).
- Several windows at once, or a local relay for them. 1145's
  in-process test covers loopback; windows on a running game are the
  editor's (2506) and `shuyi attach`'s (2521).
- More than 8 peers, and load tests: scale is 1150's research.
- Recording each peer's session (2518) or rewinding it (2357): a
  follow-up. Step 10 writes it with the `write-ticket` skill, an
  ordinary tier 2 ticket, blocked by this ticket and by whichever of
  2518 and 2357 is still open, and the completion notes name it.
- A template part with online play: 2551, after 1145. Until then a
  fresh `shuyi new` game offers no peers.
- Local multiplayer on one machine: input seats (2406, parked).

## Implementation steps

1. Read `crates/cli/src/contract.rs`, `contract/run.rs`,
   `contract/session.rs`, `contract/replay.rs`, `contract/cli.rs`,
   `contract/fake.rs`, `crates/cli/src/game.rs` and
   `crates/cli/src/frame_png.rs` (`Script`, `Step`), `docs/contract.md`
   (with 2509's problem codes), ADR-0022, ADR-0009 §4 and
   `tools/layers.ron`. Then read 1140's `crates/net` (`MemoryNetwork`,
   its faults and its step, `Transport::stats`, `LockstepSession` and
   its hashes) and 1133's MCP session.
2. Factor `replay::first_differing` out of `first_difference`.
3. Write `contract/peers.rs`: the types, `Peers`, `NetConditions`
   parsing, `PeersInput::check`, `play`, `compare`, `peers`, `text`,
   `usage`, `parse_args` and the problem codes, with unit tests over
   `FakePeers`.
4. Add `GameTools::peers`, `Op::Peers`, the CLI wiring and the usage
   lines.
5. Regenerate the schemas and add their line to `versions.json`.
6. Add `shuyi-net`'s `tools` feature, `MemoryPeers` and its line in
   `tools/layers.ron`, with the integration test below.
7. Do `hello-grid`'s part if 1145 is done, and the `shuyi-net` skill's
   part.
8. Write the docs.
9. Measure the diff, fixtures and snapshots aside. Under 600 changed
   lines: add `peers`, `net`, `peer` and `reset` to the MCP session and
   the `net` tool, with its scripted client test, and their lines in
   `docs/contract.md`'s *Peers* section. Otherwise write the follow-up
   ticket (*Size and the split*) and name it in the completion notes.
10. Write the follow-up for recording and rewinding each peer's
    session (*Out*), and name it in the completion notes.
11. Run the gates.

## Acceptance criteria

- [ ] `shuyi-cli` has no dependency on `shuyi-net`, not even an optional
      one: `cargo metadata` lists no `shuyi-net` among `shuyi-cli`'s
      dependencies.
- [ ] Two peers of the test game below, with `delay=3, stall=30,
      stall_steps=6, cut=8` and a seed that cuts, end with equal turn
      hashes. The answer is `ok`, its `faults` count at least one stall
      and one cut, and a second run gives the same JSON. With the
      catch-up in `lockstep/exchange.rs` turned off by hand, the test
      fails (a manual check, noted in the PR).
- [ ] `loss=200` alone on that game answers `ok` with the limit that no
      `Unreliable` message was sent.
- [ ] A desync forced on peer 1 at turn 3 answers `ok: false`, with
      `desync` naming peer 1, turn 3 and both hashes, equal to
      `replay::first_differing` over the two lists cut to the shorter.
- [ ] A peer one turn behind is no desync: the answer is `ok` and its
      limits say how far behind it is.
- [ ] After every round, every peer's `frame_count` is the same, and the
      network has advanced by the frames the round took (a `FakePeers`
      test).
- [ ] A game whose tools don't offer peers answers "the game's tools
      don't offer peers (GameTools::peers)" with code `SH3001`; one peer
      or an unknown `--net` field answers `SH0001`.
- [ ] `peers.input.json` and `peers.output.json` are checked in,
      `versions.json` has their line, and `cargo xtask contract`
      passes.
- [ ] `peers` is one of `shuyi mcp`'s tools, with its schemas.
- [ ] Either the MCP scripted client starts two peers, steps peer 1,
      reads peer 1's scene, sets `stall` with the `net` tool, and reads
      every peer's stats; or step 9 moved MCP out, and the follow-up
      ticket is in `tickets/open/`, `status: todo`, and named in the
      completion notes.
- [ ] If 1145 is done: *the online check* passes on `hello-grid` in CI.
- [ ] The test game's screen reacts to `Action::Confirm` and names no
      `Key`, `Chord` or `Button`; only the tests' Harness scripts name
      keys.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit:
  - `NetConditions` parsing: each field, an unknown field, a value that
    isn't a whole number, a chance over 1,000, a delay over 600, a
    `stall` with no `stall_steps`;
  - `parse_args`: `--peer` sends the steps after it to that peer;
  - `PeersInput::check`: 1 or 9 peers, a step for a peer that doesn't
    exist, too many frames;
  - `play` over `FakePeers`: a `Keys` step `"A B"` of peer 1 plays as
    two rounds; a wait plays one frame a round; frame counts stay
    equal; the network advances by the frames run;
  - `compare` over set hashes: equal, differing at turn 3, a peer
    behind;
  - the problem codes of a refused input and of a game with no peers;
  - `text` of an answer that agrees and of one with a desync.
- Property: for any `NetConditions` with a stall up to 100 and a cut up
  to 30 per mille, two peers of the test game agree at every turn both
  have applied, and every peer's frame count is equal after each round.
  A fixed case beside it asserts that a link was cut.
- Integration (`crates/net/tests/`, with the `tools` feature): a
  test-only lockstep game: one screen over the toy's `GameData`
  (`Game::new(shuyi_ui::toy::ctx(), Box::new(screen),
  GameHooks::default())`) that sends the next command of a small
  counter `TurnRules` through 1140's `LockstepSession` when
  `Action::Confirm` comes, played by `MemoryPeers`. A test-only start
  option breaks determinism on seat 1 at turn 3 for the desync test.
- Snapshot: the schemas test; the MCP client test, if step 9 keeps MCP
  here.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
