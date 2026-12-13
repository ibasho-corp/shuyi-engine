# ADR-0215: Lockstep: commands in RON, a hash after each, the history to a peer that comes back, and commit-reveal over SHA-256

- **Status:** Accepted
- **Date:** 2026-12-13
- **Related tickets:** 1140 (this), 2720 (lockstep for command sims, which
  reuses the turn exchange), 2529 (several peers in one run, which reads
  the hashes), 2606 (a typed refusal of another build)
- **Extends:** ADR-0006 §1–§2 and §4 (lockstep for turn games, its
  handshake, its desync and its commit-reveal, built)
- **Amends:** ADR-0155 §4 (`shuyi-net` depends on `serde`, `ron`, and
  behind features `sha2` and `shuyi-ui`, besides `shuyi-core`)
- **Governs:** `crates/net/src/lockstep.rs`, `crates/net/src/lockstep/`,
  `crates/net/src/fuzz.rs`

## Context

ADR-0006 put lockstep first among the sync models for turn games: peers
send only commands, compare a state hash, refuse another build at the
handshake, and catch a returning peer up by replaying the history; rolls
both peers make go through commit-reveal, and a peer that won't reveal
forfeits. ADR-0155 built the transport (`shuyi-net`, pure, depending on
`shuyi-core` alone) and rooms for tick games, and left lockstep to 1140.

What 1140 found when it was built:

- A turn game's command is its own type, and `TurnRules` asks nothing of
  it. Serde alone gives it no bytes, and the rooms' wire (written by
  hand, `room::wire`) only knows `TickInput`.
- `TurnRules` doesn't say whose turn it is. `Sides` (in `shuyi-core`'s
  `bots` feature) does, but a game may turn the bots off (ADR-0173).
- `state_hash` is FNV-1a: fine for a desync, which nobody forges, but a
  commitment hashed with it can be inverted or matched with another
  secret.
- The in-memory network links a cut pair again under the same ids, so a
  peer may send on a new link it takes for the old one, before its hello.

## Decision

### 1. Messages in RON

A lockstep message is one serde enum, `Message<C>` (`Hello`, `Turn`,
`Past`, `Parted`), written in RON with no spaces. The game's command is written as
its own serde type writes it, as a record of the game keeps it (a game's
records are RON already). A turn game sends a few messages a turn, so text
costs nothing that matters, and `ron` is in every game already through
`shuyi-assets`. Decoding never panics; RON stops a message nested past
128 levels. Both peers run one build (the handshake checks it), so a
change in `ron`'s output between its versions can't split a match. The
handshake's message keeps its fields in every `PROTOCOL`, so a peer of
another version reads why it is refused.

### 2. A hash after every command, one author per turn

- Each `Turn` carries its number, the seat that played it, the command and
  the state's hash after it (`state_hash`, ADR-0022 §4). Every peer keeps
  the hash before the first command and after each, the form
  `replay::turns` gives.
- The game says whose turn it is with a `fn(&R) -> Seat`, so lockstep
  doesn't need the bots. Only that seat's peer plays the next turn: a
  peer's own turns go as `Turn`, bound to the seat its hello took (one of
  another seat breaks the protocol), and the turns of a catch-up as
  `Past`, any seat's as the sender recorded them, up to the turn its
  hello said it had (its own seat's beyond; another seat's beyond is
  dropped, for that seat to send on its own link). `Past` is as long a
  name as `Turn`, so a turn that went live always fits a catch-up. A turn of the seat
  whose turn it isn't, one the rules here refuse, or a hash that differs
  is a desync at that turn. The end that finds it stops and sends `Parted` to
  every linked peer (one whose hello hasn't come yet reads it after this
  end's hello, sent when the link opened), so its peers stop at the same
  turn and both keep their record.
- Turns that come early wait (at most `MAX_AHEAD`, 1,024, past the next);
  one already played must agree with this end's hash.
- A command whose message could be longer than the transport carries, or
  than `MAX_TURN` (16 KiB) whatever the transport, is refused before it is
  applied (`CommandError::TooLarge`), so a move never reaches some peers
  and not others; a turn received longer than `MAX_TURN` breaks the
  protocol. Every end measures a turn alike: as it would send it again,
  its number, seat and hash at their largest (`Exchange::turn_len`), not
  by the bytes that came, which may be shorter (a raw string). A driver
  of the exchange checks its own command with `Exchange::admit` before
  applying it, and `Exchange::play` refuses, recording nothing, what
  `admit` refuses (`Unplayable`). Every peer holds every turn to the one bound, so whoever keeps
  a turn can send it again in a catch-up, on any transport that carries
  16 KiB: a transport lockstep runs on must. `Transport` gains a provided
  `max_message`, `None` by default; the in-memory network and the
  WebSocket client say theirs, and a limit stays the same while its
  transport lives. A command that doesn't encode is refused the same way
  (`CommandError::Unencodable`). A send that fails as too long anyway, on
  a transport that doesn't say, still stops the match.
- All messages go on the `Reliable` channel.

### 3. The handshake, and coming back

- Each end says `Hello` first on each link: its protocol, its build's
  `Made`, the match's seed and seats, its seat, how many commands it has
  played and the hash after them. Another protocol, build, seed or number
  of seats, or a seat that is this end's or none of the match's, stops the
  session with a `Refusal` naming what differs (`Made::check`'s parts for
  a build). Both ends check, so both say why.
- A peer that says it has played fewer commands is sent every one since,
  after its hash at that point is checked against this end's. A peer
  that comes back (a new link, its session kept) and one that starts
  afresh (a new session from the same rules) are caught up the same way.
- A newer hello for a seat a peer holds takes the seat, and the older
  link is closed: a peer that came back before its old link was seen to
  close.
- A send that finds a link's queue full closes that link, not the match:
  the peer comes back on a new link, and its hello brings it what it
  missed. An end stopped at a desync tells a peer that connects so (its
  hello, then `Parted`), so a peer cut off before it heard comes back to
  the stop.
- A turn from a peer whose hello hasn't passed is dropped, not a broken
  protocol: the catch-up after the handshake sends it again. (A cut pair
  linked again under the same ids sends such a turn, found by the
  property test.) A desync told by such a peer is dropped too: only a
  peer of the match stops it. Bytes from it that aren't a message close
  its link, not the match. A link whose hello passed and says hello
  again for another seat breaks the protocol.
- An end plays its own turns only once caught up: every other seat's
  hello has passed since it began (any seat may hold turns the others
  lack), and it has played every command a peer's hello said that peer
  had. A session started afresh in a match under way waits
  for its catch-up, rather than playing a first turn that parts from the
  match; one caught up plays on while a peer is away.

### 4. The turn exchange apart from the rules

`Exchange<C>` holds the handshake, the numbered turns, the waiting turns,
the hashes, the catch-up and the stop, and knows no rules: a driver hands
it the transport's events, takes each next turn, applies it, and hands
back the hash. `LockstepSession<R: TurnRules + Serialize>` is that driver
for turn games; 2720's for command sims is another.

### 5. Commit-reveal over SHA-256, the forfeit to the seat holding the roll

- A `Roll` of the match's seats: each seat commits, in seat order, then
  each reveals, in seat order; while a roll is open, the game's whose-turn
  is the roll's. The steps are the game's own commands, so they are in its
  record and in every peer's order.
- A commitment is SHA-256 of a word of its own, the seat and the 32-byte
  secret; the roll's seed is SHA-256 of a word of its own and every secret
  in seat order. `sha2` (MIT OR Apache-2.0) is already in the workspace
  through `shuyi-cli`.
- A secret that isn't its commitment's forfeits the roll at once. A seat
  that never reveals (or commits) forfeits when the game's wait is over
  (`Roll::forfeit`, a time or a player leaving, which the game decides):
  the seat the roll waits for, which is the one holding it up.
- The forfeit is the waiting end's to declare, not a command: the seat it
  names won't play one, and no other seat may play in its turn. The game
  ends the match on that end.
- A `Roll` read back (a saved game's state) is checked to be one its steps
  could have made (in seat order, every commitment before any secret,
  ending at its one cheat if any), so a damaged one can't reach a step
  out of bounds or name a forfeit no step made.
- The secret's bytes are the game's to draw: `shuyi-net` has no source of
  randomness.
- Behind the `commit-reveal` feature, off by default (`AGENTS.md`
  rule 13).

### 6. The debug view

The `net` channel (ADR-0085 §10) is `lockstep::debug`, behind `shuyi-net`'s
`debug` feature (an optional `shuyi-ui`), which the front door's `net`
feature turns on and a server leaves off. It shows the turn, the seat, the
peers, whether the hashes agree, `NetStats`' totals, and a banner when the
session stops.

## Consequences

- A turn game goes online between friends with its rules as they are: its
  state `Serialize`, its command serde, and a whose-turn function.
- `shuyi-net` now depends on `serde` and `ron`, which every game already
  has, and on `sha2` and `shuyi-ui` only behind their features.
- RON costs code, not bandwidth: measured on Hello, Grid's web build
  (2026-12-13, before `wasm-opt`), lockstep adds 201,324 bytes of `.wasm`
  over the in-memory network alone, about 159 KB of it RON's encoding and
  decoding of the messages (80 KB each way, monomorphized for the game's
  command), about 37 KB the session, about 6 KB the hash. Ticket 2644
  writes the messages in a binary form of the engine's own and keeps it
  if it is that much smaller, with this ADR's other choices unchanged.
- Lockstep's messages are untrusted bytes, fuzzed by the `net_messages`
  target (ADR-0172), their kept inputs replayed on stable.
- Every peer holds the seed and the whole state (ADR-0006 §4): a ranked
  game needs 1146's referee. Commit-reveal stops a peer choosing a roll,
  not one seeing what the state holds.
- The debug channel shows totals only: `NetStats` has no round trip and no
  counts by peer or channel (2613), which ticket 2643 adds.

## Alternatives considered

- **A binary format of our own for any serde type** (as `state_hash`'s
  form, with a reader): exact and compact, and far less code in a game
  than RON's (see Consequences), but a few hundred lines of serializer and
  deserializer to keep and fuzz. Left to 2644, measured against RON.
- **`postcard` or `bincode`:** a new outside crate in a pure module for
  the same job `ron` does.
- **A hash every N commands:** fewer bytes, but the desync is found up to
  N commands late and must be searched for; a turn game's commands are few.
- **`Sides` for whose turn:** ties lockstep to the bots' feature.
- **FNV-1a for commitments:** invertible; a peer could read another's
  secret from its commitment, or reveal a second secret that matches.
- **Refusing a turn before a hello as a broken protocol:** stops a match
  on a peer that came back, as the property test showed.
- **Stopping the match on a transport's full queue** (`SendError::Full`),
  as on any other failed send: a full queue is the link's, not the
  match's. That link is closed instead, and the peer comes back on a new
  one, whose hello brings it every turn it missed, the rest of a catch-up
  included. A message longer than the transport carries still stops the
  match: it would never go.
- **Who plays a turn proven by signatures:** lockstep between peers is for
  friends (ADR-0006 §4); a peer that lies in its catch-up is caught by the
  hashes only when its lie changes the state, and a referee (1146) is the
  answer for a game that can't trust its players.
