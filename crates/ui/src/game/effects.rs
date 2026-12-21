//! The frame's shake and flash as [`Game`](super::Game) plays them
//! (ticket 4153): what the screens asked for ([`Ctx::shake`],
//! [`Ctx::flash`]), under the platform's idle motion, the player's
//! motion, shake and flashing settings, and the photosensitivity rules.
//! Like a look, they change what is painted, never what happened
//! (ADR-0230 §3).
//!
//! [`Ctx::shake`]: crate::Ctx::shake
//! [`Ctx::flash`]: crate::Ctx::flash

use crate::prelude::*;

use crate::frame::color::Rgb;
use crate::frame::flash::{FLASHES_PER_S, Flash, GENTLE_FLASH};
use crate::frame::glyph_buffer::{GlyphBuffer, Veil};
use crate::frame::shake::{FrameShake, Shake};
use crate::frame::transition::TransitionLook;
use crate::settings::{MAX_SHAKE_STRENGTH, Motion};

/// The span in which no more than [`FLASHES_PER_S`] flashes start, in
/// milliseconds.
const FLASH_WINDOW_MS: u64 = 1000;

/// What decides how the asks play: the platform's idle motion and the
/// player's settings.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(super) struct Rules {
    /// Whether idle motion is on: else nothing asked plays.
    pub(super) idle_motion: bool,
    /// The player's motion: under [`Motion::Reduced`] nothing shakes.
    pub(super) motion: Motion,
    /// The player's shake strength, 0 to [`MAX_SHAKE_STRENGTH`].
    pub(super) shake_strength: u8,
    /// Whether the player allows full flashes: else each is at most
    /// [`GENTLE_FLASH`].
    pub(super) flashing: bool,
}

/// The shake playing, the flash showing and when the last flashes
/// started.
#[derive(Debug, Default)]
pub(super) struct Effects {
    shake: FrameShake,
    /// The flash showing and its start, in the clock's milliseconds.
    flash: Option<(Flash, u64)>,
    /// When the last [`FLASHES_PER_S`] flashes started, the oldest
    /// first, `None` before as many have.
    starts: [Option<u64>; FLASHES_PER_S],
}

impl Effects {
    /// Moves the shake on to `now_ms`, then plays what was asked at
    /// `now_ms` under `rules`: every shake, scaled by the shake strength
    /// (dropped under [`Motion::Reduced`], which stops the shake playing
    /// too), and the flash, capped while flashing is off, which replaces
    /// the one showing unless [`FLASHES_PER_S`] flashes started in the
    /// last second (then it is dropped). With idle motion off everything
    /// asked is dropped and nothing plays. Whether the flash started.
    pub(super) fn play(
        &mut self,
        now_ms: u64,
        rules: Rules,
        shakes: Vec<Shake>,
        flash: Option<Flash>,
    ) -> bool {
        self.shake.advance(now_ms);
        if !rules.idle_motion {
            self.shake = FrameShake::default();
            self.flash = None;
            return false;
        }
        if rules.motion == Motion::Reduced {
            self.shake = FrameShake::default();
        } else {
            for shake in shakes {
                if let Some(shake) = scaled(shake, rules.shake_strength) {
                    self.shake.add(shake);
                }
            }
        }
        let Some(flash) = flash else {
            return false;
        };
        let flash = if rules.flashing {
            flash
        } else {
            flash.with_strength(flash.strength.min(GENTLE_FLASH))
        };
        // A flash that shows nothing starts nothing.
        if flash.alpha(0) == 0 || !self.may_start(now_ms) {
            return false;
        }
        self.flash = Some((flash, now_ms));
        self.starts.rotate_left(1);
        self.starts[FLASHES_PER_S - 1] = Some(now_ms);
        true
    }

    /// Whether a flash may start at `now_ms`: fewer than
    /// [`FLASHES_PER_S`] started in the second before it. A clock gone
    /// back counts as no time passed.
    fn may_start(&self, now_ms: u64) -> bool {
        self.starts[0].is_none_or(|oldest| now_ms.saturating_sub(oldest) >= FLASH_WINDOW_MS)
    }

    /// Sets `buffer`'s shake to the shake's offset, and its veil to the
    /// flash showing at `now_ms`, in place of the veil it has; a flash
    /// faded out ends.
    pub(super) fn draw(&mut self, now_ms: u64, buffer: &mut GlyphBuffer) {
        let (dx, dy) = self.shake.offset();
        buffer.set_shake(dx, dy);
        let Some((flash, start)) = self.flash else {
            return;
        };
        let alpha = flash.alpha(now_ms.saturating_sub(start));
        if alpha == 0 {
            self.flash = None;
        } else {
            buffer.set_veil(Some(Veil::new(flash.color, alpha)));
        }
    }
}

/// `shake` with its trauma scaled by `strength`
/// (`trauma × strength / MAX_SHAKE_STRENGTH`), or `None` if nothing is
/// left of it.
fn scaled(shake: Shake, strength: u8) -> Option<Shake> {
    let strength = u32::from(strength.min(MAX_SHAKE_STRENGTH));
    let trauma = u32::from(shake.trauma) * strength / u32::from(MAX_SHAKE_STRENGTH);
    let trauma = u16::try_from(trauma).ok().filter(|&t| t > 0)?;
    Some(Shake::new(trauma).with_max_px(shake.max_px))
}

/// `look` as it plays under [`Motion::Reduced`]: a wipe or a dissolve
/// is a fade of the same length, through its `through` colour or else
/// `clear`, the colour the frame is cleared to; a fade and a cut play as
/// asked.
pub(super) fn reduced(look: TransitionLook, clear: Rgb) -> TransitionLook {
    match look {
        TransitionLook::Wipe { ms, through, .. } | TransitionLook::Dissolve { ms, through } => {
            TransitionLook::fade(ms, through.unwrap_or(clear))
        }
        other => other,
    }
}

#[cfg(test)]
mod tests;
