//! The record of what made each clip ([`super::MADE`]), and the game's
//! voice manifest written from it.
//!
//! ```ron
//! (clips: {
//!     "intro/intro_1a2b3c4d.ogg": (text: "<sha-256>", voice: "<sha-256>", model: "Qwen/...@<revision>", date: "2026-12-15"),
//! })
//! ```
//!
//! `text` hashes the words and the direction, `voice` the cast voice's
//! name, its settings and its sample's bytes. A clip is made again when
//! either, or the model, differs from what a run would record now.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

use super::{GameVoices, VoiceJob};

/// The record: each clip made, by its file.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Made {
    /// Each clip's record, by its file in the clips' folder.
    pub clips: BTreeMap<String, Record>,
}

/// What made one clip.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Record {
    /// The SHA-256 of its words and direction.
    pub text: String,
    /// The SHA-256 of its voice: the name, the settings and the sample's
    /// own hash.
    pub voice: String,
    /// The model and its revision.
    pub model: String,
    /// The day it was made, `YYYY-MM-DD`.
    pub date: String,
}

impl Record {
    /// What making `job` now records: its voice's sample hashes to
    /// `sample`, the model is `model`, the day `date`.
    pub fn of(job: &VoiceJob, sample: &str, model: &str, date: &str) -> Self {
        let text = serde_json::json!([job.spoken, job.direction]).to_string();
        let settings = &job.settings;
        let voice = serde_json::json!([job.voice, sample, settings.sample_text, settings.language])
            .to_string();
        Self {
            text: crate::sha256::hex(text.as_bytes()),
            voice: crate::sha256::hex(voice.as_bytes()),
            model: model.to_owned(),
            date: date.to_owned(),
        }
    }
}

impl Made {
    /// The record at `path`: none made yet if there is no file.
    pub fn read(path: &Path) -> Result<Self, String> {
        match fs::read_to_string(path) {
            Ok(text) => ron::from_str(&text).map_err(|e| format!("{}: {e}", path.display())),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(format!("{}: {e}", path.display())),
        }
    }

    /// Writes the record at `path`, making its folder.
    pub fn write(&self, path: &Path) -> Result<(), String> {
        let config = shuyi_assets::ron::pretty_config();
        let text = shuyi_assets::ron::to_string_pretty(self, config).map_err(|e| e.to_string())?;
        let header = "// What made each voice clip, written by `shuyi voice make` (ADR-0228).\n";
        path.parent()
            .map_or(Ok(()), fs::create_dir_all)
            .and_then(|()| fs::write(path, format!("{header}{text}\n")))
            .map_err(|e| format!("{}: {e}", path.display()))
    }
}

/// `value` as RON text: a string quoted and escaped, an option `Some(..)`.
fn ron_text<T: Serialize>(value: &T) -> String {
    // A string or an option of one: writing can't fail.
    ron::to_string(value).unwrap_or_default()
}

/// The game's voice manifest (`shuyi_assets::voice::from_source`): every
/// clip of `voices` that `made` records, in the plan's order.
pub(super) fn manifest_text(voices: &GameVoices, made: &Made) -> String {
    let mut out = String::from(
        "// The voice clips, written by `shuyi voice make` (ADR-0228): run it again rather\n\
         // than editing this file.\n(clips: [\n",
    );
    for job in &voices.clips {
        let Some(record) = made.clips.get(&job.file) else {
            continue;
        };
        let variant = job
            .variant
            .as_ref()
            .map_or_else(String::new, |variant| format!(" variant: {variant},"));
        // Writing to a `String` can't fail.
        let _ = writeln!(
            out,
            "    (line: {},{variant} spoken: {}, direction: {}, voice: {}, made_by: Generated(tool: \
             \"Qwen3-TTS\", model: {}, date: {})),",
            ron_text(&job.line),
            ron_text(&job.spoken),
            ron_text(&job.direction),
            ron_text(&job.voice),
            ron_text(&record.model),
            ron_text(&record.date),
        );
    }
    out.push_str("])\n");
    out
}
