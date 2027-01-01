//! The time a player was away: a save holds when it was written, as a
//! [`WallTime`], and the seconds from then to its load reach the rules as
//! one capped [`AwayFor`], in the game's own command (ADR-0275). The time a
//! running game missed is an [`Away`], which goes to the rules the same way.
//!
//! The core reads no clock. A game's screen has the time from the platform
//! (`shuyi-ui`'s `Ctx::wall_time` and `Ctx::away_since`), and a record of
//! the commands plays back to the same state, whenever it is played.
//!
//! ```
//! use shuyi_core::{AwayFor, WallTime};
//!
//! let written = WallTime(1_800_000_000_000);
//! let loaded = WallTime(1_800_003_600_000);
//! // An hour later, of at most eight.
//! assert_eq!(loaded.away_since(written, 28_800), AwayFor(3_600));
//! // The limit is the game's.
//! assert_eq!(loaded.away_since(written, 600), AwayFor(600));
//! // The player set the clock back.
//! assert_eq!(written.away_since(loaded, 28_800), AwayFor(0));
//! ```

use serde::{Deserialize, Serialize};

/// A moment of the system's time, in whole milliseconds since the start of
/// 1970 (UTC). A game keeps one in its save, to know at the next load how
/// long the player was away. The player may set the system's clock, so it
/// can go back; rules never read one.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize,
)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(transparent)]
pub struct WallTime(pub u64);

impl WallTime {
    /// The whole seconds from `written` to this moment, at most
    /// `limit_seconds`; 0 if `written` is later (a clock set back).
    #[must_use]
    pub const fn away_since(self, written: WallTime, limit_seconds: u64) -> AwayFor {
        let seconds = self.0.saturating_sub(written.0) / 1000;
        // The lesser of the two: `Ord::min` isn't `const`.
        AwayFor(limit_seconds - limit_seconds.saturating_sub(seconds))
    }
}

/// How long the player was away, in whole seconds: what a game's command
/// carries to its rules after a load. The rules work out the gains from
/// the count, or spend it in slices over several frames; never one step a
/// second in one frame.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize,
)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(transparent)]
pub struct AwayFor(pub u64);

/// The time a running game missed: real time that passed and that no fixed
/// step ran for. The computer slept, the page was hidden, or a frame came
/// too late to catch up. The screen on top is told once
/// (`shuyi-ui`'s `FrameInput::away`), and a game that credits real time
/// hands its rules the [`AwayFor`] of [`limited_to`](Self::limited_to) in a
/// command. A game that doesn't leaves it unread.
///
/// ```
/// use shuyi_core::{Away, AwayCause, AwayFor};
///
/// let away = Away::new(600_900, AwayCause::Suspended);
/// assert_eq!(away.limited_to(28_800), AwayFor(600));
/// assert_eq!(away.limited_to(60), AwayFor(60));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub struct Away {
    /// How long, in whole milliseconds. A player who sets the computer's
    /// date forward while the game runs may make it years, so a game gives
    /// it a limit of its own.
    pub ms: u64,
    /// Why no step ran.
    pub cause: AwayCause,
}

/// Why a running game missed time ([`Away::cause`]), the longest-lasting
/// kind first: time missed for several is told as the first of them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub enum AwayCause {
    /// The system suspended the game, its page was hidden, or the computer
    /// slept.
    Suspended,
    /// The game pauses while its window has no focus, and it had none.
    Unfocused,
    /// Frames came later than the most steps one frame runs. On a system
    /// whose frame clock goes on while it sleeps (Windows), a sleep is one
    /// of these.
    LateFrame,
}

impl Away {
    /// `ms` milliseconds missed for `cause`.
    #[must_use]
    pub const fn new(ms: u64, cause: AwayCause) -> Self {
        Self { ms, cause }
    }

    /// This and `other`, a time missed apart from it, as one: the sum, and
    /// the first cause of the two in [`AwayCause`]'s order.
    #[must_use]
    pub fn and(self, other: Away) -> Self {
        Self {
            ms: self.ms.saturating_add(other.ms),
            cause: self.cause.min(other.cause),
        }
    }

    /// The whole seconds of it, at most `limit_seconds`: what a game's
    /// command carries to its rules, as after a load
    /// ([`WallTime::away_since`]).
    #[must_use]
    pub const fn limited_to(self, limit_seconds: u64) -> AwayFor {
        WallTime(self.ms).away_since(WallTime(0), limit_seconds)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HOUR: u64 = 3_600;
    const LIMIT: u64 = 8 * HOUR;

    #[test]
    fn the_time_away_is_whole_seconds_up_to_the_limit() {
        let written = WallTime(5_000);
        let away = |ms: u64| WallTime(5_000 + ms).away_since(written, LIMIT);
        assert_eq!(away(0), AwayFor(0));
        assert_eq!(away(999), AwayFor(0));
        assert_eq!(away(1_000), AwayFor(1));
        assert_eq!(away(HOUR * 1_000), AwayFor(HOUR));
        assert_eq!(away(LIMIT * 1_000 - 1), AwayFor(LIMIT - 1));
        assert_eq!(away(LIMIT * 1_000), AwayFor(LIMIT));
        assert_eq!(away(LIMIT * 1_000 + 1_000), AwayFor(LIMIT));
        assert_eq!(WallTime(9_000).away_since(written, 0), AwayFor(0));
    }

    #[test]
    fn a_clock_set_back_is_no_time_away() {
        let written = WallTime(HOUR * 1_000);
        assert_eq!(WallTime(0).away_since(written, LIMIT), AwayFor(0));
        assert_eq!(
            WallTime(u64::MAX).away_since(WallTime(0), u64::MAX),
            AwayFor(u64::MAX / 1_000)
        );
    }

    #[test]
    fn times_missed_add_up_under_the_first_cause() {
        use AwayCause::{LateFrame, Suspended, Unfocused};
        let late = Away::new(5, LateFrame);
        let unfocused = Away::new(7, Unfocused);
        assert_eq!(late.and(unfocused), Away::new(12, Unfocused));
        assert_eq!(unfocused.and(late), Away::new(12, Unfocused));
        let slept = Away::new(u64::MAX, Suspended);
        assert_eq!(unfocused.and(slept), slept, "never past the most");
        assert_eq!(slept.limited_to(LIMIT), AwayFor(LIMIT));
        assert_eq!(Away::new(1_999, LateFrame).limited_to(LIMIT), AwayFor(1));
        assert_eq!(Away::new(999, LateFrame).limited_to(LIMIT), AwayFor(0));
    }

    #[test]
    fn both_are_plain_numbers_in_a_save_and_a_record() {
        let text = ron::to_string(&(WallTime(7), AwayFor(9))).unwrap();
        assert_eq!(text, "(7,9)");
        assert_eq!(ron::from_str(&text), Ok((WallTime(7), AwayFor(9))));
    }
}
