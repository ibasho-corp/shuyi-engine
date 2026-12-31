//! The server's side of a room: [`Room`], what it writes each step
//! ([`Outbox`]) and its counts ([`RoomStats`]).

use std::collections::VecDeque;
use std::fmt;

use shuyi_core::tick::{ActionId, SeatInput, TickInput, TickSim};
use shuyi_core::{HashError, SimRng};

use super::wire::{ClientMsg, Frame, Roster, RoundStart};
use super::{CATCH_UPS, Checked, Full, HASH_EVERY, Joined, RoomGame, RoundEnd, Seat, SeatKind};
use crate::PeerId;

/// The most press-and-release edges a seat keeps between two steps: a
/// quick double turn survives, a flood doesn't pile up.
const QUEUED: usize = 2;

/// What one [`Room::step`] asks the host to do: frames to send, in order,
/// and peers to close.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct Outbox {
    /// Each frame and the peer it goes to, in the order to send them.
    /// The host encodes each ([`Frame::encode`]) and sends it on the
    /// [`Reliable`](crate::Channel::Reliable) channel.
    pub frames: Vec<(PeerId, Frame)>,
    /// Peers let go: by a room, silent too long or past its
    /// [`CATCH_UPS`]; by a [`Director`](crate::director::Director),
    /// refused or cut off. The host closes them, after sending the frames.
    pub drop: Vec<PeerId>,
    /// Rounds that ended because their sim couldn't be hashed, for the
    /// host to log.
    pub failed: Vec<RoundFailed>,
}

/// A round a room ended as a draw, since its sim couldn't be hashed and no
/// client could check its own against it. Shown as `round 2 ended at step
/// 15: the state could not be hashed: …`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct RoundFailed {
    /// The round, the first 1.
    pub round: u32,
    /// The step of the round it ended at.
    pub step: u32,
    /// Why the sim couldn't be hashed.
    pub error: HashError,
}

impl fmt::Display for RoundFailed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "round {} ended at step {}: {}",
            self.round, self.step, self.error
        )
    }
}

impl Outbox {
    /// Nothing to send.
    pub fn new() -> Self {
        Self::default()
    }

    /// Forgets what was written, keeping the room for more.
    pub fn clear(&mut self) {
        self.frames.clear();
        self.drop.clear();
        self.failed.clear();
    }

    fn send(&mut self, peer: PeerId, frame: Frame) {
        self.frames.push((peer, frame));
    }
}

/// A room's counts, for a server's stats.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct RoomStats {
    /// Seats ridden by players.
    pub humans: usize,
    /// Seats ridden by the game's bot.
    pub bots: usize,
    /// Players waiting for the next round's seat.
    pub watchers: usize,
    /// Steps run in this round.
    pub step: u32,
    /// The round, the first 1.
    pub round: u32,
    /// Catch-ups sent in this round, joins' and resyncs' alike.
    pub catch_ups: u32,
}

/// A seat's latch: the last held set, the edges waiting for their steps,
/// and the steps since its player was last heard from.
#[derive(Debug, Clone, Default)]
struct Latch {
    held: Vec<ActionId>,
    edges: VecDeque<(Vec<ActionId>, Vec<ActionId>)>,
    quiet: u32,
}

impl Latch {
    /// Takes an `Input`: its held set replaces the last, and its presses
    /// and releases wait for a step of their own, while fewer than
    /// [`QUEUED`] wait.
    fn latch(&mut self, input: SeatInput) {
        self.held = input.held;
        let edge = !(input.pressed.is_empty() && input.released.is_empty());
        if edge && self.edges.len() < QUEUED {
            self.edges.push_back((input.pressed, input.released));
        }
    }

    /// The seat's input for the next step: the held set and the oldest
    /// waiting edges.
    fn input(&mut self) -> SeatInput {
        let (pressed, released) = self.edges.pop_front().unwrap_or_default();
        SeatInput::new(pressed, self.held.clone(), released)
    }
}

/// What a peer is owed at the next step.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Owed {
    /// Its join's catch-up, sent at once.
    Join,
    /// A resync's catch-up, sent once [`HASH_EVERY`] steps have run since
    /// its last.
    Resync,
    /// Nothing more: it asked past its [`CATCH_UPS`], and is let go.
    LetGo,
}

/// A peer's catch-ups: the resyncs it asked in this round, and the room's
/// step its last catch-up was sent at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct CatchUps {
    peer: PeerId,
    resyncs: u32,
    last: Option<u64>,
}

/// A room on the server: seats ridden by peers or the game's bot, the real
/// sim, its rounds, and what every peer is sent. It does no I/O: a host
/// hands it what peers do ([`join`](Self::join), [`leave`](Self::leave),
/// [`receive`](Self::receive)) and calls [`step`](Self::step) at the
/// game's [`STEPS_PER_SECOND`](RoomGame::STEPS_PER_SECOND), sending what
/// each step writes.
///
/// - **Joining** takes the lowest bot seat whose rider is still in the
///   round ([`RoomGame::seat_alive`]), from the next step; with none, the
///   peer watches until the next round seats it. A joiner is sent the
///   catch-up ([`Frame::Joined`]) at the next step.
/// - **Leaving**, or [`5 * STEPS_PER_SECOND`](RoomGame::STEPS_PER_SECOND)
///   steps without an `Input` or an `Alive`, gives the seat back to the
///   bot at the next step. A silent peer, seated or watching, is listed
///   in [`Outbox::drop`].
/// - **Inputs:** a seat's last `held` set counts; its presses and releases
///   wait, two at most, and each waits for a step of its own, so two
///   quick presses between two steps are both played. Each list, a
///   player's and the bot's, keeps only ids below
///   [`ACTIONS`](RoomGame::ACTIONS), each once, in its order.
/// - **Rounds:** a round ends when [`RoomGame::round_winner`] says so, or
///   as a draw at [`MAX_ROUND_STEPS`](RoomGame::MAX_ROUND_STEPS); after
///   [`PAUSE_STEPS`](RoomGame::PAUSE_STEPS) steps the next starts from a
///   seed the room's rng draws, and seats the watchers. A sim that can't
///   be hashed ends its round as a draw too, listed in [`Outbox::failed`].
/// - **Catch-ups:** a peer's `Resync` is answered with a catch-up once
///   [`HASH_EVERY`] steps of the room have run since its last (its join's
///   included); one sooner waits until then, and one asked while another
///   waits is the same. Each a peer asks in a round counts, in the round
///   it arrives in; past [`CATCH_UPS`] of them, the next lets it go at
///   the next step: its seat is the bot's and it is listed in
///   [`Outbox::drop`]. A peer that joins
///   again starts its count afresh, so a host that lets one join again
///   bounds that itself, as a [`Director`](crate::director::Director)
///   does.
///
/// ```
/// use shuyi_net::room::testing::Dots;
/// use shuyi_net::room::{Full, Joined, Outbox, Room, RoomGame};
/// use shuyi_net::PeerId;
///
/// let mut room = Room::new(Dots, 1);
/// for (peer, seat) in (10..).zip(0..Dots::SEATS) {
///     assert_eq!(room.join(PeerId(peer)), Ok(Joined::Seat(seat)));
/// }
/// assert_eq!(room.join(PeerId(99)), Err(Full));
/// room.leave(PeerId(12));
/// let mut out = Outbox::new();
/// room.step(&mut out);
/// assert_eq!(room.stats().humans, Dots::SEATS - 1);
/// assert_eq!(room.stats().bots, 1);
/// ```
pub struct Room<G: RoomGame> {
    game: G,
    rng: SimRng,
    sim: G::Sim,
    round: u32,
    /// This round's seed.
    seed: u64,
    /// Steps run in this round.
    step: u32,
    seats: Vec<Seat>,
    latches: Vec<Latch>,
    /// The watchers in the order they joined, each with its quiet steps.
    watchers: Vec<(PeerId, u32)>,
    wins: Vec<u32>,
    /// This round's steps' inputs, oldest first: the catch-up.
    log: Vec<TickInput>,
    /// Between rounds: the steps left before the next.
    pause: Option<u32>,
    /// Peers owed a catch-up, or to be let go, at the next step: one entry
    /// a peer.
    owed: Vec<(PeerId, Owed)>,
    /// Each peer's catch-ups, from its join to its leave.
    catch_ups: Vec<CatchUps>,
    /// The steps the room has run, rounds and pauses alike.
    ticks: u64,
    /// Catch-ups sent in this round.
    sent: u32,
    /// Peers let go for asking past their [`CATCH_UPS`], ever.
    pub(crate) desynced: u64,
    roster_changed: bool,
    round_started: bool,
}

impl<G: RoomGame> Room<G> {
    /// A room of bots in round 1. Its rng, from `seed`, draws each round's
    /// seed and feeds the bots.
    pub fn new(game: G, seed: u64) -> Self {
        let () = Checked::<G>::FITS;
        let mut rng = SimRng::new(seed);
        let round_seed = draw_seed(&mut rng);
        let sim = game.new_round(round_seed, 1);
        Self {
            game,
            rng,
            sim,
            round: 1,
            seed: round_seed,
            step: 0,
            seats: vec![Seat::Bot; G::SEATS],
            latches: vec![Latch::default(); G::SEATS],
            watchers: Vec::new(),
            wins: vec![0; G::SEATS],
            log: Vec::new(),
            pause: None,
            owed: Vec::new(),
            catch_ups: Vec::new(),
            ticks: 0,
            sent: 0,
            desynced: 0,
            roster_changed: false,
            round_started: false,
        }
    }

    /// The game.
    pub fn game(&self) -> &G {
        &self.game
    }

    /// The round's sim, as the last step left it.
    pub fn sim(&self) -> &G::Sim {
        &self.sim
    }

    /// Who rides each seat, by seat number.
    pub fn seats(&self) -> &[Seat] {
        &self.seats
    }

    /// Each seat's rounds won.
    pub fn wins(&self) -> &[u32] {
        &self.wins
    }

    /// Where `peer` is, if it is in the room.
    pub fn place(&self, peer: PeerId) -> Option<Joined> {
        if let Some(seat) = self.seat_of(peer) {
            Some(Joined::Seat(seat))
        } else {
            self.watchers
                .iter()
                .any(|(p, _)| *p == peer)
                .then_some(Joined::Watching)
        }
    }

    /// Its counts.
    pub fn stats(&self) -> RoomStats {
        let humans = self.humans();
        RoomStats {
            humans,
            bots: G::SEATS - humans,
            watchers: self.watchers.len(),
            step: self.step,
            round: self.round,
            catch_ups: self.sent,
        }
    }

    /// Seats `peer` in the lowest bot seat whose rider is alive, or lets it
    /// watch until the next round when none is; it is sent the catch-up at
    /// the next step. A peer already in the room gets its place back.
    pub fn join(&mut self, peer: PeerId) -> Result<Joined, Full> {
        if let Some(place) = self.place(peer) {
            return Ok(place);
        }
        if self.humans() + self.watchers.len() >= G::SEATS {
            return Err(Full);
        }
        let free = (0..G::SEATS)
            .find(|&seat| self.seats[seat] == Seat::Bot && G::seat_alive(&self.sim, seat));
        let place = if let Some(seat) = free {
            self.sit(seat, peer, 0);
            Joined::Seat(seat)
        } else {
            self.watchers.push((peer, 0));
            Joined::Watching
        };
        self.owed.push((peer, Owed::Join));
        self.catch_ups.push(CatchUps {
            peer,
            resyncs: 0,
            last: None,
        });
        Ok(place)
    }

    /// Takes `peer` out: its seat is the bot's from the next step. A peer
    /// not in the room is left alone.
    pub fn leave(&mut self, peer: PeerId) {
        if let Some(seat) = self.seat_of(peer) {
            self.seats[seat] = Seat::Bot;
            self.latches[seat] = Latch::default();
            self.roster_changed = true;
        }
        self.watchers.retain(|(p, _)| *p != peer);
        self.forget(peer);
    }

    /// Takes a message from `peer`. Anything from it counts as heard; an
    /// `Input` from a watcher, and anything from a peer not in the room,
    /// is ignored.
    pub fn receive(&mut self, peer: PeerId, msg: ClientMsg) {
        let seat = self.seat_of(peer);
        if let Some(seat) = seat {
            self.latches[seat].quiet = 0;
        } else if let Some((_, quiet)) = self.watchers.iter_mut().find(|(p, _)| *p == peer) {
            *quiet = 0;
        } else {
            return;
        }
        match msg {
            ClientMsg::Input(input) => {
                if let Some(seat) = seat {
                    self.latches[seat].latch(keep::<G>(input));
                }
            }
            ClientMsg::Resync => self.resync(peer),
            ClientMsg::Leave => self.leave(peer),
            // The handshake is the director's: here it only counts as
            // heard.
            ClientMsg::Alive | ClientMsg::Hello { .. } | ClientMsg::Play => {}
        }
    }

    /// Runs one step of room time: lets the silent go, counts down a pause
    /// or starts the next round, sends what changed (catch-ups, a round's
    /// start, the roster), and steps the sim, sending each peer the step's
    /// inputs and, at its end, the round's result.
    pub fn step(&mut self, out: &mut Outbox) {
        self.ticks += 1;
        self.drop_silent(out);
        self.let_go(out);
        match self.pause {
            Some(0) => self.start_round(),
            Some(left) => self.pause = Some(left - 1),
            None => {}
        }
        self.send_news(out);
        if self.pause.is_none() {
            self.play(out);
        }
        for latch in &mut self.latches {
            latch.quiet = latch.quiet.saturating_add(1);
        }
        for (_, quiet) in &mut self.watchers {
            *quiet = quiet.saturating_add(1);
        }
    }

    /// Takes a `Resync` from `peer`, which is in the room: counted in this
    /// round and owed, or past its [`CATCH_UPS`], let go at the next step.
    /// A peer already owed something is left as it is.
    fn resync(&mut self, peer: PeerId) {
        if self.owed.iter().any(|(p, _)| *p == peer) {
            return;
        }
        let Some(record) = self.catch_ups.iter_mut().find(|c| c.peer == peer) else {
            return;
        };
        if record.resyncs >= CATCH_UPS {
            self.owed.push((peer, Owed::LetGo));
        } else {
            record.resyncs += 1;
            self.owed.push((peer, Owed::Resync));
        }
    }

    /// Lets go of every peer that asked past its [`CATCH_UPS`].
    fn let_go(&mut self, out: &mut Outbox) {
        let gone: Vec<PeerId> = self
            .owed
            .iter()
            .filter(|(_, owed)| *owed == Owed::LetGo)
            .map(|(peer, _)| *peer)
            .collect();
        for peer in gone {
            self.leave(peer);
            out.drop.push(peer);
            self.desynced += 1;
        }
    }

    /// Forgets what `peer` is owed and its catch-ups.
    fn forget(&mut self, peer: PeerId) {
        self.owed.retain(|(p, _)| *p != peer);
        self.catch_ups.retain(|c| c.peer != peer);
    }

    fn humans(&self) -> usize {
        self.seats.iter().filter(|s| **s != Seat::Bot).count()
    }

    fn seat_of(&self, peer: PeerId) -> Option<usize> {
        self.seats.iter().position(|s| *s == Seat::Human(peer))
    }

    /// Seats `peer` in `seat` with a fresh latch.
    fn sit(&mut self, seat: usize, peer: PeerId, quiet: u32) {
        self.seats[seat] = Seat::Human(peer);
        self.latches[seat] = Latch {
            quiet,
            ..Latch::default()
        };
        self.roster_changed = true;
    }

    /// Every peer in the room and its place: the seated in seat order, then
    /// the watchers in the order they came.
    fn members(&self) -> Vec<(PeerId, Joined)> {
        let seated = self
            .seats
            .iter()
            .enumerate()
            .filter_map(|(n, seat)| match seat {
                Seat::Human(peer) => Some((*peer, Joined::Seat(n))),
                Seat::Bot => None,
            });
        let watching = self.watchers.iter().map(|(p, _)| (*p, Joined::Watching));
        seated.chain(watching).collect()
    }

    fn roster(&self) -> Roster {
        Roster {
            seats: self.seats.iter().map(|s| SeatKind::from(*s)).collect(),
        }
    }

    fn round_start(&self) -> RoundStart {
        RoundStart {
            round: self.round,
            seed: self.seed,
            wins: self.wins.clone(),
        }
    }

    /// Lets go of every peer silent for five seconds of steps.
    fn drop_silent(&mut self, out: &mut Outbox) {
        let limit = G::STEPS_PER_SECOND.saturating_mul(5);
        for seat in 0..G::SEATS {
            if let Seat::Human(peer) = self.seats[seat]
                && self.latches[seat].quiet >= limit
            {
                self.leave(peer);
                out.drop.push(peer);
            }
        }
        let (silent, kept) = core::mem::take(&mut self.watchers)
            .into_iter()
            .partition(|(_, quiet)| *quiet >= limit);
        self.watchers = kept;
        for (peer, _) in silent {
            self.forget(peer);
            out.drop.push(peer);
        }
    }

    /// The next round: a new seed and sim, an empty log, and the watchers
    /// in the lowest bot seats.
    fn start_round(&mut self) {
        self.round = self.round.saturating_add(1);
        self.seed = draw_seed(&mut self.rng);
        self.sim = self.game.new_round(self.seed, self.round);
        self.step = 0;
        self.log.clear();
        self.pause = None;
        self.sent = 0;
        for record in &mut self.catch_ups {
            record.resyncs = 0;
        }
        for latch in &mut self.latches {
            latch.edges.clear();
        }
        for (peer, quiet) in core::mem::take(&mut self.watchers) {
            match self.seats.iter().position(|s| *s == Seat::Bot) {
                Some(seat) => self.sit(seat, peer, quiet),
                // Humans and watchers never pass the seats.
                None => self.watchers.push((peer, quiet)),
            }
        }
        self.round_started = true;
    }

    /// Sends what changed since the last step: a catch-up to each peer owed
    /// one whose turn has come, and to the others the round's start and
    /// the roster. A resync's catch-up that must wait stays owed.
    fn send_news(&mut self, out: &mut Outbox) {
        let owed = core::mem::take(&mut self.owed);
        let roster = self.roster();
        for (peer, place) in self.members() {
            let waiting = owed.iter().find(|(p, _)| *p == peer).map(|(_, o)| *o);
            if let Some(what) = waiting {
                if self.catch_up_due(peer, what) {
                    let frame = Frame::Joined {
                        place,
                        roster: roster.clone(),
                        round_start: self.round_start(),
                        steps: self.log.clone(),
                    };
                    out.send(peer, frame);
                    self.sent = self.sent.saturating_add(1);
                    if let Some(record) = self.catch_ups.iter_mut().find(|c| c.peer == peer) {
                        record.last = Some(self.ticks);
                    }
                    continue;
                }
                self.owed.push((peer, what));
            }
            if self.round_started {
                out.send(peer, Frame::RoundStart(self.round_start()));
            }
            if self.roster_changed {
                let roster = roster.clone();
                out.send(peer, Frame::Roster { place, roster });
            }
        }
        self.round_started = false;
        self.roster_changed = false;
    }

    /// Whether `peer`'s catch-up, owed for `what`, is sent now: a join's at
    /// once, a resync's once [`HASH_EVERY`] steps have run since its last.
    fn catch_up_due(&self, peer: PeerId, what: Owed) -> bool {
        match what {
            Owed::Join => true,
            Owed::Resync => self
                .catch_ups
                .iter()
                .find(|c| c.peer == peer)
                .and_then(|c| c.last)
                .is_none_or(|last| self.ticks >= last + u64::from(HASH_EVERY)),
            Owed::LetGo => false,
        }
    }

    /// Steps the sim with every seat's input, sends it, and ends the round
    /// when it is over.
    fn play(&mut self, out: &mut Outbox) {
        let mut seats = Vec::with_capacity(G::SEATS);
        for seat in 0..G::SEATS {
            seats.push(match self.seats[seat] {
                Seat::Human(_) => self.latches[seat].input(),
                Seat::Bot => keep::<G>(G::bot_input(&self.sim, seat, &mut self.rng)),
            });
        }
        let inputs = TickInput::new(seats);
        self.sim.step(&inputs);
        self.step += 1;
        let checked = self
            .step
            .is_multiple_of(HASH_EVERY)
            .then(|| self.sim.hash())
            .transpose();
        let (hash, failed) = match checked {
            Ok(hash) => (hash.map(|hash| hash.0), None),
            Err(error) => (None, Some(error)),
        };
        let members = self.members();
        for (peer, _) in &members {
            let frame = Frame::Step {
                step: self.step,
                inputs: inputs.clone(),
                hash,
            };
            out.send(*peer, frame);
        }
        self.log.push(inputs);
        let winner = match G::round_winner(&self.sim) {
            _ if failed.is_some() => None,
            RoundEnd::Going if self.step < G::MAX_ROUND_STEPS => return,
            RoundEnd::Won(seat) if seat < G::SEATS => Some(seat),
            RoundEnd::Going | RoundEnd::Won(_) | RoundEnd::Draw => None,
        };
        if let Some(seat) = winner {
            self.wins[seat] = self.wins[seat].saturating_add(1);
        }
        for (peer, _) in members {
            let wins = self.wins.clone();
            out.send(peer, Frame::RoundOver { winner, wins });
        }
        out.failed.extend(failed.map(|error| RoundFailed {
            round: self.round,
            step: self.step,
            error,
        }));
        self.pause = Some(G::PAUSE_STEPS);
    }
}

/// A seat's input kept to the game's actions: each list's ids below
/// [`RoomGame::ACTIONS`], each once, in the order given, and at most the
/// 255 its byte form holds. The room steps its sim with what it sends, so
/// both agree.
fn keep<G: RoomGame>(seat: SeatInput) -> SeatInput {
    SeatInput::new(
        keep_ids::<G>(seat.pressed),
        keep_ids::<G>(seat.held),
        keep_ids::<G>(seat.released),
    )
}

/// One list of [`keep`]'s.
fn keep_ids<G: RoomGame>(ids: Vec<ActionId>) -> Vec<ActionId> {
    let most = usize::from(u8::MAX);
    let mut kept = Vec::new();
    for id in ids {
        if kept.len() == most {
            break;
        }
        if id.0 < G::ACTIONS && !kept.contains(&id) {
            kept.push(id);
        }
    }
    kept
}

/// A round's seed: two draws, the first the high half.
pub(crate) fn draw_seed(rng: &mut SimRng) -> u64 {
    let high = u64::from(rng.next_u32());
    let low = u64::from(rng.next_u32());
    (high << 32).wrapping_add(low)
}

#[cfg(test)]
mod tests;
