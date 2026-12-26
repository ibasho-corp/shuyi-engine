---
id: "2789"
title: "trails-server: the example's room rules, its server binary, and Linux builds for x86_64 and Arm from CI"
type: feature
milestone: "Engine: examples"
model: opus-5.5 / gpt-6.1-sol
effort: high
status: done
blocked_by: ["2788", "2616"]
nick_input: none
completed: 2026-12-03
---

# 2789 — trails-server: the room rules, the binary and its Linux builds

## Context

Nick's decision of 2026-11-25 (`docs/decisions.md`) puts trails (2788)
online: rooms of eight seats, bots in the empty ones, players dropping
in and out, matched by a black-box director, hosted for free.

- **The engine half** is 2613–2616: `shuyi-net`'s `RoomGame` trait and
  sans-IO `Room` (2614), the quick-play `Director` (2615), and
  `shuyi-server` (2616), a headless **library** that serves a director's
  rooms over WebSocket (`/play`, `/healthz`, `/stats`) through
  `shuyi_server::run(config, game)`. ADR-0155 (2613) gives the sync
  model: the server steps the real `TickSim` and sends each step's
  inputs.
- **Each game owns its server binary.** So trails gives one:
  `trails-server`, which links trails' pure rules and `shuyi-server`,
  and never the window, audio or `shuyi-app`.
- **The free host** (2618) is Oracle Cloud's Always Free tier: an A1
  (Arm, `aarch64`) if Oracle has capacity, else an E2.1.Micro
  (`x86_64`, 1 GB). So the binary is built for both.
- **Nick's machine is Windows with the GNU toolchain**, so the Linux
  release binaries come from CI. GitHub's `ubuntu-24.04-arm` runners
  are free for public repositories, and `export.yml` already uses one
  (`linux-arm64`).
- `ci.yml` runs on pull requests and pushes to `main` only, not on
  tags.

2788's `Round` is the room's game: one step moves every rider one cell,
at 15 steps a second (2615: "trails runs 15 steps a second"), and
`bots::bot_input(&Round, seat, &mut SimRng)` is the bot.

**From 2788 (done):** `Round::new(&Arena, &Tuning, seed)` builds a
round from `Own`'s `arena` and `tuning` (`trails::own` reads and checks
them); `Round::riding(seat)` is `seat_alive`, and `Round::seed()` gives
back the seed a round was made with, for the room's bots' `SimRng`. A
`Round` never says `Event::RoundStart`: only `Offline` does. A bot keeps
straight on when that ties for the most room, and the RNG picks only
between tied turns (2788's completion notes).

## Nick input

None.

## Scope

**In:** in `examples/trails`.

- **Features** in `Cargo.toml`:
  - `room = ["shuyi/net"]`: the room rules (the `shuyi` front door's
    `net` feature, 2613);
  - `server = ["room", "dep:shuyi-server"]`, which never turns on
    `window`.
  - `default` stays `["window"]`; `room` and `server` are off in it.
- **`src/room.rs`** (behind `room`), pure: `pub struct Trails` (the
  arena and tuning, loaded once) and `impl RoomGame for Trails`, in the
  shape 2614 gives the trait:
  - `type Sim = Round`;
  - `SEATS = 8`;
  - `STEPS_PER_SECOND = 15`, `MAX_ROUND_STEPS = 2700` and
    `PAUSE_STEPS = 45`: consts, so a unit test checks each equals
    `tuning.ron`'s `moves_per_second`, `max_round_steps` and
    `pause_steps`, and fails naming the one that drifted;
  - `new_round(seed, round)` is `Round::new` from the arena, the tuning
    and the seed;
  - `round_winner` maps `Round::winner` onto 2614's `RoundEnd`
    (`Going`, `Won(seat)`, `Draw`);
  - `seat_alive` is whether that seat's rider still rides;
  - `bot_input` delegates to `bots::bot_input`;
  - `made()` is trails' `made()`, as snake's `lib.rs` builds one, so a
    client of another build is refused (2615's `OtherBuild`).
- **`src/bin/trails-server.rs`**, `[[bin]] required-features =
  ["server"]`:
  - `--config <path>` reads the server's settings as RON, in the type
    2616 gives (address, the director's caps, the limits; 2640 adds the
    TLS paths and the egress budget); with no `--config`, the dev default: `127.0.0.1:7777`,
    plain WebSocket, 2616's default caps;
  - it builds `Trails` from the embedded `files/` and calls
    `shuyi_server::run(config, Trails)`;
  - `--version` prints the `Made`.
- **`examples/trails/server.ron`**: the dev config, commented field by
  field. The production config is 2618's.
- **A dependency-tree test** (`tests/server_deps.rs`, or an xtask check
  if a test can't run `cargo tree`): `cargo tree -p trails
  --no-default-features --features server -e normal` lists no
  `macroquad`, `miniquad`, `shuyi-app`, `quad-snd` or `shuyi-sound-out`.
- **CI, in `ci.yml`, a job `trails-server`**, a matrix of
  `x86_64-unknown-linux-gnu` on `ubuntu-24.04` and
  `aarch64-unknown-linux-gnu` on `ubuntu-24.04-arm`:
  - `cargo build --release --locked -p trails --no-default-features
    --features server --bin trails-server`;
  - strips the binary, prints its size to the step summary;
  - uploads `trails-server-x86_64` and `trails-server-aarch64` as
    artifacts (2618 fetches them by artifact id);
  - runs on changes under `crates/net`, `crates/server`, `crates/core`
    and `examples/trails` (through `changes.yml`'s outputs), and joins
    `ci-result`'s needs;
  - `permissions: contents: read`, pinned actions, zizmor-clean.
- **A release workflow, `.github/workflows/trails-server-release.yml`**,
  on a pushed tag `trails-server-v*`: the same two builds, attached to a
  GitHub release of that tag. `contents: write` in that job only,
  `persist-credentials: false`, zizmor-clean. CI never deploys (2618:
  no SSH key goes into GitHub's secrets).
- **README**, a section "Run a server": `cargo run -p trails
  --no-default-features --features server --bin trails-server`, what it
  listens on, and that the online client is 2790's.
- `Book:` and `Skills:` lines in the completion notes (2854's chapter
  and 2855's skill teach this).

**Out (do not do):**
- The online client and its screens (2790).
- Deploying, the host, TLS certificates and the production config
  (2618).
- The load test at ten rooms (2791).
- Docker or other container images (a later ticket, if wanted).
- A change to trails' rules beyond what `RoomGame` needs: a rule change
  found here goes back to 2788's code with a test.

**Estimated size:** about 500 lines (code 200, tests 180, CI and data
120).

## Implementation steps

1. Read 2614's `RoomGame`, `Room` and wire, 2615's `Director`, 2616's
   `run` and its config type, and 2788's `Round`, `bots.rs` and
   `made()`.
2. The features and `src/room.rs`, with unit tests.
3. The binary, its `--config`, and `server.ron`.
4. The dependency-tree test.
5. The integration tests (below).
6. The CI job, the release workflow, zizmor.
7. The README section and the completion notes.

## Acceptance criteria

- [x] A `Room<Trails>` (2614) of eight bots plays 10 rounds with a
      golden hash in `tests/golden/room.ron`, and the rounds it plays
      are the ones `Round` plays from the same seeds.
- [x] An integration test starts `shuyi_server::run` on `127.0.0.1:0`
      with `Trails`, connects a WebSocket test client that sends
      `Hello` and `Play`, follows 300 steps through `RoomClient` (2621), and
      every hash the server sends matches the client's sim; it runs on
      Linux and on Windows GNU.
- [x] A client whose `Made` differs is refused with `OtherBuild`.
- [x] `cargo tree` of the server build lists no window, audio or
      `shuyi-app` crate.
- [x] CI builds and uploads both Linux artifacts on a pull request that
      touches `examples/trails`.
- [x] `cargo run -p trails` (the window) builds and plays as before.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`src/room.rs`): the step rate agrees with the tuning; a round
  from a seed equals `Round::new` from it; `bot_input` through the
  trait equals `bots::bot_input`.
- Golden: `tests/room.rs`, eight bots, 10 rounds.
- Integration: `tests/server.rs`, a WebSocket client against `run` on
  `127.0.0.1:0` (a dev-dependency on the WebSocket client crate 2616
  already uses, so no new crate enters the lock; name its license as
  2616 checked it).
- The dependency-tree check.

## Completion notes

**What was done.** Trails runs online from its own server binary.

- `examples/trails/Cargo.toml`: features `room = ["shuyi/net"]` and
  `server = ["room", "dep:shuyi-server"]`, both off by default (`default`
  stays `["window"]`); a `[[bin]] trails-server` with `required-features =
  ["server"]`.
- `src/room.rs`: `Trails` (the arena and the tuning) and `impl RoomGame for
  Trails`: `Sim = Round`, `SEATS = 8`, `STEPS_PER_SECOND = 15`,
  `MAX_ROUND_STEPS = 2700`, `PAUSE_STEPS = 45`, `new_round` is
  `Round::new`, `round_winner` maps `Round::winner` onto `RoundEnd`,
  `seat_alive` is `Round::riding`, `bot_input` is `bots::bot_input`,
  `made()` is `trails::made()`. `Trails::load()` builds it from the
  embedded files. Seven unit tests.
- `src/bin/trails-server.rs`: `--config <path>` (or `--config=<path>`)
  reads `ServerConfig`'s RON, none is the dev default
  (`ServerConfig::new()`: `127.0.0.1:7777`, plain WebSocket, the default
  caps); `--version` prints `trails-server <Made>`; `--help`. Its
  command line has two unit tests.
- `examples/trails/server.ron`: the dev default, every field commented;
  `tests/server.rs` checks it reads as `ServerConfig::new()`.
- Tests: `tests/room.rs` (golden `tests/golden/room.ron`, eight bots, ten
  rounds), `tests/server.rs` (a client follows 300 steps through
  `RoomClient`, every hash matching; another build refused with
  `OtherBuild`; `--version`), `tests/server_deps.rs` (`cargo tree`).
- CI: `ci.yml`'s job `trails-server`, a matrix of
  `x86_64-unknown-linux-gnu` on `ubuntu-24.04` and
  `aarch64-unknown-linux-gnu` on `ubuntu-24.04-arm`; it builds, strips,
  writes the size to the step summary, runs the binary, and uploads
  `trails-server-x86_64` and `trails-server-aarch64`; `changes.yml`'s
  output `trails_server` gates it; it joins `ci-result`, and has its row in
  `tools/ci-jobs.ron`. `.github/workflows/trails-server-release.yml`: a tag
  `trails-server-v*` builds the same two and attaches them, with
  `SHA256SUMS`, to that tag's release (`contents: write` in that job
  only, `persist-credentials: false`, no cache). zizmor and actionlint
  find nothing.
- `README.md`: a section *Run a server*, and the layout's new rows.
- The test client is `tokio-tungstenite` 0.30 (MIT, as 2616 checked it),
  with `tokio` (MIT) and `futures-util` (MIT OR Apache-2.0), dev-dependencies
  off the web and WASI: no crate entered the lock.

A room of bots from seed 1 plays the very rounds `Offline` plays from seed
1: the same winners after the same moves as `tests/golden/trails.ron`,
since both draw each round's seed and the bots' choices from one `SimRng`
in the same order.

**Deviations.**

- The ticket was 8 days old; checked against `main`: `RoomGame`'s shape,
  `ServerConfig::from_ron`, `RoomClient` and 2788's `Round::seed` are as
  it says. 2640 (TLS, the cost guard) is still open, so `--config` reads
  no TLS paths yet; they come with 2640's `ServerConfig`.
- `Trails::new` also refuses, at load, an arena of other than eight seats
  and a tuning whose `moves_per_second`, `max_round_steps` or
  `pause_steps` differs from the room's consts, naming each (`drift`), so
  a server never starts on drifted numbers; the unit test the ticket asks
  for checks the same function.
- The integration test starts the server as `Server::bind` then
  `Server::run` (`run`'s two halves) to learn the port of `127.0.0.1:0`
  and stop it without a signal. Besides the hashes `RoomClient` checks
  itself (no resync in 300 steps), the test compares the client's sim
  with each hash the room sent whenever the sim stands on that step. The
  player rides as the bot would, so its inputs go through the room.
- The golden check of "the rounds `Room` plays are the ones `Round`
  plays" runs a second room beside the first over a test game that keeps
  each step's inputs (`Logged`), and replays each round with `Round::new`
  from the room's seed: equal at every round's end.
- `tests/room.rs` is pure, so CI's `determinism` job runs it on wasm32
  too (`--test room` beside `--test golden`); it passed under wasmtime
  locally.
- `changes.yml`'s `trails_server` also counts the other engine crates the
  binary links (`shuyi`, `shuyi-assets`, `shuyi-embed`,
  `shuyi-embed-macros`, `shuyi-platform`, `shuyi-ui`), the root
  `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `ci.yml` and
  `changes.yml`, not only `crates/{net,server,core}` and
  `examples/trails`: a change to any of them can break the build.
- The CI job also runs what it built: `--version`, then the dev server's
  `/healthz` and `/stats`, then a SIGTERM.
- The release is made `--latest=false`, so the engine's own release stays
  the repository's latest; it carries a `SHA256SUMS`. It is published with
  its files in one `gh release create` (a draft until they are up), never
  replaced once published (a tag that has one fails the run; a draft this
  workflow left, written by `github-actions[bot]` and marked in its notes,
  is deleted by its id and published
  again; anyone else's draft fails the run), one run a tag at a time, and
  only while the tag still names the commit it built.
- `crates/xtask/src/gates.rs` lists the job as a CI-only gate, `trails
  server`, reading `changes.yml`'s `trails_server`.
- `default-run = "trails"`: with a second binary, `cargo run -p trails`
  could no longer pick one (`required-features` doesn't choose);
  `tests/server_deps.rs` checks the line stays.
- `shuyi-server`'s crate docs (*Not here*) now name trails' binary.
- `tools/imports.ron` allows `shuyi::net::room` and `shuyi_server` in the
  example's online files: no prelude of every game holds online play.
- `tests/server_deps.rs` names `shuyi-sound-out`, a crate of the sound
  replacement, so `tools/sound-parity/footprint.ron` gains the edit that
  takes that line out when the replacement is given up (ADR-0068).

**Size.** About 1,200 counted lines, against the 500 estimated: the tests
took twice their share. It would have split cleanly at the CI job and the
release workflow (about 200 lines).

Book: none, 2854 writes the book's chapter on online play, a game's server binary included.

Skills: none, 2855 teaches online tick games and a game's server feature in the skill pack.

Breaking: none. `trails` isn't published; `shuyi-server` changed only a doc comment.

Coordinated: no peers working this ticket's files; 3518 (outside modules) also edits `ci.yml`, in other hunks: either lands first.

Follow-ups: none
