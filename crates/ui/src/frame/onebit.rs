//! The one-bit renderer: draws a [`GlyphBuffer`] the size of
//! the Playdate's screen (50 × 15 cells of 8 × 16 pixels,
//! [`ConsoleSpec::text`](crate::frame::ConsoleSpec::text)) into a 400 × 240
//! one-bit [`Frame`] laid out as the Playdate's own frame buffer, so its
//! front end copies it to the screen as it is.
//!
//! Colours become [`Shade`]s, 8 × 8 patterns fixed to the screen's pixels
//! (so neighbouring tiles line up and patterns don't swim when things
//! move), as a [`Shades`] says. A game's says it with roles' patterns
//! ([`PatternMap`], ADR-0008 §4, ADR-0026): the skin's palette names its
//! colours by role, and its pattern map gives each role a foreground and a
//! background [`Pattern`], an `edge` and an `invert`. A colour of no role
//! is dithered by its [`luminance`]; a glyph's is solid, white or black,
//! as text is never dithered. [`to_one_bit`] draws with them.
//!
//! The order: the white ground; a backdrop's scene in its window,
//! drawn the same way (one at [half size](crate::frame::BackdropScale::Half)
//! at its whole zoom, 1:1, from the same origin); then the cell backgrounds, `Under`
//! items, the white edges of [edged](Shade::edged) glyphs, the glyphs (each
//! half of a wide one in its own cell: the font's one-bit atlas keeps the
//! halves as two cells),
//! `Over` items, the [flipping](Shade::flips) rectangles, which flip what
//! is under them, and last the frame's [`Veil`](crate::frame::Veil), not
//! moved by the frame's [shake](GlyphBuffer::shake) as all the rest is
//! (the edge it leaves bare is the white ground): its
//! colour's shade, as a rectangle's, where a sprite of opacity `alpha`
//! would show a pixel, so a fade dithers in the order sprites fade in.
//! A sprite or a rectangle [added](Blend::Add) draws only its white
//! pixels and one [multiplied](Blend::Multiply) only its black ones
//! ([`blend`](crate::frame::blend)'s one-bit rule); a rectangle's opacity
//! dithers as a sprite's does. Pictures are one-bit [`Image`]s (ADR-0026). A painted picture (ADR-0078) is looked up in the
//! frame's table: a one-bit one is drawn as a one-bit sprite, an RGBA or
//! indexed one dithered as it is drawn ([`dither_row`]). Nothing here
//! allocates.
//!
//! Made for the device's speed: 32-bit
//! coordinates, a pattern's byte looked up, whole bytes written whole
//! (a sprite's too), only the cells near the part being
//! drawn visited, and
//! [`render_changed`] redraws only where a frame differs from the last.
//! The module `reference` (behind the `onebit-reference` feature) is the
//! plain renderer this one must equal.

use core::ops::Range;

use shuyi_assets::bitmap::Bitmap;
use shuyi_assets::bitmap::dither::brightness;
use shuyi_assets::font::FALLBACK_GLYPH;
use shuyi_assets::font::FontAtlasDef;
use shuyi_assets::image::ImageId;
pub use shuyi_assets::onebit::{Base, Pattern, PatternMapDef, RolePatterns, Rows};

use crate::frame::color::Rgb;
use crate::frame::glyph_buffer::{
    Blend, Cell, GlyphBuffer, Item, Layer, Masking, Paint, PxRect, Rect, Sprite,
};
use crate::frame::painted::{Painted, PaintedKind, PaintedSprite, PaintedTable};

mod roles;
pub use roles::{OneBitFrame, PatternMap, RowMask, changed_rows, luminance, to_one_bit};

#[cfg(any(test, feature = "onebit-reference"))]
pub mod reference;

/// The screen's width in pixels.
pub const WIDTH: i32 = 400;
/// The screen's height in pixels.
pub const HEIGHT: i32 = 240;
/// Bytes per row of a [`Frame`]: the Playdate's stride (50 bytes of
/// pixels, 2 unused).
pub const ROW_BYTES: usize = 52;
/// Bytes in a [`Frame`].
pub const FRAME_BYTES: usize = ROW_BYTES * HEIGHT as usize;

/// A one-bit picture of the screen in the Playdate's layout: row after
/// row of [`ROW_BYTES`] bytes, a byte's highest bit its left pixel, a set
/// bit white.
pub type Frame = [u8; FRAME_BYTES];

/// Whether pixel `(x, y)` of `frame` is white; off the screen, `false`.
pub fn is_white(frame: &Frame, x: i32, y: i32) -> bool {
    if !(0..WIDTH).contains(&x) || !(0..HEIGHT).contains(&y) {
        return false;
    }
    let byte = frame[byte_index(x, y)];
    byte >> (7 - (x & 7)) & 1 == 1
}

/// How a colour is drawn: an 8 × 8 pattern fixed to the screen, and
/// what a role's `edge` and `invert` do besides (ADR-0089).
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Shade {
    /// The pattern: screen pixel `(x, y)` takes bit `x % 8` (from the
    /// highest) of row `y % 8`, a set bit white. Every pattern repeats
    /// within 8 pixels across, so a row's byte is the same all along it.
    pub rows: Rows,
    /// A glyph in it gets a white edge one pixel wide around it, so it
    /// reads over a pattern (a role's `edge`); anything else in it is
    /// drawn in the pattern.
    pub edged: bool,
    /// A rectangle in it flips the pixels under it, after everything else
    /// (a role's `invert`); anything else in it is drawn in the pattern.
    pub flips: bool,
}

impl Shade {
    /// Pattern `rows`, and nothing more.
    pub const fn rows(rows: Rows) -> Self {
        Self {
            rows,
            edged: false,
            flips: false,
        }
    }

    /// The eight pixels of screen row `y` it paints in a byte of a
    /// [`Frame`].
    #[allow(clippy::cast_sign_loss)] // 0..8
    pub const fn row(self, y: i32) -> u8 {
        self.rows[(y & 7) as usize]
    }

    /// Whether it makes screen pixel `(x, y)` white.
    pub const fn is_white(self, x: i32, y: i32) -> bool {
        self.row(y) >> (7 - (x & 7)) & 1 == 1
    }
}

impl From<Pattern> for Shade {
    fn from(pattern: Pattern) -> Self {
        Self::rows(pattern.rows())
    }
}

/// What a frame's colours are drawn in.
pub trait Shades {
    /// A cell's background in `rgb`.
    fn ground(&self, rgb: Rgb) -> Shade;
    /// A glyph in `rgb`.
    fn glyph(&self, rgb: Rgb) -> Shade;
    /// A rectangle, or a sprite painted solid, in `rgb`.
    fn shape(&self, rgb: Rgb) -> Shade;
}

/// White.
const WHITE: Shade = Shade::rows([u8::MAX; 8]);

/// A 50% checker, black where `x + y` is even ([`Base::Dither50`]'s
/// pixels): a missing picture's rectangle, and the pixels a dimmed one
/// turns white.
const GREY: Shade = Shade::rows([0x55, 0xaa, 0x55, 0xaa, 0x55, 0xaa, 0x55, 0xaa]);

/// The index in a [`Frame`] of the byte holding screen pixel `(x, y)`,
/// which must be on the screen.
#[allow(clippy::cast_sign_loss)] // on the screen
const fn byte_index(x: i32, y: i32) -> usize {
    y as usize * ROW_BYTES + (x >> 3) as usize
}

/// Where [`Font`] keeps that a glyph has no rows.
const NO_ROWS: u32 = u32::MAX;

/// The font as the one-bit renderer reads it: the glyph map and the
/// one-bit atlas the game gives.
#[derive(Copy, Clone, Debug)]
pub struct Font<'a> {
    atlas: &'a FontAtlasDef,
    bits: &'a [u8],
    /// Where in `bits` each ASCII character's rows start (the fallback
    /// glyph's if the font lacks it), or [`NO_ROWS`]: the glyph map is a
    /// tree, slow to search on the device, and nearly all text is ASCII.
    ascii: [u32; 128],
}

impl<'a> Font<'a> {
    /// The font of glyph map `atlas` and one-bit atlas `bits`. Fails if a
    /// cell is wider than 8 pixels or `bits` lacks a glyph of the map.
    pub fn new(atlas: &'a FontAtlasDef, bits: &'a [u8]) -> Result<Self, &'static str> {
        if atlas.cell_w > 8 {
            // check-text: not player text (a build problem for the log)
            return Err("the one-bit font has cells at most 8 pixels wide");
        }
        let rows = atlas.cell_h as usize;
        if atlas.cell_end() as usize * rows > bits.len() {
            // check-text: not player text (a build problem for the log)
            return Err("the one-bit atlas is shorter than its glyph map");
        }
        let mut ascii = [NO_ROWS; 128];
        for (code, start) in (0u8..).zip(&mut ascii) {
            let found = rows_start(atlas, char::from(code));
            *start = found
                .and_then(|at| u32::try_from(at).ok())
                .unwrap_or(NO_ROWS);
        }
        Ok(Self { atlas, bits, ascii })
    }

    /// The pixel rows of `glyph` (a set bit is a pixel of the glyph), or
    /// of the fallback glyph if the font lacks it.
    pub fn rows(&self, glyph: char) -> Option<&'a [u8]> {
        let start = match self.ascii.get(glyph as usize) {
            Some(&NO_ROWS) => return None,
            Some(&start) => start as usize,
            None => rows_start(self.atlas, glyph)?,
        };
        self.bits.get(start..start + self.atlas.cell_h as usize)
    }

    /// The pixel rows of half `half` (0 the left, 1 the right) of wide
    /// glyph `glyph`, from the wide set `set` first
    /// ([`FontAtlasDef::wide_cell`]), or `None` if no set has `glyph`.
    fn wide_rows(&self, glyph: char, half: usize, set: Option<&str>) -> Option<&'a [u8]> {
        let rows = self.atlas.cell_h as usize;
        let start = (self.atlas.wide_cell(set, glyph)? as usize + half) * rows;
        self.bits.get(start..start + rows)
    }

    /// The pixel rows drawn in cell `(x, y)` of `buf`: its glyph's
    /// ([`rows`](Self::rows)), or a half of a wide glyph's, the left in
    /// its first cell and the right in its continuation. `None` for a
    /// space, and for a continuation whose glyph the font has no wide
    /// glyph for.
    pub fn cell_rows(&self, buf: &GlyphBuffer, x: i32, y: i32) -> Option<&'a [u8]> {
        let cell = buf.get(x, y)?;
        if cell.is_continuation() {
            let first = buf.get(x.checked_sub(1)?, y)?;
            return self.wide_rows(first.glyph, 1, buf.widths().wide_font());
        }
        if cell.glyph == ' ' {
            return None;
        }
        // Only a glyph whose continuation follows it is looked up in the
        // wide sets: most cells are narrow, and a lookup costs a search of
        // every set (3244).
        let wide = buf.get(x + 1, y).is_some_and(Cell::is_continuation);
        let rows = wide
            .then(|| self.wide_rows(cell.glyph, 0, buf.widths().wide_font()))
            .flatten();
        rows.or_else(|| self.rows(cell.glyph))
    }

    /// How many screen rows a glyph drawn `scale` times as big covers.
    fn height(&self, scale: i32) -> i32 {
        i32::try_from(self.atlas.cell_h).map_or(i32::MAX, |h| h.saturating_mul(scale))
    }
}

/// Where in a one-bit atlas the rows of `glyph` (or of the fallback
/// glyph, if `atlas` lacks it) start.
fn rows_start(atlas: &FontAtlasDef, glyph: char) -> Option<usize> {
    let index = atlas
        .glyphs
        .get(&glyph)
        .or_else(|| atlas.glyphs.get(&FALLBACK_GLYPH))?;
    Some(*index as usize * atlas.cell_h as usize)
}

/// A one-bit picture: `height` rows of [`stride`](Image::stride) bytes, a
/// byte's highest bit its left pixel, a set bit white; and optionally a
/// mask of the same shape, a set bit where the picture is drawn (the
/// Playdate's own bitmap layout). Without a mask every pixel is drawn.
///
/// Its **source size** is the size of the image a sprite names
/// ([`ImageTable`](shuyi_assets::image::ImageTable)), whose pixels the
/// sprite's `src` counts in. It is the picture's own size unless the
/// picture was enlarged before it was dithered ([`shuyi_assets::bitmap`]):
/// then each source pixel covers several of the picture's.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Image<'a> {
    width: u16,
    height: u16,
    source_width: u16,
    source_height: u16,
    data: &'a [u8],
    mask: Option<&'a [u8]>,
}

impl<'a> Image<'a> {
    /// The picture, its source size its own, or `None` if `data` (or
    /// `mask`) is too short for it.
    pub fn new(width: u16, height: u16, data: &'a [u8], mask: Option<&'a [u8]>) -> Option<Self> {
        let size = Self::stride(width) * usize::from(height);
        let fits = |bytes: &[u8]| bytes.len() >= size;
        (fits(data) && mask.is_none_or(fits)).then_some(Self {
            width,
            height,
            source_width: width,
            source_height: height,
            data,
            mask,
        })
    }

    /// Style `style` of one-bit picture file `bitmap`, with its mask and
    /// source size, or `None` if it has no such style.
    pub fn from_bitmap(bitmap: &Bitmap<'a>, style: usize) -> Option<Self> {
        let data = bitmap.style(style)?;
        let image = Self::new(bitmap.width(), bitmap.height(), data, bitmap.mask())?;
        let (width, height) = bitmap.source_size();
        Some(image.with_source(width, height))
    }

    /// The same picture standing for an image `width` × `height` pixels
    /// (its source size); a side of 0 is left as it was.
    #[must_use]
    pub fn with_source(self, width: u16, height: u16) -> Self {
        Self {
            source_width: if width == 0 { self.source_width } else { width },
            source_height: if height == 0 {
                self.source_height
            } else {
                height
            },
            ..self
        }
    }

    /// Bytes per row of a picture `width` pixels wide.
    pub const fn stride(width: u16) -> usize {
        (width as usize).div_ceil(8)
    }

    /// Pixel `(x, y)`: `Some(true)` white, `Some(false)` black, `None`
    /// see-through or off the picture.
    #[cfg(any(test, feature = "onebit-reference"))]
    #[allow(clippy::cast_sign_loss, clippy::cast_possible_truncation)] // checked first
    fn pixel(&self, x: i64, y: i64) -> Option<bool> {
        if !(0..i64::from(self.width)).contains(&x) || !(0..i64::from(self.height)).contains(&y) {
            return None;
        }
        let at = y as usize * Self::stride(self.width) + (x >> 3) as usize;
        let bit = |bytes: &[u8]| bytes[at] >> (7 - (x & 7)) & 1 == 1;
        match self.mask {
            Some(mask) if !bit(mask) => None,
            _ => Some(bit(self.data)),
        }
    }

    /// The picture's pixel along one side (`size` long, its source side
    /// `source`) under the centre of pixel `d` of a `dest`-long stretch of
    /// the source's `start..start + len`: nearest sampling, as `app` does.
    /// With the source size the picture's own, it is `start + (2d + 1) ×
    /// len / 2dest`.
    fn sample(d: i64, start: i64, len: i64, dest: i64, size: u16, source: u16) -> i64 {
        let (size, source) = (i64::from(size), i64::from(source.max(1)));
        (start * 2 * dest + (2 * d + 1) * len) * size / (2 * dest * source)
    }
}

/// Where the renderer finds a sprite's one-bit picture.
pub trait Images {
    /// The picture of `id`, or `None` if there is none (the sprite is
    /// drawn as a grey rectangle).
    fn image(&self, id: ImageId) -> Option<Image<'_>>;
}

/// The pictures behind a borrow are the same pictures: a `&dyn Images`
/// draws as any other.
impl<T: Images + ?Sized> Images for &T {
    fn image(&self, id: ImageId) -> Option<Image<'_>> {
        (**self).image(id)
    }
}

/// No pictures at all.
impl Images for () {
    fn image(&self, _: ImageId) -> Option<Image<'_>> {
        None
    }
}

/// The pictures of a one-bit target's pack (`shuyi bake --target
/// playdate`): the one-bit picture file at each image's path, its first
/// style, read where it lies. A PNG, or no file, is no picture.
///
/// Only a file its layer lends (`Cow::Borrowed`, every layer read whole)
/// is read where it lies. One handed out owned, by a layer that reads its
/// files on demand (ADR-0128 §2), has nothing to lend the frame, so it is
/// no picture here: a game whose pack is read so keeps its pictures as
/// values of its own (ADR-0128 §3).
impl Images for shuyi_assets::Bundle {
    fn image(&self, id: ImageId) -> Option<Image<'_>> {
        let alloc::borrow::Cow::Borrowed(bytes) = self.bytes(id.path())? else {
            return None;
        };
        let bitmap = Bitmap::parse(bytes).ok()?;
        Image::from_bitmap(&bitmap, 0)
    }
}

/// The steps of a render, in order, for timing them on the device
/// ([`render_marked`]).
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Phase {
    /// The white ground.
    Ground,
    /// A backdrop's scene, all its steps.
    Backdrop,
    /// The cell backgrounds.
    Backgrounds,
    /// The `Under` items.
    Under,
    /// The white edges of edged glyphs.
    Edges,
    /// The glyphs.
    Glyphs,
    /// The `Over` items.
    Over,
    /// The invert rectangles.
    Invert,
}

impl Phase {
    /// Every phase, in drawing order.
    pub const ALL: [Self; 8] = [
        Self::Ground,
        Self::Backdrop,
        Self::Backgrounds,
        Self::Under,
        Self::Edges,
        Self::Glyphs,
        Self::Over,
        Self::Invert,
    ];

    /// Its name in a log.
    // check-text: not player text (the bench build's log)
    pub const fn name(self) -> &'static str {
        match self {
            Self::Ground => "ground",
            Self::Backdrop => "backdrop",
            Self::Backgrounds => "backgrounds",
            Self::Under => "under items",
            Self::Edges => "edges",
            Self::Glyphs => "glyphs",
            Self::Over => "over items",
            Self::Invert => "invert",
        }
    }
}

/// Draws `buf` into `out`, its colours drawn as `shades` says, from its
/// top-left corner; whatever lies past 400 × 240 pixels is cut off. See
/// the [module](self) for the order.
pub fn render(
    buf: &GlyphBuffer,
    font: &Font<'_>,
    images: &impl Images,
    shades: &impl Shades,
    out: &mut Frame,
) {
    render_marked(buf, font, images, shades, out, &mut |_| {});
}

/// [`render`], calling `mark` as each [`Phase`] ends (the Playdate's
/// bench build times them).
pub fn render_marked(
    buf: &GlyphBuffer,
    font: &Font<'_>,
    images: &impl Images,
    shades: &impl Shades,
    out: &mut Frame,
    mark: &mut impl FnMut(Phase),
) {
    // The two unused bytes of each row too.
    out.fill(u8::MAX);
    mark(Phase::Ground);
    let look = Look {
        font,
        images,
        shades,
        pictures: buf.pictures(),
    };
    draw(buf, &look, out, Clip::SCREEN, mark);
}

/// Makes `out`, which holds `old` as [`render`] drew it, hold `new` as
/// `render` would draw it, redrawing only the 8 × 16 pixel tiles of the
/// screen where they may differ: around a changed cell (one pixel more
/// for a glyph's edge), under a changed item (the old and the new one),
/// the window of a changed backdrop, and a painted item whose picture
/// changed; the whole screen when the veil or the shake changed. The colours are
/// drawn as `shades` says (as they were for `old`).
pub fn render_changed(
    old: &GlyphBuffer,
    new: &GlyphBuffer,
    font: &Font<'_>,
    images: &impl Images,
    shades: &impl Shades,
    out: &mut Frame,
) {
    if old.spec() != new.spec() || old.veil() != new.veil() || old.shake() != new.shake() {
        render(new, font, images, shades, out);
        return;
    }
    let mut dirty = Tiles::default();
    let place = Place::of(new);
    let reach = Reach::of(new, font, 1);
    let changed = |x: i32, y: i32| old.get(x, y) != new.get(x, y);
    // A continuation draws its first cell's glyph's right half: it is
    // drawn again when that cell changes. (Its first cell never needs the
    // same for a change of the continuation: replacing a continuation
    // makes its first cell a space.)
    let continues = |x: i32, y: i32| new.get(x, y).is_some_and(Cell::is_continuation);
    for y in 0..i32::from(new.height()) {
        for x in 0..i32::from(new.width()) {
            if changed(x, y) || (continues(x, y) && changed(x - 1, y)) {
                dirty.add(reach.around(place, x, y));
            }
        }
    }
    let (before, after) = (old.items(), new.items());
    // A painted item shows its picture as the frame's table has it.
    let repainted = |items: &[Item]| {
        items.iter().any(|item| match item {
            Item::Painted(p) => old.pictures().get(p.picture) != new.pictures().get(p.picture),
            _ => false,
        })
    };
    for i in 0..before.len().max(after.len()) {
        let (was, is) = (before.get(i), after.get(i));
        if was != is || is.is_some_and(|item| repainted(core::slice::from_ref(item))) {
            for item in was.into_iter().chain(is) {
                dirty.add(place.screen(item.visible()));
            }
        }
    }
    let scene_repainted = new
        .backdrop()
        .is_some_and(|backdrop| repainted(backdrop.scene().items()));
    if old.backdrop() != new.backdrop() || scene_repainted {
        for backdrop in old.backdrop().into_iter().chain(new.backdrop()) {
            dirty.add(place.screen(backdrop.clip_px()));
        }
    }
    let look = Look {
        font,
        images,
        shades,
        pictures: new.pictures(),
    };
    for region in dirty.regions() {
        Target {
            frame: &mut *out,
            clip: region,
        }
        .fill(region, Pen::WHITE);
        draw(new, &look, out, region, &mut |_| {});
    }
}

/// What the renderer draws with: the font, the pictures, what each
/// colour is drawn in, and the frame's painted pictures (a backdrop's
/// scene's painted items show them too).
struct Look<'a, I, S> {
    font: &'a Font<'a>,
    images: &'a I,
    shades: &'a S,
    pictures: &'a PaintedTable,
}

/// The 8 × 16 pixel tiles of the screen (50 × 15) that must be redrawn,
/// a bit each.
#[derive(Default)]
struct Tiles([u64; Tiles::ROWS]);

impl Tiles {
    const W: i32 = 8;
    const H: i32 = 16;
    const ROWS: usize = (HEIGHT / Self::H) as usize;

    /// Marks every tile `rect` touches on the screen.
    #[allow(clippy::cast_sign_loss)] // on the screen
    fn add(&mut self, rect: Clip) {
        let r = rect.within(Clip::SCREEN);
        if r.is_empty() {
            return;
        }
        let (first, last) = (r.x0 / Self::W, (r.x1 - 1) / Self::W);
        let columns = (u64::MAX >> (63 - last)) & (u64::MAX << first);
        for row in &mut self.0[(r.y0 / Self::H) as usize..=((r.y1 - 1) / Self::H) as usize] {
            *row |= columns;
        }
    }

    /// Each run of marked tiles along a row of them, as screen pixels.
    /// Walks a fixed 64 columns a row, so it always ends.
    #[allow(clippy::cast_possible_wrap, clippy::cast_possible_truncation)] // tiles
    fn regions(&self) -> impl Iterator<Item = Clip> + '_ {
        (0i32..).zip(self.0).flat_map(|(row, bits)| {
            // A run starts at a marked tile whose left neighbour isn't.
            let starts = bits & !(bits << 1);
            (0..u64::BITS)
                .filter(move |&column| starts >> column & 1 == 1)
                .map(move |first| {
                    let len = (bits >> first).trailing_ones();
                    Clip {
                        x0: first as i32 * Self::W,
                        y0: row * Self::H,
                        x1: (first + len) as i32 * Self::W,
                        y1: (row + 1) * Self::H,
                    }
                })
        })
    }
}

/// Draws `buf` over the white ground of `region` of `out`: its backdrop's
/// scene, then its own layers, then its veil.
fn draw<I: Images, S: Shades>(
    buf: &GlyphBuffer,
    look: &Look<'_, I, S>,
    out: &mut Frame,
    region: Clip,
    mark: &mut impl FnMut(Phase),
) {
    let place = Place::of(buf);
    if let Some(backdrop) = buf.backdrop() {
        let window = place.screen(backdrop.clip_px());
        let clip = region.within(window);
        if !clip.is_empty() {
            // A half-size backdrop is drawn at 1:1 here.
            let (dx, dy) = backdrop.whole_offset(1);
            let mut scene = Target {
                frame: &mut *out,
                clip,
            };
            let at = Place {
                x: window.x0 + offset(dx),
                y: window.y0 + offset(dy),
                scale: i32::from(backdrop.zoom()),
            };
            draw_layers(&mut scene, backdrop.scene(), at, look, &mut |_| {});
        }
    }
    mark(Phase::Backdrop);
    let mut target = Target {
        frame: out,
        clip: region,
    };
    draw_layers(&mut target, buf, place, look, mark);
    if let Some(veil) = buf.veil() {
        let shade = look.shades.shape(veil.color);
        let pen = if shade.flips {
            Pen::Flip
        } else {
            Pen::Paint(shade)
        };
        target.dither(pen, veil.alpha);
    }
}

/// A scene's pixel offset, held within ±2³⁰: a scene that far out is off
/// the screen anyway, however big (a buffer's pixels number less).
#[allow(clippy::cast_possible_truncation)] // held within i32 first
fn offset(d: i64) -> i32 {
    d.clamp(-(1 << 30), 1 << 30) as i32
}

/// A rectangle of screen pixels, `x0..x1` × `y0..y1`.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
struct Clip {
    x0: i32,
    y0: i32,
    x1: i32,
    y1: i32,
}

impl Clip {
    /// The whole screen.
    const SCREEN: Self = Self {
        x0: 0,
        y0: 0,
        x1: WIDTH,
        y1: HEIGHT,
    };

    /// The part of this inside `other` (empty if none is).
    fn within(self, other: Self) -> Self {
        Self {
            x0: self.x0.max(other.x0),
            y0: self.y0.max(other.y0),
            x1: self.x1.min(other.x1),
            y1: self.y1.min(other.y1),
        }
    }

    /// Whether it has no pixels.
    const fn is_empty(self) -> bool {
        self.x0 >= self.x1 || self.y0 >= self.y1
    }
}

/// Where a buffer is drawn: its top-left pixel at screen `(x, y)`, each of
/// its pixels `scale × scale` screen pixels.
#[derive(Copy, Clone, Debug)]
struct Place {
    x: i32,
    y: i32,
    scale: i32,
}

impl Place {
    /// The screen's own buffer: from the top-left, unscaled.
    const ORIGIN: Self = Self {
        x: 0,
        y: 0,
        scale: 1,
    };

    /// Where the screen's own buffer is drawn: from the top-left, moved by
    /// its [shake](GlyphBuffer::shake).
    fn of(buf: &GlyphBuffer) -> Self {
        let (dx, dy) = buf.shake();
        Self {
            x: offset(i64::from(dx)),
            y: offset(i64::from(dy)),
            ..Self::ORIGIN
        }
    }

    /// The screen pixels of buffer pixels `r`.
    fn screen(self, r: PxRect) -> Clip {
        let x0 = self.x + r.x * self.scale;
        let y0 = self.y + r.y * self.scale;
        Clip {
            x0,
            y0,
            x1: x0 + r.w * self.scale,
            y1: y0 + r.h * self.scale,
        }
    }
}

/// How far a buffer's cell, drawn at some scale, may reach on the screen:
/// its size, or its glyph's if that is bigger, and a pixel all round for
/// the glyph's white edge.
#[derive(Copy, Clone)]
struct Reach {
    /// A cell's size on the screen.
    cell_w: i32,
    cell_h: i32,
    /// How far right of and below its top-left a cell draws, edge and all.
    right: i32,
    below: i32,
}

impl Reach {
    fn of(buf: &GlyphBuffer, font: &Font<'_>, scale: i32) -> Self {
        let spec = buf.spec();
        let (cell_w, cell_h) = (
            i32::from(spec.cell_w) * scale,
            i32::from(spec.cell_h) * scale,
        );
        Self {
            cell_w,
            cell_h,
            right: cell_w.max(8 * scale) + 1,
            below: cell_h.max(font.height(scale)).saturating_add(1),
        }
    }

    /// The screen pixels cell `(x, y)` may draw on, at `at`.
    fn around(self, at: Place, x: i32, y: i32) -> Clip {
        let (x0, y0) = (at.x + x * self.cell_w, at.y + y * self.cell_h);
        Clip {
            x0: x0 - 1,
            y0: y0 - 1,
            x1: x0.saturating_add(self.right),
            y1: y0.saturating_add(self.below),
        }
    }

    /// The cells, of `count` along a line from `origin` in steps of
    /// `size`, that may draw on pixels `lo..hi` of that line, reaching
    /// `reach` past their start.
    fn span(lo: i32, hi: i32, origin: i32, size: i32, reach: i32, count: u16) -> Range<i32> {
        if size <= 0 {
            return 0..0;
        }
        let first = (lo - origin).saturating_sub(reach).div_euclid(size);
        let end = (hi - origin).saturating_add(size).div_euclid(size);
        first.max(0)..end.min(i32::from(count))
    }
}

/// A frame and the part of it that may be drawn on.
struct Target<'f> {
    frame: &'f mut Frame,
    clip: Clip,
}

/// What a run of pixels does to the frame.
#[derive(Copy, Clone)]
enum Pen {
    /// Paints them in the shade's pattern.
    Paint(Shade),
    /// Flips them.
    Flip,
}

impl Pen {
    /// Paints white.
    const WHITE: Self = Self::Paint(WHITE);

    /// Paints grey.
    const GREY: Self = Self::Paint(GREY);

    /// Byte `byte` with this pen applied to the pixels `mask` selects, on
    /// screen row `y`.
    const fn apply(self, byte: u8, mask: u8, y: i32) -> u8 {
        match self {
            // The pattern's bits where `mask` is set, the frame's elsewhere.
            Pen::Paint(shade) => byte ^ ((byte ^ shade.row(y)) & mask),
            Pen::Flip => byte ^ mask,
        }
    }
}

impl Target<'_> {
    /// The pixels of a run from `x` (as [`run`](Self::run) takes it) if they
    /// are one whole byte of the frame inside the clip: a glyph's row at a
    /// whole cell, written straight.
    #[allow(clippy::cast_possible_truncation)] // a byte's bits
    fn whole_byte(&self, x: i32, bits: u64) -> Option<u8> {
        let one_byte = x.trailing_zeros() >= 3 && bits << 8 == 0;
        let inside = x >= self.clip.x0 && x + 8 <= self.clip.x1;
        (one_byte && inside).then_some((bits >> 56) as u8)
    }

    /// Applies `pen` to the pixels of screen row `y` from `x` on that
    /// `bits` selects (its highest bit is pixel `x`), inside the clip.
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_possible_wrap
    )] // a byte's bits; offsets 0..=64; screen bytes
    fn run(&mut self, y: i32, x: i32, bits: u64, pen: Pen) {
        let clip = self.clip;
        if bits == 0 || y < clip.y0 || y >= clip.y1 {
            return;
        }
        if let Some(mask) = self.whole_byte(x, bits) {
            let byte = &mut self.frame[byte_index(x, y)];
            *byte = pen.apply(*byte, mask, y);
            return;
        }
        let (lo, hi) = (x.max(clip.x0), x.saturating_add(64).min(clip.x1));
        if lo >= hi {
            return;
        }
        // Only the bits of pixels `lo..hi`.
        let left = u64::MAX >> (lo - x);
        let right = u64::MAX.checked_shr((hi - x) as u32).unwrap_or(0);
        let bits = bits & left & !right;
        let row = y as usize * ROW_BYTES;
        for column in (lo >> 3)..=((hi - 1) >> 3) {
            // The bits of the byte's 8 pixels, whose first lies `shift`
            // pixels right of `x` (7 left of it at most).
            let shift = column * 8 - x;
            let mask = if shift >= 0 {
                (bits << shift >> 56) as u8
            } else {
                (bits >> 56 >> -shift) as u8
            };
            let byte = &mut self.frame[row + column as usize];
            *byte = pen.apply(*byte, mask, y);
        }
    }

    /// Applies `pen` to every pixel of `rect` inside the clip: the bytes
    /// at its ends in part, those between whole.
    #[allow(clippy::cast_sign_loss)] // screen bytes
    fn fill(&mut self, rect: Clip, pen: Pen) {
        let r = rect.within(self.clip);
        if r.is_empty() {
            return;
        }
        let (first, last) = ((r.x0 >> 3) as usize, ((r.x1 - 1) >> 3) as usize);
        let left = u8::MAX >> (r.x0 & 7);
        let right = u8::MAX << (7 - ((r.x1 - 1) & 7));
        let rows = &mut self.frame[r.y0 as usize * ROW_BYTES..r.y1 as usize * ROW_BYTES];
        for (y, row) in (r.y0..).zip(rows.as_chunks_mut::<ROW_BYTES>().0) {
            if first == last {
                row[first] = pen.apply(row[first], left & right, y);
                continue;
            }
            row[first] = pen.apply(row[first], left, y);
            let whole = &mut row[first + 1..last];
            match pen {
                Pen::Paint(shade) => whole.fill(shade.row(y)),
                Pen::Flip => whole.iter_mut().for_each(|byte| *byte = !*byte),
            }
            row[last] = pen.apply(row[last], right, y);
        }
    }
}

/// Byte `byte` of the frame with the pixels `drawn` selects drawn white
/// where `white` has them, black elsewhere, as `blend` says: all of them
/// laid over, only the white ones added, only the black ones multiplied.
const fn meet(byte: u8, white: u8, drawn: u8, blend: Blend) -> u8 {
    match blend {
        Blend::Add => byte | (white & drawn),
        Blend::Multiply => byte & (white | !drawn),
        Blend::Alpha => byte ^ ((byte ^ white) & drawn),
    }
}

impl Target<'_> {
    /// Draws `shade` on the pixels of `rect` inside the clip that a
    /// sprite of opacity `alpha` shows ([`shows`]), meeting the frame as
    /// `blend` says ([`meet`]): a rectangle at an opacity or a blend, a
    /// byte at a time.
    #[allow(clippy::cast_sign_loss)] // screen bytes
    fn fill_as(&mut self, rect: Clip, shade: Shade, (alpha, blend): (u8, Blend)) {
        let r = rect.within(self.clip);
        if r.is_empty() || alpha == 0 {
            return;
        }
        let (first, last) = ((r.x0 >> 3) as usize, ((r.x1 - 1) >> 3) as usize);
        let left = u8::MAX >> (r.x0 & 7);
        let right = u8::MAX << (7 - ((r.x1 - 1) & 7));
        let rows = &mut self.frame[r.y0 as usize * ROW_BYTES..r.y1 as usize * ROW_BYTES];
        for (y, row) in (r.y0..).zip(rows.as_chunks_mut::<ROW_BYTES>().0) {
            let (shown, white) = (shows_byte(alpha, y), shade.row(y));
            for (column, byte) in row.iter_mut().enumerate().take(last + 1).skip(first) {
                let mut drawn = shown;
                if column == first {
                    drawn &= left;
                }
                if column == last {
                    drawn &= right;
                }
                *byte = meet(*byte, white, drawn, blend);
            }
        }
    }

    /// Applies `pen` to the pixels of the clip a sprite of opacity `alpha`
    /// shows ([`shows`]): a veil, dithered in the Bayer order. None at
    /// alpha 0, all at 255.
    #[allow(clippy::cast_sign_loss)] // screen bytes
    fn dither(&mut self, pen: Pen, alpha: u8) {
        let r = self.clip;
        if r.is_empty() || alpha == 0 {
            return;
        }
        let (first, last) = ((r.x0 >> 3) as usize, ((r.x1 - 1) >> 3) as usize);
        let left = u8::MAX >> (r.x0 & 7);
        let right = u8::MAX << (7 - ((r.x1 - 1) & 7));
        let rows = &mut self.frame[r.y0 as usize * ROW_BYTES..r.y1 as usize * ROW_BYTES];
        for (y, row) in (r.y0..).zip(rows.as_chunks_mut::<ROW_BYTES>().0) {
            let shown = shows_byte(alpha, y);
            for (column, byte) in row.iter_mut().enumerate().take(last + 1).skip(first) {
                let mut mask = shown;
                if column == first {
                    mask &= left;
                }
                if column == last {
                    mask &= right;
                }
                *byte = pen.apply(*byte, mask, y);
            }
        }
    }
}

/// Draws `buf`'s cells and items at `at` into `target`: cell backgrounds
/// (never a see-through cell's), `Under` items, the white edges of
/// edged glyphs, the glyphs, `Over` items, the flipping rectangles. Only
/// the cells that may reach into the clip are visited.
fn draw_layers<I: Images, S: Shades>(
    target: &mut Target<'_>,
    buf: &GlyphBuffer,
    at: Place,
    look: &Look<'_, I, S>,
    mark: &mut impl FnMut(Phase),
) {
    let (font, shades) = (look.font, look.shades);
    let reach = Reach::of(buf, font, at.scale);
    let clip = target.clip;
    let columns = Reach::span(
        clip.x0,
        clip.x1,
        at.x,
        reach.cell_w,
        reach.right,
        buf.width(),
    );
    let rows = Reach::span(
        clip.y0,
        clip.y1,
        at.y,
        reach.cell_h,
        reach.below,
        buf.height(),
    );
    // Cells `x0..x1` of row `y`, on the screen.
    let span = |x0: i32, x1: i32, y: i32| Clip {
        x0: at.x + x0 * reach.cell_w,
        y0: at.y + y * reach.cell_h,
        x1: at.x + x1 * reach.cell_w,
        y1: at.y + (y + 1) * reach.cell_h,
    };
    let (columns, rows) = (&columns, &rows);
    // Each cell but a space with its top-left on the screen and where it
    // is.
    let cells = || {
        rows.clone().flat_map(move |y| {
            columns.clone().filter_map(move |x| {
                let top_left = (at.x + x * reach.cell_w, at.y + y * reach.cell_h);
                let cell = buf.get(x, y).filter(|c| c.glyph != ' ')?;
                Some((top_left, (x, y), cell))
            })
        })
    };
    let mut grounds = Remembered::new(|rgb| shades.ground(rgb));
    // Neighbouring backgrounds of one shade are filled as one rectangle.
    for y in rows.clone() {
        let mut from = (columns.start, None);
        for x in columns.start..=columns.end {
            let cell = (x < columns.end).then(|| buf.get(x, y)).flatten();
            let shade = cell.filter(|c| !c.see_through).map(|c| grounds.of(c.bg));
            if shade != from.1 {
                if let Some(shade) = from.1 {
                    target.fill(span(from.0, x, y), Pen::Paint(shade));
                }
                from = (x, shade);
            }
        }
    }
    mark(Phase::Backgrounds);
    draw_items(target, buf, Layer::Under, at, look);
    mark(Phase::Under);
    let mut glyphs = Remembered::new(|rgb| shades.glyph(rgb));
    for (top_left, (x, y), cell) in cells() {
        if glyphs.of(cell.fg).edged
            && let Some(rows) = font.cell_rows(buf, x, y)
        {
            draw_glyph(target, rows, top_left, at.scale, Glyph::Edge);
        }
    }
    mark(Phase::Edges);
    for (top_left, (x, y), cell) in cells() {
        if let Some(rows) = font.cell_rows(buf, x, y) {
            let shade = Glyph::Paint(glyphs.of(cell.fg));
            draw_glyph(target, rows, top_left, at.scale, shade);
        }
    }
    mark(Phase::Glyphs);
    draw_items(target, buf, Layer::Over, at, look);
    mark(Phase::Over);
    for item in buf.items() {
        if let Item::Rect(o) = item
            && shades.shape(o.color).flips
        {
            target.fill(at.screen(o.rect), Pen::Flip);
        }
    }
    mark(Phase::Invert);
}

/// A colour's shade, remembering the last colour asked: neighbouring
/// cells mostly share their colours.
struct Remembered<F> {
    last: Option<(Rgb, Shade)>,
    shade: F,
}

impl<F: Fn(Rgb) -> Shade> Remembered<F> {
    const fn new(shade: F) -> Self {
        Self { last: None, shade }
    }

    /// The shade `rgb` is drawn in.
    fn of(&mut self, rgb: Rgb) -> Shade {
        match self.last {
            Some((last, shade)) if last == rgb => shade,
            _ => {
                let shade = (self.shade)(rgb);
                self.last = Some((rgb, shade));
                shade
            }
        }
    }
}

/// Draws `buf`'s items of `layer` in order, but for the flipping
/// rectangles, which are drawn last.
fn draw_items<I: Images, S: Shades>(
    target: &mut Target<'_>,
    buf: &GlyphBuffer,
    layer: Layer,
    at: Place,
    look: &Look<'_, I, S>,
) {
    for item in buf.items().iter().filter(|item| item.layer() == layer) {
        match item {
            Item::Rect(o) => {
                let shade = look.shades.shape(o.color);
                if shade.flips {
                    continue;
                }
                let rect = at.screen(o.rect);
                if o.opacity == u8::MAX && o.blend == Blend::Alpha {
                    target.fill(rect, Pen::Paint(shade));
                } else {
                    target.fill_as(rect, shade, (o.opacity, o.blend));
                }
            }
            // A half-step nine-slice's part, laid out in screen pixels.
            Item::Sprite(s) if s.band.is_some() => {
                let unscaled = Place { scale: 1, ..at };
                for part in s.on_screen(u32::try_from(at.scale).unwrap_or(1)) {
                    draw_sprite(target, &part, unscaled, look);
                }
            }
            Item::Sprite(s) => draw_sprite(target, s, at, look),
            Item::Painted(p) => draw_painted(target, p, at, look),
            Item::Gizmo(g) => {
                let pen = Pen::Paint(look.shades.shape(g.color));
                g.for_each_run(|y, x0, x1| {
                    target.fill(at.screen(Rect::new(x0, y, x1 - x0, 1)), pen);
                });
            }
        }
    }
}

/// What part of a glyph is drawn.
#[derive(Copy, Clone)]
enum Glyph {
    /// The glyph's pixels in this shade.
    Paint(Shade),
    /// White around it, one screen pixel wide all round (corners too).
    Edge,
}

/// Draws a glyph's pixel `rows` in `part` with its cell's top-left at
/// screen `(left, top)`, each of its pixels `scale` screen pixels big.
#[allow(clippy::cast_possible_truncation, clippy::cast_possible_wrap)] // a glyph's rows
#[allow(clippy::cast_sign_loss)] // checked to be a row first
fn draw_glyph(
    target: &mut Target<'_>,
    rows: &[u8],
    (left, top): (i32, i32),
    scale: i32,
    part: Glyph,
) {
    match part {
        Glyph::Paint(shade) => {
            let mut y = top;
            for &byte in rows {
                let bits = widen(byte, scale);
                for _ in 0..scale {
                    target.run(y, left, bits, Pen::Paint(shade));
                    y += 1;
                }
            }
        }
        Glyph::Edge => {
            let height = rows.len() as i32 * scale;
            // The glyph's pixels on screen row `top + dy`, from `left`.
            let row = |dy: i32| {
                if (0..height).contains(&dy) {
                    widen(rows[(dy / scale) as usize], scale)
                } else {
                    0
                }
            };
            for dy in -1..=height {
                // From one pixel left of the cell.
                let near = (row(dy - 1) | row(dy) | row(dy + 1)) >> 1;
                let edge = near | near << 1 | near >> 1;
                target.run(top + dy, left - 1, edge, Pen::WHITE);
            }
        }
    }
}

/// `byte`'s eight pixels each `scale` (1 to 8) pixels wide, from the
/// highest bit down.
#[allow(clippy::cast_sign_loss)] // 1 to 8
fn widen(byte: u8, scale: i32) -> u64 {
    if scale == 1 {
        return u64::from(byte) << 56;
    }
    let scale = scale as u32;
    let block = u64::MAX >> (64 - scale);
    let mut out = 0u64;
    for i in 0..8 {
        if byte >> (7 - i) & 1 == 1 {
            out |= block << (64 - scale * (i + 1));
        }
    }
    out
}

/// The Bayer 4 × 4 order a sprite's pixels fade out in, as its opacity
/// falls: Bayer's order, as the one-bit shades of ADR-0026 use. A
/// dissolve takes a frame's cells in the same order
/// ([`TransitionLook::Dissolve`](crate::frame::transition::TransitionLook::Dissolve)).
pub(crate) const BAYER: [[u32; 4]; 4] =
    [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];

/// Whether a pixel of a sprite of `opacity` is drawn at screen `(x, y)`:
/// all of them at 255, none at 0, an even dither between.
#[allow(clippy::cast_sign_loss)] // 0..4
fn shows(opacity: u8, x: i32, y: i32) -> bool {
    let rank = BAYER[(y & 3) as usize][(x & 3) as usize];
    u32::from(opacity) * 16 > rank * 255 + 127
}

/// The pixels of screen row `y` a sprite of `opacity` shows ([`shows`]),
/// in a byte of a [`Frame`]: like a pattern, the same all along the row.
fn shows_byte(opacity: u8, y: i32) -> u8 {
    (0..8)
        .filter(|&x| shows(opacity, x, y))
        .fold(0, |byte, x| byte + (0x80 >> x))
}

/// The highest `n` bits of a byte (none for `n` ≤ 0, all for `n` ≥ 8).
#[allow(clippy::cast_possible_truncation)] // the low byte
fn ones(n: i32) -> u8 {
    (0xff00u16 >> n.clamp(0, 8)) as u8
}

/// Of the eight columns from `u` on of a picture `width` wide, those left
/// of its right edge, as a byte. (A sprite shown pixel for pixel shows
/// none left of its left edge, [`Columns::of`].)
fn on_picture(u: i32, width: u16) -> u8 {
    ones(i32::from(width) - u)
}

/// The eight pixels from column `u` on of a picture's row `row`, its
/// highest bit column `u`; a column past either end is 0.
#[allow(clippy::cast_possible_truncation)] // the high byte
fn byte_at(row: &[u8], u: i32) -> u8 {
    let get = |i: i32| {
        usize::try_from(i)
            .ok()
            .and_then(|i| row.get(i))
            .map_or(0, |&byte| byte)
    };
    let pair = u16::from_be_bytes([get(u >> 3), get((u >> 3) + 1)]);
    (pair << (u & 7) >> 8) as u8
}

/// Whether a painted pixel of alpha `alpha` is drawn: from half opaque up,
/// as a one-bit picture's bake cuts by default.
pub(crate) const fn alpha_drawn(alpha: u8) -> bool {
    alpha >= 128
}

/// `light` made darker by `brightness` (255 = as it is, 0 = black), in
/// integers rounded to the nearest.
pub(crate) fn darken(light: u8, brightness: u8) -> u8 {
    let product = (u32::from(light) * u32::from(brightness) + 127) / 255;
    u8::try_from(product).unwrap_or(u8::MAX)
}

/// The eight pixels of a frame byte on screen row `y` (a byte's first
/// pixel is always at a multiple of 8 across) whose brightnesses are
/// `light` (0 black to 255 white, the first the leftmost), dithered as
/// ADR-0078 says: pixel `i` is white where `4 × BAYER[y % 8][i] + 2 ≥ 255 −
/// light[i]` ([`shuyi_assets::onebit::BAYER`]), the Bayer dither of
/// `shuyi bake` at the screen's pixels. Its highest bit is the leftmost
/// pixel, a set bit white. Integers only: the same on every platform.
#[allow(clippy::cast_sign_loss)] // 0..8
pub fn dither_row(light: [u8; 8], y: i32) -> u8 {
    let order = &shuyi_assets::onebit::BAYER[(y & 7) as usize];
    let mut byte = 0;
    for (i, (&level, &rank)) in light.iter().zip(order).enumerate() {
        if u16::from(rank) * 4 + 2 >= u16::from(u8::MAX - level) {
            byte |= 0x80 >> i;
        }
    }
    byte
}

/// Where and how a picture is drawn: a sprite's placing, or a painted
/// picture's (unmirrored, solid, in its own colours).
#[derive(Copy, Clone)]
struct Placed {
    src: PxRect,
    dest: PxRect,
    flip_x: bool,
    opacity: u8,
    brightness: u8,
    paint: Paint,
    blend: Blend,
}

impl Placed {
    const fn of_sprite(s: &Sprite) -> Self {
        Self {
            src: s.src,
            dest: s.dest,
            flip_x: s.flip_x,
            opacity: s.opacity,
            brightness: s.brightness,
            paint: s.paint,
            blend: s.blend,
        }
    }

    const fn of_painted(p: &PaintedSprite) -> Self {
        Self {
            src: p.src,
            dest: p.dest,
            flip_x: false,
            opacity: u8::MAX,
            brightness: p.brightness,
            paint: Paint::Image,
            blend: Blend::Alpha,
        }
    }
}

/// One row of a sprite's picture: its pixels and its mask (`None`: all
/// drawn).
#[derive(Copy, Clone)]
struct PictureRow<'a> {
    data: &'a [u8],
    mask: Option<&'a [u8]>,
    width: u16,
}

/// Which picture column each shown screen column of a sprite takes.
// The table is on the stack, built once a sprite: nothing here allocates.
#[allow(clippy::large_enum_variant)]
enum Columns {
    /// Pixel for pixel: screen column `x` takes picture column `k + x`,
    /// or `k − x` if `flipped`.
    Run { k: i32, flipped: bool },
    /// Screen column `x0 + i` takes picture column `table[i]`; one of the
    /// picture's width or more is off it.
    Table {
        x0: i32,
        table: [u16; WIDTH as usize],
    },
}

impl Columns {
    /// The columns of `sprite`'s screen columns `shown`, drawn at `at`
    /// from a picture `width` wide standing for one `source_width` wide
    /// ([`Image`]'s source size): each takes the picture column under its
    /// centre ([`Image::sample`]).
    fn of_sprite(
        sprite: &Placed,
        (width, source_width): (u16, u16),
        at: Place,
        shown: Clip,
    ) -> Option<Self> {
        let (src, dest) = (sprite.src, sprite.dest);
        let (src_w, dest_w) = (i64::from(src.w), i64::from(dest.w));
        let column = |x: i32| {
            let mut dx = i64::from((x - at.x).div_euclid(at.scale)) - i64::from(dest.x);
            if sprite.flip_x {
                dx = dest_w - 1 - dx;
            }
            Image::sample(dx, src.x.into(), src_w, dest_w, width, source_width)
        };
        // Shown columns lie in `dest`, so from a `src` column of 0 or
        // more every sample divides a sum of 0 or more: a floor.
        let steady = at.scale == 1 && src.x >= 0;
        Self::of(shown.x0..shown.x1, steady, sprite.flip_x, width, column)
    }

    /// The picture column screen column `x` (a shown one) takes, if it is
    /// on a picture `width` wide.
    #[allow(clippy::cast_sign_loss)] // `x` from `x0` on
    fn column(&self, x: i32, width: u16) -> Option<u16> {
        let u = match *self {
            Self::Run { k, flipped } => {
                let u = if flipped { k - x } else { k + x };
                u16::try_from(u).ok()?
            }
            Self::Table { x0, ref table } => table[(x - x0) as usize],
        };
        (u < width).then_some(u)
    }

    /// The columns of screen columns `shown` (on the screen, at least
    /// one), screen column `x` taking picture column `column(x)` of a
    /// picture `width` wide; `None` if none is on the picture.
    ///
    /// If `steady`, each screen column is a point of the sampling of its
    /// own (scale 1) and each column the floor of a straight line's value
    /// (no rounding towards 0 of one below 0). Then, if the first and the
    /// last shown column are as far apart in the picture as on the
    /// screen, the sprite is pixel for pixel all along: the floor of a
    /// line steps by the whole numbers on either side of its slope, so
    /// either by 0 or 1 each, or by 1 or more, and steps that add up to as
    /// many as there are must each be 1. Otherwise a step of 0 and one of
    /// 2 can add up as two of 1: at a bigger scale, or where rounding
    /// towards 0 makes columns −0.5 and 0.5 both 0.
    #[allow(clippy::cast_sign_loss)] // `x` from `x0` on
    fn of(
        shown: Range<i32>,
        steady: bool,
        flipped: bool,
        width: u16,
        column: impl Fn(i32) -> i64,
    ) -> Option<Self> {
        let (first, last) = (column(shown.start), column(shown.end - 1));
        let span = if flipped { first - last } else { last - first };
        if steady && span == i64::from(shown.end - shown.start - 1) {
            if first.max(last) < 0 || first.min(last) >= i64::from(width) {
                return None;
            }
            // On the picture, so less than its width plus the screen's.
            let first = i32::try_from(first).ok()?;
            let k = if flipped {
                first + shown.start
            } else {
                first - shown.start
            };
            return Some(Self::Run { k, flipped });
        }
        let mut table = [u16::MAX; WIDTH as usize];
        for (x, u) in shown.clone().zip(&mut table) {
            *u = u16::try_from(column(x)).unwrap_or(u16::MAX);
        }
        Some(Self::Table {
            x0: shown.start,
            table,
        })
    }

    /// The pixels of `row` that screen columns `x..x + 8` take, `lanes`
    /// of them (a byte, its highest bit `x`) shown: whether each is white,
    /// and whether it is drawn.
    #[allow(clippy::cast_sign_loss)] // `lanes` are shown columns
    fn bits(&self, row: PictureRow<'_>, x: i32, lanes: u8) -> (u8, u8) {
        let PictureRow { data, mask, width } = row;
        match *self {
            Self::Run { k, flipped } => {
                // The lowest of the eight picture columns.
                let u = if flipped { k - x - 7 } else { k + x };
                let white = byte_at(data, u);
                let drawn = on_picture(u, width) & mask.map_or(u8::MAX, |mask| byte_at(mask, u));
                if flipped {
                    (white.reverse_bits(), drawn.reverse_bits())
                } else {
                    (white, drawn)
                }
            }
            Self::Table { x0, ref table } => {
                let (mut white, mut drawn) = (0, 0);
                for i in 0..8 {
                    let bit = 0x80 >> i;
                    if lanes & bit == 0 {
                        continue;
                    }
                    let u = table[(x + i - x0) as usize];
                    if u >= width {
                        continue;
                    }
                    let (at, shift) = (usize::from(u >> 3), 7 - (u & 7));
                    if mask.is_none_or(|mask| mask[at] >> shift & 1 == 1) {
                        drawn |= bit;
                    }
                    if data[at] >> shift & 1 == 1 {
                        white |= bit;
                    }
                }
                (white, drawn)
            }
        }
    }
}

/// Draws the visible part of `sprite` at `at`: each screen pixel takes
/// the picture's pixel under its centre, as nearest sampling does
/// ([`Image::sample`]), coloured as its paint says. Without an image it is
/// a grey rectangle.
///
/// A byte of the frame at a time: which picture column each
/// screen column takes is worked out once for the sprite ([`Columns`]),
/// and the opacity's, brightness's and paint's pixels are patterns, a
/// byte a row. A sprite shown pixel for pixel takes a row's eight pixels
/// from the picture's in one shift.
fn draw_sprite<I: Images, S: Shades>(
    target: &mut Target<'_>,
    sprite: &Sprite,
    at: Place,
    look: &Look<'_, I, S>,
) {
    if !drawn_in_one_bit(sprite) {
        return;
    }
    let shown = at.screen(sprite.clip).within(target.clip);
    if shown.is_empty() {
        return;
    }
    let Some(image) = look.images.image(sprite.image) else {
        target.fill(shown, Pen::GREY);
        return;
    };
    let placed = Placed::of_sprite(sprite);
    draw_one_bit(target, &placed, &image, at, look.shades, shown);
}

/// Whether a one-bit frame draws `sprite`: not one drawn inside or on
/// the edge of a mask, which have no one-bit picture. One that makes a
/// mask is drawn as any sprite is.
const fn drawn_in_one_bit(sprite: &Sprite) -> bool {
    matches!(sprite.masking, Masking::Free | Masking::Marks(_))
}

/// Draws a painted picture's item at `at` from the frame's table
/// (ADR-0078): a one-bit picture as a one-bit sprite of the same pixels,
/// an RGBA or indexed one dithered ([`draw_dithered`]); a grey rectangle
/// if the table lacks it.
fn draw_painted<I: Images, S: Shades>(
    target: &mut Target<'_>,
    painted: &PaintedSprite,
    at: Place,
    look: &Look<'_, I, S>,
) {
    let shown = at.screen(painted.clip).within(target.clip);
    if shown.is_empty() {
        return;
    }
    let Some(picture) = look.pictures.get(painted.picture) else {
        target.fill(shown, Pen::GREY);
        return;
    };
    let placed = Placed::of_painted(painted);
    let (width, height) = picture.size();
    match picture.kind() {
        PaintedKind::OneBit => {
            if let Some(image) = Image::new(width, height, picture.pixels(), picture.mask()) {
                draw_one_bit(target, &placed, &image, at, look.shades, shown);
            }
        }
        PaintedKind::Rgba | PaintedKind::Indexed => {
            draw_dithered(target, &placed, picture, at, shown);
        }
    }
}

/// Draws the screen pixels `shown` of an RGBA or indexed `picture` placed
/// as `placed` at `at`, dithered (ADR-0078): each takes the picture's
/// pixel under its centre, as a sprite's do; one less than half opaque
/// isn't drawn; the others' brightnesses, darkened by the item's, become
/// black and white a frame byte at a time ([`dither_row`]).
#[allow(clippy::cast_sign_loss)] // on the screen
fn draw_dithered(
    target: &mut Target<'_>,
    placed: &Placed,
    picture: &Painted,
    at: Place,
    shown: Clip,
) {
    let (width, height) = picture.size();
    let Some(columns) = Columns::of_sprite(placed, (width, width), at, shown) else {
        return;
    };
    // An indexed picture's colours' brightnesses, worked out once.
    let mut palette = [0u8; 256];
    for (light, c) in palette.iter_mut().zip(picture.palette()) {
        *light = brightness([c.r, c.g, c.b, u8::MAX]);
    }
    let (stride, pixels) = (picture.stride(), picture.pixels());
    let indexed = picture.kind() == PaintedKind::Indexed;
    let light = |u: u16, v: u16| {
        if indexed {
            let index = pixels[usize::from(v) * stride + usize::from(u)];
            return Some(palette[usize::from(index)]);
        }
        let rgba = picture.rgba_at(u, v);
        alpha_drawn(rgba[3]).then(|| brightness(rgba))
    };
    let (src, dest) = (placed.src, placed.dest);
    for y in shown.y0..shown.y1 {
        let dy = i64::from((y - at.y).div_euclid(at.scale)) - i64::from(dest.y);
        let v = Image::sample(
            dy,
            src.y.into(),
            src.h.into(),
            dest.h.into(),
            height,
            height,
        );
        let Some(v) = u16::try_from(v).ok().filter(|&v| v < height) else {
            continue;
        };
        let line = &mut target.frame[y as usize * ROW_BYTES..][..ROW_BYTES];
        for x in ((shown.x0 & !7)..shown.x1).step_by(8) {
            let lanes = ones(shown.x1 - x) & !ones(shown.x0 - x);
            let (mut levels, mut drawn) = ([0u8; 8], 0u8);
            for (i, level) in (0..8).zip(&mut levels) {
                let bit = 0x80 >> i;
                let pixel = (lanes & bit != 0)
                    .then(|| columns.column(x + i, width))
                    .flatten()
                    .and_then(|u| light(u, v));
                if let Some(pixel) = pixel {
                    *level = darken(pixel, placed.brightness);
                    drawn |= bit;
                }
            }
            let byte = &mut line[(x >> 3) as usize];
            *byte ^= (*byte ^ dither_row(levels, y)) & drawn;
        }
    }
}

/// Draws the screen pixels `shown` of one-bit `image` placed as `sprite`
/// at `at` (the body of [`draw_sprite`]), a solid paint in its shade from
/// `shades`, a tinted one as the image's own pixels, meeting the frame as
/// its blend says ([`meet`]).
#[allow(clippy::cast_sign_loss)] // on the screen
fn draw_one_bit(
    target: &mut Target<'_>,
    sprite: &Placed,
    image: &Image<'_>,
    at: Place,
    shades: &impl Shades,
    shown: Clip,
) {
    let size = (image.width, image.source_width);
    let Some(columns) = Columns::of_sprite(sprite, size, at, shown) else {
        return;
    };
    let (src, dest) = (sprite.src, sprite.dest);
    let (src_h, dest_h) = (i64::from(src.h), i64::from(dest.h));
    let solid = match sprite.paint {
        Paint::Solid(color) => Some(shades.shape(color)),
        Paint::Image | Paint::Dimmed | Paint::Shaded(_) | Paint::Tinted(_) => None,
    };
    let opacity = [0, 1, 2, 3].map(|y| shows_byte(sprite.opacity, y));
    let brightness = [0, 1, 2, 3].map(|y| shows_byte(sprite.brightness, y));
    let stride = Image::stride(image.width);
    for y in shown.y0..shown.y1 {
        let dy = i64::from((y - at.y).div_euclid(at.scale)) - i64::from(dest.y);
        let v = Image::sample(
            dy,
            src.y.into(),
            src_h,
            dest_h,
            image.height,
            image.source_height,
        );
        let Some(v) = usize::try_from(v)
            .ok()
            .filter(|&v| v < usize::from(image.height))
        else {
            continue;
        };
        let start = v * stride;
        let row = PictureRow {
            data: &image.data[start..start + stride],
            mask: image.mask.map(|mask| &mask[start..start + stride]),
            width: image.width,
        };
        let (showing, light) = (opacity[(y & 3) as usize], brightness[(y & 3) as usize]);
        let line = &mut target.frame[y as usize * ROW_BYTES..][..ROW_BYTES];
        for x in ((shown.x0 & !7)..shown.x1).step_by(8) {
            let lanes = ones(shown.x1 - x) & !ones(shown.x0 - x);
            let (white, drawn) = columns.bits(row, x, lanes);
            let drawn = drawn & lanes & showing;
            // A darkened picture (game ADR-0075): fewer of its white pixels.
            let white = white & light;
            let bits = match (solid, sprite.paint) {
                (Some(shade), _) => shade.row(y),
                // One-bit has no dimming: every other pixel goes white,
                // so a dimmed picture reads as greyed out.
                (None, Paint::Dimmed) => white | GREY.row(y),
                (None, _) => white,
            };
            // The paint's bits where it is drawn, as its blend has them.
            let byte = &mut line[(x >> 3) as usize];
            *byte = meet(*byte, bits, drawn, sprite.blend);
        }
    }
}

#[cfg(test)]
mod painted_tests;
#[cfg(test)]
mod speed_tests;
#[cfg(test)]
pub(crate) mod test_map;
#[cfg(test)]
mod tests;
