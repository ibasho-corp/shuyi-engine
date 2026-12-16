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

/// Each cell of `out` as the frame it shows: `f` from `from`, `t` from
/// `to`, `.` the blank cells of `THROUGH`, `?` none of them; rows split
/// by `/`.
fn sources(out: &GlyphBuffer, from: &GlyphBuffer, to: &GlyphBuffer) -> String {
    let blank = Cell::new(' ', THROUGH, THROUGH);
    let rows = (0..i32::from(out.height())).map(|y| {
        (0..i32::from(out.width()))
            .map(|x| match out.get(x, y) {
                Some(c) if Some(c) == from.get(x, y) => 'f',
                Some(c) if Some(c) == to.get(x, y) => 't',
                Some(c) if *c == blank => '.',
                _ => '?',
            })
            .collect::<String>()
    });
    rows.collect::<Vec<_>>().join("/")
}

/// The sources of `look` composed from a frame of `a`s to one of `b`s,
/// 4 × 4 cells, at each of `permilles`.
fn played(look: TransitionLook, permilles: [u16; 5]) -> [String; 5] {
    let (from, to) = (frame(4, 4, 'a'), frame(4, 4, 'b'));
    permilles.map(|p| sources(&composed(look, &from, &to, p), &from, &to))
}

const STEPS: [u16; 5] = [0, 250, 500, 750, 1000];

#[test]
fn a_wipe_and_a_dissolve_have_a_name_a_length_and_a_colour() {
    let wipe = TransitionLook::wipe(300, Edge::Top);
    assert_eq!(
        (wipe.name(), wipe.ms(), wipe.is_cut()),
        ("wipe", 300, false)
    );
    assert_eq!(
        wipe.through(INK),
        TransitionLook::Wipe {
            ms: 300,
            edge: Edge::Top,
            through: Some(INK)
        }
    );
    let dissolve = TransitionLook::dissolve(400);
    assert_eq!((dissolve.name(), dissolve.ms()), ("dissolve", 400));
    assert_eq!(
        dissolve.through(INK),
        TransitionLook::Dissolve {
            ms: 400,
            through: Some(INK)
        }
    );
    assert!(TransitionLook::dissolve(0).is_cut());
}

#[test]
fn a_wipe_brings_the_new_frame_in_from_its_edge() {
    let wipe = |edge| played(TransitionLook::wipe(400, edge), STEPS);
    assert_eq!(
        wipe(Edge::Left),
        [
            "ffff/ffff/ffff/ffff",
            "tfff/tfff/tfff/tfff",
            "ttff/ttff/ttff/ttff",
            "tttf/tttf/tttf/tttf",
            "tttt/tttt/tttt/tttt",
        ]
    );
    assert_eq!(wipe(Edge::Right)[1], "ffft/ffft/ffft/ffft");
    assert_eq!(wipe(Edge::Top)[2], "tttt/tttt/ffff/ffff");
    assert_eq!(wipe(Edge::Bottom)[3], "ffff/tttt/tttt/tttt");
    // Through a colour: blank cells come in over the old frame, then the
    // new frame over them.
    let through = played(
        TransitionLook::wipe(400, Edge::Left).through(THROUGH),
        STEPS,
    );
    assert_eq!(
        through,
        [
            "ffff/ffff/ffff/ffff",
            "..ff/..ff/..ff/..ff",
            "..../..../..../....",
            "tt../tt../tt../tt..",
            "tttt/tttt/tttt/tttt",
        ]
    );
}

#[test]
fn a_dissolve_shows_the_new_frames_cells_in_the_bayer_order() {
    assert_eq!(
        played(TransitionLook::dissolve(400), STEPS),
        [
            "ffff/ffff/ffff/ffff",
            "tftf/ffff/tftf/ffff",
            "tftf/ftft/tftf/ftft",
            "tttt/ftft/tttt/ftft",
            "tttt/tttt/tttt/tttt",
        ]
    );
    let through = played(TransitionLook::dissolve(400).through(THROUGH), STEPS);
    assert_eq!(
        through,
        [
            "ffff/ffff/ffff/ffff",
            ".f.f/f.f./.f.f/f.f.",
            "..../..../..../....",
            "t.t./.t.t/t.t./.t.t",
            "tttt/tttt/tttt/tttt",
        ]
    );
}

#[test]
fn the_cells_kept_from_the_old_frame_are_whole_rectangles_inside_it() {
    let r = Rect::new;
    let wipe = |edge, permille| old_cells(TransitionLook::wipe(400, edge), 4, 4, permille);
    assert_eq!(wipe(Edge::Left, 250), [r(1, 0, 3, 4)]);
    assert_eq!(wipe(Edge::Right, 250), [r(0, 0, 3, 4)]);
    assert_eq!(wipe(Edge::Top, 500), [r(0, 2, 4, 2)]);
    assert_eq!(wipe(Edge::Bottom, 750), [r(0, 0, 4, 1)]);
    assert_eq!(wipe(Edge::Left, 1000), []);
    let dissolve = |permille| old_cells(TransitionLook::dissolve(400), 4, 4, permille);
    // At 0, one rectangle, the whole frame; at 1000, none.
    assert_eq!(dissolve(0), [r(0, 0, 4, 4)]);
    assert_eq!(dissolve(1000), []);
    // At 750 (ranks 12 to 15 kept), runs of one cell, ending at the edge.
    assert_eq!(
        dissolve(750),
        [r(0, 1, 1, 1), r(2, 1, 1, 1), r(0, 3, 1, 1), r(2, 3, 1, 1)]
    );
}

#[test]
fn a_dissolve_takes_the_items_with_their_cells_and_cuts_its_list_once() {
    // An item over all of each frame.
    let whole = |glyph, color| {
        let mut buf = GlyphBuffer::new(80, 30, Cell::new(glyph, INK, PAPER));
        buf.add_overlay(Overlay::new(buf.pixel_bounds(), color, Layer::Under));
        buf
    };
    let (from, to) = (whole('a', INK), whole('b', PAPER));
    // Counted with `std` only (a thread's count).
    #[cfg(feature = "std")]
    let before = crate::frame::glyph_buffer::rebuilds::so_far();
    let out = composed(TransitionLook::dissolve(400), &from, &to, 500);
    #[cfg(feature = "std")]
    assert_eq!(crate::frame::glyph_buffer::rebuilds::so_far() - before, 1);
    // Every cell is covered by its own frame's item, whole, and by no other.
    for (x, y, cell, _) in out.glyphs() {
        let px = Rect::new(x * 8, y * 16, 8, 16);
        let color = if cell.glyph == 'a' { INK } else { PAPER };
        let over: Vec<Rgb> = out
            .overlays()
            .iter()
            .filter(|o| o.rect.intersect(&px).is_some())
            .map(|o| o.color)
            .collect();
        assert_eq!(over, [color], "({x}, {y})");
    }
    assert_eq!(
        out.transition_note(),
        Some(TransitionNote::new("dissolve", 500))
    );
}

#[test]
fn a_see_through_cell_from_the_old_frame_shows_the_new_frames_backdrop() {
    let mut from = frame(4, 2, 'a');
    from.set(0, 0, Cell::see_through('s', INK));
    let mut to = frame(4, 2, 'b');
    let scene = GlyphBuffer::new(4, 2, Cell::new('~', INK, PAPER));
    to.set_backdrop(
        alloc::rc::Rc::new(scene),
        Rect::new(0, 0, 4, 2),
        (0.0, 0.0),
        1,
    );
    let out = composed(TransitionLook::wipe(400, Edge::Right), &from, &to, 250);
    assert_eq!(out.get(0, 0), Some(&Cell::see_through('s', INK)));
    assert_eq!(out.backdrop(), to.backdrop());
}

#[test]
fn a_look_through_a_colour_has_no_backdrop_until_half_way() {
    let from = frame(4, 2, 'a');
    let mut to = frame(4, 2, 'b');
    let scene = GlyphBuffer::new(4, 2, Cell::new('~', INK, PAPER));
    to.set_backdrop(
        alloc::rc::Rc::new(scene),
        Rect::new(0, 0, 4, 2),
        (0.0, 0.0),
        1,
    );
    for look in [
        TransitionLook::wipe(400, Edge::Left),
        TransitionLook::dissolve(400),
    ] {
        let look = look.through(THROUGH);
        // Half way the frame is all blank cells; from there on, the new
        // frame's backdrop is behind them.
        for (permille, backdrop) in [(499, false), (500, true), (750, true)] {
            let out = composed(look, &from, &to, permille);
            assert_eq!(out.backdrop().is_some(), backdrop, "{look:?} at {permille}");
        }
        let half = composed(look, &from, &to, 500);
        assert_eq!(sources(&half, &from, &to), "..../....");
    }
}

/// A random frame: its cells' glyphs, from `glyphs`, and a few
/// rectangles of `color`.
fn random_frame(
    glyphs: core::ops::RangeInclusive<char>,
    color: Rgb,
) -> impl Strategy<Value = GlyphBuffer> {
    (
        proptest::collection::vec(prop::char::range(*glyphs.start(), *glyphs.end()), 12),
        proptest::collection::vec((0i32..32, 0i32..48, 1i32..16, 1i32..16), 0..4),
    )
        .prop_map(move |(glyphs, rects)| {
            let mut buf = GlyphBuffer::new(4, 3, Cell::new(' ', INK, PAPER));
            for (i, glyph) in (0i32..).zip(glyphs) {
                buf.set(i % 4, i / 4, Cell::new(glyph, INK, PAPER));
            }
            for (x, y, w, h) in rects {
                buf.add_overlay(Overlay::new(Rect::new(x, y, w, h), color, Layer::Under));
            }
            buf
        })
}

/// A random frame: its cells' glyphs and a few rectangles.
fn any_frame() -> impl Strategy<Value = GlyphBuffer> {
    random_frame('a'..='e', INK)
}

/// Any wipe or dissolve, through a colour or not.
fn any_per_cell_look() -> impl Strategy<Value = TransitionLook> {
    let edge = prop_oneof![
        Just(Edge::Left),
        Just(Edge::Right),
        Just(Edge::Top),
        Just(Edge::Bottom)
    ];
    (edge, 1u16..2000, any::<bool>(), any::<bool>()).prop_map(|(edge, ms, wipe, through)| {
        let look = if wipe {
            TransitionLook::wipe(ms, edge)
        } else {
            TransitionLook::dissolve(ms)
        };
        if through { look.through(THROUGH) } else { look }
    })
}

/// The cells `out` takes from `to` (`t` in [`sources`]), by index.
fn from_to(out: &GlyphBuffer, from: &GlyphBuffer, to: &GlyphBuffer) -> Vec<bool> {
    sources(out, from, to)
        .chars()
        .filter(|&c| c != '/')
        .map(|c| c == 't')
        .collect()
}

/// From's rectangles are `FROM_INK`, to's `PAPER`.
const FROM_INK: Rgb = Rgb::new(1, 2, 3);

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
        // At the ends, the frames themselves; a fade of 0 ms is a cut, the
        // new frame at once (Windows CI found `ms = 0` failing the first end).
        let start = if look.is_cut() { &to } else { &from };
        prop_assert_eq!(shown(&composed(look, &from, &to, 0)), shown(start));
        prop_assert_eq!(shown(&composed(look, &from, &to, 1000)), shown(&to));
        // Pure.
        prop_assert_eq!(&out, &composed(look, &from, &to, permille));
    }

    #[test]
    fn each_cell_and_item_of_a_wipe_or_a_dissolve_is_one_frames(
        from in random_frame('a'..='e', FROM_INK),
        to in random_frame('f'..='j', PAPER),
        look in any_per_cell_look(),
        permille in 0u16..=1000,
    ) {
        let out = composed(look, &from, &to, permille);
        let map = sources(&out, &from, &to);
        prop_assert!(!map.contains('?'), "{}", map);
        // Each item lies over cells of its own frame (`.` cells have none).
        let cells: Vec<char> = map.chars().filter(|&c| c != '/').collect();
        for item in out.items() {
            let own = if item_color(item) == FROM_INK { 'f' } else { 't' };
            let seen = item.visible();
            for y in seen.y / 16..(seen.y + seen.h + 15) / 16 {
                for x in seen.x / 8..(seen.x + seen.w + 7) / 8 {
                    let at = usize::try_from(y * 4 + x).unwrap();
                    prop_assert_eq!(cells[at], own, "{:?} over ({}, {})", seen, x, y);
                }
            }
        }
        // At the ends, the frames' cells and items.
        prop_assert_eq!(shown(&composed(look, &from, &to, 0)), shown(&from));
        prop_assert_eq!(shown(&composed(look, &from, &to, 1000)), shown(&to));
        // Pure.
        prop_assert_eq!(&out, &composed(look, &from, &to, permille));
    }

    #[test]
    fn the_new_frames_cells_never_go_as_a_wipe_or_a_dissolve_plays(
        from in random_frame('a'..='e', FROM_INK),
        to in random_frame('f'..='j', PAPER),
        look in any_per_cell_look(),
        a in 0u16..=1000,
        b in 0u16..=1000,
    ) {
        let (early, late) = (a.min(b), a.max(b));
        let shows = |p| from_to(&composed(look, &from, &to, p), &from, &to);
        let (early, late) = (shows(early), shows(late));
        for (i, (e, l)) in early.iter().zip(&late).enumerate() {
            prop_assert!(!e || *l, "cell {} went", i);
        }
    }

    #[test]
    fn progress_never_falls_as_time_goes_on(ms in 0u16..5000, a in 0u32..10_000, b in 0u32..10_000) {
        let (early, late) = (a.min(b), a.max(b));
        prop_assert!(progress(early, ms) <= progress(late, ms));
        prop_assert!(progress(late, ms) <= 1000);
    }
}

/// A rectangle's colour.
fn item_color(item: &crate::frame::Item) -> Rgb {
    match item {
        crate::frame::Item::Rect(o) => o.color,
        _ => unreachable!("only rectangles are drawn: {item:?}"),
    }
}
