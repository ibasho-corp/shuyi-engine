//! `rasterize` on a TTF built here: each glyph is squares on a 125-unit
//! grid, one whole pixel each at 8 pixels per em, so its pixels are known.

use skrifa::raw::tables::glyf::CurvePoint;
use write_fonts::FontBuilder;
use write_fonts::tables::cmap::Cmap;
use write_fonts::tables::glyf::{Bbox, Contour, GlyfLocaBuilder, Glyph, SimpleGlyph};
use write_fonts::tables::head::{Flags, Head, MacStyle};
use write_fonts::tables::hhea::Hhea;
use write_fonts::tables::hmtx::{Hmtx, LongMetric};
use write_fonts::tables::maxp::Maxp;
use write_fonts::types::{FWord, Fixed, GlyphId, LongDateTime, UfWord};

use ab_glyph_rasterizer::point;
use skrifa::PathSink;

use super::{FARTHEST, Path, Raster, bounds, level, rasterize};
use crate::font_atlas::AtlasChars;

/// The fixture's units per em.
const EM: i16 = 1000;
/// Its ascent: 7 pixels at 8 pixels per em.
const ASCENT: i16 = 875;
/// Its descent: 1 pixel at 8 pixels per em.
const DESCENT: i16 = -125;
/// One square's side: one pixel at 8 pixels per em.
const UNIT: i16 = 125;

/// The fixture's glyphs: each character, its advance in squares, and its
/// squares (`#`), row by row from the line's top, column by column from
/// the pen. `?`'s row 5 is clear, so its dot stands apart.
pub(crate) const GLYPHS: &[(char, i16, &[&str])] = &[
    (' ', 3, &[]),
    (',', 4, &["", "", "", "", "", ".##", ".##", "..#"]),
    (
        '?',
        6,
        &[
            ".###.", "#...#", "....#", "...#.", "..#..", ".....", "..#..",
        ],
    ),
    (
        'A',
        6,
        &[
            ".###.", "#...#", "#...#", "#####", "#...#", "#...#", "#...#",
        ],
    ),
    (
        'B',
        6,
        &[
            "####.", "#...#", "#...#", "####.", "#...#", "#...#", "####.",
        ],
    ),
    (
        'W',
        11,
        &[
            "#........#",
            "#........#",
            "#........#",
            "#...##...#",
            "#..#..#..#",
            "#.#....#.#",
            "##......##",
        ],
    ),
    (
        'Ж',
        8,
        &[
            "#..#..#", ".#.#.#.", "..###..", "...#...", "..###..", ".#.#.#.", "#..#..#",
        ],
    ),
];

/// The squares of `rows`, as `(column, row)`.
fn squares(rows: &[&str]) -> Vec<(i16, i16)> {
    let mut out = Vec::new();
    for (y, row) in (0..).zip(rows) {
        for (x, c) in (0..).zip(row.chars()) {
            if c == '#' {
                out.push((x, y));
            }
        }
    }
    out
}

/// A glyph of one clockwise square contour per `#` of `rows`.
fn glyph(rows: &[&str]) -> Glyph {
    let squares = squares(rows);
    if squares.is_empty() {
        return Glyph::Empty;
    }
    let mut contours = Vec::new();
    let mut bbox = Bbox {
        x_min: i16::MAX,
        y_min: i16::MAX,
        x_max: i16::MIN,
        y_max: i16::MIN,
    };
    for (x, y) in squares {
        let (left, right) = (x * UNIT, (x + 1) * UNIT);
        let (top, bottom) = (ASCENT - y * UNIT, ASCENT - (y + 1) * UNIT);
        contours.push(Contour::from(vec![
            CurvePoint::on_curve(left, top),
            CurvePoint::on_curve(right, top),
            CurvePoint::on_curve(right, bottom),
            CurvePoint::on_curve(left, bottom),
        ]));
        bbox.x_min = bbox.x_min.min(left);
        bbox.x_max = bbox.x_max.max(right);
        bbox.y_min = bbox.y_min.min(bottom);
        bbox.y_max = bbox.y_max.max(top);
    }
    Glyph::Simple(SimpleGlyph {
        bbox,
        contours,
        instructions: Vec::new(),
        overlaps: false,
    })
}

/// The fixture TTF: [`GLYPHS`] after `.notdef`, 1,000 units per em, an
/// ascent of 875, a descent of 125 and no line gap. At 8 pixels per em
/// its line is 8 pixels and its baseline 7, and each square one pixel.
pub(crate) fn fixture_ttf() -> Vec<u8> {
    let mut builder = GlyfLocaBuilder::new();
    let mut metrics = vec![LongMetric {
        advance: 500,
        side_bearing: 0,
    }];
    let mut mappings = Vec::new();
    let (mut x_min, mut y_min, mut x_max, mut y_max) = (0, DESCENT, 0, ASCENT);
    builder.add_glyph(&Glyph::Empty).unwrap();
    for (id, &(c, advance, rows)) in (1u32..).zip(GLYPHS) {
        let glyph = glyph(rows);
        let bbox = match &glyph {
            Glyph::Simple(simple) => simple.bbox,
            _ => Bbox::default(),
        };
        x_min = x_min.min(bbox.x_min);
        y_min = y_min.min(bbox.y_min);
        x_max = x_max.max(bbox.x_max);
        y_max = y_max.max(bbox.y_max);
        builder.add_glyph(&glyph).unwrap();
        metrics.push(LongMetric {
            advance: u16::try_from(advance * UNIT).unwrap(),
            side_bearing: bbox.x_min,
        });
        mappings.push((c, GlyphId::new(id)));
    }
    let (glyf, loca, format) = builder.build();
    let count = u16::try_from(metrics.len()).unwrap();
    let widest = metrics.iter().map(|m| m.advance).max().unwrap();
    let hhea = Hhea::new(
        FWord::new(ASCENT),
        FWord::new(DESCENT),
        FWord::new(0),
        UfWord::new(widest),
        FWord::new(0),
        FWord::new(0),
        FWord::new(x_max),
        1,
        0,
        0,
        count,
    );
    let head = Head::new(
        Fixed::ONE,
        0,
        Flags::empty(),
        u16::try_from(EM).unwrap(),
        LongDateTime::new(0),
        LongDateTime::new(0),
        x_min,
        y_min,
        x_max,
        y_max,
        MacStyle::empty(),
        8,
        format as i16,
    );
    let mut font = FontBuilder::new();
    font.add_table(&head).unwrap();
    font.add_table(&hhea).unwrap();
    font.add_table(&Maxp::new(count)).unwrap();
    font.add_table(&Hmtx::new(metrics, Vec::new())).unwrap();
    font.add_table(&Cmap::from_mappings(mappings).unwrap())
        .unwrap();
    font.add_table(&loca).unwrap();
    font.add_table(&glyf).unwrap();
    font.build()
}

/// `raster`'s opaque pixels, row by row from its top: `#` opaque, `.`
/// clear.
pub(crate) fn opaque(raster: &Raster) -> Vec<String> {
    (0..raster.h)
        .map(|y| {
            (0..raster.w)
                .map(|x| if raster.at(x, y) == 255 { '#' } else { '.' })
                .collect()
        })
        .collect()
}

/// `rows` without their clear rows and columns at each edge, and where
/// that leaves its top-left corner: what a glyph drawn from them is.
pub(crate) fn trimmed(rows: &[&str]) -> (i32, i32, Vec<String>) {
    let squares = squares(rows);
    let Some(left) = squares.iter().map(|&(x, _)| x).min() else {
        return (0, 0, Vec::new());
    };
    let right = squares.iter().map(|&(x, _)| x).max().unwrap();
    let top = squares.iter().map(|&(_, y)| y).min().unwrap();
    let bottom = squares.iter().map(|&(_, y)| y).max().unwrap();
    let rows = (top..=bottom)
        .map(|y| {
            (left..=right)
                .map(|x| if squares.contains(&(x, y)) { '#' } else { '.' })
                .collect()
        })
        .collect();
    (i32::from(left), i32::from(top), rows)
}

#[test]
fn each_glyphs_opaque_pixels_are_the_squares_it_was_drawn_with() {
    let outlines = rasterize(&fixture_ttf(), 8, false, |_| true).unwrap();
    assert_eq!((outlines.line_height, outlines.baseline), (8, 7));
    let kept: String = outlines.glyphs.keys().collect();
    assert_eq!(kept, " ,?ABWЖ");
    for &(c, advance, rows) in GLYPHS {
        let raster = &outlines.glyphs[&c];
        let (left, top, pixels) = trimmed(rows);
        assert_eq!((raster.left, raster.top), (left, top), "{c}");
        assert_eq!(opaque(raster), pixels, "{c}");
        assert_eq!(raster.advance, u32::try_from(advance).unwrap(), "{c}");
        assert!(raster.alpha.iter().all(|&a| a == 0 || a == 255), "{c}");
    }
    let a = &outlines.glyphs[&'A'];
    assert_eq!((a.w, a.h, a.alpha.len()), (5, 7, 35));
    assert_eq!(
        outlines.glyphs[&' '],
        Raster {
            advance: 3,
            ..Raster::default()
        }
    );
}

#[test]
fn the_size_scales_the_glyphs_and_the_line() {
    let outlines = rasterize(&fixture_ttf(), 16, false, |c| c == 'B').unwrap();
    assert_eq!((outlines.line_height, outlines.baseline), (16, 14));
    let b = &outlines.glyphs[&'B'];
    assert_eq!((b.left, b.top, b.w, b.h, b.advance), (0, 0, 10, 14, 12));
    assert_eq!(opaque(b)[0], "########..");
}

#[test]
fn only_the_characters_wanted_are_drawn() {
    let ttf = fixture_ttf();
    let chars = AtlasChars::default();
    let ranges = rasterize(&ttf, 8, false, |c| chars.wants(c)).unwrap();
    assert!(!ranges.glyphs.contains_key(&'Ж'));
    assert!(ranges.glyphs.contains_key(&'A'));
    let all = rasterize(&ttf, 8, false, |_| true).unwrap();
    assert!(all.glyphs.contains_key(&'Ж'));
    let none = rasterize(&ttf, 8, false, |_| false).unwrap();
    assert!(none.glyphs.is_empty());
    assert_eq!(none.line_height, 8);
}

#[test]
fn bytes_that_arent_a_font_are_an_error_and_so_is_no_size() {
    for bytes in [&b""[..], b"not a font", &[0, 1, 0, 0, 0, 9]] {
        assert_eq!(
            rasterize(bytes, 8, false, |_| true),
            Err("not a TrueType or OpenType font".to_owned())
        );
    }
    let mut cut = fixture_ttf();
    cut.truncate(40);
    assert!(rasterize(&cut, 8, false, |_| true).is_err());
    let error = rasterize(&fixture_ttf(), 0, false, |_| true).unwrap_err();
    assert!(error.contains("not 0"), "{error}");
}

#[test]
fn a_pixel_half_covered_is_opaque_and_smooth_keeps_the_coverage() {
    assert_eq!(level(0.5, false), 255);
    assert_eq!(level(0.499, false), 0);
    assert_eq!(level(1.3, false), 255);
    assert_eq!(level(0.0, true), 0);
    assert_eq!(level(0.5, true), 128);
    assert_eq!(level(0.25, true), 64);
    assert_eq!(level(1.3, true), 255);
    assert_eq!(level(-0.2, true), 0);
    // At 4 pixels per em a square is half a pixel: smooth keeps the levels
    // between, which the threshold drops.
    let ttf = fixture_ttf();
    let smooth = rasterize(&ttf, 4, true, |c| c == 'A').unwrap();
    let a = &smooth.glyphs[&'A'];
    assert!(a.alpha.iter().any(|&v| v > 0 && v < 255), "{:?}", a.alpha);
    let sharp = rasterize(&ttf, 4, false, |c| c == 'A').unwrap();
    let a = &sharp.glyphs[&'A'];
    assert!(a.alpha.iter().all(|&v| v == 0 || v == 255));
    assert!(a.alpha.contains(&255));
}

#[test]
fn a_raster_reads_clear_outside_itself() {
    let raster = Raster {
        w: 2,
        h: 1,
        alpha: vec![10, 20],
        ..Raster::default()
    };
    assert_eq!(
        [
            raster.at(0, 0),
            raster.at(1, 0),
            raster.at(2, 0),
            raster.at(0, 1)
        ],
        [10, 20, 0, 0]
    );
}

#[test]
fn a_glyph_far_from_the_pen_keeps_its_place() {
    // A 2 × 40 square 34,960 pixels above the baseline: beyond i16, well
    // inside f32's whole numbers.
    let mut path = Path::new(0);
    path.move_to(0.0, 35_000.0);
    path.line_to(2.0, 35_000.0);
    path.line_to(2.0, 34_960.0);
    path.line_to(0.0, 34_960.0);
    path.close();
    let raster = path.raster(false).unwrap();
    assert_eq!(
        (raster.left, raster.top, raster.w, raster.h),
        (0, -35_000, 2, 40)
    );
    assert!(raster.alpha.iter().all(|&a| a == 255));
    // Past 2^24, an edge is refused rather than moved.
    let far = [point(0.0, 0.0), point(FARTHEST * 2.0, 1.0)];
    let error = bounds(&far).unwrap_err();
    assert!(error.contains("past 16777216"), "{error}");
    assert!(bounds(&[point(0.0, f32::NAN)]).is_err());
    assert_eq!(bounds(&[]), Ok(None));
    assert_eq!(bounds(&[point(1.0, 1.0), point(1.0, 5.0)]), Ok(None));
}
