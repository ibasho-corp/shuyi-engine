//! The frame's flash: a [`Flash`] is shown as the frame's
//! [`Veil`](crate::frame::Veil) in its colour, fading from its strength to
//! nothing over its time ([`Flash::alpha`]). No more than
//! [`FLASHES_PER_S`] flashes may start in any one second (WCAG 2.3.1),
//! and with the player's
//! [`flashing`](crate::settings::Settings::flashing) off a flash is at most
//! [`GENTLE_FLASH`] strong. Integers only.
//!
//! On the one-bit screen a flash in a colour whose shade flips (a role
//! whose pattern says `invert: true`) flips the pixels it covers, as a
//! flipping rectangle does.
//!
//! ```
//! use shuyi_ui::frame::Rgb;
//! use shuyi_ui::frame::flash::Flash;
//! let flash = Flash::new(Rgb::new(255, 255, 255), 200);
//! assert_eq!(flash.alpha(0), 255);
//! assert_eq!(flash.alpha(100), 127);
//! assert_eq!(flash.alpha(200), 0);
//! ```

use crate::frame::color::Rgb;

/// The strongest a flash shows while the player's
/// [`flashing`](crate::settings::Settings::flashing) is off: a quarter.
/// *Tunable.*
pub const GENTLE_FLASH: u8 = 64;

/// The most flashes that start in any one second (WCAG 2.3.1): one asked
/// for sooner is dropped.
pub const FLASHES_PER_S: usize = 3;

/// A flash asked for: the colour, how strong it starts (255 hides the frame), and how long it
/// takes to fade. Plain data, built with [`new`](Self::new) and
/// [`with_strength`](Self::with_strength).
#[derive(Copy, Clone, PartialEq, Eq, Debug, Hash)]
#[non_exhaustive]
pub struct Flash {
    /// Its colour.
    pub color: Rgb,
    /// How much of the frame it hides as it starts: 255 all.
    pub strength: u8,
    /// How long it fades, in milliseconds. A flash of 0 ms shows nothing.
    pub ms: u16,
}

impl Flash {
    /// A flash of `color` at full strength, fading over `ms` milliseconds.
    pub const fn new(color: Rgb, ms: u16) -> Self {
        Self {
            color,
            strength: u8::MAX,
            ms,
        }
    }

    /// The same flash, starting at `strength` (255 hides the frame).
    #[must_use]
    pub const fn with_strength(self, strength: u8) -> Self {
        Self { strength, ..self }
    }

    /// Its veil's alpha `elapsed_ms` after it started:
    /// `strength × (ms − elapsed) / ms`, and 0 from `ms` on.
    pub fn alpha(self, elapsed_ms: u64) -> u8 {
        let ms = u64::from(self.ms);
        if elapsed_ms >= ms {
            return 0;
        }
        let alpha = u64::from(self.strength) * (ms - elapsed_ms) / ms;
        u8::try_from(alpha).unwrap_or(u8::MAX)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_flash_fades_from_its_strength_to_nothing() {
        let white = Rgb::new(255, 255, 255);
        let flash = Flash::new(white, 100).with_strength(200);
        let seen: Vec<_> = [0, 1, 50, 99, 100, 5000]
            .into_iter()
            .map(|t| flash.alpha(t))
            .collect();
        assert_eq!(seen, [200, 198, 100, 2, 0, 0]);
        assert_eq!(Flash::new(white, 0).alpha(0), 0, "0 ms shows nothing");
        assert_eq!(Flash::new(white, 10).strength, 255);
    }
}
