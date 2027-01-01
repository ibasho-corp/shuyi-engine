//! The saved form of the settings (ADR-0268): one RON record, the
//! engine's fields at its top, the game's theme in `theme` and the game's
//! own settings in `game`. Only this file names the engine's fields to
//! save them: a new one goes in [`Record`], and [`write`] and [`read`]
//! don't compile until it does.

use crate::prelude::*;

use ron::value::RawValue;
use serde::de::{DeserializeOwned, Error};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use shuyi_assets::keymap::Layout;

use super::{
    GameSettings, MAX_SHAKE_STRENGTH, Motion, Settings, TextSpeed, Volumes, language_from_text,
    language_to_text, old_volume, read_old_volumes,
};
use crate::frame::console::ScaleMode;
use crate::frame_cap::FrameCap;

/// The saved record: `None` for what isn't in the text, which is then at
/// its default. The linear volumes a save wrote before the loudness curve
/// (`music_volume`, `sound_volume`, `voice_volume`) are read and never
/// written. The game's two parts are kept as text, so the engine's fields
/// read whatever those hold.
#[derive(Default, Serialize, Deserialize)]
#[serde(default, rename = "Settings")]
struct Record {
    text_speed: Bare<TextSpeed>,
    fullscreen: Bare<bool>,
    volumes: Bare<Volumes>,
    voices: Bare<bool>,
    frame_cap: Bare<FrameCap>,
    scale: Option<ScaleMode>,
    layout: Option<String>,
    language: Option<String>,
    motion: Bare<Motion>,
    shake_strength: Bare<u8>,
    flashing: Bare<bool>,
    show_frame_rate: Bare<bool>,
    text_size: Bare<u8>,
    #[serde(skip_serializing_if = "Bare::is_none")]
    theme: Bare<Box<RawValue>>,
    /// Written once the player picks one.
    #[serde(skip_serializing_if = "Option::is_none")]
    named_theme: Option<String>,
    /// `None` in a save from before the engine wrote its own fields.
    #[serde(skip_serializing_if = "Bare::is_none")]
    game: Bare<Box<RawValue>>,
    #[serde(skip_serializing, deserialize_with = "old_volume")]
    music_volume: Option<u8>,
    #[serde(skip_serializing, deserialize_with = "old_volume")]
    sound_volume: Option<u8>,
    #[serde(skip_serializing, deserialize_with = "old_volume")]
    voice_volume: Option<u8>,
}

/// A field written as its bare value, without `Some`. It reads that, and
/// `Some` or `None` too: a game that saved the engine's fields itself may
/// have written only those off their defaults (`voices: Some(false)`).
struct Bare<T>(Option<T>);

impl<T> Default for Bare<T> {
    fn default() -> Self {
        Self(None)
    }
}

impl<T> Bare<T> {
    fn is_none(&self) -> bool {
        self.0.is_none()
    }
}

impl<T: Serialize> Serialize for Bare<T> {
    fn serialize<S: Serializer>(&self, to: S) -> Result<S::Ok, S::Error> {
        match &self.0 {
            Some(value) => value.serialize(to),
            None => to.serialize_none(),
        }
    }
}

impl<'de, T: DeserializeOwned> Deserialize<'de> for Bare<T> {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        let text = Box::<RawValue>::deserialize(from)?;
        text.into_rust()
            .map(Some)
            .or_else(|why| text.into_rust().map_err(|_| D::Error::custom(why)))
            .map(Self)
    }
}

/// The saved form of `settings`.
pub(super) fn write<S: GameSettings>(settings: &Settings<S>) -> String {
    // No `..`: a new setting doesn't compile until it is saved.
    let Settings {
        text_speed,
        fullscreen,
        theme,
        named_theme,
        volumes,
        voices,
        frame_cap,
        scale,
        layout,
        language,
        motion,
        shake_strength,
        flashing,
        show_frame_rate,
        text_size,
        game,
    } = settings;
    let record = Record {
        text_speed: Bare(Some(*text_speed)),
        fullscreen: Bare(Some(*fullscreen)),
        volumes: Bare(Some(volumes.clone())),
        voices: Bare(Some(*voices)),
        frame_cap: Bare(Some(*frame_cap)),
        scale: *scale,
        layout: layout.map(|l| l.name().to_owned()),
        language: language_to_text(language.as_ref()),
        motion: Bare(Some(*motion)),
        shake_strength: Bare(Some(*shake_strength)),
        flashing: Bare(Some(*flashing)),
        show_frame_rate: Bare(Some(*show_frame_rate)),
        text_size: Bare(Some(*text_size)),
        theme: Bare(part(theme)),
        named_theme: named_theme.clone(),
        game: Bare(part(game)),
        music_volume: None,
        sound_volume: None,
        voice_volume: None,
    };
    ron::to_string(&record).unwrap_or_default()
}

/// The text of one of the game's parts. One that RON can't write is a bug
/// in the game: it panics in a debug build, and is left out in a release.
fn part<T: Serialize>(value: &T) -> Option<Box<RawValue>> {
    let text = RawValue::from_rust(value);
    debug_assert!(text.is_ok(), "a game's settings can't be saved: {text:?}");
    text.ok()
}

/// What `text` holds, and why each part that can't be read is at its
/// default.
// check-text: not player text (warnings for the log)
pub(super) fn read<S: GameSettings>(text: &str, fullscreen: bool) -> (Settings<S>, Vec<String>) {
    let text = unnamed(text);
    let new = Settings::<S> {
        fullscreen,
        ..Settings::default()
    };
    let record: Record = match value(text) {
        Ok(record) => record,
        Err(why) => return (new, vec![why]),
    };
    let mut warnings = Vec::new();
    let mut volumes = record.volumes.0.unwrap_or(new.volumes);
    let old = (
        record.music_volume,
        record.sound_volume,
        record.voice_volume,
    );
    read_old_volumes(&mut volumes, old.0, old.1, old.2);
    let theme = record
        .theme
        .0
        .map_or(Ok(new.theme), |theme| of_part(&theme));
    // No `..` here either.
    let settings = Settings {
        text_speed: record.text_speed.0.unwrap_or(new.text_speed),
        fullscreen: record.fullscreen.0.unwrap_or(new.fullscreen),
        theme: theme.unwrap_or_else(|why| {
            warnings.push(format!("the theme: {why}"));
            new.theme
        }),
        named_theme: record.named_theme,
        volumes,
        voices: record.voices.0.unwrap_or(new.voices),
        frame_cap: record.frame_cap.0.unwrap_or(new.frame_cap),
        scale: record.scale,
        layout: record.layout.as_deref().and_then(Layout::from_name),
        language: language_from_text(record.language.as_deref()),
        motion: record.motion.0.unwrap_or(new.motion),
        shake_strength: record
            .shake_strength
            .0
            .map_or(new.shake_strength, |s| s.min(MAX_SHAKE_STRENGTH)),
        flashing: record.flashing.0.unwrap_or(new.flashing),
        show_frame_rate: record.show_frame_rate.0.unwrap_or(new.show_frame_rate),
        text_size: record.text_size.0.unwrap_or(new.text_size),
        game: new.game,
    };
    let whole = match record.game.0 {
        Some(game) => of_part(&game).map(|game| Settings {
            game,
            ..settings.clone()
        }),
        None => S::from_old_ron(text, settings.clone()),
    };
    let settings = whole.unwrap_or_else(|why| {
        warnings.push(format!("the game's settings: {why}"));
        settings
    });
    (settings, warnings)
}

/// Why `text` isn't a settings record: the engine's fields alone.
pub(super) fn check(text: &str) -> Result<(), String> {
    value::<Record>(unnamed(text)).map(|_| ())
}

/// The value of one of the game's parts.
fn of_part<T: DeserializeOwned>(part: &RawValue) -> Result<T, String> {
    value(part.get_ron())
}

/// The value `text` holds, or why it can't be read.
// check-text: not player text (warnings for the log)
pub(super) fn value<T: DeserializeOwned>(text: &str) -> Result<T, String> {
    ron::from_str(text).map_err(|e| format!("unreadable: {e}"))
}

/// `text` without the name before its record (`Settings(…)`): each game
/// named its own, and RON refuses another name than a type's.
fn unnamed(text: &str) -> &str {
    let named = |c: char| c.is_ascii_alphanumeric() || c == '_';
    let record = text.trim_start().trim_start_matches(named).trim_start();
    if record.starts_with('(') {
        record
    } else {
        text
    }
}

#[cfg(test)]
mod tests;
