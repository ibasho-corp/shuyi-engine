use super::*;
use crate::frame::color::tests::engine_palette;
use crate::frame::console::{ConsoleSpec, TextSize};
use crate::frame::glyph_buffer::{Cell, Item, Layer};
use crate::frame::text::test_font;
use crate::text::Label;
use crate::toy::ToyCtx;
use crate::widgets::menu::SuffixKind;
use shuyi_assets::font::{FontId, FontTable};

/// The toy's context in the engine's test palette, with the tests' font
/// (`A`, `V` and `B` 4 × 6 pixels, 5 apart, `A` then `V` kerned 1
/// closer, the space 2, lines 8 apart), and the font's id.
fn ctx() -> (ToyCtx, FontId) {
    let mut ctx = crate::toy::ctx();
    ctx.palette = engine_palette();
    let (fonts, id) = test_font::fonts();
    ctx.game.fonts = fonts;
    (ctx, id)
}

fn item(label: &str, enabled: bool, focused: bool) -> MenuItemView {
    let mut item = MenuItemView::new(Label::Text(label.into()));
    item.enabled = enabled;
    item.focused = focused;
    item
}

fn size_of(view: &MenuView) -> (i32, i32) {
    let (ctx, id) = ctx();
    size(&ctx, view, &TextStyle::new(id))
}

/// `view` painted at (4, 4) on a blank buffer of 8 × 4 cells: 64 × 64
/// pixels.
fn painted(view: &MenuView) -> (GlyphBuffer, ToyCtx) {
    let (ctx, id) = ctx();
    let background = ctx.palette.engine(EngineColor::Background);
    let mut buf = GlyphBuffer::new(8, 4, Cell::new(' ', background, background));
    paint(&ctx, view, &mut buf, (4, 4), &TextStyle::new(id));
    (buf, ctx)
}

#[test]
fn the_box_is_the_widest_label_and_suffix_with_4_pixels_round() {
    // "AVB" is 14 pixels (`A` then `V` kerned), "AB" 10.
    let view = MenuView::new(vec![item("AB", true, true), item("AVB", false, false)]);
    assert_eq!(size_of(&view), (14 + 8, 2 * 8 + 8));
    // A suffix counts, 4 pixels after its label: 10 + 4 + 5.
    let mut with = item("AB", true, true);
    with.suffix = Some(("B".to_owned(), SuffixKind::Warning));
    assert_eq!(size_of(&MenuView::new(vec![with])), (19 + 8, 8 + 8));
    assert_eq!(size_of(&MenuView::new(vec![])), (8, 8));
}

#[test]
fn a_note_adds_a_line_and_counts_for_the_width_wherever_the_focus_is() {
    // "AVB AVB" is 30 pixels: 14, a space of 2, 14.
    let mut a = item("AB", true, false);
    a.note = Some("AVB AVB".to_owned());
    let view = MenuView::new(vec![a, item("B", true, true)]);
    assert_eq!(size_of(&view), (30 + 8, 3 * 8 + 8));
}

#[test]
fn a_scrolled_menu_is_as_tall_as_the_items_it_shows() {
    let items: Vec<_> = (0..5).map(|i| item("AB", true, i == 2)).collect();
    let mut view = MenuView::new(items);
    let whole = size_of(&view);
    (view.first_shown, view.shown) = (1, 3);
    assert_eq!(size_of(&view), (whole.0, 3 * 8 + 8));
    // It keeps its size as it scrolls on.
    view.first_shown = 2;
    assert_eq!(size_of(&view), (whole.0, 3 * 8 + 8));
}

#[test]
fn a_font_the_table_lacks_has_no_size_and_draws_nothing() {
    let (mut ctx, id) = ctx();
    ctx.game.fonts = FontTable::new();
    let view = MenuView::new(vec![item("AB", true, true)]);
    let style = TextStyle::new(id);
    assert_eq!(size(&ctx, &view, &style), (0, 0));
    let black = Rgb::new(0, 0, 0);
    let mut buf = GlyphBuffer::new(8, 4, Cell::new(' ', black, black));
    let before = buf.clone();
    paint(&ctx, &view, &mut buf, (0, 0), &style);
    assert_eq!(buf, before);
}

#[test]
fn the_look_focused_disabled_with_a_suffix_and_a_note() {
    let mut warned = item("AVB", false, false);
    warned.suffix = Some(("B".to_owned(), SuffixKind::Warning));
    let mut focused = item("AB", true, true);
    focused.note = Some("jA".to_owned());
    focused.suffix = Some(("V".to_owned(), SuffixKind::Aside));
    let view = MenuView::new(vec![item("BAB", true, false), warned, focused]);
    let (buf, ctx) = painted(&view);
    insta::assert_snapshot!(buf.to_snapshot(&ctx.palette));
}

#[test]
fn the_look_of_a_focused_disabled_item_and_a_scrolled_menu() {
    let mut items: Vec<_> = (0..5).map(|i| item("AB", i != 2, i == 2)).collect();
    items[3] = item("VA", true, false);
    let mut view = MenuView::new(items);
    (view.first_shown, view.shown) = (1, 3);
    let (buf, ctx) = painted(&view);
    let bars: Vec<_> = buf.overlays().iter().map(|o| o.rect).collect();
    // The box, the muted bar on the second row shown, and a mark at the
    // top and the bottom.
    assert_eq!(
        bars,
        [
            Rect::new(4, 4, 18, 32),
            Rect::new(4, 16, 18, 8),
            Rect::new(4, 4, 18, 2),
            Rect::new(4, 34, 18, 2),
        ]
    );
    assert_eq!(
        buf.overlays()[1].color,
        ctx.palette.engine(EngineColor::Border)
    );
    insta::assert_snapshot!(buf.to_snapshot(&ctx.palette));
}

#[test]
fn a_rows_pixel_hits_its_item_and_the_box_the_area() {
    let mut view = MenuView::new((0..4).map(|i| item("AB", true, i == 1)).collect());
    (view.first_shown, view.shown) = (1, 2);
    view.widget = crate::frame::hit::WidgetKey(7);
    let (buf, _) = painted(&view);
    // Rows from y = 8, 8 pixels each: item 1, then item 2.
    let at = |x, y| buf.hit_at(x, y).map(|h| (h.widget, h.item));
    assert_eq!(at(6, 9), Some((view.widget, 1)));
    assert_eq!(at(20, 23), Some((view.widget, 2)));
    // The padding is the box's, and past it nothing.
    assert_eq!(at(5, 5), Some((view.widget, Hit::AREA)));
    assert_eq!(at(3, 3), None);
}

#[test]
fn a_suffix_keeps_its_colour_except_on_the_focus_bar() {
    let mut broken = item("A", false, false);
    broken.suffix = Some(("B".to_owned(), SuffixKind::Warning));
    let mut worn = item("A", true, true);
    worn.suffix = Some(("B".to_owned(), SuffixKind::Warning));
    let (buf, ctx) = painted(&MenuView::new(vec![broken, worn]));
    let colors: Vec<_> = buf.texts().iter().map(|r| r.style.color).collect();
    let c = |e| Some(ctx.palette.engine(e));
    assert_eq!(
        colors,
        [
            c(EngineColor::TextDim),
            c(EngineColor::Warning),
            c(EngineColor::Panel),
            c(EngineColor::Panel),
        ]
    );
    // The suffix is 4 pixels after its label: `A` is 5 wide, at x = 8.
    assert_eq!(buf.texts()[1].rect.x, 8 + 5 + 4);
}

#[test]
fn every_bar_is_drawn_before_every_run_so_none_covers_a_shadow() {
    use crate::frame::glyph_buffer::Item;
    use crate::frame::text::Shadow;
    // A shadow 3 pixels down reaches past its row, into the next row's
    // focus bar and the bottom bar.
    let (ctx, id) = ctx();
    let mut style = TextStyle::new(id);
    style.shadow = Some(Shadow::new(Rgb::new(0, 0, 0), 1, 3));
    let mut view = MenuView::new(vec![
        item("j", true, false),
        item("A", true, true),
        item("B", true, false),
    ]);
    (view.first_shown, view.shown) = (0, 2);
    let background = ctx.palette.engine(EngineColor::Background);
    let mut buf = GlyphBuffer::new(8, 4, Cell::new(' ', background, background));
    paint(&ctx, &view, &mut buf, (0, 0), &style);
    let kinds: Vec<bool> = buf
        .items()
        .iter()
        .map(|i| matches!(i, Item::Rect(_)))
        .collect();
    let first_run = kinds.iter().position(|is_rect| !is_rect).unwrap();
    // The panel, the focus bar and the bottom bar, then only glyphs.
    assert_eq!(first_run, 3);
    assert!(kinds[first_run..].iter().all(|is_rect| !is_rect));
}

#[test]
fn the_games_panel_frame_is_laid_over_the_box_before_the_bars_and_runs() {
    let (mut ctx, id) = ctx();
    let frame = ctx.game.whole_card_frame(2, 1).with_outset(1);
    ctx.game.frames.insert("panel".into(), frame);
    let view = MenuView::new(vec![item("AB", true, true), item("AVB", true, false)]);
    let background = ctx.palette.engine(EngineColor::Background);
    let mut buf = GlyphBuffer::new(8, 4, Cell::new(' ', background, background));
    let style = TextStyle::new(id);
    paint(&ctx, &view, &mut buf, (4, 4), &style);
    // The box is 22 by 24 at (4, 4); the frame one pixel past it, in the
    // style's layer, its middle stretched over the box.
    let card = ctx.game.card();
    let sprites: Vec<_> = buf
        .sprites()
        .into_iter()
        .filter(|s| s.image == card)
        .collect();
    assert_eq!(sprites.len(), 9, "{sprites:?}");
    assert!(sprites.iter().all(|s| s.layer == Layer::Over));
    assert_eq!(sprites[0].dest, Rect::new(3, 3, 2, 2));
    assert_eq!(sprites[8].dest, Rect::new(25, 27, 2, 2));
    // Drawn after the panel's rectangle and before the focus bar.
    let kinds: Vec<&str> = buf
        .items()
        .iter()
        .filter_map(|item| match item {
            Item::Rect(_) => Some("overlay"),
            Item::Sprite(s) if s.image == card => Some("sprite"),
            _ => None,
        })
        .collect();
    let first_sprite = kinds.iter().position(|k| *k == "sprite").unwrap();
    assert_eq!(kinds[..first_sprite], ["overlay"]);
    assert_eq!(
        kinds[first_sprite + 9],
        "overlay",
        "the bar after the frame"
    );
}

#[test]
fn at_a_bigger_text_size_the_text_grows_and_the_margin_stays() {
    let mut first = item("AB", true, true);
    first.suffix = Some(("A".to_owned(), SuffixKind::Aside));
    let view = MenuView::new(vec![first, item("A", true, false)]);
    let (small, _) = painted(&view);
    let (w, h) = size_of(&view);
    let (mut ctx, id) = ctx();
    ctx.game.text_sizes = vec![TextSize::new("toy.size.large", 2)];
    ctx.use_text_size(ConsoleSpec::text(40, 20));
    let style = TextStyle::new(id);
    let big = size(&ctx, &view, &style);
    assert_eq!(
        big,
        (2 * (w - 3 * PAD) + 3 * PAD, 2 * (h - 2 * PAD) + 2 * PAD)
    );
    let black = Rgb::new(0, 0, 0);
    let mut buf = GlyphBuffer::with_spec(ctx.console, Cell::new(' ', black, black))
        .with_glyph_scale(ctx.glyph_scale());
    paint(&ctx, &view, &mut buf, (8, 16), &style);
    assert_eq!(buf.texts().len(), small.texts().len());
    assert!(buf.texts().iter().all(|run| !run.cut));
    // The second row is a line of 16 below the first.
    let tops: Vec<i32> = buf.texts().iter().map(|run| run.rect.y).collect();
    assert_eq!(tops, [20, 20, 36]);
}

#[test]
fn rows_drawn_from_a_taller_fallback_are_as_high_as_it_needs_on_one_baseline() {
    let (mut ctx, _) = ctx();
    let (fonts, id) = test_font::fonts_falling_back(false);
    ctx.game.fonts = fonts;
    let style = TextStyle::new(id);
    // A label, a suffix or a note from the accents makes every row 12 high.
    let plain = || vec![item("A", true, true), item("A", true, false)];
    let height = |items| size(&ctx, &MenuView::new(items), &style).1;
    assert_eq!(height(plain()), 2 * 8 + 8);
    let mut items = plain();
    items[1].suffix = Some(("é".to_owned(), SuffixKind::Aside));
    assert_eq!(height(items.clone()), 2 * 12 + 8);
    let mut noted = plain();
    noted[1].note = Some("é".to_owned());
    assert_eq!(height(noted), 3 * 12 + 8);
    // `A`, 6 high, and `é`, 7, have their feet 9 pixels into their row.
    items[0].note = Some("A".to_owned());
    let mut buf = GlyphBuffer::new(8, 4, Cell::new(' ', Rgb::new(0, 0, 0), Rgb::new(0, 0, 0)));
    paint(&ctx, &MenuView::new(items), &mut buf, (0, 0), &style);
    let feet: Vec<i32> = buf.sprites().iter().map(|s| s.dest.y + s.dest.h).collect();
    assert_eq!(feet, [4 + 9, 4 + 12 + 9, 4 + 12 + 9, 4 + 24 + 9]);
}

#[test]
fn an_inactive_menu_has_no_bar_and_no_note_in_the_same_box() {
    let mut first = item("A", true, true);
    first.suffix = Some(("B".to_owned(), SuffixKind::Warning));
    first.note = Some("V".to_owned());
    let mut view = MenuView::new(vec![first, item("V", false, false)]);
    let size = size_of(&view);
    view.active = false;
    assert_eq!(size_of(&view), size);
    let (buf, ctx) = painted(&view);
    let mut plain = view.clone();
    plain.active = true;
    plain.items[0].focused = false;
    let (expected, _) = painted(&plain);
    assert_eq!(buf, expected);
    insta::assert_snapshot!(buf.to_snapshot(&ctx.palette));
}
