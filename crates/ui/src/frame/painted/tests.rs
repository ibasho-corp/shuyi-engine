use alloc::rc::Rc;

use proptest::prelude::*;

use super::*;
use crate::frame::glyph_buffer::{Cell, GlyphBuffer, Item, Rect};

const ID: PaintedId = PaintedId::new("plasma");

fn white() -> Rgb {
    Rgb::new(255, 255, 255)
}

fn buf() -> GlyphBuffer {
    GlyphBuffer::new(10, 4, Cell::new(' ', white(), Rgb::new(0, 0, 0)))
}

#[test]
fn each_kind_is_made_its_size_with_its_bytes() {
    let rgba = Painted::rgba(5, 3);
    assert_eq!((rgba.size(), rgba.kind()), ((5, 3), PaintedKind::Rgba));
    assert_eq!((rgba.stride(), rgba.pixels().len()), (20, 60));
    assert!(rgba.pixels().iter().all(|&b| b == 0));
    assert!(rgba.palette().is_empty() && rgba.mask().is_none());

    let colours = [Rgb::new(1, 2, 3), Rgb::new(4, 5, 6)];
    let indexed = Painted::indexed(5, 3, &colours);
    assert_eq!(indexed.kind(), PaintedKind::Indexed);
    assert_eq!((indexed.stride(), indexed.pixels().len()), (5, 15));
    assert_eq!(indexed.palette().len(), PALETTE_LEN);
    assert_eq!(&indexed.palette()[..2], &colours);
    assert!(
        indexed.palette()[2..]
            .iter()
            .all(|&c| c == Rgb::new(0, 0, 0))
    );
    let many = vec![white(); 300];
    assert_eq!(Painted::indexed(1, 1, &many).palette().len(), PALETTE_LEN);

    let one_bit = Painted::one_bit(9, 3);
    assert_eq!(one_bit.kind(), PaintedKind::OneBit);
    assert_eq!((one_bit.stride(), one_bit.pixels().len()), (2, 6));
    assert!(one_bit.mask().is_none());
    let masked = one_bit.with_mask();
    assert_eq!(masked.mask(), Some(&[u8::MAX; 6][..]));
    // Only a one-bit picture takes a mask.
    assert!(Painted::rgba(2, 2).with_mask().mask().is_none());

    let empty = Painted::rgba(0, 7);
    assert_eq!((empty.size(), empty.pixels().len()), ((0, 7), 0));
    for picture in [rgba, indexed, masked, empty] {
        assert_eq!(picture.revision(), 0, "{picture:?}");
    }
}

#[test]
fn borrowing_for_writing_moves_the_revision_and_reading_does_not() {
    let mut picture = Painted::indexed(4, 4, &[white()]);
    let _ = (picture.pixels(), picture.palette(), picture.size());
    assert_eq!(picture.revision(), 0);
    picture.pixels_mut()[0] = 1;
    assert_eq!(picture.revision(), 1);
    // Borrowed without a change still counts.
    let _ = picture.pixels_mut();
    assert_eq!(picture.revision(), 2);
    picture.palette_mut()[1] = Rgb::new(9, 9, 9);
    assert_eq!(picture.revision(), 3);
    let mut one_bit = Painted::one_bit(8, 1).with_mask();
    one_bit.mask_mut().unwrap()[0] = 0;
    assert_eq!(one_bit.revision(), 1);
    // It wraps.
    picture.revision = u32::MAX;
    let _ = picture.pixels_mut();
    assert_eq!(picture.revision(), 0);
}

#[test]
fn every_kind_reads_as_rgba() {
    let mut rgba = Painted::rgba(2, 1);
    rgba.pixels_mut().copy_from_slice(&[1, 2, 3, 4, 5, 6, 7, 8]);
    assert_eq!(rgba.rgba_at(1, 0), [5, 6, 7, 8]);

    let mut indexed = Painted::indexed(2, 1, &[Rgb::new(10, 20, 30), Rgb::new(40, 50, 60)]);
    indexed.pixels_mut()[1] = 1;
    assert_eq!(indexed.rgba_at(0, 0), [10, 20, 30, 255]);
    assert_eq!(indexed.rgba_at(1, 0), [40, 50, 60, 255]);
    // An index past the colours given is black.
    indexed.pixels_mut()[1] = 200;
    assert_eq!(indexed.rgba_at(1, 0), [0, 0, 0, 255]);

    let mut one_bit = Painted::one_bit(10, 1).with_mask();
    one_bit
        .pixels_mut()
        .copy_from_slice(&[0b1000_0000, 0b0100_0000]);
    one_bit
        .mask_mut()
        .unwrap()
        .copy_from_slice(&[0b0111_1111, 0xff]);
    // White but left out, black, and white on the second byte.
    assert_eq!(one_bit.rgba_at(0, 0), [255, 255, 255, 0]);
    assert_eq!(one_bit.rgba_at(1, 0), [0, 0, 0, 255]);
    assert_eq!(one_bit.rgba_at(9, 0), [255, 255, 255, 255]);

    let mut out = vec![7; 3];
    one_bit.rgba_into(&mut out);
    assert_eq!(out.len(), 40);
    assert_eq!(&out[36..], &[255, 255, 255, 255]);
    rgba.rgba_into(&mut out);
    assert_eq!(out, rgba.pixels());
}

#[test]
fn the_fingerprint_follows_the_look_not_the_revision() {
    let mut picture = Painted::rgba(3, 3);
    let blank = picture.fingerprint();
    let _ = picture.pixels_mut();
    assert_eq!(picture.fingerprint(), blank);
    picture.pixels_mut()[5] = 1;
    assert_ne!(picture.fingerprint(), blank);
    // Same bytes, another kind or shape: another hash.
    assert_ne!(
        Painted::one_bit(8, 1).fingerprint(),
        Painted::indexed(1, 1, &[]).fingerprint()
    );
    assert_ne!(
        Painted::rgba(1, 2).fingerprint(),
        Painted::rgba(2, 1).fingerprint()
    );
    assert_ne!(
        Painted::one_bit(8, 1).fingerprint(),
        Painted::one_bit(8, 1).with_mask().fingerprint()
    );
    let mut indexed = Painted::indexed(1, 1, &[]);
    let before = indexed.fingerprint();
    indexed.palette_mut()[0] = white();
    assert_ne!(indexed.fingerprint(), before);
}

#[test]
fn a_picture_put_over_another_takes_a_revision_past_it() {
    let mut table = PaintedTable::default();
    assert!(table.is_empty());
    let first = table.get_or_insert_with(ID, || Painted::rgba(2, 2));
    let _ = first.pixels_mut();
    let _ = first.pixels_mut();
    // There already: the maker isn't called, and its size doesn't matter.
    let again = table.get_or_insert_with(ID, || panic!("made twice"));
    assert_eq!((again.size(), again.revision()), ((2, 2), 2));
    let replaced = table.insert(ID, Painted::rgba(4, 4));
    assert_eq!((replaced.size(), replaced.revision()), ((4, 4), 3));
    assert_eq!(table.len(), 1);
    assert_eq!(
        table.iter().map(|(id, _)| id.name()).collect::<Vec<_>>(),
        ["plasma"]
    );
    assert!(!table.is_empty());
    table.insert(PaintedId::new("other"), Painted::rgba(1, 1));
    assert_eq!(table.len(), 2);
    table.remove(PaintedId::new("other"));
    assert!(table.get_mut(ID).is_some());
    assert_eq!(table.remove(ID).map(|p| p.size()), Some((4, 4)));
    assert!(table.get(ID).is_none());
}

#[test]
fn absorbing_the_same_look_keeps_the_revision_and_another_moves_it() {
    let mut table = PaintedTable::default();
    let mut picture = Painted::rgba(2, 2);
    picture.pixels_mut()[0] = 9;
    table.absorb(ID, &picture);
    assert_eq!(table.get(ID).map(Painted::revision), Some(1));
    // A copy made again, at its own revision: nothing moves.
    let mut same = Painted::rgba(2, 2);
    for _ in 0..5 {
        same.pixels_mut()[0] = 9;
    }
    table.absorb(ID, &same);
    assert_eq!(table.get(ID).map(Painted::revision), Some(1));
    same.pixels_mut()[1] = 1;
    table.absorb(ID, &same);
    let now = table.get(ID).unwrap();
    assert_eq!((now.revision(), now.pixels()[1]), (2, 1));
}

#[test]
fn updating_with_the_same_look_keeps_the_picture_and_its_revision() {
    let mut table = PaintedTable::default();
    let grey = |level: u8| {
        let mut picture = Painted::indexed(2, 2, &[Rgb::new(level, level, level)]);
        let _ = picture.pixels_mut();
        picture
    };
    assert_eq!(table.update(ID, grey(1)).revision(), 1);
    // Made again the same, its own revision moved: the table's stays.
    let mut again = grey(1);
    let _ = again.palette_mut();
    assert_eq!(table.update(ID, again).revision(), 1);
    assert_eq!(table.update(ID, grey(2)).revision(), 2);
    assert_eq!(
        table.get(ID).map(|p| p.palette()[0]),
        Some(Rgb::new(2, 2, 2))
    );
}

#[test]
fn a_painted_item_is_clipped_and_drawing_again_keeps_its_picture() {
    let mut b = buf();
    b.pictures_mut().insert(ID, Painted::rgba(4, 4));
    let src = Rect::new(0, 0, 4, 4);
    // Half off the right edge (the buffer is 80 pixels wide).
    b.add_painted(PaintedSprite::new(
        ID,
        src,
        Rect::new(72, 0, 16, 16),
        Layer::Over,
    ));
    // Nothing to show: dropped.
    b.add_painted(PaintedSprite::new(
        ID,
        Rect::new(0, 0, 0, 4),
        src,
        Layer::Over,
    ));
    b.add_painted(PaintedSprite::new(
        ID,
        src,
        Rect::new(200, 0, 4, 4),
        Layer::Over,
    ));
    let painted = b.painted_sprites();
    assert_eq!(painted.len(), 1);
    assert_eq!(
        (painted[0].dest, painted[0].clip),
        (Rect::new(72, 0, 16, 16), Rect::new(72, 0, 8, 16))
    );
    assert_eq!(b.items()[0].visible(), Rect::new(72, 0, 8, 16));
    assert!(b.sprites().is_empty() && b.overlays().is_empty());
    // Cells replaced under it cut it; the picture stays.
    b.fill_rect(b.bounds(), Cell::new(' ', white(), white()));
    assert_eq!(b.items(), []);
    assert_eq!(b.pictures().len(), 1);
}

#[test]
fn cells_drawn_over_part_of_a_painted_item_cut_it() {
    let mut b = buf();
    // Over cells 0 to 3 of row 0 (8 × 16 pixels each).
    let dest = Rect::new(0, 0, 32, 16);
    b.add_painted(PaintedSprite::new(
        ID,
        Rect::new(0, 0, 4, 4),
        dest,
        Layer::Over,
    ));
    b.fill_rect(Rect::new(0, 0, 2, 1), Cell::new(' ', white(), white()));
    let left = b.painted_sprites();
    assert_eq!(left.len(), 1);
    assert_eq!(
        (left[0].dest, left[0].clip),
        (dest, Rect::new(16, 0, 16, 16))
    );
}

#[test]
fn fading_darkens_a_painted_item() {
    let mut b = buf();
    let item = PaintedSprite::new(
        ID,
        Rect::new(0, 0, 4, 4),
        Rect::new(0, 0, 8, 8),
        Layer::Under,
    );
    b.add_painted(item);
    b.fade(0.4);
    assert_eq!(b.painted_sprites()[0].brightness, 102);
}

#[test]
fn a_blit_brings_its_pictures_and_moves_its_items() {
    let mut frame = buf();
    let make = |pixel: u8| {
        let mut part = GlyphBuffer::new(2, 1, Cell::new(' ', white(), white()));
        let picture = part
            .pictures_mut()
            .get_or_insert_with(ID, || Painted::rgba(1, 1));
        picture.pixels_mut()[0] = pixel;
        let one = Rect::new(0, 0, 1, 1);
        part.add_painted(PaintedSprite::new(
            ID,
            one,
            Rect::new(2, 2, 4, 4),
            Layer::Over,
        ));
        part
    };
    frame.blit(&make(5), 3, 1);
    let moved = frame.painted_sprites()[0];
    assert_eq!(moved.dest, Rect::new(26, 18, 4, 4));
    assert_eq!(
        frame
            .pictures()
            .get(ID)
            .map(|p| (p.revision(), p.pixels()[0])),
        Some((1, 5))
    );
    // The same picture made again comes in without a new revision.
    frame.blit(&make(5), 3, 1);
    assert_eq!(frame.pictures().get(ID).map(Painted::revision), Some(1));
    frame.blit(&make(6), 3, 1);
    assert_eq!(
        frame
            .pictures()
            .get(ID)
            .map(|p| (p.revision(), p.pixels()[0])),
        Some((2, 6))
    );
    // A buffer without painted items brings none.
    let mut other = buf();
    other
        .pictures_mut()
        .insert(PaintedId::new("unused"), Painted::rgba(1, 1));
    frame.blit(&other, 0, 0);
    assert_eq!(frame.pictures().len(), 1);
}

#[test]
fn a_backdrops_scene_brings_its_pictures() {
    let mut frame = buf();
    let mut scene = buf();
    scene.pictures_mut().insert(ID, Painted::one_bit(8, 8));
    let one = Rect::new(0, 0, 8, 8);
    scene.add_painted(PaintedSprite::new(ID, one, one, Layer::Over));
    frame.set_backdrop(Rc::new(scene), frame.bounds(), (0.0, 0.0), 1);
    assert_eq!(
        frame.pictures().get(ID).map(Painted::kind),
        Some(PaintedKind::OneBit)
    );
    let scene_items = frame.backdrop().map(|b| b.scene().items().to_vec());
    assert!(matches!(scene_items.as_deref(), Some([Item::Painted(_)])));
}

#[test]
fn its_debug_text_names_it_without_its_pixels() {
    let text = format!("{:?}", Painted::rgba(320, 200));
    assert!(text.starts_with("Painted(320x200 rgba r0 "), "{text}");
    assert!(text.len() < 60, "{text}");
    assert_eq!(ID.to_string(), "plasma");
}

#[test]
fn a_tagged_picture_answers_its_tag_and_an_untagged_one_none() {
    let picture = Painted::rgba(2, 2).tagged(b"a");
    assert_eq!(picture.tag(), b"a");
    assert_eq!(Painted::rgba(2, 2).tag(), b"");
    // An empty tag takes it off, and a tag has no longest length.
    assert_eq!(picture.tagged(b"").tag(), b"");
    let long = vec![7; 1000];
    assert_eq!(Painted::one_bit(1, 1).tagged(&long).tag(), &long[..]);
}

#[test]
fn setting_a_tag_leaves_the_revision_and_the_fingerprint() {
    let mut picture = Painted::rgba(2, 2);
    picture.pixels_mut()[0] = 3;
    let before = (picture.revision(), picture.fingerprint());
    let untagged = picture.clone();
    picture.set_tag(b"level 3");
    assert_eq!((picture.revision(), picture.fingerprint()), before);
    assert_eq!(picture.tag(), b"level 3");
    // The same look, and another picture: the tag is part of equality.
    assert!(picture.same_look(&untagged));
    assert_ne!(picture, untagged);
    picture.set_tag(b"");
    assert_eq!(picture, untagged);
}

#[test]
fn a_tagged_picture_is_made_again_only_for_another_tag() {
    let mut table = PaintedTable::default();
    let mut made = 0;
    let mut ask = |table: &mut PaintedTable, tag: &[u8]| {
        let picture = table.tagged_or_insert_with(ID, tag, || {
            made += 1;
            // A tag the maker set is replaced by the one asked for.
            Painted::rgba(2, 2).tagged(b"the maker's")
        });
        (picture.revision(), picture.tag().to_vec())
    };
    assert_eq!(ask(&mut table, b"a"), (0, b"a".to_vec()));
    assert_eq!(ask(&mut table, b"a"), (0, b"a".to_vec()));
    // Another tag: made again, at a revision past the old one's.
    assert_eq!(ask(&mut table, b"b"), (1, b"b".to_vec()));
    // A tag that only starts the same is another tag.
    assert_eq!(ask(&mut table, b"bb"), (2, b"bb".to_vec()));
    assert_eq!(made, 3);
    // The picture kept is the table's own, pixels written since included.
    table.get_mut(ID).unwrap().pixels_mut()[0] = 9;
    let kept = table.tagged_or_insert_with(ID, b"bb", || panic!("made twice"));
    assert_eq!((kept.revision(), kept.pixels()[0]), (3, 9));
}

#[test]
fn an_empty_tag_matches_nothing() {
    let mut table = PaintedTable::default();
    let mut made = 0;
    let mut paint = || {
        made += 1;
        Painted::rgba(1, 1)
    };
    for revision in 0..3 {
        let picture = table.tagged_or_insert_with(ID, b"", &mut paint);
        assert_eq!(picture.revision(), revision);
        assert_eq!(picture.tag(), b"");
    }
    // Over a picture put in with no tag, any tag makes it again.
    table.insert(ID, Painted::rgba(4, 4));
    let picture = table.tagged_or_insert_with(ID, b"a", &mut paint);
    assert_eq!((picture.size(), picture.tag()), ((1, 1), &b"a"[..]));
    assert_eq!(made, 4);
    // `insert` keeps the new picture's own tag.
    let put = table.insert(ID, Painted::rgba(4, 4).tagged(b"mine"));
    assert_eq!(put.tag(), b"mine");
    table.tagged_or_insert_with(ID, b"mine", || panic!("made twice"));
}

#[test]
fn updating_with_the_same_look_and_another_tag_takes_the_tag_only() {
    let mut table = PaintedTable::default();
    let grey = |tag: &[u8]| {
        let mut picture = Painted::rgba(1, 1).tagged(tag);
        picture.pixels_mut()[0] = 128;
        picture
    };
    table.update(ID, grey(b"noon"));
    let at = table.get(ID).unwrap().pixels().as_ptr();
    let kept = table.update(ID, grey(b"dusk"));
    assert_eq!((kept.revision(), kept.tag()), (1, &b"dusk"[..]));
    // The table's own pixels, not the incoming picture's.
    assert_eq!(kept.pixels().as_ptr(), at);
    // An untagged one of the same look takes the tag off.
    assert_eq!(table.update(ID, grey(b"")).tag(), b"");
    // One that differs replaces it, tag and all.
    let mut other = grey(b"night");
    other.pixels_mut()[0] = 0;
    let replaced = table.update(ID, other);
    assert_eq!((replaced.revision(), replaced.tag()), (2, &b"night"[..]));
}

#[test]
fn absorbing_the_same_look_and_another_tag_takes_the_tag_only() {
    let mut table = PaintedTable::default();
    table.absorb(ID, &Painted::rgba(1, 1).tagged(b"a"));
    assert_eq!(table.get(ID).map(Painted::tag), Some(&b"a"[..]));
    table.absorb(ID, &Painted::rgba(1, 1).tagged(b"b"));
    let now = table.get(ID).unwrap();
    assert_eq!((now.revision(), now.tag()), (0, &b"b"[..]));
    let mut other = Painted::rgba(1, 1).tagged(b"c");
    other.pixels_mut()[0] = 1;
    table.absorb(ID, &other);
    let now = table.get(ID).unwrap();
    assert_eq!((now.revision(), now.tag()), (1, &b"c"[..]));
}

#[test]
fn clone_from_copies_a_longer_and_a_shorter_tag() {
    let source = Painted::rgba(1, 1).tagged(b"four");
    for old in [&b"longer than four"[..], b"no", b"", b"same"] {
        let mut picture = Painted::rgba(1, 1).tagged(old);
        picture.clone_from(&source);
        assert_eq!(picture, source, "over {old:?}");
        assert_eq!(picture.tag(), b"four");
    }
    // As long: the tag's memory is kept.
    let mut picture = Painted::rgba(1, 1).tagged(b"same");
    let at = picture.tag().as_ptr();
    picture.clone_from(&source);
    assert_eq!(picture.tag().as_ptr(), at);
    assert_eq!(source.clone().tag(), b"four");
    // A table's copy brings each picture's tag too.
    let mut from = PaintedTable::default();
    from.insert(ID, source);
    let mut into = PaintedTable::default();
    into.insert(ID, Painted::rgba(1, 1).tagged(b"old"));
    into.clone_from(&from);
    assert_eq!(into, from);
    assert_eq!(from.clone().get(ID).map(Painted::tag), Some(&b"four"[..]));
}

/// A buffer whose picture [`ID`], one grey pixel, is tagged `tag` and
/// shown.
fn tagged_part(tag: &[u8]) -> GlyphBuffer {
    let mut part = buf();
    part.pictures_mut()
        .tagged_or_insert_with(ID, tag, || Painted::rgba(1, 1));
    let one = Rect::new(0, 0, 1, 1);
    part.add_painted(PaintedSprite::new(ID, one, one, Layer::Over));
    part
}

fn tag_in(frame: &GlyphBuffer) -> Option<&[u8]> {
    frame.pictures().get(ID).map(Painted::tag)
}

#[test]
fn a_blit_a_backdrop_and_a_copy_bring_a_pictures_tag() {
    let mut frame = buf();
    frame.blit(&tagged_part(b"a"), 0, 0);
    assert_eq!(tag_in(&frame), Some(&b"a"[..]));
    // Made again from other inputs with the same pixels: the tag still
    // arrives, and nothing is uploaded.
    frame.blit(&tagged_part(b"b"), 0, 0);
    assert_eq!(tag_in(&frame), Some(&b"b"[..]));
    assert_eq!(frame.pictures().get(ID).map(Painted::revision), Some(0));

    let mut behind = buf();
    behind.set_backdrop(
        Rc::new(tagged_part(b"scene")),
        behind.bounds(),
        (0.0, 0.0),
        1,
    );
    assert_eq!(tag_in(&behind), Some(&b"scene"[..]));

    let mut copy = buf();
    copy.pictures_mut()
        .insert(ID, Painted::rgba(1, 1).tagged(b"an older, longer tag"));
    copy.clone_from(&frame);
    assert_eq!(tag_in(&copy), Some(&b"b"[..]));
    assert_eq!(tag_in(&frame.clone()), Some(&b"b"[..]));
}

#[test]
fn its_debug_text_shows_a_tags_length_only_when_it_has_one() {
    let plain = format!("{:?}", Painted::rgba(2, 2));
    assert!(plain.ends_with(')') && !plain.contains("tag"), "{plain}");
    let tagged = format!("{:?}", Painted::rgba(2, 2).tagged(b"level 3"));
    assert_eq!(tagged, format!("{} tag=7B)", &plain[..plain.len() - 1]));
}

/// Puts a picture in the table as `id`, each way there is, over none.
type PutIn = fn(&mut PaintedTable, PaintedId, Painted);

/// Every way a table takes a picture it has none of.
const PUT_IN: [(&str, PutIn); 5] = [
    ("insert", |table, id, picture| {
        table.insert(id, picture);
    }),
    ("update", |table, id, picture| {
        table.update(id, picture);
    }),
    ("tagged_or_insert_with", |table, id, picture| {
        table.tagged_or_insert_with(id, b"tag", || picture);
    }),
    ("get_or_insert_with", |table, id, picture| {
        table.get_or_insert_with(id, || picture);
    }),
    ("absorb", |table, id, picture| table.absorb(id, &picture)),
];

/// A 2 × 1 picture painted `times` times.
fn painted(times: u32) -> Painted {
    let mut picture = Painted::rgba(2, 1);
    for _ in 0..times {
        picture.pixels_mut()[0] = 1;
    }
    picture
}

#[test]
fn a_picture_put_in_after_one_was_taken_out_has_a_revision_past_it() {
    let (map, other) = (PaintedId::new("map"), PaintedId::new("other"));
    for (name, put_in) in PUT_IN {
        let revision = |table: &PaintedTable, id| table.get(id).map(Painted::revision);
        let mut table = PaintedTable::default();
        // Nothing taken out yet: its own revision.
        put_in(&mut table, map, painted(3));
        assert_eq!(revision(&table, map), Some(3), "{name}");
        assert_eq!(table.remove(map).map(|p| p.revision()), Some(3));
        assert_eq!(table.remove(map), None);
        // Of a lower, the same and a higher revision.
        for (times, want) in [(1, 4), (4, 5), (9, 9)] {
            put_in(&mut table, map, painted(times));
            assert_eq!(revision(&table, map), Some(want), "{name} {times}");
            table.remove(map);
        }
        // One of a lower revision taken out lowers nothing, and a copy
        // of the table starts where it does.
        put_in(&mut table, other, painted(0));
        let mut into = PaintedTable::default();
        into.clone_from(&table);
        for mut copy in [table.clone(), into, table] {
            put_in(&mut copy, map, painted(0));
            assert_eq!(revision(&copy, map), Some(10), "{name}");
        }
    }
}

#[test]
fn tables_of_the_same_pictures_are_equal_whatever_was_taken_out() {
    let map = PaintedId::new("map");
    let mut table = PaintedTable::default();
    table.insert(map, painted(5));
    table.remove(map);
    assert_eq!(table, PaintedTable::default());
    assert_eq!(format!("{table:?}"), "PaintedTable {}");
    table.insert(map, painted(0));
    assert_ne!(table, PaintedTable::default());
}

/// A picture of any kind, size and bytes.
fn any_picture() -> impl Strategy<Value = Painted> {
    let bytes = || proptest::collection::vec(any::<u8>(), 1..40);
    (0..4, 0..20_u16, 0..5_u16, bytes(), bytes()).prop_map(|(kind, w, h, bytes, others)| {
        let grey = |&b: &u8| Rgb::new(b, b ^ 0x55, b.wrapping_mul(3));
        let mut picture = match kind {
            0 => Painted::rgba(w, h),
            1 => Painted::indexed(w, h, &others.iter().map(grey).collect::<Vec<_>>()),
            2 => Painted::one_bit(w, h),
            _ => Painted::one_bit(w, h).with_mask(),
        };
        let fill = |to: &mut [u8], from: &[u8]| {
            for (to, from) in to.iter_mut().zip(from.iter().cycle()) {
                *to = *from;
            }
        };
        fill(picture.pixels_mut(), &bytes);
        if let Some(mask) = picture.mask_mut() {
            fill(mask, &others);
        }
        picture
    })
}

proptest! {
    #[test]
    fn the_whole_picture_as_rgba_is_each_pixel_as_rgba(
        picture in any_picture(),
        old in proptest::collection::vec(any::<u8>(), 0..500),
    ) {
        let (w, h) = picture.size();
        let pixels: Vec<u8> = (0..h)
            .flat_map(|y| (0..w).map(move |x| (x, y)))
            .flat_map(|(x, y)| picture.rgba_at(x, y))
            .collect();
        let mut out = old.clone();
        picture.rgba_into(&mut out);
        prop_assert_eq!(&out, &pixels);
        let mut scratch = old;
        prop_assert_eq!(picture.rgba_bytes(&mut scratch), &pixels[..]);
    }

    /// Any writes: what differs from an older revision, if it can say, lies
    /// in the rectangle it names.
    #[test]
    fn what_was_written_since_a_revision_holds_all_that_differs(
        writes in proptest::collection::vec((0..8, 0..8, 1..4, 1..4, 0..9_u8), 1..30),
        start in prop_oneof![Just(0), Just(u32::MAX - 5)],
    ) {
        let mut picture = Painted::rgba(8, 8);
        picture.set_revision(start);
        let mut seen = vec![picture.clone()];
        for (x, y, w, h, byte) in writes {
            if byte == 0 {
                picture.pixels_mut()[0] ^= 1;
            } else {
                let bytes = usize::try_from(w * h * 4).unwrap();
                picture.write_rect(Rect::new(x, y, w, h), &vec![byte; bytes]);
            }
            seen.push(picture.clone());
            // The revision before is always known, unless all was written.
            let before = seen[seen.len() - 2].revision();
            prop_assert_eq!(picture.written_since(before).is_none(), byte == 0);
            for old in &seen {
                let Some(part) = picture.written_since(old.revision()) else {
                    continue;
                };
                for (x, y) in (0..8).flat_map(|y| (0..8).map(move |x| (x, y))) {
                    let same = old.rgba_at(x, y) == picture.rgba_at(x, y);
                    prop_assert!(same || part.contains(x.into(), y.into()));
                }
            }
        }
    }
}

#[test]
fn an_rgba_picture_lends_its_own_pixels() {
    let picture = Painted::rgba(3, 2);
    let mut scratch = Vec::new();
    let lent = picture.rgba_bytes(&mut scratch).as_ptr();
    assert_eq!(lent, picture.pixels().as_ptr());
    assert_eq!(scratch, Vec::<u8>::new());
}

#[test]
fn a_rectangle_that_doesnt_fit_writes_nothing() {
    let refused = |mut picture: Painted, rect, bytes| {
        let before = picture.clone();
        assert!(!picture.write_rect(rect, &vec![9; bytes]), "{rect:?}");
        assert_eq!(picture, before);
    };
    let at = Rect::new;
    for (rect, bytes) in [
        (at(-1, 0, 2, 1), 8),
        (at(3, 0, 2, 1), 8),
        (at(0, 3, 1, 2), 8),
        (at(i32::MAX, 0, i32::MAX, 1), 8),
        (at(0, 0, 0, 1), 0),
        (at(0, 0, -1, -1), 4),
        (at(0, 0, 2, 1), 7),
        (at(0, 0, 2, 1), 12),
    ] {
        refused(Painted::rgba(4, 4), rect, bytes);
    }
    refused(Painted::indexed(4, 4, &[]), at(0, 0, 1, 1), 4);
    refused(Painted::one_bit(8, 8), at(0, 0, 1, 1), 4);
    refused(Painted::rgba(0, 4), at(0, 0, 1, 1), 4);
}

#[test]
fn a_rectangle_writes_its_own_pixels_and_no_others() {
    let mut picture = Painted::rgba(5, 4);
    let bytes: Vec<u8> = (1..=24).collect();
    assert!(picture.write_rect(Rect::new(2, 1, 3, 2), &bytes));
    for (x, y) in (0..4).flat_map(|y| (0..5).map(move |x| (x, y))) {
        let wanted = if x >= 2 && (1..3).contains(&y) {
            let first = u8::try_from(((y - 1) * 3 + x - 2) * 4).unwrap() + 1;
            [first, first + 1, first + 2, first + 3]
        } else {
            [0; 4]
        };
        assert_eq!(picture.rgba_at(x, y), wanted, "{x}, {y}");
    }
}

#[test]
fn rectangles_written_since_a_revision_are_joined() {
    let mut picture = Painted::rgba(64, 4);
    let mut dot = |x| {
        assert!(picture.write_rect(Rect::new(x, 1, 1, 1), &[9; 4]));
        picture.clone()
    };
    // A copy knows nothing of before it.
    assert_eq!(dot(1).written_since(0), None);
    for x in [3, 5] {
        dot(x);
    }
    assert_eq!(picture.written_since(3), Some(Rect::new(0, 0, 0, 0)));
    assert_eq!(picture.written_since(2), Some(Rect::new(5, 1, 1, 1)));
    assert_eq!(picture.written_since(1), Some(Rect::new(3, 1, 3, 1)));
    assert_eq!(picture.written_since(0), Some(Rect::new(1, 1, 5, 1)));
    // A revision it never had.
    assert_eq!(picture.written_since(4), None);
    // Past what it tells apart, the last ones still stand alone.
    for x in 10..30 {
        assert!(picture.write_rect(Rect::new(x, 2, 1, 1), &[9; 4]));
    }
    assert_eq!(picture.written_since(22), Some(Rect::new(29, 2, 1, 1)));
    assert_eq!(picture.written_since(0), Some(Rect::new(1, 1, 29, 2)));
}

#[test]
fn a_picture_put_in_a_table_forgets_what_was_written() {
    let dotted = |byte| {
        let mut picture = Painted::rgba(4, 4);
        assert!(picture.write_rect(Rect::new(1, 1, 1, 1), &[byte; 4]));
        picture
    };
    let known = |table: &PaintedTable| {
        let picture = table.get(ID).unwrap();
        picture.written_since(picture.revision().wrapping_sub(1))
    };
    let mut table = PaintedTable::default();
    table.insert(ID, dotted(1));
    assert_eq!(known(&table), None);
    table.insert(ID, dotted(2));
    assert_eq!(known(&table), None);
    table.update(ID, dotted(3));
    assert_eq!(known(&table), None);
    table.absorb(ID, &dotted(4));
    assert_eq!(known(&table), None);
    let one = Rect::new(2, 2, 1, 1);
    assert!(table.get_mut(ID).unwrap().write_rect(one, &[9; 4]));
    assert_eq!(known(&table), Some(one));
    // Kept, as it looks the same: so is what it knows.
    let same = table.get(ID).unwrap().clone();
    table.absorb(ID, &same);
    table.update(ID, same);
    assert_eq!(known(&table), Some(one));
    let mut copy = table.clone();
    assert_eq!(known(&copy), None);
    assert_eq!(copy, table);
    assert!(copy.get_mut(ID).unwrap().write_rect(one, &[8; 4]));
    copy.clone_from(&table);
    assert_eq!(known(&copy), None);
}
