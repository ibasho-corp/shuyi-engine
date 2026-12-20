//! Draw order inside a layer (ticket 3282, ADR-0196): sort keys, the foot,
//! the order items are kept in, and the hit on top.

use proptest::prelude::*;
use shuyi_assets::image::{ImageInfo, ImageTable};

use super::*;
use crate::frame::gizmo::GizmoRole;
use crate::frame::raster::{Image, Painter};

const FG: Rgb = Rgb::new(200, 200, 200);
const BG: Rgb = Rgb::new(0, 0, 0);
const BLANK: Cell = Cell::new(' ', FG, BG);
const SRC: PxRect = Rect::new(0, 0, 16, 16);

fn buf(w: u16, h: u16) -> GlyphBuffer {
    GlyphBuffer::new(w, h, BLANK)
}

fn image() -> ImageId {
    let table = ImageTable::new([("a.png", ImageInfo::new(16, 16))].into());
    table.id("a.png").unwrap()
}

/// An overlay of colour `n` at `x`, drawn at `sort` in `layer`.
fn rect(n: u8, layer: Layer, sort: SortKey) -> Overlay {
    Overlay::new(Rect::new(i32::from(n), 0, 4, 4), Rgb::new(n, 0, 0), layer).with_sort(sort)
}

/// The red of each overlay's colour, in the order kept, for `layer`,
/// once `b` is sealed.
fn order(b: &mut GlyphBuffer, layer: Layer) -> Vec<u8> {
    b.seal();
    let red = |item: &Item| match item {
        Item::Rect(o) if o.layer == layer => Some(o.color.r),
        _ => None,
    };
    b.items().iter().filter_map(red).collect()
}

#[test]
fn a_key_orders_by_z_then_y_then_order() {
    let k = |z, y, order| SortKey { z, y, order };
    let sorted = [
        k(-1, 500, 9),
        k(0, -3, 0),
        k(0, 0, -1),
        SortKey::DEFAULT,
        k(0, 0, 1),
        k(0, 1, -5),
        k(0, 40, 0),
        k(1, -100, -100),
    ];
    for pair in sorted.windows(2) {
        assert!(pair[0] < pair[1], "{:?} < {:?}", pair[0], pair[1]);
    }
    assert_eq!(SortKey::DEFAULT, SortKey::default());
    assert!(SortKey::DEFAULT.is_default());
    assert!(!k(0, 0, 1).is_default() && !k(0, 1, 0).is_default() && !k(1, 0, 0).is_default());
    assert_eq!(SortKey::band(2).with_y(7).with_order(3), k(2, 7, 3));
}

#[test]
fn the_foot_is_the_bottom_row_of_the_base_else_of_dest() {
    let dest = Rect::new(16, 8, 16, 24);
    let mut sprite = Sprite::new(image(), SRC, dest, Layer::Under);
    assert_eq!(sprite.foot(), 31);
    sprite.base = Some(Rect::new(16, 16, 16, 12));
    assert_eq!(sprite.foot(), 27);
    let keyed = sprite
        .with_sort(SortKey::band(3).with_order(2))
        .sorted_by_foot();
    assert_eq!(
        keyed.sort,
        SortKey {
            z: 3,
            y: 27,
            order: 2
        }
    );
    // Far off the buffer it saturates rather than wrap.
    let far = Sprite::new(image(), SRC, Rect::new(0, i32::MAX - 2, 4, 8), Layer::Under);
    assert_eq!(far.foot(), i32::MAX - 1);
}

#[test]
fn new_items_keep_the_default_key() {
    let sprite = Sprite::new(image(), SRC, SRC, Layer::Over);
    let overlay = Overlay::new(SRC, FG, Layer::Over);
    assert_eq!(
        (sprite.sort, overlay.sort),
        (SortKey::DEFAULT, SortKey::DEFAULT)
    );
    assert_eq!(Item::Sprite(sprite).sort(), Some(SortKey::DEFAULT));
    let gizmo = GizmoItem::new("t", GizmoRole::Note, GizmoShape::Rect { rect: SRC }, FG);
    assert_eq!(Item::Gizmo(gizmo).sort(), None);
}

#[test]
fn a_painted_pictures_foot_is_the_bottom_row_of_its_dest_and_its_key_defaults() {
    let id = crate::frame::painted::PaintedId::new("p");
    let painted = PaintedSprite::new(id, SRC, Rect::new(16, 8, 16, 24), Layer::Over);
    assert_eq!(painted.sort, SortKey::DEFAULT);
    assert_eq!(Item::Painted(painted).sort(), Some(SortKey::DEFAULT));
    assert_eq!(painted.foot(), 31);
    let keyed = painted
        .with_sort(SortKey::UNITS.with_order(2))
        .sorted_by_foot();
    assert_eq!(keyed.sort, SortKey::UNITS.with_y(31).with_order(2));
    assert_eq!(Item::Painted(keyed).sort(), Some(keyed.sort));
    let far = PaintedSprite::new(id, SRC, Rect::new(0, i32::MAX - 2, 4, 8), Layer::Over);
    assert_eq!(far.foot(), i32::MAX - 1);
}

#[test]
fn the_named_bands_go_up_with_room_between_them() {
    let named = [
        SortKey::GROUND,
        SortKey::UNITS,
        SortKey::EFFECTS,
        SortKey::UI,
    ];
    assert_eq!(SortKey::GROUND, SortKey::DEFAULT);
    for pair in named.windows(2) {
        assert!(pair[0] < pair[1], "{:?} < {:?}", pair[0], pair[1]);
        // Room for a game's own bands between each two.
        assert!(pair[1].z - pair[0].z >= 10, "{:?} {:?}", pair[0], pair[1]);
        assert_eq!((pair[1].y, pair[1].order), (0, 0));
    }
}

/// An atlas sprite keyed by its foot, standing lower on screen than a
/// sprite of its layer, is drawn in front of it whichever was added first.
#[test]
fn an_atlas_sprite_keyed_by_its_foot_sorts_among_sprites() {
    use shuyi_assets::atlas::AtlasBuilder;
    use shuyi_assets::image::Image as Pixels;
    let mut builder = AtlasBuilder::new("units", 32);
    builder
        .add("knight", &Pixels::filled(8, 8, [9, 9, 9, 255]))
        .unwrap();
    let units = builder.build().unwrap();
    let low = crate::frame::atlas::sprite(&units, "knight", Rect::new(4, 12, 8, 8), Layer::Over)
        .unwrap()
        .with_sort(SortKey::UNITS)
        .sorted_by_foot();
    let high = Sprite::new(image(), SRC, Rect::new(6, 0, 8, 16), Layer::Over)
        .with_sort(SortKey::UNITS)
        .sorted_by_foot();
    assert!(high.sort < low.sort);
    for atlas_first in [true, false] {
        let mut b = buf(4, 2);
        if atlas_first {
            b.add_painted(low);
            b.add_sprite(high);
        } else {
            b.add_sprite(high);
            b.add_painted(low);
        }
        b.seal();
        let kinds: Vec<_> = b
            .items()
            .iter()
            .map(|item| matches!(item, Item::Painted(_)))
            .collect();
        assert_eq!(
            kinds,
            [false, true],
            "atlas sprite added first: {atlas_first}"
        );
    }
}

#[test]
fn items_of_equal_keys_keep_the_order_they_were_added_in() {
    let mut b = buf(10, 4);
    for n in [5, 3, 9, 1] {
        b.add_overlay(rect(n, Layer::Under, SortKey::DEFAULT));
    }
    assert_eq!(order(&mut b, Layer::Under), [5, 3, 9, 1]);
    let mut b = buf(10, 4);
    let key = SortKey::band(1).with_y(4);
    for n in [5, 3, 9, 1] {
        b.add_overlay(rect(n, Layer::Under, key));
    }
    assert_eq!(order(&mut b, Layer::Under), [5, 3, 9, 1]);
}

#[test]
fn a_layer_is_sorted_by_key_and_the_other_is_left_alone() {
    let mut b = buf(10, 4);
    let at = |y| SortKey::DEFAULT.with_y(y);
    b.add_overlay(rect(1, Layer::Under, at(30)));
    b.add_overlay(rect(2, Layer::Over, at(50)));
    b.add_overlay(rect(3, Layer::Under, at(10)));
    b.add_overlay(rect(4, Layer::Over, at(0)));
    b.add_overlay(rect(5, Layer::Under, at(20)));
    b.add_overlay(rect(6, Layer::Under, SortKey::band(-1).with_y(99)));
    assert_eq!(order(&mut b, Layer::Under), [6, 3, 5, 1]);
    assert_eq!(order(&mut b, Layer::Over), [4, 2]);
}

#[test]
fn gizmos_stay_over_every_item_of_over() {
    let mut b = buf(10, 4);
    let gizmo = GizmoItem::new("t", GizmoRole::Note, GizmoShape::Rect { rect: SRC }, FG);
    b.add_overlay(rect(1, Layer::Over, SortKey::DEFAULT));
    b.add_gizmo(gizmo);
    b.add_overlay(rect(2, Layer::Over, SortKey::band(9)));
    b.add_overlay(rect(3, Layer::Over, SortKey::DEFAULT));
    b.add_overlay(rect(4, Layer::Under, SortKey::band(9)));
    b.seal();
    let over: Vec<_> = b
        .items()
        .iter()
        .filter(|i| i.layer() == Layer::Over)
        .collect();
    assert!(matches!(over.last(), Some(Item::Gizmo(_))), "{over:?}");
    assert_eq!(order(&mut b, Layer::Over), [1, 3, 2]);
    assert_eq!(order(&mut b, Layer::Under), [4]);
}

#[test]
fn blit_sorts_the_items_it_brings_among_those_there() {
    let mut b = buf(10, 4);
    let at = |y| SortKey::DEFAULT.with_y(y);
    b.add_overlay(rect(1, Layer::Under, at(10)));
    b.add_overlay(rect(2, Layer::Under, at(30)));
    let mut other = buf(2, 1);
    other.add_overlay(rect(3, Layer::Under, at(20)));
    other.add_overlay(rect(4, Layer::Under, at(5)));
    other.seal();
    // Blitted where it cuts neither of `b`'s overlays.
    b.blit(&other, 6, 2);
    assert_eq!(order(&mut b, Layer::Under), [4, 1, 3, 2]);
}

#[test]
fn cutting_keeps_the_parts_in_their_items_place() {
    let mut b = buf(10, 4);
    let wide = Overlay::new(Rect::new(0, 0, 80, 16), Rgb::new(7, 0, 0), Layer::Under);
    b.add_overlay(wide.with_sort(SortKey::DEFAULT.with_y(50)));
    b.add_overlay(rect(1, Layer::Under, SortKey::DEFAULT.with_y(10)));
    b.add_overlay(rect(9, Layer::Under, SortKey::DEFAULT.with_y(90)));
    // A cell in the middle of the wide one: it splits in two, both kept
    // between the other two.
    b.fill_rect(Rect::new(4, 0, 1, 1), BLANK);
    assert_eq!(order(&mut b, Layer::Under), [1, 7, 7, 9]);
}

#[test]
fn the_hit_of_the_item_drawn_on_top_is_hit() {
    // A then B, overlapping; B's foot is higher on screen, so A is drawn
    // over B and A's hit wins where they overlap.
    let a = Sprite::new(image(), SRC, Rect::new(0, 8, 16, 16), Layer::Under).sorted_by_foot();
    let b = Sprite::new(image(), SRC, Rect::new(8, 0, 16, 16), Layer::Under).sorted_by_foot();
    let mut frame = buf(10, 4);
    let unit = WidgetKey(1);
    for (sprite, item) in [(a, 0), (b, 1)] {
        frame.add_sprite(sprite);
        frame.add_hit(Hit::new(sprite.dest, unit, item).drawn_as(sprite.layer, sprite.sort));
    }
    frame.seal();
    let drawn: Vec<_> = frame.sprites().iter().map(|s| s.dest).collect();
    assert_eq!(drawn, [b.dest, a.dest]);
    assert_eq!(frame.hit_at(10, 10).and_then(|h| h.item()), Some(0));
    // Where only one is, that one.
    assert_eq!(frame.hit_at(20, 2).and_then(|h| h.item()), Some(1));
    assert_eq!(frame.hit_at(2, 20).and_then(|h| h.item()), Some(0));
}

#[test]
fn of_hits_with_equal_keys_the_one_recorded_last_is_hit() {
    // As items with equal keys: the one added last is drawn on top.
    let mut frame = buf(10, 4);
    let area = Rect::new(0, 0, 16, 16);
    let key = SortKey::band(1).with_y(15);
    for n in 0..3 {
        frame.add_hit(Hit::new(area, WidgetKey(1), n).drawn_as(Layer::Under, key));
    }
    let items: Vec<_> = frame.hits().iter().map(|h| h.item).collect();
    assert_eq!(items, [0, 1, 2]);
    assert_eq!(frame.hit_at(4, 4).map(|h| h.item), Some(2));
}

#[test]
fn a_hit_of_no_item_stays_over_what_was_recorded_before_it() {
    let mut frame = buf(10, 4);
    let over_all = Rect::new(0, 0, 80, 64);
    let high = Hit::new(over_all, WidgetKey(1), 1).drawn_as(Layer::Over, SortKey::band(5));
    frame.add_hit(high);
    // A menu painted after the map: on top, whatever the map's keys.
    frame.hit(over_all, WidgetKey(2), 0);
    let low = Hit::new(over_all, WidgetKey(1), 2).drawn_as(Layer::Under, SortKey::band(9));
    frame.add_hit(low);
    let later_over = Hit::new(over_all, WidgetKey(1), 3).drawn_as(Layer::Over, SortKey::band(-9));
    frame.add_hit(later_over);
    // `low` and `later_over` were recorded after the menu: `Over` is drawn
    // after `Under` whatever the key, so `later_over` is on top.
    let items: Vec<_> = frame.hits().iter().map(|h| (h.widget.0, h.item)).collect();
    assert_eq!(items, [(1, 1), (2, 0), (1, 2), (1, 3)]);
    assert_eq!(frame.hit_at(1, 1).map(|h| h.item), Some(3));
}

/// One item of [`items_are_kept_as_a_stable_sort_of_what_was_added`]: its
/// layer, whether it is a gizmo, and its key.
fn item() -> impl Strategy<Value = (bool, bool, (i32, i32, i32))> {
    (
        any::<bool>(),
        prop::bool::weighted(0.15),
        (-2i32..3, -3i32..4, -2i32..3),
    )
}

proptest! {
    #[test]
    fn items_are_kept_as_a_stable_sort_of_what_was_added(
        adds in prop::collection::vec(item(), 0..40),
    ) {
        let mut b = buf(64, 4);
        // Each item's `x` is its place in `adds`, so it can be found again.
        let mut expected: [Vec<(bool, SortKey, i32)>; 2] = [vec![], vec![]];
        for (i, &(over, gizmo, (z, y, order))) in adds.iter().enumerate() {
            let x = i32::try_from(i).unwrap();
            let sort = SortKey { z, y, order };
            let layer = if over || gizmo { Layer::Over } else { Layer::Under };
            if gizmo {
                let shape = GizmoShape::Rect { rect: Rect::new(x, 0, 1, 1) };
                b.add_gizmo(GizmoItem::new("t", GizmoRole::Note, shape, FG));
            } else {
                b.add_overlay(Overlay::new(Rect::new(x, 0, 1, 1), FG, layer).with_sort(sort));
            }
            // A gizmo has no key: it ranks over every keyed item.
            let rank = if gizmo { SortKey::DEFAULT } else { sort };
            expected[usize::from(layer == Layer::Over)].push((gizmo, rank, x));
        }
        b.seal();
        // What a stable sort of each layer by (gizmo, key) gives.
        for list in &mut expected {
            list.sort_by_key(|&(gizmo, sort, _)| (gizmo, sort));
        }
        prop_assert_eq!(b.items().len(), adds.len());
        for (layer, list) in [Layer::Under, Layer::Over].into_iter().zip(&expected) {
            let kept: Vec<i32> = b.items().iter()
                .filter(|item| item.layer() == layer)
                .map(|item| item.visible().x)
                .collect();
            let sorted: Vec<i32> = list.iter().map(|&(_, _, x)| x).collect();
            prop_assert_eq!(kept, sorted);
        }
    }

    #[test]
    fn the_raster_draws_items_added_in_any_order_as_if_added_sorted(
        keys in prop::collection::vec(0i32..6, 1..12),
    ) {
        // Overlapping squares, each its own colour, added in the order
        // given with keys, then added sorted by key with no keys: the
        // pictures are the same.
        let square = |i: usize| {
            let n = u8::try_from(i).unwrap();
            let x = i32::from(n) * 3;
            Overlay::new(Rect::new(x, x % 7, 8, 8), Rgb::new(40 + n * 17, n * 23, 200 - n * 9), Layer::Under)
        };
        let mut keyed = buf(6, 3);
        for (i, &y) in keys.iter().enumerate() {
            keyed.add_overlay(square(i).with_sort(SortKey::DEFAULT.with_y(y)));
        }
        keyed.seal();
        let mut indices: Vec<usize> = (0..keys.len()).collect();
        indices.sort_by_key(|&i| keys[i]);
        let mut plain = buf(6, 3);
        for i in indices {
            plain.add_overlay(square(i));
        }
        let painter = Painter::new(
            crate::frame::raster::card::build().atlas,
            Image::filled(1, 1, [0, 0, 0, 0]),
            alloc::collections::BTreeMap::new(),
            BG,
        );
        prop_assert_eq!(painter.render(&keyed, 1), painter.render(&plain, 1));
    }
}

// Tickets 3292 and 4120: adding an item is a push, the state that says
// whether the items are in order (`sort::Tails`) stays the items' own, and
// a seal gives the order the walk gave, in one sort.

/// A gizmo over `rect`, in `Over`.
fn gizmo(rect: PxRect) -> GizmoItem {
    GizmoItem::new("t", GizmoRole::Note, GizmoShape::Rect { rect }, FG)
}

/// The items draw-order walks look at, and the ranks seals compare,
/// while `f` runs.
fn counted(f: impl FnOnce()) -> (usize, usize) {
    let before = (rebuilds::walked_so_far(), rebuilds::compared_so_far());
    f();
    (
        rebuilds::walked_so_far() - before.0,
        rebuilds::compared_so_far() - before.1,
    )
}

/// Whether `b`'s tails are those of its items.
fn tails_true(b: &GlyphBuffer) -> bool {
    b.tails == sort::Tails::of(&b.items)
}

#[test]
fn items_added_in_order_walk_none_whatever_the_layers() {
    let mut b = buf(40, 22);
    // Alternating layers, default keys; then runs of each; then rising keys.
    let n = counted(|| {
        for i in 0..300u16 {
            let layer = if i % 2 == 0 {
                Layer::Under
            } else {
                Layer::Over
            };
            let n = u8::try_from(i % 250).unwrap();
            b.add_overlay(rect(n, layer, SortKey::DEFAULT));
        }
        for i in 0..300u16 {
            let layer = if (i / 30) % 2 == 0 {
                Layer::Over
            } else {
                Layer::Under
            };
            b.add_overlay(rect(1, layer, SortKey::band(1).with_y(i.into())));
        }
        b.seal();
    });
    assert_eq!(n, (0, 0));
    assert_eq!(b.items().len(), 600);
}

#[test]
fn descending_keys_are_sorted_once_in_n_log_n() {
    // A top-down map drawn from the bottom row up: every sprite lower
    // than the last. Before 4120 each was inserted at the front.
    let n = 2000;
    let mut b = buf(40, 22);
    let (walked, compared) = counted(|| {
        for y in (0..n).rev() {
            b.add_sprite(
                Sprite::new(image(), SRC, Rect::new(0, 0, 16, 16), Layer::Under)
                    .with_sort(SortKey::DEFAULT.with_y(y)),
            );
        }
        b.seal();
    });
    let bound = 2.0 * f64::from(n) * f64::from(n).log2();
    assert_eq!(walked, 0, "no walk, so no insert");
    assert!(
        f64::from(u32::try_from(compared).unwrap()) < bound,
        "{compared} comparisons, over {bound}"
    );
    let ys: Vec<i32> = b.items().iter().map(|i| i.sort().unwrap().y).collect();
    assert_eq!(ys, (0..n).collect::<Vec<_>>());
    // Sealed again, nothing is compared.
    assert_eq!(counted(|| b.seal()), (0, 0));
}

#[test]
fn keyed_items_after_the_gizmos_go_under_them() {
    let mut b = buf(40, 22);
    for x in 0..100 {
        b.add_gizmo(gizmo(Rect::new(x, 0, 1, 1)));
    }
    let n = counted(|| {
        for i in 0..1000 {
            b.add_overlay(rect(1, Layer::Over, SortKey::DEFAULT.with_y(i)));
        }
    });
    assert_eq!(n, (0, 0), "a push each, nothing looked at");
    b.seal();
    // The keyed items by key, then every gizmo.
    let over: Vec<Option<i32>> = b
        .items()
        .iter()
        .map(|item| item.sort().map(|k| k.y))
        .collect();
    let keyed: Vec<Option<i32>> = (0..1000).map(Some).collect();
    assert_eq!(over[..1000], keyed[..]);
    assert!(over[1000..].iter().all(Option::is_none));
}

#[test]
fn an_item_out_of_order_goes_before_the_gizmos() {
    let mut b = buf(40, 22);
    b.add_overlay(rect(1, Layer::Over, SortKey::band(2)));
    for x in 0..50 {
        b.add_gizmo(gizmo(Rect::new(x, 0, 1, 1)));
    }
    b.add_overlay(rect(2, Layer::Over, SortKey::band(1)));
    assert_eq!(order(&mut b, Layer::Over), [2, 1]);
    assert!(matches!(b.items()[2], Item::Gizmo(_)));
}

#[test]
fn an_item_out_of_order_goes_just_before_the_item_of_its_layer_over_it() {
    // Not after every `Under` item, nor after the `Over` one between: just
    // before the first item of its layer drawn over it, as the walk put it.
    let mut b = buf(10, 4);
    b.add_overlay(rect(1, Layer::Under, SortKey::band(5)));
    b.add_overlay(rect(2, Layer::Over, SortKey::DEFAULT));
    b.add_overlay(rect(3, Layer::Under, SortKey::band(1)));
    b.add_overlay(rect(4, Layer::Over, SortKey::DEFAULT));
    b.seal();
    let reds: Vec<u8> = b.overlays().iter().map(|o| o.color.r).collect();
    assert_eq!(reds, [3, 1, 2, 4]);
}

#[test]
fn one_key_out_of_order_at_the_start_goes_before_all_of_its_layer() {
    let mut b = buf(10, 4);
    b.add_overlay(rect(9, Layer::Under, SortKey::band(1)));
    for n in 1..6 {
        b.add_overlay(rect(n, Layer::Under, SortKey::DEFAULT));
    }
    assert_eq!(order(&mut b, Layer::Under), [1, 2, 3, 4, 5, 9]);
}

#[test]
fn equal_keys_added_out_of_order_keep_the_order_they_were_added_in() {
    let mut b = buf(10, 4);
    let (low, high) = (SortKey::band(1), SortKey::band(2));
    for (n, key) in [(1, high), (2, low), (3, high), (4, low), (5, low)] {
        b.add_overlay(rect(n, Layer::Under, key));
    }
    assert_eq!(order(&mut b, Layer::Under), [2, 4, 5, 1, 3]);
}

#[test]
fn a_fill_between_keyed_sprites_cuts_them_in_their_places() {
    let mut b = buf(10, 4);
    let at = |y| SortKey::DEFAULT.with_y(y);
    let wide = Overlay::new(Rect::new(0, 0, 80, 16), Rgb::new(7, 0, 0), Layer::Under);
    b.add_overlay(rect(9, Layer::Under, at(90)));
    b.add_overlay(wide.with_sort(at(50)));
    b.add_overlay(rect(2, Layer::Over, at(0)));
    b.add_overlay(rect(1, Layer::Under, at(10)));
    // The fill seals first: the parts of the wide one keep its place.
    b.fill_rect(Rect::new(4, 0, 1, 1), BLANK);
    assert!(b.tails.sorted());
    b.add_overlay(rect(5, Layer::Under, at(60)));
    assert_eq!(order(&mut b, Layer::Under), [1, 7, 7, 5, 9]);
    assert_eq!(order(&mut b, Layer::Over), [2]);
}

#[test]
fn the_tails_stay_true_through_blit_fill_and_clear() {
    let mut b = buf(10, 4);
    b.add_overlay(rect(1, Layer::Under, SortKey::band(3)));
    b.add_overlay(rect(20, Layer::Over, SortKey::band(1)));
    b.add_gizmo(gizmo(Rect::new(0, 0, 4, 4)));
    assert!(tails_true(&b));

    // A blit brings keyed items and a gizmo among those there.
    let mut other = buf(3, 2);
    other.add_overlay(rect(2, Layer::Under, SortKey::band(5)));
    other.add_overlay(rect(3, Layer::Over, SortKey::band(0)));
    other.add_gizmo(gizmo(Rect::new(0, 0, 2, 2)));
    b.blit(&other, 6, 2);
    assert!(tails_true(&b));
    b.add_overlay(rect(4, Layer::Under, SortKey::band(4)));
    assert!(tails_true(&b) && !b.tails.sorted());
    assert_eq!(order(&mut b, Layer::Under), [1, 4, 2]);

    // A fill cuts the highest key of `Under` away: the next is in order.
    b.fill_rect(Rect::new(6, 2, 3, 2), BLANK);
    assert!(tails_true(&b));
    b.add_overlay(rect(5, Layer::Under, SortKey::band(4)));
    assert!(b.tails.sorted());
    assert_eq!(order(&mut b, Layer::Under), [1, 4, 5]);

    // A copy of some cells, then a clear: nothing is left to rank under.
    b.copy_from(&other, Rect::new(0, 0, 2, 2));
    assert!(tails_true(&b));
    b.fill_rect(b.bounds(), BLANK);
    assert_eq!(b.items(), []);
    assert_eq!(b.tails, sort::Tails::default());
    b.add_overlay(rect(6, Layer::Over, SortKey::band(-9)));
    assert!(b.tails.sorted());
}

#[test]
#[should_panic(expected = "sealed")]
fn reading_items_added_out_of_order_before_the_seal_panics() {
    let mut b = buf(10, 4);
    b.add_overlay(rect(1, Layer::Under, SortKey::band(2)));
    b.add_overlay(rect(2, Layer::Under, SortKey::band(1)));
    let _ = b.items();
}

/// One step of [`sealing_gives_the_order_of_the_walk`].
#[derive(Clone, Debug)]
enum Step {
    /// An overlay in `Over` or not, at a key.
    Add(bool, (i32, i32, i32)),
    /// A gizmo.
    Gizmo,
    /// A fill of the cells at `(x, y)`, `w` wide.
    Fill(i32, i32, i32),
    /// A blit of a small frame of keyed items and a gizmo at `(x, y)`.
    Blit(i32, i32, (i32, i32, i32)),
    /// A seal, and a look at the order.
    Seal,
}

fn step() -> impl Strategy<Value = Step> {
    let key = (-2i32..3, -3i32..4, -2i32..3);
    prop_oneof![
        8 => (any::<bool>(), key.clone()).prop_map(|(over, k)| Step::Add(over, k)),
        1 => Just(Step::Gizmo),
        1 => (0i32..8, 0i32..4, 1i32..4).prop_map(|(x, y, w)| Step::Fill(x, y, w)),
        1 => (0i32..8, 0i32..4, key).prop_map(|(x, y, k)| Step::Blit(x, y, k)),
        1 => Just(Step::Seal),
    ]
}

/// Puts `item` where the walk before 4120 put it, in `reference`, whose
/// items are always in draw order.
fn insert(reference: &mut GlyphBuffer, item: Item) {
    let mut items = reference.items.clone();
    items.insert(sort::draw_position(&items, &item), item);
    reference.set_items(items);
}

proptest! {
    #[test]
    fn sealing_gives_the_order_of_the_walk(steps in prop::collection::vec(step(), 0..60)) {
        // `b` pushes and seals; `reference` inserts each item where the
        // walk puts it, as every add did before 4120.
        let (mut b, mut reference) = (buf(8, 4), buf(8, 4));
        for (i, step) in steps.iter().enumerate() {
            let x = i32::try_from(i % 60).unwrap();
            let mut add = |item: Item| {
                b.place(item);
                insert(&mut reference, item);
            };
            match *step {
                Step::Add(over, (z, y, order)) => {
                    let layer = if over { Layer::Over } else { Layer::Under };
                    let o = Overlay::new(Rect::new(x, 0, 2, 2), FG, layer)
                        .with_sort(SortKey { z, y, order });
                    add(Item::Rect(o));
                }
                Step::Gizmo => add(Item::Gizmo(gizmo(Rect::new(x, 1, 2, 2)))),
                Step::Fill(cx, cy, w) => {
                    b.fill_rect(Rect::new(cx, cy, w, 1), BLANK);
                    reference.fill_rect(Rect::new(cx, cy, w, 1), BLANK);
                    prop_assert_eq!(&b.items, &reference.items);
                }
                Step::Blit(cx, cy, (z, y, order)) => {
                    let mut other = buf(2, 2);
                    let sort = SortKey { z, y, order };
                    other.add_overlay(Overlay::new(Rect::new(0, 0, 8, 8), FG, Layer::Under).with_sort(sort));
                    other.add_overlay(Overlay::new(Rect::new(4, 4, 8, 8), BG, Layer::Over).with_sort(sort));
                    other.add_gizmo(gizmo(Rect::new(0, 0, 4, 4)));
                    b.blit(&other, cx, cy);
                    // The reference: the blit's cut, then each item it
                    // brings (pushed after what the cut left) walked in.
                    let mut cut = reference.clone();
                    cut.cut_items(Rect::new(cx, cy, 2, 2));
                    reference.blit(&other, cx, cy);
                    let brought = reference.items.split_off(cut.items.len());
                    reference.set_items(reference.items.clone());
                    for item in brought {
                        insert(&mut reference, item);
                    }
                }
                Step::Seal => {
                    b.seal();
                    prop_assert_eq!(&b.items, &reference.items);
                }
            }
            prop_assert!(tails_true(&b), "{:?} {:?}", b.tails, sort::Tails::of(&b.items));
        }
        b.seal();
        prop_assert_eq!(&b.items, &reference.items);
    }
}
