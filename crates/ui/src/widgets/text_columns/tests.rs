//! The columns: each width, which gives way first, that none overlaps or
//! leaves the room, and a race's results painted in both looks.

use proptest::prelude::*;

use super::*;
use crate::frame::color::EngineColor;
use crate::frame::color::tests::engine_palette;
use crate::frame::glyph_buffer::{Cell, GlyphBuffer};
use crate::frame::hit::WidgetKey;
use crate::input::pointer::PointerInput;
use crate::platform_facts::ScreenColor;
use crate::toy::{ToyCtx, ctx};
use crate::widgets::{Menu, MenuEvent, MenuItem};

type Row = ColumnRow<EngineColor>;

const NARROW: &CellWidths = &CellWidths::NARROW;

/// Two characters that take two cells in [`painted`]'s buffers.
const WIDE: [char; 2] = ['王', '明'];

fn columns(widths: &[ColumnWidth]) -> TextColumns {
    TextColumns::new(widths.iter().map(|&w| TextColumn::new(w)).collect())
}

/// `(x, w)` of each column of `widths` over one row of `texts` in `room`.
fn places(widths: &[ColumnWidth], texts: &[&str], room: i32) -> Vec<(i32, i32)> {
    let rows = [Row::new(texts.iter().copied())];
    let places = columns(widths).measure(&rows, room, NARROW);
    places.into_iter().map(|p| (p.x, p.w)).collect()
}

#[test]
fn each_width_takes_its_cells() {
    use ColumnWidth::{Cells, Fill, Fit};
    let got = places(&[Cells(3), Fit, Fill], &["a", "abcd", "x"], 20);
    assert_eq!(got, [(0, 3), (4, 4), (9, 11)]);
    // What doesn't divide goes to the first that fills.
    let got = places(&[Fill, Fill], &["", ""], 8);
    assert_eq!(got, [(0, 4), (5, 3)]);
    // A heading is a text of its column, and a row across them is none's.
    let list = TextColumns::new(vec![TextColumn::new(Fit).with_heading("Time")]);
    let rows = [Row::across("a very long line"), Row::new(["9"])];
    assert_eq!(list.measure(&rows, 20, NARROW)[0].w, 4);
}

#[test]
fn fill_gives_way_first_then_the_last_fit_then_the_last_cells() {
    use ColumnWidth::{Cells, Fill, Fit};
    let widths = [Cells(3), Fit, Fill, Fit];
    let texts = ["a", "abcd", "x", "abcd"];
    let got = |room| places(&widths, &texts, room);
    // One cell for the one that fills, and then none and no gap.
    assert_eq!(got(14), [(0, 3), (4, 4), (9, 0), (9, 4)]);
    assert_eq!(got(15), [(0, 3), (4, 4), (9, 1), (11, 4)]);
    assert_eq!(got(11), [(0, 3), (4, 4), (9, 0), (9, 2)]);
    assert_eq!(got(7), [(0, 3), (4, 3), (7, 0), (7, 0)]);
    assert_eq!(got(2), [(0, 2), (2, 0), (2, 0), (2, 0)]);
    assert_eq!(got(0), [(0, 0); 4]);
    assert_eq!(got(-1), [(0, 0); 4]);
}

#[test]
fn an_empty_list_has_its_headings_alone() {
    let list = TextColumns::new(vec![
        TextColumn::new(ColumnWidth::Fit).with_heading("Name"),
        TextColumn::new(ColumnWidth::Fit),
    ]);
    let got = list.measure::<EngineColor>(&[], 10, NARROW);
    let at = |x, w| ColumnPlace { x, w };
    assert_eq!(got, [at(0, 4), at(5, 0)]);
    assert_eq!(TextColumns::default().measure::<()>(&[], 10, NARROW), []);
    let (buf, _) = painted(&TextColumnsView::new(list, vec![]), ScreenColor::Color);
    assert_eq!(
        buf.row_text(1).split_whitespace().collect::<Vec<_>>(),
        ["│", "Name", "│"]
    );
    assert_eq!(
        buf.row_text(2).split_whitespace().collect::<Vec<_>>(),
        ["│", "│"]
    );
}

fn any_width() -> impl Strategy<Value = ColumnWidth> {
    prop_oneof![
        (0u16..12).prop_map(ColumnWidth::Cells),
        Just(ColumnWidth::Fit),
        Just(ColumnWidth::Fill),
    ]
}

proptest! {
    #[test]
    fn no_two_columns_overlap_and_none_leaves_the_room(
        widths in prop::collection::vec(any_width(), 0..6),
        rows in prop::collection::vec(prop::collection::vec("[a-z王明]{0,9}", 0..7), 0..4),
        room in -3..40i32,
    ) {
        let rows: Vec<Row> = rows.into_iter().map(Row::new).collect();
        let places = columns(&widths).measure(&rows, room, &CellWidths::wide(WIDE));
        prop_assert_eq!(places.len(), widths.len());
        let mut free = 0;
        for place in places {
            prop_assert!(place.x >= 0 && place.w >= 0);
            prop_assert!(place.x + place.w <= room.max(0));
            if place.w > 0 {
                prop_assert!(place.x >= free, "{place:?} in {free}");
                free = place.x + place.w + 1;
            }
        }
    }
}

/// A race's results: place, driver, time and gap, with a driver who didn't
/// finish and a lane nobody took.
fn results() -> TextColumnsView<EngineColor> {
    use ColumnWidth::{Cells, Fill, Fit};
    let list = TextColumns::new(vec![
        TextColumn::new(Fit).right().with_heading("#"),
        TextColumn::new(Fill).with_heading("Driver"),
        TextColumn::new(Cells(5)).right().with_heading("Time"),
        TextColumn::new(Fit).right().with_heading("Gap"),
    ]);
    let rows = vec![
        Row::new(["1", "Ada", "61.2", ""]),
        Row::new(["2", "王明", "62.0", "+0.8"]),
        Row::new(["3", "Bartholomew Quince", "64.5", "+3.3"]),
        Row::new(["-", "Cleo", "DNF", ""]).with_enabled(false),
        Row::across(ColumnCell::new("Empty lane").with_role(PenRole::Hint)),
    ];
    TextColumnsView::new(list, rows)
}

/// `view`, five rows of it at most, in a 28 by 8 panel that fills its
/// buffer, on a `screen`.
fn painted(view: &TextColumnsView<EngineColor>, screen: ScreenColor) -> (GlyphBuffer, ToyCtx) {
    painted_rows(view, screen, 5)
}

/// [`painted`] with at most `rows` rows.
fn painted_rows(
    view: &TextColumnsView<EngineColor>,
    screen: ScreenColor,
    rows: usize,
) -> (GlyphBuffer, ToyCtx) {
    let mut c = ctx();
    c.palette = engine_palette();
    c.platform.screen = screen;
    let color = |e| c.palette.engine(e);
    let blank = Cell::new(
        ' ',
        color(EngineColor::Text),
        color(EngineColor::Background),
    );
    let mut buf = GlyphBuffer::new(28, 8, blank).with_widths(CellWidths::wide(WIDE));
    let rect = buf.bounds();
    PanelPen::open(&c, &mut buf, rect, None).columns(0, rows, view);
    (buf, c)
}

#[test]
fn a_results_list_in_both_looks_snapshot() {
    let mut view = results();
    view.focused = Some(1);
    for (screen, name) in [
        (ScreenColor::Color, "results_glyph"),
        (ScreenColor::OneBit, "results_one_bit"),
    ] {
        let (buf, c) = painted(&view, screen);
        insta::assert_snapshot!(name, buf.to_snapshot(&c.palette));
    }
}

#[test]
fn a_row_of_wide_characters_keeps_its_columns() {
    let (buf, _) = painted(&results(), ScreenColor::Color);
    // The time ends in the same cell on a narrow name's row and a wide one's.
    let glyph = |x, y| buf.get(x, y).map(|c| c.glyph);
    let time_ends = |y| (glyph(20, y), glyph(21, y));
    assert_eq!(time_ends(2), (Some('2'), Some(' ')));
    assert_eq!(time_ends(3), (Some('0'), Some(' ')));
}

#[test]
fn a_disabled_row_that_has_the_focus_snapshot() {
    let mut view = results();
    view.focused = Some(3);
    let (buf, c) = painted(&view, ScreenColor::OneBit);
    insta::assert_snapshot!(buf.to_snapshot(&c.palette));
}

#[test]
fn rows_left_out_are_marked_and_the_heading_stays() {
    let mut view = results();
    view.first_shown = 1;
    let mark = |buf: &GlyphBuffer, y| buf.get(26, y).unwrap().glyph;
    let short = |view: &TextColumnsView<EngineColor>| painted_rows(view, ScreenColor::Color, 2).0;
    let buf = short(&view);
    assert_eq!((mark(&buf, 1), mark(&buf, 3)), ('▲', '▼'));
    assert_eq!(mark(&buf, 2), ' ');
    // No row shown leaves nothing to mark.
    let (none, _) = painted_rows(&view, ScreenColor::Color, 0);
    assert_eq!(mark(&none, 1), ' ');
    assert!(buf.row_text(1).contains("Driver"));
    // With no heading the mark above is on the first row.
    for column in &mut view.columns.columns {
        column.heading = None;
    }
    let buf = short(&view);
    assert_eq!((mark(&buf, 1), mark(&buf, 2)), ('▲', '▼'));
    // The panel has room for six rows and no more.
    view.first_shown = 0;
    view.rows = (0..9).map(|_| Row::new(["1"])).collect();
    let (buf, _) = painted_rows(&view, ScreenColor::Color, 99);
    assert_eq!((mark(&buf, 1), mark(&buf, 6)), (' ', '▼'));
}

fn clicked(clicked: Option<Hit>) -> PointerInput {
    PointerInput {
        clicked,
        ..PointerInput::default()
    }
}

#[test]
fn a_click_on_a_row_gives_the_index_the_focus_moves_to() {
    let mut view = results();
    view.first_shown = 1;
    let items = view
        .rows
        .iter()
        .map(|row| MenuItem::<()>::new("").with_enabled(row.enabled));
    let mut menu = Menu::new(items.collect()).keyed(WidgetKey(7));
    view.widget = menu.widget();
    let (buf, _) = painted(&view, ScreenColor::Color);
    let (cw, ch) = buf.spec().cell_px();
    let at = |y: i32| buf.hit_at(3 * cw, y * ch);
    // The heading is the list's, no row's.
    assert_eq!(
        at(1).map(|h| (h.widget, h.item())),
        Some((menu.widget(), None))
    );
    // It reaches the free column on the left, and ends with its last row.
    let list = |x, y: i32| buf.hit_at(x * cw, y * ch).map(|h| h.widget);
    assert_eq!(list(1, 1), Some(menu.widget()));
    assert_ne!(list(3, 6), Some(menu.widget()));
    for (y, index) in [(2, 1), (3, 2), (5, 4)] {
        let pointer = clicked(at(y));
        assert_eq!(menu.point(Some(&pointer)), Some(MenuEvent::Chosen(())));
        assert_eq!(menu.focus(), index);
    }
    // A disabled row chooses nothing.
    assert_eq!(menu.point(Some(&clicked(at(4)))), None);
}
