//! The text look of a [`Menu`](super::Menu): paints the same
//! [`MenuView`] as [`super::glyph`], off the cell grid, in pixels (ADR-0178
//! §1): a [`Panel`](EngineColor::Panel) rectangle, each item shown a text
//! run in a proportional font of the game's
//! [`FontTable`](shuyi_assets::font::FontTable), the focused one on a
//! [`Focus`](EngineColor::Focus) bar, a two-pixel bar along the top or the
//! bottom edge where items are scrolled out, and the focused item's note
//! under the items; a menu without the focus ([`MenuView::active`]) has
//! neither the bar nor the note. It records the same hit areas as the glyph look, in
//! pixels: the box, then each row shown ([`crate::frame::hit`]).
//!
//! The [`TextStyle`] given says the font, the outline, the shadow and the
//! layer; the look sets each run's colour, width and alignment.

use super::glyph::{look, suffix_color};
use super::view::{MenuItemView, MenuView};
use crate::ctx::{Ctx, GameData};
use crate::frame::color::{EngineColor, Rgb};
use crate::frame::draw::PanelKind;
use crate::frame::glyph_buffer::{GlyphBuffer, Overlay, PxRect, Rect};
use crate::frame::hit::Hit;
use crate::frame::text::{LineBox, TextAlign, TextStyle, line_box, measure_scaled};
use crate::prelude::*;
use shuyi_assets::font::Face;

/// Pixels between the box's edge and its text, on each side, and between
/// a label and its suffix.
const PAD: i32 = 4;

/// The height, in pixels, of the bars that mark items scrolled out.
const MORE: i32 = 2;

/// The style each run is drawn in: `style`'s font, outline, shadow and
/// layer, in `color`, left-aligned, on one line.
fn run_style(style: &TextStyle, color: Option<Rgb>) -> TextStyle {
    let mut run = *style;
    run.color = color;
    run.align = TextAlign::Left;
    run.max_width = None;
    run.max_lines = Some(1);
    run
}

/// Pixels `text` takes in `face`, drawn as `style` says at `scale`.
fn width((face, scale): (&Face, u8), text: &str, style: &TextStyle) -> i32 {
    if text.is_empty() {
        return 0;
    }
    measure_scaled(face, text, &run_style(style, None), scale).w
}

/// Pixels the label `label` of `item` takes with its suffix after it, or
/// its note, whichever is wider.
fn item_width(face: (&Face, u8), item: &MenuItemView, label: &str, style: &TextStyle) -> i32 {
    let suffix = item
        .suffix
        .as_ref()
        .map_or(0, |(text, _)| PAD.saturating_add(width(face, text, style)));
    let note = item.note.as_ref().map_or(0, |n| width(face, n, style));
    width(face, label, style).saturating_add(suffix).max(note)
}

/// Whether the menu has a note line: some item has a note.
fn has_notes(view: &MenuView) -> bool {
    view.items.iter().any(|i| i.note.is_some())
}

/// The line that holds any row of the menu in `face`: as high as its
/// labels, suffixes and notes need, those of every item, so it doesn't
/// change as the menu scrolls.
fn row_box(face: &Face, view: &MenuView, labels: &[String]) -> LineBox {
    let suffixes = view
        .items
        .iter()
        .filter_map(|i| Some(&i.suffix.as_ref()?.0));
    let notes = view.items.iter().filter_map(|i| i.note.as_ref());
    labels
        .iter()
        .chain(suffixes)
        .chain(notes)
        .fold(line_box(face, ""), |row, text| {
            row.join(line_box(face, text))
        })
}

/// The box's size in pixels, its rows `line` pixels high, in `face` drawn at
/// its scale, the labels worded as `labels`.
fn size_in(
    face: (&Face, u8),
    line: i32,
    view: &MenuView,
    labels: &[String],
    style: &TextStyle,
) -> (i32, i32) {
    let widest = view
        .items
        .iter()
        .zip(labels)
        .map(|(item, label)| item_width(face, item, label, style))
        .max()
        .unwrap_or(0);
    let lines = i32::try_from(view.shown_items().len())
        .unwrap_or(i32::MAX)
        .saturating_add(i32::from(has_notes(view)));
    let w = widest.saturating_add(2 * PAD);
    let h = lines.saturating_mul(line).saturating_add(2 * PAD);
    (w, h)
}

/// What each item's label says, in the player's language.
fn labels<G: GameData>(ctx: &Ctx<G>, view: &MenuView) -> Vec<String> {
    view.items.iter().map(|i| ctx.label(&i.label)).collect()
}

/// The box's size in console pixels: the widest label with its suffix, or
/// note, plus 4 pixels on each side, by one line of the font
/// (`line_height`, or what the fallbacks its text is drawn from need, at
/// [`Ctx::glyph_scale`]) per item shown plus 4 pixels above and below, and one
/// line more for the note when any item has one. Labels are in the
/// player's language ([`Ctx::label`]). It doesn't change as the focus
/// moves or the menu scrolls. `(0, 0)` for a font
/// [`GameData::fonts`] lacks.
pub fn size<G: GameData>(ctx: &Ctx<G>, view: &MenuView, style: &TextStyle) -> (i32, i32) {
    ctx.game.fonts().get(style.font).map_or((0, 0), |face| {
        let (scale, labels) = (ctx.glyph_scale(), labels(ctx, view));
        let line = row_box(face, view, &labels).height() * i32::from(scale);
        size_in((face, scale), line, view, &labels, style)
    })
}

/// Paints `view` with its top-left corner at `at`, in console pixels, in
/// `style`'s font, outline, shadow and layer: a
/// [`Panel`](EngineColor::Panel) rectangle of [`size`]; each item shown a
/// run in [`Text`](EngineColor::Text), or [`TextDim`](EngineColor::TextDim)
/// when disabled, its suffix a second run after it in
/// [`suffix_color`]; the focused item's row a [`Focus`](EngineColor::Focus)
/// bar (the [`Border`](EngineColor::Border) colour for a disabled one)
/// with its runs in the panel's colour; a two-pixel
/// [`Text`](EngineColor::Text) bar along the top edge if items are
/// scrolled out above, and along the bottom edge if below; and the focused
/// item's note in a run under the items. When the game frames its menus
/// ([`Ctx::panel_look`] of a [`PanelKind::Menu`] from
/// [`look`], the game's `"panel"` frame by default),
/// the frame's nine slices are laid over the rectangle, its outset past
/// it, in `style`'s layer, before the bars and the runs. Each run is clipped to the box,
/// and drawn after every rectangle, so no bar covers a run's shadow or
/// outline.
/// It records the box as a hit area of the view's widget ([`Hit::AREA`]),
/// then each row shown as its item's index. Draws nothing for a font
/// [`GameData::fonts`] lacks.
pub fn paint<G: GameData>(
    ctx: &Ctx<G>,
    view: &MenuView,
    buf: &mut GlyphBuffer,
    at: (i32, i32),
    style: &TextStyle,
) {
    let Some(face) = ctx.game.fonts().get(style.font) else {
        return;
    };
    let color = |e| ctx.palette.engine(e);
    let labels = labels(ctx, view);
    let scaled = (face, buf.glyph_scale());
    let px = i32::from(scaled.1);
    let row = row_box(face, view, &labels);
    let line = row.height() * px;
    let (w, h) = size_in(scaled, line, view, &labels, style);
    let (x, y) = at;
    let rect = Rect::new(x, y, w, h);
    let overlay = |buf: &mut GlyphBuffer, area: PxRect, fill| {
        buf.add_overlay(Overlay::new(area, color(fill), style.layer));
    };
    let first = view.first_shown.min(view.items.len());
    let shown = || (first..).zip(view.shown_items()).zip(&labels[first..]);
    let top_of = |row: i32| {
        y.saturating_add(PAD)
            .saturating_add(row.saturating_mul(line))
    };
    // Where a run of `text` starts in the row at `top`: every run of the
    // row on one baseline.
    let from = |top: i32, text: &str| {
        let down = row.above - line_box(face, text).above;
        top.saturating_add(down.saturating_mul(px))
    };
    // Every rectangle first, then every run: a later bar never covers an
    // earlier run's shadow or outline.
    overlay(buf, rect, EngineColor::Panel);
    if let Some(frame) = ctx.panel_look(PanelKind::Menu, look(ctx)).frame {
        let out = i32::from(frame.outset);
        let around = Rect::new(
            x.saturating_sub(out),
            y.saturating_sub(out),
            w.saturating_add(out.saturating_mul(2)),
            h.saturating_add(out.saturating_mul(2)),
        );
        buf.nine_slice(&frame.slice, around, style.layer);
    }
    buf.hit(rect, view.widget, Hit::AREA);
    for (row, ((index, item), _)) in (0..).zip(shown()) {
        let bar = Rect::new(x, top_of(row), w, line);
        buf.hit(bar, view.widget, u32::try_from(index).unwrap_or(Hit::AREA));
        if view.marks(item) {
            let shade = if item.enabled {
                EngineColor::Focus
            } else {
                EngineColor::Border
            };
            overlay(buf, bar, shade);
        }
    }
    if view.more_above() {
        overlay(buf, Rect::new(x, y, w, MORE), EngineColor::Text);
    }
    if view.more_below() {
        let bottom = y.saturating_add(h).saturating_sub(MORE);
        overlay(buf, Rect::new(x, bottom, w, MORE), EngineColor::Text);
    }
    let left = x.saturating_add(PAD);
    let mut rows = 0;
    for (row, ((_, item), label)) in (0..).zip(shown()) {
        let top = top_of(row);
        let marked = view.marks(item);
        let fg = match (marked, item.enabled) {
            (true, _) => EngineColor::Panel,
            (false, false) => EngineColor::TextDim,
            (false, true) => EngineColor::Text,
        };
        let run = run_style(style, Some(color(fg)));
        buf.add_text_in(face, label, (left, from(top, label)), &run, rect);
        if let Some((text, kind)) = &item.suffix {
            // On the focus bar the colour would vanish: keep the bar's.
            let fg = if marked { fg } else { suffix_color(*kind) };
            let after = left
                .saturating_add(width(scaled, label, style))
                .saturating_add(PAD);
            let run = run_style(style, Some(color(fg)));
            buf.add_text_in(face, text, (after, from(top, text)), &run, rect);
        }
        rows = row + 1;
    }
    if let Some(note) = view.note() {
        let run = run_style(style, Some(color(EngineColor::Text)));
        let top = from(top_of(rows), note);
        buf.add_text_in(face, note, (left, top), &run, rect);
    }
}

#[cfg(test)]
mod tests;
