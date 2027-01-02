//! `check --target <id>`: whether the game fits a target (ADR-0008 §1),
//! by the target's profile and the game's setting for it in `shuyi.ron`
//! ([`TargetSetting`]). Five checks for now:
//!
//! - **Fits.** The frame times its scale fits the display inside its safe
//!   area. With the game's tools (`GameTools::scale`), its scale is the
//!   one the game draws ([`game_scale`]).
//! - **Text.** The smallest text (the height of its capitals,
//!   `capital_px`, or else the font's cell height, × the scale) is at
//!   least the profile's `min_text_px` (an error) and its `good_text_px`
//!   (a warning). `capital_px` over `text_px` is an error.
//! - **Controls.** On every screen of the game, the required actions it
//!   declares bind to distinct inputs of the target, in the keymap file's
//!   table named after it ([`shuyi_ui::input::fit`]; [`controls`]). It
//!   needs the game's tools (`GameTools::controls`).
//! - **One bit.** On a target whose display is black and white, every
//!   role of the skin's palette has patterns, the roles that tell things
//!   apart stay distinct, and text is black on white or the inverse
//!   (ADR-0008 §4; [`shuyi_assets::onebit::check`]; [`one_bit`]). It needs
//!   the game's tools (`GameTools::one_bit`).
//! - **App.** Who the game is, `shuyi.ron`'s `app` part: its name, id,
//!   version, build and storage's name, and whether the Rust file
//!   `app-info` writes is up to date ([`crate::app_info`]; [`app`]). The
//!   same on every target.
//!
//! The engine's profiles are `shuyi-assets`' own
//! ([`shuyi_assets::target::BUILTIN`]); a game's own (`shuyi.ron`'s `target_profiles`) add to
//! them, or replace one by its id.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use shuyi_assets::font::FontAtlasDef;
use shuyi_assets::onebit::{self, Severity};
use shuyi_assets::target::{BUILTIN, Size, TargetProfile, TargetRon};
use shuyi_assets::{AssetPath, ContentError, DecodeCx, Format};
use shuyi_ui::input::fit::{FitProblem, FitRule};

use crate::app_info::AppProblem;
use crate::contract::codes;
use crate::game::OneBitSkin;
use crate::project::{Config, FILE, Scale, TargetSetting};
use shuyi_ui::frame::console;
pub use shuyi_ui::frame::console::Factor;

/// What `--target all` asks for: every target in the game's `shuyi.ron`.
pub const ALL: &str = "all";

/// How bad a target problem is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Level {
    /// The game doesn't fit the target: the check fails.
    Error,
    /// It fits, short of what the target recommends.
    Warning,
}

/// Which check found a target problem.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
// A set that grows with the checks (ADR-0039).
#[non_exhaustive]
pub enum TargetCheck {
    /// The frame at its scale fits the display.
    Fits,
    /// The smallest text is tall enough.
    Text,
    /// The required actions of each screen bind to distinct inputs of the
    /// target.
    Controls,
    /// On a one-bit display, every role has patterns and the roles that
    /// tell things apart stay distinct.
    OneBit,
    /// Who the game is: `shuyi.ron`'s `app` part.
    App,
}

/// A problem of the game on one target.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct TargetProblem {
    /// An error or a warning.
    pub level: Level,
    /// The check that found it.
    pub check: TargetCheck,
    /// The game's setting it is about: in `shuyi.ron`
    /// (`targets."playdate".frame`; `targets."playdate"` for a target a
    /// game that takes no controller can't be played on), the keymap
    /// file's table for the target (`keymap targets."playdate"`), a
    /// screen's declaration (`screen "title"`), or the skin's pattern
    /// map (`files/palette@onebit.ron`).
    pub setting: String,
    /// What is wrong, with the numbers.
    pub message: String,
    /// The screen a controls problem is about, if one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub screen: Option<String>,
    /// The actions a controls problem is about, by name.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub actions: Vec<String>,
    /// The inputs a controls problem is about, as the keymap file names
    /// them (`East`, `East+West`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub inputs: Vec<String>,
    /// The palette roles a one-bit problem is about (`team.player`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub roles: Vec<String>,
}

impl TargetProblem {
    /// A problem of the display's (`check` [`Fits`](TargetCheck::Fits) or
    /// [`Text`](TargetCheck::Text)), or of the game's `app` part
    /// ([`App`](TargetCheck::App)), with `setting`.
    pub(crate) fn display(
        level: Level,
        check: TargetCheck,
        setting: String,
        message: String,
    ) -> Self {
        Self {
            level,
            check,
            setting,
            message,
            screen: None,
            actions: Vec::new(),
            inputs: Vec::new(),
            roles: Vec::new(),
        }
    }
}

/// What `check --target` found on one target.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct TargetReport {
    /// The target's id.
    pub target: String,
    /// The profile's file: the engine's (`targets/playdate.ron`) or the
    /// game's.
    pub profile: String,
    /// Every problem, errors and warnings, display by display.
    pub problems: Vec<TargetProblem>,
}

impl TargetReport {
    /// Whether it has an error.
    pub fn failed(&self) -> bool {
        self.problems.iter().any(|p| p.level == Level::Error)
    }
}

/// A target profile and the file it came from.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Profile {
    /// Its file, as messages show it.
    pub file: String,
    /// What it says.
    pub profile: TargetProfile,
}

/// The file `name` with `bytes`, shown as `shown`, read as a profile.
fn decode(shown: &str, bytes: &[u8]) -> Result<TargetProfile, Vec<ContentError>> {
    let file = AssetPath::new(shown);
    TargetRon.decode(&file, bytes, &DecodeCx::new())
}

/// The engine's profiles, by id.
pub fn engine_profiles() -> Result<BTreeMap<String, Profile>, Vec<ContentError>> {
    read_all(
        BUILTIN
            .iter()
            .map(|(id, source)| (format!("targets/{id}.ron"), source.as_bytes().to_vec())),
    )
}

/// Whether the file shown as `shown` is a profile's: a `.ron` file.
fn is_profile(shown: &str) -> bool {
    AssetPath::new(shown)
        .extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("ron"))
}

/// The profiles of `files` (each a shown name and its bytes; only `.ron`
/// ones are read), by id, with every error of every file.
fn read_all(
    files: impl Iterator<Item = (String, Vec<u8>)>,
) -> Result<BTreeMap<String, Profile>, Vec<ContentError>> {
    let mut out = BTreeMap::new();
    let mut errors = Vec::new();
    for (shown, bytes) in files.filter(|(shown, _)| is_profile(shown)) {
        match decode(&shown, &bytes) {
            Ok(profile) => {
                out.insert(
                    profile.id.clone(),
                    Profile {
                        file: shown,
                        profile,
                    },
                );
            }
            Err(e) => errors.extend(e),
        }
    }
    if errors.is_empty() {
        Ok(out)
    } else {
        Err(errors)
    }
}

/// The engine's profiles, with the game's of `config` (from `root`) added
/// or in place of the engine's of the same id.
pub fn profiles(
    config: &Config,
    root: &Path,
) -> Result<BTreeMap<String, Profile>, Vec<ContentError>> {
    let mut all = engine_profiles()?;
    let Some(dir) = &config.target_profiles else {
        return Ok(all);
    };
    let entries = fs::read_dir(root.join(dir))
        .map_err(|e| vec![ContentError::new(dir.as_str(), e.to_string())])?;
    let mut files: Vec<(String, Vec<u8>)> = Vec::new();
    let mut errors = Vec::new();
    for entry in entries.flatten() {
        let shown = format!("{dir}/{}", entry.file_name().to_string_lossy());
        if !is_profile(&shown) {
            continue;
        }
        match fs::read(entry.path()) {
            Ok(bytes) => files.push((shown, bytes)),
            Err(e) => errors.push(ContentError::new(shown, e.to_string())),
        }
    }
    files.sort();
    match read_all(files.into_iter()) {
        Ok(game) if errors.is_empty() => {
            all.extend(game);
            Ok(all)
        }
        Ok(_) => Err(errors),
        Err(e) => {
            errors.extend(e);
            Err(errors)
        }
    }
}

/// The profile (with its file) of target `id` (the engine's or the game's of `config`,
/// from `root`), or the code and what is wrong: the profiles don't load,
/// or none has that id. Both are [`codes::TARGET`].
pub fn profile(config: &Config, root: &Path, id: &str) -> Result<Profile, (codes::Code, String)> {
    let profiles = profiles(config, root).map_err(|errors| {
        let shown: Vec<String> = errors.iter().map(ToString::to_string).collect();
        (
            codes::TARGET,
            format!("the target profiles don't load: {}", shown.join("; ")),
        )
    })?;
    if let Some(found) = profiles.get(id) {
        return Ok(found.clone());
    }
    let known: Vec<&str> = profiles.keys().map(String::as_str).collect();
    Err((
        codes::TARGET,
        format!(
            "no target profile \"{id}\"; the profiles are {}",
            known.join(", ")
        ),
    ))
}

/// The scale `scale` gives frame `(width, height)` on `space` (the
/// display inside its safe area): [`console::scale`], the placement the
/// window uses too (ADR-0140). For [`Scale::Integer`], the largest whole
/// number that fits, which is 0 when even 1 doesn't; for [`Scale::Fit`],
/// the largest factor that fits, or the whole one when that is close.
pub fn scale_on(scale: Scale, (width, height): (u16, u16), space: &Size) -> Factor {
    console::scale(
        scale,
        (u32::from(width), u32::from(height)),
        (u32::from(space.width), u32::from(space.height)),
    )
}

/// The game's `setting` for target `id` checked against `profile`: every
/// problem, display size by display size. A display of any size (a
/// window) shows the frame at scale 1.
pub fn check_target(
    id: &str,
    setting: &TargetSetting,
    profile: &TargetProfile,
) -> Vec<TargetProblem> {
    let display = &profile.display;
    let key = format!("targets.\"{id}\"");
    let mut out = Vec::new();
    let (width, height) = setting.frame;
    // A capital taller than its cell is a mistake: the cell is measured.
    let mut capital = setting.capital_px;
    if let Some(over) = capital.filter(|&px| px > setting.text_px) {
        out.push(TargetProblem::display(
            Level::Error,
            TargetCheck::Text,
            format!("{key}.capital_px"),
            format!(
                "capital_px {over} is over text_px {}: a capital letter isn't taller than \
                 its cell",
                setting.text_px
            ),
        ));
        capital = None;
    }
    let (field, px) = match capital {
        Some(px) => ("capital_px", px),
        None => ("text_px", setting.text_px),
    };
    let fixed: Vec<Option<&Size>> = if display.sizes.is_empty() {
        vec![None]
    } else {
        display.sizes.iter().map(Some).collect()
    };
    for size in fixed {
        let factor = match size {
            None => Factor::whole(1),
            Some(size) => {
                let space = size.inside(display.safe_area);
                let factor = scale_on(setting.scale, setting.frame, &space);
                if factor.num == 0 {
                    let place = if space == *size {
                        format!("the display {}", size.name())
                    } else {
                        format!(
                            "the safe area {} × {} of the display {}",
                            space.width,
                            space.height,
                            size.name()
                        )
                    };
                    out.push(TargetProblem::display(
                        Level::Error,
                        TargetCheck::Fits,
                        format!("{key}.frame"),
                        format!("frame {width} × {height} at scale 1 is larger than {place}"),
                    ));
                    // The text is checked as the frame would show if it
                    // fitted.
                    Factor::whole(1)
                } else {
                    factor
                }
            }
        };
        let shown = factor.of(px);
        let on = size.map_or_else(String::new, |size| format!(" on {}", size.name()));
        let scale = factor.shown();
        let text = if capital.is_some() {
            format!("capitals of {px} px at scale {scale} are {shown} px{on}")
        } else {
            format!("text {px} px at scale {scale} is {shown} px{on}")
        };
        let problem = if shown < u32::from(display.min_text_px) {
            Some((
                Level::Error,
                format!(
                    "{text}, below the target's minimum of {} px",
                    display.min_text_px
                ),
            ))
        } else if shown < u32::from(display.good_text_px) {
            Some((
                Level::Warning,
                format!(
                    "{text}, below the {} px the target recommends",
                    display.good_text_px
                ),
            ))
        } else {
            None
        };
        if let Some((level, message)) = problem {
            out.push(TargetProblem::display(
                level,
                TargetCheck::Text,
                format!("{key}.{field}"),
                message,
            ));
        }
    }
    out
}

/// The game's `setting` for target `id` compared with `drawn`, the scale
/// the game draws until the player picks: an error if the two place the
/// frame differently on a display of `profile`, or if it takes any size (a
/// window). Where both give one scale on every size (a Playdate's frame,
/// as large as its display), the other checks hold for what the game
/// draws, so there is nothing to change.
pub fn game_scale(
    id: &str,
    setting: &TargetSetting,
    drawn: Scale,
    profile: &TargetProfile,
) -> Option<TargetProblem> {
    let display = &profile.display;
    let same = setting.scale == drawn
        || !display.sizes.is_empty()
            && display.sizes.iter().all(|size| {
                let space = size.inside(display.safe_area);
                scale_on(setting.scale, setting.frame, &space)
                    == scale_on(drawn, setting.frame, &space)
            });
    (!same).then(|| {
        let (here, game) = (scale_name(setting.scale), scale_name(drawn));
        TargetProblem::display(
            Level::Error,
            TargetCheck::Fits,
            format!("targets.\"{id}\".scale"),
            format!(
                "`{here}` here, but the game draws `{game}` by default \
                 (`GameSettings::DEFAULT_SCALE`, or `BasicGame::scale`): write `{game}` here in \
                 {FILE}, or make the game's `{here}`"
            ),
        )
    })
}

/// `scale` as `shuyi.ron` writes it: its variant's name in lowercase.
fn scale_name(scale: Scale) -> String {
    format!("{scale:?}").to_lowercase()
}

/// `check --target`'s limit when `ids`, the targets that give no
/// `capital_px`, had their text measured by its cell's height. With the
/// game's font `atlas`, it names how high the atlas's capitals (its `H`)
/// are, from their ink; an atlas that records none says nothing.
pub(crate) fn cell_limit(ids: &[&str], atlas: Option<&FontAtlasDef>) -> String {
    let mut line = format!(
        "{}: the smallest text is measured by its cell's height (`text_px`), not its \
         letters': give its capitals' height as `capital_px` in {FILE}'s `targets`",
        ids.join(", ")
    );
    if let Some((cell, ink)) = atlas.and_then(|a| Some((a.cell_h, a.ink.as_ref()?.capitals))) {
        let high = ink.bottom.saturating_sub(ink.top) + 1;
        // Writing to a `String` can't fail.
        let _ = write!(
            line,
            " (the H of the game's font atlas is {high} px high in a cell of {cell})"
        );
    }
    line
}

/// What the controls' check found on target `id` ([`FitProblem`]s), as
/// target problems: errors, but for a screen that doesn't declare its
/// actions, a warning. Each is about the keymap file's table for the
/// target, but a screen's declaration and, for a game that takes no
/// controller or is played with the pointer alone, the target itself, which
/// `shuyi.ron` lists.
pub fn controls(id: &str, found: Vec<FitProblem>) -> Vec<TargetProblem> {
    found
        .into_iter()
        .map(|p| {
            let level = if p.is_error() {
                Level::Error
            } else {
                Level::Warning
            };
            let setting = match (p.rule, p.screen) {
                (FitRule::Undeclared, Some(screen)) => format!("screen \"{screen}\""),
                (FitRule::NoKeyboard | FitRule::NoPointer, _) => format!("targets.\"{id}\""),
                _ => format!("keymap targets.\"{id}\""),
            };
            TargetProblem {
                level,
                check: TargetCheck::Controls,
                setting,
                message: p.message,
                screen: p.screen.map(str::to_owned),
                actions: p.actions.iter().map(|&a| a.to_owned()).collect(),
                inputs: p.inputs,
                roles: Vec::new(),
            }
        })
        .collect()
}

/// What the one-bit check finds of `skin` ([`shuyi_assets::onebit::check`]),
/// as target problems about its pattern map: errors, but for text that
/// isn't black and white, a warning.
pub fn one_bit(skin: &OneBitSkin) -> Vec<TargetProblem> {
    onebit::check(&skin.palette, &skin.map)
        .into_iter()
        .map(|p| TargetProblem {
            level: match p.severity {
                Severity::Error => Level::Error,
                Severity::Warning => Level::Warning,
            },
            check: TargetCheck::OneBit,
            setting: skin.map_file.clone(),
            message: p.message,
            screen: None,
            actions: Vec::new(),
            inputs: Vec::new(),
            roles: p.roles,
        })
        .collect()
}

/// The problems of the game's `app` part ([`crate::app_info::problems`]),
/// as target problems about its fields (`app.id`).
pub fn app(found: Vec<AppProblem>) -> Vec<TargetProblem> {
    found
        .into_iter()
        .map(|p| TargetProblem::display(p.level, TargetCheck::App, p.setting, p.message))
        .collect()
}

/// The targets `target` asks for in `config`: itself, or every one with
/// [`ALL`]; an error if `shuyi.ron` doesn't list it.
pub fn asked<'a>(
    config: &'a Config,
    target: &str,
) -> Result<Vec<(&'a str, &'a TargetSetting)>, String> {
    if target == ALL {
        if config.targets.is_empty() {
            return Err(format!("{FILE} lists no targets (`targets`)"));
        }
        return Ok(config
            .targets
            .iter()
            .map(|(id, s)| (id.as_str(), s))
            .collect());
    }
    config
        .targets
        .get_key_value(target)
        .map(|(id, s)| vec![(id.as_str(), s)])
        .ok_or_else(|| {
            let listed: Vec<&str> = config.targets.keys().map(String::as_str).collect();
            let listed = if listed.is_empty() {
                "none".to_owned()
            } else {
                listed.join(", ")
            };
            format!(
                "{FILE}'s `targets` has no \"{target}\" (it lists {listed}): a game lists the targets it ships on"
            )
        })
}

#[cfg(test)]
mod tests;
