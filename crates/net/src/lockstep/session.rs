//! [`LockstepSession`]: lockstep over a game's `TurnRules`.

use core::fmt;

use serde::Serialize;
use serde::de::DeserializeOwned;
use shuyi_core::{HashError, StateHash, TurnRules, state_hash};

use super::{Desync, Exchange, Parted, Played, Seat, Setup, Stop, Unplayable, WireError};
use crate::transport::{PeerId, Transport};

/// A game's rules played in lockstep with its peers (the
/// [module docs](super)): this end plays its seat's commands with
/// [`command`](Self::command), and [`update`](Self::update) applies the
/// peers' as they come, in the same order on every end.
///
/// The rules are `Serialize` for their [`state_hash`], and their commands
/// cross the network in lockstep's binary form ([`wire`](super::wire)).
/// The game says whose turn it is with a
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
    /// over, it is this end's seat's turn, and it has caught up with its
    /// peers ([`Exchange::caught_up`]): every other seat has greeted it, and
    /// it has played every command a peer's hello said that peer had.
    pub fn my_turn(&self) -> bool {
        self.stop().is_none()
            && self.rules.outcome().is_none()
            && self.moving() == self.seat()
            && self.exchange.caught_up()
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
    /// sends nothing; but see [`CommandError::Unhashable`].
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
        if !self.exchange.caught_up() {
            return Err(CommandError::Waiting);
        }
        self.exchange
            .admit(transport, &command)
            .map_err(|unplayable| match unplayable {
                Unplayable::Unencodable(error) => CommandError::Unencodable(error),
                Unplayable::TooLarge { len, max } => CommandError::TooLarge { len, max },
            })?;
        let events = self.rules.apply(&command).map_err(CommandError::Refused)?;
        match state_hash(&self.rules) {
            Ok(hash) => {
                // Admitted above: `play` takes it.
                let _ = self
                    .exchange
                    .play(transport, Played::new(seat, command, hash));
                Ok(events)
            }
            Err(error) => {
                self.exchange.halt(Stop::Unhashable(error.clone()));
                Err(CommandError::Unhashable(error))
            }
        }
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

/// Why [`LockstepSession::command`] played nothing, or sent nothing.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum CommandError<E> {
    /// The session stopped ([`LockstepSession::stop`]).
    Stopped,
    /// It is another seat's turn.
    NotYourTurn {
        /// The seat whose turn it is.
        moving: Seat,
    },
    /// It hasn't caught up with its peers yet ([`Exchange::caught_up`]): a
    /// seat hasn't greeted it, or a peer has played commands it hasn't.
    Waiting,
    /// The rules refused the command, and why.
    Refused(E),
    /// It doesn't encode (its `Serialize` refused, or it holds what
    /// lockstep's form doesn't), or its bytes don't decode again: it is
    /// played nowhere.
    Unencodable(WireError),
    /// Its message is longer than the transport carries
    /// ([`Transport::max_message`]), or than [`MAX_TURN`](super::MAX_TURN) whatever the
    /// transport: it is played nowhere, so it never reaches some peers and
    /// not others, and every peer that keeps a turn can send it again.
    TooLarge {
        /// The message's length, in bytes, at its longest.
        len: usize,
        /// The most the transport carries, in bytes.
        max: usize,
    },
    /// The rules **applied** the command, but their state then didn't hash
    /// (its `Serialize` refused): the command wasn't sent, and the session
    /// stopped ([`Stop::Unhashable`]). Don't play it again.
    Unhashable(HashError),
}

impl<E: fmt::Display> fmt::Display for CommandError<E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Stopped => f.write_str("the session stopped"),
            Self::NotYourTurn { moving } => write!(f, "it is {moving}'s turn"),
            Self::Waiting => f.write_str("it hasn't caught up with its peers yet"),
            Self::Refused(error) => write!(f, "the rules refused it: {error}"),
            Self::Unencodable(error) => write!(f, "it doesn't encode: {error}"),
            Self::TooLarge { len, max } => {
                write!(
                    f,
                    "its message of {len} bytes is over the transport's {max}"
                )
            }
            Self::Unhashable(error) => write!(f, "applied, but not sent: {error}"),
        }
    }
}

impl<E: fmt::Debug + fmt::Display> core::error::Error for CommandError<E> {}

#[cfg(test)]
mod tests {
    use serde::ser::Error as _;
    use serde::{Serialize, Serializer};
    use shuyi_core::{ContentHash, Made};

    use super::*;
    use crate::lockstep::MAX_TURN;
    use crate::lockstep::wire::Message;
    use crate::{MemoryEndpoint, MemoryNetwork};

    /// A count two seats take turns adding one to, whose state won't hash
    /// at 2.
    #[derive(Debug, Clone, PartialEq)]
    struct Fragile(u8);

    impl Serialize for Fragile {
        fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
            if self.0 == 2 {
                return Err(S::Error::custom("two"));
            }
            serializer.serialize_u8(self.0)
        }
    }

    impl TurnRules for Fragile {
        type Command = u8;
        type Event = u8;
        type Error = &'static str;
        type Outcome = ();

        fn check(&self, add: &u8) -> Result<(), &'static str> {
            if *add == 1 { Ok(()) } else { Err("add one") }
        }

        fn apply(&mut self, add: &u8) -> Result<Vec<u8>, &'static str> {
            self.check(add)?;
            self.0 += 1;
            Ok(vec![self.0])
        }

        fn legal_commands(&self) -> Vec<u8> {
            vec![1]
        }

        fn outcome(&self) -> Option<()> {
            None
        }
    }

    fn whose(count: &Fragile) -> Seat {
        Seat(count.0 % 2)
    }

    /// Two ends of a count over one network, not yet stepped.
    fn pair() -> (
        MemoryNetwork,
        [(MemoryEndpoint, LockstepSession<Fragile>); 2],
    ) {
        let mut net = MemoryNetwork::new();
        let setup = Setup::new(Made::new("count", ContentHash(1)), 3);
        let session = |seat| {
            let setup = setup.clone().with_seat(Seat(seat));
            LockstepSession::new(Fragile(0), setup, whose).unwrap_or_else(|e| panic!("{e}"))
        };
        let ends = [(net.endpoint(), session(0)), (net.endpoint(), session(1))];
        net.connect(ends[0].0.id(), ends[1].0.id());
        (net, ends)
    }

    /// Moves `net` a step, and both ends read; what each end's peers did.
    fn step(
        net: &mut MemoryNetwork,
        ends: &mut [(MemoryEndpoint, LockstepSession<Fragile>); 2],
    ) -> [Vec<u8>; 2] {
        net.step();
        ends.each_mut().map(|(link, session)| session.update(link))
    }

    #[test]
    fn a_session_waits_for_its_peer_then_plays_its_turns_and_stops_when_its_state_wont_hash() {
        let (mut net, mut ends) = pair();
        let [(a, x), (b, o)] = &mut ends;
        assert!(!x.ready() && !x.my_turn());
        assert_eq!(x.command(a, 1), Err(CommandError::Waiting));
        assert_eq!(
            o.command(b, 1),
            Err(CommandError::NotYourTurn { moving: Seat(0) })
        );
        for _ in 0..2 {
            step(&mut net, &mut ends);
        }
        let [(a, x), (_, o)] = &mut ends;
        assert!(x.ready() && o.ready() && x.my_turn() && !o.my_turn());
        assert_eq!(x.command(a, 5), Err(CommandError::Refused("add one")));
        assert_eq!(x.command(a, 1), Ok(vec![1]));
        assert_eq!(step(&mut net, &mut ends), [Vec::<u8>::new(), vec![1]]);

        // O's command applies, then its state won't hash: not sent.
        let [(_, x), (b, o)] = &mut ends;
        let two = HashError("two".to_owned());
        assert_eq!(o.command(b, 1), Err(CommandError::Unhashable(two.clone())));
        assert_eq!(o.rules(), &Fragile(2));
        assert_eq!(o.stop(), Some(&Stop::Unhashable(two)));
        assert_eq!(o.command(b, 1), Err(CommandError::Stopped));
        assert!(format!("{o:?}").starts_with("LockstepSession { rules: Fragile(2)"));
        assert_eq!(x.turn(), 1);
        assert_eq!(step(&mut net, &mut ends), [Vec::<u8>::new(), Vec::new()]);
        assert_eq!(ends[0].1.turn(), 1, "nothing came");
    }

    #[test]
    fn a_command_longer_than_the_transport_carries_is_refused_before_it_is_applied() {
        let (mut net, mut ends) = pair();
        for _ in 0..2 {
            step(&mut net, &mut ends);
        }
        let [(a, x), _] = &mut ends;
        assert_eq!(a.max_message(), Some(64 * 1024));
        net.set_max_message(12);
        let len = match x.command(a, 1) {
            Err(CommandError::TooLarge { len, max: 12 }) => len,
            other => panic!("not refused for its length: {other:?}"),
        };
        assert!(len > 12, "{len}");
        assert_eq!((x.rules(), x.turn(), x.stop()), (&Fragile(0), 0, None));
        // As long as the transport carries: it goes.
        net.set_max_message(len);
        assert_eq!(x.command(a, 1), Ok(vec![1]));
        assert_eq!(step(&mut net, &mut ends), [Vec::<u8>::new(), vec![1]]);
    }

    /// A command that won't serialize, and one that serializes as its
    /// number alone and reads any value back, as an untagged enum does.
    #[derive(Debug, Clone, PartialEq)]
    enum Mute {
        Quiet,
        Loose(u8),
    }

    impl Serialize for Mute {
        fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
            match self {
                Self::Quiet => Err(S::Error::custom("mute")),
                Self::Loose(n) => serializer.serialize_u8(*n),
            }
        }
    }

    impl<'de> serde::Deserialize<'de> for Mute {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
            serde::de::IgnoredAny::deserialize(deserializer).map(|_| Self::Loose(0))
        }
    }

    /// A count any command of [`Mute`] adds one to, seat 0's to play.
    #[derive(Debug, Clone, PartialEq, Serialize)]
    struct Silent(u8);

    impl TurnRules for Silent {
        type Command = Mute;
        type Event = u8;
        type Error = &'static str;
        type Outcome = ();

        fn check(&self, _: &Mute) -> Result<(), &'static str> {
            Ok(())
        }

        fn apply(&mut self, _: &Mute) -> Result<Vec<u8>, &'static str> {
            self.0 += 1;
            Ok(vec![self.0])
        }

        fn legal_commands(&self) -> Vec<Mute> {
            vec![Mute::Quiet]
        }

        fn outcome(&self) -> Option<()> {
            None
        }
    }

    #[test]
    fn a_command_that_doesnt_encode_is_refused_before_it_is_applied() {
        let mut net = MemoryNetwork::new();
        let setup = Setup::new(Made::new("silent", ContentHash(1)), 3);
        let session = |seat| {
            let setup = setup.clone().with_seat(Seat(seat));
            LockstepSession::new(Silent(0), setup, |_| Seat(0)).unwrap_or_else(|e| panic!("{e}"))
        };
        let (mut a, mut b) = (net.endpoint(), net.endpoint());
        let (mut x, mut o) = (session(0), session(1));
        net.connect(a.id(), b.id());
        for _ in 0..2 {
            net.step();
            x.update(&mut a);
            o.update(&mut b);
        }
        assert!(x.my_turn());
        let refused = [
            (Mute::Quiet, "mute"),
            (Mute::Loose(1), "a type that reads any value"),
        ];
        for (command, why) in refused {
            match x.command(&mut a, command) {
                Err(CommandError::Unencodable(error)) => {
                    assert!(error.reason.contains(why), "{error}");
                }
                other => panic!("not refused as unencodable: {other:?}"),
            }
            assert_eq!((x.rules(), x.turn(), x.stop()), (&Silent(0), 0, None));
        }
        // Nothing went to the peer.
        net.step();
        o.update(&mut b);
        assert_eq!((o.turn(), o.stop()), (0, None));
    }

    /// Words said in turn, seat 0 then seat 1.
    #[derive(Debug, Clone, Default, PartialEq, Serialize)]
    struct Words(Vec<String>);

    impl TurnRules for Words {
        type Command = String;
        type Event = usize;
        type Error = &'static str;
        type Outcome = ();

        fn check(&self, _: &String) -> Result<(), &'static str> {
            Ok(())
        }

        fn apply(&mut self, word: &String) -> Result<Vec<usize>, &'static str> {
            self.0.push(word.clone());
            Ok(vec![self.0.len()])
        }

        fn legal_commands(&self) -> Vec<String> {
            Vec::new()
        }

        fn outcome(&self) -> Option<()> {
            None
        }
    }

    #[test]
    fn a_command_longer_than_the_turn_bound_is_refused_whatever_the_transport() {
        let mut net = MemoryNetwork::new();
        let setup = Setup::new(Made::new("words", ContentHash(1)), 3);
        let whose = |words: &Words| Seat(u8::from(words.0.len() % 2 == 1));
        let session = |seat| {
            let setup = setup.clone().with_seat(Seat(seat));
            LockstepSession::new(Words::default(), setup, whose).unwrap_or_else(|e| panic!("{e}"))
        };
        let (mut a, mut b) = (net.endpoint(), net.endpoint());
        let (mut x, mut o) = (session(0), session(1));
        net.connect(a.id(), b.id());
        for _ in 0..2 {
            net.step();
            x.update(&mut a);
            o.update(&mut b);
        }
        // The network carries 64 KiB; a turn may be 16.
        let long = "x".repeat(MAX_TURN);
        match x.command(&mut a, long) {
            Err(CommandError::TooLarge { len, max: MAX_TURN }) => assert!(len > MAX_TURN),
            other => panic!("not refused for its length: {other:?}"),
        }
        assert_eq!((x.turn(), x.rules()), (0, &Words::default()));
        assert_eq!(x.command(&mut a, "hello".to_owned()), Ok(vec![1]));
    }

    #[test]
    fn each_command_error_says_why() {
        let wire = Message::<u8>::decode(b"Hello").unwrap_err();
        let unencodable = format!("it doesn't encode: {wire}");
        let cases: [(CommandError<&str>, &str); 7] = [
            (CommandError::Unencodable(wire), &unencodable),
            (CommandError::Stopped, "the session stopped"),
            (
                CommandError::NotYourTurn { moving: Seat(1) },
                "it is seat 1's turn",
            ),
            (
                CommandError::Waiting,
                "it hasn't caught up with its peers yet",
            ),
            (
                CommandError::Refused("taken"),
                "the rules refused it: taken",
            ),
            (
                CommandError::TooLarge { len: 80, max: 60 },
                "its message of 80 bytes is over the transport's 60",
            ),
            (
                CommandError::Unhashable(HashError("two".to_owned())),
                "applied, but not sent: the state could not be hashed: two",
            ),
        ];
        for (error, text) in cases {
            assert_eq!(error.to_string(), text);
        }
    }
}
