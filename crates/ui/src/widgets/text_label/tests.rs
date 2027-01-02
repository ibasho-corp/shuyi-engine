use super::*;
use crate::frame::color::Rgb;
use crate::frame::glyph_buffer::Cell;
use crate::frame::text::{Shadow, test_font};
use crate::prelude::*;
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

#[test]
fn a_shadow_up_and_left_moves_the_glyphs_down_and_right() {
    let black = Rgb::new(0, 0, 0);
    // An outline, a shadow 1 left and 2 up: the glyphs start 2 right and 3
    // down in the rect, and need 8 + 3 + 1 pixels down.
    let style = |s: &mut TextStyle| {
        s.outline = Some(black);
        s.shadow = Some(Shadow::new(black, -1, -2));
    };
    let buf = painted("A", Rect::new(20, 10, 30, 12), style);
    let glyph = buf.sprites().last().map(|s| s.dest);
    assert_eq!(glyph, Some(Rect::new(22, 13, 4, 6)));
    assert!(!buf.texts()[0].cut);
    let short = painted("A", Rect::new(20, 10, 30, 11), style);
    assert_eq!(short.texts(), []);
}

#[test]
fn a_shadow_further_down_needs_its_rows() {
    let black = Rgb::new(0, 0, 0);
    let style = |s: &mut TextStyle| {
        s.outline = Some(black);
        s.shadow = Some(Shadow::new(black, 0, 2));
    };
    // A line of 8, the outline's row above and below, and 2 more below.
    assert_eq!(painted("A", Rect::new(0, 0, 30, 11), style).texts(), []);
    let buf = painted("A", Rect::new(0, 0, 30, 12), style);
    assert!(!buf.texts()[0].cut);
}

#[test]
fn a_rect_the_outline_leaves_no_width_in_draws_nothing() {
    let outlined = |s: &mut TextStyle| s.outline = Some(Rgb::new(0, 0, 0));
    let buf = painted("A", Rect::new(0, 0, 2, 30), outlined);
    assert_eq!(buf.sprites(), []);
    assert_eq!(buf.texts(), []);
}

#[test]
fn a_font_of_no_line_height_keeps_the_styles_lines() {
    let mut ctx = crate::toy::ctx();
    let mut font = test_font::font();
    font.line_height = 0;
    let mut fonts = shuyi_assets::font::FontTable::new();
    let id = fonts
        .insert(test_font::ID, font, &test_font::images())
        .unwrap();
    ctx.game.fonts = fonts;
    let mut buf = buf();
    let label = TextLabel::new(Label::Text("AB".into()), TextStyle::new(id));
    assert!(
        label
            .paint(&ctx, &mut buf, Rect::new(0, 0, 80, 8))
            .is_some()
    );
    assert_eq!(buf.sprites().len(), 2);
    // An outline that leaves it no height draws nothing still.
    let mut outlined = label.clone();
    outlined.style.outline = Some(Rgb::new(0, 0, 0));
    let mut flat = super::tests::buf();
    assert_eq!(
        outlined.paint(&ctx, &mut flat, Rect::new(0, 0, 80, 2)),
        None
    );
}

#[test]
fn a_shadow_to_the_right_takes_its_columns() {
    let black = Rgb::new(0, 0, 0);
    let style = |s: &mut TextStyle| {
        s.outline = Some(black);
        s.shadow = Some(Shadow::new(black, 2, 0));
    };
    // "AV" is 9 pixels, the outline a column each side and the shadow 2
    // more right: 13 holds it on one line, 12 wraps its `V` to a second
    // line, which 11 pixels down can't hold.
    let fits = painted("AV", Rect::new(0, 0, 13, 11), style);
    assert!(!fits.texts()[0].cut);
    let narrow = painted("AV", Rect::new(0, 0, 12, 11), style);
    assert!(narrow.texts()[0].cut);
}

#[test]
fn the_room_an_outline_and_a_shadow_take_grows_with_the_text() {
    let (_, id) = ctx();
    let mut style = TextStyle::new(id);
    style.outline = Some(Rgb::new(9, 9, 9));
    let room = |(dx, dy), px| {
        let mut style = style;
        style.shadow = Some(Shadow::new(Rgb::new(9, 9, 9), dx, dy));
        inside(Rect::new(10, 20, 40, 40), &style, px)
    };
    assert_eq!(room((3, 2), 1), Some(Rect::new(11, 21, 35, 36)));
    assert_eq!(room((3, 2), 2), Some(Rect::new(12, 22, 30, 32)));
    assert_eq!(room((-3, -2), 2), Some(Rect::new(18, 26, 30, 32)));
}

#[test]
fn at_a_bigger_text_size_fewer_lines_fit_and_the_outline_takes_more_room() {
    let (ctx, id) = ctx();
    let mut style = TextStyle::new(id);
    style.outline = Some(Rgb::new(9, 9, 9));
    style.shadow = Some(Shadow::new(Rgb::new(9, 9, 9), 3, 0));
    let label = TextLabel::new(Label::Text("A A".into()), style);
    let mut buf = buf().with_glyph_scale(2);
    // An `A` is 8 pixels of a pen of 10, and 10 more go to the outline and
    // the shadow: each in a line of its own, 16 high, so 36 hold two.
    let run = label.paint(&ctx, &mut buf, Rect::new(4, 2, 20, 36));
    let run = &buf.texts()[run.unwrap().index()];
    assert!(!run.cut);
    assert_eq!(run.rect, Rect::new(4, 2, 20, 36));
    // A row of pixels less holds one.
    let run = label.paint(&ctx, &mut buf, Rect::new(4, 2, 20, 35));
    assert!(buf.texts()[run.unwrap().index()].cut);
}

/// `label` measured as a widget in a room of `(w, h)` pixels.
fn measured(ctx: &ToyCtx, label: &TextLabel, (w, h): (i32, i32)) -> (i32, i32) {
    let size = Widget::measure(label, ctx, Size { w, h });
    (size.w, size.h)
}

#[test]
fn it_measures_what_it_covers_in_the_room() {
    let (ctx, id) = ctx();
    let label = TextLabel::new(Label::Text("AB AB AB".into()), TextStyle::new(id));
    // "AB" is 10 pixels, "AB AB" 22 and the whole 34, on lines of 8.
    assert_eq!(measured(&ctx, &label, (80, 64)), (34, 8));
    assert_eq!(measured(&ctx, &label, (33, 64)), (22, 16));
    assert_eq!(measured(&ctx, &label, (10, 64)), (10, 24));
    // Cut to the lines that fit, one at the least.
    assert_eq!(measured(&ctx, &label, (10, 23)), (10, 16));
    assert_eq!(measured(&ctx, &label, (10, 3)), (10, 8));
    // Its outline's rows count too: 16 of glyphs and 2.
    let mut outlined = label.clone();
    outlined.style.outline = Some(Rgb::new(0, 0, 0));
    assert_eq!(measured(&ctx, &outlined, (12, 18)), (12, 18));
    assert_eq!(measured(&ctx, &outlined, (12, 17)), (12, 10));
    // In the player's language.
    let key = TextLabel::new(Label::key("layout_picker.legend.move"), label.style);
    let words = TextLabel::new(Label::Text("move".into()), label.style);
    let room = (80, 64);
    assert_eq!(measured(&ctx, &key, room), measured(&ctx, &words, room));
    // Nothing to show takes nothing.
    let none = TextLabel::new(Label::Text(String::new()), label.style);
    assert_eq!(measured(&ctx, &none, room), (0, 0));
    let mut bare = ctx;
    bare.game.fonts = shuyi_assets::font::FontTable::new();
    assert_eq!(measured(&bare, &label, room), (0, 0));
}

/// At a bigger text size it measures as many times the room, and that is
/// the least that shows it whole there.
#[test]
fn it_measures_at_the_players_text_size() {
    let (small, id) = ctx();
    let (mut large, _) = ctx();
    large.game = large.game.with_two_text_sizes();
    large.preview_settings(|s| s.text_size = 1);
    large.use_text_size(large.game.console());
    assert_eq!((small.glyph_scale(), large.glyph_scale()), (1, 2));
    // Three lines of 16 in a room a pixel too short: cut to two.
    let lines = TextLabel::new(Label::Text("AB AB AB".into()), TextStyle::new(id));
    assert_eq!(measured(&large, &lines, (20, 48)), (20, 48));
    assert_eq!(measured(&large, &lines, (20, 47)), (20, 32));
    let black = Rgb::new(0, 0, 0);
    let mut label = TextLabel::new(Label::Text("AB AV A".into()), TextStyle::new(id));
    label.style.outline = Some(black);
    for (dx, dy) in [(0, 0), (2, 3), (-3, -2)] {
        label.style.shadow = Some(Shadow::new(black, dx, dy));
        for wide in [40, 20] {
            let (w, h) = measured(&small, &label, (wide, 32));
            let (w, h) = (2 * w, 2 * h);
            assert_eq!(measured(&large, &label, (2 * wide, 64)), (w, h));
            let cut = |h| {
                let mut buf = GlyphBuffer::new(20, 8, Cell::new(' ', black, black));
                buf = buf.with_glyph_scale(large.glyph_scale());
                let paint = PaintCtx::new(&large, Rect::new(5, 5, w, h));
                Widget::paint(&label, &paint, &mut buf);
                buf.texts().first().is_none_or(|run| run.cut)
            };
            assert_eq!((cut(h), cut(h - 1)), (false, true), "{dx} {dy} {wide}");
        }
    }
}

/// Painted in the size it measures, it shows whole, whatever its outline,
/// its shadow and the width it wraps at; a pixel less cuts it.
#[test]
fn the_size_it_measures_is_the_least_that_shows_it_whole() {
    let (ctx, id) = ctx();
    let black = Rgb::new(0, 0, 0);
    let mut label = TextLabel::new(Label::Text("AB AV A".into()), TextStyle::new(id));
    for outline in [None, Some(black)] {
        for (dx, dy) in [(0, 0), (2, 3), (-3, -2), (1, -4)] {
            label.style.outline = outline;
            label.style.shadow = Some(Shadow::new(black, dx, dy));
            for wide in [80, 34, 20] {
                let (w, h) = measured(&ctx, &label, (wide, 64));
                assert!(w <= wide, "{w} in {wide}");
                let cut = |w, h| {
                    let mut buf = buf();
                    let paint = PaintCtx::new(&ctx, Rect::new(5, 5, w, h));
                    Widget::paint(&label, &paint, &mut buf);
                    buf.texts().first().is_none_or(|run| run.cut)
                };
                let case = (outline, dx, dy, wide);
                assert!(!cut(w, h), "{case:?}");
                assert!(cut(w, h - 1), "{case:?}");
            }
        }
    }
}

#[test]
fn it_uses_no_input() {
    let (mut ctx, id) = ctx();
    let mut label = TextLabel::new(Label::Text("AB".into()), TextStyle::new(id));
    let widget: &mut dyn Widget<crate::toy::Toy> = &mut label;
    assert_eq!(widget.kind(), "text_label");
    assert_eq!(widget.keeps(), []);
    let input = WidgetInput::new(Some(crate::toy::Action::Confirm), None);
    assert_eq!(widget.handle(&mut ctx, &input), Handled::Unused);
}

#[test]
fn a_label_drawn_from_a_taller_fallback_keeps_the_lines_that_fit() {
    let (mut ctx, _) = ctx();
    let (fonts, id) = test_font::fonts_falling_back(false);
    ctx.game.fonts = fonts;
    // Lines of 12 pixels: 23 hold one, where the font's own 8 would two.
    let label = |text: &str| TextLabel::new(Label::Text(text.into()), TextStyle::new(id));
    let mut buf = buf();
    let run = label("é\né")
        .paint(&ctx, &mut buf, Rect::new(0, 0, 40, 23))
        .unwrap();
    assert!(buf.texts()[run.index()].cut);
    assert_eq!(buf.sprites().len(), 1);
    let room = |h| Size { w: 40, h };
    assert_eq!(label("é\né").measure(&ctx, room(23)).h, 12);
    assert_eq!(label("é\né").measure(&ctx, room(24)).h, 24);
    assert_eq!(label("A\nA").measure(&ctx, room(23)).h, 16);
}
