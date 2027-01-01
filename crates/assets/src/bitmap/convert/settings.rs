//! The `convert` import settings (ADR-0057): how a picture is made one-bit
//! enlarged and in named styles, written in a `.meta` file in whole
//! numbers.
use crate::prelude::*;

use serde::Deserialize;

use super::{Lines, Method, Rgba, convert, lift, with_rim};
use crate::bitmap::MAX_BYTES;
use crate::import_settings::ImportSettings;

/// A picture's `convert` import settings section: made one-bit enlarged to
/// the size it is shown at, in one or more named styles, lightened before
/// and given a white rim after if it says so. A picture whose section
/// names a style is made by it, not by its `onebit` section
/// ([`OneBitSettings`](crate::bitmap::dither::OneBitSettings)). Every
/// field may be left out, and with no style the step is off:
/// `(convert: ())` beside a picture turns its folder's off.
///
/// ```ron
/// // portraits/_folder.meta
/// (convert: (
///     scale: (2, 1),
///     styles: [
///         (name: "plain"),
///         (name: "lined", curve: 800, lines: Some((contrast: 300, dark: 150))),
///     ],
/// ))
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, Deserialize)]
#[serde(default, deny_unknown_fields)]
#[non_exhaustive]
pub struct ConvertSettings {
    /// How much bigger the picture is made: the first number divided by
    /// the second, `(2, 1)` for twice, `(5, 4)` for 1.25 times.
    pub scale: (u32, u32),
    /// The ways it is made, each a style of its one-bit picture, in order;
    /// none turns the step off.
    pub styles: Vec<ConvertStyle>,
    /// How it is lightened before it is converted, if it is ([`lift`]).
    pub lift: Option<ConvertLift>,
    /// How wide a white rim it gets round its figure, in the pixels of the
    /// enlarged picture ([`with_rim`]); 0 for none.
    pub rim: u16,
}

/// One style of a picture's [`ConvertSettings`]: its name, and its
/// [`Method`] in whole numbers.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Deserialize)]
#[serde(default, deny_unknown_fields)]
#[non_exhaustive]
pub struct ConvertStyle {
    /// Its name, for people and tools: the picture's file keeps the
    /// styles' order, not their names.
    pub name: String,
    /// [`Method::curve`] in thousandths: 1000 leaves the greys, less
    /// lightens them.
    pub curve: u16,
    /// [`Method::stretch`] in thousandths: 30 for 3% at each end.
    pub stretch: u16,
    /// [`Method::levels`]: 0 rounds nothing.
    pub levels: u8,
    /// The art's own dark lines drawn black on top, if any.
    pub lines: Option<ConvertLines>,
}

/// Which pixels are dark lines ([`Lines`]), in thousandths of the full
/// brightness.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize)]
#[serde(default, deny_unknown_fields)]
#[non_exhaustive]
pub struct ConvertLines {
    /// [`Lines::contrast`] in thousandths.
    pub contrast: u16,
    /// [`Lines::dark`] in thousandths.
    pub dark: u16,
}

/// How a picture is lightened before it is converted: each colour channel
/// `v` becomes `scale / 1000 × v + floor` ([`lift`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize)]
#[serde(default, deny_unknown_fields)]
#[non_exhaustive]
pub struct ConvertLift {
    /// What each channel is multiplied by, in thousandths.
    pub scale: u16,
    /// What is added to it, 0 to 255: what black becomes.
    pub floor: u8,
}

impl Default for ConvertSettings {
    /// No style (the step is off), at the picture's own size.
    fn default() -> Self {
        Self {
            scale: (1, 1),
            styles: Vec::new(),
            lift: None,
            rim: 0,
        }
    }
}

impl Default for ConvertStyle {
    /// The plain method, [`Method::BAYER`], with no name.
    fn default() -> Self {
        Self::new("")
    }
}

impl Default for ConvertLines {
    /// A pixel 0.3 darker than its brightest neighbour, or at most 0.15
    /// bright.
    fn default() -> Self {
        Self {
            contrast: 300,
            dark: 150,
        }
    }
}

impl Default for ConvertLift {
    /// The picture as it is.
    fn default() -> Self {
        Self {
            scale: 1000,
            floor: 0,
        }
    }
}

impl ImportSettings for ConvertSettings {
    const SECTION: &str = "convert";
}

/// `v` thousandths: the `f32` nearest to it, as a literal is.
fn thousandths(v: u16) -> f32 {
    f32::from(v) / 1000.0
}

impl ConvertStyle {
    /// The style `name` made by the plain method, [`Method::BAYER`].
    #[must_use]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            curve: 1000,
            stretch: 30,
            levels: 0,
            lines: None,
        }
    }

    /// How it is made.
    fn method(&self) -> Method {
        Method {
            curve: thousandths(self.curve),
            stretch: thousandths(self.stretch),
            levels: self.levels,
            lines: self.lines.map(|lines| Lines {
                contrast: thousandths(lines.contrast),
                dark: thousandths(lines.dark),
            }),
        }
    }
}

impl ConvertSettings {
    /// Whether the step is on: a style is named.
    pub const fn is_on(&self) -> bool {
        !self.styles.is_empty()
    }

    /// Each style's method, in order.
    pub fn methods(&self) -> Vec<Method> {
        self.styles.iter().map(ConvertStyle::method).collect()
    }

    /// The one-bit picture file of the `width` × `height` picture of
    /// `rgba` pixels, 4 bytes each: lightened ([`lift`]), enlarged and
    /// made in each style ([`convert`]), then given its rim
    /// ([`with_rim`]). An error, in plain words, for pixels that aren't
    /// that size, a scale with a 0, no style, or a picture too big for the
    /// file.
    pub fn make(&self, width: u32, height: u32, rgba: &[u8]) -> Result<Vec<u8>, String> {
        self.check_size(width, height)?;
        let lifted = self.lift.map(|l| lift(rgba, l.scale, l.floor));
        let pixels = lifted.as_deref().unwrap_or(rgba);
        let image = Rgba::new(width, height, pixels).ok_or_else(|| {
            format!(
                "a {width}×{height} px picture can't be made of {} bytes of pixels",
                rgba.len()
            )
        })?;
        let file = convert(&image, self.scale, &self.methods())?;
        with_rim(&file, self.rim)
    }

    /// Refuses a scale that makes a file too big to read back, before any
    /// of it is made: a mistyped one would fill the memory.
    fn check_size(&self, width: u32, height: u32) -> Result<(), String> {
        let (num, den) = self.scale;
        // Each rounded down, so no picture that fits is refused.
        let side = |v: u32| u64::from(v) * u64::from(num) / u64::from(den.max(1));
        let plane = side(width).saturating_mul(side(height)) / 8;
        if plane.saturating_mul(self.styles.len() as u64) > MAX_BYTES as u64 {
            return Err(format!(
                "{width}×{height} px made {num} / {den} times as big is over the {} MiB a \
                 one-bit picture file may be",
                MAX_BYTES >> 20
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
