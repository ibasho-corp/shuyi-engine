//! The rules of an idle game, pure and deterministic over the engine's
//! [`TurnRules`]: a meadow's bees make honey each second, and honey buys
//! more of them, and better ones. Every amount is a [`BigNum`], 18 digits
//! at any size, so the game outgrows an `i64` with no float.
//!
//! Time is a command ([`Command::Advance`]), as a purchase is: the same
//! commands always give the same [`Apiary`], on any machine. It moves once
//! each whole second, so an hour in one advance and in many ends the same:
//! that is how the time away is played.
//!
//! To make it your game, change the tables below ([`Source::price`],
//! [`Source::makes`]), then the names in `crates/game/files/en.ron`.

use std::fmt;

use serde::{Deserialize, Serialize};
use shuyi_core::prelude::{BigNum, Every, Sides, TurnRules};

/// The steps in a second: the engine's fixed steps.
pub const SECOND: u32 = shuyi_core::STEPS_PER_SECOND;

/// What makes honey.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Source {
    /// A lone bee: cheap, and slow.
    Bee,
    /// A hive of them.
    Hive,
    /// A whole meadow in flower.
    Meadow,
}

/// Every source, the cheapest first.
pub const SOURCES: [Source; 3] = [Source::Bee, Source::Hive, Source::Meadow];

impl Source {
    /// The price of the first. *Tunable.*
    const fn price(self) -> BigNum {
        match self {
            Self::Bee => BigNum::new(15),
            Self::Hive => BigNum::new(300),
            Self::Meadow => BigNum::new(9_000),
        }
    }

    /// The honey one makes each second, before it is improved. *Tunable.*
    const fn makes(self) -> BigNum {
        match self {
            Self::Bee => BigNum::new(1),
            Self::Hive => BigNum::new(15),
            Self::Meadow => BigNum::new(300),
        }
    }
}

/// How much dearer each of a source is than the one before: 15%. *Tunable.*
const DEARER: BigNum = BigNum::new(115).times_ten_to(-2);

/// The price of a source's first improvement, in first prices of the
/// source, and how many times dearer each next one is. *Tunable.*
const IMPROVED: (BigNum, BigNum) = (BigNum::new(10), BigNum::new(6));

/// What the player, or the time, does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Command {
    /// The time moves on by so many steps, [`SECOND`] of them a second.
    Advance(u32),
    /// Honey gathered by hand: a second's worth, and at least one.
    Gather,
    /// Buys one more of a source.
    Buy(Source),
    /// Improves a source: each of it makes twice as much.
    Improve(Source),
}

/// What a command did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    /// Something was bought.
    Bought,
}

/// Why a command was refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refused {
    /// It costs more honey than there is.
    TooDear,
}

impl fmt::Display for Refused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("it costs more honey than there is")
    }
}

/// The state: all the rules keep, and what the save holds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Apiary {
    /// The honey to spend.
    pub honey: BigNum,
    /// The honey made so far, spent or not.
    pub made: BigNum,
    /// How many there are of each of [`SOURCES`].
    pub count: [u32; 3],
    /// How many times each was improved.
    pub improved: [u32; 3],
    /// The whole seconds played.
    pub seconds: u32,
    /// The steps towards the next second.
    clock: Every,
}

impl Default for Apiary {
    /// An empty meadow, with the honey for one bee.
    fn default() -> Self {
        Self {
            honey: Source::Bee.price(),
            made: BigNum::ZERO,
            count: [0; 3],
            improved: [0; 3],
            seconds: 0,
            clock: Every::new(SECOND),
        }
    }
}

impl Apiary {
    /// What `command` costs, in whole honey: nothing, unless it buys.
    pub fn price(&self, command: Command) -> BigNum {
        let price = match command {
            Command::Buy(source) => source.price() * DEARER.pow(self.count[source as usize]),
            Command::Improve(source) => {
                source.price() * IMPROVED.0 * IMPROVED.1.pow(self.improved[source as usize])
            }
            Command::Advance(_) | Command::Gather => BigNum::ZERO,
        };
        // Past an `i64` its 18 digits hold no part of one that shows.
        price
            .to_i64()
            .map_or(price, |whole| BigNum::new(whole.into()))
    }

    /// The honey one `source` makes each second.
    pub fn each(&self, source: Source) -> BigNum {
        source.makes() * BigNum::new(2).pow(self.improved[source as usize])
    }

    /// The honey every `source` makes each second together.
    pub fn output(&self, source: Source) -> BigNum {
        self.each(source) * BigNum::new(self.count[source as usize].into())
    }

    /// The honey made each second.
    pub fn rate(&self) -> BigNum {
        SOURCES.into_iter().map(|source| self.output(source)).sum()
    }

    /// What gathering by hand gives now.
    pub fn handful(&self) -> BigNum {
        self.rate().max(BigNum::ONE)
    }

    fn earn(&mut self, honey: BigNum) {
        self.honey += honey;
        self.made += honey;
    }
}

impl TurnRules for Apiary {
    type Command = Command;
    type Event = Event;
    type Error = Refused;
    /// It never ends.
    type Outcome = ();

    fn check(&self, command: &Command) -> Result<(), Refused> {
        if self.price(*command) > self.honey {
            return Err(Refused::TooDear);
        }
        Ok(())
    }

    fn apply(&mut self, command: &Command) -> Result<Vec<Event>, Refused> {
        self.check(command)?;
        self.honey -= self.price(*command);
        match *command {
            Command::Advance(steps) => {
                for _ in 0..self.clock.advance(steps) {
                    self.earn(self.rate());
                    self.seconds = self.seconds.saturating_add(1);
                }
                return Ok(Vec::new());
            }
            Command::Gather => {
                self.earn(self.handful());
                return Ok(Vec::new());
            }
            Command::Buy(source) => self.count[source as usize] += 1,
            Command::Improve(source) => self.improved[source as usize] += 1,
        }
        Ok(vec![Event::Bought])
    }

    /// A second's wait, then what the player can do.
    fn legal_commands(&self) -> Vec<Command> {
        let mut commands = vec![Command::Advance(SECOND), Command::Gather];
        commands.extend(SOURCES.map(Command::Buy));
        commands.extend(SOURCES.map(Command::Improve));
        commands.retain(|command| self.check(command).is_ok());
        commands
    }

    fn outcome(&self) -> Option<()> {
        None
    }
}

/// Whose move it is: the player's alone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Player;

/// For the bots: a turn is a second.
impl Sides for Apiary {
    type Side = Player;

    fn side_to_move(&self) -> Player {
        Player
    }

    fn turn(&self) -> u32 {
        self.seconds.saturating_add(1)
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
mod tests {
    use super::*;

    /// `apiary` after `commands`, each of which the rules take.
    fn after(mut apiary: Apiary, commands: &[Command]) -> Apiary {
        for command in commands {
            assert_eq!(apiary.apply(command).err(), None, "{command:?}");
        }
        apiary
    }

    #[test]
    fn a_bee_is_bought_and_makes_honey_each_second() {
        let bought = after(Apiary::default(), &[Command::Buy(Source::Bee)]);
        assert_eq!((bought.honey, bought.count), (BigNum::ZERO, [1, 0, 0]));
        let later = after(bought, &[Command::Advance(10 * SECOND)]);
        assert_eq!(later.honey, BigNum::new(10));
        assert_eq!(later.seconds, 10);
    }

    #[test]
    fn what_costs_too_much_is_refused_and_changes_nothing() {
        let mut apiary = Apiary::default();
        let refused = apiary.apply(&Command::Buy(Source::Hive));
        assert_eq!(refused, Err(Refused::TooDear));
        assert_eq!(apiary, Apiary::default());
        assert!(
            !apiary
                .legal_commands()
                .contains(&Command::Buy(Source::Hive))
        );
    }

    #[test]
    fn each_is_dearer_than_the_one_before_and_an_improvement_doubles_them_all() {
        let mut apiary = Apiary {
            honey: BigNum::new(1_000_000),
            ..Apiary::default()
        };
        let buy = Command::Buy(Source::Bee);
        // 15, then 17.25 and 19.8375 cut to whole honey.
        for price in [15, 17, 19] {
            assert_eq!(apiary.price(buy), BigNum::new(price));
            apiary = after(apiary, &[buy]);
        }
        assert_eq!(apiary.rate(), BigNum::new(3));
        apiary = after(apiary, &[Command::Improve(Source::Bee)]);
        assert_eq!(apiary.rate(), BigNum::new(6));
        assert_eq!(apiary.handful(), BigNum::new(6));
    }

    #[test]
    fn an_hour_in_one_advance_or_in_many_ends_the_same() {
        let start = after(Apiary::default(), &[Command::Buy(Source::Bee)]);
        let hour = after(start.clone(), &[Command::Advance(3_600 * SECOND)]);
        let pieces = vec![Command::Advance(7); (3_600 * SECOND / 7) as usize];
        let rest = Command::Advance(3_600 * SECOND % 7);
        let many = after(after(start, &pieces), &[rest]);
        assert_eq!(hour, many);
    }

    #[test]
    fn only_advances_merge() {
        let (a, b) = (Command::Advance(2), Command::Advance(3));
        assert_eq!(merge(&a, &b), Some(Command::Advance(5)));
        assert_eq!(merge(&a, &Command::Gather), None);
        assert_eq!(merge(&Command::Advance(u32::MAX), &b), None);
    }
}
