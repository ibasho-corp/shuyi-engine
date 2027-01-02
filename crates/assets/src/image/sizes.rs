//! A picture's smaller sizes, made ahead of the draw: its
//! `.meta` file, or a folder's `_folder.meta`, lists them, as
//! `(sizes: (px: [32, 16]))`, each the longer side in pixels. Each is the
//! picture downscaled by a box filter in integers ([`downscale`]), so the
//! same picture gives the same bytes everywhere. A backend draws a sprite
//! of a whole picture from the smallest size not under the longer side of
//! its draw rectangle ([`pick`]), nearest-neighbour as ever.
//!
//! [`ImageTable::load`](super::ImageTable::load) reads the list. A pack
//! holds the sizes made, each at [`made_path`]
//! ([`Bake::bake`](crate::pack::Bake::bake)); a run from loose files makes
//! one the first time a sprite asks for it ([`made`]). A one-bit picture in
//! a PNG's place has no sizes.
use crate::prelude::*;

use serde::{Deserialize, Serialize};

use super::{Image, ImageInfo, MAX_SIDE};
use crate::bitmap::Bitmap;
use crate::bundle::Bundle;
use crate::error::ContentError;
use crate::fnv::Hasher;
use crate::format::{AssetPath, DecodeCx, Formats, read_now};
use crate::import_settings::ImportSettings;

/// The sizes to make of a picture: the `sizes` section of its settings
/// file, `(sizes: (px: [32, 16]))`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
#[non_exhaustive]
pub struct SizesSettings {
    /// The sizes, each the longer side in pixels, under the picture's own.
    pub px: Vec<u32>,
}

impl SizesSettings {
    /// The sizes `px`.
    #[must_use]
    pub const fn new(px: Vec<u32>) -> Self {
        Self { px }
    }

    /// The sizes in order, each once, if a picture of `source`'s size may
    /// have them: none 0, each under its longer side. Otherwise what is
    /// wrong, in plain words.
    pub fn checked(mut self, source: ImageInfo) -> Result<Vec<u32>, String> {
        self.px.sort_unstable();
        self.px.dedup();
        let ImageInfo { width, height } = source;
        match (self.px.first(), self.px.last()) {
            (Some(0), _) => Err("sizes: a size is greater than 0".to_owned()),
            (_, Some(&most)) if most >= width.max(height) => Err(format!(
                "sizes: {most} isn't smaller than the picture, {width}×{height} px"
            )),
            _ => Ok(self.px),
        }
    }
}

impl ImportSettings for SizesSettings {
    const SECTION: &str = "sizes";
}

/// The size of the picture made of one of size `source` with a longer side
/// of `side`: the other side in proportion, rounded half up, at least 1.
///
/// ```
/// use shuyi_assets::image::ImageInfo;
/// use shuyi_assets::image::sizes::made_info;
///
/// assert_eq!(made_info(ImageInfo::new(64, 32), 32), ImageInfo::new(32, 16));
/// ```
#[must_use]
pub fn made_info(source: ImageInfo, side: u32) -> ImageInfo {
    let long = source.width.max(source.height).max(1);
    let scaled = |v: u32| {
        let twice = 2 * u64::from(v) * u64::from(side) + u64::from(long);
        u32::try_from(twice / (2 * u64::from(long)))
            .unwrap_or(u32::MAX)
            .max(1)
    };
    ImageInfo::new(scaled(source.width), scaled(source.height))
}

/// Which of `sizes` a picture whose longer side is `source` is drawn from
/// in a rectangle whose longer side is `dest`: the smallest not under
/// `dest`, or `None` for the picture itself.
///
/// ```
/// use shuyi_assets::image::sizes::pick;
///
/// assert_eq!(pick(&[16, 32], 64, 20), Some(32));
/// assert_eq!(pick(&[16, 32], 64, 33), None);
/// ```
#[must_use]
pub fn pick(sizes: &[u32], source: u32, dest: u32) -> Option<u32> {
    sizes
        .iter()
        .copied()
        .filter(|&side| side >= dest && side < source)
        .min()
}

/// `rgba`, a `width` × `height` picture of RGBA8 pixels, downscaled to
/// `out`'s width and height, in integers (ADR-0061). Each pixel out is the
/// mean of the pixels of its rectangle in, from `x * width / out_w` up to
/// `(x + 1) * width / out_w` (and the same down), in premultiplied alpha,
/// so a transparent pixel adds nothing to the colour beside it; each mean
/// is rounded half up.
#[must_use]
pub fn downscale(width: u32, height: u32, rgba: &[u8], out: (u32, u32)) -> Vec<u8> {
    let (out_w, out_h) = out;
    let bounds = |at: u32, whole: u32, parts: u32| {
        let from = u64::from(at) * u64::from(whole) / u64::from(parts);
        let to = (u64::from(at) + 1) * u64::from(whole) / u64::from(parts);
        (from, to.max(from + 1))
    };
    let mut made = Vec::with_capacity(4 * out_w as usize * out_h as usize);
    for y in 0..out_h {
        let (top, bottom) = bounds(y, height, out_h);
        for x in 0..out_w {
            let (left, right) = bounds(x, width, out_w);
            // The sum of alpha, and of each colour times its alpha.
            let (mut alpha, mut colour) = (0_u64, [0_u64; 3]);
            for row in top..bottom {
                for column in left..right {
                    let at = usize::try_from(4 * (row * u64::from(width) + column))
                        .unwrap_or(usize::MAX);
                    let Some(pixel) = rgba.get(at..at.saturating_add(4)) else {
                        continue;
                    };
                    let a = u64::from(pixel[3]);
                    alpha += a;
                    for (sum, &c) in colour.iter_mut().zip(pixel) {
                        *sum += u64::from(c) * a;
                    }
                }
            }
            let count = (bottom - top) * (right - left);
            for sum in colour {
                made.push(if alpha == 0 { 0 } else { half_up(sum, alpha) });
            }
            made.push(half_up(alpha, count));
        }
    }
    made
}

/// `sum / count`, rounded half up, as a byte: the mean of bytes is one.
fn half_up(sum: u64, count: u64) -> u8 {
    u8::try_from((2 * sum + count) / (2 * count)).unwrap_or(u8::MAX)
}

/// Where a pack holds size `side` of the picture at `path`:
/// `images/gem.png@16`, a name no format claims.
#[must_use]
pub fn made_path(path: &str, side: u32) -> String {
    format!("{path}@{side}")
}

/// The first bytes of a made size's file.
const MAGIC: &[u8; 8] = b"SHSIZE1\0";

/// The hash of a source file's bytes, which its made sizes keep.
fn hash_of(source: &[u8]) -> u64 {
    let mut hash = Hasher::new();
    hash.sized(source);
    hash.finish()
}

/// A made size's file: [`MAGIC`], the source file's hash, the width, the
/// height (each little-endian), then the RGBA bytes.
fn encode(source: &[u8], made: &Image) -> Vec<u8> {
    let mut bytes = MAGIC.to_vec();
    bytes.extend(hash_of(source).to_le_bytes());
    bytes.extend(made.width.to_le_bytes());
    bytes.extend(made.height.to_le_bytes());
    bytes.extend(&made.rgba);
    bytes
}

/// The picture in made size file `bytes`, if it was made from `source` and
/// its longer side is `side`.
fn decode(bytes: &[u8], source: &[u8], side: u32) -> Option<Image> {
    let rest = bytes.strip_prefix(MAGIC)?;
    let (&hash, rest) = rest.split_first_chunk::<8>()?;
    let (&width, rest) = rest.split_first_chunk::<4>()?;
    let (&height, rgba) = rest.split_first_chunk::<4>()?;
    let (width, height) = (u32::from_le_bytes(width), u32::from_le_bytes(height));
    let fits = width.max(height) == side && side <= MAX_SIDE;
    (fits
        && u64::from_le_bytes(hash) == hash_of(source)
        && rgba.len() as u64 == 4 * u64::from(width) * u64::from(height))
    .then(|| Image {
        width,
        height,
        rgba: rgba.to_vec(),
    })
}

/// `picture` downscaled to a longer side of `side`.
fn of(picture: &Image, side: u32) -> Image {
    let ImageInfo { width, height } = made_info(picture.info(), side);
    Image {
        width,
        height,
        rgba: downscale(
            picture.width,
            picture.height,
            &picture.rgba,
            (width, height),
        ),
    }
}

/// Size `side` of the picture file whose bytes are `source`: read from
/// `packed`, the file at its [`made_path`], if that was made from these
/// bytes, else made from what `decode_source` gives.
pub fn made<E>(
    source: &[u8],
    packed: Option<&[u8]>,
    side: u32,
    decode_source: impl FnOnce() -> Result<Image, E>,
) -> Result<Image, E> {
    match packed.and_then(|bytes| decode(bytes, source, side)) {
        Some(picture) => Ok(picture),
        None => decode_source().map(|picture| of(&picture, side)),
    }
}

/// The made sizes a pack holds for the file at `path` of `bundle`, each at
/// its path: none unless it is a picture `formats` reads the pixels of and
/// its settings list sizes.
pub(crate) fn files(
    formats: &Formats,
    bundle: &Bundle,
    path: &str,
) -> Result<Vec<(String, Vec<u8>)>, Vec<ContentError>> {
    if !formats.claims::<Image>(path) {
        return Ok(Vec::new());
    }
    let file = AssetPath::in_bundle(bundle, path);
    let cx = DecodeCx::in_bundle(bundle).with_limits(formats.limits);
    let settings = cx.import_settings::<SizesSettings>(&file)?;
    if settings.px.is_empty() {
        return Ok(Vec::new());
    }
    let source = read_now(bundle, path).map_err(|e| vec![e])?;
    if Bitmap::is_bitmap(&source) {
        return Ok(Vec::new());
    }
    let picture = formats.decode::<Image>(&file, &source, &cx)?;
    let sizes = settings
        .checked(picture.info())
        .map_err(|message| vec![ContentError::new(file.shown(), message)])?;
    Ok(sizes
        .into_iter()
        .map(|side| {
            let bytes = encode(&source, &of(&picture, side));
            (made_path(path, side), bytes)
        })
        .collect())
}

#[cfg(test)]
mod tests;
