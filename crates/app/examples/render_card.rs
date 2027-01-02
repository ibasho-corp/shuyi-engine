//! The render card in the window (ticket 2392, ADR-0052 §6): the frame
//! with every kind of thing a frame draws (`shuyi_ui::frame::raster::card`),
//! drawn by the renderer, captured and compared with the raster's picture
//! of it, as a plan's capture is; then the half card (`card::build_half`,
//! the card at half size in a window of another frame) and the large card
//! (`card::build_large`, text at twice the font's size) the same way, and
//! `card-order`: what the renderer draws out of the frame's order to share
//! draw calls (ADR-0301), which the raster draws in it. No
//! game is behind it. Last, the card at a fraction of a pixel (ticket
//! 3291): the window drawn with `ScaleMode::Fit`, which stretches the
//! frame from a whole scale, and each console pixel away from an edge
//! compared with the raster's (`card-fraction`).
//!
//! Each of them is then drawn again three times (ticket 4629), which on
//! native shows it from a texture: the whole window is the same to the
//! pixel (`card-again`, and so on), for a veiled and shaken card too
//! (`card-veiled-again`). `card-part` is a card a rectangle of whose painted
//! picture was written after it was drawn, so only that is uploaded
//! (ticket 4620). `card-late` is a card whose pictures' files come
//! only after its first frames.
//!
//! ```text
//! cargo run -p shuyi-app --example render_card --features capture
//! ```
//!
//! The window is three and a half times the card's size, so the console's
//! scale is 3 (on a display that isn't scaled), and 3.5 when it fits the
//! window at a fraction. It writes `card.window.png`,
//! `card.raster.png`, `card.diff.png` when they differ (and the same for
//! `card-half`, `card-large`, `card-order` and `card-fraction`), and `capture.txt`
//! under `SHUYI_CAPTURE_OUT` (`target/capture` unless set), and exits as a
//! plan's run does: 0 when the window matches the raster, 1 when it
//! doesn't, 2 when it can't run.
//!
//! On the web (ticket 2019; `crates/cli/web/README.md`, *Checked in CI*)
//! it writes nothing: it logs the capture's line to the browser's console,
//! then `shuyi-capture: done`, and keeps showing the card.

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};

use image::ImageEncoder as _;
use image::codecs::png::PngEncoder;
use macroquad::prelude::{
    next_frame, request_new_screen_size, screen_dpi_scale, screen_height, screen_width,
};
use shuyi_app::capture::{self, Report, read_window, window_layout};
use shuyi_app::render::Renderer;
use shuyi_app::{Window, open_window};
use shuyi_ui::frame::console::{Layout, Placement, ScaleMode, place};
use shuyi_ui::frame::raster::card::{self, RenderCard};
use shuyi_ui::frame::raster::{self, Tolerance};
use shuyi_ui::frame::{
    Blend, Cell, GlyphBuffer, Layer, MaskId, Masking, Overlay, Paint, Rect, Rgb, Sprite,
};

/// The window's size in console pixels, `SCALE_TWICE` halves: the whole
/// scale 3 is odd, so no pixel's centre falls on the edge of a picture's
/// pixel, and fitting the window takes 3.5, a fraction.
const SCALE_TWICE: i32 = 7;
/// Frames drawn before the one captured, so the window is up.
const FRAMES_BEFORE: u32 = 3;

/// The card's pictures as PNG files by path, encoded once: the renderer
/// reads its files through a `fn`.
static FILES: OnceLock<BTreeMap<&'static str, Vec<u8>>> = OnceLock::new();

/// Whether the files of [`late_file`] have come.
static COME: AtomicBool = AtomicBool::new(false);

fn main() {
    let card = card::build();
    let bounds = card.buffer.pixel_bounds();
    let window = Window::new(
        "Shuyi Engine's render card",
        bounds.w * SCALE_TWICE / 2,
        bounds.h * SCALE_TWICE / 2,
    );
    open_window(&window, show(card));
}

/// Draws and captures the card, then finishes with the run's code (on the
/// web, still drawing the card).
async fn show(card: RenderCard) {
    // Its lines reach the console (the web) and stderr (a debug build).
    shuyi_app::log_sink::install("render-card", "", None, None);
    let mut renderer = None;
    let code = match draw_and_capture(&card, &mut renderer).await {
        Ok(code) => code,
        Err(e) => {
            log::error!(target: "platform", "{}render card: {}", capture::PREFIX, e);
            capture::CANNOT_RUN
        }
    };
    capture::finish(code, || {
        if let Some(renderer) = &mut renderer {
            renderer.draw(&card.buffer);
        }
    })
    .await;
}

/// Draws the card for a few frames with a renderer it leaves in
/// `renderer`, compares the last with the raster's picture, writes the
/// report, and gives the exit code.
async fn draw_and_capture(
    card: &RenderCard,
    renderer: &mut Option<Renderer>,
) -> Result<i32, String> {
    let mut report = capture::report()?;
    let atlas_png = png(&card.atlas_image)?;
    let files = card
        .images
        .iter()
        .map(|(id, image)| Ok((id.path(), png(image)?)))
        .collect::<Result<_, String>>()?;
    FILES.get_or_init(|| files);
    let renderer = renderer.insert(Renderer::new(
        card.atlas.clone(),
        &atlas_png,
        card.clear,
        file,
    )?);
    // The others have the card's atlas and pictures, and its size.
    let (half, large) = (card::build_half(), card::build_large());
    let order = order_frame(card)?;
    for (name, buffer) in [
        ("card", &card.buffer),
        ("card-half", &half.buffer),
        ("card-large", &large.buffer),
        ("card-order", &order),
    ] {
        capture_whole((name, buffer), card, renderer, &mut report).await?;
    }
    let veiled = veiled(card);
    capture_whole(("card-veiled", &veiled), card, renderer, &mut report).await?;
    let part = part_written(card, renderer).await?;
    capture_whole(("card-part", &part), card, renderer, &mut report).await?;
    capture_late(card, &atlas_png, &mut report).await?;
    capture_fraction(card, renderer, &mut report).await?;
    log::info!(target: "platform", "{}render card: {}", capture::PREFIX, report.summary());
    Ok(report.exit_code())
}

/// A frame of the card's size and pictures that a draw call an item would
/// take over 200 of. On its left, 24 entries painted one by one, side by
/// side: a back, a picture, a recoloured one and a letter of the font's
/// picture. On its right, 120 pictures and rectangles of several textures,
/// scattered over each other, some added, multiplied or see-through, and
/// among them a mask that two of them mark, with others inside it. A
/// scattered picture is 16 or 32 pixels a side, cut by its `clip` to any
/// size: at other sizes a pixel's centre can fall on the edge of a
/// picture's pixel, where a GPU and the raster may each pick a side.
fn order_frame(card: &RenderCard) -> Result<GlyphBuffer, String> {
    let id = |path| card.table.id(path).ok_or("the card lacks a picture");
    let (picture, font) = (id(card::TEST_CARD_PATH)?, id(card::FONT_ATLAS_PATH)?);
    let mask = MaskId::new(0).ok_or("no mask")?;
    let ground = Cell::new(' ', card.clear, card.clear);
    let mut buf = GlyphBuffer::new(card::COLUMNS, card::ROWS, ground);
    let whole = Rect::new(0, 0, 16, 16);
    let letter = Rect::new(8, 0, 8, 16);
    let color = |n: i32| {
        let level = |by: i32| u8::try_from(40 + n * by % 200).unwrap_or(u8::MAX);
        Rgb::new(level(37), level(59), level(83))
    };
    for i in 0..24 {
        let (x, y) = (2 + i % 4 * 30, 3 + i / 4 * 36);
        let back = Rect::new(x, y, 30, 36);
        buf.add_overlay(Overlay::new(back, color(i), Layer::Over));
        let sprite = |image, src, (dx, dy, w, h)| {
            Sprite::new(image, src, Rect::new(x + dx, y + dy, w, h), Layer::Over)
        };
        buf.add_sprite(sprite(picture, whole, (4, 4, 16, 16)));
        let solid = Paint::Solid(color(i + 9));
        buf.add_sprite(sprite(picture, whole, (12, 14, 14, 8)).painted(solid));
        buf.add_sprite(sprite(font, letter, (18, 18, 8, 14)));
    }
    for i in 0..120 {
        // 97 and 100, and 59 and 190, share no factor: scattered.
        let dest = Rect::new(126 + i * 97 % 100, 4 + i * 59 % 190, 9 + i % 17, 8 + i % 13);
        let blend = match i % 5 {
            0 => Blend::Add,
            1 => Blend::Multiply,
            _ => Blend::Alpha,
        };
        let opacity = if i % 4 == 0 { 128 } else { 255 };
        if i % 3 == 0 {
            let rect = Overlay::new(dest, color(i), Layer::Over);
            buf.add_overlay(rect.with_opacity(opacity).blended(blend));
            continue;
        }
        let (image, src) = if i % 3 == 1 {
            (picture, whole)
        } else {
            (font, letter)
        };
        let paint = if i % 7 == 0 {
            Paint::Dimmed
        } else {
            Paint::Image
        };
        let side = if i % 2 == 0 { 16 } else { 32 };
        let shown = Rect::new(dest.x, dest.y, side, side);
        let mut sprite = Sprite::new(image, src, shown, Layer::Over)
            .painted(paint)
            .blended(blend);
        sprite.clip = dest;
        sprite.opacity = opacity;
        sprite.flip_x = i % 4 < 2;
        // Two mark, then two read.
        sprite.masking = match i {
            40 | 41 => Masking::Marks(mask),
            61 | 80 => Masking::Inside(mask),
            _ => Masking::Free,
        };
        if matches!(i, 40 | 41 | 61 | 80) {
            sprite.dest = Rect::new(150 + i % 3 * 20, 60, 48, 64);
            sprite.clip = sprite.dest;
        }
        buf.add_sprite(sprite);
    }
    buf.seal();
    Ok(buf)
}

/// The card at a fraction of a pixel, `ScaleMode::Fit`: the renderer draws
/// it at a whole scale into a texture, then stretches that into the
/// window with linear filtering (ADR-0140). Each console pixel whose eight
/// neighbours have its colour in the raster's picture is read from the
/// window at its centre, and must show that colour: its half-transparent
/// sprites too, which a blended stretch darkened (ticket 3291). A pixel at
/// an edge, which the stretch blends, shows the raster's own.
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss
)] // whole pixels of a window
async fn capture_fraction(
    card: &RenderCard,
    renderer: &mut Renderer,
    report: &mut Report,
) -> Result<(), String> {
    renderer.set_scale(ScaleMode::Fit);
    let reference = card.painter().render(&card.buffer, 1);
    let frame = (reference.width, reference.height);
    let (mut window, mut placed) = draw_fitted(card, renderer, frame).await;
    if placed.is_whole(frame) {
        // A display scaled by a whole factor (2 on a Retina Mac) makes the
        // window's 3.5 a whole scale in its pixels: ask for 3.875 times the
        // card in the display's pixels, a fraction `Fit` doesn't snap.
        let dpi = screen_dpi_scale();
        let side = |px: u32| px as f32 * 31.0 / 8.0 / dpi;
        request_new_screen_size(side(frame.0), side(frame.1));
        (window, placed) = draw_fitted(card, renderer, frame).await;
    }
    if placed.is_whole(frame) {
        return Err(format!(
            "the window, {} × {} pixels, fits the card at a whole scale",
            window.0, window.1
        ));
    }
    let fit = Layout {
        scale: placed.draw_scale,
        offset_x: placed.x as f32,
        offset_y: placed.y as f32,
    };
    let shown = read_window(&fit, placed.w, placed.h)?;
    let sampled = sample(&shown, &reference);
    let comparison = raster::compare(&sampled, &reference, Tolerance::default());
    report.add(
        "card-fraction",
        &sampled,
        &reference,
        &comparison,
        placed.draw_scale,
    )?;
    capture_again("card-fraction", &card.buffer, renderer, report).await?;
    renderer.set_scale(ScaleMode::Integer);
    Ok(())
}

/// Draws the card at the renderer's scale for a few frames, then once
/// more, not shown yet: the window's size in its physical pixels, and
/// where `ScaleMode::Fit` places the `frame`-pixel card in it.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // whole pixels of a window
async fn draw_fitted(
    card: &RenderCard,
    renderer: &mut Renderer,
    frame: (u32, u32),
) -> ((u32, u32), Placement) {
    for _ in 0..FRAMES_BEFORE {
        renderer.draw(&card.buffer);
        next_frame().await;
    }
    renderer.draw(&card.buffer);
    let dpi = screen_dpi_scale();
    let window = (
        (screen_width() * dpi).round() as u32,
        (screen_height() * dpi).round() as u32,
    );
    (window, place(ScaleMode::Fit, frame, window))
}

/// `reference`'s size: each pixel whose eight neighbours have its colour
/// is `shown`'s pixel under its centre (`shown` is `reference` stretched),
/// and every other pixel is `reference`'s.
fn sample(shown: &raster::Image, reference: &raster::Image) -> raster::Image {
    let (w, h) = (reference.width, reference.height);
    let at = |image: &raster::Image, x: u32, y: u32| {
        let i = (y as usize * image.width as usize + x as usize) * 4;
        [
            image.rgba[i],
            image.rgba[i + 1],
            image.rgba[i + 2],
            image.rgba[i + 3],
        ]
    };
    let inside = |x: u32, y: u32| {
        let colour = at(reference, x, y);
        (x.saturating_sub(1)..=(x + 1).min(w - 1)).all(|nx| {
            (y.saturating_sub(1)..=(y + 1).min(h - 1)).all(|ny| at(reference, nx, ny) == colour)
        })
    };
    // A centre's window pixel: (2x + 1) / 2 console pixels across.
    let to = |x: u32, side: u32, shown: u32| {
        let px = (u64::from(2 * x + 1) * u64::from(shown)) / (2 * u64::from(side));
        u32::try_from(px).unwrap_or(shown - 1).min(shown - 1)
    };
    let mut rgba = Vec::with_capacity(reference.rgba.len());
    for y in 0..h {
        for x in 0..w {
            let pixel = if inside(x, y) {
                at(shown, to(x, w, shown.width), to(y, h, shown.height))
            } else {
                at(reference, x, y)
            };
            rgba.extend_from_slice(&pixel);
        }
    }
    raster::Image {
        width: w,
        height: h,
        rgba,
    }
}

/// The card under a veil, shaken: what it draws past its edge is over the
/// bars.
fn veiled(card: &RenderCard) -> shuyi_ui::frame::GlyphBuffer {
    use shuyi_ui::frame::{Rgb, Veil};
    let mut buffer = card.buffer.clone();
    buffer.set_veil(Some(Veil::new(Rgb::new(200, 40, 90), 90)));
    buffer.set_shake(-3, 2);
    buffer
}

/// The card, drawn, then a rectangle of its painted picture written: the next
/// frame that draws it uploads the rectangle alone.
async fn part_written(card: &RenderCard, renderer: &mut Renderer) -> Result<GlyphBuffer, String> {
    let mut buffer = card.buffer.clone();
    renderer.draw(&buffer);
    next_frame().await;
    // Every pixel another colour, in a rectangle off the picture's middle.
    let rgba: Vec<u8> = (0..3 * 4_u8)
        .flat_map(|n| [20 * n, 250 - 20 * n, 90, 255])
        .collect();
    let picture = buffer.pictures_mut().get_mut(card::PAINTED_RGBA);
    let written = picture.is_some_and(|p| p.write_rect(Rect::new(4, 1, 3, 4), &rgba));
    written
        .then_some(buffer)
        .ok_or_else(|| "the card's painted picture has no such rectangle".to_owned())
}

/// Draws `buffer` for a few frames, compares the last with the raster's
/// picture, as `name`, and draws it again ([`capture_again`]).
async fn capture_whole(
    (name, buffer): (&str, &shuyi_ui::frame::GlyphBuffer),
    card: &RenderCard,
    renderer: &mut Renderer,
    report: &mut Report,
) -> Result<(), String> {
    for _ in 0..FRAMES_BEFORE {
        renderer.draw(buffer);
        next_frame().await;
    }
    renderer.draw(buffer);
    let fit = window_layout(buffer);
    let reference = card.painter().render(buffer, fit.scale);
    let window = read_window(&fit, reference.width, reference.height)?;
    let comparison = raster::compare(&window, &reference, Tolerance::default());
    report.add(name, &window, &reference, &comparison, fit.scale)?;
    capture_again(name, buffer, renderer, report).await
}

/// The whole window as drawn so far this frame.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // whole pixels of a window
fn whole_window() -> Result<raster::Image, String> {
    let dpi = screen_dpi_scale();
    let all = Layout {
        scale: 1,
        offset_x: 0.0,
        offset_y: 0.0,
    };
    let side = |units: f32| (units * dpi).round() as u32;
    read_window(&all, side(screen_width()), side(screen_height()))
}

/// Draws `buffer`, drawn in this frame, again in the next three, and
/// compares each whole window with this one's to the pixel: the report
/// gets the first that differs, or the last.
async fn capture_again(
    name: &str,
    buffer: &shuyi_ui::frame::GlyphBuffer,
    renderer: &mut Renderer,
    report: &mut Report,
) -> Result<(), String> {
    let painted = whole_window()?;
    let mut shown = None;
    for _ in 0..3 {
        next_frame().await;
        renderer.draw_again(buffer);
        let window = whole_window()?;
        let comparison = raster::compare(&window, &painted, Tolerance::new(0));
        let passes = comparison.passes();
        shown = Some((window, comparison));
        if !passes {
            break;
        }
    }
    // Painted again it would match too, and check nothing.
    if cfg!(not(target_arch = "wasm32")) && !renderer.shows_kept() {
        return Err(format!("{name} drawn again isn't shown from a texture"));
    }
    if let Some((window, comparison)) = shown {
        report.add(&format!("{name}-again"), &window, &painted, &comparison, 1)?;
    }
    Ok(())
}

/// The card by a renderer whose pictures' files come after three equal
/// frames: the next one, equal too, shows them.
async fn capture_late(
    card: &RenderCard,
    atlas_png: &[u8],
    report: &mut Report,
) -> Result<(), String> {
    let mut renderer = Renderer::new(card.atlas.clone(), atlas_png, card.clear, late_file)?;
    for _ in 0..FRAMES_BEFORE {
        renderer.draw_again(&card.buffer);
        next_frame().await;
    }
    COME.store(true, Ordering::Relaxed);
    renderer.draw_again(&card.buffer);
    let fit = window_layout(&card.buffer);
    let reference = card.painter().render(&card.buffer, fit.scale);
    let window = read_window(&fit, reference.width, reference.height)?;
    let comparison = raster::compare(&window, &reference, Tolerance::default());
    report.add("card-late", &window, &reference, &comparison, fit.scale)?;
    Ok(())
}

/// The card's picture at `path`, as a PNG file. The one it lacks is an
/// empty file, which doesn't decode: one that isn't there is read again in
/// each frame, and a frame that waits for a file is never shown again.
fn file(path: &str) -> Option<Cow<'static, [u8]>> {
    let bytes = FILES.get()?.get(path).map_or(&[][..], Vec::as_slice);
    Some(Cow::Borrowed(bytes))
}

/// [`file`], once the files have come.
fn late_file(path: &str) -> Option<Cow<'static, [u8]>> {
    COME.load(Ordering::Relaxed).then(|| file(path)).flatten()
}

/// `image` as a PNG file.
fn png(image: &raster::Image) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    PngEncoder::new(&mut out)
        .write_image(
            &image.rgba,
            image.width,
            image.height,
            image::ExtendedColorType::Rgba8,
        )
        .map_err(|e| format!("a picture didn't encode: {e}"))?;
    Ok(out)
}
