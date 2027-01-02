//! A client's side of a room: [`RoomClient`] follows the frames a
//! [`Room`](super::Room) sends, behind a jitter buffer, checks its hash
//! and asks for a catch-up when its sim differs or it falls far behind
//! ([`Advance`]).

use std::collections::VecDeque;

use shuyi_core::HashError;
use shuyi_core::tick::{ActionId, SeatInput, TickSim};

use super::wire::{ClientMsg, Frame, Roster, RoundStart, WireError};
use super::{CATCH_UPS, Checked, FAR_BEHIND, HASH_EVERY, Joined, RoomGame, RoundEnd};

/// The steps that wait before the buffer starts applying them, at the
/// start and after it ran dry.
const BUFFER: usize = 2;

/// What holds a client back from following the frames.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Hold {
    /// Nothing: frames wait in the queue and apply.
    Free,
    /// A step came past [`FAR_BEHIND`]: frames are dropped, and the next
    /// advance resyncs.
    FarBehind,
    /// It asked for a catch-up: frames are dropped until it arrives.
    Stopped,
}

/// The event of a step of game `G`'s sim.
type Event<G> = <<G as RoomGame>::Sim as TickSim>::Event;

/// What one [`RoomClient::advance`] did.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Advance {
    /// It applied this many steps: 1, or 2 when it was catching up.
    Stepped(u32),
    /// No step applied: the buffer fills, or the client waits for its
    /// catch-up.
    Waiting,
    /// In place of [`Waiting`](Self::Waiting), when the room is silent: the
    /// client has had its first catch-up, and no frame came for
    /// [`PAUSE_STEPS`](RoomGame::PAUSE_STEPS) and 5 seconds of advances. A
    /// room sends a step at each of its own, except in its pause, so the
    /// server or the link to it is most likely gone, even if the transport
    /// hasn't said so. The next frame ends it.
    Silent,
    /// The client's sim differs from the room's, or more than
    /// [`FAR_BEHIND`] steps wait: these are the bytes of a
    /// [`ClientMsg::Resync`], for the game to send to the room on the
    /// [`Reliable`](crate::Channel::Reliable) channel. It applies nothing
    /// until the catch-up arrives.
    Resync(Vec<u8>),
    /// A [`Resync`](Self::Resync) that is the client's [`CATCH_UPS`]-th of
    /// the round, of either kind: the bytes to send all the same, and a
    /// warning for the game to show its player. A game that drops them
    /// leaves its client waiting for a catch-up it never asked for. The room lets the client
    /// go at its next resync in the same round (the room counts a resync
    /// in the round it is in when the resync arrives, so one that reaches
    /// it after a new round starts counts there).
    ///
    /// A client whose resyncs came from mismatches runs a sim that differs
    /// from the room's: another build, or rules that aren't deterministic
    /// (a float, a `HashMap`'s order). One whose resyncs were all for
    /// falling behind is too slow for the room, not a different build.
    Desynced(Vec<u8>),
    /// The client's sim couldn't be hashed at a step the room checks, so
    /// nothing says whether it equals the room's. It sends nothing, as a
    /// catch-up would build the same sim, and goes on with the frames: a
    /// room of the same build fails at the same step and ends the round
    /// ([`Outbox::failed`](super::Outbox::failed)). For the game to show
    /// or log.
    Failed(HashError),
    /// The server shuts down.
    Closed,
}

/// A client's copy of a room: it builds the round's sim and steps it with
/// the inputs each [`Frame::Step`] carries, so it stays equal to the
/// room's. It does no I/O: the game hands it each frame's bytes
/// ([`on_frame`](Self::on_frame)), calls [`advance`](Self::advance) at the
/// room's rate, [`STEPS_PER_SECOND`](RoomGame::STEPS_PER_SECOND) times a
/// second, and sends what [`input`](Self::input), [`alive`](Self::alive)
/// and [`leave`](Self::leave) give.
///
/// That rate is the room's, not the screen's 60 ticks a second: called more
/// often, the buffer runs dry between steps and the play jerks.
/// `shuyi_ui::tick::InputSteps` gives a screen its seat's input at the
/// room's rate, and a [`RoomSession`](super::RoomSession) does all of this,
/// the handshake before it and the sending.
///
/// - **The catch-up** ([`Frame::Joined`]) rebuilds the sim at once from
///   the round's start and every step since; until the first, frames are
///   dropped.
/// - **The jitter buffer:** steps wait in arrival order. It starts
///   applying once 2 wait, and again after it ran dry; it applies one a
///   step, or two while more than 2 wait.
/// - **The check:** a step whose hash differs from the sim's after it, or
///   whose number isn't the next, stops it: that `advance` returns
///   [`Advance::Resync`], and the next ones [`Advance::Waiting`] until the
///   catch-up arrives. A sim that can't be hashed is [`Advance::Failed`].
/// - **Far behind:** the queue holds at most [`FAR_BEHIND`] steps and
///   their frames. A step past them is dropped with every frame after it,
///   and the next `advance` resyncs as after a mismatch: the catch-up
///   reaches the room's step at once.
/// - **Silent:** once the steps that wait are applied and no frame came for
///   longer than a room's pause explains, `advance` returns
///   [`Advance::Silent`] until one does. It counts advances, not time: a
///   web page that is hidden and not stepped doesn't take its own pause for
///   the server's.
/// - **Desynced:** the client counts its resyncs in each round, of both
///   kinds, as the room counts them (its join's catch-up left out). Its
///   [`CATCH_UPS`]-th returns [`Advance::Desynced`] in place of
///   [`Advance::Resync`]. A client the room let go starts afresh with a
///   new `RoomClient`.
///
/// ```
/// use shuyi_net::PeerId;
/// use shuyi_net::room::testing::Dots;
/// use shuyi_net::room::{Advance, Outbox, Room, RoomClient};
///
/// let mut room = Room::new(Dots, 7);
/// room.join(PeerId(1)).expect("a seat is free");
/// let mut client = RoomClient::new(Dots);
/// let mut out = Outbox::new();
/// for _ in 0..2 {
///     out.clear();
///     room.step(&mut out);
///     for (_, frame) in &out.frames {
///         client.on_frame(&frame.encode()).expect("the room's frames decode");
///     }
/// }
/// assert_eq!(client.my_seat(), Some(0));
/// assert_eq!(client.steps_behind(), 2);
/// assert_eq!(client.advance(), Advance::Stepped(1));
/// assert_eq!(client.steps_behind(), 1);
/// ```
pub struct RoomClient<G: RoomGame> {
    game: G,
    /// The round's sim, from the first catch-up on.
    sim: Option<G::Sim>,
    place: Option<Joined>,
    roster: Roster,
    wins: Vec<u32>,
    round: u32,
    /// The last step applied in this round.
    step: u32,
    /// The frames that wait, in arrival order.
    queue: VecDeque<Frame>,
    /// How many of them are steps.
    steps: usize,
    /// Whether the buffer filled and applies.
    flowing: bool,
    /// Whether it follows the frames, or is held back.
    hold: Hold,
    /// The resyncs asked in this round.
    resyncs: u32,
    closed: bool,
    events: Vec<Event<G>>,
    /// The last round whose end it saw, and that end.
    over: Option<(u32, RoundEnd)>,
    /// The held set last sent.
    held: Vec<ActionId>,
    /// The advances since anything was sent.
    quiet: u32,
    /// The advances since a frame came.
    unheard: u32,
}

impl<G: RoomGame> RoomClient<G> {
    /// The steps with nothing from the server after which it is silent: the
    /// room's pause, which sends none, and 5 seconds.
    pub(super) const SILENCE: u32 =
        G::PAUSE_STEPS.saturating_add(G::STEPS_PER_SECOND.saturating_mul(5));

    /// A client of a room of `game`, with no sim until its catch-up.
    pub fn new(game: G) -> Self {
        let () = Checked::<G>::FITS;
        Self {
            game,
            sim: None,
            place: None,
            roster: Roster::default(),
            wins: Vec::new(),
            round: 0,
            step: 0,
            queue: VecDeque::new(),
            steps: 0,
            flowing: false,
            hold: Hold::Free,
            resyncs: 0,
            closed: false,
            events: Vec::new(),
            over: None,
            held: Vec::new(),
            quiet: 0,
            unheard: 0,
        }
    }

    /// Takes a frame's bytes, as the room sent them. A catch-up rebuilds
    /// the sim at once; a step, a roster and a round's end or start wait
    /// for [`advance`](Self::advance); a `Closing` closes the client.
    /// Frames before the first catch-up, while it waits for one after a
    /// mismatch, and from a step past [`FAR_BEHIND`] on, are dropped. The
    /// handshake's frames
    /// ([`Frame::Welcome`], [`Frame::Refused`]) are passed over: a
    /// [`RoomSession`](super::RoomSession) reads them, or the game with
    /// [`Frame::decode`].
    pub fn on_frame(&mut self, bytes: &[u8]) -> Result<(), WireError> {
        self.take(Frame::decode::<G>(bytes)?);
        Ok(())
    }

    /// Takes a frame, as [`on_frame`](Self::on_frame) says.
    pub(super) fn take(&mut self, frame: Frame) {
        self.unheard = 0;
        match frame {
            Frame::Joined {
                place,
                roster,
                round_start,
                steps,
            } => {
                if round_start.round != self.round {
                    self.resyncs = 0;
                }
                let mut sim = self.game.new_round(round_start.seed, round_start.round);
                for inputs in &steps {
                    // Played before: their events are dropped.
                    sim.step(inputs);
                }
                // Sent in the pause, no `RoundOver` follows it.
                if let Some(end) = ended::<G>(&sim, steps.len()) {
                    self.over = Some((round_start.round, end));
                }
                self.sim = Some(sim);
                self.place = Some(place);
                self.roster = roster;
                self.round = round_start.round;
                self.wins = round_start.wins;
                self.step = u32::try_from(steps.len()).unwrap_or(u32::MAX);
                self.empty();
                self.hold = Hold::Free;
            }
            Frame::Closing => self.closed = true,
            _ if self.sim.is_none() || self.hold != Hold::Free => {}
            frame => {
                if matches!(frame, Frame::Step { .. }) {
                    if self.steps >= usize::try_from(FAR_BEHIND).unwrap_or(usize::MAX) {
                        self.hold = Hold::FarBehind;
                        return;
                    }
                    self.steps += 1;
                }
                self.queue.push_back(frame);
            }
        }
    }

    /// Runs one step at the room's rate: applies the frames that wait
    /// before the next step, then that step, or two while more than 2
    /// wait, then the frames after them up to the next step. Past
    /// [`FAR_BEHIND`] steps waiting, it applies none and resyncs.
    pub fn advance(&mut self) -> Advance {
        self.events.clear();
        self.quiet = self.quiet.saturating_add(1);
        self.unheard = self.unheard.saturating_add(1);
        if self.closed {
            return Advance::Closed;
        }
        match self.hold {
            Hold::Free => {}
            Hold::FarBehind => return self.resync(),
            Hold::Stopped => return self.wait(),
        }
        self.apply_news();
        if !self.flowing && self.steps >= BUFFER {
            self.flowing = true;
        }
        if !self.flowing || self.steps == 0 {
            self.flowing = false;
            return self.wait();
        }
        let take = if self.steps > BUFFER { 2 } else { 1 };
        for _ in 0..take {
            match self.apply_step() {
                Ok(true) => self.apply_news(),
                Ok(false) => return self.resync(),
                Err(error) => {
                    self.apply_news();
                    return Advance::Failed(error);
                }
            }
        }
        Advance::Stepped(take)
    }

    /// The round's sim, as the last step applied left it; none before the
    /// first catch-up.
    pub fn sim(&self) -> Option<&G::Sim> {
        self.sim.as_ref()
    }

    /// Where this client is in the room; none before the first catch-up.
    pub fn place(&self) -> Option<Joined> {
        self.place
    }

    /// The seat this client rides, if it has one.
    pub fn my_seat(&self) -> Option<usize> {
        self.place.and_then(Joined::seat)
    }

    /// Who rides each seat.
    pub fn roster(&self) -> &Roster {
        &self.roster
    }

    /// Each seat's rounds won.
    pub fn wins(&self) -> &[u32] {
        &self.wins
    }

    /// How the last round to end went: [`RoundEnd::Won`] with its winner's
    /// seat, or [`RoundEnd::Draw`] for one with no winner, run out of steps
    /// included. It stays through the next round, until that one ends. None
    /// when the client didn't see the last round end: it joined after, or a
    /// catch-up took it past the end.
    pub fn last_winner(&self) -> Option<RoundEnd> {
        let (round, end) = self.over?;
        (round.saturating_add(1) >= self.round).then_some(end)
    }

    /// The round, the first 1; 0 before the first catch-up.
    pub fn round(&self) -> u32 {
        self.round
    }

    /// The steps that wait in the buffer.
    pub fn steps_behind(&self) -> usize {
        self.steps
    }

    /// What the steps the last [`advance`](Self::advance) applied made, in
    /// order: a screen plays each once. A catch-up's steps make none.
    pub fn events(&self) -> &[Event<G>] {
        &self.events
    }

    /// The bytes of an `Input` for `seat`, the player's actions this step,
    /// when it presses or releases an action or holds another set than the
    /// last one sent; else none. The same press on two steps running is
    /// sent twice.
    pub fn input(&mut self, seat: &SeatInput) -> Option<Vec<u8>> {
        let edge = !(seat.pressed.is_empty() && seat.released.is_empty());
        if !edge && seat.held == self.held {
            return None;
        }
        self.held.clone_from(&seat.held);
        self.quiet = 0;
        Some(ClientMsg::Input(seat.clone()).encode())
    }

    /// The bytes of an `Alive` when nothing was sent for
    /// [`STEPS_PER_SECOND`](RoomGame::STEPS_PER_SECOND) advances, so the
    /// room keeps a quiet player; else none.
    pub fn alive(&mut self) -> Option<Vec<u8>> {
        if self.quiet < G::STEPS_PER_SECOND {
            return None;
        }
        self.quiet = 0;
        Some(ClientMsg::Alive.encode())
    }

    /// The bytes of a `Leave`: the player leaves the room.
    pub fn leave(&mut self) -> Vec<u8> {
        self.quiet = 0;
        ClientMsg::Leave.encode()
    }

    /// What an advance that applies nothing returns.
    fn wait(&self) -> Advance {
        if self.sim.is_some() && self.unheard >= Self::SILENCE {
            Advance::Silent
        } else {
            Advance::Waiting
        }
    }

    /// Forgets the last steps' events: nothing was applied since.
    pub(super) fn clear_events(&mut self) {
        self.events.clear();
    }

    /// Stops until a catch-up, forgets the frames that wait, and counts the
    /// resync: the [`CATCH_UPS`]-th of the round on is
    /// [`Advance::Desynced`].
    fn resync(&mut self) -> Advance {
        self.hold = Hold::Stopped;
        self.empty();
        self.quiet = 0;
        self.resyncs = self.resyncs.saturating_add(1);
        let bytes = ClientMsg::Resync.encode();
        if self.resyncs >= CATCH_UPS {
            Advance::Desynced(bytes)
        } else {
            Advance::Resync(bytes)
        }
    }

    /// Forgets the frames that wait.
    fn empty(&mut self) {
        self.queue.clear();
        self.steps = 0;
        self.flowing = false;
    }

    /// Applies the frames at the head of the queue up to the next step.
    fn apply_news(&mut self) {
        while let Some(frame) = self.queue.front() {
            if matches!(frame, Frame::Step { .. }) {
                return;
            }
            if let Some(frame) = self.queue.pop_front() {
                self.apply(frame);
            }
        }
    }

    /// Applies a frame that isn't a step.
    fn apply(&mut self, frame: Frame) {
        match frame {
            Frame::Roster { place, roster } => {
                self.place = Some(place);
                self.roster = roster;
            }
            Frame::RoundOver { winner, wins } => {
                let end = winner.map_or(RoundEnd::Draw, RoundEnd::Won);
                self.over = Some((self.round, end));
                self.wins = wins;
            }
            Frame::RoundStart(RoundStart { round, seed, wins }) => {
                self.sim = Some(self.game.new_round(seed, round));
                if round != self.round {
                    self.resyncs = 0;
                }
                self.round = round;
                self.wins = wins;
                self.step = 0;
            }
            // A catch-up, a `Closing` and the handshake's frames never
            // wait, and a step is applied apart.
            Frame::Step { .. }
            | Frame::Joined { .. }
            | Frame::Closing
            | Frame::Welcome
            | Frame::Refused { .. } => {}
        }
    }

    /// Applies the step at the head of the queue: false when its number
    /// isn't the next or its hash differs from the sim's after it, and an
    /// error when the sim has no hash to check. A step the room checks but
    /// sent no hash with is one whose sim it couldn't hash.
    fn apply_step(&mut self) -> Result<bool, HashError> {
        let Some(Frame::Step { step, inputs, hash }) = self.queue.pop_front() else {
            return Ok(true);
        };
        self.steps -= 1;
        let Some(sim) = self.sim.as_mut() else {
            return Ok(true);
        };
        if step != self.step.wrapping_add(1) {
            return Ok(false);
        }
        self.events.extend(sim.step(&inputs));
        self.step = step;
        if hash.is_none() && !step.is_multiple_of(HASH_EVERY) {
            return Ok(true);
        }
        Ok(hash == Some(sim.hash()?.0))
    }
}

/// How a round whose sim is `sim` after `steps` steps ended, as the room
/// ends it; none while it goes on.
fn ended<G: RoomGame>(sim: &G::Sim, steps: usize) -> Option<RoundEnd> {
    match G::round_winner(sim) {
        RoundEnd::Going if u32::try_from(steps).is_ok_and(|s| s < G::MAX_ROUND_STEPS) => None,
        RoundEnd::Won(seat) if seat < G::SEATS => Some(RoundEnd::Won(seat)),
        RoundEnd::Going | RoundEnd::Won(_) | RoundEnd::Draw => Some(RoundEnd::Draw),
    }
}

#[cfg(test)]
mod tests;
