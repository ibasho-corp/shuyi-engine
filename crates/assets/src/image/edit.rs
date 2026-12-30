//! Pixel edits on an [`Image`], for a tool that imports a bought picture.
//! None of them reads or writes a file.
//!
//! | Edit | What it does |
//! |---|---|
//! | [`Image::crop`], [`Image::cell`] | cut a rectangle, or a cell of a grid ([`CellGrid`]) |
//! | [`Image::blit`], [`Image::blit_part`] | copy a picture, or a rectangle of one, onto this one |
//! | [`Image::over`] | draw a picture over this one, blended by its alpha |
//! | [`Image::flip_x`], [`Image::flip_y`] | mirror it left to right, or top to bottom |
//! | [`Image::key_out`] | make one colour clear |
//! | [`Image::map_colours`], [`Image::map_pixels`] | swap colours, or change each pixel |
//! | [`Image::tint_by_brightness`] | tint it, keeping its light and dark |
//! | [`Image::recolour_hues`] | change the colours within a range of hues |
//! | [`Image::halve`] | make it half as wide and as tall |
//!
//! An edit that makes a picture of another shape returns a new one; one that
//! paints changes the picture in place. None resizes by any factor but a
//! half.
//!
//! # A sheet's frames, its background keyed out
//!
//! ```
//! use shuyi_assets::image::Image;
//!
//! // A bought sheet of two 2 × 2 frames: a red pixel on magenta in each.
//! let mut sheet = Image::filled(4, 2, [255, 0, 255, 255]);
//! sheet.blit(&Image::filled(1, 1, [255, 0, 0, 255]), (0, 0));
//! sheet.blit(&Image::filled(1, 1, [255, 0, 0, 255]), (2, 1));
//! sheet.key_out([255, 0, 255]);
//!
//! let frames: Vec<Image> = (0..2).filter_map(|n| sheet.cell((n, 0), (2, 2))).collect();
//! // The left-facing walk is the right-facing one, mirrored.
//! let left = frames[0].flip_x();
//! assert_eq!(left.pixel(1, 0), Some([255, 0, 0, 255]));
//! assert_eq!(left.pixel(0, 0), Some([0; 4]));
//! ```

use super::{Image, ImageRect};

/// Hundredths of a degree once round the colour wheel.
const TURN: u16 = 36_000;

/// Hundredths of a degree in a sixth of the wheel.
const SIXTH: i32 = 6_000;

/// The cells of a sheet, for [`Image::cell`]: a cell's size, the sheet's
/// margin before the first and the spacing between two. A `(width, height)`
/// turns into cells with neither.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct CellGrid {
    /// A cell's width and height.
    pub size: (u32, u32),
    /// Pixels left of and above the first cell.
    pub margin: u32,
    /// Pixels between a cell and the next, across and down.
    pub spacing: u32,
}

impl CellGrid {
    /// Cells of `size`, with no margin and no spacing.
    #[must_use]
    pub const fn new(size: (u32, u32)) -> Self {
        Self {
            size,
            margin: 0,
            spacing: 0,
        }
    }

    /// These cells, `margin` pixels in from the sheet's left and top.
    #[must_use]
    pub const fn with_margin(mut self, margin: u32) -> Self {
        self.margin = margin;
        self
    }

    /// These cells, `spacing` pixels apart.
    #[must_use]
    pub const fn with_spacing(mut self, spacing: u32) -> Self {
        self.spacing = spacing;
        self
    }

    /// Where cell `(column, row)` is. Saturates rather than overflow, so a
    /// cell past `u32` lies outside every image.
    const fn rect(self, cell: (u32, u32)) -> ImageRect {
        let step = (
            self.size.0.saturating_add(self.spacing),
            self.size.1.saturating_add(self.spacing),
        );
        let start = ImageRect::cell(cell, step, (self.margin, self.margin));
        ImageRect {
            w: self.size.0,
            h: self.size.1,
            ..start
        }
    }
}

impl From<(u32, u32)> for CellGrid {
    fn from(size: (u32, u32)) -> Self {
        Self::new(size)
    }
}

/// A colour as hue, saturation and value ([`to_hsv`], [`from_hsv`]), in
/// whole numbers: every red, green and blue goes there and back unchanged.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct Hsv {
    /// Hundredths of a degree round the wheel, 0 to 35 999: red 0, green
    /// 12 000, blue 24 000. A grey has 0.
    pub hue: u16,
    /// How far from grey: 0 to 255.
    pub saturation: u8,
    /// The brightest of red, green and blue.
    pub value: u8,
}

/// `n / d` rounded to nearest, for a `d` over 0.
const fn rounded(n: i32, d: i32) -> i32 {
    (2 * n + d).div_euclid(2 * d)
}

/// The colour `rgb` (red, green, blue) as hue, saturation and value.
///
/// ```
/// use shuyi_assets::image::edit::{Hsv, from_hsv, to_hsv};
///
/// let green = to_hsv([0, 200, 0]);
/// assert_eq!((green.hue, green.saturation, green.value), (12_000, 255, 200));
/// // Turned a third of the wheel on, it is blue.
/// let blue = Hsv { hue: green.hue + 12_000, ..green };
/// assert_eq!(from_hsv(blue), [0, 0, 200]);
/// ```
#[must_use]
pub fn to_hsv(rgb: [u8; 3]) -> Hsv {
    let [r, g, b] = rgb.map(i32::from);
    let (max, min) = (r.max(g).max(b), r.min(g).min(b));
    let spread = max - min;
    if spread == 0 {
        return Hsv {
            hue: 0,
            saturation: 0,
            value: byte(max),
        };
    }
    let (from, along) = if max == r {
        (0, g - b)
    } else if max == g {
        (2 * SIXTH, b - r)
    } else {
        (4 * SIXTH, r - g)
    };
    let hue = (from + rounded(along * SIXTH, spread)).rem_euclid(i32::from(TURN));
    Hsv {
        hue: u16::try_from(hue).unwrap_or(0),
        saturation: byte(rounded(spread * 255, max)),
        value: byte(max),
    }
}

/// The colour (red, green, blue) of `hsv`. A hue of 36 000 or more goes
/// round the wheel again.
#[must_use]
pub fn from_hsv(hsv: Hsv) -> [u8; 3] {
    let value = i32::from(hsv.value);
    let spread = rounded(i32::from(hsv.saturation) * value, 255);
    let low = value - spread;
    let hue = i32::from(hsv.hue % TURN);
    let along = hue % SIXTH;
    let rising = byte(low + rounded(spread * along, SIXTH));
    let falling = byte(low + rounded(spread * (SIXTH - along), SIXTH));
    let (high, low) = (hsv.value, byte(low));
    match hue / SIXTH {
        0 => [high, rising, low],
        1 => [falling, high, low],
        2 => [low, high, rising],
        3 => [low, falling, high],
        4 => [rising, low, high],
        _ => [high, low, falling],
    }
}

/// `n` as a byte, for an `n` within one.
fn byte(n: i32) -> u8 {
    u8::try_from(n).unwrap_or(u8::MAX)
}

/// How bright a colour looks, 0 to 255 000.
fn brightness([r, g, b]: [u8; 3]) -> u32 {
    299 * u32::from(r) + 587 * u32::from(g) + 114 * u32::from(b)
}

/// Whether `hue` is from `from` to `to`, both included, round the wheel
/// past 0 when `from` is the greater.
const fn within(hue: u16, (from, to): (u16, u16)) -> bool {
    if from <= to {
        from <= hue && hue <= to
    } else {
        hue >= from || hue <= to
    }
}

/// `top` blended over `under` by its alpha (source over), in integers.
fn blend(under: &mut [u8; 4], top: [u8; 4]) {
    let (a, b) = (u32::from(top[3]), u32::from(under[3]));
    // The alpha, times 255: `255a + b(255 − a)`. It is exact without a case
    // of its own: `top` opaque or `under` clear gives `top`, and `top` clear
    // gives `under`; both clear stay as they are.
    let alpha = 255 * a + b * (255 - a);
    if alpha == 0 {
        return;
    }
    for (c, f) in under.iter_mut().zip(top).take(3) {
        let mixed = u32::from(f) * a * 255 + u32::from(*c) * b * (255 - a);
        *c = u8::try_from((mixed + alpha / 2) / alpha).unwrap_or(u8::MAX);
    }
    under[3] = u8::try_from((alpha + 127) / 255).unwrap_or(u8::MAX);
}

/// The one pixel of a 2 × 2 `block`: the mean alpha, and the mean colour
/// weighted by it, each rounded to nearest. A clear pixel is all zeroes.
fn mean(block: [[u8; 4]; 4]) -> [u8; 4] {
    let alphas: u32 = block.iter().map(|p| u32::from(p[3])).sum();
    let alpha = (alphas + 2) / 4;
    if alpha == 0 {
        return [0; 4];
    }
    let channel = |c: usize| {
        let sum: u32 = block
            .iter()
            .map(|p| u32::from(p[c]) * u32::from(p[3]))
            .sum();
        u8::try_from((sum + alphas / 2) / alphas).unwrap_or(u8::MAX)
    };
    let alpha = u8::try_from(alpha).unwrap_or(u8::MAX);
    [channel(0), channel(1), channel(2), alpha]
}

impl Image {
    /// Where row `y`'s pixel `x` starts in [`rgba`](Self::rgba).
    fn start(&self, x: u32, y: u32) -> usize {
        (y as usize * self.width as usize + x as usize) * 4
    }

    /// Calls `each` with the bytes of every row of the part of `rect` of
    /// `src` that lands inside this picture with its top-left at `(x, y)`:
    /// this picture's, then `src`'s.
    fn rows(
        &mut self,
        src: &Self,
        rect: ImageRect,
        (x, y): (u32, u32),
        mut each: impl FnMut(&mut [u8], &[u8]),
    ) {
        let width = rect
            .w
            .min(src.width.saturating_sub(rect.x))
            .min(self.width.saturating_sub(x));
        let height = rect
            .h
            .min(src.height.saturating_sub(rect.y))
            .min(self.height.saturating_sub(y));
        // With no column, a start past the picture's side means nothing.
        if width == 0 {
            return;
        }
        let bytes = width as usize * 4;
        for row in 0..height {
            let from = src.start(rect.x, rect.y + row);
            let to = self.start(x, y + row);
            let from = src.rgba.get(from..from + bytes);
            // A picture whose bytes are short of its size has no such row.
            if let (Some(to), Some(from)) = (self.rgba.get_mut(to..to + bytes), from) {
                each(to, from);
            }
        }
    }

    /// The `rect` of this picture as its own, or `None` if it doesn't lie
    /// inside ([`ImageInfo::holds`](super::ImageInfo::holds)).
    #[must_use]
    pub fn crop(&self, rect: ImageRect) -> Option<Self> {
        if !self.info().holds(rect) {
            return None;
        }
        let mut cut = Self::filled(rect.w, rect.h, [0; 4]);
        cut.blit_part(self, rect, (0, 0));
        Some(cut)
    }

    /// Cell `(column, row)` of this sheet's `grid` (a size, or a
    /// [`CellGrid`]), or `None` if it doesn't lie inside.
    ///
    /// ```
    /// use shuyi_assets::image::Image;
    /// use shuyi_assets::image::edit::CellGrid;
    ///
    /// // 16 × 16 tiles, 1 pixel apart, 1 pixel in from the edge.
    /// let sheet = Image::filled(35, 18, [1, 2, 3, 255]);
    /// let tiles = CellGrid::new((16, 16)).with_margin(1).with_spacing(1);
    /// assert!(sheet.cell((1, 0), tiles).is_some());
    /// assert!(sheet.cell((2, 0), tiles).is_none());
    /// ```
    #[must_use]
    pub fn cell(&self, at: (u32, u32), grid: impl Into<CellGrid>) -> Option<Self> {
        self.crop(grid.into().rect(at))
    }

    /// Copies all of `src` onto this picture, its top-left at `at`: each
    /// pixel replaces the one under it, clear ones too. What would land
    /// outside is left off.
    pub fn blit(&mut self, src: &Self, at: (u32, u32)) {
        let all = ImageRect::cell((0, 0), (src.width, src.height), (0, 0));
        self.blit_part(src, all, at);
    }

    /// Like [`blit`](Self::blit), for the `rect` of `src`: what of it lies
    /// outside `src`, or would land outside this picture, is left off.
    pub fn blit_part(&mut self, src: &Self, rect: ImageRect, at: (u32, u32)) {
        self.rows(src, rect, at, |to, from| to.copy_from_slice(from));
    }

    /// Draws `src` over this picture, its top-left at `at`, each pixel
    /// blended by `src`'s alpha (source over), in integers. What would land
    /// outside is left off.
    pub fn over(&mut self, src: &Self, at: (u32, u32)) {
        let all = ImageRect::cell((0, 0), (src.width, src.height), (0, 0));
        self.rows(src, all, at, |to, from| {
            let (to, _) = to.as_chunks_mut::<4>();
            for (under, top) in to.iter_mut().zip(from.as_chunks::<4>().0) {
                blend(under, *top);
            }
        });
    }

    /// This picture mirrored left to right.
    #[must_use]
    pub fn flip_x(&self) -> Self {
        let mut flipped = self.clone();
        // A picture with no width has no bytes; a row of 0 can't be cut.
        for row in flipped.rgba.chunks_exact_mut(self.start(0, 1).max(4)) {
            row.as_chunks_mut::<4>().0.reverse();
        }
        flipped
    }

    /// This picture mirrored top to bottom.
    #[must_use]
    pub fn flip_y(&self) -> Self {
        let rows = self.rgba.chunks_exact(self.start(0, 1).max(4));
        Self {
            width: self.width,
            height: self.height,
            rgba: rows.rev().flatten().copied().collect(),
        }
    }

    /// Changes each pixel (red, green, blue, alpha) by `f`.
    pub fn map_pixels(&mut self, mut f: impl FnMut([u8; 4]) -> [u8; 4]) {
        for pixel in self.rgba.as_chunks_mut::<4>().0 {
            *pixel = f(*pixel);
        }
    }

    /// Changes each pixel that isn't clear by `f` of its colour, its alpha
    /// kept.
    fn map_seen(&mut self, mut f: impl FnMut([u8; 3]) -> [u8; 3]) {
        self.map_pixels(|[r, g, b, a]| {
            if a == 0 {
                return [r, g, b, a];
            }
            let [r, g, b] = f([r, g, b]);
            [r, g, b, a]
        });
    }

    /// Makes every pixel of the colour `rgb`, whatever its alpha, clear (all
    /// zeroes).
    pub fn key_out(&mut self, rgb: [u8; 3]) {
        self.map_pixels(|p| if p[..3] == rgb { [0; 4] } else { p });
    }

    /// Changes each colour that is the first of one of `pairs` to the second,
    /// its alpha kept. A pixel changes once, by the first pair that fits, so
    /// two colours can swap. A clear pixel is left as it is.
    pub fn map_colours(&mut self, pairs: &[([u8; 3], [u8; 3])]) {
        self.map_seen(|own| {
            let pair = pairs.iter().find(|(from, _)| *from == own);
            pair.map_or(own, |&(_, to)| to)
        });
    }

    /// Tints every pixel that isn't clear: it takes `rgb`, made as bright as
    /// the pixel was, so light and shade stay (each channel at most 255).
    /// Made for a grey picture.
    ///
    /// ```
    /// use shuyi_assets::image::Image;
    ///
    /// let mut leaf = Image::filled(1, 1, [100, 100, 100, 255]);
    /// leaf.tint_by_brightness([0, 100, 0]);
    /// assert_eq!(leaf.pixel(0, 0), Some([0, 170, 0, 255]));
    /// ```
    pub fn tint_by_brightness(&mut self, rgb: [u8; 3]) {
        let full = brightness(rgb).max(1);
        self.map_seen(|own| {
            let own = brightness(own);
            rgb.map(|c| u8::try_from(u32::from(c) * own / full).unwrap_or(u8::MAX))
        });
    }

    /// Changes by `f` each colour whose hue is from `hues.0` to `hues.1`
    /// ([`Hsv::hue`]'s hundredths of a degree, both ends included; a first
    /// end past the second goes round through red). A grey has no hue, and a
    /// clear pixel no colour: neither is changed. Alpha is kept.
    ///
    /// ```
    /// use shuyi_assets::image::Image;
    /// use shuyi_assets::image::edit::Hsv;
    ///
    /// // Spring's green crop, ripe: its greens turned to gold.
    /// let mut crop = Image::filled(1, 1, [0, 200, 0, 255]);
    /// crop.recolour_hues((9_000, 15_000), |c| Hsv { hue: 4_500, ..c });
    /// assert_eq!(crop.pixel(0, 0), Some([200, 150, 0, 255]));
    /// ```
    pub fn recolour_hues(&mut self, hues: (u16, u16), mut f: impl FnMut(Hsv) -> Hsv) {
        self.map_seen(|own| {
            let hsv = to_hsv(own);
            if hsv.saturation == 0 || !within(hsv.hue, hues) {
                return own;
            }
            from_hsv(f(hsv))
        });
    }

    /// This picture at half its size: each 2 × 2 block is one pixel, of the
    /// block's mean alpha and its mean colour weighted by alpha, so a clear
    /// pixel adds no colour. An odd side rounds up, what is past the edge
    /// counting as clear.
    #[must_use]
    pub fn halve(&self) -> Self {
        let (width, height) = (self.width.div_ceil(2), self.height.div_ceil(2));
        let mut half = Self::filled(width, height, [0; 4]);
        let at = |x, y| self.pixel(x, y).unwrap_or([0; 4]);
        let places = (0..height).flat_map(|y| (0..width).map(move |x| (2 * x, 2 * y)));
        for (pixel, (x, y)) in half.rgba.as_chunks_mut::<4>().0.iter_mut().zip(places) {
            *pixel = mean([at(x, y), at(x + 1, y), at(x, y + 1), at(x + 1, y + 1)]);
        }
        half
    }
}

#[cfg(test)]
mod tests;
