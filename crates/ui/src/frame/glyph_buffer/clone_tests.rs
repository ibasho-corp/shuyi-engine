//! A frame copied into another with `clone_from` (ticket 4119): the same
//! as a fresh clone, in the memory the copy already had.
use proptest::prelude::*;

use super::*;
use crate::frame::hit::WidgetKey;
use crate::frame::painted::{Painted, PaintedId};
use crate::frame::text::TextStyle;
use crate::frame::text::test_font::{face, fonts};

const WHITE: Rgb = Rgb::new(255, 255, 255);
const BLACK: Rgb = Rgb::new(0, 0, 0);
const PICTURES: [PaintedId; 2] = [PaintedId::new("one"), PaintedId::new("two")];

/// One thing drawn into a frame.
#[derive(Clone, Debug)]
enum Op {
    Glyph(u8, u8, char),
    Style(u8, u8),
    Overlay(u8, u8),
    Hit(u8, u8),
    Text(u8, u8, String),
    Picture(usize, u8, u8),
    Caret(u8, u8),
}

fn op() -> impl Strategy<Value = Op> {
    prop_oneof![
        (any::<u8>(), any::<u8>(), proptest::char::range('a', 'z'))
            .prop_map(|(x, y, c)| Op::Glyph(x, y, c)),
        (any::<u8>(), any::<u8>()).prop_map(|(x, y)| Op::Style(x, y)),
        (any::<u8>(), any::<u8>()).prop_map(|(x, y)| Op::Overlay(x, y)),
        (any::<u8>(), any::<u8>()).prop_map(|(x, y)| Op::Hit(x, y)),
        (any::<u8>(), any::<u8>(), "[AVé]{1,4}").prop_map(|(x, y, t)| Op::Text(x, y, t)),
        (0..PICTURES.len(), 1..9u8, any::<u8>()).prop_map(|(i, w, b)| Op::Picture(i, w, b)),
        (any::<u8>(), any::<u8>()).prop_map(|(x, y)| Op::Caret(x, y)),
    ]
}

/// A `w × h` frame with `ops` drawn into it.
fn frame(width: u16, height: u16, ops: &[Op]) -> GlyphBuffer {
    let mut buf = GlyphBuffer::new(width, height, Cell::new(' ', WHITE, BLACK));
    let cell = |x: u8, y: u8| {
        (
            i32::from(x) % i32::from(width),
            i32::from(y) % i32::from(height),
        )
    };
    for op in ops {
        match op {
            Op::Glyph(x, y, glyph) => {
                let (x, y) = cell(*x, *y);
                buf.set(x, y, Cell::new(*glyph, WHITE, BLACK));
            }
            Op::Style(x, y) => {
                let (x, y) = cell(*x, *y);
                buf.set_glyph_style(x, y, GlyphStyle::new(1, 0, true));
            }
            Op::Overlay(x, y) => {
                let (x, y) = cell(*x, *y);
                let rect = PxRect::new(x * 8, y * 16, 8, 16);
                buf.add_overlay(Overlay::new(rect, WHITE, Layer::Over));
            }
            Op::Hit(x, y) => {
                let (x, y) = cell(*x, *y);
                buf.hit(PxRect::new(x * 8, y * 16, 8, 16), WidgetKey(1), 0);
            }
            Op::Text(x, y, text) => {
                let (x, y) = cell(*x, *y);
                let mut style = TextStyle::new(fonts().1);
                style.color = Some(WHITE);
                buf.add_text(&face(), text, (x * 8, y * 16), &style);
            }
            Op::Picture(i, side, byte) => {
                let picture = buf
                    .pictures_mut()
                    .update(PICTURES[*i], Painted::rgba(u16::from(*side), 2));
                picture.pixels_mut().fill(*byte);
            }
            Op::Caret(x, y) => {
                let (x, y) = cell(*x, *y);
                buf.set_text_caret(x, y);
            }
        }
    }
    buf
}

/// Whether `a` holds the same as `b`, its hits included (which `==`
/// leaves out) and each picture's revision.
fn same(a: &GlyphBuffer, b: &GlyphBuffer) -> bool {
    a == b && a.hits() == b.hits() && a.pictures() == b.pictures() && a.items() == b.items()
}

proptest! {
    #[test]
    fn clone_from_is_a_clone(
        size_a in (1..12u16, 1..6u16),
        size_b in (1..12u16, 1..6u16),
        ops_a in prop::collection::vec(op(), 0..16),
        ops_b in prop::collection::vec(op(), 0..16),
    ) {
        let mut a = frame(size_a.0, size_a.1, &ops_a);
        let b = frame(size_b.0, size_b.1, &ops_b);
        let cells = a.cells.as_ptr();
        a.clone_from(&b);
        prop_assert!(same(&a, &b.clone()));
        if size_a == size_b {
            prop_assert_eq!(a.cells.as_ptr(), cells);
        }
    }
}

#[test]
fn a_size_change_and_an_empty_source_copy_whole() {
    let big = frame(
        9,
        5,
        &[Op::Text(1, 1, "AV".into()), Op::Hit(2, 2), Op::Style(3, 3)],
    );
    let small = GlyphBuffer::new(2, 1, Cell::new(' ', WHITE, BLACK));
    let mut a = big.clone();
    a.clone_from(&small);
    assert!(same(&a, &small));
    assert_eq!((a.width(), a.height(), a.cells.len()), (2, 1, 2));
    assert!(a.hits().is_empty() && a.items().is_empty() && a.runs.is_none());
    a.clone_from(&big);
    assert!(same(&a, &big));
}

#[test]
fn a_frame_copied_again_keeps_its_memory() {
    let ops = [
        Op::Text(0, 0, "AVA".into()),
        Op::Overlay(1, 1),
        Op::Hit(1, 1),
        Op::Style(2, 2),
        Op::Picture(0, 8, 7),
    ];
    let source = frame(10, 4, &ops);
    let mut copy = source.clone();
    let cells = copy.cells.as_ptr();
    let items = copy.items.as_ptr();
    let text = copy.runs.as_deref().map(|runs| runs.0[0].text.as_ptr());
    let pixels = copy
        .pictures()
        .get(PICTURES[0])
        .map(|p| p.pixels().as_ptr());
    let mut next = source.clone();
    if let Some(picture) = next.pictures_mut().get_mut(PICTURES[0]) {
        picture.pixels_mut().fill(9);
    }
    copy.clone_from(&next);
    assert!(same(&copy, &next));
    assert_eq!(copy.cells.as_ptr(), cells);
    assert_eq!(copy.items.as_ptr(), items);
    assert_eq!(
        copy.runs.as_deref().map(|runs| runs.0[0].text.as_ptr()),
        text
    );
    assert_eq!(
        copy.pictures()
            .get(PICTURES[0])
            .map(|p| p.pixels().as_ptr()),
        pixels
    );
}

#[test]
fn a_picture_put_in_again_at_the_same_revision_is_still_copied() {
    let mut source = GlyphBuffer::new(4, 2, Cell::new(' ', WHITE, BLACK));
    source
        .pictures_mut()
        .insert(PICTURES[0], Painted::rgba(2, 2));
    let mut copy = source.clone();
    source.pictures_mut().remove(PICTURES[0]);
    let mut again = Painted::rgba(2, 2);
    again.pixels_mut().fill(5);
    source.pictures_mut().insert(PICTURES[0], again);
    // The copy's picture moves once too: the two revisions meet again.
    if let Some(picture) = copy.pictures_mut().get_mut(PICTURES[0]) {
        picture.pixels_mut()[0] = 1;
    }
    assert_eq!(
        copy.pictures().get(PICTURES[0]).map(Painted::revision),
        source.pictures().get(PICTURES[0]).map(Painted::revision),
    );
    copy.clone_from(&source);
    assert!(same(&copy, &source));
}
