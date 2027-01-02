//! A player's whole side of quick play: [`RoomSession`] greets a server,
//! asks it for a room, waits when every room is full, and plays in the
//! room through its [`RoomClient`].

use std::collections::VecDeque;

use shuyi_core::HashError;
use shuyi_core::tick::{SeatInput, TickSim};

use super::wire::{ClientMsg, Frame, Refusal, Roster, WireError};
use super::{Advance, Joined, RoomClient, RoomGame, RoundEnd};
use crate::{Channel, DisconnectReason, NetEvent, PeerId, SendError, Transport};

/// Where a [`RoomSession`] is, for a screen to draw.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum SessionState {
    /// The link to the server isn't open yet.
    Connecting,
    /// The server is greeted and asked for a room; no answer yet.
    Finding,
    /// In a room, riding a seat.
    #[non_exhaustive]
    Riding {
        /// The player's seat.
        seat: usize,
    },
    /// In a room with no seat, until the next round gives one.
    Watching,
    /// Every room is full. The session asks again by itself when the wait
    /// is over.
    #[non_exhaustive]
    Busy {
        /// The wait left, in steps of the room
        /// ([`STEPS_PER_SECOND`](RoomGame::STEPS_PER_SECOND) a second).
        steps_left: u32,
    },
    /// The server turned this build down, and why: never
    /// [`Refusal::Busy`]. The session is over.
    Refused(Refusal),
    /// The link or the room is gone, and why. The session is over; its last
    /// sim is still there to draw.
    Lost(Lost),
    /// The player left ([`RoomSession::leave`]). The session is over.
    Left,
}

impl SessionState {
    /// Whether the session is over: it sends and reads nothing more, and
    /// playing again takes a new link and a new session.
    pub fn is_over(&self) -> bool {
        matches!(self, Self::Refused(_) | Self::Lost(_) | Self::Left)
    }
}

/// Why a [`RoomSession`] was lost.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Lost {
    /// The link never opened, or closed: the transport's reason.
    Link(DisconnectReason),
    /// The server said it is shutting down.
    Closing,
    /// The server sent bytes that are no message.
    Broken(WireError),
    /// Nothing came from the server for
    /// [`PAUSE_STEPS`](RoomGame::PAUSE_STEPS) and 5 seconds of steps, in a
    /// room ([`Advance::Silent`]) or in answer to the session's hello or its
    /// asking for a room. The transport may not have noticed: close the
    /// link.
    Silent,
}

/// Something wrong that a [`RoomSession`] plays on through, for a game to
/// show or log.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum SessionWarning {
    /// The sim needed its last catch-up of the round: at the next the
    /// server closes the link ([`Advance::Desynced`] says what causes it).
    Desynced,
    /// The sim couldn't be hashed at a step the room checks
    /// ([`Advance::Failed`]).
    Failed(HashError),
}

/// A player's side of quick play on a server of a
/// [`Director`](crate::director::Director), from the first message to the
/// last: one type for a game's online screen.
///
/// It has no socket and no clock. The screen opens a [`Transport`] to the
/// server and hands it to [`update`](Self::update) with its seat's input
/// once a step of the room,
/// [`STEPS_PER_SECOND`](RoomGame::STEPS_PER_SECOND) times a second: once
/// for each `SeatInput` that `shuyi_ui::tick::InputSteps` gives at that
/// rate. Then it draws [`state`](Self::state) and [`sim`](Self::sim), and
/// plays [`events`](Self::events).
///
/// - **It sends everything itself:** the `Hello` with the game's
///   [`made`](RoomGame::made) once the link opens, the `Play` once welcomed
///   and again after a busy wait, the input when it changes while the
///   player rides, a sign of life after a quiet second, and a resync when
///   the sim differs. A message the transport has no room for is sent
///   later, in order.
/// - **The server is the first peer the transport links.** Hand the
///   session its transport before polling it elsewhere: the `Connected`
///   event is what it greets on.
/// - **A silent server is lost** ([`Lost::Silent`]), counted in steps, even
///   when the transport never says that the link is gone.
/// - **Over is over** ([`SessionState::is_over`]): a session refused, lost
///   or left does nothing more.
///
/// ```
/// use shuyi_core::tick::SeatInput;
/// use shuyi_net::director::{Director, DirectorConfig};
/// use shuyi_net::room::testing::{Dots, RIGHT};
/// use shuyi_net::room::{Outbox, RoomGame, RoomSession, SessionState};
/// use shuyi_net::{Channel, MemoryNetwork, Transport};
///
/// let mut net = MemoryNetwork::new();
/// let (mut server, mut link) = (net.endpoint(), net.endpoint());
/// net.connect(server.id(), link.id());
/// let mut director = Director::new(DirectorConfig::new(), Dots, Dots.made(), 7);
///
/// let mut session = RoomSession::new(Dots);
/// assert_eq!(*session.state(), SessionState::Connecting);
/// for _ in 0..12 {
///     // The server's step: `shuyi-server` runs this loop over sockets.
///     server.poll().into_iter().for_each(|event| director.on_event(event));
///     let mut out = Outbox::new();
///     director.step(&mut out);
///     for (peer, frame) in &out.frames {
///         server.send(*peer, Channel::Reliable, &frame.encode())?;
///     }
///     net.step();
///     // The player's step, holding right.
///     let input = SeatInput::new(vec![], vec![RIGHT], vec![]);
///     session.update(&mut link, &input);
/// }
/// assert!(matches!(session.state(), SessionState::Riding { .. }));
/// assert!(session.sim().is_some_and(|sim| sim.steps > 0));
/// session.leave(&mut link);
/// assert_eq!(*session.state(), SessionState::Left);
/// # Ok::<(), shuyi_net::SendError>(())
/// ```
pub struct RoomSession<G: RoomGame> {
    client: RoomClient<G>,
    /// The `Hello`'s bytes.
    hello: Vec<u8>,
    /// The peer it greeted.
    server: Option<PeerId>,
    state: SessionState,
    /// What the transport had no room for yet, oldest first.
    unsent: VecDeque<Vec<u8>>,
    /// What the last update warned of.
    warning: Option<SessionWarning>,
    /// The steps the last `Hello` or `Play` has waited for its answer.
    unanswered: u32,
}

impl<G: RoomGame> RoomSession<G> {
    /// A session of `game` that waits for its link. Its build is the game's
    /// [`made`](RoomGame::made).
    pub fn new(game: G) -> Self {
        Self {
            hello: ClientMsg::hello(game.made()).encode(),
            client: RoomClient::new(game),
            server: None,
            state: SessionState::Connecting,
            unsent: VecDeque::new(),
            warning: None,
            unanswered: 0,
        }
    }

    /// Runs one step at the room's rate: reads what `transport` got,
    /// applies the room's next step (two when it catches up), and sends
    /// what is due, `input` among it when it changed and the player rides.
    pub fn update<T: Transport + ?Sized>(&mut self, transport: &mut T, input: &SeatInput) {
        self.client.clear_events();
        self.warning = None;
        if self.state.is_over() {
            return;
        }
        self.flush(transport);
        self.count_down(transport);
        for event in transport.poll() {
            self.handle(transport, event);
            if self.state.is_over() {
                return;
            }
        }
        if self.state != SessionState::Connecting {
            self.play(transport, input);
        }
    }

    /// Leaves the room, which gives the seat back to the bot, and ends the
    /// session. Close the link after it, or drop the transport. A session
    /// already over stays as it is.
    pub fn leave<T: Transport + ?Sized>(&mut self, transport: &mut T) {
        if self.state.is_over() {
            return;
        }
        let bytes = self.client.leave();
        self.send(transport, bytes);
        self.client.clear_events();
        self.state = SessionState::Left;
    }

    /// Where it is.
    pub fn state(&self) -> &SessionState {
        &self.state
    }

    /// What the last [`update`](Self::update) warned of.
    pub fn warning(&self) -> Option<&SessionWarning> {
        self.warning.as_ref()
    }

    /// The round's sim ([`RoomClient::sim`]): none before the first room,
    /// and the last one once the session is over.
    pub fn sim(&self) -> Option<&G::Sim> {
        self.client.sim()
    }

    /// What the steps the last [`update`](Self::update) applied made, in
    /// order: a screen plays each once.
    pub fn events(&self) -> &[<G::Sim as TickSim>::Event] {
        self.client.events()
    }

    /// Who rides each seat.
    pub fn roster(&self) -> &Roster {
        self.client.roster()
    }

    /// Each seat's rounds won.
    pub fn wins(&self) -> &[u32] {
        self.client.wins()
    }

    /// The round, the first 1; 0 before the first room.
    pub fn round(&self) -> u32 {
        self.client.round()
    }

    /// How the last round to end went ([`RoomClient::last_winner`]).
    pub fn last_winner(&self) -> Option<RoundEnd> {
        self.client.last_winner()
    }

    /// Counts a step of a busy wait, and asks again at its end.
    fn count_down<T: Transport + ?Sized>(&mut self, transport: &mut T) {
        if let SessionState::Busy { steps_left } = &mut self.state {
            *steps_left = steps_left.saturating_sub(1);
            if *steps_left == 0 {
                self.ask(transport);
            }
        }
    }

    /// Asks for a room.
    fn ask<T: Transport + ?Sized>(&mut self, transport: &mut T) {
        self.state = SessionState::Finding;
        self.unanswered = 0;
        self.send(transport, ClientMsg::Play.encode());
    }

    /// Takes what the transport saw. Another peer's events are passed over.
    fn handle<T: Transport + ?Sized>(&mut self, transport: &mut T, event: NetEvent) {
        match event {
            NetEvent::Connected(peer) if self.server.is_none() => {
                self.server = Some(peer);
                self.state = SessionState::Finding;
                let hello = core::mem::take(&mut self.hello);
                self.send(transport, hello);
            }
            NetEvent::Message { peer, bytes, .. } if self.server == Some(peer) => {
                match Frame::decode::<G>(&bytes) {
                    Ok(frame) => self.read(transport, frame),
                    Err(error) => self.state = SessionState::Lost(Lost::Broken(error)),
                }
            }
            NetEvent::Disconnected { peer, reason }
                if self.server.is_none_or(|server| server == peer) =>
            {
                self.state = SessionState::Lost(Lost::Link(reason));
            }
            NetEvent::Connected(_) | NetEvent::Message { .. } | NetEvent::Disconnected { .. } => {}
        }
    }

    /// Takes a frame: the handshake's are its own, the room's the client's.
    fn read<T: Transport + ?Sized>(&mut self, transport: &mut T, frame: Frame) {
        let finding = self.state == SessionState::Finding;
        match frame {
            Frame::Welcome if finding => self.ask(transport),
            Frame::Refused {
                why: Refusal::Busy { retry_after_s },
            } => {
                if finding {
                    let wait = u32::from(retry_after_s).saturating_mul(G::STEPS_PER_SECOND);
                    self.state = SessionState::Busy {
                        steps_left: wait.max(1),
                    };
                }
            }
            Frame::Refused { why } => self.state = SessionState::Refused(why),
            Frame::Closing => self.state = SessionState::Lost(Lost::Closing),
            frame => self.client.take(frame),
        }
    }

    /// The client's step, and what it has to send.
    fn play<T: Transport + ?Sized>(&mut self, transport: &mut T, input: &SeatInput) {
        match self.client.advance() {
            Advance::Resync(bytes) => self.send(transport, bytes),
            Advance::Desynced(bytes) => {
                self.warning = Some(SessionWarning::Desynced);
                self.send(transport, bytes);
            }
            Advance::Failed(error) => self.warning = Some(SessionWarning::Failed(error)),
            Advance::Silent => {
                self.state = SessionState::Lost(Lost::Silent);
                return;
            }
            Advance::Stepped(_) | Advance::Waiting | Advance::Closed => {}
        }
        match self.client.place() {
            Some(Joined::Seat(seat)) => self.state = SessionState::Riding { seat },
            Some(Joined::Watching) => self.state = SessionState::Watching,
            None => {}
        }
        if self.state == SessionState::Finding {
            self.unanswered = self.unanswered.saturating_add(1);
            if self.unanswered >= RoomClient::<G>::SILENCE {
                self.state = SessionState::Lost(Lost::Silent);
                return;
            }
        }
        // The room drops a watcher's input: one sent then would pass for
        // the held set the seat starts with.
        let changed = match self.state {
            SessionState::Riding { .. } => self.client.input(input),
            _ => None,
        };
        if let Some(bytes) = changed.or_else(|| self.client.alive()) {
            self.send(transport, bytes);
        }
    }

    /// Sends `bytes` after whatever still waits.
    fn send<T: Transport + ?Sized>(&mut self, transport: &mut T, bytes: Vec<u8>) {
        self.unsent.push_back(bytes);
        self.flush(transport);
    }

    /// Sends what waits, in order, while the transport has room for it.
    fn flush<T: Transport + ?Sized>(&mut self, transport: &mut T) {
        let Some(server) = self.server else {
            self.unsent.clear();
            return;
        };
        while let Some(bytes) = self.unsent.front() {
            let sent = transport.send(server, Channel::Reliable, bytes);
            if matches!(sent, Err(SendError::Full { .. })) {
                return;
            }
            // A link closed since the last poll is told at the next.
            self.unsent.pop_front();
        }
    }
}

#[cfg(test)]
mod tests;
