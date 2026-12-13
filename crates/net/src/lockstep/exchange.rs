//! The turn exchange: lockstep without the rules.

use std::collections::{BTreeMap, BTreeSet};

use serde::Serialize;
use serde::de::DeserializeOwned;
use shuyi_core::StateHash;

use super::wire::Message;
use super::{Broken, Desync, Hello, Parted, Played, Seat, Setup, Stop, Unplayable, WireError};
use crate::transport::{Channel, NetEvent, PeerId, SendError, Transport};

/// The most turns a peer's message may run ahead of the next one this end
/// plays: one further is [`Broken::OutOfRange`], so what waits stays
/// bounded.
pub const MAX_AHEAD: u32 = 1_024;

/// The longest a turn's message may be, in bytes: 16 KiB. Every peer holds
/// every turn to it, played or received, so whoever keeps a turn can send
/// it again in a catch-up on any transport that carries 16 KiB.
pub const MAX_TURN: usize = 16 * 1024;

/// Lockstep's turn exchange, which knows no rules: it greets each peer and
/// checks its [`Hello`], numbers the commands played in one order, holds
/// a peer's turns until they are next, compares the hashes, catches a
/// peer up from the history, and stops at a desync.
///
/// [`LockstepSession`](super::LockstepSession) drives it over a game's
/// `TurnRules`; a driver of another kind of turn (a tick game's command
/// turns) drives it the same way:
///
/// 1. hand it one [`NetEvent`] of the transport ([`handle`](Self::handle));
/// 2. take each turn that is next ([`next_turn`](Self::next_turn)), apply it, and
///    hand back the hash after it ([`confirm`](Self::confirm)), or why it
///    couldn't be applied ([`part`](Self::part)), before the next event, so
///    the turns it holds ahead ([`MAX_AHEAD`]) move on with a long catch-up;
/// 3. check each of this end's own commands with [`admit`](Self::admit)
///    before applying it, then play it with [`play`](Self::play), which
///    refuses, recording nothing, a command `admit` refuses.
///
/// ```
/// use shuyi_core::{ContentHash, Made, StateHash};
/// use shuyi_net::lockstep::{Exchange, Played, Seat, Setup};
/// use shuyi_net::{MemoryNetwork, Transport};
///
/// let setup = Setup::new(Made::new("demo 1", ContentHash(0)), 1);
/// let mut net = MemoryNetwork::new();
/// let (mut a, mut b) = (net.endpoint(), net.endpoint());
/// let mut ours: Exchange<String> = Exchange::new(setup.clone(), StateHash(0));
/// let mut theirs: Exchange<String> = Exchange::new(setup.with_seat(Seat(1)), StateHash(0));
/// net.connect(a.id(), b.id());
/// for _ in 0..2 {
///     net.step();
///     a.poll().into_iter().for_each(|e| ours.handle(&mut a, e));
///     b.poll().into_iter().for_each(|e| theirs.handle(&mut b, e));
/// }
/// assert!(ours.ready() && theirs.ready());
///
/// ours.admit(&a, &"e4".to_owned())?; // before applying it
/// ours.play(&mut a, Played::new(Seat(0), "e4".to_owned(), StateHash(1)))?;
/// net.step();
/// b.poll().into_iter().for_each(|e| theirs.handle(&mut b, e));
/// let (from, turn) = theirs.next_turn().expect("turn 1 came");
/// assert_eq!((from, turn.command.as_str()), (a.id(), "e4"));
/// theirs.confirm(&mut b, from, turn, StateHash(1)); // the same hash
/// assert_eq!(theirs.hashes(), ours.hashes());
/// # Ok::<(), shuyi_net::lockstep::Unplayable>(())
/// ```
#[derive(Debug, Clone)]
pub struct Exchange<C> {
    setup: Setup,
    /// Each linked peer, and its seat once its hello passed.
    peers: BTreeMap<PeerId, Option<Seat>>,
    /// The commands played here, in order.
    played: Vec<Played<C>>,
    /// The state's hash before the first command and after each, here.
    hashes: Vec<StateHash>,
    /// The turns come and not yet played, each with the peer that sent it.
    ahead: BTreeMap<u32, (PeerId, Played<C>)>,
    /// How many commands each peer's last hello said it had played.
    announced: BTreeMap<PeerId, u32>,
    /// The seats whose hello has passed since this exchange began.
    heard_from: BTreeSet<Seat>,
    /// The most commands a peer's hello said it had played.
    heard: u32,
    stop: Option<Stop<C>>,
}

impl<C> Exchange<C>
where
    C: Serialize + DeserializeOwned + Clone,
{
    /// The exchange of an end of `setup`, whose state's hash before any
    /// command is `start`.
    pub fn new(setup: Setup, start: StateHash) -> Self {
        Self {
            setup,
            peers: BTreeMap::new(),
            played: Vec::new(),
            hashes: vec![start],
            ahead: BTreeMap::new(),
            announced: BTreeMap::new(),
            heard_from: BTreeSet::new(),
            heard: 0,
            stop: None,
        }
    }

    /// What this end plays.
    pub fn setup(&self) -> &Setup {
        &self.setup
    }

    /// How many commands have been played here.
    pub fn turn(&self) -> u32 {
        u32::try_from(self.played.len()).unwrap_or(u32::MAX)
    }

    /// The commands played here, in order.
    pub fn played(&self) -> &[Played<C>] {
        &self.played
    }

    /// The state's hash before the first command and after each, here:
    /// one more than the commands, as `replay::turns` gives them.
    pub fn hashes(&self) -> &[StateHash] {
        &self.hashes
    }

    /// Why it stopped, once it has.
    pub fn stop(&self) -> Option<&Stop<C>> {
        self.stop.as_ref()
    }

    /// Each peer whose hello passed, with its seat, by id.
    pub fn peers(&self) -> Vec<(PeerId, Seat)> {
        self.peers
            .iter()
            .filter_map(|(peer, seat)| seat.map(|seat| (*peer, seat)))
            .collect()
    }

    /// Whether every other seat of the match has a peer whose hello
    /// passed.
    pub fn ready(&self) -> bool {
        let seated = self.peers.values().flatten().count();
        seated + 1 >= usize::from(self.setup.seats())
    }

    /// Whether this end may play its own turns: every other seat's hello
    /// has passed since it began, and it has played every command a peer's
    /// hello said that peer had. A session that starts afresh in a match
    /// already under way waits for its catch-up from every seat, any of
    /// which may hold turns the others lack; one that has caught up plays
    /// on while a peer is away.
    pub fn caught_up(&self) -> bool {
        self.heard_from.len() + 1 >= usize::from(self.setup.seats()) && self.turn() >= self.heard
    }

    /// The length of a turn's message of `command`, at its longest (its
    /// number, seat and hash at their largest, so a command that fits once
    /// fits at any turn, from any seat, and in a catch-up: `Past` is as long
    /// as `Turn`), as this end would send it; or why the command doesn't
    /// encode. Every peer holds a turn to [`MAX_TURN`] by this length.
    pub fn turn_len(&self, command: &C) -> Result<usize, WireError> {
        Self::longest_turn(command).map(|bytes| bytes.len())
    }

    /// The bytes of a turn's message of `command`, at its longest.
    fn longest_turn(command: &C) -> Result<Vec<u8>, WireError> {
        let played = Played::new(Seat(u8::MAX), command.clone(), StateHash(u64::MAX));
        let turn = Message::Turn {
            turn: u32::MAX,
            played,
        };
        turn.encode()
    }

    /// Whether this end may play a turn of `command`: it encodes, its bytes
    /// decode again (a type that encodes but asks to read any value, an
    /// untagged enum, doesn't), and its message
    /// ([`turn_len`](Self::turn_len)) is no longer than `transport` carries
    /// ([`Transport::max_message`]), nor than [`MAX_TURN`]. A driver checks
    /// before it applies the command, so a command its peers couldn't read
    /// is applied nowhere.
    pub fn admit<T: Transport + ?Sized>(
        &self,
        transport: &T,
        command: &C,
    ) -> Result<(), Unplayable> {
        let bytes = Self::longest_turn(command).map_err(Unplayable::Unencodable)?;
        Message::<C>::decode(&bytes).map_err(Unplayable::Unencodable)?;
        let len = bytes.len();
        let max = transport
            .max_message()
            .map_or(MAX_TURN, |max| max.min(MAX_TURN));
        if len > max {
            return Err(Unplayable::TooLarge { len, max });
        }
        Ok(())
    }

    /// What this end says first on a link, now.
    pub fn hello(&self) -> Hello {
        Hello::new(&self.setup, self.turn(), self.last_hash())
    }

    /// Takes one event of the transport's: greets a peer that connected,
    /// forgets one gone, and reads a message (a hello, a turn, a desync
    /// told). Once stopped, it reads nothing; stopped at a desync, it tells
    /// a peer that connects so (its hello, then the desync), as a peer cut
    /// off before it heard comes back on a new link.
    pub fn handle<T: Transport + ?Sized>(&mut self, transport: &mut T, event: NetEvent) {
        if let Some(stop) = &self.stop {
            if let (NetEvent::Connected(peer), Stop::Desync(desync)) = (&event, stop) {
                let parted = Message::<C>::Parted { turn: desync.turn };
                for message in [Message::Hello(self.hello()), parted] {
                    let Ok(bytes) = message.encode() else {
                        continue;
                    };
                    // A full link is closed, for the peer to come back.
                    if let Err(SendError::Full { .. }) =
                        transport.send(*peer, Channel::Reliable, &bytes)
                    {
                        transport.disconnect(*peer);
                        break;
                    }
                }
            }
            return;
        }
        match event {
            NetEvent::Connected(peer) => {
                self.announced.remove(&peer);
                self.peers.insert(peer, None);
                let hello = Message::<C>::Hello(self.hello());
                self.send(transport, peer, &hello);
            }
            NetEvent::Disconnected { peer, .. } => self.forget(peer),
            NetEvent::Message { peer, bytes, .. } => self.receive(transport, peer, &bytes),
        }
    }

    /// The next turn to play, with the peer that sent it, once it has
    /// come. Its caller applies it, then calls [`confirm`](Self::confirm)
    /// or [`part`](Self::part). `None` once stopped.
    pub fn next_turn(&mut self) -> Option<(PeerId, Played<C>)> {
        if self.stop.is_some() {
            return None;
        }
        let next = self.turn().checked_add(1)?;
        self.ahead.remove(&next)
    }

    /// Records the turn [`next_turn`](Self::next_turn) gave, applied here to a state
    /// of hash `ours`; a hash other than the peer's stops at a desync.
    pub fn confirm<T: Transport + ?Sized>(
        &mut self,
        transport: &mut T,
        peer: PeerId,
        played: Played<C>,
        ours: StateHash,
    ) {
        let theirs = played.hash;
        let command = (ours != theirs).then(|| played.command.clone());
        self.played
            .push(Played::new(played.seat, played.command, ours));
        self.hashes.push(ours);
        if let Some(command) = command {
            let turn = self.turn();
            let parted = Parted::Hashes { ours, theirs };
            self.desync(transport, peer, turn, Some(command), parted);
        }
    }

    /// Stops at a desync: the turn [`next_turn`](Self::next_turn) gave couldn't be
    /// applied here, as `parted` says. It isn't recorded.
    pub fn part<T: Transport + ?Sized>(
        &mut self,
        transport: &mut T,
        peer: PeerId,
        played: Played<C>,
        parted: Parted,
    ) {
        let turn = self.turn().saturating_add(1);
        self.desync(transport, peer, turn, Some(played.command), parted);
    }

    /// Plays this end's own turn, applied here to a state of hash
    /// `played.hash`: records it and sends it to every peer whose hello
    /// passed (a peer that comes later is caught up). A peer's turn of the
    /// same number with another result stops at a desync. Does nothing
    /// once stopped. A command [`admit`](Self::admit) refuses is refused
    /// here too, and nothing recorded or sent.
    pub fn play<T: Transport + ?Sized>(
        &mut self,
        transport: &mut T,
        played: Played<C>,
    ) -> Result<(), Unplayable> {
        if self.stop.is_some() {
            return Ok(());
        }
        self.admit(transport, &played.command)?;
        let ours = played.hash;
        self.played.push(played.clone());
        self.hashes.push(ours);
        let turn = self.turn();
        if let Some((peer, theirs)) = self.ahead.remove(&turn)
            && (theirs.hash != ours || theirs.seat != played.seat)
        {
            let parted = Parted::Hashes {
                ours,
                theirs: theirs.hash,
            };
            self.desync(transport, peer, turn, Some(played.command), parted);
            return Ok(());
        }
        self.broadcast(transport, &Message::Turn { turn, played });
        Ok(())
    }

    /// Stops with `stop`, unless already stopped: nothing more is sent or
    /// played.
    pub fn halt(&mut self, stop: Stop<C>) {
        self.stop.get_or_insert(stop);
    }

    /// Reads one message of `peer`'s.
    fn receive<T: Transport + ?Sized>(&mut self, transport: &mut T, peer: PeerId, bytes: &[u8]) {
        let message = match Message::<C>::decode(bytes) {
            Ok(message) => message,
            // A link not yet of the match is closed: it breaks no match.
            Err(_) if self.seat_of(peer).is_none() => {
                self.forget(peer);
                return transport.disconnect(peer);
            }
            Err(error) => return self.broken(transport, peer, Broken::Wire(error)),
        };
        self.peers.entry(peer).or_insert(None);
        match message {
            Message::Hello(hello) => self.greet(transport, peer, &hello),
            Message::Turn { turn, played } => self.take(transport, peer, turn, played, true),
            Message::Past { turn, played } => self.take(transport, peer, turn, played, false),
            // Only a peer of the match stops it: one whose hello passed.
            Message::Parted { turn } if self.seat_of(peer).is_some() => {
                let command = self.command_at(turn);
                self.halt(Stop::Desync(Desync {
                    turn,
                    command,
                    peer,
                    parted: Parted::Told,
                }));
            }
            Message::Parted { .. } => {}
        }
    }

    /// Checks `peer`'s hello: refused, it stops; a link that holds a seat
    /// already and claims another breaks the protocol. Passed, the peer
    /// takes its seat (from a peer gone that held it, whose link is
    /// closed), its record is checked against this one where both have
    /// played, and it is sent every command it lacks.
    fn greet<T: Transport + ?Sized>(&mut self, transport: &mut T, peer: PeerId, hello: &Hello) {
        if let Err(why) = self.setup.check(hello) {
            self.forget(peer);
            transport.disconnect(peer);
            return self.halt(Stop::Refused { peer, why });
        }
        if self.seat_of(peer).is_some_and(|seat| seat != hello.seat) {
            let why = Broken::OtherSeat { seat: hello.seat };
            return self.broken(transport, peer, why);
        }
        let stale: Vec<PeerId> = self
            .peers
            .iter()
            .filter(|(other, seat)| **other != peer && **seat == Some(hello.seat))
            .map(|(other, _)| *other)
            .collect();
        for old in stale {
            self.forget(old);
            transport.disconnect(old);
        }
        self.peers.insert(peer, Some(hello.seat));
        self.announced.insert(peer, hello.have);
        self.heard_from.insert(hello.seat);
        self.heard = self.heard.max(hello.have);
        // A peer further on sends this end what it lacks, when it reads
        // this end's hello.
        let Some(&ours) = self.hashes.get(index(hello.have)) else {
            return;
        };
        if ours != hello.hash {
            let command = self.command_at(hello.have);
            let parted = Parted::Hashes {
                ours,
                theirs: hello.hash,
            };
            return self.desync(transport, peer, hello.have, command, parted);
        }
        for turn in hello.have.saturating_add(1)..=self.turn() {
            let played = self.played[index(turn) - 1].clone();
            if !self.send(transport, peer, &Message::Past { turn, played }) {
                return;
            }
        }
    }

    /// Takes `peer`'s turn `turn`, its own when `live`, else one of a
    /// catch-up: one played here already must agree with this end's hash;
    /// a later one waits for its turn. A live turn of a seat that isn't
    /// the peer's breaks the protocol; a catch-up's turn of another seat
    /// past what the peer's hello said it had is dropped (that seat sends
    /// it on its own link). One from a peer whose hello hasn't
    /// passed is dropped: a peer that came back on a link it took for the
    /// old one sends before its hello, and the catch-up after the handshake
    /// sends it again.
    fn take<T: Transport + ?Sized>(
        &mut self,
        transport: &mut T,
        peer: PeerId,
        turn: u32,
        played: Played<C>,
        live: bool,
    ) {
        let Some(seat) = self.seat_of(peer) else {
            return;
        };
        if live && played.seat != seat {
            let why = Broken::OtherSeat { seat: played.seat };
            return self.broken(transport, peer, why);
        }
        // Held to the bound as this end would send it again: the bytes
        // that came may be shorter (a raw string) than their re-encoding.
        match self.turn_len(&played.command) {
            Ok(len) if len > MAX_TURN => {
                return self.broken(transport, peer, Broken::TooLong { len });
            }
            Err(error) => return self.broken(transport, peer, Broken::Wire(error)),
            Ok(_) => {}
        }
        // A catch-up carries the turns the sender's hello said it had, and
        // its own since: another seat's later turn comes from that seat.
        let announced = self.announced.get(&peer).copied().unwrap_or(0);
        if !live && played.seat != seat && turn > announced {
            return;
        }
        let next = self.turn().saturating_add(1);
        if turn == 0 || turn.saturating_sub(next) >= MAX_AHEAD {
            return self.broken(transport, peer, Broken::OutOfRange { turn });
        }
        if turn < next {
            let ours = self.hashes[index(turn)];
            if ours != played.hash {
                let parted = Parted::Hashes {
                    ours,
                    theirs: played.hash,
                };
                self.desync(transport, peer, turn, Some(played.command), parted);
            }
            return;
        }
        match self.ahead.get(&turn) {
            Some((_, held)) if held.hash != played.hash || held.seat != played.seat => {
                let parted = Parted::Hashes {
                    ours: held.hash,
                    theirs: played.hash,
                };
                self.desync(transport, peer, turn, Some(played.command), parted);
            }
            Some(_) => {}
            None => {
                self.ahead.insert(turn, (peer, played));
            }
        }
    }

    /// Stops at a desync with `peer` at `turn`, and tells every linked
    /// peer, those whose hello hasn't come yet too: this end's hello went
    /// to each when its link opened, so it reads the desync after it.
    fn desync<T: Transport + ?Sized>(
        &mut self,
        transport: &mut T,
        peer: PeerId,
        turn: u32,
        command: Option<C>,
        parted: Parted,
    ) {
        let linked: Vec<PeerId> = self.peers.keys().copied().collect();
        for other in linked {
            self.send(transport, other, &Message::Parted { turn });
        }
        self.halt(Stop::Desync(Desync {
            turn,
            command,
            peer,
            parted,
        }));
    }

    /// Stops: `peer` broke the protocol, and its link is closed.
    fn broken<T: Transport + ?Sized>(&mut self, transport: &mut T, peer: PeerId, why: Broken) {
        self.forget(peer);
        transport.disconnect(peer);
        self.halt(Stop::Broken { peer, why });
    }

    /// Sends `message` to every peer whose hello passed.
    fn broadcast<T: Transport + ?Sized>(&mut self, transport: &mut T, message: &Message<C>) {
        for (peer, _) in self.peers() {
            if self.stop.is_some() {
                return;
            }
            self.send(transport, peer, message);
        }
    }

    /// Sends `message` to `peer` on the `Reliable` channel. A link closed
    /// meanwhile is told at the transport's next poll. A link whose queue
    /// is full is closed: the peer comes back on a new one, and its hello
    /// brings it what it missed. Any other failure stops. Whether `peer`
    /// still takes messages.
    fn send<T: Transport + ?Sized>(
        &mut self,
        transport: &mut T,
        peer: PeerId,
        message: &Message<C>,
    ) -> bool {
        let bytes = match message.encode() {
            Ok(bytes) => bytes,
            Err(error) => {
                self.broken(transport, peer, Broken::Wire(error));
                return false;
            }
        };
        match transport.send(peer, Channel::Reliable, &bytes) {
            Ok(()) | Err(SendError::Closed(_) | SendError::UnknownPeer(_)) => true,
            Err(SendError::Full { .. }) => {
                self.forget(peer);
                transport.disconnect(peer);
                false
            }
            Err(error) => {
                self.broken(transport, peer, Broken::Send(error));
                false
            }
        }
    }

    /// Forgets `peer`: its seat and what its hello said.
    fn forget(&mut self, peer: PeerId) {
        self.peers.remove(&peer);
        self.announced.remove(&peer);
    }

    /// The seat of `peer`, once its hello passed.
    fn seat_of(&self, peer: PeerId) -> Option<Seat> {
        self.peers.get(&peer).copied().flatten()
    }

    /// The command of turn `turn`, the first 1, if played here.
    fn command_at(&self, turn: u32) -> Option<C> {
        let at = index(turn).checked_sub(1)?;
        self.played.get(at).map(|played| played.command.clone())
    }

    /// The state's hash after the last command played here.
    fn last_hash(&self) -> StateHash {
        self.hashes.last().copied().unwrap_or_default()
    }
}

/// A turn's number as an index.
fn index(turn: u32) -> usize {
    usize::try_from(turn).unwrap_or(usize::MAX)
}
