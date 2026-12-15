use proptest::prelude::*;

use super::*;
use crate::frame::console::ConsoleSpec;
use crate::frame::glyph_buffer::{Cell, Layer, Overlay, Rect};

const INK: Rgb = Rgb::new(200, 200, 200);
const PAPER: Rgb = Rgb::new(10, 20, 30);
const THROUGH: Rgb = Rgb::new(0, 0, 0);

/// A `w × h` frame of `glyph`, with a rectangle over its first cell.
fn frame(w: u16, h: u16, glyph: char) -> GlyphBuffer {
    let mut buf = GlyphBuffer::new(w, h, Cell::new(glyph, INK, PAPER));
    buf.add_overlay(Overlay::new(Rect::new(0, 0, 8, 16), INK, Layer::Over));
    buf
}

/// `to` composed from `from` at `permille`.
fn composed(
    look: TransitionLook,
    from: &GlyphBuffer,
    to: &GlyphBuffer,
    permille: u16,
) -> GlyphBuffer {
    let mut out = to.clone();
    compose(look, from, &mut out, permille);
    out
}

/// The cells and items of `buf`, what a look takes from a frame.
fn shown(buf: &GlyphBuffer) -> (Vec<Cell>, Vec<crate::frame::Item>) {
    let cells = buf.glyphs().map(|(_, _, c, _)| *c).collect();
    (cells, buf.items().to_vec())
}

#[test]
fn progress_eases_in_and_out_and_ends_at_a_thousand() {
    assert_eq!(progress(0, 400), 0);
    assert_eq!(progress(200, 400), 500);
    assert_eq!(progress(300, 400), 844);
    assert_eq!(progress(400, 400), 1000);
    assert_eq!(progress(u32::MAX, 400), 1000);
    assert_eq!(progress(0, 0), 1000);
    assert_eq!(progress(u32::MAX, u16::MAX), 1000);
}

#[test]
fn a_look_has_a_name_a_length_and_a_colour() {
    let fade = TransitionLook::fade(400, THROUGH);
    assert_eq!(
        (fade.name(), fade.ms(), fade.is_cut()),
        ("fade", 400, false)
    );
    assert_eq!(fade.through(INK), TransitionLook::fade(400, INK));
    let cut = TransitionLook::default();
    assert_eq!((cut.name(), cut.ms(), cut.is_cut()), ("cut", 0, true));
    assert_eq!(cut.through(INK), TransitionLook::Cut);
    assert!(TransitionLook::fade(0, THROUGH).is_cut());
}

#[test]
fn a_fade_shows_the_old_frame_then_the_veil_then_the_new_frame() {
    let (from, to) = (frame(5, 3, 'a'), frame(5, 3, 'b'));
    let look = TransitionLook::fade(400, THROUGH);
    let veil = |permille| composed(look, &from, &to, permille).veil().map(|v| v.alpha);
    let cells = |permille| shown(&composed(look, &from, &to, permille));
    assert_eq!(
        [0, 250, 499, 500, 750, 1000].map(veil),
        [0, 127, 254, 255, 127, 0].map(Some)
    );
    for permille in [0, 250, 499] {
        assert_eq!(cells(permille), shown(&from), "{permille}");
    }
    for permille in [500, 750, 1000] {
        assert_eq!(cells(permille), shown(&to), "{permille}");
    }
    let note = composed(look, &from, &to, 250).transition_note();
    assert_eq!(note, Some(TransitionNote::new("fade", 250)));
    // Past the end counts as the end.
    assert_eq!(
        composed(look, &from, &to, 4000),
        composed(look, &from, &to, 1000)
    );
}

#[test]
fn a_cut_and_frames_of_two_sizes_leave_the_new_frame_as_drawn() {
    let (from, to) = (frame(5, 3, 'a'), frame(5, 3, 'b'));
    assert_eq!(composed(TransitionLook::Cut, &from, &to, 250), to);
    let fade = TransitionLook::fade(400, THROUGH);
    assert_eq!(
        composed(TransitionLook::fade(0, THROUGH), &from, &to, 250),
        to
    );
    let other = GlyphBuffer::with_spec(ConsoleSpec::text(4, 3), Cell::new('c', INK, PAPER));
    assert_eq!(composed(fade, &other, &to, 250), to);
}

#[test]
fn the_new_frame_keeps_its_widths_and_pictures() {
    use shuyi_assets::font::CellWidths;
    let from = frame(5, 3, 'a');
    let mut to = frame(5, 3, 'b').with_widths(CellWidths::NARROW);
    let id = crate::frame::PaintedId::new("kept");
    to.pictures_mut()
        .insert(id, crate::frame::Painted::rgba(1, 1));
    compose(TransitionLook::fade(400, THROUGH), &from, &mut to, 100);
    assert!(to.pictures().get(id).is_some());
    assert_eq!(shown(&to), shown(&from));
}

/// A random frame: its cells' glyphs and a few rectangles.
fn any_frame() -> impl Strategy<Value = GlyphBuffer> {
    (
        proptest::collection::vec(prop::char::range('a', 'e'), 12),
        proptest::collection::vec((0i32..32, 0i32..48, 1i32..16, 1i32..16), 0..4),
    )
        .prop_map(|(glyphs, rects)| {
            let mut buf = GlyphBuffer::new(4, 3, Cell::new(' ', INK, PAPER));
            for (i, glyph) in (0i32..).zip(glyphs) {
                buf.set(i % 4, i / 4, Cell::new(glyph, INK, PAPER));
            }
            for (x, y, w, h) in rects {
                buf.add_overlay(Overlay::new(Rect::new(x, y, w, h), INK, Layer::Under));
            }
            buf
        })
}

proptest! {
    #[test]
    fn a_composite_shows_one_frame_whole_at_every_progress(
        from in any_frame(),
        to in any_frame(),
        ms in 0u16..2000,
        permille in 0u16..=1000,
    ) {
        let look = TransitionLook::fade(ms, THROUGH);
        let out = composed(look, &from, &to, permille);
        let whole = shown(&out);
        prop_assert!(whole == shown(&from) || whole == shown(&to));
        // At the ends, the frames themselves.
        prop_assert_eq!(shown(&composed(look, &from, &to, 0)), shown(&from));
        prop_assert_eq!(shown(&composed(look, &from, &to, 1000)), shown(&to));
        // Pure.
        prop_assert_eq!(&out, &composed(look, &from, &to, permille));
    }

    #[test]
    fn progress_never_falls_as_time_goes_on(ms in 0u16..5000, a in 0u32..10_000, b in 0u32..10_000) {
        let (early, late) = (a.min(b), a.max(b));
        prop_assert!(progress(early, ms) <= progress(late, ms));
        prop_assert!(progress(late, ms) <= 1000);
    }
}
