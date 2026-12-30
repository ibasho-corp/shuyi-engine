//! A window of one frame copied into another
//! ([`GlyphBuffer::blit_window`]): what comes along, moved and clipped,
//! and what stays.

use super::*;
use proptest::prelude::*;

const INK: Rgb = Rgb::new(200, 0, 0);
const PAPER: Rgb = Rgb::new(0, 0, 200);

fn buf(w: u16, h: u16) -> GlyphBuffer {
    GlyphBuffer::new(w, h, Cell::new(' ', INK, PAPER))
}

/// 4 by 3 cells `abcd` / `efgh` / `ijkl`, with an overlay, a hit, two
/// styles and the caret.
fn letters() -> GlyphBuffer {
    let mut b = buf(4, 3);
    for (y, row) in (0..).zip(["abcd", "efgh", "ijkl"]) {
        b.print(0, y, row, INK, PAPER);
    }
    // From the middle of `a` to the middle of `c`, over the first two rows.
    let wide = Rect::new(4, 0, 16, 32);
    b.add_overlay(Overlay::new(wide, INK, Layer::Over));
    b.hit(wide, WidgetKey(3), 5);
    b.set_glyph_style(1, 1, GlyphStyle::new(1, 0, true));
    b.set_glyph_style(3, 2, GlyphStyle::new(2, 0, true));
    b.set_text_caret(2, 1);
    b
}

fn rows(b: &GlyphBuffer) -> Vec<String> {
    let glyph = |x, y| b.get(x, y).map_or('?', |c| c.glyph);
    let row = |y| (0..i32::from(b.width())).map(|x| glyph(x, y)).collect();
    (0..i32::from(b.height())).map(row).collect()
}

#[test]
fn a_window_brings_its_cells_items_hits_styles_and_caret() {
    let mut b = buf(6, 4);
    b.hit(Rect::new(0, 0, 48, 64), WidgetKey(0), 0);
    // `bc` / `fg`, to the cell (3, 2).
    b.blit_window(&letters(), Rect::new(1, 0, 2, 2), 3, 2);
    assert_eq!(rows(&b), ["      ", "      ", "   bc ", "   fg "]);
    // The overlay's part in the window: from `b`'s left to half of `c`.
    let part = Rect::new(24, 32, 12, 32);
    assert_eq!(b.overlays(), [Overlay::new(part, INK, Layer::Over)]);
    // Its hit is over the one already here, and stops with the window.
    assert_eq!(b.hits().len(), 2);
    assert_eq!(b.hits()[1], Hit::new(part, WidgetKey(3), 5));
    let styles: Vec<_> = b.glyph_styles().collect();
    assert_eq!(styles, [(3, 3, GlyphStyle::new(1, 0, true))]);
    assert_eq!(b.text_caret(), Some((4, 3)));
}

#[test]
fn a_caret_out_of_the_window_or_of_the_frame_stays_behind() {
    let mut b = buf(6, 4);
    b.set_text_caret(5, 0);
    b.blit_window(&letters(), Rect::new(0, 0, 2, 2), 0, 0);
    b.blit_window(&letters(), Rect::new(0, 0, 4, 3), 4, 0);
    assert_eq!(b.text_caret(), Some((5, 0)));
}

#[test]
fn a_window_past_the_source_leaves_the_rest_as_it_was() {
    let mut b = buf(4, 3);
    b.fill_rect(b.bounds(), Cell::new('.', INK, PAPER));
    // Only `a` is in the source: at the window's far corner.
    b.blit_window(&letters(), Rect::new(-2, -1, 3, 2), 1, 1);
    assert_eq!(rows(&b), ["....", "....", "...a"]);
    let before = b.clone();
    let all = Rect::new(0, 0, 4, 3);
    b.blit_window(&letters(), Rect::new(4, 0, 2, 2), 0, 0);
    b.blit_window(&letters(), Rect::new(0, 0, 0, 2), 0, 0);
    b.blit_window(&letters(), all, i32::MAX, i32::MIN);
    b.blit_window(&letters(), all, i32::MIN, i32::MAX);
    assert_eq!(b, before);
}

#[test]
fn a_wide_character_the_window_cuts_is_a_space() {
    let wide = |w| buf(w, 2).with_widths(CellWidths::wide(['あ']));
    let mut source = wide(6);
    source.print(0, 1, "あああ", INK, PAPER);
    let mut b = wide(6);
    // From the second half of the first to the first half of the last.
    b.blit_window(&source, Rect::new(1, 1, 4, 1), 1, 0);
    assert_eq!(rows(&b)[0], format!("  あ{CONTINUATION}  "));
    // One cut in the window's second row only, where no other cell of the
    // source is a second half.
    let mut source = buf(6, 3).with_widths(CellWidths::wide(['あ']));
    source.print(0, 2, "abcあ", INK, PAPER);
    let mut b = wide(4);
    b.blit_window(&source, Rect::new(1, 1, 3, 2), 0, 0);
    assert_eq!(rows(&b), ["    ", "bc  "]);
}

#[test]
fn a_window_from_a_lower_row_moves_its_hits_and_caret_up() {
    let mut b = buf(6, 4);
    // `fg` / `jk`, to the cell (3, 2).
    b.blit_window(&letters(), Rect::new(1, 1, 2, 2), 3, 2);
    let hit = Rect::new(24, 32, 12, 16);
    assert_eq!(b.hits(), [Hit::new(hit, WidgetKey(3), 5)]);
    assert_eq!(b.text_caret(), Some((4, 2)));
}

proptest! {
    /// A window is what a copy of the whole shows inside it.
    #[test]
    fn a_window_shows_what_the_whole_would_there(
        x in -2i32..6, y in -2i32..5, w in 0i32..6, h in 0i32..5,
        to_x in -4i32..8, to_y in -4i32..6,
    ) {
        let source = letters();
        let blank = buf(7, 5);
        let mut window = blank.clone();
        window.blit_window(&source, Rect::new(x, y, w, h), to_x, to_y);
        let mut whole = buf(7, 5);
        whole.blit(&source, to_x - x, to_y - y);
        let shown = Rect::new(to_x, to_y, w, h);
        for (cx, cy) in (0..5).flat_map(|cy| (0..7).map(move |cx| (cx, cy))) {
            if shown.contains(cx, cy) {
                prop_assert_eq!(window.get(cx, cy), whole.get(cx, cy));
                prop_assert_eq!(window.glyph_style(cx, cy), whole.glyph_style(cx, cy));
            } else {
                prop_assert_eq!(window.get(cx, cy), blank.get(cx, cy));
            }
        }
        let px = Rect::new(to_x * 8, to_y * 16, w * 8, h * 16);
        let inside = whole.overlays().into_iter().filter_map(|o| o.rect.intersect(&px));
        let got = window.overlays().into_iter().map(|o| o.rect);
        prop_assert!(got.eq(inside));
    }
}
