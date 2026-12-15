//! Screen transition looks (ADR-0230): how a change of screen is painted,
//! from the last frame shown to the new one. A screen asks for one with
//! [`Ctx::transition_look`](crate::Ctx::transition_look) in the update
//! that returns its [`Transition`](crate::screen::Transition), and
//! [`Game`](crate::Game) plays it: each frame it draws the screens, then
//! [`compose`]s the frame shown at the look's [`progress`].
//!
//! A look changes what is painted, never what happened: the stack has
//! changed when the screen asked, and tests of what happened read the
//! stack and the state. Integers only, so a look is the same frame on
//! every target.
//!
//! - [`TransitionLook::Cut`], the default: the new frame at once.
//! - [`TransitionLook::Fade`]: the old frame goes under a [`Veil`] of one
//!   colour, then the new one comes out from under it.
//!
//! ```
//! use shuyi_ui::frame::transition::{TransitionLook, compose, progress};
//! use shuyi_ui::frame::{Cell, GlyphBuffer, Rgb};
//! let (black, white) = (Rgb::new(0, 0, 0), Rgb::new(255, 255, 255));
//! let from = GlyphBuffer::new(4, 2, Cell::new('a', white, black));
//! let mut to = GlyphBuffer::new(4, 2, Cell::new('b', white, black));
//! let look = TransitionLook::fade(400, black);
//! // Half way, the frame is all veil.
//! assert_eq!(progress(200, look.ms()), 500);
//! compose(look, &from, &mut to, 500);
//! assert_eq!(to.veil().map(|v| v.alpha), Some(255));
//! ```

use shuyi_core::ease::{Ease, Easing, ONE};

use crate::frame::color::Rgb;
use crate::frame::glyph_buffer::{GlyphBuffer, TransitionNote, Veil};

/// How a change of screen is painted. Plain data: a screen builds one
/// with [`fade`](Self::fade) and hands it to
/// [`Ctx::transition_look`](crate::Ctx::transition_look). A look of 0 ms
/// is a cut.
#[derive(Copy, Clone, PartialEq, Eq, Debug, Hash, Default)]
#[non_exhaustive]
pub enum TransitionLook {
    /// The new frame at once.
    #[default]
    Cut,
    /// The old frame fades into `through` in the first half, and the new
    /// one out of it in the second, over `ms` milliseconds.
    Fade {
        /// How long it plays, in milliseconds.
        ms: u16,
        /// The colour it fades through.
        through: Rgb,
    },
}

impl TransitionLook {
    /// A fade through `through` over `ms` milliseconds.
    pub const fn fade(ms: u16, through: Rgb) -> Self {
        Self::Fade { ms, through }
    }

    /// This look through `color`: a fade's colour. A cut stays a cut.
    #[must_use]
    pub const fn through(self, color: Rgb) -> Self {
        match self {
            Self::Fade { ms, .. } => Self::Fade { ms, through: color },
            Self::Cut => Self::Cut,
        }
    }

    /// Its name, as a frame's snapshot and `frame-png` print it: `cut`
    /// or `fade`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Cut => "cut",
            Self::Fade { .. } => "fade",
        }
    }

    /// How long it plays, in milliseconds: 0 for a cut.
    pub const fn ms(self) -> u16 {
        match self {
            Self::Cut => 0,
            Self::Fade { ms, .. } => ms,
        }
    }

    /// Whether it plays as a cut: a [`Cut`](Self::Cut), or a look of 0 ms.
    pub const fn is_cut(self) -> bool {
        self.ms() == 0
    }
}

/// How far a look of `ms` milliseconds is, `elapsed_ms` after it started,
/// in thousandths: eased in and out ([`Ease::Smooth`], scaled from and to
/// thousandths, to the nearest). 1000 once the time is up, and for a look
/// of 0 ms.
///
/// ```
/// use shuyi_ui::frame::transition::progress;
/// assert_eq!(progress(0, 400), 0);
/// assert_eq!(progress(100, 400), 156);
/// assert_eq!(progress(200, 400), 500);
/// assert_eq!(progress(400, 400), 1000);
/// assert_eq!(progress(5, 0), 1000);
/// ```
pub fn progress(elapsed_ms: u32, ms: u16) -> u16 {
    if ms == 0 {
        return 1000;
    }
    let linear = (u64::from(elapsed_ms) * 1000 / u64::from(ms)).min(1000);
    // In 1/65536, as the curve takes it: at most `ONE`.
    let p = i32::try_from(linear * 65_536 / 1000).unwrap_or(ONE);
    let eased = i64::from(Ease::Smooth.ease(p)).clamp(0, i64::from(ONE));
    let permille = (eased * 1000 + i64::from(ONE / 2)) / i64::from(ONE);
    u16::try_from(permille).unwrap_or(1000)
}

/// Makes `to`, which holds the new frame as the screens drew it, the
/// frame shown `permille` thousandths of the way through `look` from
/// `from`, the last frame shown before it. Pure: the same inputs give the
/// same frame. It sets `to`'s [transition note](TransitionNote) to the
/// look and `permille`. Two frames of different sizes
/// ([`spec`](GlyphBuffer::spec)s) compose as a cut, and so does a
/// [cut](TransitionLook::is_cut): `to` as drawn, with no note.
///
/// - A [`Fade`](TransitionLook::Fade): below 500, `to` becomes a copy of
///   `from` under a [`Veil`] of `through` whose alpha rises from 0 to
///   255; from 500, `to` as drawn, under a veil falling from 255 to 0.
///
/// `to` keeps its own painted pictures (with those `from` shows), widths
/// and key caps: it is the buffer the screens draw into again.
pub fn compose(look: TransitionLook, from: &GlyphBuffer, to: &mut GlyphBuffer, permille: u16) {
    if look.is_cut() || from.spec() != to.spec() {
        return;
    }
    let permille = permille.min(1000);
    match look {
        TransitionLook::Cut => {}
        TransitionLook::Fade { through, .. } => {
            let alpha = if permille < 500 {
                to.show_frame_of(from);
                u32::from(permille) * 255 / 500
            } else {
                u32::from(1000 - permille) * 255 / 500
            };
            let alpha = u8::try_from(alpha).unwrap_or(u8::MAX);
            to.set_veil(Some(Veil::new(through, alpha)));
        }
    }
    to.set_transition_note(Some(TransitionNote::new(look.name(), permille)));
}

#[cfg(test)]
mod tests;
