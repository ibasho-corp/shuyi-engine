//! [`LockstepSession`]: lockstep over a game's `TurnRules`.

use core::fmt;

use serde::Serialize;
use serde::de::DeserializeOwned;
use shuyi_core::{HashError, StateHash, TurnRules, state_hash};

use super::{Desync, Exchange, Parted, Played, Seat, Setup, Stop};
use crate::transport::{PeerId, Transport};

/// A game's rules played in lockstep with its peers (the
/// [module docs](super)): this end plays its seat's commands with
/// [`command`](Self::command), and [`update`](Self::update) applies the
/// peers' as they come, in the same order on every end.
///
/// The rules are `Serialize` for their [`state_hash`], and their commands
/// cross the network as RON. The game says whose turn it is with a
/// `fn(&R) -> Seat`; a peer that plays out of turn, a command the rules
/// here refuse, or a state that hashes otherwise, is a [`Desync`].
///
/// ```
/// use shuyi_core::{ContentHash, Made, TurnRules};
/// use shuyi_net::lockstep::testing::TicTacToe;
/// use shuyi_net::lockstep::{CommandError, LockstepSession, Seat, Setup};
/// use shuyi_net::MemoryNetwork;
///
/// let setup = Setup::new(Made::new("tic-tac-toe 1", ContentHash(0)), 7);
/// let mut x = LockstepSession::new(TicTacToe::new(), setup.clone(), TicTacToe::whose_turn)?;
/// let mut o = LockstepSession::new(TicTacToe::new(), setup.with_seat(Seat(1)), TicTacToe::whose_turn)?;
/// let mut net = MemoryNetwork::new();
/// let (mut a, mut b) = (net.endpoint(), net.endpoint());
/// net.connect(a.id(), b.id());
///
/// // O can't play first.
/// assert_eq!(o.command(&mut b, 0), Err(CommandError::NotYourTurn { moving: Seat(0) }));
/// // X takes the centre, O a corner, X the far corner. A move reaches the
/// // other end, and the handshake ends, in two steps of this network.
/// for square in [4, 0, 8] {
///     for _ in 0..2 {
///         net.step();
///         x.update(&mut a);
///         o.update(&mut b);
///     }
///     let played = if x.my_turn() { x.command(&mut a, square) } else { o.command(&mut b, square) };
///     assert_eq!(played, Ok(vec![square]));
/// }
/// for _ in 0..2 {
///     net.step();
///     x.update(&mut a);
///     o.update(&mut b);
/// }
/// assert_eq!((x.turn(), o.turn()), (3, 3));
/// assert_eq!(x.hashes(), o.hashes());
/// assert_eq!(x.rules(), o.rules());
/// # Ok::<(), shuyi_core::HashError>(())
/// ```
pub struct LockstepSession<R: TurnRules> {
    rules: R,
    whose_turn: fn(&R) -> Seat,
    exchange: Exchange<R::Command>,
}

impl<R> LockstepSession<R>
where
    R: TurnRules + Serialize,
    R::Command: Serialize + DeserializeOwned + Clone,
{
    /// A session of `rules`, as every peer builds them (the same seed,
    /// the same content), for an end of `setup`; `whose_turn` says which
    /// seat plays the next command. Fails when the rules don't hash.
    pub fn new(rules: R, setup: Setup, whose_turn: fn(&R) -> Seat) -> Result<Self, HashError> {
        let start = state_hash(&rules)?;
        Ok(Self {
            rules,
            whose_turn,
            exchange: Exchange::new(setup, start),
        })
    }

    /// The rules, as every command played so far left them.
    pub fn rules(&self) -> &R {
        &self.rules
    }

    /// This end's seat.
    pub fn seat(&self) -> Seat {
        self.exchange.setup().seat()
    }

    /// The seat whose turn it is, as the game says.
    pub fn moving(&self) -> Seat {
        (self.whose_turn)(&self.rules)
    }

    /// Whether this end may play now: it isn't stopped, the game isn't
    /// over, and it is this end's seat's turn.
    pub fn my_turn(&self) -> bool {
        self.stop().is_none() && self.rules.outcome().is_none() && self.moving() == self.seat()
    }

    /// How many commands have been played.
    pub fn turn(&self) -> u32 {
        self.exchange.turn()
    }

    /// The state's hash before the first command and after each.
    pub fn hashes(&self) -> &[StateHash] {
        self.exchange.hashes()
    }

    /// The commands played, in order, each with its seat and hash: with
    /// the seed, the game's record.
    pub fn played(&self) -> &[Played<R::Command>] {
        self.exchange.played()
    }

    /// Why it stopped, once it has.
    pub fn stop(&self) -> Option<&Stop<R::Command>> {
        self.exchange.stop()
    }

    /// The desync it stopped at, if it did.
    pub fn desync(&self) -> Option<&Desync<R::Command>> {
        match self.stop() {
            Some(Stop::Desync(desync)) => Some(desync),
            _ => None,
        }
    }

    /// Each peer whose hello passed, with its seat.
    pub fn peers(&self) -> Vec<(PeerId, Seat)> {
        self.exchange.peers()
    }

    /// Whether every other seat has its peer.
    pub fn ready(&self) -> bool {
        self.exchange.ready()
    }

    /// The turn exchange under it, for a tool that shows it (the `net`
    /// channel of the debug view).
    pub fn exchange(&self) -> &Exchange<R::Command> {
        &self.exchange
    }

    /// Plays `command` for this end's seat: applies it and sends it to the
    /// peers, and returns what happened. Refused, it changes nothing and
    /// sends nothing.
    pub fn command<T: Transport + ?Sized>(
        &mut self,
        transport: &mut T,
        command: R::Command,
    ) -> Result<Vec<R::Event>, CommandError<R::Error>> {
        if self.stop().is_some() {
            return Err(CommandError::Stopped);
        }
        let (seat, moving) = (self.seat(), self.moving());
        if moving != seat {
            return Err(CommandError::NotYourTurn { moving });
        }
        let events = self.rules.apply(&command).map_err(CommandError::Refused)?;
        match state_hash(&self.rules) {
            Ok(hash) => self
                .exchange
                .play(transport, Played::new(seat, command, hash)),
            Err(error) => self.exchange.halt(Stop::Unhashable(error)),
        }
        Ok(events)
    }

    /// Reads what the transport got since the last call (each peer's
    /// handshake, a peer gone, the peers' commands, a desync they found)
    /// and applies each command that is next, in order. Returns what the
    /// commands applied did, in order. Call it once a frame.
    pub fn update<T: Transport + ?Sized>(&mut self, transport: &mut T) -> Vec<R::Event> {
        let mut events = Vec::new();
        for event in transport.poll() {
            self.exchange.handle(transport, event);
            self.play_next(transport, &mut events);
        }
        events
    }

    /// Applies every peer's command that is next.
    fn play_next<T: Transport + ?Sized>(&mut self, transport: &mut T, events: &mut Vec<R::Event>) {
        while let Some((peer, played)) = self.exchange.next_turn() {
            let moving = self.moving();
            if moving != played.seat {
                let parted = Parted::NotTheirTurn {
                    moving,
                    played: played.seat,
                };
                return self.exchange.part(transport, peer, played, parted);
            }
            match self.rules.apply(&played.command) {
                Ok(mut done) => events.append(&mut done),
                Err(_) => return self.exchange.part(transport, peer, played, Parted::Refused),
            }
            match state_hash(&self.rules) {
                Ok(hash) => self.exchange.confirm(transport, peer, played, hash),
                Err(error) => return self.exchange.halt(Stop::Unhashable(error)),
            }
        }
    }
}

impl<R> fmt::Debug for LockstepSession<R>
where
    R: TurnRules + fmt::Debug,
    R::Command: fmt::Debug,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LockstepSession")
            .field("rules", &self.rules)
            .field("exchange", &self.exchange)
            .finish_non_exhaustive()
    }
}

/// Why [`LockstepSession::command`] played nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum CommandError<E> {
    /// The session stopped ([`LockstepSession::stop`]).
    Stopped,
    /// It is another seat's turn.
    NotYourTurn {
        /// The seat whose turn it is.
        moving: Seat,
    },
    /// The rules refused the command, and why.
    Refused(E),
}

impl<E: fmt::Display> fmt::Display for CommandError<E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Stopped => f.write_str("the session stopped"),
            Self::NotYourTurn { moving } => write!(f, "it is {moving}'s turn"),
            Self::Refused(error) => write!(f, "the rules refused it: {error}"),
        }
    }
}

impl<E: fmt::Debug + fmt::Display> core::error::Error for CommandError<E> {}
