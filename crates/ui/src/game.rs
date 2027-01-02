//! [`Game`]: a whole game's UI behind one call per frame. The platform
//! feeds it raw key and controller-button events and the frame time and
//! shows the buffer it returns; a test drives it the same way without a
//! window.
//!
//! The game gives the screen it starts on and its [`GameHooks`]: the
//! screen the first key opens while no layout is chosen (a layout picker),
//! and the debug menu. Modules from outside the default engine join it
//! with [`Game::with_module`] ([`crate::module`]).

use crate::prelude::*;
use alloc::borrow::Cow;
use alloc::collections::BTreeSet;
use core::any::Any;
use core::fmt;

use shuyi_core::{Away, StateHash};

use shuyi_assets::audio::AudioManifest;
use shuyi_assets::dialogue::LineId;
use shuyi_assets::keymap::{ActionSet, Button, Chord, Key, UiAction};

use crate::audio::{
    AudioConfig, AudioRequest, DuckState, Gain, Gains, GroupGains, MusicClock, MusicCommand,
    MusicState, OUTSIDE_THE_STACK, SoundGroups,
};
use crate::ctx::{Ctx, GameData, IdleMotion, KeyPrompt, Keyboard};
use crate::debug;
use crate::debug::gizmo::{Gizmo, GizmoRole, Gizmos, READOUT};
use crate::ease::millis;
use crate::frame::EngineColor;
use crate::frame::console::{ConsoleSpec, ScaleMode, expand};
use crate::frame::glyph_buffer::{Backdrop, Cell, GlyphBuffer, Rect};
use crate::frame::key_cap::KeyCaps;
use crate::frame::transition::{TransitionLook, compose, progress};
use crate::frame_cap::{FrameCap, Pacing};
use crate::input::crank::{Crank, Notches, only_on_the_crank};
use crate::input::frame_seconds;
use crate::input::pad::{PadId, PadKind, PadState, Pads};
use crate::input::pointer::{ActionBits, CursorShape, Pointer, PointerInput, PointerTiming};
use crate::input::state::seconds_to_micros;
use crate::input::state::{Device, InputState};
use crate::log::{LogCategory, LogLevel};
use crate::module::{self, Hook, Install, InstalledModule, Module, ModuleError};
use crate::perf::{self, TagClass};
use crate::platform_facts::ScreenColor;
use crate::screen::{FrameInput, Screen, ScreenStack, Transition};
use effects::{Effects, Rules};
use pads::PadMerge;
use shuyi_assets::font::{CellWidths, FontId};

/// A keyboard, controller or pointer event as the platform reports it.
/// A pointer's events are in console pixels of the frame last shown, in
/// integers, so a record of them plays back exactly (ADR-0134).
///
/// A set that grows (ADR-0039, kind 6): a `match` on it has a `_` arm.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum RawInputEvent {
    /// A key went down, with the Shift state at the time: a mouse button
    /// other than the primary, and a modifier alone, are keys too, never
    /// shifted (ADR-0213).
    Down(Chord),
    /// A key went up.
    Up(Key),
    /// A character was typed (the platform's text input: the keyboard's own
    /// layout and Shift applied), for text boxes such as a name. Comes with
    /// the key's own `Down`.
    Text(#[serde(with = "one_char")] char),
    /// A controller button went down on a pad of this kind: its binding
    /// position, the kind, and the pad ([`Pads::update`]). A record or a
    /// file that leaves the pad out means pad 0.
    PadDown(Button, PadKind, #[serde(default)] PadId),
    /// A controller button went up on this pad. A record or a file that
    /// leaves the pad out means pad 0.
    PadUp(Button, #[serde(default)] PadId),
    /// This pad was unplugged, or is no longer heard (a desktop window
    /// without focus hears no pad): it comes after the pad's releases
    /// ([`Pads::update`]), and lets go of anything it still held.
    PadRemoved(PadId),
    /// The pointer (a mouse, or a finger on a touch screen) is at `(x, y)`
    /// in console pixels of the frame last shown, (0, 0) its top-left.
    PointerMoved {
        /// Pixels from the frame's left edge.
        x: i32,
        /// Pixels from the frame's top edge.
        y: i32,
    },
    /// The pointer left the frame (into the letterbox), or a finger
    /// lifted: it is nowhere until it moves again.
    PointerLeft,
    /// The primary button went down where the pointer is: the left mouse
    /// button, or a touch.
    PointerDown,
    /// The primary button went up.
    PointerUp,
    /// The wheel turned this many whole notches, positive away from the
    /// player.
    Wheel(i32),
    /// The wheel turned this many whole notches sideways (a tilted wheel,
    /// a trackpad's sideways swipe), positive to the right. A record made
    /// before it has none, and plays as it did.
    WheelX(i32),
}

/// A typed character in a file, as a string of one character: RON escapes a
/// string, and writes a `char` as it is, so a typed line break would break the
/// line it is written on.
mod one_char {
    use serde::de::Error;
    use serde::{Deserialize, Deserializer, Serializer};

    use crate::prelude::*;

    /// Serde hands it a reference, whatever a `char`'s size.
    pub fn serialize<C: Copy + Into<char>, S: Serializer>(
        c: &C,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        serializer.serialize_str((*c).into().encode_utf8(&mut [0; 4]))
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<char, D::Error> {
        let text = String::deserialize(deserializer)?;
        let mut chars = text.chars();
        match (chars.next(), chars.next()) {
            (Some(c), None) => Ok(c),
            _ => Err(D::Error::custom("expected one character")),
        }
    }
}

impl RawInputEvent {
    /// This frame's controller events: what [`Pads::update`] reports for
    /// the pads `connected` now, each with its pad's id: every pad's
    /// releases, then the removed pads, then every pad's presses, each
    /// press with its pad's kind.
    pub fn from_pads(pads: &mut Pads, connected: &[(PadId, PadKind, PadState)]) -> Vec<Self> {
        pads.update(connected)
    }

    /// This frame's crank events: the crank turned `degrees` since the
    /// last frame (forwards positive), on the pad `pad` of `kind`; `docked`
    /// if it is folded away (then nothing, and a part notch is forgotten).
    /// Each notch is a press and a release of [`Button::CrankBack`] or
    /// [`Button::CrankForward`] ([`Crank`]). A front end with one pad
    /// passes pad 0.
    pub fn from_crank(
        crank: &mut Crank,
        degrees: f32,
        docked: bool,
        kind: PadKind,
        pad: PadId,
    ) -> Vec<Self> {
        if docked {
            crank.dock();
            return Vec::new();
        }
        Self::crank_notches(crank.turn(degrees), kind, pad)
    }

    /// [`from_crank`](Self::from_crank) of a turn in whole `steps`
    /// ([`Crank::turn_steps`]): what a backend that reads a float hands on
    /// from its boundary.
    pub fn from_crank_steps(
        crank: &mut Crank,
        steps: i32,
        docked: bool,
        kind: PadKind,
        pad: PadId,
    ) -> Vec<Self> {
        if docked {
            crank.dock();
            return Vec::new();
        }
        Self::crank_notches(crank.turn_steps(steps), kind, pad)
    }

    /// A press and a release on `pad` for each of `notches`.
    fn crank_notches(notches: Notches, kind: PadKind, pad: PadId) -> Vec<Self> {
        let Some((button, times)) = Crank::presses(notches) else {
            return Vec::new();
        };
        (0..times)
            .flat_map(|_| [Self::PadDown(button, kind, pad), Self::PadUp(button, pad)])
            .collect()
    }
}

/// The result of one frame. `V` is the game's voice clip variant. Only
/// [`Game::frame`] builds one, so a field may come without breaking a game
/// (ADR-0039).
#[derive(Debug, Clone, Copy)]
#[non_exhaustive]
pub struct FrameOutput<'a, V> {
    /// What to show.
    pub buffer: &'a GlyphBuffer,
    /// Whether the game has asked to quit (it then ignores further input).
    pub quit: bool,
    /// Every audio request screens made this frame, in order. The platform
    /// plays the sounds; the music requests are already turned into
    /// [`music`].
    ///
    /// [`music`]: Self::music
    pub audio: &'a [AudioRequest<V>],
    /// What to do to the music this frame.
    pub music: &'a [MusicCommand],
    /// What every sound, track and voice clip plays at, from the player's
    /// volumes and the sound groups (ADR-0091): the platform multiplies
    /// each cue's own volume by its gain, also for one already playing.
    pub gains: Gains<'a>,
    /// Whether the game should fill the screen (the Fullscreen setting);
    /// the platform switches when this changes.
    pub fullscreen: bool,
    /// The most frames a second to show (the player's frame cap): the
    /// platform paces its frames to it from the next.
    pub frame_cap: FrameCap,
    /// The serial of the cap's latest change ([`Ctx::frame_cap_serial`]):
    /// the platform reports it back once it has applied the cap
    /// ([`Game::set_pacing`]).
    pub frame_cap_serial: u32,
    /// Whether a text box took typed text this frame
    /// ([`Ctx::takes_text`]): a platform with an input method (IME) turns
    /// it on only while this holds, so the game's letter keys reach it in
    /// play. A frame that didn't update its screens (held or skipped by
    /// the pace) keeps the last one's, unless a restart replaced them.
    pub typing: bool,
    /// The shape the system's cursor takes over this frame
    /// ([`Game::cursor`]).
    pub cursor: CursorShape,
}

/// A screen the engine opens for the game, by name.
#[non_exhaustive]
pub struct ScreenHook<G: GameData> {
    /// The screen's [`name`](Screen::name).
    pub name: &'static str,
    /// Makes the screen.
    pub open: fn(&Ctx<G>) -> Box<dyn Screen<G>>,
}

impl<G: GameData> ScreenHook<G> {
    /// The screen named `name`, made by `open`.
    pub const fn new(name: &'static str, open: fn(&Ctx<G>) -> Box<dyn Screen<G>>) -> Self {
        Self { name, open }
    }
}

impl<G: GameData> Clone for ScreenHook<G> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<G: GameData> Copy for ScreenHook<G> {}

// check-text: not player text (debug output)
impl<G: GameData> fmt::Debug for ScreenHook<G> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "ScreenHook({})", self.name)
    }
}

/// Where the game has a say in the frame loop. [`Default`] has none.
#[derive(Debug)]
#[non_exhaustive]
pub struct GameHooks<G: GameData> {
    /// What the first key press opens while no layout is chosen, on a
    /// platform with a keyboard (a layout picker): it opens over whatever
    /// shows, and the key does nothing else. Never while a screen of its
    /// name is open.
    pub first_key: Option<ScreenHook<G>>,
    /// What the Debug action ([`UiAction::Debug`]) opens with debug tools
    /// on ([`Ctx::debug_tools`]), unless the top screen is one of
    /// [`debug_screens`](Self::debug_screens).
    pub debug: Option<ScreenHook<G>>,
    /// The debug tools' screens, over which the Debug action does nothing.
    pub debug_screens: &'static [&'static str],
}

impl<G: GameData> Default for GameHooks<G> {
    fn default() -> Self {
        Self {
            first_key: None,
            debug: None,
            debug_screens: &[],
        }
    }
}

/// Owns the screens, input state, shared context and the console buffer.
pub struct Game<G: GameData> {
    stack: ScreenStack<G>,
    input: InputState<G::Action>,
    /// The buttons each pad holds, merged before `input` hears them.
    pads: PadMerge,
    /// Where the pointer is and what its press began on.
    pointer: Pointer,
    /// The keys down, bound or not, as this game heard them go down.
    keys_down: KeysDown,
    ctx: Ctx<G>,
    hooks: GameHooks<G>,
    buffer: GlyphBuffer,
    /// The console the game started on, before the player's text size: the
    /// smallest it is shown on.
    own_console: ConsoleSpec,
    /// That console grown to the window ([`GameData::aspect`]), before the
    /// player's text size.
    grown_console: ConsoleSpec,
    /// The text size the buffer has, and the screen it was worked out for:
    /// what [`sync_text_size`](Self::sync_text_size) compares.
    text_size: (u8, ScreenColor),
    quit: bool,
    music: MusicState,
    /// The ducking rules' multipliers (ADR-0099), stepped every frame.
    duck: DuckState,
    /// This frame's audio requests and music commands.
    audio_out: Vec<AudioRequest<G::Voice>>,
    music_out: Vec<MusicCommand>,
    /// Each sound group's gain, from the player's volumes: worked out
    /// every frame.
    gains: GroupGains,
    /// The fixed simulation steps due in the next frame
    /// ([`set_ticks`](Self::set_ticks)).
    ticks: u32,
    /// Whether the game came back from a suspend before the next frame
    /// ([`set_resumed`](Self::set_resumed)).
    resumed: bool,
    /// The time missed that no screen has been told
    /// ([`set_away`](Self::set_away)).
    away: Option<Away>,
    /// The installed modules, and what each declared, in install order.
    modules: Vec<Box<dyn Module<G>>>,
    installed: Vec<InstalledModule>,
    /// The input events of the frames slow motion skipped since its last
    /// update, in order: the next update applies them (ADR-0153).
    slow_events: Vec<RawInputEvent>,
    /// Whether the debug pause holds the sounds started with a handle.
    sounds_held: bool,
    /// The screen transition look playing, if one is (ADR-0230).
    look: Option<Playing>,
    /// The screens' drawing of the last frame, without what is drawn over
    /// them: kept only while idle motion is on and something draws over
    /// the screens ([`keeps_stack_frame`](Self::keeps_stack_frame)), else
    /// the frame itself is that drawing.
    stack_frame: Option<GlyphBuffer>,
    /// The frame's shake playing and flash showing ([`Ctx::shake`],
    /// [`Ctx::flash`]).
    effects: Effects,
    /// The frame rate line's number while the player has it on: when it
    /// was taken ([`Ctx::clock_ms`]) and the frames a second.
    frame_rate: Option<(u64, u16)>,
    /// The characters no font could draw in a text run, each with the
    /// run's font: those a debug build has logged
    /// ([`log_missing`](Self::log_missing)).
    missing: BTreeSet<(FontId, char)>,
}

/// How long the frame rate line keeps a number before it takes the next.
const FRAME_RATE_MS: u64 = 1000;

/// A screen transition look playing: the look, the frame shown before it
/// (the screens' drawing alone), and the clock's milliseconds when it
/// started ([`Ctx::clock_ms`]).
struct Playing {
    look: TransitionLook,
    from: GlyphBuffer,
    start_ms: u64,
}

impl Playing {
    /// How far it is at `now_ms`, in thousandths.
    fn progress(&self, now_ms: u64) -> u16 {
        let elapsed = u32::try_from(now_ms.saturating_sub(self.start_ms)).unwrap_or(u32::MAX);
        progress(elapsed, self.look.ms())
    }
}

/// The frame time of a step of the paused game (ADR-0153): a frame at 60
/// frames a second, whatever the platform's.
pub const STEP_DT: f32 = 1.0 / 60.0;

/// What the debug pause and slow motion make of a frame (ADR-0153).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Pace {
    /// An ordinary update: the frame's time and steps.
    Run,
    /// The game is paused: no screen of the game updates, and the input
    /// is dropped, but the debug actions'.
    Held,
    /// One update of the paused game, of [`STEP_DT`] and one fixed step.
    Step,
    /// Slow motion runs no update in this frame: its input waits for the
    /// next one.
    Skip,
}

impl<G: GameData> Game<G> {
    /// A game showing `root`, with the game's `hooks`.
    pub fn new(ctx: Ctx<G>, root: Box<dyn Screen<G>>, hooks: GameHooks<G>) -> Self {
        Self::with_stack(ctx, ScreenStack::new(root), hooks)
    }

    /// A game showing the screens of `stack`, with the game's `hooks`,
    /// already drawn. Music switches as the audio manifest's default switch
    /// says ([`AudioManifest::music_switch`]), the sound groups are the
    /// game's as it is now ([`Ctx::sound_groups`]), and a voice lowers the
    /// groups its ducking rules say ([`AudioManifest::ducks`]).
    pub fn with_stack(mut ctx: Ctx<G>, stack: ScreenStack<G>, hooks: GameHooks<G>) -> Self {
        let input = InputState::new(ctx.keymap.clone()).starting_on(ctx.device);
        let blank = ctx.game.blank_cell(&ctx.palette);
        let switch = ctx.game.audio_manifest().music_switch();
        let duck = DuckState::new(&ctx.game.audio_manifest().ducks);
        ctx.sound_groups = SoundGroups::new(&ctx.game.audio_config(), ctx.game.audio_manifest());
        let gains = GroupGains::of(&ctx.sound_groups, &ctx.settings().volumes);
        let own_console = ctx.console;
        ctx.use_text_size(own_console);
        let mut game = Self {
            stack,
            input,
            pads: PadMerge::default(),
            pointer: Pointer::default(),
            keys_down: KeysDown::default(),
            buffer: GlyphBuffer::with_spec(ctx.console, blank)
                .with_glyph_scale(ctx.glyph_scale())
                .with_widths(ctx.widths().clone()),
            own_console,
            grown_console: own_console,
            text_size: (ctx.settings().text_size, ctx.platform.screen),
            ctx,
            hooks,
            quit: false,
            music: MusicState::with_switch(switch),
            duck,
            audio_out: Vec::new(),
            music_out: Vec::new(),
            gains,
            ticks: 0,
            resumed: false,
            away: None,
            modules: Vec::new(),
            installed: Vec::new(),
            slow_events: Vec::new(),
            sounds_held: false,
            look: None,
            stack_frame: None,
            effects: Effects::default(),
            frame_rate: None,
            missing: BTreeSet::new(),
        };
        game.stack.own_top(&mut game.ctx);
        game.redraw();
        game
    }

    /// The same game with `module` installed after those it has: its
    /// [`install`](Module::install) runs, and the frame is drawn again
    /// with what it draws. Refused for a name already installed or a state
    /// another module put on the context.
    pub fn with_module(self, module: impl Module<G>) -> Result<Self, ModuleError> {
        self.with_modules([Box::new(module) as Box<dyn Module<G>>])
    }

    /// The same game with `modules` installed in order, as
    /// [`with_module`](Self::with_module) installs one.
    pub fn with_modules(
        mut self,
        modules: impl IntoIterator<Item = Box<dyn Module<G>>>,
    ) -> Result<Self, ModuleError> {
        for module in modules {
            self.install(module)?;
        }
        self.redraw();
        Ok(self)
    }

    fn install(&mut self, mut module: Box<dyn Module<G>>) -> Result<(), ModuleError> {
        let name = module.name();
        debug_assert!(
            module::is_snake_case(name),
            "a module's name is snake_case ASCII: {name:?}"
        );
        if self.installed.iter().any(|m| m.name == name) {
            return Err(ModuleError::SameName { name });
        }
        let mut install = Install::new(&mut self.ctx, name);
        module.install(&mut install);
        self.installed.push(install.finish()?);
        self.modules.push(module);
        Ok(())
    }

    /// The installed modules, in install order, with what each declared.
    pub fn modules(&self) -> &[InstalledModule] {
        &self.installed
    }

    /// Turns the debug tools (the Debug action) on or off
    /// ([`Ctx::debug_tools`]).
    #[must_use]
    pub fn with_debug_screens(mut self, on: bool) -> Self {
        self.ctx.debug_tools = on;
        self
    }

    /// Turns the screens' action guard on or off
    /// ([`ScreenStack::guard_actions`]): while it is on, a screen that
    /// declares its actions is handed only those. The test Harness turns
    /// it on.
    pub fn guard_actions(&mut self, on: bool) {
        self.stack.guard_actions(on);
    }

    /// Every action held back from a screen that doesn't declare it, with
    /// the screen's name ([`ScreenStack::undeclared`]).
    pub fn undeclared_actions(&self) -> &[(&'static str, G::Action)] {
        self.stack.undeclared()
    }

    /// Tells the game what music is sounding, for [`Ctx::music_clock`]: the
    /// cue and the seconds since the track really started, or `None` in
    /// silence. The platform knows (a track starts once its file has
    /// loaded) and calls this before every [`frame`](Self::frame), so
    /// screens read a clock at most one frame old. The music's fades learn
    /// from it when a new track sounds ([`MusicState::heard`]).
    pub fn set_music_playing(&mut self, playing: Option<(&str, f64)>) {
        let manifest = self.ctx.game.audio_manifest();
        self.ctx.music_clock =
            playing.and_then(|(cue, elapsed)| MusicClock::from_elapsed(manifest, cue, elapsed));
        self.music.heard(self.ctx.music_clock.as_ref());
    }

    /// Tells the game which line's voice clip is sounding, for
    /// [`Ctx::voice_playing`], or `None` in silence. The platform knows
    /// (a clip sounds once its file has loaded, and until it ends) and
    /// calls this before every [`frame`](Self::frame), as it does
    /// [`set_music_playing`](Self::set_music_playing).
    pub fn set_voice_playing(&mut self, line: Option<&LineId>) {
        if self.ctx.voice_playing.as_ref() != line {
            self.ctx.voice_playing = line.cloned();
        }
    }

    /// Tells the game how the platform paces its frames: the frame cap it
    /// applied with its serial, and the frames a second it measured
    /// ([`Pacing`]). The platform calls this before every
    /// [`frame`](Self::frame), as it does
    /// [`set_music_playing`](Self::set_music_playing), so a request for a
    /// cap is confirmed ([`Ctx::frame_cap_status`]) and a screen can show
    /// the frame rate ([`Ctx::pacing`]).
    pub fn set_pacing(&mut self, report: Pacing) {
        self.ctx.set_pacing(report);
    }

    /// Says how many fixed simulation steps are due in the next
    /// [`frame`](Self::frame) (ADR-0003 §2): its screen reads them as
    /// [`FrameInput::ticks`]. The platform's `App` counts them from its
    /// clock and calls this before every frame; a frame after none has 0.
    pub fn set_ticks(&mut self, ticks: u32) {
        self.ticks = ticks;
    }

    /// Says the system resumed the game from a suspend before the next
    /// [`frame`](Self::frame): its screen reads it as
    /// [`FrameInput::resumed`], and a tick stage's
    /// [`TickDriver`](crate::tick::TickDriver) forgets the presses it kept
    /// from before. That frame lets go of every key, button and pointer press
    /// held before the suspend ([`InputState::release_all`]) before it applies
    /// its events, so a key let go while suspended doesn't stay held, and one
    /// pressed in that frame counts. The platform's `App` calls it on the
    /// system's `Resume`.
    pub fn set_resumed(&mut self) {
        self.resumed = true;
    }

    /// Tells every open screen to save, top first
    /// ([`Screen::stopping`]): the platform's `App` calls it as the system
    /// suspends or closes the game, or its battery runs low. After a quit,
    /// nothing: the screens heard as the game quit.
    pub fn stopping(&mut self) {
        if !self.quit {
            self.stack.stopping(&mut self.ctx);
        }
    }

    /// Says the game missed `away` before the next [`frame`](Self::frame):
    /// real time no fixed step ran for. The next screen updated reads it as
    /// [`FrameInput::away`], and each screen covered then, in its first
    /// update on top again. The debug pause and slow motion only put it
    /// off, and one said meanwhile adds to it. The platform's `App` calls it.
    pub fn set_away(&mut self, away: Away) {
        self.away = Some(self.away.map_or(away, |before| before.and(away)));
    }

    /// Lets go of every key and button held now ([`InputState::release_all`]):
    /// the next frame reports their actions let go, and one still down
    /// counts once it is pressed again. The platform's `App` calls it on
    /// the system's `FocusLost`, since a window without focus hears no
    /// release. A pointer press held is forgotten too (its release is then
    /// no click), and so is the pointer's place: the next frames have no
    /// pointer ([`FrameInput::pointer`]) until it moves again.
    pub fn forget_held_input(&mut self) {
        self.input.release_all();
        self.pointer.forget();
        self.keys_down.forget();
        // A press slow motion kept is held input too.
        drop_presses(&mut self.slow_events);
    }

    /// Whether the player holds a key or button bound to an action, or a
    /// pointer press, as of the last [`frame`](Self::frame): input goes on
    /// with no event of its own (a key's repeats, a walk). The platform's
    /// `App` keeps such a game from resting ([`Rest`](crate::frame_cap::Rest)).
    pub fn holds_input(&self) -> bool {
        self.input.holds_any() || self.pointer.is_pressed()
    }

    /// In the frame after a resume (`resumed`), lets go of every key, button
    /// and pointer press held before the suspend, ahead of the frame's presses: a key
    /// let go while the game was suspended never came up.
    fn release_after_resume(&mut self, resumed: bool) {
        if resumed {
            self.input.release_all();
            self.pointer.let_go();
            self.keys_down.forget();
        }
    }

    /// Flips the Fullscreen setting, as a window's own shortcut does. The
    /// platform then switches the window on the next frame, and an options
    /// screen shows the new value. Does nothing where the game isn't in a
    /// window ([`PlatformFacts::windowed`](crate::PlatformFacts::windowed)
    /// false): a device that is always full screen.
    pub fn toggle_fullscreen(&mut self) {
        if self.ctx.platform.windowed {
            let _ = self.ctx.change_settings(|s| s.fullscreen = !s.fullscreen);
        }
    }

    /// Tells the modules that declared [`Hook::Reloaded`], in install order,
    /// that the files at `changed` changed on disk (paths in the bundle).
    /// The platform's `App` calls it before the frame's update, in a build
    /// with debug tools on. Once every hook has run, a keymap a module
    /// changed ([`Ctx::refresh_keymap`]) works from this frame's keys, and
    /// a restart one asked for ([`Ctx::restart`]) is honoured, once. After
    /// a quit, nothing.
    pub fn reloaded(&mut self, changed: &[String]) {
        if self.quit {
            return;
        }
        for (module, installed) in self.modules.iter_mut().zip(&self.installed) {
            if installed.hooks.contains(&Hook::Reloaded) {
                module.reloaded(&mut self.ctx, changed);
            }
        }
        self.sync_keymap();
        self.restart_if_asked();
    }

    /// Starts the game over at the screen a restart asked for makes
    /// ([`Ctx::restart`]), if one was: every screen leaves, with its
    /// sounds, and the frame is drawn again with the new one alone.
    fn restart_if_asked(&mut self) {
        let Some(first) = self.ctx.take_restart() else {
            return;
        };
        self.stack.clear_in(&mut self.ctx);
        // The text box that took typed text is gone with its stack, and
        // so is the screen that asked for a cursor.
        self.ctx.clear_taking_text();
        self.ctx.clear_cursor();
        let root = first(&mut self.ctx);
        self.stack.push(root);
        self.stack.own_top(&mut self.ctx);
        self.redraw();
    }

    /// Runs one frame: applies `events` (in order), advances input by `dt`
    /// seconds, updates the top screen with the resulting actions, collects
    /// its audio requests and redraws. After a quit, frames do nothing. In
    /// a frame the platform measures ([`Ctx::begin_perf_frame`]) it times
    /// the update and the drawing, and with memory scopes
    /// ([`Ctx::set_memory_scopes`]) it tags what each allocates `update`
    /// and `draw` ([`crate::perf`]).
    ///
    /// With debug tools on, the debug view's pause and slow motion
    /// (ADR-0153, [`DebugView`](crate::debug::DebugView)) decide what the
    /// frame updates. The game's `DebugPause` action pauses it or lets it
    /// run again: while paused, the stack is drawn but no screen of the
    /// game updates, no module's `before_update` runs, no time passes for
    /// them, and the frame's input but the debug actions' is dropped. The
    /// debug tools' own screens ([`GameHooks::debug_screens`]) still update
    /// on top, and the Debug action still opens the debug menu. `DebugStep`,
    /// while paused, runs one update with this frame's input, of
    /// [`STEP_DT`] and one fixed step. In slow motion
    /// ([`DebugView::slow`](crate::debug::DebugView::slow) above 1), one
    /// frame in `slow` updates, with its own time and steps, and applies
    /// the input of the frames between first, in order.
    pub fn frame(&mut self, events: &[RawInputEvent], dt: f32) -> FrameOutput<'_, G::Voice> {
        self.audio_out.clear();
        self.music_out.clear();
        // Nonsense frame times pass no time, for the screens, the clock and
        // the music alike.
        let dt = frame_seconds(dt);
        let ticks = core::mem::take(&mut self.ticks);
        let resumed = core::mem::take(&mut self.resumed);
        if !self.quit {
            // A restart asked for outside a reload (Ctx::restart).
            self.restart_if_asked();
            // The update's and the drawing's times, in a frame the
            // platform measures, and with memory scopes their tags
            // (crate::perf).
            let tagged = self.ctx.enter_tag(TagClass::Phase, "update");
            let start = self.ctx.perf_now_in_frame();
            let played = self.step(events, dt, (ticks, resumed));
            let drawing = self.ctx.perf_now_in_frame();
            perf::leave_tag(tagged);
            let tagged = self.ctx.enter_tag(TagClass::Phase, "draw");
            self.redraw();
            let drawn = self.ctx.perf_now_in_frame();
            perf::leave_tag(tagged);
            self.ctx.set_perf_frame_times(start, drawing, drawn);
            self.collect_audio(dt, played);
        }
        self.update_gains();
        FrameOutput {
            buffer: &self.buffer,
            quit: self.quit,
            audio: &self.audio_out,
            music: &self.music_out,
            gains: Gains::new(&self.ctx.sound_groups, &self.gains),
            fullscreen: self.ctx.settings().fullscreen,
            frame_cap: self.ctx.settings().frame_cap,
            frame_cap_serial: self.ctx.frame_cap_serial(),
            typing: self.ctx.is_taking_text(),
            cursor: self.cursor(),
        }
    }

    /// The shape the system's cursor takes over the frame as it is drawn
    /// now: the one a screen asked for in its last update
    /// ([`Ctx::set_cursor`]), else a hand where the pointer is over a hit
    /// area of the top screen that can be clicked, and an arrow elsewhere
    /// ([`CursorShape::over`]). An arrow with no pointer in the frame.
    pub fn cursor(&self) -> CursorShape {
        self.ctx.cursor_asked().unwrap_or_else(|| {
            let place = self.pointer.place();
            CursorShape::over(place.and_then(|(x, y)| self.buffer.hit_at(x, y)))
        })
    }

    /// The gains of the last [`frame`](Self::frame) (ADR-0091), for a
    /// platform that plays audio in a frame that doesn't run (the game
    /// paused without focus).
    pub fn gains(&self) -> Gains<'_> {
        Gains::new(&self.ctx.sound_groups, &self.gains)
    }

    /// Advances the sounds' fades, moves the screens' audio requests into
    /// this frame's output, runs the music state machine and steps the
    /// ducking (ADR-0099) while a voice sounds ([`Ctx::voice_playing`]). In debug
    /// builds, a cue the manifest lacks is a bug in the screen and panics,
    /// and so does a looped cue played without a handle, which nothing
    /// could stop (a release build plays it once). The engine's widgets
    /// play the game's [`AudioConfig`](crate::audio::AudioConfig) cues
    /// whatever sounds it has, so one the manifest lacks is silence: a game
    /// with no sounds has quiet menus. The sounds' fades take `played`, the
    /// time the game's screens played: none while the debug pause holds
    /// them (ADR-0153). The music and the ducking take the frame's `dt`.
    fn collect_audio(&mut self, dt: f32, played: f32) {
        self.ctx.audio.advance(played);
        self.audio_out = self.ctx.audio.take();
        for problem in self.ctx.audio.take_problems() {
            self.ctx.log(LogLevel::Warn, LogCategory::Audio, problem);
        }
        for request in &self.audio_out {
            let manifest = self.ctx.game.audio_manifest();
            debug_assert!(
                is_known(manifest, request)
                    || is_widget_cue(&self.ctx.game.audio_config(), request)
                    || request
                        .cue()
                        .is_some_and(|cue| self.ctx.audio.knows_added(cue)),
                "audio request for a cue not in the audio manifest: {request:?}"
            );
            debug_assert!(
                !plays_a_loop(manifest, request),
                "play_sound of the looped cue {:?}: start it with start_sound, whose handle stops it",
                request.cue().unwrap_or_default()
            );
            self.music.request(request, &mut self.music_out);
        }
        self.music.update(dt, &mut self.music_out);
        // A voice the player turned down to 0 lowers nothing. No rule
        // lowers voice or its parents, so its gain never waits on the duck.
        self.update_gains();
        let voice = Gains::new(&self.ctx.sound_groups, &self.gains).voice();
        let sounding = self.ctx.voice_playing.is_some() && voice > Gain::SILENT;
        self.duck.update(millis(dt), sounding);
    }

    /// Works each sound group's gain out from the player's volumes, with
    /// the groups the ducking rules lower as low as they are now.
    fn update_gains(&mut self) {
        let volumes = &self.ctx.settings().volumes;
        (self.gains).update_ducked(&self.ctx.sound_groups, volumes, &self.duck);
    }

    /// What of `events` the game hears: all of them, but for a game that
    /// takes no pointer ([`GameData::takes_pointer`]) none of the pointer's,
    /// left out before anything reads them.
    fn heard<'a>(&self, events: &'a [RawInputEvent]) -> Cow<'a, [RawInputEvent]> {
        if self.ctx.game.takes_pointer() {
            Cow::Borrowed(events)
        } else {
            Cow::Owned(without_pointer(events))
        }
    }

    /// One frame's update: `events` in order, `dt` seconds, and the fixed
    /// steps due with whether the game just resumed, as the debug pause
    /// and slow motion let it ([`Pace`]). Returns the time the game's
    /// screens played: none while they are held.
    fn step(&mut self, events: &[RawInputEvent], dt: f32, (ticks, resumed): (u32, bool)) -> f32 {
        // Bindings changed between frames (a test rebinding keys).
        self.sync_keymap();
        let events = self.heard(events);
        let events = events.as_ref();
        let pace = self.pace(events);
        let Some((kept, dt, ticks)) = self.paced(pace, events, (dt, ticks), resumed) else {
            return 0.0;
        };
        let events = kept.as_slice();
        // A paused game's debug screens (on top) play, but its time stands
        // and its modules wait.
        let game_runs = pace == Pace::Step || !self.is_paused();
        let played = if game_runs { dt } else { 0.0 };
        self.release_after_resume(resumed);
        let mut pressed = Vec::new();
        let mut text = Vec::new();
        let mut buttons_down = Vec::new();
        let mut buttons_up = Vec::new();
        let mut press_held = Vec::new();
        // Several pads as one: what the input hears of the pads.
        let events = self.pads.merge(events);
        let events = events.as_slice();
        // While a screen transition look plays, nothing is pressed: the
        // input hears the events, so what is held is let go cleanly, but
        // the screens get time and steps alone.
        let looking = self.look.is_some();
        let first_key = self.first_key_opens(pace != Pace::Held && !looking, events);
        for &event in events {
            // Any key, controller button or pointer press ends the wait
            // for one.
            let press = matches!(
                event,
                RawInputEvent::Down(_) | RawInputEvent::PadDown(..) | RawInputEvent::PointerDown
            );
            let ends_wait = press && !looking && self.ctx.key_prompt == KeyPrompt::Waiting;
            if ends_wait {
                self.ctx.key_prompt = KeyPrompt::Pressed;
            }
            match event {
                RawInputEvent::Down(_) if first_key.is_some() => self.input.keyboard_used(),
                RawInputEvent::Down(chord) => {
                    self.input.key_down(chord);
                    pressed.push(chord);
                }
                RawInputEvent::Up(key) => self.input.key_up(key),
                // Control characters (Enter, Backspace, Escape on some
                // platforms) are keys, not text.
                RawInputEvent::Text(c) if !c.is_control() => text.push(c),
                // A removed pad: the merge has turned it into its releases.
                // The pointer is folded below, and acts through no action.
                RawInputEvent::Text(_)
                | RawInputEvent::PadRemoved(_)
                | RawInputEvent::PointerMoved { .. }
                | RawInputEvent::PointerLeft
                | RawInputEvent::PointerUp
                | RawInputEvent::Wheel(_)
                | RawInputEvent::WheelX(_) => {}
                // A press keeps the actions held as it goes down: a shift-click.
                RawInputEvent::PointerDown => press_held.push(ActionBits::of(&self.held())),
                RawInputEvent::PadDown(button, kind, _) => {
                    self.input.pad_down(button, kind);
                    if ends_wait {
                        // The wait takes it: nothing when let go either
                        // (a chord button's action).
                        self.input.pad_taken(button);
                    }
                    buttons_down.push(button);
                }
                RawInputEvent::PadUp(button, _) => {
                    self.input.pad_up(button);
                    buttons_up.push(button);
                }
            }
        }
        let pointer = self.pointer_frame(dt, events, &press_held);
        self.ctx.clock_s += f64::from(played);
        self.ctx.device = self.help_device();
        // The debug pause's own actions are the game's, never a screen's.
        let mut actions = self.input.update(dt);
        actions.retain(|&a| !is_pace_action(a));
        let held = self.held();
        let keys_up = self.keys_down.released(events);
        if game_runs {
            self.modules_before_update(dt);
        }
        let debug = self.debug_opens(!looking, &actions);
        if let Some(hook) = first_key {
            self.open(hook);
        }
        if let Some(hook) = debug {
            self.open(hook);
        } else if pace != Pace::Held {
            // A chord button gives its own action when let go or after the
            // chord window: that is pad input too.
            let from_pad = !buttons_down.is_empty()
                || (!actions.is_empty() && matches!(self.ctx.device, Device::Pad(_)));
            // The actions that went down and came up, for the fixed steps.
            let downs = without_pace(self.input.presses());
            let ups = without_pace(self.input.released());
            let input = if looking {
                // Dropped, not kept for later (game#0813).
                FrameInput::new(Vec::new(), dt, Vec::new())
                    .with_ticks(ticks)
                    .with_resumed(resumed)
            } else {
                FrameInput::new(actions, dt, held)
                    .with_presses(downs, ups)
                    .with_typing(pressed, text)
                    .with_buttons(buttons_down, buttons_up)
                    .with_released_keys(keys_up)
                    .with_pad(from_pad)
                    .with_ticks(ticks)
                    .with_resumed(resumed)
                    .with_pointer(pointer)
            };
            let input = input.with_away(self.away.take());
            self.quit = self.stack.update(&mut self.ctx, &input);
            self.sync_keymap();
        }
        played
    }

    /// The frame's pointer: `events` folded `dt` seconds after the frame
    /// before, each press with its own of `press_held`. A press held
    /// repeats at the keys' pace, and a double click is what the target
    /// says: neither is a screen's to time.
    fn pointer_frame(
        &mut self,
        dt: f32,
        events: &[RawInputEvent],
        press_held: &[ActionBits],
    ) -> Option<PointerInput> {
        let timing = PointerTiming::DEFAULT
            .with_repeat(self.input.keymap().repeat())
            .with_double_click(self.ctx.platform.double_click);
        self.pointer.set_timing(timing);
        // Looked up in the frame last shown, before it is drawn again: a
        // click lands on what the player saw.
        let hit_at = |x, y| self.buffer.hit_at(x, y);
        let elapsed_us = seconds_to_micros(dt);
        (self.pointer).frame_after(elapsed_us, events, press_held, hit_at)
    }

    /// The game's first-key screen, if `events` open it (`may` being
    /// whether this frame's presses act at all). Until a layout is chosen
    /// no key acts: the first one opens the screen over whatever is
    /// showing and does nothing else; that screen then takes the keys.
    /// Without a keyboard, never.
    fn first_key_opens(&self, may: bool, events: &[RawInputEvent]) -> Option<ScreenHook<G>> {
        self.hooks.first_key.filter(|hook| {
            may && self.ctx.platform.keyboard == Keyboard::Present
                && self.ctx.layout().is_none()
                && !self.stack.names().contains(&hook.name)
                && events.iter().any(types)
        })
    }

    /// The debug tools' screen, if `actions` open it (`may` being whether
    /// this frame's presses act at all): with debug tools on, never over
    /// one of their screens.
    fn debug_opens(&self, may: bool, actions: &[G::Action]) -> Option<ScreenHook<G>> {
        self.hooks.debug.filter(|_| {
            may && self.ctx.debug_tools
                && actions.iter().any(|a| a.ui() == Some(UiAction::Debug))
                && !self.debug_on_top()
        })
    }

    /// What a frame of `pace` updates with: the input events, slow
    /// motion's skipped frames' first, in order, the frame time and the
    /// fixed steps. `None` for a frame slow motion skips, which keeps its
    /// `events` for the next update, or its resume, which lets go of what
    /// was held before and drops what was kept.
    fn paced(
        &mut self,
        pace: Pace,
        events: &[RawInputEvent],
        (dt, ticks): (f32, u32),
        resumed: bool,
    ) -> Option<(Vec<RawInputEvent>, f32, u32)> {
        let (dt, ticks) = match pace {
            Pace::Run => (dt, ticks),
            Pace::Held => (0.0, 0),
            Pace::Step => (STEP_DT, 1),
            Pace::Skip => {
                if resumed {
                    drop_presses(&mut self.slow_events);
                    self.resumed = true;
                } else {
                    self.slow_events.extend_from_slice(events);
                }
                return None;
            }
        };
        // A text box says again each frame its screens update that it
        // takes typed text, and what cursor it asks for; a held frame
        // keeps the last frame's answers.
        if pace != Pace::Held {
            self.ctx.clear_taking_text();
            self.ctx.clear_cursor();
        }
        let mut kept = core::mem::take(&mut self.slow_events);
        // The presses slow motion kept from before a suspend are dropped:
        // everything held is let go.
        if resumed {
            drop_presses(&mut kept);
        }
        kept.extend_from_slice(events);
        Some((kept, dt, ticks))
    }

    /// Runs the `before_update` of the modules that declared it, in
    /// install order, with `dt` seconds.
    fn modules_before_update(&mut self, dt: f32) {
        for (module, installed) in self.modules.iter_mut().zip(&self.installed) {
            if installed.hooks.contains(&Hook::BeforeUpdate) {
                module.before_update(&mut self.ctx, dt);
            }
        }
    }

    /// Whether the game is paused, which only debug tools allow.
    fn is_paused(&self) -> bool {
        self.ctx.debug_tools && self.ctx.debug_view.paused()
    }

    /// What this frame updates (ADR-0153). With debug tools on, the
    /// `DebugPause` and `DebugStep` keys pressed in `events` act first, in
    /// order, the moment they are pressed (in slow motion's skipped frames
    /// too): they are keyboard only, so the keymap's chords name them.
    /// Then a debug tools' screen on top runs, a paused game holds or
    /// steps, and slow motion runs or skips. The pause holds the sounds
    /// with a handle, and drops the input slow motion kept.
    fn pace(&mut self, events: &[RawInputEvent]) -> Pace {
        if !self.ctx.debug_tools {
            self.hold_sounds();
            return Pace::Run;
        }
        for event in events {
            let RawInputEvent::Down(chord) = *event else {
                continue;
            };
            for &action in self.input.keymap().actions(chord) {
                match action.ui() {
                    Some(UiAction::DebugPause) => {
                        let paused = self.ctx.debug_view.paused();
                        self.ctx.debug_view.set_paused(!paused);
                    }
                    Some(UiAction::DebugStep) => self.ctx.debug_view.step(),
                    _ => {}
                }
            }
        }
        self.hold_sounds();
        let paused = self.ctx.debug_view.paused();
        if paused {
            self.slow_events.clear();
        }
        if self.debug_on_top() {
            Pace::Run
        } else if paused {
            if self.ctx.debug_view.take_step() {
                Pace::Step
            } else {
                Pace::Held
            }
        } else if self.ctx.debug_view.slow_frame_runs() {
            Pace::Run
        } else {
            Pace::Skip
        }
    }

    /// Holds the sounds started with a handle while the game is paused,
    /// and lets them go on once it runs again, under the owner of code
    /// outside the stack, which no pop releases (2394): a step lets none
    /// go on.
    fn hold_sounds(&mut self) {
        let hold = self.is_paused();
        if hold == self.sounds_held {
            return;
        }
        self.sounds_held = hold;
        self.ctx.audio.set_owner(OUTSIDE_THE_STACK);
        if hold {
            self.ctx.audio.pause_sounds();
        } else {
            self.ctx.audio.resume_sounds();
        }
        self.stack.own_top(&mut self.ctx);
    }

    /// Hands the top screen `action` alone, in an update of its own with no
    /// time passing, as if a key bound to it had just been pressed: an
    /// action from outside the keys and buttons, such as an entry of the
    /// platform's own menu (the Playdate's system menu). The
    /// screen does with it what it does with the key, or nothing. Its
    /// sounds come out with the next frame. No step is due in it: a tick
    /// stage keeps it as a tap (pressed, and let go unless a key holds it)
    /// for its next step. After a quit, nothing.
    ///
    /// With debug tools on, the `DebugPause` action pauses the game or lets
    /// it run again and `DebugStep` asks the next frame for a step
    /// (ADR-0153); while the game is paused, any other action is dropped
    /// unless a debug tools' screen is on top. The two never reach a
    /// screen.
    ///
    /// While a screen transition look plays ([`transition`](Self::transition)),
    /// nothing: no press reaches a screen then.
    pub fn act(&mut self, action: G::Action) {
        if self.quit || self.look.is_some() {
            return;
        }
        if self.ctx.debug_tools {
            match action.ui() {
                Some(UiAction::DebugPause) => {
                    let paused = self.ctx.debug_view.paused();
                    self.ctx.debug_view.set_paused(!paused);
                    self.hold_sounds();
                    self.redraw();
                }
                Some(UiAction::DebugStep) => self.ctx.debug_view.step(),
                _ => {}
            }
            if self.is_paused() && !self.debug_on_top() {
                return;
            }
        }
        if is_pace_action(action) {
            return;
        }
        let held = self.held();
        let from_pad = matches!(self.ctx.device, Device::Pad(_));
        let input = FrameInput::new(vec![action], 0.0, held).with_pad(from_pad);
        // As in a frame: a text box says again that it takes typed text,
        // and a screen what cursor it asks for.
        self.ctx.clear_taking_text();
        self.ctx.clear_cursor();
        self.quit = self.stack.update(&mut self.ctx, &input);
        self.sync_keymap();
        self.redraw();
    }

    /// Opens `screen` over the top one, which hears it is covered, as a
    /// [`Transition::Push`] from it would, and draws the frame again: a
    /// screen opened from outside the screens, such as a pause menu the
    /// platform opens when the window loses focus. After a quit, nothing.
    pub fn push(&mut self, screen: Box<dyn Screen<G>>) {
        if self.quit {
            return;
        }
        self.stack.apply_in(&mut self.ctx, Transition::Push(screen));
        self.redraw();
    }

    /// Opens `hook`'s screen over the top one, which hears it is covered.
    fn open(&mut self, hook: ScreenHook<G>) {
        let screen = (hook.open)(&self.ctx);
        self.stack.apply_in(&mut self.ctx, Transition::Push(screen));
    }

    /// The device the help text names: the one the player pressed last.
    /// The pointer never changes it, and nor does a controller in a game
    /// that takes none ([`Ctx::shows_controller`]).
    fn help_device(&self) -> Device {
        if self.ctx.shows_controller() {
            self.input.device()
        } else {
            Device::Keyboard
        }
    }

    /// The actions whose keys or buttons are held, but the debug pause's.
    fn held(&self) -> Vec<G::Action> {
        G::Action::ALL
            .iter()
            .copied()
            .filter(|&a| self.input.is_held(a) && !is_pace_action(a))
            .collect()
    }

    /// Whether a debug tools' screen is on top
    /// ([`GameHooks::debug_screens`]).
    fn debug_on_top(&self) -> bool {
        self.stack
            .top_name()
            .is_some_and(|n| self.hooks.debug_screens.contains(&n))
    }

    /// Hands `ctx`'s keymap to the input if it changed (a layout was
    /// picked, keys were rebound), so the new keys work from the next press.
    fn sync_keymap(&mut self) {
        if *self.input.keymap() != self.ctx.keymap {
            self.input.set_keymap(self.ctx.keymap.clone());
        }
    }

    /// Lets text boxes take only the characters `drawn` holds (the font
    /// atlas's, [`Ctx::font_chars`]; `None` for every one). The frame is
    /// drawn again if that changed them, so the cells a grid leaves out,
    /// and its hit areas, are gone before the next click. The platform
    /// calls it once the game has loaded, with its look's atlas, and again
    /// after its files change.
    pub fn set_font_chars(&mut self, drawn: Option<alloc::collections::BTreeSet<char>>) {
        if self.ctx.font_chars != drawn {
            self.ctx.font_chars = drawn;
            self.redraw();
        }
    }

    /// Prints the characters `widths` has wide in two cells, as the font
    /// atlas the frame is drawn with has them ([`CellWidths::of`]), in the
    /// language text is shown in ([`Ctx::widths`], which the frame's
    /// [`GlyphBuffer::widths`] follow). The frame is drawn again if that
    /// changed them. The platform calls it once the game has loaded, with
    /// its look's atlas, and again after its files change.
    ///
    /// [`CellWidths::of`]: shuyi_assets::font::CellWidths::of
    pub fn set_widths(&mut self, widths: CellWidths) {
        self.ctx.set_widths(widths);
        if *self.buffer.widths() != self.frame_widths(self.ctx.key_caps().as_ref()) {
            self.redraw();
        }
    }

    /// What the frame measures text with when it draws keys as `caps`:
    /// [`Ctx::widths`] with a cap's extra cells.
    fn frame_widths(&self, caps: Option<&KeyCaps>) -> CellWidths {
        KeyCaps::frame_widths(self.ctx.widths().clone(), caps)
    }

    /// Clears the buffer and draws the stack into it, then the modules
    /// over it, then, with debug tools on, the debug view's gizmos over
    /// everything: after a change made from outside the frame loop (a test
    /// changing the context). The buffer takes the widths of the language
    /// text is shown in first ([`Ctx::widths`]).
    ///
    /// A screen transition look asked for ([`Ctx::transition_look`],
    /// ADR-0230) starts here, from the screens' last drawing, at
    /// [`Ctx::clock_s`]; while it plays, the stack's drawing is composed
    /// with it ([`compose`]) before the modules draw over it, and once its
    /// time is up the frame is the stack's alone. The frame is
    /// [sealed](GlyphBuffer::seal) after the screens draw and at the end,
    /// so its items are in draw order however they were added. With idle motion off
    /// ([`IdleMotion::Off`]) it is dropped, and a cut stops the look
    /// playing.
    ///
    /// The shakes and the flash asked for ([`Ctx::shake`], [`Ctx::flash`])
    /// start here too, under the player's settings and the
    /// photosensitivity rules, and after the look is composed the frame
    /// takes the shake's offset and, while a flash shows, its veil, in
    /// place of a fade's. With idle motion off they are dropped.
    ///
    /// Once the player picks another text size ([`Settings::text_size`]),
    /// or the console grows to another window
    /// ([`fit_window`](Self::fit_window)), the frame is a new buffer of
    /// that console ([`Ctx::console`]), and a look playing stops, as it
    /// plays between two frames of one size.
    ///
    /// [`Settings::text_size`]: crate::settings::Settings::text_size
    pub fn redraw(&mut self) {
        self.sync_text_size();
        if let Some(look) = self.ctx.take_transition_look() {
            self.start_look(look);
        }
        let now_ms = self.ctx.clock_ms();
        let settings = self.ctx.settings();
        let rules = Rules {
            idle_motion: self.ctx.idle_motion == IdleMotion::On,
            motion: settings.motion,
            shake_strength: settings.shake_strength,
            flashing: settings.flashing,
        };
        let (shakes, flash) = (self.ctx.take_shakes(), self.ctx.take_flash());
        self.effects.play(now_ms, rules, shakes, flash);
        // The game may have picked another wide set since the last frame.
        self.ctx.refresh_wide_font();
        let caps = self.ctx.key_caps();
        let widths = self.frame_widths(caps.as_ref());
        if self.buffer.key_caps() != caps.as_ref() {
            self.buffer.set_key_caps(caps);
        }
        if *self.buffer.widths() != widths {
            self.buffer.set_widths(self.ctx.widths().clone());
        }
        let blank = self.ctx.game.blank_cell(&self.ctx.palette);
        self.buffer.fill_rect(self.buffer.bounds(), blank);
        // A see-through blank cell keeps them: they are the last frame's.
        self.buffer.set_veil(None);
        self.buffer.set_transition_note(None);
        self.stack.draw(&self.ctx, &mut self.buffer);
        // Sprites drawn out of key order are put in order once, here,
        // before the screens' drawing is kept or composed with a look.
        self.buffer.seal();
        // Kept from frame to frame and copied into: a copy that allocates
        // nothing once the frame stops growing (ticket 4119).
        if self.keeps_stack_frame() {
            match &mut self.stack_frame {
                Some(frame) => frame.clone_from(&self.buffer),
                None => self.stack_frame = Some(self.buffer.clone()),
            }
        } else {
            self.stack_frame = None;
        }
        self.compose_look();
        self.effects.draw(now_ms, &mut self.buffer);
        for (module, installed) in self.modules.iter().zip(&self.installed) {
            if installed.hooks.contains(&Hook::DrawOver) {
                module.draw_over(&self.ctx, &mut self.buffer);
            }
        }
        self.draw_crank_hint();
        self.draw_frame_rate(now_ms);
        self.draw_gizmos();
        self.buffer.seal();
        self.log_missing();
    }

    /// Warns in the log of the characters the frame's text runs, its
    /// backdrop's too, have no font for ([`TextRun::missing`]), each once a
    /// font for as long as the game runs. Nothing without debug tools
    /// ([`crate::DEBUG_TOOLS`]).
    ///
    /// [`TextRun::missing`]: crate::frame::TextRun::missing
    fn log_missing(&mut self) {
        if !crate::DEBUG_TOOLS {
            return;
        }
        let scene = self.buffer.backdrop().map(Backdrop::scene);
        for buffer in core::iter::once(&self.buffer).chain(scene) {
            for run in buffer.texts() {
                let font = run.style.font;
                let new: Vec<String> = run
                    .missing
                    .iter()
                    .filter(|&&c| self.missing.insert((font, c)))
                    .map(|&c| format!("{c:?} (U+{:04X})", u32::from(c)))
                    .collect();
                if !new.is_empty() {
                    // check-text: not player text (a warning for the log)
                    let text = format!(
                        "{}: neither the font nor its fallbacks can draw {} of the text {:?}",
                        font.as_str(),
                        new.join(", "),
                        run.text
                    );
                    self.ctx.log(LogLevel::Warn, LogCategory::Assets, text);
                }
            }
        }
    }

    /// Grows the console to a `window` (width, height, in window pixels)
    /// its frame is scaled to by `mode`, as the game's
    /// [aspect](GameData::aspect) lets it, by whole cells ([`expand`]).
    /// Nothing with [`Aspect::Keep`](crate::frame::Aspect::Keep). The
    /// platform calls it before the first frame is shown and before each
    /// [`frame`](Self::frame).
    pub fn fit_window(&mut self, window: (u32, u32), mode: ScaleMode) {
        let fitted = expand(self.own_console, self.ctx.game.aspect(), mode, window);
        self.set_frame_cells(fitted.cols, fitted.rows);
    }

    /// Makes the console `cols × rows` of the game's own cells, held to the
    /// bounds of its [aspect](GameData::aspect): from the console it
    /// started on, the smallest, up to the aspect's most. The player's text
    /// size then divides it. If that changes it, the frame is drawn again.
    /// Nothing with [`Aspect::Keep`](crate::frame::Aspect::Keep).
    pub fn set_frame_cells(&mut self, cols: u16, rows: u16) {
        let held = self.ctx.game.aspect().hold(self.own_console, cols, rows);
        if held != self.grown_console {
            self.grown_console = held;
            self.remake_buffer();
            self.redraw();
        }
    }

    /// The console's columns and rows in the game's own cells, before the
    /// player's text size ([`set_frame_cells`](Self::set_frame_cells)).
    pub fn frame_cells(&self) -> (u16, u16) {
        (self.grown_console.cols, self.grown_console.rows)
    }

    /// Takes the text size the settings say, if it isn't the frame's.
    fn sync_text_size(&mut self) {
        let wanted = (self.ctx.settings().text_size, self.ctx.platform.screen);
        if self.text_size == wanted {
            return;
        }
        self.text_size = wanted;
        self.remake_buffer();
    }

    /// Makes the frame and [`Ctx::console`] what the grown console is at the
    /// player's text size: if that changes them, a new buffer, and no frame
    /// kept of the old size.
    fn remake_buffer(&mut self) {
        if self.ctx.use_text_size(self.grown_console) {
            let blank = self.ctx.game.blank_cell(&self.ctx.palette);
            let mut buffer = GlyphBuffer::with_spec(self.ctx.console, blank)
                .with_glyph_scale(self.ctx.glyph_scale());
            buffer.watch_lost_text(self.buffer.watches_lost_text());
            self.buffer = buffer;
            self.look = None;
            self.stack_frame = None;
        }
    }

    /// Starts playing `look` from the screens' last drawing, or from the
    /// frame the look playing started from: a look replaces the one
    /// playing. A cut stops it; with idle motion off it is dropped. Under
    /// [`Motion::Reduced`](crate::settings::Motion::Reduced) a wipe or a
    /// dissolve plays as a fade of the same length ([`effects::reduced`]),
    /// through the colour the frame is cleared to unless it names one.
    fn start_look(&mut self, look: TransitionLook) {
        if self.ctx.idle_motion == IdleMotion::Off {
            return;
        }
        let look = if self.ctx.settings().motion == crate::settings::Motion::Reduced {
            let clear = self.ctx.game.blank_cell(&self.ctx.palette).bg;
            effects::reduced(look, clear)
        } else {
            look
        };
        if look.is_cut() {
            self.look = None;
            return;
        }
        let from = match self.look.take() {
            Some(playing) => playing.from,
            None => self
                .stack_frame
                .take()
                .unwrap_or_else(|| self.buffer.clone()),
        };
        self.look = Some(Playing {
            look,
            from,
            start_ms: self.ctx.clock_ms(),
        });
    }

    /// Composes the stack's drawing with the look playing, at its
    /// progress; a look whose time is up ends, and the frame is the
    /// stack's.
    fn compose_look(&mut self) {
        let Some(playing) = &self.look else {
            return;
        };
        let permille = playing.progress(self.ctx.clock_ms());
        if permille >= 1000 {
            self.look = None;
        } else {
            compose(playing.look, &playing.from, &mut self.buffer, permille);
        }
    }

    /// Whether to keep a copy of the screens' drawing for a look that may
    /// start: while idle motion is on (else no look plays) and something
    /// draws over the screens, a module ([`Hook::DrawOver`]), the crank's
    /// hint, the frame rate line or the debug tools' gizmos (else the frame
    /// itself is that drawing). Only a saving: keeping one always shows the same frames.
    fn keeps_stack_frame(&self) -> bool {
        let draws_over = self.ctx.debug_tools
            || self.ctx.crank_docked
            || self.ctx.settings().show_frame_rate
            || self
                .installed
                .iter()
                .any(|m| m.hooks.contains(&Hook::DrawOver));
        self.ctx.idle_motion == IdleMotion::On && draws_over
    }

    /// The screen transition look playing and how far it is, in
    /// thousandths ([`Ctx::transition_look`]): for tests and tools. `None`
    /// when none plays.
    pub fn transition(&self) -> Option<(TransitionLook, u16)> {
        let playing = self.look.as_ref()?;
        Some((playing.look, playing.progress(self.ctx.clock_ms())))
    }

    /// With debug tools on, asks the screens drawn for the debug view's
    /// gizmos ([`Screen::debug_draw`], ADR-0085), keeps the channels they
    /// offer for the debug menu, and paints those of the channels on over
    /// everything. It asks with no channel on too: that is how a channel
    /// is offered. With debug tools off, nothing is asked.
    fn draw_gizmos(&mut self) {
        if !self.ctx.debug_tools {
            return;
        }
        let mut gizmos = self
            .ctx
            .debug_view
            .gizmos()
            .within(self.buffer.pixel_bounds());
        self.stack.debug_draw(&self.ctx, &mut gizmos);
        self.readout(&mut gizmos);
        self.ctx.debug_view.offer(gizmos.offered());
        if !gizmos.is_empty() {
            debug::glyph::paint_gizmos(&self.ctx.palette, &gizmos, &mut self.buffer);
        }
    }

    /// The `readout` channel (ADR-0153), which it offers: while it is on,
    /// `paused` (or `paused, step N`) while the game is paused, then the
    /// top screen's lines ([`Screen::debug_readout`]), each a `Note` label
    /// on a row of its own from the frame's top-left cell.
    fn readout(&self, gizmos: &mut Gizmos) {
        if !gizmos.channel_on(READOUT) {
            return;
        }
        let pause = self.ctx.debug_view.pause_line();
        let lines = pause.into_iter().chain(self.stack.debug_readout(&self.ctx));
        let frame = gizmos.frame();
        let (_, cell_h) = self.ctx.console.cell_px();
        let mut y = frame.y;
        for text in lines {
            let gizmo = Gizmo::Label {
                at: (frame.x, y),
                text,
            };
            gizmos.push(READOUT, GizmoRole::Note, gizmo);
            y = y.saturating_add(cell_h);
        }
    }

    /// The hint to unfold the crank, on the last row, while it is docked
    /// and an action the top screen requires can only be pressed by
    /// winding it: a docked crank gives no notches.
    fn draw_crank_hint(&mut self) {
        if !self.ctx.crank_docked {
            return;
        }
        let needs_crank = self.stack.top_actions().is_some_and(|actions| {
            actions
                .into_iter()
                .filter(|action| action.is_required())
                .any(|action| only_on_the_crank(&self.input.keymap().buttons_for(action)))
        });
        if !needs_crank {
            return;
        }
        let hint = if self.ctx.game.lang().has(CRANK_HINT) {
            self.ctx.text(CRANK_HINT)
        } else {
            CRANK_HINT_ENGLISH
        };
        let ink = self.ctx.palette.engine(EngineColor::Warning);
        let paper = self.ctx.palette.engine(EngineColor::Panel);
        let (width, y) = (
            i32::from(self.buffer.width()),
            i32::from(self.buffer.height()) - 1,
        );
        self.buffer
            .fill_rect(Rect::new(0, y, width, 1), Cell::new(' ', ink, paper));
        let len = self.buffer.text_cells(hint);
        self.buffer
            .print((width - len).max(0) / 2, y, hint, ink, paper);
    }

    /// While the player has it on
    /// ([`Settings::show_frame_rate`](crate::settings::Settings)), prints
    /// the measured frames a second (`60 fps`, [`Pacing::fps`]) in the
    /// top-right corner. The number is taken once a second of the clock. There is no
    /// line before anything was measured, or where the console is too
    /// narrow for it.
    fn draw_frame_rate(&mut self, now_ms: u64) {
        if !self.ctx.settings().show_frame_rate {
            self.frame_rate = None;
            return;
        }
        let kept = self
            .frame_rate
            .filter(|&(at, _)| now_ms >= at && now_ms - at < FRAME_RATE_MS);
        self.frame_rate = kept.or_else(|| {
            let fps = self.ctx.pacing()?.fps;
            (fps > 0).then_some((now_ms, fps))
        });
        let Some((_, fps)) = self.frame_rate else {
            return;
        };
        // check-text: a number and its unit, the same in every language
        let line = format!("{fps} fps");
        let len = self.buffer.text_cells(&line);
        let x = i32::from(self.buffer.width()) - len;
        if x < 0 {
            return;
        }
        let ink = self.ctx.palette.engine(EngineColor::Text);
        let paper = self.ctx.palette.engine(EngineColor::Panel);
        self.buffer
            .fill_rect(Rect::new(x, 0, len, 1), Cell::new(' ', ink, paper));
        self.buffer.print(x, 0, &line, ink, paper);
    }

    /// The top-most screen of type `T` on the stack, if it opts in
    /// ([`Screen::as_any`]).
    pub fn screen<T: Any>(&self) -> Option<&T> {
        self.stack.find()
    }

    /// The state hash of the top-most screen that has one
    /// ([`Screen::state_hash`]).
    pub fn state_hash(&self) -> Option<StateHash> {
        self.stack.state_hash()
    }

    /// [`screen`](Self::screen), mutable, for scripted tests.
    pub fn screen_mut<T: Any>(&mut self) -> Option<&mut T> {
        self.stack.find_mut()
    }

    /// The music state machine (which track plays).
    pub fn music(&self) -> &MusicState {
        &self.music
    }

    /// The input state (held keys, the keymap in use).
    pub fn input(&self) -> &InputState<G::Action> {
        &self.input
    }

    /// The last frame drawn.
    pub fn buffer(&self) -> &GlyphBuffer {
        &self.buffer
    }

    /// Notes the text the frame has no room for from the next drawing on,
    /// for [`buffer`](Self::buffer) to list
    /// ([`GlyphBuffer::lost_text`]), or no longer does: for a test that
    /// each screen fits. Each call forgets what was noted before.
    pub fn watch_lost_text(&mut self, on: bool) {
        self.buffer.watch_lost_text(on);
    }

    /// Whether the game has asked to quit.
    pub fn quit_requested(&self) -> bool {
        self.quit
    }

    /// The shared context.
    pub fn ctx(&self) -> &Ctx<G> {
        &self.ctx
    }

    /// The shared context, to change settings mid-run (tests and tools;
    /// screens get theirs in [`Screen::update`]).
    pub fn ctx_mut(&mut self) -> &mut Ctx<G> {
        &mut self.ctx
    }

    /// Ends the game, handing back the shared context (and so its storage).
    pub fn into_ctx(self) -> Ctx<G> {
        self.ctx
    }

    /// Name of the top screen, or `None` once the last one has closed.
    pub fn top_screen(&self) -> Option<&'static str> {
        self.stack.top_name()
    }

    /// Names of the open screens, bottom first.
    pub fn screens(&self) -> Vec<&'static str> {
        self.stack.names()
    }
}

/// The text key of the hint to unfold the crank.
pub const CRANK_HINT: &str = "crank.unfold";

/// The hint in English, for a game whose text has no [`CRANK_HINT`].
// check-text: the engine's fallback, for a game that says nothing else
const CRANK_HINT_ENGLISH: &str = "Unfold the crank to go on";

/// Whether `action` is the debug pause's (`DebugPause` or `DebugStep`), which
/// the game takes and no screen gets.
/// Whether `event` is a key going down that could type: no mouse button
/// and no modifier alone (ADR-0213), which never open the first-key screen.
fn types(event: &RawInputEvent) -> bool {
    matches!(event, RawInputEvent::Down(c) if c.key.takes_shift())
}

/// `events` without the pointer's: its moves, its primary button, the
/// wheel and the mouse buttons that arrive as keys (ADR-0213).
fn without_pointer(events: &[RawInputEvent]) -> Vec<RawInputEvent> {
    let of_pointer = |event: &RawInputEvent| match *event {
        RawInputEvent::Down(chord) => chord.key.is_mouse(),
        RawInputEvent::Up(key) => key.is_mouse(),
        RawInputEvent::PointerMoved { .. }
        | RawInputEvent::PointerLeft
        | RawInputEvent::PointerDown
        | RawInputEvent::PointerUp
        | RawInputEvent::Wheel(_)
        | RawInputEvent::WheelX(_) => true,
        RawInputEvent::Text(_)
        | RawInputEvent::PadDown(..)
        | RawInputEvent::PadUp(..)
        | RawInputEvent::PadRemoved(_) => false,
    };
    events.iter().copied().filter(|e| !of_pointer(e)).collect()
}

/// Drops the presses from `events` (a key's, a button's, the pointer's,
/// and the text typed with them), keeping the releases and removals in
/// order: what was held is let go, and the pads' merge still hears each
/// button let go and each pad removed.
fn drop_presses(events: &mut Vec<RawInputEvent>) {
    events.retain(|event| {
        !matches!(
            event,
            RawInputEvent::Down(_)
                | RawInputEvent::Text(_)
                | RawInputEvent::PadDown(..)
                | RawInputEvent::PointerDown
        )
    });
}

/// The keys down, bound or not, as the game heard them go down: what a
/// key let go is checked against ([`FrameInput::released_keys`]).
#[derive(Debug, Default)]
struct KeysDown(Vec<Key>);

impl KeysDown {
    /// Forgets every key: the window lost focus, or the game was suspended,
    /// and what went down or up meanwhile never came.
    fn forget(&mut self) {
        self.0.clear();
    }

    /// The keys `events` let go and leave up, in order: only a key heard
    /// going down counts, and one let go and pressed again later in the
    /// frame ends it held.
    fn released(&mut self, events: &[RawInputEvent]) -> Vec<Key> {
        let mut up = Vec::new();
        for event in events {
            match *event {
                RawInputEvent::Up(key) if self.0.contains(&key) => {
                    self.0.retain(|&k| k != key);
                    up.push(key);
                }
                RawInputEvent::Down(chord) => {
                    up.retain(|&k| k != chord.key);
                    if !self.0.contains(&chord.key) {
                        self.0.push(chord.key);
                    }
                }
                _ => {}
            }
        }
        up
    }
}

fn is_pace_action<A: ActionSet>(action: A) -> bool {
    matches!(
        action.ui(),
        Some(UiAction::DebugPause | UiAction::DebugStep)
    )
}

/// `actions` without the debug pause's.
fn without_pace<A: ActionSet>(actions: &[A]) -> Vec<A> {
    actions
        .iter()
        .copied()
        .filter(|&a| !is_pace_action(a))
        .collect()
}

/// Whether `request` plays a cue the engine's widgets play: `config`'s.
fn is_widget_cue<V>(config: &AudioConfig, request: &AudioRequest<V>) -> bool {
    let AudioRequest::PlaySound { cue, .. } = request else {
        return false;
    };
    [
        config.move_cue,
        config.select_cue,
        config.cancel_cue,
        config.denied_cue,
        config.cursor_cue,
    ]
    .contains(&cue.as_str())
}

fn is_known<V>(manifest: &AudioManifest, request: &AudioRequest<V>) -> bool {
    match request {
        AudioRequest::PlaySound { cue, .. } | AudioRequest::StartSound { cue, .. } => {
            manifest.sounds.contains_key(cue)
        }
        AudioRequest::PlayMusic { cue, .. } => manifest.music.contains_key(cue),
        AudioRequest::StopSound { .. }
        | AudioRequest::SoundVolume { .. }
        | AudioRequest::PauseSounds
        | AudioRequest::ResumeSounds
        | AudioRequest::StopMusic
        | AudioRequest::StopMusicWith { .. }
        | AudioRequest::PlayVoice { .. }
        | AudioRequest::StopVoice
        | AudioRequest::PreloadVoices { .. }
        | AudioRequest::KeepVoices { .. }
        | AudioRequest::AddSound { .. }
        | AudioRequest::RemoveSound { .. } => true,
    }
}

/// Whether `request` plays a looped sound cue once, with no handle to
/// stop it.
fn plays_a_loop<V>(manifest: &AudioManifest, request: &AudioRequest<V>) -> bool {
    matches!(request, AudioRequest::PlaySound { cue, .. }
        if manifest.sounds.get(cue).is_some_and(|s| s.looped))
}

#[cfg(test)]
mod aspect_tests;
mod effects;
#[cfg(test)]
mod frame_rate_tests;
#[cfg(test)]
mod key_caps_tests;
#[cfg(test)]
mod onebit_flash_tests;
mod pads;
#[cfg(test)]
mod restart_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod text_size_tests;
#[cfg(test)]
mod transition_tests;
