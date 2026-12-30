//! A fake of the SDK, for the backend's tests: what a test says the device
//! does, and what the backend asked of it, with files that can lose the power.

use alloc::borrow::ToOwned;
use alloc::boxed::Box;
use alloc::collections::{BTreeMap, BTreeSet, VecDeque};
use alloc::format;
use alloc::rc::Rc;
use alloc::string::String;
use alloc::vec::Vec;
use core::cell::{Cell, RefCell};

use shuyi_ui::frame::onebit::{FRAME_BYTES, Frame};
use shuyi_ui::perf::HeapCounts;

use crate::sdk::Sdk;

/// What a rename onto a file that's there does: the SDK's docs don't say.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Rename {
    /// It replaces it.
    #[default]
    Replaces,
    /// It fails.
    Refuses,
}

/// A file on the fake's medium.
#[derive(Debug, Clone, Default)]
struct File {
    /// What a read gives now.
    bytes: Vec<u8>,
    /// What's left after a power cut: flushed, and only that.
    durable: Vec<u8>,
}

/// A sample player on the fake.
#[derive(Debug, Clone, Default)]
struct FakeSamplePlayer {
    sample: usize,
    volume: f32,
    playing: bool,
    paused: bool,
    rate: f32,
}

/// A file player on the fake: its offset moves only while it plays.
#[derive(Debug, Clone, Default)]
struct FakeFilePlayer {
    path: String,
    volume: f32,
    playing: bool,
    looped: bool,
    offset: f32,
    open: bool,
}

#[derive(Debug)]
struct State {
    millis: u32,
    epoch_millis: Option<u64>,
    buttons: VecDeque<(u32, u32)>,
    crank: VecDeque<f32>,
    docked: bool,
    language: Option<&'static str>,
    frame: Box<Frame>,
    marked: Vec<(i32, i32)>,
    texts: Vec<(String, bool)>,
    logs: Vec<String>,
    refresh_rate: Option<u16>,
    menu: Vec<(String, u8)>,
    menu_full: bool,
    frame_uses: u32,
    data: BTreeMap<String, File>,
    folders: BTreeSet<String>,
    bundled: BTreeMap<String, Vec<u8>>,
    file_calls: Vec<String>,
    rename: Rename,
    /// Operations of the medium left before the power goes, if it is going.
    ops_left: Option<u32>,
    /// The sounds in the `.pdx`, by path, with whether each was loaded; a
    /// sound made from samples is `made` here.
    samples: Vec<(String, bool)>,
    /// The sounds made from samples and not freed: their rate, whether
    /// stereo, and their samples.
    made: BTreeMap<usize, (u32, bool, Vec<i16>)>,
    sample_players: Vec<FakeSamplePlayer>,
    /// The tracks in the `.pdx`, by path, with their lengths.
    tracks: BTreeMap<String, f32>,
    file_players: Vec<FakeFilePlayer>,
    file_player_calls: Vec<String>,
    /// Whether a file player refuses to play.
    file_play_refused: bool,
    /// The tracks whose file players ran out of data.
    underruns: BTreeSet<String>,
    /// What the stack's high-water mark reads.
    stack_used: Option<usize>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            millis: 0,
            epoch_millis: None,
            buttons: VecDeque::new(),
            crank: VecDeque::new(),
            docked: false,
            language: Some("en"),
            frame: Box::new([0; FRAME_BYTES]),
            marked: Vec::new(),
            texts: Vec::new(),
            logs: Vec::new(),
            refresh_rate: None,
            menu: Vec::new(),
            menu_full: false,
            frame_uses: 0,
            data: BTreeMap::new(),
            folders: BTreeSet::new(),
            bundled: BTreeMap::new(),
            file_calls: Vec::new(),
            rename: Rename::default(),
            ops_left: None,
            samples: Vec::new(),
            made: BTreeMap::new(),
            sample_players: Vec::new(),
            tracks: BTreeMap::new(),
            file_players: Vec::new(),
            file_player_calls: Vec::new(),
            file_play_refused: false,
            underruns: BTreeSet::new(),
            stack_used: None,
        }
    }
}

impl State {
    /// One operation of the medium: it fails once the power has gone.
    fn op(&mut self) -> Result<(), String> {
        match &mut self.ops_left {
            Some(0) => Err("the power is off".to_owned()),
            Some(left) => {
                *left -= 1;
                Ok(())
            }
            None => Ok(()),
        }
    }
}

/// The fake: a clone is the same device.
#[derive(Debug, Clone, Default)]
pub struct FakeSdk(Rc<RefCell<State>>);

impl FakeSdk {
    /// The device's time of day reads `millis` since the start of 2000.
    pub fn set_epoch_millis(&self, millis: u64) {
        self.0.borrow_mut().epoch_millis = Some(millis);
    }

    /// The next frame's clock reads `millis`.
    pub fn set_millis(&self, millis: u32) {
        self.0.borrow_mut().millis = millis;
    }

    /// The next read of the buttons gives bits `current` held and `pushed`
    /// pressed; after the queue, nothing.
    pub fn queue_buttons(&self, current: u32, pushed: u32) {
        self.0.borrow_mut().buttons.push_back((current, pushed));
    }

    /// The next read of the crank gives `degrees`; after the queue, none.
    pub fn queue_crank(&self, degrees: f32) {
        self.0.borrow_mut().crank.push_back(degrees);
    }

    /// Whether the crank is docked.
    pub fn set_docked(&self, docked: bool) {
        self.0.borrow_mut().docked = docked;
    }

    /// The language the device's Settings say (`getLanguage`): `en`
    /// until set.
    pub fn set_language(&self, language: Option<&'static str>) {
        self.0.borrow_mut().language = language;
    }

    /// The rows marked since the last call.
    pub fn take_marked(&self) -> Vec<(i32, i32)> {
        core::mem::take(&mut self.0.borrow_mut().marked)
    }

    /// The text drawn since the last call, each with whether it was on white.
    pub fn take_texts(&self) -> Vec<(String, bool)> {
        core::mem::take(&mut self.0.borrow_mut().texts)
    }

    /// The console's lines.
    pub fn logs(&self) -> Vec<String> {
        self.0.borrow().logs.clone()
    }

    /// The display's rate, as last set.
    pub fn refresh_rate(&self) -> Option<u16> {
        self.0.borrow().refresh_rate
    }

    /// The menu's items, in the order added.
    pub fn menu(&self) -> Vec<(String, u8)> {
        self.0.borrow().menu.clone()
    }

    /// The system menu refuses every item from now on.
    pub fn fill_menu(&self) {
        self.0.borrow_mut().menu_full = true;
    }

    /// How many times the frame buffer has been touched.
    pub fn frame_uses(&self) -> u32 {
        self.0.borrow().frame_uses
    }

    /// The frame buffer, now.
    pub fn frame(&self) -> Box<Frame> {
        self.0.borrow().frame.clone()
    }

    /// Scribbles on the frame buffer, as the system menu may.
    pub fn scribble_on_frame(&self) {
        self.0.borrow_mut().frame.fill(0x55);
    }

    /// Puts a file in the `.pdx`.
    pub fn put_bundled(&self, path: &str, bytes: &[u8]) {
        self.0
            .borrow_mut()
            .bundled
            .insert(path.to_owned(), bytes.to_vec());
    }

    /// Puts a file in the data folder, durable.
    pub fn put_file(&self, path: &str, bytes: &[u8]) {
        let file = File {
            bytes: bytes.to_vec(),
            durable: bytes.to_vec(),
        };
        self.0.borrow_mut().data.insert(path.to_owned(), file);
    }

    /// The data folder's file `path`, now.
    pub fn file(&self, path: &str) -> Option<Vec<u8>> {
        self.0
            .borrow()
            .data
            .get(path)
            .map(|file| file.bytes.clone())
    }

    /// The data folder's writes and renames since the last call.
    pub fn take_file_calls(&self) -> Vec<String> {
        core::mem::take(&mut self.0.borrow_mut().file_calls)
    }

    /// What a rename onto a file that's there does.
    pub fn set_rename(&self, rename: Rename) {
        self.0.borrow_mut().rename = rename;
    }

    /// The power goes after `ops` more operations of the medium.
    pub fn cut_power_after(&self, ops: u32) {
        self.0.borrow_mut().ops_left = Some(ops);
    }

    /// Puts a sound in the `.pdx`.
    pub fn put_sample(&self, path: &str) {
        self.0.borrow_mut().samples.push((path.to_owned(), false));
    }

    /// Puts a track of `seconds` in the `.pdx`.
    pub fn put_track(&self, path: &str, seconds: f32) {
        self.0.borrow_mut().tracks.insert(path.to_owned(), seconds);
    }

    /// The sample of `path`.
    pub fn sample_id(&self, path: &str) -> usize {
        let state = self.0.borrow();
        state
            .samples
            .iter()
            .position(|(p, _)| p == path)
            .unwrap_or(0)
    }

    /// The sounds loaded, in the order they were put.
    pub fn samples_loaded(&self) -> Vec<String> {
        let state = self.0.borrow();
        let loaded = state.samples.iter().filter(|(_, loaded)| *loaded);
        loaded.map(|(path, _)| path.clone()).collect()
    }

    /// What is heard from the sample players: each sound's path and volume.
    pub fn sounding_samples(&self) -> Vec<(String, f32)> {
        let state = self.0.borrow();
        let sounding = state
            .sample_players
            .iter()
            .filter(|p| p.playing && !p.paused);
        sounding
            .map(|p| (state.samples[p.sample].0.clone(), p.volume))
            .collect()
    }

    /// The sound `sample` made from samples, while it isn't freed: its rate,
    /// whether stereo, and its samples.
    pub fn made_sample(&self, sample: usize) -> Option<(u32, bool, Vec<i16>)> {
        self.0.borrow().made.get(&sample).cloned()
    }

    /// The sample each sample player sounding plays.
    pub fn sounding_sample_ids(&self) -> Vec<usize> {
        let state = self.0.borrow();
        let sounding = state
            .sample_players
            .iter()
            .filter(|p| p.playing && !p.paused);
        sounding.map(|p| p.sample).collect()
    }

    /// How many sample players are paused.
    pub fn paused_samples(&self) -> usize {
        let state = self.0.borrow();
        state.sample_players.iter().filter(|p| p.paused).count()
    }

    /// The rate the last sound was played at.
    pub fn last_sample_rate(&self) -> Option<f32> {
        let state = self.0.borrow();
        let played = state.sample_players.iter().filter(|p| p.playing);
        played.map(|p| p.rate).reduce(|_, rate| rate)
    }

    /// Every sound ends.
    pub fn finish_samples(&self) {
        for player in &mut self.0.borrow_mut().sample_players {
            player.playing = false;
        }
    }

    /// The sound on sample player `player` ends.
    pub fn finish_sample(&self, player: usize) {
        self.0.borrow_mut().sample_players[player].playing = false;
    }

    /// Whether a file player refuses to play from now on.
    pub fn refuse_file_play(&self, refused: bool) {
        self.0.borrow_mut().file_play_refused = refused;
    }

    /// What is heard from the file players: each file's path and volume, in
    /// the order they opened.
    pub fn sounding_files(&self) -> Vec<(String, f32)> {
        let state = self.0.borrow();
        let sounding = state.file_players.iter().filter(|p| p.open && p.playing);
        sounding.map(|p| (p.path.clone(), p.volume)).collect()
    }

    /// `seconds` go by: every file player playing moves on, and one played
    /// once ends at its file's end.
    pub fn advance_files(&self, seconds: f32) {
        let mut state = self.0.borrow_mut();
        let State {
            file_players,
            tracks,
            ..
        } = &mut *state;
        for player in file_players.iter_mut().filter(|p| p.open && p.playing) {
            player.offset += seconds;
            let length = tracks.get(&player.path).copied().unwrap_or(0.0);
            if !player.looped && player.offset >= length {
                player.playing = false;
            }
        }
    }

    /// How far into its file the last player on `path` is, in seconds.
    pub fn file_offset(&self, path: &str) -> f32 {
        let state = self.0.borrow();
        let on = state.file_players.iter().filter(|p| p.path == path);
        on.map(|p| p.offset)
            .reduce(|_, offset| offset)
            .unwrap_or(-1.0)
    }

    /// The file players' opens, starts and closes since the last call.
    pub fn take_file_player_calls(&self) -> Vec<String> {
        core::mem::take(&mut self.0.borrow_mut().file_player_calls)
    }

    /// The power comes back: the medium has what it had made durable.
    pub fn restore_power(&self) {
        let mut state = self.0.borrow_mut();
        state.ops_left = None;
        for file in state.data.values_mut() {
            file.bytes.clone_from(&file.durable);
        }
    }
}

std::thread_local! {
    /// The fake timer's next reading, on this test's thread.
    static CLOCK_US: Cell<u64> = const { Cell::new(0) };
    /// How far the timer moves at each reading.
    static CLOCK_STEP_US: Cell<u64> = const { Cell::new(100) };
    /// How many times the timer was read.
    static CLOCK_READS: Cell<u64> = const { Cell::new(0) };
}

impl FakeSdk {
    /// The timer reads `us` next, on this thread.
    pub fn set_clock_us(us: u64) {
        CLOCK_US.set(us);
    }

    /// The timer moves `us` at each reading, on this thread.
    pub fn set_clock_step_us(us: u64) {
        CLOCK_STEP_US.set(us);
    }

    /// How many times the timer was read on this thread.
    pub fn clock_reads() -> u64 {
        CLOCK_READS.get()
    }

    /// The file players of the track at `path` ran out of data.
    pub fn underrun(&self, path: &str) {
        self.0.borrow_mut().underruns.insert(path.to_owned());
    }

    /// The stack's high-water mark reads `used`.
    pub fn set_stack_used(&self, used: Option<usize>) {
        self.0.borrow_mut().stack_used = used;
    }
}

impl Sdk for FakeSdk {
    type Sample = usize;
    type SamplePlayer = usize;
    type FilePlayer = usize;

    fn millis(&self) -> u32 {
        self.0.borrow().millis
    }

    fn epoch_millis(&self) -> Option<u64> {
        self.0.borrow().epoch_millis
    }

    fn clock_us() -> u64 {
        CLOCK_READS.set(CLOCK_READS.get() + 1);
        let now = CLOCK_US.get();
        CLOCK_US.set(now + CLOCK_STEP_US.get());
        now
    }

    fn heap() -> Option<HeapCounts> {
        Some(HeapCounts::new(1024).with_peak_bytes(2048).with_allocs(3))
    }

    fn buttons(&self) -> (u32, u32) {
        self.0.borrow_mut().buttons.pop_front().unwrap_or((0, 0))
    }

    fn crank_change(&self) -> f32 {
        self.0.borrow_mut().crank.pop_front().unwrap_or(0.0)
    }

    fn crank_docked(&self) -> bool {
        self.0.borrow().docked
    }

    fn language(&self) -> Option<&'static str> {
        self.0.borrow().language
    }

    fn add_menu_item(&self, title: &str, slot: u8) -> bool {
        let mut state = self.0.borrow_mut();
        if state.menu_full {
            return false;
        }
        state.menu.push((title.to_owned(), slot));
        true
    }

    fn set_refresh_rate(&self, fps: u16) {
        self.0.borrow_mut().refresh_rate = Some(fps);
    }

    fn with_frame(&self, draw: impl FnOnce(&mut Frame)) {
        let mut state = self.0.borrow_mut();
        state.frame_uses += 1;
        draw(&mut state.frame);
    }

    fn mark_rows(&self, first: i32, last: i32) {
        self.0.borrow_mut().marked.push((first, last));
    }

    fn draw_text(&self, text: &str, white: bool) {
        let mut state = self.0.borrow_mut();
        state.texts.push((text.to_owned(), white));
        state.frame.fill(if white { u8::MAX } else { 0 });
    }

    fn log(&self, line: &str) {
        self.0.borrow_mut().logs.push(line.to_owned());
    }

    fn is_file(&self, path: &str) -> bool {
        self.0.borrow().data.contains_key(path)
    }

    fn read_data(&self, path: &str) -> Result<Vec<u8>, String> {
        let file = self.0.borrow().data.get(path).cloned();
        file.map(|file| file.bytes)
            .ok_or_else(|| format!("no file {path}"))
    }

    fn read_bundled(&self, path: &str) -> Result<Vec<u8>, String> {
        let file = self.0.borrow().bundled.get(path).cloned();
        file.ok_or_else(|| format!("no file {path}"))
    }

    /// As the real call does: the file emptied at the open, the bytes
    /// written, then flushed. Each is an operation, and only what is
    /// flushed is durable.
    fn write_data(&self, path: &str, bytes: &[u8]) -> Result<(), String> {
        let mut state = self.0.borrow_mut();
        state.op()?;
        state.file_calls.push(format!("write {path}"));
        state.data.insert(path.to_owned(), File::default());
        state.op()?;
        let half = bytes.len() / 2;
        if let Some(file) = state.data.get_mut(path) {
            file.bytes = bytes.to_vec();
            file.durable = bytes[..half].to_vec();
        }
        state.op()?;
        if let Some(file) = state.data.get_mut(path) {
            file.durable = bytes.to_vec();
        }
        Ok(())
    }

    fn rename_data(&self, from: &str, to: &str) -> Result<(), String> {
        let mut state = self.0.borrow_mut();
        state.op()?;
        if state.rename == Rename::Refuses && state.data.contains_key(to) {
            return Err(format!("{to} is there"));
        }
        let file = state
            .data
            .remove(from)
            .ok_or_else(|| format!("no file {from}"))?;
        state.data.insert(to.to_owned(), file);
        state.file_calls.push(format!("rename {from} {to}"));
        Ok(())
    }

    fn remove_data(&self, path: &str) -> Result<(), String> {
        let mut state = self.0.borrow_mut();
        state.op()?;
        state.data.remove(path);
        state.file_calls.push(format!("remove {path}"));
        Ok(())
    }

    fn data_names(&self, folder: &str) -> Result<Vec<String>, String> {
        let state = self.0.borrow();
        if state.ops_left == Some(0) {
            return Err("the power is off".to_owned());
        }
        let prefix = if folder.is_empty() {
            String::new()
        } else {
            if !state.folders.contains(folder) {
                return Err(format!("no folder {folder}"));
            }
            format!("{folder}/")
        };
        let files = state.data.keys().filter_map(|path| {
            let name = path.strip_prefix(&prefix)?;
            (!name.contains('/')).then(|| name.to_owned())
        });
        let folders = state
            .folders
            .iter()
            .filter(|_| folder.is_empty())
            .map(|name| format!("{name}/"));
        Ok(files.chain(folders).collect())
    }

    fn make_data_folder(&self, folder: &str) -> Result<(), String> {
        if self.0.borrow_mut().folders.insert(folder.to_owned()) {
            Ok(())
        } else {
            Err(format!("{folder} is there"))
        }
    }

    fn sample_load(&self, path: &str) -> Option<usize> {
        let mut state = self.0.borrow_mut();
        let at = state.samples.iter().position(|(p, _)| p == path)?;
        state.samples[at].1 = true;
        Some(at)
    }

    fn sample_length(&self, _sample: usize) -> f32 {
        0.25
    }

    fn sample_from_data(&self, samples: &[i16], rate: u32, stereo: bool) -> Option<usize> {
        if samples.is_empty() {
            return None;
        }
        let mut state = self.0.borrow_mut();
        state.samples.push(("made".to_owned(), true));
        let at = state.samples.len() - 1;
        state.made.insert(at, (rate, stereo, samples.to_vec()));
        Some(at)
    }

    fn sample_free(&self, sample: usize) {
        let mut state = self.0.borrow_mut();
        assert!(
            state.made.remove(&sample).is_some(),
            "freed twice, or not made"
        );
        let playing = state
            .sample_players
            .iter()
            .any(|p| p.playing && p.sample == sample);
        assert!(!playing, "freed while a player plays it");
    }

    fn sample_player_new(&self) -> Option<usize> {
        let mut state = self.0.borrow_mut();
        state.sample_players.push(FakeSamplePlayer::default());
        Some(state.sample_players.len() - 1)
    }

    fn sample_player_play(&self, player: usize, sample: usize, volume: f32, _: bool, rate: f32) {
        let mut state = self.0.borrow_mut();
        state.sample_players[player] = FakeSamplePlayer {
            sample,
            volume,
            playing: true,
            paused: false,
            rate,
        };
    }

    fn sample_player_set_volume(&self, player: usize, volume: f32) {
        self.0.borrow_mut().sample_players[player].volume = volume;
    }

    fn sample_player_stop(&self, player: usize) {
        let mut state = self.0.borrow_mut();
        state.sample_players[player].playing = false;
        state.sample_players[player].paused = false;
    }

    fn sample_player_is_playing(&self, player: usize) -> bool {
        self.0.borrow().sample_players[player].playing
    }

    fn sample_player_set_paused(&self, player: usize, paused: bool) {
        self.0.borrow_mut().sample_players[player].paused = paused;
    }

    fn file_open(&self, path: &str) -> Option<usize> {
        let mut state = self.0.borrow_mut();
        state.tracks.get(path)?;
        state.file_player_calls.push(format!("open {path}"));
        state.file_players.push(FakeFilePlayer {
            path: path.to_owned(),
            open: true,
            ..FakeFilePlayer::default()
        });
        Some(state.file_players.len() - 1)
    }

    fn file_play(&self, player: usize, looped: bool) -> bool {
        let mut state = self.0.borrow_mut();
        if state.file_play_refused {
            return false;
        }
        let call = format!("play {}", state.file_players[player].path);
        state.file_player_calls.push(call);
        let at = &mut state.file_players[player];
        at.playing = true;
        at.looped = looped;
        true
    }

    fn file_set_volume(&self, player: usize, volume: f32) {
        self.0.borrow_mut().file_players[player].volume = volume;
    }

    fn file_set_rate(&self, _player: usize, _rate: f32) {}

    fn file_pause(&self, player: usize) {
        self.0.borrow_mut().file_players[player].playing = false;
    }

    fn file_stop(&self, player: usize) {
        self.0.borrow_mut().file_players[player].playing = false;
    }

    fn file_rewind(&self, player: usize) {
        self.0.borrow_mut().file_players[player].offset = 0.0;
    }

    fn file_is_playing(&self, player: usize) -> bool {
        self.0.borrow().file_players[player].playing
    }

    fn file_length(&self, player: usize) -> f32 {
        let state = self.0.borrow();
        let path = &state.file_players[player].path;
        state.tracks.get(path).copied().unwrap_or(0.0)
    }

    fn file_close(&self, player: usize) {
        let mut state = self.0.borrow_mut();
        let call = format!("close {}", state.file_players[player].path);
        state.file_player_calls.push(call);
        let at = &mut state.file_players[player];
        at.playing = false;
        at.open = false;
    }

    fn file_did_underrun(&self) -> bool {
        let state = self.0.borrow();
        state
            .file_players
            .iter()
            .any(|p| p.open && state.underruns.contains(&p.path))
    }

    fn stack_used(&self) -> Option<usize> {
        self.0.borrow().stack_used
    }
}
