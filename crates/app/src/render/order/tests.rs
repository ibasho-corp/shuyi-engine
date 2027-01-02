//! The plan's cases and properties, and random frames drawn by the raster
//! in the frame's order and in the plan's: the same picture.

use std::collections::BTreeSet;
use std::rc::Rc;

use proptest::prelude::*;
use shuyi_assets::image::{ImageRect, Picture};
use shuyi_assets::lighting::Light;
use shuyi_ui::frame::glyph_buffer::{
    BackdropScale, Blend, Cell, GlyphBuffer, MaskId, Overlay, Paint, Sprite,
};
use shuyi_ui::frame::raster::card::{self, FONT_ATLAS_PATH, RenderCard, TEST_CARD_PATH};
use shuyi_ui::frame::slice::{Borders, NineSlice, nine_slice_sprites};
use shuyi_ui::frame::{GizmoItem, GizmoRole, GizmoShape, Painted, PaintedSprite, Rgb};

use super::*;

/// A console 320 by 180 pixels.
const CONSOLE: (u32, u32) = (320, 180);

fn at(x: i32, y: i32, w: i32, h: i32) -> Rect {
    Rect::new(x, y, w, h)
}

/// The order `draws` are drawn in, and in how many batches.
fn planned(size: (u32, u32), draws: &[(Rect, Option<u32>)]) -> (Vec<u32>, usize) {
    let mut order = Order::default();
    let plan = plan(&mut order, size, draws);
    (plan, order.batches.len())
}

fn plan(order: &mut Order<u32>, size: (u32, u32), draws: &[(Rect, Option<u32>)]) -> Vec<u32> {
    order.start(size);
    for (index, &(area, key)) in (0..).zip(draws) {
        order.push(index, area, key);
    }
    let as_they_come = (0..).take(draws.len()).collect();
    order.plan().map_or(as_they_come, <[u32]>::to_vec)
}

/// How often the key changes along `draws`: the batches of the plain order.
fn plain(draws: &[(Rect, Option<u32>)]) -> usize {
    let starts = draws
        .windows(2)
        .filter(|w| w[1].1.is_none() || w[0].1 != w[1].1);
    starts.count() + usize::from(!draws.is_empty())
}

/// 48 entries side by side, 8 a row from `(3, 3)`, each `w` by `h`: a back,
/// a picture, a name and a count, of four textures.
fn grid((w, h): (i32, i32)) -> Vec<(Rect, Option<u32>)> {
    let entry = |i: i32| {
        let (x, y) = (3 + i % 8 * w, 3 + i / 8 * h);
        [
            (at(x, y, w, h), Some(0)),
            (at(x + 4, y + 4, w - 8, h / 2), Some(1)),
            (at(x + 4, y + h / 2 + 4, w - 8, h / 8), Some(2)),
            (at(x + w / 2, y + h * 3 / 4, w / 4, h / 8), Some(3)),
        ]
    };
    (0..48).flat_map(entry).collect()
}

#[test]
fn a_grid_painted_entry_by_entry_is_a_batch_a_texture() {
    for (size, entry) in [
        ((320, 180), (36, 28)),
        ((640, 360), (72, 56)),
        ((1280, 720), (148, 110)),
    ] {
        let draws = grid(entry);
        assert_eq!(plain(&draws), 192);
        let (order, batches) = planned(size, &draws);
        assert_eq!(batches, 4, "{size:?}");
        // Every back, then every picture, and so on.
        let passes: Vec<u32> = (0..4)
            .flat_map(|pass| (0..48).map(move |i| i * 4 + pass))
            .collect();
        assert_eq!(order, passes, "{size:?}");
    }
}

#[test]
fn an_item_over_one_drawn_after_the_batch_it_would_join_starts_its_own() {
    let under = (at(0, 0, 16, 16), Some(0));
    let between = (at(40, 40, 16, 16), Some(1));
    let apart = (at(80, 80, 16, 16), Some(0));
    let over = (at(55, 55, 16, 16), Some(0));
    assert_eq!(
        planned(CONSOLE, &[under, between, apart]),
        (vec![0, 2, 1], 2)
    );
    assert_eq!(
        planned(CONSOLE, &[under, between, over]),
        (vec![0, 1, 2], 3)
    );
    // It may go as far as the item under it, and no further.
    let third = (at(120, 0, 16, 16), Some(2));
    let joins_the_second = (at(50, 50, 16, 16), Some(1));
    assert_eq!(
        planned(CONSOLE, &[under, between, third, joins_the_second]),
        (vec![0, 1, 3, 2], 3)
    );
}

#[test]
fn an_item_that_joined_early_still_holds_back_the_ones_over_it() {
    // The third goes back to the first batch, over nothing of the second;
    // the last is over the third alone, and may join the second's.
    let draws = [
        (at(0, 0, 16, 16), Some(0)),
        (at(40, 40, 16, 16), Some(1)),
        (at(80, 80, 16, 16), Some(0)),
        (at(84, 84, 16, 16), Some(1)),
    ];
    assert_eq!(planned(CONSOLE, &draws), (vec![0, 2, 1, 3], 2));
    // Where the second batch drew over the first's, it stays the last.
    let draws = [
        (at(200, 0, 16, 16), Some(9)),
        (at(0, 0, 16, 16), Some(0)),
        (at(0, 0, 16, 16), Some(1)),
        (at(40, 0, 16, 16), Some(2)),
        (at(60, 0, 16, 16), Some(1)),
        (at(4, 4, 8, 8), Some(0)),
    ];
    assert_eq!(planned(CONSOLE, &draws), (vec![0, 1, 2, 4, 3, 5], 5));
}

#[test]
fn nothing_moves_across_a_fence() {
    let one = (at(0, 0, 16, 16), Some(0));
    let other = (at(40, 40, 16, 16), Some(1));
    let far = (at(80, 80, 16, 16), Some(0));
    let fence = (at(200, 100, 4, 4), None);
    let draws = [one, other, fence, far, fence, fence, one, other, far];
    let (order, batches) = planned(CONSOLE, &draws);
    assert_eq!(order, [0, 1, 2, 3, 4, 5, 6, 8, 7]);
    assert_eq!(batches, 8);
    // An item with no area is one.
    for (w, h) in [(0, 4), (4, 0), (-4, 4)] {
        let nothing = (at(200, 100, w, h), Some(0));
        assert_eq!(planned(CONSOLE, &[one, other, nothing, far]).1, 4);
    }
}

#[test]
fn an_item_looks_back_over_so_many_batches_and_no_more() {
    let look_back = u32::try_from(LOOK_BACK).unwrap();
    for (batches, joins) in [(look_back, true), (look_back + 1, false)] {
        let mut draws: Vec<_> = (0..batches)
            .zip(0..)
            .map(|(key, i)| (at(i % 16 * 16, i / 16 * 16, 8, 8), Some(key)))
            .collect();
        draws.push((at(0, 160, 8, 8), Some(0)));
        let expected = batches as usize + usize::from(!joins);
        assert_eq!(planned(CONSOLE, &draws).1, expected);
    }
}

#[test]
fn past_its_work_a_layer_is_drawn_as_it_comes() {
    // Halves of a console of 256 by 192 squares, a texture each: the
    // eighth takes the last of the work.
    let size = (1024, 768);
    let half = |i: i32| (at(i % 2 * 512, 0, 512, 768), Some(u32::from(i % 2 == 1)));
    assert_eq!(WORK, 8 * 128 * 192);
    let mut draws: Vec<_> = (0..8).map(half).collect();
    let (order, batches) = planned(size, &draws);
    assert_eq!((order, batches), (vec![0, 2, 4, 6, 1, 3, 5, 7], 2));
    // Of the rest, only neighbors alike share a batch.
    let small = |x: i32, key: u32| (at(x, 0, 4, 4), Some(key));
    draws.extend([small(0, 0), small(8, 0), small(600, 1), small(16, 0)]);
    let (order, batches) = planned(size, &draws);
    assert_eq!(order, [0, 2, 4, 6, 1, 3, 5, 7, 8, 9, 10, 11]);
    assert_eq!(batches, 5);
}

#[test]
fn a_layer_with_nothing_to_move_has_no_plan() {
    let mut order = Order::default();
    order.start(CONSOLE);
    assert_eq!(order.plan(), None);
    for i in 0..5 {
        order.push(i, at(0, 0, 9, 9), Some(0));
    }
    assert_eq!(order.plan(), None);
    assert_eq!(order.batches.len(), 1);
    order.push(5, at(0, 0, 9, 9), Some(1));
    order.push(6, at(0, 0, 9, 9), Some(0));
    assert_eq!(order.plan(), None);
    // A later layer starts afresh.
    assert_eq!(plan(&mut order, CONSOLE, &grid((36, 28)))[..2], [0, 4]);
    order.start(CONSOLE);
    assert_eq!(order.plan(), None);
}

#[test]
fn a_big_console_is_cut_into_bigger_squares() {
    let mut order = Order::<u32>::default();
    for (size, side, squares) in [
        ((0, 0), 4, (1, 1)),
        ((1, 5), 4, (1, 2)),
        ((320, 180), 4, (80, 45)),
        ((1280, 720), 4, (320, 180)),
        ((1284, 720), 8, (161, 90)),
        ((3840, 2160), 16, (240, 135)),
    ] {
        order.start(size);
        assert_eq!((order.side, order.size), (side, squares), "{size:?}");
        assert_eq!(order.last.len(), squares.0 * squares.1);
    }
}

#[test]
fn an_item_lies_in_each_square_it_touches_and_past_a_side_in_the_last() {
    for (span, squares) in [
        ((0, 4), 0..1),
        ((3, 2), 0..2),
        ((4, 4), 1..2),
        ((-9, 3), 0..1),
        ((-9, 14), 0..2),
        ((38, 100), 9..10),
        ((60, 5), 9..10),
        ((i32::MAX, i32::MAX), 9..10),
        ((i32::MIN, 1), 0..1),
    ] {
        assert_eq!(squares_of(span, 4, 10), squares, "{span:?}");
    }
}

#[test]
fn a_steady_frame_allocates_nothing() {
    let mut order = Order::default();
    let rooms = |order: &Order<u32>| {
        (
            (order.batches.as_ptr() as usize, order.batches.capacity()),
            (order.items.as_ptr() as usize, order.items.capacity()),
            (order.last.as_ptr() as usize, order.last.capacity()),
            (order.planned.as_ptr() as usize, order.planned.capacity()),
        )
    };
    let draws = grid((36, 28));
    let first = plan(&mut order, CONSOLE, &draws);
    let kept = rooms(&order);
    for _ in 0..3 {
        assert_eq!(plan(&mut order, CONSOLE, &draws), first);
        assert_eq!(rooms(&order), kept);
    }
}

fn draw() -> impl Strategy<Value = (Rect, Option<u32>)> {
    let area = (-20..340_i32, -20..200_i32, 1..60_i32, 1..40_i32);
    let key = prop_oneof![9 => (0..5_u32).prop_map(Some), 1 => Just(None)];
    (area, key).prop_map(|((x, y, w, h), key)| (at(x, y, w, h), key))
}

proptest! {
    #[test]
    fn a_plan_keeps_what_overlaps_and_what_a_fence_parts_in_order(
        draws in proptest::collection::vec(draw(), 0..60),
    ) {
        let (order, batches) = planned(CONSOLE, &draws);
        prop_assert!(batches <= plain(&draws));
        let every: BTreeSet<u32> = order.iter().copied().collect();
        prop_assert_eq!(every.len(), draws.len());
        prop_assert_eq!(order.len(), draws.len());
        for (place, &later) in order.iter().enumerate() {
            for &earlier in &order[..place] {
                let (a, b) = (draws[earlier as usize], draws[later as usize]);
                let bound = a.0.intersect(&b.0).is_some() || a.1.is_none() || b.1.is_none();
                prop_assert!(earlier < later || !bound, "{earlier} is drawn before {later}");
            }
        }
    }
}

/// The items of `buf` in the order the window draws them, layer by layer.
fn in_the_windows_order(buf: &GlyphBuffer) -> (Vec<Item>, bool) {
    let bounds = buf.pixel_bounds();
    let size = (bounds.w.unsigned_abs(), bounds.h.unsigned_abs());
    let (mut order, mut out, mut moved) = (Order::default(), Vec::new(), false);
    for layer in [Layer::Under, Layer::Over] {
        if let Some(plan) = order.of_layer(buf.items(), layer, size) {
            moved = true;
            out.extend(plan.iter().map(|&index| buf.items()[index as usize]));
        } else {
            let as_they_are = buf.items().iter().filter(|item| item.layer() == layer);
            out.extend(as_they_are.copied());
        }
    }
    (out, moved)
}

/// A small frame of the render card's pictures with `items`.
fn frame(items: &[Item]) -> GlyphBuffer {
    let ground = Cell::new(' ', Rgb::new(255, 255, 255), Rgb::new(70, 90, 60));
    let mut buf = GlyphBuffer::new(12, 4, ground);
    for (id, level) in PAINTED {
        let mut picture = Painted::rgba(8, 8);
        for (i, byte) in (0..=u8::MAX).zip(picture.pixels_mut()) {
            *byte = i.wrapping_mul(level);
        }
        buf.pictures_mut().insert(id, picture);
    }
    for item in items {
        match *item {
            Item::Rect(rect) => buf.add_overlay(rect),
            Item::Sprite(sprite) => buf.add_sprite(sprite),
            Item::Painted(painted) => buf.add_painted(painted),
            Item::Gizmo(gizmo) => buf.add_gizmo(gizmo),
            _ => unreachable!("a kind of item this test doesn't make"),
        }
    }
    buf.seal();
    buf
}

const PAINTED: [(PaintedId, u8); 2] = [(PaintedId::new("one"), 7), (PaintedId::new("two"), 29)];

/// What a random item is made of: its kind, where it is, what it looks
/// like (its paint, blend and masking), its opacity, and whether it is
/// flipped and over the glyphs.
type Parts = (u8, (i32, i32, i32, i32), (u8, u8, u8), u8, bool, bool);

fn parts() -> impl Strategy<Value = Parts> {
    (
        0..16_u8,
        (-6..92_i32, -6..60_i32, 1..22_i32, 1..22_i32),
        (0..6_u8, 0..5_u8, 0..20_u8),
        prop_oneof![Just(255_u8), any::<u8>()],
        any::<bool>(),
        any::<bool>(),
    )
}

/// The items of `parts`: a rectangle, a sprite of either picture in any
/// paint, blend and masking, flipped, stretched and clipped, a painted
/// picture, a panel half a step bigger, or a gizmo.
fn items(
    (kind, (x, y, w, h), (paint, blend, masking), opacity, flip, over): Parts,
    card: &RenderCard,
) -> Vec<Item> {
    let area = at(x, y, w, h);
    let layer = if over { Layer::Over } else { Layer::Under };
    let blend = match blend {
        0 => Blend::Add,
        1 => Blend::Multiply,
        _ => Blend::Alpha,
    };
    let color = Rgb::new(opacity, 200, 40);
    let whole = |path: &str, side: i32| (card.table.id(path).unwrap(), at(0, 0, side, 16));
    match kind {
        0..3 => vec![Item::Rect(
            Overlay::new(area, color, layer)
                .with_opacity(opacity)
                .blended(blend),
        )],
        3..5 => {
            let (id, _) = PAINTED[usize::from(kind) - 3];
            let mut painted = PaintedSprite::new(id, at(0, 0, 8, 8), area, layer);
            painted.brightness = opacity;
            vec![Item::Painted(painted)]
        }
        5 => {
            let shape = GizmoShape::Line {
                from: (x, y),
                to: (x + w, y + h),
            };
            vec![Item::Gizmo(GizmoItem::new(
                "test",
                GizmoRole::Path,
                shape,
                color,
            ))]
        }
        6 => {
            let picture = Picture {
                image: whole(TEST_CARD_PATH, 16).0,
                rect: ImageRect {
                    x: 0,
                    y: 0,
                    w: 16,
                    h: 16,
                },
            };
            let slice = NineSlice::new(picture, Borders::uniform(5)).with_half_step(true);
            let panel = at(x, y, w + 16, h + 16);
            let parts = nine_slice_sprites(&slice, panel, panel, layer);
            assert!(parts.iter().all(|part| part.band.is_some()));
            parts.into_iter().map(Item::Sprite).collect()
        }
        _ => {
            let (image, src) = if kind < 12 {
                whole(TEST_CARD_PATH, 16)
            } else {
                whole(FONT_ATLAS_PATH, 72)
            };
            let mask = |n: u8| MaskId::new(n % 2).unwrap();
            let light = Light {
                grey: 300,
                tint: [900, 500, 700],
            };
            let mut sprite = Sprite::new(image, src, area, layer)
                .painted(match paint {
                    0 => Paint::Solid(color),
                    1 => Paint::Dimmed,
                    2 => Paint::Shaded(light),
                    3 => Paint::Tinted(color),
                    _ => Paint::Image,
                })
                .blended(blend)
                .masked(match masking {
                    0..3 => Masking::Marks(mask(masking)),
                    3..5 => Masking::Inside(mask(masking)),
                    5 => Masking::Edge(mask(0), 1),
                    _ => Masking::Free,
                });
            sprite.opacity = opacity;
            sprite.flip_x = flip;
            sprite.clip = at(x + 1, y, w, h);
            vec![Item::Sprite(sprite)]
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(48))]

    /// The raster draws a frame's items as they come, so the same items in
    /// the plan's order, as a frame of their own, show what the window
    /// draws: at each scale, and as a backdrop's scene, zoomed, shifted
    /// and at half size.
    #[test]
    fn a_random_frame_in_the_plans_order_is_the_same_picture(
        parts in proptest::collection::vec(parts(), 8..50),
    ) {
        let card = card::build();
        let every: Vec<Item> = parts.into_iter().flat_map(|parts| items(parts, &card)).collect();
        let plain = frame(&every);
        let (order, moved) = in_the_windows_order(&plain);
        prop_assume!(moved);
        let planned = frame(&order);
        prop_assert_ne!(plain.items(), planned.items());
        let painter = card.painter();
        for scale in 1..4 {
            prop_assert!(painter.render(&plain, scale) == painter.render(&planned, scale), "at scale {scale}");
        }
        let behind = |scene: &GlyphBuffer, zoom| {
            let mut buf = frame(&[]);
            let window = at(1, 1, 9, 2);
            buf.fill_rect(window, Cell::see_through(' ', Rgb::new(0, 0, 0)));
            buf.set_backdrop_scaled(Rc::new(scene.clone()), window, (1.5, 2.0), zoom);
            painter.render(&buf, 3)
        };
        for zoom in [BackdropScale::Half, BackdropScale::Times(2)] {
            prop_assert!(behind(&plain, zoom) == behind(&planned, zoom), "behind at {zoom:?}");
        }
    }
}

#[test]
fn a_draw_call_shares_its_texture_and_its_blend() {
    let card = card::build();
    let (test_card, font) = (
        card.table.id(TEST_CARD_PATH).unwrap(),
        card.table.id(FONT_ATLAS_PATH).unwrap(),
    );
    let (src, dest) = (at(0, 0, 8, 8), at(0, 0, 8, 8));
    let sprite = |image| Sprite::new(image, src, dest, Layer::Over);
    let white = Rgb::new(255, 255, 255);
    let rect = Overlay::new(dest, white, Layer::Over);
    let painted = |id| Item::Painted(PaintedSprite::new(id, src, dest, Layer::Over));
    // All unlike.
    let kinds = [
        Item::Rect(rect),
        Item::Rect(rect.blended(Blend::Add)),
        Item::Sprite(sprite(test_card)),
        Item::Sprite(sprite(font)),
        Item::Sprite(sprite(test_card).blended(Blend::Multiply)),
        Item::Sprite(sprite(test_card).painted(Paint::Solid(white))),
        Item::Sprite(sprite(test_card).painted(Paint::Dimmed)),
        painted(PAINTED[0].0),
        painted(PAINTED[1].0),
    ];
    for (i, a) in kinds.iter().enumerate() {
        for (j, b) in kinds.iter().enumerate() {
            assert!(alike(a).is_some());
            assert_eq!(alike(a) == alike(b), i == j, "{a:?} {b:?}");
        }
    }
    // A tint, an opacity and a mirror are each vertex's own.
    let mut other = sprite(test_card).painted(Paint::Tinted(Rgb::new(9, 9, 9)));
    (other.opacity, other.flip_x) = (9, true);
    assert_eq!(alike(&Item::Sprite(other)), alike(&kinds[2]));
    // A mask is a fence.
    let mask = MaskId::new(0).unwrap();
    for masking in [
        Masking::Marks(mask),
        Masking::Inside(mask),
        Masking::Edge(mask, 1),
    ] {
        let masked = sprite(test_card).masked(masking);
        assert_eq!(alike(&Item::Sprite(masked)), None, "{masking:?}");
    }
}

#[test]
fn an_images_path_is_the_same_wherever_its_letters_are() {
    use shuyi_assets::image::{ImageInfo, ImageTable};
    let id = |path: &str| {
        let path: &'static str = Box::leak(path.to_owned().into_boxed_str());
        let table = ImageTable::new([(path, ImageInfo::new(8, 8))].into());
        Path(table.id(path).unwrap())
    };
    let one = id("images/one/tree.png");
    assert_eq!(one, one);
    assert_eq!(one, id("images/one/tree.png"));
    // The same last eight letters, then not the same.
    assert_ne!(one, id("images/two/tree.png"));
    assert_ne!(one, id("images/one/oak.png"));
    // Shorter than eight.
    assert_eq!(id("a.png"), id("a.png"));
    assert_ne!(id("a.png"), id("b.png"));
}
