use super::*;
use crate::frame::color::Rgb;
use crate::frame::glyph_buffer::Cell;
use crate::frame::text::{Shadow, test_font};
use crate::toy::ToyCtx;
use shuyi_assets::font::FontId;

/// The toy's context with the tests' font, and the font's id.
fn ctx() -> (ToyCtx, FontId) {
    let mut ctx = crate::toy::ctx();
    let (fonts, id) = test_font::fonts();
    ctx.game.fonts = fonts;
    (ctx, id)
}

/// A blank buffer of 10 × 4 cells: 80 × 64 pixels.
fn buf() -> GlyphBuffer {
    let black = Rgb::new(0, 0, 0);
    GlyphBuffer::new(10, 4, Cell::new(' ', black, black))
}

/// `text` as a label in the tests' font, painted in `rect`: the buffer.
fn painted(text: &str, rect: PxRect, edit: impl Fn(&mut TextStyle)) -> GlyphBuffer {
    let (ctx, id) = ctx();
    let mut style = TextStyle::new(id);
    edit(&mut style);
    let mut buf = buf();
    TextLabel::new(Label::Text(text.into()), style).paint(&ctx, &mut buf, rect);
    buf
}

#[test]
fn a_key_is_drawn_in_the_players_language() {
    let (ctx, id) = ctx();
    let label = TextLabel::new(Label::key("layout_picker.legend.move"), TextStyle::new(id));
    let mut buf = buf();
    let run = label
        .paint(&ctx, &mut buf, Rect::new(0, 0, 80, 16))
        .unwrap();
    let drawn = &buf.texts()[run.index()];
    // The toy's English for the key.
    assert_eq!(drawn.text, "move");
}

#[test]
fn a_rect_too_short_for_its_lines_keeps_those_that_fit() {
    // "AB" is 10 pixels and "AB AB" 22: in 12 the text is three lines, and
    // 20 pixels hold two of 8.
    let buf = painted("AB AB AB", Rect::new(4, 2, 12, 20), |_| ());
    let run = &buf.texts()[0];
    assert!(run.cut);
    assert_eq!(run.rect, Rect::new(4, 2, 10, 16));
    let tops: Vec<i32> = buf.sprites().iter().map(|s| s.dest.y).collect();
    assert_eq!(tops, [2, 2, 10, 10]);
    // The style's own limit, if smaller, is kept.
    let one = painted("AB AB AB", Rect::new(4, 2, 12, 20), |s| {
        s.max_lines = Some(1);
    });
    assert_eq!(one.sprites().len(), 2);
}

#[test]
fn a_glyph_wider_than_the_rect_is_cut_at_its_edge() {
    // `A` is 4 pixels wide; the rect 3.
    let buf = painted("A", Rect::new(10, 4, 3, 8), |_| ());
    let sprites = buf.sprites();
    assert_eq!(sprites.len(), 1);
    assert_eq!(sprites[0].dest, Rect::new(10, 4, 4, 6));
    assert_eq!(sprites[0].clip, Rect::new(10, 4, 3, 6));
    assert!(buf.texts()[0].cut);
}

#[test]
fn a_font_the_table_lacks_draws_nothing() {
    let (mut ctx, id) = ctx();
    ctx.game.fonts = shuyi_assets::font::FontTable::new();
    let mut buf = buf();
    let label = TextLabel::new(Label::Text("AB".into()), TextStyle::new(id));
    assert_eq!(label.paint(&ctx, &mut buf, Rect::new(0, 0, 80, 64)), None);
    assert_eq!(buf.sprites(), []);
    assert_eq!(buf.texts(), []);
}

#[test]
fn a_rect_too_small_for_a_line_draws_nothing() {
    let buf = painted("AB", Rect::new(0, 0, 80, 7), |_| ());
    assert_eq!(buf.sprites(), []);
    assert_eq!(buf.texts(), []);
}

#[test]
fn an_outline_and_a_shadow_are_drawn_inside_the_rect() {
    let black = Rgb::new(0, 0, 0);
    let style = |s: &mut TextStyle| {
        s.outline = Some(black);
        s.shadow = Some(Shadow::new(black, 1, 1));
    };
    // A line of 8, an outline round it and a shadow below: 11 pixels.
    let rect = Rect::new(20, 10, 30, 11);
    let buf = painted("AV", rect, style);
    let run = &buf.texts()[0];
    assert!(!run.cut);
    assert!(
        rect.intersect(&run.rect) == Some(run.rect),
        "{:?}",
        run.rect
    );
    // The glyphs start a pixel in, past the outline.
    let glyph = buf.sprites().last().map(|s| s.dest);
    assert_eq!(glyph, Some(Rect::new(25, 11, 4, 6)));
    // A pixel shorter, and nothing fits.
    let short = painted("AV", Rect::new(20, 10, 30, 10), style);
    assert_eq!(short.texts(), []);
}
