//! The player's settings: the engine's (how fast dialogue text is
//! revealed, whether the game fills the screen, the color theme, the
//! volume of each sound group ([`Volumes`]), the frame cap, how the frame
//! fills the window ([`Settings::scale`]), the layout picked, the language picked, and how much the frame moves and flashes:
//! [`Motion`], the shake strength and flashing) and the game's own
//! ([`Settings::game`], a [`GameSettings`]). [`Ctx`](crate::Ctx) loads
//! them with its storage, from one record under [`SETTINGS_KEY`] in the
//! profile in use, and saves them when they change
//! ([`Ctx::change_settings`](crate::Ctx::change_settings)). The engine
//! writes and reads its own settings for every game; a game's own are the
//! record's `game` ([`Settings::to_ron`]). Key bindings are saved apart.
//!
//! **The language.** [`Settings::language`] is the language the player
//! picked, `None` until they pick one; until then the game's policy
//! ([`GameData::first_language`](crate::GameData::first_language), a
//! [`FirstLanguage`]) says which language a start shows, and that pick
//! isn't saved. The saved form writes the tag as text
//! ([`language_to_text`]) and reads it back with
//! [`language_from_text`], text that isn't a tag reading as `None`.

mod saved;

use crate::prelude::*;
use alloc::collections::BTreeMap;
use core::fmt::Debug;

use serde::Serialize;
use serde::de::DeserializeOwned;
use shuyi_assets::keymap::Layout;
use shuyi_assets::lang::LangCode;

use crate::audio::groups::{MUSIC, SFX, VOICE};
use crate::frame::console::ScaleMode;
use crate::frame_cap::{self, FrameCap, Rest};

/// [`Storage`](crate::storage::Storage) key under which the settings are
/// saved ([`Settings::to_ron`]).
pub const SETTINGS_KEY: &str = "settings";

/// The loudest volume setting; 0 is silent.
pub const MAX_VOLUME: u8 = 100;

/// The volumes the player set, by sound group
/// ([`groups`](crate::audio::groups)): each a position on the loudness
/// curve, 0 (silent) to [`MAX_VOLUME`]. A group not in it is at its
/// default ([`SoundGroups::default_volume`](crate::audio::SoundGroups::default_volume)),
/// and a group the game no longer has is kept and plays nothing. Change it
/// through [`Ctx::preview_volume`](crate::Ctx::preview_volume), which
/// takes a group set back to its default out of it.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(transparent)]
pub struct Volumes(BTreeMap<String, u8>);

impl Volumes {
    /// The volume the player set for `group`, if they set one.
    pub fn get(&self, group: &str) -> Option<u8> {
        self.0.get(group).copied()
    }

    /// Sets `group`'s volume (above [`MAX_VOLUME`] counts as it).
    pub fn set(&mut self, group: &str, volume: u8) {
        self.0.insert(group.to_owned(), volume.min(MAX_VOLUME));
    }

    /// Takes `group` out, so it is at its default again: the volume it
    /// had, if any.
    pub fn remove(&mut self, group: &str) -> Option<u8> {
        self.0.remove(group)
    }

    /// Sets `group` where an old linear volume of `percent` (0–100) sounds
    /// the same on the decibel curve, the default one
    /// ([`position_of_linear`](crate::audio::loudness::position_of_linear)):
    /// for a saved form that reads the volumes it wrote before the curve. A
    /// game on the straight line (ADR-0158) sets the same number with
    /// [`set`](Self::set) instead.
    pub fn set_from_linear(&mut self, group: &str, percent: u8) {
        self.set(group, crate::audio::loudness::position_of_linear(percent));
    }

    /// Every group the player set, with its volume, by id.
    pub fn iter(&self) -> impl Iterator<Item = (&str, u8)> {
        self.0
            .iter()
            .map(|(group, &volume)| (group.as_str(), volume))
    }

    /// Whether the player set none: every group is at its default.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Keeps only the groups `keep` says to.
    pub(crate) fn retain(&mut self, mut keep: impl FnMut(&str, u8) -> bool) {
        self.0.retain(|group, volume| keep(group, *volume));
    }
}

/// Reads a volume a saved form wrote before the loudness curve, a bare
/// number, as `Some`: for an `Option<u8>` field that is read and never
/// written, `#[serde(deserialize_with = "…::old_volume", skip_serializing)]`
/// in a record with `#[serde(default)]`, so a save without it reads `None`.
pub fn old_volume<'de, D: serde::Deserializer<'de>>(volume: D) -> Result<Option<u8>, D::Error> {
    <u8 as serde::Deserialize>::deserialize(volume).map(Some)
}

/// Reads the volumes a saved form wrote before the loudness curve, each
/// linear (0–100) and `None` where the save has none, into `volumes`
/// where they sound the same ([`Volumes::set_from_linear`]): `music`,
/// `sfx` and `voice`.
pub fn read_old_volumes(
    volumes: &mut Volumes,
    music: Option<u8>,
    sound: Option<u8>,
    voice: Option<u8>,
) {
    for (group, percent) in [(MUSIC, music), (SFX, sound), (VOICE, voice)] {
        if let Some(percent) = percent {
            volumes.set_from_linear(group, percent);
        }
    }
}

/// The language a start shows while the player hasn't picked one
/// ([`Settings::language`] is `None`): the game's policy,
/// [`GameData::first_language`](crate::GameData::first_language). The pick
/// isn't saved, so until the player picks, each start follows it again.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum FirstLanguage {
    /// The game's language that fits the system's languages
    /// ([`best_match`](shuyi_assets::lang::best_match) among the source and
    /// the packs, never the debug language), else the source.
    #[default]
    System,
    /// The source language.
    Source,
    /// This language: a build that ships one.
    ///
    /// A build made in one language (`shuyi bake --lang`) says which in
    /// its pack ([`PackInfo::lang_code`](shuyi_assets::pack::PackInfo::lang_code),
    /// or [`Bundle::language`](shuyi_assets::bundle::Bundle::language) of a
    /// bundle with its layer), and the game answers with it:
    ///
    /// ```
    /// use shuyi_assets::lang::LangCode;
    /// use shuyi_assets::pack::PackInfo;
    /// use shuyi_core::ContentHash;
    /// use shuyi_ui::settings::FirstLanguage;
    ///
    /// fn first_language(info: &PackInfo) -> FirstLanguage {
    ///     match info.lang_code() {
    ///         Some(code) => FirstLanguage::Fixed(code),
    ///         None => FirstLanguage::System,
    ///     }
    /// }
    ///
    /// let mut info = PackInfo::new("my-game 1", None, ContentHash(1));
    /// assert_eq!(first_language(&info), FirstLanguage::System);
    /// info.lang = Some("ja".to_owned());
    /// let japanese = LangCode::new("ja").unwrap();
    /// assert_eq!(first_language(&info), FirstLanguage::Fixed(japanese));
    /// ```
    Fixed(LangCode),
}

/// The text a saved form writes for the language picked
/// ([`Settings::language`]): its tag.
pub fn language_to_text(language: Option<&LangCode>) -> Option<String> {
    language.map(|code| code.as_str().to_owned())
}

/// The language a saved form wrote as `text` ([`language_to_text`]): text
/// that isn't a tag reads as none picked.
pub fn language_from_text(text: Option<&str>) -> Option<LangCode> {
    text.and_then(|text| LangCode::parse(text).ok())
}

/// How fast dialogue text is revealed.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum TextSpeed {
    /// Half the normal speed.
    Slow,
    /// The normal speed.
    #[default]
    Normal,
    /// Twice the normal speed.
    Fast,
    /// A whole page at once.
    Instant,
}

impl TextSpeed {
    /// Every speed, slowest first.
    pub const ALL: [Self; 4] = [Self::Slow, Self::Normal, Self::Fast, Self::Instant];

    /// Characters revealed per second (*tunable*); `None` shows a page at
    /// once.
    pub const fn chars_per_s(self) -> Option<f32> {
        match self {
            Self::Slow => Some(30.0),
            Self::Normal => Some(60.0),
            Self::Fast => Some(120.0),
            Self::Instant => None,
        }
    }

    /// The key of the name an options screen shows
    /// ([`Ctx::text`](crate::Ctx::text)).
    pub const fn key(self) -> &'static str {
        match self {
            Self::Slow => "options.value.slow",
            Self::Normal => "options.value.normal",
            Self::Fast => "options.value.fast",
            Self::Instant => "options.value.instant",
        }
    }
}

/// How much the frame moves on its own, as the player set it: a player
/// who needs less motion picks [`Reduced`](Self::Reduced), and a screen's
/// idle decoration then holds still
/// ([`Ctx::shows_idle_motion`](crate::Ctx::shows_idle_motion)), as should
/// whatever shakes or slides for show.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum Motion {
    /// Everything moves as the game draws it.
    #[default]
    Full,
    /// Less motion: no idle decoration, nothing shaking or sliding for
    /// show.
    Reduced,
}

impl Motion {
    /// Every choice, the default first.
    pub const ALL: [Self; 2] = [Self::Full, Self::Reduced];

    /// The key of the name an options screen shows
    /// ([`Ctx::text`](crate::Ctx::text)).
    pub const fn key(self) -> &'static str {
        match self {
            Self::Full => "options.value.full",
            Self::Reduced => "options.value.reduced",
        }
    }
}

/// The strongest shake setting ([`Settings::shake_strength`]), the
/// default: a frame shakes as the game asks. 0 shakes nothing.
pub const MAX_SHAKE_STRENGTH: u8 = 100;

/// What the game's sound does while its window has no focus.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum BackgroundAudio {
    /// The sound goes on as it was.
    #[default]
    Keep,
    /// The music, the sounds and the voices are silent; the music keeps
    /// its place, and the player's volumes come back with the focus.
    Mute,
}

/// What a game does while its window has no focus
/// ([`GameSettings::BACKGROUND`]): whether it pauses, what its sound
/// does, and how many frames it shows. A game writes it from [`KEEP_RUNNING`](Self::KEEP_RUNNING):
/// `Background::KEEP_RUNNING.paused().muted()`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct Background {
    /// Whether the game stops: no update, no steps and no time for its
    /// screens, its last frame shown again.
    pub pause: bool,
    /// What its sound does.
    pub audio: BackgroundAudio,
    /// The most frames a second it shows, where that is fewer than the
    /// player's cap ([`Settings::frame_cap`]); `None` shows as many as with
    /// the focus. The simulation's steps follow the time either way.
    pub frame_cap: Option<FrameCap>,
}

impl Background {
    /// The game runs on with its sound, as with the focus.
    pub const KEEP_RUNNING: Self = Self {
        pause: false,
        audio: BackgroundAudio::Keep,
        frame_cap: None,
    };

    /// The same, and the game pauses.
    #[must_use]
    pub const fn paused(self) -> Self {
        Self {
            pause: true,
            ..self
        }
    }

    /// The same, and the game's sound is muted.
    #[must_use]
    pub const fn muted(self) -> Self {
        Self {
            audio: BackgroundAudio::Mute,
            ..self
        }
    }

    /// The same, showing at most `cap` frames a second: the player's cap
    /// still holds where it is lower, and [`FrameCap::Off`] here limits
    /// nothing.
    #[must_use]
    pub const fn with_frame_cap(self, cap: FrameCap) -> Self {
        Self {
            frame_cap: Some(cap),
            ..self
        }
    }
}

impl Default for Background {
    fn default() -> Self {
        Self::KEEP_RUNNING
    }
}

/// The settings a game adds to the engine's: its own, and its color
/// themes. The engine saves both with its own settings
/// ([`Settings::to_ron`]), so a game's type names only what it adds:
///
/// ```
/// use serde::{Deserialize, Serialize};
/// use shuyi_ui::settings::{GameSettings, Settings};
///
/// #[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
/// #[serde(default)]
/// struct Prefs {
///     hard: bool,
/// }
///
/// impl GameSettings for Prefs {
///     type Theme = ();
/// }
///
/// let mut settings = Settings::<Prefs>::default();
/// settings.game.hard = true;
/// let saved = settings.to_ron();
/// assert!(saved.ends_with("game:(hard:true))"));
/// assert_eq!(Settings::from_ron(&saved), Ok(settings));
/// ```
///
/// `#[serde(default)]` lets a save from before a setting was added read,
/// the new one at its default.
#[diagnostic::on_unimplemented(
    message = "`{Self}` is not a game's settings: it doesn't implement `GameSettings`",
    label = "write `impl GameSettings for {Self}`, or use `()`",
    note = "a game's settings are those it adds to the engine's, which the engine saves with its own (derive `Serialize` and `Deserialize`); a game with none of its own uses `()`, as `BasicData` does",
    note = "the book's chapter: https://shuyi.dev/learn/book/saves-and-settings/"
)]
pub trait GameSettings:
    Debug + Clone + PartialEq + Eq + Default + Serialize + DeserializeOwned + 'static
{
    /// The game's color themes, each a palette
    /// ([`GameData::theme_def`](crate::GameData::theme_def)); `()` for a
    /// game with one.
    type Theme: Debug + Copy + PartialEq + Eq + Default + Serialize + DeserializeOwned + 'static;

    /// The frame cap a new player starts with
    /// ([`Settings::frame_cap`]): 60 frames a second unless the game says
    /// otherwise ([`FrameCap`] says why).
    const DEFAULT_FRAME_CAP: FrameCap = FrameCap::DEFAULT;

    /// The frame caps the options screen's Frame rate row steps through,
    /// in order ([`OptionRow::frame_cap`](crate::screens::options::OptionRow::frame_cap)):
    /// 30, 60, 120, 144, 165 and 240 frames a second, then none, unless the
    /// game says otherwise ([`frame_cap::CHOICES`]).
    const FRAME_CAP_CHOICES: &[FrameCap] = &frame_cap::CHOICES;

    /// How the game's frame fills a window ([`ScaleMode`], ADR-0140): by
    /// the largest whole scale, letterboxed ([`ScaleMode::Integer`]),
    /// unless the game says otherwise, until the player picks
    /// ([`Settings::scale`]). A backend that shows its display 1:1 ignores
    /// it.
    const DEFAULT_SCALE: ScaleMode = ScaleMode::Integer;

    /// What the game does while its window has no focus (ADR-0077): it
    /// keeps running with its sound, at the player's frame cap
    /// ([`Background::KEEP_RUNNING`]), unless the game says otherwise.
    /// `()`, the settings of a game with none of its own, shows at most 30
    /// frames a second there.
    const BACKGROUND: Background = Background::KEEP_RUNNING;

    /// When the game rests, and how many frames a second it shows then:
    /// 20 after about a second with no input and a picture that hardly
    /// changes ([`Rest::DEFAULT`]), unless the game says otherwise.
    /// [`Rest::NEVER`] never rests.
    const REST: Rest = Rest::DEFAULT;

    /// Reads the game's own settings from `text`, a record saved before the
    /// engine wrote its own settings: the game's fields lie among the
    /// engine's, with no `game` around them. `settings` has the engine's
    /// already read, and the theme from the record's `theme`; the answer
    /// is `settings` with the game's in it. `text` has no name before its
    /// `(`.
    ///
    /// The default reads `Self` from the record, which fits a game whose
    /// fields keep the names they had. A game whose old form differs, or
    /// had versions, reads it here, and may change the engine's settings
    /// too (old volumes it reads another way). `Err` says why the text
    /// can't be read: the engine's settings are kept, and the game's are
    /// its defaults.
    // check-text: not player text (warnings for the log)
    fn from_old_ron(text: &str, settings: Settings<Self>) -> Result<Settings<Self>, String> {
        let game = saved::value(text)?;
        Ok(Settings { game, ..settings })
    }
}

/// No settings of the game's own, and one palette: the engine's settings
/// alone. Without the focus it shows at most 30 frames a second.
impl GameSettings for () {
    type Theme = ();

    const BACKGROUND: Background = Background::KEEP_RUNNING.with_frame_cap(FrameCap::Fps(30));

    fn from_old_ron(_: &str, settings: Settings<Self>) -> Result<Settings<Self>, String> {
        Ok(settings)
    }
}

/// Everything an options screen sets: the engine's settings and the
/// game's. The defaults are a new player's.
#[derive(Debug, Clone, PartialEq, Eq)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "each is a setting the player turns on or off by itself: no state they make up together"
)]
pub struct Settings<S: GameSettings> {
    /// How fast dialogue text is revealed.
    pub text_speed: TextSpeed,
    /// Whether the game fills the screen.
    pub fullscreen: bool,
    /// The color theme: the palette the game draws with.
    pub theme: S::Theme,
    /// The color theme the player picked by name, one of the game's
    /// [`named_themes`](crate::GameData::named_themes): `None` until they
    /// pick, and for the game's own palette. It goes before
    /// [`theme`](Self::theme), and a name the game no longer has is kept
    /// and shows as none.
    pub named_theme: Option<String>,
    /// The volume of each sound group the player set; the others are at
    /// their defaults. Read one with [`Ctx::volume`](crate::Ctx::volume).
    pub volumes: Volumes,
    /// Whether voice clips play
    /// ([`Ctx::play_voice`](crate::Ctx::play_voice)). Turning it off stops
    /// the one playing.
    pub voices: bool,
    /// The most frames a second the platform shows: the game's
    /// [`GameSettings::DEFAULT_FRAME_CAP`] until the player picks another.
    /// Every change of it takes the next serial, which the platform reports
    /// once it has applied it; a game that wants to know when asks with
    /// [`Ctx::request_frame_cap`](crate::Ctx::request_frame_cap).
    pub frame_cap: FrameCap,
    /// How the player wants the frame to fill the window; `None` until they
    /// pick, and the game's own then holds
    /// ([`GameData::default_scale`](crate::GameData::default_scale)). Read
    /// the one in use with [`Ctx::scale_mode`](crate::Ctx::scale_mode).
    pub scale: Option<ScaleMode>,
    /// The layout the player picked; `None` until they have. Changed only
    /// by [`Ctx::choose_layout`](crate::Ctx::choose_layout), which also
    /// switches the keys.
    pub(crate) layout: Option<Layout>,
    /// The language the player picked; `None` until they pick one (the
    /// game's [`FirstLanguage`] then says which a start shows). Change it
    /// through [`Ctx::preview_settings`](crate::Ctx::preview_settings) or
    /// [`Ctx::change_settings`](crate::Ctx::change_settings): every screen
    /// shows it at once. A language the game has no pack for shows
    /// through its chain ([`Lang::chain`](shuyi_assets::lang::Lang::chain)).
    pub language: Option<LangCode>,
    /// How much the frame moves on its own ([`Motion`]).
    pub motion: Motion,
    /// How strongly the frame shakes, 0 (not at all) to
    /// [`MAX_SHAKE_STRENGTH`] (as the game asks): a shake's trauma is
    /// scaled by it, `trauma × shake_strength / 100`
    /// ([`Shake`](crate::frame::shake::Shake)).
    pub shake_strength: u8,
    /// Whether the frame may flash at full strength. Off, a
    /// [`Flash`](crate::frame::flash::Flash) is at most
    /// [`GENTLE_FLASH`](crate::frame::flash::GENTLE_FLASH) strong. On or
    /// off, no more than three flashes start in any one second.
    pub flashing: bool,
    /// Whether the frame's top-right corner shows the frames a second the
    /// platform measured (`60 fps`), for a player who reports that the game
    /// runs badly: at rest, its rest rate ([`Rest`]). Off until the player
    /// turns it on
    /// ([`OptionRow::show_frame_rate`](crate::screens::options::OptionRow::show_frame_rate)).
    pub show_frame_rate: bool,
    /// Which of the game's text sizes the player picked: an index into
    /// [`GameData::text_sizes`](crate::GameData::text_sizes), 0 the first
    /// ([`OptionRow::text_size`](crate::screens::options::OptionRow::text_size)).
    /// One past the list shows as the first.
    pub text_size: u8,
    /// The game's own settings.
    pub game: S,
}

impl<S: GameSettings> Default for Settings<S> {
    fn default() -> Self {
        Self {
            text_speed: TextSpeed::default(),
            fullscreen: false,
            theme: S::Theme::default(),
            named_theme: None,
            volumes: Volumes::default(),
            voices: true,
            frame_cap: S::DEFAULT_FRAME_CAP,
            scale: None,
            layout: None,
            language: None,
            motion: Motion::Full,
            shake_strength: MAX_SHAKE_STRENGTH,
            flashing: true,
            show_frame_rate: false,
            text_size: 0,
            game: S::default(),
        }
    }
}

impl<S: GameSettings> Settings<S> {
    /// The layout the player picked, if they have.
    pub fn layout(&self) -> Option<Layout> {
        self.layout
    }

    /// The same settings with `layout` as the one picked.
    #[must_use]
    pub fn with_layout(mut self, layout: Layout) -> Self {
        self.layout = Some(layout);
        self
    }

    /// The same settings with `other`'s layout picked (or none): to
    /// compare two settings but for the layout.
    #[must_use]
    pub fn with_layout_of(mut self, other: &Self) -> Self {
        self.layout = other.layout;
        self
    }

    /// The defaults, keeping what isn't a preference with a default: the
    /// layout and the language picked (an options screen's "Restore
    /// defaults" never switches a reader's language under them).
    #[must_use]
    pub fn restored(&self) -> Self {
        Self {
            layout: self.layout,
            language: self.language.clone(),
            ..Self::default()
        }
    }

    /// The saved form: one RON record with every setting of the engine's,
    /// the theme, and the game's own in `game`
    /// (`(text_speed:Fast,…,theme:(),game:(look:Tiles))`).
    pub fn to_ron(&self) -> String {
        saved::write(self)
    }

    /// Reads the saved form, as far as it can: the settings, and why each
    /// part that can't be read is at its default (the theme, the game's
    /// own settings, or the whole record). What isn't in the text is at
    /// its default. A record from before the engine wrote its own
    /// settings reads too ([`GameSettings::from_old_ron`]).
    pub fn read(text: &str) -> (Self, Vec<String>) {
        saved::read(text, false)
    }

    /// [`read`](Self::read) for a window that opened filling the screen or
    /// not: what the Fullscreen setting is where the text holds none.
    pub(crate) fn read_over(text: &str, fullscreen: bool) -> (Self, Vec<String>) {
        saved::read(text, fullscreen)
    }

    /// Reads the saved form whole ([`read`](Self::read)): `Err` says why
    /// if any part of it can't be read.
    // check-text: not player text (warnings for the log)
    pub fn from_ron(text: &str) -> Result<Self, String> {
        match Self::read(text) {
            (settings, why) if why.is_empty() => Ok(settings),
            (_, why) => Err(why.join("; ")),
        }
    }
}

/// Why `text` isn't a record of the engine's settings, if it isn't: the
/// engine's own fields only, whatever the game's theme and settings hold.
pub(crate) fn check_record(text: &str) -> Result<(), String> {
    saved::check(text)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audio::groups::{MUSIC, SFX, VOICE};
    use crate::input::sample::LEFT_HANDED;
    use crate::toy::{Prefs, Theme};

    type Settings = super::Settings<Prefs>;

    #[test]
    fn the_defaults_are_a_new_players() {
        let s = Settings::default();
        assert_eq!(s.text_speed, TextSpeed::Normal);
        assert_eq!(s.text_speed.chars_per_s(), Some(60.0));
        assert!(!s.fullscreen);
        assert_eq!(s.theme, Theme::default());
        assert!(s.volumes.is_empty(), "every group at its default");
        assert!(s.voices);
        assert_eq!(s.frame_cap, FrameCap::Fps(60));
        assert_eq!(s.scale, None, "the game's own");
        assert_eq!(s.layout(), None);
        assert_eq!(s.language, None);
        assert_eq!(s.motion, Motion::Full);
        assert_eq!(s.shake_strength, 100);
        assert!(s.flashing);
        assert!(!s.show_frame_rate);
        assert_eq!(s.game, Prefs::default());
    }

    fn code(text: &str) -> LangCode {
        LangCode::new(text).unwrap_or_else(|| panic!("{text}"))
    }

    #[test]
    fn restoring_keeps_only_the_layout_and_the_language() {
        let mut s = Settings::default().with_layout(LEFT_HANDED);
        s.language = Some(code("pt-BR"));
        s.text_speed = TextSpeed::Fast;
        s.fullscreen = true;
        s.theme = Theme::Night;
        s.volumes.set(MUSIC, 3);
        s.volumes.set(SFX, 4);
        s.voices = false;
        s.volumes.set(VOICE, 5);
        s.frame_cap = FrameCap::Off;
        s.scale = Some(ScaleMode::Integer);
        s.motion = Motion::Reduced;
        s.shake_strength = 0;
        s.flashing = false;
        s.game.speed = 9;
        assert_eq!(s.layout(), Some(LEFT_HANDED));
        let mut kept = Settings::default().with_layout(LEFT_HANDED);
        kept.language = Some(code("pt-BR"));
        assert_eq!(s.restored(), kept);
    }

    #[test]
    fn the_language_is_saved_as_its_tag_and_text_that_isnt_one_reads_as_none() {
        assert_eq!(language_to_text(Some(&code("pt-BR"))), Some("pt-BR".into()));
        assert_eq!(language_to_text(None), None);
        assert_eq!(language_from_text(Some("pt_br")), Some(code("pt-BR")));
        assert_eq!(language_from_text(Some("not a tag")), None);
        assert_eq!(language_from_text(None), None);
        assert_eq!(FirstLanguage::default(), FirstLanguage::System);
        // The toy's saved form and the engine's.
        let s = Settings {
            language: Some(code("ja")),
            ..Settings::default()
        };
        assert!(
            s.to_ron().contains("language:Some(\"ja\")"),
            "{}",
            s.to_ron()
        );
        assert_eq!(Settings::from_ron(&s.to_ron()), Ok(s));
        let e = super::Settings::<()> {
            language: Some(code("pt-BR")),
            ..super::Settings::default()
        };
        let text = e.to_ron();
        assert!(text.contains("language:Some(\"pt-BR\")"), "{text}");
        assert_eq!(super::Settings::from_ron(&text), Ok(e));
        // Saves from before the language read as none picked, and so does
        // one whose text isn't a tag.
        let read = |text| Settings::from_ron(text).map(|s| s.language);
        assert_eq!(read("Toy(speed: 1)"), Ok(None));
        assert_eq!(read("Toy(language: Some(\"??\"))"), Ok(None));
        let read = |text| super::Settings::<()>::from_ron(text).map(|s| s.language);
        assert_eq!(read("(text_speed: Fast)"), Ok(None));
        assert_eq!(read("(language: Some(\"de\"))"), Ok(Some(code("de"))));
    }

    #[test]
    fn another_settings_layout_is_taken_with_or_without_one() {
        let mut s = Settings::default();
        s.game.speed = 4;
        let left = Settings::default().with_layout(LEFT_HANDED);
        let taken = s.clone().with_layout_of(&left);
        assert_eq!(taken.layout(), Some(LEFT_HANDED));
        assert_eq!(taken.game.speed, 4);
        assert_eq!(taken.with_layout_of(&Settings::default()), s);
    }

    #[test]
    fn the_saved_form_holds_the_games_part() {
        let mut s = Settings::default().with_layout(LEFT_HANDED);
        s.game.speed = 7;
        s.theme = Theme::Night;
        let text = s.to_ron();
        assert!(text.ends_with("theme:Night,game:(speed:7))"), "{text}");
        assert_eq!(Settings::from_ron(&text), Ok(s));
        assert!(Settings::from_ron("nonsense").is_err());
    }

    #[test]
    fn a_game_with_no_settings_of_its_own_saves_the_engines() {
        let mut s = super::Settings::<()>::default().with_layout(LEFT_HANDED);
        s.text_speed = TextSpeed::Instant;
        s.volumes.set(SFX, 12);
        s.voices = false;
        s.volumes.set("ambience", 30);
        s.frame_cap = FrameCap::Fps(144);
        let text = s.to_ron();
        assert!(
            text.contains("volumes:{\"ambience\":30,\"sfx\":12}"),
            "{text}"
        );
        assert!(!text.contains("_volume"), "no old field is written: {text}");
        assert_eq!(super::Settings::from_ron(&text), Ok(s));
        let s = super::Settings::<()>::default();
        assert_eq!(super::Settings::from_ron(&s.to_ron()), Ok(s));
    }

    #[test]
    fn the_blank_templates_saved_settings_read_back_through_no_settings() {
        // What `shuyi new blank`'s `Prefs::to_ron` wrote before its game
        // took `()` for its settings.
        let saved = "(text_speed:Fast,fullscreen:true,music_volume:3,sound_volume:7)";
        let mut s = super::Settings::<()> {
            text_speed: TextSpeed::Fast,
            fullscreen: true,
            ..super::Settings::default()
        };
        s.volumes.set_from_linear(MUSIC, 3);
        s.volumes.set_from_linear(SFX, 7);
        assert_eq!(super::Settings::from_ron(saved), Ok(s));
        assert_eq!(
            super::Settings::from_ron("Settings()"),
            Ok(super::Settings::<()>::default())
        );
        assert!(super::Settings::<()>::from_ron("(fullscreen: maybe)").is_err());
        // A layout no keymap could name is dropped, not an error.
        let odd = super::Settings::<()>::from_ron("(layout: Some(\"two words\"))");
        assert_eq!(odd.map(|s| s.layout()), Ok(None));
    }

    /// A game with a default frame cap of its own.
    #[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
    struct Fast;

    impl GameSettings for Fast {
        type Theme = ();
        const DEFAULT_FRAME_CAP: FrameCap = FrameCap::Fps(120);
        const FRAME_CAP_CHOICES: &[FrameCap] = &[FrameCap::Fps(120), FrameCap::Off];
    }

    #[test]
    fn the_frame_cap_is_the_games_default_until_the_player_picks() {
        assert_eq!(
            super::Settings::<()>::default().frame_cap,
            FrameCap::Fps(60)
        );
        assert_eq!(<() as GameSettings>::FRAME_CAP_CHOICES, &frame_cap::CHOICES);
        let mut s = super::Settings::<Fast>::default();
        assert_eq!(s.frame_cap, FrameCap::Fps(120));
        assert_eq!(Fast::FRAME_CAP_CHOICES.len(), 2);
        s.frame_cap = FrameCap::Off;
        assert_eq!(s.restored().frame_cap, FrameCap::Fps(120));
        // A save without one reads the game's default, not the engine's.
        let (read, _) = super::Settings::<Fast>::read("(text_speed:Fast,game:())");
        assert_eq!(read.frame_cap, FrameCap::Fps(120));
    }

    #[test]
    fn the_background_keeps_running_until_the_game_says() {
        let keep = Background::KEEP_RUNNING;
        assert_eq!((keep.pause, keep.audio), (false, BackgroundAudio::Keep));
        assert_eq!(Background::default(), keep);
        assert_eq!(keep.frame_cap, None);
        let capped = keep.paused().with_frame_cap(FrameCap::Fps(30));
        assert_eq!(capped.frame_cap, Some(FrameCap::Fps(30)));
        assert!(capped.pause);
        assert_eq!(
            <() as GameSettings>::BACKGROUND,
            keep.with_frame_cap(FrameCap::Fps(30))
        );
        assert_eq!(Prefs::BACKGROUND, keep);
        let paused = keep.paused();
        assert_eq!((paused.pause, paused.audio), (true, BackgroundAudio::Keep));
        let muted = keep.muted();
        assert_eq!((muted.pause, muted.audio), (false, BackgroundAudio::Mute));
        let both = keep.paused().muted();
        assert_eq!(both, keep.muted().paused());
        assert_eq!((both.pause, both.audio), (true, BackgroundAudio::Mute));
    }

    #[test]
    fn a_toy_save_without_a_frame_cap_reads_the_default() {
        let read = |text| Settings::from_ron(text).map(|s| s.frame_cap);
        assert_eq!(read("Toy(speed: 1)"), Ok(FrameCap::Fps(60)));
        assert_eq!(read("Toy(frame_cap: Off)"), Ok(FrameCap::Off));
        let s = Settings {
            frame_cap: FrameCap::Fps(240),
            ..Settings::default()
        };
        assert!(s.to_ron().contains("frame_cap:Fps(240)"), "{}", s.to_ron());
        assert_eq!(Settings::from_ron(&s.to_ron()), Ok(s));
    }

    /// The toy's saved form and the engine's.
    #[test]
    fn a_picked_scale_is_saved_and_a_save_without_one_reads_as_none_picked() {
        let toy = |text: &str| Settings::from_ron(text).map(|s| s.scale);
        assert_eq!(toy("Toy(speed: 1)"), Ok(None));
        let engine = |text: &str| super::Settings::<()>::from_ron(text).map(|s| s.scale);
        assert_eq!(engine("(text_speed: Fast)"), Ok(None));
        for mode in ScaleMode::ALL {
            let s = Settings {
                scale: Some(mode),
                ..Settings::default()
            };
            assert_eq!(toy(&s.to_ron()), Ok(Some(mode)));
            let s = super::Settings::<()> {
                scale: Some(mode),
                ..super::Settings::default()
            };
            assert_eq!(engine(&s.to_ron()), Ok(Some(mode)));
        }
    }

    #[test]
    fn an_old_toy_save_reads_its_linear_volumes_where_they_sound_the_same() {
        let old = "Toy(speed: 2, music_volume: 35, sound_volume: 80)";
        let s = Settings::from_ron(old).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(
            (s.volumes.get(MUSIC), s.volumes.get(SFX)),
            (Some(85), Some(97))
        );
        assert_eq!(s.game.speed, 2);
        let text = s.to_ron();
        assert!(text.contains("volumes:{\"music\":85,\"sfx\":97}"), "{text}");
        assert!(!text.contains("_volume"), "no old field is written: {text}");
        assert_eq!(Settings::from_ron(&text), Ok(s));
    }

    #[test]
    fn engine_settings_saved_without_a_frame_cap_read_the_default() {
        let read = |text| super::Settings::<()>::from_ron(text).map(|s| s.frame_cap);
        assert_eq!(read("(text_speed:Fast)"), Ok(FrameCap::Fps(60)));
        assert_eq!(read("(frame_cap:Off)"), Ok(FrameCap::Off));
        assert_eq!(read("(frame_cap:Fps(30))"), Ok(FrameCap::Fps(30)));
    }

    #[test]
    fn volumes_are_set_taken_back_to_the_default_and_restored() {
        let mut s = Settings::default();
        s.volumes.set(MUSIC, 40);
        assert!(!s.volumes.is_empty());
        s.volumes.set(SFX, 200);
        assert_eq!(
            (s.volumes.get(MUSIC), s.volumes.get(SFX)),
            (Some(40), Some(100))
        );
        assert_eq!(s.volumes.get(VOICE), None);
        assert_eq!(s.volumes.remove(MUSIC), Some(40));
        assert_eq!(s.volumes.remove(MUSIC), None);
        let set: Vec<_> = s.volumes.iter().collect();
        assert_eq!(set, [(SFX, 100)]);
        assert!(s.restored().volumes.is_empty());
        s.volumes.set_from_linear(VOICE, 80);
        assert_eq!(s.volumes.get(VOICE), Some(97));
    }

    #[test]
    fn an_old_engine_save_reads_its_linear_volumes_where_they_sound_the_same() {
        let old = "(music_volume: 35, sound_volume: 80, voice_volume: 100)";
        let s = super::Settings::<()>::from_ron(old).unwrap_or_else(|e| panic!("{e}"));
        let read = [MUSIC, SFX, VOICE].map(|g| s.volumes.get(g));
        assert_eq!(read, [Some(85), Some(97), Some(100)]);
        let text = s.to_ron();
        assert!(text.contains("volumes:{"), "{text}");
        assert!(
            !text.contains("music_volume") && !text.contains("sound_volume"),
            "{text}"
        );
        assert_eq!(super::Settings::from_ron(&text), Ok(s));
    }

    #[test]
    fn the_motion_shake_and_flashing_are_saved_and_an_old_save_reads_the_defaults() {
        let toy = Settings {
            motion: Motion::Reduced,
            shake_strength: 50,
            flashing: false,
            ..Settings::default()
        };
        let text = toy.to_ron();
        assert!(
            text.contains("motion:Reduced,shake_strength:50,flashing:false"),
            "{text}"
        );
        assert_eq!(Settings::from_ron(&text), Ok(toy));
        let engine = super::Settings::<()> {
            motion: Motion::Reduced,
            shake_strength: 0,
            flashing: false,
            ..super::Settings::default()
        };
        let text = engine.to_ron();
        assert!(
            text.contains("motion:Reduced,shake_strength:0,flashing:false"),
            "{text}"
        );
        assert_eq!(super::Settings::from_ron(&text), Ok(engine));
        // Saves from before them read the defaults.
        let read =
            |s: Result<Settings, String>| s.map(|s| (s.motion, s.shake_strength, s.flashing));
        assert_eq!(
            read(Settings::from_ron("Toy(speed: 1)")),
            Ok((Motion::Full, 100, true))
        );
        let old = super::Settings::<()>::from_ron("(text_speed: Fast)")
            .map(|s| (s.motion, s.shake_strength, s.flashing));
        assert_eq!(old, Ok((Motion::Full, 100, true)));
        // A strength past the most reads as the most.
        let past = super::Settings::<()>::from_ron("(shake_strength: 250)");
        assert_eq!(past.map(|s| s.shake_strength), Ok(100));
        let keys: Vec<_> = Motion::ALL.iter().map(|m| m.key()).collect();
        assert_eq!(keys, ["options.value.full", "options.value.reduced"]);
    }

    #[test]
    fn text_speeds_double_each_step_and_instant_has_none() {
        let speeds: Vec<_> = TextSpeed::ALL.iter().map(|s| s.chars_per_s()).collect();
        assert_eq!(speeds, [Some(30.0), Some(60.0), Some(120.0), None]);
        let keys: Vec<_> = TextSpeed::ALL.iter().map(|s| s.key()).collect();
        let value = |name: &str| format!("options.value.{name}");
        assert_eq!(keys, ["slow", "normal", "fast", "instant"].map(value));
    }
}
