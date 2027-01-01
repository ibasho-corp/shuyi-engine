//! Layout's tests, on the tests' own font ([`test_font`]): one case each,
//! then its properties.
use super::*;
use crate::frame::text::test_font::{self, face, face_falling_back, face_without_fallback};

/// The test font's style, with `edit` applied.
fn style(edit: impl FnOnce(&mut TextStyle)) -> TextStyle {
    let (_, id) = test_font::fonts();
    let mut style = TextStyle::new(id);
    edit(&mut style);
    style
}

/// Where each glyph of `text` lands, as `(x, y)`.
fn spots(text: &str, style: &TextStyle) -> Vec<(i32, i32)> {
    layout(&face(), text, style)
        .glyphs
        .iter()
        .map(|(_, r)| (r.x, r.y))
        .collect()
}

#[test]
fn shaped_glyphs_name_their_clusters_in_bytes_and_carry_the_kerning() {
    // `é` is two bytes, and the font lacks it: the fallback, at 0.
    let glyphs = shape(&test_font::font(), "éAV\nA");
    let clusters: Vec<u32> = glyphs.iter().map(|g| g.cluster).collect();
    assert_eq!(clusters, [0, 2, 3, 5]);
    let advances: Vec<i32> = glyphs.iter().map(|g| g.advance).collect();
    // `A` then `V` one pixel closer; none across the `\n`.
    assert_eq!(advances, [5, 4, 5, 5]);
    let font = test_font::font();
    assert_eq!(glyphs[0].glyph, font.glyph('?').unwrap());
}

#[test]
fn the_pen_moves_by_each_advance_with_the_kerning() {
    assert_eq!(spots("AVA", &style(|_| {})), [(0, 0), (4, 0), (9, 0)]);
    assert_eq!(spots("VA", &style(|_| {})), [(0, 0), (5, 0)]);
}

#[test]
fn a_glyph_is_placed_at_its_offset() {
    let placed = layout(&face(), "Aj", &style(|_| {}));
    assert_eq!(placed.glyphs[1].1, Rect::new(6, 3, 2, 5));
}

#[test]
fn a_space_moves_the_pen_and_draws_nothing() {
    let placed = layout(&face(), "A A", &style(|_| {}));
    assert_eq!(placed.glyphs.len(), 2);
    assert_eq!(placed.glyphs[1].1.x, 7);
    assert_eq!(placed.glyphs[1].0.cluster, 2);
}

#[test]
fn lines_start_at_a_newline_a_line_height_apart() {
    assert_eq!(spots("A\nB", &style(|_| {})), [(0, 0), (0, 8)]);
    let placed = layout(&face(), "A\n\nB", &style(|_| {}));
    assert_eq!(placed.rect, Rect::new(0, 0, 5, 24));
}

#[test]
fn a_line_breaks_at_the_last_space_that_fits() {
    let wrapped = style(|s| s.max_width = Some(12));
    // `AB` is 10, `AB A` would end at 17.
    assert_eq!(spots("AB AB", &wrapped), [(0, 0), (5, 0), (0, 8), (5, 8)]);
    // Two spaces: both stay behind.
    assert_eq!(spots("AB  B", &wrapped), [(0, 0), (5, 0), (0, 8)]);
    // `AB B` ends at 17 too, but `A B` fits in 12.
    assert_eq!(spots("A B AB", &wrapped), [(0, 0), (7, 0), (0, 8), (5, 8)]);
}

#[test]
fn a_word_wider_than_the_width_is_cut_between_its_letters() {
    let wrapped = style(|s| s.max_width = Some(12));
    let rows: Vec<i32> = spots("ABABAB", &wrapped).iter().map(|s| s.1).collect();
    assert_eq!(rows, [0, 0, 8, 8, 16, 16]);
    // After a space, a long word starts its own line, then is cut.
    let rows: Vec<i32> = spots("A BABAB", &wrapped).iter().map(|s| s.1).collect();
    assert_eq!(rows, [0, 8, 8, 16, 16, 24]);
    // A glyph wider than the width still goes on a line of its own.
    let narrow = style(|s| s.max_width = Some(3));
    assert_eq!(spots("AB", &narrow), [(0, 0), (0, 8)]);
}

#[test]
fn no_kerning_reaches_across_a_line_broken_by_the_width() {
    let right = |width| {
        style(|s| {
            s.max_width = Some(width);
            s.align = TextAlign::Right;
        })
    };
    // `A` then `V` is kerned: in 5 it breaks, and `A` is its own 5 wide.
    assert_eq!(spots("AV", &right(5)), [(0, 0), (0, 8)]);
    assert_eq!(spots("A\nV", &right(5)), [(0, 0), (0, 8)]);
    // In 9 it fits, kerned.
    assert_eq!(spots("AV", &right(9)), [(0, 0), (4, 0)]);
}

#[test]
fn text_taller_than_the_pixels_can_count_lays_out_without_overflow() {
    let mut face = face();
    face.font.line_height = u16::MAX;
    let text = "A\n".repeat(40_000);
    let tall = style(|s| {
        s.outline = Some(Rgb::new(0, 0, 0));
        s.shadow = Some(Shadow::new(Rgb::new(0, 0, 0), 3, 3));
    });
    let placed = layout(&face, &text, &tall);
    assert_eq!(placed.rect.y, -1);
    assert_eq!(placed.rect.h, i32::MAX);
    assert_eq!(placed.glyphs.last().map(|(_, r)| r.y), Some(i32::MAX));
}

#[test]
fn trailing_spaces_take_no_width() {
    let right = style(|s| {
        s.max_width = Some(20);
        s.align = TextAlign::Right;
    });
    assert_eq!(spots("AB  ", &right), [(10, 0), (15, 0)]);
}

#[test]
fn each_line_is_aligned_in_the_widest_or_the_width() {
    // `AB` is 10 wide, `A` 5.
    let at = |align, max_width| {
        let style = style(|s| {
            s.align = align;
            s.max_width = max_width;
        });
        spots("AB\nA", &style)
    };
    assert_eq!(at(TextAlign::Left, None), [(0, 0), (5, 0), (0, 8)]);
    assert_eq!(at(TextAlign::Center, None), [(0, 0), (5, 0), (2, 8)]);
    assert_eq!(at(TextAlign::Right, None), [(0, 0), (5, 0), (5, 8)]);
    assert_eq!(at(TextAlign::Center, Some(21)), [(5, 0), (10, 0), (8, 8)]);
    assert_eq!(at(TextAlign::Right, Some(21)), [(11, 0), (16, 0), (16, 8)]);
}

#[test]
fn lines_past_max_lines_are_dropped_and_the_run_is_cut() {
    let two = style(|s| s.max_lines = Some(2));
    let placed = layout(&face(), "A\nB\nA", &two);
    assert!(placed.cut);
    assert_eq!(placed.glyphs.len(), 2);
    assert_eq!(placed.rect, Rect::new(0, 0, 5, 16));
    assert!(!layout(&face(), "A\nB", &two).cut);
    // Wrapped lines count.
    let wrapped = style(|s| {
        s.max_lines = Some(1);
        s.max_width = Some(12);
    });
    assert!(layout(&face(), "AB AB", &wrapped).cut);
}

#[test]
fn a_missing_glyph_is_drawn_as_the_fallback_and_listed() {
    let placed = layout(&face(), "AZéZ", &style(|_| {}));
    let font = test_font::font();
    let fallback = font.glyph('?').unwrap();
    let glyphs: Vec<_> = placed.glyphs.iter().map(|(g, _)| g.glyph).collect();
    assert_eq!(glyphs[1..], [fallback; 3]);
    assert_eq!(placed.missing, ['Z', 'é']);
}

#[test]
fn a_missing_glyph_is_skipped_without_a_fallback() {
    let placed = layout(&face_without_fallback(), "AZB", &style(|_| {}));
    let xs: Vec<i32> = placed.glyphs.iter().map(|(_, r)| r.x).collect();
    assert_eq!(xs, [0, 5]);
    assert_eq!(placed.missing, ['Z']);
}

/// Each glyph of `text` in the font with fallbacks: the face it is from,
/// and where it lands.
fn placed(text: &str, style: &TextStyle) -> Vec<(u16, PxRect)> {
    let glyphs = layout(&face_falling_back(), text, style).glyphs;
    glyphs.iter().map(|(g, r)| (g.face, *r)).collect()
}

#[test]
fn a_character_the_font_lacks_is_from_the_first_fallback_that_has_it() {
    // `A` is in the font and the first fallback, `é` in both fallbacks,
    // `ア` in the second alone.
    let faces: Vec<u16> = placed("Aéア", &style(|_| {})).iter().map(|p| p.0).collect();
    assert_eq!(faces, [0, 1, 2]);
    // The fallbacks the other way round.
    let (mut table, id) = test_font::fonts_falling_back(false);
    let [accents, kana] = [test_font::ACCENTS, test_font::KANA].map(|f| table.id(f).unwrap());
    table.set_fallbacks(id, &[kana, accents]).unwrap();
    let turned = layout(table.get(id).unwrap(), "éñ", &style(|_| {}));
    let faces: Vec<u16> = turned.glyphs.iter().map(|(g, _)| g.face).collect();
    assert_eq!(faces, [1, 2]);
    assert!(turned.missing.is_empty(), "{:?}", turned.missing);
}

#[test]
fn glyphs_of_several_faces_sit_on_one_baseline_in_a_line_that_holds_them() {
    // The accents reach 9 above the baseline: `A`, 6 high, starts 3 down.
    assert_eq!(
        placed("Aé\nA", &style(|_| {})),
        [
            (0, Rect::new(0, 3, 4, 6)),
            (1, Rect::new(5, 2, 3, 7)),
            (0, Rect::new(0, 15, 4, 6)),
        ]
    );
    // The kana reach 5 below it and the font 6 above: lines 11 apart, more
    // than either's own 8.
    assert_eq!(
        placed("アA\nA", &style(|_| {})),
        [
            (2, Rect::new(0, 5, 3, 1)),
            (0, Rect::new(4, 0, 4, 6)),
            (0, Rect::new(0, 11, 4, 6)),
        ]
    );
    let all = measure(&face_falling_back(), "Aéア", &style(|_| {}));
    assert_eq!(all, Rect::new(0, 0, 13, 9 + 5));
}

#[test]
fn a_line_is_as_high_as_the_layout_makes_it() {
    let face = face_falling_back();
    for (text, above, height) in [("", 6, 8), ("AV", 6, 8), ("é", 9, 12), ("ア", 6, 11)] {
        let line = line_box(&face, text);
        assert_eq!((line.above, line.height()), (above, height), "{text}");
        assert_eq!(measure(&face, text, &style(|_| {})).h, height, "{text}");
    }
    assert_eq!(line_box(&test_font::face(), "é").height(), 8);
}

#[test]
fn glyphs_are_kerned_with_their_own_faces_alone() {
    // Two of the accents 3 apart, kerned; `A` before and after them is the
    // font's, 5 and 4 apart, though the accents kern an `A` of their own.
    let xs: Vec<i32> = placed("AééA", &style(|_| {}))
        .iter()
        .map(|p| p.1.x)
        .collect();
    assert_eq!(xs, [0, 5, 8, 12]);
}

#[test]
fn a_line_breaks_across_a_change_of_face() {
    let wrapped = style(|s| s.max_width = Some(12));
    // `Aé` is 9 wide; `Aé A` would end at 16, and `AAé` at 14.
    let spots = |text| -> Vec<(i32, i32)> {
        placed(text, &wrapped)
            .iter()
            .map(|p| (p.1.x, p.1.y))
            .collect()
    };
    assert_eq!(spots("Aé A"), [(0, 3), (5, 2), (0, 15)]);
    assert_eq!(spots("AAé"), [(0, 3), (5, 3), (0, 14)]);
}

#[test]
fn a_character_no_face_has_is_the_fonts_own_question_mark() {
    let placed = layout(&face_falling_back(), "éZZ", &style(|_| {}));
    let faces: Vec<u16> = placed.glyphs.iter().map(|(g, _)| g.face).collect();
    assert_eq!(faces, [1, 0, 0]);
    assert_eq!(placed.missing, ['Z']);
    // `shape` is of one font: a face's fallbacks aren't in it.
    assert!(
        shape(&face_falling_back().font, "éア")
            .iter()
            .all(|g| g.face == 0)
    );
}

#[test]
fn a_scaled_run_of_two_faces_keeps_one_baseline() {
    let face = face_falling_back();
    let small = layout(&face, "Aé\nA", &style(|_| {}));
    let big = layout_scaled(&face, "Aé\nA", &style(|_| {}), 3);
    let grown = |r: PxRect| Rect::new(r.x * 3, r.y * 3, r.w * 3, r.h * 3);
    assert_eq!(big.rect, grown(small.rect));
    for ((_, at), (_, first)) in big.glyphs.iter().zip(&small.glyphs) {
        assert_eq!(*at, grown(*first));
    }
}

#[test]
fn the_rect_grows_for_an_outline_and_stretches_for_a_shadow() {
    let white = Rgb::new(255, 255, 255);
    // One line, 5 by 8.
    assert_eq!(measure(&face(), "A", &style(|_| {})), Rect::new(0, 0, 5, 8));
    let outlined = style(|s| s.outline = Some(white));
    assert_eq!(measure(&face(), "A", &outlined), Rect::new(-1, -1, 7, 10));
    let shadowed = style(|s| {
        s.outline = Some(white);
        s.shadow = Some(Shadow::new(white, 2, -3));
    });
    assert_eq!(measure(&face(), "A", &shadowed), Rect::new(-1, -4, 9, 13));
    // A glyph below the line reaches past its box.
    assert_eq!(measure(&face(), "j", &style(|_| {})), Rect::new(0, 0, 4, 8));
    assert_eq!(
        measure(&face(), "j\nj", &style(|_| {})).h,
        16,
        "the second j ends at the line's bottom"
    );
}

/// A text of the test font's glyphs, spaces, newlines and a character it
/// lacks.
fn text() -> impl proptest::strategy::Strategy<Value = String> {
    proptest::collection::vec(
        proptest::sample::select(vec!['A', 'V', 'B', 'j', ' ', '\n', 'Z']),
        0..40,
    )
    .prop_map(|chars| chars.into_iter().collect())
}

use proptest::prelude::*;

proptest! {
    #[test]
    fn every_glyph_lies_inside_a_width_at_least_the_widest_advance(
        text in text(),
        width in 5u16..40,
        align in proptest::sample::select(vec![TextAlign::Left, TextAlign::Center, TextAlign::Right]),
    ) {
        let style = style(|s| {
            s.max_width = Some(width);
            s.align = align;
        });
        for (_, rect) in layout(&face(), &text, &style).glyphs {
            prop_assert!(rect.x >= 0 && rect.x + rect.w <= i32::from(width), "{rect:?}");
        }
    }

    #[test]
    fn the_same_text_and_style_lay_out_the_same(
        text in text(),
        width in proptest::option::of(1u16..40),
        lines in proptest::option::of(0u16..4),
    ) {
        let style = style(|s| {
            s.max_width = width;
            s.max_lines = lines;
        });
        prop_assert_eq!(layout(&face(), &text, &style), layout(&face(), &text, &style));
    }
}

#[test]
fn a_scaled_run_is_the_run_with_every_pixel_that_many_times_bigger() {
    let run = style(|s| {
        s.max_width = Some(12);
        s.align = TextAlign::Right;
        s.outline = Some(Rgb::new(0, 0, 0));
        s.shadow = Some(Shadow::new(Rgb::new(9, 9, 9), 2, -1));
    });
    let small = layout(&face(), "AVj B", &run);
    assert_eq!(layout_scaled(&face(), "AVj B", &run, 0), small);
    for scale in 1..=3_u8 {
        let by = i32::from(scale);
        let grown = |r: PxRect| Rect::new(r.x * by, r.y * by, r.w * by, r.h * by);
        let mut wide = run;
        wide.max_width = Some(12 * u16::from(scale));
        let big = layout_scaled(&face(), "AVj B", &wide, scale);
        assert_eq!(big.rect, grown(small.rect));
        assert_eq!(measure_scaled(&face(), "AVj B", &wide, scale), big.rect);
        assert_eq!(big.glyphs.len(), small.glyphs.len());
        for ((g, at), (own, first)) in big.glyphs.iter().zip(&small.glyphs) {
            assert_eq!(*at, grown(*first));
            assert_eq!(g.advance, own.advance * by);
        }
    }
    // The width stays in the console's pixels: twice as big, `AB` breaks.
    let narrow = style(|s| s.max_width = Some(12));
    assert_eq!(layout(&face(), "AB", &narrow).rect.h, 8);
    assert_eq!(layout_scaled(&face(), "AB", &narrow, 2).rect.h, 32);
}
