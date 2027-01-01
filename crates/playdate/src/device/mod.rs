//! The device (`--cfg shuyi_playdate_sdk`): [`Sdk`] on the real SDK through
//! `shim/shim.c`, the allocator, the panic handler, the game's own stack and
//! what the game's entry points call. The only `unsafe` in the crate.
#![allow(unsafe_code)]

mod alloc_sdk;
mod game_stack;
mod panic;

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;
use core::cell::UnsafeCell;
use core::ffi::{CStr, c_char, c_float, c_int, c_uint, c_void};

use shuyi_platform::Start;
use shuyi_ui::GameData;
use shuyi_ui::frame::onebit::Frame;
use shuyi_ui::perf::HeapCounts;

use crate::driver::Driver;
use crate::report::{Reads, RunReport};
use crate::sdk::{Sdk, SdkEvent};
use crate::text::c_string;

// One wrapper per SDK call, in `shim/shim.c`.
unsafe extern "C" {
    fn pd_log(text: *const c_char);
    fn pd_millis() -> c_uint;
    fn pd_epoch(millis: *mut c_uint) -> c_uint;
    fn pd_elapsed() -> c_float;
    fn pd_buttons(current: *mut c_uint, pushed: *mut c_uint);
    fn pd_crank_change() -> c_float;
    fn pd_crank_docked() -> c_int;
    fn pd_language() -> c_int;
    fn pd_add_menu_item(title: *const c_char, slot: c_int) -> c_int;
    fn pd_set_refresh_rate(rate: c_float);
    fn pd_frame() -> *mut u8;
    fn pd_mark_updated_rows(start: c_int, end: c_int);
    fn pd_draw_text(text: *const c_char, len: usize, white: c_int);
    fn pd_file_open_data(name: *const c_char) -> *mut c_void;
    fn pd_file_open_bundled(name: *const c_char) -> *mut c_void;
    fn pd_file_open_write(name: *const c_char) -> *mut c_void;
    fn pd_file_read(file: *mut c_void, buf: *mut c_void, len: c_uint) -> c_int;
    fn pd_file_write(file: *mut c_void, buf: *const c_void, len: c_uint) -> c_int;
    fn pd_file_flush(file: *mut c_void) -> c_int;
    fn pd_file_close(file: *mut c_void) -> c_int;
    fn pd_file_error() -> *const c_char;
    fn pd_file_is_file(name: *const c_char) -> c_int;
    fn pd_file_list(
        folder: *const c_char,
        each: extern "C" fn(name: *const c_char, userdata: *mut c_void),
        userdata: *mut c_void,
    ) -> c_int;
    fn pd_file_mkdir(path: *const c_char) -> c_int;
    fn pd_file_unlink(name: *const c_char) -> c_int;
    fn pd_file_rename(from: *const c_char, to: *const c_char) -> c_int;
    fn pd_sample_load(path: *const c_char) -> *mut c_void;
    fn pd_sample_length(sample: *mut c_void) -> c_float;
    fn pd_sample_from_data(
        samples: *const i16,
        count: c_int,
        rate: u32,
        stereo: c_int,
    ) -> *mut c_void;
    fn pd_sample_free(sample: *mut c_void);
    fn pd_sampleplayer_new() -> *mut c_void;
    fn pd_sampleplayer_play(
        player: *mut c_void,
        sample: *mut c_void,
        volume: c_float,
        looped: c_int,
        rate: c_float,
    );
    fn pd_sampleplayer_set_volume(player: *mut c_void, volume: c_float);
    fn pd_sampleplayer_stop(player: *mut c_void);
    fn pd_sampleplayer_is_playing(player: *mut c_void) -> c_int;
    fn pd_sampleplayer_set_paused(player: *mut c_void, paused: c_int);
    fn pd_fileplayer_open(path: *const c_char) -> *mut c_void;
    fn pd_fileplayer_play(player: *mut c_void, looped: c_int) -> c_int;
    fn pd_fileplayer_set_volume(player: *mut c_void, volume: c_float);
    fn pd_fileplayer_set_rate(player: *mut c_void, rate: c_float);
    fn pd_fileplayer_pause(player: *mut c_void);
    fn pd_fileplayer_stop(player: *mut c_void);
    fn pd_fileplayer_rewind(player: *mut c_void);
    fn pd_fileplayer_is_playing(player: *mut c_void) -> c_int;
    fn pd_fileplayer_length(player: *mut c_void) -> c_float;
    fn pd_fileplayer_close(player: *mut c_void);
    fn pd_fileplayer_any_underrun() -> c_int;
}

/// How many bytes a read asks the SDK for at a time.
const CHUNK: usize = 4096;

/// The SDK's message for the last file call that failed.
fn last_error() -> String {
    let error = unsafe { pd_file_error() };
    if error.is_null() {
        // check-text: not player text (for the log)
        return String::from("unknown file error");
    }
    // SAFETY: the SDK hands back a C string it keeps.
    String::from(unsafe { CStr::from_ptr(error) }.to_string_lossy())
}

/// `Ok` if the SDK call returned 0, else its message.
fn ok(result: c_int) -> Result<(), String> {
    if result == 0 {
        Ok(())
    } else {
        Err(last_error())
    }
}

/// Reads all of the open `file`, and closes it.
fn read_all(file: *mut c_void) -> Result<Vec<u8>, String> {
    if file.is_null() {
        return Err(last_error());
    }
    let mut bytes = Vec::new();
    let mut chunk = [0_u8; CHUNK];
    let result = loop {
        let len = c_uint::try_from(chunk.len()).unwrap_or(c_uint::MAX);
        let read = unsafe { pd_file_read(file, chunk.as_mut_ptr().cast(), len) };
        match usize::try_from(read) {
            Ok(0) => break Ok(()),
            Ok(read) => bytes.extend_from_slice(&chunk[..read.min(CHUNK)]),
            Err(_) => break Err(last_error()),
        }
    };
    unsafe { pd_file_close(file) };
    result.map(|()| bytes)
}

/// Adds the name the SDK lists to the `Vec<String>` behind `names`.
extern "C" fn listed(name: *const c_char, names: *mut c_void) {
    // SAFETY: `data_names` passes its own `Vec<String>` and the SDK a C
    // string, both alive for the call.
    let names = unsafe { &mut *names.cast::<Vec<String>>() };
    let name = unsafe { CStr::from_ptr(name) };
    names.push(String::from(name.to_string_lossy()));
}

/// The SDK itself: a value of no size, since the shim holds its handle.
#[derive(Debug, Clone, Copy, Default)]
pub struct Device;

/// Microseconds in a second, for the timer that gives seconds.
const MICROS: f32 = 1_000_000.0;

/// The highest time [`Device::clock_us`] has given.
struct Highest(UnsafeCell<u64>);

// SAFETY: the Playdate runs the game on one thread (see `Game`).
unsafe impl Sync for Highest {}

static CLOCK_US: Highest = Highest(UnsafeCell::new(0));

/// `pointer`, unless the SDK gave a null one.
fn non_null(pointer: *mut c_void) -> Option<*mut c_void> {
    (!pointer.is_null()).then_some(pointer)
}

impl Sdk for Device {
    type Sample = *mut c_void;
    type SamplePlayer = *mut c_void;
    type FilePlayer = *mut c_void;

    fn millis(&self) -> u32 {
        unsafe { pd_millis() }
    }

    fn epoch_millis(&self) -> Option<u64> {
        let mut millis: c_uint = 0;
        let seconds = unsafe { pd_epoch(&raw mut millis) };
        Some(u64::from(seconds) * 1000 + u64::from(millis))
    }

    /// `getElapsedTime`, seconds as a float since the game started (nothing
    /// resets it): whole microseconds, held from going back by the float's
    /// rounding.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    fn clock_us() -> u64 {
        let now = (unsafe { pd_elapsed() } * MICROS) as u64;
        // SAFETY: one thread (see `Game`), and nothing here calls back.
        let highest = unsafe { &mut *CLOCK_US.0.get() };
        *highest = (*highest).max(now);
        *highest
    }

    fn heap() -> Option<HeapCounts> {
        alloc_sdk::heap()
    }

    fn buttons(&self) -> (u32, u32) {
        let (mut current, mut pushed) = (0, 0);
        unsafe { pd_buttons(&raw mut current, &raw mut pushed) };
        (current, pushed)
    }

    fn crank_change(&self) -> f32 {
        unsafe { pd_crank_change() }
    }

    fn crank_docked(&self) -> bool {
        unsafe { pd_crank_docked() != 0 }
    }

    /// `getLanguage`: `kPDLanguageEnglish` (0) or `kPDLanguageJapanese`
    /// (1); anything else is none.
    fn language(&self) -> Option<&'static str> {
        match unsafe { pd_language() } {
            0 => Some("en"),
            1 => Some("ja"),
            _ => None,
        }
    }

    fn add_menu_item(&self, title: &str, slot: u8) -> bool {
        // The SDK copies the title.
        let title = c_string(title);
        unsafe { pd_add_menu_item(title.as_ptr().cast(), c_int::from(slot)) != 0 }
    }

    fn set_refresh_rate(&self, fps: u16) {
        unsafe { pd_set_refresh_rate(f32::from(fps)) };
    }

    fn with_frame(&self, draw: impl FnOnce(&mut Frame)) {
        // SAFETY: the SDK's frame buffer is `LCD_ROWSIZE` × `LCD_ROWS` bytes,
        // which `shim.c` checks is a `Frame`, and nothing else holds it
        // during the update callback.
        draw(unsafe { &mut *pd_frame().cast::<Frame>() });
    }

    fn mark_rows(&self, first: i32, last: i32) {
        unsafe { pd_mark_updated_rows(first, last) };
    }

    fn draw_text(&self, text: &str, white: bool) {
        unsafe { pd_draw_text(text.as_ptr().cast(), text.len(), c_int::from(white)) };
    }

    fn log(&self, line: &str) {
        let line = c_string(line);
        unsafe { pd_log(line.as_ptr().cast()) };
    }

    fn is_file(&self, path: &str) -> bool {
        let path = c_string(path);
        unsafe { pd_file_is_file(path.as_ptr().cast()) != 0 }
    }

    fn read_data(&self, path: &str) -> Result<Vec<u8>, String> {
        let name = c_string(path);
        read_all(unsafe { pd_file_open_data(name.as_ptr().cast()) })
    }

    fn read_bundled(&self, path: &str) -> Result<Vec<u8>, String> {
        let name = c_string(path);
        read_all(unsafe { pd_file_open_bundled(name.as_ptr().cast()) })
    }

    fn write_data(&self, path: &str, bytes: &[u8]) -> Result<(), String> {
        let name = c_string(path);
        let file = unsafe { pd_file_open_write(name.as_ptr().cast()) };
        if file.is_null() {
            return Err(last_error());
        }
        // check-text: not player text (for the log)
        let len = c_uint::try_from(bytes.len()).map_err(|_| String::from("the file is too big"))?;
        let written = unsafe { pd_file_write(file, bytes.as_ptr().cast(), len) };
        let all = usize::try_from(written).ok() == Some(bytes.len());
        let flushed = all && unsafe { pd_file_flush(file) } >= 0;
        let error = (!flushed).then(last_error);
        let closed = ok(unsafe { pd_file_close(file) });
        match error {
            Some(error) => Err(error),
            None => closed,
        }
    }

    fn rename_data(&self, from: &str, to: &str) -> Result<(), String> {
        let (from, to) = (c_string(from), c_string(to));
        ok(unsafe { pd_file_rename(from.as_ptr().cast(), to.as_ptr().cast()) })
    }

    fn remove_data(&self, path: &str) -> Result<(), String> {
        let path = c_string(path);
        ok(unsafe { pd_file_unlink(path.as_ptr().cast()) })
    }

    fn data_names(&self, folder: &str) -> Result<Vec<String>, String> {
        let folder = c_string(folder);
        let mut names: Vec<String> = Vec::new();
        let names_ptr: *mut Vec<String> = &raw mut names;
        ok(unsafe { pd_file_list(folder.as_ptr().cast(), listed, names_ptr.cast()) })?;
        Ok(names)
    }

    fn make_data_folder(&self, folder: &str) -> Result<(), String> {
        let folder = c_string(folder);
        ok(unsafe { pd_file_mkdir(folder.as_ptr().cast()) })
    }

    fn sample_load(&self, path: &str) -> Option<*mut c_void> {
        let path = c_string(path);
        non_null(unsafe { pd_sample_load(path.as_ptr().cast()) })
    }

    fn sample_length(&self, sample: *mut c_void) -> f32 {
        unsafe { pd_sample_length(sample) }
    }

    fn sample_from_data(&self, samples: &[i16], rate: u32, stereo: bool) -> Option<*mut c_void> {
        let count = c_int::try_from(samples.len()).ok()?;
        // SAFETY: the shim copies the `count` samples before it returns.
        non_null(unsafe { pd_sample_from_data(samples.as_ptr(), count, rate, c_int::from(stereo)) })
    }

    fn sample_free(&self, sample: *mut c_void) {
        // SAFETY: a sample `sample_from_data` made, freed once, no player on it.
        unsafe { pd_sample_free(sample) };
    }

    fn sample_player_new(&self) -> Option<*mut c_void> {
        non_null(unsafe { pd_sampleplayer_new() })
    }

    fn sample_player_play(
        &self,
        player: *mut c_void,
        sample: *mut c_void,
        volume: f32,
        looped: bool,
        rate: f32,
    ) {
        // SAFETY: a player and a sample the SDK made, neither ever freed.
        unsafe { pd_sampleplayer_play(player, sample, volume, c_int::from(looped), rate) };
    }

    fn sample_player_set_volume(&self, player: *mut c_void, volume: f32) {
        unsafe { pd_sampleplayer_set_volume(player, volume) };
    }

    fn sample_player_stop(&self, player: *mut c_void) {
        unsafe { pd_sampleplayer_stop(player) };
    }

    fn sample_player_is_playing(&self, player: *mut c_void) -> bool {
        unsafe { pd_sampleplayer_is_playing(player) != 0 }
    }

    fn sample_player_set_paused(&self, player: *mut c_void, paused: bool) {
        unsafe { pd_sampleplayer_set_paused(player, c_int::from(paused)) };
    }

    fn file_open(&self, path: &str) -> Option<*mut c_void> {
        let path = c_string(path);
        non_null(unsafe { pd_fileplayer_open(path.as_ptr().cast()) })
    }

    fn file_play(&self, player: *mut c_void, looped: bool) -> bool {
        unsafe { pd_fileplayer_play(player, c_int::from(looped)) != 0 }
    }

    fn file_set_volume(&self, player: *mut c_void, volume: f32) {
        unsafe { pd_fileplayer_set_volume(player, volume) };
    }

    fn file_set_rate(&self, player: *mut c_void, rate: f32) {
        unsafe { pd_fileplayer_set_rate(player, rate) };
    }

    fn file_pause(&self, player: *mut c_void) {
        unsafe { pd_fileplayer_pause(player) };
    }

    fn file_stop(&self, player: *mut c_void) {
        unsafe { pd_fileplayer_stop(player) };
    }

    fn file_rewind(&self, player: *mut c_void) {
        unsafe { pd_fileplayer_rewind(player) };
    }

    fn file_is_playing(&self, player: *mut c_void) -> bool {
        unsafe { pd_fileplayer_is_playing(player) != 0 }
    }

    fn file_length(&self, player: *mut c_void) -> f32 {
        unsafe { pd_fileplayer_length(player) }
    }

    fn file_close(&self, player: *mut c_void) {
        // SAFETY: `FileClip` closes its player once, as it goes.
        unsafe { pd_fileplayer_close(player) };
    }

    fn file_did_underrun(&self) -> bool {
        unsafe { pd_fileplayer_any_underrun() != 0 }
    }

    fn stack_used(&self) -> Option<usize> {
        stack_high_water()
    }
}

/// The game's baked pack, which `shuyi export playdate` places in the
/// `.pdx` ([`crate::sdk::PACK`]), read whole into the heap and kept for as
/// long as the game runs.
pub fn pack() -> Result<&'static [u8], String> {
    crate::backend::read_pack(&Device)
}

/// What the entry points drive, whatever the game's type.
trait Running {
    fn update(&mut self) -> bool;
    fn event(&mut self, event: SdkEvent);
    fn menu_chosen(&mut self, slot: u8);
}

impl<G: GameData> Running for Driver<G, Device> {
    fn update(&mut self) -> bool {
        Driver::update(self)
    }

    fn event(&mut self, event: SdkEvent) {
        Driver::event(self, event);
    }

    fn menu_chosen(&mut self, slot: u8) {
        Driver::menu_chosen(self, slot);
    }
}

/// The running game. The SDK calls in on its only thread, so this is never
/// touched from two places at once.
struct Game(UnsafeCell<Option<Box<dyn Running>>>);

// SAFETY: the Playdate runs the game on one thread (see `Game`).
unsafe impl Sync for Game {}

static GAME: Game = Game(UnsafeCell::new(None));

/// The running game, once [`init`] has made it.
fn running() -> Option<&'static mut Box<dyn Running>> {
    // SAFETY: one thread (see `Game`), and no entry point calls another.
    unsafe { (*GAME.0.get()).as_mut() }
}

/// The reads the run report notes during the load.
struct NotedReads(UnsafeCell<Option<Reads>>);

// SAFETY: the Playdate runs the game on one thread (see `Game`).
unsafe impl Sync for NotedReads {}

static READS: NotedReads = NotedReads(UnsafeCell::new(None));

/// Runs `f` on the reads the run report notes, if any.
pub(crate) fn with_reads<R>(f: impl FnOnce(&mut Option<Reads>) -> R) -> R {
    // SAFETY: one thread (see `Game`), and `f` reads no file of the bundle,
    // so the watcher doesn't call back in.
    f(unsafe { &mut *READS.0.get() })
}

/// The bytes of the game's stack it has ever used, or `None` where they aren't
/// measured: on the Simulator, which runs on the computer's stack.
pub fn stack_high_water() -> Option<usize> {
    game_stack::high_water()
}

/// The SDK's first event: takes the game's stack of `stack_bytes` bytes, and on
/// it makes the game `start` says, with the run report if `report`.
pub fn init<G: GameData>(start: fn() -> Start<G>, stack_bytes: usize, report: Option<RunReport>) {
    game_stack::init(stack_bytes);
    game_stack::run(|| {
        if cfg!(debug_assertions) {
            crate::storage::check(Device);
            // check-text: not player text (for the console)
            Device.log("storage: the conformance suite passed");
        }
        let driver: Box<dyn Running> = Box::new(match report {
            Some(report) => Driver::with_report(start(), Device, report.stack_bytes(stack_bytes)),
            None => Driver::new(start(), Device),
        });

        // SAFETY: one thread (see `Game`), before any update.
        unsafe { *GAME.0.get() = Some(driver) };
    });
}

/// The SDK's update callback; 1 when the screen changed.
pub fn update() -> c_int {
    game_stack::run(|| running().map_or(0, |game| c_int::from(game.update())))
}

/// The SDK's other events, by number.
pub fn event(event: c_int) {
    game_stack::run(|| {
        if let (Some(game), Some(event)) = (running(), SdkEvent::from_raw(event)) {
            game.event(event);
        }
    });
}

/// The player chose the system menu's item in `slot`.
pub fn menu_chosen(slot: c_int) {
    game_stack::run(|| {
        if let (Some(game), Ok(slot)) = (running(), u8::try_from(slot)) {
            game.menu_chosen(slot);
        }
    });
}
