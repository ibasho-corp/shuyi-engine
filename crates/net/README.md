# shuyi-net

Carries a game's online play, without the sockets: rooms on a server for fixed-tick games, and
lockstep between peers for turn games. It has no rollback yet, no link between two players'
machines, and no lobbies, accounts or matchmaking by skill.

A game's online code talks through the `Transport` trait: it sends bytes to a peer on a
reliable channel (ordered and lossless, as a WebSocket is) or an
unreliable one, and polls for peers connected, messages and disconnects.
`MemoryNetwork` is a whole network in memory, for tests: endpoints in one
process, moved on one step at a time, so a test of online code needs no
socket and runs the same on every target, wasm32 included. Its `Faults`
lose, duplicate and reorder unreliable messages and delay every delivery,
drawn from one seed, so a test of online code under a bad network gives
the same deliveries in every run. It is the base of the rooms
of a game server, where the server broadcasts each step's inputs and
every client steps the same rules
([ADR-0155](../../docs/adr/0155-real-time-rooms-a-server-broadcasts-each-steps-inputs.md)).
It serves fixed-tick games. Its `room` module is that room's server
side: a `Room` seats players in a game's seats, rides the empty ones with
the game's bot, steps the real sim and writes each step's inputs for
every player, and `room::wire` is their bytes. `RoomClient` is the
client's side: it steps its own copy of the sim with those inputs behind a
jitter buffer, checks the room's hash and asks for a catch-up when its copy
differs. `RoomSession` is the player's whole side around it, the one type a
game's online screen holds: it greets the server, asks for a room, waits
when all are full, and sends the player's input. Its `director` module is quick play: a `Director` greets each
client, checks its build, seats each that asks to play in the room with
the most players that has a free seat, and opens rooms up to a cap, with
no lobby, account or name. The server around it is `shuyi-server`
(2616), which serves a director's rooms over WebSocket. Its `lockstep`
module plays a turn game between peers
([ADR-0215](../../docs/adr/0215-lockstep-turns-in-ron-a-hash-a-command-and-commit-reveal-over-sha-256.md),
its messages in a binary form of its own,
[ADR-0218](../../docs/adr/0218-lockstep-messages-in-a-binary-form.md)):
each runs the same `TurnRules` from the same seed and sends only its
commands, each with the state's hash after it, so a desync stops the
match at the first command whose result differs; its handshake refuses
another build, and a peer that comes back is sent the history. With the
`commit-reveal` feature, `lockstep::reveal` makes rolls no one peer
chooses. Rollback and a referee are parked (1146, 1147).

## What it is not for

- **Sockets.** The crate is pure: no I/O, no clock, no threads and no
  floats. A server's sockets are `shuyi-server`'s (2616), a native
  client's `shuyi-app`'s behind its `net` feature, which the front door's
  `shuyi::net::connect` adapts (2617), and the web's our own JS plugin's
  (1142).
- **A link between two players' machines, for lockstep.** Lockstep runs
  over any `Transport`; the links between two machines are the relay
  (1141) and LAN play (1143), both parked. `shuyi::net::connect` reaches a
  server, not a peer.
- **Strangers, or a ranked game, in lockstep.** Every peer holds the whole
  state and the seed (ADR-0006 §4): a ranked game needs a referee (1146,
  parked). Commit-reveal stops a peer choosing a roll, not one seeing what
  the state holds.
- **Matchmaking by skill, lobbies, invites and room codes.** The
  director seats strangers by free seats alone; accounts and ratings
  are 1148's, lobbies and invites 1145's, both parked.
- **Watching by choice, names and chat.** A room's only watchers are
  players waiting for the next round's seat, and it carries no text
  from players (ADR-0155 §6).
- **Sharing a transport between threads.** Nothing here is `Send`: a
  game's transport lives on its main thread.

## What it costs

- **Size**, measured on 2026-11-26 with Hello, Grid making a
  `MemoryNetwork` with faults, sending on both channels and
  disconnecting, release builds: **+29,301 bytes** of `.wasm` (3,928,020
  → 3,957,321), of which the faults are 18,064 (the same use of the
  fault-free network of 2613: 3,939,257). `MemoryNetwork::new()` builds
  the faults too: it is `with_faults(Faults::none())`. A game that
  doesn't turn the front door's `net` feature on builds none of it: no
  default feature reaches the crate.
- **Lockstep**, measured on 2026-12-13 with Hello, Grid making a
  `LockstepSession` of its stage over a `MemoryNetwork`, playing a
  command and reading its peer's, release builds before `wasm-opt`:
  **+77,965 bytes** of `.wasm` over the same game using the
  `MemoryNetwork` alone (4,778,922 → 4,856,887). Its messages are in a
  binary form of the crate's own (2644); in RON, as 1140 wrote them, the
  same game was +222,008 (5,000,930), so the form takes 144,043 bytes
  away. Of what is left, the session's own code is about 37 KB and the
  state's hash about 6 KB (1140's measure). Commit-reveal and the debug
  channel are features of their own, off unless named.
- **Dependencies:** `shuyi-core`, for the faults' `SimRng` and lockstep's
  `state_hash`; `serde`, which carries lockstep's messages and
  which every game has already through `shuyi-assets`; with the
  `commit-reveal` feature, `sha2` (MIT OR Apache-2.0); with `debug`, the
  engine's `shuyi-ui`, which the front door's `net` feature turns on.
- **The WebSocket client** behind `shuyi::net::connect`, on a desktop:
  measured on 2026-11-30 with snake calling `connect`, sending, polling
  and disconnecting, stripped release builds: **+1,607,168 bytes** on
  Windows GNU (5,102,592 → 6,709,760) and **+1,688,440** on Linux
  (5,411,928 → 7,100,368). It is `tungstenite` (MIT OR Apache-2.0),
  `rustls` (Apache-2.0 OR ISC OR MIT) over `ring` (Apache-2.0 AND ISC),
  and the system's roots through `rustls-native-certs` (Apache-2.0 OR
  ISC OR MIT, with `schannel`, `security-framework` or `openssl-probe`).
  The front door's `net` feature turns it on with `app`; a game that
  never calls `connect` links none of it.

- **The rooms** cost a game nothing until it builds one: `Room` is
  generic over the game's `RoomGame`, and runs on the server. A client,
  measured on 2026-11-27 with Hello, Grid building a `RoomClient<Dots>`,
  handing it a frame and calling each of its methods, release builds:
  **+19,299 bytes** of `.wasm` (4,038,862 → 4,058,161), `Dots`' own rules
  included, which a game's rules take the place of.
  `room::testing::Dots`, a test game, is behind the `testing` feature,
  off by default.
- **The director** runs on the server: a game's client builds none of
  it, only the handshake's messages in `room::wire`.

## How to start

Turn it on with the `shuyi` crate's `net` feature, or depend on
`shuyi-net` directly. Then test a game's online code on the in-memory
network:

```rust
use shuyi::net::{Channel, MemoryNetwork, NetEvent, Transport};

let mut net = MemoryNetwork::new();
let mut server = net.endpoint();
let mut client = net.endpoint();
net.connect(server.id(), client.id());
net.step();
assert_eq!(client.poll(), [NetEvent::Connected(server.id())]);

server
    .send(client.id(), Channel::Reliable, b"step 1")
    .expect("the client is linked");
net.step();
assert_eq!(
    client.poll(),
    [NetEvent::Message {
        peer: server.id(),
        channel: Channel::Reliable,
        bytes: b"step 1".to_vec(),
    }]
);
```

Then put it under a bad network: `MemoryNetwork::with_faults` loses,
duplicates and reorders `Unreliable` messages at chances per mille, and
delays every delivery by `delay_min` to `delay_max` steps. `Reliable`
messages are delayed but stay ordered and lossless, as over a WebSocket.
The same seed and the same sends give the same deliveries, on every
target:

```rust
use shuyi::net::{Channel, Faults, MemoryNetwork, Transport};

let faults = Faults::none()
    .with_seed(7)
    .with_loss(100) // 10 % of unreliable messages lost
    .with_duplicate(50)
    .with_reorder(50)
    .with_delay_min(1)
    .with_delay_max(4); // 1 to 4 steps
let mut net = MemoryNetwork::with_faults(faults);
let mut server = net.endpoint();
let mut client = net.endpoint();
net.connect(server.id(), client.id());
for step in 0..100u32 {
    let _ = client.send(server.id(), Channel::Unreliable, &step.to_le_bytes());
    net.step();
}
for _ in 0..4 {
    net.step();
}
let lost = client.stats().dropped();
assert!(lost > 0);
assert_eq!(server.stats().messages_in() + lost, 100 + client.stats().duplicated());
```

`set_faults` changes them between steps: a new seed starts the draws
afresh, the same seed keeps drawing where it was.

Code written against `impl Transport` runs unchanged over a real
backend. `shuyi::net::connect(url)` is the one a game ships with: a
`Box<dyn Transport>` to the server at a `ws://` or `wss://` URL, whose
one peer is the server, `PeerId(0)`. It returns at once; `Connected`
comes when the link opens, every message on `Reliable` (an `Unreliable`
send goes reliably too), and `Disconnected` ends it, `Refused` or
`TimedOut` when the connect failed (5 seconds). On a desktop an open link
whose server answers no ping for 10 seconds ends as `TimedOut` too; a web
page can't ping, so there only a room's client notices. On the web it is
`ConnectError::Unsupported` until 1142. `stats()` counts each end's bytes
and messages both ways, and the messages the faults lost (`dropped`) and sent twice (`duplicated`): in
all, and by peer and channel (`stats.peer(id)`, then `.channel(Channel::Reliable)`),
with each peer's last round trip (`RoundTrip`): in steps on the in-memory
network, in milliseconds from a WebSocket ping on a desktop client and on
the server, and none in a web page, which can't ping.

To put a tick game in a room, implement `room::RoomGame` for it: its
`TickSim`, its seats (at most 8), its steps a second, its longest round
and its pause between rounds, its number of actions (`ACTIONS`, 16 if
it doesn't say; the room drops any other id from a seat's input, and
repeats, before it steps and sends it), and its bot, a pure function of
the sim and the room's rng. A host steps the room at the game's rate and sends
each frame it writes to its peer on the `Reliable` channel:

```rust
use shuyi_net::PeerId;
use shuyi_net::room::testing::Dots; // the `testing` feature's game
use shuyi_net::room::wire::{ClientMsg, Frame};
use shuyi_net::room::{Joined, Outbox, Room};

let mut room = Room::new(Dots, 7);
assert_eq!(room.join(PeerId(1)), Ok(Joined::Seat(0)));
// What a peer sends, read with `ClientMsg::decode`.
room.receive(PeerId(1), ClientMsg::Alive);
let mut out = Outbox::new();
room.step(&mut out);
for (peer, frame) in &out.frames {
    let bytes = frame.encode(); // sent to `peer`
    assert_eq!(Frame::decode::<Dots>(&bytes).as_ref(), Ok(frame));
    assert_eq!(*peer, PeerId(1));
}
```

A peer the room lets go, silent for five seconds of steps, is in
`out.drop`, for the host to close. A round whose sim couldn't be hashed
ends as a draw and is in `out.failed`, for the host to log.

A game's screen plays in a server's room with a `RoomSession`. It hands it
the transport and the seat's input at the room's rate, `STEPS_PER_SECOND`
times a second, which isn't the screen's 60 ticks: `InputSteps`
(`shuyi::ui::tick`) gives one input for each step due. Then it draws the
state:

```rust
// Kept by the screen: `transport` from `shuyi::net::connect(url)`,
// `steps` an `InputSteps::new(Game::STEPS_PER_SECOND)`, and
// `session` a `RoomSession::new(game)`.
for seat_input in steps.update(input) {
    session.update(&mut *transport, &seat_input);
    play_sounds(session.events()); // this step's, each once
}
match session.state() {
    SessionState::Connecting | SessionState::Finding => {} // "Finding a room"
    SessionState::Riding { seat, .. } => {} // draw `session.sim()`, this seat "you"
    SessionState::Watching => {} // the same, until the next round
    SessionState::Busy { steps_left, .. } => {} // full: it asks again by itself
    SessionState::Refused(why) => {} // another build: playing needs an update
    SessionState::Lost(why) => {} // the last `session.sim()` is still there
    _ => {}
}
```

`roster()`, `wins()` and `last_winner()` are the room's seats, each one's
rounds won and how the last round ended. `warning()` is a sim that differs
from the server's too often, or has no hash, to show or log. A server that
sends nothing for the room's pause and 5 seconds of steps is
`Lost::Silent`, on every target, whether or not the transport noticed.
`leave()` gives the seat back to the bot. A session refused, lost or left is over: to
play again, open a new link and a new session. The screen calls
`steps.clear()` from its `covered`.

Inside it is a `RoomClient`, for a game that handles the messages itself:
it takes each frame's bytes as they arrive, its `advance` is called at the
room's rate too, never once a tick of the screen (the buffer would run
dry between steps), and the game sends what it gives, on the `Reliable`
channel. It starts stepping once 2 steps wait, and steps two at a time
while more than 2 wait. A hash that differs from the room's, or a step
missing, is `Advance::Resync`, and the catch-up the room sends back makes
it equal again. `events()` holds what the last `advance`'s steps did, so a
sound plays once. `Advance::Silent` says that no frame came for longer
than the room's pause explains.

A server runs quick play with a `Director` instead of one room: it hands
it every event its transport saw, steps it at the game's rate, sends each
frame it writes on the `Reliable` channel, then closes each peer in
`out.drop`:

```rust
use shuyi_net::director::{Director, DirectorConfig};
use shuyi_net::room::Outbox;

// At most 10 rooms, one kept warm with bots, as `DirectorConfig::new()`.
let config = DirectorConfig::new().with_rooms_max(10);
let mut director = Director::new(config, game, game.made(), seed);
loop {
    for event in transport.poll() {
        director.on_event(event);
    }
    let mut out = Outbox::new();
    director.step(&mut out); // once a step of the game's
    for (peer, frame) in &out.frames {
        let _ = transport.send(*peer, Channel::Reliable, &frame.encode());
    }
    for peer in &out.drop {
        transport.disconnect(*peer);
    }
}
```

A client greets it first, with `ClientMsg::hello(made)`, its build's
stamp. It is sent `Frame::Welcome`, or `Frame::Refused` with why (another
build, another protocol, or busy: every room is full). After the welcome,
`ClientMsg::Play` seats it, and the room's catch-up follows; `Leave` gives
the seat back to the bot, and `Play` again seats it anew. `RoomSession`
does all of it; `RoomClient` passes over the handshake's frames.

A turn game plays in lockstep with a `LockstepSession` on each peer: the
same rules from the same seed, a `Setup` naming the build's stamp, the
seed and this end's seat, and the game's whose-turn function. The peer
whose seat it is plays with `command`; every peer calls `update` once a
frame, which applies the others' commands in order. `my_turn` is true
only once the session has caught up: every other seat has greeted it,
and it has every command a peer said it had played, so a session started
afresh in a match under way waits for the history before it plays:

```rust
use shuyi_net::lockstep::testing::TicTacToe; // the `testing` feature's game
use shuyi_net::lockstep::{LockstepSession, Seat, Setup};

let setup = Setup::new(made, seed).with_seat(Seat(1));
let mut session = LockstepSession::new(TicTacToe::new(), setup, TicTacToe::whose_turn)?;
// Once a frame:
let events = session.update(&mut transport); // the peers' commands, applied
if session.my_turn() {
    session.command(&mut transport, square)?; // this end's, sent to them
}
if let Some(stop) = session.stop() {
    // a desync, a refused build or a broken peer: show it, keep the record
}
```

The rules are `Serialize` (for their hash) and their commands serde, as a
record already needs. `session.played()` and `session.hashes()` are the
record and its hashes, as `replay` gives them; `session.desync()` names
the first command whose result differs. A peer that comes back, on a new
link with its session kept or a new session from the same rules, is sent
every command it lacks. `lockstep::debug::net_gizmos`, called from a
screen's `debug_draw`, shows the match in the debug view's `net` channel:
the totals of the transport's `NetStats`, then each peer's round trip,
loss and bytes a second on each channel, from a `NetRates` the screen
samples with its clock (this crate keeps none).

For a roll no one peer chooses, a game's state holds a `reveal::Roll`
(the `commit-reveal` feature), its commands carry each seat's commitment
then its secret, and its whose-turn is the roll's while one is open. A
seat that won't reveal forfeits, when the game says its wait is over.

## Beside its alternatives

The other answer to *Online play* is none, the default. A game moves to
online play by keeping its rules deterministic, which every Shuyi game
already does, and sending inputs or commands through a `Transport`; it
writes no state codec. Moving back is turning the feature off. Rooms
serve a fixed-tick game from a server; lockstep plays a turn game between
peers, each holding the whole game. Rollback and a referee (parked) will
be other sync models over the same transport.
