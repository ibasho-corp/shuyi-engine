use super::*;
use crate::storage::{FaultyStorage, MemoryStorage};
use proptest::prelude::*;
use serde::{Deserialize, Deserializer};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Run {
    version: u32,
    gold: u32,
}

impl SaveFormat for Run {
    const NAME: &'static str = "Run";
    const VERSION: u32 = 2;
    const OLDEST: u32 = 2;
}

/// The same save, of a build that also reads version 1.
#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Next {
    version: u32,
    gold: u32,
}

impl SaveFormat for Next {
    // check-text: not player text, the save's type name
    const NAME: &'static str = "Run";
    const VERSION: u32 = 3;
    const OLDEST: u32 = 2;

    fn upgrade<'de, D: Deserializer<'de>>(_: u32, from: D) -> Result<Self, D::Error> {
        let mut save = Self::deserialize(from)?;
        save.version = Self::VERSION;
        Ok(save)
    }
}

const ONE: Slot = Slot::Numbered(1);
const TWO: Slot = Slot::Numbered(2);

fn run(gold: u32) -> Run {
    Run { version: 2, gold }
}

fn header(steps: u64) -> SlotHeader {
    SlotHeader::new(LogLine::new("run.label").with_arg("n", 1), steps)
}

fn slots<F: SaveFormat + Serialize + DeserializeOwned>(
    storage: &mut dyn Storage,
) -> SaveSlots<'_, F> {
    SaveSlots::new(storage, ProfileId::FIRST, 3)
}

fn state(slots: &SaveSlots<'_, Run>, slot: Slot) -> SlotState {
    let listed = slots.list().unwrap();
    listed.into_iter().find(|(s, _)| *s == slot).unwrap().1
}

fn gold(slots: &SaveSlots<'_, Run>, slot: Slot) -> Option<u32> {
    slots.read(slot).save.into_save().map(|run| run.gold)
}

#[test]
fn the_keys_name_their_profile_and_the_header_round_trips() {
    let mut storage = MemoryStorage::new();
    let at = Some(WallTime(7_000));
    let mut two = SaveSlots::<Run>::new(&mut storage, ProfileId::FIRST, 3);
    two.write(TWO, &run(1), header(9).with_saved_at(at))
        .unwrap();
    two.autosave(&run(2), header(10)).unwrap();
    let mut keys = storage.list().unwrap();
    keys.sort();
    let expected = [
        "p1-save-2",
        "p1-save-2-header",
        "p1-save-auto",
        "p1-save-auto-header",
    ];
    assert_eq!(keys, expected);

    let slots = slots::<Run>(&mut storage);
    let SlotState::Saved(kept) = state(&slots, TWO) else {
        panic!("not saved")
    };
    assert_eq!(kept.label, header(9).label);
    assert_eq!((kept.version, kept.played_steps, kept.written), (2, 9, 1));
    assert_eq!(kept.saved_at, at);
    assert_eq!(kept.save, hash("(version:2,gold:1)"));
    let read = slots.read(TWO);
    assert_eq!((read.header, read.older_header), (Some(kept), false));
}

/// A storage that fails the test if a save's body is read.
#[derive(Debug)]
struct NoBodies(MemoryStorage);

impl Storage for NoBodies {
    fn read(&self, key: &str) -> Result<Option<String>, StorageError> {
        assert!(key.ends_with("-header"), "a save was read: {key}");
        self.0.read(key)
    }
    fn write(&mut self, key: &str, value: &str) -> Result<(), StorageError> {
        self.0.write(key, value)
    }
    fn delete(&mut self, key: &str) -> Result<(), StorageError> {
        self.0.delete(key)
    }
    fn list(&self) -> Result<Vec<String>, StorageError> {
        self.0.list()
    }
}

#[test]
fn a_list_reads_no_save_and_one_damaged_header_hides_no_other() {
    let mut storage = MemoryStorage::new();
    let mut all = slots::<Run>(&mut storage);
    for n in 1..=3 {
        all.write(Slot::Numbered(n), &run(n.into()), header(1))
            .unwrap();
    }
    all.autosave(&run(4), header(1)).unwrap();
    let mut quiet = NoBodies(storage.clone());
    let listed = slots::<Run>(&mut quiet).list().unwrap();
    let saved = |(_, s): &(Slot, SlotState)| matches!(s, SlotState::Saved(_));
    assert_eq!(listed.len(), 4);
    assert!(listed.iter().all(saved));
    assert_eq!(listed[0].0, Slot::Auto);

    storage.write("p1-save-2-header", "(versi").unwrap();
    let listed = slots::<Run>(&mut storage).list().unwrap();
    assert!(matches!(listed[2].1, SlotState::Unreadable(_)));
    assert_eq!(listed.iter().filter(|s| saved(s)).count(), 3);
}

#[test]
fn the_newest_is_the_slot_written_last() {
    let mut storage = MemoryStorage::new();
    let mut slots = slots::<Run>(&mut storage);
    assert_eq!(slots.newest(), Ok(None));
    slots.write(ONE, &run(1), header(100_000)).unwrap();
    slots.write(TWO, &run(2), header(500)).unwrap();
    assert_eq!(slots.newest(), Ok(Some(TWO)));
    slots.write(ONE, &run(3), header(100_001)).unwrap();
    assert_eq!(slots.newest(), Ok(Some(ONE)));
    slots.autosave(&run(4), header(1)).unwrap();
    assert_eq!(slots.newest(), Ok(Some(Slot::Auto)));
    slots.delete(Slot::Auto).unwrap();
    assert_eq!(slots.newest(), Ok(Some(ONE)));
    assert_eq!(state(&slots, Slot::Auto), SlotState::Empty);
    slots.write(TWO, &run(5), header(1)).unwrap();
    assert_eq!(slots.newest(), Ok(Some(TWO)));
}

#[test]
fn an_autosave_writes_no_slot_the_player_chose() {
    let mut storage = MemoryStorage::new();
    let mut slots = slots::<Run>(&mut storage);
    slots.write(ONE, &run(1), header(1)).unwrap();
    for n in 2..5 {
        slots.autosave(&run(n), header(n.into())).unwrap();
    }
    assert_eq!(gold(&slots, ONE), Some(1));
    assert_eq!(gold(&slots, Slot::Auto), Some(4));
}

#[test]
fn a_version_it_cannot_read_is_listed_and_refused_and_an_older_one_loads() {
    let mut storage = MemoryStorage::new();
    slots::<Run>(&mut storage)
        .write(ONE, &run(6), header(1))
        .unwrap();

    let next = slots::<Next>(&mut storage);
    assert!(matches!(
        next.list().unwrap()[1].1,
        SlotState::Migratable(ref h) if h.version == 2
    ));
    let moved = next.read(ONE).save.into_save();
    assert_eq!(
        moved,
        Some(Next {
            version: 3,
            gold: 6
        })
    );

    let mut next = slots::<Next>(&mut storage);
    let save = Next {
        version: 3,
        gold: 7,
    };
    next.write(ONE, &save, header(2)).unwrap();
    let mut old = slots::<Run>(&mut storage);
    assert_eq!(state(&old, ONE), SlotState::OtherVersion(3));
    let refused = SaveError::Newer { found: 3, reads: 2 };
    assert_eq!(old.read(ONE).save, Kept::OtherVersion(refused));
    assert_eq!(
        old.write(ONE, &run(1), header(1)),
        Err(KeepError::WouldOverwrite)
    );
    old.overwrite(ONE, &run(8), header(1)).unwrap();
    assert_eq!(gold(&old, ONE), Some(8));
}

#[test]
fn a_damaged_save_is_written_over_only_after_a_yes() {
    let mut storage = MemoryStorage::new();
    storage.write("p1-save-1", "(version:2,go").unwrap();
    storage.write("p1-save-auto", "(version:2,go").unwrap();
    let mut slots = slots::<Run>(&mut storage);
    assert!(matches!(slots.read(ONE).save, Kept::Damaged(_)));
    let held = Err(KeepError::WouldOverwrite);
    assert_eq!(slots.write(ONE, &run(1), header(1)), held);
    assert_eq!(slots.autosave(&run(1), header(1)), held);
    slots.overwrite(ONE, &run(1), header(1)).unwrap();
    assert_eq!(gold(&slots, ONE), Some(1));
}

/// A header damaged beside a good save: the player's slot is held, and the
/// game's own autosave goes on.
#[test]
fn a_damaged_header_holds_a_numbered_slot_and_no_autosave() {
    let mut storage = MemoryStorage::new();
    let mut all = slots::<Run>(&mut storage);
    all.write(ONE, &run(1), header(1)).unwrap();
    all.autosave(&run(1), header(1)).unwrap();
    for key in ["p1-save-1-header", "p1-save-auto-header"] {
        storage.write(key, "?").unwrap();
    }
    let mut all = slots::<Run>(&mut storage);
    assert_eq!(gold(&all, ONE), Some(1));
    assert_eq!(
        all.write(ONE, &run(2), header(1)),
        Err(KeepError::WouldOverwrite)
    );
    all.autosave(&run(3), header(1)).unwrap();
    assert!(matches!(state(&all, Slot::Auto), SlotState::Saved(_)));
}

/// The second of a slot's two writes never lands: a power cut, or a write
/// that fails.
#[test]
fn a_cut_between_the_two_writes_leaves_a_save_that_loads() {
    let storage = FaultyStorage::new();
    let mut first = storage.clone().failing_write(2);
    let mut cut = slots::<Run>(&mut first);
    let failed = cut.write(ONE, &run(1), header(1));
    assert!(matches!(failed, Err(KeepError::Storage(_))));
    assert!(matches!(state(&cut, ONE), SlotState::Unreadable(_)));
    assert_eq!(gold(&cut, ONE), Some(1));
    assert_eq!(cut.newest(), Ok(None));
    cut.write(ONE, &run(2), header(2)).unwrap();

    let mut second = storage.clone().failing_write(2);
    let mut cut = slots::<Run>(&mut second);
    cut.write(ONE, &run(3), header(3)).unwrap_err();
    let read = cut.read(ONE);
    assert_eq!(read.save, Kept::Save(run(3)));
    assert!(read.older_header);
    assert_eq!(read.header.unwrap().played_steps, 2);
}

#[test]
fn a_write_that_fails_keeps_the_old_save() {
    let storage = FaultyStorage::new();
    let mut good = storage.clone();
    slots::<Run>(&mut good)
        .write(ONE, &run(1), header(1))
        .unwrap();
    let mut down = storage.clone().failing_writes();
    let failed = slots::<Run>(&mut down).write(ONE, &run(2), header(2));
    assert!(matches!(failed, Err(KeepError::Storage(_))));
    assert_eq!(gold(&slots::<Run>(&mut good), ONE), Some(1));
}

#[test]
fn a_storage_that_cannot_be_read_is_never_written_over() {
    let storage = FaultyStorage::new();
    let mut good = storage.clone();
    slots::<Run>(&mut good)
        .write(ONE, &run(1), header(1))
        .unwrap();
    let mut blind = storage.clone().failing_reads();
    let mut blind = slots::<Run>(&mut blind);
    assert!(matches!(blind.read(ONE).save, Kept::Failed(_)));
    assert!(matches!(state(&blind, ONE), SlotState::Unreadable(_)));
    assert!(blind.write(ONE, &run(2), header(2)).is_err());
    assert!(blind.autosave(&run(2), header(2)).is_err());
    let mut lost = storage.clone().failing_lists();
    let mut lost = slots::<Run>(&mut lost);
    assert!(lost.list().is_err() && lost.newest().is_err());
    let failed = lost.write(TWO, &run(2), header(2));
    assert!(matches!(failed, Err(KeepError::Storage(_))));
    assert_eq!(gold(&slots::<Run>(&mut good), ONE), Some(1));
}

#[test]
fn a_slot_past_the_count_is_none() {
    let mut storage = MemoryStorage::new();
    let mut slots = slots::<Run>(&mut storage);
    for slot in [Slot::Numbered(0), Slot::Numbered(4)] {
        let refused = Err(KeepError::NoSlot);
        assert_eq!(slots.write(slot, &run(1), header(1)), refused);
        assert_eq!(slots.delete(slot), refused);
        assert_eq!(slots.read(slot).save, Kept::Nothing);
    }
    let mut most = SaveSlots::<Run>::new(&mut storage, ProfileId::FIRST, 200);
    assert_eq!(most.list().unwrap().len(), 100);
    most.write(Slot::Numbered(99), &run(1), header(1)).unwrap();
}

proptest! {
    /// Whatever write fails along the way, each slot holds the last save
    /// that got written, and the list says so.
    #[test]
    fn the_list_follows_the_writes(
        steps in proptest::collection::vec((0_u8..3, 0_u8..3, 0_usize..4), 1..20),
    ) {
        let storage = FaultyStorage::new();
        let mut held: [Option<u32>; 3] = [None; 3];
        for (i, (slot, op, fails)) in (0_u32..).zip(steps) {
            let at = [Slot::Auto, ONE, TWO][usize::from(slot)];
            // The write that fails, from 1; 0: none.
            let mut faulty = storage.clone();
            if fails > 0 {
                faulty = faulty.failing_write(fails);
            }
            let mut slots = slots::<Run>(&mut faulty);
            let held = &mut held[usize::from(slot)];
            match op {
                0 => {
                    let wrote = slots.write(at, &run(i), header(1));
                    if wrote.is_ok() || fails == 2 {
                        *held = Some(i);
                    }
                }
                1 => {
                    slots.delete(at).unwrap();
                    *held = None;
                }
                _ => prop_assert_eq!(gold(&slots, at), *held),
            }
            prop_assert_eq!(gold(&slots, at), *held);
            let empty = state(&slots, at) == SlotState::Empty;
            prop_assert_eq!(empty, held.is_none());
        }
    }
}

#[test]
fn a_header_older_than_the_oldest_read_is_another_version() {
    let mut storage = MemoryStorage::new();
    slots::<Run>(&mut storage)
        .write(ONE, &run(1), header(1))
        .unwrap();
    let key = format!("{}-header", ProfileId::FIRST.key("save-1"));
    let text = storage.read(&key).unwrap().unwrap();
    let old = text.replace("version:2", "version:0");
    assert_ne!(old, text);
    storage.write(&key, &old).unwrap();
    let slots = slots::<Run>(&mut storage);
    assert_eq!(state(&slots, ONE), SlotState::OtherVersion(0));
    assert!(format!("{slots:?}").starts_with("SaveSlots"));
}
