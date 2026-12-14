//! The fuzz driver of lockstep's messages (ADR-0172): what the fuzz crate's
//! `net_messages` target (`fuzz/`, outside the workspace) calls with
//! libFuzzer's bytes, and what `tests/fuzz.rs` replays the kept inputs of
//! `tests/fuzz-regressions/` through, on stable. The engine's own, behind
//! the `fuzz` feature: no game calls it.

use serde::{Deserialize, Serialize};
use shuyi_core::{ContentHash, Made, StateHash, state_hash};

use crate::lockstep::testing::TicTacToe;
use crate::lockstep::wire::Message;
use crate::lockstep::{Hello, LockstepSession, Seat, Setup};
use crate::{Channel, MemoryNetwork, Transport};

/// A command with more shapes than tic-tac-toe's square: a struct
/// variant, a tuple, a list, text, an option, a unit, and itself inside
/// itself, as deep as the bytes say (to the form's limit of 128 levels).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
enum Sample {
    Move { to: (i32, i32), path: Vec<u8> },
    Say(String),
    Pick(Option<u16>),
    Pass,
    Nest(Box<Sample>),
}

/// What one go at an input gave.
#[derive(Debug, PartialEq)]
struct Went {
    /// Whether it is a message of tic-tac-toe's command, and of
    /// [`Sample`]'s.
    decoded: (bool, bool),
    /// Why the session that read it stopped, if it did.
    stop: Option<String>,
    /// The session's hashes after it.
    hashes: Vec<StateHash>,
}

/// `input` decoded as a message, then read by a session as its one peer
/// sent it.
fn once(input: &[u8]) -> Went {
    let square = Message::<u8>::decode(input);
    if let Ok(message) = &square {
        same_again(message);
    }
    let sample = Message::<Sample>::decode(input);
    if let Ok(message) = &sample {
        same_again(message);
    }
    let setup = Setup::new(Made::new("fuzz", ContentHash(0)), 1);
    let start = state_hash(&TicTacToe::new()).unwrap_or_default();
    let mut net = MemoryNetwork::new();
    let (mut ours, mut theirs) = (net.endpoint(), net.endpoint());
    let session = LockstepSession::new(TicTacToe::new(), setup.clone(), TicTacToe::whose_turn);
    let Ok(mut session) = session else {
        unreachable!("tic-tac-toe hashes");
    };
    net.connect(ours.id(), theirs.id());
    net.step();
    session.update(&mut ours);
    let hello = Message::<u8>::Hello(Hello::new(&setup.with_seat(Seat(1)), 0, start));
    for bytes in [hello.encode().unwrap_or_default(), input.to_vec()] {
        let _ = theirs.send(ours.id(), Channel::Reliable, &bytes);
    }
    net.step();
    session.update(&mut ours);
    Went {
        decoded: (square.is_ok(), sample.is_ok()),
        stop: session.stop().map(ToString::to_string),
        hashes: session.hashes().to_vec(),
    }
}

/// Checks that a message decoded encodes to bytes that decode to it.
fn same_again<C>(message: &Message<C>)
where
    C: Serialize + for<'de> Deserialize<'de> + PartialEq + core::fmt::Debug,
{
    let bytes = message
        .encode()
        .unwrap_or_else(|e| panic!("{message:?} decoded but doesn't encode: {e}"));
    assert_eq!(
        Message::<C>::decode(&bytes).as_ref(),
        Ok(message),
        "{message:?} doesn't decode from its own bytes"
    );
}

/// `input` as a lockstep message, twice: decoded as a message of
/// tic-tac-toe's command and of a command of many shapes (a message that
/// decodes must encode to bytes that decode to it), then sent by a peer
/// whose hello passed to a session of tic-tac-toe, which reads it. Every
/// outcome is a message, a [`WireError`](crate::lockstep::WireError), or a
/// session that stops. Returns whether it decoded as either message.
///
/// # Panics
///
/// When decoding or the session panics, a decoded message doesn't come
/// back from its own bytes, or the two goes differ.
pub fn messages(input: &[u8]) -> bool {
    let first = once(input);
    let second = once(input);
    assert!(
        first == second,
        "the same bytes gave two results: first {first:?}, then {second:?}"
    );
    first.decoded.0 || first.decoded.1
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lockstep::Played;

    /// A command whose bytes don't bring it back: any one reads as 0.
    #[derive(Debug, PartialEq)]
    struct Forgetful(u8);

    impl Serialize for Forgetful {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
            serializer.serialize_u8(self.0)
        }
    }

    impl<'de> Deserialize<'de> for Forgetful {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
            u8::deserialize(deserializer).map(|_| Self(0))
        }
    }

    #[test]
    fn a_message_that_comes_back_from_its_bytes_passes() {
        same_again(&Message::<Forgetful>::Parted { turn: 1 });
        same_again(&Message::Turn {
            turn: 1,
            played: Played::new(Seat(0), Forgetful(0), StateHash(0)),
        });
    }

    #[test]
    #[cfg_attr(target_os = "wasi", ignore = "a panic aborts there")]
    #[should_panic(expected = "doesn't decode from its own bytes")]
    fn a_message_that_doesnt_come_back_from_its_bytes_fails() {
        same_again(&Message::Turn {
            turn: 1,
            played: Played::new(Seat(0), Forgetful(3), StateHash(0)),
        });
    }

    #[test]
    fn a_turn_a_hello_and_garbage_each_go_through_the_session() {
        let turn = Message::Turn {
            turn: 1,
            played: Played::new(Seat(1), 4u8, StateHash(0)),
        };
        let bytes = turn.encode().unwrap_or_default();
        assert!(messages(&bytes));
        // Seat 1 played on seat 0's turn: a desync.
        assert!(
            once(&bytes)
                .stop
                .is_some_and(|stop| stop.contains("played on seat 0's turn"))
        );
        let sample = Message::Turn {
            turn: 1,
            played: Played::new(Seat(1), Sample::Say("hi".to_owned()), StateHash(0)),
        };
        assert_eq!(
            once(&sample.encode().unwrap_or_default()).decoded,
            (false, true)
        );
        assert!(!messages(b"\x00\xff garbage"));
        // A sample nested 125 times: 126 variants, a level each, with the
        // message's and the played's, 128, the most; one more is too deep.
        let nest = |levels| {
            let command = (0..levels).fold(Sample::Pass, |inner, _| Sample::Nest(Box::new(inner)));
            Message::Turn {
                turn: 1,
                played: Played::new(Seat(0), command, StateHash(0)),
            }
        };
        let deepest = nest(125).encode().unwrap_or_default();
        assert_eq!(once(&deepest).decoded, (false, true));
        assert!(nest(126).encode().is_err());
        let deep = [&deepest[..9], &[4, 0, 0, 0], &deepest[9..]].concat();
        assert!(!messages(&deep));
    }
}
