//! Export targets as data (ADR-0008 §1): a [`TargetProfile`] says what a
//! target's display shows, how fast it runs, what the player can press,
//! what a game may spend there, how much motion it shows
//! ([`GraphicsTier`]), and which platform backend builds it. The
//! engine's profiles are the files of this crate's `targets/`
//! (`playdate.ron`, `steam-deck.ron`, …), embedded as [`BUILTIN`] and read
//! by id with [`builtin`]; a game adds one, or overrides
//! one by its id, with a file of its own. As a format (ADR-0007):
//! [`TargetRon`]. A moving look's stills on each tier are [`Motion`].
//!
//! Every unit is an integer: pixels are `u16`, milliseconds `u32`, bytes
//! and instructions `u64`.
use crate::prelude::*;

use core::fmt;

use serde::{Deserialize, Serialize};

use crate::error::ContentError;
use crate::format::{AssetKind, AssetPath, DecodeCx, TextFormat};
use crate::keymap::Button;
use crate::ron::parse_ron_implicit_some;

mod motion;

pub use motion::{Drawn, Motion, Show, Still, StillsReport, check};

/// The engine's own profiles, by id: each one's file in `targets/`, whole.
/// [`builtin`] reads one.
pub const BUILTIN: &[(&str, &str)] = &[
    ("android", include_str!("../targets/android.ron")),
    ("desktop", include_str!("../targets/desktop.ron")),
    ("ios", include_str!("../targets/ios.ron")),
    ("playdate", include_str!("../targets/playdate.ron")),
    ("steam-deck", include_str!("../targets/steam-deck.ron")),
    ("switch", include_str!("../targets/switch.ron")),
    ("web", include_str!("../targets/web.ron")),
];

/// The engine's own profile `id`, read and checked, its errors shown as
/// `targets/<id>.ron`'s. An id not in [`BUILTIN`] is an error naming those
/// that are.
///
/// ```
/// let playdate = shuyi_assets::target::builtin("playdate").unwrap();
/// assert_eq!(playdate.id, "playdate");
/// assert!(shuyi_assets::target::builtin("nope").is_err());
/// ```
pub fn builtin(id: &str) -> Result<TargetProfile, Vec<ContentError>> {
    let file = format!("targets/{id}.ron");
    let Some((_, source)) = BUILTIN.iter().find(|(known, _)| *known == id) else {
        let known: Vec<&str> = BUILTIN.iter().map(|(known, _)| *known).collect();
        let message = format!(
            "the engine has no profile \"{id}\": it has {}",
            known.join(", ")
        );
        return Err(vec![ContentError::new(file, message)]);
    };
    TargetProfile::from_source(&file, id, source)
}

impl AssetKind for TargetProfile {
    const NAME: &str = "target profile";
}

/// A target profile file (`target-ron`, `.ron`), read and checked as
/// [`TargetProfile::from_source`] says.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TargetRon;

impl TextFormat for TargetRon {
    type Asset = TargetProfile;

    fn id(&self) -> &'static str {
        "target-ron"
    }

    fn read(
        &self,
        file: &AssetPath,
        text: &str,
        _cx: &DecodeCx<'_>,
    ) -> Result<TargetProfile, Vec<ContentError>> {
        TargetProfile::from_source(file.shown(), file.stem(), text)
    }
}

/// An export preset, or build profile: one export target, data read from a
/// file (ADR-0039 kind 5). A field
/// added later is `#[serde(default)]`, so every profile still loads.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
#[doc(alias = "ExportPreset")]
#[doc(alias = "BuildProfile")]
pub struct TargetProfile {
    /// Its id, which `shuyi check --target` and a game's `shuyi.ron` name
    /// it by: the file's name without `.ron`.
    pub id: String,
    /// Whether the engine runs on it yet.
    pub status: Status,
    /// Its screen.
    pub display: Display,
    /// The frames a second a game holds there.
    pub frame_rate: FrameRate,
    /// What the player can press.
    pub input: Input,
    /// How the player leaves a game there: by its own Quit unless said.
    #[serde(default)]
    pub quit: Quit,
    /// What a game may spend there.
    #[serde(default)]
    pub budgets: Budgets,
    /// How much motion a game shows there: [`GraphicsTier::Full`] unless
    /// said.
    #[serde(default)]
    pub graphics: GraphicsTier,
    /// The platform backend that builds it: a crate (`shuyi-app`,
    /// `shuyi-playdate`), or `private` for a console's.
    pub backend: String,
}

/// Whether the engine runs on a target yet: a set that grows (ADR-0039
/// kind 6).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub enum Status {
    /// The target's example runs on the device.
    Supported,
    /// Not yet.
    Planned,
}

/// A target's screen (ADR-0039 kind 5).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct Display {
    /// The sizes it shows, in device pixels: one, or one per mode (the
    /// Switch handheld and docked). Empty for a window or a browser
    /// canvas, which takes any size.
    #[serde(default)]
    pub sizes: Vec<Size>,
    /// How many colours it shows. ADR-0012 moves this into the target's
    /// capabilities.
    pub color: Color,
    /// Text shorter than this, in device pixels, is an error.
    pub min_text_px: u16,
    /// Text shorter than this, in device pixels, is a warning.
    pub good_text_px: u16,
    /// The edges a game may not draw what matters under.
    #[serde(default)]
    pub safe_area: Insets,
    /// Whether the game is in a window the player can switch to full
    /// screen and back (a desktop's, a browser's canvas). `false` for a
    /// device that is always full screen.
    #[serde(default)]
    pub windowed: bool,
    /// The longest side of a texture it takes, in pixels: an atlas's
    /// pages are never bigger ([`crate::atlas`]). [`MAX_SIDE`](crate::image::MAX_SIDE)
    /// (4096) unless said; 2048 on the web, WebGL 2's least (ADR-0136 §3).
    #[serde(default = "max_texture_side")]
    pub max_texture_side: u32,
}

/// [`Display::max_texture_side`] unless a profile says.
const fn max_texture_side() -> u32 {
    crate::image::MAX_SIDE
}

/// A screen's size, in device pixels.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Size {
    /// The mode it is the size in (`handheld`, `docked`), if the display
    /// has more than one.
    #[serde(default)]
    pub mode: Option<String>,
    /// Its width.
    pub width: u16,
    /// Its height.
    pub height: u16,
}

/// How many colours a display shows: a set that grows (ADR-0039 kind 6).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub enum Color {
    /// Full colour, 8 bits a channel and alpha.
    Rgba8,
    /// Black and white (ADR-0008 §4).
    OneBit,
}

/// How the player leaves a game on a target.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub enum Quit {
    /// The game's own Quit closes it (a desktop's window).
    #[default]
    Game,
    /// The player leaves through the system (a browser's tab, the
    /// Playdate's Home, a console's or a phone's home button), and a game
    /// shows no Quit.
    System,
}

/// How much a game moves and draws on a target, beyond its stills: one
/// setting a game's skins ask before they draw a moving look (a tile that
/// loops through frames, particles, an effect over the whole screen). The
/// tiers are ordered, [`Minimal`](Self::Minimal) lowest: a moving look
/// says the lowest tier it plays at, and below that it shows the still
/// its game names for it. What each tier allows is a guide that a game
/// keeps to, not a limit the engine enforces: the engine draws what a
/// skin gives it.
///
/// A look's data says that tier and its stills as a [`Motion`], and
/// [`Motion::drawn`] says what a skin draws on a tier.
///
/// A set that grows (ADR-0039 kind 6), a profile's field
/// ([`TargetProfile::graphics`]) and a platform fact.
#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
#[non_exhaustive]
pub enum GraphicsTier {
    /// Stills only: no looping frames, no particles, no effect over the
    /// screen. For a target whose every frame is spent on the game
    /// itself.
    Minimal,
    /// Stills, with at most a few cheap moving looks a game picks (a
    /// tile or two that loops through frames). No particles and no effect
    /// over the screen. For a slow device or one with a small screen (the
    /// Playdate).
    Reduced,
    /// Everything a game moves: looping tiles, particles and effects over
    /// the screen. Every target unless its profile says otherwise.
    #[default]
    Full,
}

impl GraphicsTier {
    /// Every tier, lowest first.
    pub const ALL: [Self; 3] = [Self::Minimal, Self::Reduced, Self::Full];

    /// Its name, as a profile writes it (`Full`).
    pub const fn name(self) -> &'static str {
        match self {
            Self::Minimal => "Minimal",
            Self::Reduced => "Reduced",
            Self::Full => "Full",
        }
    }

    /// The tier named `name`, in any case (`reduced`, `Reduced`): as a
    /// command line or a variable writes it.
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|tier| tier.name().eq_ignore_ascii_case(name.trim()))
    }

    /// Whether it is [`Full`](Self::Full), the default.
    pub fn is_full(&self) -> bool {
        *self == Self::Full
    }

    /// Whether a moving look that plays from `lowest` up plays at this
    /// tier; where it doesn't, a skin draws the look's still.
    pub fn plays(self, lowest: Self) -> bool {
        self >= lowest
    }
}

impl fmt::Display for GraphicsTier {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// Insets from each edge of a display, in device pixels.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Insets {
    /// From the top.
    pub top: u16,
    /// From the right.
    pub right: u16,
    /// From the bottom.
    pub bottom: u16,
    /// From the left.
    pub left: u16,
}

/// The frames a second a game holds on a target.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FrameRate {
    /// What it aims at.
    pub target: u16,
    /// What it never drops below.
    pub floor: u16,
}

/// What the player can press on a target (ADR-0008 §3), data read from a
/// file (ADR-0039 kind 5): in code, start from `Input::default()` and
/// assign the fields.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
#[non_exhaustive]
pub struct Input {
    /// The pad's buttons, by position, as [`Button`] names them. The
    /// system's own (the Playdate's Menu, the Deck's Steam button) are not
    /// listed: they are never the game's.
    pub buttons: Vec<Button>,
    /// Pairs of the buttons pressed together that count as one more input.
    pub chords: Vec<[Button; 2]>,
    /// Analog inputs: `LeftStick`, `RightStick`, `Crank`. A crank's notches
    /// are buttons (`CrankForward`, `CrankBack`).
    pub axes: Vec<String>,
    /// The items of the game's own the system menu holds: a keymap binds
    /// optional actions to `SystemMenu0` and on, up to this many.
    pub system_menu_slots: u8,
    /// Whether a mouse or another pointer exists.
    pub pointer: bool,
    /// Whether a touch screen exists.
    pub touch: bool,
    /// Whether a keyboard exists.
    pub keyboard: bool,
    /// The longest time from a pointer's press to the next for the two to
    /// be a double click, in milliseconds: 400 left out
    /// ([`Input::DOUBLE_CLICK_MS`]).
    pub double_click_ms: u32,
    /// The furthest apart the two presses of a double click may be, in
    /// console pixels each way: 4 left out ([`Input::DOUBLE_CLICK_PX`]).
    pub double_click_px: u16,
}

impl Input {
    /// A profile's [`double_click_ms`](Self::double_click_ms) when it says
    /// none: 24 frames at 60 a second.
    pub const DOUBLE_CLICK_MS: u32 = 400;
    /// A profile's [`double_click_px`](Self::double_click_px) when it says
    /// none.
    pub const DOUBLE_CLICK_PX: u16 = 4;
}

impl Default for Input {
    /// Nothing to press, and the double click's own defaults.
    fn default() -> Self {
        Self {
            buttons: Vec::new(),
            chords: Vec::new(),
            axes: Vec::new(),
            system_menu_slots: 0,
            pointer: false,
            touch: false,
            keyboard: false,
            double_click_ms: Self::DOUBLE_CLICK_MS,
            double_click_px: Self::DOUBLE_CLICK_PX,
        }
    }
}

/// What a game may spend on a target (ADR-0008 §6). A budget left out is
/// not measured there yet. Data read from a file (ADR-0039 kind 5): in
/// code, start from `Budgets::default()` and assign the fields.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
#[non_exhaustive]
pub struct Budgets {
    /// The most instructions one frame of the engine's work may take in
    /// the heaviest benchmark scenario.
    pub frame_instructions: Option<u64>,
    /// The most heap in use at once, in bytes.
    pub peak_heap_bytes: Option<u64>,
    /// The biggest package, in bytes.
    pub package_bytes: Option<u64>,
    /// The longest start-up, in milliseconds.
    pub startup_ms: Option<u32>,
    /// How long one frame runs a game's load in steps for, in
    /// milliseconds, on a device whose system ends a game whose frame runs
    /// too long (the Playdate's, after 10 seconds). Left out, a load runs
    /// in one frame.
    pub load_slice_ms: Option<u32>,
}

impl Display {
    /// A screen of any size (no `sizes`), in `color`, with no text size
    /// checked (both at 0), no safe area, always full screen. Set the text
    /// sizes with [`with_min_text_px`](Self::with_min_text_px) and
    /// [`with_good_text_px`](Self::with_good_text_px), and assign the other
    /// fields.
    #[must_use]
    pub const fn new(color: Color) -> Self {
        Self {
            sizes: Vec::new(),
            color,
            min_text_px: 0,
            good_text_px: 0,
            safe_area: Insets {
                top: 0,
                right: 0,
                bottom: 0,
                left: 0,
            },
            windowed: false,
            max_texture_side: crate::image::MAX_SIDE,
        }
    }

    /// The same screen, where text shorter than `min_text_px` is an error.
    #[must_use]
    pub const fn with_min_text_px(mut self, min_text_px: u16) -> Self {
        self.min_text_px = min_text_px;
        self
    }

    /// The same screen, where text shorter than `good_text_px` is a warning.
    #[must_use]
    pub const fn with_good_text_px(mut self, good_text_px: u16) -> Self {
        self.good_text_px = good_text_px;
        self
    }
}

impl TargetProfile {
    /// The target `id`, `status`, built by `backend`, with its `display`,
    /// `frame_rate` and `input`; quit by the game's own Quit, with no
    /// budget measured. Assign the other fields. Unchecked:
    /// [`from_source`](Self::from_source) is what checks a profile.
    #[must_use]
    pub fn new(
        id: impl Into<String>,
        status: Status,
        display: Display,
        frame_rate: FrameRate,
        input: Input,
        backend: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            status,
            display,
            frame_rate,
            input,
            quit: Quit::default(),
            budgets: Budgets::default(),
            graphics: GraphicsTier::Full,
            backend: backend.into(),
        }
    }

    /// Parses and checks profile `source`, the file `stem.ron` shown as
    /// `file`. Reports every problem: an id that isn't the file's name,
    /// text sizes or frame rates out of order, an empty size, a safe area
    /// that leaves nothing, a chord of buttons the target doesn't have.
    pub fn from_source(file: &str, stem: &str, source: &str) -> Result<Self, Vec<ContentError>> {
        let profile: Self = parse_ron_implicit_some(file, source).map_err(|e| vec![e])?;
        let problems = profile.problems(stem);
        if problems.is_empty() {
            Ok(profile)
        } else {
            Err(problems
                .into_iter()
                .map(|message| ContentError::new(file, message))
                .collect())
        }
    }

    /// What is wrong with this profile, read from the file `stem.ron`.
    fn problems(&self, stem: &str) -> Vec<String> {
        let mut out = Vec::new();
        if self.id != stem {
            out.push(format!(
                "id \"{}\" is not the file's name \"{stem}\"",
                self.id
            ));
        }
        let display = &self.display;
        if display.min_text_px > display.good_text_px {
            out.push(format!(
                "display: min_text_px {} is more than good_text_px {}",
                display.min_text_px, display.good_text_px
            ));
        }
        let insets = display.safe_area;
        for size in &display.sizes {
            let name = size.name();
            if size.width == 0 || size.height == 0 {
                out.push(format!("display: size {name} is empty"));
            } else if u32::from(insets.left) + u32::from(insets.right) >= u32::from(size.width)
                || u32::from(insets.top) + u32::from(insets.bottom) >= u32::from(size.height)
            {
                out.push(format!("display: the safe area leaves nothing of {name}"));
            }
        }
        if self.budgets.load_slice_ms == Some(0) {
            out.push("budgets: load_slice_ms must be at least 1".to_owned());
        }
        let rate = self.frame_rate;
        if rate.floor == 0 || rate.floor > rate.target {
            out.push(format!(
                "frame_rate: floor {} must be from 1 to target {}",
                rate.floor, rate.target
            ));
        }
        for button in &self.input.buttons {
            if button.system_menu_slot().is_some() {
                out.push(format!(
                    "input: {button} is a system menu item, not a button: \
                     system_menu_slots says how many the target has"
                ));
            }
        }
        for chord in &self.input.chords {
            for button in chord {
                if !self.input.buttons.contains(button) {
                    out.push(format!(
                        "input: chord {} + {} uses {button}, which is not in buttons",
                        chord[0], chord[1]
                    ));
                }
            }
        }
        out
    }
}

impl Size {
    /// A size of `width` × `height`, in no mode.
    pub fn new(width: u16, height: u16) -> Self {
        Self {
            mode: None,
            width,
            height,
        }
    }

    /// The size as messages show it: `400 × 240`, or `1920 × 1080
    /// docked`.
    pub fn name(&self) -> String {
        match &self.mode {
            Some(mode) => format!("{} × {} {mode}", self.width, self.height),
            None => format!("{} × {}", self.width, self.height),
        }
    }

    /// What `insets` leave of it, saturating at nothing.
    #[must_use]
    pub fn inside(&self, insets: Insets) -> Self {
        Self {
            mode: self.mode.clone(),
            width: self
                .width
                .saturating_sub(insets.left)
                .saturating_sub(insets.right),
            height: self
                .height
                .saturating_sub(insets.top)
                .saturating_sub(insets.bottom),
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use proptest::prelude::*;

    use super::*;
    use crate::format::{Format, Formats, TEXT_MAX_BYTES};

    /// A whole profile, with `extra` added to its display.
    pub(crate) fn profile(id: &str, display_extra: &str) -> String {
        format!(
            "(
    id: \"{id}\",
    status: Supported,
    display: (sizes: [(width: 400, height: 240)], color: OneBit, min_text_px: 8, good_text_px: 10, {display_extra}),
    frame_rate: (target: 30, floor: 30),
    input: (buttons: [\"East\", \"West\"], chords: [(\"East\", \"West\")], axes: [\"Crank\"], system_menu_slots: 3),
    budgets: (startup_ms: 5000),
    backend: \"shuyi-playdate\",
)"
        )
    }

    fn read(stem: &str, source: &str) -> Result<TargetProfile, Vec<String>> {
        TargetProfile::from_source("t.ron", stem, source)
            .map_err(|e| e.iter().map(ToString::to_string).collect())
    }

    /// Every file of `targets/`, and nothing else, each reading under its id.
    #[test]
    fn the_built_in_profiles_are_the_files_of_targets() {
        let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("targets");
        let mut files: Vec<String> = std::fs::read_dir(folder)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect();
        files.sort();
        let ids: Vec<String> = BUILTIN.iter().map(|(id, _)| format!("{id}.ron")).collect();
        assert_eq!(files, ids);
        for (id, source) in BUILTIN {
            let profile = builtin(id).unwrap();
            assert_eq!(profile.id, *id);
            let file = format!("targets/{id}.ron");
            assert_eq!(
                Ok(profile),
                TargetProfile::from_source(&file, id, source)
            );
        }
    }

    #[test]
    fn an_id_the_engine_has_no_profile_of_is_an_error_naming_those_it_has() {
        let errors = builtin("nope").unwrap_err();
        let said: Vec<String> = errors.iter().map(ToString::to_string).collect();
        assert_eq!(said.len(), 1);
        assert!(said[0].contains("targets/nope.ron"), "{said:?}");
        assert!(said[0].contains("\"nope\""), "{said:?}");
        assert!(said[0].contains("desktop, ios, playdate"), "{said:?}");
    }

    #[test]
    fn a_profile_reads_with_optional_fields_as_plain_values() {
        let p = read("small", &profile("small", "")).unwrap();
        assert_eq!(p.display.sizes, [Size::new(400, 240)]);
        assert_eq!(p.display.safe_area, Insets::default());
        assert_eq!(p.input.chords, [[Button::East, Button::West]]);
        assert_eq!(p.budgets.startup_ms, Some(5000));
        assert_eq!(p.budgets.frame_instructions, None);
        assert_eq!(p.budgets.load_slice_ms, None);
        assert!(!p.input.touch);
        // A profile from before `quit` and `windowed`: the game quits
        // itself, always full screen.
        assert_eq!((p.quit, p.display.windowed), (Quit::Game, false));
        // And from before `graphics`: everything moves.
        assert_eq!(p.graphics, GraphicsTier::Full);
        // And from before the double click's thresholds: the defaults.
        assert_eq!(
            (p.input.double_click_ms, p.input.double_click_px),
            (Input::DOUBLE_CLICK_MS, Input::DOUBLE_CLICK_PX)
        );
        assert_eq!((Input::DOUBLE_CLICK_MS, Input::DOUBLE_CLICK_PX), (400, 4));
        assert_eq!(Input::default().double_click_ms, 400);
    }

    #[test]
    fn a_profile_says_its_double_clicks_time_and_distance() {
        let source = profile("small", "").replace(
            "system_menu_slots: 3",
            "system_menu_slots: 3, double_click_ms: 500, double_click_px: 12",
        );
        let p = read("small", &source).unwrap();
        assert_eq!(
            (p.input.double_click_ms, p.input.double_click_px),
            (500, 12)
        );
        // One alone keeps the other's default.
        let source = profile("small", "").replace("system_menu_slots: 3", "double_click_px: 0");
        let p = read("small", &source).unwrap();
        assert_eq!((p.input.double_click_ms, p.input.double_click_px), (400, 0));
    }

    #[test]
    fn a_profile_says_its_graphics_tier() {
        let with = |tier: &str| {
            let field = format!("    graphics: {tier},\n    backend:");
            profile("small", "").replace("    backend:", &field)
        };
        for tier in GraphicsTier::ALL {
            let p = read("small", &with(tier.name())).unwrap();
            assert_eq!(p.graphics, tier);
        }
        let errors = read("small", &with("Low")).unwrap_err();
        assert!(errors[0].contains("Low"), "{errors:?}");
    }

    #[test]
    fn graphics_tiers_are_ordered_and_named() {
        use GraphicsTier::{Full, Minimal, Reduced};
        assert!(Minimal < Reduced && Reduced < Full);
        assert_eq!(GraphicsTier::default(), Full);
        assert!(Full.is_full() && !Reduced.is_full() && !Minimal.is_full());
        // A look that plays from Full up plays only at Full; one from
        // Reduced up plays there too, never at Minimal.
        assert!(Full.plays(Full) && !Reduced.plays(Full) && !Minimal.plays(Full));
        assert!(Full.plays(Reduced) && Reduced.plays(Reduced) && !Minimal.plays(Reduced));
        assert!(Minimal.plays(Minimal));
        for tier in GraphicsTier::ALL {
            assert_eq!(GraphicsTier::from_name(tier.name()), Some(tier));
            assert_eq!(tier.to_string(), tier.name());
        }
        assert_eq!(GraphicsTier::from_name(" reduced "), Some(Reduced));
        assert_eq!(GraphicsTier::from_name("MINIMAL"), Some(Minimal));
        assert_eq!(GraphicsTier::from_name("low"), None);
        assert_eq!(GraphicsTier::from_name(""), None);
    }

    #[test]
    fn a_profile_says_how_the_player_quits_and_whether_it_is_windowed() {
        let source = profile("small", "windowed: true")
            .replace("    backend:", "    quit: System,\n    backend:");
        let p = read("small", &source).unwrap();
        assert_eq!((p.quit, p.display.windowed), (Quit::System, true));
        let wrong = profile("small", "").replace("    backend:", "    quit: Home,\n    backend:");
        let errors = read("small", &wrong).unwrap_err();
        assert!(errors[0].contains("Home"), "{errors:?}");
    }

    #[test]
    fn unknown_fields_and_buttons_are_refused_with_where() {
        let errors = read("small", &profile("small", "colour: Rgba8")).unwrap_err();
        assert_eq!(errors.len(), 1);
        assert!(errors[0].starts_with("t.ron:4:"), "{errors:?}");
        let source = profile("small", "").replace("\"West\"],", "\"Wst\"],");
        let errors = read("small", &source).unwrap_err();
        assert!(errors[0].contains("unknown button \"Wst\""), "{errors:?}");
    }

    #[test]
    fn every_problem_of_a_profile_is_reported() {
        let source = profile("other", "safe_area: (left: 200, right: 200)")
            .replace("min_text_px: 8", "min_text_px: 12")
            .replace("floor: 30", "floor: 40")
            .replace("startup_ms: 5000", "load_slice_ms: 0")
            .replace("[\"East\", \"West\"]", "[\"East\", \"SystemMenu0\"]")
            .replace(
                "[(width: 400, height: 240)]",
                "[(width: 400, height: 240), (mode: \"tiny\", width: 0, height: 9)]",
            );
        assert_eq!(
            read("small", &source).unwrap_err(),
            [
                "t.ron: id \"other\" is not the file's name \"small\"",
                "t.ron: display: min_text_px 12 is more than good_text_px 10",
                "t.ron: display: the safe area leaves nothing of 400 × 240",
                "t.ron: display: size 0 × 9 tiny is empty",
                "t.ron: budgets: load_slice_ms must be at least 1",
                "t.ron: frame_rate: floor 40 must be from 1 to target 30",
                "t.ron: input: SystemMenu0 is a system menu item, not a button: system_menu_slots \
                 says how many the target has",
                "t.ron: input: chord East + West uses West, which is not in buttons",
            ]
        );
    }

    #[test]
    fn a_safe_area_may_leave_a_pixel_and_text_sizes_may_be_equal() {
        let equal = profile("small", "").replace("good_text_px: 10", "good_text_px: 8");
        assert!(read("small", &equal).is_ok());
        let pixel = profile(
            "small",
            "safe_area: (left: 1, right: 398, top: 1, bottom: 238)",
        );
        assert!(read("small", &pixel).is_ok());
        for insets in ["left: 1, right: 399", "top: 1, bottom: 239"] {
            let none = profile("small", &format!("safe_area: ({insets})"));
            assert_eq!(
                read("small", &none).unwrap_err(),
                ["t.ron: display: the safe area leaves nothing of 400 × 240"],
                "{insets}"
            );
        }
    }

    #[test]
    fn a_size_shrinks_by_its_insets_and_shows_its_mode() {
        let insets = Insets {
            top: 10,
            right: 20,
            bottom: 30,
            left: 40,
        };
        assert_eq!(Size::new(400, 240).inside(insets), Size::new(340, 200));
        assert_eq!(Size::new(10, 10).inside(insets), Size::new(0, 0));
        let docked = Size {
            mode: Some("docked".to_owned()),
            ..Size::new(1920, 1080)
        };
        assert_eq!(docked.name(), "1920 × 1080 docked");
    }

    #[test]
    fn the_standard_registry_reads_a_profile_by_its_stem() {
        let formats = Formats::standard();
        assert_eq!(formats.ids::<TargetProfile>(), ["target-ron"]);
        let file = AssetPath::new("targets/small.ron");
        let p = formats.decode::<TargetProfile>(
            &file,
            profile("small", "").as_bytes(),
            &DecodeCx::new(),
        );
        assert_eq!(p.map(|p| p.id), Ok("small".to_owned()));
        assert_eq!(Format::max_bytes(&TargetRon), TEXT_MAX_BYTES);
    }

    proptest! {
        #[test]
        fn no_bytes_panic_the_target_format(
            random in proptest::collection::vec(any::<u8>(), 0..512),
            cut in 0..600_usize,
            (at, with) in (0..600_usize, any::<char>()),
        ) {
            let whole = profile("small", "");
            let truncated = &whole.as_bytes()[..cut.min(whole.len())];
            let mut changed: Vec<char> = whole.chars().collect();
            let i = at.min(changed.len() - 1);
            changed[i] = with;
            let changed: String = changed.into_iter().collect();
            for bytes in [&random[..], truncated, changed.as_bytes()] {
                let _ = TargetRon.decode(&AssetPath::new("small.ron"), bytes, &DecodeCx::new());
            }
        }
    }

    #[test]
    fn each_constructor_builds_what_a_literal_built() {
        let display = Display {
            sizes: Vec::new(),
            color: Color::OneBit,
            min_text_px: 8,
            good_text_px: 10,
            safe_area: Insets::default(),
            windowed: false,
            max_texture_side: 4096,
        };
        assert_eq!(
            Display::new(Color::OneBit)
                .with_min_text_px(8)
                .with_good_text_px(10),
            display
        );
        let frame_rate = FrameRate {
            target: 30,
            floor: 30,
        };
        let literal = TargetProfile {
            id: "pad".to_owned(),
            status: Status::Planned,
            display: display.clone(),
            frame_rate,
            input: Input::default(),
            quit: Quit::Game,
            budgets: Budgets::default(),
            graphics: GraphicsTier::Full,
            backend: "shuyi-app".to_owned(),
        };
        let built = TargetProfile::new(
            "pad",
            Status::Planned,
            display,
            frame_rate,
            Input::default(),
            "shuyi-app",
        );
        assert_eq!(built, literal);
    }
}
