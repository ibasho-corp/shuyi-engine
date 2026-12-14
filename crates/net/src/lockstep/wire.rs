//! Lockstep's messages and their bytes: each a [`Message`] in a binary
//! form of this crate's own (ADR-0218), the game's command as its own
//! serde type writes it. The form isn't self-describing: integers
//! little-endian at their fixed width, a string's or a list's length as a
//! `u32`, an option a byte before its value, a variant its index as a
//! `u32`, fields in order and unnamed, and no float.
//!
//! The handshake's message, [`Message::Hello`], keeps its variant and its
//! fields in every [`PROTOCOL`](super::PROTOCOL): a peer of another
//! version still reads why it is refused.
//!
//! Decoding never panics: bytes that aren't a message are a
//! [`WireError`], a message nested past 128 levels among them.
//!
//! ```
//! use shuyi_core::StateHash;
//! use shuyi_net::lockstep::wire::Message;
//! use shuyi_net::lockstep::{Played, Seat};
//!
//! let turn = Message::Turn { turn: 3, played: Played::new(Seat(1), 4u8, StateHash(0xbeef)) };
//! let bytes = turn.encode()?;
//! // The variant, the turn, the seat, the command, the hash.
//! assert_eq!(bytes, [1, 0, 0, 0, 3, 0, 0, 0, 1, 4, 0xef, 0xbe, 0, 0, 0, 0, 0, 0]);
//! assert_eq!(Message::<u8>::decode(&bytes), Ok(turn));
//! assert!(Message::<u8>::decode(&bytes[..10]).is_err());
//! # Ok::<(), shuyi_net::lockstep::WireError>(())
//! ```

use core::fmt;

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use super::{Hello, Played};

mod form;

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
    /// Its bytes ([module docs](self)). Fails where the command's own
    /// `Serialize` does, and where the command holds what the form
    /// doesn't: a float, a field skipped, a value nested past 128 levels,
    /// or a list of more items than the bytes after it (of `()`).
    pub fn encode(&self) -> Result<Vec<u8>, WireError> {
        form::to_bytes(self).map_err(|e| WireError::new(e.to_string()))
    }
}

impl<C: DeserializeOwned> Message<C> {
    /// The message of `bytes`, or why they aren't one.
    pub fn decode(bytes: &[u8]) -> Result<Self, WireError> {
        form::from_bytes(bytes).map_err(|e| WireError::new(e.to_string()))
    }
}

/// Bytes that aren't a lockstep message, or a message that has no bytes,
/// and why.
///
/// ```
/// use shuyi_net::lockstep::wire::Message;
///
/// let error = Message::<u8>::decode(&[3, 0, 0, 0, 1, 0, 0, 0, 9]).unwrap_err();
/// assert_eq!(error.to_string(), "not a lockstep message: after the message, 1 left over");
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct WireError {
    /// The reason, in words.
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
