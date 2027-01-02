use alloc::collections::BTreeSet;

use proptest::prelude::*;

use super::*;
use crate::storage::{FaultyStorage, MAX_KEY_LEN, MemoryStorage};

fn numbered(n: u32) -> String {
    format!("Player {n}")
}

/// A sample game's keys from before it had profiles: its settings, keys,
/// a list of what the player has seen and two save slots.
const SETTINGS_KEY: &str = "settings";
const SEEN_KEY: &str = "tips_seen";

fn keys_from_before_profiles() -> Vec<String> {
    [SETTINGS_KEY, "keybindings", SEEN_KEY, "slot_01", "slot_30"]
        .map(str::to_owned)
        .to_vec()
}

/// [`load`] with the sample game's keys from before profiles.
fn load(storage: &mut dyn Storage, numbered: impl Fn(u32) -> String) -> (Profiles, Vec<String>) {
    super::load(storage, &keys_from_before_profiles(), numbered)
}

fn two() -> Profiles {
    let mut p = Profiles::first("Player 1");
    p.add("Mei").unwrap();
    p
}

#[test]
fn the_list_round_trips() {
    let mut p = two();
    let third = p.add("Odo").unwrap();
    p.set_current(third).unwrap();
    p.remove(ProfileId(2)).unwrap();
    let text = p.to_ron();
    // Its lines end in `\n` on every system (ticket 3575).
    assert!(text.contains('\n') && !text.contains('\r'), "{text:?}");
    assert_eq!(Profiles::from_ron(&text), Ok(p));
}

#[test]
fn a_profile_key_is_a_valid_storage_key() {
    assert_eq!(ProfileId::FIRST.key("settings"), "p1-settings");
    assert_eq!(ProfileId(8).key("slot_30"), "p8-slot_30");
    let longest = ProfileId(u32::MAX);
    for key in keys_from_before_profiles() {
        assert!(is_valid_key(&longest.key(&key)), "{key}");
        assert_eq!(ProfileId::of_key(&longest.key(&key)), Some(longest));
    }
}

#[test]
fn a_key_fits_every_profile_only_if_its_largest_key_is_valid() {
    // `p4294967295-` is 12 bytes: 52 are left of the 64.
    assert!(fits_every_profile("settings"));
    assert!(fits_every_profile(&"k".repeat(MAX_KEY_LEN - 12)));
    assert!(!fits_every_profile(&"k".repeat(MAX_KEY_LEN - 11)));
    assert!(!fits_every_profile("Upper"));
    assert!(!fits_every_profile(""));
}

#[test]
fn only_a_profile_key_names_a_profile() {
    assert_eq!(ProfileId::of_key("p12-tips_seen"), Some(ProfileId(12)));
    for key in [
        "profiles",
        "title_backdrop",
        "p-x",
        "p1-",
        "p01-x",
        "px-y",
        "settings",
    ] {
        assert_eq!(ProfileId::of_key(key), None, "{key}");
    }
}

#[test]
fn names_are_trimmed_unique_and_short() {
    let mut p = two();
    assert_eq!(p.add("  "), Err(ProfileError::NameEmpty));
    assert_eq!(p.add("mei"), Err(ProfileError::NameTaken));
    assert_eq!(p.add("Thirteen char"), Err(ProfileError::NameTooLong));
    let id = p.add(" Twelve chars ").unwrap();
    assert_eq!(p.get(id).unwrap().name, "Twelve chars");
    // Wide letters count one each.
    assert!(p.add("淑怡淑怡淑怡淑怡淑怡淑怡").is_ok());
}

#[test]
fn a_rename_keeps_its_own_name_free() {
    let mut p = two();
    p.rename(ProfileId(2), "MEI").unwrap();
    assert_eq!(p.get(ProfileId(2)).unwrap().name, "MEI");
    assert_eq!(
        p.rename(ProfileId(2), "player 1"),
        Err(ProfileError::NameTaken)
    );
    assert_eq!(
        p.rename(ProfileId(9), "Odo"),
        Err(ProfileError::NoSuchProfile(ProfileId(9)))
    );
}

#[test]
fn there_are_at_most_eight() {
    let mut p = Profiles::first("Player 1");
    for n in 2..=MAX_PROFILES {
        p.add(&numbered(u32::try_from(n).unwrap())).unwrap();
    }
    assert_eq!(p.add("One more"), Err(ProfileError::TooMany));
}

#[test]
fn the_last_one_cant_be_deleted() {
    let mut p = two();
    p.set_current(ProfileId(2)).unwrap();
    p.remove(ProfileId(2)).unwrap();
    assert_eq!(p.current(), ProfileId::FIRST);
    assert_eq!(p.remove(ProfileId::FIRST), Err(ProfileError::LastOne));
}

#[test]
fn a_deleted_profiles_number_is_never_given_again() {
    let mut p = two();
    p.remove(ProfileId(2)).unwrap();
    assert_eq!(p.add("Odo"), Ok(ProfileId(3)));
    let saved = Profiles::from_ron(&p.to_ron()).unwrap();
    let mut again = saved.clone();
    assert_eq!(again.add("Piet"), Ok(ProfileId(4)));
}

#[test]
fn a_saved_list_is_repaired_or_refused() {
    let text = "Profiles(version: 1, profiles: [(id: 3, name: \"A\")], current: 7, next_id: 2)";
    let p = Profiles::from_ron(text).unwrap();
    assert_eq!(p.current(), ProfileId(3));
    assert_eq!(p.clone().add("B"), Ok(ProfileId(4)));
    for bad in [
        "nonsense",
        "Profiles(version: 2, profiles: [(id: 1, name: \"A\")], current: 1, next_id: 2)",
        "Profiles(version: 1, profiles: [], current: 1, next_id: 2)",
    ] {
        assert!(Profiles::from_ron(bad).is_err(), "{bad}");
    }
}

#[test]
fn a_first_launch_makes_player_1_and_saves_it() {
    let mut storage = MemoryStorage::new();
    let (p, warnings) = load(&mut storage, numbered);
    assert_eq!(p, Profiles::first("Player 1"));
    assert!(warnings.is_empty(), "{warnings:?}");
    assert_eq!(storage.list().unwrap(), [PROFILES_KEY]);
    assert_eq!(load(&mut storage, numbered).0, p);
}

/// A storage from before profiles, with every key a player had.
fn old_storage() -> MemoryStorage {
    let mut storage = MemoryStorage::new();
    for key in keys_from_before_profiles() {
        storage.write(&key, &format!("old {key}")).unwrap();
    }
    storage.write("title_backdrop", "backdrop.png").unwrap();
    storage
}

#[test]
fn the_keys_from_before_profiles_move_into_player_1() {
    let mut storage = old_storage();
    let (p, warnings) = load(&mut storage, numbered);
    assert!(warnings.is_empty(), "{warnings:?}");
    assert_eq!(p.current(), ProfileId::FIRST);
    let profile = ProfileStore::new(Box::new(storage), ProfileId::FIRST);
    for key in keys_from_before_profiles() {
        assert_eq!(profile.read(&key), Ok(Some(format!("old {key}"))));
        assert_eq!(profile.computer().read(&key), Ok(None), "{key} is moved");
    }
    let computer = profile.computer();
    assert_eq!(
        computer.read("title_backdrop"),
        Ok(Some("backdrop.png".into()))
    );
}

#[test]
fn the_move_runs_once() {
    let mut storage = old_storage();
    load(&mut storage, numbered);
    // An old key turning up later is not moved over the profile's.
    storage.write(SETTINGS_KEY, "stray").unwrap();
    load(&mut storage, numbered);
    assert_eq!(storage.read(SETTINGS_KEY), Ok(Some("stray".into())));
    let first = ProfileId::FIRST.key(SETTINGS_KEY);
    assert_eq!(
        storage.read(&first),
        Ok(Some(format!("old {SETTINGS_KEY}")))
    );
}

/// `inner`, whose writes fail once `writes` have succeeded, and whose
/// deletes fail.
fn stopping(inner: MemoryStorage, writes: usize) -> FaultyStorage {
    FaultyStorage::over(inner)
        .with_write_budget(writes)
        .failing_deletes()
        .with_error("stopped")
}

#[test]
fn a_move_stopped_part_way_loses_nothing_and_is_tried_again() {
    let old = keys_from_before_profiles();
    for writes in 0..=old.len() {
        let mut storage = stopping(old_storage(), writes);
        let (_, warnings) = load(&mut storage, numbered);
        assert!(!warnings.is_empty(), "stopped after {writes} writes");
        // The next launch, with nothing failing.
        let mut storage = storage.memory();
        let (_, warnings) = load(&mut storage, numbered);
        assert!(warnings.is_empty(), "{warnings:?}");
        for key in &old {
            let moved = storage.read(&ProfileId::FIRST.key(key));
            assert_eq!(
                moved,
                Ok(Some(format!("old {key}"))),
                "{key} after {writes}"
            );
            assert_eq!(storage.read(key), Ok(None));
        }
    }
}

#[test]
fn a_profile_written_to_before_the_move_finished_keeps_its_own() {
    let mut storage = old_storage();
    // A launch whose move stopped part-way, then saved the settings.
    let first = ProfileId::FIRST.key(SETTINGS_KEY);
    storage.write(&first, "changed since").unwrap();
    load(&mut storage, numbered);
    assert_eq!(storage.read(&first), Ok(Some("changed since".into())));
    assert_eq!(storage.read(SETTINGS_KEY), Ok(None));
}

#[test]
fn an_unreadable_list_is_made_again_from_the_profiles_keys() {
    let mut storage = MemoryStorage::new();
    storage.write(PROFILES_KEY, "nonsense").unwrap();
    storage.write(&ProfileId(2).key("slot_01"), "save").unwrap();
    storage.write(&ProfileId(5).key("settings"), "s").unwrap();
    let (p, warnings) = load(&mut storage, numbered);
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    let names: Vec<&str> = p.all().iter().map(|p| p.name.as_str()).collect();
    assert_eq!(names, ["Player 2", "Player 5"]);
    assert_eq!(p.current(), ProfileId(2));
    assert_eq!(p.clone().add("New"), Ok(ProfileId(6)));
    assert_eq!(load(&mut storage, numbered), (p, Vec::new()));
}

#[test]
fn an_unreadable_list_with_no_profile_keys_moves_the_old_ones() {
    let mut storage = old_storage();
    storage.write(PROFILES_KEY, "nonsense").unwrap();
    let (p, _) = load(&mut storage, numbered);
    assert_eq!(p, Profiles::first("Player 1"));
    let first = ProfileId::FIRST.key(SEEN_KEY);
    assert_eq!(storage.read(&first), Ok(Some(format!("old {SEEN_KEY}"))));
}

#[test]
fn deleting_a_profiles_keys_spares_the_others() {
    let mut storage = MemoryStorage::new();
    for id in [ProfileId(1), ProfileId(2), ProfileId(12)] {
        storage.write(&id.key("settings"), "s").unwrap();
        storage.write(&id.key("slot_01"), "save").unwrap();
    }
    storage.write(PROFILES_KEY, "list").unwrap();
    delete_keys(&mut storage, ProfileId(1)).unwrap();
    let mut left = storage.list().unwrap();
    left.sort();
    assert_eq!(
        left,
        [
            "p12-settings",
            "p12-slot_01",
            "p2-settings",
            "p2-slot_01",
            "profiles"
        ]
    );
}

#[test]
fn deleting_keys_tries_them_all_and_says_it_failed() {
    let mut inner = MemoryStorage::new();
    inner.write("p1-a", "1").unwrap();
    let mut storage = stopping(inner, 0);
    assert!(delete_keys(&mut storage, ProfileId::FIRST).is_err());
}

#[test]
fn a_profile_store_reads_and_lists_only_its_profiles_keys() {
    let mut computer = MemoryStorage::new();
    computer.write("p1-settings", "one").unwrap();
    computer.write("p10-settings", "ten").unwrap();
    computer.write("title_backdrop", "b").unwrap();
    let mut store = ProfileStore::new(Box::new(computer), ProfileId::FIRST);
    assert_eq!(store.read("settings"), Ok(Some("one".into())));
    assert_eq!(store.list(), Ok(vec!["settings".to_owned()]));
    assert_eq!(store.read("title_backdrop"), Ok(None));
    store.set_profile(ProfileId(10));
    assert_eq!(store.profile(), ProfileId(10));
    assert_eq!(store.read("settings"), Ok(Some("ten".into())));
    store.write("slot_01", "save").unwrap();
    store.delete("settings").unwrap();
    let mut keys = store.into_computer().list().unwrap();
    keys.sort();
    assert_eq!(keys, ["p1-settings", "p10-slot_01", "title_backdrop"]);
}

/// The copy before a value is the profile's own, under its prefix.
#[test]
fn a_profile_store_gives_and_puts_back_its_profiles_copy() {
    let mut computer = MemoryStorage::new();
    for text in ["(first)", "(second)"] {
        computer.write("save", text).unwrap();
        computer.write("p2-save", &format!("(p2 {text})")).unwrap();
    }
    let mut store = ProfileStore::new(Box::new(computer), ProfileId(2));
    let copy = Ok(Some("(p2 (first))".to_owned()));
    assert_eq!(store.read_previous("save"), copy);
    store.restore_previous("save").unwrap();
    assert_eq!(store.read("save"), copy);
    assert_eq!(
        store.computer().read("save"),
        Ok(Some("(second)".to_owned()))
    );
    assert!(store.read_previous("BAD").is_err());
    assert!(store.restore_previous("BAD").is_err());
}

#[test]
fn a_profile_store_refuses_a_key_too_long_with_its_prefix() {
    let mut store = ProfileStore::new(Box::new(MemoryStorage::new()), ProfileId::FIRST);
    let longest = "x".repeat(MAX_KEY_LEN);
    assert!(matches!(store.write(&longest, "v"), Err(StorageError::InvalidKey(k)) if k == longest));
    assert!(matches!(
        store.read("p1-UPPER"),
        Err(StorageError::InvalidKey(_))
    ));
    assert!(store.delete("a/b").is_err());
    assert!(store.write(&"x".repeat(MAX_KEY_LEN - 3), "v").is_ok());
}

#[test]
fn profile_errors_say_what_happened() {
    assert_eq!(
        ProfileError::NameTooLong.to_string(),
        "the name is over 12 characters"
    );
    assert_eq!(
        ProfileError::TooMany.to_string(),
        "there are 8 profiles already"
    );
    assert_eq!(
        ProfileError::NoSuchProfile(ProfileId(3)).to_string(),
        "no profile 3"
    );
    let storage = ProfileError::Storage(StorageError::Backend("full".into()));
    assert_eq!(storage.to_string(), "profiles: storage error: full");
    for e in [
        ProfileError::NameEmpty,
        ProfileError::NameTaken,
        ProfileError::LastOne,
    ] {
        let found = e.to_string();
        assert!(!found.is_empty(), "{found:?}");
    }
}

proptest! {
    #[test]
    fn every_profile_key_is_valid_and_names_its_profile(
        id in 1u32..,
        key in "[a-z0-9_-]{1,52}",
    ) {
        let full = ProfileId(id).key(&key);
        prop_assert!(is_valid_key(&full));
        prop_assert_eq!(ProfileId::of_key(&full), Some(ProfileId(id)));
    }
}

#[test]
fn another_profiles_keys_are_read_and_written_without_the_one_in_use_seeing_them() {
    let mut computer = MemoryStorage::new();
    for (key, value) in [
        ("p1-settings", "one"),
        ("p2-settings", "two"),
        ("p2-slot_01", "save"),
        ("p2-_bundle-journal", "the bundle's own"),
        ("p20-slot_01", "not 2's"),
        ("profiles", "the list"),
    ] {
        computer.write(key, value).unwrap_or_else(|e| panic!("{e}"));
    }
    let two = ProfileId(2);
    let mut keys = ProfileStore::of(&mut computer, two);
    assert_eq!(keys.profile(), two);
    assert_eq!(keys.read("settings"), Ok(Some("two".to_owned())));
    let entries = keys.entries(|_| true).unwrap_or_else(|e| panic!("{e}"));
    let held: Vec<&str> = entries.keys().map(String::as_str).collect();
    assert_eq!(held, ["settings", "slot_01"]);
    let kept = keys
        .entries(|k| k == "slot_01")
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(kept.len(), 1);
    assert!(keys.write("new", "n").is_ok() && keys.delete("slot_01").is_ok());
    assert!(matches!(
        keys.read("Bad Key"),
        Err(StorageError::InvalidKey(_))
    ));
    assert_eq!(computer.read("p2-new"), Ok(Some("n".to_owned())));
    assert_eq!(computer.read("p2-slot_01"), Ok(None));
    // The same entries through the storage of the profile in use.
    let store = ProfileStore::new(Box::new(computer), two);
    let entries = store.entries(|_| true).unwrap_or_else(|e| panic!("{e}"));
    let held: Vec<&str> = entries.keys().map(String::as_str).collect();
    assert_eq!(held, ["new", "settings"]);
}

#[test]
fn another_profiles_keys_keep_the_storages_promises() {
    let mut computer = MemoryStorage::new();
    crate::storage::conformance_suite(&mut ProfileStore::of(&mut computer, ProfileId(3)));
}

#[test]
fn another_profiles_previous_save_is_read_and_no_other_ones() {
    let mut computer = MemoryStorage::new();
    for (key, value) in [
        ("p2-slot", "two before"),
        ("p2-slot", "two now"),
        ("p3-slot", "three before"),
        ("p3-slot", "three now"),
    ] {
        computer.write(key, value).unwrap_or_else(|e| panic!("{e}"));
    }
    let keys = ProfileStore::of(&mut computer, ProfileId(2));
    assert_eq!(
        keys.read_previous("slot"),
        Ok(Some("two before".to_owned()))
    );
    assert_eq!(keys.read_previous("other"), Ok(None));
}

#[test]
fn another_profiles_previous_save_is_restored_under_its_own_key() {
    let mut computer = MemoryStorage::new();
    for (key, value) in [
        ("p2-slot", "two before"),
        ("p2-slot", "two now"),
        ("p3-slot", "three before"),
        ("p3-slot", "three now"),
    ] {
        computer.write(key, value).unwrap_or_else(|e| panic!("{e}"));
    }
    let mut keys = ProfileStore::of(&mut computer, ProfileId(2));
    assert_eq!(keys.restore_previous("slot"), Ok(()));
    assert_eq!(keys.read("slot"), Ok(Some("two before".to_owned())));
    assert_eq!(computer.read("p3-slot"), Ok(Some("three now".to_owned())));
}

/// A saved list of `ids`, each called `name <its place>`.
fn saved(ids: &[u32], current: u32, next_id: u32) -> String {
    let profile = |(n, id): (usize, &u32)| Profile {
        id: ProfileId(*id),
        name: format!("name {n}"),
    };
    let file = ProfilesFile {
        version: PROFILES_VERSION,
        profiles: ids.iter().enumerate().map(profile).collect(),
        current: ProfileId(current),
        next_id,
    };
    ron::to_string(&file).unwrap()
}

#[test]
fn a_repeated_profile_is_dropped_with_a_warning_and_the_first_can_go() {
    let mut storage = MemoryStorage::new();
    storage
        .write(PROFILES_KEY, &saved(&[2, 2, 0], 2, 3))
        .unwrap();
    let (mut p, warnings) = load(&mut storage, numbered);
    assert_eq!(
        warnings,
        ["profiles: a second profile 2, \"name 1\", is dropped"]
    );
    let names: Vec<&str> = p.all().iter().map(|p| p.name.as_str()).collect();
    assert_eq!(names, ["name 0", "name 2"]);
    p.remove(ProfileId(2)).unwrap();
    assert_eq!(p.current(), ProfileId(0));
    // Alone, its double doesn't count as another.
    let mut p = Profiles::from_ron(&saved(&[2, 2], 2, 3)).unwrap();
    assert_eq!(p.remove(ProfileId(2)), Err(ProfileError::LastOne));
}

#[test]
fn a_list_out_of_numbers_takes_no_new_profile() {
    for text in [saved(&[1], 1, u32::MAX), saved(&[1, u32::MAX], 1, 2)] {
        let mut p = Profiles::from_ron(&text).unwrap();
        let before = p.clone();
        assert_eq!(p.add("New"), Err(ProfileError::TooMany));
        assert_eq!(p, before);
    }
    // One before the last is given, and is the last given.
    let mut p = Profiles::from_ron(&saved(&[1], 1, u32::MAX - 1)).unwrap();
    assert_eq!(p.add("New"), Ok(ProfileId(u32::MAX - 1)));
    assert_eq!(p.add("Newer"), Err(ProfileError::TooMany));
    // A list made from the keys of the largest.
    let mut storage = MemoryStorage::new();
    let largest = ProfileId(u32::MAX);
    storage.write(&largest.key("slot_01"), "save").unwrap();
    let (mut p, _) = load(&mut storage, numbered);
    assert_eq!(p.current(), largest);
    assert_eq!(p.add("New"), Err(ProfileError::TooMany));
}

/// The list is lost beside other profiles' keys, and an old key is left.
#[test]
fn a_missing_list_is_made_from_the_keys_after_the_old_ones_move() {
    let others = || {
        let mut storage = old_storage();
        storage.write(&ProfileId(3).key("slot_01"), "save").unwrap();
        storage
    };
    let check = |mut storage: MemoryStorage| {
        let (p, _) = load(&mut storage, numbered);
        let ids: Vec<u32> = p.all().iter().map(|p| p.id.get()).collect();
        assert_eq!(ids, [1, 3]);
        assert_eq!(p.clone().add("New"), Ok(ProfileId(4)));
        for key in keys_from_before_profiles() {
            let moved = storage.read(&ProfileId::FIRST.key(&key));
            assert_eq!(moved, Ok(Some(format!("old {key}"))));
            assert_eq!(storage.read(&key), Ok(None));
        }
        assert_eq!(load(&mut storage, numbered), (p, Vec::new()));
    };
    check(others());
    // Stopped at any write, the next launch does the same.
    for writes in 0..=keys_from_before_profiles().len() {
        let mut storage = stopping(others(), writes);
        let (p, warnings) = load(&mut storage, numbered);
        assert!(!warnings.is_empty(), "stopped after {writes} writes");
        assert_eq!(p.all().len(), 2);
        assert_eq!(storage.memory().read(PROFILES_KEY), Ok(None));
        check(storage.memory());
    }
}

#[test]
fn an_old_key_that_looks_like_a_profiles_makes_no_profile() {
    let old = ["p7-slot".to_owned()];
    let mut storage = MemoryStorage::new();
    storage.write(&old[0], "save").unwrap();
    let (p, warnings) = super::load(&mut storage, &old, numbered);
    assert_eq!((p, warnings), (Profiles::first("Player 1"), Vec::new()));
    assert_eq!(storage.read("p1-p7-slot"), Ok(Some("save".to_owned())));
}

#[test]
fn a_list_that_stands_in_for_one_not_read_is_never_saved() {
    let down = StorageError::Backend("down".to_owned());
    let mut inner = MemoryStorage::new();
    inner.write(PROFILES_KEY, &two().to_ron()).unwrap();
    let mut storage = FaultyStorage::over(inner).failing_reads_of(PROFILES_KEY);
    let (mut p, warnings) = load(&mut storage, numbered);
    assert_eq!(warnings, ["profiles: can't be read: storage error: down"]);
    p.add("New").unwrap();
    assert_eq!(p.save(&mut storage), Err(down.clone()));
    let text = storage.memory().read(PROFILES_KEY).unwrap();
    assert_eq!(text, Some(two().to_ron()));
    // Nor is one that was to be made from keys nobody can list.
    let mut storage = FaultyStorage::new().failing_lists();
    let (p, warnings) = load(&mut storage, numbered);
    assert_eq!(
        warnings,
        ["profiles: the saves can't be listed: storage error: down"]
    );
    assert_eq!(p.save(&mut storage), Err(down));
    assert_eq!(storage.memory().list(), Ok(Vec::new()));
}

fn an_id() -> impl Strategy<Value = u32> {
    prop_oneof![0..4_u32, u32::MAX - 2..=u32::MAX, any::<u32>()]
}

/// A change to a list: what is done, to which profile, under which name.
fn a_change() -> impl Strategy<Value = (u8, prop::sample::Index, String)> {
    let name = prop_oneof![" ?[a-c]{0,2}", ".{0,14}"];
    (0..4_u8, any::<prop::sample::Index>(), name)
}

proptest! {
    /// Any saved list loads or is refused, and no change of it panics,
    /// repeats an id or leaves the one in use off the list.
    #[test]
    fn a_list_of_any_ids_is_safe_to_use(
        ids in proptest::collection::vec(an_id(), 0..6),
        current in an_id(),
        next_id in an_id(),
        changes in proptest::collection::vec(a_change(), 0..20),
    ) {
        let Ok(mut p) = Profiles::from_ron(&saved(&ids, current, next_id)) else {
            prop_assert!(ids.is_empty());
            return Ok(());
        };
        let mut given: BTreeSet<ProfileId> = ids.iter().copied().map(ProfileId).collect();
        prop_assert_eq!(p.all().len(), given.len());
        for (change, at, name) in changes {
            let id = at.get(p.all()).id;
            match change {
                0 => {
                    if let Ok(new) = p.add(&name) {
                        prop_assert!(given.insert(new), "{new:?} is given twice");
                    }
                }
                1 => drop(p.rename(id, &name)),
                2 => prop_assert_eq!(p.remove(id).is_ok(), p.get(id).is_none()),
                _ => prop_assert_eq!(p.set_current(id), Ok(())),
            }
            let held: BTreeSet<ProfileId> = p.all().iter().map(|p| p.id).collect();
            prop_assert_eq!(held.len(), p.all().len());
            prop_assert!(held.contains(&p.current()));
            prop_assert_eq!(Profiles::from_ron(&p.to_ron()), Ok(p.clone()));
        }
    }
}
