//! The time the running game missed (ADR-0308): real time no fixed step ran
//! for, added up until the game is told it as one [`Away`].

use core::time::Duration;

use shuyi_core::{Away, AwayCause};

use crate::tick::STEPS_PER_SECOND;

/// A millisecond in sixtieths of a nanosecond, the units
/// [`TickClock`](crate::tick::TickClock) counts in, so a step is a whole
/// number of them and nothing is rounded until the game is told.
const MS: u64 = 1_000_000 * STEPS_PER_SECOND as u64;

/// The late frames in a row after which the game is told what they missed: a
/// machine that is late in every frame has no frame that catches up.
/// *Tunable.*
const LATE_FRAMES: u32 = 60;

/// The time missed that the game hasn't been told yet.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Missed {
    /// Whole milliseconds.
    ms: u64,
    /// What is over them, under [`MS`]. It stays for the next time once the
    /// game is told, so roundings never add up.
    part: u64,
    /// The first cause of it all; `None` with nothing to tell.
    cause: Option<AwayCause>,
    /// The late frames in a row, this one included.
    late: u32,
}

impl Missed {
    /// `time` passed with no step, for `cause`.
    pub(super) fn add(&mut self, time: Duration, cause: AwayCause) {
        if time.is_zero() {
            return;
        }
        let nanos = u64::from(time.subsec_nanos());
        let ms = time
            .as_secs()
            .saturating_mul(1_000)
            .saturating_add(nanos / 1_000_000);
        self.add_units(ms, nanos % 1_000_000 * u64::from(STEPS_PER_SECOND), cause);
    }

    /// A frame the game steps in dropped `steps` of its steps, or none.
    pub(super) fn frame(&mut self, steps: u64) {
        if steps == 0 {
            self.late = 0;
            return;
        }
        self.late = self.late.saturating_add(1);
        let rate = u64::from(STEPS_PER_SECOND);
        // 60 steps are a second; those left are a thousand ms to 60 each.
        let left = steps % rate * 1_000;
        self.add_units(
            (steps / rate)
                .saturating_mul(1_000)
                .saturating_add(left / rate),
            left % rate * (MS / rate),
            AwayCause::LateFrame,
        );
    }

    /// `ms` whole milliseconds and `part` units, at most [`MS`] of them.
    fn add_units(&mut self, ms: u64, part: u64, cause: AwayCause) {
        let part = self.part + part;
        self.ms = self.ms.saturating_add(ms).saturating_add(part / MS);
        self.part = part % MS;
        self.end(cause);
        self.cause = self.cause.or(Some(cause));
    }

    /// A time missed for `cause` ends now: what is waiting to be told is told
    /// under it, if it comes first.
    pub(super) fn end(&mut self, cause: AwayCause) {
        self.cause = self.cause.map(|known| known.min(cause));
    }

    /// What to tell the game in this frame, once. Late frames alone wait for
    /// one that isn't late, so a stall of several is told as one.
    pub(super) fn take(&mut self) -> Option<Away> {
        let cause = self.cause?;
        if cause == AwayCause::LateFrame && (1..LATE_FRAMES).contains(&self.late) {
            return None;
        }
        self.late = 0;
        self.cause = None;
        let ms = core::mem::take(&mut self.ms);
        (ms > 0).then_some(Away::new(ms, cause))
    }
}

#[cfg(test)]
mod tests;
