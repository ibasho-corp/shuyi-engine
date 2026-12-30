//! The time a player was away: a save holds when it was written, as a
//! [`WallTime`], and the seconds from then to its load reach the rules as
//! one capped [`AwayFor`], in the game's own command (ADR-0275).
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
    fn both_are_plain_numbers_in_a_save_and_a_record() {
        let text = ron::to_string(&(WallTime(7), AwayFor(9))).unwrap();
        assert_eq!(text, "(7,9)");
        assert_eq!(ron::from_str(&text), Ok((WallTime(7), AwayFor(9))));
    }
}
