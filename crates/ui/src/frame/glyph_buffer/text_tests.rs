//! Text runs in the frame: their records, their snapshot line, and what
//! cutting and copying a frame do to them.
use insta::assert_snapshot;

use super::*;
use crate::frame::color::tests::engine_palette;
use crate::frame::text::test_font::{self, face, face_falling_back, fonts};
use crate::frame::text::{Shadow, TextAlign, TextStyle};

/// The palette's `highlight`, `background` (black) and `panel`.
const HIGHLIGHT: Rgb = Rgb::new(250, 210, 90);
const BLACK: Rgb = Rgb::new(0, 0, 0);
const PANEL: Rgb = Rgb::new(20, 24, 40);

/// A blank 8 × 4-cell buffer: 64 × 64 pixels.
fn buffer() -> GlyphBuffer {
    GlyphBuffer::new(8, 4, Cell::new(' ', HIGHLIGHT, PANEL))
}

/// The test font's style, in `highlight`, with `edit` applied.
fn style(edit: impl FnOnce(&mut TextStyle)) -> TextStyle {
    let mut style = TextStyle::new(fonts().1);
    style.color = Some(HIGHLIGHT);
    edit(&mut style);
    style
}

/// The style of the snapshot's run: outlined and shadowed, centred.
fn outlined() -> TextStyle {
    style(|s| {
        s.outline = Some(BLACK);
        s.shadow = Some(Shadow::new(BLACK, 1, 1));
        s.align = TextAlign::Center;
    })
}

/// The overlays section of `buf`'s snapshot.
fn overlays(buf: &GlyphBuffer) -> String {
    let snapshot = buf.to_snapshot(&engine_palette());
    snapshot
        .split_once("--- overlays ---\n")
        .map_or_else(String::new, |(_, items)| items.to_owned())
}

/// The run each sprite of `buf` is tagged with, in drawing order.
fn tags(buf: &GlyphBuffer) -> Vec<Option<usize>> {
    buf.sprites()
        .iter()
        .map(|s| s.text.map(TextRunId::index))
        .collect()
}

#[test]
fn a_run_is_its_sprites_and_one_record() {
    let mut buf = buffer();
    let run = buf.add_text(&face(), "AV", (10, 20), &outlined()).unwrap();
    assert_eq!(run.index(), 0);
    let [drawn] = buf.texts() else {
        panic!("{:?}", buf.texts());
    };
    assert_eq!(drawn.text, "AV");
    assert_eq!(drawn.style, outlined());
    assert!(!drawn.cut);
    // `AV` is 9 wide and a line high, one pixel more all round, stretched
    // a pixel by the shadow.
    assert_eq!(drawn.rect, Rect::new(9, 19, 12, 11));
    // Two glyphs: the shadows, the outlines, then the glyphs.
    let sprites = buf.sprites();
    assert_eq!(sprites.len(), 2 * 10);
    assert!(sprites.iter().all(|s| s.text == Some(run)));
    let paints: Vec<Paint> = sprites.iter().map(|s| s.paint).collect();
    assert_eq!(paints[..2], [Paint::Solid(BLACK); 2]);
    assert_eq!(sprites[0].dest, Rect::new(11, 21, 4, 6));
    assert_eq!(paints[2..18], [Paint::Solid(BLACK); 16]);
    assert_eq!(paints[18..], [Paint::Solid(HIGHLIGHT); 2]);
    assert_eq!(sprites[18].dest, Rect::new(10, 20, 4, 6));
    assert_eq!(sprites[19].dest, Rect::new(14, 20, 4, 6));
}

#[test]
fn an_outline_is_the_glyph_at_the_eight_places_one_pixel_away() {
    let mut buf = buffer();
    buf.add_text(&face(), "A", (10, 20), &style(|s| s.outline = Some(BLACK)));
    let mut around: Vec<(i32, i32)> = buf.sprites()[..8]
        .iter()
        .map(|s| (s.dest.x - 10, s.dest.y - 20))
        .collect();
    around.sort_unstable();
    assert_eq!(
        around,
        [
            (-1, -1),
            (-1, 0),
            (-1, 1),
            (0, -1),
            (0, 1),
            (1, -1),
            (1, 0),
            (1, 1)
        ]
    );
}

#[test]
fn a_sprite_copied_from_a_run_into_another_frame_is_a_sprite_of_its_own() {
    let mut buf = buffer();
    buf.add_text(&face(), "A", (0, 0), &style(|_| {}));
    let mut other = buffer();
    other.add_text(&face(), "B", (20, 20), &style(|_| {}));
    other.add_sprite(buf.sprites()[0]);
    assert_eq!(tags(&other), [Some(0), None]);
    // Clearing the run's own glyph drops it, whatever the copy shows.
    other.fill_rect(Rect::new(2, 1, 1, 1), Cell::new(' ', HIGHLIGHT, PANEL));
    assert_eq!(other.texts(), []);
    assert!(overlays(&other).starts_with("over  sprite 0,0 4x6  fonts/test_0.png"));
}

#[test]
fn a_faded_run_says_how_bright_it_is() {
    let mut buf = buffer();
    buf.add_text(&face(), "A", (2, 40), &style(|_| {}));
    buf.fade(0.0);
    assert_snapshot!(overlays(&buf), @r#"
    over  text 2,40 5x8  fonts/test "A" solid=highlight bright=0
    "#);
}

#[test]
fn a_run_without_a_colour_keeps_its_pages_colours() {
    let mut buf = buffer();
    buf.add_text(&face(), "A", (0, 0), &style(|s| s.color = None));
    assert_eq!(buf.sprites()[0].paint, Paint::Image);
}

#[test]
fn a_run_prints_one_line_and_its_sprites_none() {
    let mut buf = buffer();
    buf.add_overlay(Overlay::new(Rect::new(0, 0, 4, 4), BLACK, Layer::Over));
    buf.add_text(&face(), "AV", (10, 20), &outlined());
    buf.add_text(&face(), "B", (2, 40), &style(|_| {}));
    assert_snapshot!(overlays(&buf), @r#"
    over  0,0 4x4  background
    over  text 9,19 12x11  fonts/test "AV" solid=highlight outline=background shadow=background:1,1 align=center
    over  text 2,40 5x8  fonts/test "B" solid=highlight
    "#);
}

#[test]
fn the_snapshot_line_names_every_option_set() {
    let mut buf = buffer();
    let every = style(|s| {
        s.color = Some(Rgb::new(1, 2, 3));
        s.outline = Some(HIGHLIGHT);
        s.shadow = Some(Shadow::new(Rgb::new(4, 5, 6), -2, 3));
        s.align = TextAlign::Right;
        s.max_width = Some(30);
        s.max_lines = Some(1);
        s.layer = Layer::Under;
    });
    buf.add_text(&face(), "A\n\"B\"", (4, 4), &every);
    buf.add_text(&face(), "j", (40, 4), &style(|s| s.color = None));
    assert_snapshot!(overlays(&buf), @r#"
    under text 26,3 9x13  fonts/test "A\n\"B\"" solid=#010203 outline=highlight shadow=#040506:-2,3 align=right width=30 lines=1 missing="\"" cut
    over  text 40,4 4x8  fonts/test "j"
    "#);
}

#[test]
fn a_run_the_buffers_edge_clips_is_cut_and_one_wholly_off_is_none() {
    let mut buf = buffer();
    let run = buf
        .add_text(&face(), "AB", (60, 0), &style(|_| {}))
        .unwrap();
    assert!(buf.texts()[run.index()].cut);
    // `B` is wholly off: a run with nothing on the buffer keeps no record.
    assert_eq!(buf.add_text(&face(), "A", (70, 0), &style(|_| {})), None);
    assert_eq!(buf.add_text(&face(), "", (0, 0), &style(|_| {})), None);
    assert_eq!(buf.add_text(&face(), "  ", (0, 0), &style(|_| {})), None);
    assert_eq!(buf.texts().len(), 1);
}

#[test]
fn a_fill_over_part_of_a_run_cuts_it_and_over_all_of_it_drops_it() {
    let mut buf = buffer();
    buf.add_text(&face(), "AB", (4, 4), &style(|_| {}));
    buf.add_text(&face(), "V", (4, 40), &style(|_| {}));
    // Cell (1, 0) is pixels 8..16 × 0..16: half of `B` and none of `V`.
    buf.fill_rect(Rect::new(1, 0, 1, 1), Cell::new(' ', HIGHLIGHT, PANEL));
    assert_eq!(
        buf.texts().iter().map(|r| r.cut).collect::<Vec<_>>(),
        [true, false]
    );
    assert!(
        overlays(&buf).starts_with("over  text 4,4 10x8  fonts/test \"AB\" solid=highlight cut\n")
    );
    // All of the first: the second becomes the first, its sprites too.
    buf.fill_rect(Rect::new(0, 0, 2, 1), Cell::new(' ', HIGHLIGHT, PANEL));
    let [left] = buf.texts() else {
        panic!("{:?}", buf.texts());
    };
    assert_eq!(left.text, "V");
    assert_eq!(tags(&buf), [Some(0)]);
    // The frame's clear leaves no run and no line.
    buf.fill_rect(buf.bounds(), Cell::new(' ', HIGHLIGHT, PANEL));
    assert_eq!(buf.texts(), []);
    assert!(!buf.to_snapshot(&engine_palette()).contains("text"));
}

#[test]
fn a_blit_brings_its_runs_numbered_after_the_buffers_own() {
    let mut buf = buffer();
    buf.add_text(&face(), "A", (40, 40), &style(|_| {}));
    let mut other = GlyphBuffer::new(4, 2, Cell::new(' ', HIGHLIGHT, PANEL));
    other.add_text(&face(), "B", (0, 0), &style(|_| {}));
    other.add_text(&face(), "V", (8, 16), &style(|_| {}));
    buf.blit(&other, 0, 0);
    let texts: Vec<&str> = buf.texts().iter().map(|r| r.text.as_str()).collect();
    assert_eq!(texts, ["A", "B", "V"]);
    assert_eq!(tags(&buf), [Some(0), Some(1), Some(2)]);
    assert!(buf.texts().iter().all(|r| !r.cut));
    // At an offset, `rect` moves with it; the edge clips the second.
    let mut small = GlyphBuffer::new(2, 3, Cell::new(' ', HIGHLIGHT, PANEL));
    small.blit(&other, 0, 1);
    let rects: Vec<(Rect, bool)> = small.texts().iter().map(|r| (r.rect, r.cut)).collect();
    assert_eq!(
        rects,
        [
            (Rect::new(0, 16, 5, 8), false),
            (Rect::new(8, 32, 5, 8), false)
        ]
    );
    let mut edge = GlyphBuffer::new(2, 2, Cell::new(' ', HIGHLIGHT, PANEL));
    edge.blit(&other, 1, 0);
    // `B` lands at 8..13 and shows; `V` at 16..21 is off the 16-pixel buffer.
    let texts: Vec<&str> = edge.texts().iter().map(|r| r.text.as_str()).collect();
    assert_eq!(texts, ["B"]);
    let mut clipped = GlyphBuffer::new(2, 2, Cell::new(' ', HIGHLIGHT, PANEL));
    let mut wide = GlyphBuffer::new(4, 1, Cell::new(' ', HIGHLIGHT, PANEL));
    wide.add_text(&face(), "AB", (10, 0), &style(|_| {}));
    clipped.blit(&wide, 0, 0);
    assert!(clipped.texts()[0].cut);
}

#[test]
fn a_blit_keeps_a_run_whose_rect_it_moves_past_the_pixels_ends() {
    // Lines 65,535 pixels apart, `A` 64 tall: drawn from `i32::MIN`, only
    // the last line's `A` reaches the buffer (its row saturates).
    let mut tall = face();
    tall.font.line_height = u16::MAX;
    if let Some(a) = tall.font.glyphs.get_mut(&'A') {
        a.rect.h = 64;
    }
    let mut other = buffer();
    let text = "A\n".repeat(32_770);
    let run = other
        .add_text(&tall, &text, (0, i32::MIN), &style(|_| {}))
        .unwrap();
    assert_eq!(other.texts()[run.index()].rect.y, i32::MIN);
    // One cell up: the `A` still shows, and its run comes with it.
    let mut buf = buffer();
    buf.blit(&other, 0, -1);
    assert_eq!(tags(&buf), [Some(0)]);
    assert_eq!(buf.texts()[0].rect.y, i32::MIN);
    assert!(buf.texts()[0].cut);
}

#[test]
fn a_blit_over_a_run_cuts_it_before_bringing_its_own() {
    let mut buf = buffer();
    buf.add_text(&face(), "A", (0, 0), &style(|_| {}));
    buf.add_text(&face(), "B", (40, 40), &style(|_| {}));
    let mut other = GlyphBuffer::new(1, 1, Cell::new(' ', HIGHLIGHT, PANEL));
    other.add_text(&face(), "V", (0, 0), &style(|_| {}));
    buf.blit(&other, 0, 0);
    let texts: Vec<&str> = buf.texts().iter().map(|r| r.text.as_str()).collect();
    assert_eq!(texts, ["B", "V"]);
    assert_eq!(tags(&buf), [Some(0), Some(1)]);
}

/// The page each sprite of `buf` is from, and where it goes.
fn pages(buf: &GlyphBuffer) -> Vec<(&'static str, Rect)> {
    let sprites = buf.sprites();
    sprites.iter().map(|s| (s.image.path(), s.dest)).collect()
}

#[test]
fn a_character_the_font_lacks_is_drawn_from_its_fallbacks_page() {
    let mut buf = buffer();
    let run = buf
        .add_text(&face_falling_back(), "Aé", (10, 20), &style(|_| {}))
        .unwrap();
    // Each glyph's foot is on the baseline, 9 below the run's top.
    assert_eq!(
        pages(&buf),
        [
            (test_font::PAGE, Rect::new(10, 23, 4, 6)),
            (test_font::ACCENTS_PAGE, Rect::new(15, 22, 3, 7)),
        ]
    );
    let run = &buf.texts()[run.index()];
    assert!(run.missing.is_empty(), "{:?}", run.missing);
    assert_eq!(run.rect, Rect::new(10, 20, 9, 12));
}

#[test]
fn a_run_lists_what_no_font_could_draw_and_a_copy_keeps_the_list() {
    let mut buf = buffer();
    buf.add_text(&face(), "AéBéñ", (0, 0), &style(|_| {}));
    assert_eq!(buf.texts()[0].missing, ['é', 'ñ']);
    assert_eq!(buf.clone().texts(), buf.texts());
    let mut other = buffer();
    other.add_text(&face(), "Z", (0, 0), &style(|_| {}));
    other.clone_from(&buf);
    assert_eq!(other.texts(), buf.texts());
    let mut blitted = buffer();
    blitted.blit(&buf, 0, 1);
    assert_eq!(blitted.texts()[0].missing, ['é', 'ñ']);
}

#[test]
fn a_run_prints_what_is_missing_and_nothing_of_its_fallbacks() {
    let mut buf = buffer();
    buf.add_text(&face_falling_back(), "Aéア", (2, 2), &style(|_| {}));
    buf.add_text(&face_falling_back(), "éZ\"Q", (2, 20), &style(|_| {}));
    buf.add_text(&face(), "éA", (57, 40), &style(|_| {}));
    assert_snapshot!(overlays(&buf), @r#"
    over  text 2,2 13x14  fonts/test "Aéア" solid=highlight
    over  text 2,20 19x12  fonts/test "éZ\"Q" solid=highlight missing="Z\"Q"
    over  text 57,40 10x8  fonts/test "éA" solid=highlight missing="é" cut
    "#);
}

/// The sprites of `é` in `buf`, a run of `Aé` with a shadow and an outline.
fn accent(outlined: bool) -> Vec<(&'static str, Rect, Paint)> {
    let (table, id) = test_font::fonts_falling_back(outlined);
    let mut buf = buffer();
    let edge = style(|s| {
        s.outline = Some(BLACK);
        s.shadow = Some(Shadow::new(PANEL, 2, 1));
    });
    buf.add_text(table.get(id).unwrap(), "Aé", (10, 20), &edge);
    let sprites = buf.sprites();
    sprites
        .iter()
        .map(|s| (s.image.path(), s.dest, s.paint))
        .filter(|s| s.0 != test_font::PAGE)
        .collect()
}

#[test]
fn an_outline_and_a_shadow_follow_a_fallbacks_glyph() {
    let page = test_font::ACCENTS_PAGE;
    let shadow = (page, Rect::new(17, 23, 3, 7), Paint::Solid(PANEL));
    let glyph = (page, Rect::new(15, 22, 3, 7), Paint::Solid(HIGHLIGHT));
    // Without an outline page: the glyph's eight copies.
    let eight = accent(false);
    assert_eq!(eight.len(), 10);
    assert_eq!((eight[0], eight[9]), (shadow, glyph));
    assert_eq!(
        eight[1],
        (page, Rect::new(14, 21, 3, 7), Paint::Solid(BLACK))
    );
    // With one, of the fallback alone: one sprite of it.
    let edge = (
        test_font::ACCENTS_OUTLINE,
        Rect::new(14, 21, 5, 9),
        Paint::Solid(BLACK),
    );
    assert_eq!(accent(true), [shadow, edge, glyph]);
}

proptest::proptest! {
    #[test]
    fn fallbacks_change_nothing_of_a_run_its_font_covers(
        text in "[AVBj ?\n]{0,20}",
        width in proptest::option::of(5u16..40),
        lines in proptest::option::of(1u16..4),
        outline in proptest::bool::ANY,
    ) {
        let style = style(|s| {
            s.max_width = width;
            s.max_lines = lines;
            s.outline = outline.then_some(BLACK);
            s.align = TextAlign::Center;
        });
        let (mut alone, mut backed) = (buffer(), buffer());
        alone.add_text(&face(), &text, (4, 4), &style);
        backed.add_text(&face_falling_back(), &text, (4, 4), &style);
        proptest::prop_assert_eq!(alone.sprites(), backed.sprites());
        proptest::prop_assert_eq!(alone.texts(), backed.texts());
    }

    #[test]
    fn every_sprite_of_a_run_lies_inside_its_rect(
        text in "[AVBj ?\n]{0,20}",
        x in 0i32..40,
        y in 0i32..40,
        width in proptest::option::of(5u16..40),
        outline in proptest::bool::ANY,
        shadow in proptest::option::of((-3i8..4, -3i8..4)),
    ) {
        let mut buf = buffer();
        let style = style(|s| {
            s.max_width = width;
            s.outline = outline.then_some(BLACK);
            s.shadow = shadow.map(|(dx, dy)| Shadow::new(BLACK, dx, dy));
        });
        if let Some(run) = buf.add_text(&face(), &text, (x, y), &style) {
            let rect = buf.texts()[run.index()].rect;
            for sprite in buf.sprites() {
                proptest::prop_assert_eq!(sprite.dest.intersect(&rect), Some(sprite.dest));
            }
        }
    }
}
