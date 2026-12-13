//! Rolls every seat takes part in, which no one seat chooses (ADR-0006 §4,
//! ADR-0215): commit-reveal, behind the `commit-reveal` feature.
//!
//! In lockstep every peer knows the seed, so a roll drawn from it is known
//! before it is made. A [`Roll`] draws from secrets instead: each seat
//! draws a [`Secret`] no peer can guess, and plays its [`Commitment`]
//! (SHA-256, which no one inverts or matches with another secret); once
//! every seat has committed, each plays its secret, and the roll's seed is
//! SHA-256 of every secret in seat order. A seat that knows the others'
//! secrets can no longer change its own, only refuse to show it: **a seat
//! that doesn't reveal forfeits.** A secret that isn't its commitment's
//! forfeits at once; one that never comes forfeits when the game says its
//! wait is over ([`Roll::forfeit`]: a time, a player leaving).
//!
//! That forfeit is this end's to declare, not a command: the seat it
//! names is the one that won't play, so no command of its can close the
//! roll, and no other seat may play in its turn. The game ends the match
//! on this end, and says why; a secret that comes after is too late.
//!
//! The steps go through the game's own commands, so they are in its
//! record and in every peer's order: the game's state holds the roll, its
//! commands carry the commitments and the secrets, and while a roll is
//! open the game's `whose_turn` is [`Roll::waiting_for`]. The secret's 32
//! bytes are the game's to draw, from its system's random bytes: this
//! crate has none.
//!
//! ```
//! use shuyi_net::lockstep::Seat;
//! use shuyi_net::lockstep::reveal::{Roll, Rolled, Secret};
//!
//! let secrets = [Secret::new([1; 32]), Secret::new([2; 32])];
//! let mut roll = Roll::new(2);
//! for (seat, secret) in (0..).map(Seat).zip(&secrets) {
//!     assert_eq!(roll.waiting_for(), Some(seat));
//!     roll.commit(seat, secret.commit(seat))?;
//! }
//! for (seat, secret) in (0..).map(Seat).zip(&secrets) {
//!     roll.reveal(seat, *secret)?;
//! }
//! let Some(Rolled::Seed(seed)) = roll.outcome() else { panic!("every seat revealed") };
//! // The same secrets, the same seed, on every peer.
//! assert_eq!(seed, 0x9ee8_fc5f_d5a1_e15b);
//!
//! // Seat 1 sees seat 0's secret, and keeps its own: it forfeits.
//! let mut roll = Roll::new(2);
//! roll.commit(Seat(0), secrets[0].commit(Seat(0)))?;
//! roll.commit(Seat(1), secrets[1].commit(Seat(1)))?;
//! roll.reveal(Seat(0), secrets[0])?;
//! assert_eq!(roll.outcome(), None);
//! assert_eq!(roll.forfeit(), Rolled::Forfeit(vec![Seat(1)]));
//! # Ok::<(), shuyi_net::lockstep::reveal::RollError>(())
//! ```

use core::fmt;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use super::Seat;

/// What a commitment hashes before its seat and secret.
const COMMIT_WORD: &[u8] = b"shuyi lockstep commit";
/// What a roll's seed hashes before the secrets.
const ROLL_WORD: &[u8] = b"shuyi lockstep roll";

/// A seat's secret part of a roll: 32 bytes its peers can't guess.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Secret([u8; 32]);

impl Secret {
    /// The secret of `bytes`, drawn where no peer can read them.
    pub const fn new(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }

    /// Its bytes.
    pub const fn bytes(&self) -> [u8; 32] {
        self.0
    }

    /// Its commitment, for `seat`: SHA-256 of a word of its own, the seat
    /// and the secret, so a seat can't play another seat's.
    pub fn commit(&self, seat: Seat) -> Commitment {
        let digest = Sha256::new()
            .chain_update(COMMIT_WORD)
            .chain_update([seat.0])
            .chain_update(self.0)
            .finalize();
        Commitment(digest.into())
    }
}

/// A secret's commitment ([`Secret::commit`]), played before any secret
/// is shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Commitment([u8; 32]);

impl Commitment {
    /// The commitment of `bytes`, as a peer's message carried it.
    pub const fn new(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }

    /// Its bytes.
    pub const fn bytes(&self) -> [u8; 32] {
        self.0
    }
}

/// One roll of a match's seats: every seat commits, in seat order, then
/// every seat reveals, in seat order ([`waiting_for`](Self::waiting_for)).
/// It serializes, to sit in the game's state and its hash; one read back
/// is checked to be a roll its steps could have made (a commitment and a
/// secret place for each seat, the steps in seat order with every
/// commitment before any secret, and its cheats the seats whose secret
/// isn't their commitment's).
///
/// ```
/// use shuyi_net::lockstep::reveal::Roll;
///
/// let roll = Roll::new(2);
/// let text = ron::to_string(&roll)?;
/// assert_eq!(ron::from_str::<Roll>(&text)?, roll);
/// let uneven = "(commitments: [], secrets: [None], cheats: [])";
/// assert!(ron::from_str::<Roll>(uneven).is_err());
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(try_from = "RollParts")]
pub struct Roll {
    /// Each seat's commitment, once played.
    commitments: Vec<Option<Commitment>>,
    /// Each seat's secret, once shown.
    secrets: Vec<Option<Secret>>,
    /// The seats whose secret wasn't their commitment's.
    cheats: Vec<Seat>,
}

impl Roll {
    /// A roll of `seats` seats, waiting for seat 0's commitment.
    pub fn new(seats: u8) -> Self {
        Self {
            commitments: vec![None; usize::from(seats)],
            secrets: vec![None; usize::from(seats)],
            cheats: Vec::new(),
        }
    }

    /// The seat whose step it is: the first without a commitment, then,
    /// once every seat has committed, the first that hasn't revealed.
    /// `None` once the roll is decided.
    pub fn waiting_for(&self) -> Option<Seat> {
        if !self.cheats.is_empty() {
            return None;
        }
        let at = first_none(&self.commitments).or_else(|| first_none(&self.secrets))?;
        u8::try_from(at).ok().map(Seat)
    }

    /// Plays `seat`'s commitment.
    pub fn commit(&mut self, seat: Seat, commitment: Commitment) -> Result<(), RollError> {
        self.step(seat, Step::Commit)?;
        self.commitments[usize::from(seat.0)] = Some(commitment);
        Ok(())
    }

    /// Shows `seat`'s secret. One that isn't its commitment's is taken, and
    /// the seat forfeits the roll.
    pub fn reveal(&mut self, seat: Seat, secret: Secret) -> Result<(), RollError> {
        self.step(seat, Step::Reveal)?;
        let at = usize::from(seat.0);
        if self.commitments[at] != Some(secret.commit(seat)) {
            self.cheats.push(seat);
        }
        self.secrets[at] = Some(secret);
        Ok(())
    }

    /// How the roll came out, once it has: its seed, from every secret, or
    /// the seat whose secret wasn't its commitment's, which forfeits.
    pub fn outcome(&self) -> Option<Rolled> {
        if !self.cheats.is_empty() {
            return Some(Rolled::Forfeit(self.cheats.clone()));
        }
        let secrets: Option<Vec<Secret>> = self.secrets.iter().copied().collect();
        secrets.map(|secrets| Rolled::Seed(seed(&secrets)))
    }

    /// How the roll ends when the game's wait for it is over: its
    /// [`outcome`](Self::outcome) once decided, else the seat it waits for
    /// forfeits, the one holding the roll up.
    pub fn forfeit(&self) -> Rolled {
        self.outcome()
            .unwrap_or_else(|| Rolled::Forfeit(self.waiting_for().into_iter().collect()))
    }

    /// The step the roll waits for, and whose.
    fn waiting(&self) -> Option<(Seat, Step)> {
        let step = if self.commitments.iter().all(Option::is_some) {
            Step::Reveal
        } else {
            Step::Commit
        };
        self.waiting_for().map(|seat| (seat, step))
    }

    /// Whether `seat` may take `step` now.
    fn step(&self, seat: Seat, step: Step) -> Result<(), RollError> {
        let waiting = self.waiting();
        if waiting != Some((seat, step)) {
            return Err(RollError {
                seat,
                step,
                waiting,
            });
        }
        Ok(())
    }
}

/// A [`Roll`] as it is read, before it is checked.
#[derive(Deserialize)]
struct RollParts {
    commitments: Vec<Option<Commitment>>,
    secrets: Vec<Option<Secret>>,
    cheats: Vec<Seat>,
}

impl TryFrom<RollParts> for Roll {
    type Error = &'static str;

    /// The roll, if its steps could have made it: as many secret places as
    /// commitments, no more than 255 seats, its steps in seat order with
    /// every commitment before any secret, and its cheat, if any, the seat
    /// that revealed last, whose secret isn't its commitment's.
    fn try_from(parts: RollParts) -> Result<Self, &'static str> {
        let RollParts {
            commitments,
            secrets,
            cheats,
        } = parts;
        if commitments.len() != secrets.len() || commitments.len() > usize::from(u8::MAX) {
            return Err("a roll has a commitment and a secret place for each of its seats");
        }
        let committed = commitments.iter().take_while(|c| c.is_some()).count();
        let revealed = secrets.iter().take_while(|s| s.is_some()).count();
        let in_order = commitments[committed..].iter().all(Option::is_none)
            && secrets[revealed..].iter().all(Option::is_none)
            && (revealed == 0 || committed == commitments.len());
        if !in_order {
            return Err("a roll's steps come in seat order, every commitment before any secret");
        }
        let found: Vec<Seat> = (0..=u8::MAX)
            .map(Seat)
            .zip(commitments.iter().zip(&secrets))
            .filter(|(seat, (commitment, secret))| {
                secret.is_some_and(|secret| **commitment != Some(secret.commit(*seat)))
            })
            .map(|(seat, _)| seat)
            .collect();
        // A roll ends at its first cheat: no seat reveals after it.
        if found.iter().any(|seat| usize::from(seat.0) + 1 != revealed) {
            return Err("a roll ends at its first cheat, the last seat that revealed");
        }
        if cheats != found {
            return Err("a roll's cheats are the seats whose secret isn't their commitment's");
        }
        Ok(Self {
            commitments,
            secrets,
            cheats,
        })
    }
}

/// Where the first part not yet played is.
fn first_none<T>(parts: &[Option<T>]) -> Option<usize> {
    parts.iter().position(Option::is_none)
}

/// A roll's seed: SHA-256 of a word of its own and the secrets in seat
/// order, its first 8 bytes little-endian.
fn seed(secrets: &[Secret]) -> u64 {
    let digest = secrets
        .iter()
        .fold(Sha256::new().chain_update(ROLL_WORD), |hash, secret| {
            hash.chain_update(secret.0)
        })
        .finalize();
    let mut first = [0; 8];
    first.copy_from_slice(&digest[..8]);
    u64::from_le_bytes(first)
}

/// How a [`Roll`] came out.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Rolled {
    /// The roll's seed, for the game's `SimRng`: the same on every peer.
    Seed(u64),
    /// These seats forfeit: they didn't reveal, or revealed another secret.
    Forfeit(Vec<Seat>),
}

/// A seat's step of a [`Roll`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Step {
    /// Playing its commitment.
    Commit,
    /// Showing its secret.
    Reveal,
}

impl fmt::Display for Step {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Commit => "commit",
            Self::Reveal => "reveal",
        })
    }
}

/// A step out of a [`Roll`]'s order.
///
/// ```
/// use shuyi_net::lockstep::Seat;
/// use shuyi_net::lockstep::reveal::{Roll, Secret};
///
/// let mut roll = Roll::new(2);
/// let error = roll.reveal(Seat(0), Secret::new([0; 32])).unwrap_err();
/// assert_eq!(error.to_string(), "seat 0 can't reveal: the roll waits for seat 0 to commit");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct RollError {
    /// The seat that stepped.
    pub seat: Seat,
    /// Its step.
    pub step: Step,
    /// The seat and the step the roll waits for; `None` once it is over.
    pub waiting: Option<(Seat, Step)>,
}

impl fmt::Display for RollError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} can't {}: the roll ", self.seat, self.step)?;
        match self.waiting {
            None => f.write_str("is over"),
            Some((seat, step)) => write!(f, "waits for {seat} to {step}"),
        }
    }
}

impl core::error::Error for RollError {}

#[cfg(test)]
mod tests {
    use super::*;

    fn secret(n: u8) -> Secret {
        Secret::new([n; 32])
    }

    /// A roll of `seats` where every seat commits to `secret(seat + base)`.
    fn committed(seats: u8, base: u8) -> Roll {
        let mut roll = Roll::new(seats);
        for seat in (0..seats).map(Seat) {
            roll.commit(seat, secret(seat.0 + base).commit(seat))
                .expect("in order");
        }
        roll
    }

    #[test]
    fn the_seed_is_every_secret_and_none_alone() {
        let rolled = |base| {
            let mut roll = committed(3, base);
            for seat in (0..3).map(Seat) {
                roll.reveal(seat, secret(seat.0 + base)).expect("in order");
            }
            roll.outcome()
        };
        assert_eq!(rolled(1), rolled(1));
        assert_ne!(rolled(1), rolled(2));
        let mut roll = committed(3, 1);
        roll.reveal(Seat(0), secret(1)).expect("in order");
        roll.reveal(Seat(1), secret(2)).expect("in order");
        let last = roll.clone();
        roll.reveal(Seat(2), secret(9)).expect("taken");
        assert_eq!(roll.outcome(), Some(Rolled::Forfeit(vec![Seat(2)])));
        assert_eq!(roll.waiting_for(), None);
        assert_eq!(last.forfeit(), Rolled::Forfeit(vec![Seat(2)]));
    }

    #[test]
    fn a_step_out_of_order_is_refused_and_changes_nothing() {
        let mut roll = Roll::new(2);
        let commit = secret(1).commit(Seat(1));
        let refused = roll.commit(Seat(1), commit).unwrap_err();
        assert_eq!(
            refused.to_string(),
            "seat 1 can't commit: the roll waits for seat 0 to commit"
        );
        assert_eq!(roll, Roll::new(2));
        let mut roll = committed(2, 0);
        let twice = roll.commit(Seat(0), commit).unwrap_err();
        assert_eq!(
            twice.to_string(),
            "seat 0 can't commit: the roll waits for seat 0 to reveal"
        );
        let early = roll.reveal(Seat(1), secret(1)).unwrap_err();
        assert_eq!(
            early.to_string(),
            "seat 1 can't reveal: the roll waits for seat 0 to reveal"
        );
        roll.reveal(Seat(0), secret(0)).expect("in order");
        roll.reveal(Seat(1), secret(1)).expect("in order");
        let after = roll.reveal(Seat(0), secret(0)).unwrap_err();
        assert_eq!(after.to_string(), "seat 0 can't reveal: the roll is over");
    }

    #[test]
    fn a_secret_and_a_commitment_give_back_their_bytes() {
        let bytes: [u8; 32] = core::array::from_fn(|n| u8::try_from(n).unwrap_or(0));
        assert_eq!(Secret::new(bytes).bytes(), bytes);
        assert_eq!(Commitment::new(bytes).bytes(), bytes);
        let commitment = Secret::new(bytes).commit(Seat(0));
        assert_eq!(Commitment::new(commitment.bytes()), commitment);
    }

    #[test]
    fn a_roll_read_back_is_one_its_steps_could_have_made() {
        // A roll half revealed, one done, and one a seat cheated in all come
        // back from their bytes.
        let mut half = committed(2, 3);
        half.reveal(Seat(0), secret(3)).expect("in order");
        let mut done = half.clone();
        done.reveal(Seat(1), secret(4)).expect("in order");
        let mut cheated = committed(2, 3);
        cheated.reveal(Seat(0), secret(9)).expect("in order");
        for roll in [Roll::new(2), committed(2, 3), half, done, cheated] {
            let text = ron::to_string(&roll).unwrap_or_default();
            assert_eq!(ron::from_str::<Roll>(&text).ok(), Some(roll), "{text}");
        }
        let none = "None";
        // A commitment and a secret are both 32 bytes: one form fits both.
        let some = ron::to_string(&Some(secret(1))).unwrap_or_default();
        let parts = |commitments: &[&str], secrets: &[&str], cheats: &str| {
            format!(
                "(commitments: [{}], secrets: [{}], cheats: [{cheats}])",
                commitments.join(","),
                secrets.join(",")
            )
        };
        // Seat 0's commitment and secret, which agree, and a secret that
        // isn't its commitment's.
        let commitment = ron::to_string(&Some(secret(1).commit(Seat(0)))).unwrap_or_default();
        let secret_1 = ron::to_string(&Some(secret(1))).unwrap_or_default();
        let wrong = [
            (
                parts(&[], &[none], ""),
                "a commitment and a secret place for each",
            ),
            (
                parts(&[none], &[&some], ""),
                "every commitment before any secret",
            ),
            (
                parts(&[none, &some], &[none, &some], ""),
                "every commitment before any secret",
            ),
            (
                parts(&[&some, none], &[&some, none], "0"),
                "every commitment before any secret",
            ),
            (
                parts(&[&some, &some], &[none, &some], ""),
                "every commitment before any secret",
            ),
            (parts(&[&some], &[none], "0"), "cheats are the seats"),
            (parts(&[&some], &[&some], "1"), "cheats are the seats"),
            (parts(&[&some], &[&some], ""), "cheats are the seats"),
            (parts(&[&some], &[&some], "0,0"), "cheats are the seats"),
            (
                parts(&[&some, &some], &[&some, &some], "0,1"),
                "ends at its first cheat",
            ),
            (
                parts(&[&some, &some], &[&some, &some], "0"),
                "ends at its first cheat",
            ),
            (
                parts(&[&commitment], &[&secret_1], "0"),
                "cheats are the seats",
            ),
        ];
        for (text, why) in wrong {
            let error = ron::from_str::<Roll>(&text).expect_err(&text).to_string();
            assert!(error.contains(why), "{text}: {error}");
        }
        assert!(ron::from_str::<Roll>(&parts(&[&commitment], &[&secret_1], "")).is_ok());
        assert!(ron::from_str::<Roll>(&parts(&[&some], &[&some], "0")).is_ok());
        // 255 seats, the most a `Seat` numbers, and no more.
        let most = vec![none; 255];
        assert!(ron::from_str::<Roll>(&parts(&most, &most, "")).is_ok());
        let many = vec![none; 256];
        assert!(ron::from_str::<Roll>(&parts(&many, &many, "")).is_err());
    }

    #[test]
    fn a_wait_over_forfeits_the_seat_the_roll_waits_for() {
        let mut roll = Roll::new(3);
        roll.commit(Seat(0), secret(0).commit(Seat(0)))
            .expect("in order");
        assert_eq!(roll.forfeit(), Rolled::Forfeit(vec![Seat(1)]));
        // Another seat's commitment doesn't open with its secret.
        assert_ne!(secret(0).commit(Seat(0)), secret(0).commit(Seat(1)));
    }
}
