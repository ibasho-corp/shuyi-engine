//! The frame's shake: a [`Shake`] is what is asked for, and a
//! [`FrameShake`] plays the shakes asked for; its
//! [`offset`](FrameShake::offset) moves the whole frame by whole console
//! pixels ([`GlyphBuffer::set_shake`](crate::frame::GlyphBuffer::set_shake)),
//! and every painter draws the frame moved by it.
//!
//! A shake is *trauma*, in thousandths: added up, capped at 1000, and
//! falling by [`SHAKE_DECAY_PER_S`] a second. The offset grows with the
//! square of the trauma, so a shake starts strong and settles softly. Its
//! direction is a hash of the time, changing about 30 times a second, so
//! the same asks at the same times shake the same way: in a replay, a test
//! or `frame-png`. Integers only.
//!
//! A shake changes what is painted, never what happened (ADR-0230 §3).
//!
//! ```
//! use shuyi_ui::frame::shake::{FrameShake, Shake};
//! let mut shake = FrameShake::default();
//! shake.advance(1000);
//! shake.add(Shake::new(1000));
//! let (dx, dy) = shake.offset();
//! assert!(dx.abs() <= 4 && dy.abs() <= 4);
//! // A full shake has settled a second later.
//! shake.advance(2000);
//! assert_eq!((shake.trauma(), shake.offset()), (0, (0, 0)));
//! ```

use shuyi_core::rng::mix64;

/// The most console pixels a full shake moves the frame on an axis, unless
/// the screen asks otherwise ([`Shake::with_max_px`]). *Tunable.*
pub const DEFAULT_SHAKE_PX: u8 = 4;

/// How much trauma a shake loses a second, in thousandths: at 1000 a full
/// shake lasts one second. *Tunable.*
pub const SHAKE_DECAY_PER_S: u32 = 1000;

/// The most trauma there is: a full shake.
pub const MAX_TRAUMA: u16 = 1000;

/// Seeds the shake's directions.
const SHAKE_SEED: u64 = 0x5348_414b_455f_3233;

/// How many milliseconds a shake holds one direction: about 30 a second.
const DIRECTION_MS: u64 = 33;

/// A shake asked for: how much trauma it adds, and how far a full shake moves the frame. Plain data,
/// built with [`new`](Self::new) and [`with_max_px`](Self::with_max_px).
#[derive(Copy, Clone, PartialEq, Eq, Debug, Hash)]
#[non_exhaustive]
pub struct Shake {
    /// The trauma it adds, in thousandths: 0 to [`MAX_TRAUMA`].
    pub trauma: u16,
    /// The most console pixels a full shake moves the frame on an axis.
    pub max_px: u8,
}

impl Shake {
    /// A shake of `trauma` thousandths (above [`MAX_TRAUMA`] counts as it),
    /// up to [`DEFAULT_SHAKE_PX`] pixels.
    pub const fn new(trauma: u16) -> Self {
        let trauma = if trauma > MAX_TRAUMA {
            MAX_TRAUMA
        } else {
            trauma
        };
        Self {
            trauma,
            max_px: DEFAULT_SHAKE_PX,
        }
    }

    /// The same shake, moving the frame up to `px` console pixels.
    #[must_use]
    pub const fn with_max_px(self, px: u8) -> Self {
        Self { max_px: px, ..self }
    }
}

/// The shake playing: its trauma, the largest `max_px` asked for since the
/// trauma was last 0, and the time it was last
/// [`advance`](Self::advance)d to.
#[derive(Copy, Clone, PartialEq, Eq, Debug, Default)]
#[non_exhaustive]
pub struct FrameShake {
    trauma: u16,
    max_px: u8,
    now_ms: u64,
    /// What the decay owes below one thousandth, in thousandths of one.
    carry: u32,
}

impl FrameShake {
    /// Adds `shake`'s trauma, capped at [`MAX_TRAUMA`]; its reach counts
    /// if it is the largest asked for since the trauma was last 0.
    pub fn add(&mut self, shake: Shake) {
        if shake.trauma == 0 {
            return;
        }
        self.trauma = self.trauma.saturating_add(shake.trauma).min(MAX_TRAUMA);
        self.max_px = self.max_px.max(shake.max_px);
    }

    /// Moves the clock on to `now_ms`, lowering the trauma by
    /// [`SHAKE_DECAY_PER_S`] for each second since the last call, in whole
    /// milliseconds, never below 0. A time before the last one changes
    /// nothing but the clock.
    pub fn advance(&mut self, now_ms: u64) {
        let elapsed = now_ms.saturating_sub(self.now_ms);
        self.now_ms = now_ms;
        (self.trauma, self.carry) = decay(self.trauma, self.carry, elapsed, SHAKE_DECAY_PER_S);
        if self.trauma == 0 {
            self.max_px = 0;
        }
    }

    /// The trauma, in thousandths.
    pub const fn trauma(&self) -> u16 {
        self.trauma
    }

    /// The frame's offset now, `(dx, dy)` in whole console pixels: an
    /// amplitude of `max_px × trauma² / 1 000 000` pixels, times a number
    /// from −1000 to 1000 hashed from the axis and the time (`now_ms / 33`),
    /// divided by 1000 and rounded toward zero. Never more than `max_px`
    /// on an axis, and `(0, 0)` at no trauma.
    pub fn offset(&self) -> (i32, i32) {
        let t = i64::from(self.trauma);
        let amplitude = i64::from(self.max_px) * t * t / 1_000_000;
        if amplitude == 0 {
            return (0, 0);
        }
        let slot = self.now_ms / DIRECTION_MS;
        let axis = |a: u64| {
            // In -1000..=1000.
            let n = i64::try_from(mix64(SHAKE_SEED ^ (a << 32) ^ slot) % 2001).unwrap_or(1000);
            i32::try_from(amplitude * (n - 1000) / 1000).unwrap_or(0)
        };
        (axis(0), axis(1))
    }
}

/// `trauma` and `carry` (what the decay owes below one thousandth, in
/// thousandths of one) after `elapsed_ms` at `per_s` thousandths a
/// second, in whole milliseconds, never below 0: at no trauma, no carry.
fn decay(trauma: u16, carry: u32, elapsed_ms: u64, per_s: u32) -> (u16, u32) {
    if trauma == 0 {
        return (0, 0);
    }
    let owed = elapsed_ms
        .saturating_mul(u64::from(per_s))
        .saturating_add(u64::from(carry));
    let left = u64::from(trauma).saturating_sub(owed / 1000);
    let left = u16::try_from(left).unwrap_or(0);
    let carry = if left == 0 {
        0
    } else {
        u32::try_from(owed % 1000).unwrap_or(0)
    };
    (left, carry)
}

#[cfg(test)]
mod tests;
