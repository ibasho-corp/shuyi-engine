//! The item readers: what is drawn at a pixel, in a rectangle and of an
//! image.

use shuyi_assets::image::{ImageInfo, ImageTable};

use super::*;
use crate::frame::gizmo::{GizmoRole, GizmoShape};

const INK: Rgb = Rgb::new(200, 200, 200);
const BLANK: Cell = Cell::new(' ', INK, Rgb::new(0, 0, 0));

/// A 4 × 2 buffer of 8 × 16 pixel cells, holding a coin, a panel half
/// under it, and a gizmo over both.
fn scene() -> GlyphBuffer {
    let table = ImageTable::new(
        [
            ("images/coin.png", ImageInfo::new(16, 16)),
            ("images/gem.png", ImageInfo::new(16, 16)),
        ]
        .into(),
    );
    let coin = table.id("images/coin.png").unwrap();
    let mut buf = GlyphBuffer::new(4, 2, BLANK);
    buf.add_overlay(Overlay::new(Rect::new(0, 0, 8, 8), INK, Layer::Under));
    buf.add_sprite(Sprite::new(
        coin,
        Rect::new(0, 0, 16, 16),
        Rect::new(4, 4, 16, 16),
        Layer::Over,
    ));
    let rect = buf.pixel_bounds();
    buf.add_gizmo(GizmoItem::new(
        "hits",
        GizmoRole::Bounds,
        GizmoShape::Rect { rect },
        INK,
    ));
    buf.seal();
    buf
}

fn is_overlay(item: &Item) -> bool {
    matches!(item, Item::Rect(_))
}

#[test]
fn a_pixel_holds_the_items_drawn_there_in_drawing_order_but_no_gizmo() {
    let buf = scene();
    assert_eq!(buf.items().len(), 3);
    let both = buf.items_at(5, 5);
    assert_eq!(both.len(), 2);
    assert!(is_overlay(both[0]) && !is_overlay(both[1]));
    assert_eq!(buf.items_at(0, 0).len(), 1);
    assert_eq!(buf.items_at(30, 30), Vec::<&Item>::new());
}

#[test]
fn a_rectangle_holds_what_overlaps_it_not_what_only_touches_it() {
    let buf = scene();
    assert_eq!(buf.items_in(Rect::new(0, 0, 32, 32)).len(), 2);
    assert_eq!(buf.items_in(Rect::new(20, 4, 4, 4)).len(), 0);
    assert_eq!(buf.items_in(Rect::new(19, 19, 4, 4)).len(), 1);
    assert_eq!(buf.items_in(Rect::new(5, 5, 0, 0)).len(), 0);
}

#[test]
fn an_images_sprites_are_found_by_its_path() {
    let buf = scene();
    let coins = buf.sprites_of("images/coin.png");
    assert_eq!(coins.len(), 1);
    assert_eq!(coins[0].dest, Rect::new(4, 4, 16, 16));
    assert_eq!(buf.sprites_of("images/gem.png"), Vec::<&Sprite>::new());
}

#[test]
fn nothing_is_drawn_where_no_item_overlaps_and_every_cell_is_a_space() {
    let mut buf = scene();
    // The second row's right half: only the gizmo is over it.
    let bare = Rect::new(24, 16, 8, 16);
    assert!(buf.nothing_drawn_in(bare));
    assert!(!buf.nothing_drawn_in(Rect::new(0, 0, 8, 8)));
    buf.print_fg(3, 1, "@", INK);
    assert!(!buf.nothing_drawn_in(bare));
    // One pixel of the cell is enough, and its neighbour isn't touched.
    assert!(!buf.nothing_drawn_in(Rect::new(31, 31, 1, 1)));
    assert!(buf.nothing_drawn_in(Rect::new(23, 31, 1, 1)));
}

#[test]
fn off_the_buffer_and_an_empty_rectangle_are_bare() {
    let buf = scene();
    assert!(buf.nothing_drawn_in(Rect::new(100, 100, 8, 8)));
    assert!(buf.nothing_drawn_in(Rect::new(-8, 0, 8, 8)));
    assert!(buf.nothing_drawn_in(Rect::new(0, 0, 0, 0)));
    assert!(!buf.nothing_drawn_in(Rect::new(-8, -8, 9, 9)));
}

#[test]
fn a_sprite_clipped_by_a_panel_is_not_found_where_the_panel_cut_it() {
    let mut buf = scene();
    // The panel takes the second cell, x 8..16: the coin's dest reaches it.
    buf.fill_rect(Rect::new(1, 0, 1, 1), BLANK);
    assert_eq!(
        buf.sprites_of("images/coin.png")[0].dest,
        Rect::new(4, 4, 16, 16)
    );
    assert_eq!(buf.items_at(10, 8), Vec::<&Item>::new());
    assert_eq!(buf.items_at(5, 8).len(), 1);
}

#[test]
fn a_rectangle_reads_every_cell_it_touches_and_none_past_them() {
    let mut buf = GlyphBuffer::new(4, 4, BLANK);
    for y in 0..4 {
        buf.print_fg(0, y, "@@@@", INK);
    }
    buf.print_fg(1, 1, " ", INK);
    // Cell (1, 1), up to its last pixel on each side.
    assert!(buf.nothing_drawn_in(Rect::new(8, 16, 8, 16)));
    for wider in [
        Rect::new(7, 16, 9, 16),
        Rect::new(8, 16, 9, 16),
        Rect::new(8, 15, 8, 17),
        Rect::new(8, 16, 8, 17),
    ] {
        assert!(!buf.nothing_drawn_in(wider), "{wider:?}");
    }
}
