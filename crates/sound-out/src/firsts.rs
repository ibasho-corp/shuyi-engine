//! When an output first called for samples, and first took samples that weren't
//! silence, counted from its open: a device that wakes from a power save calls back
//! late, and a sound asked for at the open is heard that late.

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

/// A moment not seen yet.
const NOT_YET: u64 = u64::MAX;
/// The latest moment kept: [`NOT_YET`] less one.
const LATEST: u64 = 0xFFFF_FFFF_FFFF_FFFE;

/// See the [module docs](self). Kept from the audio thread with no wait.
#[derive(Debug)]
pub(crate) struct Firsts {
    opened: Instant,
    /// Microseconds from `opened`, or [`NOT_YET`].
    call: AtomicU64,
    sound: AtomicU64,
}

impl Default for Firsts {
    fn default() -> Self {
        Self::new()
    }
}

impl Firsts {
    /// Counting from now, the output's open.
    pub(crate) fn new() -> Self {
        Self {
            opened: Instant::now(),
            call: AtomicU64::new(NOT_YET),
            sound: AtomicU64::new(NOT_YET),
        }
    }

    /// A callback came at `now`, and gave `out`, which is sound unless every sample
    /// is `silence`: each kept if it is the first.
    pub(crate) fn called<T: PartialEq>(&self, out: &[T], silence: &T, now: Instant) {
        self.keep(&self.call, now);
        if self.sound.load(Ordering::Relaxed) == NOT_YET
            && out.iter().any(|sample| sample != silence)
        {
            self.keep(&self.sound, now);
        }
    }

    /// Keeps `now` in `first`, unless an earlier moment is there.
    fn keep(&self, first: &AtomicU64, now: Instant) {
        let micros = now.saturating_duration_since(self.opened).as_micros();
        // Past 584,000 years, kept as the latest there is, never as not seen.
        let micros = u64::try_from(micros).unwrap_or(LATEST);
        let _ = first.compare_exchange(NOT_YET, micros, Ordering::Relaxed, Ordering::Relaxed);
    }

    /// How long after the open the first callback came, and the first that carried
    /// sound: each `None` until it has.
    pub(crate) fn get(&self) -> (Option<Duration>, Option<Duration>) {
        let since = |first: &AtomicU64| {
            let micros = first.load(Ordering::Relaxed);
            (micros != NOT_YET).then(|| Duration::from_micros(micros))
        };
        (since(&self.call), since(&self.sound))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The first callback is kept, then the first that carried sound, each once.
    #[test]
    fn the_first_callback_and_the_first_sound_are_kept_once() {
        let firsts = Firsts::new();
        let at = |ms| firsts.opened + Duration::from_millis(ms);
        assert_eq!(firsts.get(), (None, None));
        firsts.called(&[0, 0], &0, at(40));
        assert_eq!(firsts.get(), (Some(Duration::from_millis(40)), None));
        firsts.called(&[0, 3], &0, at(70));
        firsts.called(&[5, 0], &0, at(90));
        let (call, sound) = (Duration::from_millis(40), Duration::from_millis(70));
        assert_eq!(firsts.get(), (Some(call), Some(sound)));
        // Silence is the device's own: an unsigned format's middle.
        let other = Firsts::new();
        other.called(
            &[128_u8, 128],
            &128,
            other.opened + Duration::from_millis(5),
        );
        assert_eq!(other.get().1, None);
        other.called(&[128_u8, 0], &128, other.opened + Duration::from_millis(9));
        assert_eq!(other.get().1, Some(Duration::from_millis(9)));
    }

    /// The latest moment kept is the one before "not yet".
    #[test]
    fn the_latest_moment_is_just_short_of_not_yet() {
        assert_eq!(LATEST.checked_add(1), Some(NOT_YET));
    }

    /// A first sound hours after the open is kept to the microsecond, and a moment
    /// before the open as the open itself.
    #[test]
    fn a_moment_long_after_the_open_is_kept_exactly() {
        let firsts = Firsts::new();
        let late = Duration::from_hours(5) + Duration::from_micros(7);
        firsts.called(&[1], &0, firsts.opened + late);
        assert_eq!(firsts.get(), (Some(late), Some(late)));
        if let Some(early) = firsts.opened.checked_sub(Duration::from_millis(1)) {
            let before = Firsts::new();
            before.called(&[1], &0, early);
            assert_eq!(
                before.get().0,
                Some(Duration::ZERO),
                "never before the open"
            );
        }
    }
}
