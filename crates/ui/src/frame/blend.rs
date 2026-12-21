//! How an item's colour meets what is already drawn under it: the
//! frame's blend modes ([`Blend`]) and their rules, in integers, the same
//! on every platform. The raster ([`raster`](crate::frame::raster)), the
//! reference every backend is held to, draws by them pixel for pixel.
//!
//! Per channel, `s` is the item's colour, `a` its alpha and `d` what is
//! beneath it, each from 0 to 255:
//!
//! - [`Blend::Alpha`]: `(s·a + d·(255 − a) + 127) / 255`, laid over;
//! - [`Blend::Add`]: `min(255, d + mul(s, a))`, added: it never darkens;
//! - [`Blend::Multiply`]: `(d·(65025 − a·(255 − s)) + 32512) / 65025`,
//!   which is `d` times `s` at full alpha and `d` at none: it never
//!   brightens.
//!
//! [`mul`] is the one rounding rule, `x·y / 255` to the nearest; each rule
//! rounds once.
//!
//! Where `s` and `a` come from:
//!
//! - a sprite's pixel: `s = mul(paint.apply(texel), brightness)` per
//!   channel and `a = mul(texel's alpha, opacity)`;
//! - a rectangle ([`Overlay`](crate::frame::Overlay)): its colour and its
//!   opacity.
//!
//! A GPU draws in floats, within one step per channel of these rules.
//!
//! The one-bit renderer has no colours, only black and white: an item
//! added draws only its white pixels (it can only lighten), one
//! multiplied only its black pixels (it can only darken). Drawn as
//! laid over, the black surround of art made to be added, and the white
//! surround of art made to be multiplied, would show as boxes.

use crate::frame::color::Rgb;

/// How an item's pixels meet what is already drawn under them: a
/// sprite's ([`Sprite::blend`](crate::frame::Sprite::blend)) or a
/// rectangle's ([`Overlay::blend`](crate::frame::Overlay::blend)). The
/// rules are this module's.
///
/// Kind 6 of ADR-0039: more blends may come, so a `match` on it has a `_`
/// arm.
#[derive(Copy, Clone, PartialEq, Eq, Debug, Hash, Default)]
#[non_exhaustive]
pub enum Blend {
    /// Laid over what is under it, as see-through as its alpha.
    #[default]
    Alpha,
    /// Added to what is under it, each channel `d + s·a` up to full: it
    /// only brightens (light, a glow, sparks, lasers).
    Add,
    /// What is under it multiplied by its colour, as much as its alpha:
    /// it only darkens (a shadow, a stain, a colour filter). White leaves
    /// what is under it as it was.
    Multiply,
}

impl Blend {
    /// Lowercase name, as in snapshots.
    pub const fn name(self) -> &'static str {
        match self {
            Blend::Alpha => "alpha",
            Blend::Add => "add",
            Blend::Multiply => "multiply",
        }
    }

    /// `over`, of alpha `alpha`, meeting `under` as this blend says
    /// (the module's rules), each channel rounded once.
    ///
    /// ```
    /// use shuyi_ui::frame::{Blend, Rgb};
    /// let under = Rgb::new(100, 200, 50);
    /// let glow = Rgb::new(200, 100, 0);
    /// assert_eq!(Blend::Add.mix(under, glow, 255), Rgb::new(255, 255, 50));
    /// // Black at half alpha halves what is under it.
    /// let shadow = Blend::Multiply.mix(Rgb::new(200, 200, 200), Rgb::new(0, 0, 0), 128);
    /// assert_eq!(shadow, Rgb::new(100, 100, 100));
    /// ```
    #[must_use]
    pub const fn mix(self, under: Rgb, over: Rgb, alpha: u8) -> Rgb {
        Rgb::new(
            self.channel(under.r, over.r, alpha),
            self.channel(under.g, over.g, alpha),
            self.channel(under.b, over.b, alpha),
        )
    }

    /// One channel of [`mix`](Self::mix).
    #[allow(clippy::cast_possible_truncation)] // each rule is 0..=255
    const fn channel(self, d: u8, s: u8, a: u8) -> u8 {
        let (d, s, a) = (d as u32, s as u32, a as u32);
        let out = match self {
            Blend::Add => {
                let sum = d + mul(s as u8, a as u8) as u32;
                if sum > 255 { 255 } else { sum }
            }
            Blend::Multiply => (d * (65025 - a * (255 - s)) + 32512) / 65025,
            Blend::Alpha => (s * a + d * (255 - a) + 127) / 255,
        };
        out as u8
    }
}

/// `x·y / 255` rounded to the nearest (there is never a tie): one value
/// scaled by another, 255 standing for 1. The one rounding rule of the
/// blends.
///
/// ```
/// use shuyi_ui::frame::blend::mul;
/// assert_eq!(mul(255, 77), 77);
/// assert_eq!(mul(128, 128), 64);
/// assert_eq!(mul(0, 255), 0);
/// ```
#[must_use]
#[allow(clippy::cast_possible_truncation)] // at most 255
pub const fn mul(x: u8, y: u8) -> u8 {
    ((x as u32 * y as u32 + 127) / 255) as u8
}

/// `color` scaled by `by`, each channel with [`mul`]: a colour tinted.
#[must_use]
pub(crate) const fn mul_rgb(color: Rgb, by: Rgb) -> Rgb {
    Rgb::new(mul(color.r, by.r), mul(color.g, by.g), mul(color.b, by.b))
}

#[cfg(test)]
mod tests;
