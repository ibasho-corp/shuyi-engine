//! The glyph look of the Options screen: paints an [`OptionsView`] as a
//! panel of text rows, in the style of the Key bindings screen. Everything
//! about the look lives here (where things go, the box characters, the
//! slider's blocks, the colours); nothing here decides what the screen
//! shows or does. Another look is another `paint` of the same view.
//!
//! It records the pointer's hit areas under the default widget key: each
//! row shown (the panel's inner width) as [`grid_item`]`(i, 0)`, `i` its
//! place in [`OptionsView::rows`], then the focused value's `◄` and `►`,
//! when they are shown, as `grid_item(i, 1)` and `grid_item(i, 2)`. The
//! open volume box records the whole frame as [`Hit::OUTSIDE`], its cells
//! as [`Hit::AREA`] and its marks as [`BoxMark::item`], under
//! [`BOX_WIDGET`]. The Back mark is on the blank row under the title
//! ([`paint_back_mark`]). The questions record theirs under their own keys ([`ask::glyph::paint`]).
//! A game's own painter
//! ([`OptionsScreen::painted_by`](super::OptionsScreen::painted_by))
//! records the same, so the screen's pointer finds them.

use super::view::{BoxMarksView, OptionsView, RowView, ValueView};
use super::{BOX_WIDGET, BoxMark};
use crate::ctx::{Ctx, GameData};
use crate::frame::color::{EngineColor, Rgb};
use crate::frame::draw::{PanelKind, TitlePlate};
use crate::frame::glyph_buffer::{Cell, GlyphBuffer, Rect};
use crate::frame::hit::{Hit, WidgetKey, grid_item};
use crate::layout::{Align, Edges, Layout, Length, Node, NodeKey, Style, layout};
use crate::prelude::*;
use crate::screens::{line_node, paint_back_mark, paint_scroll_marks, print_in, print_in_styled};
use crate::widgets::list::{Scroll, window_for};
use crate::widgets::look::WidgetLook;
use crate::widgets::{Size, ask};
use core::ops::Range;
use shuyi_assets::lang::text_width;

/// The panel, in cells, at its widest and smallest, on a 100-cell
/// console: on another it is centred on the console's width, and as wide
/// as the console if that is narrower; it grows down to fit its rows
/// ([`places`]).
const PANEL: Rect = Rect::new(20, 3, 60, 20);
/// Column of the row labels, from the panel's left edge.
const LABEL_DX: i32 = 4;
/// Column of the row values, from the panel's left edge, at the least: a
/// longer label moves it right ([`value_dx`]).
const VALUE_DX: i32 = 30;
/// The highest the panel's top border rises when its rows need the room
/// ([`places`]): the screen's top row (a game's rows
/// may fill it to row 1), or lower under a title plate ([`top_min`]).
const TOP_MIN: i32 = 0;
/// Rows under the panel at the least: a blank one, the message's and the
/// help line's.
const BELOW_PANEL: i32 = 3;
/// Panel rows that aren't the screen's rows: the top border, a blank row
/// under it and the bottom border.
const PANEL_FRAME_H: i32 = 3;
/// The panel's box, its border with it.
const BOX: NodeKey = NodeKey(0);
/// The panel's rows, inside its border.
const ROWS: NodeKey = NodeKey(1);
/// The message's line.
const MESSAGE: NodeKey = NodeKey(2);
/// The help line.
const HELP: NodeKey = NodeKey(3);
/// Cells in a volume's bar.
const VOLUME_BAR: u8 = 10;
/// Cells of a volume's number, with the space before it.
const VOLUME_NUMBER_W: i32 = 4;
/// Cells of the number box, inside its highlight.
const BOX_W: usize = 4;
/// Cells of the number box with its highlight's edges.
const DIGITS_W: i32 = 6;

/// A volume as a bar of ten cells (a half-filled cell for half
/// a cell's worth or more) and its number.
pub fn volume_text(level: u8, max: u8) -> String {
    let level = level.min(max);
    let per_cell = (max / VOLUME_BAR).max(1);
    let full = usize::from(level / per_cell).min(usize::from(VOLUME_BAR));
    // (A cell worth 1 has no half: its remainder is always 0.)
    let half = usize::from(level % per_cell >= per_cell.div_ceil(2));
    let empty = usize::from(VOLUME_BAR).saturating_sub(full + half);
    let bar = ["█".repeat(full), "▒".repeat(half), "░".repeat(empty)].concat();
    format!("{bar} {level:>3}")
}

/// Where the parts of `view` go on `buf`. The help line is on the last
/// row, and the message under the panel, a blank row between them.
///
/// The panel is [`PANEL`] centred on the buffer's
/// width and no wider than it; no taller than leaves room for the message
/// under it, unless its rows and the blank rows between their groups need
/// more. A panel taller than that rises into the rows above [`PANEL`]'s
/// top (to [`top_min`] at the highest), so the message still fits; at
/// [`top_min`] it grows no more, and its rows scroll ([`shown`]). A plate
/// that reaches past [`PANEL`]'s top moves the panel down to [`top_min`].
fn places(view: &OptionsView, buf: &GlyphBuffer, plate: Option<&TitlePlate>) -> Layout {
    let top = top_min(plate, buf);
    let Rect { w, h, .. } = buf.bounds();
    // Where the panel rests: PANEL's top, or lower for a plate that
    // reaches above it.
    let rest = PANEL.y.max(top);
    // The rows above it, which it rises into when it needs them.
    let above = Node::default().styled(Style::column().with_height(Length::Fill).with_max(Size {
        w: 0,
        h: rest - top,
    }));
    let lines = i32::try_from(lines(view).len()).unwrap_or(i32::MAX);
    let rows = Node::leaf(Size { w: 0, h: lines }).styled(Style::row().with_height(Length::Fill));
    let panel = Style::column()
        .with_width(Length::Fixed(PANEL.w))
        // A row more than its message needs stays free under it.
        .with_min(Size {
            w: 0,
            h: PANEL.h.min(h - rest - BELOW_PANEL - 1),
        })
        // From its highest row to the message's blank row, with a row for
        // a line at the least.
        .with_max(Size {
            w: PANEL.w,
            h: (h - top - BELOW_PANEL).max(PANEL_FRAME_H + 1),
        })
        .with_padding(Edges {
            top: 2,
            ..Edges::all(1)
        });
    let message = view.message.as_deref().unwrap_or_default();
    let message =
        line_node(text_width(message, buf.widths())).styled(Style::row().with_margin(Edges {
            top: 1,
            ..Edges::ZERO
        }));
    let centered = Style::column().with_align(Align::Center);
    let screen = Node::new(
        centered,
        vec![
            Node::new(
                centered
                    .with_width(Length::Fill)
                    .with_height(Length::Fill)
                    .with_padding(Edges { top, ..Edges::ZERO }),
                vec![
                    above,
                    Node::new(panel, vec![rows.keyed(ROWS)]).keyed(BOX),
                    message.keyed(MESSAGE),
                ],
            ),
            line_node(view.help.width(buf.widths())).keyed(HELP),
        ],
    );
    layout(&screen, Size { w, h })
}

/// The highest row the panel's top border, where its title sits, rises
/// to on `buf`: [`TOP_MIN`], or with a `plate` behind the title the first
/// row whose plate lies whole on the screen. The plate's top is its
/// `text_top` picture pixels, at its zoom, above the title's row
/// ([`GlyphBuffer::title_plate`]); a plate at the screen's edge isn't
/// pulled in, as its rim would cross the title. Never so low that the
/// smallest panel (a line) and the rows under it leave the screen: on a
/// console too short for both, the plate is cut instead.
fn top_min(plate: Option<&TitlePlate>, buf: &GlyphBuffer) -> i32 {
    let Some(plate) = plate else {
        return TOP_MIN;
    };
    let reach = u64::from(plate.text_top) * u64::from(plate.slice.scale());
    let cell = u64::from(buf.spec().cell_h).max(1);
    let rows = i32::try_from(reach.div_ceil(cell)).unwrap_or(i32::MAX);
    let lowest = i32::from(buf.height()) - BELOW_PANEL - (PANEL_FRAME_H + 1);
    TOP_MIN.max(rows.min(lowest))
}

/// The panel's lines, top to bottom: a row and its place in
/// [`OptionsView::rows`], or `None` for the blank line before a group.
fn lines(view: &OptionsView) -> Vec<Option<(usize, &RowView)>> {
    let mut lines = Vec::with_capacity(view.rows.len() * 2);
    for (i, row) in view.rows.iter().enumerate() {
        if row.starts_group {
            lines.push(None);
        }
        lines.push(Some((i, row)));
    }
    lines
}

/// The `lines` the panel shows, with `room` lines for them: from the
/// first line while the focused row fits under it, else as `scroll` says:
/// from the line that puts the focused row on the panel's last line (as
/// the Key bindings screen scrolls), or with it in the middle.
/// [`window_for`], keeping no window.
fn shown(lines: &[Option<(usize, &RowView)>], room: usize, scroll: Scroll) -> Range<usize> {
    let focus = lines.iter().position(|l| l.is_some_and(|(_, r)| r.focused));
    let heights = vec![1; lines.len()];
    window_for(&heights, focus.unwrap_or(0), room, scroll, 0)
}

/// The values' column, from the panel's left edge: [`VALUE_DX`], or
/// further right when the longest of `view`'s labels needs it, so a
/// focused value's `◄` (two cells left of it) comes after the label and
/// never covers it. On a panel `panel_w` cells wide where a value would not
/// fit from there to the border, it is as far left as the labels allow.
/// All rows, not only those shown, so
/// the column doesn't move as the list scrolls.
fn value_dx(view: &OptionsView, buf: &GlyphBuffer, panel_w: i32) -> i32 {
    let longest = view
        .rows
        .iter()
        .map(|row| buf.text_cells(&row.label))
        .max()
        .unwrap_or(0);
    let least = LABEL_DX.saturating_add(longest).saturating_add(2);
    let widest = view.rows.iter().map(|row| value_cells(&row.value, buf));
    let widest = widest.max().unwrap_or(0);
    if VALUE_DX.saturating_add(widest) < panel_w {
        VALUE_DX.max(least)
    } else {
        least
    }
}

/// The cells `value` takes from the values' column: its text, and two for
/// the `►` of one the cursor changes. The number box counts as the volume
/// it is open over, so opening it doesn't move the column.
fn value_cells(value: &ValueView, buf: &GlyphBuffer) -> i32 {
    match value {
        ValueView::None => 0,
        ValueView::Text { text, adjustable } => {
            let arrow = if *adjustable { 2 } else { 0 };
            buf.text_cells(text).saturating_add(arrow)
        }
        ValueView::Volume { .. } | ValueView::NumberBox { .. } => {
            i32::from(VOLUME_BAR) + VOLUME_NUMBER_W + 2
        }
    }
}

/// Paints `view` over the whole of `buf`, in the look of the screen the
/// game runs on ([`Ctx::widget_look`]).
pub fn paint<G: GameData>(ctx: &Ctx<G>, view: &OptionsView, buf: &mut GlyphBuffer) {
    paint_in_look(ctx, view, buf, &ctx.widget_look());
}

/// [`paint`] in `look`, the questions over the screen too.
pub fn paint_in_look<G: GameData>(
    ctx: &Ctx<G>,
    view: &OptionsView,
    buf: &mut GlyphBuffer,
    look: &WidgetLook,
) {
    let c = |e| ctx.palette.engine(e);
    let (text, black) = (c(EngineColor::Text), c(EngineColor::Background));
    buf.fill_rect(buf.bounds(), Cell::new(' ', text, black));
    let boxed = look.asked(ctx, PanelKind::Options, look.panel(&ctx.palette));
    let places = places(view, buf, boxed.plate.as_ref());
    let (panel, inner) = (places.rect(BOX), places.rect(ROWS));
    buf.panel(panel, &boxed, Some(&view.title));
    // What the box shows prints on the background the game gave it.
    let bg = boxed.bg;

    let lines = lines(view);
    let room = usize::try_from(inner.h).unwrap_or(0).max(1);
    let shown = shown(&lines, room, look.scroll);
    let top = inner.y;
    let value_x = panel.x + value_dx(view, buf, panel.w);
    let mut open_box = None;
    for (y, line) in (top..).zip(&lines[shown.clone()]) {
        if let Some((i, row)) = line {
            let width = Rect::new(inner.x, y, inner.w, 1);
            let mut value_x = value_x;
            if matches!(row.value, ValueView::NumberBox { .. }) {
                let place = BoxPlace::new(view.box_marks.as_ref(), buf, width, value_x);
                value_x = place.x;
                open_box = Some(place);
            }
            buf.hit_cells(width, WidgetKey::default(), grid_item(*i, 0));
            let at = (panel.x + LABEL_DX, value_x, width.x + width.w);
            let arrows = paint_row(ctx, buf, (row, bg, look), at, y);
            if let Some((left, right)) = arrows {
                buf.hit_cells(
                    Rect::new(left, y, 1, 1),
                    WidgetKey::default(),
                    grid_item(*i, 1),
                );
                buf.hit_cells(
                    Rect::new(right, y, 1, 1),
                    WidgetKey::default(),
                    grid_item(*i, 2),
                );
            }
        }
    }
    // A mark on the right border where rows are hidden above or below.
    let (right, rows) = (panel.x + panel.w - 1, (top, top + inner.h - 1));
    let colors = (c(look.border), bg);
    paint_scroll_marks(buf, right, rows, &shown, lines.len(), colors);

    if let Some(back) = &view.back {
        let on = (PanelKind::Options, bg);
        paint_back_mark(ctx, back, buf, (panel.x + 1, panel.y + 1), on, look);
    }
    if let Some(place) = open_box {
        place.paint(buf, (c(look.highlight), bg));
    }

    if let Some(message) = &view.message {
        print_in(buf, places.rect(MESSAGE), message, c(look.highlight), black);
    }
    if let Some(question) = &view.question {
        let rect = ask::glyph::rect(question, buf);
        ask::glyph::paint_in_look(ctx, question, buf, rect, look);
    }
    if let Some(leaving) = &view.leaving {
        let rect = ask::glyph::rect(leaving, buf);
        ask::glyph::paint_in_look(ctx, leaving, buf, rect, look);
    }
    let colors = ctx.palette.text_colors_on(c(look.hint), black);
    print_in_styled(buf, places.rect(HELP), &view.help, colors);
}

/// The open volume box and its marks ([`BoxMarksView`]) on a row of the
/// panel.
struct BoxPlace {
    /// Column of its digits, as a value's.
    x: i32,
    /// Its row.
    y: i32,
    /// Its marks, left to right: where each starts, what it shows, and what
    /// it is.
    marks: Vec<(i32, String, BoxMark)>,
}

impl BoxPlace {
    /// The box on the panel's `row`, its digits at `value_x`, or left of it,
    /// over the row's label, where the marks need the room. Each arrow has
    /// a space either side, so three cells to click.
    fn new(marks: Option<&BoxMarksView>, buf: &GlyphBuffer, row: Rect, value_x: i32) -> Self {
        let y = row.y;
        let Some(marks) = marks else {
            let marks = Vec::new();
            return Self {
                x: value_x,
                y,
                marks,
            };
        };
        let after = [
            (" ► ".to_owned(), BoxMark::Up),
            (format!(" {} ", marks.done), BoxMark::Done),
            (format!(" {} ", marks.cancel), BoxMark::Cancel),
        ];
        let after_w: i32 = after.iter().map(|(text, _)| buf.text_cells(text)).sum();
        let x = value_x
            .min(row.x + row.w - after_w - DIGITS_W + 1)
            .max(row.x + 4);
        let mut marks = vec![(x - 4, " ◄ ".to_owned(), BoxMark::Down)];
        let mut at = x - 1 + DIGITS_W;
        for (text, mark) in after {
            let w = buf.text_cells(&text);
            marks.push((at, text, mark));
            at += w;
        }
        Self { x, y, marks }
    }

    /// Paints the marks in `fg` on `bg`, and records the box's hit areas:
    /// the whole frame, its cells, and each mark.
    fn paint(&self, buf: &mut GlyphBuffer, (fg, bg): (Rgb, Rgb)) {
        buf.hit(buf.pixel_bounds(), BOX_WIDGET, Hit::OUTSIDE);
        let digits = Rect::new(self.x - 1, self.y, DIGITS_W, 1);
        buf.hit_cells(digits, BOX_WIDGET, Hit::AREA);
        for (x, text, mark) in &self.marks {
            buf.print(*x, self.y, text, fg, bg);
            let cells = Rect::new(*x, self.y, buf.text_cells(text), 1);
            buf.hit_cells(cells, BOX_WIDGET, mark.item());
        }
    }
}

/// Paints `row` on console row `y`, its label and value at the columns
/// `(label_x, value_x)`: the focused row's label is a highlight bar; a
/// value the cursor changes sits between two arrows; the number box is a
/// highlight bar where the value was. A value and its `►` stay left of
/// column `end`, the panel's right border: a longer text is cut with `…`, and
/// a volume shows its number alone. Returns the columns of the arrows,
/// when they are shown. It prints on `bg`, the panel's, in `look`.
fn paint_row<G: GameData>(
    ctx: &Ctx<G>,
    buf: &mut GlyphBuffer,
    (row, bg, look): (&RowView, Rgb, &WidgetLook),
    (label_x, value_x, end): (i32, i32, i32),
    y: i32,
) -> Option<(i32, i32)> {
    let c = |e| ctx.palette.engine(e);
    let (text, dim) = (c(EngineColor::Text), c(look.hint));
    let bar = c(look.bar);
    if row.focused {
        let at = (PanelKind::Options, bg);
        ctx.focus_bar(buf, at, (label_x - 1, y), &row.label, (bg, bar));
    } else {
        buf.print(label_x, y, &row.label, text, bg);
    }
    let (value, adjustable) = match &row.value {
        ValueView::None => return None,
        ValueView::NumberBox { digits, typing } => {
            let caret = if *typing { "_" } else { "" };
            let shown = format!(" {:<BOX_W$} ", format!("{digits}{caret}"));
            buf.print(value_x - 1, y, &shown, bg, bar);
            return None;
        }
        ValueView::Text { text, adjustable } => (text.clone(), *adjustable),
        ValueView::Volume { level, max } => (volume_text(*level, *max), true),
    };
    // A value the cursor changes keeps two cells for its `►` whether or
    // not it is focused, so it reads the same either way.
    let arrow = if adjustable { 2 } else { 0 };
    let room = (end - value_x - arrow).max(0);
    let value = match row.value {
        ValueView::Volume { level, max } if buf.text_cells(&value) > room => {
            level.min(max).to_string()
        }
        _ => value,
    };
    let room = usize::try_from(room).unwrap_or(0);
    let value = buf.cut_text((value_x, y), &value, room);
    let value_fg = if row.focused { c(look.highlight) } else { text };
    buf.print(value_x, y, &value, value_fg, bg);
    if !(row.focused && adjustable) {
        return None;
    }
    let (left, right) = (value_x - 2, value_x + buf.text_cells(&value) + 1);
    buf.print(left, y, "◄", dim, bg);
    buf.print(right, y, "►", dim, bg);
    Some((left, right))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::frame::console::ConsoleSpec;
    use crate::frame::draw::PanelLook;
    use crate::toy::{ToyCtx, ctx};
    use crate::widgets::AskView;
    use alloc::collections::BTreeSet;
    use shuyi_assets::font::CellWidths;

    /// The panel's box.
    fn panel(view: &OptionsView, buf: &GlyphBuffer, plate: Option<&TitlePlate>) -> Rect {
        places(view, buf, plate).rect(BOX)
    }

    /// The console the skin is laid out for.
    const PC: ConsoleSpec = ConsoleSpec::text(100, 32);
    /// A small console, which the skin fits.
    const SMALL: ConsoleSpec = ConsoleSpec::text(48, 24);

    /// Row `y` of `view` as painted, trimmed.
    fn painted_row(c: &ToyCtx, view: &OptionsView, y: i32) -> String {
        let black = c.palette.engine(EngineColor::Background);
        let mut buf = GlyphBuffer::with_spec(PC, Cell::new(' ', black, black));
        paint(c, view, &mut buf);
        let glyphs = (0..i32::from(PC.cols)).map(|x| buf.get(x, y).map_or(' ', |c| c.glyph));
        glyphs.collect::<String>().trim().to_owned()
    }

    fn row(label: &str, value: ValueView, focused: bool) -> RowView {
        RowView {
            key: "options.row.text_speed",
            label: label.to_owned(),
            value,
            focused,
            starts_group: false,
        }
    }

    fn view(rows: Vec<RowView>) -> OptionsView {
        OptionsView {
            back: None,
            box_marks: None,
            title: "Options".to_owned(),
            rows,
            message: None,
            question: None,
            leaving: None,
            help: "help".into(),
        }
    }

    fn words(text: &str, adjustable: bool) -> ValueView {
        ValueView::Text {
            text: text.to_owned(),
            adjustable,
        }
    }

    #[test]
    fn a_volume_is_a_bar_of_ten_cells_and_its_number() {
        assert_eq!(volume_text(80, 100), "████████░░  80");
        assert_eq!(volume_text(0, 100), "░░░░░░░░░░   0");
        assert_eq!(volume_text(100, 100), "██████████ 100");
        // A half cell for the odd five; under it rounds down.
        assert_eq!(volume_text(85, 100), "████████▒░  85");
        assert_eq!(volume_text(84, 100), "████████░░  84");
        assert_eq!(volume_text(5, 100), "▒░░░░░░░░░   5");
        assert_eq!(volume_text(99, 100), "█████████▒  99");
        // Past the loudest is the loudest; a small scale has no halves.
        assert_eq!(volume_text(200, 100), "██████████ 100");
        assert_eq!(volume_text(7, 10), "███████░░░   7");
        assert_eq!(volume_text(3, 5), "███░░░░░░░   3");
    }

    #[test]
    fn rows_are_painted_from_the_second_row_of_the_panel_with_gaps_before_groups() {
        let c = ctx();
        let mut grouped = row("Layout", words("Right-handed", false), false);
        grouped.starts_group = true;
        let rows = vec![
            row("Text speed", words("Normal", true), true),
            row(
                "Music volume",
                ValueView::Volume {
                    level: 65,
                    max: 100,
                },
                false,
            ),
            grouped,
            row("Key bindings", ValueView::None, false),
        ];
        let v = view(rows);
        assert!(painted_row(&c, &v, PANEL.y).starts_with("┌─ Options ─"));
        assert_eq!(
            painted_row(&c, &v, PANEL.y + 1),
            "│                                                          │"
        );
        // The focused row: arrows round a value the cursor changes.
        let first = painted_row(&c, &v, PANEL.y + 2);
        assert_eq!(
            first,
            format!("│   {:<24}◄ Normal ►{:>22}", "Text speed", "│")
        );
        let second = painted_row(&c, &v, PANEL.y + 3);
        assert!(
            second.contains("Music volume              ██████▒░░░  65"),
            "{second}"
        );
        assert!(!second.contains('◄'));
        // A blank row before the group.
        assert_eq!(
            painted_row(&c, &v, PANEL.y + 4),
            painted_row(&c, &v, PANEL.y + 1)
        );
        assert!(
            painted_row(&c, &v, PANEL.y + 5).contains("Layout                    Right-handed")
        );
        assert!(painted_row(&c, &v, PANEL.y + 6).contains("Key bindings   "));
        assert_eq!(painted_row(&c, &v, 31), "help");
    }

    /// A label longer than the values' usual column moves every value
    /// right, so the focused one's `◄` comes after the label, which shows
    /// whole.
    #[test]
    fn the_longest_label_focused_is_painted_whole() {
        let c = ctx();
        let long = "Voice on hover in the log";
        for len in [24, 25, 32] {
            let label = &long.repeat(2)[..len];
            let v = view(vec![
                row("Text speed", words("Normal", false), false),
                row(label, words("On", true), true),
            ]);
            assert_eq!(
                painted_row(&c, &v, PANEL.y + 3),
                format!("│   {label}◄ On ►{:>w$}", "│", w = 50 - len),
                "a label of {len} cells"
            );
            // The other rows' values line up with it.
            assert!(
                painted_row(&c, &v, PANEL.y + 2).starts_with(&format!(
                    "│   {:<w$}Normal ",
                    "Text speed",
                    w = len + 2
                )),
                "a label of {len} cells"
            );
        }
        // Shorter labels keep the usual column.
        let v = view(vec![row("Text speed", words("Normal", true), true)]);
        let black = c.palette.engine(EngineColor::Background);
        let buf = GlyphBuffer::with_spec(PC, Cell::new(' ', black, black));
        assert_eq!(value_dx(&v, &buf, PANEL.w), VALUE_DX);
    }

    #[test]
    fn a_focused_value_the_cursor_cant_change_has_no_arrows() {
        let c = ctx();
        let v = view(vec![row("Layout", words("Right-handed", false), true)]);
        let painted = painted_row(&c, &v, PANEL.y + 2);
        assert!(
            painted.contains("Right-handed") && !painted.contains('◄') && !painted.contains('►')
        );
        let v = view(vec![row(
            "Music volume",
            ValueView::Volume {
                level: 80,
                max: 100,
            },
            true,
        )]);
        assert!(painted_row(&c, &v, PANEL.y + 2).contains("◄ ████████░░  80 ►"));
    }

    /// Values of 1 to 60 cells, narrow and wide: whatever the width, the
    /// value and its `►` stop before the panel's right border, and only a
    /// value too wide for its column is cut.
    #[test]
    fn a_value_of_any_width_stays_inside_the_panel() {
        let c = ctx();
        let black = c.palette.engine(EngineColor::Background);
        for spec in [PC, ConsoleSpec::text(40, 24)] {
            for (glyph, wide) in [('x', 1), ('あ', 2)] {
                for (count, focused, adjustable) in
                    (1..=60).flat_map(|n| [(n, true, true), (n, false, true), (n, true, false)])
                {
                    let text = glyph.to_string().repeat(count);
                    let v = view(vec![row("Language", words(&text, adjustable), focused)]);
                    let mut buf = GlyphBuffer::with_spec(spec, Cell::new(' ', black, black))
                        .with_widths(CellWidths::wide(['あ']));
                    paint(&c, &v, &mut buf);
                    let at = panel(&v, &buf, None);
                    let (border, y) = (at.x + at.w - 1, at.y + 2);
                    let of = format!("{count} x {glyph}, {focused} {adjustable}, {border}");
                    let glyph_at = |x| buf.get(x, y).map_or(' ', |cell| cell.glyph);
                    assert_eq!(glyph_at(border), '│', "{of}");
                    assert!((border + 1..i32::from(spec.cols)).all(|x| glyph_at(x) == ' '));
                    let value_x = at.x + value_dx(&v, &buf, at.w);
                    let room = border - value_x - if adjustable { 2 } else { 0 };
                    let width = i32::try_from(count).unwrap() * wide;
                    let cut = (value_x..border).any(|x| glyph_at(x) == '…');
                    assert_eq!(cut, width > room, "{of}");
                    let arrow = (value_x..border).find(|&x| glyph_at(x) == '►');
                    assert_eq!(arrow.is_some(), focused && adjustable, "{of}");
                    if width <= room && arrow.is_some() {
                        assert_eq!(arrow, Some(value_x + width + 1), "{of}");
                    }
                }
            }
        }
    }

    /// A volume with no room for its bar shows its number; on a narrow
    /// panel the values start as near the labels as they can first.
    #[test]
    fn a_volume_too_wide_for_its_column_is_its_number_alone() {
        let c = ctx();
        let black = c.palette.engine(EngineColor::Background);
        let volume = ValueView::Volume {
            level: 100,
            max: 100,
        };
        let line = |label: &str, cols| -> String {
            let v = view(vec![row(label, volume.clone(), true)]);
            let spec = ConsoleSpec::text(cols, 24);
            let mut buf = GlyphBuffer::with_spec(spec, Cell::new(' ', black, black));
            paint(&c, &v, &mut buf);
            (0..i32::from(cols))
                .map(|x| buf.get(x, PANEL.y + 2).map_or(' ', |cell| cell.glyph))
                .collect()
        };
        let bar = "◄ ██████████ 100 ►";
        for cols in [40, 46, 47] {
            let line = line("Music", cols);
            assert!(line.contains(bar), "{line}");
        }
        assert!(line("Music", 47).ends_with("►│"), "{}", line("Music", 47));
        // The longest label that leaves the bar its room at 40 columns,
        // and one a letter longer.
        let (fits, longer) = ("Music in each one", "Music in each hall");
        assert!(
            line(fits, 40).ends_with(&format!("{fits}{bar}│")),
            "{}",
            line(fits, 40)
        );
        let cut = line(longer, 40);
        assert!(cut.contains(&format!("{longer}◄ 100 ►")), "{cut}");
    }

    #[test]
    fn the_number_box_shows_a_caret_only_while_typing() {
        let c = ctx();
        let boxed = |digits: &str, typing| {
            let value = ValueView::NumberBox {
                digits: digits.to_owned(),
                typing,
            };
            painted_row(
                &c,
                &view(vec![row("Sound volume", value, true)]),
                PANEL.y + 2,
            )
        };
        assert!(boxed("37", true).contains(" 37_ "), "{}", boxed("37", true));
        assert!(boxed("", true).contains("  _ "));
        assert!(boxed("80", false).contains(" 80 ") && !boxed("80", false).contains('_'));
        // The box's highlight is as wide whatever is in it.
        let bar = c.palette.engine(EngineColor::Focus);
        let width = |digits: &str| {
            let value = ValueView::NumberBox {
                digits: digits.to_owned(),
                typing: true,
            };
            let black = c.palette.engine(EngineColor::Background);
            let mut buf = GlyphBuffer::with_spec(PC, Cell::new(' ', black, black));
            paint(&c, &view(vec![row("Sound volume", value, true)]), &mut buf);
            (PANEL.x + VALUE_DX - 1..i32::from(PC.cols))
                .take_while(|&x| buf.get(x, PANEL.y + 2).is_some_and(|cell| cell.bg == bar))
                .count()
        };
        assert_eq!((width(""), width("100")), (BOX_W + 2, BOX_W + 2));
    }

    /// The message sits one blank row under the panel's bottom border.
    #[test]
    fn the_message_is_painted_under_the_panel() {
        let c = ctx();
        let mut v = view(vec![]);
        v.message = Some("Tips will show again".to_owned());
        let bottom = PANEL.y + PANEL.h - 1;
        assert!(painted_row(&c, &v, bottom).starts_with('└'));
        assert_eq!(painted_row(&c, &v, bottom + 1), "");
        assert_eq!(painted_row(&c, &v, bottom + 2), "Tips will show again");
        assert_eq!(painted_row(&c, &v, bottom + 3), "");
    }

    /// Every row a campaign with pictures shows (20 lines with the two
    /// group gaps) fits inside the panel: it grows, and the message
    /// moves down with it.
    #[test]
    fn the_panel_grows_to_fit_its_rows() {
        let c = ctx();
        let mut rows: Vec<RowView> = (0..18)
            .map(|i| row(&format!("Row {i}"), ValueView::None, false))
            .collect();
        rows[12].starts_group = true;
        rows[16].starts_group = true;
        let mut v = view(rows);
        v.message = Some("Defaults restored".to_owned());
        let last = PANEL.y + 2 + 20 - 1;
        assert!(painted_row(&c, &v, last).starts_with("│   Row 17"));
        assert!(painted_row(&c, &v, last + 1).starts_with('└'));
        assert_eq!(painted_row(&c, &v, last + 3), "Defaults restored");
        assert_eq!(painted_row(&c, &v, 31), "help");
    }

    /// A panel whose message fits under it stays at its row; rows that
    /// would push the message onto the help line raise the panel instead,
    /// a row at a time, up to the top row.
    #[test]
    fn a_taller_panel_rises_so_the_message_fits() {
        let c = ctx();
        for (count, top) in [(22, PANEL.y), (23, PANEL.y), (24, 2), (25, 1), (26, 0)] {
            let rows: Vec<RowView> = (0..count)
                .map(|i| row(&format!("Row {i}"), ValueView::None, false))
                .collect();
            let mut v = view(rows);
            v.message = Some("Defaults restored".to_owned());
            assert!(painted_row(&c, &v, top).starts_with('┌'), "{count}");
            let bottom = top + 2 + count + 1;
            assert!(painted_row(&c, &v, bottom - 1).starts_with('└'), "{count}");
            assert_eq!(painted_row(&c, &v, bottom + 1), "Defaults restored");
            assert_eq!(painted_row(&c, &v, 31), "help", "{count}");
        }
        // Taller still, the panel rises no higher than the top row.
        let rows: Vec<RowView> = (0..27)
            .map(|i| row(&format!("Row {i}"), ValueView::None, false))
            .collect();
        let v = view(rows);
        assert!(painted_row(&c, &v, 0).starts_with('┌'));
    }

    /// `count` rows, the one at `focus` focused, two group gaps, and a
    /// message.
    fn long_view(count: usize, focus: usize) -> OptionsView {
        let mut rows: Vec<RowView> = (0..count)
            .map(|i| row(&format!("Row {i}"), ValueView::None, i == focus))
            .collect();
        rows[12].starts_group = true;
        rows[16].starts_group = true;
        let mut v = view(rows);
        v.message = Some("Defaults restored".to_owned());
        v
    }

    /// Rows that don't fit between the top row and the message scroll:
    /// the panel stays at the top, the message and the help line under it,
    /// and a mark on the right border says rows are hidden.
    #[test]
    fn rows_that_dont_fit_scroll_and_leave_the_message_its_row() {
        let c = ctx();
        // 28 rows and two gaps: 30 lines for the 26 the tallest panel holds.
        let v = long_view(28, 0);
        assert!(painted_row(&c, &v, 0).starts_with('┌'));
        assert!(painted_row(&c, &v, 2).starts_with("│   Row 0"));
        assert!(!painted_row(&c, &v, 2).ends_with('▲'));
        assert!(
            painted_row(&c, &v, 27).ends_with('▼'),
            "{}",
            painted_row(&c, &v, 27)
        );
        assert!(painted_row(&c, &v, 28).starts_with('└'));
        assert_eq!(painted_row(&c, &v, 29), "");
        assert_eq!(painted_row(&c, &v, 30), "Defaults restored");
        assert_eq!(painted_row(&c, &v, 31), "help");
        // The last row focused: the list ends on the panel's last line.
        let v = long_view(28, 27);
        assert!(painted_row(&c, &v, 2).ends_with('▲'));
        // On the border's own cell.
        let black = c.palette.engine(EngineColor::Background);
        let mut buf = GlyphBuffer::with_spec(PC, Cell::new(' ', black, black));
        paint(&c, &v, &mut buf);
        let right = PANEL.x + PANEL.w - 1;
        assert_eq!(buf.get(right, 2).map(|cell| cell.glyph), Some('▲'));
        assert_eq!(buf.get(right, 3).map(|cell| cell.glyph), Some('│'));
        let mut buf = GlyphBuffer::with_spec(PC, Cell::new(' ', black, black));
        paint(&c, &long_view(28, 0), &mut buf);
        assert_eq!(buf.get(right, 27).map(|cell| cell.glyph), Some('▼'));
        assert!(
            painted_row(&c, &v, 27).starts_with("│  ")
                && painted_row(&c, &v, 27).contains(" Row 27 ")
        );
        assert!(!painted_row(&c, &v, 27).ends_with('▼'));
        assert!(painted_row(&c, &v, 28).starts_with('└'));
        assert_eq!(painted_row(&c, &v, 30), "Defaults restored");
    }

    /// Wherever the focus is, its row is on the panel, between the top
    /// border's blank row and the bottom border, and the message shows.
    #[test]
    fn the_focused_row_is_always_on_the_panel() {
        let c = ctx();
        let black = c.palette.engine(EngineColor::Background);
        let bar = c.palette.engine(EngineColor::Focus);
        for focus in 0..28 {
            let v = long_view(28, focus);
            let mut buf = GlyphBuffer::with_spec(PC, Cell::new(' ', black, black));
            paint(&c, &v, &mut buf);
            // The rows whose label is the focus bar.
            let x = PANEL.x + LABEL_DX;
            let lit: Vec<i32> = (0..i32::from(PC.rows))
                .filter(|&y| buf.get(x, y).is_some_and(|cell| cell.bg == bar))
                .collect();
            assert_eq!(lit.len(), 1, "{focus}");
            let y = lit[0];
            assert!((2..28).contains(&y), "{focus} at {y}");
            assert!(painted_row(&c, &v, y).contains(&format!(" Row {focus} ")));
            assert_eq!(painted_row(&c, &v, 30), "Defaults restored", "{focus}");
        }
        // Down to a row that fits doesn't scroll: Row 0 still on top.
        let v = long_view(28, 20);
        assert!(painted_row(&c, &v, 2).starts_with("│   Row 0"));
    }

    /// On a console too short for any row under the message, the panel
    /// still has a line for one.
    #[test]
    fn on_a_tiny_console_the_panel_keeps_a_line() {
        let c = ctx();
        let black = c.palette.engine(EngineColor::Background);
        let buf = GlyphBuffer::with_spec(ConsoleSpec::text(48, 6), Cell::new(' ', black, black));
        let at = panel(&long_view(28, 0), &buf, None);
        assert_eq!((at.y, at.h), (TOP_MIN, PANEL_FRAME_H + 1));
        // A plate reaching four rows above its title: the line comes
        // first, and the panel is where it is without one.
        let seven = plate(&c.game, 7);
        let v = long_view(28, 0);
        assert_eq!(panel(&v, &buf, Some(&seven)), panel(&v, &buf, None));
        // Where both fit, the plate keeps its rows, and the line is on
        // the screen.
        let buf = GlyphBuffer::with_spec(ConsoleSpec::text(48, 12), Cell::new(' ', black, black));
        let at = panel(&v, &buf, Some(&seven));
        assert_eq!(at.y, 4);
        assert!(at.y + 2 < at.y + at.h - 1 && at.y + at.h <= 12 - BELOW_PANEL);
        // A plate reaching six rows: cut at the lowest row that still
        // leaves the line and the rows under it, row 5 of 12.
        let tall = plate(&c.game, 11);
        assert_eq!(top_min(Some(&tall), &buf), 5);
        let at = panel(&v, &buf, Some(&tall));
        assert_eq!((at.y, at.h), (5, PANEL_FRAME_H + 1));
    }

    #[test]
    fn each_row_and_the_focused_values_arrows_are_hit_areas() {
        use crate::frame::hit::grid_item;
        let c = ctx();
        let mut grouped = row("Layout", words("Right-handed", false), false);
        grouped.starts_group = true;
        let v = view(vec![
            row("Text speed", words("Normal", true), true),
            row("Music volume", words("65", true), false),
            grouped,
        ]);
        let black = c.palette.engine(EngineColor::Background);
        let mut buf = GlyphBuffer::with_spec(PC, Cell::new(' ', black, black));
        paint(&c, &v, &mut buf);
        let (cw, ch) = PC.cell_px();
        let at = |x: i32, y: i32| {
            let hit = buf.hit_at(x * cw + cw / 2, y * ch + ch / 2)?;
            Some((hit.widget, hit.item()))
        };
        let item = |i, part| Some((WidgetKey::default(), Some(grid_item(i, part))));
        // The panel's inner width, from column 21 to 78, on row 5 for the
        // first row; the value from column 50, its `◄` at 48 and its `►`
        // a cell after it.
        assert_eq!(at(21, 5), item(0, 0));
        assert_eq!(at(78, 5), item(0, 0));
        assert_eq!(at(20, 5), None, "the border");
        assert_eq!(at(79, 5), None, "the right border");
        assert_eq!(at(48, 5), item(0, 1));
        assert_eq!(at(57, 5), item(0, 2));
        assert_eq!(at(56, 5), item(0, 0), "the space before the arrow");
        // An unfocused row has no arrows; the blank row before a group is
        // no row; the grouped row is the third.
        assert_eq!(at(48, 6), item(1, 0));
        assert_eq!(at(40, 7), None);
        assert_eq!(at(40, 8), item(2, 0));
    }

    #[test]
    fn the_lines_shown_keep_the_focus_on_the_last_line_at_most() {
        let r = row("Row", ValueView::None, true);
        let other = row("Row", ValueView::None, false);
        let lines = |focus: usize, len: usize| -> Vec<Option<(usize, &RowView)>> {
            (0..len)
                .map(|i| Some((i, if i == focus { &r } else { &other })))
                .collect()
        };
        assert_eq!(shown(&lines(0, 10), 4, Scroll::KeepInView), 0..4);
        assert_eq!(shown(&lines(3, 10), 4, Scroll::KeepInView), 0..4);
        assert_eq!(shown(&lines(4, 10), 4, Scroll::KeepInView), 1..5);
        assert_eq!(shown(&lines(9, 10), 4, Scroll::KeepInView), 6..10);
        // All of them fit, or none focused: from the first.
        assert_eq!(shown(&lines(9, 10), 12, Scroll::KeepInView), 0..10);
        assert_eq!(shown(&lines(20, 10), 4, Scroll::KeepInView), 0..4);
    }

    #[test]
    fn a_question_is_a_box_in_the_middle_with_its_answers_under_it() {
        let c = ctx();
        let mut v = view(vec![row("Reset tips", ValueView::None, true)]);
        v.question = Some(AskView {
            text: "Show every tip again?".to_owned(),
            answers: Vec::new(),
            keys: Some("f yes / d no".into()),
            widget: crate::frame::hit::WidgetKey::default(),
        });
        let top = (i32::from(PC.rows) - ask::glyph::HEIGHT) / 2;
        assert!(painted_row(&c, &v, top).contains("╔═══════════════════════╗"));
        assert!(painted_row(&c, &v, top + 2).contains("║ Show every tip again? ║"));
        assert!(painted_row(&c, &v, top + 3).contains("║ f yes / d no          ║"));
        assert!(painted_row(&c, &v, top + 5).contains("╚═══════════════════════╝"));
    }

    #[test]
    fn the_question_on_leaving_is_a_box_with_its_answers_in_a_line_the_focused_one_lit() {
        use crate::screens::options::LeaveChoice;
        use crate::widgets::AnswerView;
        let c = ctx();
        let mut v = view(vec![row("Text speed", words("Fast", true), true)]);
        let choice = |answer, label: &str| AnswerView {
            answer,
            label: label.to_owned(),
            focused: answer == LeaveChoice::Back,
        };
        v.leaving = Some(AskView {
            text: "Keep these changes?".to_owned(),
            keys: None,
            widget: crate::frame::hit::WidgetKey::default(),
            answers: vec![
                choice(LeaveChoice::Keep, "Keep"),
                choice(LeaveChoice::Discard, "Discard"),
                choice(LeaveChoice::Back, "Back"),
            ],
        });
        let top = (i32::from(PC.rows) - ask::glyph::HEIGHT) / 2;
        // As wide as the answers' line, the wider.
        let question = format!("║ {:<27} ║", "Keep these changes?");
        assert!(painted_row(&c, &v, top + 2).contains(&question));
        assert!(painted_row(&c, &v, top + 3).contains("║  Keep     Discard     Back  ║"));
        // Only the focused answer is lit.
        let black = c.palette.engine(EngineColor::Background);
        let mut buf = GlyphBuffer::with_spec(PC, Cell::new(' ', black, black));
        paint(&c, &v, &mut buf);
        let bar = c.palette.engine(EngineColor::Focus);
        let lit: String = (0..i32::from(PC.cols))
            .filter_map(|x| buf.get(x, top + 3))
            .filter(|cell| cell.bg == bar)
            .map(|cell| cell.glyph)
            .collect();
        assert_eq!(lit, " Back ");
    }

    /// The rows of a game's options, the music volume focused, and a
    /// message.
    fn small_view() -> OptionsView {
        let volume = |level| ValueView::Volume { level, max: 100 };
        let mut look = row("Map look", words("Glyphs", true), false);
        look.starts_group = true;
        let mut keys = row("Key bindings", ValueView::None, false);
        keys.starts_group = true;
        let mut v = view(vec![
            row("Text speed", words("Normal", true), false),
            row("Fullscreen", words("Off", true), false),
            row("Music volume", volume(100), true),
            row("Sound volume", volume(65), false),
            look,
            keys,
            row("Restore defaults", ValueView::None, false),
        ]);
        v.message = Some("Couldn't save: the change lasts until you quit".to_owned());
        v
    }

    fn painted_small(c: &ToyCtx, view: &OptionsView) -> GlyphBuffer {
        let black = c.palette.engine(EngineColor::Background);
        let mut buf = GlyphBuffer::with_spec(SMALL, Cell::new(' ', black, black));
        paint(c, view, &mut buf);
        buf
    }

    /// On a 48-cell console the panel is the console's width and every
    /// row's label and value is inside it; the message still shows, under
    /// it.
    #[test]
    fn on_a_small_console_every_row_is_inside_the_panel() {
        let c = ctx();
        let v = small_view();
        let buf = painted_small(&c, &v);
        let row = |y| -> String {
            (0..i32::from(SMALL.cols))
                .map(|x| buf.get(x, y).map_or(' ', |c| c.glyph))
                .collect()
        };
        assert_eq!(panel(&v, &buf, None), Rect::new(0, 3, 48, 17));
        assert_eq!(
            row(7),
            format!("│   {:<24}◄ ██████████ 100 ►{:>2}", "Music volume", "│")
        );
        for y in 4..19 {
            let line = row(y);
            assert!(line.starts_with('│') && line.ends_with('│'), "{line}");
        }
        assert!(row(19).starts_with('└'));
        assert_eq!(
            row(21).trim(),
            "Couldn't save: the change lasts until you quit"
        );
        assert_eq!(row(23).trim(), "help");
        // On the game's console, the panel is where it always was.
        let mut buf = GlyphBuffer::with_spec(
            PC,
            Cell::new(
                ' ',
                c.palette.engine(EngineColor::Background),
                c.palette.engine(EngineColor::Background),
            ),
        );
        paint(&c, &v, &mut buf);
        assert_eq!(panel(&v, &buf, None), PANEL);
    }

    #[test]
    fn the_small_console_snapshot() {
        let c = ctx();
        let buf = painted_small(&c, &small_view());
        insta::assert_snapshot!(buf.to_snapshot(&c.palette));
    }

    /// With `key` and `key_bg` in the palette, the help line's keys are in
    /// them and its words as before.
    #[test]
    fn the_help_lines_keys_in_a_palette_with_key_colours_snapshot() {
        let mut c = ctx();
        c.palette = crate::toy::key_palette(&c);
        let mut view = small_view();
        view.message = None;
        view.help = crate::screens::options::OptionsScreen::new(crate::toy::option_rows).help(&c);
        let buf = painted_small(&c, &view);
        insta::assert_snapshot!(buf.to_snapshot(&c.palette));
    }

    /// The options panel in the game's `"panel"` frame: 4-pixel borders at
    /// zoom 2 on 8 by 16 cells.
    fn in_the_panel_frame() -> (ToyCtx, OptionsView, GlyphBuffer) {
        let mut c = ctx();
        let frame = c.game.whole_card_frame(4, 2);
        c.game.frames.insert("panel".into(), frame);
        let v = view(vec![
            row("Speed", words("Fast", true), false),
            row("Music", words("On", true), true),
        ]);
        let black = c.palette.engine(EngineColor::Background);
        let mut buf = GlyphBuffer::with_spec(SMALL, Cell::new(' ', black, black));
        paint(&c, &v, &mut buf);
        (c, v, buf)
    }

    #[test]
    fn the_panel_frame_shows_over_the_border_cells_only_and_keeps_the_bar() {
        let (c, v, buf) = in_the_panel_frame();
        let p = panel(&v, &buf, None);
        let bg = c.palette.engine(EngineColor::Panel);
        // The border cells are blanks on the panel's background, but the
        // title's.
        let title_cells = 2..2 + i32::try_from("Options".len()).unwrap() + 2;
        for x in p.x..p.x + p.w {
            for y in p.y..p.y + p.h {
                let border = x == p.x || x == p.x + p.w - 1 || y == p.y || y == p.y + p.h - 1;
                if !border || (y == p.y && title_cells.contains(&(x - p.x))) {
                    continue;
                }
                let cell = buf.get(x, y).unwrap();
                assert_eq!((cell.glyph, cell.bg), (' ', bg), "({x}, {y})");
            }
        }
        // The frame's sprites are under the glyphs, and none is over the
        // inside cells.
        let frame = crate::toy::card_sprites_over(&buf, p);
        assert_ne!(frame.len(), 0);
        assert!(frame.iter().all(|s| s.layer == crate::frame::Layer::Under));
        let inside = Rect::new(p.x + 1, p.y + 1, p.w - 2, p.h - 2);
        assert_eq!(crate::toy::card_sprites_over(&buf, inside), []);
        // The corner is the card's 4 pixels at zoom 2, uncut.
        let (cw, ch) = (8, 16);
        let corner = Rect::new(p.x * cw, p.y * ch, 8, 8);
        assert!(frame.iter().any(|s| s.dest == corner && s.clip == corner));
        // The focused row's bar still shows.
        let focus = c.palette.engine(EngineColor::Focus);
        let on_bar = |y| (p.x..p.x + p.w).any(|x| buf.get(x, y).is_some_and(|c| c.bg == focus));
        assert!((p.y..p.y + p.h).any(on_bar), "no bar");
    }

    #[test]
    fn the_panel_frame_snapshot() {
        let (c, _, buf) = in_the_panel_frame();
        insta::assert_snapshot!(buf.to_snapshot(&c.palette));
    }

    #[test]
    fn the_games_hook_frames_the_options_panel_by_its_kind() {
        let c = crate::toy::framed();
        let black = c.palette.engine(EngineColor::Background);
        let mut buf = GlyphBuffer::with_spec(PC, Cell::new(' ', black, black));
        paint(
            &c,
            &view(vec![row("Speed", words("Fast", true), true)]),
            &mut buf,
        );
        let options = crate::toy::kind_tile(PanelKind::Options);
        assert_eq!(crate::toy::framed_tiles(&buf), [options].into());
    }

    /// The plate behind Options' title in [`plated_one`] and
    /// [`plated_three`]: the card's last tile, 8 by 4 picture pixels with a
    /// 1-pixel rim, at zoom 8 (64 by 32 console pixels, two rows of a
    /// text console), the title's row `text_top` picture pixels down.
    fn plate(toy: &crate::toy::Toy, text_top: u16) -> TitlePlate {
        let slice = toy.card_frame(PanelKind::Menu).slice.with_zoom(8);
        TitlePlate::new(slice).with_text_top(text_top)
    }

    /// Every box framed, Options' title on a plate reaching 8 console
    /// pixels above it: less than a row.
    fn plated_one(toy: &crate::toy::Toy, kind: PanelKind, look: PanelLook) -> PanelLook {
        let framed = look.with_frame(Some(toy.card_frame(kind)));
        framed.with_plate((kind == PanelKind::Options).then(|| plate(toy, 1)))
    }

    /// As [`plated_one`], the plate reaching 24 console pixels above the
    /// title: more than a row.
    fn plated_three(toy: &crate::toy::Toy, kind: PanelKind, look: PanelLook) -> PanelLook {
        let framed = look.with_frame(Some(toy.card_frame(kind)));
        framed.with_plate((kind == PanelKind::Options).then(|| plate(toy, 3)))
    }

    /// As [`plated_one`], the plate reaching 56 console pixels above the
    /// title: past [`PANEL`]'s top, so the panel rests lower.
    fn plated_seven(toy: &crate::toy::Toy, kind: PanelKind, look: PanelLook) -> PanelLook {
        let framed = look.with_frame(Some(toy.card_frame(kind)));
        framed.with_plate((kind == PanelKind::Options).then(|| plate(toy, 7)))
    }

    /// With rows to spare the panel rests at its row, or lower under a
    /// plate that reaches past it, however tall the console.
    #[test]
    fn a_short_panel_rests_at_its_row_under_a_title_plate() {
        let c = ctx();
        let black = c.palette.engine(EngineColor::Background);
        let tall = ConsoleSpec::text(100, 40);
        let buf = GlyphBuffer::with_spec(tall, Cell::new(' ', black, black));
        for (text_top, rests) in [(1, PANEL.y), (3, PANEL.y), (7, 4)] {
            let at = panel(&view(vec![]), &buf, Some(&plate(&c.game, text_top)));
            assert_eq!((at.y, at.h), (rests, PANEL.h), "{text_top}");
        }
    }

    /// With enough rows to rise as high as it goes, a panel whose title
    /// sits on a plate stops at the first row where the plate lies whole
    /// on the screen: its extent, from the title's row, `text_top` and
    /// its height at its zoom, is inside the buffer, and each of its nine
    /// slices is drawn uncut. Its rows scroll there, the message and the
    /// help line under it. Without a plate it still reaches the top row.
    #[test]
    fn a_rising_panel_keeps_its_title_plate_on_the_screen() {
        let hooks = [
            (plated_one as crate::toy::PanelLookHook, 1, 1),
            (plated_three, 3, 2),
            (plated_seven, 7, 4),
        ];
        for (hook, text_top, highest) in hooks {
            let mut c = ctx();
            let game = core::mem::take(&mut c.game);
            c.game = game.with_panel_look(hook);
            let black = c.palette.engine(EngineColor::Background);
            // The game's row count: about 25 rows, two gaps; and enough
            // to scroll.
            for count in [25, 28] {
                let v = long_view(count, count - 1);
                let mut buf = GlyphBuffer::with_spec(PC, Cell::new(' ', black, black));
                paint(&c, &v, &mut buf);
                let plate = plate(&c.game, text_top);
                let at = panel(&v, &buf, Some(&plate));
                assert_eq!(at.y, highest, "{text_top} {count}");
                // The title is on the panel's top row.
                let title: String = (at.x..at.x + at.w)
                    .map(|x| buf.get(x, at.y).map_or(' ', |cell| cell.glyph))
                    .collect();
                assert!(title.contains(" Options "), "{title}");
                // The plate's extent, as `title_plate` lays it out.
                let zoom = i32::try_from(plate.slice.scale()).unwrap();
                let top = at.y * i32::from(PC.cell_h) - i32::from(text_top) * zoom;
                let bottom = top + i32::try_from(plate.slice.picture.rect.h).unwrap() * zoom;
                let screen = buf.pixel_bounds();
                assert!(
                    top >= screen.y && bottom <= screen.y + screen.h,
                    "{top}..{bottom}"
                );
                // Each slice drawn, none cut by the screen.
                let pic = plate.slice.picture.rect;
                let band = |at: i32, from: u32, len: u32| match u32::try_from(
                    at - i32::try_from(from).unwrap(),
                )
                .unwrap()
                {
                    0 => 0,
                    n if n + 1 == len => 2,
                    _ => 1,
                };
                let mut slices = BTreeSet::new();
                for s in buf.sprites().into_iter().filter(|s| {
                    let (x, y) = (
                        u32::try_from(s.src.x).unwrap(),
                        u32::try_from(s.src.y).unwrap(),
                    );
                    (pic.x..pic.x + pic.w).contains(&x) && (pic.y..pic.y + pic.h).contains(&y)
                }) {
                    assert_eq!(s.clip, s.dest, "{text_top} {count}: a slice cut");
                    assert!(s.dest.y >= top && s.dest.y + s.dest.h <= bottom);
                    slices.insert((band(s.src.x, pic.x, pic.w), band(s.src.y, pic.y, pic.h)));
                }
                assert_eq!(slices.len(), 9, "{text_top} {count}: {slices:?}");
                // The message and the help line keep their rows, and the
                // focused last row is on the panel.
                let row = |y: i32| -> String {
                    (0..i32::from(PC.cols))
                        .map(|x| buf.get(x, y).map_or(' ', |cell| cell.glyph))
                        .collect::<String>()
                        .trim()
                        .to_owned()
                };
                assert_eq!(row(30), "Defaults restored");
                assert_eq!(row(31), "help");
                // (The framed look draws no border glyphs: a line is its
                // label and value.)
                let focused = format!("Row {}", count - 1);
                let lines: Vec<String> = (at.y + 2..at.y + at.h - 1).map(row).collect();
                assert!(
                    lines
                        .iter()
                        .any(|r| r.split("  ").next() == Some(&*focused)),
                    "{count}: {lines:?}"
                );
            }
        }
        // Without a plate, in the same framed look, the top row.
        let c = crate::toy::framed();
        let black = c.palette.engine(EngineColor::Background);
        let mut buf = GlyphBuffer::with_spec(PC, Cell::new(' ', black, black));
        let v = long_view(28, 0);
        paint(&c, &v, &mut buf);
        assert_eq!(panel(&v, &buf, None).y, TOP_MIN);
        assert_eq!(top_min(None, &buf), TOP_MIN);
    }

    #[test]
    fn the_focused_row_is_handed_to_the_game_and_keeps_its_cells() {
        let v = view(vec![
            row("Speed", words("Fast", true), true),
            row("Music", words("On", true), false),
        ]);
        let dark = ctx().palette.engine(EngineColor::Background);
        let empty = Cell::new(' ', dark, dark);
        let (mut plain, mut marked) = (
            GlyphBuffer::with_spec(PC, empty),
            GlyphBuffer::with_spec(PC, empty),
        );
        paint(&ctx(), &v, &mut plain);
        paint(&crate::toy::marked(), &v, &mut marked);
        let speed = (PanelKind::Options, " Speed ".to_owned());
        assert_eq!(crate::toy::marked_text(&marked), [speed]);
        assert_eq!(crate::toy::marked_rows(&plain), []);
        // The hook added a picture: the cells are the engine's.
        let cells = |buf: &GlyphBuffer| {
            let shot = buf.to_snapshot(&ctx().palette);
            shot.split("--- overlays ---")
                .next()
                .unwrap_or_default()
                .to_owned()
        };
        assert_eq!(cells(&plain), cells(&marked));
    }

    /// A first launch of the toy whose boxes are framed only while its
    /// speed setting says so.
    fn following_the_speed() -> ToyCtx {
        let mut c = crate::toy::first_launch();
        let game = core::mem::take(&mut c.game);
        c.game = game.with_panel_look(crate::toy::framed_when_fast);
        c
    }

    /// Which kinds of box the options screen's next paint frames.
    fn framed_now(c: &ToyCtx) -> BTreeSet<u32> {
        let black = c.palette.engine(EngineColor::Background);
        let mut buf = GlyphBuffer::with_spec(PC, Cell::new(' ', black, black));
        paint(
            c,
            &view(vec![row("Speed", words("Fast", true), true)]),
            &mut buf,
        );
        crate::toy::framed_tiles(&buf)
    }

    #[test]
    fn a_look_kept_by_apply_settings_follows_a_change_and_a_load() {
        let options = BTreeSet::from([crate::toy::kind_tile(PanelKind::Options)]);
        let mut c = following_the_speed();
        assert_eq!(framed_now(&c), BTreeSet::new());
        c.change_settings(|s| s.game.speed = 2).unwrap();
        assert_eq!(framed_now(&c), options);
        c.change_settings(|s| s.game.speed = 0).unwrap();
        assert_eq!(framed_now(&c), BTreeSet::new());
        // Saved on, it is framed on the first paint after the load.
        c.change_settings(|s| s.game.speed = 1).unwrap();
        let storage = core::mem::take(&mut c.storage).into_computer();
        let again = following_the_speed().with_storage(storage);
        assert_eq!(framed_now(&again), options);
    }

    #[test]
    fn the_rows_print_on_the_background_the_hook_gives() {
        let mut c = ctx();
        let game = core::mem::take(&mut c.game);
        c.game = game.with_panel_look(crate::toy::recolored);
        let v = view(vec![
            row("Speed", words("Fast", true), true),
            row("Music", words("On", true), false),
        ]);
        let black = c.palette.engine(EngineColor::Background);
        let mut buf = GlyphBuffer::with_spec(PC, Cell::new(' ', black, black));
        paint(&c, &v, &mut buf);
        let at = panel(&v, &buf, None);
        let focus = c.palette.engine(EngineColor::Focus);
        for y in at.y..at.y + at.h {
            for x in at.x..at.x + at.w {
                let bg = buf.get(x, y).unwrap().bg;
                assert!(
                    bg == crate::toy::RECOLORED || bg == focus,
                    "({x}, {y}) on {bg:?}"
                );
            }
        }
    }
}
