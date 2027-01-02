//! What a look's held pictures come back as, and at which revisions.

use super::*;

const MAP: PaintedId = PaintedId::new("map");

/// A 2 × 1 picture of `byte`s, painted once: revision 1.
fn of(byte: u8) -> Painted {
    let mut picture = Painted::rgba(2, 1);
    picture.pixels_mut().fill(byte);
    picture
}

fn table(byte: u8) -> PaintedTable {
    let mut table = PaintedTable::default();
    table.insert(MAP, of(byte));
    table
}

/// Picture `MAP`'s first byte and revision.
fn map(table: &PaintedTable) -> Option<(u8, u32)> {
    table.get(MAP).map(|p| (p.pixels()[0], p.revision()))
}

/// Writes `byte`s in picture `MAP`.
fn write(table: &mut PaintedTable, byte: u8) {
    if let Some(picture) = table.get_mut(MAP) {
        picture.pixels_mut().fill(byte);
    }
}

#[test]
fn the_old_picture_keeps_one_revision_and_the_screens_own_is_past_it() {
    let (mut held, old) = (HeldPictures::default(), of(7));
    let mut table = table(1);
    for _ in 0..3 {
        held.show(&mut table, MAP, &old);
        assert_eq!(map(&table), Some((7, 2)));
        // A second item of the picture changes nothing.
        held.show(&mut table, MAP, &old);
        assert_eq!(map(&table), Some((7, 2)));
        held.give_back(&mut table);
        assert_eq!(map(&table), Some((1, 3)));
    }
    // Written by the screens, its revision is already past.
    write(&mut table, 5);
    assert_eq!(map(&table), Some((5, 4)));
    held.show(&mut table, MAP, &old);
    assert_eq!(map(&table), Some((7, 2)));
    held.give_back(&mut table);
    assert_eq!(map(&table), Some((5, 4)));
    // Nothing held, nothing to give.
    held.give_back(&mut table);
    assert_eq!(map(&table), Some((5, 4)));
}

#[test]
fn a_picture_that_looks_the_same_stays_with_its_tag() {
    let mut held = HeldPictures::default();
    let mut table = table(7);
    table.insert(MAP, of(7).tagged(b"new"));
    held.show(&mut table, MAP, &of(7).tagged(b"old"));
    assert_eq!(map(&table), Some((7, 2)));
    assert_eq!(table.get(MAP).map(Painted::tag), Some(&b"new"[..]));
    held.give_back(&mut table);
    assert_eq!(map(&table), Some((7, 2)));
}

#[test]
fn after_a_frame_of_the_screens_own_the_old_picture_takes_a_new_revision() {
    let (mut held, old) = (HeldPictures::default(), of(7));
    let mut table = table(1);
    held.show(&mut table, MAP, &old);
    held.give_back(&mut table);
    write(&mut table, 7);
    held.show(&mut table, MAP, &old);
    assert_eq!(map(&table), Some((7, 4)));
    held.give_back(&mut table);
    write(&mut table, 1);
    held.show(&mut table, MAP, &old);
    assert_eq!(map(&table), Some((7, 6)));
}

#[test]
fn a_picture_the_screens_lack_goes_again() {
    let (mut held, old) = (HeldPictures::default(), of(7));
    let mut table = table(1);
    table.remove(MAP);
    for _ in 0..3 {
        held.show(&mut table, MAP, &old);
        assert_eq!(map(&table), Some((7, 2)));
        held.give_back(&mut table);
        assert_eq!(map(&table), None);
    }
    // One the screens put in then is past the one shown.
    table.insert(MAP, of(5));
    assert_eq!(map(&table), Some((5, 3)));
}

#[test]
fn a_picture_a_copy_brought_goes_again_and_keeps_its_revision() {
    let (mut held, old) = (HeldPictures::default(), of(7));
    let mut table = PaintedTable::default();
    for _ in 0..3 {
        table.absorb(MAP, &old);
        held.added(&mut table, MAP);
        assert_eq!(map(&table), Some((7, 1)));
        held.give_back(&mut table);
        assert_eq!(map(&table), None);
    }
    // No cell brought it.
    held.added(&mut table, MAP);
    held.give_back(&mut table);
    assert_eq!(map(&table), None);
}

#[test]
fn a_picture_a_module_changed_over_the_look_is_the_modules() {
    let old = of(7);
    let over: [fn(&mut PaintedTable); 3] = [
        |table| write(table, 9),
        |table| {
            table.insert(MAP, of(9));
        },
        |table| {
            table.remove(MAP);
            table.insert(MAP, of(9));
        },
    ];
    for change in over {
        let mut held = HeldPictures::default();
        let mut table = table(1);
        held.show(&mut table, MAP, &old);
        change(&mut table);
        held.give_back(&mut table);
        assert_eq!(map(&table), Some((9, 3)));
        // Shown again, the old one's revision is past the module's.
        held.show(&mut table, MAP, &old);
        assert_eq!(map(&table), Some((7, 4)));
        held.give_back(&mut table);
        assert_eq!(map(&table), Some((9, 5)));
    }
    // Taken out, it stays out.
    let mut held = HeldPictures::default();
    let mut table = table(1);
    held.show(&mut table, MAP, &old);
    table.remove(MAP);
    held.give_back(&mut table);
    assert_eq!(map(&table), None);
}
