//! [`CueQueue`]: sound cues due a moment after what caused them.

use crate::prelude::*;

use crate::input::frame_seconds;

/// How close to its time a cue is due: what summed frame times are off by.
const DUE_S: f32 = 1e-6;

/// Sound cues that wait for their time, such as a splash a quarter second
/// after the swing. The screen that queues them keeps the queue, ticks it
/// each frame and plays what comes due
/// ([`AudioQueue::play_sound`](super::AudioQueue::play_sound)); a screen
/// that closes drops what still waits. Its time is the frame times it is
/// given. `C` is what names a cue.
///
/// ```
/// # use shuyi_ui::audio::CueQueue;
/// let mut cues: CueQueue = CueQueue::default();
/// cues.extend([(0.0, "swing"), (0.25, "splash")]);
/// assert_eq!(cues.tick(0.0), ["swing"]);
/// assert_eq!(cues.tick(0.25), ["splash"]);
/// assert!(cues.is_empty());
/// ```
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct CueQueue<C = &'static str> {
    /// Each with the seconds it has left, in the order queued.
    waiting: Vec<(f32, C)>,
}

impl<C> Default for CueQueue<C> {
    fn default() -> Self {
        Self {
            waiting: Vec::new(),
        }
    }
}

impl<C> CueQueue<C> {
    /// Queues `cues`, each with its delay in seconds; a delay below 0, or
    /// not a finite number, counts as 0.
    pub fn extend(&mut self, cues: impl IntoIterator<Item = (f32, C)>) {
        let cues = cues.into_iter();
        self.waiting
            .extend(cues.map(|(delay, cue)| (frame_seconds(delay), cue)));
    }

    /// Lets `dt` seconds pass (a bad `dt` counts as 0) and takes out the
    /// cues now due, in the order queued.
    pub fn tick(&mut self, dt: f32) -> Vec<C> {
        let dt = frame_seconds(dt);
        let mut due = Vec::new();
        for (left, cue) in core::mem::take(&mut self.waiting) {
            let left = left - dt;
            if left <= DUE_S {
                due.push(cue);
            } else {
                self.waiting.push((left, cue));
            }
        }
        due
    }

    /// Whether nothing waits.
    pub fn is_empty(&self) -> bool {
        self.waiting.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cues_come_due_at_their_delay_in_the_order_queued() {
        let mut cues = CueQueue::default();
        cues.extend([(0.2, "c"), (0.0, "a"), (0.1, "b")]);
        assert_eq!(cues.tick(0.0), ["a"]);
        assert_eq!(cues.tick(0.05), [""; 0]);
        assert_eq!(cues.tick(0.05), ["b"], "due exactly at its delay");
        assert!(!cues.is_empty());
        assert_eq!(cues.tick(1.0), ["c"]);
        assert!(cues.is_empty());

        // Both due in one long frame: as queued, not by delay.
        cues.extend([(0.3, "late"), (0.1, "early")]);
        assert_eq!(cues.tick(1.0), ["late", "early"]);
    }

    #[test]
    fn frames_that_sum_to_the_delay_are_due() {
        let mut cues = CueQueue::default();
        cues.extend([(0.1, "a")]);
        for _ in 0..5 {
            assert_eq!(cues.tick(1.0 / 60.0), [""; 0]);
        }
        assert_eq!(cues.tick(1.0 / 60.0), ["a"]);
    }

    #[test]
    fn a_bad_frame_time_returns_nothing_and_loses_nothing() {
        let mut cues = CueQueue::default();
        cues.extend([(0.1, "a")]);
        for dt in [f32::NAN, f32::INFINITY, -1.0, 0.0] {
            assert_eq!(cues.tick(dt), [""; 0], "{dt}");
        }
        assert!(!cues.is_empty());
        assert_eq!(cues.tick(0.1), ["a"]);
    }

    #[test]
    fn a_bad_delay_is_due_at_once_and_any_type_names_a_cue() {
        let mut cues = CueQueue::<u8>::default();
        cues.extend([(f32::NAN, 1), (-2.0, 2), (f32::INFINITY, 3)]);
        assert_eq!(cues.tick(0.0), [1, 2, 3]);
        assert!(cues.is_empty());
    }
}
