//! `voice make [--only <clip>]`: a game's voice clips made by Qwen3-TTS,
//! run as a separate program on the developer's machine (ADR-0228). The
//! game's tools give its cast (2250's `Cast<VoiceSettings>`) and the clips
//! its plan wants (2251's `voice::plan`), through
//! [`GameTools::voices`]; this runs the
//! voice program once for each clip to make, writes the files the plan
//! names, and keeps a record of what made each one ([`MADE`]): the model's
//! revision, a hash of the voice and its settings and a hash of the words
//! and direction. A second run makes only the clips whose words, direction
//! or voice changed. It then writes the game's voice manifest, which
//! `shuyi_assets::voice::from_source` reads, from the clips it made.
//!
//! `voice setup` installs the program and the model, outside the project
//! ([`qwen`]). Nothing of the model is linked into a game or the engine:
//! what the game ships are the sound files it wrote.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use shuyi_assets::audio::format_problem;
use shuyi_assets::voice::plan::VoicePlan;
use shuyi_assets::voice::{Cast, ClipVariant};

use super::{Answer, Op, codes};
use crate::game::{GameTools, code_of};
use crate::project::Project;

mod made;
pub mod qwen;

use made::{Made, Record};

/// The record of what made each clip, in the clips' folder.
pub const MADE: &str = "made.ron";

/// The voice tool's settings of one voice of the cast: the `S` of a
/// game's `Cast<VoiceSettings>`, written in its cast file as
/// `settings: (sample: "voice/samples/guide.wav", sample_text: "...")`.
/// Qwen3-TTS copies the voice of the sample.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
// Read from a cast file, and it may grow (ADR-0039).
#[non_exhaustive]
pub struct VoiceSettings {
    /// The reference clip the voice copies (WAV or FLAC), from the game's
    /// root.
    pub sample: String,
    /// The words the sample says.
    pub sample_text: String,
    /// The language read, as Qwen3-TTS names it (`English`); `Auto` when
    /// left out.
    #[serde(default)]
    pub language: Option<String>,
}

impl VoiceSettings {
    /// The voice of the sample `sample`, which says `sample_text`.
    pub fn new(sample: impl Into<String>, sample_text: impl Into<String>) -> Self {
        Self {
            sample: sample.into(),
            sample_text: sample_text.into(),
            language: None,
        }
    }
}

/// One clip the game's plan wants, with the voice that says it.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct VoiceJob {
    /// Its file, from the clips' folder (`intro/intro_1a2b3c4d.ogg`).
    pub file: String,
    /// The dialogue line it says.
    pub line: String,
    /// Its variant as the manifest writes it (`M`), or `None` for a line's
    /// only clip.
    pub variant: Option<String>,
    /// The cast voice that says it (the manifest's `voice`).
    pub voice: String,
    /// That voice's settings.
    pub settings: VoiceSettings,
    /// The words it says.
    pub spoken: String,
    /// How it is said.
    pub direction: Option<String>,
}

/// What a game gives `voice make`: where its clips go and the clips its
/// plan wants. Build it with [`GameVoices::from_plan`].
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct GameVoices {
    /// The language's clips' folder, from the game's root (`voice/en`).
    pub folder: String,
    /// The voice manifest's file name in that folder (`voice.ron`).
    pub manifest: String,
    /// Every clip the plan wants, in its order.
    pub clips: Vec<VoiceJob>,
}

impl GameVoices {
    /// The clips `plan` wants (its `wanted`; plan it with the manifest's
    /// clips or none), each said by its voice of `cast`, into the folder
    /// `folder` with the manifest `manifest`. A variant is written in the
    /// manifest as its `Debug` text, which is its name for a variant
    /// without fields, as `ClipVariant`s are.
    pub fn from_plan<V: ClipVariant>(
        folder: impl Into<String>,
        manifest: impl Into<String>,
        cast: &Cast<VoiceSettings>,
        plan: &VoicePlan<V>,
    ) -> Self {
        let clips = plan
            .wanted
            .iter()
            .filter_map(|wanted| {
                let voice = cast.voices.get(&wanted.key)?;
                Some(VoiceJob {
                    file: wanted.file(),
                    line: wanted.line.to_string(),
                    variant: (!wanted.variant.is_only()).then(|| format!("{:?}", wanted.variant)),
                    voice: voice.voice.clone(),
                    settings: voice.settings.clone(),
                    spoken: wanted.spoken.clone(),
                    direction: wanted.direction.clone(),
                })
            })
            .collect();
        Self {
            folder: folder.into(),
            manifest: manifest.into(),
            clips,
        }
    }
}

/// What `voice` makes.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
// An input: built with `default()` and its fields assigned, it may grow
// (ADR-0039).
#[non_exhaustive]
pub struct VoiceInput {
    /// Only this clip, made again even if it is up to date: its file, from
    /// the clips' folder (`intro/intro_1a2b3c4d.ogg`), or its line id (each
    /// of the line's clips). Nothing is removed.
    #[serde(default)]
    pub only: Option<String>,
}

/// A clip `voice` made.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct MadeClip {
    /// Its file, from the clips' folder.
    pub file: String,
    /// Why it was made: `new` (no clip yet), `asked` (`only`), `words`
    /// (its words or direction changed), `voice` (its voice, settings or
    /// sample), `model` (another revision) or `gone` (its file was
    /// missing).
    pub why: String,
}

/// What `voice` made.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
// An answer, read field by field: it may grow (ADR-0039).
#[non_exhaustive]
pub struct VoiceOutput {
    /// The model and its pinned revision (`Qwen/...@<revision>`).
    pub model: String,
    /// The clips' folder, from the game's root.
    pub folder: String,
    /// The clips made, in the plan's order; with an error, those made
    /// before it.
    pub made: Vec<MadeClip>,
    /// How many clips were up to date.
    pub kept: u32,
    /// The files removed: clips this tool made that the plan no longer
    /// wants.
    pub removed: Vec<String>,
    /// The files written beside the clips: the record ([`MADE`]) and the
    /// voice manifest, from the game's root.
    pub written: Vec<String>,
}

/// How to run the voice program: it reads one clip's request, a JSON
/// object, on its standard input (`text`, `direction`, `language`,
/// `sample`, `sample_text`, `out`), writes the clip to `out` and exits 0.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct VoiceProgram {
    /// The program.
    pub program: PathBuf,
    /// Its arguments.
    pub args: Vec<String>,
    /// What it adds to its environment.
    pub env: Vec<(String, String)>,
    /// The model it runs, as the record names it.
    pub model: String,
}

impl VoiceProgram {
    /// `program`, run with `args`, which runs the model `model`.
    pub fn new(program: impl Into<PathBuf>, args: Vec<String>, model: impl Into<String>) -> Self {
        Self {
            program: program.into(),
            args,
            env: Vec::new(),
            model: model.into(),
        }
    }

    /// It, with `name` set to `value` in its environment.
    #[must_use]
    pub fn with_env(mut self, name: &str, value: &str) -> Self {
        self.env.push((name.to_owned(), value.to_owned()));
        self
    }
}

/// `voice` on `project`'s game: its clips made with the installed
/// Qwen3-TTS ([`qwen::installed`]).
pub fn voice(game: &dyn GameTools, project: &Project, input: &VoiceInput) -> Answer<VoiceOutput> {
    let today = crate::reveal::kit::today();
    voice_with(game, &project.root, input, qwen::installed(), &today)
}

/// `voice` on `game`, whose root is `root`, with the voice program
/// `installed` (or why there is none), each clip made dated `date`.
pub(crate) fn voice_with(
    game: &dyn GameTools,
    root: &Path,
    input: &VoiceInput,
    installed: Result<VoiceProgram, String>,
    date: &str,
) -> Answer<VoiceOutput> {
    let voices = match game.voices() {
        Ok(voices) => voices,
        Err(e) => return Answer::failed(Op::Voice, code_of(&e), e),
    };
    match installed {
        Ok(program) => make(&voices, root, input, &program, date),
        Err(e) => Answer::failed(Op::Voice, codes::TOOLCHAIN, e).with_help(
            "`shuyi voice setup` installs Qwen3-TTS once a person says yes (doctor's \
             `voice-model` line says whether it is)",
        ),
    }
}

/// Why `job` must be made, against its `record` (if any), with the clip's
/// file there or not (`there`) and the record it would have now (`now`);
/// `None` when it is up to date.
fn why(record: Option<&Record>, there: bool, now: &Record) -> Option<&'static str> {
    let Some(record) = record else {
        return Some("new");
    };
    if record.text != now.text {
        Some("words")
    } else if record.voice != now.voice {
        Some("voice")
    } else if record.model != now.model {
        Some("model")
    } else if !there {
        Some("gone")
    } else {
        None
    }
}

/// `voices`' clips made under `root` with `program` as `input` says, each
/// clip made dated `date`.
pub fn make(
    voices: &GameVoices,
    root: &Path,
    input: &VoiceInput,
    program: &VoiceProgram,
    date: &str,
) -> Answer<VoiceOutput> {
    let failed = |code, error: String| Answer::failed(Op::Voice, code, error);
    let folder = root.join(&voices.folder);
    let made_path = folder.join(MADE);
    let mut made = match Made::read(&made_path) {
        Ok(made) => made,
        Err(e) => return failed(codes::FILE, e),
    };
    let asked = |job: &VoiceJob| {
        input
            .only
            .as_ref()
            .is_none_or(|only| *only == job.file || *only == job.line)
    };
    if let Some(only) = &input.only
        && !voices.clips.iter().any(asked)
    {
        let error = format!("no clip the plan wants is {only}: name a clip's file or line id");
        return failed(codes::WRONG_ARGUMENTS, error);
    }
    let mut output = VoiceOutput {
        model: program.model.clone(),
        folder: voices.folder.clone(),
        ..VoiceOutput::default()
    };
    let mut samples = BTreeMap::new();
    let mut error = None;
    for job in voices.clips.iter().filter(|job| asked(job)) {
        let sample = root.join(&job.settings.sample);
        if !samples.contains_key(&sample) {
            match crate::sha256::file(&sample) {
                Ok((hash, _)) => {
                    samples.insert(sample.clone(), hash);
                }
                Err(e) => {
                    error = Some((codes::FILE, format!("{}: {e}", job.settings.sample)));
                    break;
                }
            }
        }
        let now = Record::of(job, &samples[&sample], &program.model, date);
        let file = folder.join(&job.file);
        let why = if input.only.is_some() {
            Some("asked")
        } else {
            why(made.clips.get(&job.file), file.is_file(), &now)
        };
        let Some(why) = why else {
            output.kept += 1;
            continue;
        };
        if let Err(e) = speak(program, job, &sample, &file) {
            error = Some((codes::TOOLCHAIN, format!("{}: {e}", job.file)));
            break;
        }
        made.clips.insert(job.file.clone(), now);
        output.made.push(MadeClip {
            file: job.file.clone(),
            why: why.to_owned(),
        });
    }
    if error.is_none() && input.only.is_none() {
        let gone: Vec<String> = made
            .clips
            .keys()
            .filter(|file| !voices.clips.iter().any(|job| job.file == **file))
            .cloned()
            .collect();
        for file in gone {
            match fs::remove_file(folder.join(&file)) {
                Ok(()) => {}
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(e) => {
                    error = Some((codes::FILE, format!("{file}: {e}")));
                    break;
                }
            }
            made.clips.remove(&file);
            output.removed.push(file);
        }
    }
    let manifest = folder.join(&voices.manifest);
    let written = made.write(&made_path).and_then(|()| {
        fs::write(&manifest, made::manifest_text(voices, &made))
            .map_err(|e| format!("{}: {e}", voices.manifest))
    });
    match written {
        Ok(()) => {
            let shown = |name: &str| format!("{}/{name}", voices.folder.trim_end_matches('/'));
            output.written = vec![shown(MADE), shown(&voices.manifest)];
        }
        Err(e) => error = error.or(Some((codes::FILE, e))),
    }
    answer(output, error, &folder)
}

/// `voice`'s answer of `output`, whose clips are in `folder`, with the
/// `error` that stopped it, if one did.
fn answer(
    output: VoiceOutput,
    error: Option<(codes::Code, String)>,
    folder: &Path,
) -> Answer<VoiceOutput> {
    let made = output.made.iter();
    let limits = made
        .filter_map(|clip| unplayable(&clip.file, &folder.join(&clip.file)))
        .collect();
    match error {
        None => Answer::new(Op::Voice, true, output, limits),
        Some((code, e)) => {
            let mut answer = Answer::new(Op::Voice, false, output, limits).with_code(code);
            answer.error = Some(e);
            answer
        }
    }
}

/// Why the engine can't play the clip `name`, just written to `file`, if it
/// can't. It is kept all the same, as desktop play takes any rate: this is so
/// that a model that writes another is noticed.
fn unplayable(name: &str, file: &Path) -> Option<String> {
    let why = format_problem(name, &fs::read(file).ok()?)?;
    Some(format!("{name}: {why}"))
}

/// Runs `program` for `job`, whose voice's sample is `sample`, writing its
/// clip to `file`: first beside it, then over it, so a failed run keeps
/// the clip that was there.
fn speak(program: &VoiceProgram, job: &VoiceJob, sample: &Path, file: &Path) -> Result<(), String> {
    let folder = file.parent().unwrap_or(Path::new("."));
    fs::create_dir_all(folder).map_err(|e| e.to_string())?;
    let stem = file.file_stem().unwrap_or_default().to_string_lossy();
    let ext = file.extension().unwrap_or_default().to_string_lossy();
    let new = folder.join(format!("{stem}.new.{ext}"));
    let request = serde_json::json!({
        "text": job.spoken,
        "direction": job.direction,
        "language": job.settings.language.as_deref().unwrap_or("Auto"),
        "sample": sample,
        "sample_text": job.settings.sample_text,
        "out": new,
    });
    let mut child = Command::new(&program.program)
        .args(&program.args)
        .envs(program.env.iter().map(|(k, v)| (k, v)))
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("{}: {e}", program.program.display()))?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin
            .write_all(request.to_string().as_bytes())
            .map_err(|e| format!("the voice program's input: {e}"))?;
    }
    let out = child.wait_with_output().map_err(|e| e.to_string())?;
    if !out.status.success() {
        let said = String::from_utf8_lossy(&out.stderr);
        let tail: Vec<&str> = said.lines().rev().take(5).collect();
        let tail: Vec<&str> = tail.into_iter().rev().collect();
        return Err(format!(
            "the voice program failed ({}): {}",
            out.status,
            tail.join(" | ")
        ));
    }
    if !new.is_file() {
        return Err("the voice program wrote no file".to_owned());
    }
    fs::rename(&new, file).map_err(|e| e.to_string())
}

/// Reads `voice`'s arguments (not `--json`): `make`, then `--only <clip>`.
pub fn parse_args(args: &[String]) -> Result<VoiceInput, String> {
    let mut args = args.iter();
    match args.next().map(String::as_str) {
        Some("make") => {}
        Some(other) => return Err(format!("no voice command {other}: make or setup")),
        None => return Err("voice make, or voice setup".to_owned()),
    }
    let mut input = VoiceInput::default();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--only" => {
                let clip = args
                    .next()
                    .filter(|value| !value.starts_with("--"))
                    .ok_or("--only needs a clip's file or line id")?;
                if input.only.replace(clip.clone()).is_some() {
                    return Err("--only given twice".to_owned());
                }
            }
            other => return Err(format!("no flag {other}")),
        }
    }
    Ok(input)
}

/// `voice`'s usage, with `command` as the tool's name.
pub fn usage(command: &str) -> String {
    format!(
        "usage: {command} voice make [--only <clip>] [--json]\n       \
         {command} voice setup [--yes] [--cuda]\n\n\
         make: the game's voice clips, from its cast and the clips its plan wants, made by\n\
         Qwen3-TTS one clip at a time; a clip is made again only when its words, direction or\n\
         voice change. --only makes one clip (its file or line id) again.\n\
         setup: installs Qwen3-TTS and its pinned model outside the project, once a person\n\
         says yes (--yes says it); --cuda installs PyTorch for an NVIDIA card."
    )
}

/// What `voice` made, for people.
pub fn text(output: &VoiceOutput) -> String {
    let mut out = String::new();
    for clip in &output.made {
        // Writing to a `String` can't fail.
        let _ = writeln!(out, "made {}/{} ({})", output.folder, clip.file, clip.why);
    }
    for file in &output.removed {
        let _ = writeln!(out, "removed {}/{file}", output.folder);
    }
    let _ = writeln!(
        out,
        "{} made, {} up to date, {} removed, with {}",
        output.made.len(),
        output.kept,
        output.removed.len(),
        output.model
    );
    for file in &output.written {
        let _ = writeln!(out, "wrote {file}");
    }
    out
}

#[cfg(test)]
mod tests;
