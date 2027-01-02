//! The image table: every PNG in a [`Bundle`] the game names, by bundle
//! path, with its size. Screens name a picture by an [`ImageId`] from this
//! table; the platform layer decodes and draws it. Only each file's header
//! is read here, never its pixels.
//!
//! A one-bit screen's bundle may hold a one-bit picture file
//! ([`crate::bitmap`]) at a PNG's path in place of the PNG: the table
//! then gives the size of the PNG it was made from (its source size), so
//! the image's id and size are the same as with the PNG.
//!
//! As formats (ADR-0007): an image's size is the [`ImageInfo`] kind, read
//! by [`PngInfo`] and [`OneBitInfo`](crate::bitmap::OneBitInfo), and
//! [`ImageTable::load_with`] builds the table with every image format a
//! game registers. Its pixels are the [`Image`] kind, which `Png` reads
//! with the `png` feature. A game that draws through `shuyi-app` needs
//! none for a PNG: the platform decodes a PNG's pixels when it uploads the
//! picture, and any other picture's with [`Formats::standard`].
//!
//! JPEG, WebP, QOI and JPEG XL are formats of both kinds too, each behind
//! its own feature (`jpeg`, `webp`, `qoi`, `jpeg-xl`):
//! `Jpeg` and `JpegInfo`, and so on. [`Formats::standard`] registers
//! those whose feature is on, so the table sizes their files.
//!
//! A tool that imports a picture cuts, copies, mirrors and recolours its
//! pixels with the edits of [`edit`].
//!
//! A picture's settings file may list smaller sizes, made with a box
//! filter ([`sizes`]), which a sprite drawn small is drawn from.
use crate::prelude::*;
use serde::{Deserialize, Serialize};

use alloc::borrow::Cow;
use alloc::collections::BTreeMap;

use crate::bitmap::Bitmap;
use crate::bundle::Bundle;
use crate::error::{ContentError, all_ok};
use crate::format::{AssetKind, AssetPath, DecodeCx, Format, Formats, read_now};
use sizes::SizesSettings;

#[cfg(any(
    feature = "jpeg",
    feature = "webp",
    feature = "qoi",
    feature = "jpeg-xl"
))]
mod codecs;
pub mod edit;
pub mod sizes;
#[cfg(feature = "jpeg")]
pub use codecs::{Jpeg, JpegInfo};
#[cfg(feature = "jpeg-xl")]
pub use codecs::{JpegXl, JpegXlInfo};
#[cfg(feature = "qoi")]
pub use codecs::{Qoi, QoiInfo};
#[cfg(feature = "webp")]
pub use codecs::{WebP, WebPInfo};

/// The longest side an image may have, in pixels: what every graphics card
/// the engine runs on (WebGL included) takes as one texture.
pub const MAX_SIDE: u32 = 4096;

/// An image's size in pixels. Build it with [`ImageInfo::new`] or
/// [`ImageInfo::checked`] (ADR-0039).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ImageInfo {
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
}

impl ImageInfo {
    /// The size `width × height`, unchecked: [`checked`](Self::checked)
    /// says whether an image may have it.
    #[must_use]
    pub const fn new(width: u32, height: u32) -> Self {
        Self { width, height }
    }

    /// The size `width × height`, if an image may have it: neither side
    /// 0, nor over [`MAX_SIDE`]. Otherwise what is wrong, in plain words.
    pub fn checked(width: u32, height: u32) -> Result<Self, String> {
        if width == 0 || height == 0 {
            return Err(format!(
                "image is {width}×{height} px; both sides must be greater than 0"
            ));
        }
        if width > MAX_SIDE || height > MAX_SIDE {
            return Err(format!(
                "image is {width}×{height} px; neither side may be over {MAX_SIDE}"
            ));
        }
        Ok(Self { width, height })
    }

    /// Whether `rect` lies inside an image of this size: its right and
    /// bottom edges at most the width and the height (summed in `u64`, so
    /// no rectangle overflows into one that fits).
    pub fn holds(self, rect: ImageRect) -> bool {
        let right = u64::from(rect.x) + u64::from(rect.w);
        let bottom = u64::from(rect.y) + u64::from(rect.h);
        right <= u64::from(self.width) && bottom <= u64::from(self.height)
    }
}

impl AssetKind for ImageInfo {
    const NAME: &str = "image";
}

/// A texture: an image's pixels, four bytes each (red, green, blue, alpha),
/// row by row from the top.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[doc(alias = "Texture")]
#[doc(alias = "Texture2D")]
pub struct Image {
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
    /// `width × height × 4` bytes.
    pub rgba: Vec<u8>,
}

impl Image {
    /// A `width × height` picture of `color` (red, green, blue, alpha)
    /// in every pixel. An empty size gives no bytes.
    pub fn filled(width: u32, height: u32, color: impl Into<[u8; 4]>) -> Self {
        let color = color.into();
        Self {
            width,
            height,
            rgba: color.repeat(width as usize * height as usize),
        }
    }

    /// The pixel at `(x, y)`, or `None` outside the picture.
    pub fn pixel(&self, x: u32, y: u32) -> Option<[u8; 4]> {
        if x >= self.width || y >= self.height {
            return None;
        }
        let i = (y as usize * self.width as usize + x as usize) * 4;
        self.rgba.get(i..i + 4)?.try_into().ok()
    }

    /// Makes the pixel at `(x, y)` the color `rgba` (red, green, blue,
    /// alpha). Outside the picture it changes nothing.
    pub fn set_pixel(&mut self, x: u32, y: u32, rgba: [u8; 4]) {
        if x >= self.width || y >= self.height {
            return;
        }
        let i = (y as usize * self.width as usize + x as usize) * 4;
        if let Some(pixel) = self.rgba.get_mut(i..i + 4) {
            pixel.copy_from_slice(&rgba);
        }
    }

    /// Its size.
    pub fn info(&self) -> ImageInfo {
        ImageInfo {
            width: self.width,
            height: self.height,
        }
    }
}

impl AssetKind for Image {
    const NAME: &str = "image pixels";
}

/// The first eight bytes of every PNG file.
pub const PNG_SIGNATURE: &[u8; 8] = b"\x89PNG\r\n\x1a\n";

/// The most bytes a PNG may have: 64 MiB, what a [`MAX_SIDE`] square of
/// 8-bit RGBA pixels takes without compression.
pub const MAX_PNG_BYTES: usize = 64 << 20;

/// PNG read for its size (`png`, `.png`): only its header, never its
/// pixels. The size must be one [`ImageInfo::checked`] allows.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PngInfo;

impl Format for PngInfo {
    type Asset = ImageInfo;

    fn id(&self) -> &'static str {
        "png"
    }

    fn extensions(&self) -> &'static [&'static str] {
        &["png"]
    }

    fn sniff(&self, bytes: &[u8]) -> bool {
        bytes.starts_with(PNG_SIGNATURE)
    }

    fn max_bytes(&self) -> usize {
        MAX_PNG_BYTES
    }

    fn decode(
        &self,
        file: &AssetPath,
        bytes: &[u8],
        _cx: &DecodeCx<'_>,
    ) -> Result<ImageInfo, Vec<ContentError>> {
        png_info(bytes).map_err(|message| vec![ContentError::new(file.shown(), message)])
    }
}

/// The checked size in PNG file `bytes`, or what is wrong with it.
fn png_info(bytes: &[u8]) -> Result<ImageInfo, String> {
    let (width, height) = png_size(bytes).ok_or("not a valid PNG file")?;
    ImageInfo::checked(width, height)
}

/// PNG read for its pixels (`png`, `.png`), with the `png` feature. Its
/// size is checked first, as [`PngInfo`] does, so a picture too big is
/// refused before its pixels are decoded.
#[cfg(feature = "png")]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Png;

#[cfg(feature = "png")]
impl Format for Png {
    type Asset = Image;

    fn id(&self) -> &'static str {
        "png"
    }

    fn extensions(&self) -> &'static [&'static str] {
        &["png"]
    }

    fn sniff(&self, bytes: &[u8]) -> bool {
        bytes.starts_with(PNG_SIGNATURE)
    }

    fn max_bytes(&self) -> usize {
        MAX_PNG_BYTES
    }

    fn decode(
        &self,
        file: &AssetPath,
        bytes: &[u8],
        _cx: &DecodeCx<'_>,
    ) -> Result<Image, Vec<ContentError>> {
        let error = |message: String| vec![ContentError::new(file.shown(), message)];
        png_info(bytes).map_err(error)?;
        let (width, height, rgba) = crate::bitmap::convert::png_pixels(bytes).map_err(error)?;
        Ok(Image {
            width,
            height,
            rgba,
        })
    }
}

/// Names one image of an [`ImageTable`]: its interned bundle path. Cheap to
/// copy and compare. Only [`ImageTable::id`] makes one, so an id always
/// names an image some table holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ImageId(&'static str);

impl ImageId {
    /// The image's path in the bundle, e.g. `images/test_card.png`.
    pub const fn path(self) -> &'static str {
        self.0
    }
}

/// A rectangle of an image, in image pixels. Ordered by `x`, `y`, `w`,
/// then `h`, to be a map's key.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ImageRect {
    /// Left edge.
    pub x: u32,
    /// Top edge.
    pub y: u32,
    /// Width.
    pub w: u32,
    /// Height.
    pub h: u32,
}

impl ImageRect {
    /// Cell `(column, row)` of a grid of `(w, h)` cells whose `(0, 0)`
    /// starts at pixel `(ox, oy)`: `w × h` from `(ox + column × w, oy +
    /// row × h)`. Saturates rather than overflow: a cell past `u32` then
    /// lies outside every image ([`ImageInfo::holds`]).
    #[must_use]
    pub const fn cell((column, row): (u32, u32), (w, h): (u32, u32), (ox, oy): (u32, u32)) -> Self {
        Self {
            x: ox.saturating_add(column.saturating_mul(w)),
            y: oy.saturating_add(row.saturating_mul(h)),
            w,
            h,
        }
    }
}

/// A picture: a rectangle of an image.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Picture {
    /// The image.
    pub image: ImageId,
    /// Where in it.
    pub rect: ImageRect,
}

/// Every image the game can draw, by bundle path (`/`-separated). Build it
/// with [`ImageTable::new`], [`Default`] or [`ImageTable::load`]
/// (ADR-0039).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[non_exhaustive]
pub struct ImageTable {
    /// Size by path.
    pub images: BTreeMap<&'static str, ImageInfo>,
    /// The smaller sizes made of each picture that lists some ([`sizes`]),
    /// in order.
    made: BTreeMap<&'static str, Vec<u32>>,
}

/// The file at `path` of `bundle` with its bytes, or `None` with its error
/// in `unread` when the bundle can't read it now. One file at a time: a
/// pack's pictures are never all in memory at once.
fn read_or_note(
    bundle: &Bundle,
    path: &'static str,
    unread: &mut Vec<ContentError>,
) -> Option<(&'static str, Cow<'static, [u8]>)> {
    match read_now(bundle, path) {
        Ok(bytes) => Some((path, bytes)),
        Err(e) => {
            unread.push(e);
            None
        }
    }
}

/// `table`, or the errors of the files that couldn't be read, then its own.
fn with_unread(
    table: Result<ImageTable, Vec<ContentError>>,
    mut unread: Vec<ContentError>,
) -> Result<ImageTable, Vec<ContentError>> {
    if unread.is_empty() {
        return table;
    }
    unread.extend(table.err().unwrap_or_default());
    Err(unread)
}

impl ImageTable {
    /// The table of `images`, their sizes by path.
    #[must_use]
    pub const fn new(images: BTreeMap<&'static str, ImageInfo>) -> Self {
        Self {
            images,
            made: BTreeMap::new(),
        }
    }

    /// This table, with the picture at `path` listing the smaller sizes
    /// `px` ([`sizes`]), as its settings file would: for a table built by
    /// hand. A path the table lacks and a size not under the picture's
    /// longer side change nothing.
    #[must_use]
    pub fn with_sizes(mut self, path: &str, px: impl Into<Vec<u32>>) -> Self {
        let Some((&path, &info)) = self.images.get_key_value(path) else {
            return self;
        };
        let mut px = px.into();
        px.retain(|&side| side > 0 && side < info.width.max(info.height));
        px.sort_unstable();
        px.dedup();
        if !px.is_empty() {
            self.made.insert(path, px);
        }
        self
    }

    /// The smaller sizes of image `id` ([`sizes`]), in order, each the
    /// longer side in pixels: none for most pictures.
    pub fn sizes(&self, id: ImageId) -> &[u32] {
        self.made.get(id.path()).map_or(&[], Vec::as_slice)
    }

    /// The size image `id` is drawn from in a rectangle whose longer side
    /// is `dest` pixels: the smallest of [its sizes](Self::sizes) not under
    /// it, or `None` for the picture itself ([`sizes::pick`]).
    pub fn size_for(&self, id: ImageId, dest: u32) -> Option<u32> {
        let info = self.info(id)?;
        sizes::pick(self.sizes(id), info.width.max(info.height), dest)
    }

    /// Reads the size of every PNG in `bundle` but those at the paths in
    /// `skip` (e.g. a font atlas, checked on its own), reporting every bad
    /// file.
    pub fn load(bundle: &Bundle, skip: &[&str]) -> Result<Self, Vec<ContentError>> {
        let mut unread = Vec::new();
        let files = bundle
            .files_under("")
            .into_iter()
            .filter(|path| is_png(path) && !skip.contains(path))
            .filter_map(|path| read_or_note(bundle, path, &mut unread));
        let table = Self::from_files(bundle, files);
        with_unread(table, unread)
    }

    /// Like [`ImageTable::load`], with the image formats of `formats`:
    /// every file in `bundle` whose extension one of them claims
    /// ([`Formats::claims`]), but those at the paths in `skip`, read by
    /// them ([`ImageTable::from_files_with`]). With
    /// [`Formats::standard`] it reads the files `load` reads.
    pub fn load_with(
        bundle: &Bundle,
        formats: &Formats,
        skip: &[&str],
    ) -> Result<Self, Vec<ContentError>> {
        let mut unread = Vec::new();
        let files = bundle
            .files_under("")
            .into_iter()
            .filter(|path| formats.claims::<ImageInfo>(path) && !skip.contains(path))
            .filter_map(|path| read_or_note(bundle, path, &mut unread));
        let table = Self::from_files_with(bundle, formats, files);
        with_unread(table, unread)
    }

    /// Like [`ImageTable::from_files`], each file read by the image
    /// formats of `formats` ([`Formats::decode`]). With
    /// [`Formats::standard`] it gives what `from_files` gives for files
    /// named `.png`.
    pub fn from_files_with(
        bundle: &Bundle,
        formats: &Formats,
        files: impl IntoIterator<Item = (&'static str, impl AsRef<[u8]>)>,
    ) -> Result<Self, Vec<ContentError>> {
        let cx = DecodeCx::in_bundle(bundle).with_limits(formats.limits);
        let mut table = Self::default();
        let mut errors = Vec::new();
        for (path, bytes) in files {
            let file = AssetPath::in_bundle(bundle, path);
            match formats.decode::<ImageInfo>(&file, bytes.as_ref(), &cx) {
                Ok(info) => table.add(&cx, &file, (path, info), bytes.as_ref(), &mut errors),
                Err(e) => errors.extend(e),
            }
        }
        all_ok(table, errors)
    }

    /// Adds the picture at `path` of size `info`, whose bytes are `bytes`,
    /// with the sizes its settings files list, or their errors, each once.
    fn add(
        &mut self,
        cx: &DecodeCx<'_>,
        file: &AssetPath,
        (path, info): (&'static str, ImageInfo),
        bytes: &[u8],
        errors: &mut Vec<ContentError>,
    ) {
        self.images.insert(path, info);
        if Bitmap::is_bitmap(bytes) {
            return;
        }
        let listed = cx.import_settings::<SizesSettings>(file).and_then(|s| {
            s.checked(info)
                .map_err(|message| vec![ContentError::new(file.shown(), message)])
        });
        match listed {
            Ok(px) if px.is_empty() => {}
            Ok(px) => {
                self.made.insert(path, px);
            }
            // A folder's broken settings file is every picture's: said once.
            Err(found) => {
                for e in found {
                    if !errors.contains(&e) {
                        errors.push(e);
                    }
                }
            }
        }
    }

    /// The table of `files` (bundle path and contents), or every problem
    /// found: a file that isn't a PNG (or a one-bit picture in a PNG's
    /// place), an empty image, or one with a side
    /// over [`MAX_SIDE`], or a size its settings file lists that isn't
    /// under the picture's ([`sizes`]). Errors name each file as `bundle`
    /// shows it.
    pub fn from_files(
        bundle: &Bundle,
        files: impl IntoIterator<Item = (&'static str, impl AsRef<[u8]>)>,
    ) -> Result<Self, Vec<ContentError>> {
        let cx = DecodeCx::in_bundle(bundle);
        let mut table = Self::default();
        let mut errors = Vec::new();
        for (path, bytes) in files {
            match read_info(bytes.as_ref()) {
                Ok(info) => {
                    let file = AssetPath::in_bundle(bundle, path);
                    table.add(&cx, &file, (path, info), bytes.as_ref(), &mut errors);
                }
                Err(message) => {
                    errors.push(ContentError::new(bundle.display_path(path), message));
                }
            }
        }
        all_ok(table, errors)
    }

    /// The id of the image at `path`, or `None` if the table lacks it.
    pub fn id(&self, path: &str) -> Option<ImageId> {
        self.images
            .get_key_value(path)
            .map(|(&path, _)| ImageId(path))
    }

    /// The size of image `id`, or `None` if it is another table's.
    pub fn info(&self, id: ImageId) -> Option<ImageInfo> {
        self.images.get(id.path()).copied()
    }

    /// Every image's id, in path order.
    pub fn ids(&self) -> impl Iterator<Item = ImageId> + '_ {
        self.images.keys().map(|&path| ImageId(path))
    }
}

/// Whether `path` is named as a PNG (`.png`, any case).
fn is_png(path: &str) -> bool {
    path.rsplit_once('.').is_some_and(|(stem, ext)| {
        !stem.is_empty() && !stem.ends_with('/') && ext.eq_ignore_ascii_case("png")
    })
}

/// The size in PNG file `bytes`, or in one-bit picture file `bytes` the
/// size of the PNG it was made from, or what is wrong with it in plain
/// words.
pub(crate) fn read_info(bytes: &[u8]) -> Result<ImageInfo, String> {
    if Bitmap::is_bitmap(bytes) {
        crate::bitmap::source_info(bytes)
    } else {
        png_info(bytes)
    }
}

/// Width and height from a PNG's header, or `None` if `bytes` isn't a PNG.
pub fn png_size(bytes: &[u8]) -> Option<(u32, u32)> {
    // Signature, then the IHDR chunk: length (4), type (4), width (4), height (4).
    let header = bytes.get(..24)?;
    if &header[..8] != PNG_SIGNATURE || &header[12..16] != b"IHDR" {
        return None;
    }
    let be = |at: usize| {
        u32::from_be_bytes([header[at], header[at + 1], header[at + 2], header[at + 3]])
    };
    Some((be(16), be(20)))
}

/// The start of a `w × h` PNG file: enough for [`png_size`].
#[cfg(test)]
pub(crate) fn png_header(w: u32, h: u32) -> Vec<u8> {
    let mut v = b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR".to_vec();
    v.extend(w.to_be_bytes());
    v.extend(h.to_be_bytes());
    v.extend([8, 6, 0, 0, 0]);
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bundle::Layer;

    /// A bundle of `files`, shown as `base/...`.
    fn bundle(files: &'static [(&'static str, &'static [u8])]) -> Bundle {
        Bundle::new(vec![Layer::table("base", files)])
    }

    fn leaked(bytes: Vec<u8>) -> &'static [u8] {
        Box::leak(bytes.into_boxed_slice())
    }

    fn messages(result: Result<ImageTable, Vec<ContentError>>) -> Vec<String> {
        crate::error::messages(&result.err().unwrap_or_default())
    }

    #[test]
    fn png_size_reads_header() {
        assert_eq!(png_size(&png_header(256, 288)), Some((256, 288)));
        // Distinct bytes, so any byte-order slip shows.
        assert_eq!(
            png_size(&png_header(0x0102_0304, 0x0506_0708)),
            Some((0x0102_0304, 0x0506_0708))
        );
        assert_eq!(png_size(&png_header(256, 288)[..23]), None);
        let mut bad = png_header(1, 1);
        bad[0] = 0;
        assert_eq!(png_size(&bad), None);
        let mut bad = png_header(1, 1);
        bad[12] = b'X';
        assert_eq!(png_size(&bad), None);
    }

    #[test]
    fn is_png_goes_by_the_extension() {
        assert!(is_png("images/a.png"));
        assert!(is_png("a.PNG"));
        assert!(!is_png("images/a.ron"));
        assert!(!is_png("images/png"));
        assert!(!is_png("images/.png"));
        assert!(!is_png("a.png.txt"));
    }

    #[test]
    fn from_files_keeps_each_size_by_path() {
        // The biggest image allowed is `MAX_SIDE` each way.
        let (a, b) = (png_header(16, 24), png_header(MAX_SIDE, MAX_SIDE));
        let files = [("x/b.png", &b[..]), ("a.png", &a[..])];
        let table = ImageTable::from_files(&bundle(&[]), files).unwrap_or_default();
        let sizes: Vec<_> = table.images.iter().collect();
        assert_eq!(
            sizes,
            [
                (
                    &"a.png",
                    &ImageInfo {
                        width: 16,
                        height: 24
                    }
                ),
                (
                    &"x/b.png",
                    &ImageInfo {
                        width: MAX_SIDE,
                        height: MAX_SIDE
                    }
                ),
            ]
        );
        assert_eq!(
            ImageTable::from_files(&bundle(&[]), [] as [(&str, &[u8]); 0]),
            Ok(ImageTable::default())
        );
    }

    #[test]
    fn ids_name_images_by_path() {
        let png = png_header(16, 24);
        let files = [("a.png", &png[..]), ("b.png", &png[..])];
        let table = ImageTable::from_files(&bundle(&[]), files).unwrap_or_default();
        let a = table.id("a.png");
        assert_eq!(a.map(ImageId::path), Some("a.png"));
        assert_ne!(a, table.id("b.png"));
        assert_eq!(table.id("c.png"), None);
        let size = ImageInfo {
            width: 16,
            height: 24,
        };
        assert_eq!(a.and_then(|id| table.info(id)), Some(size));
        let paths: Vec<_> = table.ids().map(ImageId::path).collect();
        assert_eq!(paths, ["a.png", "b.png"]);
        // An id of another table's image has no size here.
        assert_eq!(a.and_then(|id| ImageTable::default().info(id)), None);
    }

    #[test]
    fn a_one_bit_picture_in_a_pngs_place_has_the_pngs_size() {
        // 4 × 2 pixels, made from a 2 × 1 PNG.
        let bits = crate::bitmap::encode((4, 2), (2, 1), &[&[0, 0]], None).unwrap();
        let mut broken = bits.clone();
        broken.pop();
        let files = [("a.png", &bits[..]), ("b.png", &broken[..])];
        let table = ImageTable::from_files(&bundle(&[]), files[..1].iter().copied());
        let a = table.as_ref().ok().and_then(|t| t.id("a.png"));
        let size = a.and_then(|id| table.as_ref().ok()?.info(id));
        assert_eq!(
            size,
            Some(ImageInfo {
                width: 2,
                height: 1
            })
        );
        assert_eq!(
            messages(ImageTable::from_files(&bundle(&[]), files)),
            ["base/b.png: a one-bit picture's size doesn't match its header"]
        );
    }

    #[test]
    fn every_bad_file_is_reported_by_name() {
        let ok = png_header(1, 1);
        let (wide, tall) = (png_header(MAX_SIDE + 1, 8), png_header(8, MAX_SIDE + 1));
        let (flat, thin) = (png_header(8, 0), png_header(0, 8));
        let files = [
            ("images/ok.png", &ok[..]),
            ("images/text.png", &b"not an image"[..]),
            ("images/wide.png", &wide[..]),
            ("images/tall.png", &tall[..]),
            ("images/flat.png", &flat[..]),
            ("images/thin.png", &thin[..]),
        ];
        assert_eq!(
            messages(ImageTable::from_files(&bundle(&[]), files)),
            [
                "base/images/text.png: not a valid PNG file",
                "base/images/wide.png: image is 4097×8 px; neither side may be over 4096",
                "base/images/tall.png: image is 8×4097 px; neither side may be over 4096",
                "base/images/flat.png: image is 8×0 px; both sides must be greater than 0",
                "base/images/thin.png: image is 0×8 px; both sides must be greater than 0",
            ]
        );
    }

    #[test]
    fn load_reads_every_png_of_the_bundle_but_the_skipped() {
        let files: &'static [(&'static str, &'static [u8])] = Box::leak(Box::new([
            ("data/a.ron", &b"()"[..]),
            ("fonts/atlas.png", leaked(png_header(128, 64))),
            ("images/card.png", leaked(png_header(16, 16))),
            ("units/Big.PNG", leaked(png_header(32, 48))),
        ]));
        let bundle = bundle(files);
        let table = ImageTable::load(&bundle, &["fonts/atlas.png"]).unwrap_or_default();
        let paths: Vec<_> = table.ids().map(ImageId::path).collect();
        assert_eq!(paths, ["images/card.png", "units/Big.PNG"]);
        let all = ImageTable::load(&bundle, &[]).unwrap_or_default();
        assert_eq!(all.images.len(), 3);
        let broken: &'static [(&'static str, &'static [u8])] =
            &[("images/bad.png", b"not an image")];
        assert_eq!(
            messages(ImageTable::load(&self::bundle(broken), &[])),
            ["base/images/bad.png: not a valid PNG file"]
        );
    }

    #[test]
    fn filled_gives_the_colour_in_every_pixel() {
        assert_eq!(Image::filled(0, 0, [1, 2, 3, 4]), Image::default());
        let image = Image::filled(3, 2, [1, 2, 3, 4]);
        assert_eq!((image.width, image.height), (3, 2));
        assert_eq!(image.rgba, [1, 2, 3, 4].repeat(6));
        // A picture with no rows has no bytes, however wide.
        assert_eq!(Image::filled(5, 0, [9; 4]).rgba, Vec::<u8>::new());
    }

    #[test]
    fn pixel_reads_inside_and_nothing_outside() {
        let mut image = Image::filled(3, 2, [0; 4]);
        image.rgba[4..8].copy_from_slice(&[1, 2, 3, 4]);
        image.rgba[20..24].copy_from_slice(&[5, 6, 7, 8]);
        assert_eq!(image.pixel(1, 0), Some([1, 2, 3, 4]));
        assert_eq!(image.pixel(0, 0), Some([0; 4]));
        // The last pixel.
        assert_eq!(image.pixel(2, 1), Some([5, 6, 7, 8]));
        // One past the right and the bottom side.
        assert_eq!(image.pixel(3, 0), None);
        assert_eq!(image.pixel(0, 2), None);
        // One past the left and top sides wraps to the far end of a `u32`.
        assert_eq!(image.pixel(u32::MAX, 0), None);
        assert_eq!(image.pixel(0, u32::MAX), None);
        // Bytes short of the size read as nothing, never a panic.
        image.rgba.truncate(20);
        assert_eq!(image.pixel(2, 1), None);
    }

    #[test]
    fn set_pixel_writes_inside_and_nothing_outside() {
        let mut image = Image::filled(3, 2, [0; 4]);
        image.set_pixel(1, 0, [1, 2, 3, 4]);
        // The last pixel.
        image.set_pixel(2, 1, [5, 6, 7, 8]);
        let mut want = [0; 24];
        want[4..8].copy_from_slice(&[1, 2, 3, 4]);
        want[20..].copy_from_slice(&[5, 6, 7, 8]);
        assert_eq!(image.rgba, want);
        // One past each side; past the left and top wraps in a `u32`.
        for (x, y) in [(3, 0), (0, 2), (u32::MAX, 0), (0, u32::MAX)] {
            image.set_pixel(x, y, [9; 4]);
        }
        assert_eq!(image.rgba, want);
        // Bytes short of the size are left alone, never a panic.
        image.rgba.truncate(20);
        image.set_pixel(2, 1, [9; 4]);
        assert_eq!(image.rgba, want[..20]);
    }

    /// A size and a table as games build theirs, in `const` items.
    const SIZE: ImageInfo = ImageInfo::new(16, 8);
    const NONE: ImageTable = ImageTable::new(BTreeMap::new());

    #[test]
    fn the_constructors_give_the_literals() {
        assert_eq!(
            SIZE,
            ImageInfo {
                width: 16,
                height: 8,
            }
        );
        assert_eq!(ImageInfo::checked(16, 8), Ok(SIZE));
        assert_eq!(NONE, ImageTable::default());
        assert_eq!(
            ImageTable::new([("a.png", SIZE)].into()),
            ImageTable {
                images: [("a.png", SIZE)].into(),
                made: BTreeMap::new(),
            }
        );
    }

    const fn rect(x: u32, y: u32, w: u32, h: u32) -> ImageRect {
        ImageRect { x, y, w, h }
    }

    #[test]
    fn a_cell_is_its_column_and_row_in_cell_steps_from_the_origin() {
        assert_eq!(
            ImageRect::cell((0, 0), (16, 16), (0, 0)),
            rect(0, 0, 16, 16)
        );
        assert_eq!(
            ImageRect::cell((2, 1), (16, 24), (0, 0)),
            rect(32, 24, 16, 24)
        );
        assert_eq!(ImageRect::cell((1, 3), (8, 8), (4, 48)), rect(12, 72, 8, 8));
        // Past `u32`: saturated, so outside every image.
        let far = ImageRect::cell((u32::MAX, 2), (16, 16), (5, 0));
        assert_eq!(far, rect(u32::MAX, 32, 16, 16));
        assert!(!ImageInfo::new(u32::MAX, u32::MAX).holds(far));
        let low = ImageRect::cell((0, u32::MAX), (16, 2), (0, 1));
        assert_eq!(low, rect(0, u32::MAX, 16, 2));
    }

    #[test]
    fn an_image_holds_a_rectangle_whose_right_and_bottom_edges_are_inside() {
        assert!(SIZE.holds(rect(0, 0, 16, 8)));
        assert!(SIZE.holds(rect(8, 4, 8, 4)));
        assert!(SIZE.holds(rect(16, 8, 0, 0)));
        assert!(!SIZE.holds(rect(1, 0, 16, 8)));
        assert!(!SIZE.holds(rect(0, 1, 16, 8)));
        assert!(!SIZE.holds(rect(0, 0, 17, 8)));
        assert!(!SIZE.holds(rect(0, 0, 16, 9)));
        // Summed in `u64`: no edge wraps round to fit.
        assert!(!SIZE.holds(rect(u32::MAX, 0, 2, 1)));
        assert!(!SIZE.holds(rect(0, u32::MAX, 1, 2)));
    }
}
