//! The looks: their roles, what [`Ctx::widget_look`] picks, and each
//! widget's cells in the one-bit look.

use super::*;
use crate::frame::color::tests::engine_palette;
use crate::frame::glyph_buffer::{Cell, GlyphBuffer, Rect};
use crate::platform_facts::ScreenColor;
use crate::prelude::*;
use crate::text::Label;
use crate::toy::{Toy, ToyCtx, ctx};
use crate::widgets::menu::glyph::{MenuFrame, paint, paint_in, size, size_in};
use crate::widgets::{Ask, ListCursor, Menu, MenuItem, MenuItemView, MenuView, PaintCtx, Widget};

/// The toy on a black and white screen, in the engine's test palette.
fn one_bit() -> ToyCtx {
    let mut c = ctx();
    c.palette = engine_palette();
    c.platform.screen = ScreenColor::OneBit;
    c
}

/// Twelve days, the one at `focus` focused.
fn days(focus: usize) -> MenuView {
    let day = |i: usize| {
        let mut item = MenuItemView::new(Label::Text(format!("Day {}", i + 1)));
        item.focused = i == focus;
        item
    };
    MenuView::new((0..12).map(day).collect())
}

/// Continue; Load, which can't be chosen and says why; Quit, focused, with
/// a note.
fn pause() -> MenuView {
    let item = |label: &str| MenuItemView::new(Label::Text(label.to_owned()));
    let mut load = item("Load");
    load.enabled = false;
    load.suffix = Some(("no save".to_owned(), SuffixKind::Warning));
    let mut quit = item("Quit");
    quit.focused = true;
    quit.note = Some("Back to the title".to_owned());
    MenuView::new(vec![item("Continue"), load, quit])
}

fn blank(c: &ToyCtx, (w, h): (i32, i32)) -> GlyphBuffer {
    let color = |e| c.palette.engine(e);
    let cell = Cell::new(
        ' ',
        color(EngineColor::Text),
        color(EngineColor::Background),
    );
    GlyphBuffer::new(u16::try_from(w).unwrap(), u16::try_from(h).unwrap(), cell)
}

/// `view` in `look` and `frame`, alone on its buffer.
fn painted(c: &ToyCtx, view: &MenuView, look: &WidgetLook, frame: &MenuFrame) -> GlyphBuffer {
    let mut buf = blank(c, size_in(c, view, frame));
    paint_in(c, view, &mut buf, (0, 0), look, frame);
    buf
}

fn rows(buf: &GlyphBuffer) -> Vec<String> {
    let row = |y| {
        let glyph = |x| buf.get(x, y).map_or(' ', |c| c.glyph);
        (0..i32::from(buf.width())).map(glyph).collect()
    };
    (0..i32::from(buf.height())).map(row).collect()
}

#[test]
fn the_screen_picks_the_look() {
    let mut c = ctx();
    assert_eq!(c.platform.screen, ScreenColor::Color);
    assert_eq!(c.widget_look(), WidgetLook::GLYPH);
    c.platform.screen = ScreenColor::OneBit;
    assert_eq!(c.widget_look(), WidgetLook::ONE_BIT);
}

#[test]
fn the_one_bit_look_dims_only_what_cant_be_chosen() {
    let look = WidgetLook::ONE_BIT;
    for role in [look.highlight, look.hint, look.warning] {
        assert_eq!(role, EngineColor::Text);
    }
    assert_eq!(look.off, EngineColor::TextDim);
    assert_eq!((look.bar, look.bar_off), (EngineColor::Focus, look.bar));
    assert_eq!(look.scroll, Scroll::Centered);
    assert_eq!(look.suffix(SuffixKind::Aside), EngineColor::Text);
    let glyph = WidgetLook::GLYPH;
    assert_eq!(glyph.suffix(SuffixKind::Warning), EngineColor::Warning);
    assert_eq!(glyph.suffix(SuffixKind::Aside), EngineColor::TextDim);
}

#[test]
fn a_look_makes_its_boxes_from_its_roles() {
    let palette = engine_palette();
    let c = |e| palette.engine(e);
    let glyph = WidgetLook::GLYPH;
    let (text, bg) = (c(EngineColor::Text), c(EngineColor::Panel));
    let plain = PanelLook::new(BoxStyle::Single, text, bg)
        .with_border(c(EngineColor::Border))
        .with_title(c(EngineColor::Highlight));
    assert_eq!(glyph.panel(&palette), plain);
    let over = glyph.over(&palette);
    let focus = c(EngineColor::Focus);
    assert_eq!((over.style, over.border), (BoxStyle::Double, focus));
    let one_bit = WidgetLook::ONE_BIT;
    let border = c(EngineColor::Border);
    for boxed in [one_bit.panel(&palette), one_bit.over(&palette)] {
        assert_eq!((boxed.style, boxed.border), (BoxStyle::Double, border));
    }
}

/// The frames a game names are pictures for its colour skin: a one-bit box
/// keeps its lines. A frame the caller gives stays.
#[test]
fn a_one_bit_box_wears_only_the_frame_its_caller_gives() {
    let mut c = one_bit();
    let frame = c.game.whole_card_frame(4, 2);
    c.game.frames.insert("panel".into(), frame);
    let asked = |look: WidgetLook| {
        let panel = look.panel(&c.palette);
        look.asked(&c, PanelKind::Menu, panel).frame
    };
    assert_eq!(asked(WidgetLook::GLYPH), Some(frame));
    assert_eq!(asked(WidgetLook::ONE_BIT), None);
    assert_eq!(asked(WidgetLook::ONE_BIT.framed(frame)), Some(frame));
    let buf = painted(&c, &pause(), &WidgetLook::ONE_BIT, &MenuFrame::new());
    assert_eq!(buf.sprites().len(), 0);
}

/// A frame a game's own hook picks for a box is the game's choice on this
/// screen too.
#[test]
fn a_one_bit_box_keeps_a_frame_the_games_hook_picks() {
    let c = crate::toy::framed();
    let look = WidgetLook::ONE_BIT;
    let given = look.asked(&c, PanelKind::Menu, look.panel(&c.palette));
    assert_eq!(given.frame, Some(c.game.card_frame(PanelKind::Menu)));
}

#[test]
fn a_one_bit_menu_snapshot() {
    let c = one_bit();
    let view = pause();
    let buf = painted(&c, &view, &WidgetLook::ONE_BIT, &MenuFrame::new());
    insta::assert_snapshot!(buf.to_snapshot(&c.palette));
    // The screen's own painter takes that look by itself.
    let mut own = blank(&c, size(&c, &view));
    paint(&c, &view, &mut own, 0, 0);
    assert_eq!(own, buf);
}

/// Told apart without its colour, which a pattern map may draw as the
/// text's: focused or not, by the mark before it.
#[test]
fn a_one_bit_item_that_cant_be_chosen_is_marked() {
    let c = one_bit();
    for focus in [0, 1] {
        let mut view = days(focus);
        view.items[1].enabled = false;
        let row = |look, y: usize| rows(&painted(&c, &view, &look, &MenuFrame::new()))[y].clone();
        assert_eq!(row(WidgetLook::ONE_BIT, 1), "║ Day 1  ║");
        assert_eq!(row(WidgetLook::ONE_BIT, 2), "║×Day 2  ║");
        assert_eq!(row(WidgetLook::GLYPH, 2), "│ Day 2  │");
    }
}

#[test]
fn a_title_and_a_footer_are_set_into_the_frame() {
    let c = one_bit();
    let frame = MenuFrame::new()
        .with_title("Round 3")
        .with_footer("12 days left");
    let view = days(6);
    // Wider than the items for the footer: its text and six cells.
    assert_eq!(size(&c, &view), (10, 14));
    assert_eq!(size_in(&c, &view, &frame), (18, 14));
    let glyph = painted(&c, &view, &WidgetLook::GLYPH, &frame.clone().fitting(6));
    insta::assert_snapshot!("a_framed_menu_glyph", glyph.to_snapshot(&c.palette));
    let one_bit = painted(&c, &view, &WidgetLook::ONE_BIT, &frame.fitting(6));
    insta::assert_snapshot!("a_framed_menu_one_bit", one_bit.to_snapshot(&c.palette));
}

#[test]
fn a_menu_fitting_a_height_shows_the_centred_cursors_rows() {
    let c = one_bit();
    let frame = MenuFrame::new().fitting(6);
    for look in [WidgetLook::ONE_BIT, WidgetLook::GLYPH] {
        for focus in 0..12 {
            let buf = painted(&c, &days(focus), &look, &frame);
            let mut cursor = ListCursor::new(12).scrolling(Scroll::Centered).at(focus);
            let window = cursor.window(6);
            let shown = rows(&buf);
            assert_eq!(shown.len(), 8);
            for (row, i) in shown[1..7].iter().zip(window.clone()) {
                assert!(row.contains(&format!(" Day {} ", i + 1)), "{focus}: {row}");
            }
            // The marks are in the frame, a cell from its right end.
            let mark = |y| buf.get(8, y).unwrap().glyph;
            assert_eq!(mark(0) == '▲', window.start > 0, "{focus}");
            assert_eq!(mark(7) == '▼', window.end < 12, "{focus}");
            // A row's hit is still its item's index.
            let (cell_w, cell_h) = buf.spec().cell_px();
            let hit = buf.hit_at(3 * cell_w, cell_h).and_then(|h| h.item());
            assert_eq!(hit, u32::try_from(window.start).ok());
        }
    }
    // Item 7 of 12: both marks.
    let shown = rows(&painted(&c, &days(6), &WidgetLook::ONE_BIT, &frame));
    assert!(
        shown[0].contains('▲') && shown[7].contains('▼'),
        "{shown:?}"
    );
}

#[test]
fn a_menu_that_fits_keeps_its_own_window() {
    let c = one_bit();
    let mut view = days(4);
    (view.first_shown, view.shown) = (4, 6);
    let fitted = |rows_most| {
        let frame = MenuFrame::new().fitting(rows_most);
        rows(&painted(&c, &view, &WidgetLook::ONE_BIT, &frame))
    };
    let heights = [fitted(5).len(), fitted(6).len(), fitted(7).len()];
    assert_eq!(heights, [7, 8, 8]);
    assert!(fitted(6)[1].contains("Day 5 "), "its own first item");
    assert!(fitted(5)[1].contains("Day 3 "), "the focus in the middle");
}

/// The rule and the note count among the rows, and an item always shows.
#[test]
fn a_notes_rows_count_among_those_a_menu_fits() {
    let c = one_bit();
    let mut view = days(6);
    view.items[6].note = Some("Rent".to_owned());
    let height = |rows| size_in(&c, &view, &MenuFrame::new().fitting(rows)).1;
    assert_eq!((height(14), height(13), height(5)), (16, 15, 7));
    assert_eq!((height(3), height(2), height(0)), (5, 5, 5));
    let frame = MenuFrame::new().fitting(5);
    let shown = rows(&painted(&c, &view, &WidgetLook::ONE_BIT, &frame));
    assert!(
        shown[2].contains(" Day 7 ") && shown[5].contains(" Rent "),
        "{shown:?}"
    );
    assert!(
        shown[0].contains('▲') && shown[4].contains('▼'),
        "{shown:?}"
    );
}

#[test]
fn a_one_bit_question_painted_through_the_contract_snapshot() {
    let c = one_bit();
    let answers = [('k', "options.leave.keep"), ('d', "options.leave.discard")];
    let ask = Ask::new("options.question.keep", answers);
    let room = crate::widgets::Size { w: 50, h: 15 };
    let size = Widget::<Toy>::measure(&ask, &c, room);
    let rect = Rect::new(0, 0, size.w, size.h);
    let on = |paint: &PaintCtx<'_, Toy>| {
        let mut buf = blank(&c, (size.w, size.h));
        ask.paint(paint, &mut buf);
        buf
    };
    // By itself in the screen's look, and in the one it is handed.
    let buf = on(&PaintCtx::new(&c, rect));
    insta::assert_snapshot!(buf.to_snapshot(&c.palette));
    let glyph = on(&PaintCtx::new(&c, rect).with_look(WidgetLook::GLYPH));
    assert_ne!(glyph, buf);
}

#[test]
fn a_menu_and_a_popup_take_the_contracts_look() {
    let c = one_bit();
    let item = |label: &str, value: u8| MenuItem::new(label).with_value(value);
    let menu = Menu::new(vec![item("Hoe", 1), item("Can", 2)]);
    let mut popup = crate::widgets::PopupMenu::new(menu.items().to_vec());
    popup.open_at(Rect::new(0, 0, 8, 16));
    let widgets: [&dyn Widget<Toy>; 2] = [&menu, &popup];
    for widget in widgets {
        let corners = [(WidgetLook::ONE_BIT, '╔'), (WidgetLook::GLYPH, '┌')];
        for (look, corner) in corners {
            let mut buf = blank(&c, (20, 8));
            let paint = PaintCtx::new(&c, Rect::new(0, 0, 7, 4)).with_look(look);
            widget.paint(&paint, &mut buf);
            assert!(rows(&buf).concat().contains(corner), "{}", widget.kind());
        }
    }
}

#[test]
fn an_inactive_menu_has_no_bar_and_no_note_in_either_look() {
    let c = one_bit();
    let frame = MenuFrame::new();
    let mut view = pause();
    view.active = false;
    for (name, look) in [
        ("an_inactive_menu_glyph", WidgetLook::GLYPH),
        ("an_inactive_menu_one_bit", WidgetLook::ONE_BIT),
    ] {
        let buf = painted(&c, &view, &look, &frame);
        insta::assert_snapshot!(name, buf.to_snapshot(&c.palette));
        let active = painted(&c, &pause(), &look, &frame);
        assert_eq!(buf.bounds(), active.bounds());
        assert_ne!(buf, active);
    }
}
