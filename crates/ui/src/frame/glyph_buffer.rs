//! The [`GlyphBuffer`] virtual console every screen draws into.
//!
//! Positions are `i32` so callers can draw partly (or wholly) off-buffer:
//! every primitive clips to the buffer and never panics.
//!
//! Besides cells, a buffer holds [`Item`]s, placed in console pixels:
//! [`Overlay`]s, coloured rectangles for what whole cells can't draw (HP
//! bars, the path line), [`Sprite`]s, pictures from image
//! files, pictures a skin painted
//! ([`PaintedSprite`], ADR-0078) and the debug
//! view's [`GizmoItem`]s (ADR-0085), over everything. Within a layer,
//! items are drawn by their [`SortKey`] (ADR-0196), and those with equal
//! keys in the order they were added; the buffer keeps them in that order
//! ([`GlyphBuffer::items`]). They belong to the cells they were drawn with: replacing cells
//! ([`GlyphBuffer::fill_rect`], [`GlyphBuffer::blit`]) removes the parts of
//! items over them, and copying cells from another buffer
//! ([`GlyphBuffer::blit`], [`GlyphBuffer::copy_from`]) brings the parts of
//! its items over those cells.
//!
//! Text placed in pixels, in a proportional font, is a *text run*
//! ([`GlyphBuffer::add_text`], ADR-0178 §6): ordinary sprites, each tagged
//! with its run ([`Sprite::text`]), and a [`TextRun`] record the snapshot
//! prints as one line ([`GlyphBuffer::texts`]).
//!
//! A buffer may also hold one [`Backdrop`]: a second buffer, the
//! *scene*, shown through a window of cells at a pixel offset and a whole
//! zoom, behind the cells marked [`Cell::see_through`].
//!
//! Over everything, a buffer may hold one [`Veil`]: a colour over the
//! whole frame, which no cell cuts and every painter draws last; and a
//! [`TransitionNote`] saying which screen transition look it shows
//! (ADR-0230); and the whole frame may be moved by a shake
//! ([`GlyphBuffer::set_shake`]). All are look only.
//!
//! Text is drawn left to right, one character to a cell, but a wide one
//! (a Japanese or Chinese character, as the buffer's [`CellWidths`] say)
//! takes two: the first holds the character, the second a continuation
//! ([`Cell::is_continuation`]) in the same colours, and a renderer draws
//! one glyph over both. Replacing either half of a wide character makes
//! the other a space, so a continuation always follows its first half.

mod backdrop;
mod caps;
mod copy;
mod lost;
mod readers;
#[cfg(test)]
pub(crate) mod rebuilds;
mod runs;
mod sort;
mod veil;

use crate::prelude::*;
use alloc::collections::BTreeMap;
use alloc::rc::Rc;
use core::ops::Range;

pub use backdrop::{Backdrop, BackdropScale, MAX_ZOOM};
pub use lost::LostText;
use runs::Runs;
pub use runs::{TextRun, TextRunId};
pub use sort::SortKey;
pub use veil::{TransitionNote, Veil};

use shuyi_assets::font::CellWidths;
use shuyi_assets::image::sizes;
use shuyi_assets::image::{ImageId, ImageInfo, ImageRect};
use shuyi_assets::lighting::Light;
use shuyi_assets::text::NO_BREAK_SPACE;

use crate::frame::color::Rgb;
use crate::frame::console::ConsoleSpec;
use crate::frame::gizmo::{GizmoItem, GizmoShape};
use crate::frame::hit::{self, Hit, WidgetKey};
use crate::frame::key_cap::KeyCaps;
use crate::frame::painted::{PaintedSprite, PaintedTable};
use crate::frame::slice::SliceBand;
use crate::text::{StyledText, TextRole};

/// One console cell: a glyph with foreground and background colours.
#[derive(Copy, Clone, PartialEq, Eq, Debug, Hash)]
pub struct Cell {
    /// The character drawn in the cell.
    pub glyph: char,
    /// Glyph colour.
    pub fg: Rgb,
    /// Background colour.
    pub bg: Rgb,
    /// No background is drawn: the buffer's [`Backdrop`] shows behind the
    /// glyph (the console's clear colour where there is none). `bg` is
    /// kept but not shown.
    pub see_through: bool,
}

impl Cell {
    /// Builds a cell with a solid background.
    pub const fn new(glyph: char, fg: Rgb, bg: Rgb) -> Self {
        Self {
            glyph,
            fg,
            bg,
            see_through: false,
        }
    }

    /// A cell with no background: `glyph` in `fg` over the
    /// buffer's [`Backdrop`]. A space is a plain hole.
    /// [`GlyphBuffer::print_fg`] over it keeps it see-through; anything
    /// that sets a whole cell makes it solid again.
    pub const fn see_through(glyph: char, fg: Rgb) -> Self {
        Self {
            glyph,
            fg,
            bg: Rgb::new(0, 0, 0),
            see_through: true,
        }
    }

    /// Whether this is the second cell of a wide character, drawn by the
    /// first: never a glyph of its own.
    pub const fn is_continuation(&self) -> bool {
        self.glyph == CONTINUATION
    }
}

/// What the second cell of a wide character holds (a noncharacter, never
/// in text). Ask [`Cell::is_continuation`], never compare with this.
const CONTINUATION: char = '\u{ffff}';

/// How a cell's glyph is drawn besides its colours: moved
/// off the cell grid by `dx`, `dy` console pixels, and in bold. A key
/// cap's name is drawn so ([`GlyphBuffer::print_styled`]); every other
/// glyph is [`PLAIN`](Self::PLAIN). A buffer keeps it beside the cell
/// ([`GlyphBuffer::glyph_style`]), and anything that replaces the cell
/// makes it plain again.
#[derive(Copy, Clone, PartialEq, Eq, Debug, Hash, Default)]
#[non_exhaustive]
pub struct GlyphStyle {
    /// Console pixels to the right (negative: to the left).
    pub dx: i8,
    /// Console pixels down (negative: up).
    pub dy: i8,
    /// In bold: from the atlas's bold face, else drawn twice, a pixel of
    /// the font apart
    /// ([`FontAtlasDef::bold_strikes`](shuyi_assets::font::FontAtlasDef::bold_strikes)).
    pub bold: bool,
}

impl GlyphStyle {
    /// On the grid, not bold.
    pub const PLAIN: Self = Self::new(0, 0, false);

    /// Moved by `dx`, `dy` pixels, in bold or not.
    pub const fn new(dx: i8, dy: i8, bold: bool) -> Self {
        Self { dx, dy, bold }
    }
}

/// A rectangle of cells. A non-positive `w` or `h` means empty.
#[derive(Copy, Clone, PartialEq, Eq, Debug, Hash)]
pub struct Rect {
    /// Left column.
    pub x: i32,
    /// Top row.
    pub y: i32,
    /// Width in cells.
    pub w: i32,
    /// Height in cells.
    pub h: i32,
}

impl Rect {
    /// Builds a rectangle.
    pub const fn new(x: i32, y: i32, w: i32, h: i32) -> Self {
        Self { x, y, w, h }
    }

    /// A rectangle `w` wide and `h` tall in the middle of `outer`: the
    /// cells left over split evenly, an odd one going right and below. One
    /// larger than `outer` hangs out of it on each side in the same way (an
    /// odd cell right and below), so a caller that wants it inside clamps
    /// the size or the result.
    ///
    /// ```
    /// use shuyi_ui::frame::Rect;
    /// let screen = Rect::new(0, 0, 40, 20);
    /// assert_eq!(Rect::centered_in(screen, 10, 5), Rect::new(15, 7, 10, 5));
    /// ```
    #[must_use]
    pub const fn centered_in(outer: Rect, w: i32, h: i32) -> Rect {
        Rect::new(
            outer.x.saturating_add(outer.w.saturating_sub(w) / 2),
            outer.y.saturating_add(outer.h.saturating_sub(h) / 2),
            w,
            h,
        )
    }

    /// Whether the rectangle has no cells.
    pub const fn is_empty(&self) -> bool {
        self.w <= 0 || self.h <= 0
    }

    /// Whether cell `(x, y)` lies inside.
    pub fn contains(&self, x: i32, y: i32) -> bool {
        let (x, y) = (i64::from(x), i64::from(y));
        let (left, top) = (i64::from(self.x), i64::from(self.y));
        x >= left && y >= top && x < left + i64::from(self.w) && y < top + i64::from(self.h)
    }

    /// The overlap of two rectangles, or `None` if they don't overlap.
    pub fn intersect(&self, other: &Rect) -> Option<Rect> {
        let x0 = self.x.max(other.x);
        let y0 = self.y.max(other.y);
        let x1 =
            (i64::from(self.x) + i64::from(self.w)).min(i64::from(other.x) + i64::from(other.w));
        let y1 =
            (i64::from(self.y) + i64::from(self.h)).min(i64::from(other.y) + i64::from(other.h));
        // The overlap is no wider than either input, so it fits in i32.
        let w = i32::try_from(x1 - i64::from(x0)).ok()?;
        let h = i32::try_from(y1 - i64::from(y0)).ok()?;
        let r = Rect::new(x0, y0, w, h);
        (!r.is_empty()).then_some(r)
    }
}

/// A rectangle in console pixels (the logical space before scaling: a cell
/// is its buffer's [`ConsoleSpec::cell_px`]). Same shape as a cell
/// [`Rect`].
pub type PxRect = Rect;

/// A rectangle of a picture as a sprite's `src` ([`Sprite::new`]): the
/// rectangle an [`AnimationClip`](shuyi_assets::anim::AnimationClip)'s
/// frame, a tileset's tile or a nine-slice shows. A side past `i32`
/// becomes `i32::MAX`, a rectangle that lies outside every picture.
///
/// ```
/// use shuyi_assets::anim::{AnimationClip, ClipFrame, frame_at};
/// use shuyi_assets::image::{ImageInfo, ImageRect, ImageTable};
/// use shuyi_ui::frame::{Layer, Rect, Sprite};
///
/// let table = ImageTable::new([("water.png", ImageInfo::new(32, 16))].into());
/// let water = table.id("water.png").unwrap();
/// let clip = AnimationClip::new(vec![
///     ClipFrame { show: ImageRect { x: 0, y: 0, w: 16, h: 16 }, ms: 250 },
///     ClipFrame { show: ImageRect { x: 16, y: 0, w: 16, h: 16 }, ms: 250 },
/// ]);
/// // 300 ms after the clip started, on the screen's clock (`ctx.clock_ms()`
/// // then, less the clock when it started): the second frame.
/// let shown = frame_at(&clip, 300).unwrap();
/// let sprite = Sprite::new(water, Rect::from(*shown), Rect::new(64, 32, 16, 16), Layer::Under);
/// assert_eq!(sprite.src, Rect::new(16, 0, 16, 16));
/// ```
impl From<ImageRect> for Rect {
    fn from(rect: ImageRect) -> Self {
        let side = |px: u32| i32::try_from(px).unwrap_or(i32::MAX);
        Rect::new(side(rect.x), side(rect.y), side(rect.w), side(rect.h))
    }
}

/// When an [`Item`] is drawn relative to the cells' glyphs.
///
/// Kind 6 of ADR-0039: more layers may come, so a `match` on it has a `_` arm.
#[derive(Copy, Clone, PartialEq, Eq, Debug, Hash)]
#[non_exhaustive]
pub enum Layer {
    /// After cell backgrounds, before glyphs (e.g. the path line).
    Under,
    /// After glyphs (e.g. HP bars).
    Over,
}

impl Layer {
    /// Lowercase name, as in snapshots.
    pub const fn name(self) -> &'static str {
        match self {
            Layer::Under => "under",
            Layer::Over => "over",
        }
    }
}

/// A solid rectangle drawn on top of the cell grid.
///
/// Kind 3 of ADR-0039: build it with [`Overlay::new`].
#[derive(Copy, Clone, PartialEq, Eq, Debug, Hash)]
#[non_exhaustive]
pub struct Overlay {
    /// Where, in console pixels.
    pub rect: PxRect,
    /// Fill colour.
    pub color: Rgb,
    /// Under or over the glyphs.
    pub layer: Layer,
    /// Where it is drawn among the items of its layer.
    pub sort: SortKey,
    /// 255 = solid; lower lets what is under it show through.
    pub opacity: u8,
    /// How it meets what is under it.
    pub blend: Blend,
}

impl Overlay {
    /// Builds a solid overlay, laid over what is under it, with the
    /// [default](SortKey::DEFAULT) sort key.
    pub const fn new(rect: PxRect, color: Rgb, layer: Layer) -> Self {
        Self {
            rect,
            color,
            layer,
            sort: SortKey::DEFAULT,
            opacity: u8::MAX,
            blend: Blend::Alpha,
        }
    }

    /// This overlay drawn at `sort` among the items of its layer.
    #[must_use]
    pub const fn with_sort(self, sort: SortKey) -> Self {
        Self { sort, ..self }
    }

    /// This overlay at `opacity` (255 = solid).
    #[must_use]
    pub const fn with_opacity(self, opacity: u8) -> Self {
        Self { opacity, ..self }
    }

    /// This overlay meeting what is under it as `blend`: a glow added, a
    /// shadow multiplied.
    #[must_use]
    pub const fn blended(self, blend: Blend) -> Self {
        Self { blend, ..self }
    }
}

/// How a [`Sprite`]'s pixels are coloured. Whichever it is, a
/// pixel is as see-through as the image has it.
///
/// Kind 6 of ADR-0039: more paints may come, so a `match` on it has a `_` arm.
#[derive(Copy, Clone, PartialEq, Eq, Debug, Hash, Default)]
#[non_exhaustive]
pub enum Paint {
    /// The image's own colours.
    #[default]
    Image,
    /// Every pixel in this one colour: the picture's silhouette (a unit's
    /// outline, a hit flash).
    Solid(Rgb),
    /// Each pixel [dimmed](Rgb::dimmed): grey and darker (a unit that has
    /// acted).
    Dimmed,
    /// Each pixel as it is in this light: the ground of a map
    /// at dusk. `shuyi-app` draws it from a copy of the image made for
    /// each light, so a colour that changes every frame uses
    /// [`Tinted`](Self::Tinted).
    Shaded(Light),
    /// Each pixel multiplied by this colour, channel by channel
    /// ([`blend::mul`](crate::frame::blend::mul)): white leaves the image
    /// as it is, and one white or grey picture is drawn in any colour (a
    /// bullet, a pickup, an icon by its state). Godot's `modulate`, Bevy's
    /// `Sprite::color`. A backend draws it as the colour it multiplies a
    /// texture by, so it costs nothing to change every frame (a colour
    /// pulse).
    Tinted(Rgb),
}

impl Paint {
    /// The colour a pixel of the image's colour `rgb` is drawn in.
    #[must_use]
    pub fn apply(self, rgb: Rgb) -> Rgb {
        match self {
            Paint::Image => rgb,
            Paint::Solid(color) => color,
            Paint::Dimmed => rgb.dimmed(),
            Paint::Shaded(light) => light.apply([rgb.r, rgb.g, rgb.b]).into(),
            Paint::Tinted(tint) => crate::frame::blend::mul_rgb(rgb, tint),
        }
    }
}

/// How an item's pixels meet what is already drawn under them, by
/// [`blend`](crate::frame::blend)'s rules.
pub use crate::frame::blend::Blend;

/// One of a buffer's masks ([`Masking`]): a number below
/// [`COUNT`](Self::COUNT).
#[derive(Copy, Clone, PartialEq, Eq, Debug, Hash)]
pub struct MaskId(u8);

impl MaskId {
    /// How many masks a buffer has.
    pub const COUNT: u8 = 4;

    /// Mask `n`, or `None` from [`COUNT`](Self::COUNT) up.
    pub const fn new(n: u8) -> Option<Self> {
        if n < Self::COUNT { Some(Self(n)) } else { None }
    }

    /// Its number, below [`COUNT`](Self::COUNT).
    pub const fn index(self) -> u8 {
        self.0
    }
}

/// Where a [`Sprite`] is drawn, by a buffer's masks: a shimmer kept
/// inside water made of many overlapping pictures, foam along its shore.
///
/// A buffer has [`MaskId::COUNT`] masks, empty when it starts drawing,
/// shared by its two layers, and its own: a backdrop's scene has its own.
/// They are set in the picture's own pixels, at the scale it is drawn, in
/// the order items are drawn: a sprite reads a mask as the sprites before
/// it left it.
///
/// Kind 6 of ADR-0039: more ways may come, so a `match` on it has a `_`
/// arm.
#[derive(Copy, Clone, PartialEq, Eq, Debug, Hash, Default)]
#[non_exhaustive]
pub enum Masking {
    /// Drawn wherever it falls.
    #[default]
    Free,
    /// Drawn as any sprite is, and every pixel it covers with a texel of
    /// alpha above 0 is set in the mask, whatever its opacity (at opacity
    /// 0 it makes a mask that isn't seen).
    Marks(MaskId),
    /// Drawn only on the pixels the mask has.
    Inside(MaskId),
    /// Drawn only on the mask's edge: the pixels it has with one this many
    /// console pixels away, left, right, up or down, that it lacks. A
    /// pixel past the picture's side counts as the nearest one on it, so
    /// the side is never an edge; a width of 0 draws nothing.
    Edge(MaskId, u8),
}

/// A picture on top of the cell grid: part of an image file,
/// scaled into a rectangle of console pixels. `app` draws it from a texture
/// with nearest-pixel sampling, so whole-number scales stay sharp.
///
/// Kind 3 of ADR-0039: build it with [`Sprite::new`] and assign the rest.
#[derive(Copy, Clone, PartialEq, Eq, Debug, Hash)]
#[non_exhaustive]
pub struct Sprite {
    /// Which image (`ImageTable::id`).
    pub image: ImageId,
    /// The part of the image shown, in image pixels. It must lie inside
    /// the image.
    pub src: PxRect,
    /// Where `src` is stretched to, in console pixels.
    pub dest: PxRect,
    /// The part of `dest` that is drawn. Clipping and cutting only ever
    /// shrink this; `src` and `dest` stay as given, so the picture never
    /// shifts or rescales.
    pub clip: PxRect,
    /// Under or over the glyphs.
    pub layer: Layer,
    /// Mirrored left to right within `dest`.
    pub flip_x: bool,
    /// 255 = solid; lower lets what is under it show through.
    pub opacity: u8,
    /// How bright its pixels are drawn: 255 = as the image and the paint
    /// have them, lower = that much darker, 0 = black where it shows.
    /// Unlike a lower opacity, a picture over another (a tile's edge over
    /// its ground) darkens as much as one alone ([`GlyphBuffer::fade`]).
    pub brightness: u8,
    /// How its pixels are coloured.
    pub paint: Paint,
    /// How its pixels meet what is under them.
    pub blend: Blend,
    /// Where it is drawn, by the buffer's masks.
    pub masking: Masking,
    /// The console pixels it stands on, for a picture that reaches above
    /// them (a unit's head over the tile above its own): where cells
    /// replace its base up to one of the base's edges, what it shows past
    /// that edge goes too, so a menu over a unit doesn't leave its head
    /// showing above the menu.
    pub base: Option<PxRect>,
    /// The part of a nine-slice drawn half a step bigger than its zoom
    /// this sprite is ([`NineSlice::half_step`](crate::frame::slice::NineSlice::half_step)),
    /// which a backend lays out in screen pixels
    /// ([`on_screen`](Self::on_screen)); `None` for every other sprite.
    pub band: Option<SliceBand>,
    /// Where it is drawn among the items of its layer: lower on screen in
    /// front when its `y` is its [`foot`](Self::foot)
    /// ([`sorted_by_foot`](Self::sorted_by_foot)).
    pub sort: SortKey,
    /// The text run it draws part of ([`GlyphBuffer::add_text`]), or
    /// `None`. Clipping and cutting keep it.
    pub text: Option<TextRunId>,
}

impl Sprite {
    /// A solid, unflipped sprite showing all of `dest`, with the
    /// [default](SortKey::DEFAULT) sort key.
    pub const fn new(image: ImageId, src: PxRect, dest: PxRect, layer: Layer) -> Self {
        Self {
            image,
            src,
            dest,
            clip: dest,
            layer,
            flip_x: false,
            opacity: u8::MAX,
            brightness: u8::MAX,
            paint: Paint::Image,
            blend: Blend::Alpha,
            masking: Masking::Free,
            base: None,
            band: None,
            sort: SortKey::DEFAULT,
            text: None,
        }
    }

    /// The console pixel row it stands on: the bottom row of its
    /// [`base`](Self::base) when it has one, else of its `dest`.
    ///
    /// ```
    /// # use shuyi_assets::image::{ImageInfo, ImageTable};
    /// use shuyi_ui::frame::{Layer, Rect, Sprite};
    /// # let table = ImageTable::new([("unit.png", ImageInfo::new(16, 32))].into());
    /// # let image = table.id("unit.png").unwrap();
    /// // A unit 32 pixels tall whose head reaches the tile above its own.
    /// let mut unit = Sprite::new(image, Rect::new(0, 0, 16, 32), Rect::new(48, 16, 16, 32), Layer::Under);
    /// assert_eq!(unit.foot(), 47);
    /// unit.base = Some(Rect::new(48, 32, 16, 12));
    /// assert_eq!(unit.foot(), 43);
    /// ```
    #[must_use]
    pub const fn foot(&self) -> i32 {
        let stands_on = match self.base {
            Some(base) => base,
            None => self.dest,
        };
        stands_on.y.saturating_add(stands_on.h).saturating_sub(1)
    }

    /// This sprite with its sort key's `y` set to its [`foot`](Self::foot),
    /// its `z` and `order` kept: of two in one band, the one lower on
    /// screen is drawn in front.
    #[must_use]
    pub const fn sorted_by_foot(self) -> Self {
        let sort = self.sort.with_y(self.foot());
        Self { sort, ..self }
    }

    /// This sprite drawn at `sort` among the items of its layer.
    #[must_use]
    pub const fn with_sort(self, sort: SortKey) -> Self {
        Self { sort, ..self }
    }

    /// What goes of this sprite, beyond `hole` itself, when the pixels
    /// `hole` are replaced: the part of its [`base`](Self::base) that
    /// `hole` covers, stretched outwards, past each edge of the base it
    /// reaches, to this sprite's own edge (up over the head, when it
    /// covers the base's top). `None` if it has no base or `hole` misses
    /// it. The rectangle may be empty: the sprite then shows nothing there.
    fn overhang(&self, hole: PxRect) -> Option<PxRect> {
        let base = self.base?;
        let cover = hole.intersect(&base)?;
        let seen = self.clip;
        // The low and the high edge of the stretched cover along one axis.
        let stretch = |cover: (i32, i32), base: (i32, i32), seen: (i32, i32)| {
            let low = if cover.0 == base.0 { seen.0 } else { cover.0 };
            let high = if cover.0 + cover.1 == base.0 + base.1 {
                seen.0 + seen.1
            } else {
                cover.0 + cover.1
            };
            (low, high)
        };
        let (left, right) = stretch((cover.x, cover.w), (base.x, base.w), (seen.x, seen.w));
        let (top, bottom) = stretch((cover.y, cover.h), (base.y, base.h), (seen.y, seen.h));
        Some(Rect::new(left, top, right - left, bottom - top))
    }

    /// This sprite coloured as `paint`.
    #[must_use]
    pub const fn painted(self, paint: Paint) -> Self {
        Self { paint, ..self }
    }

    /// This sprite meeting what is under it as `blend`.
    #[must_use]
    pub const fn blended(self, blend: Blend) -> Self {
        Self { blend, ..self }
    }

    /// This sprite drawn where `masking` says.
    #[must_use]
    pub const fn masked(self, masking: Masking) -> Self {
        Self { masking, ..self }
    }

    /// This sprite drawn from a smaller size of its picture
    /// ([`sizes`]), `picture` being the picture's own size and `made` its
    /// smaller ones: the one [picked](sizes::pick) for the longer side of
    /// `dest`, and the sprite with all of it as `src`. `None` for a sprite
    /// that shows a part of its picture or is a part of a nine-slice
    /// ([`band`](Self::band)), and where the picture itself is drawn. A backend then draws it nearest-neighbour, as any sprite.
    pub fn at_size(&self, picture: ImageInfo, made: &[u32]) -> Option<(u32, Self)> {
        let whole = |info: ImageInfo| {
            let side = |v| i32::try_from(v).unwrap_or(i32::MAX);
            Rect::new(0, 0, side(info.width), side(info.height))
        };
        // A band tiles by its picture's own pixels, even one that is all
        // of it.
        if self.band.is_some() || self.src != whole(picture) {
            return None;
        }
        let dest = u32::try_from(self.dest.w.max(self.dest.h)).ok()?;
        let side = sizes::pick(made, picture.width.max(picture.height), dest)?;
        let src = whole(sizes::made_info(picture, side));
        Some((side, Self { src, ..*self }))
    }

    /// The part of `src` that maps to `clip`, as `[x, y, w, h]` in image
    /// pixels (fractions of a pixel when `clip` cuts through a scaled
    /// one). With `flip_x`, the left of `clip` shows the right of `src`.
    pub fn clipped_src(&self) -> [f32; 4] {
        clipped_src(self.src, self.dest, self.clip, self.flip_x)
    }
}

/// The part of `src` that maps to `clip` when `src` is stretched to
/// `dest` (mirrored if `flip_x`), as `[x, y, w, h]` in the picture's
/// pixels: [`Sprite::clipped_src`], and a painted picture's.
#[allow(clippy::cast_precision_loss)] // pixel coordinates are small
pub(crate) fn clipped_src(src: PxRect, dest: PxRect, clip: PxRect, flip_x: bool) -> [f32; 4] {
    let wide = |v: i32| i64::from(v);
    // From `dest`'s edge to `clip`'s, on the side `src` starts from.
    let inset_x = if flip_x {
        wide(dest.x) + wide(dest.w) - wide(clip.x) - wide(clip.w)
    } else {
        wide(clip.x) - wide(dest.x)
    };
    let inset_y = wide(clip.y) - wide(dest.y);
    let scale_x = src.w as f32 / dest.w as f32;
    let scale_y = src.h as f32 / dest.h as f32;
    [
        src.x as f32 + inset_x as f32 * scale_x,
        src.y as f32 + inset_y as f32 * scale_y,
        clip.w as f32 * scale_x,
        clip.h as f32 * scale_y,
    ]
}

/// Something drawn on top of the cell grid, in console pixels. More kinds
/// may come: a `match` on it has a `_` arm.
#[derive(Copy, Clone, PartialEq, Eq, Debug, Hash)]
#[non_exhaustive]
pub enum Item {
    /// A solid rectangle.
    Rect(Overlay),
    /// A picture from an image file.
    Sprite(Sprite),
    /// A picture a skin painted at run time (ADR-0078), from the frame's
    /// [`PaintedTable`].
    Painted(PaintedSprite),
    /// A shape of the debug view (ADR-0085), always over the glyphs.
    Gizmo(GizmoItem),
}

impl Item {
    /// Under or over the glyphs.
    pub const fn layer(&self) -> Layer {
        match self {
            Item::Rect(o) => o.layer,
            Item::Sprite(s) => s.layer,
            Item::Painted(p) => p.layer,
            Item::Gizmo(_) => Layer::Over,
        }
    }

    /// Where it is drawn among the items of its layer: a rectangle's, a
    /// sprite's or a painted picture's [`SortKey`], or `None` for a gizmo,
    /// drawn over every item of its layer.
    pub const fn sort(&self) -> Option<SortKey> {
        match self {
            Item::Rect(o) => Some(o.sort),
            Item::Sprite(s) => Some(s.sort),
            Item::Painted(p) => Some(p.sort),
            Item::Gizmo(_) => None,
        }
    }

    /// The console pixels the item is drawn in: a rectangle's `rect`, a
    /// sprite's, a painted picture's or a gizmo's `clip`.
    pub const fn visible(&self) -> PxRect {
        match self {
            Item::Rect(o) => o.rect,
            Item::Sprite(s) => s.clip,
            Item::Painted(p) => p.clip,
            Item::Gizmo(g) => g.clip,
        }
    }

    /// What goes of the item, beyond `hole` itself, when the pixels
    /// `hole` are replaced: a sprite's [`overhang`](Sprite::overhang).
    fn overhang(&self, hole: PxRect) -> Option<PxRect> {
        match self {
            Item::Rect(_) | Item::Painted(_) | Item::Gizmo(_) => None,
            Item::Sprite(s) => s.overhang(hole),
        }
    }

    /// The item drawn only in `visible`.
    const fn with_visible(self, visible: PxRect) -> Self {
        match self {
            Item::Rect(o) => Item::Rect(Overlay { rect: visible, ..o }),
            Item::Sprite(s) => Item::Sprite(Sprite { clip: visible, ..s }),
            Item::Painted(p) => Item::Painted(PaintedSprite { clip: visible, ..p }),
            Item::Gizmo(g) => Item::Gizmo(GizmoItem { clip: visible, ..g }),
        }
    }
}

/// `r` moved by `(dx, dy)`, or `None` if it no longer fits in `i32`.
fn offset(r: PxRect, dx: i64, dy: i64) -> Option<PxRect> {
    let x = i32::try_from(i64::from(r.x) + dx).ok()?;
    let y = i32::try_from(i64::from(r.y) + dy).ok()?;
    Some(Rect::new(x, y, r.w, r.h))
}

/// The part of `r`, moved by `(dx, dy)`, that lies inside `bounds` (which
/// starts at the origin), or `None` if nothing does.
fn offset_clipped(r: PxRect, dx: i64, dy: i64, bounds: PxRect) -> Option<PxRect> {
    // Clip in i64 first: the offset can push `x` past `i32`.
    let (left, top) = (i64::from(r.x) + dx, i64::from(r.y) + dy);
    let (x0, y0) = (left.max(0), top.max(0));
    let x1 = (left + i64::from(r.w)).min(i64::from(bounds.w));
    let y1 = (top + i64::from(r.h)).min(i64::from(bounds.h));
    if x1 <= x0 || y1 <= y0 {
        return None;
    }
    let fit = |v: i64| i32::try_from(v).unwrap_or(0);
    Some(Rect::new(fit(x0), fit(y0), fit(x1 - x0), fit(y1 - y0)))
}

/// The pixel rectangle covered by cells `x..x + w`, `y..y + h` of a
/// `spec` console, or `None` if it doesn't fit in `i32` (only far off any
/// buffer).
pub(crate) fn cells_to_px(spec: ConsoleSpec, x: i64, y: i64, w: i64, h: i64) -> Option<PxRect> {
    let (cw, ch) = (i64::from(spec.cell_w), i64::from(spec.cell_h));
    let fit = |v: i64| i32::try_from(v).ok();
    Some(Rect::new(
        fit(x * cw)?,
        fit(y * ch)?,
        fit(w * cw)?,
        fit(h * ch)?,
    ))
}

/// The parts of `r` outside `hole`: up to four rectangles, the first `n`
/// of the array, in a list of their own for none.
pub(crate) fn subtract(r: Rect, hole: Rect) -> ([Rect; 4], u8) {
    let mut parts = [r; 4];
    let Some(i) = r.intersect(&hole) else {
        parts[0] = r;
        return (parts, 1);
    };
    // Every edge below lies within `r`, so none of this overflows.
    let (r_right, r_bottom) = (r.x + r.w, r.y + r.h);
    let (i_right, i_bottom) = (i.x + i.w, i.y + i.h);
    let mut n = 0;
    for part in [
        Rect::new(r.x, r.y, r.w, i.y - r.y),
        Rect::new(r.x, i_bottom, r.w, r_bottom - i_bottom),
        Rect::new(r.x, i.y, i.x - r.x, i.h),
        Rect::new(i_right, i.y, r_right - i_right, i.h),
    ] {
        if !part.is_empty() {
            parts[usize::from(n)] = part;
            n += 1;
        }
    }
    (parts, n)
}

/// What is left of `item` when the pixels `hole` are replaced: the
/// `visible` of each piece, the first `n` of the array, in draw order.
/// `hole` itself goes, and a sprite's [overhang](Item::overhang) too.
fn cut_parts(item: &Item, hole: PxRect) -> ([PxRect; 16], u8) {
    let overhang = item.overhang(hole);
    let mut found = ([hole; 16], 0u8);
    let (parts, n) = subtract(item.visible(), hole);
    for &part in &parts[..usize::from(n)] {
        let (pieces, m) = match overhang {
            Some(overhang) => subtract(part, overhang),
            None => ([part; 4], 1),
        };
        for &piece in &pieces[..usize::from(m)] {
            found.0[usize::from(found.1)] = piece;
            found.1 += 1;
        }
    }
    found
}

/// Border style for [`GlyphBuffer::draw_box`]: single for panels,
/// double for focus or a modal.
#[derive(Copy, Clone, PartialEq, Eq, Debug, Hash)]
#[non_exhaustive]
pub enum BoxStyle {
    /// `┌─┐│└┘`
    Single,
    /// `╔═╗║╚╝`
    Double,
}

impl BoxStyle {
    /// Glyphs: top-left, top-right, bottom-left, bottom-right, horizontal, vertical.
    const fn glyphs(self) -> [char; 6] {
        match self {
            BoxStyle::Single => ['┌', '┐', '└', '┘', '─', '│'],
            BoxStyle::Double => ['╔', '╗', '╚', '╝', '═', '║'],
        }
    }
}

/// The part of `start..start + len` inside `0..limit`.
fn clip_span(start: i32, len: i32, limit: u16) -> core::ops::Range<i32> {
    let limit = i64::from(limit);
    let lo = i64::from(start).clamp(0, limit);
    let hi = (i64::from(start) + i64::from(len)).clamp(lo, limit);
    // Both lie in 0..=u16::MAX, so they fit in i32.
    let fit = |v: i64| i32::try_from(v).unwrap_or(0);
    fit(lo)..fit(hi)
}

/// A grid of [`Cell`]s, row-major.
///
/// Its [`clone_from`](Clone::clone_from) keeps its memory:
/// a frame copied into the same buffer each frame (a debug build's copy
/// of the screens' drawing, the Playdate's shown frame) allocates nothing
/// once the two have the same size and hold as much.
#[derive(PartialEq, Debug)]
pub struct GlyphBuffer {
    /// Its size in cells and the size of a cell.
    spec: ConsoleSpec,
    /// Never resized: a boxed slice, a pointer smaller than a `Vec`.
    cells: Box<[Cell]>,
    /// In drawing order; each one's [`Item::visible`] lies inside
    /// [`pixel_bounds`](Self::pixel_bounds).
    items: Vec<Item>,
    /// Whether `items` are in draw order, and what [`place`](Self::place)
    /// needs to tell when an item added isn't:
    /// [`Tails::of`](sort::Tails::of) them, always.
    tails: sort::Tails,
    /// The scene behind the see-through cells, if any.
    /// Boxed: few frames have one, and every frame is moved about.
    backdrop: Option<Box<Backdrop>>,
    /// Which characters take two cells.
    widths: CellWidths,
    /// The pictures skins paint (ADR-0078): kept when the frame is drawn
    /// again, so the frame's owner keeps them between frames.
    pictures: PaintedTable,
    /// The glyphs not drawn plain, by cell index (few: a key cap's).
    styles: Styles,
    /// How a key's name in styled text is drawn: as a cap, or `None`.
    key_caps: Option<Rc<KeyCaps>>,
    /// Where the pointer can land, in the order painted.
    hits: Hits,
    /// The cell where typed text goes, while a text box takes it
    /// ([`set_text_caret`](Self::set_text_caret)).
    text_caret: Option<(i32, i32)>,
    /// The text runs, by [`TextRunId`]: each has a sprite among `items`.
    /// Boxed, and `None` when there are none: most frames have none, and
    /// every frame is moved about.
    runs: Option<Box<Runs>>,
    /// What few frames have: a veil, a transition note, a shake, a glyph
    /// scale over 1 and the text that didn't fit while something watches.
    whole: veil::Whole,
}

/// A frame's hit areas: never part of what the frame shows, so two
/// frames that look the same are equal whatever their hits.
#[derive(Debug, Default)]
struct Hits(Vec<Hit>);

impl Clone for Hits {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }

    fn clone_from(&mut self, source: &Self) {
        self.0.clone_from(&source.0);
    }
}

impl PartialEq for Hits {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

/// The glyphs not drawn plain, by cell index. Few frames have any (a key
/// cap's), so the map is boxed from the first one on, which keeps a
/// frame's buffer small (the box is a pointer where the map is three),
/// and kept when emptied, so a frame drawn again sets them
/// without allocating. Equal by what they hold.
#[derive(Debug, Default)]
struct Styles(Option<Box<StyleMap>>);

impl Clone for Styles {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }

    /// Keeps the box, and the map when it already holds the same.
    fn clone_from(&mut self, source: &Self) {
        self.0.clone_from(&source.0);
    }
}

/// The map [`Styles`] boxes: its own type, as the box is for the size of
/// the buffer that holds it, not to put the map on the heap (which it
/// is already).
#[derive(Debug, Default)]
struct StyleMap(BTreeMap<usize, GlyphStyle>);

impl Clone for StyleMap {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }

    /// A map's nodes can't be kept while it changes, so it is copied only
    /// when it differs: a frame drawn again holds the same few styles.
    fn clone_from(&mut self, source: &Self) {
        if self.0 != source.0 {
            self.0.clone_from(&source.0);
        }
    }
}

impl Styles {
    fn get(&self, i: usize) -> Option<&GlyphStyle> {
        self.0.as_deref()?.0.get(&i)
    }

    fn insert(&mut self, i: usize, style: GlyphStyle) {
        self.0.get_or_insert_default().0.insert(i, style);
    }

    fn remove(&mut self, i: usize) {
        if let Some(map) = self.0.as_deref_mut() {
            map.0.remove(&i);
        }
    }

    fn retain(&mut self, keep: impl FnMut(&usize, &mut GlyphStyle) -> bool) {
        if let Some(map) = self.0.as_deref_mut() {
            map.0.retain(keep);
        }
    }

    fn iter(&self) -> impl Iterator<Item = (&usize, &GlyphStyle)> {
        self.0.as_deref().into_iter().flat_map(|map| &map.0)
    }
}

impl Clone for GlyphBuffer {
    fn clone(&self) -> Self {
        Self {
            spec: self.spec,
            cells: self.cells.clone(),
            items: self.items.clone(),
            tails: self.tails,
            backdrop: self.backdrop.clone(),
            widths: self.widths.clone(),
            pictures: self.pictures.clone(),
            styles: self.styles.clone(),
            key_caps: self.key_caps.clone(),
            hits: self.hits.clone(),
            text_caret: self.text_caret,
            runs: self.runs.clone(),
            whole: self.whole.clone(),
        }
    }

    /// Becomes a copy of `source` in the memory it has: the cells copied
    /// in place when the two have as many, every list refilled in its own
    /// capacity, a painted picture's pixels copied into its own. Equal to
    /// `*self = source.clone()`, without its allocations.
    fn clone_from(&mut self, source: &Self) {
        if self.cells.len() == source.cells.len() {
            self.cells.copy_from_slice(&source.cells);
        } else {
            self.cells.clone_from(&source.cells);
        }
        self.spec = source.spec;
        self.items.clone_from(&source.items);
        self.tails = source.tails;
        self.backdrop.clone_from(&source.backdrop);
        self.widths.clone_from(&source.widths);
        self.pictures.clone_from(&source.pictures);
        self.styles.clone_from(&source.styles);
        self.key_caps.clone_from(&source.key_caps);
        self.hits.clone_from(&source.hits);
        self.text_caret = source.text_caret;
        self.runs.clone_from(&source.runs);
        self.whole.clone_from(&source.whole);
    }
}

impl PartialEq for Styles {
    fn eq(&self, other: &Self) -> bool {
        self.iter().eq(other.iter())
    }
}

impl GlyphBuffer {
    /// A `width × height` buffer of 8 × 16-pixel cells
    /// ([`ConsoleSpec::text`]) with every cell set to `fill`. Nothing is
    /// wide in it ([`with_widths`](Self::with_widths)).
    pub fn new(width: u16, height: u16, fill: Cell) -> Self {
        Self::with_spec(ConsoleSpec::text(width, height), fill)
    }

    /// A buffer the size of a `spec` console, with every cell set to
    /// `fill`. Nothing is wide in it ([`with_widths`](Self::with_widths)).
    pub fn with_spec(spec: ConsoleSpec, fill: Cell) -> Self {
        Self {
            spec,
            cells: vec![fill; usize::from(spec.cols) * usize::from(spec.rows)].into_boxed_slice(),
            items: Vec::new(),
            tails: sort::Tails::default(),
            backdrop: None,
            widths: CellWidths::NARROW,
            pictures: PaintedTable::default(),
            styles: Styles::default(),
            key_caps: None,
            hits: Hits::default(),
            text_caret: None,
            runs: None,
            whole: veil::Whole::default(),
        }
    }

    /// The same buffer, whose cells hold the font's glyphs `scale` times
    /// their size (0 counts as 1): the cells of its spec are that much
    /// bigger already ([`TextSize::on`](crate::frame::TextSize::on) makes
    /// both).
    #[must_use]
    pub fn with_glyph_scale(mut self, scale: u8) -> Self {
        self.whole.change(|whole| whole.glyph_scale = scale.max(1));
        self
    }

    /// How many console pixels wide and high a pixel of the font is: 1, or
    /// the player's text size ([`TextSize`](crate::frame::TextSize)). A
    /// cell's glyph fills its cell; this scales what is measured in the
    /// font's pixels: the bold strikes' distance, a key cap's margin and
    /// edge, and a text run ([`add_text`](Self::add_text)).
    pub fn glyph_scale(&self) -> u8 {
        self.whole.get().map_or(1, |whole| whole.glyph_scale)
    }

    /// The same buffer, printing the characters `widths` has wide in two
    /// cells: those of the font atlas it is drawn with
    /// ([`CellWidths::of`]).
    #[must_use]
    pub fn with_widths(mut self, widths: CellWidths) -> Self {
        self.set_widths(widths);
        self
    }

    /// Prints the characters `widths` has wide in two cells from now on;
    /// what is already printed stays. A key cap's cells
    /// ([`key_caps`](Self::key_caps)) stay as they are.
    pub fn set_widths(&mut self, widths: CellWidths) {
        self.widths = KeyCaps::frame_widths(widths, self.key_caps.as_deref());
    }

    /// Which characters it prints in two cells, and the cells a key cap
    /// takes beyond its name: what text drawn into it is measured with
    /// ([`text_width`](shuyi_assets::lang::text_width),
    /// [`StyledText::width`]).
    pub fn widths(&self) -> &CellWidths {
        &self.widths
    }

    /// The same buffer, drawing a key's name in styled text as `caps` say
    /// ([`set_key_caps`](Self::set_key_caps)).
    #[must_use]
    pub fn with_key_caps(mut self, caps: Option<KeyCaps>) -> Self {
        self.set_key_caps(caps);
        self
    }

    /// From now on, draws a key's name in styled text
    /// ([`print_styled`](Self::print_styled)) as a key cap, as `caps` say,
    /// or as text with `None`; its [`widths`](Self::widths) count a cap's
    /// cells. What is already printed stays.
    pub fn set_key_caps(&mut self, caps: Option<KeyCaps>) {
        self.widths = KeyCaps::frame_widths(self.widths.clone(), caps.as_ref());
        self.key_caps = caps.map(Rc::new);
    }

    /// How it draws a key's name in styled text: as a cap, or `None`.
    pub fn key_caps(&self) -> Option<&KeyCaps> {
        self.key_caps.as_deref()
    }

    /// How the glyph of cell `(x, y)` is drawn besides its colours:
    /// [`GlyphStyle::PLAIN`] but where a key cap's name, or
    /// [`set_glyph_style`](Self::set_glyph_style), set one. Plain off the
    /// buffer.
    pub fn glyph_style(&self, x: i32, y: i32) -> GlyphStyle {
        self.index(x, y)
            .and_then(|i| self.styles.get(i))
            .copied()
            .unwrap_or_default()
    }

    /// Draws the glyph of cell `(x, y)` as `style` says until the cell is
    /// replaced; out of bounds is ignored.
    pub fn set_glyph_style(&mut self, x: i32, y: i32, style: GlyphStyle) {
        if let Some(i) = self.index(x, y) {
            if style == GlyphStyle::PLAIN {
                self.styles.remove(i);
            } else {
                self.styles.insert(i, style);
            }
        }
    }

    /// Every glyph not drawn plain: `(x, y, style)`, row by row.
    pub fn glyph_styles(&self) -> impl Iterator<Item = (i32, i32, GlyphStyle)> + '_ {
        let cols = usize::from(self.spec.cols).max(1);
        self.styles.iter().map(move |(&i, &style)| {
            // A cell index of the buffer: its column and row fit in `u16`.
            let at = |v: usize| i32::try_from(v).unwrap_or(0);
            (at(i % cols), at(i / cols), style)
        })
    }

    /// Makes the glyphs of `rect`'s cells plain: they were just replaced.
    fn clear_styles(&mut self, rect: Rect) {
        if self.styles.iter().next().is_none() {
            return;
        }
        let row = clip_span(rect.x, rect.w, self.spec.cols);
        if row.is_empty() {
            return;
        }
        for y in clip_span(rect.y, rect.h, self.spec.rows) {
            if let (Some(first), Some(last)) =
                (self.index(row.start, y), self.index(row.end - 1, y))
            {
                self.styles.retain(|&i, _| !(first..=last).contains(&i));
            }
        }
    }

    /// How many cells `text` takes here ([`text_width`] with
    /// [`widths`](Self::widths)), as an `i32` for a position (saturated).
    ///
    /// [`text_width`]: shuyi_assets::lang::text_width
    pub fn text_cells(&self, text: &str) -> i32 {
        let width = shuyi_assets::lang::text_width(text, &self.widths);
        i32::try_from(width).unwrap_or(i32::MAX)
    }

    /// Its size in cells and the size of a cell, in pixels.
    pub fn spec(&self) -> ConsoleSpec {
        self.spec
    }

    /// The scene shown behind the see-through cells, if one is set.
    pub fn backdrop(&self) -> Option<&Backdrop> {
        self.backdrop.as_deref()
    }

    /// Shows `scene` behind the see-through cells of `clip` (console
    /// cells, clipped to the buffer), replacing any backdrop already set:
    /// the scene pixel `origin_px` is at the top-left of `clip`, and each
    /// scene pixel is `zoom` console pixels big (1 to [`MAX_ZOOM`]; other
    /// values are clamped). A `clip` wholly outside the buffer (or empty)
    /// removes the backdrop. A backdrop `scene` has of its own is not drawn.
    /// It is [`set_backdrop_scaled`](Self::set_backdrop_scaled) at
    /// [`BackdropScale::Times`]`(zoom)`.
    pub fn set_backdrop(
        &mut self,
        scene: Rc<GlyphBuffer>,
        clip: Rect,
        origin_px: (f32, f32),
        zoom: u8,
    ) {
        self.set_backdrop_scaled(scene, clip, origin_px, BackdropScale::Times(zoom));
    }

    /// [`set_backdrop`](Self::set_backdrop) at any [`BackdropScale`]: at
    /// [`Half`](BackdropScale::Half), each scene pixel is half a console
    /// pixel, so a whole frame of another game (or any buffer twice the
    /// window's size) shows in the window, its cells, glyphs, rectangles
    /// and sprites alike.
    pub fn set_backdrop_scaled(
        &mut self,
        scene: Rc<GlyphBuffer>,
        clip: Rect,
        origin_px: (f32, f32),
        scale: BackdropScale,
    ) {
        self.absorb_pictures(&scene);
        self.backdrop = clip
            .intersect(&self.bounds())
            .map(|clip| Box::new(Backdrop::new(scene, self.spec, clip, origin_px, scale)));
    }

    /// The pictures skins paint (ADR-0078), which its painted items show.
    pub fn pictures(&self) -> &PaintedTable {
        &self.pictures
    }

    /// The pictures to paint: what a skin writes a picture's pixels in
    /// before it places it ([`add_painted`](Self::add_painted)). Drawing
    /// the buffer again keeps them.
    pub fn pictures_mut(&mut self) -> &mut PaintedTable {
        &mut self.pictures
    }

    /// Removes the backdrop.
    pub fn clear_backdrop(&mut self) {
        self.backdrop = None;
    }

    /// Says that typed text goes at the cell `x`, `y` (column, row): the
    /// caret of the text box the skin painted, where a platform places its
    /// input method's window (just under it). Filling the whole buffer with
    /// a solid cell (how a frame is cleared) clears it, as it clears the
    /// backdrop. The text form of a frame doesn't show it.
    pub fn set_text_caret(&mut self, x: i32, y: i32) {
        self.text_caret = Some((x, y));
    }

    /// The cell where typed text goes ([`set_text_caret`](Self::set_text_caret)),
    /// if a skin said one this frame.
    pub fn text_caret(&self) -> Option<(i32, i32)> {
        self.text_caret
    }

    /// Records that `rect`, in console pixels, is `widget`'s `item` (or
    /// its whole box, [`Hit::AREA`]): where the pointer lands on it
    /// ([`crate::frame::hit`]). A painter records its areas as it paints
    /// them, over those recorded before.
    pub fn hit(&mut self, rect: PxRect, widget: WidgetKey, item: u32) {
        self.add_hit(Hit::new(rect, widget, item));
    }

    /// Records `hit`, as [`hit`](Self::hit) does. One that belongs to a
    /// sorted item ([`Hit::drawn_as`]) is placed as its item is drawn:
    /// under the hits of items recorded since the last hit of no item and
    /// drawn over it, so [`hit_at`](Self::hit_at) gives what is drawn on
    /// top. Hits with equal keys keep the order recorded, as items with
    /// equal keys keep the order added: record each item's hit in the
    /// order its item is added.
    pub fn add_hit(&mut self, hit: Hit) {
        let at = sort::hit_position(&self.hits.0, &hit);
        self.hits.0.insert(at, hit);
    }

    /// [`hit`](Self::hit) for `cells`, in this buffer's cell size
    /// ([`ConsoleSpec::cell_px`]).
    pub fn hit_cells(&mut self, cells: Rect, widget: WidgetKey, item: u32) {
        let (cw, ch) = self.spec.cell_px();
        let px = Rect::new(
            cells.x.saturating_mul(cw),
            cells.y.saturating_mul(ch),
            cells.w.saturating_mul(cw),
            cells.h.saturating_mul(ch),
        );
        self.hit(px, widget, item);
    }

    /// The hit areas, in the order painted: as recorded, but a sorted
    /// item's where [`add_hit`](Self::add_hit) placed it.
    pub fn hits(&self) -> &[Hit] {
        &self.hits.0
    }

    /// The hit area at the console pixel `(x, y)`: the last of
    /// [`hits`](Self::hits) that holds it, since what was painted last is
    /// on top.
    pub fn hit_at(&self, x: i32, y: i32) -> Option<Hit> {
        hit::hit_at(&self.hits.0, x, y)
    }

    /// Forgets every hit area. Clearing the whole frame
    /// ([`fill_rect`](Self::fill_rect) with a solid cell) does too.
    pub fn clear_hits(&mut self) {
        self.hits.0.clear();
    }

    /// The whole buffer in console pixels.
    pub fn pixel_bounds(&self) -> PxRect {
        let (w, h) = self.spec.px();
        Rect::new(0, 0, w, h)
    }

    /// The items, in drawing order: within a layer, later ones on top
    /// ([`SortKey`], ADR-0196): each layer's by key, those with equal
    /// keys in the order added, and the gizmos over the rest of `Over`. A
    /// painter draws them in this order and sorts nothing.
    ///
    /// Items added out of key order are put in order by
    /// [`seal`](Self::seal), which [`Game::redraw`](crate::Game::redraw)
    /// calls once the frame is drawn: a debug build panics when they are
    /// read before.
    pub fn items(&self) -> &[Item] {
        debug_assert!(
            self.tails.sorted(),
            "the items were read before the frame was sealed (GlyphBuffer::seal)"
        );
        &self.items
    }

    /// Puts the items in drawing order ([`items`](Self::items)) when some
    /// were added out of key order: one stable sort, where adding each
    /// in its place would move the items after it. Nothing to do when
    /// every item was added in order (every default key, keys added in
    /// order). [`Game::redraw`](crate::Game::redraw) calls it after the
    /// screens draw and once the frame is drawn; a buffer drawn outside a
    /// game is sealed before it is read.
    pub fn seal(&mut self) {
        if !self.tails.sorted() {
            sort::seal(&mut self.items);
            self.tails = sort::Tails::of(&self.items);
        }
    }

    /// Only the rectangles, in drawing order.
    pub fn overlays(&self) -> Vec<Overlay> {
        let rect = |item: &Item| match item {
            Item::Rect(o) => Some(*o),
            _ => None,
        };
        self.items().iter().filter_map(rect).collect()
    }

    /// Only the sprites, in drawing order.
    pub fn sprites(&self) -> Vec<Sprite> {
        let sprite = |item: &Item| match item {
            Item::Sprite(s) => Some(*s),
            _ => None,
        };
        self.items().iter().filter_map(sprite).collect()
    }

    /// Only the painted pictures' items, in drawing order.
    pub fn painted_sprites(&self) -> Vec<PaintedSprite> {
        let painted = |item: &Item| match item {
            Item::Painted(p) => Some(*p),
            _ => None,
        };
        self.items().iter().filter_map(painted).collect()
    }

    /// Adds `overlay`, clipped to the buffer; one wholly outside (or empty)
    /// is dropped.
    pub fn add_overlay(&mut self, overlay: Overlay) {
        if let Some(rect) = overlay.rect.intersect(&self.pixel_bounds()) {
            self.place(Item::Rect(Overlay { rect, ..overlay }));
        }
    }

    /// Draws a sprite, part of an image, at a pixel rectangle: adds `sprite`
    /// with its `clip` clipped to its `dest` and to the buffer; `src` and
    /// `dest` are kept as given. One with nothing to show (wholly outside,
    /// or an empty `src`, `dest` or `clip`) is dropped. Its
    /// [`text`](Sprite::text) is dropped too: a run's sprites belong to the
    /// frame that drew the run ([`add_text`](Self::add_text)), so a sprite
    /// copied from another frame is drawn as a sprite of its own.
    #[doc(alias = "draw_sprite")]
    #[doc(alias = "draw_texture")]
    #[doc(alias = "draw_image")]
    #[doc(alias = "spr")]
    pub fn add_sprite(&mut self, sprite: Sprite) {
        self.add_sprite_clipped(Sprite {
            text: None,
            ..sprite
        });
    }

    /// [`add_sprite`](Self::add_sprite), giving the `clip` it was added
    /// with, or `None` if it was dropped.
    fn add_sprite_clipped(&mut self, sprite: Sprite) -> Option<PxRect> {
        if sprite.src.is_empty() {
            return None;
        }
        let clip = sprite
            .clip
            .intersect(&sprite.dest)
            .and_then(|clip| clip.intersect(&self.pixel_bounds()))?;
        self.place(Item::Sprite(Sprite { clip, ..sprite }));
        Some(clip)
    }

    /// Adds `painted` with its `clip` clipped to its `dest` and to the
    /// buffer, as [`add_sprite`](Self::add_sprite) does; one with nothing
    /// to show is dropped. Its picture is looked up in
    /// [`pictures`](Self::pictures) when the frame is drawn: write it
    /// before or after, but in the same frame.
    pub fn add_painted(&mut self, painted: PaintedSprite) {
        if painted.src.is_empty() {
            return;
        }
        let clip = painted
            .clip
            .intersect(&painted.dest)
            .and_then(|clip| clip.intersect(&self.pixel_bounds()));
        if let Some(clip) = clip {
            self.place(Item::Painted(PaintedSprite { clip, ..painted }));
        }
    }

    /// Adds `item` after the others. One added out of key order
    /// ([`SortKey`], ADR-0196) leaves the items for [`seal`](Self::seal)
    /// to put in order ([`Tails`](sort::Tails)).
    fn place(&mut self, item: Item) {
        #[cfg(test)]
        assert_eq!(self.tails, sort::Tails::of(&self.items), "stale tails");
        self.tails.add(&item);
        self.items.push(item);
    }

    /// Replaces the items with `items` and their
    /// [`Tails`](sort::Tails): the one way a list rebuilt (cut, or
    /// merged with a copy's) is put back.
    fn set_items(&mut self, items: Vec<Item>) {
        self.tails = sort::Tails::of(&items);
        self.items = items;
    }

    /// The debug view's gizmos, in drawing order.
    pub fn gizmos(&self) -> Vec<GizmoItem> {
        let gizmo = |item: &Item| match item {
            Item::Gizmo(g) => Some(*g),
            _ => None,
        };
        self.items().iter().filter_map(gizmo).collect()
    }

    /// Adds `gizmo` over everything drawn so far, its `clip` clipped to its
    /// shape's [`bounds`](GizmoShape::bounds) (but a label's, which is the
    /// cells it was printed in) and to the buffer; one with nothing to show
    /// is dropped.
    pub fn add_gizmo(&mut self, gizmo: GizmoItem) {
        let reach = match gizmo.shape {
            GizmoShape::Label { .. } => Some(gizmo.clip),
            shape => gizmo.clip.intersect(&shape.bounds()),
        };
        if let Some(clip) = reach.and_then(|clip| clip.intersect(&self.pixel_bounds())) {
            self.place(Item::Gizmo(GizmoItem { clip, ..gizmo }));
        }
    }

    /// Copies into this buffer's pictures those that `other`'s painted
    /// items show (ADR-0078 §3).
    fn absorb_pictures(&mut self, other: &GlyphBuffer) {
        for item in &other.items {
            if let Item::Painted(p) = item
                && let Some(picture) = other.pictures.get(p.picture)
            {
                self.pictures.absorb(p.picture, picture);
            }
        }
    }

    /// Removes the parts of items over the cells of `rect`: the cells there
    /// were just replaced, and items belong to the cells they were drawn
    /// with. A sprite is split into up to four with smaller `clip`s; one
    /// with a `base` also loses what it shows past the base's edges
    /// beside the cells replaced. A text run that loses part of a sprite
    /// is [cut](TextRun::cut), and one left with none is dropped
    /// ([`texts`](Self::texts)).
    fn cut_items(&mut self, rect: Rect) {
        let Some(hole) = rect
            .intersect(&self.bounds())
            .and_then(|r| cells_to_px(self.spec, r.x.into(), r.y.into(), r.w.into(), r.h.into()))
        else {
            return;
        };
        // An item cut keeps its place, which only items in draw order
        // give it.
        self.seal();
        // An item the hole and its overhang miss stays as it is: most
        // fills (a menu's rows over a map) meet few of the items drawn.
        let meets = |item: &Item| {
            let seen = item.visible();
            seen.intersect(&hole).is_some()
                || item
                    .overhang(hole)
                    .is_some_and(|o| seen.intersect(&o).is_some())
        };
        let Some(first) = self.items.iter().position(meets) else {
            return;
        };
        // In place, in two passes. Forward from `first`: each item kept,
        // or a cut one's only piece, moves down to `write`, and those cut
        // into none are dropped. From the first item cut into more pieces
        // (`split`) on, a cut item moves down whole, and its pieces past
        // the first are counted.
        let (mut write, mut extra, mut runs_cut) = (first, 0, false);
        let mut split = None;
        for read in first..self.items.len() {
            let mut item = self.items[read];
            if meets(&item) {
                if let Item::Sprite(Sprite {
                    text: Some(run),
                    clip,
                    ..
                }) = item
                    && clip.intersect(&hole).is_some()
                    && let Some(run) = self
                        .runs
                        .as_deref_mut()
                        .and_then(|runs| runs.0.get_mut(run.index()))
                {
                    run.cut = true;
                    runs_cut = true;
                }
                let (parts, n) = cut_parts(&item, hole);
                match (n, split) {
                    (0, _) => continue,
                    (1, None) => item = item.with_visible(parts[0]),
                    _ => {
                        split.get_or_insert(write);
                        extra += usize::from(n) - 1;
                    }
                }
            }
            self.items[write] = item;
            write += 1;
        }
        self.items.truncate(write);
        // Backward, from the end to `split`: the list grown by the pieces
        // counted, each item cut there becomes its pieces. Each item is at
        // least one piece, so none is written over before it is read.
        if let Some(split) = split {
            let mut end = write + extra;
            self.items.resize(end, self.items[split]);
            for read in (split..write).rev() {
                #[cfg(all(test, feature = "std"))]
                rebuilds::rewritten();
                let item = self.items[read];
                if !meets(&item) {
                    end -= 1;
                    self.items[end] = item;
                    continue;
                }
                let (parts, n) = cut_parts(&item, hole);
                let n = usize::from(n);
                end -= n;
                for (slot, &visible) in self.items[end..end + n].iter_mut().zip(&parts[..n]) {
                    *slot = item.with_visible(visible);
                }
            }
        }
        self.tails = sort::Tails::of(&self.items);
        #[cfg(all(test, feature = "std"))]
        rebuilds::count();
        if runs_cut {
            self.drop_bare_runs();
        }
    }

    /// After the cells `src` of `other` were copied into `target`: a wide
    /// character whose other half was left behind, off this buffer or out
    /// of `src`, becomes a space.
    fn mend_edges(&mut self, other: &GlyphBuffer, src: Rect, target: Rect) {
        let Some(copied) = target.intersect(&self.bounds()) else {
            return;
        };
        let last = copied.x + copied.w - 1;
        for y in copied.y..copied.y + copied.h {
            if let Some(c) = self.get_mut(copied.x, y).filter(|c| c.is_continuation()) {
                c.glyph = ' ';
            }
            // The source's cell after the last one copied: in `other`'s
            // `u16` range, so no overflow.
            let after = i64::from(last) + 1 - i64::from(target.x) + i64::from(src.x);
            let left_behind = i32::try_from(after)
                .ok()
                .and_then(|sx| other.get(sx, src.y + (y - target.y)))
                .is_some_and(Cell::is_continuation);
            if left_behind && let Some(c) = self.get_mut(last, y) {
                c.glyph = ' ';
            }
        }
    }

    /// Width in cells.
    pub fn width(&self) -> u16 {
        self.spec.cols
    }

    /// Height in cells.
    pub fn height(&self) -> u16 {
        self.spec.rows
    }

    /// The whole buffer as a rectangle.
    pub fn bounds(&self) -> Rect {
        Rect::new(0, 0, i32::from(self.spec.cols), i32::from(self.spec.rows))
    }

    /// Index of `(x, y)` in `cells`, or `None` if out of bounds.
    fn index(&self, x: i32, y: i32) -> Option<usize> {
        let x = u16::try_from(x).ok().filter(|&x| x < self.spec.cols)?;
        let y = u16::try_from(y).ok().filter(|&y| y < self.spec.rows)?;
        Some(usize::from(y) * usize::from(self.spec.cols) + usize::from(x))
    }

    /// The cell at `(x, y)`, or `None` if out of bounds.
    pub fn get(&self, x: i32, y: i32) -> Option<&Cell> {
        self.index(x, y).map(|i| &self.cells[i])
    }

    /// Mutable access to the cell at `(x, y)`, or `None` if out of bounds.
    fn get_mut(&mut self, x: i32, y: i32) -> Option<&mut Cell> {
        self.index(x, y).map(|i| &mut self.cells[i])
    }

    /// Sets the cell at `(x, y)`; out of bounds is silently ignored. A wide
    /// character's other half, if this was one, becomes a space.
    pub fn set(&mut self, x: i32, y: i32, cell: Cell) {
        if let Some(i) = self.index(x, y) {
            self.unpair(y, x..x + 1);
            self.styles.remove(i);
        }
        if let Some(c) = self.get_mut(x, y) {
            *c = cell;
        }
    }

    /// Before cells `xs` of row `y` (inside the buffer) are replaced: the
    /// half outside them of a wide character cut by their edges becomes a
    /// space, so no continuation is left without its first half and no
    /// first half without its continuation.
    fn unpair(&mut self, y: i32, xs: Range<i32>) {
        if self.get(xs.start, y).is_some_and(Cell::is_continuation)
            && let Some(first) = xs.start.checked_sub(1).and_then(|x| self.get_mut(x, y))
        {
            first.glyph = ' ';
        }
        if let Some(next) = self.get_mut(xs.end, y).filter(|c| c.is_continuation()) {
            next.glyph = ' ';
        }
    }

    /// Calls `f` on every cell of `rect` that lies inside the buffer.
    fn for_each_in(&mut self, rect: Rect, mut f: impl FnMut(i32, i32, &mut Cell)) {
        for y in clip_span(rect.y, rect.h, self.spec.rows) {
            for x in clip_span(rect.x, rect.w, self.spec.cols) {
                if let Some(c) = self.get_mut(x, y) {
                    f(x, y, c);
                }
            }
        }
    }

    /// [`unpair`](Self::unpair)s each row of `rect`, before its cells are
    /// replaced.
    fn unpair_rect(&mut self, rect: Rect) {
        let columns = clip_span(rect.x, rect.w, self.spec.cols);
        if columns.is_empty() {
            return;
        }
        for y in clip_span(rect.y, rect.h, self.spec.rows) {
            self.unpair(y, columns.clone());
        }
    }

    /// Draws text: writes `text` left to right from `(x, y)`, clipped to the
    /// buffer: one `char` per cell, and a wide one
    /// ([`widths`](Self::widths)) in two, its second a continuation in the
    /// same colours. A no-break
    /// space ([`NO_BREAK_SPACE`]) is written as a space. A wide one
    /// that the buffer's edge would cut isn't drawn. Returns how many
    /// cells were written.
    #[doc(alias = "draw_text")]
    pub fn print(&mut self, x: i32, y: i32, text: &str, fg: Rgb, bg: Rgb) -> u16 {
        self.print_with(x, y, text, |c, glyph| *c = Cell::new(glyph, fg, bg))
    }

    /// Like [`print`](Self::print) but keeps each cell's background.
    pub fn print_fg(&mut self, x: i32, y: i32, text: &str, fg: Rgb) -> u16 {
        self.print_with(x, y, text, |c, glyph| {
            c.glyph = glyph;
            c.fg = fg;
        })
    }

    /// Writes `text` as [`print_fg`](Self::print_fg) does, each span in
    /// the colours `colors` gives for its role: the glyphs' colour, and the
    /// cells' background if it gives one. A span keeps each cell's
    /// background unless its colours give one; giving one makes a
    /// see-through cell solid. Advances by each span's cells, as `print`
    /// does by the plain text's. Returns how many cells were written.
    /// The colours usually come from the palette
    /// ([`Palette::text_colors`](crate::frame::color::Palette::text_colors),
    /// or [`text_colors_on`](crate::frame::color::Palette::text_colors_on)
    /// to paint as [`print`](Self::print) does).
    ///
    /// With [`key_caps`](Self::key_caps) set, a [`TextRole::Key`] span is
    /// a key cap (ADR-0124): its name in the key's glyph colour, on the
    /// background plain text gets, followed by the cap's
    /// [extra cells](KeyCaps::extra_cells) as spaces; the name's glyphs
    /// moved and bold ([`glyph_style`](Self::glyph_style)), and the box
    /// under them as rectangles ([`Layer::Under`]) inside the cap's cells.
    /// A cap the buffer's edge cuts has no box, and its name is plain.
    /// Where the caps have a picture of the arrow keys
    /// ([`KeyCapStyle::arrows`](crate::frame::KeyCapStyle::arrows)), a
    /// [`TextRole::Arrows`] span is that picture: spaces on plain text's
    /// background in the cells it takes, and a [`Sprite`] over them
    /// (ADR-0129); without one it is drawn as a key.
    ///
    /// ```
    /// use shuyi_ui::frame::{Cell, GlyphBuffer, Rgb};
    /// use shuyi_ui::text::{StyledText, TextRole};
    /// let (white, black, red) = (Rgb::new(255, 255, 255), Rgb::new(0, 0, 0), Rgb::new(255, 0, 0));
    /// let mut buf = GlyphBuffer::new(6, 1, Cell::new('.', white, black));
    /// let mut hint = StyledText::new();
    /// hint.push_key("f").push_plain(" yes");
    /// let key_red = |role| match role {
    ///     Some(TextRole::Key) => (red, Some(white)),
    ///     _ => (white, None),
    /// };
    /// assert_eq!(buf.print_styled(0, 0, &hint, key_red), 5);
    /// assert_eq!(*buf.get(0, 0).unwrap(), Cell::new('f', red, white));
    /// assert_eq!(*buf.get(2, 0).unwrap(), Cell::new('y', white, black));
    /// ```
    pub fn print_styled(
        &mut self,
        x: i32,
        y: i32,
        text: &StyledText,
        colors: impl Fn(Option<TextRole>) -> (Rgb, Option<Rgb>),
    ) -> u16 {
        if self.watches_lost_text() {
            self.note_past_edges((x, y), &text.plain(), text.width(&self.widths));
        }
        let mut cx = i64::from(x);
        let mut written = 0;
        for span in text.spans() {
            if let (Some(TextRole::Key | TextRole::Arrows), Some(caps)) =
                (span.role, self.key_caps.clone())
            {
                written += if span.role == Some(TextRole::Arrows) && caps.arrows_cells().is_some() {
                    self.print_arrows(&mut cx, y, &caps, &colors)
                } else {
                    self.print_cap(&mut cx, y, &span.text, &caps, &colors)
                };
                continue;
            }
            let (fg, bg) = colors(span.role);
            written += self.print_from(&mut cx, y, &span.text, |c, glyph| {
                c.glyph = glyph;
                c.fg = fg;
                if let Some(bg) = bg {
                    c.bg = bg;
                    c.see_through = false;
                }
            });
        }
        written
    }

    fn print_with(&mut self, x: i32, y: i32, text: &str, f: impl FnMut(&mut Cell, char)) -> u16 {
        if self.watches_lost_text() {
            let cells = shuyi_assets::lang::text_width(text, &self.widths);
            self.note_past_edges((x, y), text, cells);
        }
        self.print_from(&mut i64::from(x), y, text, f)
    }

    /// [`print_with`](Self::print_with) from column `cx`, which it moves
    /// past the text (clipped or not).
    fn print_from(
        &mut self,
        cx: &mut i64,
        y: i32,
        text: &str,
        mut f: impl FnMut(&mut Cell, char),
    ) -> u16 {
        if !(0..i32::from(self.spec.rows)).contains(&y) {
            return 0;
        }
        let columns = i64::from(self.spec.cols);
        let mut written = 0;
        for glyph in text.chars() {
            let glyph = if glyph == NO_BREAK_SPACE { ' ' } else { glyph };
            if *cx >= columns {
                break;
            }
            let wide = self.widths.is_wide(glyph);
            let cells: u16 = if wide { 2 } else { 1 };
            if *cx >= 0 && *cx + i64::from(cells) <= columns {
                // Inside the buffer: below `columns`, a `u16`.
                let at = i32::try_from(*cx).unwrap_or(0);
                self.unpair(y, at..at + i32::from(cells));
                self.clear_styles(Rect::new(at, y, i32::from(cells), 1));
                if let Some(c) = self.get_mut(at, y) {
                    f(c, glyph);
                }
                if wide && let Some(c) = self.get_mut(at + 1, y) {
                    f(c, CONTINUATION);
                }
                written += cells;
            }
            *cx += i64::from(cells);
        }
        written
    }

    /// Each cell's glyph as a renderer draws it, row by row: `(x, y, cell,
    /// wide)`, where `wide` says it is drawn over this cell and the next
    /// (the continuation of a wide character). Continuations are left out.
    pub fn glyphs(&self) -> impl Iterator<Item = (i32, i32, &Cell, bool)> + '_ {
        let (w, h) = (i32::from(self.width()), i32::from(self.height()));
        (0..h).flat_map(move |y| {
            (0..w).filter_map(move |x| {
                let cell = self.get(x, y).filter(|c| !c.is_continuation())?;
                let wide = self.get(x + 1, y).is_some_and(Cell::is_continuation);
                Some((x, y, cell, wide))
            })
        })
    }

    /// Sets every cell of `rect` to `cell`, removing the parts of items
    /// (rectangles and sprites) over it. Filling the whole buffer with a
    /// solid cell (how a frame is cleared) also removes the backdrop, the
    /// [veil](Self::veil), the [transition note](Self::transition_note),
    /// the text caret and the hit areas ([`hits`](Self::hits)).
    pub fn fill_rect(&mut self, rect: Rect, cell: Cell) {
        self.unpair_rect(rect);
        self.for_each_in(rect, |_, _, c| *c = cell);
        self.clear_styles(rect);
        let whole = rect.intersect(&self.bounds()) == Some(self.bounds());
        if whole {
            // Every item is inside the buffer, so the cut would leave none,
            // nor a run: the lists keep their room for the next frame.
            self.items.clear();
            self.tails = sort::Tails::default();
            self.runs = None;
        } else {
            self.cut_items(rect);
        }
        if !cell.see_through && whole {
            self.backdrop = None;
            self.whole.clear();
            self.hits.0.clear();
            self.text_caret = None;
        }
    }

    /// Draws the border of `rect` in `style`; the interior is untouched.
    pub fn draw_box(&mut self, rect: Rect, style: BoxStyle, fg: Rgb, bg: Rgb) {
        if rect.is_empty() {
            return;
        }
        let [tl, tr, bl, br, horiz, vert] = style.glyphs();
        let right = i64::from(rect.x) + i64::from(rect.w) - 1;
        let bottom = i64::from(rect.y) + i64::from(rect.h) - 1;
        for y in clip_span(rect.y, rect.h, self.spec.rows) {
            for x in clip_span(rect.x, rect.w, self.spec.cols) {
                let left_edge = x == rect.x;
                let right_edge = i64::from(x) == right;
                let top_edge = y == rect.y;
                let bottom_edge = i64::from(y) == bottom;
                let glyph = match (top_edge, bottom_edge, left_edge, right_edge) {
                    (true, _, true, _) => tl,
                    (true, _, _, true) => tr,
                    (_, true, true, _) => bl,
                    (_, true, _, true) => br,
                    (true, _, _, _) | (_, true, _, _) => horiz,
                    (_, _, true, _) | (_, _, _, true) => vert,
                    _ => continue,
                };
                self.set(x, y, Cell::new(glyph, fg, bg));
            }
        }
    }

    /// Tints the background of every cell in `rect` towards `color` by `t`
    /// (`0` = unchanged, `1` = `color`); used for range overlays.
    pub fn blend_bg(&mut self, rect: Rect, color: Rgb, t: f32) {
        self.for_each_in(rect, |_, _, c| c.bg = c.bg.lerp(color, t));
    }

    /// Scales foreground and background of every cell in `rect` by `factor`
    /// (e.g. to dim an inactive portrait). Cells only: rectangles and
    /// sprites over them are not touched (a sprite is dimmed by its
    /// `opacity`).
    pub fn dim(&mut self, rect: Rect, factor: f32) {
        self.for_each_in(rect, |_, _, c| {
            c.fg = c.fg.scale(factor);
            c.bg = c.bg.scale(factor);
        });
    }

    /// Darkens the whole frame towards black by `brightness` (1 = as it
    /// is, 0 = black; clamped, and not a number counts as 1): every cell's
    /// colours, every rectangle's colour, every sprite's `brightness`, and
    /// the backdrop's scene the same way. Unlike [`dim`](Self::dim) it
    /// leaves nothing out, but for a rectangle or a sprite of
    /// [`Blend::Multiply`]: it only darkens what is under it, which is
    /// darkened already, and darkening it too would darken twice.
    pub fn fade(&mut self, brightness: f32) {
        let brightness = if brightness.is_nan() {
            1.0
        } else {
            brightness.clamp(0.0, 1.0)
        };
        if brightness >= 1.0 {
            return;
        }
        self.dim(self.bounds(), brightness);
        for item in &mut self.items {
            match item {
                // What is under a multiplied item is darkened already.
                Item::Rect(Overlay {
                    blend: Blend::Multiply,
                    ..
                })
                | Item::Sprite(Sprite {
                    blend: Blend::Multiply,
                    ..
                }) => {}
                Item::Rect(Overlay { color, .. }) | Item::Gizmo(GizmoItem { color, .. }) => {
                    *color = color.scale(brightness);
                }
                Item::Sprite(Sprite { brightness: b, .. })
                | Item::Painted(PaintedSprite { brightness: b, .. }) => {
                    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // 0..=255
                    let darker = (f32::from(*b) * brightness).round() as u8;
                    *b = darker;
                }
            }
        }
        if let Some(backdrop) = &mut self.backdrop {
            backdrop.fade(brightness);
        }
    }

    /// Copies all of `other` so its top-left lands at `(dest_x, dest_y)`,
    /// clipped to this buffer. Items already over the copied area are
    /// removed, and `other`'s items come along, offset and clipped (a
    /// sprite's `dest` moves with it, its `clip` is clipped). Both buffers
    /// have cells of the same size. A wide character comes whole or not
    /// at all: one this buffer's edge cuts becomes a space. `other`'s text
    /// runs whose sprites come along come too, numbered after this
    /// buffer's own, their `rect` moved, and [cut](TextRun::cut) if the
    /// copy clipped any of their sprites.
    pub fn blit(&mut self, other: &GlyphBuffer, dest_x: i32, dest_y: i32) {
        self.blit_part(other, other.bounds(), dest_x, dest_y);
    }

    /// Copies the cells `src` of `other` so the top-left of `src` lands at
    /// `(dest_x, dest_y)`: [`blit`](Self::blit) for a window of a larger
    /// drawing (a page, a list scrolled), clipped to `src` and to this
    /// buffer. What is under the pointer and where text is typed come
    /// along too, moved: `other`'s hit areas, clipped, over those already
    /// here, and its [`text_caret`](Self::text_caret) if it is in `src`.
    ///
    /// ```
    /// use shuyi_ui::frame::{Cell, GlyphBuffer, Rect, Rgb, WidgetKey};
    /// let (ink, paper) = (Rgb::new(255, 255, 255), Rgb::new(0, 0, 0));
    /// let mut list = GlyphBuffer::new(3, 4, Cell::new(' ', ink, paper));
    /// for (row, name) in ["ash", "elm", "fir", "oak"].into_iter().enumerate() {
    ///     let row = row as i32;
    ///     list.print(0, row, name, ink, paper);
    ///     list.hit_cells(Rect::new(0, row, 3, 1), WidgetKey(0), row as u32);
    /// }
    /// // Two of its rows, from the second on, one cell in from the corner.
    /// let mut frame = GlyphBuffer::new(5, 4, Cell::new('.', ink, paper));
    /// frame.blit_window(&list, Rect::new(0, 1, 3, 2), 1, 1);
    /// assert_eq!(frame.get(1, 1).map(|c| c.glyph), Some('e'));
    /// assert_eq!(frame.get(1, 3).map(|c| c.glyph), Some('.'));
    /// // The pixel (8, 32) is in the frame's third row: the list's "fir".
    /// assert_eq!(frame.hit_at(8, 32).and_then(|hit| hit.item()), Some(2));
    /// ```
    pub fn blit_window(&mut self, other: &GlyphBuffer, src: Rect, dest_x: i32, dest_y: i32) {
        let Some(shown) = src.intersect(&other.bounds()) else {
            return;
        };
        // What `src` has left of and above `other` stays empty here.
        let dest_x = dest_x.saturating_add(shown.x.saturating_sub(src.x));
        let dest_y = dest_y.saturating_add(shown.y.saturating_sub(src.y));
        self.blit_part(other, shown, dest_x, dest_y);
        let (dx, dy) = (
            i64::from(dest_x) - i64::from(shown.x),
            i64::from(dest_y) - i64::from(shown.y),
        );
        let (cw, ch) = (i64::from(self.spec.cell_w), i64::from(self.spec.cell_h));
        let bounds = self.pixel_bounds();
        if let Some(window) = other.part_px(shown) {
            for hit in other.hits() {
                let rect = (hit.rect.intersect(&window))
                    .and_then(|r| offset_clipped(r, dx * cw, dy * ch, bounds));
                if let Some(rect) = rect {
                    self.add_hit(Hit { rect, ..*hit });
                }
            }
        }
        if let Some((x, y)) = other.text_caret.filter(|&(x, y)| shown.contains(x, y))
            && let Some(at) = offset(Rect::new(x, y, 1, 1), dx, dy)
            && self.bounds().contains(at.x, at.y)
        {
            self.text_caret = Some((at.x, at.y));
        }
    }

    /// The pixels of its cells `part`.
    fn part_px(&self, part: Rect) -> Option<PxRect> {
        let (x, y, w, h) = (part.x, part.y, part.w, part.h);
        cells_to_px(self.spec, x.into(), y.into(), w.into(), h.into())
    }

    /// [`blit`](Self::blit) for the cells `src` of `other`, which lie
    /// inside it.
    fn blit_part(&mut self, other: &GlyphBuffer, src: Rect, dest_x: i32, dest_y: i32) {
        let target = Rect::new(dest_x, dest_y, src.w, src.h);
        self.unpair_rect(target);
        self.for_each_in(target, |x, y, c| {
            // In-bounds of `target`, so the source offsets are in `src`.
            if let Some(from) = other.get(src.x + (x - dest_x), src.y + (y - dest_y)) {
                *c = *from;
            }
        });
        self.mend_edges(other, src, target);
        self.clear_styles(target);
        // From a cell of `other` to its cell here.
        let (across, down) = (
            i64::from(dest_x) - i64::from(src.x),
            i64::from(dest_y) - i64::from(src.y),
        );
        let styles = other.glyph_styles();
        for (x, y, style) in styles.filter(|&(x, y, _)| src.contains(x, y)) {
            // `other`'s cells are in `u16` range, so this fits in `i64`.
            let at = |v: i32, d: i64| i32::try_from(i64::from(v) + d).ok();
            if let (Some(x), Some(y)) = (at(x, across), at(y, down)) {
                self.set_glyph_style(x, y, style);
            }
        }
        self.cut_items(target);
        let bounds = self.pixel_bounds();
        let (dx, dy) = (
            across * i64::from(self.spec.cell_w),
            down * i64::from(self.spec.cell_h),
        );
        // The part of `other`'s pixels `r` that shows here, moved.
        let window = other.part_px(src);
        let shown = |r: PxRect| {
            let seen = r.intersect(&window?)?;
            offset_clipped(seen, dx, dy, bounds)
        };
        let runs = self.copy_runs(other, (dx, dy), |clip| {
            shown(clip).map(|visible| visible.w != clip.w || visible.h != clip.h)
        });
        for item in other.items() {
            let Some(visible) = shown(item.visible()) else {
                continue;
            };
            match *item {
                Item::Rect(_) => self.place(item.with_visible(visible)),
                Item::Sprite(s) => {
                    // A `dest` whose visible part is on the buffer fits.
                    if let Some(dest) = offset(s.dest, dx, dy) {
                        let base = s.base.and_then(|base| offset(base, dx, dy));
                        let band = s.band.and_then(|band| {
                            let frame = offset(band.frame, dx, dy)?;
                            Some(SliceBand { frame, ..band })
                        });
                        let text = s
                            .text
                            .and_then(|run| runs.get(run.index()).copied().flatten());
                        let moved = Sprite {
                            dest,
                            base,
                            band,
                            text,
                            ..s
                        };
                        self.place(Item::Sprite(moved).with_visible(visible));
                    }
                }
                Item::Painted(p) => {
                    if let Some(dest) = offset(p.dest, dx, dy) {
                        let moved = PaintedSprite { dest, ..p };
                        self.place(Item::Painted(moved).with_visible(visible));
                    }
                }
                Item::Gizmo(g) => {
                    if let Some(shape) = g.shape.moved(dx, dy) {
                        let moved = GizmoItem { shape, ..g };
                        self.place(Item::Gizmo(moved).with_visible(visible));
                    }
                }
            }
        }
        self.absorb_pictures(other);
    }
}

/// `buf`'s size in its own pixels: the width and height of its
/// [`pixel_bounds`](GlyphBuffer::pixel_bounds).
pub fn pixel_size(buf: &GlyphBuffer) -> (u32, u32) {
    let px = buf.pixel_bounds();
    (
        u32::try_from(px.w).unwrap_or(0),
        u32::try_from(px.h).unwrap_or(0),
    )
}

#[cfg(test)]
mod backdrop_tests;
#[cfg(test)]
mod caps_tests;
#[cfg(test)]
mod clone_tests;
#[cfg(test)]
mod copy_tests;
#[cfg(test)]
mod cut_tests;
#[cfg(test)]
mod gizmo_tests;
#[cfg(test)]
mod item_reader_tests;
#[cfg(test)]
mod sort_tests;
#[cfg(test)]
mod sprite_tests;
#[cfg(test)]
mod text_tests;
#[cfg(test)]
mod window_tests;

#[cfg(test)]
mod tests {
    use alloc::collections::BTreeMap;

    use proptest::prelude::*;
    use shuyi_assets::font::FontAtlasDef;

    use super::*;

    const FG: Rgb = Rgb::new(200, 200, 200);
    const BG: Rgb = Rgb::new(0, 0, 0);
    const RED: Rgb = Rgb::new(255, 0, 0);
    const BLUE: Rgb = Rgb::new(0, 0, 255);
    const BLANK: Cell = Cell::new(' ', FG, BG);

    fn buf(w: u16, h: u16) -> GlyphBuffer {
        GlyphBuffer::new(w, h, BLANK)
    }

    #[test]
    fn frames_are_equal_by_their_glyph_styles_however_kept() {
        let (mut a, b) = (buf(4, 2), buf(4, 2));
        a.set_glyph_style(1, 1, GlyphStyle::new(1, 0, true));
        assert_ne!(a, b);
        // Set then made plain: the same as never set.
        a.set_glyph_style(1, 1, GlyphStyle::PLAIN);
        assert_eq!(a, b);
    }

    #[test]
    fn the_text_readers_read_the_cells() {
        let mut b = buf(6, 2);
        b.print_fg(1, 0, "ab", FG);
        assert_eq!(b.row_text(0), " ab   ");
        assert_eq!(b.row_text(1), "      ");
        assert_eq!(
            (b.row_text(-1), b.row_text(2)),
            (String::new(), String::new())
        );
        assert_eq!(b.rows(), [" ab   ", "      "]);
        // A span past an edge reads as spaces, and no width is empty.
        assert_eq!(b.text_at(-2, 0, 4), "   a");
        assert_eq!(b.text_at(5, 0, 3), "   ");
        assert_eq!(b.text_at(0, 9, 2), "  ");
        assert_eq!(b.text_at(1, 0, 0), "");
        assert_eq!(b.text_at(1, 0, -3), "");
        assert!(b.shows("ab"));
        assert!(!b.shows("abc"));
    }

    #[test]
    fn text_cut_by_a_clip_or_wrapped_reads_as_the_cells_hold_it() {
        let mut b = buf(6, 3);
        b.print_fg(3, 0, "CLEAR", FG);
        assert_eq!(b.row_text(0), "   CLE");
        assert!(!b.shows("CLEAR"));
        b.print_fg(1, 1, "LEVEL", FG);
        b.print_fg(0, 2, "CLEAR", FG);
        assert!(b.shows("LEVEL") && b.shows("CLEAR"));
        assert!(!b.shows("LEVEL CLEAR"));
    }

    #[test]
    fn a_wide_letter_is_read_once_and_a_combining_mark_keeps_its_cell() {
        let mut b = buf(8, 2);
        b.set_widths(CellWidths::wide(['直']));
        b.print_fg(0, 0, "直a", FG);
        b.print_fg(0, 1, "e\u{301}x", FG);
        assert_eq!(b.row_text(0), "直a     ");
        assert_eq!(b.row_text(1), "e\u{301}x     ");
        assert_eq!(b.text_at(1, 0, 2), "a");
        assert!(b.shows("直a"));
    }

    #[test]
    fn the_glyphs_a_font_lacks_are_listed_once_in_reading_order() {
        // Narrow: a space, `a`, and `直`; wide: `あ`.
        let mut font = FontAtlasDef::new(8, 16, [(' ', 0), ('a', 1), ('直', 2)].into(), 8);
        font.wide.insert('あ', 4);
        let mut b = buf(8, 2).with_widths(CellWidths::wide(['あ', '直', '漢']));
        assert_eq!(b.glyphs_missing(&font), Vec::<char>::new());
        b.print_fg(0, 0, "aあ直漢", FG);
        b.print_fg(0, 1, "z\u{301}az", FG);
        // `直` falls back to its narrow glyph, as a renderer does.
        assert_eq!(b.glyphs_missing(&font), ['漢', 'z', '\u{301}']);
        // A font with no space lacks the one every bare cell holds.
        let font = FontAtlasDef::new(8, 16, BTreeMap::new(), 8);
        assert_eq!(buf(2, 1).glyphs_missing(&font), [' ']);
    }

    fn glyph(b: &GlyphBuffer, x: i32, y: i32) -> char {
        b.get(x, y).unwrap().glyph
    }

    #[test]
    fn new_and_size() {
        let b = buf(3, 2);
        assert_eq!((b.width(), b.height()), (3, 2));
        assert_eq!(b.bounds(), Rect::new(0, 0, 3, 2));
        assert_eq!(b.get(2, 1), Some(&BLANK));
    }

    #[test]
    fn get_out_of_bounds() {
        let b = buf(3, 2);
        for (x, y) in [(3, 0), (0, 2), (-1, 0), (0, -1), (i32::MAX, i32::MIN)] {
            assert_eq!(b.get(x, y), None, "({x}, {y})");
        }
    }

    #[test]
    fn set_in_and_out_of_bounds() {
        let mut b = buf(3, 2);
        let c = Cell::new('@', RED, BLUE);
        b.set(1, 1, c);
        assert_eq!(b.get(1, 1), Some(&c));
        assert_eq!(b.get(1, 0), Some(&BLANK));
        let before = b.clone();
        b.set(3, 1, c);
        b.set(-1, 0, c);
        b.set(0, 2, c);
        assert_eq!(b, before);
    }

    #[test]
    fn rect_contains_edges() {
        let r = Rect::new(1, 2, 3, 4);
        assert!(r.contains(1, 2));
        assert!(r.contains(3, 5));
        assert!(!r.contains(0, 2));
        assert!(!r.contains(1, 1));
        assert!(!r.contains(4, 2));
        assert!(!r.contains(1, 6));
        assert!(!Rect::new(0, 0, 0, 5).contains(0, 0));
        assert!(Rect::new(i32::MAX, 0, i32::MAX, 1).contains(i32::MAX, 0));
    }

    #[test]
    fn rect_is_empty() {
        let found = Rect::new(0, 0, 0, 1);
        assert!(found.is_empty(), "{found:?}");
        let found = Rect::new(0, 0, 1, 0);
        assert!(found.is_empty(), "{found:?}");
        let found = Rect::new(0, 0, -1, 1);
        assert!(found.is_empty(), "{found:?}");
        let found = Rect::new(0, 0, 1, 1);
        assert!(!found.is_empty(), "{found:?}");
    }

    #[test]
    fn centered_in_splits_what_is_left_the_odd_cell_right_and_below() {
        let outer = Rect::new(3, 2, 10, 8);
        // Even room left: as much each side.
        assert_eq!(Rect::centered_in(outer, 4, 2), Rect::new(6, 5, 4, 2));
        // Odd room left: the odd cell to the right and below.
        assert_eq!(Rect::centered_in(outer, 5, 3), Rect::new(5, 4, 5, 3));
        // The whole of it.
        assert_eq!(Rect::centered_in(outer, 10, 8), outer);
        // Larger: it hangs out on each side.
        assert_eq!(Rect::centered_in(outer, 14, 12), Rect::new(1, 0, 14, 12));
        assert_eq!(Rect::centered_in(outer, 11, 9), Rect::new(3, 2, 11, 9));
    }

    #[test]
    fn rect_intersect() {
        let a = Rect::new(0, 0, 4, 4);
        assert_eq!(
            a.intersect(&Rect::new(2, 1, 5, 2)),
            Some(Rect::new(2, 1, 2, 2))
        );
        assert_eq!(
            a.intersect(&Rect::new(-2, -3, 3, 5)),
            Some(Rect::new(0, 0, 1, 2))
        );
        assert_eq!(a.intersect(&Rect::new(4, 0, 1, 1)), None);
        assert_eq!(a.intersect(&Rect::new(0, 4, 1, 1)), None);
        assert_eq!(a.intersect(&Rect::new(1, 1, 0, 1)), None);
        assert_eq!(Rect::new(1, 1, -5, 3).intersect(&a), None);
        assert_eq!(a.intersect(&a), Some(a));
        let huge = Rect::new(i32::MIN, i32::MIN, i32::MAX, i32::MAX);
        assert_eq!(huge.intersect(&a), None);
        let huge = Rect::new(-5, -5, i32::MAX, i32::MAX);
        assert_eq!(huge.intersect(&a), Some(a));
    }

    #[test]
    fn clip_span_cases() {
        assert_eq!(clip_span(2, 3, 10), 2..5);
        assert_eq!(clip_span(-2, 5, 10), 0..3);
        assert_eq!(clip_span(8, 5, 10), 8..10);
        assert_eq!(clip_span(12, 5, 10), 10..10);
        assert_eq!(clip_span(3, -5, 10), 3..3);
        assert_eq!(clip_span(i32::MIN, i32::MAX, 10), 0..0);
        assert_eq!(clip_span(i32::MAX, i32::MAX, u16::MAX), 65535..65535);
    }

    #[test]
    fn print_writes_and_counts() {
        let mut b = buf(5, 2);
        assert_eq!(b.print(1, 1, "abc", RED, BLUE), 3);
        assert_eq!(b.row_text(1), " abc ");
        assert_eq!(b.get(1, 1), Some(&Cell::new('a', RED, BLUE)));
        assert_eq!(b.row_text(0), "     ");
    }

    #[test]
    fn print_clips_right_left_and_rows() {
        let mut b = buf(5, 2);
        assert_eq!(b.print(3, 0, "wxyz", RED, BG), 2);
        assert_eq!(b.row_text(0), "   wx");
        assert_eq!(b.print(-2, 1, "abcd", RED, BG), 2);
        assert_eq!(b.row_text(1), "cd   ");
        let before = b.clone();
        assert_eq!(b.print(0, 2, "abc", RED, BG), 0);
        assert_eq!(b.print(0, -1, "abc", RED, BG), 0);
        assert_eq!(b.print(5, 0, "abc", RED, BG), 0);
        assert_eq!(b.print(i32::MAX, 0, "abc", RED, BG), 0);
        assert_eq!(b.print(i32::MIN, 0, "abc", RED, BG), 0);
        assert_eq!(b, before);
    }

    #[test]
    fn a_no_break_space_is_printed_as_a_space() {
        let mut b = buf(5, 1);
        assert_eq!(b.print(0, 0, "a\u{a0}b", RED, BG), 3);
        assert_eq!(b.row_text(0), "a b  ");
        assert_eq!(glyph(&b, 1, 0), ' ');
    }

    #[test]
    fn print_one_char_per_cell() {
        let mut b = buf(4, 1);
        assert_eq!(b.print(0, 0, "é♣≈", RED, BG), 3);
        assert_eq!(b.row_text(0), "é♣≈ ");
    }

    /// A `w × h` buffer where `あ` and `い` are wide.
    fn wide_buf(w: u16, h: u16) -> GlyphBuffer {
        buf(w, h).with_widths(CellWidths::wide(['あ', 'い']))
    }

    /// Row `y` as text: a continuation is `+`, so a test sees where one is.
    fn halves(b: &GlyphBuffer, y: i32) -> String {
        (0..i32::from(b.width()))
            .map(|x| {
                let c = b.get(x, y).unwrap();
                if c.is_continuation() { '+' } else { c.glyph }
            })
            .collect()
    }

    #[test]
    fn a_wide_character_fills_two_cells_and_the_next_follows() {
        let mut b = wide_buf(4, 1);
        assert_eq!(b.print(0, 0, "あA", RED, BLUE), 3);
        assert_eq!(halves(&b, 0), "あ+A ");
        assert_eq!(b.get(0, 0), Some(&Cell::new('あ', RED, BLUE)));
        let second = b.get(1, 0).unwrap();
        assert!(second.is_continuation());
        assert_eq!((second.fg, second.bg), (RED, BLUE));
        assert!(!b.get(2, 0).unwrap().is_continuation());
        // Measured as it is printed.
        assert_eq!(b.text_cells("あA"), 3);
        assert_eq!(buf(4, 1).text_cells("あA"), 2);
        // A narrow buffer prints it in one cell, as before.
        let mut narrow = buf(4, 1);
        assert_eq!(narrow.print(0, 0, "あA", RED, BLUE), 2);
        assert_eq!(halves(&narrow, 0), "あA  ");
    }

    #[test]
    fn a_wide_character_the_edge_would_cut_is_not_drawn() {
        let mut b = wide_buf(4, 1);
        assert_eq!(b.print(2, 0, "Aあ", RED, BLUE), 1);
        assert_eq!(halves(&b, 0), "  A ");
        let mut b = wide_buf(4, 1);
        assert_eq!(b.print(-1, 0, "あいA", RED, BLUE), 3);
        assert_eq!(halves(&b, 0), " い+A");
        let mut b = wide_buf(3, 1);
        assert_eq!(b.print(0, 0, "Aいあ", RED, BLUE), 3);
        assert_eq!(halves(&b, 0), "Aい+");
    }

    #[test]
    fn overwriting_either_half_leaves_no_orphan() {
        // The first half.
        let mut b = wide_buf(4, 1);
        b.print(1, 0, "あ", RED, BLUE);
        b.print(1, 0, "B", RED, BLUE);
        assert_eq!(halves(&b, 0), " B  ");
        // The continuation.
        let mut b = wide_buf(4, 1);
        b.print(1, 0, "あ", RED, BLUE);
        b.print(2, 0, "C", RED, BLUE);
        assert_eq!(halves(&b, 0), "  C ");
        // A wide one half over another.
        let mut b = wide_buf(5, 1);
        b.print(0, 0, "あい", RED, BLUE);
        b.print(1, 0, "あ", FG, BG);
        assert_eq!(halves(&b, 0), " あ+  ");
        // The colours of the half left stay: only its glyph goes.
        assert_eq!(b.get(3, 0), Some(&Cell::new(' ', RED, BLUE)));
        // Set, a fill and a box edge unpair too.
        for redraw in [
            |b: &mut GlyphBuffer| b.set(2, 0, BLANK),
            |b: &mut GlyphBuffer| b.fill_rect(Rect::new(2, 0, 5, 1), BLANK),
            |b: &mut GlyphBuffer| b.draw_box(Rect::new(-3, -1, 5, 3), BoxStyle::Single, FG, BG),
        ] {
            let mut b = wide_buf(4, 1);
            b.print(0, 0, "Aあ", RED, BLUE);
            redraw(&mut b);
            let row = halves(&b, 0);
            assert!(!row.contains('+') && !row.contains('あ'), "{row}");
        }
        // Colours alone keep the pair.
        let mut b = wide_buf(4, 1);
        b.print(0, 0, "あ", RED, BLUE);
        b.dim(Rect::new(1, 0, 1, 1), 0.5);
        b.blend_bg(Rect::new(0, 0, 1, 1), RED, 0.5);
        b.print_fg(0, 0, "", RED);
        assert_eq!(halves(&b, 0), "あ+  ");
    }

    #[test]
    fn blit_keeps_a_wide_character_whole_or_drops_it() {
        let mut src = wide_buf(4, 1);
        src.print(0, 0, "あいB", RED, BLUE);
        assert_eq!(halves(&src, 0), "あ+い+");
        let mut b = wide_buf(5, 1);
        b.blit(&src, 1, 0);
        assert_eq!(halves(&b, 0), " あ+い+");
        // Cut on the left: its continuation alone is not copied.
        let mut b = wide_buf(4, 1);
        b.blit(&src, -1, 0);
        assert_eq!(halves(&b, 0), " い+ ");
        // Cut on the right: its first half alone is not either.
        let mut b = wide_buf(4, 1);
        b.blit(&src, 1, 0);
        assert_eq!(halves(&b, 0), " あ+ ");
        // Cut on the right below the top row, its source's cell before
        // the cut not a continuation: the first half alone still goes.
        let mut narrow_then_wide = wide_buf(4, 1);
        narrow_then_wide.print(0, 0, "abい", RED, BLUE);
        let mut b = wide_buf(5, 2);
        b.blit(&narrow_then_wide, 2, 1);
        assert_eq!(halves(&b, 1), "  ab ");
        // Over a pair of the buffer's own, cutting it.
        let mut b = wide_buf(4, 1);
        b.print(0, 0, "あい", FG, BG);
        b.blit(&buf(1, 1), 1, 0);
        assert_eq!(halves(&b, 0), "  い+");
    }

    #[test]
    fn glyphs_skip_continuations_and_say_which_are_wide() {
        let mut b = wide_buf(4, 2);
        b.print(0, 0, "あA", RED, BLUE);
        let found: Vec<(i32, i32, char, bool)> = b
            .glyphs()
            .map(|(x, y, c, wide)| (x, y, c.glyph, wide))
            .collect();
        assert_eq!(
            found[..3],
            [(0, 0, 'あ', true), (2, 0, 'A', false), (3, 0, ' ', false)]
        );
        assert_eq!(found.len(), 3 + 4);
    }

    #[test]
    fn print_fg_keeps_bg() {
        let mut b = buf(3, 1);
        b.set(1, 0, Cell::new('x', FG, BLUE));
        assert_eq!(b.print_fg(0, 0, "ab", RED), 2);
        assert_eq!(b.get(0, 0), Some(&Cell::new('a', RED, BG)));
        assert_eq!(b.get(1, 0), Some(&Cell::new('b', RED, BLUE)));
        assert_eq!(b.get(2, 0), Some(&BLANK));
        assert_eq!(b.print_fg(2, 0, "yz", RED), 1);
    }

    /// `f yes`, the key in a key span.
    fn f_yes() -> StyledText {
        let mut hint = StyledText::new();
        hint.push_key("f").push_plain(" yes");
        hint
    }

    /// The key red on blue, the rest in `FG` keeping its background.
    fn red_keys(role: Option<TextRole>) -> (Rgb, Option<Rgb>) {
        match role {
            Some(TextRole::Key) => (RED, Some(BLUE)),
            _ => (FG, None),
        }
    }

    #[test]
    fn print_styled_paints_each_span_in_its_roles_colours() {
        let mut b = buf(6, 1);
        b.set(2, 0, Cell::new('x', RED, BLUE));
        assert_eq!(b.print_styled(0, 0, &f_yes(), red_keys), 5);
        // The key's background is set; the words keep the cells'.
        assert_eq!(b.get(0, 0), Some(&Cell::new('f', RED, BLUE)));
        assert_eq!(b.get(1, 0), Some(&Cell::new(' ', FG, BG)));
        assert_eq!(b.get(2, 0), Some(&Cell::new('y', FG, BLUE)));
        assert_eq!(b.get(5, 0), Some(&BLANK));
        // Clipped at the edge, and off the rows.
        assert_eq!(b.print_styled(3, 0, &f_yes(), red_keys), 3);
        assert_eq!(b.print_styled(-1, 0, &f_yes(), red_keys), 4);
        // The space keeps the background the key left there.
        assert_eq!(b.get(0, 0), Some(&Cell::new(' ', FG, BLUE)));
        assert_eq!(b.print_styled(0, 1, &f_yes(), red_keys), 0);
    }

    #[test]
    fn print_styled_makes_a_see_through_cell_solid_only_with_a_background() {
        let mut b = GlyphBuffer::new(5, 1, Cell::see_through(' ', FG));
        b.print_styled(0, 0, &f_yes(), red_keys);
        assert_eq!(b.get(0, 0), Some(&Cell::new('f', RED, BLUE)));
        assert!(b.get(1, 0).is_some_and(|c| c.see_through && c.fg == FG));
        // A wide key's two cells both take its colours.
        let mut b = wide_buf(4, 1);
        let mut wide = StyledText::new();
        wide.push_key("あ").push_plain("b");
        assert_eq!(b.print_styled(0, 0, &wide, red_keys), 3);
        assert_eq!(halves(&b, 0), "あ+b ");
        assert_eq!(
            (b.get(1, 0).unwrap().fg, b.get(1, 0).unwrap().bg),
            (RED, BLUE)
        );
    }

    #[test]
    fn fill_rect_fills_and_clips() {
        let mut b = buf(4, 3);
        let c = Cell::new('#', RED, BLUE);
        b.fill_rect(Rect::new(1, 1, 2, 1), c);
        assert_eq!(b.row_text(0), "    ");
        assert_eq!(b.row_text(1), " ## ");
        assert_eq!(b.row_text(2), "    ");
        b.fill_rect(Rect::new(-1, -1, 2, 2), c);
        assert_eq!(b.row_text(0), "#   ");
        b.fill_rect(Rect::new(3, 2, 10, 10), c);
        assert_eq!(b.row_text(2), "   #");
    }

    #[test]
    fn draw_box_single_and_double() {
        let mut b = buf(5, 4);
        b.draw_box(Rect::new(0, 0, 5, 4), BoxStyle::Single, RED, BLUE);
        assert_eq!(b.row_text(0), "┌───┐");
        assert_eq!(b.row_text(1), "│   │");
        assert_eq!(b.row_text(2), "│   │");
        assert_eq!(b.row_text(3), "└───┘");
        assert_eq!(b.get(0, 0), Some(&Cell::new('┌', RED, BLUE)));
        assert_eq!(b.get(1, 1), Some(&BLANK));
        let mut b = buf(4, 3);
        b.draw_box(Rect::new(1, 0, 3, 3), BoxStyle::Double, RED, BLUE);
        assert_eq!(b.row_text(0), " ╔═╗");
        assert_eq!(b.row_text(1), " ║ ║");
        assert_eq!(b.row_text(2), " ╚═╝");
    }

    #[test]
    fn draw_box_clipped_keeps_corners_of_real_rect() {
        let mut b = buf(3, 3);
        b.draw_box(Rect::new(-1, -1, 3, 3), BoxStyle::Single, RED, BLUE);
        assert_eq!(b.row_text(0), " │ ");
        assert_eq!(b.row_text(1), "─┘ ");
        assert_eq!(b.row_text(2), "   ");
        let mut b = buf(3, 3);
        b.draw_box(Rect::new(1, 1, 5, 5), BoxStyle::Double, RED, BLUE);
        assert_eq!(b.row_text(0), "   ");
        assert_eq!(b.row_text(1), " ╔═");
        assert_eq!(b.row_text(2), " ║ ");
    }

    #[test]
    fn draw_box_corners_each_quadrant() {
        let mut b = buf(2, 2);
        b.draw_box(Rect::new(0, 0, 2, 2), BoxStyle::Single, RED, BLUE);
        assert_eq!(
            [
                glyph(&b, 0, 0),
                glyph(&b, 1, 0),
                glyph(&b, 0, 1),
                glyph(&b, 1, 1)
            ],
            ['┌', '┐', '└', '┘']
        );
    }

    #[test]
    fn draw_box_degenerate() {
        let mut b = buf(3, 3);
        b.draw_box(Rect::new(0, 0, 0, 3), BoxStyle::Single, RED, BLUE);
        assert_eq!(b, buf(3, 3));
        b.draw_box(Rect::new(0, 0, 1, 3), BoxStyle::Single, RED, BLUE);
        assert_eq!(
            [glyph(&b, 0, 0), glyph(&b, 0, 1), glyph(&b, 0, 2)],
            ['┌', '│', '└']
        );
        b.draw_box(Rect::new(0, 0, 3, 1), BoxStyle::Single, RED, BLUE);
        assert_eq!(b.row_text(0), "┌─┐");
    }

    #[test]
    fn blend_bg_tints_only_rect() {
        let mut b = buf(3, 1);
        b.set(0, 0, Cell::new('x', RED, Rgb::new(0, 0, 100)));
        b.blend_bg(Rect::new(0, 0, 2, 1), Rgb::new(100, 0, 0), 0.5);
        assert_eq!(b.get(0, 0), Some(&Cell::new('x', RED, Rgb::new(50, 0, 50))));
        assert_eq!(b.get(1, 0), Some(&Cell::new(' ', FG, Rgb::new(50, 0, 0))));
        assert_eq!(b.get(2, 0), Some(&BLANK));
    }

    #[test]
    fn dim_scales_fg_and_bg() {
        let mut b = GlyphBuffer::new(
            2,
            1,
            Cell::new('a', Rgb::new(200, 100, 50), Rgb::new(10, 20, 40)),
        );
        b.dim(Rect::new(1, 0, 5, 5), 0.5);
        assert_eq!(b.get(0, 0).unwrap().fg, Rgb::new(200, 100, 50));
        assert_eq!(
            b.get(1, 0),
            Some(&Cell::new('a', Rgb::new(100, 50, 25), Rgb::new(5, 10, 20)))
        );
    }

    #[test]
    fn blit_copies_and_clips() {
        let mut src = buf(2, 2);
        src.print(0, 0, "ab", RED, BLUE);
        src.print(0, 1, "cd", RED, BLUE);
        let mut b = buf(3, 3);
        b.blit(&src, 1, 1);
        assert_eq!(b.row_text(0), "   ");
        assert_eq!(b.row_text(1), " ab");
        assert_eq!(b.row_text(2), " cd");
        assert_eq!(b.get(1, 1), Some(&Cell::new('a', RED, BLUE)));
        let mut b = buf(3, 3);
        b.blit(&src, -1, -1);
        assert_eq!(b.row_text(0), "d  ");
        assert_eq!(b.row_text(1), "   ");
        let mut b = buf(3, 3);
        b.blit(&src, 2, 0);
        assert_eq!(b.row_text(0), "  a");
        assert_eq!(b.row_text(1), "  c");
        let before = b.clone();
        b.blit(&src, i32::MAX, i32::MIN);
        b.blit(&src, 3, 0);
        assert_eq!(b, before);
    }

    fn over(x: i32, y: i32, w: i32, h: i32) -> Overlay {
        Overlay::new(Rect::new(x, y, w, h), RED, Layer::Over)
    }

    #[test]
    fn a_buffers_pixel_size_is_its_pixel_bounds() {
        assert_eq!(pixel_size(&buf(3, 2)), (24, 32));
        assert_eq!(pixel_size(&buf(0, 0)), (0, 0));
    }

    #[test]
    fn overlays_are_added_and_clipped() {
        let mut b = buf(3, 2);
        assert_eq!(b.pixel_bounds(), Rect::new(0, 0, 24, 32));
        let found = b.overlays();
        assert!(found.is_empty(), "{found:?}");
        b.add_overlay(over(2, 14, 16, 2));
        b.add_overlay(Overlay::new(Rect::new(-4, 30, 10, 5), BLUE, Layer::Under));
        b.add_overlay(over(20, 0, 10, 1));
        b.add_overlay(over(24, 0, 1, 1));
        b.add_overlay(over(0, 0, 0, 1));
        b.add_overlay(over(i32::MAX, i32::MIN, i32::MAX, 1));
        assert_eq!(
            b.overlays(),
            [
                over(2, 14, 16, 2),
                Overlay::new(Rect::new(0, 30, 6, 2), BLUE, Layer::Under),
                over(20, 0, 4, 1),
            ]
        );
        assert_eq!(Layer::Under.name(), "under");
        assert_eq!(Layer::Over.name(), "over");
    }

    #[test]
    fn blit_offsets_and_clips_overlays() {
        let mut src = buf(2, 2);
        src.add_overlay(over(0, 14, 16, 2));
        src.add_overlay(over(8, 16, 8, 16));
        let mut b = buf(3, 3);
        b.blit(&src, 1, 1);
        assert_eq!(b.overlays(), [over(8, 30, 16, 2), over(16, 32, 8, 16)]);
        let mut b = buf(3, 3);
        b.blit(&src, -1, -1);
        // First: x 0..16 → -8..8, y 14..16 → -2..0: gone. Second: 0..8, 0..16.
        assert_eq!(b.overlays(), [over(0, 0, 8, 16)]);
        let mut b = buf(3, 3);
        b.blit(&src, 2, 2);
        assert_eq!(b.overlays(), [over(16, 46, 8, 2)]);
        let mut b = buf(3, 3);
        b.blit(&src, i32::MAX, i32::MIN);
        b.blit(&src, i32::MIN, i32::MAX);
        let found = b.overlays();
        assert!(found.is_empty(), "{found:?}");
    }

    #[test]
    fn replacing_cells_removes_their_overlays() {
        let mut b = buf(4, 2);
        b.add_overlay(over(0, 14, 32, 2));
        b.add_overlay(Overlay::new(Rect::new(0, 0, 32, 32), BLUE, Layer::Under));
        b.fill_rect(Rect::new(1, 0, 2, 1), BLANK);
        assert_eq!(
            b.overlays(),
            [
                over(0, 14, 8, 2),
                over(24, 14, 8, 2),
                Overlay::new(Rect::new(0, 16, 32, 16), BLUE, Layer::Under),
                Overlay::new(Rect::new(0, 0, 8, 16), BLUE, Layer::Under),
                Overlay::new(Rect::new(24, 0, 8, 16), BLUE, Layer::Under),
            ]
        );
        // Off-buffer and empty fills leave overlays alone.
        let before = b.clone();
        b.fill_rect(Rect::new(5, 0, 2, 2), BLANK);
        b.fill_rect(Rect::new(0, 0, 0, 2), BLANK);
        assert_eq!(b, before);
        // Blitting over cells replaces their overlays with the source's.
        let src = buf(1, 1);
        b.blit(&src, 0, 1);
        assert!(b.overlays().iter().all(|o| o.rect.y < 16 || o.rect.x >= 8));
        b.fill_rect(b.bounds(), BLANK);
        let found = b.overlays();
        assert!(found.is_empty(), "{found:?}");
    }

    #[test]
    fn only_a_solid_fill_of_the_whole_frame_removes_the_veil_the_note_and_the_shake() {
        let mut b = buf(4, 2);
        let set = |b: &mut GlyphBuffer| {
            b.set_veil(Some(Veil::new(FG, 9)));
            b.set_transition_note(Some(TransitionNote::new("fade", 1)));
            b.set_shake(-3, 2);
        };
        set(&mut b);
        // A part of the frame, or a see-through fill, keeps them.
        b.fill_rect(Rect::new(0, 0, 3, 2), Cell::new('x', FG, BG));
        let mut hole = Cell::new(' ', FG, BG);
        hole.see_through = true;
        b.fill_rect(b.bounds(), hole);
        assert_eq!(b.veil(), Some(Veil::new(FG, 9)));
        assert_eq!(b.transition_note(), Some(TransitionNote::new("fade", 1)));
        assert_eq!(b.shake(), (-3, 2));
        b.fill_rect(b.bounds(), Cell::new(' ', FG, BG));
        assert_eq!((b.veil(), b.transition_note()), (None, None));
        assert_eq!(b.shake(), (0, 0));
        // A frame shaken back to (0, 0) is a frame never shaken.
        b.set_shake(1, 1);
        b.set_shake(0, 0);
        assert_eq!(b, buf(4, 2));
    }

    #[test]
    fn a_fill_keeps_the_items_it_misses_as_they_were() {
        let mut b = buf(4, 2);
        let far = Overlay::new(Rect::new(24, 16, 8, 16), BLUE, Layer::Under);
        b.add_overlay(far);
        b.add_overlay(over(0, 14, 32, 2));
        b.add_overlay(far);
        // A fill that meets no item keeps the list itself, not a copy.
        let list = b.items().as_ptr();
        b.fill_rect(Rect::new(0, 1, 2, 1), BLANK);
        assert_eq!(b.items().as_ptr(), list);
        assert_eq!(b.overlays(), [far, over(0, 14, 32, 2), far]);
        // One that meets the middle item cuts it alone, in its place.
        b.fill_rect(Rect::new(1, 0, 2, 1), BLANK);
        assert_eq!(
            b.overlays(),
            [far, over(0, 14, 8, 2), over(24, 14, 8, 2), far]
        );
    }

    #[test]
    fn subtract_cases() {
        let parts = |r, hole| {
            let (parts, n) = subtract(r, hole);
            parts[..usize::from(n)].to_vec()
        };
        let r = Rect::new(0, 0, 10, 10);
        assert_eq!(parts(r, Rect::new(20, 0, 5, 5)), [r]);
        let found = parts(r, Rect::new(-1, -1, 20, 20));
        assert!(found.is_empty(), "{found:?}");
        // A hole on an edge: the two parts first.
        assert_eq!(
            parts(r, Rect::new(-2, 4, 5, 2)),
            [
                Rect::new(0, 0, 10, 4),
                Rect::new(0, 6, 10, 4),
                Rect::new(3, 4, 7, 2),
            ]
        );
        assert_eq!(
            parts(r, Rect::new(2, 3, 4, 5)),
            [
                Rect::new(0, 0, 10, 3),
                Rect::new(0, 8, 10, 2),
                Rect::new(0, 3, 2, 5),
                Rect::new(6, 3, 4, 5),
            ]
        );
        let pc = ConsoleSpec::text(100, 32);
        assert_eq!(cells_to_px(pc, 1, 2, 3, 4), Some(Rect::new(8, 32, 24, 64)));
        assert_eq!(cells_to_px(pc, i64::from(i32::MAX), 0, 1, 1), None);
        let small = ConsoleSpec {
            cell_w: 4,
            cell_h: 6,
            ..pc
        };
        assert_eq!(
            cells_to_px(small, 1, 2, 3, 4),
            Some(Rect::new(4, 12, 12, 24))
        );
    }

    fn marked(w: u16, h: u16) -> GlyphBuffer {
        let mut b = buf(w, h);
        for y in 0..i32::from(h) {
            for x in 0..i32::from(w) {
                let g = char::from_u32(0x100 + u32::try_from(y * 64 + x).unwrap()).unwrap();
                b.set(x, y, Cell::new(g, FG, BG));
            }
        }
        b
    }

    /// Asserts every cell outside `target` is unchanged.
    fn unchanged_outside(before: &GlyphBuffer, after: &GlyphBuffer, target: Rect) {
        for y in 0..i32::from(before.height()) {
            for x in 0..i32::from(before.width()) {
                if !target.contains(x, y) {
                    assert_eq!(before.get(x, y), after.get(x, y), "cell ({x}, {y}) changed");
                }
            }
        }
    }

    fn coord() -> impl Strategy<Value = i32> {
        prop_oneof![-20..40i32, any::<i32>()]
    }

    fn rect() -> impl Strategy<Value = Rect> {
        (coord(), coord(), coord(), coord()).prop_map(|(x, y, w, h)| Rect::new(x, y, w, h))
    }

    proptest! {
        #[test]
        fn print_only_touches_its_row_span(
            w in 0u16..30, h in 0u16..10, x in coord(), y in coord(), text in "\\PC{0,40}",
        ) {
            let before = marked(w, h);
            let mut after = before.clone();
            let n = after.print(x, y, &text, RED, BLUE);
            let len = i32::try_from(text.chars().count()).unwrap();
            let target = Rect::new(x, y, len, 1);
            unchanged_outside(&before, &after, target);
            let inside = target.intersect(&before.bounds()).map_or(0, |r| r.w);
            prop_assert_eq!(i32::from(n), inside);
        }

        /// Styled text writes the glyphs `print_fg` writes of its plain
        /// text, and as many cells.
        #[test]
        fn print_styled_writes_the_glyphs_of_print_fg(
            x in -4i32..8,
            pushes in proptest::collection::vec(("[aあ b]{0,4}", any::<bool>()), 0..6),
        ) {
            let mut text = StyledText::new();
            for (part, key) in &pushes {
                text.push(part, key.then_some(TextRole::Key));
            }
            let (mut styled, mut plain) = (wide_buf(8, 1), wide_buf(8, 1));
            let n = styled.print_styled(x, 0, &text, red_keys);
            prop_assert_eq!(n, plain.print_fg(x, 0, &text.plain(), FG));
            prop_assert_eq!(halves(&styled, 0), halves(&plain, 0));
        }

        /// However narrow and wide text is printed, filled and blitted, a
        /// continuation always follows its first half.
        #[test]
        fn a_continuation_never_lacks_its_first_half(
            w in 0u16..12,
            prints in proptest::collection::vec(
                (coord(), 0i32..3, "[aあいb ]{0,6}", 0u8..3, coord()),
                1..8,
            ),
        ) {
            let mut b = wide_buf(w, 3);
            let mut src = wide_buf(5, 1);
            src.print(0, 0, "aあいb", RED, BLUE);
            for (x, y, text, how, other) in &prints {
                match how {
                    0 => { b.print(*x, *y, text, RED, BLUE); }
                    1 => b.fill_rect(Rect::new(*x, *y, other.rem_euclid(4), 1), BLANK),
                    _ => b.blit(&src, *x, *y),
                }
            }
            for y in 0..3 {
                for x in 0..i32::from(w) {
                    if b.get(x, y).unwrap().is_continuation() {
                        let first = x.checked_sub(1).and_then(|x| b.get(x, y));
                        prop_assert!(
                            first.is_some_and(|c| !c.is_continuation() && c.glyph != ' '),
                            "row {} is {:?}", y, halves(&b, y)
                        );
                    }
                }
            }
        }

        #[test]
        fn fill_rect_only_touches_rect(w in 0u16..30, h in 0u16..10, r in rect()) {
            let before = marked(w, h);
            let mut after = before.clone();
            let c = Cell::new('#', RED, BLUE);
            after.fill_rect(r, c);
            unchanged_outside(&before, &after, r);
            if let Some(i) = r.intersect(&before.bounds()) {
                prop_assert_eq!(after.get(i.x, i.y), Some(&c));
                prop_assert_eq!(after.get(i.x + i.w - 1, i.y + i.h - 1), Some(&c));
            }
        }

        #[test]
        fn blit_only_touches_dest(
            w in 0u16..30, h in 0u16..10, sw in 0u16..20, sh in 0u16..8, x in coord(), y in coord(),
        ) {
            let before = marked(w, h);
            let mut after = before.clone();
            let src = GlyphBuffer::new(sw, sh, Cell::new('s', RED, BLUE));
            after.blit(&src, x, y);
            unchanged_outside(&before, &after, Rect::new(x, y, i32::from(sw), i32::from(sh)));
        }

        #[test]
        fn other_primitives_only_touch_rect(w in 0u16..30, h in 0u16..10, r in rect(), t in any::<f32>()) {
            let before = marked(w, h);
            let mut after = before.clone();
            after.draw_box(r, BoxStyle::Double, RED, BLUE);
            after.blend_bg(r, RED, t);
            after.dim(r, t);
            unchanged_outside(&before, &after, r);
        }

        #[test]
        fn overlays_stay_inside_the_buffer(
            w in 0u16..30, h in 0u16..10, r in rect(), x in coord(), y in coord(), f in rect(),
        ) {
            let mut src = buf(4, 3);
            src.add_overlay(over(r.x, r.y, r.w, r.h));
            let mut b = buf(w, h);
            b.add_overlay(over(r.x, r.y, r.w, r.h));
            b.blit(&src, x, y);
            b.fill_rect(f, BLANK);
            let px = b.pixel_bounds();
            for o in b.overlays() {
                prop_assert_eq!(o.rect.intersect(&px), Some(o.rect));
            }
        }

        #[test]
        fn get_and_set_never_panic(w in 0u16..30, h in 0u16..10, x in coord(), y in coord()) {
            let mut b = marked(w, h);
            let inside = b.bounds().contains(x, y);
            prop_assert_eq!(b.get(x, y).is_some(), inside);
            b.set(x, y, BLANK);
        }
    }
}
