//! Cutting items in place (ticket 4118): `fill_rect` leaves the items and
//! the text runs that the cut it replaced left, the one that rebuilt the
//! list ([`cut_items_reference`]), kept here as the reference.

use proptest::prelude::*;

use super::*;
use crate::frame::gizmo::{GizmoRole, GizmoShape};
use crate::frame::painted::{PaintedId, PaintedSprite};
use crate::frame::text::TextStyle;
use crate::frame::text::test_font::{face, fonts};
use shuyi_assets::image::{ImageInfo, ImageTable};

const INK: Rgb = Rgb::new(200, 200, 200);
const BLANK: Cell = Cell::new(' ', INK, Rgb::new(0, 0, 0));

/// The parts of `r` outside `hole`, as a list: `subtract` before 4118.
fn subtract_reference(r: Rect, hole: Rect) -> Vec<Rect> {
    let Some(i) = r.intersect(&hole) else {
        return vec![r];
    };
    let (r_right, r_bottom) = (r.x + r.w, r.y + r.h);
    let (i_right, i_bottom) = (i.x + i.w, i.y + i.h);
    [
        Rect::new(r.x, r.y, r.w, i.y - r.y),
        Rect::new(r.x, i_bottom, r.w, r_bottom - i_bottom),
        Rect::new(r.x, i.y, i.x - r.x, i.h),
        Rect::new(i_right, i.y, r_right - i_right, i.h),
    ]
    .into_iter()
    .filter(|p| !p.is_empty())
    .collect()
}

/// `cut_items` before 4118: a new list for each cut that meets an item,
/// and a list for each part of a sprite on the hole's edge.
fn cut_items_reference(buf: &mut GlyphBuffer, rect: Rect) {
    let Some(hole) = rect
        .intersect(&buf.bounds())
        .and_then(|r| cells_to_px(buf.spec, r.x.into(), r.y.into(), r.w.into(), r.h.into()))
    else {
        return;
    };
    let meets = |item: &Item| {
        let seen = item.visible();
        seen.intersect(&hole).is_some()
            || item
                .overhang(hole)
                .is_some_and(|o| seen.intersect(&o).is_some())
    };
    let Some(first) = buf.items.iter().position(meets) else {
        return;
    };
    let mut items = Vec::with_capacity(buf.items.len() + 3);
    items.extend_from_slice(&buf.items[..first]);
    let mut runs_cut = false;
    for item in &buf.items[first..] {
        if !meets(item) {
            items.push(*item);
            continue;
        }
        if let Item::Sprite(Sprite {
            text: Some(run),
            clip,
            ..
        }) = item
            && clip.intersect(&hole).is_some()
            && let Some(run) = buf
                .runs
                .as_deref_mut()
                .and_then(|runs| runs.0.get_mut(run.index()))
        {
            run.cut = true;
            runs_cut = true;
        }
        let overhang = item.overhang(hole);
        for part in subtract_reference(item.visible(), hole) {
            match overhang {
                Some(overhang) => items.extend(
                    subtract_reference(part, overhang)
                        .into_iter()
                        .map(|visible| item.with_visible(visible)),
                ),
                None => items.push(item.with_visible(part)),
            }
        }
    }
    buf.set_items(items);
    if runs_cut {
        buf.drop_bare_runs();
    }
}

/// Two made-up 16×16 images.
fn images() -> [ImageId; 2] {
    let size = ImageInfo::new(16, 16);
    let table = ImageTable::new([("a.png", size), ("b.png", size)].into());
    [table.id("a.png").unwrap(), table.id("b.png").unwrap()]
}

/// A sprite of one of the images drawn at `dest`.
fn sprite(image: usize, dest: Rect, layer: Layer) -> Sprite {
    Sprite::new(images()[image % 2], Rect::new(0, 0, 16, 16), dest, layer)
}

/// One thing a test draws: its kind, where, and a number for the rest.
type Draw = (u8, (i32, i32, i32, i32), u8);

/// Draws `draw` into `buf`: a rectangle, a sprite (with a base, a key, in
/// either layer), a painted picture, a gizmo or a text run.
fn draw(buf: &mut GlyphBuffer, (kind, (left, top, width, height), seed): Draw) {
    let at = Rect::new(left, top, width, height);
    let layer = if seed % 2 == 0 {
        Layer::Under
    } else {
        Layer::Over
    };
    let key = SortKey::band(i32::from(seed % 3)).with_y(top);
    match kind % 6 {
        0 => buf.add_overlay(Overlay::new(at, INK, layer).with_sort(key)),
        1 => buf.add_sprite(sprite(usize::from(seed), at, layer).with_sort(key)),
        2 => {
            // A unit standing on the cells under its feet, its head above.
            let feet = height / 2;
            let base = Rect::new(left, top + feet, width.max(1), (height - feet).max(1));
            let s = Sprite {
                base: Some(base),
                ..sprite(usize::from(seed), at, layer)
            };
            buf.add_sprite(s.with_sort(key));
        }
        3 => buf.add_painted(PaintedSprite::new(
            PaintedId::new("p"),
            Rect::new(0, 0, 8, 8),
            at,
            layer,
        )),
        4 => {
            let shape = GizmoShape::Rect { rect: at };
            buf.add_gizmo(GizmoItem::new("t", GizmoRole::Bounds, shape, INK));
        }
        _ => {
            let mut style = TextStyle::new(fonts().1);
            style.color = Some(INK);
            if seed % 2 == 1 {
                style.outline = Some(Rgb::new(0, 0, 0));
            }
            let text = ["ab", "1", "abc a"][usize::from(seed % 3)];
            buf.add_text(&face(), text, (left, top), &style);
        }
    }
}

/// A rectangle in pixels, around and past an 12 × 8-cell buffer.
fn px_rect() -> impl Strategy<Value = (i32, i32, i32, i32)> {
    (-20i32..110, -20i32..140, 0i32..60, 0i32..60)
}

fn draws() -> impl Strategy<Value = Vec<Draw>> {
    prop::collection::vec((0u8..6, px_rect(), any::<u8>()), 0..40)
}

/// Cell rectangles to fill: some cover the whole buffer.
fn fills() -> impl Strategy<Value = Vec<Rect>> {
    let cells = (-3i32..14, -3i32..10, 0i32..16, 0i32..12);
    let fill = prop_oneof![
        4 => cells.prop_map(|(x, y, w, h)| Rect::new(x, y, w, h)),
        1 => Just(Rect::new(-1, -1, 40, 40)),
    ];
    prop::collection::vec(fill, 1..6)
}

/// Fills `buf` and a copy of it at each of `holes`, one with `fill_rect`
/// and the copy with the reference cut, drawing `between` again after
/// each: the same items, text runs and tails after each fill.
fn same_as_reference(buf: &GlyphBuffer, holes: &[Rect], between: &[Draw]) {
    let (mut fast, mut slow) = (buf.clone(), buf.clone());
    for &hole in holes {
        fast.fill_rect(hole, BLANK);
        cut_items_reference(&mut slow, hole);
        assert_eq!(fast.items(), slow.items(), "items after filling {hole:?}");
        assert_eq!(fast.texts(), slow.texts(), "runs after filling {hole:?}");
        assert_eq!(fast.tails, sort::Tails::of(&fast.items), "tails");
        for &d in between {
            draw(&mut fast, d);
            draw(&mut slow, d);
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(400))]

    #[test]
    fn a_fill_cuts_the_items_as_the_reference_does(
        (w, h) in (1u16..12, 1u16..8),
        drawn in draws(),
        holes in fills(),
        between in prop::collection::vec((0u8..6, px_rect(), any::<u8>()), 0..4),
    ) {
        let mut buf = GlyphBuffer::new(w, h, BLANK);
        for &d in &drawn {
            draw(&mut buf, d);
        }
        same_as_reference(&buf, &holes, &between);
    }
}

#[test]
fn a_hole_inside_one_sprite_leaves_four_pieces_in_its_place() {
    let mut buf = GlyphBuffer::new(8, 4, BLANK);
    buf.add_sprite(sprite(0, Rect::new(0, 0, 16, 64), Layer::Under));
    buf.add_sprite(sprite(1, Rect::new(0, 0, 64, 64), Layer::Under));
    buf.add_sprite(sprite(0, Rect::new(56, 0, 8, 64), Layer::Under));
    let hole = Rect::new(2, 1, 2, 2);
    same_as_reference(&buf, &[hole], &[]);
    buf.fill_rect(hole, BLANK);
    let clips: Vec<PxRect> = buf.sprites().iter().map(|s| s.clip).collect();
    assert_eq!(
        clips,
        [
            Rect::new(0, 0, 16, 64),
            Rect::new(0, 0, 64, 16),
            Rect::new(0, 48, 64, 16),
            Rect::new(0, 16, 16, 32),
            Rect::new(32, 16, 32, 32),
            Rect::new(56, 0, 8, 64),
        ]
    );
}

#[test]
fn a_hole_on_a_text_runs_edge_cuts_it_as_the_reference_does() {
    let mut buf = GlyphBuffer::new(8, 4, BLANK);
    let mut style = TextStyle::new(fonts().1);
    style.outline = Some(Rgb::new(0, 0, 0));
    buf.add_text(&face(), "abc", (6, 14), &style);
    buf.add_text(&face(), "a", (40, 40), &style);
    // The first run's edge, then all of the second.
    same_as_reference(&buf, &[Rect::new(2, 0, 2, 2), Rect::new(4, 2, 4, 2)], &[]);
    buf.fill_rect(Rect::new(2, 0, 2, 2), BLANK);
    assert!(buf.texts()[0].cut);
}

#[test]
fn an_overhanging_sprite_loses_its_head_as_the_reference_does() {
    let mut buf = GlyphBuffer::new(8, 4, BLANK);
    let standing = Sprite {
        base: Some(Rect::new(16, 16, 16, 16)),
        ..sprite(0, Rect::new(16, 10, 16, 20), Layer::Over)
    };
    buf.add_sprite(standing);
    buf.add_sprite(sprite(1, Rect::new(0, 0, 8, 8), Layer::Over));
    same_as_reference(&buf, &[Rect::new(2, 1, 1, 1)], &[]);
}

#[test]
fn a_whole_buffer_fill_clears_the_items_and_the_runs() {
    let mut buf = GlyphBuffer::new(8, 4, BLANK);
    buf.add_sprite(sprite(0, Rect::new(0, 0, 16, 16), Layer::Over));
    buf.add_text(&face(), "ab", (0, 0), &TextStyle::new(fonts().1));
    let room = buf.items.capacity();
    same_as_reference(&buf, &[buf.bounds()], &[]);
    buf.fill_rect(buf.bounds(), BLANK);
    assert_eq!(buf.items(), []);
    assert_eq!(buf.texts(), []);
    assert_eq!(buf.items.capacity(), room);
    assert_eq!(buf, GlyphBuffer::new(8, 4, BLANK));
}

/// What the fills of a frame cost, the reference's against today's, run by
/// hand on an optimised build: 101 pairs, one of each back to back, the
/// reference first in every other pair, and the medians. Over the scene
/// of `tests/fill.rs`' `timing` (3,686 sprites): a fill of one menu row,
/// and a frame's fills (the whole-buffer clear and 14 menu rows).
/// `cargo test -p shuyi-ui --release --lib cut_tests::paired_timing -- --ignored --nocapture`
#[cfg(feature = "std")]
#[test]
#[ignore = "a measurement, run by hand"]
fn paired_timing() {
    use std::time::{Duration, Instant};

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
    std::eprintln!(
        "one fill: reference {:?}, in place {:?}; a frame's fills: reference {:?}, in place {:?}",
        median(old.0),
        median(new.0),
        median(old.1),
        median(new.1)
    );
}
