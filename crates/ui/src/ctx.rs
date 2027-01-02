//! [`Ctx`]: what every screen shares, passed `&mut` to
//! [`Screen::update`] and `&` to
//! [`Screen::draw`]. The engine's services (text by
//! key in the player's language, the keys and the names help text gives
//! them, the player's settings and profiles, sounds, music and voices,
//! storage) and the game's own part, [`Ctx::game`], whose type says what
//! the engine reads from the game's data ([`GameData`]).
//!
//! A plain struct: no service locator, no globals. A game names its own
//! with an alias (`type Ctx = shuyi_ui::Ctx<MyGame>`). The engine's
//! services are fields; a module's state is found by its type
//! ([`Ctx::module_state`]), put there by its
//! [`install`](crate::module::Module::install) and listed.

mod faults;

pub use faults::{TextFault, TextSource};

use self::faults::Filled;
use crate::prelude::*;
use alloc::collections::{BTreeMap, BTreeSet};
use core::any::Any;
use core::cell::RefCell;
use core::fmt::Debug;

use shuyi_assets::audio::AudioManifest;
use shuyi_assets::dialogue::LineId;
use shuyi_assets::font::{CellWidths, FontTable};
use shuyi_assets::hot::Reload;
use shuyi_assets::keymap::{ActionSet, KeymapDef, Layout};
use shuyi_assets::lang::{GridPage, Lang, LangCode, best_match};
use shuyi_assets::message;
use shuyi_assets::message::numbers::{NumberStyle, Style};
use shuyi_assets::palette::PaletteDef;
use shuyi_assets::voice::{ClipVariant, Playable};
use shuyi_core::{AwayFor, WallTime};

use crate::audio::{AudioConfig, AudioQueue, MusicClock, SoundGroups, pick_from_pool};
use crate::debug::gizmo::DebugView;
use crate::frame::color::{ColorSet, EngineColor, Palette, Rgb};
use crate::frame::console::{ConsoleSpec, ScaleMode, TextSize};
use crate::frame::draw::{FOCUS_FRAME, FocusRow, PANEL_FRAME, PanelFrame, PanelKind, PanelLook};
use crate::frame::flash::Flash;
use crate::frame::glyph_buffer::{BoxStyle, Cell, GlyphBuffer, Rect};
use crate::frame::key_cap::{KeyCapStyle, KeyCaps};
use crate::frame::shake::Shake;
use crate::frame::transition::TransitionLook;
use crate::frame_cap::{CapRequest, CapStatus, FrameCap, Pacing};
use crate::input::bindings::{LayoutBindings, PadBindings, PlayerKeys};
use crate::input::help_keys::HelpKeys;
use crate::input::keymap::Keymap;
use crate::input::pointer::CursorShape;
use crate::input::state::Device;
use crate::log::{LOG_LINES, LogCategory, LogLevel, LogLine, LogRing};
use crate::module;
use crate::perf::{FrameRecord, MemoryScopes, PerfClock, PerfState, TagClass};
use crate::platform_facts::{PlatformFacts, ScreenColor};
use crate::player_files::{FileRequest, Folder};
use crate::profiles::{self, ProfileError, ProfileId, ProfileStore, Profiles};
use crate::screen::Screen;
use crate::settings::{FirstLanguage, GameSettings, SETTINGS_KEY, Settings};
use crate::storage::{Storage, StorageError};
use crate::system_keyboard::SystemKeyboard;
use crate::text::{Args, LineSpacing, StyledText, ToArg};
use crate::widgets::WidgetKinds;
use crate::widgets::WidgetLook;
use crate::work::{WorkSlice, WorkTime};

/// [`Storage`] key under which the player's key and controller-button
/// bindings are saved ([`PlayerKeys::to_ron`]).
pub const KEYBINDINGS_KEY: &str = "keybindings";

/// Key in the computer's [`Storage`] (not a profile's) under which the
/// debug view's channels that are on are saved ([`DebugView::to_ron`]),
/// only with debug tools on.
pub const DEBUG_VIEW_KEY: &str = "debug_view";

/// The text key of what help text shows for an action with no key.
pub const NOT_MAPPED_TEXT: &str = "keys.not_mapped";

/// The text key of the arrow keys' name in help text
/// ([`ARROWS`](crate::input::help_keys::ARROWS)).
pub const ARROWS_TEXT: &str = "keys.arrows";

/// The text key of what joins a button chord's two buttons in help text
/// (`A+B`).
pub const CHORD_JOIN_TEXT: &str = "keys.chord_join";

/// The text key of a profile's name when the player hasn't named it:
/// `Player {n}`, made on a first launch.
pub const PROFILE_NUMBERED_TEXT: &str = "profile.numbered";

/// [`Ctx::music_seed`] until the platform sets it.
pub const DEFAULT_MUSIC_SEED: u64 = 0;

/// The game's part of the [`Ctx`], and what the engine reads from the
/// game's data through it: its actions, colors, text, keys, audio
/// manifest and palettes, and the hooks where the game has a say.
#[diagnostic::on_unimplemented(
    message = "`{Self}` is not a game's data: it doesn't implement `GameData`",
    label = "write `impl GameData for {Self}`, or use the engine's `BasicData`",
    note = "a game's data names four types (`Action`, `Colors`, `Voice`, `Settings`) and gives its `lang`, `keymap_def`, `audio_manifest`, `palette_def` and `console`; `theme_def`, `voice_variant` and the rest have defaults",
    note = "`BasicData<UiAction>` is a whole one, read from the game's files, as the template's `Data` is (ADR-0036)",
    note = "the book's chapter: https://shuyi.dev/learn/book/games-and-screens/"
)]
pub trait GameData: Debug + Sized + 'static {
    /// The game's input actions.
    type Action: ActionSet;
    /// The colors the game's code draws with.
    type Colors: ColorSet;
    /// Which of a voiced line's clips plays.
    type Voice: ClipVariant;
    /// The settings the game adds to the engine's, and their saved form.
    type Settings: GameSettings;

    /// Whether a web build asks the browser to keep the game's storage: by
    /// default it does, once, at the first write. A browser may otherwise
    /// clear a site's saves when the disk runs low. Most answer on their own;
    /// Firefox asks the player. A game that wants no such question says
    /// `false`. Nothing off the web. A game on the short path always asks.
    const PERSIST_STORAGE: bool = true;

    /// The screen text by key, in every language.
    fn lang(&self) -> &Lang;

    /// The keymap file: every layout's default keys, the layout picker's
    /// and the controller buttons.
    fn keymap_def(&self) -> &KeymapDef<Self::Action>;

    /// The sound and music cues.
    fn audio_manifest(&self) -> &AudioManifest;

    /// The palette the game starts with, before the settings are read.
    fn palette_def(&self) -> &PaletteDef;

    /// The console the game starts on ([`Ctx::console`]).
    fn console(&self) -> ConsoleSpec;

    /// The text sizes the player picks from
    /// ([`OptionRow::text_size`](crate::screens::options::OptionRow::text_size)),
    /// the first the one a new player has: each the
    /// [`console`](Self::console)'s frame with its cells that many times
    /// bigger and as many fewer ([`TextSize::on`]). By default the
    /// console's own size alone. Sprites and rectangles, placed in pixels,
    /// stay as they are, so lay every screen out from the buffer's size. A
    /// one-bit screen has the console's own size whatever this gives
    /// ([`Ctx::text_sizes`]).
    fn text_sizes(&self) -> Vec<TextSize> {
        vec![OWN_SIZE]
    }

    /// The proportional fonts the game draws text runs in, by id
    /// ([`GlyphBuffer::add_text`], ADR-0178). A game builds its table once,
    /// from the image table it hands the platform as `Look::images`
    /// ([`FontTable::load`]), and keeps it. By default an empty table: a
    /// game that draws only cells sets nothing.
    fn fonts(&self) -> &FontTable {
        &NO_FONTS
    }

    /// The palette of a color `theme`; `None` keeps the palette there is.
    /// By default the game has one palette: always `None`.
    fn theme_def(&self, theme: <Self::Settings as GameSettings>::Theme) -> Option<&PaletteDef> {
        let _ = theme;
        None
    }

    /// The names of the themes the player picks by name
    /// ([`Settings::named_theme`]), beside the palette the game starts
    /// with, in the order a row lists them
    /// ([`OptionRow::theme`](crate::screens::options::OptionRow::theme)).
    /// By default none. On the short path, the game's `themes/` files.
    fn named_themes(&self) -> Vec<&str> {
        Vec::new()
    }

    /// The palette of the theme [`named_themes`](Self::named_themes) calls
    /// `name`; `None` for a name it lacks, and the game then draws with the
    /// palette it has with no theme picked by name.
    fn named_theme(&self, name: &str) -> Option<&PaletteDef> {
        let _ = name;
        None
    }

    /// Which of the game's sound cues the engine's widgets and screens
    /// play for a menu's moves and choices and a cursor's steps: by
    /// default the cues named after what they are
    /// ([`AudioConfig::DEFAULT`]).
    fn audio_config(&self) -> AudioConfig {
        AudioConfig::DEFAULT
    }

    /// The language only a build with debug tools shows (a test pack), if
    /// the game has one: without debug tools it is English.
    fn debug_lang(&self) -> Option<&str> {
        None
    }

    /// Whether the game takes a controller: `true` by default. A game
    /// played with a mouse and keys alone answers `false` (on the short
    /// path, `BasicGame::no_controller` says it). Where the platform has a
    /// keyboard, the engine then shows and asks for keys only
    /// ([`Ctx::shows_controller`]): help text names keys, the Key bindings
    /// screen has no controller side and leaving it needs only a key for
    /// each required action. `shuyi check --target` refuses such a game a
    /// target with no keyboard. A button the keymap file still binds
    /// keeps acting: the engine takes nothing away (ADR-0246).
    fn takes_controller(&self) -> bool {
        true
    }

    /// Whether the game takes a pointer (a mouse, or a finger on a touch
    /// screen): `true` by default. A game played with keys or a controller
    /// alone answers `false` (on the short path, `BasicGame::no_pointer`
    /// says it). [`Game`](crate::Game) then leaves every pointer event out
    /// before anything reads it: moves, the primary button, the wheel and
    /// the other mouse buttons' keys. A click ends no wait for a key,
    /// picks nothing and shows no hand. `shuyi check --target` refuses such
    /// a game a touch-screen target that has neither a keyboard nor a table
    /// of buttons (ADR-0288).
    fn takes_pointer(&self) -> bool {
        true
    }

    /// How the frame fills the window while the player hasn't picked
    /// ([`Settings::scale`] is `None`): by default the settings'
    /// [`GameSettings::DEFAULT_SCALE`]. A game whose settings aren't its own
    /// says it here (on the short path, `BasicGame::scale` does).
    fn default_scale(&self) -> ScaleMode {
        <Self::Settings as GameSettings>::DEFAULT_SCALE
    }

    /// Which language a start shows while the player hasn't picked one
    /// ([`Settings::language`] is `None`): by default the game's language
    /// that fits the system's ([`FirstLanguage::System`]). A game that asks
    /// at first launch opens its own screen while the setting is `None`,
    /// and saves the answer with [`Ctx::change_settings`].
    fn first_language(&self) -> FirstLanguage {
        FirstLanguage::System
    }

    /// The text of a `{name}` placeholder that names a key
    /// ([`Ctx::text_with`]): by default the cursor keys for `{Cursor}` and
    /// the key of the action called `name` ([`text::key_text`]); `None`
    /// leaves it as written.
    ///
    /// [`text::key_text`]: crate::text::key_text
    fn key_text(&self, name: &str, keys: HelpKeys<'_, Self::Action>) -> Option<String> {
        crate::text::key_text(name, keys)
    }

    /// [`key_text`](Self::key_text) in spans, for styled text
    /// ([`Ctx::text_styled`]): by default, the cursor keys as
    /// [`cursor_keys_styled`] gives them where `key_text` gives their
    /// name (the four arrow keys as one [`TextRole::Arrows`] span), else
    /// what `key_text` gives as one [`TextRole::Key`] span. Its plain text
    /// is `key_text`'s.
    ///
    /// [`cursor_keys_styled`]: crate::input::help_keys::cursor_keys_styled
    /// [`TextRole::Arrows`]: crate::text::TextRole::Arrows
    /// [`TextRole::Key`]: crate::text::TextRole::Key
    fn key_text_styled(&self, name: &str, keys: HelpKeys<'_, Self::Action>) -> Option<StyledText> {
        let text = self.key_text(name, keys)?;
        let cursor = crate::input::help_keys::cursor_keys_styled(keys);
        if cursor.plain() == text {
            return Some(cursor);
        }
        let mut key = StyledText::new();
        key.push_key(&text);
        Some(key)
    }

    /// Which clip of a line plays now, where a line has several (who the
    /// player made the hero, say). By default the variant's default: a
    /// line's only clip.
    fn voice_variant(&self) -> Self::Voice {
        Self::Voice::default()
    }

    /// The language whose voice clips play, from the player's settings and
    /// the language text is shown in ([`Ctx::effective_lang`]): a game may
    /// follow the text, or keep a setting of its own for the voices. The
    /// platform asks each frame, and reads that language's voice folder
    /// when the answer changes: the voice playing stops, and the clips
    /// loaded ahead are let go. Without a folder for it the wider
    /// language's is read (`pt` for `pt-BR`), never the source language's
    /// unless the game names it; without any, the game has no voices.
    /// `None`, the default, plays the one folder the game gives its
    /// backend.
    fn voice_lang(
        &self,
        _settings: &Settings<Self::Settings>,
        _shown: &LangCode,
    ) -> Option<LangCode> {
        None
    }

    /// The clips that may be played, from the text of the voice manifest
    /// the platform read: those whose line still says what they say. `Err`
    /// says why the manifest can't be used. By default the game has no
    /// voices, and a manifest is refused.
    // check-text: not player text (warnings for the log)
    fn voices(&self, _manifest: &str) -> Result<Playable<Self::Voice>, String> {
        Err("this game has no voices".to_owned())
    }

    /// Takes what the settings say that the game draws with (a map's look,
    /// say): `before` is what they were (`None` when they were just
    /// loaded). The engine applies the theme itself.
    fn apply_settings(
        &mut self,
        _now: &Settings<Self::Settings>,
        _before: Option<&Settings<Self::Settings>>,
    ) {
    }

    /// How a key's name in styled text is drawn (ADR-0124):
    /// as a key cap in this style, in the palette's
    /// [`KEY`](crate::frame::color::KEY),
    /// [`KEY_BG`](crate::frame::color::KEY_BG) and
    /// [`KEY_EDGE`](crate::frame::color::KEY_EDGE) of whichever theme is
    /// on, or as text with `None`. By default `None`: no game's look
    /// changes until it says.
    fn key_caps(&self) -> Option<KeyCapStyle> {
        None
    }

    /// The cell the frame is cleared to before the screens draw: by
    /// default a blank in the engine's text color on its panel color.
    fn blank_cell(&self, palette: &Palette) -> Cell {
        let text = palette.engine(EngineColor::Text);
        Cell::new(' ', text, palette.engine(EngineColor::Panel))
    }

    /// The wide set `lang`'s text is drawn from first, by the player's
    /// settings: one of the font atlas's named sets
    /// ([`Ctx::wide_fonts`]), for a player who picks the letters they read
    /// best. `None`, the default, is the pack's own
    /// ([`LangInfo::wide_font`](shuyi_assets::lang::LangInfo::wide_font)),
    /// and so is a name the atlas lacks, which is warned of once.
    /// [`Ctx::widths`] and the frame follow the answer from the next frame,
    /// or at once after a change of settings. It changes which shape a
    /// character has, never how wide it is.
    fn wide_font<'a>(
        &'a self,
        settings: &'a Settings<Self::Settings>,
        lang: &LangCode,
    ) -> Option<&'a str> {
        let _ = (settings, lang);
        None
    }

    /// The empty rows between the lines of a wrapped text, by the player's
    /// settings ([`Ctx::line_spacing`]): none by default.
    fn line_spacing(&self, settings: &Settings<Self::Settings>) -> LineSpacing {
        let _ = settings;
        LineSpacing::default()
    }

    /// The [`Storage`] keys the game kept a player's data under before it
    /// had profiles: a first launch with profiles moves them into the
    /// first one ([`profiles::migrate`]). None by default.
    fn keys_before_profiles(&self) -> Vec<String> {
        vec![]
    }

    /// The [`Storage`] key a layout's name was saved under before the
    /// settings held it, if the game had one: still read when the settings
    /// name none, never written.
    fn old_layout_key(&self) -> Option<&'static str> {
        None
    }

    /// The layout used whenever the profile in use has none of its own: at
    /// start, and after a switch to a profile that never chose one. It is
    /// used, not chosen: it isn't saved into the profile's
    /// settings. A layout its keymap file lacks is ignored. By default
    /// `None`: a game with a layout picker opens it
    /// ([`GameHooks::first_key`](crate::GameHooks::first_key)) until the
    /// player picks one.
    fn default_layout(&self) -> Option<Layout> {
        None
    }

    /// The look the engine's box of `kind` is drawn in, given the `look`
    /// its skin built (the engine's lines and colours): the same look
    /// with a [`PanelFrame`] for a picture
    /// frame, a [`TitlePlate`](crate::frame::draw::TitlePlate) behind its
    /// title, or other colours. By default `look` in the game's named
    /// frame for its lines ([`named_look`]: [`nine_slice`](Self::nine_slice)'s
    /// `"panel"` or `"focus"`), so a game frames every engine box by
    /// naming one picture; with no frame named, the engine's lines.
    ///
    /// To follow one of the player's settings, keep it in
    /// [`apply_settings`](Self::apply_settings), which hands them over as
    /// they load and as they are previewed, changed or restored, and read
    /// it here. A value from outside the settings (the game's skin set,
    /// say) is read here itself, not kept in a copy.
    fn panel_look(&self, kind: PanelKind, look: PanelLook) -> PanelLook {
        let _ = kind;
        named_look(self, look)
    }

    /// The picture frame the game calls `name`, if it has one. The engine
    /// asks for two names: [`PANEL_FRAME`] (`"panel"`) for its
    /// single-lined boxes (the options, key bindings, layout picker and
    /// profiles screens' panels, the menu widget and the text box), and
    /// [`FOCUS_FRAME`] (`"focus"`) for its double-lined ones (a question's
    /// box, the name boxes, a key's choices, the layout picked, a
    /// profile's actions), which wear `"panel"` when the game has no
    /// `"focus"` ([`Ctx::panel_frame`]). The default
    /// [`panel_look`](Self::panel_look) puts them on the boxes. None by
    /// default: the engine's lines.
    fn nine_slice(&self, name: &str) -> Option<PanelFrame> {
        let _ = name;
        None
    }

    /// The game's own widgets by kind, so a file of UI builds one by its
    /// name ([`WidgetKinds::build`]). None by default.
    ///
    /// [`WidgetKinds::build`]: crate::widgets::WidgetKinds::build
    fn widget_kinds(&self) -> Option<&WidgetKinds<Self>> {
        None
    }

    /// Paints the focused `row` of one of the engine's boxes the game's way,
    /// over the bar of cells its skin just painted there: a picture behind
    /// it, its text in other colours, a pointer beside it. It gets the
    /// whole `ctx`, so the look can follow the settings, the platform's
    /// graphics tier and the clock. By default it paints nothing, so a game
    /// that sets nothing keeps the engine's bar.
    fn focus_row(_ctx: &Ctx<Self>, _buf: &mut GlyphBuffer, _row: &FocusRow) {}
}

/// The frame `game` names for a box of `style`: [`FOCUS_FRAME`] for a
/// double-lined one if it has it, else [`PANEL_FRAME`]
/// ([`GameData::nine_slice`]).
pub fn named_frame<G: GameData>(game: &G, style: BoxStyle) -> Option<PanelFrame> {
    let focus = match style {
        BoxStyle::Double => game.nine_slice(FOCUS_FRAME),
        _ => None,
    };
    focus.or_else(|| game.nine_slice(PANEL_FRAME))
}

/// `look` in the frame `game` names for its lines ([`named_frame`]), or
/// as it is when it has a frame already or the game names none: what
/// [`GameData::panel_look`] gives by default.
pub fn named_look<G: GameData>(game: &G, look: PanelLook) -> PanelLook {
    if look.frame.is_some() {
        return look;
    }
    look.with_frame(named_frame(game, look.style))
}

/// The fonts of a game that has none ([`GameData::fonts`]).
static NO_FONTS: FontTable = FontTable::new();

/// The one text size of a game that offers no other: its console's own.
const OWN_SIZE: TextSize = TextSize::new("options.value.normal", 1);

/// Whether screens show their idle motion ([`Ctx::idle_motion`]): a
/// switch the platform turns on, and tests leave off. A screen's idle
/// decoration reads [`Ctx::shows_idle_motion`], which is off too while the
/// player's [`Motion`](crate::settings::Motion) is
/// [`Reduced`](crate::settings::Motion::Reduced). The player's setting
/// can't write this switch: the platform sets it, and tests rely on it
/// being off.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum IdleMotion {
    /// Nothing moves by time alone while a screen is left alone: no
    /// screen transition look plays either
    /// ([`Ctx::transition_look`] is dropped, and every change of screen
    /// is a cut), nor a shake or a flash ([`Ctx::shake`] and
    /// [`Ctx::flash`] are dropped), so a test reads end states as they
    /// are.
    #[default]
    Off,
    /// Decoration moves.
    On,
}

/// Whether the platform has a keyboard
/// ([`PlatformFacts::keyboard`](crate::PlatformFacts::keyboard)).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub enum Keyboard {
    /// It does (a computer, a browser): a first key press opens the
    /// game's first-key screen until a layout is chosen
    /// ([`GameHooks::first_key`](crate::GameHooks::first_key)).
    #[default]
    Present,
    /// It has only its own buttons (a console): that screen never opens.
    Absent,
}

/// The "press any key or button" wait ([`Ctx::key_prompt`]): browsers
/// block sound until the player presses a key.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum KeyPrompt {
    /// No prompt (tests that start at a menu).
    #[default]
    Off,
    /// Nothing pressed yet: a screen shows the prompt.
    Waiting,
    /// A key or a controller button has been pressed (on any screen).
    Pressed,
}

/// The platform's session record, as the debug tools see it.
#[derive(Debug, Clone, Copy, Default)]
struct SessionState {
    /// Whether the platform records this run, or plays a record.
    recording: bool,
    /// Whether a debug tool has asked for the session to be saved.
    save: bool,
}

/// Whether the game was asked to stay awake ([`Ctx::keep_awake`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Awake {
    /// It may rest.
    #[default]
    No,
    /// It was asked to.
    Asked,
}

/// The autoload, or singleton: resources shared by every screen, the
/// engine's, and the game's in [`game`](Self::game).
///
/// # Example
///
/// A game's context made from its files, and what a screen reads from it:
/// a line of text in the player's language, a colour of the palette, and
/// the console it draws on.
///
/// ```
/// use shuyi_assets::bundle::{Bundle, Layer};
/// use shuyi_assets::keymap::UiAction;
/// use shuyi_ui::frame::{ConsoleSpec, EngineColor};
/// use shuyi_ui::{BasicData, Ctx};
///
/// # const EN: &[u8] = include_bytes!("basic/template_en.ron");
/// # const ATLAS_PNG: &[u8] = include_bytes!("../../../templates/shuyi-default/base/crates/game/files/font/atlas.png");
/// # const ATLAS_RON: &[u8] = include_bytes!("../../../templates/shuyi-default/base/crates/game/files/font/atlas.ron");
/// # const KEYMAP: &[u8] = include_bytes!("../../../templates/shuyi-default/base/crates/game/files/keymap.ron");
/// # const PALETTE: &[u8] = include_bytes!("../../../templates/shuyi-default/base/crates/game/files/palette.ron");
/// // The game's files, by path: its English, font, keys and palette.
/// static TABLE: &[(&str, &[u8])] = &[
///     ("en.ron", EN),
///     ("font/atlas.png", ATLAS_PNG),
///     ("font/atlas.ron", ATLAS_RON),
///     ("keymap.ron", KEYMAP),
///     ("palette.ron", PALETTE),
/// ];
/// let files = Bundle::new(vec![Layer::table("files", TABLE)]);
/// // A game of the six moves, with no part of its own: `()`.
/// let data = BasicData::<UiAction>::load(files, ConsoleSpec::text(48, 24), |_| Ok(())).unwrap();
/// let ctx = Ctx::new(data).unwrap();
///
/// assert_eq!(ctx.text("title.subtitle"), "made with Shuyi Engine");
/// let ink = ctx.palette.engine(EngineColor::Text);
/// assert_ne!(ink, ctx.palette.engine(EngineColor::Panel));
/// assert_eq!(ctx.console, ConsoleSpec::text(48, 24));
/// ```
#[derive(Debug)]
#[doc(alias = "autoload")]
#[doc(alias = "Singleton")]
pub struct Ctx<G: GameData> {
    /// The game's data and state, which its screens share.
    pub game: G,
    /// Named colors, from the game's palette and the color theme in the
    /// settings.
    pub palette: Palette,
    /// The console the frame is drawn on: the game's
    /// ([`GameData::console`]) unless a front end sets its own before the
    /// [`Game`](crate::Game) starts, at the text size the player picked:
    /// the game changes it with
    /// [`Settings::text_size`], so a screen reads it each time and never
    /// keeps it.
    pub console: ConsoleSpec,
    /// How many times its size the font is drawn on `console`.
    glyph_scale: u8,
    /// Which characters take two cells of the console: those the font
    /// atlas has wide, where no language says more. Nothing is wide here;
    /// the platform sets the atlas's when the game has loaded
    /// ([`Game::set_widths`](crate::Game::set_widths)).
    widths: CellWidths,
    /// [`widths`](Self::widths) in each language, the source's and each
    /// pack's: its wide set and its punctuation's width ([`Lang::widths`]).
    lang_widths: BTreeMap<LangCode, CellWidths>,
    /// The wide set the game picks over the pack's
    /// ([`GameData::wide_font`]).
    wide_pick: WidePick,
    /// The active key bindings, for help text that names keys: the chosen
    /// layout's with the player's changes, or the layout picker's
    /// ([`Keymap::layout_picker`]) until one is chosen. Change it with
    /// [`use_layout`](Self::use_layout),
    /// [`choose_layout`](Self::choose_layout) or
    /// [`set_layout_bindings`](Self::set_layout_bindings), never directly.
    pub keymap: Keymap<G::Action>,
    /// What the player pressed last, the keyboard or a controller, so help
    /// text names keys or that pad's buttons ([`help_keys`]). `Game` keeps
    /// it up to date from the input, starting from the one set here when
    /// it starts (the keyboard, unless a front end without one sets its
    /// pad).
    ///
    /// [`help_keys`]: Self::help_keys
    pub device: Device,
    /// The layout in use; `None` until the player has picked one.
    layout: Option<Layout>,
    /// Where [`layout`](Self::layout) came from: a new storage works out
    /// again one that came from the profile and the game's default.
    layout_from: LayoutFrom,
    /// The player's key bindings for every layout and their controller
    /// buttons, loaded from `storage`.
    player_keys: PlayerKeys<G::Action>,
    /// The lines logged and not yet taken ([`log`](Self::log)).
    log_lines: LogRing,
    /// The clock and what this frame measured ([`span`](Self::span)).
    perf: PerfState,
    /// Where saves and settings persist: a
    /// [`MemoryStorage`](crate::storage::MemoryStorage) until the platform
    /// swaps in its own with [`with_storage`](Self::with_storage).
    ///
    /// It reads and writes the keys of the profile in use: its settings,
    /// key bindings and whatever the game keeps per player.
    /// [`computer`](ProfileStore::computer) is the storage of what stays
    /// with the computer.
    pub storage: ProfileStore,
    /// The player profiles and the one in use, loaded from the computer's
    /// storage. Change them with [`switch_profile`](Self::switch_profile),
    /// [`add_profile`](Self::add_profile),
    /// [`rename_profile`](Self::rename_profile) and
    /// [`delete_profile`](Self::delete_profile), which save them.
    profiles: Profiles,
    /// The player's settings, loaded from `storage`. Change them with
    /// [`change_settings`](Self::change_settings), which saves them, or
    /// with [`preview_settings`](Self::preview_settings), which doesn't,
    /// then [`keep_settings`](Self::keep_settings) or
    /// [`restore_settings`](Self::restore_settings).
    settings: Settings<G::Settings>,
    /// The settings as `storage` holds them: what was loaded or last
    /// written. [`settings`](Self::settings) differs from it while a
    /// previewed change is neither kept nor put back.
    stored_settings: Settings<G::Settings>,
    /// What couldn't be read, and so is never written over.
    unread: Unread,
    /// The serial of the latest change of the frame cap in the settings
    /// ([`frame_cap_status`](Self::frame_cap_status)): 0 until one.
    frame_cap_serial: u32,
    /// The platform's last report of its pacing; `None` until one.
    pacing: Option<Pacing>,
    /// Whether the game was asked to stay awake since the platform last
    /// took it ([`keep_awake`](Self::keep_awake)).
    awake: Awake,
    /// Whether debug tools are offered: the Debug action
    /// ([`GameHooks::debug`](crate::GameHooks::debug)) and whatever else
    /// the game offers only to developers. On in debug builds and with the
    /// `debug-tools` feature ([`DEBUG_TOOLS`](crate::DEBUG_TOOLS)).
    pub debug_tools: bool,
    /// The platform's session record, as the debug tools see it.
    session: SessionState,
    /// The requests about the player's files made since the platform last
    /// took them ([`offer_file`](Self::offer_file)), oldest first.
    file_requests: Vec<FileRequest>,
    /// Which channels of the debug view are on (none at first), and which
    /// the running screens have offered (ADR-0085): read from the
    /// computer's storage by [`with_storage`](Self::with_storage) with
    /// debug tools on. Turn one on with
    /// [`set_debug_channel`](Self::set_debug_channel), which saves it; a
    /// change made here directly isn't saved.
    pub debug_view: DebugView,
    /// Whether screens show their idle motion. Off here, so a screen left
    /// alone in a test looks the same a moment later; the platform turns
    /// it on. A screen's idle decoration reads
    /// [`shows_idle_motion`](Self::shows_idle_motion), which the player's
    /// [`Motion`](crate::settings::Motion) turns off too: the setting can't
    /// write this field, which the platform sets and tests rely on being
    /// off.
    pub idle_motion: IdleMotion,
    /// Sounds and music screens ask for this frame, e.g.
    /// `ctx.audio.play_sound("click")`. `Game` passes them to the
    /// platform.
    pub audio: AudioQueue<G::Voice>,
    /// The sound groups, and which cue plays in which
    /// ([`sound_groups`](Self::sound_groups)).
    pub(crate) sound_groups: SoundGroups,
    /// Where the music that is sounding is in its track, for a screen that
    /// keeps time with it. `None` in silence: nothing asked for, the track
    /// still loading, its file missing, or a track played once that has
    /// ended. Of two tracks sounding (a crossfade) it is the newest:
    /// the old one until the new one has loaded. The platform
    /// reports it each frame through
    /// [`Game::set_music_playing`](crate::Game::set_music_playing).
    pub music_clock: Option<MusicClock>,
    /// The voice clips that may be played: none until the platform hands
    /// over a manifest ([`set_voice_manifest`](Self::set_voice_manifest)).
    voices: Playable<G::Voice>,
    /// The line whose voice clip the platform last said is sounding
    /// ([`voice_playing`](Self::voice_playing)).
    pub(crate) voice_playing: Option<LineId>,
    /// Seeds random music picks (e.g. a track from a pool), kept apart
    /// from any simulation's randomness. A fixed [`DEFAULT_MUSIC_SEED`]
    /// here, so tests are repeatable; the platform sets it from the clock
    /// at startup so each launch picks differently.
    pub music_seed: u64,
    /// Random music picks made so far, mixed into
    /// [`music_seed`](Self::music_seed) so each pick rolls afresh
    /// ([`pick_music`](Self::pick_music)).
    music_picks: u64,
    /// Seconds the game has been running: the sum of every frame's time
    /// (`Game` adds it), none while the debug pause holds. In whole
    /// milliseconds it is [`clock_ms`](Self::clock_ms), the clock a clip
    /// plays on.
    pub clock_s: f64,
    /// The system's time, if the platform gives it
    /// ([`wall_time`](Self::wall_time)).
    wall_time: Option<WallTime>,
    /// How long a frame may run work cut in slices, if the platform says
    /// ([`work_time`](Self::work_time)).
    work_slice: Option<WorkSlice>,
    /// Whether a screen waits for a key press before going on (and before
    /// playing music). Off here; the platform sets
    /// [`KeyPrompt::Waiting`], and `Game` moves it on to
    /// [`KeyPrompt::Pressed`] at the first key or button press.
    pub key_prompt: KeyPrompt,
    /// Whether the device's crank is folded away, as the platform said
    /// last: a screen whose required action is on the crank then gets a
    /// hint to unfold it.
    pub crank_docked: bool,
    /// Where the game runs: the target's id, whether the game may quit,
    /// whether its window goes full screen and back, and the keyboard,
    /// pointer and touch screen the device has. The `desktop` target's
    /// here ([`PlatformFacts::default`]); the platform hands over its own
    /// before the [`Game`](crate::Game) starts (a front end without a
    /// keyboard sets the [`device`](Self::device) it has too). Screens
    /// read it; a game's rules never do.
    pub platform: PlatformFacts,
    /// The system's own keyboard for a text box (a console's, Steam's on
    /// the Steam Deck), if the platform has one: absent here, and the
    /// platform's `App` says so before every frame.
    pub system_keyboard: SystemKeyboard,
    /// The characters the game's font draws, for a text box to refuse a
    /// letter that would show as the atlas's fallback glyph: `None`, the
    /// default, draws every one. The platform's `App` fills it from its
    /// look's font atlas once the game has loaded, and again when its
    /// files change ([`FontAtlasDef::drawn`]), through
    /// [`Game::set_font_chars`](crate::Game::set_font_chars), which draws
    /// the frame again; a test that needs a font sets it.
    ///
    /// [`FontAtlasDef::drawn`]: shuyi_assets::font::FontAtlasDef::drawn
    pub font_chars: Option<BTreeSet<char>>,
    /// Whether a text box takes typed text this frame
    /// ([`takes_text`](Self::takes_text)).
    taking_text: bool,
    /// The cursor shape a screen asked for this frame
    /// ([`set_cursor`](Self::set_cursor)).
    cursor: Option<CursorShape>,
    /// The language screen text is shown in: the one the player picked
    /// ([`Settings::language`]), else the game's pick at start
    /// ([`GameData::first_language`]: by default the game's language that
    /// fits the system's, [`PlatformFacts::languages`], else the source,
    /// [`Lang::source_lang`]). It is set again when the settings load,
    /// when the language in them changes and when the system's languages
    /// arrive ([`set_system_languages`](Self::set_system_languages)); a
    /// change to another setting leaves it as a tool set it. The game's
    /// debug language ([`GameData::debug_lang`]) counts only with
    /// [`debug_tools`](Self::debug_tools) on; anywhere else it is the
    /// source.
    pub lang: LangCode,
    /// The installed modules' states and debug menu entries.
    pub(crate) modules: module::States<G>,
    /// The hot reloads that failed ([`note_reload`](Self::note_reload)).
    reload_errors: module::ReloadErrors,
    /// The first screen the game starts over at, if a module asked
    /// ([`restart`](Self::restart)).
    restart: Option<FirstScreen<G>>,
    /// The screen transition look asked for since `Game` last took one
    /// ([`transition_look`](Self::transition_look)).
    transition_look: Option<TransitionLook>,
    /// The shakes asked for since `Game` last took them
    /// ([`shake`](Self::shake)).
    shakes: Vec<Shake>,
    /// The flash asked for since `Game` last took one
    /// ([`flash`](Self::flash)).
    flash: Option<Flash>,
    /// The faults of the text asked for, while a tool collects them
    /// ([`collect_text_faults`](Self::collect_text_faults)). A cell, as
    /// [`text`](Self::text) takes `&self`.
    faults: RefCell<Option<Vec<TextFault>>>,
}

/// Whether the platform has handed over the font atlas's widths.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Atlas {
    #[default]
    Unknown,
    Known,
}

/// The wide set the game picks over the pack's ([`GameData::wide_font`]).
#[derive(Debug, Default)]
struct WidePick {
    /// The widths with the picked set, and the language they are for.
    widths: Option<(LangCode, CellWidths)>,
    /// The names the atlas lacks, each warned of once.
    warned: BTreeSet<String>,
    atlas: Atlas,
}

/// Where the layout in use came from ([`Ctx::layout`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LayoutFrom {
    /// The game set it ([`Ctx::use_layout`]), or none is set yet.
    Game,
    /// Worked out from the profile's saved layout, else the game's
    /// [default](GameData::default_layout).
    Profile,
}

/// Why each store couldn't be read when it was last loaded, if it couldn't.
/// What it holds is unknown, so a write would lose it: until a load works,
/// each write is refused with this error.
#[derive(Debug, Default)]
struct Unread {
    settings: Option<StorageError>,
    keys: Option<StorageError>,
    debug_view: Option<StorageError>,
}

/// Refuses a write over what couldn't be read, with why.
fn writable(unread: Option<&StorageError>) -> Result<(), StorageError> {
    unread.map_or(Ok(()), |e| Err(e.clone()))
}

/// What makes the screen a game starts over at ([`Ctx::restart`]).
type FirstScreen<G> = fn(&mut Ctx<G>) -> Box<dyn Screen<G>>;

impl<G: GameData> Ctx<G> {
    /// The shared context over the game's part. Fails with the names of
    /// the colors the game's palette lacks. Starts with a
    /// [`MemoryStorage`](crate::storage::MemoryStorage), the default
    /// settings and no layout chosen: the game's
    /// [default layout](GameData::default_layout) in use if it has one,
    /// else the layout picker's keys.
    pub fn new(game: G) -> Result<Self, Vec<&'static str>> {
        let palette = Palette::new::<G::Colors>(game.palette_def())?;
        let keymap = Keymap::layout_picker(game.keymap_def());
        let settings = Settings::default();
        let mut audio = AudioQueue::new(game.audio_config());
        audio.set_manifest(game.audio_manifest());
        let sound_groups = SoundGroups::new(&game.audio_config(), game.audio_manifest());
        let profiles = Profiles::first(&numbered_profile(game.lang(), ProfileId::FIRST.get()));
        let lang = game.lang().source_lang().code.clone();
        let mut ctx = Self {
            console: game.console(),
            glyph_scale: 1,
            widths: CellWidths::NARROW,
            lang_widths: lang_widths(game.lang(), &CellWidths::NARROW),
            wide_pick: WidePick::default(),
            game,
            palette,
            keymap,
            device: Device::default(),
            layout: None,
            layout_from: LayoutFrom::Game,
            player_keys: PlayerKeys::default(),
            log_lines: LogRing::new(LOG_LINES),
            perf: PerfState::default(),
            storage: ProfileStore::default(),
            profiles,
            stored_settings: settings.clone(),
            settings,
            unread: Unread::default(),
            frame_cap_serial: 0,
            pacing: None,
            awake: Awake::No,
            debug_tools: crate::DEBUG_TOOLS,
            session: SessionState::default(),
            file_requests: Vec::new(),
            debug_view: DebugView::default(),
            idle_motion: IdleMotion::Off,
            audio,
            sound_groups,
            music_clock: None,
            voices: Playable::default(),
            voice_playing: None,
            music_seed: DEFAULT_MUSIC_SEED,
            music_picks: 0,
            clock_s: 0.0,
            wall_time: None,
            work_slice: None,
            key_prompt: KeyPrompt::Off,
            crank_docked: false,
            platform: PlatformFacts::default(),
            system_keyboard: SystemKeyboard::default(),
            font_chars: None,
            taking_text: false,
            cursor: None,
            lang,
            modules: module::States::default(),
            reload_errors: module::ReloadErrors::default(),
            restart: None,
            transition_look: None,
            shakes: Vec::new(),
            flash: None,
            faults: RefCell::new(None),
        };
        if ctx.default_layout().is_some() {
            ctx.resolve_layout();
        }
        Ok(ctx)
    }

    /// The game's [default layout](GameData::default_layout), if its
    /// keymap file holds it.
    fn default_layout(&self) -> Option<Layout> {
        let def = self.game.keymap_def();
        self.game.default_layout().filter(|l| def.has_layout(*l))
    }

    /// Whether a screen's idle decoration moves: [idle
    /// motion](Self::idle_motion) is on and the player's
    /// [`Motion`](crate::settings::Motion) is
    /// [`Full`](crate::settings::Motion::Full).
    pub fn shows_idle_motion(&self) -> bool {
        self.idle_motion == IdleMotion::On && self.settings.motion == crate::settings::Motion::Full
    }

    /// Milliseconds the game has been running: [`clock_s`](Self::clock_s)
    /// to the nearest whole millisecond, so it never drifts from it. The
    /// one clock a clip plays on (ADR-0198): a screen keeps the clock its
    /// clip started at and passes the difference to
    /// [`frame_at`](shuyi_assets::anim::frame_at), and a grid screen puts
    /// it in its scene's `MapScene::clock_ms`. A clock below 0 (one a test
    /// set) is 0.
    #[must_use]
    pub fn clock_ms(&self) -> u64 {
        crate::ease::millis_f64(self.clock_s)
    }

    /// The text sizes the player picks from here: the game's
    /// ([`GameData::text_sizes`]), or the console's own alone on a one-bit
    /// screen ([`PlatformFacts::screen`]), whose cells can't grow, and for
    /// a game that gives none.
    pub fn text_sizes(&self) -> Vec<TextSize> {
        if self.platform.screen == ScreenColor::OneBit {
            return vec![OWN_SIZE];
        }
        let mut sizes = self.game.text_sizes();
        if sizes.is_empty() {
            sizes.push(OWN_SIZE);
        }
        sizes
    }

    /// How many console pixels wide and high a pixel of the font is now, at
    /// the text size the player picked: the frame's
    /// ([`GlyphBuffer::glyph_scale`](crate::frame::GlyphBuffer::glyph_scale)),
    /// for a widget that measures a text run before it has the frame to
    /// draw it in ([`measure_scaled`](crate::frame::text::measure_scaled)).
    pub fn glyph_scale(&self) -> u8 {
        self.glyph_scale
    }

    /// Puts the console at the text size the player picked, the first one
    /// if there is none so far down the list, given the console at its own
    /// size, `own`: whether that changed it.
    pub(crate) fn use_text_size(&mut self, own: ConsoleSpec) -> bool {
        let sizes = self.text_sizes();
        let picked = sizes.get(usize::from(self.settings.text_size));
        let size = picked.or(sizes.first()).copied().unwrap_or(OWN_SIZE);
        let before = (self.console, self.glyph_scale);
        (self.console, self.glyph_scale) = size.on(own);
        before != (self.console, self.glyph_scale)
    }

    /// The system's time now, for a save to hold when it was written
    /// (ADR-0275), so the next load knows the time away
    /// ([`away_since`](Self::away_since)). `None` where the platform gives
    /// none: the test Harness and the tools until they are given one, so
    /// every run of them is the same. A session record keeps it.
    ///
    /// The player may set it, and it may go back: nothing on the screen is
    /// timed by it ([`clock_ms`](Self::clock_ms) is for that), and rules
    /// never see it.
    #[must_use]
    pub fn wall_time(&self) -> Option<WallTime> {
        self.wall_time
    }

    /// Gives the context the system's time: the platform's part, each frame.
    pub fn set_wall_time(&mut self, now: Option<WallTime>) {
        self.wall_time = now;
    }

    /// The time this frame has for work cut in slices, from now
    /// ([`TimedTurns::update`](crate::TimedTurns::update) takes it): none
    /// past the first slice where the platform gives none, as in the test
    /// Harness, the tools and a run being recorded or played back, so they
    /// do the same work in the same frames every time.
    #[must_use]
    pub fn work_time(&self) -> WorkTime {
        self.work_slice.map_or(WorkTime::none(), WorkSlice::start)
    }

    /// Says how long a frame may run work cut in slices: the platform's
    /// part, each frame.
    pub fn set_work_slice(&mut self, slice: Option<WorkSlice>) {
        self.work_slice = slice;
    }

    /// How long the player was away, for a game that has just loaded a save
    /// written at `written`: whole seconds, at most `limit_seconds` (the
    /// game's data says it). The game hands it to its rules as one command,
    /// once, and saves again with the new time.
    ///
    /// It is 0 when nothing is known (no `written` in the save, or no clock
    /// here), and when the clock was set back.
    #[must_use]
    pub fn away_since(&self, written: Option<WallTime>, limit_seconds: u64) -> AwayFor {
        match (self.wall_time, written) {
            (Some(now), Some(written)) => now.away_since(written, limit_seconds),
            _ => AwayFor(0),
        }
    }

    /// Which characters take two cells of the console, for a screen that
    /// measures text before it has the frame to draw it in
    /// ([`text_width`](shuyi_assets::lang::text_width)): the font atlas's
    /// in the language text is shown in ([`effective_lang`]), as that
    /// language has them ([`Lang::widths`]: its wide set, and its
    /// punctuation wide or not, a pack's or the source's). The frame's
    /// ([`GlyphBuffer::widths`](crate::frame::GlyphBuffer::widths)) follow
    /// them at each drawing.
    ///
    /// [`effective_lang`]: Self::effective_lang
    pub fn widths(&self) -> &CellWidths {
        let lang = self.effective_lang();
        if let Some((picked_for, widths)) = &self.wide_pick.widths
            && picked_for == lang
        {
            return widths;
        }
        self.pack_widths(lang)
    }

    /// [`widths`](Self::widths) in `lang` as its pack has them, whatever
    /// wide set the game picks.
    fn pack_widths(&self, lang: &LangCode) -> &CellWidths {
        self.lang_widths
            .get(lang)
            .or_else(|| {
                // A language with no pack of its own: its chain's.
                let chain = self.game.lang().chain(lang);
                chain.iter().find_map(|code| self.lang_widths.get(code))
            })
            .unwrap_or(&self.widths)
    }

    /// The names of the font atlas's wide sets, in name order, for the
    /// game's options row ([`GameData::wide_font`]): none until the
    /// platform has handed over the atlas's widths.
    pub fn wide_fonts(&self) -> Vec<&str> {
        self.widths.atlas_wide_sets().collect()
    }

    /// The empty rows between the lines of a wrapped text now
    /// ([`GameData::line_spacing`]).
    pub fn line_spacing(&self) -> LineSpacing {
        self.game.line_spacing(&self.settings)
    }

    /// Asks the game which wide set to draw from
    /// ([`GameData::wide_font`]). It allocates only where the answer
    /// changed.
    pub(crate) fn refresh_wide_font(&mut self) {
        let lang = self.effective_lang();
        let name = self.game.wide_font(&self.settings, lang);
        // Before the atlas's widths are known, so are its sets: no pick,
        // and no warning.
        let name = name.filter(|_| self.wide_pick.atlas == Atlas::Known);
        let (widths, unknown) = match name {
            None => (None, None),
            Some(name) if self.widths.atlas_wide_sets().any(|set| set == name) => {
                if let Some((picked_for, widths)) = &self.wide_pick.widths
                    && picked_for == lang
                    && widths.wide_font() == Some(name)
                {
                    return;
                }
                let own = self.pack_widths(lang);
                let punctuation = own.wide_punctuation();
                let picked = own.clone().in_lang(Some(name), punctuation);
                (Some((lang.clone(), picked)), None)
            }
            Some(name) => {
                let new = !self.wide_pick.warned.contains(name);
                (None, new.then(|| name.to_owned()))
            }
        };
        self.wide_pick.widths = widths;
        if let Some(name) = unknown {
            let why = format!(
                "wide_font: the font atlas has no wide set {name:?}, using the language's own"
            );
            self.wide_pick.warned.insert(name);
            self.log(LogLevel::Warn, LogCategory::Assets, why);
        }
    }

    /// Whether the game's font draws `c` ([`font_chars`](Self::font_chars)):
    /// always, without a set.
    pub fn font_draws(&self, c: char) -> bool {
        self.font_chars
            .as_ref()
            .is_none_or(|chars| chars.contains(&c))
    }

    /// The pages of the name grid in the language text is shown in
    /// ([`effective_lang`](Self::effective_lang)): the `name_grid` of the
    /// first pack along its chain ([`Lang::chain`]) that has one, else the
    /// one `Latin` page (the source's, English's).
    pub fn name_grid(&self) -> &[GridPage] {
        const LATIN: &[GridPage] = &[GridPage::Latin];
        let lang = self.game.lang();
        lang.chain(self.effective_lang())
            .iter()
            .filter_map(|code| lang.pack(code))
            .map(|pack| pack.info.name_grid.as_slice())
            .find(|pages| !pages.is_empty())
            .unwrap_or(LATIN)
    }

    /// Marks that a text box takes typed text this frame: a platform with
    /// an input method (the IME a Japanese or Chinese player types with)
    /// turns it on only then ([`FrameOutput::typing`]). A text box calls
    /// it each frame it is open and typed in, as
    /// [`NameBox::handle`](crate::widgets::name_entry::NameBox::handle)
    /// does; the [`Game`](crate::Game) clears it before the screens
    /// update.
    ///
    /// [`FrameOutput::typing`]: crate::FrameOutput::typing
    pub fn takes_text(&mut self) {
        self.taking_text = true;
    }

    /// Whether a text box took typed text this frame
    /// ([`takes_text`](Self::takes_text)).
    pub fn is_taking_text(&self) -> bool {
        self.taking_text
    }

    /// Clears the [`takes_text`](Self::takes_text) mark, before the
    /// screens update.
    pub(crate) fn clear_taking_text(&mut self) {
        self.taking_text = false;
    }

    /// Asks for the system's cursor to take `shape` this frame, in place
    /// of the hand over a hit area and the arrow elsewhere
    /// ([`CursorShape`]): a text field the pointer is over asks for
    /// [`CursorShape::Text`], a drag for [`CursorShape::Grab`]. A screen
    /// calls it each frame it wants the shape, in its update; the
    /// [`Game`](crate::Game) clears it before the screens update, so the
    /// next frame is the hand and the arrow again. Of two asks in a frame,
    /// the last one counts. A target with no cursor ignores it.
    pub fn set_cursor(&mut self, shape: CursorShape) {
        self.cursor = Some(shape);
    }

    /// The cursor shape a screen asked for this frame
    /// ([`set_cursor`](Self::set_cursor)), if one did.
    pub fn cursor_asked(&self) -> Option<CursorShape> {
        self.cursor
    }

    /// Clears the [`set_cursor`](Self::set_cursor) ask, before the screens
    /// update.
    pub(crate) fn clear_cursor(&mut self) {
        self.cursor = None;
    }

    /// The look the engine's box of `kind` is drawn in, from the `look`
    /// its skin built: the game's say ([`GameData::panel_look`]). Every
    /// engine skin that draws a box asks this first.
    ///
    /// ```
    /// use shuyi_ui::frame::draw::{PanelKind, PanelLook};
    /// use shuyi_ui::frame::{BoxStyle, Rgb};
    /// let ctx = shuyi_ui::toy::ctx();
    /// let look = PanelLook::new(BoxStyle::Single, Rgb::new(255, 255, 255), Rgb::new(0, 0, 0));
    /// // A game that sets nothing keeps the engine's look.
    /// assert_eq!(ctx.panel_look(PanelKind::Options, look), look);
    /// ```
    pub fn panel_look(&self, kind: PanelKind, look: PanelLook) -> PanelLook {
        self.game.panel_look(kind, look)
    }

    /// The look the engine's painters draw in on this screen
    /// ([`PlatformFacts::screen`]): [`WidgetLook::ONE_BIT`] on a black and
    /// white one, else [`WidgetLook::GLYPH`].
    ///
    /// ```
    /// use shuyi_ui::widgets::WidgetLook;
    /// // The toy's screen has colours.
    /// assert_eq!(shuyi_ui::toy::ctx().widget_look(), WidgetLook::GLYPH);
    /// ```
    pub const fn widget_look(&self) -> WidgetLook {
        match self.platform.screen {
            ScreenColor::OneBit => WidgetLook::ONE_BIT,
            ScreenColor::Color => WidgetLook::GLYPH,
        }
    }

    /// The picture frame the game names for a box drawn in `style`
    /// ([`GameData::nine_slice`]): `"focus"` for
    /// [`BoxStyle::Double`], falling back to `"panel"`, which every other
    /// style wears. None when the game names neither.
    ///
    /// ```
    /// use shuyi_ui::frame::BoxStyle;
    /// let ctx = shuyi_ui::toy::ctx();
    /// // The toy names no frame.
    /// assert_eq!(ctx.panel_frame(BoxStyle::Double), None);
    /// ```
    pub fn panel_frame(&self, style: BoxStyle) -> Option<PanelFrame> {
        named_frame(&self.game, style)
    }

    /// Hands the focused `row` an engine skin just painted as a bar to the
    /// game, to paint its own way ([`GameData::focus_row`]). Every engine
    /// skin that paints a focused row as a bar asks this after it.
    ///
    /// ```
    /// use shuyi_ui::frame::draw::{FocusRow, PanelKind};
    /// use shuyi_ui::frame::{Cell, GlyphBuffer, Rect, Rgb};
    /// let ctx = shuyi_ui::toy::ctx();
    /// let black = Rgb::new(0, 0, 0);
    /// let mut buf = GlyphBuffer::new(8, 1, Cell::new(' ', black, black));
    /// let row = FocusRow::new(PanelKind::Options, Rect::new(0, 0, 5, 1), black);
    /// ctx.focus_row(&mut buf, &row);
    /// // A game that sets nothing keeps the engine's bar.
    /// assert!(buf.items().is_empty());
    /// ```
    pub fn focus_row(&self, buf: &mut GlyphBuffer, row: &FocusRow) {
        G::focus_row(self, buf, row);
    }

    /// `label` as the focused bar of a box of `kind` from column `x` of row
    /// `y` ([`GlyphBuffer::bar_label`], in `fg` on `bar`), then handed to the
    /// game ([`focus_row`](Self::focus_row)) with `bg`, the box's inside.
    /// Returns the cells written, as `bar_label` does.
    pub(crate) fn focus_bar(
        &self,
        buf: &mut GlyphBuffer,
        (kind, bg): (PanelKind, Rgb),
        (x, y): (i32, i32),
        label: &str,
        (fg, bar): (Rgb, Rgb),
    ) -> u16 {
        let written = buf.bar_label(x, y, label, fg, bar);
        // The bar's whole width, a space each side: the buffer clips it.
        let cells = Rect::new(x, y, buf.text_cells(label) + 2, 1);
        self.focus_row(buf, &FocusRow::new(kind, cells, bg));
        written
    }

    /// [`widths`](Self::widths) as a frame with this context's
    /// [key caps](Self::key_caps) measures text: with a cap's extra cells
    /// and the arrow cluster's picture's. What a screen wraps or lines up
    /// styled text with before it has the frame.
    pub fn frame_widths(&self) -> CellWidths {
        KeyCaps::frame_widths(self.widths().clone(), self.key_caps().as_ref())
    }

    /// How the frame draws a key's name in styled text: as the game's key
    /// caps ([`GameData::key_caps`]) in the palette's colours, placed by
    /// the font's ink ([`widths`](Self::widths)); `None` where the game
    /// has none, and on a one-bit screen ([`PlatformFacts::screen`])
    /// unless its style is drawn there ([`KeyCapStyle::one_bit`]).
    pub fn key_caps(&self) -> Option<KeyCaps> {
        let style = self.game.key_caps()?;
        if self.platform.screen == ScreenColor::OneBit && !style.one_bit {
            return None;
        }
        let caps = KeyCaps::new(style, &self.palette, self.widths(), self.console);
        Some(caps.with_glyph_scale(self.glyph_scale))
    }

    /// Sets the font atlas's widths, which [`widths`](Self::widths) are
    /// made of in each language: only with the frame's, by
    /// [`Game::set_widths`](crate::Game::set_widths).
    pub(crate) fn set_widths(&mut self, widths: CellWidths) {
        self.lang_widths = lang_widths(self.game.lang(), &widths);
        self.widths = widths;
        self.wide_pick.atlas = Atlas::Known;
        self.wide_pick.widths = None;
        self.refresh_wide_font();
    }

    /// Takes the game's languages again after the game changed them
    /// ([`GameData::lang`]), as a reload does: the widths of each
    /// language's text ([`widths`](Self::widths)), and the language in use
    /// ([`lang`](Self::lang)), which a language new among them may be: the
    /// player's pick, else the game's at start.
    pub fn refresh_languages(&mut self) {
        self.lang_widths = lang_widths(self.game.lang(), &self.widths);
        self.wide_pick.widths = None;
        self.pick_lang();
        self.refresh_wide_font();
    }

    /// Asks the game to start over at the screen `first` makes, on this
    /// context: every screen is dropped, with its sounds, and `first`'s is
    /// the only one; the settings, the profile, the layout and the
    /// player's bindings stay. For a module whose data changed under the
    /// screens (a reloaded map, which no screen built from the old one can
    /// follow). Asked from [`Module::reloaded`](module::Module::reloaded),
    /// it is honoured once every module's hook has run
    /// ([`Game::reloaded`](crate::Game::reloaded)); asked anywhere else, at
    /// the start of the next frame. Asked twice before then, the game
    /// starts over once, at the last one's screen.
    pub fn restart(&mut self, first: fn(&mut Self) -> Box<dyn Screen<G>>) {
        self.restart = Some(first);
    }

    /// The restart asked for ([`restart`](Self::restart)), if one was: it
    /// is asked no more.
    pub(crate) fn take_restart(&mut self) -> Option<FirstScreen<G>> {
        self.restart.take()
    }

    /// Paints the next change of screen as `look` (ADR-0230): a screen
    /// asks in the update in which it returns its
    /// [`Transition`](crate::screen::Transition), as it asks for a sound.
    /// [`Game`](crate::Game) plays it from the last frame drawn, and while
    /// it plays no screen gets a press. Asked with no change of screen, it
    /// plays between the last frame and the next all the same (a screen
    /// that changes all it shows). Asked twice before the next frame is
    /// drawn, the last one plays. With [idle motion](Self::idle_motion)
    /// off (every Harness, by default) it is dropped: the change is a cut.
    ///
    /// ```ignore
    /// let black = ctx.palette.engine(EngineColor::Background);
    /// ctx.transition_look(TransitionLook::fade(400, black));
    /// Transition::Replace(Box::new(Play::new(ctx)))
    /// ```
    pub fn transition_look(&mut self, look: TransitionLook) {
        self.transition_look = Some(look);
    }

    /// The look asked for ([`transition_look`](Self::transition_look)), if
    /// one was: it is asked no more.
    pub(crate) fn take_transition_look(&mut self) -> Option<TransitionLook> {
        self.transition_look.take()
    }

    /// Shakes the whole frame with `shake` (ADR-0230 §3): a screen asks as
    /// it asks for a sound, on a hit, a fall, a door slammed. The shakes
    /// asked add up, and [`Game`](crate::Game) plays them from the next
    /// frame drawn, the frame moved by whole console pixels until the
    /// trauma has fallen to nothing ([`FrameShake`](crate::frame::shake::FrameShake)).
    /// The player's settings rule it: each shake's trauma is scaled by
    /// [`Settings::shake_strength`] (0 asks for none), and under
    /// [`Motion::Reduced`](crate::settings::Motion::Reduced) nothing
    /// shakes. With [idle motion](Self::idle_motion) off (every Harness,
    /// by default) it is dropped. It changes what is painted, never what
    /// happened.
    ///
    /// ```
    /// use shuyi_ui::frame::shake::Shake;
    /// let mut ctx = shuyi_ui::toy::ctx();
    /// // A hit: half the trauma, up to 2 console pixels.
    /// ctx.shake(Shake::new(500).with_max_px(2));
    /// ```
    pub fn shake(&mut self, shake: Shake) {
        self.shakes.push(shake);
    }

    /// The shakes asked for ([`shake`](Self::shake)), in order: they are
    /// asked no more.
    pub(crate) fn take_shakes(&mut self) -> Vec<Shake> {
        core::mem::take(&mut self.shakes)
    }

    /// Flashes the whole frame with `flash`: a veil of its colour over
    /// everything, fading from its strength to nothing over its time
    /// ([`Flash::alpha`]). [`Game`](crate::Game) plays it from the next
    /// frame drawn, in place of a fade's veil, and a newer flash replaces
    /// the one showing; asked twice before then, the last one plays. The
    /// photosensitivity rules hold whatever the screen asks: no more than
    /// [`FLASHES_PER_S`](crate::frame::flash::FLASHES_PER_S) flashes start
    /// in any one second (one asked sooner is dropped, WCAG 2.3.1), and
    /// with the player's [`Settings::flashing`] off a flash is at most
    /// [`GENTLE_FLASH`](crate::frame::flash::GENTLE_FLASH) strong. With
    /// [idle motion](Self::idle_motion) off it is dropped.
    ///
    /// ```
    /// use shuyi_ui::frame::flash::Flash;
    /// use shuyi_ui::frame::Rgb;
    /// let mut ctx = shuyi_ui::toy::ctx();
    /// // A white flash fading over a fifth of a second.
    /// ctx.flash(Flash::new(Rgb::new(255, 255, 255), 200));
    /// ```
    pub fn flash(&mut self, flash: Flash) {
        self.flash = Some(flash);
    }

    /// The flash asked for ([`flash`](Self::flash)), if one was: it is
    /// asked no more.
    pub(crate) fn take_flash(&mut self) -> Option<Flash> {
        self.flash.take()
    }

    /// Takes how the asset `id` reloaded (`Hot::refresh`'s answer): a
    /// failure's errors show at the top of the frame, where the backend has
    /// a debug overlay, until `id`'s next good reload. Called from
    /// [`Module::reloaded`](module::Module::reloaded).
    pub fn note_reload(&mut self, id: &str, reload: &Reload) {
        self.reload_errors.note(id, reload);
    }

    /// The errors of the reloads that failed and haven't reloaded since,
    /// each with its file and line, one a line.
    pub fn reload_errors(&self) -> &[String] {
        self.reload_errors.lines()
    }

    /// The state of type `T` a module put here
    /// ([`Install::state`](module::Install::state)), or `None` if no
    /// installed module did.
    pub fn module_state<T: Any>(&self) -> Option<&T> {
        self.modules.get()
    }

    /// [`module_state`](Self::module_state), mutable.
    pub fn module_state_mut<T: Any>(&mut self) -> Option<&mut T> {
        self.modules.get_mut()
    }

    /// The screen text for `key` in the player's language, placeholders
    /// and all: the first text along its fallback chain
    /// ([`Lang::chain`]) made from today's source text, else the source's.
    ///
    /// A key the source lacks is a bug in the screen: it panics in debug
    /// builds, and shows as the key itself in release builds, and while
    /// faults are collected
    /// ([`collect_text_faults`](Self::collect_text_faults)).
    pub fn text<'a>(&'a self, key: &'a str) -> &'a str {
        let lang = self.game.lang();
        self.check_key(lang, key);
        lang.text(self.effective_lang(), key)
    }

    /// The engine's text `key`, or `mark` in a game whose source text
    /// lacks it: a control added to a screen that games already ship shows
    /// a glyph there until the game adds the text.
    pub(crate) fn text_or<'a>(&'a self, key: &'a str, mark: &'a str) -> &'a str {
        if self.game.lang().has(key) {
            self.text(key)
        } else {
            mark
        }
    }

    /// Whether a click or a tap can reach a screen: the platform has a
    /// pointer or a touch screen, and the game takes them
    /// ([`GameData::takes_pointer`]).
    pub(crate) fn pointer_reaches(&self) -> bool {
        (self.platform.pointer || self.platform.touch) && self.game.takes_pointer()
    }

    /// [`text`](Self::text) with its placeholders filled in: each `{name}`
    /// that `args` names by its value, and each that names a key (an
    /// action's name, [`GameData::key_text`]) by the key the player has
    /// for it ([`help_keys`](Self::help_keys)). The text is a message
    /// (ADR-0127): each plural and selectordinal chooses by its value in
    /// `args` by the rules of the language the text is in
    /// ([`Lang::text_in`]), and a select may choose by the built-in
    /// `device` (the [`device`](Self::device) pressed last,
    /// [`Device::message_value`]) and `target` (the target's id,
    /// [`PlatformFacts::target`]), unless `args` names them too.
    pub fn text_with(&self, key: &str, args: &Args<'_>) -> String {
        self.text_with_keys(key, self.help_keys(), args)
    }

    /// `text`, a text in language `lang` the caller already has (a tip's,
    /// other data text from [`Lang::data_text_in`]), filled as
    /// [`text_with`](Self::text_with) fills a key's: by `lang`'s plural
    /// rules, with `device`, `target` and the player's keys.
    pub fn fill_text(&self, text: &str, lang: &str, args: &Args<'_>) -> String {
        let form = message::Form::of(text);
        let (of, keys) = (Filled::Text(text), self.help_keys());
        self.fill_styled(of, &form, lang, keys, args, &[], &[])
            .plain()
    }

    /// `value` as a number in the language text is shown in
    /// ([`effective_lang`](Self::effective_lang)), for one with no message
    /// around it: a table's cell, a stack's count. It is what
    /// `{n, number, …}` of the same style writes in a message, cut toward
    /// zero and never rounded ([`Numbers::write`]).
    ///
    /// ```text
    /// let gold = ctx.number(1_234_567, NumberStyle::CompactShort); // 1.2M
    /// let price = Arg::Scaled { raw: 1_250, digits: 2 };
    /// let price = ctx.number(price, NumberStyle::Decimals(2)); // 12.50
    /// ```
    ///
    /// [`Numbers::write`]: shuyi_assets::message::numbers::Numbers::write
    pub fn number(&self, value: impl ToArg, style: NumberStyle) -> String {
        self.styled(&value, style.into())
    }

    /// `seconds` as a duration in the language text is shown in, in its two
    /// largest units (`1h 05m`): what `{t, duration}` writes in a message.
    /// Seconds with decimals ([`Arg::Scaled`](message::Arg::Scaled)) show a
    /// tenth under a minute (`4.2s`), cut.
    pub fn duration(&self, seconds: impl ToArg) -> String {
        self.styled(&seconds, Style::Duration)
    }

    /// `value` in `style`, in the language text is shown in.
    fn styled(&self, value: &dyn ToArg, style: Style) -> String {
        let lang = self.effective_lang().as_str();
        let numbers = self.game.lang().numbers_in(lang);
        let mut text = String::new();
        value.with_arg_ref(&mut |value| text = numbers.write(value, style));
        text
    }

    /// What `label` says to the player: a key's text filled in by
    /// [`text_with`](Self::text_with), or the text as it is. What a skin
    /// calls on the labels of the view it paints.
    pub fn label(&self, label: &crate::text::Label) -> String {
        match label {
            crate::text::Label::Key { key, args } => {
                let args: Vec<(&str, &dyn ToArg)> = args
                    .iter()
                    .map(|(name, value)| (name.as_str(), value as &dyn ToArg))
                    .collect();
                self.text_with(key, &args)
            }
            crate::text::Label::Text(text) => text.clone(),
        }
    }

    /// [`text_with`](Self::text_with), naming the keys `keys` has rather
    /// than the active ones: for a screen steered by the keys it was
    /// opened with while the player changes them.
    pub fn text_with_keys(
        &self,
        key: &str,
        keys: HelpKeys<'_, G::Action>,
        args: &Args<'_>,
    ) -> String {
        self.text_styled_with_keys(key, keys, args, &[]).plain()
    }

    /// [`text_with`](Self::text_with), each key's name in a
    /// [`TextRole::Key`] span ([`text::fill_styled`]), which a skin paints
    /// in the palette's key colours (ADR-0122). Its
    /// [`plain`](StyledText::plain) text is `text_with`'s.
    ///
    /// [`TextRole::Key`]: crate::text::TextRole::Key
    /// [`text::fill_styled`]: crate::text::fill_styled
    pub fn text_styled(&self, key: &str, args: &Args<'_>) -> StyledText {
        self.text_styled_with_keys(key, self.help_keys(), args, &[])
    }

    /// [`text_styled`](Self::text_styled), naming the keys `keys` has
    /// ([`text_with_keys`](Self::text_with_keys)), with each value of
    /// `key_args` (a key's name handed in as a value, such as a text box's
    /// fixed keys) in a key span too.
    pub fn text_styled_with_keys(
        &self,
        key: &str,
        keys: HelpKeys<'_, G::Action>,
        args: &Args<'_>,
        key_args: &Args<'_>,
    ) -> StyledText {
        let lang = self.game.lang();
        self.check_key(lang, key);
        let (form, code) = lang.form_in(self.effective_lang(), key);
        self.fill_styled(Filled::Key(key), &form, code, keys, args, key_args, &[])
    }

    /// [`text_styled`](Self::text_styled), with each value of `key_spans`
    /// put in as its spans, roles kept: keys a screen built itself, such as
    /// two actions' keys as `w/s`. A name `key_spans` has is filled from it
    /// before the game's own
    /// ([`key_text_styled`](crate::GameData::key_text_styled)); a space in
    /// a span becomes a no-break space, so it stays on one line.
    pub fn text_styled_with_spans(
        &self,
        key: &str,
        key_spans: &[(&str, &StyledText)],
    ) -> StyledText {
        let lang = self.game.lang();
        self.check_key(lang, key);
        let (form, code) = lang.form_in(self.effective_lang(), key);
        let keys = self.help_keys();
        self.fill_styled(Filled::Key(key), &form, code, keys, &[], &[], key_spans)
    }

    /// `form`, a text in language `lang`, filled as
    /// [`text_styled_with_keys`](Self::text_styled_with_keys) fills a
    /// key's: `args`, then the built-in `device` and `target`, then
    /// `key_args`, `key_spans` and the names `keys` has.
    #[allow(clippy::too_many_arguments)]
    fn fill_styled(
        &self,
        of: Filled<'_>,
        form: &message::Form<'_>,
        lang: &str,
        keys: HelpKeys<'_, G::Action>,
        args: &Args<'_>,
        key_args: &Args<'_>,
        key_spans: &[(&str, &StyledText)],
    ) -> StyledText {
        let device = self.device.message_value();
        let target = self.platform.target.as_str();
        // Lent to the walk, never copied (ticket 2268).
        let value = |name: &str| {
            crate::text::value_of(args, name).or(match name {
                message::DEVICE => Some(&device as &dyn ToArg),
                message::TARGET => Some(&target as &dyn ToArg),
                _ => None,
            })
        };
        // The names the screen passed, and the plurals with no number:
        // read only while faults are collected.
        let mut passed: Vec<&str> = Vec::new();
        let mut uncounted = Vec::new();
        if self.collects_faults() {
            passed.extend(args.iter().chain(key_args).map(|&(name, _)| name));
            passed.extend(key_spans.iter().map(|&(name, _)| name));
            let chosen_by =
                |name: &str| value(name).or_else(|| crate::text::value_of(key_args, name));
            uncounted = self.plurals_with_no_number(form, of, chosen_by, &passed);
        }
        // Asked for a name no argument fills: one it can't name either is
        // left as written.
        let lookup = |name: &str| {
            let given = key_spans.iter().find(|(arg, _)| *arg == name);
            let found = given
                .map(|&(_, spans)| spans.clone())
                .or_else(|| self.game.key_text_styled(name, keys));
            if found.is_none() && self.collects_faults() && !uncounted.contains(&name) {
                self.fault(TextFault::Unfilled {
                    source: of.source(),
                    placeholder: name.to_owned(),
                    given: passed.iter().map(|&name| name.to_owned()).collect(),
                });
            }
            found
        };
        let lang = (lang, self.game.lang().numbers_in(lang));
        crate::text::fill_form(form, lang, value, key_args, lookup)
    }

    /// [`label`](Self::label), each key's name in a key span
    /// ([`text_styled`](Self::text_styled)); a [`Text`] label is one plain
    /// span.
    ///
    /// [`Text`]: crate::text::Label::Text
    pub fn label_styled(&self, label: &crate::text::Label) -> StyledText {
        match label {
            crate::text::Label::Key { key, args } => {
                let args: Vec<(&str, &dyn ToArg)> = args
                    .iter()
                    .map(|(name, value)| (name.as_str(), value as &dyn ToArg))
                    .collect();
                self.text_styled(key, &args)
            }
            crate::text::Label::Text(text) => StyledText::from(text.as_str()),
        }
    }

    /// The language text is shown in: [`lang`](Self::lang), but the
    /// game's source language for its debug language without
    /// [`debug_tools`](Self::debug_tools).
    pub fn effective_lang(&self) -> &LangCode {
        if self.is_debug_lang(&self.lang) && !self.debug_tools {
            return &self.game.lang().source_lang().code;
        }
        &self.lang
    }

    /// Where the game's file at `path` is read in the language text is
    /// shown in ([`effective_lang`](Self::effective_lang)): the first copy
    /// of it along that language's fallback chain, in the folder
    /// `languages` (`lang/pt/files/<path>`), that `has`, else `path`
    /// ([`localized_path`]). A screen asks each time it draws, so a change
    /// of language shows at once:
    ///
    /// ```ignore
    /// let path = ctx.localized("lang", "title/end.png", |p| images.id(p).is_some());
    /// let end = images.id(&path);
    /// ```
    ///
    /// [`localized_path`]: shuyi_assets::lang::localized_path
    pub fn localized(&self, languages: &str, path: &str, has: impl Fn(&str) -> bool) -> String {
        let chain = self.game.lang().chain(self.effective_lang());
        shuyi_assets::lang::localized_path(languages, &chain, path, has)
    }

    /// Whether `code` is the game's debug language ([`GameData::debug_lang`]).
    pub(crate) fn is_debug_lang(&self, code: &LangCode) -> bool {
        self.game.debug_lang() == Some(code.as_str())
    }

    /// The languages a language row offers, each with its own name: the
    /// source ([`SourceLang::name`](shuyi_assets::lang::SourceLang::name)),
    /// then every pack in tag order
    /// ([`LangInfo::name`](shuyi_assets::lang::LangInfo::name)). The
    /// debug language only with [`debug_tools`](Self::debug_tools).
    pub fn languages_offered(&self) -> Vec<(LangCode, String)> {
        let lang = self.game.lang();
        let source = lang.source_lang();
        let packs = lang
            .codes()
            .filter(|code| self.debug_tools || !self.is_debug_lang(code))
            .filter_map(|code| Some((code.clone(), lang.pack(code)?.info.name.clone())));
        core::iter::once((source.code.clone(), source.name.clone()))
            .chain(packs)
            .collect()
    }

    /// Takes the system's preferred languages, most preferred first
    /// ([`PlatformFacts::languages`]), and sets the language in use again
    /// ([`lang`](Self::lang)): while the player hasn't picked one, the
    /// game's pick follows them.
    pub fn set_system_languages(&mut self, languages: Vec<LangCode>) {
        self.platform.languages = languages;
        self.pick_lang();
    }

    /// Sets [`lang`](Self::lang): the language the player picked, else the
    /// game's pick at start ([`GameData::first_language`]).
    fn pick_lang(&mut self) {
        if let Some(picked) = &self.settings.language {
            self.lang = picked.clone();
            return;
        }
        let lang = self.game.lang();
        let source = &lang.source_lang().code;
        self.lang = match self.game.first_language() {
            FirstLanguage::System => {
                // Never the debug language: only a developer picks it.
                let packs = lang.codes().filter(|code| !self.is_debug_lang(code));
                let offered: Vec<LangCode> =
                    core::iter::once(source).chain(packs).cloned().collect();
                best_match(&self.platform.languages, &offered).unwrap_or_else(|| source.clone())
            }
            FirstLanguage::Fixed(code) => code,
            FirstLanguage::Source => source.clone(),
        };
    }

    /// Whether the engine shows controller buttons and asks for them: not
    /// for a game that takes no controller
    /// ([`GameData::takes_controller`]) on a platform with a keyboard.
    /// With no keyboard ([`Keyboard::Absent`]) the buttons are all the
    /// player has, so they are shown whatever the game says. While it is
    /// `false`, [`Game`](crate::Game) keeps [`device`](Self::device) on
    /// the keyboard, so every help line names keys.
    pub fn shows_controller(&self) -> bool {
        self.game.takes_controller() || self.platform.keyboard == Keyboard::Absent
    }

    /// What help text names keys from: the active bindings on the device
    /// the player pressed last, and the words of a key's name in the
    /// player's language.
    pub fn help_keys(&self) -> HelpKeys<'_, G::Action> {
        let not_mapped = self.text(NOT_MAPPED_TEXT);
        let arrows = self.text(ARROWS_TEXT);
        let join = self.text(CHORD_JOIN_TEXT);
        HelpKeys::new(&self.keymap, self.device)
            .worded(not_mapped, arrows)
            .chord_joined(join)
    }

    /// A music cue picked at random from the audio manifest's `pool`
    /// ([`pick_from_pool`]): the n-th pick of this run uses
    /// [`music_seed`](Self::music_seed) mixed with n, so a fight started
    /// again may get another track. `None` if there is no such pool or it
    /// is empty.
    pub fn pick_music(&mut self, pool: &str) -> Option<String> {
        let seed = self.music_seed ^ self.music_picks;
        self.music_picks = self.music_picks.wrapping_add(1);
        pick_from_pool(self.game.audio_manifest(), pool, seed).map(str::to_owned)
    }

    /// Takes the text of the voice manifest the platform read, and keeps
    /// the clips that may be played ([`GameData::voices`]). A manifest the
    /// game can't use leaves no voices and a warning in the log
    /// ([`log`](Self::log)).
    pub fn set_voice_manifest(&mut self, source: &str) {
        self.voices = match self.game.voices(source) {
            Ok(playable) => playable,
            Err(why) => {
                self.log(
                    LogLevel::Warn,
                    LogCategory::Audio,
                    format!("no voices: {why}"),
                );
                Playable::default()
            }
        };
    }

    /// Takes the voice manifest of another language in place of the one
    /// there is, or `None` when it has no voices: the voice playing stops
    /// and the clips loaded ahead or kept are let go, as they are the
    /// other language's. A screen that keeps a set names it again
    /// ([`keep_voices`](Self::keep_voices)).
    pub fn replace_voice_manifest(&mut self, source: Option<&str>) {
        if self.has_voices() {
            self.audio.stop_voice();
            self.audio.preload_voices(Vec::new());
            self.audio.keep_voices(Vec::new());
        }
        self.voices = Playable::default();
        if let Some(source) = source {
            self.set_voice_manifest(source);
        }
    }

    /// The language the game wants its voices in now
    /// ([`GameData::voice_lang`]); `None` for the one folder it gives its
    /// backend.
    pub fn voice_lang(&self) -> Option<LangCode> {
        self.game.voice_lang(&self.settings, self.effective_lang())
    }

    /// The clip `line` would play now, if voices are on and it has one
    /// that may be played.
    fn voice_for(&self, line: &LineId) -> Option<G::Voice> {
        if !self.settings.voices {
            return None;
        }
        self.voices.variant_for(line, self.game.voice_variant())
    }

    /// Whether `line` has a voice clip that would play now: voices are on
    /// and the line has a clip that isn't stale.
    pub fn has_voice(&self, line: &LineId) -> bool {
        self.voice_for(line).is_some()
    }

    /// Says `line`: plays its voice clip (the one for
    /// [`GameData::voice_variant`], where the line has several), stopping
    /// the voice that is playing. Does nothing when voices are off or the
    /// line has no clip that may be played.
    pub fn play_voice(&mut self, line: &LineId) {
        if let Some(variant) = self.voice_for(line) {
            self.audio.play_voice(line, variant);
        }
    }

    /// The line whose voice clip is sounding, or asked for and still
    /// loading; `None` in silence. The platform reports it each frame
    /// through [`Game::set_voice_playing`](crate::Game::set_voice_playing),
    /// before the screens run: a clip that ended, was stopped or replaced,
    /// whose file failed or that loaded too late to be played is `None`. A
    /// clip paused with the game still sounds.
    ///
    /// A screen sees its own [`play_voice`](Self::play_voice) from the next
    /// frame, once the platform has read the request: in the frame it asks,
    /// and on a platform with no voices, this is still `None`. So a screen
    /// that waits for a voice to end waits for its line to sound first,
    /// and takes `None` after that as the end. A clip that never sounds
    /// (its file missing or slow) gives up within half a second: a screen
    /// that hasn't seen its line by then may move on.
    pub fn voice_playing(&self) -> Option<&LineId> {
        self.voice_playing.as_ref()
    }

    /// Stops the voice that is playing, if any.
    pub fn stop_voice(&mut self) {
        self.audio.stop_voice();
    }

    /// Tells the platform the lines a scene is about to say, in script
    /// order, so it loads their clips a few ahead. Lines without a
    /// playable clip are left out; nothing is sent when voices are off or
    /// none has one.
    ///
    /// For lines read one after another (a script). Lines that may be
    /// said at any moment, in an order the player decides (a guide's tips,
    /// a companion's remarks), go to [`keep_voices`](Self::keep_voices)
    /// instead: only the next few of this list are loaded.
    pub fn preload_voices(&mut self, lines: &[LineId]) {
        let clips = self.playable(lines);
        if !clips.is_empty() {
            self.audio.preload_voices(clips);
        }
    }

    /// Tells the platform to keep the clips of `lines` loaded, whichever
    /// is said next, until the next call; an empty list lets them go. Use
    /// it for a screen's few short lines that may be said at any moment
    /// (picking an item up, a hazard met first), beside the script read
    /// in order that [`preload_voices`](Self::preload_voices) names. A
    /// clip in both is loaded once.
    ///
    /// Lines without a playable clip are left out. Unlike
    /// `preload_voices`, a list left empty is sent (it lets the set go);
    /// nothing is sent while voices are off.
    pub fn keep_voices(&mut self, lines: &[LineId]) {
        if !self.settings.voices {
            return;
        }
        let clips = self.playable(lines);
        self.audio.keep_voices(clips);
    }

    /// The lines of `lines` with a clip that may be played, and the clip.
    fn playable(&self, lines: &[LineId]) -> Vec<(LineId, G::Voice)> {
        lines
            .iter()
            .filter_map(|line| Some((line.clone(), self.voice_for(line)?)))
            .collect()
    }

    /// Whether any line has a voice clip that may be played: the platform
    /// found the clips and the game can use them. Voices off in the
    /// settings doesn't change it, so a game can ask whether to play them.
    pub fn has_voices(&self) -> bool {
        !self.voices.is_empty()
    }

    /// The layout in use, or `None` if the player hasn't picked one yet.
    pub fn layout(&self) -> Option<Layout> {
        self.layout
    }

    /// Switches to `layout`'s bindings (the player's own for that layout,
    /// else its defaults) for this session, without saving the choice.
    pub fn use_layout(&mut self, layout: Layout) {
        self.layout = Some(layout);
        self.layout_from = LayoutFrom::Game;
        self.refresh_keymap();
    }

    /// Rebuilds [`keymap`](Self::keymap) from the layout in use (the
    /// layout picker's keys while there is none) and the player's
    /// bindings: also after the game changed its keymap file
    /// ([`GameData::keymap_def`]), such as a console's own buttons. A layout
    /// that came from the profile is worked out again (its chosen layout,
    /// else its saved one, else the default), so one the keymap file
    /// gets back is used again; with none chosen or saved, the one in use
    /// stays while the file has it, even if the default moved. One the game
    /// set that the file no longer has gives way to the profile's.
    pub fn refresh_keymap(&mut self) {
        let def = self.game.keymap_def();
        let gone = self.layout.is_some_and(|l| !def.has_layout(l));
        if gone || self.layout_from == LayoutFrom::Profile {
            self.layout = self.profile_layout();
            self.layout_from = LayoutFrom::Profile;
        }
        self.keymap = match self.layout {
            Some(layout) => self.keymap_for(layout),
            None => self
                .player_keys
                .layout_picker_keymap(self.game.keymap_def()),
        };
    }

    /// The keymap `layout` would have: the player's bindings for it, else
    /// its defaults (a layout picker draws every layout with this).
    pub fn keymap_for(&self, layout: Layout) -> Keymap<G::Action> {
        self.player_keys.keymap(self.game.keymap_def(), layout)
    }

    /// The player's key bindings for every layout.
    pub fn player_keys(&self) -> &PlayerKeys<G::Action> {
        &self.player_keys
    }

    /// `layout`'s current bindings, for a key bindings screen to edit and
    /// hand back to [`set_layout_bindings`](Self::set_layout_bindings).
    pub fn layout_bindings(&self, layout: Layout) -> LayoutBindings<G::Action> {
        self.player_keys.bindings(self.game.keymap_def(), layout)
    }

    /// Replaces `layout`'s bindings and saves every layout's under
    /// [`KEYBINDINGS_KEY`]. If `layout` is in use, its keys work from the
    /// next key press (`Game` hands the new keymap to its input at once).
    /// The change applies even if saving fails (it is then lost on quit).
    pub fn set_layout_bindings(
        &mut self,
        layout: Layout,
        bindings: LayoutBindings<G::Action>,
    ) -> Result<(), StorageError> {
        self.player_keys
            .set(self.game.keymap_def(), layout, bindings);
        if self.layout == Some(layout) {
            self.refresh_keymap();
        }
        self.write_player_keys()
    }

    /// The player's controller buttons (the defaults until they change
    /// them), for a key bindings screen to edit and hand back to
    /// [`set_pad_bindings`](Self::set_pad_bindings). The same in every
    /// layout.
    pub fn pad_bindings(&self) -> PadBindings<G::Action> {
        self.player_keys.pad_bindings(self.game.keymap_def())
    }

    /// Replaces the controller buttons and saves them under
    /// [`KEYBINDINGS_KEY`]. They work from the next press, whatever the
    /// layout (and before one is chosen). The change applies even if
    /// saving fails (it is then lost on quit).
    pub fn set_pad_bindings(
        &mut self,
        bindings: PadBindings<G::Action>,
    ) -> Result<(), StorageError> {
        self.player_keys.set_pad(self.game.keymap_def(), bindings);
        self.refresh_keymap();
        self.write_player_keys()
    }

    /// Writes the player's key bindings under [`KEYBINDINGS_KEY`], unless
    /// those saved couldn't be read.
    fn write_player_keys(&mut self) -> Result<(), StorageError> {
        writable(self.unread.keys.as_ref())?;
        self.storage
            .write(KEYBINDINGS_KEY, &self.player_keys.to_ron())
    }

    /// Loads the player's key bindings from `storage` (repairing what it
    /// must, with a warning per fix) and re-applies the layout in use. Keys
    /// that can't be read aren't written until a load works.
    fn load_player_keys(&mut self) {
        self.unread.keys = None;
        let (keys, warnings) = match self.storage.read(KEYBINDINGS_KEY) {
            Ok(Some(text)) => PlayerKeys::from_ron(&text, self.game.keymap_def()),
            Ok(None) => (PlayerKeys::default(), Vec::new()),
            Err(e) => {
                // check-text: not player text (a warning for the log)
                let why = format!("can't be read, using the default keys: {e}");
                self.unread.keys = Some(e);
                (PlayerKeys::default(), vec![why])
            }
        };
        self.player_keys = keys;
        for warning in warnings {
            let (level, category) = (LogLevel::Warn, LogCategory::Input);
            self.log(level, category, format!("{KEYBINDINGS_KEY}: {warning}"));
        }
        self.refresh_keymap();
    }

    /// Logs `text` at `level` about `category`: kept, with frame 0, until
    /// the platform takes it ([`take_log`](Self::take_log)) and stamps it
    /// with its frame. Past [`LOG_LINES`] waiting, the oldest is dropped
    /// and counted. English, never translated: no player reads it.
    ///
    /// A build without debug tools ([`crate::DEBUG_TOOLS`]: a release build
    /// without the `debug-tools` feature) keeps warnings and errors only:
    /// an [`Info`](LogLevel::Info) or [`Debug`](LogLevel::Debug) line is
    /// dropped here, and its text is left out of the program where the
    /// compiler can see it is never used.
    #[inline]
    pub fn log(&mut self, level: LogLevel, category: LogCategory, text: impl Into<String>) {
        if !crate::DEBUG_TOOLS && matches!(level, LogLevel::Info | LogLevel::Debug) {
            return;
        }
        self.log_lines.push(LogLine {
            frame: 0,
            level,
            category,
            text: text.into(),
        });
    }

    /// Takes the lines waiting, oldest first, and how many were dropped
    /// before they were taken: for the platform's `App`.
    pub fn take_log(&mut self) -> (Vec<LogLine>, u32) {
        self.log_lines.take()
    }

    /// Runs `f` as a span called `name` and gives back what it returns. In
    /// a frame the platform measures (debug builds, with
    /// [`debug_tools`](Self::debug_tools) on), the span's start, length and
    /// depth go into the frame's record ([`crate::perf`]); past
    /// [`MAX_SPANS`](crate::perf::MAX_SPANS) in a frame it is only
    /// counted. With no clock, or outside a measured frame, it calls `f`
    /// and reads nothing. Nothing reads a span's time to decide anything.
    ///
    /// With memory scopes ([`set_memory_scopes`](Self::set_memory_scopes))
    /// what `f` allocates counts under a tag named `name`
    /// ([`TagClass::Span`]).
    pub fn span<R>(&mut self, name: &'static str, f: impl FnOnce(&mut Self) -> R) -> R {
        let tagged = self.enter_tag(TagClass::Span, name);
        let result = match self.perf.open_span() {
            Some(open) => {
                let result = f(self);
                self.perf.close_span(name, open);
                result
            }
            None => f(self),
        };
        crate::perf::leave_tag(tagged);
        result
    }

    /// Hands the context the backend's memory tags, or takes them away
    /// (`None`): for the platform's `App`, which moves them here when the
    /// game runs, and for tests. With them the frame's `update` and `draw`
    /// and each span count what they allocate under a tag of their own
    /// ([`crate::perf::MemoryScopes`]).
    pub fn set_memory_scopes(&mut self, scopes: Option<MemoryScopes>) {
        self.perf.scopes = scopes;
    }

    /// The memory tags, if the context has them.
    pub fn memory_scopes(&self) -> Option<MemoryScopes> {
        self.perf.scopes
    }

    /// Enters the tag of `class`'s `name`, with memory scopes: the tag
    /// before and the scopes, for [`crate::perf::leave_tag`], which
    /// leaves it even if the scopes were taken away since.
    pub(crate) fn enter_tag(
        &self,
        class: TagClass,
        name: &'static str,
    ) -> Option<(MemoryScopes, u16)> {
        let scopes = self.perf.scopes?;
        Some((scopes, scopes.enter(class, name)))
    }

    /// Whether the platform is recording this run as a session, or playing
    /// one back, so [`ask_session_save`](Self::ask_session_save) means
    /// something: not until it says.
    pub fn session_recording(&self) -> bool {
        self.session.recording
    }

    /// Says whether the platform is recording this run, or playing a record:
    /// for the platform's `App`. The same in a session and its playback, so
    /// it is no value a record must hold.
    pub fn set_session_recording(&mut self, on: bool) {
        self.session.recording = on;
    }

    /// Asks the platform to save the session so far, after this frame.
    pub fn ask_session_save(&mut self) {
        self.session.save = true;
    }

    /// Takes the request of [`ask_session_save`](Self::ask_session_save): for
    /// the platform's `App`.
    pub fn take_session_save(&mut self) -> bool {
        core::mem::take(&mut self.session.save)
    }

    /// Hands the context a clock to measure frames with, or takes it away
    /// (`None`): for the platform's `App`, which moves the backend's clock
    /// here when the game runs, and for tests.
    pub fn set_perf_clock(&mut self, clock: Option<PerfClock>) {
        self.perf.set_clock(clock);
    }

    /// The clock frames are measured with, if the context has one: for the
    /// platform's `App` and tests (a fake clock's reads).
    pub fn perf_clock(&self) -> Option<PerfClock> {
        self.perf.clock()
    }

    /// Reads the clock, if the context has one, in microseconds: for the
    /// platform's `App`, which times its own parts of a frame with it, and
    /// for tests.
    pub fn perf_now(&mut self) -> Option<u64> {
        self.perf.now()
    }

    /// Starts measuring a frame, if the context has a clock: reads the
    /// frame's start (and gives it) and forgets the last frame's spans.
    /// For the platform's `App`, at the start of a frame it measures.
    pub fn begin_perf_frame(&mut self) -> Option<u64> {
        self.perf.begin_frame()
    }

    /// Ends the frame being measured, reading nothing: its update's and
    /// drawing's times and its spans, in a record of frame 0 that `App`
    /// finishes. `None` if no frame was being measured.
    pub fn end_perf_frame(&mut self) -> Option<FrameRecord> {
        self.perf.end_frame()
    }

    /// Reads the clock in a measured frame only, for `Game::frame`.
    pub(crate) fn perf_now_in_frame(&mut self) -> Option<u64> {
        self.perf.now_in_frame()
    }

    /// Keeps the frame's update and drawing times, for `Game::frame`.
    pub(crate) fn set_perf_frame_times(
        &mut self,
        start: Option<u64>,
        drawing: Option<u64>,
        drawn: Option<u64>,
    ) {
        self.perf.set_frame_times(start, drawing, drawn);
    }

    /// Takes every line waiting, and returns the text of the warnings and
    /// errors among them (e.g. repaired key bindings): for a front end
    /// without the platform's `App`.
    pub fn take_warnings(&mut self) -> Vec<String> {
        let (lines, _) = self.take_log();
        lines
            .into_iter()
            .filter(|line| line.level <= LogLevel::Warn)
            .map(|line| line.text)
            .collect()
    }

    /// Builder form of [`use_layout`](Self::use_layout).
    #[must_use]
    pub fn with_layout(mut self, layout: Layout) -> Self {
        self.use_layout(layout);
        self
    }

    /// The player picked `layout`: switches to it (its own keys if the
    /// player changed them, else its defaults) and saves it in the
    /// settings. The switch happens even if saving fails (the player is
    /// then asked again next launch).
    pub fn choose_layout(&mut self, layout: Layout) -> Result<(), StorageError> {
        self.use_layout(layout);
        // The player's choice is the profile's, not the game's.
        self.layout_from = LayoutFrom::Profile;
        self.settings.layout = Some(layout);
        // Only the layout is saved: a change an options screen hasn't
        // kept yet stays unsaved.
        let mut stored = self.stored_settings.clone();
        stored.layout = Some(layout);
        self.write_settings(stored)
    }

    /// The layout saved by an earlier [`choose_layout`](Self::choose_layout):
    /// the saved settings', else the one under the game's
    /// [old key](GameData::old_layout_key). `None` if nothing is saved, or
    /// if the saved value can't be read or isn't a layout the keymap file
    /// lists (the player is simply asked again).
    pub fn saved_layout(&self) -> Option<Layout> {
        let text = self.saved_text(SETTINGS_KEY);
        self.layout_saved_in(text.and_then(|text| Settings::<G::Settings>::read(&text).0.layout()))
    }

    /// What is saved under `key`, if it can be read.
    fn saved_text(&self, key: &str) -> Option<String> {
        self.storage.read(key).ok().flatten()
    }

    /// The layout saved when the settings saved hold `in_settings`
    /// ([`saved_layout`](Self::saved_layout)).
    fn layout_saved_in(&self, in_settings: Option<Layout>) -> Option<Layout> {
        let known = |l: &Layout| self.game.keymap_def().has_layout(*l);
        in_settings.filter(known).or_else(|| {
            let old = self.saved_text(self.game.old_layout_key()?)?;
            Layout::from_name(old.trim()).filter(known)
        })
    }

    /// The layout a screen about the keys shows: the one in use, else the
    /// keymap file's first (before a layout is chosen). `None` only for a
    /// keymap without layouts, which no loaded one is.
    pub fn shown_layout(&self) -> Option<Layout> {
        self.layout
            .or_else(|| self.game.keymap_def().first_layout())
    }

    /// The player's settings.
    pub fn settings(&self) -> &Settings<G::Settings> {
        &self.settings
    }

    /// How the frame fills the window now: the player's pick
    /// ([`Settings::scale`]), else the game's own
    /// ([`GameData::default_scale`]).
    pub fn scale_mode(&self) -> ScaleMode {
        self.settings
            .scale
            .unwrap_or_else(|| self.game.default_scale())
    }

    /// Lets `change` edit the settings and, if it changed anything, saves
    /// them under [`SETTINGS_KEY`]. The change applies even if saving
    /// fails (it is then lost on quit). Settings that couldn't be read when
    /// the profile was loaded are never saved over: each save then fails
    /// with that read's error, until a load of the profile works.
    pub fn change_settings(
        &mut self,
        change: impl FnOnce(&mut Settings<G::Settings>),
    ) -> Result<(), StorageError> {
        if !self.preview_settings(change) {
            return Ok(());
        }
        self.write_settings(self.settings.clone())
    }

    /// Lets `change` edit the settings without saving them: the change
    /// applies at once (the look, the sound), and is saved only by
    /// [`keep_settings`](Self::keep_settings) or the next
    /// [`change_settings`](Self::change_settings). Returns whether it
    /// changed anything. The layout changes only with the keys
    /// ([`choose_layout`](Self::choose_layout)).
    pub fn preview_settings(&mut self, change: impl FnOnce(&mut Settings<G::Settings>)) -> bool {
        let before = self.settings.clone();
        change(&mut self.settings);
        self.settings.layout = before.layout;
        if self.settings == before {
            return false;
        }
        if self.settings.frame_cap != before.frame_cap {
            self.next_frame_cap_serial();
        }
        if before.voices && !self.settings.voices {
            self.stop_voice();
        }
        if self.settings.language != before.language {
            self.pick_lang();
        }
        self.game.apply_settings(&self.settings, Some(&before));
        self.refresh_wide_font();
        if self.settings.theme != before.theme || self.settings.named_theme != before.named_theme {
            self.apply_theme();
        }
        true
    }

    /// The sound groups (ADR-0091): every group's id, parent and default,
    /// and which group each cue plays in.
    pub fn sound_groups(&self) -> &SoundGroups {
        &self.sound_groups
    }

    /// The default volume of `group`; in a debug build a group there isn't
    /// is a bug in the caller and panics.
    fn group_default(&self, group: &str) -> Option<u8> {
        let default = self.sound_groups.default_volume(group);
        debug_assert!(default.is_some(), "no sound group {group:?}");
        default
    }

    /// The volume of sound group `group` (0 to
    /// [`MAX_VOLUME`](crate::settings::MAX_VOLUME)): the player's, else
    /// the group's default.
    pub fn volume(&self, group: &str) -> u8 {
        let default = self.group_default(group);
        self.settings.volumes.get(group).or(default).unwrap_or(0)
    }

    /// Sets the volume of sound group `group`, as
    /// [`preview_settings`](Self::preview_settings) does: it is heard at
    /// once, and kept or thrown away with the other settings. A volume
    /// set back to the group's default is taken out of the settings
    /// ([`Volumes`](crate::settings::Volumes)), so a slider moved away and
    /// back is no change. Whether anything changed.
    pub fn preview_volume(&mut self, group: &str, volume: u8) -> bool {
        let default = self.group_default(group);
        let volume = volume.min(crate::settings::MAX_VOLUME);
        self.preview_settings(|s| {
            if Some(volume) == default {
                s.volumes.remove(group);
            } else {
                s.volumes.set(group, volume);
            }
        })
    }

    /// Saves the settings if they differ from what `storage` holds (a
    /// previewed change, [`preview_settings`](Self::preview_settings)).
    pub fn keep_settings(&mut self) -> Result<(), StorageError> {
        if self.settings == self.stored_settings {
            return Ok(());
        }
        self.write_settings(self.settings.clone())
    }

    /// Puts the settings back to `to` (all but the layout, which only the
    /// keys change), as a previewed change thrown away. It saves only if
    /// `storage` holds something else, which is so only if another change
    /// was saved meanwhile (a fullscreen shortcut, a layout picked).
    pub fn restore_settings(&mut self, to: &Settings<G::Settings>) -> Result<(), StorageError> {
        let to = to.clone();
        self.preview_settings(|s| *s = to);
        self.keep_settings()
    }

    /// Asks for `cap` as the frame cap: it becomes the setting and is
    /// saved, as [`change_settings`](Self::change_settings) does, and takes
    /// the next serial even if it is the cap already, so the request is
    /// confirmed either way. The platform applies it from the next frame;
    /// check where it is with [`frame_cap_status`](Self::frame_cap_status).
    /// A save that fails is logged (one refused because the settings
    /// couldn't be read was, when they were loaded), and the cap applies all
    /// the same.
    pub fn request_frame_cap(&mut self, cap: FrameCap) -> CapRequest {
        let serial = self.frame_cap_serial;
        if let Err(e) = self.change_settings(|s| s.frame_cap = cap)
            && self.unread.settings.is_none()
        {
            let (level, category) = (LogLevel::Warn, LogCategory::Storage);
            self.log(level, category, format!("{SETTINGS_KEY}: {e}"));
        }
        if self.frame_cap_serial == serial {
            self.next_frame_cap_serial();
        }
        CapRequest::new(self.frame_cap_serial)
    }

    /// Where `request` is: [`CapStatus::Superseded`] once a later change of
    /// the cap has taken the next serial; [`CapStatus::Applied`], with the
    /// report, once the platform has reported its serial
    /// ([`Game::set_pacing`](crate::Game::set_pacing)); else
    /// [`CapStatus::Pending`].
    pub fn frame_cap_status(&self, request: CapRequest) -> CapStatus {
        if self.frame_cap_serial > request.serial() {
            return CapStatus::Superseded;
        }
        match self.pacing {
            Some(pacing) if pacing.serial >= request.serial() => CapStatus::Applied(pacing),
            _ => CapStatus::Pending,
        }
    }

    /// The serial of the latest change of the frame cap: what the platform
    /// is handed with the cap, and reports once it has applied it. 0 until
    /// the cap changes.
    pub fn frame_cap_serial(&self) -> u32 {
        self.frame_cap_serial
    }

    /// The platform's last report of its pacing (the cap it applied, the
    /// frames a second it measured), for a screen that shows the frame
    /// rate; `None` until the platform reports, and on a platform that
    /// never does.
    pub fn pacing(&self) -> Option<Pacing> {
        self.pacing
    }

    /// Takes the platform's report ([`Game::set_pacing`](crate::Game::set_pacing)).
    pub(crate) fn set_pacing(&mut self, pacing: Pacing) {
        self.pacing = Some(pacing);
    }

    /// Keeps the game from resting in this frame
    /// ([`Rest`](crate::frame_cap::Rest)): it shows frames at the frame cap,
    /// though nothing on the screen moves and nobody touches it. Call it in
    /// each frame it matters:
    ///
    /// - while a timer runs that must fire on time (at rest it may fire up
    ///   to one rest period late), or a slow motion plays that must stay
    ///   smooth;
    /// - in every frame of a real-time stage, whose picture may hold still
    ///   while its world moves.
    ///
    /// A game that is never at rest says so once, with
    /// [`GameSettings::REST`].
    ///
    /// ```
    /// use shuyi_ui::{Ctx, GameData};
    ///
    /// /// The seconds left on a bomb's fuse, `dt` later.
    /// fn burn<G: GameData>(ctx: &mut Ctx<G>, fuse: f32, dt: f32) -> f32 {
    ///     if fuse > 0.0 {
    ///         ctx.keep_awake();
    ///     }
    ///     (fuse - dt).max(0.0)
    /// }
    /// ```
    pub fn keep_awake(&mut self) {
        self.awake = Awake::Asked;
    }

    /// Whether [`keep_awake`](Self::keep_awake) was called since the last
    /// call of this: for the platform's `App`, once a frame.
    pub fn take_keep_awake(&mut self) -> bool {
        core::mem::take(&mut self.awake) == Awake::Asked
    }

    /// The frame cap changed: it takes the next serial.
    fn next_frame_cap_serial(&mut self) {
        self.frame_cap_serial = self.frame_cap_serial.saturating_add(1);
    }

    /// Hands the player a file called `name` (`farm.ron`, never a path)
    /// holding `text`, after this frame: a download on the web, and on a
    /// desktop a file in the `exports` folder of the game's storage folder,
    /// beside the others, never over one (`farm (2).ron`). The game's
    /// system hook hears where it went in a later frame
    /// (`SystemEvent::FileOffered`): downloaded, written at a path, or why
    /// it failed (a name with a folder in it, a platform with no files a
    /// player reaches).
    pub fn offer_file(&mut self, name: &str, text: impl Into<String>) {
        self.file_requests.push(FileRequest::Offer {
            name: name.to_owned(),
            text: text.into(),
        });
    }

    /// Asks the player to pick a text file, after this frame: one whose
    /// name ends in one of `accept` (`[".ron"]`), or any when it is empty.
    /// The game's system hook hears the answer in a later frame
    /// (`SystemEvent::FileChosen`): the file's name and text, cancelled, or
    /// refused (not UTF-8, too big, or no picker here). Only where
    /// [`PlatformFacts::can_pick_files`]; elsewhere the answer is
    /// refused, and a screen says "drop the file on the window" instead,
    /// where [`can_drop_files`](PlatformFacts::can_drop_files).
    ///
    /// A browser opens a picker only shortly after the player pressed
    /// something: ask in the frame of the press.
    pub fn ask_for_file(&mut self, accept: &[&str]) {
        let accept = accept.iter().map(|&ext| ext.to_owned()).collect();
        self.file_requests.push(FileRequest::Ask { accept });
    }

    /// Opens `folder` in the system's file manager, after this frame, so the
    /// player sees their files: on a desktop. Where it fails, or there is no
    /// such folder (the web), the platform logs why.
    pub fn open_storage_folder(&mut self, folder: Folder) {
        self.file_requests.push(FileRequest::OpenFolder(folder));
    }

    /// Takes the requests about the player's files made since the last
    /// call, oldest first: for the platform's `App`, which carries them out
    /// after the frame.
    pub fn take_file_requests(&mut self) -> Vec<FileRequest> {
        core::mem::take(&mut self.file_requests)
    }

    /// The palette of the color theme in the settings: the one picked by
    /// name, else the game's theme's, if it has one.
    fn theme_in_use(&self) -> Option<&PaletteDef> {
        let named = self.settings.named_theme.as_deref();
        named
            .and_then(|name| self.game.named_theme(name))
            .or_else(|| self.game.theme_def(self.settings.theme))
    }

    /// Builds [`palette`](Self::palette) from the color theme in the
    /// settings. Keeps the palette if the theme has none, or one that
    /// lacks colors; a game with themes by name goes back to its first
    /// palette instead.
    fn apply_theme(&mut self) {
        if self.theme_in_use().is_some() || !self.game.named_themes().is_empty() {
            self.refresh_palette();
        }
    }

    /// Builds [`palette`](Self::palette) again from the game's data, which
    /// reloaded: the color theme's in the settings, else the game's first.
    /// Keeps the palette if that lacks colors.
    pub(crate) fn refresh_palette(&mut self) {
        let def = self.theme_in_use().unwrap_or(self.game.palette_def());
        if let Ok(palette) = Palette::new::<G::Colors>(def) {
            self.palette = palette;
        }
    }

    /// Writes `settings` under [`SETTINGS_KEY`], unless those saved couldn't
    /// be read; once written they are what `storage` holds.
    fn write_settings(&mut self, settings: Settings<G::Settings>) -> Result<(), StorageError> {
        writable(self.unread.settings.as_ref())?;
        self.storage.write(SETTINGS_KEY, &settings.to_ron())?;
        self.stored_settings = settings;
        Ok(())
    }

    /// Loads the settings from `storage`: the defaults if none are saved,
    /// and for each part that can't be read ([`Settings::read`]) its
    /// defaults, with a warning. Fullscreen's default is how the window
    /// opened ([`PlatformFacts::window_mode`](crate::PlatformFacts)). A volume saved at its
    /// group's default is dropped, so it is the default. A layout saved under the
    /// game's old key is taken over ([`saved_layout`](Self::saved_layout)).
    /// The language in use is set from them ([`lang`](Self::lang)). Settings
    /// that can't be read aren't written until a load works.
    fn load_settings(&mut self) {
        self.unread.settings = None;
        let cap_before = self.settings.frame_cap;
        let fullscreen = self.platform.window_mode == crate::WindowMode::Fullscreen;
        let new = Settings {
            fullscreen,
            ..Settings::default()
        };
        let (settings, unread) = match self.storage.read(SETTINGS_KEY) {
            Ok(Some(text)) => Settings::read_over(&text, fullscreen),
            Ok(None) => (new, Vec::new()),
            Err(e) => {
                // check-text: not player text (a warning for the log)
                let why = format!("can't be read: {e}");
                self.unread.settings = Some(e);
                (new, vec![why])
            }
        };
        self.settings = settings;
        for why in unread {
            let (level, category) = (LogLevel::Warn, LogCategory::Storage);
            self.log(
                level,
                category,
                format!("{SETTINGS_KEY}: {why}, using the defaults"),
            );
        }
        // A volume at its group's default is the default: an old save at
        // the old default reads as none set.
        let groups = &self.sound_groups;
        self.settings
            .volumes
            .retain(|group, volume| groups.default_volume(group) != Some(volume));
        self.settings.layout = self.layout_saved_in(self.settings.layout);
        self.stored_settings = self.settings.clone();
        if self.settings.frame_cap != cap_before {
            self.next_frame_cap_serial();
        }
        self.pick_lang();
        self.game.apply_settings(&self.settings, None);
        self.refresh_wide_font();
        self.apply_theme();
    }

    /// Replaces the storage backend (tests keep the
    /// [`MemoryStorage`](crate::storage::MemoryStorage); the platform
    /// installs its own), loads the profiles from it ([`profiles::load`]:
    /// the last one used, the first made on a first launch, a player's
    /// keys from before profiles moved into it) and that profile's key
    /// bindings and settings. A game with a
    /// [default layout](GameData::default_layout) that hasn't set one with
    /// [`use_layout`](Self::use_layout) switches to the profile's saved
    /// layout, else the default.
    #[must_use]
    pub fn with_storage(mut self, mut storage: Box<dyn Storage>) -> Self {
        let old_keys = self.game.keys_before_profiles();
        let lang = self.game.lang();
        let (profiles, warnings) =
            profiles::load(&mut *storage, &old_keys, |n| numbered_profile(lang, n));
        for warning in warnings {
            self.log(LogLevel::Warn, LogCategory::Storage, warning);
        }
        self.storage = ProfileStore::new(storage, profiles.current());
        self.profiles = profiles;
        self.load_player_keys();
        self.load_settings();
        // A layout worked out from the last profile is worked out again; one
        // the game set stays.
        if self.layout_from == LayoutFrom::Profile {
            self.resolve_layout();
        }
        if self.debug_tools {
            self.load_debug_view();
        }
        self
    }

    /// Reads the debug view's channels that are on from the computer's
    /// storage; a value that can't be read leaves them off, with a
    /// warning, and isn't written over.
    fn load_debug_view(&mut self) {
        self.unread.debug_view = None;
        let read = match self.storage.computer().read(DEBUG_VIEW_KEY) {
            Ok(Some(text)) => self.debug_view.read_ron(&text),
            Ok(None) => Ok(()),
            Err(e) => {
                // check-text: not player text (a warning for the log)
                let why = format!("can't be read: {e}");
                self.unread.debug_view = Some(e);
                Err(why)
            }
        };
        if let Err(why) = read {
            let (level, category) = (LogLevel::Warn, LogCategory::Storage);
            self.log(level, category, format!("{DEBUG_VIEW_KEY}: {why}"));
        }
    }

    /// Turns the debug view's channel `id` on or off (ADR-0085) and, with
    /// debug tools on, saves the channels on under [`DEBUG_VIEW_KEY`] in
    /// the computer's storage, for the next launch. The change applies
    /// even if saving fails, as it does when the channels saved couldn't be
    /// read at the launch. With debug tools off nothing is saved (and
    /// nothing is drawn).
    pub fn set_debug_channel(&mut self, id: &str, on: bool) -> Result<(), StorageError> {
        self.debug_view.set(id, on);
        if !self.debug_tools {
            return Ok(());
        }
        writable(self.unread.debug_view.as_ref())?;
        self.storage
            .computer_mut()
            .write(DEBUG_VIEW_KEY, &self.debug_view.to_ron())
    }

    /// The player profiles and the one in use.
    pub fn profiles(&self) -> &Profiles {
        &self.profiles
    }

    /// Makes `id` the profile in use: its settings, key bindings and layout
    /// replace these (if it has no layout yet, the game's
    /// [default](GameData::default_layout), else none: the layout picker's
    /// keys),
    /// and whatever else it keeps is its own from the next read
    /// ([`storage`](Self::storage)). It is the one the next launch opens
    /// on. The switch happens even if the list can't be saved (the next
    /// launch then opens on the profile used before).
    pub fn switch_profile(&mut self, id: ProfileId) -> Result<(), ProfileError> {
        self.profiles.set_current(id)?;
        self.load_profile();
        self.profiles
            .save(self.storage.computer_mut())
            .map_err(ProfileError::Storage)
    }

    /// Loads everything the profile in use holds.
    fn load_profile(&mut self) {
        self.storage.set_profile(self.profiles.current());
        self.load_player_keys();
        self.load_settings();
        self.resolve_layout();
    }

    /// Makes the layout in use the profile's own, else the game's
    /// [default](GameData::default_layout), else none (the layout picker's
    /// keys).
    fn resolve_layout(&mut self) {
        // A new profile: the one in use before is not its own.
        self.layout = None;
        self.layout_from = LayoutFrom::Profile;
        self.refresh_keymap();
    }

    /// The profile's layout that the keymap file has: its chosen one, else
    /// the one saved in its storage, else the one in use, else the game's
    /// [default](GameData::default_layout), else none.
    fn profile_layout(&self) -> Option<Layout> {
        let def = self.game.keymap_def();
        let has = |l: &Layout| def.has_layout(*l);
        self.settings
            .layout()
            .filter(has)
            .or_else(|| self.saved_layout())
            .or_else(|| self.layout.filter(has))
            .or_else(|| self.default_layout())
    }

    /// Adds a profile called `name`, starting from the default options and
    /// keys, and returns its id; the one in use stays. Refused (and
    /// nothing changes) for a name that's empty, too long or taken, past
    /// [`MAX_PROFILES`](profiles::MAX_PROFILES), or if the list can't be
    /// saved, as when it couldn't be read at the launch
    /// ([`Profiles::save`]).
    pub fn add_profile(&mut self, name: &str) -> Result<ProfileId, ProfileError> {
        let mut changed = self.profiles.clone();
        let id = changed.add(name)?;
        self.keep_profiles(changed)?;
        Ok(id)
    }

    /// Renames the profile `id`. Refused (and nothing changes) as
    /// [`add_profile`](Self::add_profile) is.
    pub fn rename_profile(&mut self, id: ProfileId, name: &str) -> Result<(), ProfileError> {
        let mut changed = self.profiles.clone();
        changed.rename(id, name)?;
        self.keep_profiles(changed)
    }

    /// Deletes the profile `id` and every key it holds, and no other
    /// profile's. If it was in use, the first profile left is
    /// ([`switch_profile`](Self::switch_profile)). Refused (and nothing
    /// changes) for the only profile, or if the list can't be saved; once
    /// the list is saved, an error deleting its keys is returned with the
    /// profile gone (they are never read again).
    pub fn delete_profile(&mut self, id: ProfileId) -> Result<(), ProfileError> {
        let mut changed = self.profiles.clone();
        changed.remove(id)?;
        let was_current = self.profiles.current() == id;
        self.keep_profiles(changed)?;
        if was_current {
            self.load_profile();
        }
        profiles::delete_keys(self.storage.computer_mut(), id).map_err(ProfileError::Storage)
    }

    /// Saves `changed` and, once it is saved, takes it as the list.
    fn keep_profiles(&mut self, changed: Profiles) -> Result<(), ProfileError> {
        changed
            .save(self.storage.computer_mut())
            .map_err(ProfileError::Storage)?;
        self.profiles = changed;
        Ok(())
    }
}

/// `base`, a font atlas's widths, in each of `lang`'s languages, the
/// source's and each pack's ([`Lang::widths`]).
fn lang_widths(lang: &Lang, base: &CellWidths) -> BTreeMap<LangCode, CellWidths> {
    let source = &lang.source_lang().code;
    core::iter::once(source)
        .chain(lang.codes())
        .map(|code| (code.clone(), lang.widths(code, base)))
        .collect()
}

/// The name of the profile numbered `n` when the player hasn't named it
/// ([`PROFILE_NUMBERED_TEXT`], in the source language).
fn numbered_profile(lang: &Lang, n: u32) -> String {
    let (text, code) = lang.text_in(&lang.source_lang().code, PROFILE_NUMBERED_TEXT);
    crate::text::fill_values(text, code, &[("n", &n)])
}

#[cfg(test)]
mod lang_tests;
#[cfg(test)]
mod tests;
