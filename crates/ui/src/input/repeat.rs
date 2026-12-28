//! [`HeldRepeat`]: how many repeats a held press is due, the one rule the
//! keys and buttons ([`InputState`](super::InputState)) and the pointer
//! ([`Pointer`](super::pointer::Pointer)) share.

use shuyi_assets::keymap::RepeatDef;

use super::state::MAX_REPEATS_PER_UPDATE;

/// How long a press has been held, and the repeats counted in that time.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct HeldRepeat {
    /// Time held so far, in microseconds.
    held_us: u64,
    /// Repeats accounted for so far (given or dropped by the cap).
    counted: u64,
    /// Whether time counts yet: from the first advance after the start.
    counting: bool,
}

impl HeldRepeat {
    /// Advances by `elapsed_us` and returns the repeats now due: the first
    /// after `delay_ms`, then one every `interval_ms`, at most
    /// [`MAX_REPEATS_PER_UPDATE`] a call, the others dropped. The first
    /// call counts no time: `elapsed_us` is then the time before the
    /// press, so a long frame never repeats what was pressed during it.
    pub(super) fn advance(&mut self, elapsed_us: u64, repeat: RepeatDef) -> u64 {
        if !self.counting {
            self.counting = true;
            return 0;
        }
        self.held_us = self.held_us.saturating_add(elapsed_us);
        // Held for no time: not even a zero delay has passed.
        if self.held_us == 0 {
            return 0;
        }
        let delay_us = u64::from(repeat.delay_ms) * 1000;
        // A zero interval is rejected by the loader; guard anyway.
        let interval_us = u64::from(repeat.interval_ms).max(1) * 1000;
        let due = match self.held_us.checked_sub(delay_us) {
            Some(past_delay) => 1 + past_delay / interval_us,
            None => 0,
        };
        let new = due.saturating_sub(self.counted);
        self.counted = due;
        new.min(MAX_REPEATS_PER_UPDATE)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn def(delay_ms: u32, interval_ms: u32) -> RepeatDef {
        RepeatDef::DEFAULT
            .with_delay_ms(delay_ms)
            .with_interval_ms(interval_ms)
    }

    #[test]
    fn the_first_advance_counts_no_time() {
        let mut held = HeldRepeat::default();
        assert_eq!(held.advance(400_000, def(300, 55)), 0);
        assert_eq!(held.advance(299_999, def(300, 55)), 0);
        assert_eq!(held.advance(1, def(300, 55)), 1);
        assert_eq!(held.advance(54_999, def(300, 55)), 0);
        assert_eq!(held.advance(1, def(300, 55)), 1);
        assert_eq!(held.advance(110_000, def(300, 55)), 2);
    }

    #[test]
    fn repeats_past_the_cap_are_dropped() {
        let mut held = HeldRepeat::default();
        assert_eq!(held.advance(0, def(100, 10)), 0);
        assert_eq!(
            held.advance(1_000_000, def(100, 10)),
            MAX_REPEATS_PER_UPDATE
        );
        assert_eq!(held.advance(9_999, def(100, 10)), 0);
        assert_eq!(held.advance(1, def(100, 10)), 1);
    }

    #[test]
    fn a_zero_delay_waits_for_time_and_a_zero_interval_is_guarded() {
        let mut held = HeldRepeat::default();
        assert_eq!(held.advance(0, def(0, 0)), 0);
        assert_eq!(held.advance(0, def(0, 0)), 0);
        assert_eq!(held.advance(10_000, def(0, 0)), MAX_REPEATS_PER_UPDATE);
    }
}
