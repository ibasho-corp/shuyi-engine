//! Lockstep's messages and their bytes: each a [`Message`] written in RON
//! (ADR-0215), the game's command as its own serde type writes it, the
//! form a record of the game keeps it in. A turn game sends a few
//! messages a turn, so text costs nothing that matters, and a message
//! reads as what it says.
//!
//! The handshake's message, [`Message::Hello`], keeps its fields in every
//! [`PROTOCOL`](super::PROTOCOL): a peer of another version still reads
//! why it is refused.
//!
//! Decoding never panics: bytes that aren't a message, in UTF-8, are a
//! [`WireError`], and RON's own limit stops a message nested past 128
//! levels.
//!
//! ```
//! use shuyi_core::StateHash;
//! use shuyi_net::lockstep::wire::Message;
//! use shuyi_net::lockstep::{Played, Seat};
//!
//! let turn = Message::Turn { turn: 3, played: Played::new(Seat(1), 4u8, StateHash(0xbeef)) };
//! let bytes = turn.encode()?;
//! assert_eq!(
//!     String::from_utf8_lossy(&bytes),
//!     "Turn(turn:3,played:(seat:1,command:4,hash:48879))"
//! );
//! assert_eq!(Message::<u8>::decode(&bytes), Ok(turn));
//! assert!(Message::<u8>::decode(b"Turn(").is_err());
//! # Ok::<(), shuyi_net::lockstep::WireError>(())
//! ```

use core::fmt;

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use super::{Hello, Played};

/// A message between two peers of a match.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum Message<C> {
    /// The handshake, first on each link.
    Hello(Hello),
    /// A command the sender played, for its own seat.
    Turn {
        /// The command's number, the first 1.
        turn: u32,
        /// The command, its seat and the hash after it.
        played: Played<C>,
    },
    /// A command of any seat, played before the peer it is sent to came
    /// or came back: the catch-up its hello asked for. Its name is as long
    /// as `Turn`'s, so a turn that went live always fits a catch-up.
    Past {
        /// The command's number, the first 1.
        turn: u32,
        /// The command, its seat and the hash after it.
        played: Played<C>,
    },
    /// The sender found a desync at this turn, and stopped.
    Parted {
        /// The turn.
        turn: u32,
    },
}

impl<C: Serialize> Message<C> {
    /// Its bytes: RON, with no spaces. Fails only where the command's own
    /// `Serialize` does.
    pub fn encode(&self) -> Result<Vec<u8>, WireError> {
        ron::to_string(self)
            .map(String::into_bytes)
            .map_err(|e| WireError::new(e.to_string()))
    }
}

impl<C: DeserializeOwned> Message<C> {
    /// The message of `bytes`, or why they aren't one.
    pub fn decode(bytes: &[u8]) -> Result<Self, WireError> {
        ron::de::from_bytes(bytes).map_err(|e| WireError::new(e.to_string()))
    }
}

/// Bytes that aren't a lockstep message, and RON's reason.
///
/// ```
/// use shuyi_net::lockstep::wire::Message;
///
/// let error = Message::<u8>::decode(b"Hello").unwrap_err();
/// assert!(error.to_string().starts_with("not a lockstep message: "));
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct WireError {
    /// RON's reason, with where it stopped.
    pub reason: String,
}

impl WireError {
    fn new(reason: String) -> Self {
        Self { reason }
    }
}

impl fmt::Display for WireError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "not a lockstep message: {}", self.reason)
    }
}

impl core::error::Error for WireError {}

/// A [`StateHash`](shuyi_core::StateHash) as its `u64`, for serde.
pub(super) mod hash {
    use serde::{Deserialize, Deserializer, Serializer};
    use shuyi_core::StateHash;

    #[allow(clippy::trivially_copy_pass_by_ref)] // serde's `with` passes a reference
    pub fn serialize<S: Serializer>(hash: &StateHash, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_u64(hash.0)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<StateHash, D::Error> {
        u64::deserialize(deserializer).map(StateHash)
    }
}
