//! Blits a [`GlyphBuffer`] to the window with the font atlas:
//! integer-scaled, centred, black letterbox; or, for a game that fills the
//! window ([`ScaleMode::Fit`], ADR-0140), drawn at a whole scale into a
//! texture that is then stretched to fill with linear filtering ("sharp
//! bilinear": a pixel's edge blends over one window pixel at most). The buffer's items are drawn
//! scaled, as if in the order they were added (`order`): `Under` ones after the cell
//! backgrounds, `Over` ones after the glyphs. A rectangle is a
//! fill at its opacity; a sprite is part of an image's texture, or of a
//! recoloured copy of it when the sprite is solid, dimmed or shaded,
//! drawn multiplied by a colour: a solid paint's, a tinted one's
//! (`Paint::Tinted` makes no copy), or white, darkened by its
//! brightness. A rectangle or a sprite added or multiplied takes its
//! blend's material (`masks`). A buffer's backdrop, a second buffer
//! panned and zoomed, is drawn the same way inside its window, behind the
//! console. A wide glyph (its continuation cell after it) is one quad over
//! both its cells, as the raster paints it. A painted picture (ADR-0078) is
//! a texture of its own, uploaded only in a frame whose revision moved
//! (`PaintedTextures`, in `painted.rs`), drawn with nearest-pixel sampling.
//! An image's texture is made the first frame a sprite draws it
//! (`ImageTextures`, in `image_textures.rs`; ADR-0128 §5). A sprite of a
//! whole image drawn small is drawn from one of the smaller sizes the
//! image lists ([`Renderer::set_sizes`]), as `frame-png` draws it. A sprite
//! atlas's page is a painted picture (`shuyi_ui::frame::atlas`, ADR-0157):
//! uploaded the first frame a sprite draws it, and again in a frame
//! whose page changed.
//!
//! A frame equal to the last one ([`Renderer::draw_again`]) isn't painted
//! again on native: its picture is kept in a texture at the first repeat,
//! and shown from it as one quad (`repeats`, ADR-0326).
//!
//! A picture's pixels come from `pixels`: a PNG decoded by macroquad, any
//! other file by the formats of `Formats::standard()`, those whose feature
//! of `shuyi-assets` the game turns on (JPEG, WebP, QOI, JPEG XL). The
//! font atlas stays a PNG.

use std::borrow::Cow;
use std::collections::{HashMap, HashSet};

use macroquad::prelude::*;
use shuyi_assets::font::{FALLBACK_GLYPH, FontAtlasDef};
use shuyi_assets::format::{AssetPath, DecodeCx, Formats};
use shuyi_assets::image::{
    self as assets_image, ImageId, ImageInfo, ImageRect, ImageTable, PNG_SIGNATURE, sizes,
};
use shuyi_ui::frame::Rgb;
use shuyi_ui::frame::console::{ConsoleSpec, Layout, Placement, ScaleMode, frame_of, place};
use shuyi_ui::frame::glyph_buffer::{
    Backdrop, BackdropScale, GlyphBuffer, Item, Layer, Masking, Overlay, Paint, Sprite,
};
use shuyi_ui::frame::painted::{PaintedSprite, PaintedTable};

use crate::image_textures::{ImageTextures, Missing, Read, Recolour};
use crate::painted::PaintedTextures;
use crate::pictures::{Fresh, Remake, src_fits};
use crate::repeats::{Repeats, Step};
use crate::window::view;

mod masks;
mod order;
mod target;

use masks::{Masks, Pass, edge_reach, material_for};
use order::{Alike, Order};
use target::Target;
#[cfg(any(feature = "link", feature = "capture"))]
pub(crate) use target::screen_data;
pub(crate) use target::{Stretch, viewport_camera};

/// The colour of what is missing: the fallback glyph drawn for a glyph the
/// atlas lacks, and the rectangle drawn for a sprite whose image has no
/// texture.
const MISSING_COLOR: Color = MAGENTA;

/// The recoloured copy a sprite painted `paint` is drawn from (`None`:
/// the image's own texture), and the colour it is multiplied by, before
/// its brightness. A tint is that colour: it never makes a copy, so it
/// costs nothing to change every frame.
fn paint_choice(paint: Paint) -> (Option<Recolour>, Rgb) {
    let white = Rgb::new(255, 255, 255);
    match paint {
        Paint::Solid(color) => (Some(Recolour::Silhouette), color),
        Paint::Dimmed => (Some(Recolour::Dimmed), white),
        Paint::Shaded(light) => (Some(Recolour::Shaded(light)), white),
        Paint::Tinted(tint) => (None, tint),
        // `Paint::Image`, and a paint newer than this backend: the
        // image's own colours.
        _ => (None, white),
    }
}

/// Whether a frame equal to the last one is shown from a texture: not on
/// the web.
const KEEPS_FRAMES: bool = !cfg!(target_arch = "wasm32");

/// What a frame's pixels hang on besides its buffer and the textures: a
/// frame where any of it differs is painted again.
#[derive(Debug, Clone, Copy, PartialEq)]
struct WindowSide {
    /// The window in physical pixels.
    window: (u32, u32),
    dpi: f32,
    /// Where the console is in it, and at what scale.
    placed: Placement,
    clear: Rgb,
}

/// Which solid cells get their background drawn.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Fills {
    /// All but those in the clear colour: it is already there.
    NotClear,
    /// Every one: something else may be behind them.
    All,
}

/// `fit` moved by a frame's shake of `(dx, dy)` console pixels: `scale`
/// physical pixels each. A shake is a few pixels and a scale small: past
/// `i16` and `u16` they are held there.
fn shaken(fit: &Layout, (dx, dy): (i32, i32)) -> Layout {
    let scale = f32::from(u16::try_from(fit.scale).unwrap_or(u16::MAX));
    let px =
        |d: i32| f32::from(i16::try_from(d).unwrap_or(if d < 0 { i16::MIN } else { i16::MAX }));
    Layout {
        offset_x: fit.offset_x + px(dx) * scale,
        offset_y: fit.offset_y + px(dy) * scale,
        ..*fit
    }
}

/// The size and the smaller sizes of each image that lists some.
type Sizes = HashMap<ImageId, (ImageInfo, Vec<u32>)>;

/// The smaller sizes `images` lists.
fn listed_sizes(images: &ImageTable) -> Sizes {
    images
        .ids()
        .filter(|&id| !images.sizes(id).is_empty())
        .filter_map(|id| Some((id, (images.info(id)?, images.sizes(id).to_vec()))))
        .collect()
}

/// Takes the smaller sizes `images` lists into `sizes`. Where they differ,
/// the next frame is painted, whatever it repeats.
fn relist<K: PartialEq>(sizes: &mut Sizes, repeats: &mut Repeats<K>, images: &ImageTable) {
    let listed = listed_sizes(images);
    if listed != *sizes {
        *sizes = listed;
        repeats.forget();
    }
}

/// `sprite` as it is drawn: from a smaller size of its image, with the
/// size's longer side, or as it is. An image saved at another size since
/// the start (`remade`) is picked for by that size.
fn sized(
    sizes: &Sizes,
    remade: &HashMap<ImageId, (u16, u16)>,
    sprite: &Sprite,
) -> (Option<u32>, Sprite) {
    let smaller = sizes.get(&sprite.image).and_then(|(info, made)| {
        let info = remade
            .get(&sprite.image)
            .map_or(*info, |&(w, h)| ImageInfo::new(w.into(), h.into()));
        sprite.at_size(info, made)
    });
    smaller.map_or((None, *sprite), |(side, sprite)| (Some(side), sprite))
}

/// Draws glyph buffers with a font atlas texture.
pub struct Renderer {
    texture: Texture2D,
    atlas: FontAtlasDef,
    /// Background drawn behind the console; cells with this bg skip their fill.
    clear: Rgb,
    /// Missing glyphs already logged, so each is reported once.
    warned: HashSet<char>,
    /// The images' textures and their recoloured copies, each made the
    /// first frame a sprite draws it.
    images: ImageTextures<Texture2D>,
    /// Images without a texture already logged, so each is reported once.
    warned_images: HashSet<ImageId>,
    /// The size of each image made again since the start, for what its
    /// sprites may show ([`src_fits`]).
    remade: HashMap<ImageId, (u16, u16)>,
    /// The smaller sizes of the images that list some
    /// ([`set_sizes`](Self::set_sizes)).
    sizes: Sizes,
    /// The textures of the frame's painted pictures.
    painted: PaintedTextures<Texture2D>,
    /// How the frame fills the window ([`set_scale`](Self::set_scale)).
    scale: ScaleMode,
    /// What a frame shown at a fraction is drawn into first, kept between
    /// frames ([`Stretch`]).
    stretch: Stretch,
    /// What a [half-size](BackdropScale::Half) backdrop's scene is drawn
    /// into at twice the size, kept between frames
    /// ([`draw_backdrop`](Self::draw_backdrop)).
    half: Stretch,
    /// Whether the frame is the last one again.
    repeats: Repeats<WindowSide>,
    /// The window's picture of a repeated frame at a whole scale, as big as
    /// the window: made at the first repeat, and given back when the
    /// window's size changes. One at a fraction is in `stretch`.
    kept: Stretch,
    /// Whether the frame being drawn lacks a picture whose file gave
    /// nothing yet: the next one reads it again.
    unread: bool,
    /// What decodes a picture that isn't a PNG ([`pixels`]).
    formats: Formats,
    /// The surface being drawn on and its camera, for the masks.
    pass: Pass,
    /// The buffer's masks, and the materials of masks and blends.
    masks: Masks,
    /// What orders a layer's items, its room kept between frames.
    order: Order<Alike>,
}

impl Renderer {
    /// Uploads the atlas image (`png`). `clear` is the console background
    /// (the palette's `black`). An image's texture is made the first frame
    /// a sprite draws it, from what `bytes` (the game's files by path)
    /// gives then (ADR-0128 §5): an image it gives nothing for is drawn
    /// in magenta and read again the next frame that draws it; one
    /// that can't be decoded is logged once and drawn so for the run.
    pub fn new(
        atlas: FontAtlasDef,
        png: &[u8],
        clear: Rgb,
        bytes: fn(&str) -> Option<Cow<'static, [u8]>>,
    ) -> Result<Self, String> {
        Self::with_files(atlas, png, clear, bytes)
    }

    /// [`new`](Self::new), with `bytes` any way of reading the files.
    pub(crate) fn with_files(
        atlas: FontAtlasDef,
        png: &[u8],
        clear: Rgb,
        bytes: impl Fn(&str) -> Option<Cow<'static, [u8]>> + 'static,
    ) -> Result<Self, String> {
        let formats = Formats::standard();
        let texture =
            upload(&formats, "font atlas", png).map_err(|e| format!("font atlas image: {e}"))?;
        let read: Read = Box::new(bytes);
        Ok(Self {
            texture,
            atlas,
            clear,
            warned: HashSet::new(),
            images: ImageTextures::new(read),
            warned_images: HashSet::new(),
            remade: HashMap::new(),
            sizes: HashMap::new(),
            painted: PaintedTextures::new(),
            scale: ScaleMode::Integer,
            stretch: Stretch::default(),
            half: Stretch::nearest(),
            repeats: Repeats::default(),
            kept: Stretch::nearest(),
            unread: false,
            formats,
            pass: Pass::Window,
            masks: Masks::default(),
            order: Order::default(),
        })
    }

    /// What decodes a picture that isn't a PNG ([`pixels`]).
    pub(crate) const fn formats(&self) -> &Formats {
        &self.formats
    }

    /// Makes the textures of `fresh` again, from pictures that decoded. A
    /// font's picture takes `font`, the game's atlas now. An image's
    /// recoloured copies are made again as sprites next need them.
    pub(crate) fn remake(&mut self, fresh: Vec<Fresh<Image>>, font: &FontAtlasDef) {
        self.repeats.forget();
        for Fresh {
            remake,
            decoded,
            bytes,
        } in fresh
        {
            let texture = texture_of(&decoded);
            match remake {
                Remake::Font => {
                    self.texture = texture;
                    self.atlas = font.clone();
                    self.warned.clear();
                }
                Remake::Image(id) => {
                    self.images.replace(id, texture, bytes);
                    self.remade.insert(id, (decoded.width, decoded.height));
                    self.warned_images.remove(&id);
                }
            }
        }
    }

    /// Draws a sprite of a whole image of `images` that lists smaller
    /// sizes from the one its draw rectangle fits ([`Sprite::at_size`]).
    /// A game's run calls it with its [`Look`](shuyi_platform::Look)'s
    /// images; without it every sprite draws its image itself.
    pub fn set_sizes(&mut self, images: &ImageTable) {
        relist(&mut self.sizes, &mut self.repeats, images);
    }

    /// `sprite` as it is drawn ([`sized`]).
    fn sized(&self, sprite: &Sprite) -> (Option<u32>, Sprite) {
        sized(&self.sizes, &self.remade, sprite)
    }

    /// Sets the console background (the palette's `black`), which a
    /// colour theme changes.
    pub fn set_clear(&mut self, clear: Rgb) {
        self.clear = clear;
    }

    /// Sets how the frame fills the window (the frame's
    /// [`scale`](shuyi_platform::Frame::scale)).
    pub fn set_scale(&mut self, scale: ScaleMode) {
        self.scale = scale;
    }

    /// Draws `buf` scaled to the current window size.
    ///
    /// The placement is computed in physical framebuffer pixels (the window
    /// is `high_dpi`), so the scale holds on scaled Windows displays;
    /// coordinates are divided by the DPI factor only because macroquad's
    /// default camera works in logical units. A placement at a whole scale
    /// is drawn straight into the window; one at a fraction is drawn at
    /// its [`draw_scale`](Placement::draw_scale) into a texture first
    /// (a render target kept between frames), then stretched into its rectangle.
    ///
    /// No rectangle is painted for the clear colour: at a whole scale the
    /// window is cleared to it and the bars around the console are
    /// painted black; at a fraction the texture is cleared to it, and the
    /// window black.
    ///
    /// With a backdrop the order is: the clear colour, the
    /// scene inside its window, then the console over it, whose
    /// see-through cells have no background.
    pub fn draw(&mut self, buf: &GlyphBuffer) {
        self.draw_step(buf, false);
    }

    /// Draws `buf`, equal to the one drawn last: the same pixels as
    /// [`draw`](Self::draw), shown from a texture where nothing else
    /// changed either (the window, the scale, the clear colour, a picture
    /// or the font). What is drawn over the frame is drawn again by who
    /// draws it.
    pub fn draw_again(&mut self, buf: &GlyphBuffer) {
        self.draw_step(buf, true);
    }

    /// Whether the last frame drawn was shown from a texture, for a check
    /// of [`draw_again`](Self::draw_again).
    #[cfg(feature = "capture")]
    pub fn shows_kept(&self) -> bool {
        self.repeats.is_kept()
    }

    /// [`draw`](Self::draw), or [`draw_again`](Self::draw_again) if `same`.
    fn draw_step(&mut self, buf: &GlyphBuffer, same: bool) {
        let dpi = screen_dpi_scale();
        let window = physical(view::size(), dpi);
        let placed = placement(buf.spec(), self.scale, view::size(), dpi);
        let whole = placed.is_whole(frame_of(buf.spec()));
        self.kept.keep_only(whole.then_some(window));
        let on = WindowSide {
            window,
            dpi,
            placed,
            clear: self.clear,
        };
        let step = self.repeats.next(same && KEEPS_FRAMES, on);
        match (step, whole) {
            (Step::Keep | Step::Shown, false) => {
                // The last frame was painted into it, at this size.
                view::clear(BLACK);
                self.stretch.show_placed(placed, dpi);
                return;
            }
            (Step::Keep, true) if self.kept.shows_as_is() => self.keep_whole(buf, placed, window),
            (Step::Shown, true) if self.kept.shows_as_is() => {}
            _ => {
                // Also a frame to keep, where the driver refused the
                // material that shows it.
                self.repeats.not_kept();
                return self.paint(buf, placed, window, dpi);
            }
        }
        #[allow(clippy::cast_precision_loss)] // whole pixels of a window
        let size = vec2(window.0 as f32 / dpi, window.1 as f32 / dpi);
        let params = DrawTextureParams {
            dest_size: Some(size),
            ..Default::default()
        };
        self.kept.show((0.0, 0.0), params);
    }

    /// Paints `buf` at the whole scale of `placed` into the kept texture,
    /// as big as the `window`: what it draws past the console (a shake, a
    /// moved glyph) is in it too.
    fn keep_whole(&mut self, buf: &GlyphBuffer, placed: Placement, window: (u32, u32)) {
        let target = self.kept.target_of(window);
        self.pass = Pass::Target(target.clone());
        self.pass.set();
        clear_background(color(self.clear));
        self.draw_whole(buf, placed, (window, 1.0), Surface::Target(&target));
        self.end_paint();
        self.pass = Pass::Window;
        self.pass.set();
    }

    /// Paints `buf` into the `window` (physical pixels, `dpi` to the
    /// camera's unit), at `placed`.
    fn paint(&mut self, buf: &GlyphBuffer, placed: Placement, window: (u32, u32), dpi: f32) {
        let frame = frame_of(buf.spec());
        if placed.is_whole(frame) {
            view::clear(color(self.clear));
            let height = (view::size().1 * dpi).round();
            self.pass = Pass::Window;
            self.draw_whole(buf, placed, (window, dpi), Surface::Window { height });
        } else {
            view::clear(BLACK);
            let mut stretch = core::mem::take(&mut self.stretch);
            stretch.draw(frame, placed, dpi, color(self.clear), |target| {
                let fit = Layout {
                    scale: placed.draw_scale,
                    offset_x: 0.0,
                    offset_y: 0.0,
                };
                self.pass = Pass::Target(target.clone());
                self.draw_frame(buf, &fit, 1.0, Surface::Target(target));
            });
            self.stretch = stretch;
        }
        self.end_paint();
    }

    /// A buffer is painted: lets go of the textures it didn't use, and of
    /// its picture if a file of it is still to be read.
    fn end_paint(&mut self) {
        self.painted.end_frame();
        self.masks.end_frame();
        if core::mem::take(&mut self.unread) {
            self.repeats.forget();
        }
    }

    /// Draws the bars around the console and `buf` in it, `placed` at a
    /// whole scale in the `window`, on `surface`, `dpi` physical pixels to
    /// the camera's unit.
    fn draw_whole(
        &mut self,
        buf: &GlyphBuffer,
        placed: Placement,
        (window, dpi): ((u32, u32), f32),
        surface: Surface<'_>,
    ) {
        for bar in bars(placed, window) {
            let [x, y, w, h] = in_units(bar, dpi);
            draw_rectangle(x, y, w, h, BLACK);
        }
        #[allow(clippy::cast_precision_loss)] // whole pixels of a window
        let fit = Layout {
            scale: placed.draw_scale,
            offset_x: placed.x as f32,
            offset_y: placed.y as f32,
        };
        self.draw_frame(buf, &fit, dpi, surface);
    }

    /// Draws `buf` with its top-left corner and scale `fit` (in physical
    /// pixels), on `surface`, already cleared to the clear colour where the
    /// console is: the backdrop, the layers,
    /// and last the frame's veil, one rectangle over the console in its
    /// colour at `alpha / 255` (ADR-0230). The backdrop and the layers are
    /// moved by the frame's [shake](GlyphBuffer::shake), times the scale.
    /// `dpi` turns physical pixels into the camera's units.
    fn draw_frame(&mut self, buf: &GlyphBuffer, fit: &Layout, dpi: f32, surface: Surface<'_>) {
        #[allow(clippy::cast_precision_loss)] // scale is small
        let scale = fit.scale as f32 / dpi;
        let (offset_x, offset_y) = (fit.offset_x / dpi, fit.offset_y / dpi);
        let pictures = buf.pictures();
        // A shake moves the backdrop's window and the layers, not the veil:
        // what moves past the console is drawn over the black around it.
        let shaken = shaken(fit, buf.shake());
        if let Some(backdrop) = buf.backdrop() {
            self.draw_backdrop(backdrop, pictures, &shaken, surface);
        }
        // Over a scene, a cell in the clear colour must hide it.
        let fills = if buf.backdrop().is_some() {
            Fills::All
        } else {
            Fills::NotClear
        };
        let corner = (shaken.offset_x / dpi, shaken.offset_y / dpi);
        self.draw_layers((buf, pictures), corner, (scale, dpi), fills);
        if let Some(veil) = buf.veil().filter(|veil| veil.alpha > 0) {
            let c = veil.color;
            draw_rectangle(
                offset_x,
                offset_y,
                f32::from(buf.width()) * f32::from(buf.spec().cell_w) * scale,
                f32::from(buf.height()) * f32::from(buf.spec().cell_h) * scale,
                Color::from_rgba(c.r, c.g, c.b, veil.alpha),
            );
        }
    }

    /// Draws `backdrop`'s scene in its window: every scene pixel
    /// `zoom × fit.scale` physical pixels big, placed on whole physical
    /// pixels ([`Backdrop::scene_offset`]).
    ///
    /// At [`BackdropScale::Half`] it is drawn as the raster draws it: at
    /// `fit.scale` a scene pixel, from twice the offset, into a target
    /// twice the window's size ([`Renderer::half`]), and the window then
    /// shows the top-left pixel of each 2 × 2 block of it, sampled at that
    /// pixel's centre (nearest). Drawn straight at half a physical pixel a
    /// scene pixel, its edges would split a physical pixel, and a
    /// multisampled window blends a split pixel.
    ///
    /// The window clips it with a camera whose view is exactly the window,
    /// one unit per physical pixel: what falls outside a camera's view
    /// isn't drawn. (macroquad's scissor is only reachable through an
    /// `unsafe` call, which this workspace forbids.) On the window, a
    /// viewport counts rows from the bottom; on a target, from its first
    /// row, which is the frame's top ([`Stretch`]). Its painted items show
    /// the frame's `pictures`. It gives the surface back its own camera.
    #[allow(
        clippy::cast_precision_loss,
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss
    )] // whole pixels
    fn draw_backdrop(
        &mut self,
        backdrop: &Backdrop,
        pictures: &PaintedTable,
        fit: &Layout,
        surface: Surface<'_>,
    ) {
        let scale = fit.scale as f32;
        let clip = backdrop.clip_px();
        let (x, y) = (
            fit.offset_x + clip.x as f32 * scale,
            fit.offset_y + clip.y as f32 * scale,
        );
        let (w, h) = (clip.w as f32 * scale, clip.h as f32 * scale);
        let (dx, dy) = backdrop.scene_offset(fit.scale);
        let half = (backdrop.scale() == BackdropScale::Half).then(|| {
            let size = ((2.0 * w) as u32, (2.0 * h) as u32);
            let target = self.half.target_of(size);
            self.pass = Pass::Target(target.clone());
            self.pass.set();
            clear_background(color(self.clear));
            self.draw_layers(
                (backdrop.scene(), pictures),
                (2.0 * dx as f32, 2.0 * dy as f32),
                (scale, 1.0),
                Fills::NotClear,
            );
            target
        });
        let (row, on) = match surface {
            Surface::Window { height } => (height - y - h, None),
            Surface::Target(target) => (y, Some(target.clone())),
        };
        self.pass = Pass::Viewport {
            size: (w, h),
            viewport: (x as i32, row as i32, w as i32, h as i32),
            on,
        };
        self.pass.set();
        match half {
            // Physical pixel `x`'s centre falls on the target's `2x + ½`:
            // the middle of the block's top-left pixel, never an edge. Not
            // blended: a see-through item drawn into the target left its
            // alpha under 1, but its colour is already blended there
            // (`Stretch::show`).
            Some(_) => self.half.show(
                (0.0, 0.0),
                DrawTextureParams {
                    dest_size: Some(vec2(w, h)),
                    source: Some(macroquad::math::Rect::new(-0.5, -0.5, 2.0 * w, 2.0 * h)),
                    ..Default::default()
                },
            ),
            None => self.draw_layers(
                (backdrop.scene(), pictures),
                (dx as f32, dy as f32),
                (f32::from(backdrop.zoom()) * scale, 1.0),
                Fills::NotClear,
            ),
        }
        self.pass = match surface {
            Surface::Window { .. } => Pass::Window,
            Surface::Target(target) => Pass::Target(target.clone()),
        };
        self.pass.set();
    }

    /// Draws `buf`'s cells and items with its top-left corner at `origin`
    /// and each of its pixels `scale` big, `unit` physical pixels to the
    /// camera's one: cell backgrounds (`fills` says which; never a
    /// see-through cell's), `Under` items, glyphs, `Over` items. Its
    /// painted items show `pictures`, the frame's.
    fn draw_layers(
        &mut self,
        (buf, pictures): (&GlyphBuffer, &PaintedTable),
        origin: (f32, f32),
        (scale, unit): (f32, f32),
        fills: Fills,
    ) {
        let (offset_x, offset_y) = origin;
        let cell_w = f32::from(buf.spec().cell_w) * scale;
        let cell_h = f32::from(buf.spec().cell_h) * scale;
        let cells = || {
            (0..i32::from(buf.height())).flat_map(move |y| {
                (0..i32::from(buf.width())).filter_map(move |x| {
                    #[allow(clippy::cast_precision_loss)] // cell coords < 2^16
                    let at = (offset_x + x as f32 * cell_w, offset_y + y as f32 * cell_h);
                    buf.get(x, y).map(|cell| (at, cell))
                })
            })
        };
        for ((px, py), cell) in cells() {
            if !cell.see_through && (fills == Fills::All || cell.bg != self.clear) {
                draw_rectangle(px, py, cell_w, cell_h, color(cell.bg));
            }
        }
        // The buffer's own masks, shared by its two layers.
        self.masks.start_buffer();
        self.draw_items((buf, pictures), Layer::Under, origin, (scale, unit));
        for (x, y, cell, wide) in buf.glyphs() {
            if cell.glyph == ' ' {
                continue;
            }
            let set = buf.widths().wide_font();
            let Some((rect, fg, cells)) = self.atlas_cell(cell.glyph, cell.fg, wide, set) else {
                continue;
            };
            // A key cap's glyph: moved off the grid, and bold (ticket 3215).
            let style = buf.glyph_style(x, y);
            let (rect, strikes) = self
                .atlas
                .bold_strikes(cell.glyph, rect, style.bold && !wide);
            #[allow(clippy::cast_precision_loss)] // cell coords < 2^16
            let (px, py) = (
                offset_x + x as f32 * cell_w + f32::from(style.dx) * scale,
                offset_y + y as f32 * cell_h + f32::from(style.dy) * scale,
            );
            let apart = f32::from(buf.glyph_scale()) * scale;
            for strike in 0..strikes {
                draw_texture_ex(
                    &self.texture,
                    px + f32::from(strike) * apart,
                    py,
                    fg,
                    DrawTextureParams {
                        dest_size: Some(vec2(cell_w * cells, cell_h)),
                        source: Some(source_rect(rect)),
                        ..Default::default()
                    },
                );
            }
        }
        self.draw_items((buf, pictures), Layer::Over, origin, (scale, unit));
    }

    /// Draws `buf`'s items of `layer`, its painted items from `pictures`,
    /// in order, but that one may go earlier, past items it shares no pixel
    /// with, to share a draw call (`order`). `origin` is the buffer's
    /// top-left corner and `scale` the size of one of its pixels, `unit`
    /// physical pixels to the camera's one. A half-step nine-slice's part is laid out in whole physical
    /// pixels ([`Sprite::on_screen`]), as `frame-png` lays it out.
    ///
    /// Each item binds the material that draws it, the default one
    /// included, and none gives it back: macroquad ignores a bind of the
    /// material in use, so neighbours alike share a draw call, where one
    /// given back between them starts another. The default is given back
    /// once, after the last, for what is drawn next.
    fn draw_items(
        &mut self,
        (buf, pictures): (&GlyphBuffer, &PaintedTable),
        layer: Layer,
        origin: (f32, f32),
        (scale, unit): (f32, f32),
    ) {
        let place = (origin, (scale, unit));
        let items = buf.items();
        let spec = buf.spec();
        let size = (
            u32::from(buf.width()) * u32::from(spec.cell_w),
            u32::from(buf.height()) * u32::from(spec.cell_h),
        );
        let mut order = core::mem::take(&mut self.order);
        if let Some(order) = order.of_layer(items, layer, size) {
            for &index in order {
                self.draw_item(&items[index as usize], pictures, place);
            }
        } else {
            for item in items.iter().filter(|item| item.layer() == layer) {
                self.draw_item(item, pictures, place);
            }
        }
        self.order = order;
        gl_use_default_material();
    }

    /// Draws one item, as [`draw_items`](Self::draw_items) says.
    fn draw_item(
        &mut self,
        item: &Item,
        pictures: &PaintedTable,
        (origin, (scale, unit)): ((f32, f32), (f32, f32)),
    ) {
        let visible = item.visible();
        #[allow(clippy::cast_precision_loss)] // console pixels < 2^21
        let (x, y, size) = (
            origin.0 + visible.x as f32 * scale,
            origin.1 + visible.y as f32 * scale,
            vec2(visible.w as f32, visible.h as f32) * scale,
        );
        match item {
            Item::Rect(rect) => self.draw_rect(rect, (x, y, size)),
            Item::Sprite(sprite) if sprite.band.is_some() => {
                // Whole physical pixels a console pixel: the placement's
                // scale.
                #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
                let whole = (scale * unit).round().max(1.0) as u32;
                // Picked by its rectangle in console pixels, as
                // `frame-png` picks.
                let (smaller, sprite) = self.sized(sprite);
                for part in sprite.on_screen(whole) {
                    let c = part.clip;
                    #[allow(clippy::cast_precision_loss)] // physical pixels < 2^21
                    let (x, y, size) = (
                        origin.0 + c.x as f32 / unit,
                        origin.1 + c.y as f32 / unit,
                        vec2(c.w as f32, c.h as f32) / unit,
                    );
                    self.draw_sprite((&part, smaller), (x, y, size), (scale, unit));
                }
            }
            Item::Sprite(sprite) => {
                let (smaller, sprite) = self.sized(sprite);
                self.draw_sprite((&sprite, smaller), (x, y, size), (scale, unit));
            }
            Item::Painted(painted) => self.draw_painted(painted, pictures, x, y, size),
            // One rectangle a run of whole console pixels, by
            // `frame::shape`'s rules, so the window equals `frame-png`.
            #[allow(clippy::cast_precision_loss)] // console pixels < 2^21
            Item::Gizmo(gizmo) => {
                gl_use_default_material();
                gizmo.for_each_run(|row, x0, x1| {
                    draw_rectangle(
                        origin.0 + x0 as f32 * scale,
                        origin.1 + row as f32 * scale,
                        (x1 - x0) as f32 * scale,
                        scale,
                        color(gizmo.color),
                    );
                });
            }
            // A kind of item this backend doesn't know yet draws nothing.
            _ => {}
        }
    }

    /// Draws the visible part of `sprite` (its `clip`) at `(x, y)`, `size`
    /// big: the matching part of its image, or of its smaller size `smaller`
    /// ([`sized`](Self::sized)), its texture made now if it has
    /// none yet, or a [`MISSING_COLOR`] rectangle if the image has no
    /// texture, or was saved too small for the sprite since the start
    /// (logged once per image). Its blend and masking take their material
    /// ([`masks`]), a console pixel `scale` camera units of `unit` pixels.
    fn draw_sprite(
        &mut self,
        (sprite, smaller): (&Sprite, Option<u32>),
        (x, y, size): (f32, f32, Vec2),
        (scale, unit): (f32, f32),
    ) {
        if let Some(&picture) = self.remade.get(&sprite.image)
            && !src_fits(sprite.src, picture)
        {
            if self.warned_images.insert(sprite.image) {
                log::warn!(target: "assets", "image {} is {} by {} now: a sprite's source is past its edge",
                    sprite.image.path(),
                    picture.0,
                    picture.1
                );
            }
            draw_missing((x, y), size);
            return;
        }
        let (recolour, tint) = paint_choice(sprite.paint);
        let path = sprite.image.path();
        let formats = &self.formats;
        let upload = |bytes: &[u8], packed: Option<&[u8]>, recolour| {
            picture(formats, path, bytes, (smaller, packed)).map(|mut image| {
                if let Some(recolour) = recolour {
                    recolour_pixels(&mut image, recolour);
                }
                texture_of(&image)
            })
        };
        let texture = match self.images.texture(sprite.image, smaller, recolour, upload) {
            Ok(texture) => texture,
            Err(missing) => {
                self.unread |= missing == Missing::NotRead;
                match missing {
                    Missing::Undecodable(Some(e)) => {
                        log::warn!(target: "assets", "image {path}: {e}");
                    }
                    Missing::NotRead if self.warned_images.insert(sprite.image) => {
                        log::warn!(target: "assets", "image {path}: nothing read yet");
                    }
                    _ => {}
                }
                draw_missing((x, y), size);
                return;
            }
        };
        let [sx, sy, sw, sh] = sprite.clipped_src();
        // Darker as the sprite's brightness has it (game ADR-0075).
        let tint = tint.scale(f32::from(sprite.brightness) / 255.0);
        let params = DrawTextureParams {
            dest_size: Some(size),
            source: Some(Rect::new(sx, sy, sw, sh)),
            flip_x: sprite.flip_x,
            ..Default::default()
        };
        let way = material_for(sprite.blend, sprite.masking);
        let reach = edge_reach(sprite.masking, scale, unit);
        if !self.masks.ready(way, &self.pass, reach).bind() {
            return;
        }
        let tint = Color::from_rgba(tint.r, tint.g, tint.b, sprite.opacity);
        draw_texture_ex(texture, x, y, tint, params.clone());
        self.masks.leave(sprite.masking, texture, (x, y), &params);
    }

    /// Draws `rect`'s visible part at `(x, y)`, `size` big, in its colour
    /// at its opacity, meeting what is under it as its blend says.
    fn draw_rect(&mut self, rect: &Overlay, (x, y, size): (f32, f32, Vec2)) {
        let way = material_for(rect.blend, Masking::Free);
        if !self.masks.ready(way, &self.pass, 0.0).bind() {
            return;
        }
        let c = rect.color;
        draw_rectangle(
            x,
            y,
            size.x,
            size.y,
            Color::from_rgba(c.r, c.g, c.b, rect.opacity),
        );
    }

    /// Draws the visible part of `painted` (its `clip`) at `(x, y)`, `size`
    /// big, from its picture's texture, uploaded only when the picture's
    /// revision moved; a [`MISSING_COLOR`] rectangle if `pictures` lacks
    /// it (ADR-0078).
    fn draw_painted(
        &mut self,
        painted: &PaintedSprite,
        pictures: &PaintedTable,
        x: f32,
        y: f32,
        size: Vec2,
    ) {
        let Some(picture) = pictures.get(painted.picture) else {
            draw_missing((x, y), size);
            return;
        };
        let (width, height) = picture.size();
        if width == 0 || height == 0 {
            return;
        }
        // A sprite atlas's page is one of these pictures (ADR-0157):
        // made the first frame a sprite draws it, again when it changed.
        let make = |rgba: &[u8]| upload_rgba(width, height, rgba);
        let update = |texture: &Texture2D, rgba: &[u8]| {
            texture.update_from_bytes(width.into(), height.into(), rgba);
        };
        let texture = self.painted.texture(painted.picture, picture, make, update);
        gl_use_default_material();
        let [sx, sy, sw, sh] = painted.clipped_src();
        let bright = painted.brightness;
        draw_texture_ex(
            texture,
            x,
            y,
            Color::from_rgba(bright, bright, bright, 255),
            DrawTextureParams {
                dest_size: Some(size),
                source: Some(Rect::new(sx, sy, sw, sh)),
                ..Default::default()
            },
        );
    }

    /// Where to find `glyph` in the atlas, what colour to tint it and how
    /// many cells it covers: `fg` over both cells for a wide glyph whose
    /// continuation follows it (`wide`), from the language's wide set `set`
    /// first ([`FontAtlasDef::wide_cell`]), over one for a narrow glyph, or
    /// the fallback glyph in [`MISSING_COLOR`] over one (logged once per
    /// glyph). As the raster's painter does.
    fn atlas_cell(
        &mut self,
        glyph: char,
        fg: Rgb,
        wide: bool,
        set: Option<&str>,
    ) -> Option<(ImageRect, Color, f32)> {
        // A narrow glyph is never looked up in the wide sets: most cells
        // are narrow, and a lookup costs a search of every set (3244).
        if wide && let Some(rect) = self.atlas.wide_rect_in(set, glyph) {
            return Some((rect, color(fg), 2.0));
        }
        if let Some(rect) = self.atlas.glyph_rect(glyph) {
            return Some((rect, color(fg), 1.0));
        }
        if self.warned.insert(glyph) {
            log::warn!(target: "assets", "glyph {:?} (U+{:04X}) not in font atlas",
                glyph,
                u32::from(glyph)
            );
        }
        Some((self.atlas.glyph_rect(FALLBACK_GLYPH)?, MISSING_COLOR, 1.0))
    }
}

/// Draws what stands for an item whose picture is missing at `(x, y)`,
/// `size` big: a [`MISSING_COLOR`] rectangle, laid over whatever the
/// item's blend and masking.
fn draw_missing((x, y): (f32, f32), size: Vec2) {
    gl_use_default_material();
    draw_rectangle(x, y, size.x, size.y, MISSING_COLOR);
}

/// Where a `spec` console goes, scaled as `mode`, in a window `logical`
/// pixels big at a DPI factor of `dpi`, in the physical pixels
/// [`Renderer::draw`] places it in (the window is `high_dpi`). The pointer
/// maps the mouse back through it ([`pointer`](crate::pointer)).
pub(crate) fn placement(
    spec: ConsoleSpec,
    mode: ScaleMode,
    logical: (f32, f32),
    dpi: f32,
) -> Placement {
    place(mode, frame_of(spec), physical(logical, dpi))
}

/// A window `logical` pixels big at a DPI factor of `dpi`, in whole
/// physical pixels. Rounded: logical size × DPI can land a hair under the
/// real pixel count (913.714 × 1.75 = 1599.99…), which would drop a whole
/// scale step.
pub(crate) fn physical(logical: (f32, f32), dpi: f32) -> (u32, u32) {
    let whole = |side: f32| {
        let px = (side * dpi).round();
        // In 0..=f32::MAX after the check; `as` saturates.
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let px = if px.is_finite() {
            px.max(0.0) as u32
        } else {
            0
        };
        px
    };
    (whole(logical.0), whole(logical.1))
}

/// The bars of a `window` (physical pixels) around the console `placed`
/// in it, each `[x, y, w, h]`: left and right over the window's height,
/// then top and bottom between them. A side the console reaches, or passes,
/// has none. With the console's part of the window they cover each pixel
/// once.
fn bars(placed: Placement, (width, height): (u32, u32)) -> impl Iterator<Item = [u32; 4]> {
    // The console's edges held inside the window.
    let edge = |at: i64, end: u32| u32::try_from(at.clamp(0, i64::from(end))).unwrap_or(end);
    let (x, y) = (i64::from(placed.x), i64::from(placed.y));
    let (left, right) = (edge(x, width), edge(x + i64::from(placed.w), width));
    let (top, bottom) = (edge(y, height), edge(y + i64::from(placed.h), height));
    let between = right - left;
    [
        [0, 0, left, height],
        [right, 0, width - right, height],
        [left, 0, between, top],
        [left, bottom, between, height - bottom],
    ]
    .into_iter()
    .filter(|&[_, _, w, h]| w > 0 && h > 0)
}

/// A rectangle of physical pixels in the camera's units, `dpi` pixels to
/// one.
fn in_units(rect: [u32; 4], dpi: f32) -> [f32; 4] {
    #[allow(clippy::cast_precision_loss)] // whole pixels of a window
    rect.map(|px| px as f32 / dpi)
}

/// What a frame is drawn on: the window, `height` physical pixels tall, or
/// a [`Stretch`]'s target.
#[derive(Clone, Copy)]
enum Surface<'a> {
    Window { height: f32 },
    Target(&'a Target),
}

/// The pixels of the picture file at `path`, whose bytes are `bytes`: its
/// width, height and RGBA bytes, or why it can't be decoded. A PNG is
/// decoded by macroquad, as it always was; any other file by `formats`
/// (`Formats::standard()`), whose error names the formats it has.
pub(crate) fn pixels(
    formats: &Formats,
    path: &str,
    bytes: &[u8],
) -> Result<(u16, u16, Vec<u8>), String> {
    if bytes.starts_with(PNG_SIGNATURE) {
        let image = Image::from_file_with_format(bytes, Some(ImageFormat::Png))
            .map_err(|e| e.to_string())?;
        return Ok((image.width, image.height, image.bytes));
    }
    let decoded: assets_image::Image = formats
        .decode(&AssetPath::new(path), bytes, &DecodeCx::new())
        .map_err(|errors| {
            let messages: Vec<String> = errors.into_iter().map(|e| e.message).collect();
            messages.join("; ")
        })?;
    // A format's picture is at most `image::MAX_SIDE` (4096) on a side.
    let side = |px: u32| u16::try_from(px).map_err(|_| format!("{px} pixels is too wide"));
    Ok((side(decoded.width)?, side(decoded.height)?, decoded.rgba))
}

/// The picture file at `path` ([`pixels`]), as macroquad's image.
pub(crate) fn decode(formats: &Formats, path: &str, bytes: &[u8]) -> Result<Image, String> {
    let (width, height, bytes) = pixels(formats, path, bytes)?;
    Ok(Image {
        bytes,
        width,
        height,
    })
}

/// A texture of `width × height` RGBA pixels, drawn with nearest-pixel
/// sampling.
pub(crate) fn upload_rgba(width: u16, height: u16, rgba: &[u8]) -> Texture2D {
    let texture = Texture2D::from_rgba8(width, height, rgba);
    texture.set_filter(FilterMode::Nearest);
    texture
}

/// `image` as a texture drawn with nearest-pixel sampling.
fn texture_of(image: &Image) -> Texture2D {
    upload_rgba(image.width, image.height, &image.bytes)
}

/// A texture of the picture file at `path` ([`pixels`]), or why it can't
/// be decoded.
pub(crate) fn upload(formats: &Formats, path: &str, bytes: &[u8]) -> Result<Texture2D, String> {
    decode(formats, path, bytes).map(|image| texture_of(&image))
}

/// The picture file at `path` ([`decode`]), or its smaller size `side`:
/// `packed`, what a pack holds for it, if made from these bytes, else made
/// from them now ([`sizes::made`]).
fn picture(
    formats: &Formats,
    path: &str,
    bytes: &[u8],
    (side, packed): (Option<u32>, Option<&[u8]>),
) -> Result<Image, String> {
    let Some(side) = side else {
        return decode(formats, path, bytes);
    };
    let made = sizes::made(bytes, packed, side, || {
        pixels(formats, path, bytes).map(|(width, height, rgba)| assets_image::Image {
            width: width.into(),
            height: height.into(),
            rgba,
        })
    })?;
    // Smaller than its source, whose sides fit `u16`.
    let side = |px: u32| u16::try_from(px).map_err(|_| format!("{px} pixels is too wide"));
    Ok(Image {
        width: side(made.width)?,
        height: side(made.height)?,
        bytes: made.rgba,
    })
}

/// Recolours every pixel of `picture` as `recolour` says.
fn recolour_pixels(picture: &mut Image, recolour: Recolour) {
    for pixel in picture.bytes.as_chunks_mut::<4>().0 {
        let own = Rgb::new(pixel[0], pixel[1], pixel[2]);
        let rgb = match recolour {
            Recolour::Silhouette => Rgb::new(255, 255, 255),
            Recolour::Dimmed => Paint::Dimmed.apply(own),
            Recolour::Shaded(light) => Paint::Shaded(light).apply(own),
        };
        pixel[..3].copy_from_slice(&[rgb.r, rgb.g, rgb.b]);
    }
}

/// `c` as macroquad's colour.
pub(crate) fn color(c: Rgb) -> Color {
    Color::from_rgba(c.r, c.g, c.b, 255)
}

#[allow(clippy::cast_precision_loss)] // atlas coordinates are small
fn source_rect(r: ImageRect) -> Rect {
    Rect::new(r.x as f32, r.y as f32, r.w as f32, r.h as f32)
}

#[cfg(test)]
mod tests {
    use shuyi_assets::lighting::Light;

    use super::*;

    #[test]
    fn a_tint_is_the_draw_colour_and_never_a_recoloured_copy() {
        let white = Rgb::new(255, 255, 255);
        for tint in [white, Rgb::new(0, 0, 0), Rgb::new(250, 120, 30)] {
            assert_eq!(paint_choice(Paint::Tinted(tint)), (None, tint));
        }
        assert_eq!(paint_choice(Paint::Image), (None, white));
        let gold = Rgb::new(250, 200, 60);
        assert_eq!(
            paint_choice(Paint::Solid(gold)),
            (Some(Recolour::Silhouette), gold)
        );
        assert_eq!(paint_choice(Paint::Dimmed), (Some(Recolour::Dimmed), white));
        let light = Light::default();
        assert_eq!(
            paint_choice(Paint::Shaded(light)),
            (Some(Recolour::Shaded(light)), white)
        );
    }

    /// What the window and the renderer add to an equal buffer, each
    /// changed alone; the next frame is kept again.
    #[test]
    fn a_change_of_the_window_or_the_clear_colour_alone_ends_a_repeat() {
        let on = WindowSide {
            window: (1280, 720),
            dpi: 1.0,
            placed: placed(0, 0, 1280, 720),
            clear: Rgb::new(0, 0, 0),
        };
        let (mut scaled, mut moved) = (on, on);
        scaled.placed.draw_scale += 1;
        moved.placed.x += 1;
        let changes = [
            (
                "the window's size",
                WindowSide {
                    window: (1280, 721),
                    ..on
                },
            ),
            ("its DPI", WindowSide { dpi: 1.25, ..on }),
            ("the scale", scaled),
            ("the placement", moved),
            (
                "the clear colour",
                WindowSide {
                    clear: Rgb::new(0, 0, 1),
                    ..on
                },
            ),
        ];
        for (what, changed) in changes {
            let mut repeats = Repeats::default();
            let steps = [on, on, on, changed, changed].map(|side| repeats.next(true, side));
            let (direct, keep) = (Step::Direct, Step::Keep);
            assert_eq!(steps, [direct, keep, Step::Shown, direct, keep], "{what}");
        }
    }

    fn placed(x: i32, y: i32, w: u32, h: u32) -> Placement {
        let mut placed = place(ScaleMode::Integer, (1, 1), (1, 1));
        (placed.x, placed.y, placed.w, placed.h) = (x, y, w, h);
        placed
    }

    #[test]
    fn a_side_with_room_beside_the_console_gets_one_bar() {
        let of = |placed, window| bars(placed, window).collect::<Vec<_>>();
        assert_eq!(
            of(placed(3, 0, 10, 6), (16, 6)),
            [[0, 0, 3, 6], [13, 0, 3, 6]]
        );
        assert_eq!(
            of(placed(0, 2, 10, 6), (10, 11)),
            [[0, 0, 10, 2], [0, 8, 10, 3]]
        );
        assert_eq!(
            of(placed(1, 1, 8, 6), (10, 8)),
            [[0, 0, 1, 8], [9, 0, 1, 8], [1, 0, 8, 1], [1, 7, 8, 1]]
        );
        assert_eq!(of(placed(0, 0, 10, 6), (10, 6)), [[0; 4]; 0]);
        // A window too small for the console crops it: no bar.
        assert_eq!(of(placed(-3, -2, 16, 10), (10, 6)), [[0; 4]; 0]);
    }

    #[test]
    fn a_bar_is_drawn_in_the_cameras_units() {
        assert_eq!(in_units([0, 5, 10, 35], 1.25), [0.0, 4.0, 8.0, 28.0]);
    }

    /// Every console in every small window, past its edges too.
    #[test]
    fn the_bars_and_the_console_cover_every_pixel_once() {
        let sides = || {
            (0..=5_u32).flat_map(|side| {
                (-3..=7_i32).flat_map(move |at| (0..=9_u32).map(move |len| (side, at, len)))
            })
        };
        // The two axes meet only in the top and bottom bars: every case of
        // one axis against a few of the other.
        let few = [(0, 0, 0), (4, 1, 2), (5, -2, 9), (3, 4, 2)];
        for one in sides() {
            for other in few {
                for ((width, x, w), (height, y, h)) in [(one, other), (other, one)] {
                    let placed = placed(x, y, w, h);
                    let all: Vec<_> = bars(placed, (width, height)).collect();
                    for (px, py) in (0..width).flat_map(|px| (0..height).map(move |py| (px, py))) {
                        let inside = |at: u32, from: i32, len: u32| {
                            let at = i64::from(at) - i64::from(from);
                            (0..i64::from(len)).contains(&at)
                        };
                        let console = inside(px, x, w) && inside(py, y, h);
                        let covered = all
                            .iter()
                            .filter(|&&[bx, by, bw, bh]| {
                                (bx..bx + bw).contains(&px) && (by..by + bh).contains(&py)
                            })
                            .count();
                        assert_eq!(
                            covered,
                            usize::from(!console),
                            "({px}, {py}) of {width}x{height}, {placed:?}"
                        );
                    }
                    for [bx, by, bw, bh] in all {
                        assert!(bw > 0 && bh > 0 && bx + bw <= width && by + bh <= height);
                    }
                }
            }
        }
    }

    /// A fixture of the picture formats' tests, by file name.
    macro_rules! fixture {
        ($name:literal) => {
            include_bytes!(concat!("../../assets/tests/fixtures/formats/", $name)).as_slice()
        };
    }

    #[test]
    fn a_picture_that_isnt_a_png_has_the_pixels_of_the_registry() {
        let formats = Formats::standard();
        let fixtures = [
            ("a.jpg", fixture!("picture.jpg")),
            ("a.webp", fixture!("picture.webp")),
            ("a.webp", fixture!("lossless.webp")),
            ("a.qoi", fixture!("picture.qoi")),
            ("a.jxl", fixture!("picture.jxl")),
            ("a.jxl", fixture!("lossless.jxl")),
        ];
        for (path, bytes) in fixtures {
            let decoded: assets_image::Image = formats
                .decode(&AssetPath::new(path), bytes, &DecodeCx::new())
                .unwrap();
            assert_eq!((decoded.width, decoded.height), (20, 12), "{path}");
            assert_eq!(
                pixels(&formats, path, bytes),
                Ok((20, 12, decoded.rgba)),
                "{path}"
            );
        }
    }

    #[test]
    fn a_png_is_decoded_by_macroquad_as_before() {
        let png = fixture!("picture.png");
        let before = Image::from_file_with_format(png, Some(ImageFormat::Png)).unwrap();
        // With no format for it in the registry, it decodes the same.
        let none = Formats::new();
        for formats in [&none, &Formats::standard()] {
            let (width, height, rgba) = pixels(formats, "a.png", png).unwrap();
            assert_eq!((width, height), (before.width, before.height));
            assert_eq!(rgba, before.bytes);
        }
        // The lossless fixtures hold the PNG's pixels.
        let qoi = pixels(&Formats::standard(), "a.qoi", fixture!("picture.qoi"));
        assert_eq!(qoi, Ok((20, 12, before.bytes)));
    }

    #[test]
    fn bytes_no_format_reads_give_the_message_of_the_registry() {
        let formats = Formats::standard();
        let why = pixels(&formats, "a.bmp", b"BM junk").unwrap_err();
        assert!(
            why.starts_with("no image pixels format knows its bytes"),
            "{why}"
        );
        assert!(why.contains("jpeg"), "it names the formats: {why}");
        let none = pixels(&Formats::new(), "a.jpg", fixture!("picture.jpg")).unwrap_err();
        assert!(
            none.ends_with("no image pixels format is registered"),
            "{none}"
        );
        // A broken PNG is macroquad's to refuse.
        let png = fixture!("picture.png");
        assert!(pixels(&formats, "a.png", &png[..20]).is_err());
        // Each side fits macroquad's `u16`: a picture is at most 4096 wide.
        assert!(u16::try_from(assets_image::MAX_SIDE).is_ok());
    }

    /// The window draws the pixels `frame-png` draws: a small size is the
    /// box filter of the picture, as the raster's is.
    #[test]
    fn a_smaller_size_is_the_box_filter_of_the_picture() {
        let formats = Formats::standard();
        let png = fixture!("picture.png");
        let (width, height, rgba) = pixels(&formats, "a.png", png).unwrap();
        let (width, height) = (u32::from(width), u32::from(height));
        let made = picture(&formats, "a.png", png, (Some(10), None)).unwrap();
        assert_eq!((made.width, made.height), (10, 6));
        assert_eq!(made.bytes, sizes::downscale(width, height, &rgba, (10, 6)));
        let own = picture(&formats, "a.png", png, (None, None)).unwrap();
        assert_eq!(own.bytes, rgba);
        assert!(picture(&formats, "a.png", &png[..20], (Some(10), None)).is_err());
    }

    #[test]
    fn a_frame_repeated_across_new_sizes_is_painted_again() {
        let images = ImageTable::new([("a.png", ImageInfo::new(64, 64))].into());
        let (mut sizes, mut repeats) = (Sizes::new(), Repeats::default());
        repeats.next(false, ());
        repeats.next(true, ());
        relist(&mut sizes, &mut repeats, &images);
        assert_eq!(repeats.next(true, ()), Step::Shown, "the same sizes");
        relist(&mut sizes, &mut repeats, &images.with_sizes("a.png", [16]));
        assert_eq!(repeats.next(true, ()), Step::Direct);
    }

    #[test]
    fn a_whole_picture_drawn_small_takes_a_listed_size() {
        use shuyi_ui::frame::Rect as PxRect;
        let info = ImageInfo::new(64, 64);
        let images = ImageTable::new([("a.png", info), ("b.png", info)].into())
            .with_sizes("a.png", [32, 16]);
        let listed = listed_sizes(&images);
        assert_eq!(listed.len(), 1);
        let (a, b) = (images.id("a.png").unwrap(), images.id("b.png").unwrap());
        let sprite = |id, side| {
            let (src, dest) = (PxRect::new(0, 0, 64, 64), PxRect::new(0, 0, side, side));
            Sprite::new(id, src, dest, Layer::Under)
        };
        let none = HashMap::new();
        let (side, smaller) = sized(&listed, &none, &sprite(a, 20));
        assert_eq!((side, smaller.src), (Some(32), PxRect::new(0, 0, 32, 32)));
        for same in [sprite(a, 64), sprite(b, 20)] {
            assert_eq!(sized(&listed, &none, &same), (None, same));
        }
        // Saved at another size since the start, it is no longer whole.
        let saved = HashMap::from([(a, (128, 128))]);
        assert_eq!(
            sized(&listed, &saved, &sprite(a, 20)),
            (None, sprite(a, 20))
        );
    }
}
