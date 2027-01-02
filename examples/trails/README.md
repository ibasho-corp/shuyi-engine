# Trails

Shuyi Engine's light-trail arena, on the short path (`shuyi::prelude`,
`BasicGame` and `run_game`): eight riders on a grid of 64 × 36 cells, each
leaving a solid trail behind it. A rider that meets a wall, a trail (its
own too) or another rider's head crashes, two riders that take the same
cell or ride head on into each other both crash, and the last one riding
wins the round. You ride one of them against seven bots, round after
round: the arrow keys turn you, a turn straight back is ignored, and the
line over the arena counts each seat's wins. Between two rounds the arena
says who won, and three seconds later the next round starts on its own.
A title, the arena, and over it the engine's pause menu (Cancel). The
title's second line, *play online*, rides in a server's room with other
players (*Play online*, below).

A game that loses the window's focus waits in the pause menu
(`BasicGame::pause_on_focus_lost`), as it does back from a suspend. The
game itself keeps running (`BasicGame::background`), as a server's room
rides on without the player.

![Trails: a round starts, and the riders lay their trails across the arena](preview.png)

```
cargo run -p trails                  # from the repository's root
cargo shuyi run --watch              # from here: a number saved in files/tuning.ron shows
cargo shuyi web --release            # from this folder: the page in dist/web/
cargo test -p trails                 # the tests
```

Its own code is 1,870 lines without its tests and data (`cargo xtask
template-lines examples/trails`).

## Two speeds, one set of rules

The rules (`src/rules.rs`) come in two `TickSim`s:

- `Round` is one round, in which **each step moves every living rider one
  cell**. Online, a room on a server steps it 15 times a second (*Run a
  server*, below), and each client follows it (*Play online*, below).
- `Offline` plays rounds on one machine, stepped 60 times a second by the
  engine's `TickDriver`, which records each step's input (seat 0's, the
  player's) in a `TickRecord`. It latches the player's last turn between
  two moves, and every `60 / moves_per_second` steps fills the other seats
  with the bots' input and steps its `Round` once. It runs the pause
  between rounds and counts the wins.

The bots (`src/bots.rs`) are a pure function of the round and a seeded
`SimRng`: of a rider's three moves, those that are safe (a free cell no
other head could take this move), and of those the one with the most room,
counted by a flood fill of up to `bot_look` cells; straight on when it
ties for the most, a tied turn picked by the RNG, and now and then (one
move in a thousand of `bot_mistake_per_mille`) any safe one. Offline, the
RNG is `Offline`'s own, so a record of the player's steps alone replays the
whole game exactly (`cargo shuyi replay`, through `replay::ticks`).

## Run a server

Online, trails is a room of eight seats (`src/room.rs`, the feature
`room`): `Trails` is the same rules as a `RoomGame` of `shuyi-net`
(ADR-0155), its rounds `Round`s stepped 15 times a second, the bots
riding every seat no player holds, players dropping in and out. Its server
is a binary of its own, `trails-server` (the feature `server`), which
links the rules and `shuyi-server` and never the window, the audio or
`shuyi-app` (`tests/server_deps.rs` checks):

```
cargo run -p trails --no-default-features --features server --bin trails-server
```

It listens on `127.0.0.1:7777`, plain WebSocket: players on `/play`, and
`/healthz` and `/stats` (JSON counts) on the same port. A quick-play
director seats each player in a room with a free seat, opening rooms up to
its cap, and Ctrl-C stops it cleanly. `--config <file>` reads other
settings ([`server.ron`](server.ron) writes the dev default field by
field), and `--version` prints the build's stamp, which a client must
match: a client of another build is refused. The host it runs on is
ticket 2618's.

CI builds it for Linux on x86_64 and aarch64 (the `trails-server` job, its
artifacts `trails-server-x86_64` and `trails-server-aarch64`), and a tag
`trails-server-v*` attaches both to a GitHub release.

## Play online

*Play online* on the title asks the server for a room and takes a bot's
seat in it, or watches until the next round when no bot is alive. The
line over the arena counts the player's wins, then the other players',
then the bots', and a dark ring marks the player's own rider. Cancel asks
before it leaves, and a bot takes the seat back. The room never pauses:
behind another window the game rides on, but a browser stops a hidden
tab, and after five silent seconds the server gives its seat to a bot.

The server's address is the first of these that is a `ws://` or `wss://`
URL (`online::address`):

1. the launch's own: `--server <url>` on a desktop, `?server=<url>` in
   the page's address;
2. a `server.ron` read at run time and never packed into the game,
   `(server: "wss://…/play")`: beside the executable, or, for a page, the
   site's `../../trails/server.ron`;
3. `files/online.ron`, which names the server of *Run a server* on this
   machine.

One that isn't is passed over, with a line in the log. A page served over
`https://` may open `wss://` alone: when the address found is a `ws://`
one, the game says so and looks no further.

To try it here, start the server as *Run a server* says, then:

```
cargo run -p trails                                       # the server on this machine
cargo run -p trails -- --server ws://127.0.0.1:7777/play  # or any other
```

and for the web, serve `dist/web/` and open it with
`?server=ws://127.0.0.1:7777/play`.

It is the feature `online`, on by default with the window, and
`--no-default-features --features window` is the game without it. It adds
1,708,544 bytes to the stripped release build on Windows (7,325,184 to
9,033,728: the WebSocket client and its TLS) and 91,784 to the page's
`.wasm` (4,458,152 to 4,549,936), which uses the browser's own WebSocket.

## Its look

The arena's scene (`screens::Scene`) is plain data built from a `Round`:
its cells, its riders and each seat's colours. The skin paints it in
pictures of 6 × 6 pixels (`GlyphBuffer::add_sprite`), each cut from the
game's own white tile (`files/tile.png`, 12 × 6: a square, and a head
with its corners cut) and painted solid (`Paint::Solid`) in its seat's
colour from `files/palette.ron`; a trail is a darker shade of its rider's.
The arena is 384 × 216 pixels under the 16-pixel line of wins, inside the
400 × 240 frame.

## Layout

| Path | What |
| ---- | ---- |
| `src/rules.rs`, `src/rules/tests.rs` | The rules, pure (no I/O, no clock, no float): the arena, a `Round`, `Offline` and the game's numbers (`Tuning`) |
| `src/bots.rs`, `src/bots/tests.rs` | The bots, pure: the safe moves, the room a flood fill finds, the pick |
| `src/screens.rs` | The title, the arena with its line of wins and the end of a round; the scene and the skin |
| `src/online.rs`, `src/online/` | Online play (the feature `online`): the link to a room over the engine's `RoomSession`, the server's address (`address.rs`), its screen (`screen.rs`) and what the window's binary gives it (`launch.rs`) |
| `src/lib.rs` | The game on the short path: its files, its own part (the arena and the numbers) and its 50 × 15 console |
| `src/tools.rs`, `examples/tools.rs` | Its tools (`frame-png`, `lang-status`, and the tool contract's `check`, `run`, `scene`, `replay`), its look on a one-bit screen, and the tool program `shuyi` runs them in |
| `src/main.rs` | The binary (the default `window` feature) |
| `src/room.rs`, `src/room/tests.rs` | The room's rules, pure (the feature `room`): `Trails`, the rules as a `RoomGame` |
| `src/bin/trails-server.rs`, `server.ron` | The server's binary (the feature `server`) and its dev settings |
| `files/` | Embedded: the arena (`.map`), the game's numbers (`tuning.ron`), the tile, the keymap, the palette and its one-bit patterns, the server's address (`online.ron`), the English text, the two sounds (`.sfx.ron`) and the font atlas |
| `shuyi.ron` | The project file of the engine's tools |
| `long/` | A long run, `cargo shuyi bench --long`: rounds of bots and back to the title for a million frames, its heap and sounds kept flat |
| `tests/golden.rs`, `tests/golden/`, `tests/records/` | The golden tables: eight bots playing ten rounds, and the playthrough's record's hashes and outcome. It builds without the window (`--no-default-features`), so it runs under wasmtime too |
| `tests/room.rs`, `tests/golden/room.ron` | A room of eight bots playing ten rounds, each the round `Round` plays from the room's seed; pure, so it runs under wasmtime too |
| `tests/online.rs` | A director and three players over an in-memory network that loses and delays: every hash the server's, and a seat as its player comes, leaves and goes silent; pure |
| `tests/e2e.rs` | The window's own link riding 60 steps on a server at 127.0.0.1, in CI on Linux |
| `tests/server.rs`, `tests/server_deps.rs` | The server on 127.0.0.1 with a WebSocket client following 300 steps, another build refused; and its build's dependency tree |
| `tests/it/` | The playthrough through actions only, its record replayed, the pause menu and the lost focus, the screens through the scene and the state, the tool contract, the rules under random input, and pictures as snapshots |

## Its tools

From this folder, each with `--json` for an answer a program reads
([`docs/contract.md`](../../docs/contract.md)):

```
cargo shuyi check                                  # every error in files/
cargo shuyi check --target all                     # it fits each target shuyi.ron lists
cargo shuyi run --script "Enter Down" --frames 120
cargo shuyi scene --script "Enter" --frames 60     # the arena and the game: round, wins, riders
cargo shuyi replay tests/records/round-1.ron       # a round's record, step by step
cargo shuyi frame-png --preview                    # preview.png, from shuyi.ron's `preview`
```

## Targets

`shuyi.ron` lists the desktop, the web, the Steam Deck and the Playdate,
and `cargo shuyi check --target all` passes on each. Its console is 50 ×
15 cells, 400 × 240, the Playdate's screen. `files/keymap.ron` has a
table of buttons for the Playdate (the d-pad, A and B) and one for the
Deck, and `files/palette@onebit.ron` draws the player's rider solid
white, each bot's in a pattern of its own, on a black floor between grey
walls. It doesn't build for the Playdate yet: the short path has no
one-bit look and reads no pack there (ticket 3353).

## Art and licenses

Terminus Font 4.49.1 (the atlas in `files/font/`, copied from Snake's) is
under the SIL Open Font License 1.1: `files/font/Terminus-LICENSE.txt`.
Everything else here is the engine's own: the tile, the colours, and the
two sounds, written as a few numbers.
