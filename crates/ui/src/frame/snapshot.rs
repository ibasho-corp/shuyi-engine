//! Text dump of a [`GlyphBuffer`] for snapshot tests:
//!
//! ```text
//! <glyph rows, a char a cell, trailing spaces kept>
//! --- colours ---
//! <rows of single-char keys, one per cell>
//! --- legend ---
//! a = fg:text bg:panel
//! b = fg:highlight bg:#1c3a79
//! --- overlays ---
//! over  18,46 11x2  hp_mid
//! over  sprite 8,8 80x80  images/test_card.png 0,0 16x16
//! over  text 8,96 30x8  fonts/ui "Score 100"
//! ```
//!
//! Each distinct (fg, bg) pair gets a key in first-seen order (row-major):
//! `a-z`, `A-Z`, `0-9`, then further Unicode letters should a screen ever
//! use more than 62 pairs. Colours print as their palette name when one
//! matches exactly, else as `#rrggbb`. Lines end in `\n` on every OS.
//!
//! A wide character's second cell (a continuation,
//! [`Cell::is_continuation`]) prints as nothing in the glyph rows, so a row
//! with wide text reads as it is drawn, the wide character taking the
//! room of two: such a row has fewer chars than the buffer is wide. The
//! colour rows still have a key a cell.
//!
//! The overlays section lists the buffer's items in drawing order, in
//! console pixels; it is left out when there are none. A rectangle
//! is `layer  x,y wxh  colour`. A sprite is
//! `layer  sprite x,y wxh  image x,y wxh`: where it is drawn (`dest`), the
//! image's path in the asset bundle, and the part of the image shown
//! (`src`). After that come, only when they aren't the default, ` flip`,
//! ` opacity=N` (below 255), ` bright=N` (below 255: darkened),
//! ` solid=colour`, ` dimmed`,
//! ` shade=grey:red,green,blue` or ` tint=colour` (how its pixels are
//! coloured; a shade is a light's numbers in thousandths), ` blend=add`
//! or ` blend=multiply` (not laid over what is under it), ` marks=N`, ` inside=N` or ` edge=N/W` (which
//! mask it makes, or is drawn inside or on the edge of, `W` console pixels
//! wide), ` clip=x,y wxh` (not all of `dest` is drawn), a half-step nine-slice's
//! ` band=…` and ` sort=z,y,order` (its [`SortKey`], not the default).
//! A rectangle's line is followed, only when they aren't the default, by
//! ` opacity=N` (below 255), ` blend=add` or ` blend=multiply`, and
//! ` sort=z,y,order`. A painted picture
//! (ADR-0078) is `layer  painted x,y wxh  id WxH kind rN hash`: where it is
//! drawn (`dest`), the picture's id, its size, `rgba`, `indexed` or
//! `one-bit`, its revision and the FNV hash of its pixels, palette and mask
//! (sixteen hex digits), so a test sees it changed without reading it;
//! `id missing` when the frame's table lacks it. After that come
//! ` src=x,y wxh` (not the whole picture), ` bright=N` and ` clip=x,y wxh`,
//! only when they aren't the default.
//!
//! A text run ([`GlyphBuffer::add_text`], ADR-0178) prints one line, where
//! its first sprite still shown is, and its sprites print nothing on their
//! own:
//!
//! ```text
//! over  text 11,3 48x11  fonts/ui "Score 100" solid=highlight outline=#000000 shadow=#000000:1,1 align=center
//! ```
//!
//! After the layer come `text`, the run's [`rect`](crate::frame::TextRun::rect),
//! its font's id and its text, quoted as Rust's `{:?}` prints a `str`.
//! Then, each only when it is set: ` solid=colour` (every glyph in one
//! colour), ` outline=colour`, ` shadow=colour:dx,dy`, ` align=center` or
//! ` align=right`, ` width=N` (its `max_width`), ` lines=N` (its
//! `max_lines`), ` bright=N` (its first sprite's brightness, below 255:
//! [`GlyphBuffer::fade`]), ` missing="chars"` (the characters no font
//! could draw, [`TextRun::missing`](crate::frame::TextRun::missing)), and
//! last ` cut` (some of it isn't shown,
//! [`TextRun::cut`](crate::frame::TextRun::cut)).
//!
//! A gizmo of the debug view (ADR-0085) is `over  gizmo channel role` and
//! its shape: `rect x,y wxh`, `line x,y x,y` (from, to), `cross x,y n`
//! (centre, arm), `circle x,y r` (centre, radius) or `label x,y "text"`
//! (the pixel it was placed at, and its text). After that comes
//! ` clip=x,y wxh` when not all of the shape is drawn (never for a label,
//! whose glyphs are in the cells):
//!
//! ```text
//! over  gizmo grid bounds line 0,0 0,159
//! over  gizmo grid note rect 32,48 16x16
//! over  gizmo grid note label 32,48 "0"
//! ```
//!
//! The glyph styles section lists the cells whose glyph is drawn moved or
//! bold (a key cap's name), row by row, as `x,y  dx,dy`
//! (signed pixels) and ` bold`; it is left out when there are none:
//!
//! ```text
//! --- glyph styles ---
//! 2,0  +3,+1 bold
//! ```
//!
//! A frame with a [`Veil`](crate::frame::Veil) has a line
//! `--- veil: colour alpha ---` (the colour as the legend prints it), and
//! one showing a screen transition look a line
//! `--- transition: fade 375/1000 ---` (the look's name and how far it is,
//! [`TransitionNote`](crate::frame::TransitionNote)), and one moved by a
//! shake a line `--- shake: dx,dy ---` (whole console pixels,
//! [`GlyphBuffer::set_shake`]), in that order, after the glyph styles and
//! before the backdrop, each only when present:
//!
//! ```text
//! --- veil: black 128 ---
//! --- transition: fade 375/1000 ---
//! --- shake: 2,-1 ---
//! ```
//!
//! A see-through cell gets a key of its own, whose legend line
//! says `bg:see-through`: in the colour rows a hole can't be taken for a
//! blank cell. When the buffer has a backdrop, a line
//! `--- backdrop: clip x,y wxh  origin x,y  zoom N ---` follows (the window
//! in console cells, the scene pixel at its top-left to a tenth of a pixel,
//! the zoom, or `half` for a [`BackdropScale::Half`] backdrop) and then
//! the scene's own snapshot, in this same format.

use crate::prelude::*;
use alloc::collections::BTreeMap;
use core::fmt::Write as _;

use crate::frame::color::{Palette, Rgb};
use crate::frame::gizmo::{GizmoItem, GizmoShape};
use crate::frame::glyph_buffer::Cell;
use crate::frame::glyph_buffer::{
    Backdrop, BackdropScale, Blend, GlyphBuffer, Item, Masking, Overlay, Paint, PxRect, SortKey,
    Sprite, TextRun,
};
use crate::frame::painted::{PaintedSprite, PaintedTable};
use crate::frame::text::TextAlign;

/// What a see-through cell's background is called in the legend.
const SEE_THROUGH: &str = "see-through";

/// Shown instead of control characters, which would break the row layout.
const CONTROL_GLYPH: char = '\u{fffd}';

impl GlyphBuffer {
    /// Renders the buffer in the snapshot format described in [`crate::frame::snapshot`].
    pub fn to_snapshot(&self, palette: &Palette) -> String {
        self.snapshot_with(palette, self.pictures())
    }

    /// [`to_snapshot`](Self::to_snapshot), its painted items showing
    /// `pictures`, the frame's (also for a backdrop's scene).
    fn snapshot_with(&self, palette: &Palette, pictures: &PaintedTable) -> String {
        let (w, h) = (i32::from(self.width()), i32::from(self.height()));
        let cells = || (0..h).flat_map(move |y| (0..w).filter_map(move |x| self.get(x, y)));
        // A see-through cell's `bg` isn't shown, so it isn't part of its key.
        let pair = |c: &Cell| (c.fg, (!c.see_through).then_some(c.bg));
        let mut keys: BTreeMap<(Rgb, Option<Rgb>), char> = BTreeMap::new();
        let mut legend: Vec<(char, Rgb, Option<Rgb>)> = Vec::new();
        for c in cells() {
            let (fg, bg) = pair(c);
            keys.entry((fg, bg)).or_insert_with(|| {
                let k = key(legend.len());
                legend.push((k, fg, bg));
                k
            });
        }
        let per_row = usize::from(self.width()).max(1);
        let mut out = String::new();
        for (i, c) in cells().enumerate() {
            if c.is_continuation() {
                // Drawn by the wide character before it.
            } else if c.glyph.is_control() {
                out.push(CONTROL_GLYPH);
            } else {
                out.push(c.glyph);
            }
            if (i + 1) % per_row == 0 {
                out.push('\n');
            }
        }
        out.push_str("--- colours ---\n");
        for (i, c) in cells().enumerate() {
            out.push(keys[&pair(c)]);
            if (i + 1) % per_row == 0 {
                out.push('\n');
            }
        }
        out.push_str("--- legend ---\n");
        let name = |rgb: Rgb| {
            palette
                .name_of(rgb)
                .map_or_else(|| rgb.to_hex(), str::to_owned)
        };
        for (k, fg, bg) in legend {
            let bg = bg.map_or_else(|| SEE_THROUGH.to_owned(), name);
            let _ = writeln!(out, "{k} = fg:{} bg:{bg}", name(fg));
        }
        if !self.items().is_empty() {
            out.push_str("--- overlays ---\n");
        }
        // The runs whose line is written: at their first sprite.
        let mut runs_written = vec![false; self.texts().len()];
        for item in self.items() {
            let layer = item.layer().name();
            match item {
                Item::Sprite(Sprite {
                    text: Some(id),
                    brightness,
                    ..
                }) => {
                    let run = self.texts().get(id.index());
                    let first = runs_written
                        .get_mut(id.index())
                        .map(|written| core::mem::replace(written, true));
                    if let (Some(run), Some(false)) = (run, first) {
                        let line = run_line(run, *brightness, &name);
                        let _ = writeln!(out, "{layer:<5} {line}");
                    }
                }
                Item::Rect(o) => {
                    let _ = writeln!(out, "{layer:<5} {}", rect_line(o, &name));
                }
                Item::Sprite(s) => {
                    let _ = writeln!(out, "{layer:<5} {}", sprite_line(s, &name));
                }
                Item::Painted(p) => {
                    let _ = writeln!(out, "{layer:<5} {}", painted_line(p, pictures));
                }
                Item::Gizmo(g) => {
                    let _ = writeln!(out, "{layer:<5} {}", gizmo_line(g));
                }
            }
        }
        let mut styles = self.glyph_styles().peekable();
        if styles.peek().is_some() {
            out.push_str(
                "--- glyph styles ---
",
            );
        }
        for (x, y, style) in styles {
            let bold = if style.bold { " bold" } else { "" };
            let _ = writeln!(out, "{x},{y}  {:+},{:+}{bold}", style.dx, style.dy);
        }
        self.whole_frame_lines(&mut out, &name);
        if let Some(backdrop) = self.backdrop() {
            let _ = writeln!(out, "--- backdrop: {} ---", backdrop_line(backdrop));
            out.push_str(&backdrop.scene().snapshot_with(palette, pictures));
        }
        out
    }
}

impl GlyphBuffer {
    /// The veil's line, the transition note's and the shake's, each if
    /// present.
    fn whole_frame_lines(&self, out: &mut String, name: &dyn Fn(Rgb) -> String) {
        if let Some(veil) = self.veil() {
            let _ = writeln!(out, "--- veil: {} {} ---", name(veil.color), veil.alpha);
        }
        if let Some(note) = self.transition_note() {
            let (look, permille) = (note.look, note.permille);
            let _ = writeln!(out, "--- transition: {look} {permille}/1000 ---");
        }
        let (dx, dy) = self.shake();
        if (dx, dy) != (0, 0) {
            let _ = writeln!(out, "--- shake: {dx},{dy} ---");
        }
    }
}

/// A backdrop's header: its window, origin and zoom (`half` at half size).
fn backdrop_line(backdrop: &Backdrop) -> String {
    let (x, y) = backdrop.origin_px();
    let zoom = match backdrop.scale() {
        BackdropScale::Half => "half".to_string(),
        _ => backdrop.zoom().to_string(),
    };
    format!(
        "clip {}  origin {},{}  zoom {zoom}",
        px(backdrop.clip()),
        tenths(x),
        tenths(y),
    )
}

/// `v` to a tenth, never `-0.0`.
fn tenths(v: f32) -> String {
    let rounded = (v * 10.0).round() / 10.0;
    // Adding zero turns a negative zero into a positive one.
    format!("{:.1}", rounded + 0.0)
}

/// `x,y wxh`.
fn px(r: PxRect) -> String {
    format!("{},{} {}x{}", r.x, r.y, r.w, r.h)
}

/// A gizmo's snapshot line, after the layer.
pub(crate) fn gizmo_line(g: &GizmoItem) -> String {
    let point = |(x, y): (i32, i32)| format!("{x},{y}");
    let shape = match g.shape {
        GizmoShape::Rect { rect } => format!("rect {}", px(rect)),
        GizmoShape::Line { from, to } => format!("line {} {}", point(from), point(to)),
        GizmoShape::Cross { at, size } => format!("cross {} {size}", point(at)),
        GizmoShape::Circle { center, radius } => format!("circle {} {radius}", point(center)),
        GizmoShape::Label { at, text } => format!("label {} {:?}", point(at), text.as_str()),
    };
    let mut line = format!("gizmo {} {} {shape}", g.channel, g.role.name());
    let label = matches!(g.shape, GizmoShape::Label { .. });
    if !label && g.clip != g.shape.bounds() {
        let _ = write!(line, " clip={}", px(g.clip));
    }
    line
}

/// A sprite's snapshot line, after the layer; `name` names a colour.
/// A rectangle's line, after its layer: where, its colour, then its
/// opacity, blend and sort key where they aren't the default.
fn rect_line(o: &Overlay, name: &dyn Fn(Rgb) -> String) -> String {
    let mut line = format!("{}  {}", px(o.rect), name(o.color));
    if o.opacity != u8::MAX {
        let _ = write!(line, " opacity={}", o.opacity);
    }
    if o.blend != Blend::Alpha {
        let _ = write!(line, " blend={}", o.blend.name());
    }
    line.push_str(&sort_part(o.sort));
    line
}

fn sprite_line(s: &Sprite, name: &dyn Fn(Rgb) -> String) -> String {
    let mut line = format!("sprite {}  {} {}", px(s.dest), s.image.path(), px(s.src));
    if s.flip_x {
        line.push_str(" flip");
    }
    if s.opacity != u8::MAX {
        let _ = write!(line, " opacity={}", s.opacity);
    }
    if s.brightness != u8::MAX {
        let _ = write!(line, " bright={}", s.brightness);
    }
    match s.paint {
        Paint::Image => {}
        Paint::Solid(color) => {
            let _ = write!(line, " solid={}", name(color));
        }
        Paint::Dimmed => line.push_str(" dimmed"),
        Paint::Shaded(light) => {
            let [r, g, b] = light.tint;
            let _ = write!(line, " shade={}:{r},{g},{b}", light.grey);
        }
        Paint::Tinted(tint) => {
            let _ = write!(line, " tint={}", name(tint));
        }
    }
    if s.blend != Blend::Alpha {
        let _ = write!(line, " blend={}", s.blend.name());
    }
    match s.masking {
        Masking::Free => {}
        Masking::Marks(mask) => {
            let _ = write!(line, " marks={}", mask.index());
        }
        Masking::Inside(mask) => {
            let _ = write!(line, " inside={}", mask.index());
        }
        Masking::Edge(mask, width) => {
            let _ = write!(line, " edge={}/{width}", mask.index());
        }
    }
    if s.clip != s.dest {
        let _ = write!(line, " clip={}", px(s.clip));
    }
    // A half-step nine-slice's part: which, of the slice at `frame`.
    if let Some(band) = s.band {
        let (column, row) = band.part;
        let _ = write!(line, " band={column},{row}+half of {}", px(band.frame));
    }
    line.push_str(&sort_part(s.sort));
    line
}

/// A text run's snapshot line, after the layer; `name` names a colour.
fn run_line(run: &TextRun, brightness: u8, name: &dyn Fn(Rgb) -> String) -> String {
    let style = &run.style;
    let mut line = format!(
        "text {}  {} {:?}",
        px(run.rect),
        style.font.as_str(),
        run.text.as_str()
    );
    if let Some(color) = style.color {
        let _ = write!(line, " solid={}", name(color));
    }
    if let Some(color) = style.outline {
        let _ = write!(line, " outline={}", name(color));
    }
    if let Some(shadow) = style.shadow {
        let _ = write!(
            line,
            " shadow={}:{},{}",
            name(shadow.color),
            shadow.dx,
            shadow.dy
        );
    }
    match style.align {
        TextAlign::Center => line.push_str(" align=center"),
        TextAlign::Right => line.push_str(" align=right"),
        _ => {}
    }
    if let Some(width) = style.max_width {
        let _ = write!(line, " width={width}");
    }
    if let Some(lines) = style.max_lines {
        let _ = write!(line, " lines={lines}");
    }
    if brightness != u8::MAX {
        let _ = write!(line, " bright={brightness}");
    }
    if !run.missing.is_empty() {
        let missing: String = run.missing.iter().collect();
        let _ = write!(line, " missing={missing:?}");
    }
    if run.cut {
        line.push_str(" cut");
    }
    line
}

/// ` sort=z,y,order` for a key not the default, else nothing: a frame whose
/// items keep the default key reads as it did before keys.
fn sort_part(sort: SortKey) -> String {
    if sort.is_default() {
        String::new()
    } else {
        format!(" sort={},{},{}", sort.z, sort.y, sort.order)
    }
}

/// A painted picture's snapshot line, after the layer, its picture from
/// `pictures`.
fn painted_line(p: &PaintedSprite, pictures: &PaintedTable) -> String {
    let mut line = format!("painted {}  {}", px(p.dest), p.picture);
    let picture = pictures.get(p.picture);
    if let Some(picture) = picture {
        let (w, h) = picture.size();
        let _ = write!(
            line,
            " {w}x{h} {} r{} {:016x}",
            picture.kind().name(),
            picture.revision(),
            picture.fingerprint()
        );
    } else {
        line.push_str(" missing");
    }
    let whole = picture.map(|picture| {
        let (w, h) = picture.size();
        PxRect::new(0, 0, w.into(), h.into())
    });
    if whole != Some(p.src) {
        let _ = write!(line, " src={}", px(p.src));
    }
    if p.brightness != u8::MAX {
        let _ = write!(line, " bright={}", p.brightness);
    }
    if p.clip != p.dest {
        let _ = write!(line, " clip={}", px(p.clip));
    }
    line.push_str(&sort_part(p.sort));
    line
}

/// The `n`th legend key.
fn key(n: usize) -> char {
    const KEYS: &[u8] = b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";
    if let Some(&k) = KEYS.get(n) {
        return char::from(k);
    }
    // Beyond 62 pairs: CJK ideographs, a contiguous run of 20k+ printable
    // chars. Past that (never reached: a buffer holds at most 65535² cells
    // but a real screen far fewer colours) the key repeats as '?'.
    u32::try_from(n - KEYS.len())
        .ok()
        .and_then(|i| i.checked_add(0x4e00))
        .filter(|&c| c <= 0x9fff)
        .and_then(char::from_u32)
        .unwrap_or('?')
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::frame::color::EngineColor;
    use crate::frame::color::tests::engine_palette;
    use crate::frame::glyph_buffer::{Cell, Rect};

    #[test]
    fn keys_sequence() {
        assert_eq!(key(0), 'a');
        assert_eq!(key(25), 'z');
        assert_eq!(key(26), 'A');
        assert_eq!(key(51), 'Z');
        assert_eq!(key(52), '0');
        assert_eq!(key(61), '9');
        assert_eq!(key(62), '\u{4e00}');
        assert_eq!(key(63), '\u{4e01}');
        assert_eq!(key(62 + 0x9fff - 0x4e00), '\u{9fff}');
        assert_eq!(key(62 + 0x9fff - 0x4e00 + 1), '?');
        assert_eq!(key(usize::MAX), '?');
    }

    #[test]
    fn exact_format_small() {
        let p = engine_palette();
        let text = p.get(EngineColor::Text);
        let bg = p.get(EngineColor::Panel);
        let odd = Rgb::new(1, 2, 3);
        let mut b = GlyphBuffer::new(3, 2, Cell::new(' ', text, bg));
        b.print(0, 0, "hi", odd, bg);
        b.set(2, 1, Cell::new('\n', text, odd));
        assert_eq!(
            b.to_snapshot(&p),
            "hi \n  \u{fffd}\n\
             --- colours ---\n\
             aab\nbbc\n\
             --- legend ---\n\
             a = fg:#010203 bg:panel\n\
             b = fg:text bg:panel\n\
             c = fg:text bg:#010203\n"
        );
    }

    #[test]
    fn a_continuation_prints_as_nothing() {
        let p = engine_palette();
        let text = p.get(EngineColor::Text);
        let widths = shuyi_assets::font::CellWidths::wide(['あ']);
        let mut b = GlyphBuffer::new(4, 1, Cell::new(' ', text, text)).with_widths(widths);
        b.print(0, 0, "あA", text, text);
        assert_eq!(
            b.to_snapshot(&p),
            "あA \n--- colours ---\naaaa\n--- legend ---\na = fg:text bg:text\n"
        );
    }

    #[test]
    fn overlays_are_listed_after_the_legend() {
        use crate::frame::glyph_buffer::{Layer, Overlay};
        let p = engine_palette();
        let text = p.get(EngineColor::Text);
        let mut b = GlyphBuffer::new(3, 1, Cell::new(' ', text, text));
        b.add_overlay(Overlay::new(
            Rect::new(18, 14, 5, 2),
            p.get(EngineColor::Warning),
            Layer::Over,
        ));
        b.add_overlay(Overlay::new(
            Rect::new(0, 7, 24, 3),
            Rgb::new(1, 2, 3),
            Layer::Under,
        ));
        assert_eq!(
            b.to_snapshot(&p),
            "   \n\
             --- colours ---\n\
             aaa\n\
             --- legend ---\n\
             a = fg:text bg:text\n\
             --- overlays ---\n\
             over  18,14 5x2  warning\n\
             under 0,7 24x3  #010203\n"
        );
    }

    #[test]
    fn sprites_are_listed_with_the_rectangles_in_drawing_order() {
        use crate::frame::glyph_buffer::{Layer, Overlay};
        let p = engine_palette();
        let text = p.get(EngineColor::Text);
        let images = shuyi_assets::image::ImageTable::new(
            [(
                "images/test_card.png",
                shuyi_assets::image::ImageInfo::new(16, 16),
            )]
            .into(),
        );
        let card = images.id("images/test_card.png").unwrap();
        let src = Rect::new(0, 0, 16, 16);
        let mut b = GlyphBuffer::new(20, 6, Cell::new(' ', text, text));
        let plain = Sprite::new(card, src, Rect::new(8, 8, 80, 80), Layer::Over);
        b.add_sprite(plain);
        b.add_overlay(Overlay::new(Rect::new(0, 7, 24, 3), text, Layer::Under));
        b.add_sprite(Sprite {
            flip_x: true,
            ..Sprite::new(
                card,
                Rect::new(8, 0, 8, 4),
                Rect::new(0, 0, 16, 8),
                Layer::Under,
            )
        });
        b.add_sprite(Sprite {
            opacity: 128,
            ..plain
        });
        b.add_sprite(Sprite {
            clip: Rect::new(8, 8, 40, 80),
            ..plain
        });
        b.add_sprite(Sprite {
            flip_x: true,
            opacity: 0,
            clip: Rect::new(48, 40, 80, 80),
            ..plain
        });
        b.add_sprite(plain.painted(Paint::Solid(p.get(EngineColor::Warning))));
        b.add_sprite(plain.painted(Paint::Solid(Rgb::new(1, 2, 3))));
        b.add_sprite(Sprite {
            opacity: 128,
            clip: Rect::new(8, 8, 40, 80),
            ..plain.painted(Paint::Dimmed)
        });
        let dusk = shuyi_assets::lighting::Light::new(0.35, [0.62, 0.56, 0.46]);
        b.add_sprite(plain.painted(Paint::Shaded(dusk)));
        b.add_sprite(Sprite {
            brightness: 102,
            ..plain
        });
        assert_eq!(
            b.to_snapshot(&p)
                .split_once("--- overlays ---\n")
                .unwrap()
                .1,
            "over  sprite 8,8 80x80  images/test_card.png 0,0 16x16\n\
             under 0,7 24x3  text\n\
             under sprite 0,0 16x8  images/test_card.png 8,0 8x4 flip\n\
             over  sprite 8,8 80x80  images/test_card.png 0,0 16x16 opacity=128\n\
             over  sprite 8,8 80x80  images/test_card.png 0,0 16x16 clip=8,8 40x80\n\
             over  sprite 8,8 80x80  images/test_card.png 0,0 16x16 flip opacity=0 clip=48,40 40x48\n\
             over  sprite 8,8 80x80  images/test_card.png 0,0 16x16 solid=warning\n\
             over  sprite 8,8 80x80  images/test_card.png 0,0 16x16 solid=#010203\n\
             over  sprite 8,8 80x80  images/test_card.png 0,0 16x16 opacity=128 dimmed clip=8,8 40x80\n\
             over  sprite 8,8 80x80  images/test_card.png 0,0 16x16 shade=350:620,560,460\n\
             over  sprite 8,8 80x80  images/test_card.png 0,0 16x16 bright=102\n"
        );
    }

    #[test]
    fn see_through_cells_get_their_own_key() {
        let p = engine_palette();
        let text = p.get(EngineColor::Text);
        let black = p.get(EngineColor::Panel);
        let mut b = GlyphBuffer::new(4, 1, Cell::new(' ', text, black));
        b.set(1, 0, Cell::see_through(' ', text));
        b.set(2, 0, Cell::see_through('x', text));
        // The hidden background isn't part of the key.
        let mut dimmed = Cell::see_through(' ', text);
        dimmed.bg = text;
        b.set(3, 0, dimmed);
        assert_eq!(
            b.to_snapshot(&p),
            "  x \n\
             --- colours ---\n\
             abbb\n\
             --- legend ---\n\
             a = fg:text bg:panel\n\
             b = fg:text bg:see-through\n"
        );
    }

    #[test]
    fn a_veil_and_a_transition_note_are_a_line_each_before_the_backdrop() {
        use crate::frame::{TransitionNote, Veil};
        let p = engine_palette();
        let text = p.get(EngineColor::Text);
        let panel = p.get(EngineColor::Panel);
        let mut b = GlyphBuffer::new(2, 1, Cell::new(' ', text, panel));
        let plain = b.to_snapshot(&p);
        b.set_veil(Some(Veil::new(panel, 128)));
        assert_eq!(
            b.to_snapshot(&p),
            format!("{plain}--- veil: panel 128 ---\n")
        );
        b.set_veil(Some(Veil::new(Rgb::new(1, 2, 3), 0)));
        b.set_transition_note(Some(TransitionNote::new("fade", 375)));
        b.set_shake(2, -1);
        let scene = alloc::rc::Rc::new(GlyphBuffer::new(1, 1, Cell::new('s', text, panel)));
        b.set_backdrop(scene, Rect::new(0, 0, 1, 1), (0.0, 0.0), 1);
        let snapshot = b.to_snapshot(&p);
        let lines = "--- veil: #010203 0 ---\n--- transition: fade 375/1000 ---\n\
                     --- shake: 2,-1 ---\n--- backdrop:";
        assert!(
            snapshot.starts_with(&format!("{plain}{lines}")),
            "{snapshot}"
        );
    }

    #[test]
    fn a_backdrop_is_a_header_line_and_the_scenes_own_snapshot() {
        use alloc::rc::Rc;
        let p = engine_palette();
        let text = p.get(EngineColor::Text);
        let black = p.get(EngineColor::Panel);
        let mut scene = GlyphBuffer::new(2, 1, Cell::new('s', text, black));
        scene.add_overlay(crate::frame::glyph_buffer::Overlay::new(
            Rect::new(0, 0, 3, 2),
            text,
            crate::frame::glyph_buffer::Layer::Over,
        ));
        let scene = Rc::new(scene);
        let mut b = GlyphBuffer::new(3, 2, Cell::new(' ', text, black));
        b.set_backdrop(Rc::clone(&scene), Rect::new(1, 0, 5, 2), (12.34, -0.04), 3);
        let snapshot = b.to_snapshot(&p);
        let plain = GlyphBuffer::new(3, 2, Cell::new(' ', text, black)).to_snapshot(&p);
        assert_eq!(
            snapshot,
            format!(
                "{plain}--- backdrop: clip 1,0 2x2  origin 12.3,0.0  zoom 3 ---\n{}",
                scene.to_snapshot(&p)
            )
        );
        assert!(snapshot.ends_with("--- overlays ---\nover  0,0 3x2  text\n"));
        assert!(!plain.contains("backdrop"));
        // At half size the line says so where it says the zoom.
        let half = crate::frame::BackdropScale::Half;
        b.set_backdrop_scaled(scene, Rect::new(1, 0, 5, 2), (2.0, 0.0), half);
        let snapshot = b.to_snapshot(&p);
        assert!(snapshot.contains("--- backdrop: clip 1,0 2x2  origin 2.0,0.0  zoom half ---\n"));
    }

    #[test]
    fn tenths_round_and_never_print_a_negative_zero() {
        assert_eq!(tenths(0.0), "0.0");
        assert_eq!(tenths(-0.0), "0.0");
        assert_eq!(tenths(-0.04), "0.0");
        assert_eq!(tenths(-0.06), "-0.1");
        assert_eq!(tenths(12.34), "12.3");
        assert_eq!(tenths(12.36), "12.4");
        assert_eq!(tenths(-80.0), "-80.0");
    }

    #[test]
    fn empty_buffers() {
        let p = engine_palette();
        let blank = Cell::new(' ', Rgb::new(0, 0, 0), Rgb::new(0, 0, 0));
        let expected = "--- colours ---\n--- legend ---\n";
        assert_eq!(GlyphBuffer::new(0, 0, blank).to_snapshot(&p), expected);
        assert_eq!(GlyphBuffer::new(0, 3, blank).to_snapshot(&p), expected);
        assert_eq!(GlyphBuffer::new(3, 0, blank).to_snapshot(&p), expected);
    }

    #[test]
    fn many_pairs_get_distinct_keys() {
        let p = engine_palette();
        let mut b = GlyphBuffer::new(70, 1, Cell::new(' ', Rgb::new(0, 0, 0), Rgb::new(0, 0, 0)));
        for x in 0..70u8 {
            b.set(
                i32::from(x),
                0,
                Cell::new('.', Rgb::new(x, 0, 7), Rgb::new(0, 0, 7)),
            );
        }
        let snap = b.to_snapshot(&p);
        let keys_row = snap.lines().nth(2).unwrap();
        let keys: alloc::collections::BTreeSet<char> = keys_row.chars().collect();
        assert_eq!(keys.len(), 70);
        assert!(keys_row.starts_with("abc"));
        assert_eq!(snap.lines().count(), 1 + 1 + 1 + 1 + 70);
    }
}
