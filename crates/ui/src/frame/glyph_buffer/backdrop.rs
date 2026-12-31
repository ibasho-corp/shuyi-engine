//! A buffer's [`Backdrop`]: a second glyph picture, the *scene*,
//! seen through a window of console cells at a pixel offset and a
//! [`BackdropScale`]: a whole zoom, or half size. `app` draws it behind
//! the cells marked [`Cell::see_through`](super::Cell::see_through); every
//! other cell draws over it as usual.

#[cfg(not(feature = "std"))]
use crate::float::Float;
use alloc::rc::Rc;

use super::{GlyphBuffer, PxRect, Rect};
use crate::frame::console::ConsoleSpec;

/// The biggest zoom of a backdrop: whole steps only, 1× to 4×, so each
/// of the scene's pixels covers the same number of screen pixels.
pub const MAX_ZOOM: u8 = 4;

/// How big a backdrop's scene is drawn, against the console it is shown
/// in.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
#[non_exhaustive]
pub enum BackdropScale {
    /// Each scene pixel is this many console pixels big: 1 to
    /// [`MAX_ZOOM`] (other values are clamped when the backdrop is set).
    Times(u8),
    /// Half size: each scene pixel is half a console pixel, so a scene
    /// twice the window's size shows whole. Nearest pixel, no smoothing:
    /// the raster and the window show the top-left pixel of each 2 × 2
    /// block of the scene drawn at [`Times(1)`](Self::Times) over a window
    /// twice the size. The one-bit renderer draws it at 1:1 from the same
    /// origin instead ([`zoom`](Backdrop::zoom) 1).
    Half,
}

impl BackdropScale {
    /// The same scale with a zoom held within 1 to [`MAX_ZOOM`].
    fn clamped(self) -> Self {
        match self {
            Self::Times(zoom) => Self::Times(zoom.clamp(1, MAX_ZOOM)),
            other => other,
        }
    }

    /// Console pixels per scene pixel.
    fn per_px(self) -> f32 {
        match self {
            Self::Times(zoom) => f32::from(zoom),
            Self::Half => 0.5,
        }
    }
}

/// A scene shown through a window of a [`GlyphBuffer`]'s cells.
#[derive(Clone, PartialEq, Debug)]
pub struct Backdrop {
    scene: Rc<GlyphBuffer>,
    /// The console of the buffer it is shown in, whose cells `clip` counts.
    console: ConsoleSpec,
    clip: Rect,
    origin_px: (f32, f32),
    scale: BackdropScale,
}

impl GlyphBuffer {
    /// Shows the backdrop of `other`, whose cells were copied here
    /// `(dx, dy)` cells from their place, behind the same cells: in place
    /// of this buffer's own. Nothing changes when `other` has none.
    pub(crate) fn show_backdrop_of(&mut self, other: &GlyphBuffer, (dx, dy): (i32, i32)) {
        if let Some(b) = other.backdrop() {
            let (x, y) = (b.clip.x.saturating_add(dx), b.clip.y.saturating_add(dy));
            let clip = Rect::new(x, y, b.clip.w, b.clip.h);
            self.set_backdrop_scaled(Rc::clone(&b.scene), clip, b.origin_px, b.scale);
        }
    }
}

impl Backdrop {
    /// `scene` behind the cells of `clip` of a `console` buffer. A zoom
    /// outside 1 to [`MAX_ZOOM`] is clamped; an origin that isn't a number
    /// counts as 0.
    pub(super) fn new(
        scene: Rc<GlyphBuffer>,
        console: ConsoleSpec,
        clip: Rect,
        origin_px: (f32, f32),
        scale: BackdropScale,
    ) -> Self {
        let finite = |v: f32| if v.is_finite() { v } else { 0.0 };
        Self {
            scene,
            console,
            clip,
            origin_px: (finite(origin_px.0), finite(origin_px.1)),
            scale: scale.clamped(),
        }
    }

    /// Shows a copy of the scene [faded](GlyphBuffer::fade) to
    /// `brightness` instead. The scene itself, which others may share, is
    /// not touched.
    pub(super) fn fade(&mut self, brightness: f32) {
        let mut scene = (*self.scene).clone();
        scene.fade(brightness);
        self.scene = Rc::new(scene);
    }

    /// The picture shown: its cells, rectangles and sprites.
    pub fn scene(&self) -> &GlyphBuffer {
        &self.scene
    }

    /// The window, in console cells; inside the buffer.
    pub fn clip(&self) -> Rect {
        self.clip
    }

    /// The window in console pixels.
    pub fn clip_px(&self) -> PxRect {
        let (cw, ch) = self.console.cell_px();
        let Rect { x, y, w, h } = self.clip;
        Rect::new(x * cw, y * ch, w * cw, h * ch)
    }

    /// The scene pixel at the window's top-left. Fractions pan smoothly;
    /// it may lie outside the scene (the clear colour shows there).
    pub fn origin_px(&self) -> (f32, f32) {
        self.origin_px
    }

    /// How big the scene is drawn: a whole zoom (1 to [`MAX_ZOOM`]) or
    /// [`Half`](BackdropScale::Half).
    pub fn scale(&self) -> BackdropScale {
        self.scale
    }

    /// Console pixels per scene pixel, as a whole step: 1 to
    /// [`MAX_ZOOM`]. At [`Half`](BackdropScale::Half) it is 1, the
    /// nearest whole step; [`scale`](Self::scale) tells the two apart.
    pub fn zoom(&self) -> u8 {
        match self.scale {
            BackdropScale::Times(zoom) => zoom,
            _ => 1,
        }
    }

    /// Where the scene's top-left pixel is drawn, in window pixels right
    /// of and below the window's top-left, when a console pixel is `scale`
    /// window pixels: the origin times the scene pixel's size in window
    /// pixels (`zoom × scale`, or `scale / 2` at
    /// [`Half`](BackdropScale::Half)), rounded to whole window pixels (half
    /// a pixel away from zero) so that glyphs stay sharp. The raster and
    /// the window place the scene with this; the one-bit renderer, which
    /// draws a half-size scene at 1:1, with its whole zoom's placing.
    pub fn scene_offset(&self, scale: u32) -> (i64, i64) {
        self.offset_at(self.scale.per_px(), scale)
    }

    /// [`scene_offset`](Self::scene_offset) as if the scene were drawn at
    /// its whole [`zoom`](Self::zoom): where a renderer that draws no
    /// [`Half`](BackdropScale::Half) places it (the one-bit renderer).
    pub(crate) fn whole_offset(&self, scale: u32) -> (i64, i64) {
        self.offset_at(f32::from(self.zoom()), scale)
    }

    /// The origin times `per_px × scale`, rounded to whole window pixels.
    fn offset_at(&self, per_px: f32, scale: u32) -> (i64, i64) {
        #[allow(clippy::cast_precision_loss)] // the scale is small
        let per_px = per_px * scale as f32;
        // Saturating: an origin far outside any scene shows nothing.
        #[allow(clippy::cast_possible_truncation)]
        let whole = |v: f32| (-v * per_px).round() as i64;
        (whole(self.origin_px.0), whole(self.origin_px.1))
    }
}
