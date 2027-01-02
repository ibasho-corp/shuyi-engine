//! PNG files as RGBA8 pixels, for the tools that read and write pictures,
//! and frames over time as an APNG or a GIF.
//!
//! An animation has two writers. [`encode_apng`] and [`encode_gif`] write
//! each frame whole (`frame-png`'s). [`encode_delta_apng`] and
//! [`encode_delta_gif`] write what changed (`clip`'s): each frame after
//! the first is the rectangle that differs from the frame before, over it,
//! and a frame that differs in nothing makes the one before it last longer.

use std::io::BufWriter;

use shuyi_assets::image::Image;

/// Encodes RGBA8 pixels as PNG.
pub fn encode_png(width: u32, height: u32, rgba: &[u8]) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    {
        let mut encoder = png::Encoder::new(BufWriter::new(&mut out), width, height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.set_compression(png::Compression::High);
        let mut writer = encoder.write_header().map_err(|e| e.to_string())?;
        writer.write_image_data(rgba).map_err(|e| e.to_string())?;
    }
    Ok(out)
}

/// Encodes `frames`, all of one size, as an animated PNG that loops
/// forever, each frame shown for `every` frames of 1/60 s.
pub fn encode_apng(frames: &[&Image], every: u16) -> Result<Vec<u8>, String> {
    let (width, height) = one_size(frames)?;
    let count = u32::try_from(frames.len()).map_err(|_| "too many frames")?;
    let mut out = Vec::new();
    {
        let mut encoder = png::Encoder::new(BufWriter::new(&mut out), width, height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.set_compression(png::Compression::High);
        // 0 plays: it loops forever.
        encoder.set_animated(count, 0).map_err(|e| e.to_string())?;
        encoder
            .set_frame_delay(every, 60)
            .map_err(|e| e.to_string())?;
        let mut writer = encoder.write_header().map_err(|e| e.to_string())?;
        for frame in frames {
            writer
                .write_image_data(&frame.rgba)
                .map_err(|e| e.to_string())?;
        }
        writer.finish().map_err(|e| e.to_string())?;
    }
    Ok(out)
}

/// [`encode_apng`] writing what changed: the same pictures at the same
/// times as a loop forever, each frame after the first as its changed
/// rectangle, and an unchanged one as more time for the one before.
///
/// # Errors
/// No frame, or frames of two sizes.
pub fn encode_delta_apng(frames: &[&Image], every: u16) -> Result<Vec<u8>, String> {
    let (width, height) = one_size(frames)?;
    let parts = parts(&changes(frames), u64::from(every));
    let count = u32::try_from(parts.len()).map_err(|_| "too many frames")?;
    let mut out = Vec::new();
    {
        let mut encoder = png::Encoder::new(BufWriter::new(&mut out), width, height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        // 0 plays: it loops forever.
        encoder.set_animated(count, 0).map_err(|e| e.to_string())?;
        if let Some(first) = parts.first() {
            encoder
                .set_frame_delay(first.delay, 60)
                .map_err(|e| e.to_string())?;
        }
        let mut writer = encoder.write_header().map_err(|e| e.to_string())?;
        for part in &parts {
            let rect = part.rect;
            writer
                .set_frame_delay(part.delay, 60)
                .map_err(|e| e.to_string())?;
            // From the corner, so the size is checked alone.
            writer.reset_frame_position().map_err(|e| e.to_string())?;
            writer
                .set_frame_dimension(rect.width, rect.height)
                .map_err(|e| e.to_string())?;
            writer
                .set_frame_position(rect.x, rect.y)
                .map_err(|e| e.to_string())?;
            let data: Vec<u8> = pixels(frames[part.at], rect).flatten().copied().collect();
            writer.write_image_data(&data).map_err(|e| e.to_string())?;
        }
        writer.finish().map_err(|e| e.to_string())?;
    }
    Ok(out)
}

/// An animated PNG read back: what [`decode_apng`] returns. A set of
/// fields that may grow (ADR-0039).
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Animation {
    /// The frames, in order, each RGBA8 and the whole picture as shown,
    /// a part written over the frames before it.
    pub frames: Vec<Image>,
    /// Each frame's delay, as a fraction of a second: (numerator,
    /// denominator), as the file writes it.
    pub delays: Vec<(u16, u16)>,
    /// How many times it plays: 0 is forever.
    pub plays: u32,
}

/// Decodes an animated PNG as [`encode_apng`] and [`encode_delta_apng`]
/// write it: 8-bit RGBA, each frame the whole picture or a part of it that
/// replaces what was there.
///
/// # Errors
/// Bytes that aren't a PNG, a PNG that isn't animated, another colour type
/// or depth than 8-bit RGBA, a first frame that isn't the whole picture, or
/// a part that is blended over the frame before or follows one that is
/// disposed of.
pub fn decode_apng(bytes: &[u8]) -> Result<Animation, String> {
    let decoder = png::Decoder::new(std::io::Cursor::new(bytes));
    let mut reader = decoder.read_info().map_err(|e| e.to_string())?;
    let info = reader.info();
    let (width, height) = (info.width, info.height);
    if (info.color_type, info.bit_depth) != (png::ColorType::Rgba, png::BitDepth::Eight) {
        return Err(format!(
            "not 8-bit RGBA but {:?} of {} bits: not an APNG frame-png writes",
            info.color_type, info.bit_depth as u8
        ));
    }
    let control = info
        .animation_control()
        .ok_or("not an animated PNG: it has no acTL chunk")?;
    let (count, plays) = (control.num_frames, control.num_plays);
    let size = reader
        .output_buffer_size()
        .ok_or("the picture is too large to decode")?;
    let mut animation = Animation {
        frames: Vec::new(),
        delays: Vec::new(),
        plays,
    };
    // What is on screen, and whether the last frame left it there.
    let mut canvas = Vec::new();
    let mut kept = true;
    for i in 0..count {
        let mut buf = vec![0; size];
        let shown = reader
            .next_frame(&mut buf)
            .map_err(|e| format!("frame {}: {e}", i + 1))?;
        buf.truncate(shown.buffer_size());
        let control = reader
            .info()
            .frame_control()
            .ok_or_else(|| format!("frame {} has no fcTL chunk", i + 1))?;
        let rect = Rect {
            x: control.x_offset,
            y: control.y_offset,
            width: control.width,
            height: control.height,
        };
        if rect == Rect::whole(width, height) {
            canvas = buf;
        } else if !canvas.is_empty() && kept && control.blend_op == png::BlendOp::Source {
            put(&mut canvas, width, rect, &buf);
        } else {
            return Err(format!(
                "frame {} is {}×{} at ({}, {}), not the whole {width}×{height} picture \
                 nor a part that replaces it on the frame before",
                i + 1,
                rect.width,
                rect.height,
                rect.x,
                rect.y
            ));
        }
        kept = control.dispose_op == png::DisposeOp::None;
        animation
            .delays
            .push((control.delay_num, control.delay_den));
        animation.frames.push(Image {
            width,
            height,
            rgba: canvas.clone(),
        });
    }
    Ok(animation)
}

/// Checks that `frames` has a frame and all are the size of the first;
/// returns that size.
fn one_size(frames: &[&Image]) -> Result<(u32, u32), String> {
    let first = frames.first().ok_or("an animation needs a frame")?;
    let (width, height) = (first.width, first.height);
    if let Some(i) = frames
        .iter()
        .position(|f| (f.width, f.height) != (width, height))
    {
        return Err(format!(
            "frame {} is {}×{}, not {width}×{height} as the first",
            i + 1,
            frames[i].width,
            frames[i].height
        ));
    }
    Ok((width, height))
}

/// A rectangle of a picture, in pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Rect {
    x: u32,
    y: u32,
    width: u32,
    height: u32,
}

impl Rect {
    /// The picture of `width` by `height`, all of it.
    fn whole(width: u32, height: u32) -> Self {
        Self {
            x: 0,
            y: 0,
            width,
            height,
        }
    }

    /// The top left pixel alone.
    const CORNER: Self = Self {
        x: 0,
        y: 0,
        width: 1,
        height: 1,
    };
}

/// The smallest rectangle holding every pixel in which the RGBA8 pictures
/// `prev` and `next`, both `width` by `height`, differ; `None` if they
/// don't.
fn changed_rect(prev: &[u8], next: &[u8], width: u32, height: u32) -> Option<Rect> {
    let row = width as usize * 4;
    let differs = |y: &u32| {
        let from = *y as usize * row;
        prev[from..from + row] != next[from..from + row]
    };
    let top = (0..height).find(differs)?;
    let bottom = (top..height).rfind(differs).unwrap_or(top);
    let (mut left, mut right) = (width as usize, 0);
    for y in top..=bottom {
        let from = y as usize * row;
        let a = prev[from..from + row].as_chunks::<4>().0;
        let b = next[from..from + row].as_chunks::<4>().0;
        let mut pairs = a.iter().zip(b);
        if let Some(x) = pairs.position(|(a, b)| a != b) {
            left = left.min(x);
            let last = a.iter().zip(b).rposition(|(a, b)| a != b).unwrap_or(x);
            right = right.max(last + 1);
        }
    }
    let narrow = |n: usize| u32::try_from(n).unwrap_or(width);
    Some(Rect {
        x: narrow(left),
        y: top,
        width: narrow(right - left),
        height: bottom - top + 1,
    })
}

/// The pixels of `rect` in `image`, row by row.
fn pixels(image: &Image, rect: Rect) -> impl Iterator<Item = &[u8; 4]> {
    let row = image.width as usize * 4;
    let (from, to) = (
        rect.x as usize * 4,
        (rect.x as usize + rect.width as usize) * 4,
    );
    (rect.y..rect.y + rect.height).flat_map(move |y| {
        let start = y as usize * row;
        image.rgba[start + from..start + to].as_chunks::<4>().0
    })
}

/// Writes `part`, the pixels of `rect`, over `canvas`, a picture `width`
/// pixels wide.
fn put(canvas: &mut [u8], width: u32, rect: Rect, part: &[u8]) {
    let (row, line) = (width as usize * 4, rect.width as usize * 4);
    for (y, from) in (rect.y as usize..).zip(part.chunks_exact(line)) {
        let to = y * row + rect.x as usize * 4;
        canvas[to..to + line].copy_from_slice(from);
    }
}

/// A frame that differs from the one before it, and for how many frames'
/// time it stays.
struct Change {
    /// Its place among the frames.
    at: usize,
    /// Where it differs; the whole picture for the first.
    rect: Rect,
    /// Its own time and that of each unchanged frame after it.
    shows: u64,
}

/// The frames of `frames`, all of one size, that change the picture.
fn changes(frames: &[&Image]) -> Vec<Change> {
    let mut changes: Vec<Change> = Vec::new();
    for (at, frame) in frames.iter().enumerate() {
        let rect = match at.checked_sub(1) {
            None => Some(Rect::whole(frame.width, frame.height)),
            Some(before) => {
                changed_rect(&frames[before].rgba, &frame.rgba, frame.width, frame.height)
            }
        };
        match (rect, changes.last_mut()) {
            (Some(rect), _) => changes.push(Change { at, rect, shows: 1 }),
            (None, Some(last)) => last.shows += 1,
            // The first frame has a rectangle.
            (None, None) => {}
        }
    }
    changes
}

/// One frame of a delta file.
struct Part {
    /// The frame its pixels are from.
    at: usize,
    /// The part of the picture it writes.
    rect: Rect,
    /// How long it shows, in the file's unit.
    delay: u16,
}

/// The frames a delta file writes for `changes`, `each` units of delay a
/// frame's time. A file's delay holds at most 65 535 units: past that, the
/// top left pixel, which changes nothing, carries on.
fn parts(changes: &[Change], each: u64) -> Vec<Part> {
    let most = u64::from(u16::MAX);
    let mut parts = Vec::new();
    for change in changes {
        let mut left = change.shows.saturating_mul(each);
        let mut rect = change.rect;
        loop {
            // No part under 2, which browsers slow in a GIF.
            let delay = if left == most + 1 {
                most - 1
            } else {
                left.min(most)
            };
            parts.push(Part {
                at: change.at,
                rect,
                delay: u16::try_from(delay).unwrap_or(u16::MAX),
            });
            left -= delay;
            if left == 0 {
                break;
            }
            rect = Rect::CORNER;
        }
    }
    parts
}

/// Colours in the order first met, each with its index: a last-colour
/// cache over a small open-addressed table, as a picture's pixels are
/// looked up one by one and mostly repeat.
struct Palette {
    colours: Vec<[u8; 3]>,
    /// The key and index last looked up.
    last: (u32, usize),
    /// A key and its index; a key of 0 is an empty slot. A power of two
    /// long, at most half full.
    slots: Vec<(u32, usize)>,
}

impl Default for Palette {
    fn default() -> Self {
        Self {
            colours: Vec::new(),
            last: (0, 0),
            slots: vec![(0, 0); 2 * GIF_COLOURS],
        }
    }
}

impl Palette {
    /// The index of `rgb`, added if it is new.
    fn index(&mut self, rgb: [u8; 3]) -> usize {
        let [r, g, b] = rgb;
        // Never 0.
        let key = u32::from_be_bytes([1, r, g, b]);
        if key == self.last.0 {
            return self.last.1;
        }
        let mask = self.slots.len() - 1;
        let mut at = Self::slot(key, self.slots.len());
        let index = loop {
            let (found, index) = self.slots[at];
            if found == key {
                break index;
            }
            if found == 0 {
                let index = self.colours.len();
                self.colours.push(rgb);
                self.slots[at] = (key, index);
                if self.colours.len() * 2 > self.slots.len() {
                    self.grow();
                }
                break index;
            }
            at = (at + 1) & mask;
        };
        self.last = (key, index);
        index
    }

    /// [`Palette::index`] as a GIF's pixel, for a palette of at most 256
    /// colours.
    fn byte(&mut self, &[r, g, b, _]: &[u8; 4]) -> u8 {
        u8::try_from(self.index([r, g, b])).unwrap_or(u8::MAX)
    }

    /// Where `key`'s search starts in a table of `len`, a power of two.
    fn slot(key: u32, len: usize) -> usize {
        (key.wrapping_mul(0x9E37_79B1) >> (32 - len.trailing_zeros())) as usize
    }

    /// Doubles the table.
    fn grow(&mut self) {
        let len = self.slots.len() * 2;
        let old = std::mem::replace(&mut self.slots, vec![(0, 0); len]);
        for (key, index) in old.into_iter().filter(|(key, _)| *key != 0) {
            let mut at = Self::slot(key, len);
            while self.slots[at].0 != 0 {
                at = (at + 1) & (len - 1);
            }
            self.slots[at] = (key, index);
        }
    }
}

/// Most colours a GIF's palette holds.
const GIF_COLOURS: usize = 256;

/// The palettes of a GIF: one for every frame, or one per frame. Each
/// lists the RGB colours in the order a scan of the pixels first meets
/// them.
#[derive(Debug, PartialEq, Eq)]
enum Palettes {
    /// All frames together have at most 256 colours.
    Global(Vec<[u8; 3]>),
    /// Each frame's own colours, at most 256 each.
    PerFrame(Vec<Vec<[u8; 3]>>),
}

/// The colours of `frames`, in scan order.
fn scan_colours<'a>(frames: impl IntoIterator<Item = &'a Image>) -> Vec<[u8; 3]> {
    let mut palette = Palette::default();
    for frame in frames {
        for &[r, g, b, _] in frame.rgba.as_chunks::<4>().0 {
            palette.index([r, g, b]);
        }
    }
    palette.colours
}

/// Why frame `i` (from 0) is no GIF: a pixel of it is not opaque.
fn not_opaque(i: usize) -> String {
    format!(
        "frame {} has pixels that are not opaque, which a GIF can't show \
         exactly: write it with --apng",
        i + 1
    )
}

/// Why frame `i` (from 0) is no GIF: it has `colours` colours.
fn too_many(i: usize, colours: usize) -> String {
    format!(
        "frame {} has {colours} colours, more than the {GIF_COLOURS} of a GIF: \
         write it with --apng",
        i + 1
    )
}

/// The exact palettes of `frames`: one global palette if they have at
/// most 256 colours together, else one per frame. A pixel not opaque, or
/// a frame of more than 256 colours, is an error naming the frame (from
/// 1): a GIF of them would not be exact, and we never quantize.
fn palettes(frames: &[&Image]) -> Result<Palettes, String> {
    for (i, frame) in frames.iter().enumerate() {
        if frame
            .rgba
            .as_chunks::<4>()
            .0
            .iter()
            .any(|pixel| pixel[3] != 255)
        {
            return Err(not_opaque(i));
        }
    }
    let all = scan_colours(frames.iter().copied());
    if all.len() <= GIF_COLOURS {
        return Ok(Palettes::Global(all));
    }
    frames
        .iter()
        .enumerate()
        .map(|(i, frame)| {
            let colours = scan_colours([*frame]);
            if colours.len() > GIF_COLOURS {
                Err(too_many(i, colours.len()))
            } else {
                Ok(colours)
            }
        })
        .collect::<Result<_, _>>()
        .map(Palettes::PerFrame)
}

/// A GIF frame's delay for `every` frames of 1/60 s: hundredths of a
/// second, to the nearest, at least 2 (browsers slow a GIF whose delay is
/// under 2).
pub fn gif_delay(every: u32) -> u32 {
    (every.saturating_mul(100).saturating_add(30) / 60).max(2)
}

/// Encodes `frames`, all of one size, as a GIF that loops forever, each
/// frame shown for `every` frames of 1/60 s ([`gif_delay`]). Its palette
/// is exact: the colours of the frames, global if they have at most 256
/// together, else one per frame; never quantized or dithered.
///
/// # Errors
/// No frame, frames of two sizes, a frame larger than 65 535 pixels a
/// side, a pixel not opaque, or a frame of more than 256 colours (the
/// error names the frame and suggests `--apng`).
pub fn encode_gif(frames: &[&Image], every: u32) -> Result<Vec<u8>, String> {
    let (width, height, delay) = gif_shape(frames, every)?;
    let palettes = palettes(frames)?;
    let flat = |colours: &[[u8; 3]]| colours.concat();
    let global = match &palettes {
        Palettes::Global(colours) => flat(colours),
        Palettes::PerFrame(_) => Vec::new(),
    };
    let mut encoder = gif_encoder(width, height, &global)?;
    for (i, frame) in frames.iter().enumerate() {
        let colours = match &palettes {
            Palettes::Global(colours) => colours,
            Palettes::PerFrame(each) => &each[i],
        };
        // At most 256 colours (`palettes`): each has an index.
        let mut index = Palette::default();
        for &colour in colours {
            index.index(colour);
        }
        let pixels: Vec<u8> = frame
            .rgba
            .as_chunks::<4>()
            .0
            .iter()
            .map(|pixel| index.byte(pixel))
            .collect();
        let mut gif_frame = match &palettes {
            Palettes::Global(_) => gif::Frame::from_indexed_pixels(width, height, pixels, None),
            Palettes::PerFrame(_) => {
                gif::Frame::from_palette_pixels(width, height, pixels, flat(colours), None)
            }
        };
        gif_frame.delay = delay;
        encoder.write_frame(&gif_frame).map_err(|e| e.to_string())?;
    }
    encoder.into_inner().map_err(|e| e.to_string())
}

/// A GIF's width, height and a frame's delay ([`gif_delay`]), for `frames`
/// `every` frames of 1/60 s apart.
fn gif_shape(frames: &[&Image], every: u32) -> Result<(u16, u16, u16), String> {
    let (width, height) = one_size(frames)?;
    let side = |n: u32| {
        u16::try_from(n).map_err(|_| format!("a GIF is at most 65535 pixels a side, not {n}"))
    };
    let (width, height) = (side(width)?, side(height)?);
    let delay = u16::try_from(gif_delay(every)).map_err(|_| "--every: too long for a GIF")?;
    Ok((width, height, delay))
}

/// A GIF that loops forever, with the global palette `global` (none if
/// empty).
fn gif_encoder(width: u16, height: u16, global: &[u8]) -> Result<gif::Encoder<Vec<u8>>, String> {
    let mut encoder =
        gif::Encoder::new(Vec::new(), width, height, global).map_err(|e| e.to_string())?;
    encoder
        .set_repeat(gif::Repeat::Infinite)
        .map_err(|e| e.to_string())?;
    Ok(encoder)
}

/// [`encode_gif`] writing what changed: the same pictures at the same
/// times as a loop forever, each frame after the first as its changed
/// rectangle over the one before, and an unchanged one as more time for
/// that one. Its palette is exact, as [`encode_gif`]'s.
///
/// # Errors
/// As [`encode_gif`].
pub fn encode_delta_gif(frames: &[&Image], every: u32) -> Result<Vec<u8>, String> {
    let (width, height, delay) = gif_shape(frames, every)?;
    // A frame that changes nothing holds nothing new: only the changes
    // are looked at.
    let changes = changes(frames);
    for change in &changes {
        if pixels(frames[change.at], change.rect).any(|pixel| pixel[3] != 255) {
            return Err(not_opaque(change.at));
        }
    }
    let mut all = Palette::default();
    for change in &changes {
        if all.colours.len() > GIF_COLOURS {
            break;
        }
        for &[r, g, b, _] in pixels(frames[change.at], change.rect) {
            all.index([r, g, b]);
        }
    }
    let global = all.colours.len() <= GIF_COLOURS;
    if !global {
        for change in &changes {
            let colours = scan_colours([frames[change.at]]).len();
            if colours > GIF_COLOURS {
                return Err(too_many(change.at, colours));
            }
        }
    }
    let palette = if global {
        all.colours.concat()
    } else {
        Vec::new()
    };
    let mut encoder = gif_encoder(width, height, &palette)?;
    for part in parts(&changes, u64::from(delay)) {
        let mut own = Palette::default();
        let index = if global { &mut all } else { &mut own };
        let indexed: Vec<u8> = pixels(frames[part.at], part.rect)
            .map(|pixel| index.byte(pixel))
            .collect();
        // Within the sides, which fit.
        let narrow = |n: u32| u16::try_from(n).unwrap_or(u16::MAX);
        let (w, h) = (narrow(part.rect.width), narrow(part.rect.height));
        let mut frame = if global {
            gif::Frame::from_indexed_pixels(w, h, indexed, None)
        } else {
            gif::Frame::from_palette_pixels(w, h, indexed, own.colours.concat(), None)
        };
        frame.left = narrow(part.rect.x);
        frame.top = narrow(part.rect.y);
        frame.delay = part.delay;
        encoder.write_frame(&frame).map_err(|e| e.to_string())?;
    }
    encoder.into_inner().map_err(|e| e.to_string())
}

/// Decodes a PNG to (width, height, RGBA8 pixels).
pub fn decode_png(bytes: &[u8]) -> Result<(u32, u32, Vec<u8>), String> {
    let mut decoder = png::Decoder::new(std::io::Cursor::new(bytes));
    // Any PNG comes out as RGBA8.
    let mut wanted = png::Transformations::EXPAND;
    wanted.insert(png::Transformations::ALPHA);
    wanted.insert(png::Transformations::STRIP_16);
    decoder.set_transformations(wanted);
    let mut reader = decoder.read_info().map_err(|e| e.to_string())?;
    let size = reader
        .output_buffer_size()
        .ok_or("the picture is too large to decode")?;
    let mut buf = vec![0; size];
    let info = reader.next_frame(&mut buf).map_err(|e| e.to_string())?;
    buf.truncate(info.buffer_size());
    Ok((info.width, info.height, buf))
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    #[test]
    fn png_round_trips() {
        let rgba: Vec<u8> = (0..2 * 3 * 4)
            .map(|i| u8::try_from(i * 10).unwrap())
            .collect();
        let png = encode_png(2, 3, &rgba).unwrap();
        assert_eq!(decode_png(&png).unwrap(), (2, 3, rgba));
        assert!(decode_png(b"nope").is_err());
        assert!(encode_png(2, 3, &[0; 4]).is_err());
    }

    #[test]
    fn an_apng_decodes_to_its_frames_and_their_delays_looping_forever() {
        let frame = |v: u8| Image {
            width: 2,
            height: 1,
            rgba: vec![v, 0, 255 - v, 255, 0, v, 0, 255],
        };
        let frames = [frame(10), frame(20), frame(30)];
        let apng = encode_apng(&frames.iter().collect::<Vec<_>>(), 3).unwrap();
        let animation = decode_apng(&apng).unwrap();
        assert_eq!(animation.frames, frames);
        assert_eq!(animation.delays, [(3, 60); 3]);
        assert_eq!(animation.plays, 0);
        // A still PNG, or no PNG, is no APNG.
        let still = encode_png(2, 1, &frames[0].rgba).unwrap();
        assert!(
            decode_apng(&still)
                .unwrap_err()
                .contains("not an animated PNG")
        );
        assert!(decode_apng(b"nope").is_err());
        // No frame, or frames of two sizes, are errors.
        assert!(encode_apng(&[], 3).is_err());
        let wide = Image {
            width: 3,
            height: 1,
            rgba: vec![0; 12],
        };
        let error = encode_apng(&[&frames[0], &wide], 3).unwrap_err();
        assert_eq!(error, "frame 2 is 3×1, not 2×1 as the first");
    }

    /// A two-frame APNG of a 2 × 2 picture, colour type `color`, whose
    /// second frame is the 1 × 1 pixel at (1, 1) if `part` is set, with
    /// `ops` for the two frames.
    fn apng_of(color: png::ColorType, part: bool) -> Vec<u8> {
        apng_with(color, part, [png::DisposeOp::None; 2], png::BlendOp::Source)
    }

    /// [`apng_of`] disposing of each frame as `dispose` says, and blending
    /// the second as `blend` says.
    fn apng_with(
        color: png::ColorType,
        part: bool,
        dispose: [png::DisposeOp; 2],
        blend: png::BlendOp,
    ) -> Vec<u8> {
        let channels = color.samples();
        let mut out = Vec::new();
        {
            let mut encoder = png::Encoder::new(&mut out, 2, 2);
            encoder.set_color(color);
            encoder.set_depth(png::BitDepth::Eight);
            encoder.set_animated(2, 0).unwrap();
            let mut writer = encoder.write_header().unwrap();
            writer.set_dispose_op(dispose[0]).unwrap();
            writer.write_image_data(&vec![7; 4 * channels]).unwrap();
            writer.set_dispose_op(dispose[1]).unwrap();
            writer.set_blend_op(blend).unwrap();
            if part {
                writer.set_frame_dimension(1, 1).unwrap();
                writer.set_frame_position(1, 1).unwrap();
                writer.write_image_data(&vec![9; channels]).unwrap();
            } else {
                writer.write_image_data(&vec![9; 4 * channels]).unwrap();
            }
            writer.finish().unwrap();
        }
        out
    }

    #[test]
    fn an_apng_composes_its_parts_and_refuses_what_it_cant() {
        let whole = decode_apng(&apng_of(png::ColorType::Rgba, false)).unwrap();
        assert_eq!(whole.frames.len(), 2);
        assert_eq!(whole.frames[1].rgba, [9; 16]);
        // A part replaces its pixels on the frame before.
        let parted = decode_apng(&apng_of(png::ColorType::Rgba, true)).unwrap();
        let mut composed = [7; 16];
        composed[12..].copy_from_slice(&[9; 4]);
        assert_eq!(parted.frames[1].rgba, composed);
        // One blended over it, or after a frame disposed of, is refused.
        let (none, background) = (png::DisposeOp::None, png::DisposeOp::Background);
        for (dispose, blend) in [
            ([none; 2], png::BlendOp::Over),
            ([background, none], png::BlendOp::Source),
        ] {
            let bytes = apng_with(png::ColorType::Rgba, true, dispose, blend);
            let error = decode_apng(&bytes).unwrap_err();
            assert!(
                error.starts_with("frame 2 is 1×1 at (1, 1), not the whole 2×2 picture"),
                "{error}"
            );
        }
        assert!(
            decode_apng(&apng_of(png::ColorType::Rgb, false))
                .unwrap_err()
                .starts_with("not 8-bit RGBA but Rgb of 8 bits")
        );
        assert!(decode_apng(&apng_of(png::ColorType::Grayscale, false)).is_err());
    }

    /// An opaque frame of `n` pixels in a row, colours `first` to
    /// `first + n − 1` (each a different RGB).
    fn colours(first: u32, n: u32) -> Image {
        let rgba = (first..first + n)
            .flat_map(|c| {
                let [_, r, g, b] = c.to_be_bytes();
                [r, g, b, 255]
            })
            .collect();
        Image {
            width: n,
            height: 1,
            rgba,
        }
    }

    #[test]
    fn the_palette_is_global_per_frame_or_too_many() {
        // 256 together: one global palette, in scan order.
        let (a, b) = (colours(0, 200), colours(56, 200));
        let Palettes::Global(global) = palettes(&[&a, &b]).unwrap() else {
            panic!("not global");
        };
        assert_eq!(global.len(), 256);
        assert_eq!((global[0], global[255]), ([0, 0, 0], [0, 0, 255]));
        // 200 each, 300 together: one palette each.
        let c = colours(100, 200);
        let b = colours(300, 200);
        let Palettes::PerFrame(each) = palettes(&[&c, &b]).unwrap() else {
            panic!("not per frame");
        };
        assert_eq!((each[0].len(), each[1].len()), (200, 200));
        assert_eq!(each[1][0], [0, 1, 44]);
        // 257 in frame 2: an error naming it.
        let many = colours(0, 257);
        assert_eq!(
            palettes(&[&c, &many]).unwrap_err(),
            "frame 2 has 257 colours, more than the 256 of a GIF: write it with --apng"
        );
        // A pixel not opaque.
        let mut clear = colours(0, 2);
        clear.rgba[7] = 128;
        assert!(
            palettes(&[&clear])
                .unwrap_err()
                .starts_with("frame 1 has pixels that are not opaque")
        );
    }

    #[test]
    fn a_gif_delay_is_hundredths_to_the_nearest_at_least_2() {
        let delays = [1, 3, 6, 2000].map(gif_delay);
        assert_eq!(delays, [2, 5, 10, 3333]);
        assert_eq!(gif_delay(2), 3);
    }

    /// The frames, delays and repeat of `bytes`, decoded as RGBA, and
    /// whether each frame has its own palette.
    fn decode_gif(bytes: &[u8]) -> (Vec<Vec<u8>>, Vec<u16>, gif::Repeat, Vec<bool>) {
        let mut options = gif::DecodeOptions::new();
        options.set_color_output(gif::ColorOutput::RGBA);
        let mut decoder = options.read_info(bytes).unwrap();
        let (mut frames, mut delays, mut local) = (Vec::new(), Vec::new(), Vec::new());
        while let Some(frame) = decoder.read_next_frame().unwrap() {
            frames.push(frame.buffer.to_vec());
            delays.push(frame.delay);
            local.push(frame.palette.is_some());
        }
        (frames, delays, decoder.repeat(), local)
    }

    /// What a delta GIF shows: each written frame composed over the ones
    /// before, with its delay.
    fn shown_gif(bytes: &[u8]) -> Vec<(Vec<u8>, u64)> {
        let mut options = gif::DecodeOptions::new();
        options.set_color_output(gif::ColorOutput::RGBA);
        let mut decoder = options.read_info(bytes).unwrap();
        let (width, height) = (u32::from(decoder.width()), u32::from(decoder.height()));
        assert_eq!(decoder.repeat(), gif::Repeat::Infinite);
        let mut canvas = vec![0; width as usize * height as usize * 4];
        let mut shown = Vec::new();
        while let Some(frame) = decoder.read_next_frame().unwrap() {
            assert_eq!(frame.dispose, gif::DisposalMethod::Keep);
            let rect = Rect {
                x: frame.left.into(),
                y: frame.top.into(),
                width: frame.width.into(),
                height: frame.height.into(),
            };
            put(&mut canvas, width, rect, &frame.buffer);
            shown.push((canvas.clone(), u64::from(frame.delay)));
        }
        shown
    }

    /// What a delta APNG shows, its delays in 1/60 s.
    fn shown_apng(bytes: &[u8]) -> Vec<(Vec<u8>, u64)> {
        let animation = decode_apng(bytes).unwrap();
        assert_eq!(animation.plays, 0);
        assert!(animation.delays.iter().all(|&(_, den)| den == 60));
        let delays = animation.delays.iter().map(|&(num, _)| u64::from(num));
        let frames = animation.frames.into_iter().map(|image| image.rgba);
        frames.zip(delays).collect()
    }

    /// That `shown` is `frames`, `each` units of delay a frame: every
    /// picture on screen is that of each frame whose time it covers, and
    /// it ends when they do.
    fn assert_plays(shown: &[(Vec<u8>, u64)], frames: &[Image], each: u64) {
        let mut at = 0;
        for (picture, delay) in shown {
            assert!(*delay > 0);
            for frame in at / each..=(at + delay - 1) / each {
                let frame = usize::try_from(frame).unwrap();
                assert!(*picture == frames[frame].rgba, "frame {}", frame + 1);
            }
            at += delay;
        }
        assert_eq!(at, each * frames.len() as u64);
    }

    /// Both delta writers' files play as `frames`, `every` frames of 1/60 s
    /// each.
    fn assert_both_play(frames: &[Image], every: u16) {
        let refs: Vec<&Image> = frames.iter().collect();
        let gif = encode_delta_gif(&refs, every.into()).unwrap();
        assert_plays(&shown_gif(&gif), frames, gif_delay(every.into()).into());
        let apng = encode_delta_apng(&refs, every).unwrap();
        assert_plays(&shown_apng(&apng), frames, every.into());
    }

    /// A `width` by `height` picture of one opaque grey `shade`.
    fn flat(width: u32, height: u32, shade: u8) -> Image {
        Image {
            width,
            height,
            rgba: [shade, shade, shade, 255].repeat(width as usize * height as usize),
        }
    }

    /// `image` with the rectangle at (x, y) of w by h, clipped to it, filled
    /// with the grey `shade`.
    fn filled(image: &Image, [x, y, w, h]: [u32; 4], shade: u8) -> Image {
        let mut image = image.clone();
        let (x, y) = (x % image.width, y % image.height);
        let rect = Rect {
            x,
            y,
            width: w.min(image.width - x),
            height: h.min(image.height - y),
        };
        let part = flat(rect.width, rect.height, shade).rgba;
        put(&mut image.rgba, image.width, rect, &part);
        image
    }

    /// Up to 8 frames of one size up to 64 by 64, of a few colours: each
    /// after the first is the one before, with a rectangle filled or not.
    fn animation() -> impl Strategy<Value = Vec<Image>> {
        let change = proptest::option::of(([0..64_u32, 0..64_u32, 1..64_u32, 1..64_u32], 0..4_u8));
        (1..=64_u32, 1..=64_u32)
            .prop_flat_map(move |(width, height)| {
                let first = proptest::collection::vec(0..4_u8, (width * height) as usize);
                let changes = proptest::collection::vec(change.clone(), 0..8);
                (Just((width, height)), first, changes)
            })
            .prop_map(|((width, height), first, changes)| {
                let rgba = first.iter().flat_map(|&c| [c, 0, c, 255]).collect();
                let mut frames = vec![Image {
                    width,
                    height,
                    rgba,
                }];
                for change in changes {
                    let before = &frames[frames.len() - 1];
                    let next = match change {
                        Some((rect, shade)) => filled(before, rect, shade),
                        None => before.clone(),
                    };
                    frames.push(next);
                }
                frames
            })
    }

    proptest! {
        #[test]
        fn a_delta_animation_shows_each_frame_at_its_time(
            frames in animation(),
            every in 1..8_u16,
        ) {
            assert_both_play(&frames, every);
        }
    }

    #[test]
    fn a_still_picture_is_one_frame_shown_for_all_the_time() {
        let frames = vec![flat(5, 4, 9); 6];
        assert_both_play(&frames, 3);
        let refs: Vec<&Image> = frames.iter().collect();
        assert_eq!(shown_gif(&encode_delta_gif(&refs, 3).unwrap()).len(), 1);
        assert_eq!(shown_apng(&encode_delta_apng(&refs, 3).unwrap()).len(), 1);
    }

    #[test]
    fn a_still_past_the_longest_delay_is_carried_on_by_a_pixel() {
        let first = flat(5, 4, 9);
        let mut frames = vec![first.clone(); 200];
        frames.push(filled(&first, [2, 1, 2, 2], 7));
        // 200 frames of 600 are 120 000 in an APNG, 200 000 in a GIF.
        assert_both_play(&frames, 600);
        let refs: Vec<&Image> = frames.iter().collect();
        assert_eq!(shown_gif(&encode_delta_gif(&refs, 600).unwrap()).len(), 5);
        assert_eq!(shown_apng(&encode_delta_apng(&refs, 600).unwrap()).len(), 3);
        // No part is under 2 hundredths.
        let change = Change {
            at: 0,
            rect: Rect::CORNER,
            shows: u64::from(u16::MAX) + 1,
        };
        let delays: Vec<u16> = parts(&[change], 1).iter().map(|p| p.delay).collect();
        assert_eq!(delays, [u16::MAX - 1, 2]);
    }

    #[test]
    fn a_change_of_one_pixel_at_each_corner_is_a_part_of_one_pixel() {
        let mut frames = vec![flat(7, 5, 0)];
        for corner in [[0, 0, 1, 1], [6, 0, 1, 1], [0, 4, 1, 1], [6, 4, 1, 1]] {
            let next = filled(&frames[frames.len() - 1], corner, 200);
            frames.push(next);
        }
        assert_both_play(&frames, 3);
        for (before, after) in frames.iter().zip(&frames[1..]) {
            let rect = changed_rect(&before.rgba, &after.rgba, 7, 5).unwrap();
            assert_eq!((rect.width, rect.height), (1, 1));
        }
        assert_eq!(changed_rect(&frames[0].rgba, &frames[0].rgba, 7, 5), None);
        // Two opposite corners: all of it.
        let both = changed_rect(&frames[0].rgba, &frames[4].rgba, 7, 5);
        assert_eq!(both, Some(Rect::whole(7, 5)));
    }

    #[test]
    fn a_delta_gif_has_a_palette_a_frame_past_256_colours_and_never_quantizes() {
        // 300 together, 200 each.
        let frames = [colours(0, 200), colours(100, 200), colours(100, 200)];
        assert_both_play(&frames, 2);
        // 257 in frame 2 is the whole-frame writer's error, though its
        // changed part alone has one colour.
        let mut first = colours(0, 257);
        first.rgba[256 * 4..].copy_from_slice(&[0, 0, 0, 255]);
        let many = colours(0, 257);
        let error = encode_delta_gif(&[&first, &many], 3).unwrap_err();
        assert_eq!(
            error,
            "frame 2 has 257 colours, more than the 256 of a GIF: write it with --apng"
        );
        assert_eq!(error, encode_gif(&[&first, &many], 3).unwrap_err());
        let mut clear = colours(0, 2);
        clear.rgba[7] = 128;
        let error = encode_delta_gif(&[&colours(0, 2), &clear], 3).unwrap_err();
        assert!(
            error.starts_with("frame 2 has pixels that are not opaque"),
            "{error}"
        );
        assert!(encode_delta_gif(&[], 3).is_err());
        assert!(encode_delta_apng(&[], 3).is_err());
    }

    /// The byte budget of a mostly still clip: its first picture's, and
    /// 2 KiB for each frame that changes (ticket 4016).
    #[test]
    fn a_mostly_still_clip_costs_what_changes_in_it() {
        // 256 by 256, its pixels one of 16 greys in no order, so a whole
        // frame packs badly; a 16 by 16 square changes every sixth frame.
        let mut first = flat(256, 256, 0);
        let mut seed = 1_u32;
        for pixel in first.rgba.as_chunks_mut::<4>().0 {
            seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
            let shade = u8::try_from((seed >> 16) % 16).unwrap() * 16;
            *pixel = [shade, shade, shade, 255];
        }
        let mut frames = vec![first.clone()];
        for i in 1..60_u32 {
            let before = &frames[frames.len() - 1];
            let next = if i % 6 == 0 {
                let shade = u8::try_from(i).unwrap();
                filled(before, [i * 3, i * 2, 16, 16], shade)
            } else {
                before.clone()
            };
            frames.push(next);
        }
        let refs: Vec<&Image> = frames.iter().collect();
        let one = encode_delta_gif(&[&first], 1).unwrap().len();
        let clip = encode_delta_gif(&refs, 1).unwrap().len();
        let budget = one + 9 * 2048;
        assert!(clip <= budget, "{clip} bytes, over {budget}");
        assert_both_play(&frames, 1);
    }

    /// `encode_gif`'s bytes are `frame-png --gif`'s: a change of how it
    /// finds colours keeps every one of them (ticket 4016).
    #[test]
    fn a_whole_frame_gif_keeps_its_bytes() {
        let shape = |mut image: Image| {
            image.width = 20;
            image.height = 10;
            image
        };
        let digest = |frames: &[Image]| {
            let refs: Vec<&Image> = frames.iter().collect();
            crate::sha256::hex(&encode_gif(&refs, 3).unwrap())
        };
        // One global palette, then a palette per frame.
        let global = [shape(colours(0, 200)), shape(colours(56, 200))];
        let each = [shape(colours(0, 200)), shape(colours(100, 200))];
        assert_eq!(
            digest(&global),
            "4a45d84323aa83b334db6543ad3b2d644d7fd919a2e27192a9b05d920ca10452"
        );
        assert_eq!(
            digest(&each),
            "3284d16f93ee82e8723652ac504f141a248886a45073a6332ed70ba71dc90091"
        );
    }

    #[test]
    fn a_gif_decodes_to_its_frames_and_their_delays_looping_forever() {
        let shape = |mut image: Image| {
            // 2 rows of 100.
            image.width = 100;
            image.height = 2;
            image
        };
        let frames = [shape(colours(0, 200)), shape(colours(56, 200))];
        let refs: Vec<&Image> = frames.iter().collect();
        let (decoded, delays, repeat, local) = decode_gif(&encode_gif(&refs, 3).unwrap());
        assert_eq!(decoded, [frames[0].rgba.clone(), frames[1].rgba.clone()]);
        assert_eq!(
            (delays, repeat, local),
            (vec![5, 5], gif::Repeat::Infinite, vec![false, false])
        );
        // 300 together: a palette each, and still exact.
        let frames = [shape(colours(0, 200)), shape(colours(100, 200))];
        let refs: Vec<&Image> = frames.iter().collect();
        let (decoded, delays, _, local) = decode_gif(&encode_gif(&refs, 1).unwrap());
        assert_eq!(decoded, [frames[0].rgba.clone(), frames[1].rgba.clone()]);
        assert_eq!((delays, local), (vec![2, 2], vec![true, true]));
        // No frame, two sizes, or too many colours are errors.
        assert!(encode_gif(&[], 3).is_err());
        let wide = colours(0, 3);
        assert_eq!(
            encode_gif(&[&colours(0, 2), &wide], 3).unwrap_err(),
            "frame 2 is 3×1, not 2×1 as the first"
        );
        assert!(encode_gif(&[&colours(0, 257)], 3).is_err());
        assert!(
            encode_gif(&[&colours(0, 70_000)], 3)
                .unwrap_err()
                .contains("65535")
        );
    }
}
