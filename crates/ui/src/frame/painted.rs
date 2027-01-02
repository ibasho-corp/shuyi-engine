//! Pictures a skin paints at run time (ADR-0078): a [`Painted`] picture
//! whose pixels the game makes while it runs (a decoded video frame, a
//! software renderer's screen, a plasma), kept between frames in the
//! frame's [`PaintedTable`] and placed with a [`PaintedSprite`].
//!
//! The table lives in the [`GlyphBuffer`] a screen draws into: the
//! game's buffer outlives every frame, so its pictures do too. A skin
//! takes its picture from the table, writes its pixels when they change,
//! and places it:
//!
//! ```
//! use shuyi_ui::frame::painted::{Painted, PaintedId, PaintedSprite};
//! use shuyi_ui::frame::{Cell, GlyphBuffer, Layer, PxRect, Rgb};
//!
//! const PLASMA: PaintedId = PaintedId::new("plasma");
//! let mut buf = GlyphBuffer::new(20, 6, Cell::new(' ', Rgb::new(255, 255, 255), Rgb::new(0, 0, 0)));
//! let picture = buf
//!     .pictures_mut()
//!     .get_or_insert_with(PLASMA, || Painted::rgba(64, 48));
//! for pixel in picture.pixels_mut().chunks_exact_mut(4) {
//!     pixel.copy_from_slice(&[255, 128, 0, 255]);
//! }
//! let whole = PxRect::new(0, 0, 64, 48);
//! buf.add_painted(PaintedSprite::new(PLASMA, whole, PxRect::new(8, 8, 128, 96), Layer::Over));
//! assert_eq!(buf.pictures().get(PLASMA).map(Painted::revision), Some(1));
//! ```
//!
//! Every pixel is written with [`Painted::pixels_mut`] (or the palette
//! with [`Painted::palette_mut`]), which moves the picture's
//! [revision](Painted::revision): `shuyi-app` uploads a picture again only
//! in a frame whose revision moved. Borrow them only in a frame that
//! changes them. To change a part of an RGBA picture, write it with
//! [`Painted::write_rect`]: then only that part is uploaded.
//!
//! A picture that is costly to make carries a **tag** (ADR-0247): a few
//! bytes its maker sets, saying what it was made from, kept beside the
//! pixels and copied wherever the picture is. A skin asks the table for
//! the picture of its inputs with
//! [`PaintedTable::tagged_or_insert_with`], and makes it again only when
//! they changed:
//!
//! ```
//! use shuyi_ui::frame::painted::{Painted, PaintedId, PaintedTable};
//!
//! const MINIMAP: PaintedId = PaintedId::new("minimap");
//! let mut table = PaintedTable::default();
//! let mut made = 0;
//! for rooms_seen in [1_u8, 1, 2] {
//!     table.tagged_or_insert_with(MINIMAP, &[rooms_seen], || {
//!         made += 1;
//!         Painted::rgba(32, 32)
//!     });
//! }
//! assert_eq!(made, 2);
//! assert_eq!(table.get(MINIMAP).map(Painted::tag), Some(&[2][..]));
//! ```
//!
//! [`GlyphBuffer`]: crate::frame::glyph_buffer::GlyphBuffer

use crate::prelude::*;
use alloc::collections::BTreeMap;
use alloc::collections::btree_map::Entry;
use core::fmt;

use shuyi_assets::fnv::Hasher;

use crate::frame::color::Rgb;
use crate::frame::glyph_buffer::{Layer, PxRect, SortKey};

/// How many colours an indexed picture's palette holds.
pub const PALETTE_LEN: usize = 256;

/// The game's name for a painted picture, as an image's path names an
/// image: cheap to copy and compare.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PaintedId(&'static str);

impl PaintedId {
    /// The picture named `name`.
    pub const fn new(name: &'static str) -> Self {
        Self(name)
    }

    /// Its name.
    pub const fn name(self) -> &'static str {
        self.0
    }
}

impl fmt::Display for PaintedId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0)
    }
}

/// What a [`Painted`] picture's bytes are.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum PaintedKind {
    /// Four bytes a pixel, red, green, blue and alpha, row after row.
    Rgba,
    /// A byte a pixel, an index into the picture's palette of
    /// [`PALETTE_LEN`] colours, row after row. Every pixel is opaque.
    Indexed,
    /// A bit a pixel: rows of `ceil(width / 8)` bytes, a byte's highest
    /// bit its leftmost pixel, a set bit white, as
    /// [`onebit::Image`](crate::frame::onebit::Image) has them; with an
    /// optional mask of the same shape, a set bit drawn.
    OneBit,
}

impl PaintedKind {
    /// Its name in a snapshot.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Rgba => "rgba",
            Self::Indexed => "indexed",
            Self::OneBit => "one-bit",
        }
    }

    /// Bytes per row of a picture of this kind `width` pixels wide.
    pub const fn stride(self, width: u16) -> usize {
        match self {
            Self::Rgba => width as usize * 4,
            Self::Indexed => width as usize,
            Self::OneBit => (width as usize).div_ceil(8),
        }
    }
}

/// A picture a skin paints at run time (ADR-0078). Its fields keep their
/// sizes, so they are read and written through methods; the ones that
/// write move its [revision](Self::revision).
///
/// Its [`clone_from`](Clone::clone_from) copies the pixels, palette, mask
/// and tag into its own memory.
///
/// Two pictures are equal when their revisions, looks and
/// [tags](Self::tag) are.
#[non_exhaustive]
pub struct Painted {
    revision: u32,
    width: u16,
    height: u16,
    kind: PaintedKind,
    pixels: Vec<u8>,
    /// [`PALETTE_LEN`] colours for an indexed picture, else none.
    palette: Vec<Rgb>,
    /// A one-bit picture's mask, if it has one.
    mask: Option<Vec<u8>>,
    /// What its maker says it was made from (ADR-0247); empty for none.
    tag: Vec<u8>,
    /// Which parts its last writes wrote. No part of its equality, its
    /// fingerprint or its `Debug` text.
    written: Written,
}

/// Without what was written since when. The revision first, so comparing two
/// pictures stops at it when it differs.
impl PartialEq for Painted {
    fn eq(&self, other: &Self) -> bool {
        self.revision == other.revision && self.same_look(other) && self.tag == other.tag
    }
}

impl Eq for Painted {}

impl Clone for Painted {
    /// What was written since an older revision isn't copied: the copy may
    /// stand in another table, whose old revisions named other pixels.
    fn clone(&self) -> Self {
        let mut copy = Self {
            revision: self.revision,
            width: self.width,
            height: self.height,
            kind: self.kind,
            pixels: self.pixels.clone(),
            palette: self.palette.clone(),
            mask: self.mask.clone(),
            tag: self.tag.clone(),
            written: Written::default(),
        };
        copy.set_revision(self.revision);
        copy
    }

    /// Copies the bytes into its own lists, which keep their memory when
    /// the two are as big. Not skipped when the revisions are equal: each
    /// table counts its own, so an equal revision in two tables doesn't
    /// mean equal pixels.
    fn clone_from(&mut self, source: &Self) {
        self.set_revision(source.revision);
        self.width = source.width;
        self.height = source.height;
        self.kind = source.kind;
        self.pixels.clone_from(&source.pixels);
        self.palette.clone_from(&source.palette);
        self.mask.clone_from(&source.mask);
        self.tag.clone_from(&source.tag);
    }
}

impl Painted {
    /// A picture of `kind`, `width` × `height`, every byte 0.
    fn blank(kind: PaintedKind, width: u16, height: u16) -> Self {
        Self {
            revision: 0,
            width,
            height,
            kind,
            pixels: vec![0; kind.stride(width) * usize::from(height)],
            palette: Vec::new(),
            mask: None,
            tag: Vec::new(),
            written: Written::default(),
        }
    }

    /// An RGBA picture `width` × `height`, every pixel clear.
    pub fn rgba(width: u16, height: u16) -> Self {
        Self::blank(PaintedKind::Rgba, width, height)
    }

    /// An indexed picture `width` × `height`, every pixel index 0, its
    /// palette the first [`PALETTE_LEN`] colours of `palette` and black
    /// for the rest.
    pub fn indexed(width: u16, height: u16, palette: &[Rgb]) -> Self {
        let mut colours = palette
            .iter()
            .copied()
            .take(PALETTE_LEN)
            .collect::<Vec<_>>();
        colours.resize(PALETTE_LEN, Rgb::new(0, 0, 0));
        Self {
            palette: colours,
            ..Self::blank(PaintedKind::Indexed, width, height)
        }
    }

    /// A one-bit picture `width` × `height`, every pixel black, without a
    /// mask (every pixel drawn).
    pub fn one_bit(width: u16, height: u16) -> Self {
        Self::blank(PaintedKind::OneBit, width, height)
    }

    /// The same one-bit picture with a mask, every pixel drawn; any other
    /// picture as it is.
    #[must_use]
    pub fn with_mask(mut self) -> Self {
        if self.kind == PaintedKind::OneBit {
            self.mask = Some(vec![u8::MAX; self.pixels.len()]);
        }
        self
    }

    /// The same picture [tagged](Self::set_tag) `tag`, for the line that
    /// makes it.
    #[must_use]
    pub fn tagged(mut self, tag: &[u8]) -> Self {
        self.set_tag(tag);
        self
    }

    /// Its tag (ADR-0247): the bytes its maker set, saying what it was
    /// made from, and empty when it has none. It is the caller's note, not
    /// part of the look: copied with the picture
    /// ([`clone`](Clone::clone), a blit, a backdrop), and left out of its
    /// [`fingerprint`](Self::fingerprint) and of every snapshot.
    pub fn tag(&self) -> &[u8] {
        &self.tag
    }

    /// Sets its [tag](Self::tag) to a copy of `tag`, of any length; an
    /// empty one takes it off. The revision stays: no pixel changed, so
    /// nothing is uploaded.
    pub fn set_tag(&mut self, tag: &[u8]) {
        self.tag.clear();
        self.tag.extend_from_slice(tag);
    }

    /// Its width and height in pixels.
    pub const fn size(&self) -> (u16, u16) {
        (self.width, self.height)
    }

    /// What its bytes are.
    pub const fn kind(&self) -> PaintedKind {
        self.kind
    }

    /// Bytes per row of its [pixels](Self::pixels) (and mask).
    pub const fn stride(&self) -> usize {
        self.kind.stride(self.width)
    }

    /// How many times its pixels, palette or mask were borrowed for
    /// writing, wrapping: a picture whose revision didn't move since a
    /// frame is that frame's.
    pub const fn revision(&self) -> u32 {
        self.revision
    }

    /// Its bytes, as its [kind](Self::kind) says.
    pub fn pixels(&self) -> &[u8] {
        &self.pixels
    }

    /// Its bytes to write; moves the revision. All of them count as
    /// written: to change a part of an RGBA picture,
    /// [`write_rect`](Self::write_rect) costs a painter less.
    pub fn pixels_mut(&mut self) -> &mut [u8] {
        self.touch();
        &mut self.pixels
    }

    /// Writes `rgba` (four bytes a pixel, row after row, `rect.w` × `rect.h`
    /// of them) over the pixels in `rect`, and moves the revision: a painter
    /// that has the picture from before uploads only what was written since
    /// ([`written_since`](Self::written_since)).
    ///
    /// Answers whether it did. It writes nothing, and moves nothing, in a
    /// picture that isn't [`Rgba`](PaintedKind::Rgba), for an empty `rect`
    /// or one not wholly in the picture, or if `rgba` has another length.
    ///
    /// ```
    /// use shuyi_ui::frame::PxRect;
    /// use shuyi_ui::frame::painted::Painted;
    /// let mut canvas = Painted::rgba(64, 48);
    /// let red = [255, 0, 0, 255].repeat(4);
    /// assert!(canvas.write_rect(PxRect::new(10, 20, 2, 2), &red));
    /// assert_eq!(canvas.rgba_at(11, 21), [255, 0, 0, 255]);
    /// assert_eq!(canvas.written_since(0), Some(PxRect::new(10, 20, 2, 2)));
    /// assert!(!canvas.write_rect(PxRect::new(63, 20, 2, 2), &red));
    /// ```
    pub fn write_rect(&mut self, rect: PxRect, rgba: &[u8]) -> bool {
        let whole = PxRect::new(0, 0, self.width.into(), self.height.into());
        if self.kind != PaintedKind::Rgba || rect.intersect(&whole) != Some(rect) {
            return false;
        }
        // In the picture, so none is negative.
        let px = |v: i32| usize::try_from(v).unwrap_or(0);
        let (left, row) = (px(rect.x) * 4, px(rect.w) * 4);
        if rgba.len() != row * px(rect.h) {
            return false;
        }
        let stride = self.stride();
        let rows = self.pixels.chunks_exact_mut(stride).skip(px(rect.y));
        for (to, from) in rows.zip(rgba.chunks_exact(row)) {
            to[left..left + row].copy_from_slice(from);
        }
        self.revision = self.revision.wrapping_add(1);
        self.written.add(rect, self.revision);
        true
    }

    /// The smallest rectangle around every pixel that may differ from what
    /// this picture was at `revision`, an empty one if none does; `None` if
    /// it can't say, and the whole picture must be taken to differ. What a
    /// painter that has the picture as of `revision` uploads.
    ///
    /// It knows the revisions since the picture was last written other than
    /// with [`write_rect`](Self::write_rect), put in a table or cloned.
    /// After more writes than it tells apart the answer may be larger than
    /// it need be, never smaller.
    pub fn written_since(&self, revision: u32) -> Option<PxRect> {
        self.written.after(revision, self.revision)
    }

    /// An indexed picture's [`PALETTE_LEN`] colours; none for another.
    pub fn palette(&self) -> &[Rgb] {
        &self.palette
    }

    /// An indexed picture's colours to write (none for another); moves the
    /// revision.
    pub fn palette_mut(&mut self) -> &mut [Rgb] {
        self.touch();
        &mut self.palette
    }

    /// A one-bit picture's mask, a set bit drawn, if it has one.
    pub fn mask(&self) -> Option<&[u8]> {
        self.mask.as_deref()
    }

    /// The mask to write, if it has one; then moves the revision.
    pub fn mask_mut(&mut self) -> Option<&mut [u8]> {
        if self.mask.is_some() {
            self.touch();
        }
        self.mask.as_deref_mut()
    }

    /// Takes `tag` for its own unless it has it already (the usual case
    /// of a picture copied in again at every frame).
    fn carry_tag(&mut self, tag: &[u8]) {
        if self.tag != tag {
            self.set_tag(tag);
        }
    }

    /// Moves the revision: all of it may have changed.
    fn touch(&mut self) {
        self.set_revision(self.revision.wrapping_add(1));
    }

    /// Sets the revision, which none before it leads to: every change of it
    /// but [`write_rect`](Self::write_rect)'s comes here.
    fn set_revision(&mut self, revision: u32) {
        self.revision = revision;
        self.written.whole(revision);
    }

    /// Pixel `(x, y)`, which must lie in the picture, as RGBA8: an indexed
    /// one's colour, opaque; a one-bit one white or black, clear where the
    /// mask leaves it out.
    pub fn rgba_at(&self, x: u16, y: u16) -> [u8; 4] {
        let row = usize::from(y) * self.stride();
        match self.kind {
            PaintedKind::Rgba => {
                let at = row + usize::from(x) * 4;
                [
                    self.pixels[at],
                    self.pixels[at + 1],
                    self.pixels[at + 2],
                    self.pixels[at + 3],
                ]
            }
            PaintedKind::Indexed => {
                let c = self.palette[usize::from(self.pixels[row + usize::from(x)])];
                [c.r, c.g, c.b, u8::MAX]
            }
            PaintedKind::OneBit => {
                let (at, shift) = (row + usize::from(x >> 3), 7 - (x & 7));
                let bit = |bytes: &[u8]| bytes[at] >> shift & 1 == 1;
                let white = if bit(&self.pixels) { u8::MAX } else { 0 };
                let drawn = self.mask.as_deref().is_none_or(bit);
                [white, white, white, if drawn { u8::MAX } else { 0 }]
            }
        }
    }

    /// Writes the whole picture as RGBA8, row after row, into `out` (its
    /// old bytes gone): each pixel as [`rgba_at`](Self::rgba_at) has it.
    /// What a painter that draws RGBA uploads; one that only reads them
    /// asks [`rgba_bytes`](Self::rgba_bytes), which copies no RGBA picture.
    pub fn rgba_into(&self, out: &mut Vec<u8>) {
        if self.kind == PaintedKind::Rgba {
            out.clone_from(&self.pixels);
            return;
        }
        // Every byte is written below: the old ones needn't be cleared.
        out.resize(
            PaintedKind::Rgba.stride(self.width) * usize::from(self.height),
            0,
        );
        if self.kind == PaintedKind::Indexed {
            self.indexed_into(out);
        } else {
            self.one_bit_into(out);
        }
    }

    /// An indexed picture's pixels through its palette, over all of `out`.
    fn indexed_into(&self, out: &mut [u8]) {
        let mut colours = [[0, 0, 0, u8::MAX]; PALETTE_LEN];
        for (to, c) in colours.iter_mut().zip(&self.palette) {
            *to = [c.r, c.g, c.b, u8::MAX];
        }
        for (to, &index) in out.as_chunks_mut().0.iter_mut().zip(&self.pixels) {
            *to = colours[usize::from(index)];
        }
    }

    /// A one-bit picture's pixels, a byte of them at a time, over all of
    /// `out`.
    fn one_bit_into(&self, out: &mut [u8]) {
        let (stride, row) = (self.stride(), PaintedKind::Rgba.stride(self.width));
        if row == 0 {
            return;
        }
        let level = |byte: u8, bit: usize| if byte << bit & 0x80 == 0 { 0 } else { u8::MAX };
        for (y, to) in out.chunks_exact_mut(row).enumerate() {
            let bytes = y * stride..(y + 1) * stride;
            let drawn = self.mask.as_deref().map(|mask| &mask[bytes.clone()]);
            // The last eight are fewer where the width isn't whole bytes.
            for (at, (to, &white)) in to.chunks_mut(32).zip(&self.pixels[bytes]).enumerate() {
                let drawn = drawn.map_or(u8::MAX, |drawn| drawn[at]);
                for (bit, pixel) in to.as_chunks_mut().0.iter_mut().enumerate() {
                    let white = level(white, bit);
                    *pixel = [white, white, white, level(drawn, bit)];
                }
            }
        }
    }

    /// The whole picture as RGBA8, as [`rgba_into`](Self::rgba_into) writes
    /// it: its own [pixels](Self::pixels) if it is RGBA, which copies
    /// nothing; else `scratch`, written over.
    pub fn rgba_bytes<'a>(&'a self, scratch: &'a mut Vec<u8>) -> &'a [u8] {
        if self.kind == PaintedKind::Rgba {
            return &self.pixels;
        }
        self.rgba_into(scratch);
        scratch
    }

    /// The FNV hash (`shuyi_assets::fnv`) of its size, kind, pixels,
    /// palette and mask, not its revision or its [tag](Self::tag): what a
    /// snapshot shows of it.
    pub fn fingerprint(&self) -> u64 {
        let mut hash = Hasher::new();
        hash.word(u64::from(self.width));
        hash.word(u64::from(self.height));
        hash.sized(self.kind.name().as_bytes());
        hash.sized(&self.pixels);
        let palette: Vec<u8> = self.palette.iter().flat_map(|c| [c.r, c.g, c.b]).collect();
        hash.sized(&palette);
        match &self.mask {
            Some(mask) => hash.sized(mask),
            None => hash.word(u64::MAX),
        }
        hash.finish()
    }

    /// Whether it shows the same as `other`: everything but the revision
    /// and the tag.
    fn same_look(&self, other: &Self) -> bool {
        self.width == other.width
            && self.height == other.height
            && self.kind == other.kind
            && self.pixels == other.pixels
            && self.palette == other.palette
            && self.mask == other.mask
    }
}

/// Its size, kind, revision and fingerprint, then ` tag=<n>B` for a tag
/// of `n` bytes if it has one: its pixels would bury a failed test's
/// message.
impl fmt::Debug for Painted {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Painted({}x{} {} r{} {:016x}",
            self.width,
            self.height,
            self.kind.name(),
            self.revision,
            self.fingerprint()
        )?;
        if !self.tag.is_empty() {
            write!(f, " tag={}B", self.tag.len())?;
        }
        f.write_str(")")
    }
}

/// Where a painted picture is drawn (ADR-0078): part of it, `src`,
/// stretched to `dest` with nearest-pixel sampling, never smoothed.
#[derive(Copy, Clone, PartialEq, Eq, Debug, Hash)]
#[non_exhaustive]
pub struct PaintedSprite {
    /// Which picture of the frame's table.
    pub picture: PaintedId,
    /// The part of the picture shown, in its pixels. It must lie inside
    /// the picture.
    pub src: PxRect,
    /// Where `src` is stretched to, in console pixels.
    pub dest: PxRect,
    /// The part of `dest` that is drawn; clipping only ever shrinks it,
    /// as a sprite's.
    pub clip: PxRect,
    /// Under or over the glyphs.
    pub layer: Layer,
    /// How bright its pixels are drawn: 255 = as painted, lower = that
    /// much darker ([`GlyphBuffer::fade`] lowers it).
    ///
    /// [`GlyphBuffer::fade`]: crate::frame::glyph_buffer::GlyphBuffer::fade
    pub brightness: u8,
    /// Where it is drawn among the items of its layer (ADR-0196), as a
    /// sprite's [`sort`](crate::frame::glyph_buffer::Sprite::sort): lower
    /// on screen in front when its `y` is its [`foot`](Self::foot)
    /// ([`sorted_by_foot`](Self::sorted_by_foot)).
    pub sort: SortKey,
}

impl PaintedSprite {
    /// `src` of `picture` shown in all of `dest`, as painted, with the
    /// [default](SortKey::DEFAULT) sort key.
    pub const fn new(picture: PaintedId, src: PxRect, dest: PxRect, layer: Layer) -> Self {
        Self {
            picture,
            src,
            dest,
            clip: dest,
            layer,
            brightness: u8::MAX,
            sort: SortKey::DEFAULT,
        }
    }

    /// The console pixel row it stands on: the bottom row of its `dest`
    /// (a painted picture has no `base`, unlike a
    /// [sprite](crate::frame::glyph_buffer::Sprite::foot)).
    ///
    /// ```
    /// use shuyi_ui::frame::painted::{PaintedId, PaintedSprite};
    /// use shuyi_ui::frame::{Layer, PxRect};
    /// let unit = PaintedSprite::new(PaintedId::new("units#0"), PxRect::new(0, 0, 16, 32), PxRect::new(48, 16, 16, 32), Layer::Over);
    /// assert_eq!(unit.foot(), 47);
    /// ```
    #[must_use]
    pub const fn foot(&self) -> i32 {
        self.dest.y.saturating_add(self.dest.h).saturating_sub(1)
    }

    /// This picture with its sort key's `y` set to its
    /// [`foot`](Self::foot), its `z` and `order` kept: of two in one band,
    /// the one lower on screen is drawn in front.
    #[must_use]
    pub const fn sorted_by_foot(self) -> Self {
        let sort = self.sort.with_y(self.foot());
        Self { sort, ..self }
    }

    /// This picture drawn at `sort` among the items of its layer.
    #[must_use]
    pub const fn with_sort(self, sort: SortKey) -> Self {
        Self { sort, ..self }
    }

    /// The part of `src` that maps to `clip`, as `[x, y, w, h]` in the
    /// picture's pixels, as a sprite's
    /// [`clipped_src`](crate::frame::glyph_buffer::Sprite::clipped_src).
    pub fn clipped_src(&self) -> [f32; 4] {
        crate::frame::glyph_buffer::clipped_src(self.src, self.dest, self.clip, false)
    }
}

/// The painted pictures of a frame, by id (ADR-0078). A [`GlyphBuffer`]
/// holds one ([`GlyphBuffer::pictures_mut`]).
///
/// [`GlyphBuffer`]: crate::frame::glyph_buffer::GlyphBuffer
/// [`GlyphBuffer::pictures_mut`]: crate::frame::glyph_buffer::GlyphBuffer::pictures_mut
///
/// Its [`clone_from`](Clone::clone_from) keeps each picture both tables
/// name, copying into its memory, and allocates only for a picture the
/// source has and it hasn't.
///
/// Two tables are equal when their pictures are.
#[derive(Default)]
pub struct PaintedTable(
    /// Boxed, and `None` until it is given a picture: most frames have
    /// none, and every frame is moved about.
    Option<Box<Pictures>>,
);

/// What a [`PaintedTable`] that was given a picture holds.
#[derive(Default)]
struct Pictures {
    by_id: BTreeMap<PaintedId, Painted>,
    /// Past the revision of every picture taken out: where one put in
    /// under an id the table lacks starts, so no revision names two
    /// pictures. 0 until one is taken out.
    floor: u32,
}

/// Without the floor: two tables that show the same are equal, whatever
/// each had before.
impl PartialEq for PaintedTable {
    fn eq(&self, other: &Self) -> bool {
        self.iter().eq(other.iter())
    }
}

impl Eq for PaintedTable {}

/// Its pictures, as its equality has them.
impl fmt::Debug for PaintedTable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PaintedTable ")?;
        f.debug_map().entries(self.iter()).finish()
    }
}

impl Clone for PaintedTable {
    fn clone(&self) -> Self {
        Self(self.0.as_deref().map(|source| {
            Box::new(Pictures {
                by_id: source.by_id.clone(),
                floor: source.floor,
            })
        }))
    }

    fn clone_from(&mut self, source: &Self) {
        let Some(source) = source.0.as_deref() else {
            self.0 = None;
            return;
        };
        let pictures = self.pictures_mut();
        pictures.floor = source.floor;
        pictures.by_id.retain(|id, _| source.by_id.contains_key(id));
        for (&id, picture) in &source.by_id {
            match pictures.by_id.entry(id) {
                Entry::Occupied(mut slot) => slot.get_mut().clone_from(picture),
                Entry::Vacant(slot) => {
                    slot.insert(picture.clone());
                }
            }
        }
    }
}

impl PaintedTable {
    /// Its pictures, to put one in.
    fn pictures_mut(&mut self) -> &mut Pictures {
        self.0.get_or_insert_default()
    }

    /// The picture `id`, if the table has it.
    pub fn get(&self, id: PaintedId) -> Option<&Painted> {
        self.0.as_deref()?.by_id.get(&id)
    }

    /// The picture `id` to change, if the table has it. Taking it moves
    /// nothing; writing its pixels does.
    pub fn get_mut(&mut self, id: PaintedId) -> Option<&mut Painted> {
        self.0.as_deref_mut()?.by_id.get_mut(&id)
    }

    /// The picture `id`, made by `make` if the table hasn't one, whatever
    /// its size: put another in with [`insert`](Self::insert). One made
    /// starts past the revision of any taken out
    /// ([`remove`](Self::remove)).
    pub fn get_or_insert_with(
        &mut self,
        id: PaintedId,
        make: impl FnOnce() -> Painted,
    ) -> &mut Painted {
        let Pictures { by_id, floor } = self.pictures_mut();
        match by_id.entry(id) {
            Entry::Occupied(slot) => slot.into_mut(),
            slot @ Entry::Vacant(_) => put(slot, make(), *floor),
        }
    }

    /// The picture `id` if its [tag](Painted::tag) is `tag`; otherwise the
    /// one `make` returns, tagged `tag` (in place of any tag `make` set)
    /// and put in as [`insert`](Self::insert) puts one in. So `make` runs
    /// only when the table's picture was made from other inputs, or isn't
    /// there (ADR-0247):
    ///
    /// ```
    /// use shuyi_ui::frame::painted::{Painted, PaintedId, PaintedTable};
    /// let id = PaintedId::new("minimap");
    /// let mut table = PaintedTable::default();
    /// table.tagged_or_insert_with(id, b"level 3, rooms 1 2", || Painted::rgba(8, 8));
    /// let kept = table.tagged_or_insert_with(id, b"level 3, rooms 1 2", || unreachable!());
    /// assert_eq!(kept.revision(), 0);
    /// let again = table.tagged_or_insert_with(id, b"level 3, rooms 1 2 5", || Painted::rgba(8, 8));
    /// assert_eq!(again.revision(), 1);
    /// ```
    ///
    /// An empty tag matches nothing: with an empty `tag`, or over a
    /// picture nobody tagged, `make` always runs.
    pub fn tagged_or_insert_with(
        &mut self,
        id: PaintedId,
        tag: &[u8],
        make: impl FnOnce() -> Painted,
    ) -> &mut Painted {
        let Pictures { by_id, floor } = self.pictures_mut();
        match by_id.entry(id) {
            Entry::Occupied(slot) if !tag.is_empty() && slot.get().tag == tag => slot.into_mut(),
            slot => put(slot, make().tagged(tag), *floor),
        }
    }

    /// Puts `picture` in as `id`, in place of any it had: its revision
    /// moves past the old one's, or past that of any taken out
    /// ([`remove`](Self::remove)), so it never names the old pixels. It
    /// keeps its own [tag](Painted::tag).
    pub fn insert(&mut self, id: PaintedId, picture: Painted) -> &mut Painted {
        let Pictures { by_id, floor } = self.pictures_mut();
        put(by_id.entry(id), picture, *floor)
    }

    /// Takes the picture `id` out. One put in later, as `id` or as another
    /// the table lacks, starts at a revision past it: a painter that still
    /// has the old one uploads the new.
    pub fn remove(&mut self, id: PaintedId) -> Option<Painted> {
        let pictures = self.0.as_deref_mut()?;
        let picture = pictures.by_id.remove(&id)?;
        pictures.floor = pictures.floor.max(picture.revision.wrapping_add(1));
        Some(picture)
    }

    /// Every picture, by id.
    pub fn iter(&self) -> impl Iterator<Item = (PaintedId, &Painted)> + '_ {
        let pictures = self.0.iter().flat_map(|pictures| &pictures.by_id);
        pictures.map(|(&id, picture)| (id, picture))
    }

    /// How many pictures it holds.
    pub fn len(&self) -> usize {
        self.0.as_deref().map_or(0, |pictures| pictures.by_id.len())
    }

    /// Whether it holds none.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Puts `picture` in as `id` unless the table's already looks the same
    /// (its size, kind, pixels, palette and mask), which it then keeps: so
    /// the revision moves only when the picture changed, and a skin may
    /// make its picture afresh each frame and have it uploaded only when it
    /// differs. One that differs replaces the table's, as
    /// [`insert`](Self::insert) does. Either way the table's picture ends
    /// with `picture`'s [tag](Painted::tag): a kept one takes it with
    /// [`set_tag`](Painted::set_tag), its revision unmoved.
    pub fn update(&mut self, id: PaintedId, picture: Painted) -> &mut Painted {
        let Pictures { by_id, floor } = self.pictures_mut();
        match by_id.entry(id) {
            Entry::Occupied(slot) if slot.get().same_look(&picture) => {
                let kept = slot.into_mut();
                kept.carry_tag(&picture.tag);
                kept
            }
            slot => put(slot, picture, *floor),
        }
    }

    /// Copies `picture` in as `id` as [`update`](Self::update) puts one
    /// in: a sub-buffer's or a scene's picture coming into the frame
    /// (ADR-0078 §3), copied only when it differs (into the old one's
    /// memory, at a revision past it), its tag always.
    pub(crate) fn absorb(&mut self, id: PaintedId, picture: &Painted) {
        let Pictures { by_id, floor } = self.pictures_mut();
        match by_id.entry(id) {
            Entry::Occupied(slot) => {
                let old = slot.into_mut();
                if old.same_look(picture) {
                    old.carry_tag(&picture.tag);
                } else {
                    let revision = old.revision.wrapping_add(1);
                    old.clone_from(picture);
                    old.set_revision(revision);
                }
            }
            slot @ Entry::Vacant(_) => {
                put(slot, picture.clone(), *floor);
            }
        }
    }
}

/// Puts `picture` in `slot`: over another, at a revision past the old
/// one's; where there is none, at its own or at the table's `floor`, the
/// larger.
fn put(slot: Entry<'_, PaintedId, Painted>, mut picture: Painted, floor: u32) -> &mut Painted {
    match slot {
        Entry::Occupied(mut slot) => {
            picture.set_revision(slot.get().revision.wrapping_add(1));
            slot.insert(picture);
            slot.into_mut()
        }
        Entry::Vacant(slot) => {
            picture.set_revision(picture.revision.max(floor));
            slot.insert(picture)
        }
    }
}

mod held;
mod written;
pub(crate) use held::HeldPictures;
use written::Written;

#[cfg(test)]
mod tests;
