//! How fast a fill cuts, timed by the clock, so only with `std`: the cut
//! before 4118 against today's, run by hand.
#![cfg(feature = "std")]

use std::time::{Duration, Instant};

use super::*;

/// What the fills of a frame cost, the reference's against today's, run by
/// hand on an optimised build: 101 pairs, one of each back to back, the
/// reference first in every other pair, and the medians. Over the scene
/// of `tests/fill.rs`' `timing` (3,686 sprites): a fill of one menu row,
/// and a frame's fills (the whole-buffer clear and 14 menu rows).
/// `cargo test -p shuyi-ui --release --lib cut_tests::timing_tests -- --ignored --nocapture`
#[test]
#[ignore = "a measurement, run by hand"]
fn paired_timing() {
    let fill = |buf: &mut GlyphBuffer, rect: Rect, reference: bool| {
        if reference {
            buf.unpair_rect(rect);
            buf.for_each_in(rect, |_, _, c| *c = BLANK);
            buf.clear_styles(rect);
            cut_items_reference(buf, rect);
        } else {
            buf.fill_rect(rect, BLANK);
        }
    };
    let [tile, person] = images();
    let src = Rect::new(0, 0, 16, 16);
    let mut drawn = GlyphBuffer::new(100, 36, BLANK);
    for y in 0..36 {
        for x in 0..100 {
            let dest = Rect::new(x * 8, y * 16, 8, 16);
            drawn.add_sprite(Sprite::new(tile, src, dest, Layer::Under));
        }
    }
    for i in 0..86 {
        let (x, y) = ((i * 37) % 98 * 8, (i * 13) % 34 * 16 + 16);
        let standing = Sprite {
            base: Some(Rect::new(x, y, 16, 16)),
            ..Sprite::new(person, src, Rect::new(x, y - 8, 16, 24), Layer::Over)
        };
        drawn.add_sprite(standing.with_sort(SortKey::band(1).with_y(y + 16)));
    }
    assert_eq!(drawn.items().len(), 3_686);
    let menu = |row: i32| Rect::new(60, 4 + row, 30, 1);
    // The time of one fill, and of a frame's, on a copy of the scene.
    let measure = |reference: bool| {
        let mut buf = drawn.clone();
        let start = Instant::now();
        fill(&mut buf, menu(0), reference);
        let one = start.elapsed();
        let mut buf = drawn.clone();
        let start = Instant::now();
        for row in 0..14 {
            fill(&mut buf, menu(row), reference);
        }
        let rows = start.elapsed();
        let mut buf = drawn.clone();
        let start = Instant::now();
        let whole = buf.bounds();
        fill(&mut buf, whole, reference);
        (one, rows + start.elapsed())
    };
    let median = |mut times: Vec<Duration>| {
        times.sort_unstable();
        times[times.len() / 2]
    };
    let (mut old, mut new) = ((Vec::new(), Vec::new()), (Vec::new(), Vec::new()));
    for pair in 0..101 {
        let (before, after) = if pair % 2 == 0 {
            let before = measure(true);
            (before, measure(false))
        } else {
            let after = measure(false);
            (measure(true), after)
        };
        old.0.push(before.0);
        old.1.push(before.1);
        new.0.push(after.0);
        new.1.push(after.1);
    }
    eprintln!(
        "one fill: reference {:?}, in place {:?}; a frame's fills: reference {:?}, in place {:?}",
        median(old.0),
        median(new.0),
        median(old.1),
        median(new.1)
    );
}
