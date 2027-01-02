//! The fire's rules, pure and deterministic over the engine's
//! [`TurnRules`]: makers that make each other, bellows, and a reset that
//! keeps its coals. Every count is a [`BigNum`], so the fire grows past what
//! an `i64` holds with no float.
//!
//! Time is a command of steps ([`Command::Advance`]), and the fire moves
//! once each whole second of them ([`Hearth::second`]). One advance of `a +
//! b` steps therefore does just what one of `a`, then one of `b` do, to the
//! last digit, which `TimedTurns` asks of a game whose record it keeps.
//! Working an hour out in one product would be quicker, and would cut its
//! digits elsewhere.
#![deny(clippy::float_arithmetic)]

use std::fmt;

use serde::{Deserialize, Serialize};
use shuyi::core::prelude::{BigNum, Every, TurnRules};

/// The steps in a second of the rules.
pub const SECOND: u32 = 60;

/// What makes embers, or makes what does: each makes the one before it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Maker {
    /// Makes embers.
    Match,
    /// Makes matches.
    Campfire,
    /// Makes campfires.
    Kiln,
    /// Makes kilns.
    Furnace,
}

/// Every maker, the first first.
pub const MAKERS: [Maker; 4] = [Maker::Match, Maker::Campfire, Maker::Kiln, Maker::Furnace];

impl Maker {
    /// The price of the first.
    const fn base(self) -> BigNum {
        match self {
            Self::Match => BigNum::new(10),
            Self::Campfire => BigNum::new(1_000),
            Self::Kiln => BigNum::new(1_000_000),
            Self::Furnace => BigNum::new(1_000_000_000_000),
        }
    }

    /// How much dearer each is than the one before.
    const fn growth(self) -> BigNum {
        match self {
            Self::Match => BigNum::new(15).times_ten_to(-1),
            Self::Campfire => BigNum::new(5),
            Self::Kiln => BigNum::new(40),
            Self::Furnace => BigNum::new(1_000),
        }
    }
}

/// The price of the first bellows, and how much dearer each next is.
const BELLOWS: (BigNum, BigNum) = (BigNum::new(200), BigNum::new(25));

/// The power of ten of embers a fire must have made to be banked.
const BANKED_FROM: i32 = 9;

/// What the player, or the time, does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Command {
    /// The time moves on by so many steps, [`SECOND`] of them a second.
    Advance(u32),
    /// An ember by hand, more with coals.
    Stoke,
    /// Buys one of a maker.
    Buy(Maker),
    /// Buys bellows: every match makes twice as much.
    Bellows,
    /// Starts the fire again for its coals ([`Hearth::gain`]).
    Bank,
}

/// What a command did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    /// Something was bought.
    Bought,
    /// The fire was banked for so many coals.
    Banked(BigNum),
}

/// Why a command was refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refused {
    /// It costs more embers than there are.
    TooDear,
    /// The fire has made too few embers to be banked.
    TooSmall,
}

impl fmt::Display for Refused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::TooDear => "it costs more embers than there are",
            Self::TooSmall => "the fire is too small to bank",
        })
    }
}

/// The fire: all the game keeps, and its save.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hearth {
    /// The embers to spend.
    pub embers: BigNum,
    /// The embers this fire has made, spent or not.
    pub made: BigNum,
    /// How many there are of each of [`MAKERS`], bought or made.
    pub count: [BigNum; 4],
    /// How many of each were bought, which its price follows.
    pub bought: [u32; 4],
    /// The bellows bought.
    pub bellows: u32,
    /// The coals of the fires banked, which the next ones keep.
    pub coals: BigNum,
    /// How many fires were banked.
    pub banked: u32,
    /// The whole seconds played, all fires'.
    pub seconds: u32,
    /// The steps towards the next second.
    clock: Every,
}

impl Default for Hearth {
    /// A cold fire, with the embers for one match.
    fn default() -> Self {
        Self {
            embers: Maker::Match.base(),
            made: BigNum::ZERO,
            count: [BigNum::ZERO; 4],
            bought: [0; 4],
            bellows: 0,
            coals: BigNum::ZERO,
            banked: 0,
            seconds: 0,
            clock: Every::new(SECOND),
        }
    }
}

impl Hearth {
    /// The price of the next `maker`.
    pub fn price(&self, maker: Maker) -> BigNum {
        maker.base() * maker.growth().pow(self.bought[maker as usize])
    }

    /// The price of the next bellows.
    pub fn bellows_price(&self) -> BigNum {
        BELLOWS.0 * BELLOWS.1.pow(self.bellows)
    }

    /// What a coal does: everything by hand or by match is worth one more.
    fn heat(&self) -> BigNum {
        self.coals + BigNum::ONE
    }

    /// The embers made each second.
    pub fn rate(&self) -> BigNum {
        self.count[0] * self.heat() * BigNum::new(2).pow(self.bellows)
    }

    /// The coals banking the fire now gives: one at 10^9 embers made, and
    /// three times as many for each power of ten past it. 0 before.
    pub fn gain(&self) -> BigNum {
        u32::try_from(self.made.power() - BANKED_FROM)
            .map_or(BigNum::ZERO, |past| BigNum::new(3).pow(past))
    }

    /// One second: each maker makes the one before it, by how many there
    /// were as the second began.
    fn second(&mut self) {
        self.earn(self.rate());
        for made in 1..self.count.len() {
            self.count[made - 1] += self.count[made];
        }
        self.seconds = self.seconds.saturating_add(1);
    }

    fn earn(&mut self, embers: BigNum) {
        self.embers += embers;
        self.made += embers;
    }

    /// The price of `command`: 0 for what isn't bought.
    fn price_of(&self, command: Command) -> BigNum {
        match command {
            Command::Buy(maker) => self.price(maker),
            Command::Bellows => self.bellows_price(),
            Command::Advance(_) | Command::Stoke | Command::Bank => BigNum::ZERO,
        }
    }
}

impl TurnRules for Hearth {
    type Command = Command;
    type Event = Event;
    type Error = Refused;
    /// A fire never ends.
    type Outcome = ();

    fn check(&self, command: &Command) -> Result<(), Refused> {
        if self.price_of(*command) > self.embers {
            return Err(Refused::TooDear);
        }
        if *command == Command::Bank && self.gain() == BigNum::ZERO {
            return Err(Refused::TooSmall);
        }
        Ok(())
    }

    fn apply(&mut self, command: &Command) -> Result<Vec<Event>, Refused> {
        self.check(command)?;
        self.embers -= self.price_of(*command);
        match *command {
            Command::Advance(steps) => {
                for _ in 0..self.clock.advance(steps) {
                    self.second();
                }
                return Ok(Vec::new());
            }
            Command::Stoke => {
                self.earn(self.heat());
                return Ok(Vec::new());
            }
            Command::Buy(maker) => {
                self.count[maker as usize] += BigNum::ONE;
                self.bought[maker as usize] += 1;
            }
            Command::Bellows => self.bellows += 1,
            Command::Bank => {
                let gain = self.gain();
                *self = Self {
                    coals: self.coals + gain,
                    banked: self.banked + 1,
                    seconds: self.seconds,
                    clock: self.clock,
                    ..Self::default()
                };
                return Ok(vec![Event::Banked(gain)]);
            }
        }
        Ok(vec![Event::Bought])
    }

    /// A second's wait, then what the player can do.
    fn legal_commands(&self) -> Vec<Command> {
        let mut commands = vec![Command::Advance(SECOND), Command::Stoke];
        commands.extend(MAKERS.map(Command::Buy));
        commands.extend([Command::Bellows, Command::Bank]);
        commands.retain(|command| self.check(command).is_ok());
        commands
    }

    fn outcome(&self) -> Option<()> {
        None
    }
}

/// Two advances in a row as one, if their steps fit in it: how a record
/// keeps an hour with nothing pressed as one command.
pub fn merge(a: &Command, b: &Command) -> Option<Command> {
    match (a, b) {
        (Command::Advance(a), Command::Advance(b)) => a.checked_add(*b).map(Command::Advance),
        _ => None,
    }
}

#[cfg(test)]
mod tests;
