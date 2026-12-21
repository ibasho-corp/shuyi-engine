//! The pop-up menu: its placement at each edge and corner, its answers and
//! its glyph look.

use super::*;
use crate::frame::color::EngineColor;
use crate::frame::glyph_buffer::{Cell, GlyphBuffer};
use crate::toy;
use shuyi_assets::keymap::sample::Action::{Cancel, Confirm, CursorDown};

/// A 3-item pop-up of the values 0, 1 and 2, the middle one disabled.
fn popup() -> PopupMenu<u8> {
    PopupMenu::new(vec![
        MenuItem::new("Use").with_value(0),
        MenuItem::disabled("Sell").with_value(1),
        MenuItem::new("Drop").with_value(2),
    ])
}

const ANCHOR: Rect = Rect::new(10, 10, 4, 2);
const SIZE: (i32, i32) = (6, 5);
const FRAME: (i32, i32) = (40, 30);

#[test]
fn it_opens_below_and_right_of_the_anchor_when_it_fits() {
    assert_eq!(place_beside(ANCHOR, SIZE, FRAME), (14, 12));
}

#[test]
fn it_flips_left_at_the_right_edge_and_up_at_the_bottom_edge() {
    let right = Rect::new(36, 10, 4, 2);
    assert_eq!(place_beside(right, SIZE, FRAME), (30, 12), "right edge");
    let bottom = Rect::new(10, 27, 4, 3);
    assert_eq!(place_beside(bottom, SIZE, FRAME), (14, 22), "bottom edge");
    let corner = Rect::new(36, 27, 4, 3);
    assert_eq!(place_beside(corner, SIZE, FRAME), (30, 22), "corner");
}

#[test]
fn it_flips_back_at_the_top_left_corner_too() {
    // The anchor's after side never fits and its before side never does:
    // the menu is clamped to the frame.
    let small = (8, 6);
    let corner = Rect::new(0, 0, 4, 2);
    assert_eq!(place_beside(corner, small, (10, 7)), (2, 1), "clamped");
}

#[test]
fn a_box_that_fits_neither_side_is_clamped_into_the_frame() {
    let anchor = Rect::new(2, 2, 6, 4);
    assert_eq!(place_beside(anchor, (8, 6), (10, 7)), (2, 1));
    // Bigger than the frame: at 0.
    assert_eq!(place_beside(anchor, (20, 20), (10, 7)), (0, 0));
}

#[test]
fn an_anchor_outside_the_frame_does_not_overflow() {
    let far = Rect::new(i32::MAX - 1, i32::MIN + 1, i32::MAX, 5);
    let (x, y) = place_beside(far, SIZE, FRAME);
    assert!((0..=FRAME.0 - SIZE.0).contains(&x), "{x}");
    assert!((0..=FRAME.1 - SIZE.1).contains(&y), "{y}");
}

#[test]
fn it_is_closed_until_opened_and_ignores_everything_then() {
    let mut p = popup();
    assert!(!p.is_open());
    assert_eq!(p.handle(Confirm), None);
    assert_eq!(p.view(), None);
    p.open_at(ANCHOR);
    assert!(p.is_open());
    assert_eq!(p.view().map(|v| v.anchor), Some(ANCHOR));
}

#[test]
fn confirm_chooses_the_focused_row_and_closes_it() {
    let mut p = popup();
    p.open_at(ANCHOR);
    assert_eq!(p.handle(Confirm), Some(Popup::Chosen(0)));
    assert!(!p.is_open());
    p.open_at(ANCHOR);
    p.handle(CursorDown);
    assert_eq!(p.handle(Confirm), Some(Popup::Chosen(2)), "skips Sell");
}

#[test]
fn cancel_closes_it_and_it_opens_on_the_first_row_again() {
    let mut p = popup();
    p.open_at(ANCHOR);
    p.handle(CursorDown);
    assert_eq!(p.handle(Cancel), Some(Popup::Closed));
    assert!(!p.is_open());
    p.open_at(ANCHOR);
    assert_eq!(p.view().map(|v| v.menu.items[0].focused), Some(true));
}

/// A click on `item` of the pop-up's widget.
fn click(p: &PopupMenu<u8>, item: u32) -> PointerInput {
    let hit = Hit::new(Rect::new(0, 0, 8, 16), p.widget(), item);
    let mut pointer = PointerInput::at(1, 1);
    pointer.over = Some(hit);
    pointer.released = true;
    pointer.clicked = Some(hit);
    pointer
}

#[test]
fn a_click_on_a_row_chooses_it_and_a_click_outside_closes_it() {
    let mut p = popup().keyed(WidgetKey(3));
    p.open_at(ANCHOR);
    assert_eq!(p.point(Some(&click(&p, 2))), Some(Popup::Chosen(2)));
    assert!(!p.is_open());
    p.open_at(ANCHOR);
    let outside = click(&p, PopupMenu::<u8>::OUTSIDE);
    assert_eq!(p.point(Some(&outside)), Some(Popup::Closed));
    assert!(!p.is_open());
}

#[test]
fn a_click_on_a_disabled_row_or_the_border_leaves_it_open() {
    let mut p = popup();
    p.open_at(ANCHOR);
    assert_eq!(p.point(Some(&click(&p, 1))), None, "disabled");
    assert_eq!(p.point(Some(&click(&p, Hit::AREA))), None, "border");
    assert_eq!(p.point(None), None);
    assert!(p.is_open());
}

#[test]
fn a_click_of_another_widget_is_not_outside() {
    let mut p = popup().keyed(WidgetKey(3));
    p.open_at(ANCHOR);
    let other = Hit::new(
        Rect::new(0, 0, 8, 16),
        WidgetKey(0),
        PopupMenu::<u8>::OUTSIDE,
    );
    let mut pointer = PointerInput::at(1, 1);
    pointer.clicked = Some(other);
    assert_eq!(p.point(Some(&pointer)), None);
    assert!(p.is_open());
}

#[test]
fn the_pointer_opens_it_on_its_pixel_and_a_hit_on_its_area() {
    let mut p = popup();
    p.open_at_pointer(&PointerInput::at(5, 7));
    assert_eq!(p.view().map(|v| v.anchor), Some(Rect::new(5, 7, 1, 1)));
    let hit = Hit::new(ANCHOR, WidgetKey(9), 4);
    p.open_at_hit(&hit);
    assert_eq!(p.view().map(|v| v.anchor), Some(ANCHOR));
    p.close();
    assert!(!p.is_open());
}

/// A blank buffer of `cols` by `rows` cells and the toy's context.
fn blank(cols: u16, rows: u16) -> (toy::ToyCtx, GlyphBuffer) {
    let mut ctx = toy::ctx();
    ctx.palette = crate::frame::color::tests::engine_palette();
    let p = &ctx.palette;
    let cell = Cell::new(
        '.',
        p.engine(EngineColor::Text),
        p.engine(EngineColor::Background),
    );
    let buf = GlyphBuffer::new(cols, rows, cell);
    (ctx, buf)
}

#[test]
fn the_glyph_look_records_the_outside_then_the_menu_and_places_it_in_cells() {
    let (ctx, mut buf) = blank(30, 12);
    let mut p = popup();
    // Cells (4, 2): the anchor 8 by 16 pixels each cell.
    p.open_at(Rect::new(32, 32, 16, 16));
    let Some(view) = p.view() else {
        panic!("closed")
    };
    assert_eq!(glyph::position(&ctx, &view, &buf), (6, 3));
    glyph::paint(&ctx, &view, &mut buf);
    let hits = buf.hits();
    assert_eq!(hits[0].item, PopupMenu::<u8>::OUTSIDE);
    assert_eq!(hits[0].rect, buf.pixel_bounds());
    assert_eq!(hits[1].item, Hit::AREA);
    // A pixel outside the menu is the outside; one on its row 0 is row 0.
    assert_eq!(
        buf.hit_at(1, 1).map(|h| h.item),
        Some(PopupMenu::<u8>::OUTSIDE)
    );
    assert_eq!(buf.hit_at(6 * 8 + 12, 4 * 16 + 2).map(|h| h.item), Some(0));
}

#[test]
fn a_popup_flipped_at_the_bottom_right_corner_snapshot() {
    let (ctx, mut buf) = blank(22, 9);
    let mut p = popup();
    // The last cell of the frame: the menu opens up and to the left.
    p.open_at(Rect::new(21 * 8, 8 * 16, 8, 16));
    let Some(view) = p.view() else {
        panic!("closed")
    };
    glyph::paint(&ctx, &view, &mut buf);
    insta::assert_snapshot!(buf.to_snapshot(&ctx.palette));
}

#[test]
fn an_anchor_is_the_cells_it_touches() {
    let cell = (8, 16);
    // Exactly one cell.
    assert_eq!(
        glyph::cells(Rect::new(8, 16, 8, 16), cell),
        Rect::new(1, 1, 1, 1)
    );
    // Across a cell border each way: two by two.
    assert_eq!(
        glyph::cells(Rect::new(5, 10, 10, 20), cell),
        Rect::new(0, 0, 2, 2)
    );
    // A pixel (the pointer) is one cell, also left of the frame.
    assert_eq!(
        glyph::cells(Rect::new(-1, 0, 1, 1), cell),
        Rect::new(-1, 0, 1, 1)
    );
}

#[test]
fn it_holds_its_items_in_order() {
    let p = popup();
    let values: Vec<u8> = p.items().iter().map(|i| i.value).collect();
    assert_eq!(values, [0, 1, 2]);
}
