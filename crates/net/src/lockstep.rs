//! Lockstep for turn games (ADR-0006 §1–§2, ADR-0215): every peer runs
//! the same [`TurnRules`](shuyi_core::TurnRules) from the same seed and
//! sends only its commands, so every peer applies every command in the
//! same order and stays the same game.
//!
//! - **The handshake.** On each link a peer says [`Hello`] first: its
//!   build's [`Made`], the match's seed and seats, its own [`Seat`], and
//!   how far it has played. A build, seed or seat that isn't the match's
//!   stops the session with a [`Refusal`] naming what differs.
//! - **Who commands when.** The game says whose turn it is (a
//!   `fn(&R) -> Seat`): only that seat's peer may play the next command.
//! - **The hashes.** Each command travels with the state's hash after it
//!   ([`state_hash`](shuyi_core::state_hash)); a peer that gets another
//!   hash, or whose rules refuse the command, has found a [`Desync`]: the
//!   session stops at that command, tells its peers, and both keep their
//!   record.
//! - **Reconnecting** is replaying the history: a peer that comes back,
//!   or one that starts afresh, says how far it is in its `Hello`, and
//!   its peers send it every command since.
//!
//! [`LockstepSession`] runs it over a game's rules; [`Exchange`] is its
//! turn exchange alone (the handshake, the numbered turns in one order,
//! the hashes and the catch-up), which knows no rules. Every message goes
//! on the `Reliable` channel. Lockstep between peers is for friends: every
//! peer holds the whole state, the seed included (ADR-0006 §4).
//!
//! [`LockstepSession`]'s example plays a game of `testing::TicTacToe`
//! (the `testing` feature) between two ends of a
//! [`MemoryNetwork`](crate::MemoryNetwork).

use core::fmt;

use serde::{Deserialize, Serialize};
use shuyi_core::made::Mismatch;
use shuyi_core::{HashError, Made, StateHash};

use crate::transport::{PeerId, SendError};

mod exchange;
mod session;
pub mod wire;

#[cfg(feature = "debug")]
#[cfg_attr(docsrs, doc(cfg(feature = "debug")))]
pub mod debug;
#[cfg(feature = "commit-reveal")]
#[cfg_attr(docsrs, doc(cfg(feature = "commit-reveal")))]
pub mod reveal;
#[cfg(feature = "testing")]
#[cfg_attr(docsrs, doc(cfg(feature = "testing")))]
pub mod testing;

pub use exchange::{Exchange, MAX_AHEAD, MAX_TURN};
pub use session::{CommandError, LockstepSession};
pub use wire::WireError;

/// The version of lockstep's messages: peers of other versions refuse
/// each other.
pub const PROTOCOL: u16 = 2;

/// A player's place in a match, from 0: each peer holds one, and the game
/// says which one may play the next command.
///
/// ```
/// use shuyi_net::lockstep::Seat;
///
/// assert_eq!(Seat(1).to_string(), "seat 1");
/// ```
#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
#[serde(transparent)]
pub struct Seat(pub u8);

impl fmt::Display for Seat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "seat {}", self.0)
    }
}

/// What this end plays: its build's stamp, the match's seed and seats, and
/// its own seat. Every peer of a match has the same but the seat.
///
/// ```
/// use shuyi_core::{ContentHash, Made};
/// use shuyi_net::lockstep::{Seat, Setup};
///
/// let made = Made::new("chess 1.0", ContentHash(0x1a2b));
/// let setup = Setup::new(made, 42).with_seats(3).with_seat(Seat(2));
/// assert_eq!((setup.seed(), setup.seats(), setup.seat()), (42, 3, Seat(2)));
/// // Two seats and seat 0 unless set.
/// let first = Setup::new(setup.made().clone(), 42);
/// assert_eq!((first.seats(), first.seat()), (2, Seat(0)));
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct Setup {
    made: Made,
    seed: u64,
    seats: u8,
    seat: Seat,
}

impl Setup {
    /// A match of build `made` and seed `seed` (the one the game's rules
    /// were built from), of two seats, this end in seat 0.
    pub fn new(made: Made, seed: u64) -> Self {
        Self {
            made,
            seed,
            seats: 2,
            seat: Seat(0),
        }
    }

    /// The match's number of seats, one peer each.
    #[must_use]
    pub fn with_seats(mut self, seats: u8) -> Self {
        self.seats = seats;
        self
    }

    /// This end's seat.
    #[must_use]
    pub fn with_seat(mut self, seat: Seat) -> Self {
        self.seat = seat;
        self
    }

    /// This build's stamp.
    pub fn made(&self) -> &Made {
        &self.made
    }

    /// The match's seed.
    pub fn seed(&self) -> u64 {
        self.seed
    }

    /// The match's number of seats.
    pub fn seats(&self) -> u8 {
        self.seats
    }

    /// This end's seat.
    pub fn seat(&self) -> Seat {
        self.seat
    }

    /// Whether a peer that says `hello` may join this match: the same
    /// protocol, build, seed and seats, and a seat of the match that isn't
    /// this end's. Otherwise what differs, the first in that order.
    ///
    /// ```
    /// use shuyi_core::{ContentHash, Made, StateHash};
    /// use shuyi_net::lockstep::{Hello, Refusal, Seat, Setup};
    ///
    /// let ours = Setup::new(Made::new("demo 1", ContentHash(7)), 9);
    /// let theirs = Setup::new(Made::new("demo 1", ContentHash(7)), 9).with_seat(Seat(1));
    /// assert_eq!(ours.check(&Hello::new(&theirs, 0, StateHash(5))), Ok(()));
    ///
    /// let reseeded = Setup::new(Made::new("demo 1", ContentHash(7)), 10).with_seat(Seat(1));
    /// let why = ours.check(&Hello::new(&reseeded, 0, StateHash(5))).unwrap_err();
    /// assert_eq!(why, Refusal::Seed { ours: 9, theirs: 10 });
    /// assert_eq!(why.to_string(), "the match's seed is 9, theirs 10");
    /// ```
    pub fn check(&self, hello: &Hello) -> Result<(), Refusal> {
        if hello.protocol != PROTOCOL {
            return Err(Refusal::Protocol {
                ours: PROTOCOL,
                theirs: hello.protocol,
            });
        }
        hello.made.check(&self.made).map_err(Refusal::Build)?;
        if hello.seed != self.seed {
            return Err(Refusal::Seed {
                ours: self.seed,
                theirs: hello.seed,
            });
        }
        if hello.seats != self.seats {
            return Err(Refusal::Seats {
                ours: self.seats,
                theirs: hello.seats,
            });
        }
        if hello.seat == self.seat || hello.seat.0 >= self.seats {
            return Err(Refusal::Seat(hello.seat));
        }
        Ok(())
    }
}

/// What a peer says first on each link: its build and match, its seat,
/// and how far it has played, so the other end can check its record
/// against its own and send it what it lacks.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Hello {
    /// Its version of these messages ([`PROTOCOL`]).
    pub protocol: u16,
    /// Its build's stamp.
    pub made: Made,
    /// The match's seed, as it was told.
    pub seed: u64,
    /// The match's number of seats.
    pub seats: u8,
    /// Its seat.
    pub seat: Seat,
    /// How many commands it has played.
    pub have: u32,
    /// Its state's hash after them.
    #[serde(with = "wire::hash")]
    pub hash: StateHash,
}

impl Hello {
    /// What an end of `setup` says, having played `have` commands to a
    /// state of hash `hash`.
    pub fn new(setup: &Setup, have: u32, hash: StateHash) -> Self {
        Self {
            protocol: PROTOCOL,
            made: setup.made.clone(),
            seed: setup.seed,
            seats: setup.seats,
            seat: setup.seat,
            have,
            hash,
        }
    }
}

/// Why a peer's [`Hello`] was refused: what differs, theirs beside ours.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Refusal {
    /// It speaks another version of these messages.
    Protocol {
        /// This end's [`PROTOCOL`].
        ours: u16,
        /// Theirs.
        theirs: u16,
    },
    /// Its build isn't this one: [`Made::check`]'s parts that differ.
    Build(Mismatch),
    /// It was told another seed.
    Seed {
        /// This end's.
        ours: u64,
        /// Theirs.
        theirs: u64,
    },
    /// It was told another number of seats.
    Seats {
        /// This end's.
        ours: u8,
        /// Theirs.
        theirs: u8,
    },
    /// Its seat is this end's, or past the match's seats.
    Seat(Seat),
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Protocol { ours, theirs } => {
                write!(f, "lockstep's protocol is {ours} here, theirs {theirs}")
            }
            Self::Build(mismatch) => write!(f, "another build: {mismatch}"),
            Self::Seed { ours, theirs } => write!(f, "the match's seed is {ours}, theirs {theirs}"),
            Self::Seats { ours, theirs } => {
                write!(f, "the match has {ours} seats, theirs {theirs}")
            }
            Self::Seat(seat) => write!(f, "{seat} is this end's or no seat of the match"),
        }
    }
}

/// A command played, by its seat, and the state's hash after it.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Played<C> {
    /// The seat that played it.
    pub seat: Seat,
    /// The command.
    pub command: C,
    /// The state's hash after it, on the end that played it.
    #[serde(with = "wire::hash")]
    pub hash: StateHash,
}

impl<C> Played<C> {
    /// `command`, played by `seat`, leaving a state of hash `hash`.
    pub fn new(seat: Seat, command: C, hash: StateHash) -> Self {
        Self {
            seat,
            command,
            hash,
        }
    }
}

/// Why this end's turn of a command can't be played
/// ([`Exchange::admit`]): nothing is applied, recorded or sent.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Unplayable {
    /// The command doesn't encode (its `Serialize` refused, or it holds
    /// what lockstep's form doesn't), or its bytes don't decode again.
    Unencodable(WireError),
    /// Its message would be longer than the transport carries, or than
    /// [`MAX_TURN`].
    TooLarge {
        /// The message's length at its longest, in bytes.
        len: usize,
        /// The most the transport, or the bound, takes, in bytes.
        max: usize,
    },
}

/// Why a session stopped. A stopped session sends and applies nothing
/// more; its record stays.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Stop<C> {
    /// A peer's handshake wasn't this match's: the link to it is closed.
    Refused {
        /// The peer.
        peer: PeerId,
        /// What differs.
        why: Refusal,
    },
    /// A peer's game parted from this one.
    Desync(Desync<C>),
    /// A peer broke the protocol, or a send to it failed: the link to it
    /// is closed.
    Broken {
        /// The peer.
        peer: PeerId,
        /// How.
        why: Broken,
    },
    /// This end's state didn't hash: its `Serialize` refused.
    Unhashable(HashError),
}

impl<C> fmt::Display for Stop<C> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Refused { peer, why } => write!(f, "{peer} was refused: {why}"),
            Self::Desync(desync) => desync.fmt(f),
            Self::Broken { peer, why } => write!(f, "{peer} broke the protocol: {why}"),
            Self::Unhashable(error) => error.fmt(f),
        }
    }
}

/// Where a peer's game parted from this one: the first command whose
/// result differs, which `shuyi replay` finds again from both records.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Desync<C> {
    /// The command's number, the first 1; 0 when the states differed
    /// before any.
    pub turn: u32,
    /// The command, when this end knows it.
    pub command: Option<C>,
    /// The peer it parted from.
    pub peer: PeerId,
    /// How it showed.
    pub parted: Parted,
}

impl<C> fmt::Display for Desync<C> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "a desync with {} at turn {}: {}",
            self.peer, self.turn, self.parted
        )
    }
}

/// How a [`Desync`] showed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Parted {
    /// The state's hash after the command isn't theirs.
    Hashes {
        /// This end's.
        ours: StateHash,
        /// Theirs.
        theirs: StateHash,
    },
    /// This end's rules refused the command they played.
    Refused,
    /// It is another seat's turn here.
    NotTheirTurn {
        /// The seat whose turn it is here.
        moving: Seat,
        /// The seat that played.
        played: Seat,
    },
    /// The peer found it, and said so.
    Told,
}

impl fmt::Display for Parted {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Hashes { ours, theirs } => write!(f, "hash {ours} here, {theirs} there"),
            Self::Refused => f.write_str("the rules here refused their command"),
            Self::NotTheirTurn { moving, played } => {
                write!(f, "{played} played on {moving}'s turn")
            }
            Self::Told => f.write_str("they found it"),
        }
    }
}

/// How a peer broke the protocol.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Broken {
    /// It sent bytes that aren't a message.
    Wire(WireError),
    /// It played a turn as another seat, or said hello again for another
    /// seat than its own.
    OtherSeat {
        /// The seat it claimed.
        seat: Seat,
    },
    /// It sent a turn whose message, as this end would send it again, is
    /// longer than [`MAX_TURN`].
    TooLong {
        /// The message's length, in bytes.
        len: usize,
    },
    /// It sent turn 0, which no command is, or a turn [`MAX_AHEAD`] or
    /// more past the next one here.
    OutOfRange {
        /// The turn.
        turn: u32,
    },
    /// A send to it failed, other than for a closed link or a full queue
    /// (which closes the link, for the peer to come back): a message longer
    /// than the transport carries.
    Send(SendError),
}

impl fmt::Display for Broken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Wire(error) => error.fmt(f),
            Self::OtherSeat { seat } => write!(f, "it claimed {seat}, not its own"),
            Self::OutOfRange { turn } => write!(f, "turn {turn}, out of range"),
            Self::TooLong { len } => write!(f, "a turn of {len} bytes, over {MAX_TURN}"),
            Self::Send(error) => error.fmt(f),
        }
    }
}

#[cfg(test)]
mod tests;
