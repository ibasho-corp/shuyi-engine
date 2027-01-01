//! [`Macroquad`]: the [`Platform`] over macroquad and gilrs
//! (ADR-0008 §2): the window it presents frames in, the keyboard and the
//! controllers, the mouse and touches ([`pointer`](crate::pointer)), the
//! window's focus ([`focus`](crate::focus)), its own
//! shortcut and close button, the files dropped on it
//! ([`drops`](crate::drops)), the OS's data
//! folder or the browser's `localStorage`, the files the game hands the
//! player and asks for ([`player_files`]), the sound player, and the
//! clock frames are measured with, and the heap counter they read, its
//! memory tags and its snapshots, in debug builds. On a desktop it keeps
//! the window's record as the window changes ([`window`](crate::window)),
//! and hides the cursor while the mouse rests and in fullscreen
//! ([`IdleCursor`]).
//! It keeps the frame cap
//! the last frame asked for, for [`run_app`](crate::run_app)'s pacer.
//!
//! The game's look, its sounds and its stick thresholds come from its data,
//! which loads in a frame of [`App`](shuyi_platform::App)'s: the renderer
//! is made from the first game frame's [`Look`], its textures made again as
//! their files change ([`pictures`]), and the sound player and the pads once
//! the game has loaded ([`Macroquad::start`]).

#[cfg(not(target_arch = "wasm32"))]
use core::time::Duration;
use std::borrow::Cow;

use macroquad::prelude::*;
use shuyi_alloc_count::{global, tags};
use shuyi_assets::audio::Files;
use shuyi_assets::format::{DecodeWatch, Decoded, Formats, watch_decodes};
#[cfg(target_arch = "wasm32")]
use shuyi_platform::ChosenFile;
use shuyi_platform::audio::player::{Player, PlayerDevice};
use shuyi_platform::heap;
use shuyi_platform::{
    DisplayInfo, Frame, Look, Offered, Platform, Show, Storage, SystemEvent, TextInput, WallTime,
};
use shuyi_ui::frame::Rgb;
use shuyi_ui::frame::console::{ConsoleSpec, ScaleMode, place};
use shuyi_ui::frame::glyph_buffer::GlyphBuffer;
use shuyi_ui::frame_cap::FrameCap;
use shuyi_ui::perf::{HeapCounts, HeapSnapshot, MemoryReading, MemoryScopes, PerfClock, TagClass};
use shuyi_ui::player_files::Folder;
use shuyi_ui::{Game, GameData, PlatformFacts, RawInputEvent};

#[cfg(not(target_arch = "wasm32"))]
use crate::asleep::{Asleep, Clocks};
use crate::audio;
use crate::audio::in_house::InHouse;
use crate::drops;
use crate::focus::WindowFocus;
#[cfg(not(target_arch = "wasm32"))]
use crate::frame_numbers::FrameNumbers;
use crate::ime::{Ime, ImeCall, caret_px};
use crate::keys::InputStream;
use crate::languages;
use crate::pacing::Held;
use crate::pads::PadInput;
use crate::pictures::{self, PictureErrors, decode_each, remakes};
use crate::player_files::{self, PlayerFiles};
use crate::pointer::PointerReader;
use crate::render::{Renderer, Stretch, color, decode, physical, upload};
#[cfg(not(target_arch = "wasm32"))]
use crate::watch::{Poller, RealDisk};
use crate::window::{
    CursorLook, CursorSeen, IdleCursor, Mouse, Opened, Pointed, Record, WindowMemory, facts_of,
    view, wanted_fullscreen,
};
#[cfg(windows)]
use crate::window::{Place, still, win32::Composed};
use crate::{AppConfig, keys, storage};
use shuyi_platform::Millis;

/// The sound device: the shared player on the engine's own mixer and output. Before
/// the game has loaded there is nothing to play.
type Sound = PlayerDevice<InHouse>;

/// The most sound files that arrived late loaded in one frame, as each is decoded
/// whole on the game's thread.
const LATE_SOUNDS: usize = 2;

/// The macroquad backend.
pub(crate) struct Macroquad {
    /// Where the storage is.
    storage_at: storage::StorageAt,
    files: fn(&str) -> Option<Cow<'static, [u8]>>,
    font_png: &'static str,
    /// What draws the game's frames, from the first one's look.
    renderer: Option<Renderer>,
    /// Why the game's frames can't be drawn (its font picture doesn't
    /// decode): shown instead of them.
    broken: Option<String>,
    /// The loading card's picture and its path, once decoded (`None` if it
    /// doesn't decode).
    card_picture: Option<(String, Option<Texture2D>)>,
    /// What a card picture shown at a fraction is drawn into first.
    card_stretch: Stretch,
    /// Whether the window fills the screen: it starts as it opened.
    fullscreen: bool,
    /// Whether the next frame tells miniquad again that the window fills
    /// the screen: on Windows, after a fullscreen start, so miniquad's own
    /// flag agrees and keeps the screen saver off.
    refresh_fullscreen: bool,
    /// The window's last windowed size, and when its record is written
    /// (never, where it isn't kept).
    memory: WindowMemory,
    /// Where the window was before it filled the screen (Windows).
    #[cfg(windows)]
    place: Place,
    /// Keeps the window in the desktop's composition (Windows).
    #[cfg(windows)]
    composed: Composed,
    /// Whether the picture is held for the snipping tool's still, and the
    /// signs of it (Windows).
    #[cfg(windows)]
    still: (still::Still, still::Signs),
    /// The frame's number over the picture, for a developer who asks.
    #[cfg(not(target_arch = "wasm32"))]
    numbers: FrameNumbers,
    /// The controllers, once the game's stick thresholds are known.
    pads: Option<PadInput>,
    /// Whether the window has focus, from miniquad's events.
    focus: WindowFocus,
    /// The mouse and touches, and the console of the last game frame
    /// drawn, whose pixels they come in (none before the first).
    pointer: (PointerReader, Option<(ConsoleSpec, ScaleMode)>),
    /// The keys and the mouse buttons in the order they happened.
    stream: InputStream,
    /// Whether the cursor shows over the window.
    cursor: IdleCursor,
    /// What the frame last presented says of the cursor, and the shape the
    /// cursor has.
    pointed: (Pointed, CursorLook),
    sound: Sound,
    text_input: Option<Box<dyn TextInput>>,
    /// Whether [`start`](Self::start) has run.
    started: bool,
    /// How many of the game's sound files are still on their way.
    sounds_waiting: usize,
    /// Where the game runs: this build's target's facts.
    facts: PlatformFacts,
    /// The frame cap the last frame presented asked for, and its serial.
    frame_cap: (FrameCap, u32),
    /// The rate it rests at.
    rest: Option<u16>,
    /// Its cap for a window without focus, if it had none.
    background_cap: Option<FrameCap>,
    /// The input of frames that didn't run the game, for the next that
    /// does (`hold_input`, on the web).
    held: Held,
    /// What tells that the computer slept.
    #[cfg(not(target_arch = "wasm32"))]
    asleep: Asleep,
    /// The live link's input for the next frame, after the devices'.
    #[cfg(feature = "link")]
    link_input: Vec<RawInputEvent>,
    /// What looks at the disk layers, in a build with debug tools.
    #[cfg(not(target_arch = "wasm32"))]
    poller: Poller,
    /// The files that changed since the last frame the game was drawn.
    changed: Vec<String>,
    /// Why pictures saved since the start don't decode.
    picture_errors: PictureErrors,
    /// The files the game hands the player, and the one it asks for.
    player_files: PlayerFiles,
    /// What the IME was last told: on only while a text box takes typed
    /// text ([`ime`](crate::ime)).
    ime: Ime,
}

impl Macroquad {
    /// The backend for a game `config` describes, on the target `facts`
    /// describe. Closing the window asks the game first
    /// ([`SystemEvent::QuitRequested`]) on native, where a window can be
    /// closed.
    /// The storage is the one at `storage_at`, and the window opened as
    /// `opened` says.
    pub(crate) fn new(
        config: &mut AppConfig,
        facts: PlatformFacts,
        storage_at: storage::StorageAt,
        opened: &Opened,
    ) -> Self {
        if !cfg!(target_arch = "wasm32") {
            prevent_quit();
        }
        // Before macroquad shows its first frame.
        #[cfg(windows)]
        let mut composed = Composed::default();
        #[cfg(windows)]
        {
            drops::install();
            composed.keep();
        }
        Self {
            player_files: PlayerFiles::new(&storage_at),
            facts: facts_of(
                player_files::facts(facts, &storage_at).with_languages(&languages::system()),
                opened,
            ),
            storage_at,
            files: config.files,
            font_png: config.font_png,
            renderer: None,
            broken: None,
            card_picture: None,
            card_stretch: Stretch::default(),
            ime: Ime::new(),
            fullscreen: opened.fullscreen,
            refresh_fullscreen: cfg!(windows) && opened.fullscreen,
            memory: WindowMemory::new(opened),
            #[cfg(windows)]
            place: Place::default(),
            #[cfg(windows)]
            composed,
            #[cfg(windows)]
            still: <(still::Still, still::Signs)>::default(),
            #[cfg(not(target_arch = "wasm32"))]
            numbers: FrameNumbers::start(),
            pads: None,
            focus: WindowFocus::default(),
            pointer: (PointerReader::default(), None),
            stream: InputStream::default(),
            cursor: IdleCursor::default(),
            pointed: (Pointed::default(), CursorLook::default()),
            sound: Sound::new(InHouse::default()),
            text_input: config.text_input.take(),
            started: false,
            sounds_waiting: 0,
            frame_cap: (FrameCap::DEFAULT, 0),
            rest: None,
            background_cap: None,
            held: Held::default(),
            #[cfg(not(target_arch = "wasm32"))]
            asleep: Asleep::default(),
            #[cfg(feature = "link")]
            link_input: Vec::new(),
            #[cfg(not(target_arch = "wasm32"))]
            poller: Poller::new(shuyi_ui::DEBUG_TOOLS),
            changed: Vec::new(),
            picture_errors: PictureErrors::default(),
        }
    }

    /// Where the live link puts its input for the next frame: `poll_input`
    /// adds it after the keyboard's and the pads'.
    #[cfg(feature = "link")]
    pub(crate) fn link_input(&mut self) -> &mut Vec<RawInputEvent> {
        &mut self.link_input
    }

    /// Whether the game has loaded and [`start`](Self::start) has run.
    pub(crate) fn started(&self) -> bool {
        self.started
    }

    /// The frame cap the last frame presented asked for, and its serial.
    pub(crate) fn frame_cap(&self) -> (FrameCap, u32) {
        self.frame_cap
    }

    /// The rate the last frame presented rests at: `None` for a game that
    /// isn't at rest.
    pub(crate) fn rest(&self) -> Option<u16> {
        self.rest
    }

    /// The last frame presented's cap for a window without focus: `None`
    /// with the focus, or with no such cap.
    pub(crate) fn background_cap(&self) -> Option<FrameCap> {
        self.background_cap
    }

    /// Reads the input and the system's events of a frame that doesn't run
    /// the game (the web's, while the browser checks the sounds; on Windows,
    /// while the picture is held) and keeps
    /// them, in order, for the next frame that does: macroquad forgets a frame's key
    /// presses and releases at its end. The system's events first, as
    /// `App` reads them, so the pads hear this frame's focus.
    #[cfg(any(windows, target_arch = "wasm32"))]
    pub(crate) fn hold_input(&mut self) {
        let (mut input, mut system) = (Vec::new(), Vec::new());
        self.system_events(&mut system);
        self.poll_input(&mut input);
        self.held.keep(input, system);
        self.held.keep_press(mouse_pressed());
    }

    /// Whether to show the last picture again at `now`, in seconds, and run
    /// nothing: Windows is taking a still of the screen
    /// ([`still`]).
    #[cfg(windows)]
    pub(crate) fn holds_picture(&mut self, now: f64) -> bool {
        let (keys, tool) = self.still.1.read(now, self.still.0);
        self.still.0.holds(now, keys, tool)
    }

    /// Readies what plays the loaded `game`: decodes its sounds (which takes
    /// frames on the web only for a file the browser wasn't asked about yet,
    /// `ask_sounds`) and starts watching for controllers
    /// with its stick thresholds.
    pub(crate) async fn start<G: GameData>(
        &mut self,
        game: &Game<G>,
        sounds: &Files<'static>,
        voice_dir: String,
    ) {
        let data = &game.ctx().game;
        let player = Player::load(
            self.sound.backend_mut(),
            data.audio_manifest().clone(),
            sounds,
            audio::platform_folder(sounds.music_dir),
            voice_dir,
        )
        .await;
        self.sound.set_player(player);
        self.sounds_waiting = self.sound.load_waiting(sounds, 0).await;
        self.pads = Some(PadInput::new(data.keymap_def().stick));
        self.started = true;
    }

    /// Plays voice clips from the folder `dir` from now on.
    pub(crate) fn set_voice_dir(&mut self, dir: &str) {
        self.sound.set_voice_dir(dir.to_owned());
    }

    /// Loads the sound files that have arrived since [`start`](Self::start),
    /// at most [`LATE_SOUNDS`] a call, which `run_app` makes once a frame:
    /// nothing once none is waited for, as where every file is there at the start.
    pub(crate) async fn load_waiting(&mut self, sounds: &Files<'static>) {
        if self.sounds_waiting > 0 {
            self.sounds_waiting = self.sound.load_waiting(sounds, LATE_SOUNDS).await;
        }
    }

    /// Asks the browser about every sound file the loaded `game` names that
    /// needs its word before a library reads it, all together. The answers
    /// take frames: [`sounds_pending`](Self::sounds_pending) until they are in.
    #[cfg(target_arch = "wasm32")]
    pub(crate) fn ask_sounds<G: GameData>(&mut self, game: &Game<G>, sounds: &Files<'_>) {
        let manifest = game.ctx().game.audio_manifest();
        let names = manifest.sounds.values().flat_map(|sound| &sound.files);
        let backend = self.sound.backend_mut();
        backend.ask_sounds(names.map(String::as_str), sounds);
    }

    /// Whether the browser still has a sound file of
    /// [`ask_sounds`](Self::ask_sounds) to answer about: asked once a frame.
    #[cfg(target_arch = "wasm32")]
    pub(crate) fn sounds_pending(&mut self, sounds: &Files<'_>) -> bool {
        self.sound.backend_mut().sounds_pending(sounds)
    }

    /// After `run_app`'s frame at `now`: the window is seen, and its record
    /// written once it has settled; the cursor is shown or hidden as the
    /// mouse, the window's mode and focus and the frame's hit areas say
    /// ([`IdleCursor`]), in the shape the frame asks for, set when it
    /// changes: on the web the same call sets the canvas's CSS cursor.
    /// Reading the mouse here is not input: nothing of it reaches the game.
    pub(crate) fn after_frame(&mut self, now: Millis) {
        #[cfg(not(target_arch = "wasm32"))]
        self.numbers.ran();
        if std::mem::take(&mut self.refresh_fullscreen) {
            set_fullscreen(true);
        }
        if let Some(record) = self.memory.see(now, window_size(), self.fullscreen) {
            self.write_window(record);
        }
        let seen = CursorSeen {
            now,
            mouse: Mouse {
                at: mouse_at(),
                pressed: self.held.take_press() || mouse_pressed(),
            },
            fullscreen: self.fullscreen,
            focused: self.focus.is_focused(),
            keep_shown: self.pointed.0.played,
        };
        if let Some(icon) = self.pointed.1.see(self.pointed.0.shape) {
            miniquad::window::set_mouse_cursor(icon);
        }
        if let Some(shown) = self.cursor.see(seen) {
            show_mouse(shown);
        }
    }

    /// As the game quits: the window's record, if it changed since it was
    /// last written.
    pub(crate) fn save_window(&mut self) {
        if let Some(record) = self.memory.at_quit() {
            self.write_window(record);
        }
    }

    /// Writes the window's `record` beside the game's storage.
    fn write_window(&self, record: Record) {
        if let Err(e) = self.storage_at.write_window(&record.to_text()) {
            log::warn!(target: "platform", "window: {e}");
        }
    }

    /// Makes the window fill the screen or not. On Windows, where miniquad
    /// leaves fullscreen at the screen's size at (0, 0), the window goes
    /// back to its windowed size and place.
    fn switch_fullscreen(&mut self, fullscreen: bool) {
        #[cfg(windows)]
        let picture = window_size();
        #[cfg(windows)]
        if fullscreen {
            self.place.entering(miniquad::window::get_window_position());
        }
        self.fullscreen = fullscreen;
        set_fullscreen(fullscreen);
        #[cfg(windows)]
        if !fullscreen {
            let (width, height) = self.memory.windowed();
            let (x, y) = self.place.leaving((width, height), picture);
            miniquad::window::set_window_size(width.cast_unsigned(), height.cast_unsigned());
            miniquad::window::set_window_position(x, y);
        }
    }

    /// Makes the textures of the pictures that changed again, from `look`.
    /// One that doesn't decode keeps its old texture, and its error shows.
    fn remake_pictures(&mut self, look: &Look<'_>) {
        let Some(renderer) = &mut self.renderer else {
            return;
        };
        if self.changed.is_empty() {
            return;
        }
        let files = self.files;
        let wanted = remakes(&self.changed, self.font_png, look.images);
        self.changed.clear();
        let formats = renderer.formats();
        let fresh = decode_each(
            &wanted,
            self.font_png,
            |path| pictures::read(files, path),
            |path, bytes| decode(formats, path, bytes),
            &mut self.picture_errors,
        );
        renderer.remake(fresh, look.font);
    }

    /// Draws a game frame with its look: the renderer is made the first
    /// time; if that fails the reason shows instead, until the font's
    /// picture changes.
    fn draw_game(
        &mut self,
        frame: &Frame<'_>,
        buffer: &GlyphBuffer,
        background: Rgb,
        look: Option<Look<'_>>,
    ) {
        if self.broken.is_some() {
            if self.changed.iter().any(|path| path == self.font_png) {
                self.broken = None;
            }
            self.changed.clear();
        }
        if let Some(look) = &look {
            self.remake_pictures(look);
        }
        if self.renderer.is_none() && self.broken.is_none() {
            let made = match look {
                Some(look) => {
                    let files = self.files;
                    let png = pictures::read(files, self.font_png).unwrap_or_default();
                    let read = move |path: &str| pictures::read(files, path);
                    Renderer::with_files(look.font.clone(), &png, background, read)
                }
                None => Err("the game gave no font and pictures to draw with".to_owned()),
            };
            match made {
                Ok(renderer) => self.renderer = Some(renderer),
                Err(e) => {
                    log::error!(target: "platform", "{e}");
                    self.broken = Some(e);
                }
            }
        }
        if let Some(broken) = &self.broken {
            Self::draw_errors(broken);
        } else if let Some(renderer) = &mut self.renderer {
            renderer.set_clear(background);
            renderer.set_scale(frame.scale);
            renderer.draw(buffer);
            self.pointer.1 = Some((buffer.spec(), frame.scale));
        }
    }

    /// Turns the IME on while a game frame's text box takes typed text
    /// and off otherwise, its window under the frame's text caret
    /// ([`Ime::frame`]), and off while the renderer shows its errors in
    /// the game's place. On Windows; elsewhere miniquad 0.4.11 does
    /// nothing with these calls.
    fn tell_ime(&mut self, frame: &Frame<'_>) {
        let caret = match frame.show {
            Show::Game { buffer, .. } if frame.typing => buffer.text_caret().map(|caret| {
                let window = (view::size(), screen_dpi_scale());
                caret_px(buffer.spec(), frame.scale, window, caret)
            }),
            _ => None,
        };
        // A game frame the renderer couldn't draw shows its errors: no box
        // is on screen to type in.
        let drawn = self.broken.is_none() && self.renderer.is_some();
        let typing = drawn && frame.typing && matches!(frame.show, Show::Game { .. });
        for call in self.ime.frame(typing, caret) {
            match call {
                ImeCall::Enable(on) => miniquad::window::set_ime_enabled(on),
                ImeCall::Position(x, y) => miniquad::window::set_ime_position(x, y),
            }
        }
    }

    /// Shows errors instead of the game (with macroquad's built-in font,
    /// since the game's may be what failed): asset errors, only reachable if
    /// a broken asset slipped past the game's tests, or a wrong command line.
    /// `App` logs a failed load, and [`draw_game`](Self::draw_game) a
    /// renderer that can't start.
    fn draw_errors(text: &str) {
        view::clear(BLACK);
        let mut y = 40.0;
        for line in crate::wrap(text, crate::ERROR_WIDTH).lines() {
            draw_text(line, 20.0, y, 22.0, RED);
            y += 24.0;
        }
    }

    /// Shows the errors of hot reloads that failed over the top of the
    /// frame, whatever the debug view shows: the debug overlay, in
    /// macroquad's built-in font, since the game's may be what failed.
    fn draw_reload_errors(errors: &[String]) {
        let glyph = measure_text("M", None, 22, 1.0).width.max(1.0);
        // The window's width in characters: a few, whatever the window is.
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let width = ((view::size().0 - 24.0) / glyph).max(20.0) as usize;
        let text = crate::wrap(&errors.join("\n"), width);
        let lines = text.lines().count();
        #[allow(clippy::cast_precision_loss)] // A few lines of text.
        let height = lines as f32 * 24.0 + 12.0;
        draw_rectangle(0.0, 0.0, view::size().0, height, BLACK);
        let mut y = 24.0;
        for line in text.lines() {
            draw_text(line, 12.0, y, 22.0, RED);
            y += 24.0;
        }
    }

    /// Draws the loading card: its line in macroquad's built-in font, or its
    /// picture placed as the game's frame is (`scale`), centred; and under
    /// it the load's `count` as a bar, in the card's ink ([`card_bar`]).
    fn draw_card(
        &mut self,
        card: &shuyi_platform::Card,
        count: Option<(u32, u32)>,
        scale: ScaleMode,
    ) {
        view::clear(color(card.background()));
        let below = self.draw_card_face(card, scale);
        if let Some(count) = count {
            let bar = card_bar(view::size(), below, count);
            let ink = color(card.ink());
            let (track, filled) = (bar.track, bar.filled);
            draw_rectangle_lines(track.x, track.y, track.w, track.h, 2.0, ink);
            draw_rectangle(filled.x, filled.y, filled.w, filled.h, ink);
        }
    }

    /// Draws the card's line or picture: the window's row just under it.
    fn draw_card_face(&mut self, card: &shuyi_platform::Card, scale: ScaleMode) -> f32 {
        let (width, height) = view::size();
        let middle = height / 2.0;
        match card {
            shuyi_platform::Card::Text { line, ink, .. } => {
                let size = text_size();
                let measured = measure_text(line, None, size, 1.0);
                let x = (width - measured.width) / 2.0;
                let y = f32::midpoint(height, measured.offset_y);
                draw_text(line, x, y, f32::from(size), color(*ink));
                y - measured.offset_y + measured.height
            }
            shuyi_platform::Card::Picture { path, .. } => {
                if self.card_picture.as_ref().is_none_or(|(p, _)| p != path) {
                    let texture = pictures::read(self.files, path)
                        .ok_or_else(|| "not among the game's files".to_owned())
                        .and_then(|bytes| upload(&Formats::standard(), path, &bytes));
                    if let Err(e) = &texture {
                        log::warn!(target: "assets", "loading card: {path}: {e}");
                    }
                    self.card_picture = Some((path.clone(), texture.ok()));
                }
                match &self.card_picture {
                    Some((_, Some(texture))) => {
                        draw_centred(texture, scale, &mut self.card_stretch)
                    }
                    _ => middle,
                }
            }
            _ => middle,
        }
    }
}

/// The share of the window's width a loading card's bar spans.
const BAR_SHARE: f32 = 0.5;

/// A loading card's bar: the whole of it, outlined, and its filled part.
#[derive(Debug, Clone, Copy, PartialEq)]
struct CardBar {
    track: Rect,
    filled: Rect,
}

/// The bar a loading card shows for its load's count, `done` of `of`, in a
/// `window` of that width and height: a fixed share of the window's width
/// ([`BAR_SHARE`]), centred, a little `below` the card's line or picture
/// and within the window, its filled part `done ÷ of` of that from the
/// left (none for a load of no units, never past its end).
fn card_bar(window: (f32, f32), below: f32, (done, of): (u32, u32)) -> CardBar {
    let (width, height) = window;
    let thick = (height / 60.0).clamp(4.0, 16.0);
    let length = (width * BAR_SHARE).floor();
    let x = ((width - length) / 2.0).floor();
    let y = (below + 2.0 * thick).min(height - 2.0 * thick).floor();
    // Whole units of a load, far below 2^24, are exact as f32.
    #[allow(clippy::cast_precision_loss)]
    let share = if of == 0 {
        0.0
    } else {
        done.min(of) as f32 / of as f32
    };
    CardBar {
        track: Rect::new(x, y, length, thick),
        filled: Rect::new(x, y, (length * share).round(), thick),
    }
}

/// The card's text size: a twelfth of the window's height, within reason.
fn text_size() -> u16 {
    let size = (view::size().1 / 12.0).clamp(16.0, 64.0);
    // Between 16 and 64, so it fits.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let size = size as u16;
    size
}

/// Draws `texture` centred, placed as `scale` places a frame of its size
/// in the window's physical pixels ([`place`]): at a whole scale straight
/// in, at a fraction through `stretch`, as the game's frame is drawn. The
/// window's row just under it, in logical pixels.
#[allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)]
fn draw_centred(texture: &Texture2D, scale: ScaleMode, stretch: &mut Stretch) -> f32 {
    let dpi = screen_dpi_scale();
    // A texture's sides are whole pixels.
    let picture = (texture.width() as u32, texture.height() as u32);
    let placed = place(scale, picture, physical(view::size(), dpi));
    let size = |px: u32| px as f32 / dpi;
    if placed.is_whole(picture) {
        let params = DrawTextureParams {
            dest_size: Some(vec2(size(placed.w), size(placed.h))),
            ..Default::default()
        };
        draw_texture_ex(
            texture,
            placed.x as f32 / dpi,
            placed.y as f32 / dpi,
            WHITE,
            params,
        );
    } else {
        stretch.draw(picture, placed, dpi, BLACK, |_| {
            let s = placed.draw_scale as f32;
            let params = DrawTextureParams {
                dest_size: Some(vec2(texture.width() * s, texture.height() * s)),
                ..Default::default()
            };
            draw_texture_ex(texture, 0.0, 0.0, WHITE, params);
        });
    }
    (placed.y as f32 + placed.h as f32) / dpi
}

/// `x` window pixels as a whole number.
fn pixels(x: f32) -> u32 {
    // A window's size is positive and far below 2^32.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let pixels = x.max(0.0).round() as u32;
    pixels
}

/// The window's size in the units its record keeps, those miniquad opens a
/// window at: points on macOS, device pixels elsewhere. On Windows, the
/// client area as the system says, which miniquad's own size rounds down
/// on a scaled display ([`win32`](crate::window::win32)).
fn window_size() -> (i32, i32) {
    #[cfg(windows)]
    if let Some(size) = crate::window::win32::client_size() {
        return size;
    }
    let (width, height) = if cfg!(target_os = "macos") {
        view::size()
    } else {
        view::pixels()
    };
    let side = |x: f32| i32::try_from(pixels(x)).unwrap_or(i32::MAX);
    (side(width), side(height))
}

/// The mouse's position over the window, in whole pixels.
fn mouse_at() -> (i32, i32) {
    let (x, y) = mouse_position();
    // A position over a window is far within an i32.
    #[allow(clippy::cast_possible_truncation)]
    let whole = |v: f32| v.round() as i32;
    (whole(x), whole(y))
}

/// Whether a mouse button was pressed this frame.
fn mouse_pressed() -> bool {
    [MouseButton::Left, MouseButton::Right, MouseButton::Middle]
        .into_iter()
        .any(is_mouse_button_pressed)
}

impl Platform for Macroquad {
    fn display(&self) -> DisplayInfo {
        let dpi = screen_dpi_scale();
        let (width, height) = view::size();
        DisplayInfo::new(pixels(width * dpi), pixels(height * dpi))
    }

    fn present(&mut self, frame: &Frame<'_>) {
        self.frame_cap = (frame.frame_cap, frame.frame_cap_serial);
        self.rest = frame.rest;
        self.background_cap = frame.background_cap;
        self.pointed.0 = Pointed::of(frame);
        if let Some(wanted) = wanted_fullscreen(frame)
            && wanted != self.fullscreen
        {
            self.switch_fullscreen(wanted);
        }
        #[cfg(windows)]
        self.composed.keep();
        view::set_window_camera();
        match frame.show {
            Show::Card(card) => self.draw_card(card, frame.loading, frame.scale),
            Show::Errors(text) => Self::draw_errors(text),
            Show::Game {
                buffer,
                background,
                look,
                ..
            } => self.draw_game(frame, buffer, background, look),
            _ => view::clear(BLACK),
        }
        self.tell_ime(frame);
        if !self.picture_errors.is_empty() {
            let mut errors = frame.reload_errors.to_vec();
            errors.extend(self.picture_errors.lines());
            Self::draw_reload_errors(&errors);
        } else if !frame.reload_errors.is_empty() {
            Self::draw_reload_errors(frame.reload_errors);
        }
        #[cfg(not(target_arch = "wasm32"))]
        self.numbers
            .show(crate::pacing::seconds(), self.focus.is_focused());
    }

    fn poll_input(&mut self, out: &mut Vec<RawInputEvent>) {
        let (reader, drawn) = &mut self.pointer;
        let (stream, pads, focused) = (&mut self.stream, &mut self.pads, self.focus.is_focused());
        self.held.take_input(out, reader, |reader| {
            let reading = reader.read(focused);
            let mut events = stream.poll(reader, *drawn, &reading);
            if let Some(pads) = pads {
                let at = keys::before_the_first_press(&events);
                events.splice(at..at, pads.poll(focused));
            }
            events
        });
        #[cfg(feature = "link")]
        out.append(&mut self.link_input);
    }

    fn system_events(&mut self, out: &mut Vec<SystemEvent>) {
        self.held.take_system(out);
        let start = out.len();
        self.focus.events(out);
        #[cfg(target_arch = "wasm32")]
        crate::lifecycle::events(out);
        if keys::fullscreen_shortcut() {
            out.push(SystemEvent::ToggleFullscreen);
        }
        out.extend(drops::poll());
        #[cfg(target_arch = "wasm32")]
        out.extend(self.player_files.poll());
        if is_quit_requested() {
            out.push(SystemEvent::QuitRequested);
        }
        if cfg!(debug_assertions) {
            for event in &out[start..] {
                log::info!(target: "platform", "system event: {event:?}");
            }
        }
    }

    fn storage(&mut self) -> Box<dyn Storage> {
        let mut storage = self.storage_at.open();
        if cfg!(debug_assertions) {
            storage::smoke_check(&mut *storage);
        }
        storage
    }

    fn audio(&mut self) -> &mut dyn shuyi_platform::Audio {
        &mut self.sound
    }

    fn text_input(&mut self) -> Option<&mut dyn TextInput> {
        self.text_input
            .as_deref_mut()
            .map(|t| t as &mut dyn TextInput)
    }

    fn facts(&self) -> PlatformFacts {
        self.facts.clone()
    }

    /// A file in the exports folder on a desktop, a download on the web.
    fn offer_file(&mut self, name: &str, text: &str) -> Option<Offered> {
        Some(self.player_files.offer(name, text))
    }

    /// The browser's file picker, answered in a later frame. A desktop
    /// keeps the default, refused: the player drops the file instead.
    #[cfg(target_arch = "wasm32")]
    fn ask_for_file(&mut self, accept: &[String]) -> Option<ChosenFile> {
        self.player_files.ask(accept)
    }

    /// The system's file manager on a desktop; the web has no folders.
    fn open_folder(&mut self, folder: Folder) -> Result<(), String> {
        self.player_files.open(folder)
    }

    fn clock(&self) -> Option<PerfClock> {
        Some(PerfClock::Real(now_us))
    }

    /// The system's own time, `Date.now()` on the web.
    fn wall_time(&mut self) -> Option<WallTime> {
        Some(WallTime(crate::sessions::unix_ms()))
    }

    /// What the system's time moved past the frame clock. The web needs
    /// none: its frame clock is `Date.now()`, which goes on in a sleep.
    #[cfg(not(target_arch = "wasm32"))]
    fn time_slept(&mut self) -> Duration {
        let system = Duration::from_millis(crate::sessions::unix_ms());
        self.asleep.slept(Clocks {
            system,
            frames: Duration::try_from_secs_f64(crate::pacing::seconds()).unwrap_or(Duration::ZERO),
        })
    }

    /// The global heap counter's reading (`shuyi_alloc_count::global`):
    /// `None` in a release build, or one built with `--cfg
    /// shuyi_no_heap_count`.
    fn memory(&mut self) -> Option<MemoryReading> {
        let counts = global::reading()?;
        let heap = HeapCounts::new(counts.live_bytes)
            .with_peak_bytes(counts.peak_bytes)
            .with_allocs(counts.allocs);
        Some(MemoryReading::new(heap))
    }

    /// The global heap counter's tags, in a build that counts the heap.
    fn memory_scopes(&self) -> Option<MemoryScopes> {
        memory_scopes()
    }

    /// The global heap counter's rows by tag, in a build that counts the
    /// heap.
    fn heap_snapshot(&mut self) -> Option<HeapSnapshot> {
        heap_snapshot()
    }

    /// Whether the game read a folder to be watched in every build
    /// (`read_watched_folder`).
    #[cfg(not(target_arch = "wasm32"))]
    fn watches_files(&self) -> bool {
        crate::watch::watches_always()
    }

    /// The files of the disk layers that changed, their new bytes in their
    /// layers: looked at once a second.
    #[cfg(not(target_arch = "wasm32"))]
    fn changed_files(&mut self, out: &mut Vec<String>) {
        self.poller.take_read();
        let clock = || Millis::from_secs_f64(crate::pacing::seconds());
        let before = out.len();
        self.poller.poll(clock, &RealDisk, out);
        self.changed.extend_from_slice(&out[before..]);
    }
}

/// The global heap counter's snapshot (`shuyi_platform::heap::snapshot`),
/// in a build that counts the heap.
pub(crate) fn heap_snapshot() -> Option<HeapSnapshot> {
    let (counts, rows) = (global::reading()?, global::rows()?);
    Some(heap::snapshot(counts, &rows, tags::overflowed()))
}

/// The global heap counter's memory tags (`shuyi_alloc_count::tags`), in
/// a build that counts the heap (ADR-0046 §6).
pub(crate) fn memory_scopes() -> Option<MemoryScopes> {
    global::COUNTING.then(|| MemoryScopes::new(tags::tag, tags::enter, tags::leave))
}

/// In a build that counts the heap, tags what each asset decode allocates
/// with its kind ([`TagClass::Asset`]): called when the backend starts,
/// before the game's load. Another watch set first stays.
pub(crate) fn tag_decodes() {
    if global::COUNTING {
        let _ = watch_decodes(DecodeWatch::new(decode_before, decode_after));
    }
}

/// Enters the tag of the asset kind `kind`: the token is the tag before.
fn decode_before(kind: &'static str) -> u32 {
    u32::from(tags::enter(tags::tag(TagClass::Asset as u8, kind)))
}

/// Leaves the tag [`decode_before`] entered.
fn decode_after(token: u32, _: &Decoded<'_>) {
    tags::leave(u16::try_from(token).unwrap_or(tags::OTHER));
}

/// Microseconds on the loop's one clock (`pacing::seconds`, the same one
/// the pacer and `App::frame`'s time read): `App` measures frames with it
/// in debug builds (ADR-0046).
fn now_us() -> u64 {
    let since = core::time::Duration::try_from_secs_f64(crate::pacing::seconds());
    since.map_or(0, |d| u64::try_from(d.as_micros()).unwrap_or(u64::MAX))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cards_bar_is_as_long_as_its_count_says() {
        let bar = card_bar((800.0, 600.0), 330.0, (1, 4));
        assert_eq!(bar.track, Rect::new(200.0, 350.0, 400.0, 10.0));
        assert_eq!(bar.filled, Rect::new(200.0, 350.0, 100.0, 10.0));
        let full = card_bar((800.0, 600.0), 330.0, (4, 4));
        assert_eq!(full.filled, full.track);
        let past = card_bar((800.0, 600.0), 330.0, (9, 4));
        assert_eq!(past.filled, past.track, "never past its end");
        let none = card_bar((800.0, 600.0), 330.0, (3, 0));
        assert_eq!(none.filled.w, 0.0, "a load of no units");
        let thirds = card_bar((800.0, 600.0), 330.0, (1, 3));
        assert_eq!(thirds.filled.w, 133.0);
    }

    #[test]
    fn a_cards_bar_stays_in_the_window_under_a_picture_that_fills_it() {
        let bar = card_bar((320.0, 240.0), 240.0, (1, 2));
        assert_eq!(bar.track, Rect::new(80.0, 232.0, 160.0, 4.0));
        assert_eq!(bar.filled.w, 80.0);
    }

    #[test]
    fn the_perf_clock_never_goes_back() {
        let a = now_us();
        let b = now_us();
        assert!(a <= b, "{a} then {b}");
    }

    #[test]
    fn the_perf_clock_is_the_pacers_clock() {
        let a = crate::pacing::seconds();
        let u = now_us();
        let b = crate::pacing::seconds();
        let micros =
            |secs: f64| u64::try_from(core::time::Duration::from_secs_f64(secs).as_micros());
        assert!(micros(a).unwrap() <= u, "{a} {u}");
        assert!(u <= micros(b).unwrap(), "{u} {b}");
    }

    #[test]
    fn a_build_that_counts_the_heap_has_memory_tags() {
        assert_eq!(memory_scopes().is_some(), global::COUNTING);
    }

    /// Other test threads allocate too: only what holds whatever they do.
    #[test]
    fn a_build_that_counts_the_heap_takes_snapshots_by_tag() {
        let snapshot = heap_snapshot();
        assert_eq!(snapshot.is_some(), global::COUNTING);
        let Some(snapshot) = snapshot else {
            return;
        };
        assert!(snapshot.live_bytes > 0, "{snapshot:?}");
        assert!(
            snapshot.tags.iter().any(|r| r.name == "other"),
            "{snapshot:?}"
        );
        assert_eq!(snapshot.frame, 0);
    }

    /// What a decode allocates counts under its kind's tag, in a build
    /// that counts: a kind of this test's own, so no other thread adds to
    /// it.
    #[test]
    fn a_decode_counts_under_its_kind() {
        let Some(_) = memory_scopes() else {
            return;
        };
        let start = tags::current();
        let token = decode_before("backend-test kind");
        let block = vec![1u8; 4096];
        decode_after(token, &Decoded::new("backend-test kind", "a.png", 9, true));
        assert_eq!(tags::current(), start);
        let rows = global::rows().unwrap_or_default();
        let row = rows.iter().find(|r| r.name == "backend-test kind").unwrap();
        assert_eq!(row.class, TagClass::Asset as u8);
        assert_eq!(row.live_bytes, 4096);
        drop(block);
    }

    #[test]
    fn the_decode_watch_is_set_once_where_the_heap_is_counted() {
        tag_decodes();
        tag_decodes();
        let other = DecodeWatch::new(|_| 0, |_, _| {});
        assert_eq!(watch_decodes(other).is_err(), global::COUNTING);
    }

    #[test]
    fn other_is_the_counters_class_for_other_and_overflow() {
        assert_eq!(TagClass::Other as u8, tags::OTHER_CLASS);
        assert_eq!(TagClass::from_u8(tags::OTHER_CLASS), Some(TagClass::Other));
    }
}
