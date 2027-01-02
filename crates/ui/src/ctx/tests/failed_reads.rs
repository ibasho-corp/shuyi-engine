//! A storage read that fails never lets the next write shrink what is
//! saved (ticket 4107): a model of the context's stores, the tips and a
//! game's [`KeptSave`] over a storage where one read fails, and each loss
//! it found as a case of its own. `storage_reads.rs` holds every read of a
//! storage to this model or a reason.

use alloc::collections::BTreeMap;

use proptest::prelude::*;
use proptest::sample::subsequence;
use serde::{Deserialize, Serialize};
use shuyi_core::save::SaveFormat;

use super::*;
use crate::frame_cap::FrameCap;
use crate::profiles::PROFILES_KEY;
use crate::storage::{KeepError, KeptSave};
use crate::tips::{TIPS_SEEN_KEY, TipsSeen};

/// The key of the game's own save.
const SAVE_KEY: &str = "run";

/// The stores a profile holds.
const OF_A_PROFILE: [&str; 4] = [SETTINGS_KEY, KEYBINDINGS_KEY, TIPS_SEEN_KEY, SAVE_KEY];

/// The game's own save.
#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Run {
    version: u32,
    gold: u8,
}

impl SaveFormat for Run {
    const NAME: &'static str = "Run";
    const VERSION: u32 = 1;
}

fn run(gold: u8) -> Run {
    Run { version: 1, gold }
}

fn down() -> StorageError {
    StorageError::Backend("down".to_owned())
}

/// What a profile's store `key` holds at the start, told from another's by
/// `n`: written from its real type.
fn text_of(key: &str, n: u8) -> String {
    match key {
        SETTINGS_KEY => {
            let mut s = Settings::default();
            s.game.speed = n + 1;
            s.to_ron()
        }
        KEYBINDINGS_KEY => pad(&PlayerKeys::default(), n == 1).to_ron(),
        TIPS_SEEN_KEY => format!("kept {n}\nold"),
        _ => shuyi_assets::ron::write_save(&run(n + 1)).unwrap(),
    }
}

/// `keys` with Info on one of two more buttons.
fn pad(keys: &PlayerKeys<Action>, left: bool) -> PlayerKeys<Action> {
    let toy = Toy::new();
    let (mut keys, mut b) = (keys.clone(), keys.pad_bindings(toy.keymap_def()));
    b.bind(Action::Info, 1, button(left)).unwrap();
    keys.set_pad(toy.keymap_def(), b);
    keys
}

fn button(left: bool) -> Button {
    if left {
        Button::LeftStickPress
    } else {
        Button::RightStickPress
    }
}

/// A list of the profiles `ids`, called `P1`, `P2`…, the last in use.
fn list_of(ids: &[u32]) -> String {
    let each: Vec<String> = ids
        .iter()
        .map(|id| format!("(id:{id},name:\"P{id}\")"))
        .collect();
    let last = ids.last().unwrap();
    let text = format!(
        "(version:1,profiles:[{}],current:{last},next_id:{})",
        each.join(","),
        last + 1
    );
    Profiles::from_ron(&text).unwrap().to_ron()
}

/// How the list of profiles starts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum List {
    Saved,
    Broken,
    Missing,
}

/// A launch: the profiles with saves, the list, and what fails.
#[derive(Debug, Clone)]
struct Start {
    ids: Vec<u32>,
    list: List,
    /// The key whose reads fail.
    fails: Option<String>,
    lists_fail: bool,
}

impl Start {
    fn new(ids: &[u32], list: List) -> Self {
        Self {
            ids: ids.to_vec(),
            list,
            fails: None,
            lists_fail: false,
        }
    }

    fn failing(mut self, key: &str) -> Self {
        self.fails = Some(key.to_owned());
        self
    }

    fn failing_lists(mut self) -> Self {
        self.lists_fail = true;
        self
    }

    fn storage(&self) -> FaultyStorage {
        let mut memory = MemoryStorage::new();
        for (n, id) in (0..).zip(&self.ids) {
            for key in OF_A_PROFILE {
                memory
                    .write(&format!("p{id}-{key}"), &text_of(key, n))
                    .unwrap();
            }
        }
        let list = match self.list {
            List::Saved => Some(list_of(&self.ids)),
            List::Broken => Some("Profiles(version: 1, pro".to_owned()),
            List::Missing => None,
        };
        if let Some(list) = list {
            memory.write(PROFILES_KEY, &list).unwrap();
        }
        let mut view = DebugView::default();
        view.set("old", true);
        memory.write(DEBUG_VIEW_KEY, &view.to_ron()).unwrap();
        let mut storage = FaultyStorage::over(memory);
        if let Some(key) = &self.fails {
            storage = storage.failing_reads_of(key);
        }
        if self.lists_fail {
            storage = storage.failing_lists();
        }
        storage
    }

    /// Whether nobody can say which profiles there are.
    fn hides_the_list(&self) -> bool {
        self.fails.as_deref() == Some(PROFILES_KEY) || (self.lists_fail && self.list != List::Saved)
    }
}

/// What a player does. A profile is named by its place on the list, round
/// from its end.
#[derive(Debug, Clone)]
enum Op {
    Speed(u8),
    Cap(u16),
    Layout(bool),
    Pad(bool),
    Tip(u8),
    Save(u8),
    Channel(u8, bool),
    Switch(usize),
    Add(u8),
    Rename(usize, u8),
    Delete(usize),
}

/// The text of every key but the list of profiles.
fn texts(storage: &FaultyStorage) -> BTreeMap<String, String> {
    let memory = storage.memory();
    let keys = memory.list().unwrap().into_iter();
    keys.filter(|k| k != PROFILES_KEY)
        .map(|k| (k.clone(), memory.read(&k).unwrap().unwrap()))
        .collect()
}

/// A launched game beside what its storage should hold.
struct Played {
    c: ToyCtx,
    tips: TipsSeen,
    save: KeptSave<Run>,
    start: Start,
    /// The same entries as the context's storage.
    storage: FaultyStorage,
    /// What every key but the list should hold: what it did, and the
    /// player's own edits since.
    expected: BTreeMap<String, String>,
    /// The profiles there should be.
    profiles: Vec<(ProfileId, String)>,
}

impl Played {
    fn launch(start: &Start) -> Self {
        let storage = start.storage();
        let mut first = first_launch();
        first.debug_tools = true;
        let c = first.with_storage(Box::new(storage.clone()));
        let named = |p: &profiles::Profile| (p.id, p.name.clone());
        let mut played = Self {
            tips: TipsSeen::default(),
            save: KeptSave::new(SAVE_KEY),
            start: start.clone(),
            expected: texts(&start.storage()),
            profiles: c.profiles().all().iter().map(named).collect(),
            storage,
            c,
        };
        played.load();
        if !start.hides_the_list() {
            let ids: Vec<u32> = played.profiles.iter().map(|(id, _)| id.get()).collect();
            assert_eq!(ids, start.ids, "every player is on the list");
        }
        played
    }

    /// Reads the game's own stores, as a game does for a profile.
    fn load(&mut self) {
        self.tips = TipsSeen::load(&self.c.storage);
        self.save = KeptSave::new(SAVE_KEY);
        self.save.read(&self.c.storage);
    }

    /// Notes the edit that makes the saved text `old` of `key` `new(old)`,
    /// and gives what saving it should answer.
    fn edit(
        &mut self,
        key: &str,
        new: impl FnOnce(Option<&str>) -> Option<String>,
    ) -> Result<(), StorageError> {
        if self.start.fails.as_deref() == Some(key) {
            return Err(down());
        }
        if let Some(text) = new(self.expected.get(key).map(String::as_str)) {
            self.expected.insert(key.to_owned(), text);
        }
        Ok(())
    }

    /// [`edit`](Self::edit) of the settings in use: saved when they change,
    /// or `always`.
    fn edit_settings(
        &mut self,
        always: bool,
        change: impl Fn(&mut Settings),
    ) -> Result<(), StorageError> {
        let key = self.key(SETTINGS_KEY);
        self.edit(&key, |old| {
            let old = old.map_or_else(Settings::default, |t| Settings::read(t).0);
            let mut new = old.clone();
            change(&mut new);
            (always || new != old).then(|| new.to_ron())
        })
    }

    /// The key of the profile in use for `key`.
    fn key(&self, key: &str) -> String {
        self.c.profiles().current().key(key)
    }

    fn pick(&self, at: usize) -> ProfileId {
        let all = self.c.profiles().all();
        all[at % all.len()].id
    }

    fn play(&mut self, op: &Op) {
        match *op {
            Op::Speed(n) => {
                let saved = self.edit_settings(false, |s| s.game.speed = n);
                // No change saves nothing, so nothing fails.
                let same = self.c.settings().game.speed == n;
                let told = self.c.change_settings(|s| s.game.speed = n);
                assert_eq!(told, if same { Ok(()) } else { saved });
                assert_eq!(self.c.settings().game.speed, n);
            }
            Op::Cap(fps) => {
                let cap = FrameCap::Fps(fps);
                let _ = self.edit_settings(false, |s| s.frame_cap = cap);
                self.c.request_frame_cap(cap);
                assert_eq!(self.c.settings().frame_cap, cap);
            }
            Op::Layout(left) => {
                let layout = if left { LEFT_HANDED } else { RIGHT_HANDED };
                let saved = self.edit_settings(true, |s| s.layout = Some(layout));
                assert_eq!(self.c.choose_layout(layout), saved);
                assert_eq!(self.c.layout(), Some(layout));
            }
            Op::Pad(left) => {
                let key = self.key(KEYBINDINGS_KEY);
                let saved = self.edit(&key, |old| {
                    let keys = old.map_or_else(PlayerKeys::default, |t| {
                        PlayerKeys::from_ron(t, Toy::new().keymap_def()).0
                    });
                    Some(pad(&keys, left).to_ron())
                });
                let mut b = self.c.pad_bindings();
                b.bind(Action::Info, 1, button(left)).unwrap();
                assert_eq!(self.c.set_pad_bindings(b.clone()), saved);
                assert_eq!(self.c.pad_bindings(), b);
            }
            Op::Tip(n) => {
                let (key, id) = (self.key(TIPS_SEEN_KEY), format!("new {n}"));
                let _ = self.edit(&key, |old| {
                    let mut ids: BTreeSet<&str> = old.unwrap_or_default().lines().collect();
                    ids.insert(&id);
                    Some(ids.into_iter().collect::<Vec<_>>().join("\n"))
                });
                self.tips.mark(&id, &mut self.c.storage);
                assert!(self.tips.contains(&id));
            }
            Op::Save(gold) => {
                let key = self.key(SAVE_KEY);
                let text = shuyi_assets::ron::write_save(&run(gold)).unwrap();
                let saved = self.edit(&key, |_| Some(text));
                let told = self.save.write(&mut self.c.storage, &run(gold));
                assert_eq!(told, saved.map_err(|_| KeepError::WouldOverwrite));
            }
            Op::Channel(n, on) => {
                let id = format!("channel {n}");
                let saved = self.edit(DEBUG_VIEW_KEY, |old| {
                    let mut view = DebugView::default();
                    view.read_ron(old.unwrap()).unwrap();
                    view.set(&id, on);
                    Some(view.to_ron())
                });
                assert_eq!(self.c.set_debug_channel(&id, on), saved);
                let found = self.c.debug_view.on().any(|c| c == id);
                assert_eq!(found, on);
            }
            Op::Switch(at) => self.switch(at),
            Op::Add(n) => self.add(&format!("N{n}")),
            Op::Rename(at, n) => self.rename(at, format!("N{n}")),
            Op::Delete(at) => self.delete(at),
        }
    }

    /// What a change of the list answers when it can't be read.
    fn refused() -> Result<(), ProfileError> {
        Err(ProfileError::Storage(down()))
    }

    fn switch(&mut self, at: usize) {
        let id = self.pick(at);
        let told = self.c.switch_profile(id);
        let hidden = self.start.hides_the_list();
        assert_eq!(told, if hidden { Self::refused() } else { Ok(()) });
        assert_eq!(self.c.profiles().current(), id);
        self.load();
    }

    fn add(&mut self, name: &str) {
        let added = self.c.add_profile(name);
        if self.start.hides_the_list() {
            assert_eq!(added.map(|_| ()), Self::refused());
        } else if let Ok(id) = added {
            let theirs = id.prefix();
            let held = self.expected.keys().find(|k| k.starts_with(&theirs));
            assert_eq!(held, None, "a new player has an old one's saves");
            self.profiles.push((id, name.to_owned()));
        } else {
            let refused = matches!(added, Err(ProfileError::NameTaken | ProfileError::TooMany));
            assert!(refused, "{added:?}");
        }
    }

    fn rename(&mut self, at: usize, name: String) {
        let id = self.pick(at);
        let told = self.c.rename_profile(id, &name);
        if self.start.hides_the_list() {
            assert_eq!(told, Self::refused());
        } else if told.is_ok() {
            let named = self.profiles.iter_mut().find(|(p, _)| *p == id);
            named.unwrap().1 = name;
        } else {
            assert_eq!(told, Err(ProfileError::NameTaken));
        }
    }

    fn delete(&mut self, at: usize) {
        let id = self.pick(at);
        let was_current = self.c.profiles().current() == id;
        let told = self.c.delete_profile(id);
        if self.profiles.len() == 1 {
            assert_eq!(told, Err(ProfileError::LastOne));
            return;
        }
        self.profiles.retain(|(p, _)| *p != id);
        // Keys that can't be listed stay, and no one reads them.
        assert_eq!(told.is_err(), self.start.lists_fail);
        if told.is_ok() {
            self.expected.retain(|k, _| !k.starts_with(&id.prefix()));
        }
        if was_current {
            self.load();
        }
    }

    /// The property: each store is as it was with the player's own edits,
    /// and the next launch, where nothing fails, finds every player.
    fn check(&self) {
        assert_eq!(texts(&self.storage), self.expected);
        let list = |s: &FaultyStorage| s.memory().read(PROFILES_KEY).unwrap();
        let saved = list(&self.storage);
        if self.start.hides_the_list() {
            assert_eq!(saved, list(&self.start.storage()));
        } else {
            let saved = Profiles::from_ron(&saved.unwrap()).unwrap();
            let held = saved.all().iter().map(|p| (p.id, p.name.clone()));
            assert_eq!(held.collect::<Vec<_>>(), self.profiles);
            return;
        }
        let again = first_launch().with_storage(Box::new(self.storage.memory()));
        let found: Vec<u32> = again.profiles().all().iter().map(|p| p.id.get()).collect();
        for id in &self.start.ids {
            assert!(found.contains(id), "player {id} is off the list");
        }
    }
}

fn starts() -> impl Strategy<Value = Start> {
    let list = prop_oneof![Just(List::Saved), Just(List::Broken), Just(List::Missing)];
    let ids = subsequence(vec![1, 2, 3, 5], 1..=3);
    (ids, list, 0..8_usize, 0..3_usize, any::<bool>()).prop_map(
        |(ids, list, store, of, lists_fail)| Start {
            fails: match store {
                0 => None,
                1 | 2 => Some(PROFILES_KEY.to_owned()),
                3 => Some(DEBUG_VIEW_KEY.to_owned()),
                n => Some(format!("p{}-{}", ids[of % ids.len()], OF_A_PROFILE[n - 4])),
            },
            ids,
            list,
            lists_fail,
        },
    )
}

fn an_op() -> impl Strategy<Value = Op> {
    prop_oneof![
        (0..4_u8).prop_map(Op::Speed),
        (30..33_u16).prop_map(Op::Cap),
        any::<bool>().prop_map(Op::Layout),
        any::<bool>().prop_map(Op::Pad),
        (0..3_u8).prop_map(Op::Tip),
        any::<u8>().prop_map(Op::Save),
        (0..3_u8, any::<bool>()).prop_map(|(n, on)| Op::Channel(n, on)),
        (0..8_usize).prop_map(Op::Switch),
        (0..9_u8).prop_map(Op::Add),
        (0..8_usize, 0..9_u8).prop_map(|(at, n)| Op::Rename(at, n)),
        (0..8_usize).prop_map(Op::Delete),
    ]
}

/// Launches `start`, plays `ops` and checks what is left.
fn played(start: &Start, ops: &[Op]) -> Played {
    let mut played = Played::launch(start);
    for op in ops {
        played.play(op);
    }
    played.check();
    played
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    #[test]
    fn a_failed_read_never_lets_a_write_shrink_a_save(
        start in starts(),
        ops in proptest::collection::vec(an_op(), 1..20),
    ) {
        played(&start, &ops);
    }
}

/// One player whose reads of `key` fail.
fn one(key: &str) -> Start {
    Start::new(&[1], List::Saved).failing(key)
}

#[test]
fn settings_that_couldnt_be_read_arent_written_by_a_change() {
    let start = one("p1-settings");
    let mut c = played(&start, &[Op::Speed(9), Op::Cap(31), Op::Layout(true)]).c;
    // A volume too, as the options screen changes it: heard, not saved,
    // and the log has said why, once.
    c.preview_volume(SFX, 1);
    assert_eq!(c.keep_settings(), Err(down()));
    assert_eq!(c.volume(SFX), 1);
    assert_eq!(
        c.take_warnings(),
        ["settings: can't be read: storage error: down, using the defaults"]
    );
}

#[test]
fn keys_that_couldnt_be_read_arent_written_by_a_rebind() {
    let mut p = played(&one("p1-keybindings"), &[Op::Pad(false)]);
    let b = info_on_g(&p.c, LEFT_HANDED);
    assert_eq!(p.c.set_layout_bindings(LEFT_HANDED, b.clone()), Err(down()));
    assert_eq!(p.c.layout_bindings(LEFT_HANDED), b);
    p.check();
}

#[test]
fn tips_that_couldnt_be_read_arent_written_by_a_new_one() {
    played(&one("p1-tips_seen"), &[Op::Tip(1), Op::Tip(1), Op::Tip(2)]);
}

#[test]
fn a_kept_save_that_couldnt_be_read_isnt_written() {
    played(&one("p1-run"), &[Op::Save(9)]);
}

#[test]
fn a_debug_view_that_couldnt_be_read_isnt_written_by_a_channel() {
    played(&one(DEBUG_VIEW_KEY), &[Op::Channel(1, true)]);
}

#[test]
fn a_list_that_couldnt_be_read_takes_no_new_player() {
    let start = Start::new(&[1, 2, 3], List::Saved).failing(PROFILES_KEY);
    for op in [Op::Add(1), Op::Rename(0, 2), Op::Switch(0), Op::Delete(0)] {
        played(&start, &[op]);
    }
}

#[test]
fn a_missing_list_is_made_from_the_players_saves() {
    let start = Start::new(&[1, 2, 3], List::Missing);
    let p = played(&start, &[Op::Add(1), Op::Speed(3)]);
    assert_eq!(p.c.profiles().all()[3].id.get(), 4);
    // The new one is deleted with its own keys alone.
    played(&start, &[Op::Add(1), Op::Delete(3)]);
}

#[test]
fn a_list_to_make_from_keys_nobody_can_list_stays_as_it_is() {
    for list in [List::Broken, List::Missing] {
        let start = Start::new(&[1, 2], list).failing_lists();
        played(&start, &[Op::Add(1), Op::Speed(3)]);
    }
}

/// The mark is the loaded profile's: another's settings are saved.
#[test]
fn a_switch_to_a_profile_that_reads_saves_its_changes() {
    let start = Start::new(&[1, 2], List::Saved).failing("p2-settings");
    let p = played(&start, &[Op::Speed(7), Op::Switch(0), Op::Speed(8)]);
    let saved = &p.expected["p1-settings"];
    assert_eq!(Settings::read(saved).0.game.speed, 8);
}

/// A storage whose second read of the settings fails.
#[derive(Debug)]
struct ReadsOnce {
    storage: FaultyStorage,
    read: core::cell::Cell<bool>,
}

impl Storage for ReadsOnce {
    fn read(&self, key: &str) -> Result<Option<String>, StorageError> {
        if key == "p1-settings" && self.read.replace(true) {
            return Err(down());
        }
        self.storage.read(key)
    }
    fn write(&mut self, key: &str, value: &str) -> Result<(), StorageError> {
        self.storage.write(key, value)
    }
    fn delete(&mut self, key: &str) -> Result<(), StorageError> {
        self.storage.delete(key)
    }
    fn list(&self) -> Result<Vec<String>, StorageError> {
        self.storage.list()
    }
}

/// The settings and the layout in them come from one read.
#[test]
fn a_second_read_that_fails_loses_no_layout() {
    let storage = FaultyStorage::new();
    let saved = Settings::default().with_layout(LEFT_HANDED).to_ron();
    storage.clone().write("p1-settings", &saved).unwrap();
    let mut c = launch(ReadsOnce {
        storage: storage.clone(),
        read: false.into(),
    });
    c.change_settings(|s| s.game.speed = 2).unwrap();
    let saved = storage.read("p1-settings").unwrap().unwrap();
    assert_eq!(Settings::read(&saved).0.layout(), Some(LEFT_HANDED));
}
