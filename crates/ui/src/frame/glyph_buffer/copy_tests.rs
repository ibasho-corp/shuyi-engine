//! `copy_from`: part of one frame shown in another, in
//! place, as `blit` brings a whole one.

use shuyi_assets::image::{ImageInfo, ImageTable};

use super::*;
use crate::frame::text::TextStyle;
use crate::frame::text::test_font::{face, fonts};

const INK: Rgb = Rgb::new(250, 210, 90);
const PAPER: Rgb = Rgb::new(20, 24, 40);

/// A `w × h` frame of `glyph`, in 8 × 16-pixel cells.
fn frame(w: u16, h: u16, glyph: char) -> GlyphBuffer {
    GlyphBuffer::new(w, h, Cell::new(glyph, INK, PAPER))
}

/// Row `y`'s glyphs.
fn row(buf: &GlyphBuffer, y: i32) -> String {
    (0..i32::from(buf.width()))
        .map(|x| buf.get(x, y).map_or('?', |c| c.glyph))
        .collect()
}

/// A sprite of a made-up 16 × 16 image drawn at `dest`.
fn sprite(dest: PxRect) -> Sprite {
    let table = ImageTable::new([("a.png", ImageInfo::new(16, 16))].into());
    let image = table.id("a.png").unwrap();
    Sprite::new(image, Rect::new(0, 0, 16, 16), dest, Layer::Over)
}

#[test]
fn a_rectangle_of_cells_comes_with_its_items_and_cuts_the_buffers_own() {
    let mut from = frame(4, 2, 'a');
    from.add_overlay(Overlay::new(Rect::new(0, 0, 32, 16), INK, Layer::Over));
    let bold = GlyphStyle::new(1, 0, true);
    from.set_glyph_style(1, 0, bold);
    let mut to = frame(4, 2, 'b');
    to.add_overlay(Overlay::new(Rect::new(0, 0, 32, 32), PAPER, Layer::Under));
    to.copy_from(&from, Rect::new(1, 0, 2, 2));
    assert_eq!([row(&to, 0), row(&to, 1)], ["baab", "baab"]);
    assert_eq!(to.glyph_style(1, 0), bold);
    let rects: Vec<PxRect> = to.overlays().iter().map(|o| o.rect).collect();
    assert_eq!(
        rects,
        [
            // The buffer's own rectangle, either side of the cells copied.
            Rect::new(0, 0, 8, 32),
            Rect::new(24, 0, 8, 32),
            // `from`'s bar, over the cells copied only.
            Rect::new(8, 0, 16, 16),
        ]
    );
    // Clipped to the buffers.
    let mut corner = frame(4, 2, 'b');
    corner.copy_from(&from, Rect::new(3, 1, 10, 10));
    assert_eq!([row(&corner, 0), row(&corner, 1)], ["bbbb", "bbba"]);
    // Cells of another size: nothing.
    let other = GlyphBuffer::with_spec(
        ConsoleSpec {
            cell_w: 16,
            ..ConsoleSpec::text(4, 2)
        },
        Cell::new('c', INK, PAPER),
    );
    let before = to.clone();
    to.copy_from(&other, to.bounds());
    assert_eq!(to, before);
}

#[test]
fn a_sprite_keeps_its_picture_and_shows_only_over_the_cells_copied() {
    let mut from = frame(4, 2, 'a');
    from.add_sprite(sprite(Rect::new(4, 4, 16, 16)));
    let mut to = frame(4, 2, 'b');
    to.copy_from(&from, Rect::new(1, 0, 1, 2));
    let [copied] = to.sprites()[..] else {
        panic!("{:?}", to.sprites());
    };
    assert_eq!(copied.clip, Rect::new(8, 4, 8, 16));
    assert_eq!(
        (copied.dest, copied.src),
        (Rect::new(4, 4, 16, 16), Rect::new(0, 0, 16, 16))
    );
}

#[test]
fn a_sprite_with_a_base_comes_over_its_base_and_goes_with_it() {
    // A unit standing on cells (2, 1) and (3, 1), its head in row 0.
    let unit = Sprite {
        base: Some(Rect::new(16, 16, 16, 16)),
        ..sprite(Rect::new(16, 10, 16, 20))
    };
    let mut from = frame(8, 4, 'a');
    from.add_sprite(unit);
    let mut to = frame(8, 4, 'b');
    to.copy_from(&from, Rect::new(2, 1, 2, 1));
    let [copied] = to.sprites()[..] else {
        panic!("{:?}", to.sprites());
    };
    assert_eq!(copied.clip, Rect::new(16, 16, 16, 14));
    assert_eq!((copied.dest, copied.base), (unit.dest, unit.base));
    // Copying blank cells over the base takes the head too.
    to.add_sprite(unit);
    to.copy_from(&frame(8, 4, 'c'), Rect::new(2, 1, 2, 1));
    assert_eq!(to.sprites(), []);
}

#[test]
fn a_text_run_comes_with_its_sprites_and_is_cut_with_them() {
    let style = TextStyle::new(fonts().1);
    let mut from = frame(8, 4, ' ');
    from.add_text(&face(), "B", (0, 0), &style);
    from.add_text(&face(), "V", (8, 16), &style);
    let mut to = frame(8, 4, ' ');
    to.add_text(&face(), "A", (40, 40), &style);
    to.copy_from(&from, Rect::new(0, 0, 1, 1));
    let texts: Vec<(&str, bool)> = to
        .texts()
        .iter()
        .map(|r| (r.text.as_str(), r.cut))
        .collect();
    assert_eq!(texts, [("A", false), ("B", false)]);
    let tags: Vec<Option<usize>> = to
        .sprites()
        .iter()
        .map(|s| s.text.map(TextRunId::index))
        .collect();
    assert_eq!(tags, [Some(0), Some(1)]);
    // Blank cells over the `A`: its run goes, and `B`'s is renumbered.
    to.copy_from(&frame(8, 4, ' '), Rect::new(5, 2, 1, 1));
    let texts: Vec<&str> = to.texts().iter().map(|r| r.text.as_str()).collect();
    assert_eq!(texts, ["B"]);
    // Part of a run: it comes, cut.
    let mut wide = frame(4, 1, ' ');
    wide.add_text(&face(), "AB", (10, 0), &style);
    let mut part = frame(4, 1, ' ');
    part.copy_from(&wide, Rect::new(1, 0, 1, 1));
    assert!(part.texts()[0].cut, "{:?}", part.texts());
    assert_eq!(part.texts()[0].rect, wide.texts()[0].rect);
}

#[test]
fn a_wide_character_comes_whole_or_as_a_space() {
    let widths = CellWidths::wide(['あ', 'い']);
    let mut from = frame(4, 1, ' ').with_widths(widths.clone());
    from.print(0, 0, "あい", INK, PAPER);
    let mut to = frame(4, 1, 'b').with_widths(widths);
    // Cell 1 is the second half of `あ`, cell 2 the first of `い`.
    to.copy_from(&from, Rect::new(1, 0, 2, 1));
    assert_eq!(row(&to, 0), "b  b");
    to.copy_from(&from, Rect::new(2, 0, 2, 1));
    assert_eq!(to.get(2, 0).map(|c| c.glyph), Some('い'));
    assert!(to.get(3, 0).is_some_and(Cell::is_continuation)); // A narrow cell after a wide character's second half comes as it is.
    let mut narrow = frame(5, 1, ' ').with_widths(CellWidths::wide(['あ']));
    narrow.print(0, 0, "あx", INK, PAPER);
    let mut copied = frame(5, 1, 'b');
    copied.copy_from(&narrow, Rect::new(0, 0, 3, 1));
    assert_eq!(copied.get(2, 0).map(|c| c.glyph), Some('x'));
}

/// What covers each pixel of `buf`, in draw order: each item's kind and
/// colour (a sprite is `sprite`), row by row.
fn coverage(buf: &GlyphBuffer) -> Vec<Vec<String>> {
    let (w, h) = (buf.pixel_bounds().w, buf.pixel_bounds().h);
    (0..h)
        .flat_map(|y| (0..w).map(move |x| (x, y)))
        .map(|(x, y)| {
            buf.items()
                .iter()
                .filter(|item| item.visible().contains(x, y))
                .map(|item| match item {
                    Item::Rect(o) => format!("{:?} {:?}", o.layer, o.color),
                    _ => format!("{:?} sprite", item.layer()),
                })
                .collect()
        })
        .collect()
}

#[test]
fn many_rectangles_cut_the_item_list_once_and_copy_as_one_by_one() {
    let mut from = frame(8, 3, 'a');
    from.add_overlay(Overlay::new(Rect::new(4, 4, 40, 30), INK, Layer::Over));
    let mut to = frame(8, 3, 'b');
    to.add_overlay(Overlay::new(to.pixel_bounds(), PAPER, Layer::Under));
    to.add_sprite(sprite(Rect::new(0, 0, 64, 48)));
    let rects = [
        Rect::new(0, 0, 1, 1),
        Rect::new(2, 0, 3, 1),
        Rect::new(1, 1, 1, 1),
        Rect::new(2, 2, 3, 1),
        Rect::new(6, 2, 2, 1),
    ];
    let mut each = to.clone();
    for rect in rects {
        each.copy_from(&from, rect);
    }
    // Counted with `std` only (a thread's count).
    #[cfg(feature = "std")]
    let before = rebuilds::so_far();
    to.copy_cells_from(&from, &rects);
    #[cfg(feature = "std")]
    assert_eq!(rebuilds::so_far() - before, 1);
    // The same cells, and the same items over each pixel in the same order,
    // cut into other rectangles.
    let rows = |b: &GlyphBuffer| (0..3).map(|y| row(b, y)).collect::<Vec<_>>();
    assert_eq!(rows(&to), rows(&each));
    assert_eq!(coverage(&to), coverage(&each));
}

#[test]
fn many_rectangles_take_a_based_sprites_head_with_its_base() {
    let unit = Sprite {
        base: Some(Rect::new(16, 16, 16, 16)),
        ..sprite(Rect::new(16, 10, 16, 20))
    };
    let mut to = frame(8, 4, 'b');
    to.add_sprite(unit);
    let blank = frame(8, 4, ' ');
    to.copy_cells_from(&blank, &[Rect::new(2, 1, 2, 1), Rect::new(6, 3, 1, 1)]);
    assert_eq!(to.sprites(), []);
}

#[test]
fn a_copy_keeps_the_buffers_own_pictures_and_brings_only_those_it_shows() {
    use crate::frame::{Painted, PaintedId, PaintedSprite};
    let (shared, unseen) = (PaintedId::new("shared"), PaintedId::new("unseen"));
    let src = Rect::new(0, 0, 1, 1);
    let mut from = frame(4, 2, 'a');
    from.pictures_mut().insert(shared, Painted::rgba(1, 1));
    from.pictures_mut().insert(unseen, Painted::rgba(1, 1));
    from.add_painted(PaintedSprite::new(
        shared,
        src,
        Rect::new(0, 0, 8, 16),
        Layer::Over,
    ));
    from.add_painted(PaintedSprite::new(
        unseen,
        src,
        Rect::new(24, 16, 8, 16),
        Layer::Over,
    ));
    let mut to = frame(4, 2, 'b');
    to.pictures_mut().insert(shared, Painted::rgba(2, 2));
    to.copy_from(&from, Rect::new(0, 0, 1, 1));
    assert_eq!(to.painted_sprites().len(), 1);
    assert_eq!(to.pictures().get(shared).map(Painted::size), Some((2, 2)));
    assert!(to.pictures().get(unseen).is_none());
}

#[test]
fn a_copy_cuts_the_buffers_items_as_a_fill_does() {
    let mut to = frame(4, 2, 'b');
    to.add_overlay(Overlay::new(to.pixel_bounds(), PAPER, Layer::Under));
    let mut filled = to.clone();
    filled.fill_rect(Rect::new(1, 0, 2, 1), Cell::new('a', INK, PAPER));
    to.copy_from(&frame(4, 2, 'a'), Rect::new(1, 0, 2, 1));
    assert_eq!(to, filled);
}

#[test]
fn a_piece_brought_goes_under_the_buffers_items_drawn_over_it() {
    let mut from = frame(4, 2, 'a');
    from.add_overlay(Overlay::new(Rect::new(0, 0, 8, 16), INK, Layer::Over));
    let mut to = frame(4, 2, 'b');
    let high =
        Overlay::new(Rect::new(24, 0, 8, 16), PAPER, Layer::Over).with_sort(SortKey::band(1));
    to.add_overlay(high);
    let mut placed = to.clone();
    placed.add_overlay(from.overlays()[0]);
    placed.seal();
    to.copy_from(&from, Rect::new(0, 0, 1, 1));
    assert_eq!(to.overlays(), [from.overlays()[0], high]);
    assert_eq!(to.items(), placed.items());
}

#[test]
fn the_mask_of_the_cells_copied_ends_at_the_buffers_edges() {
    let mask = super::copy::Mask::new(
        ConsoleSpec::text(4, 2),
        &[Rect::new(3, 0, 1, 1), Rect::new(0, 1, 1, 1)],
    );
    assert!(mask.is_taken(3, 0) && mask.is_taken(0, 1));
    // Past the row's end is no cell of the next row.
    assert!(!mask.is_taken(4, 0));
    assert!(!mask.is_taken(-1, 1));
    assert!(!mask.is_taken(0, 2));
    assert!(mask.meets(Rect::new(20, 0, 8, 4)) && !mask.meets(Rect::new(8, 0, 8, 32)));
}

#[test]
fn cells_copied_away_from_a_run_leave_it_whole() {
    let style = TextStyle::new(fonts().1);
    let mut to = frame(8, 4, ' ');
    to.add_text(&face(), "A", (40, 40), &style);
    let before = to.clone();
    to.copy_cells_from(
        &frame(8, 4, ' '),
        &[Rect::new(0, 0, 1, 1), Rect::new(2, 0, 1, 1)],
    );
    assert!(!to.texts()[0].cut);
    assert_eq!(to, before);
}
