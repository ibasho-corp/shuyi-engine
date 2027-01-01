//! How long the computer slept, told from two clocks (ADR-0308): the
//! system's time, which a sleep moves on, and the frame clock, which stops
//! meanwhile on Linux (`CLOCK_MONOTONIC`) and macOS (`CLOCK_UPTIME_RAW`). On
//! Windows the frame clock (`QueryPerformanceCounter`) goes on too: the
//! sleep is then one late frame, and nothing is left for this to tell.

use core::time::Duration;

/// The least the system's time gains on the frame clock from one frame to
/// the next that is a sleep: less is a correction of the system's clock.
/// *Tunable.*
const LEAST: Duration = Duration::from_secs(2);

/// Both clocks, read at one moment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Clocks {
    /// The system's time, from 1970.
    pub(crate) system: Duration,
    /// The frame clock, from its start.
    pub(crate) frames: Duration,
}

/// The clocks at the last frame.
#[derive(Debug, Default)]
pub(crate) struct Asleep {
    last: Option<Clocks>,
}

impl Asleep {
    /// How long the computer slept since the last call, the clocks being at
    /// `now`: what the system's time gained on the frame clock, if that is
    /// over [`LEAST`]. A system's time set back is no sleep; one set
    /// forward looks like one, however far.
    pub(crate) fn slept(&mut self, now: Clocks) -> Duration {
        let Some(last) = self.last.replace(now) else {
            return Duration::ZERO;
        };
        let system = now.system.saturating_sub(last.system);
        let gained = system.saturating_sub(now.frames.saturating_sub(last.frames));
        if gained > LEAST {
            gained
        } else {
            Duration::ZERO
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What each reading after the first gives: the system's and the frame
    /// clock's time, in milliseconds.
    fn slept(readings: &[(u64, u64)]) -> Vec<u64> {
        let mut asleep = Asleep::default();
        let all = readings.iter().map(|&(system, frames)| {
            let slept = asleep.slept(Clocks {
                system: Duration::from_millis(system),
                frames: Duration::from_millis(frames),
            });
            u64::try_from(slept.as_millis()).unwrap_or(u64::MAX)
        });
        all.collect()
    }

    const T: u64 = 1_800_000_000_000;

    #[test]
    fn a_frame_clock_that_stood_still_is_a_sleep_told_once() {
        let readings = [(T, 0), (T + 17, 17), (T + 600_034, 34), (T + 600_051, 51)];
        assert_eq!(slept(&readings), [0, 0, 600_000, 0]);
        // Windows: both clocks go on.
        assert_eq!(slept(&[(T, 0), (T + 600_000, 600_000)]), [0, 0]);
    }

    #[test]
    fn a_correction_of_the_systems_clock_is_no_sleep() {
        assert_eq!(slept(&[(T, 0), (T + 1_017, 17)]), [0, 0]);
        assert_eq!(slept(&[(T, 0), (T + 2_017, 17)]), [0, 0], "at the least");
        assert_eq!(slept(&[(T, 0), (T + 2_018, 17)]), [0, 2_001]);
    }

    #[test]
    fn a_date_changed_never_gives_less_than_nothing_nor_overflows() {
        assert_eq!(slept(&[(T, 0), (T - 3_600_000, 17)]), [0, 0], "set back");
        assert_eq!(slept(&[(T, 0), (0, 17), (T, 34)]), [0, 0, T - 17]);
        // A frame clock that goes back counts nothing.
        assert_eq!(slept(&[(T, 50), (T + 17, 0)]), [0, 0]);
        let years = 100 * 365 * 86_400_000;
        assert_eq!(slept(&[(T, 0), (T + years, 0)]), [0, years]);
        assert_eq!(slept(&[(0, 0), (u64::MAX, 0)]), [0, u64::MAX]);
    }
}
