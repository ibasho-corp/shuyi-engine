//! A picture drawn in nine slices: its four corners kept,
//! its four edges and its middle stretched or repeated to fill a
//! rectangle of any size. Every 2D engine has one (Godot's
//! `NinePatchRect`, Unity's 9-sliced sprites):
//! most of a 2D game's windows, menus and name plates are drawn from one
//! small picture this way.
//!
//! These are the plain values; `shuyi_ui::frame::slice` turns one into
//! sprites, and a panel wears one as its frame
//! (`shuyi_ui::frame::draw::PanelFrame`).

use crate::image::Picture;

/// How an edge between two corners fills its length.
///
/// Kind 6 of ADR-0039: more ways may come, so a `match` on it has a `_` arm.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum EdgeFill {
    /// One copy of the edge, stretched along it.
    #[default]
    Stretch,
    /// The edge repeated from the corner's inner side; the last copy is
    /// cut, never squeezed.
    Tile,
}

/// How the middle of a nine-slice fills what the borders leave.
///
/// Kind 6 of ADR-0039: more ways may come, so a `match` on it has a `_` arm.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum CenterFill {
    /// One copy, stretched both ways.
    #[default]
    Stretch,
    /// Repeated from its top-left corner; the last row and column are cut.
    Tile,
    /// Not drawn: what is under it shows.
    Empty,
}

/// How far a nine-slice's corners reach into its picture, in the
/// picture's pixels: the left corners are `left` wide, the top ones `top`
/// tall, and so on. A plain value (kind 1 of ADR-0039): its fields name
/// the four numbers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Borders {
    /// The left corners' and the left edge's width.
    pub left: u32,
    /// The top corners' and the top edge's height.
    pub top: u32,
    /// The right corners' and the right edge's width.
    pub right: u32,
    /// The bottom corners' and the bottom edge's height.
    pub bottom: u32,
}

impl Borders {
    /// The same border on every side.
    pub const fn uniform(px: u32) -> Self {
        Self {
            left: px,
            top: px,
            right: px,
            bottom: px,
        }
    }

    /// `left` and `right` cut so that together they are at most `w`
    /// (`right` first, then `left`), and `top` and `bottom` likewise to
    /// `h`: borders that fit a picture of `w × h`.
    #[must_use]
    pub fn fitted(self, w: u32, h: u32) -> Self {
        let right = self.right.min(w);
        let left = self.left.min(w - right);
        let bottom = self.bottom.min(h);
        let top = self.top.min(h - bottom);
        Self {
            left,
            top,
            right,
            bottom,
        }
    }
}

/// A picture drawn in nine slices: its [`Borders`] in the picture's
/// pixels, how its edges and middle fill, and how many console pixels one
/// picture pixel is (`zoom`; 0 counts as 1), or that and a half
/// ([`half_step`](Self::half_step): 1.5x from a `zoom` of 1).
///
/// Kind 2 of ADR-0039: build it with [`NineSlice::new`] and its `with_`
/// methods.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct NineSlice {
    /// The picture (an image and a rectangle of it).
    pub picture: Picture,
    /// Where its corners end.
    pub borders: Borders,
    /// How its edges fill.
    pub edges: EdgeFill,
    /// How its middle fills.
    pub center: CenterFill,
    /// Console pixels per picture pixel.
    pub zoom: u8,
    /// Drawn half a console pixel per picture pixel bigger than `zoom`,
    /// on whole screen pixels: each picture pixel is
    /// [`half_step_zoom`]`(zoom, scale)` screen pixels at a window scale of
    /// `scale` (3 at scale 2 for a `zoom` of 1: 1.5x). Only the corners
    /// and the edges' thickness grow; the edges' length and the middle
    /// fill what they leave.
    pub half_step: bool,
}

/// How many screen pixels one picture pixel of a nine-slice is, drawn at
/// `zoom` and a half ([`NineSlice::half_step`]) at a window scale of
/// `scale`: the whole number nearest `(zoom + ½) × scale`, a tie rounding
/// down, and never less than 1. For a `zoom` of 1 (1.5x) that is 1 at
/// scale 1 (the font's pixel), 3 at scale 2, 4 at scale 3 (4.5 rounds
/// down) and 6 at scale 4, so a frame is exactly 1.5 times its picture at
/// an even scale. A `zoom` of 0 counts as 1.
///
/// ```
/// use shuyi_assets::nine_slice::half_step_zoom;
/// let n: Vec<u32> = (1..=4).map(|scale| half_step_zoom(1, scale)).collect();
/// assert_eq!(n, [1, 3, 4, 6]);
/// ```
pub const fn half_step_zoom(zoom: u32, scale: u32) -> u32 {
    let zoom = if zoom == 0 { 1 } else { zoom };
    // (2 zoom + 1) × scale / 2, rounded down: a tie (an odd product) goes
    // down, and every other value is exact.
    let n = zoom
        .saturating_mul(2)
        .saturating_add(1)
        .saturating_mul(scale)
        / 2;
    if n == 0 { 1 } else { n }
}

impl NineSlice {
    /// `picture` cut at `borders`, its edges and middle stretched, at one
    /// console pixel per picture pixel.
    pub const fn new(picture: Picture, borders: Borders) -> Self {
        Self {
            picture,
            borders,
            edges: EdgeFill::Stretch,
            center: CenterFill::Stretch,
            zoom: 1,
            half_step: false,
        }
    }

    /// This slice with its edges filled as `edges`.
    #[must_use]
    pub const fn with_edges(self, edges: EdgeFill) -> Self {
        Self { edges, ..self }
    }

    /// This slice with its middle filled as `centre`.
    #[must_use]
    pub const fn with_center(self, center: CenterFill) -> Self {
        Self { center, ..self }
    }

    /// This slice drawn at `zoom` console pixels per picture pixel.
    #[must_use]
    pub const fn with_zoom(self, zoom: u8) -> Self {
        Self { zoom, ..self }
    }

    /// This slice drawn half a step bigger than its zoom, or not
    /// ([`half_step`](Self::half_step)): `with_zoom(1).with_half_step(true)`
    /// is 1.5x.
    #[must_use]
    pub const fn with_half_step(self, half_step: bool) -> Self {
        Self { half_step, ..self }
    }

    /// Screen pixels per picture pixel at a window scale of `scale`: the
    /// zoom times `scale`, or [`half_step_zoom`] with a half step.
    pub const fn screen_zoom(&self, scale: u32) -> u32 {
        if self.half_step {
            half_step_zoom(self.scale(), scale)
        } else {
            self.scale().saturating_mul(scale)
        }
    }

    /// The zoom it is drawn at: [`zoom`](Self::zoom), 0 counting as 1.
    pub const fn scale(&self) -> u32 {
        if self.zoom == 0 { 1 } else { self.zoom as u32 }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fitted_borders_cut_right_then_left() {
        let b = Borders {
            left: 10,
            top: 3,
            right: 12,
            bottom: 2,
        };
        assert_eq!(b.fitted(16, 8), Borders { left: 4, ..b });
        assert_eq!(
            b.fitted(8, 4),
            Borders {
                left: 0,
                top: 2,
                right: 8,
                bottom: 2
            }
        );
        assert_eq!(b.fitted(30, 30), b);
        assert_eq!(Borders::uniform(5).fitted(0, 0), Borders::default());
    }

    #[test]
    fn zoom_zero_counts_as_one() {
        let table =
            crate::image::ImageTable::new([("f.png", crate::image::ImageInfo::new(9, 9))].into());
        let picture = Picture {
            image: table.id("f.png").unwrap(),
            rect: crate::image::ImageRect {
                x: 0,
                y: 0,
                w: 9,
                h: 9,
            },
        };
        let slice = NineSlice::new(picture, Borders::uniform(3));
        assert_eq!(slice.scale(), 1);
        assert_eq!(slice.with_zoom(0).scale(), 1);
        assert_eq!(slice.with_zoom(3).scale(), 3);
        assert_eq!(
            slice.with_center(CenterFill::Empty).center,
            CenterFill::Empty
        );
        assert_eq!(slice.with_edges(EdgeFill::Tile).edges, EdgeFill::Tile);
    }

    #[test]
    fn a_half_step_is_the_nearest_whole_screen_pixel_a_tie_down() {
        // 1.5x: 1.5, 3, 4.5, 6 rounded, the tie at scale 3 down.
        let n: Vec<u32> = (1..=4).map(|s| half_step_zoom(1, s)).collect();
        assert_eq!(n, [1, 3, 4, 6]);
        // 2.5x: 2.5 → 2, 5, 7.5 → 7, 10.
        let n: Vec<u32> = (1..=4).map(|s| half_step_zoom(2, s)).collect();
        assert_eq!(n, [2, 5, 7, 10]);
        // Never less than 1, a zoom of 0 counting as 1.
        assert_eq!(half_step_zoom(1, 0), 1);
        assert_eq!(half_step_zoom(0, 2), 3);
        // A 34-pixel border at 1.5x: 34, 102 and 136 screen pixels.
        let border: Vec<u32> = (1..=3).map(|s| 34 * half_step_zoom(1, s)).collect();
        assert_eq!(border, [34, 102, 136]);
    }

    #[test]
    fn a_slices_screen_zoom_is_its_zoom_times_the_scale_or_a_half_step() {
        let table =
            crate::image::ImageTable::new([("f.png", crate::image::ImageInfo::new(9, 9))].into());
        let picture = Picture {
            image: table.id("f.png").unwrap(),
            rect: crate::image::ImageRect {
                x: 0,
                y: 0,
                w: 9,
                h: 9,
            },
        };
        let slice = NineSlice::new(picture, Borders::uniform(3)).with_zoom(2);
        assert!(!slice.half_step);
        assert_eq!(slice.screen_zoom(3), 6);
        assert_eq!(slice.with_half_step(true).screen_zoom(3), 7);
        assert_eq!(slice.with_zoom(1).with_half_step(true).screen_zoom(2), 3);
    }
}
