//! The raster: a frame painted in software, the reference picture of a
//! [`GlyphBuffer`] that every backend must match. `shuyi-app`'s GPU
//! renderer is held to it, and [`compare`] is the one
//! comparison every backend's pixels go through. `frame-png`, the tool
//! contract and a game's PNG snapshots paint with it; a game may too, at
//! run time (a save's thumbnail, a photo mode). It takes decoded pictures:
//! decoding a file is the caller's (`shuyi-cli` decodes PNG). Its
//! pictures are [`shuyi_assets::image::Image`], what the image formats
//! decode, so a decoded picture is painted as it is.
//!
//! [`Painter`] is a software copy of `shuyi-app`'s renderer, pixel for
//! pixel at whole scales: the clear colour, cell backgrounds, `Under`
//! items in order (a painted picture, ADR-0078, from the frame's table,
//! as a sprite of the same pixels), glyphs tinted with their fg (a wide one over its two
//! cells, a wide one without its continuation as the fallback), `Over`
//! items in order (a gizmo, ADR-0085, as the runs of whole console pixels
//! [`GizmoItem::for_each_run`](crate::frame::GizmoItem::for_each_run)
//! gives);
//! and before all that, a backdrop's scene in its window (at half size,
//! drawn twice as big and every second pixel kept); and after all that,
//! the frame's [`Veil`](crate::frame::Veil), every pixel blended with its
//! colour at `alpha / 255`. Textures are
//! sampled at the nearest pixel, as the GPU does, and every pixel meets
//! what is beneath it by [`blend`](crate::frame::blend)'s integer rules:
//! laid over with its alpha, or added or multiplied as a sprite's or a
//! rectangle's [`Blend`] says. A sprite of a `Masking` draws where its buffer's masks say:
//! four flags a pixel of the picture each buffer draws into, its own. [`one_bit_picture`] paints a one-bit
//! frame black and white, and [`test_card`] is a generated test image for
//! sprite items. [`card`] is the render card: one frame with every kind of
//! thing a frame draws, which a backend draws to hold its pixels to the
//! raster's.
//!
//! Behind the `raster` feature (the tests have it anyway): the default
//! engine and a console's build don't need it.

use alloc::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use shuyi_assets::font::{FALLBACK_GLYPH, FontAtlasDef};
use shuyi_assets::image::sizes;
use shuyi_assets::image::{ImageId, ImageRect, ImageTable};

use crate::prelude::*;

use crate::frame::blend::{mul, mul_rgb};
use crate::frame::color::Rgb;
use crate::frame::glyph_buffer::{
    Backdrop, BackdropScale, Blend, GlyphBuffer, Item, Layer, Masking, Paint, PxRect, Rect, Sprite,
};
use crate::frame::onebit::{self, Frame};
use crate::frame::painted::{Painted, PaintedSprite, PaintedTable};

pub mod card;
mod masks;
pub mod test_card;

use masks::Masks;

/// The colour of what is missing, as in `shuyi-app` (macroquad's
/// `MAGENTA`): an image the painter lacks, a glyph the atlas lacks, and a
/// pixel over the tolerance in a [`Comparison`]'s `diff`.
pub const MISSING_COLOR: Rgb = Rgb::new(255, 0, 255);

/// `frame` as a black and white picture, each pixel `scale` × `scale`.
pub fn one_bit_picture(frame: &Frame, scale: u32) -> Image {
    let (width, height) = (onebit::WIDTH.unsigned_abs(), onebit::HEIGHT.unsigned_abs());
    let mut image = Image::filled(width * scale, height * scale, Rgb::new(0, 0, 0));
    let s = i64::from(scale);
    let at = |v: i64| i32::try_from(v / s).ok();
    for y in 0..i64::from(image.height) {
        for x in 0..i64::from(image.width) {
            if at(x)
                .zip(at(y))
                .is_some_and(|(x, y)| onebit::is_white(frame, x, y))
            {
                blend(&mut image, x, y, WHITE, u8::MAX);
            }
        }
    }
    image
}

/// A picture of four bytes a pixel: the image formats' (`shuyi-assets`),
/// so a picture a [`Formats`](shuyi_assets::format::Formats) registry
/// decodes paints as it is.
pub use shuyi_assets::image::Image;

/// `picture`'s pixels as RGBA ([`Painted::rgba_into`]).
pub fn of_painted(picture: &Painted) -> Image {
    let (width, height) = picture.size();
    let mut rgba = Vec::new();
    picture.rgba_into(&mut rgba);
    Image {
        width: u32::from(width),
        height: u32::from(height),
        rgba,
    }
}

/// The pixel of `image` at `(x, y)`, clamped to the picture (an empty
/// picture is transparent).
fn texel(image: &Image, x: i64, y: i64) -> [u8; 4] {
    if image.width == 0 || image.height == 0 {
        return [0; 4];
    }
    let clamp = |v: i64, size: u32| usize::try_from(v.clamp(0, i64::from(size) - 1)).unwrap_or(0);
    let i = (clamp(y, image.height) * image.width as usize + clamp(x, image.width)) * 4;
    [
        image.rgba[i],
        image.rgba[i + 1],
        image.rgba[i + 2],
        image.rgba[i + 3],
    ]
}

/// White, the colour a texture is multiplied by to stay as it is.
const WHITE: Rgb = Rgb::new(255, 255, 255);

/// Lays `color` with alpha `alpha` over the pixel of `image` at `(x, y)`
/// ([`Blend::Alpha`]). Off the picture it does nothing.
fn blend(image: &mut Image, x: i64, y: i64, color: Rgb, alpha: u8) {
    mix(image, (x, y), color, alpha, Blend::Alpha);
}

/// `color` with alpha `alpha` meeting the pixel of `image` at `(x, y)` as
/// `how` says ([`Blend::mix`]: in integers, rounded once). Off the
/// picture it does nothing.
fn mix(image: &mut Image, (x, y): (i64, i64), color: Rgb, alpha: u8, how: Blend) {
    let (Ok(x), Ok(y)) = (u32::try_from(x), u32::try_from(y)) else {
        return;
    };
    if x >= image.width || y >= image.height {
        return;
    }
    let i = (y as usize * image.width as usize + x as usize) * 4;
    let under = Rgb::new(image.rgba[i], image.rgba[i + 1], image.rgba[i + 2]);
    let Rgb { r, g, b } = how.mix(under, color, alpha);
    image.rgba[i..i + 4].copy_from_slice(&[r, g, b, 255]);
}

/// Fills `(x, y, w, h)` of `image` with `color`, solid.
fn fill(image: &mut Image, rect: (i64, i64, i64, i64), color: Rgb) {
    fill_as(image, rect, color, (u8::MAX, Blend::Alpha));
}

/// Fills `(x, y, w, h)` of `image` with `color` at `alpha`, meeting what
/// is under it as `how` says: a rectangle's opacity and blend.
fn fill_as(
    image: &mut Image,
    (x, y, w, h): (i64, i64, i64, i64),
    color: Rgb,
    (alpha, how): (u8, Blend),
) {
    for py in y..y + h {
        for px in x..x + w {
            mix(image, (px, py), color, alpha, how);
        }
    }
}

/// The font atlas and images, decoded, ready to render any number of
/// frames.
pub struct Painter {
    atlas: FontAtlasDef,
    atlas_image: Image,
    /// Background drawn behind the console; cells with this bg skip their
    /// fill, as in `app`.
    clear: Rgb,
    /// The images there are; the others draw as `MISSING_COLOR`.
    images: BTreeMap<ImageId, Image>,
    /// The smaller sizes of the images that list some: their longer sides,
    /// and the pictures in the same order.
    sizes: BTreeMap<ImageId, (Vec<u32>, Vec<Image>)>,
}

impl Painter {
    /// A painter of font atlas `atlas`, whose picture is `atlas_image`,
    /// with `images` (an image not among them draws as a `MISSING_COLOR`
    /// rectangle). `clear` is the console background (the palette's
    /// `black`).
    pub fn new(
        atlas: FontAtlasDef,
        atlas_image: Image,
        images: BTreeMap<ImageId, Image>,
        clear: Rgb,
    ) -> Self {
        Self {
            atlas,
            atlas_image,
            clear,
            images,
            sizes: BTreeMap::new(),
        }
    }

    /// This painter, with the smaller sizes `table` lists made of its
    /// images ([`sizes`]): a sprite of a whole picture drawn small is
    /// drawn from one, as the window draws it ([`Sprite::at_size`]).
    #[must_use]
    pub fn with_sizes(mut self, table: &ImageTable) -> Self {
        for (&id, image) in &self.images {
            let sides = table.sizes(id);
            if sides.is_empty() {
                continue;
            }
            let made = sides.iter().map(|&side| {
                let keep = || Ok::<_, core::convert::Infallible>(image.clone());
                let Ok(made) = sizes::made(&[], None, side, keep);
                made
            });
            let made: Vec<Image> = made.collect();
            self.sizes.insert(id, (sides.to_vec(), made));
        }
        self
    }

    /// Draws `buf` with each console pixel `scale` × `scale` pixels big.
    /// With a backdrop: the clear colour, the scene inside its
    /// window, then the console over it, as in `app`. Its veil last, over
    /// everything (a backdrop's scene's own isn't drawn). A
    /// [shake](GlyphBuffer::shake) moves the backdrop's window and the
    /// layers, not the veil: the picture keeps its size, what moves past
    /// an edge is cut off, and the edge left bare is the clear colour.
    pub fn render(&self, buf: &GlyphBuffer, scale: u32) -> Image {
        let s = i64::from(scale);
        let spec = buf.spec();
        let (cell_w, cell_h) = (i64::from(spec.cell_w) * s, i64::from(spec.cell_h) * s);
        let width = u32::try_from(i64::from(buf.width()) * cell_w).unwrap_or(0);
        let height = u32::try_from(i64::from(buf.height()) * cell_h).unwrap_or(0);
        let mut out = Image::filled(width, height, self.clear);
        let pictures = buf.pictures();
        // A shake moves all but the veil; what goes past an edge is cut off.
        let (dx, dy) = buf.shake();
        let corner = (i64::from(dx) * s, i64::from(dy) * s);
        if let Some(backdrop) = buf.backdrop() {
            self.draw_backdrop(&mut out, backdrop, pictures, (scale, corner));
        }
        // Over a scene, a cell in the clear colour must hide it.
        let all_fills = buf.backdrop().is_some();
        self.draw_layers(&mut out, (buf, pictures), corner, s, all_fills);
        // A veil at alpha 0 leaves every pixel as it was (`Blend::mix`).
        if let Some(veil) = buf.veil() {
            for y in 0..i64::from(out.height) {
                for x in 0..i64::from(out.width) {
                    blend(&mut out, x, y, veil.color, veil.alpha);
                }
            }
        }
        out
    }

    /// Draws `backdrop`'s scene in its window of `out`: every scene pixel
    /// `zoom × scale` pixels big, placed by [`Backdrop::scene_offset`],
    /// the window moved by `shake` pixels.
    /// The scene is drawn into a picture the size of the window, which
    /// clips it, and that is copied in. Its painted items show the frame's
    /// `pictures`.
    ///
    /// At [`BackdropScale::Half`] the picture is twice the window's size,
    /// the scene drawn into it at `scale` pixels a scene pixel from twice
    /// the offset, and the window keeps the top-left pixel of each 2 × 2
    /// block of it: nearest, no smoothing.
    fn draw_backdrop(
        &self,
        out: &mut Image,
        backdrop: &Backdrop,
        pictures: &PaintedTable,
        (scale, shake): (u32, (i64, i64)),
    ) {
        let s = i64::from(scale);
        let clip = backdrop.clip_px();
        let half = backdrop.scale() == BackdropScale::Half;
        let step = if half { 2 } else { 1 };
        let size = |v: i32| u32::try_from(i64::from(v) * s * step).unwrap_or(0);
        let mut window = Image::filled(size(clip.w), size(clip.h), self.clear);
        let (dx, dy) = backdrop.scene_offset(scale);
        let scene_px = i64::from(backdrop.zoom()) * s;
        self.draw_layers(
            &mut window,
            (backdrop.scene(), pictures),
            (dx.saturating_mul(step), dy.saturating_mul(step)),
            scene_px,
            false,
        );
        let (left, top) = (
            i64::from(clip.x) * s + shake.0,
            i64::from(clip.y) * s + shake.1,
        );
        let (width, height) = (i64::from(clip.w) * s, i64::from(clip.h) * s);
        for y in 0..height {
            for x in 0..width {
                let [r, g, b, _] = texel(&window, x * step, y * step);
                blend(out, left + x, top + y, Rgb::new(r, g, b), u8::MAX);
            }
        }
    }

    /// Draws `buf`'s cells and items into `out` with its top-left corner
    /// at `corner` and each of its pixels `px` × `px` big: cell
    /// backgrounds (all of them if `all_fills`, else all but those in the
    /// clear colour; never a see-through cell's), `Under` items, glyphs,
    /// `Over` items. Its painted items show `pictures`, the frame's.
    fn draw_layers(
        &self,
        out: &mut Image,
        (buf, pictures): (&GlyphBuffer, &PaintedTable),
        corner: (i64, i64),
        px: i64,
        all_fills: bool,
    ) {
        let spec = buf.spec();
        let (cell_w, cell_h) = (i64::from(spec.cell_w) * px, i64::from(spec.cell_h) * px);
        let at = |x: i32, y: i32| {
            (
                corner.0 + i64::from(x) * cell_w,
                corner.1 + i64::from(y) * cell_h,
            )
        };
        let cells = || {
            (0..i32::from(buf.height())).flat_map(move |y| {
                (0..i32::from(buf.width()))
                    .filter_map(move |x| buf.get(x, y).map(|cell| (at(x, y), cell)))
            })
        };
        for ((x, y), cell) in cells() {
            if !cell.see_through && (all_fills || cell.bg != self.clear) {
                fill(out, (x, y, cell_w, cell_h), cell.bg);
            }
        }
        // The buffer's own masks, shared by its two layers.
        let masks = &mut Masks::new(out.width, out.height);
        self.draw_items(out, (buf, pictures, masks), Layer::Under, corner, px);
        for (cx, cy, cell, wide) in buf.glyphs() {
            if cell.glyph == ' ' {
                continue;
            }
            let set = buf.widths().wide_font();
            let Some((rect, fg, cells)) = self.atlas_cell(cell.glyph, cell.fg, wide, set) else {
                continue;
            };
            let style = buf.glyph_style(cx, cy);
            let (rect, strikes) = self
                .atlas
                .bold_strikes(cell.glyph, rect, style.bold && !wide);
            #[allow(clippy::cast_precision_loss)] // atlas coordinates are small
            let src = [rect.x, rect.y, rect.w, rect.h].map(|v| v as f32);
            let (x, y) = at(cx, cy);
            let (x, y) = (x + i64::from(style.dx) * px, y + i64::from(style.dy) * px);
            let apart = i64::from(buf.glyph_scale()) * px;
            for strike in 0..i64::from(strikes) {
                blit(
                    out,
                    &self.atlas_image,
                    src,
                    (x + strike * apart, y, cell_w * cells, cell_h),
                    false,
                    Paint::Image,
                    (fg, u8::MAX),
                );
            }
        }
        self.draw_items(out, (buf, pictures, masks), Layer::Over, corner, px);
    }

    /// Draws `buf`'s items of `layer`, in order, from `corner`, each of
    /// the buffer's pixels `scale` big, its painted items from `pictures`,
    /// its sprites reading and leaving `masks`.
    fn draw_items(
        &self,
        out: &mut Image,
        (buf, pictures, masks): (&GlyphBuffer, &PaintedTable, &mut Masks),
        layer: Layer,
        corner: (i64, i64),
        scale: i64,
    ) {
        for item in buf.items().iter().filter(|item| item.layer() == layer) {
            let to_px = |r: PxRect| {
                (
                    corner.0 + i64::from(r.x) * scale,
                    corner.1 + i64::from(r.y) * scale,
                    i64::from(r.w) * scale,
                    i64::from(r.h) * scale,
                )
            };
            match item {
                Item::Rect(rect) => fill_as(
                    out,
                    to_px(rect.rect),
                    rect.color,
                    (rect.opacity, rect.blend),
                ),
                // In screen pixels: a half-step nine-slice's part is laid
                // out there, any other sprite only scaled.
                Item::Sprite(sprite) => {
                    // Picked by its rectangle in the buffer's pixels, so
                    // every scale shows the same size.
                    let (image, sprite) = self.sized(sprite);
                    for part in sprite.on_screen(u32::try_from(scale).unwrap_or(1)) {
                        let c = part.clip;
                        let at = (corner.0 + i64::from(c.x), corner.1 + i64::from(c.y));
                        let dest = (at.0, at.1, c.w.into(), c.h.into());
                        self.draw_sprite(out, (&part, image), dest, (masks, scale));
                    }
                }
                Item::Painted(painted) => draw_painted(out, painted, pictures, to_px(painted.clip)),
                // In whole console pixels, by `frame::shape`'s rules.
                Item::Gizmo(gizmo) => gizmo.for_each_run(|y, x0, x1| {
                    fill(out, to_px(Rect::new(x0, y, x1 - x0, 1)), gizmo.color);
                }),
            }
        }
    }

    /// `sprite` as it is drawn, with the picture it is drawn from, if the
    /// painter has its image: a smaller size of it, or the image itself.
    fn sized(&self, sprite: &Sprite) -> (Option<&Image>, Sprite) {
        let image = self.images.get(&sprite.image);
        let smaller = self.sizes.get(&sprite.image).and_then(|(sides, made)| {
            let (side, sprite) = sprite.at_size(image?.info(), sides)?;
            let at = sides.iter().position(|&s| s == side)?;
            Some((Some(made.get(at)?), sprite))
        });
        smaller.unwrap_or((image, *sprite))
    }

    /// Draws the visible part of `sprite` into `dest`: the matching part
    /// of `image`, or a `MISSING_COLOR` rectangle. Its masking reads and
    /// leaves `masks`, a console pixel `scale` pixels big.
    fn draw_sprite(
        &self,
        out: &mut Image,
        (sprite, image): (&Sprite, Option<&Image>),
        dest: (i64, i64, i64, i64),
        (masks, scale): (&mut Masks, i64),
    ) {
        let Some(image) = image else {
            fill(out, dest, MISSING_COLOR);
            return;
        };
        // Darker as the sprite's brightness has it (game ADR-0075).
        let bright = sprite.brightness;
        let src = sprite.clipped_src();
        let how = How {
            blend: sprite.blend,
            masking: sprite.masking,
            masks,
            scale,
        };
        blit_as(
            out,
            image,
            src,
            dest,
            (sprite.flip_x, sprite.paint),
            (Rgb::new(bright, bright, bright), sprite.opacity),
            Some(how),
        );
    }

    /// Where to find `glyph` in the atlas, what colour to tint it and how
    /// many cells it covers: `fg` over both cells for a wide glyph whose
    /// continuation follows it (`wide`), from the language's wide set `set`
    /// first ([`FontAtlasDef::wide_cell`]), over one for a narrow glyph, or
    /// the fallback glyph in `MISSING_COLOR` over one.
    fn atlas_cell(
        &self,
        glyph: char,
        fg: Rgb,
        wide: bool,
        set: Option<&str>,
    ) -> Option<(ImageRect, Rgb, i64)> {
        // A narrow glyph is never looked up in the wide sets: most cells
        // are narrow, and a lookup costs a search of every set (3244).
        if wide && let Some(rect) = self.atlas.wide_rect_in(set, glyph) {
            return Some((rect, fg, 2));
        }
        if let Some(rect) = self.atlas.glyph_rect(glyph) {
            return Some((rect, fg, 1));
        }
        Some((self.atlas.glyph_rect(FALLBACK_GLYPH)?, MISSING_COLOR, 1))
    }
}

/// Draws the visible part of `painted` into `dest` from its picture in
/// `pictures`, as a sprite of the same pixels draws (ADR-0078): or a
/// `MISSING_COLOR` rectangle if the table lacks it.
fn draw_painted(
    out: &mut Image,
    painted: &PaintedSprite,
    pictures: &PaintedTable,
    dest: (i64, i64, i64, i64),
) {
    let Some(picture) = pictures.get(painted.picture) else {
        fill(out, dest, MISSING_COLOR);
        return;
    };
    let bright = painted.brightness;
    blit(
        out,
        &of_painted(picture),
        painted.clipped_src(),
        dest,
        false,
        Paint::Image,
        (Rgb::new(bright, bright, bright), u8::MAX),
    );
}

/// Stretches the `src` part of `image` (`[x, y, w, h]` in image pixels)
/// over `dest` in `out`, mirrored if `flip_x`, each texel coloured as
/// `paint`, then multiplied by `tint`'s colour, and laid over with its
/// alpha times `tint`'s opacity ([`blend::mul`](crate::frame::blend::mul)
/// each). Each pixel takes the texel under its centre, as nearest
/// sampling does.
fn blit(
    out: &mut Image,
    image: &Image,
    src: [f32; 4],
    dest: (i64, i64, i64, i64),
    flip_x: bool,
    paint: Paint,
    tint: (Rgb, u8),
) {
    blit_as(out, image, src, dest, (flip_x, paint), tint, None);
}

/// How a sprite's pixels go into the picture: its blend and masking, the
/// buffer's masks, and a console pixel's size in the picture's pixels.
struct How<'a> {
    blend: Blend,
    masking: Masking,
    masks: &'a mut Masks,
    scale: i64,
}

/// [`blit`], each pixel drawn as `how` says (laid over, unmasked, if
/// `None`).
#[allow(clippy::cast_precision_loss)] // pixel counts are small
fn blit_as(
    out: &mut Image,
    image: &Image,
    src: [f32; 4],
    (left, top, width, height): (i64, i64, i64, i64),
    (flip_x, paint): (bool, Paint),
    (tint, opacity): (Rgb, u8),
    mut how: Option<How<'_>>,
) {
    let [src_x, src_y, src_w, src_h] = src;
    for dy in 0..height {
        let tex_y = src_y + (dy as f32 + 0.5) / height as f32 * src_h;
        for dx in 0..width {
            let across = (dx as f32 + 0.5) / width as f32;
            let tex_x = if flip_x {
                src_x + src_w * (1.0 - across)
            } else {
                src_x + src_w * across
            };
            #[allow(clippy::cast_possible_truncation)] // floored image coordinates
            let texel = texel(image, tex_x.floor() as i64, tex_y.floor() as i64);
            let color = mul_rgb(paint.apply(Rgb::new(texel[0], texel[1], texel[2])), tint);
            let alpha = mul(texel[3], opacity);
            let at = (left + dx, top + dy);
            let meet = match &mut how {
                Some(how) => {
                    how.masks.leave(how.masking, at, texel[3]);
                    if !how.masks.shows(how.masking, at, how.scale) {
                        continue;
                    }
                    how.blend
                }
                None => Blend::Alpha,
            };
            mix(out, at, color, alpha, meet);
        }
    }
}

/// How far a backend's picture may be from the reference and still pass
/// [`compare`]. Read from a plan file as `(channel: 4)`; a key left out
/// takes its default.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
// Built with `Tolerance::new` and `with_pixels`, or `default()`: it may grow
// (ADR-0039), and no constructor takes both numbers (ADR-0151).
#[non_exhaustive]
pub struct Tolerance {
    /// The most a colour channel of a pixel may differ (0 to 255) before
    /// the pixel counts as different.
    pub channel: u8,
    /// How many pixels may differ.
    pub pixels: u32,
}

impl Tolerance {
    /// Up to `channel` in each colour channel, and no pixel past that.
    #[must_use]
    pub const fn new(channel: u8) -> Self {
        Self { channel, pixels: 0 }
    }

    /// The same tolerance, with up to `pixels` pixels past the channel's.
    #[must_use]
    pub const fn with_pixels(mut self, pixels: u32) -> Self {
        self.pixels = pixels;
        self
    }
}

impl Default for Tolerance {
    /// 2 in each channel (a GPU's rounding), and no pixel past that.
    fn default() -> Self {
        Self::new(2)
    }
}

/// What [`compare`] found. Over pictures of different sizes, every field
/// but `same_size` covers the top-left area both share.
#[derive(Debug, Clone, PartialEq, Eq)]
// Made by `compare` alone: it may grow (ADR-0039).
#[non_exhaustive]
pub struct Comparison {
    /// Whether the two pictures are the same size.
    pub same_size: bool,
    /// How many pixels differ by more than `tolerance.channel` in some
    /// colour channel (alpha is ignored: a window has none).
    pub over: u32,
    /// The largest difference in any colour channel of any pixel.
    pub worst: u8,
    /// The first pixel counted in `over`, in row order.
    pub first: Option<(u32, u32)>,
    /// The reference with every colour channel halved, and each pixel
    /// counted in `over` in [`MISSING_COLOR`].
    pub diff: Image,
    /// The tolerance compared with.
    pub tolerance: Tolerance,
}

impl Comparison {
    /// Whether the pictures match: the same size, and no more pixels over
    /// the tolerance than it allows.
    pub fn passes(&self) -> bool {
        self.same_size && self.over <= self.tolerance.pixels
    }
}

/// Compares a backend's picture, `window`, with the `reference` the
/// raster painted, pixel by pixel, within `tolerance`.
pub fn compare(window: &Image, reference: &Image, tolerance: Tolerance) -> Comparison {
    let width = window.width.min(reference.width);
    let height = window.height.min(reference.height);
    let mut diff = Image {
        width,
        height,
        rgba: Vec::with_capacity(width as usize * height as usize * 4),
    };
    let (mut over, mut worst, mut first) = (0, 0, None);
    for y in 0..height {
        for x in 0..width {
            let (Some(seen), Some(want)) = (window.pixel(x, y), reference.pixel(x, y)) else {
                continue;
            };
            let most = (0..3).map(|c| seen[c].abs_diff(want[c])).max().unwrap_or(0);
            worst = worst.max(most);
            if most > tolerance.channel {
                over += 1;
                first = first.or(Some((x, y)));
                let Rgb { r, g, b } = MISSING_COLOR;
                diff.rgba.extend([r, g, b, 255]);
            } else {
                diff.rgba
                    .extend([want[0] / 2, want[1] / 2, want[2] / 2, 255]);
            }
        }
    }
    Comparison {
        same_size: (window.width, window.height) == (reference.width, reference.height),
        over,
        worst,
        first,
        diff,
        tolerance,
    }
}

#[cfg(test)]
mod blend_tests;
#[cfg(test)]
mod half_tests;
#[cfg(test)]
mod mask_tests;
#[cfg(test)]
mod outline_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod size_tests;
