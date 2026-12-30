//! [`PlatformFacts`]: where the game runs, as its screens see it
//! ([`Ctx::platform`](crate::Ctx::platform)). A fact is constant for a
//! run: the platform's backend says them before the game loads, read from
//! its target's profile ([`TargetProfile`]) or from the system.
//!
//! A screen asks a fact instead of a `cfg!`, so a test can run it as any
//! target: offer Quit only where [`can_quit`](PlatformFacts::can_quit).
//! The facts are the screens'. A game's rules never read them, so a
//! replay plays the same on every target.

use crate::prelude::*;

use shuyi_assets::lang::LangCode;
use shuyi_assets::target::{Color, TargetProfile};
pub use shuyi_assets::target::{GraphicsTier, Quit};

use crate::ctx::Keyboard;
use crate::input::pointer::DoubleClick;
use crate::input::state::Device;

/// Where the game runs: its target's id, and what that target lets a
/// game do and the player press.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct PlatformFacts {
    /// The target's id, as its profile names it (`desktop`, `web`,
    /// `steam-deck`, `playdate`).
    pub target: String,
    /// How the player leaves the game: by its own Quit, or through the
    /// system ([`can_quit`](Self::can_quit)).
    pub quit: Quit,
    /// Whether the game is in a window the player can switch to full
    /// screen and back. Where it isn't, the Fullscreen setting does
    /// nothing, and the engine's options screen leaves its row out.
    pub windowed: bool,
    /// Whether the device has a keyboard: without one the game's
    /// first-key screen never opens, and the key bindings screen shows the
    /// controller's alone.
    pub keyboard: Keyboard,
    /// Whether a mouse or another pointer exists.
    pub pointer: bool,
    /// Whether a touch screen exists.
    pub touch: bool,
    /// How soon and how near a second press is a double click
    /// ([`PointerInput::double_clicked`](crate::input::PointerInput::double_clicked)):
    /// its profile's `input.double_click_ms` and `input.double_click_px`.
    /// The pointer's reader times it, never a screen. A session record
    /// made before it reads as [`DoubleClick::DEFAULT`].
    #[serde(default, skip_serializing_if = "DoubleClick::is_default")]
    pub double_click: DoubleClick,
    /// The device the player holds, where the target has just the one: help
    /// text names its buttons from the first frame, before any press
    /// ([`Ctx::device`](crate::Ctx::device)). `None` where it isn't known
    /// until something is pressed.
    pub device: Option<Device>,
    /// Whether the player can drop a file on the game's window (the
    /// desktop) or its page (the web) and the game hears it
    /// ([`can_drop_files`](Self::can_drop_files)). The backend says it
    /// ([`with_file_drops`](Self::with_file_drops)): a profile doesn't, and
    /// [`from_profile`](Self::from_profile) and the default give
    /// [`FileDrops::Unheard`], as a session record made before it does.
    #[serde(default)]
    pub file_drops: FileDrops,
    /// Where the game keeps its saves and settings, to tell the player
    /// ([`StoragePlace`]): a folder on a computer, the browser's site
    /// storage on the web. The backend says it
    /// ([`with_storage_place`](Self::with_storage_place)); a profile
    /// doesn't, and [`from_profile`](Self::from_profile) and the default give
    /// [`StoragePlace::Unknown`], as a session record made before it does.
    #[serde(default, skip_serializing_if = "StoragePlace::is_unknown")]
    pub storage_place: StoragePlace,
    /// How many bytes the storage held as the game started, where the
    /// platform says: on the web, everything the page's site keeps (other
    /// games of the same site too), as the browser estimates it. The backend
    /// says it ([`with_storage_usage`](Self::with_storage_usage)); `None`
    /// elsewhere, as in a session record made before it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub storage_used: Option<u64>,
    /// The most bytes the storage may hold, where the platform says: the
    /// browser's quota for the page's site. `None` where
    /// [`storage_used`](Self::storage_used) is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub storage_quota: Option<u64>,
    /// Whether the game can ask the player to pick a file and hear it
    /// ([`can_pick_files`](Self::can_pick_files)): the web's file picker.
    /// Where it can't, a screen says "drop the file on the window" instead,
    /// where [`can_drop_files`](Self::can_drop_files). The backend says it
    /// ([`with_file_picker`](Self::with_file_picker)); a profile doesn't, and
    /// [`from_profile`](Self::from_profile) and the default give
    /// [`FilePicker::Absent`], as a session record made before it does.
    #[serde(default, skip_serializing_if = "FilePicker::is_absent")]
    pub file_picker: FilePicker,
    /// The colours its screen shows: its profile's display colour. Key
    /// caps aren't drawn on a one-bit screen unless a game's style says
    /// ([`KeyCapStyle::one_bit`]).
    ///
    /// [`KeyCapStyle::one_bit`]: crate::frame::key_cap::KeyCapStyle::one_bit
    #[serde(default, skip_serializing_if = "ScreenColor::is_color")]
    pub screen: ScreenColor,
    /// How much motion the game shows there: its profile's
    /// [`graphics`](TargetProfile::graphics). A skin asks it before it
    /// draws a moving look, and draws the look's still where the tier is
    /// too low ([`GraphicsTier::plays`]). A debug build may preview a
    /// lower tier ([`with_graphics`](Self::with_graphics)). A session
    /// record made before it reads as [`GraphicsTier::Full`].
    #[serde(default, skip_serializing_if = "GraphicsTier::is_full")]
    pub graphics: GraphicsTier,
    /// The system's preferred languages, most preferred first: what a game
    /// picks its first language from
    /// ([`FirstLanguage::System`](crate::settings::FirstLanguage::System)).
    /// The backend says them ([`with_languages`](Self::with_languages)); a
    /// profile doesn't, and [`from_profile`](Self::from_profile) and the
    /// default give none, as a session record made before it does. Written
    /// as tags; one that no longer reads as a tag is dropped.
    #[serde(default, skip_serializing_if = "Vec::is_empty", with = "tags")]
    pub languages: Vec<LangCode>,
    /// How the game's window opened: what the Fullscreen setting is where
    /// none is saved. The backend says it
    /// ([`with_window_mode`](Self::with_window_mode)); a profile doesn't, and
    /// [`from_profile`](Self::from_profile) and the default give
    /// [`WindowMode::Windowed`], as a session record made before it does.
    #[serde(default, skip_serializing_if = "WindowMode::is_windowed")]
    pub window_mode: WindowMode,
}

/// [`PlatformFacts::languages`] as text: each tag as it is written.
mod tags {
    use crate::prelude::*;
    use shuyi_assets::lang::LangCode;

    pub(super) fn serialize<S: serde::Serializer>(
        tags: &[LangCode],
        to: S,
    ) -> Result<S::Ok, S::Error> {
        to.collect_seq(tags.iter().map(LangCode::as_str))
    }

    pub(super) fn deserialize<'de, D: serde::Deserializer<'de>>(
        from: D,
    ) -> Result<Vec<LangCode>, D::Error> {
        let texts = <Vec<String> as serde::Deserialize>::deserialize(from)?;
        Ok(texts.iter().filter_map(|t| LangCode::new(t)).collect())
    }
}

/// The colours a screen shows ([`PlatformFacts::screen`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum ScreenColor {
    /// Colours: every target but a one-bit one.
    #[default]
    Color,
    /// Black and white (the Playdate).
    OneBit,
}

impl ScreenColor {
    /// Whether it shows colours ([`Color`](Self::Color)).
    pub fn is_color(&self) -> bool {
        *self == Self::Color
    }
}

/// Whether the game can open a file picker
/// ([`PlatformFacts::file_picker`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub enum FilePicker {
    /// It can (the web): an ask for a file opens the browser's picker.
    Opens,
    /// It can't (a desktop, which has the window to drop a file on; a
    /// console): an ask for a file is refused.
    #[default]
    Absent,
}

impl FilePicker {
    /// Whether there is none ([`Absent`](Self::Absent)).
    pub fn is_absent(&self) -> bool {
        *self == Self::Absent
    }
}

/// Where the game keeps its saves and settings
/// ([`PlatformFacts::storage_place`]): a fact a screen shows the player, so
/// they can find, copy or back up their saves.
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum StoragePlace {
    /// A folder on the computer, its whole path as the system writes it.
    Folder(String),
    /// The browser's site storage (`localStorage`, or `IndexedDB` once the
    /// saves outgrow it) for the page, every key
    /// of the game's starting with `prefix` (`my-game/`): the player
    /// reaches it only through the game, or the browser's developer tools.
    Browser {
        /// The start of each key the game keeps.
        prefix: String,
    },
    /// The platform doesn't say (a console, a test's backend).
    #[default]
    Unknown,
}

impl StoragePlace {
    /// Whether the platform didn't say ([`Unknown`](Self::Unknown)).
    pub fn is_unknown(&self) -> bool {
        *self == Self::Unknown
    }
}

/// How a game's window opened ([`PlatformFacts::window_mode`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum WindowMode {
    /// In a window, or on a device with none.
    #[default]
    Windowed,
    /// Filling the screen.
    Fullscreen,
}

impl WindowMode {
    /// Whether it opened in a window ([`Windowed`](Self::Windowed)).
    pub fn is_windowed(&self) -> bool {
        *self == Self::Windowed
    }
}

/// Whether a file dropped on the game's window reaches it
/// ([`PlatformFacts::file_drops`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub enum FileDrops {
    /// It does (a computer's window, a browser's page): the game's system
    /// hook hears the files.
    Heard,
    /// Nothing can be dropped (a console, a phone, the headless backend).
    #[default]
    Unheard,
}

impl PlatformFacts {
    /// The facts of the target `profile` describes.
    pub fn from_profile(profile: &TargetProfile) -> Self {
        let input = &profile.input;
        Self {
            target: profile.id.clone(),
            quit: profile.quit,
            windowed: profile.display.windowed,
            keyboard: if input.keyboard {
                Keyboard::Present
            } else {
                Keyboard::Absent
            },
            pointer: input.pointer,
            touch: input.touch,
            double_click: DoubleClick::DEFAULT
                .with_ms(input.double_click_ms)
                .with_px(input.double_click_px),
            device: None,
            file_drops: FileDrops::Unheard,
            storage_place: StoragePlace::Unknown,
            storage_used: None,
            storage_quota: None,
            file_picker: FilePicker::Absent,
            screen: if profile.display.color == Color::OneBit {
                ScreenColor::OneBit
            } else {
                ScreenColor::Color
            },
            graphics: profile.graphics,
            languages: Vec::new(),
            window_mode: WindowMode::Windowed,
        }
    }

    /// The same facts with the window opened as `mode`
    /// ([`window_mode`](Self::window_mode)).
    #[must_use]
    pub fn with_window_mode(mut self, mode: WindowMode) -> Self {
        self.window_mode = mode;
        self
    }

    /// The same facts on a system whose preferred languages are
    /// `languages`, most preferred first, as the system writes them
    /// (`pt_BR.UTF-8`, `en-US`): each read as a tag
    /// ([`LangCode::parse`]), dropping what doesn't read.
    #[must_use]
    pub fn with_languages<T: AsRef<str>>(mut self, languages: &[T]) -> Self {
        self.languages = languages
            .iter()
            .filter_map(|text| LangCode::parse(text.as_ref()).ok())
            .collect();
        self
    }

    /// The same facts at the graphics tier `tier`
    /// ([`graphics`](Self::graphics)): a debug build's preview of a
    /// lesser target's look on the desktop.
    #[must_use]
    pub fn with_graphics(mut self, tier: GraphicsTier) -> Self {
        self.graphics = tier;
        self
    }

    /// The same facts with the game's storage at `place`
    /// ([`storage_place`](Self::storage_place)).
    #[must_use]
    pub fn with_storage_place(mut self, place: StoragePlace) -> Self {
        self.storage_place = place;
        self
    }

    /// The same facts with `used` bytes of the storage's `quota` taken
    /// ([`storage_used`](Self::storage_used),
    /// [`storage_quota`](Self::storage_quota)), each `None` where the
    /// platform doesn't say.
    #[must_use]
    pub fn with_storage_usage(mut self, used: Option<u64>, quota: Option<u64>) -> Self {
        self.storage_used = used;
        self.storage_quota = quota;
        self
    }

    /// The same facts with a file picker, or without
    /// ([`file_picker`](Self::file_picker)).
    #[must_use]
    pub fn with_file_picker(mut self, file_picker: FilePicker) -> Self {
        self.file_picker = file_picker;
        self
    }

    /// The same facts with files dropped on the window heard, or not
    /// ([`file_drops`](Self::file_drops)).
    #[must_use]
    pub fn with_file_drops(mut self, file_drops: FileDrops) -> Self {
        self.file_drops = file_drops;
        self
    }

    /// The same facts on a target whose player holds `device`.
    #[must_use]
    pub fn with_device(mut self, device: Device) -> Self {
        self.device = Some(device);
        self
    }

    /// Whether the game may offer its own Quit: where the player leaves
    /// through the system (a browser's tab, a console's home button), a
    /// Quit would do nothing, so a game leaves it out.
    pub fn can_quit(&self) -> bool {
        self.quit == Quit::Game
    }

    /// Whether the player can drop a file on the game's window (or its
    /// page) and the game hears it: a screen offers "drop a file here"
    /// only where it does.
    pub fn can_drop_files(&self) -> bool {
        self.file_drops == FileDrops::Heard
    }

    /// Whether the game can ask the player to pick a file
    /// ([`Ctx::ask_for_file`](crate::Ctx::ask_for_file)): a screen offers
    /// "choose a file" only where it can, and "drop the file here" where
    /// [`can_drop_files`](Self::can_drop_files).
    pub fn can_pick_files(&self) -> bool {
        self.file_picker == FilePicker::Opens
    }
}

impl Default for PlatformFacts {
    /// The engine's `desktop` target's facts: a window that can go full
    /// screen, the game's own Quit, a keyboard and a pointer, no touch.
    /// Files dropped are unheard, the storage's place unknown and no file
    /// picker there, until a backend says. Every moving look plays
    /// ([`GraphicsTier::Full`]).
    fn default() -> Self {
        Self {
            target: "desktop".to_owned(),
            quit: Quit::Game,
            windowed: true,
            keyboard: Keyboard::Present,
            pointer: true,
            touch: false,
            double_click: DoubleClick::DEFAULT,
            device: None,
            file_drops: FileDrops::Unheard,
            storage_place: StoragePlace::Unknown,
            storage_used: None,
            storage_quota: None,
            file_picker: FilePicker::Absent,
            screen: ScreenColor::Color,
            graphics: GraphicsTier::Full,
            languages: Vec::new(),
            window_mode: WindowMode::Windowed,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_target_says_the_device_its_player_holds() {
        let device = Device::Pad(crate::input::pad::PadKind::Playdate);
        assert_eq!(PlatformFacts::default().device, None);
        assert_eq!(
            PlatformFacts::default().with_device(device).device,
            Some(device)
        );
    }

    /// The engine's profile `id`, from `targets/`.
    fn engine(id: &str, source: &str) -> TargetProfile {
        let file = format!("targets/{id}.ron");
        TargetProfile::from_source(&file, id, source).unwrap()
    }

    fn desktop() -> TargetProfile {
        engine("desktop", include_str!("../../assets/targets/desktop.ron"))
    }

    #[test]
    fn the_default_facts_are_the_desktops() {
        assert_eq!(
            PlatformFacts::default(),
            PlatformFacts::from_profile(&desktop())
        );
    }

    #[test]
    fn each_engine_profile_gives_its_facts() {
        let facts = |id, source| PlatformFacts::from_profile(&engine(id, source));
        let web = facts("web", include_str!("../../assets/targets/web.ron"));
        assert_eq!(web.target, "web");
        assert!(!web.can_quit());
        assert!(web.windowed && web.pointer && !web.touch);
        assert_eq!(web.keyboard, Keyboard::Present);
        let deck = facts(
            "steam-deck",
            include_str!("../../assets/targets/steam-deck.ron"),
        );
        assert!(deck.can_quit());
        assert!(!deck.windowed && !deck.pointer && deck.touch);
        assert_eq!(deck.keyboard, Keyboard::Absent);
        let playdate = facts(
            "playdate",
            include_str!("../../assets/targets/playdate.ron"),
        );
        assert!(!playdate.can_quit() && !playdate.windowed);
        assert!(!playdate.pointer && !playdate.touch);
        assert_eq!(playdate.keyboard, Keyboard::Absent);
        assert_eq!(playdate.screen, ScreenColor::OneBit);
        assert!(web.screen.is_color() && deck.screen.is_color());
        assert!(!playdate.screen.is_color());
        // The Playdate shows stills; the others every moving look.
        assert_eq!(playdate.graphics, GraphicsTier::Reduced);
        for facts in [&web, &deck] {
            assert_eq!(facts.graphics, GraphicsTier::Full, "{}", facts.target);
        }
        // No engine profile says its double click: each has the default.
        for facts in [&web, &deck, &playdate] {
            assert_eq!(facts.double_click, DoubleClick::DEFAULT, "{}", facts.target);
        }
        let mut slow = desktop();
        slow.input.double_click_ms = 700;
        slow.input.double_click_px = 9;
        assert_eq!(
            PlatformFacts::from_profile(&slow).double_click,
            DoubleClick::DEFAULT.with_ms(700).with_px(9)
        );
        let desktop = PlatformFacts::from_profile(&desktop());
        assert!(desktop.can_quit() && !desktop.can_drop_files());
        let heard = desktop.with_file_drops(FileDrops::Heard);
        assert!(heard.can_drop_files());
    }

    #[test]
    fn the_storages_place_and_the_picker_are_the_backends_to_say() {
        let facts = PlatformFacts::default();
        assert!(facts.storage_place.is_unknown() && !facts.can_pick_files());
        let place = StoragePlace::Browser {
            prefix: "my-game/".to_owned(),
        };
        let said = facts
            .with_storage_place(place.clone())
            .with_file_picker(FilePicker::Opens);
        assert_eq!(said.storage_place, place);
        assert!(said.can_pick_files() && !said.storage_place.is_unknown());
    }

    #[test]
    fn facts_written_before_the_storages_place_read_as_unknown() {
        let old = "(target: \"web\", quit: System, windowed: true, keyboard: Present, \
                   pointer: true, touch: false, device: None)";
        let facts: PlatformFacts = ron::from_str(old).unwrap_or_else(|e| panic!("{e}"));
        assert!(facts.storage_place.is_unknown() && !facts.can_pick_files());
        let text = ron::to_string(&facts).unwrap_or_else(|e| panic!("{e}"));
        assert!(
            !text.contains("storage_place") && !text.contains("file_picker"),
            "{text}"
        );
        let folder = facts.with_storage_place(StoragePlace::Folder("C:\\saves".to_owned()));
        let text = ron::to_string(&folder).unwrap_or_else(|e| panic!("{e}"));
        let back: PlatformFacts = ron::from_str(&text).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(back, folder);
        // A picker that opens is written, and reads back.
        let picker = folder.with_file_picker(FilePicker::Opens);
        let text = ron::to_string(&picker).unwrap_or_else(|e| panic!("{e}"));
        assert!(text.contains("file_picker:Opens"), "{text}");
        let back: PlatformFacts = ron::from_str(&text).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(back, picker);
        assert!(!FilePicker::Opens.is_absent() && FilePicker::Absent.is_absent());
        // Every moving look plays, unless said: then it is written.
        assert_eq!(back.graphics, GraphicsTier::Full);
        assert!(!text.contains("graphics"), "{text}");
        let reduced = picker.with_graphics(GraphicsTier::Reduced);
        let text = ron::to_string(&reduced).unwrap_or_else(|e| panic!("{e}"));
        assert!(text.contains("graphics:Reduced"), "{text}");
        let back: PlatformFacts = ron::from_str(&text).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(back, reduced);
    }

    #[test]
    fn the_windows_mode_is_written_only_when_it_filled_the_screen() {
        let facts = PlatformFacts::default();
        assert!(facts.window_mode.is_windowed() && !WindowMode::Fullscreen.is_windowed());
        let text = ron::to_string(&facts).unwrap_or_else(|e| panic!("{e}"));
        assert!(!text.contains("window_mode"), "{text}");
        let filled = facts.with_window_mode(WindowMode::Fullscreen);
        let text = ron::to_string(&filled).unwrap_or_else(|e| panic!("{e}"));
        assert!(text.contains("window_mode:Fullscreen"), "{text}");
        let back: PlatformFacts = ron::from_str(&text).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(back, filled);
    }

    #[test]
    fn the_systems_languages_are_read_as_tags_and_written_as_text() {
        let facts = PlatformFacts::default();
        assert_eq!(facts.languages, Vec::<LangCode>::new());
        let text = ron::to_string(&facts).unwrap_or_else(|e| panic!("{e}"));
        assert!(!text.contains("languages"), "{text}");
        let said = facts.with_languages(&["pt_BR.UTF-8", "C", "en-US", "not a tag"]);
        let tags: Vec<&str> = said.languages.iter().map(LangCode::as_str).collect();
        assert_eq!(tags, ["pt-BR", "en-US"]);
        let text = ron::to_string(&said).unwrap_or_else(|e| panic!("{e}"));
        assert!(text.contains("languages:[\"pt-BR\",\"en-US\"]"), "{text}");
        let back: PlatformFacts = ron::from_str(&text).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(back, said);
        // A record whose tag no longer reads drops it.
        let odd = text.replace("en-US", "en_US");
        let back: PlatformFacts = ron::from_str(&odd).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(back.languages.len(), 1);
    }

    #[test]
    fn a_debug_preview_lowers_the_graphics_tier_alone() {
        let desktop = PlatformFacts::default();
        let minimal = desktop.clone().with_graphics(GraphicsTier::Minimal);
        assert_eq!(minimal.graphics, GraphicsTier::Minimal);
        assert_eq!(minimal.with_graphics(GraphicsTier::Full), desktop);
    }

    #[test]
    fn the_storages_use_is_told_and_left_out_of_a_record_that_has_none() {
        let facts = PlatformFacts::default();
        assert_eq!((facts.storage_used, facts.storage_quota), (None, None));
        assert!(!ron::to_string(&facts).unwrap().contains("storage_"));
        let said = facts.with_storage_usage(Some(10), Some(500));
        assert_eq!(
            (said.storage_used, said.storage_quota),
            (Some(10), Some(500))
        );
        let text = ron::to_string(&said).unwrap();
        assert_eq!(ron::from_str::<PlatformFacts>(&text).unwrap(), said);
    }
}
