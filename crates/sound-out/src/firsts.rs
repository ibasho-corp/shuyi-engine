//! When an output first called for samples, and first took samples that weren't
//! silence: a device that wakes from a power save calls back late, and a sound asked
//! for at the open is heard that late.

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

/// A moment not seen yet.
const NOT_YET: u64 = u64::MAX;
/// The latest moment kept: [`NOT_YET`] less one.
const LATEST: u64 = 0xFFFF_FFFF_FFFF_FFFE;

/// See the [module docs](self). Kept from the audio thread with no wait, as
/// microseconds from a moment of its own, and given back as moments.
#[derive(Debug)]
pub(crate) struct Firsts {
    since: Instant,
    /// Microseconds from `since`, or [`NOT_YET`].
    call: AtomicU64,
    sound: AtomicU64,
}

impl Default for Firsts {
    fn default() -> Self {
        Self::new()
    }
}

impl Firsts {
    /// Nothing seen yet.
    pub(crate) fn new() -> Self {
        Self {
            since: Instant::now(),
            call: AtomicU64::new(NOT_YET),
            sound: AtomicU64::new(NOT_YET),
        }
    }

    /// A callback began at `now`: kept if it is the first.
    pub(crate) fn called(&self, now: Instant) {
        self.keep(&self.call, now);
    }

    /// The callback that began at `began` gave `out`, which is sound unless every
    /// sample is `silence`: kept if it is the first sound.
    pub(crate) fn gave<T: PartialEq>(&self, out: &[T], silence: &T, began: Instant) {
        if self.sound.load(Ordering::Relaxed) == NOT_YET
            && out.iter().any(|sample| sample != silence)
        {
            self.keep(&self.sound, began);
        }
    }

    /// Keeps `now` in `first`, unless an earlier moment is there.
    fn keep(&self, first: &AtomicU64, now: Instant) {
        let micros = now.saturating_duration_since(self.since).as_micros();
        // Past 584,000 years, kept as the latest there is, never as not seen.
        let micros = u64::try_from(micros).unwrap_or(LATEST);
        let _ = first.compare_exchange(NOT_YET, micros, Ordering::Relaxed, Ordering::Relaxed);
    }

    /// When the first callback began, and the first that carried sound: each `None`
    /// until it has.
    pub(crate) fn get(&self) -> (Option<Instant>, Option<Instant>) {
        let at = |first: &AtomicU64| {
            let micros = first.load(Ordering::Relaxed);
            (micros != NOT_YET).then(|| self.since + Duration::from_micros(micros))
        };
        (at(&self.call), at(&self.sound))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The first callback is kept, then the first that carried sound, each once, at
    /// the moment its callback began.
    #[test]
    fn the_first_callback_and_the_first_sound_are_kept_once() {
        let firsts = Firsts::new();
        let at = |ms| firsts.since + Duration::from_millis(ms);
        assert_eq!(firsts.get(), (None, None));
        firsts.called(at(40));
        firsts.gave(&[0, 0], &0, at(40));
        assert_eq!(firsts.get(), (Some(at(40)), None));
        for (ms, out) in [(70, [0, 3]), (90, [5, 0])] {
            firsts.called(at(ms));
            firsts.gave(&out, &0, at(ms));
        }
        assert_eq!(firsts.get(), (Some(at(40)), Some(at(70))));
        // Silence is the device's own: an unsigned format's middle.
        let other = Firsts::new();
        let at = |ms| other.since + Duration::from_millis(ms);
        other.gave(&[128_u8, 128], &128, at(5));
        assert_eq!(other.get(), (None, None));
        other.gave(&[128_u8, 0], &128, at(9));
        assert_eq!(other.get(), (None, Some(at(9))), "sound, kept apart");
    }

    /// The latest moment kept is the one before "not yet".
    #[test]
    fn the_latest_moment_is_just_short_of_not_yet() {
        assert_eq!(LATEST.checked_add(1), Some(NOT_YET));
    }

    /// A first sound hours later is kept to the microsecond, and a moment before
    /// its own start as that start.
    #[test]
    fn a_moment_long_after_the_open_is_kept_exactly() {
        let firsts = Firsts::new();
        let late = firsts.since + Duration::from_hours(5) + Duration::from_micros(7);
        firsts.called(late);
        firsts.gave(&[1], &0, late);
        assert_eq!(firsts.get(), (Some(late), Some(late)));
        if let Some(early) = firsts.since.checked_sub(Duration::from_millis(1)) {
            let before = Firsts::new();
            before.called(early);
            assert_eq!(before.get().0, Some(before.since), "never before its start");
        }
    }
}
