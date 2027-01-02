//! `clip` and `compare`: a replay made a moving picture, with no window.
//!
//! The replay is what `run` plays: the game started headless as its start
//! options say (its `--seed` among them), a script of keys, buttons,
//! actions and waits, then idle frames. A headless run is exact, so the
//! same replay paints the same frames. `clip` paints the frames of a span
//! of it, every `stride` frames, as the game paints a picture of its
//! frame for `frame_png` ([`Session::play_painting`]), and writes them as
//! a GIF that loops, its palette exact, each frame after the first only what
//! changed ([`encode_delta_gif`]).
//!
//! `compare` plays the replay twice, one field of one of the game's RON
//! files set to value `a`, then to `b` ([`ron_text::set_field`], laid over
//! the game's files before it loads: [`GameTools::session_edited`]), and
//! writes the two clips side by side in one GIF, `a` on the left, with a
//! table of the numbers in the scene's data at the end of each run. The
//! two halves differ only by the value.
//!
//! A clip is capped: at most `max_frames` frames are painted (the answer
//! says where it was cut), and a GIF over `max_bytes` is refused, with no
//! file written.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use shuyi_assets::ron_text;

use super::codes::{self, Code};
use super::run::{self, MAX_IDLE_FRAMES, check_actions};
use super::session::{Scene, Session};
use super::{Answer, Op};
use crate::codec::encode_delta_gif;
use crate::frame_png::{self, Image, MAX_SCALE, STEPS_HELP, Script, then_frames};
use crate::game::{GameArg, GameOption, GameTools, check_start, code_of, game_arg};
use crate::sha256;

/// The most frames one clip paints.
pub const MAX_CLIP_FRAMES: u32 = 600;

/// The frames a clip paints when the input doesn't say.
pub const DEFAULT_MAX_FRAMES: u32 = 120;

/// The longest stride: ten seconds of frames.
pub const MAX_STRIDE: u32 = 600;

/// The largest GIF a clip may write when the input doesn't say: 8 MiB.
pub const DEFAULT_MAX_BYTES: u64 = 8 << 20;

/// The largest `max_bytes`: 64 MiB.
pub const MAX_BYTES: u64 = 64 << 20;

/// The most bytes of pictures a clip holds while it plays: its cap of
/// frames is lowered to stay under it.
pub const MAX_HELD_BYTES: u64 = 512 << 20;

/// The copies of each frame's size a comparison holds: both runs' pictures.
/// Each pair is dropped as its side by side picture is made, which takes
/// their room.
const COMPARE_COPIES: u64 = 2;

/// The pixels between the two halves of a comparison, black.
pub const GAP: u32 = 4;

/// The most rows of numbers a comparison answers.
pub const MAX_ROWS: usize = 200;

/// What `clip` paints, and `compare` plays twice.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields, default)]
// An input: built with `default()` and its fields assigned, it may grow
// (ADR-0039).
#[non_exhaustive]
pub struct ClipInput {
    /// The GIF's file, from the project's folder: `clip.gif` (or
    /// `compare.gif`) if not given.
    pub out: Option<String>,
    /// The game's own start options (`frame-png --help` lists them), in
    /// the order given: its `--seed`, if it takes one.
    pub start: Vec<GameArg>,
    /// The steps to play.
    pub script: Script,
    /// Frames to run after the script with no input.
    pub frames: u32,
    /// The first frame painted, as `run` counts frames (the game's start
    /// has run some already); the first one there is if earlier.
    pub from: u32,
    /// The last frame that may be painted; the run's last if not given.
    pub to: Option<u32>,
    /// Paint every this many frames from `from`, 1 to [`MAX_STRIDE`]: the
    /// GIF shows each for as long, so it plays at the game's speed.
    pub stride: u32,
    /// Pixels per console pixel, 1 to [`MAX_SCALE`]; the game's choice if
    /// not given.
    pub scale: Option<u32>,
    /// The most frames painted, 1 to [`MAX_CLIP_FRAMES`]; the clip is cut
    /// there.
    pub max_frames: u32,
    /// The largest GIF written, in bytes, 1 to [`MAX_BYTES`]; a larger one
    /// is refused.
    pub max_bytes: u64,
}

impl Default for ClipInput {
    fn default() -> Self {
        Self {
            out: None,
            start: Vec::new(),
            script: Script::default(),
            frames: 0,
            from: 0,
            to: None,
            stride: 1,
            scale: None,
            max_frames: DEFAULT_MAX_FRAMES,
            max_bytes: DEFAULT_MAX_BYTES,
        }
    }
}

impl ClipInput {
    /// Whether it can be played and painted: its script as it reads
    /// ([`frame_png::check_steps`]: its files to drop are the project's,
    /// looked at by [`frame_png::check_at`] as it plays), its numbers in their ranges, and `to` not
    /// before `from`. An error names the field.
    pub fn check(&self) -> Result<(), String> {
        frame_png::check_steps(&self.script)?;
        let within = |name: &str, n: u64, low: u64, high: u64| {
            if (low..=high).contains(&n) {
                Ok(())
            } else {
                Err(format!("{name}: {low} to {high}, not {n}"))
            }
        };
        within("frames", self.frames.into(), 0, MAX_IDLE_FRAMES.into())?;
        within("stride", self.stride.into(), 1, MAX_STRIDE.into())?;
        within(
            "max_frames",
            self.max_frames.into(),
            1,
            MAX_CLIP_FRAMES.into(),
        )?;
        within("max_bytes", self.max_bytes, 1, MAX_BYTES)?;
        if let Some(scale) = self.scale {
            within("scale", scale.into(), 1, MAX_SCALE.into())?;
        }
        match self.to {
            Some(to) if to < self.from => {
                Err(format!("to: not before from ({}), not {to}", self.from))
            }
            _ => Ok(()),
        }
    }
}

/// Which frames a clip paints: those of its span, `stride` apart from its
/// first, until it has `max` of them. Built from a [`ClipInput`] with
/// [`Pick::of`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pick {
    from: u32,
    to: Option<u32>,
    stride: u32,
    max: u32,
    /// The first frame painted, once one is.
    first: Option<u32>,
    /// How many it has picked.
    taken: u32,
    /// The first frame it wanted past `max`, if one came.
    cut: Option<u32>,
    /// The last frame it was asked about.
    last: Option<u32>,
}

impl Pick {
    /// The frames `input` asks for.
    pub fn of(input: &ClipInput) -> Self {
        Self {
            from: input.from,
            to: input.to,
            stride: input.stride.max(1),
            max: input.max_frames,
            first: None,
            taken: 0,
            cut: None,
            last: None,
        }
    }

    /// Whether frame `frame` is painted: in the span, `stride` frames after
    /// the last picked (or the first in the span), and under the cap. A
    /// frame not after the last one asked about is never picked, so a frame
    /// asked about twice is painted once.
    pub fn wants(&mut self, frame: u32) -> bool {
        if self.last.is_some_and(|last| frame <= last) {
            return false;
        }
        self.last = Some(frame);
        if frame < self.from || self.to.is_some_and(|to| frame > to) {
            return false;
        }
        let first = *self.first.get_or_insert(frame);
        if !(frame - first).is_multiple_of(self.stride) {
            return false;
        }
        if self.taken == self.max {
            self.cut.get_or_insert(frame);
            return false;
        }
        self.taken += 1;
        true
    }

    /// The first frame it would have painted past its cap, if there was
    /// one.
    pub fn cut(&self) -> Option<u32> {
        self.cut
    }
}

/// A GIF written.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
// An answer, read field by field: it may grow (ADR-0039).
#[non_exhaustive]
pub struct Gif {
    /// Its file, as given.
    pub out: String,
    /// Its width in pixels.
    pub width: u32,
    /// Its height in pixels.
    pub height: u32,
    /// Its size in bytes.
    pub bytes: u64,
    /// The SHA-256 of its bytes, in hex: the same replay gives the same.
    pub digest: String,
    /// The frames painted, as `run` counts them, in order.
    pub frames: Vec<u32>,
    /// The frames between two pictures; each is shown that long.
    pub stride: u32,
    /// The frame where the clip was cut at `max_frames`, if it was.
    pub cut_at: Option<u32>,
}

/// What `clip` made.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
// An answer, read field by field: it may grow (ADR-0039).
#[non_exhaustive]
pub struct ClipOutput {
    /// The GIF.
    pub gif: Gif,
    /// The frames run in all.
    pub run_frames: u32,
    /// The top screen at the end.
    pub top_screen: String,
}

/// What `compare` plays twice: a clip, and the field it sets to each
/// value.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields, default)]
// An input: built with `default()` and its fields assigned, it may grow
// (ADR-0039).
#[non_exhaustive]
pub struct CompareInput {
    /// The clip both runs paint, from the same start options and script.
    pub clip: ClipInput,
    /// The RON file the setting is in, its path in the game's files
    /// (`data/hero.ron`).
    pub file: String,
    /// The field set, its struct's field names from the file's root joined
    /// by `.` (`hero.jump`, or `jump` at the root); added if missing.
    pub field: String,
    /// Its value on the left, one RON value (`3`, `(x: 1, y: 2)`).
    pub a: String,
    /// Its value on the right.
    pub b: String,
}

/// One number of the scene's data at the end of both runs.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
// An answer, read field by field: it may grow (ADR-0039).
#[non_exhaustive]
pub struct NumberRow {
    /// Where it is in the data: a JSON Pointer (`/hero/y`).
    pub path: String,
    /// Its value at the end of the run with `a`, if that run has it.
    pub a: Option<serde_json::Number>,
    /// Its value at the end of the run with `b`, if that run has it.
    pub b: Option<serde_json::Number>,
    /// Whether the two differ.
    pub differs: bool,
}

/// What `compare` made.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
// An answer, read field by field: it may grow (ADR-0039).
#[non_exhaustive]
pub struct CompareOutput {
    /// The GIF: the run with `a` on the left, `b` on the right.
    pub gif: Gif,
    /// Whether the two runs painted the same pictures on every frame.
    pub same_pictures: bool,
    /// The numbers of the scene's data at the end of each run, by path;
    /// empty with no scene.
    pub numbers: Vec<NumberRow>,
    /// How many of them differ.
    pub differing: u32,
}

/// The frames one run painted, and how it ended.
struct Painted {
    frames: Vec<(u32, Image)>,
    cut: Option<u32>,
    run_frames: u32,
    top_screen: String,
    /// Its cap of frames, lowered from `max_frames` by [`MAX_HELD_BYTES`].
    max: u32,
}

/// An error of `op`: its problem code, its text, and what its limits
/// say (the frame a script stopped on).
struct Failed {
    code: Code,
    error: String,
    limits: Vec<String>,
}

impl From<(Code, String)> for Failed {
    fn from((code, error): (Code, String)) -> Self {
        Self {
            code,
            error,
            limits: Vec::new(),
        }
    }
}

impl Failed {
    /// The answer of `op` that says it.
    fn answer<T>(self, op: Op) -> Answer<T> {
        let mut answer = Answer::failed(op, self.code, self.error);
        answer.limits = self.limits;
        answer
    }
}

/// How many frames of `frame_bytes` each fit in [`MAX_HELD_BYTES`] when
/// `copies` of each are held: at least 1.
pub fn frames_held(frame_bytes: usize, copies: u64) -> u32 {
    let held = u64::try_from(frame_bytes).unwrap_or(u64::MAX).max(1);
    let fit = MAX_HELD_BYTES / held.saturating_mul(copies.max(1));
    u32::try_from(fit).unwrap_or(u32::MAX).max(1)
}

/// Plays `input`'s replay in `session`, painting the frames it picks, as
/// many as fit in memory with `copies` of each held.
fn paint(session: &mut dyn Session, input: &ClipInput, copies: u64) -> Result<Painted, Failed> {
    check_actions(session, &input.script).map_err(|e| (codes::WRONG_ARGUMENTS, e))?;
    let game = |e: String| (code_of(&e), e);
    let start = session.frame_count();
    let first = session.picture(input.scale).map_err(game)?;
    let mut pick = Pick::of(input);
    pick.max = pick.max.min(frames_held(first.rgba.len(), copies));
    let mut frames = Vec::new();
    if pick.wants(start) {
        frames.push((start, first));
    }
    let idle = then_frames(&Script::default(), input.frames);
    for script in [&input.script, &idle] {
        let mut wants = |frame| pick.wants(frame);
        match session.play_painting(script, input.scale, &mut wants) {
            Ok(painted) => frames.extend(painted),
            Err((code, error)) if code == codes::WRONG_ARGUMENTS => {
                let limits = vec![run::stopped_on(session.frame_count())];
                return Err(Failed {
                    code,
                    error,
                    limits,
                });
            }
            Err(failed) => return Err(failed.into()),
        }
    }
    Ok(Painted {
        frames,
        cut: pick.cut(),
        max: pick.max,
        run_frames: session.frame_count(),
        top_screen: session.screens().last().cloned().unwrap_or_default(),
    })
}

/// `frames` of `input`'s clip as a GIF, its `stride` apart, written to its
/// `out` (`default` if it has none) under `root` if it is no larger than
/// its `max_bytes`.
fn write_gif(
    root: &Path,
    input: &ClipInput,
    default: &str,
    frames: &[(u32, Image)],
    cut_at: Option<u32>,
) -> Result<Gif, Failed> {
    let (stride, max_bytes) = (input.stride, input.max_bytes);
    let out = input.out.as_deref().unwrap_or(default);
    if frames.is_empty() {
        let e = "no frame to paint: the span holds no frame of the run".to_owned();
        return Err((codes::WRONG_ARGUMENTS, e).into());
    }
    let images: Vec<&Image> = frames.iter().map(|(_, image)| image).collect();
    let gif =
        encode_delta_gif(&images, stride).map_err(|e| (codes::FILE, format!("the GIF: {e}")))?;
    let bytes = gif.len() as u64;
    if bytes > max_bytes {
        let e = format!(
            "the GIF is {bytes} bytes, more than max_bytes ({max_bytes}): raise stride, \
             narrow from and to, lower scale or raise max_bytes"
        );
        return Err((codes::WRONG_ARGUMENTS, e).into());
    }
    let path = root.join(out);
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)
            .map_err(|e| (codes::FILE, format!("creating {}: {e}", dir.display())))?;
    }
    fs::write(&path, &gif).map_err(|e| (codes::FILE, format!("writing {out}: {e}")))?;
    Ok(Gif {
        out: out.to_owned(),
        width: images[0].width,
        height: images[0].height,
        bytes,
        digest: sha256::hex(&gif),
        frames: frames.iter().map(|(frame, _)| *frame).collect(),
        stride,
        cut_at,
    })
}

/// The limit a clip cut at its cap of `max` frames adds, `asked` the
/// input's `max_frames`.
fn cut_limit(cut: Option<u32>, max: u32, asked: u32) -> Option<String> {
    let why = if max < asked {
        format!(
            "{max} frames, the most of this size it holds ({} MiB)",
            MAX_HELD_BYTES >> 20
        )
    } else {
        format!("max_frames ({max})")
    };
    cut.map(|frame| format!("the clip stops at {why}: frame {frame} and later aren't in it"))
}

/// `input` checked as the game takes it, each file its script drops from
/// the project's folder `root` ([`frame_png::check_at`]).
fn checked(game: &dyn GameTools, root: &Path, input: &ClipInput) -> Result<ClipInput, Failed> {
    let refused = |e| (codes::WRONG_ARGUMENTS, e);
    let script = frame_png::check_at(&input.script, root).map_err(refused)?;
    let input = ClipInput {
        script,
        ..input.clone()
    };
    input.check().map_err(refused)?;
    check_start(game.frame_options(), &input.start).map_err(refused)?;
    Ok(input)
}

/// `clip`: plays `input`'s replay in `game` and writes the GIF under the
/// project's folder `root`.
pub fn clip(game: &dyn GameTools, root: &Path, input: &ClipInput) -> Answer<ClipOutput> {
    let made = || -> Result<(ClipOutput, Vec<String>), Failed> {
        let input = &checked(game, root, input)?;
        let mut session = game.session(&input.start).map_err(|e| (code_of(&e), e))?;
        let painted = paint(&mut *session, input, 1)?;
        let gif = write_gif(root, input, "clip.gif", &painted.frames, painted.cut)?;
        let limits = cut_limit(painted.cut, painted.max, input.max_frames)
            .into_iter()
            .chain(frame_png::held_limit(&input.script))
            .collect();
        let output = ClipOutput {
            gif,
            run_frames: painted.run_frames,
            top_screen: painted.top_screen,
        };
        Ok((output, limits))
    };
    match made() {
        Ok((output, limits)) => Answer::new(Op::Clip, true, output, limits),
        Err(failed) => failed.answer(Op::Clip),
    }
}

/// The field path of `field` (`hero.jump`): its structs' names, then its
/// own.
fn field_path(field: &str) -> Result<(Vec<&str>, &str), String> {
    let parts: Vec<&str> = field.split('.').collect();
    if parts.iter().any(|part| part.is_empty()) {
        return Err(format!(
            "field: names joined by `.` (`hero.jump`), not {field:?}"
        ));
    }
    let (name, path) = parts.split_last().ok_or("field: empty")?;
    Ok((path.to_vec(), name))
}

/// Two pictures side by side, `GAP` black pixels apart, the shorter one
/// on black below.
fn side_by_side(left: &Image, right: &Image) -> Image {
    let width = left.width + GAP + right.width;
    let height = left.height.max(right.height);
    let mut rgba = [0, 0, 0, 255].repeat((width * height) as usize);
    for (image, x0) in [(left, 0), (right, left.width + GAP)] {
        let row = (image.width * 4) as usize;
        for y in 0..image.height {
            let from = (y * image.width * 4) as usize;
            let to = ((y * width + x0) * 4) as usize;
            rgba[to..to + row].copy_from_slice(&image.rgba[from..from + row]);
        }
    }
    Image {
        width,
        height,
        rgba,
    }
}

/// The numbers in `value`, by JSON Pointer.
fn numbers(value: &serde_json::Value) -> BTreeMap<String, serde_json::Number> {
    fn walk(value: &serde_json::Value, at: &str, out: &mut BTreeMap<String, serde_json::Number>) {
        match value {
            serde_json::Value::Number(n) => {
                out.insert(at.to_owned(), n.clone());
            }
            serde_json::Value::Array(items) => {
                for (i, item) in items.iter().enumerate() {
                    walk(item, &format!("{at}/{i}"), out);
                }
            }
            serde_json::Value::Object(fields) => {
                for (key, item) in fields {
                    let key = key.replace('~', "~0").replace('/', "~1");
                    walk(item, &format!("{at}/{key}"), out);
                }
            }
            _ => {}
        }
    }
    let mut out = BTreeMap::new();
    walk(value, "", &mut out);
    out
}

/// The rows of the numbers of `a` and `b`, by path, at most [`MAX_ROWS`]:
/// those that differ first.
fn rows(a: &serde_json::Value, b: &serde_json::Value) -> (Vec<NumberRow>, u32, usize) {
    let (a, b) = (numbers(a), numbers(b));
    let mut paths: Vec<&String> = a.keys().chain(b.keys()).collect();
    paths.sort();
    paths.dedup();
    let mut rows: Vec<NumberRow> = paths
        .into_iter()
        .map(|path| {
            let (x, y) = (a.get(path).cloned(), b.get(path).cloned());
            NumberRow {
                path: path.clone(),
                differs: x != y,
                a: x,
                b: y,
            }
        })
        .collect();
    rows.sort_by_key(|row| !row.differs);
    let differing = rows.iter().filter(|row| row.differs).count();
    let all = rows.len();
    rows.truncate(MAX_ROWS);
    (rows, u32::try_from(differing).unwrap_or(u32::MAX), all)
}

/// `compare`: plays `input`'s clip with its field set to `a`, then to `b`,
/// and writes them side by side under the project's folder `root`.
pub fn compare(game: &dyn GameTools, root: &Path, input: &CompareInput) -> Answer<CompareOutput> {
    match compared(game, root, input) {
        Ok((output, limits)) => Answer::new(Op::Compare, true, output, limits),
        Err(failed) => failed.answer(Op::Compare),
    }
}

/// What [`compare`] answers, or why it couldn't.
fn compared(
    game: &dyn GameTools,
    root: &Path,
    input: &CompareInput,
) -> Result<(CompareOutput, Vec<String>), Failed> {
    let clip = &checked(game, root, &input.clip)?;
    if input.file.is_empty() {
        return Err((codes::WRONG_ARGUMENTS, "file: the RON file".to_owned()).into());
    }
    let (path, name) = field_path(&input.field).map_err(|e| (codes::WRONG_ARGUMENTS, e))?;
    let run = |value: &str| -> Result<(Painted, Result<Scene, String>), Failed> {
        let edit = |text: &str| {
            ron_text::set_field(text, &path, name, value)
                .map_err(|e| format!("{}: {e}", input.field))
        };
        let mut session = game
            .session_edited(&clip.start, &input.file, &edit)
            .map_err(|e| (code_of(&e), e))?;
        Ok((paint(&mut *session, clip, COMPARE_COPIES)?, session.scene()))
    };
    let ((a, scene_a), (b, scene_b)) = (run(&input.a)?, run(&input.b)?);
    let mut limits = Vec::new();
    if a.frames.len() != b.frames.len() {
        limits.push(format!(
            "the runs painted {} and {} frames: the GIF has the frames both have",
            a.frames.len(),
            b.frames.len()
        ));
    }
    let same_pictures = a.frames == b.frames;
    // Consumed, so each pair is freed as it is joined.
    let frames: Vec<(u32, Image)> = a
        .frames
        .into_iter()
        .zip(b.frames)
        .map(|((frame, left), (_, right))| (frame, side_by_side(&left, &right)))
        .collect();
    let cut = a.cut.or(b.cut);
    limits.extend(cut_limit(cut, a.max.min(b.max), clip.max_frames));
    let gif = write_gif(root, clip, "compare.gif", &frames, cut)?;
    let (numbers, differing) = match (&scene_a, &scene_b) {
        (Ok(x), Ok(y)) => {
            let (rows, differing, all) = rows(&x.data, &y.data);
            if all > rows.len() {
                limits.push(format!(
                    "the scene's data has {all} numbers: the first {MAX_ROWS} are answered, \
                     those that differ first"
                ));
            }
            (rows, differing)
        }
        (Err(e), _) | (_, Err(e)) => {
            limits.push(format!("no numbers: no scene at the end ({e})"));
            (Vec::new(), 0)
        }
    };
    let output = CompareOutput {
        gif,
        same_pictures,
        numbers,
        differing,
    };
    Ok((output, limits))
}

/// The usage of `clip`, or of `compare` if `op` says so, with the game's
/// start `options`.
pub fn usage(command: &str, op: Op, options: &[GameOption]) -> String {
    let mut out = format!(
        "usage: {command} {} [<out.gif>] [steps] [options] [--json]\n\n",
        op.name()
    );
    if op == Op::Compare {
        out.push_str(
            "Plays the game twice from the same start and steps, the field set to\n\
             --a, then to --b, and writes the two clips side by side in one GIF (a on\n\
             the left; compare.gif if no <out.gif>), with the numbers of the scene's\n\
             data at the end of each run.\n\n\
             --file <path>        the RON file of the game's files the field is in\n\
             --field <name>       the field, its structs' names joined by `.` (hero.jump)\n\
             --a <ron>            its value on the left (one RON value)\n\
             --b <ron>            its value on the right\n\n",
        );
    } else {
        out.push_str(
            "Plays the game headless and writes the frames of a span of the run as a\n\
             GIF that loops (clip.gif if no <out.gif>), each shown for its stride.\n\n",
        );
    }
    let _ = write!(
        out,
        "steps (each may repeat, played in order):\n  \
         --keys \"Enter Up\"    press and release each key chord in turn\n  \
         --pad \"South\"        press and release each controller button in turn\n  \
         --act Confirm        press the game's action by its key, or else its button\n  \
         --wait 0.5           let that many seconds pass (60 frames a second, rounded up)\n  \
         --drop a.txt         drop that file, from the game's folder, on the window\n\
         {STEPS_HELP}\n\n\
         --frames N           then run N frames (1/60 s each) with no input\n\
         --from N             the first frame painted, as run counts frames (0: the first)\n\
         --to N               the last frame that may be painted (the run's last by default)\n\
         --stride N           paint every N frames, 1 to {MAX_STRIDE} (1 by default)\n\
         --scale N            whole-number scale, 1 to {MAX_SCALE} (the game's by default)\n\
         --max-frames N       paint at most N frames, 1 to {MAX_CLIP_FRAMES} \
         ({DEFAULT_MAX_FRAMES} by default)\n\
         --max-bytes N        refuse a GIF over N bytes, at most {MAX_BYTES} \
         ({DEFAULT_MAX_BYTES} by default)\n"
    );
    if !options.is_empty() {
        out.push_str("\nthe game's options:\n");
        for option in options {
            let name = match option.value {
                Some(value) => format!("{} {value}", option.flag),
                None => option.flag.to_owned(),
            };
            let help = option.help.lines().next().unwrap_or_default();
            let _ = writeln!(out, "  {name:<20} {help}");
        }
    }
    out
}

/// A whole number of `flag`, from `text`.
fn whole<T: std::str::FromStr>(flag: &str, text: &str) -> Result<T, String> {
    text.parse()
        .map_err(|_| format!("{flag}: not a whole number: {text}"))
}

/// Reads one of a clip's arguments, `arg`, taking its value from `value`
/// if it needs one; `false` if `arg` is none of them.
fn clip_arg(
    input: &mut ClipInput,
    arg: &str,
    value: &mut dyn FnMut() -> Result<String, String>,
) -> Result<bool, String> {
    match arg {
        "--keys" | "--script" | "--pad" | "--act" | "--wait" | "--drop" => {
            let text = value()?;
            if let Some(step) = frame_png::parse_step(arg, &text) {
                input.script.steps.push(step?);
            }
        }
        "--frames" => input.frames = whole(arg, &value()?)?,
        "--from" => input.from = whole(arg, &value()?)?,
        "--to" => input.to = Some(whole(arg, &value()?)?),
        "--stride" => input.stride = whole(arg, &value()?)?,
        "--scale" => input.scale = Some(whole(arg, &value()?)?),
        "--max-frames" => input.max_frames = whole(arg, &value()?)?,
        "--max-bytes" => input.max_bytes = whole(arg, &value()?)?,
        _ => return frame_png::more_step(&mut input.script.steps, arg, value),
    }
    Ok(true)
}

/// Reads `clip`'s arguments (not `--json`), the game's start `options`
/// among them.
pub fn parse_args(args: &[String], options: &[GameOption]) -> Result<ClipInput, String> {
    parse_compare(args, options, Op::Clip).map(|compare| compare.clip)
}

/// Reads `compare`'s arguments (not `--json`), the game's start `options`
/// among them.
pub fn parse_compare_args(args: &[String], options: &[GameOption]) -> Result<CompareInput, String> {
    parse_compare(args, options, Op::Compare)
}

/// Reads the arguments of `op`, `clip` or `compare`: `compare`'s setting
/// flags only for it.
fn parse_compare(args: &[String], options: &[GameOption], op: Op) -> Result<CompareInput, String> {
    let mut input = CompareInput::default();
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        let mut value = || {
            iter.next()
                .ok_or_else(|| format!("{arg} needs a value"))
                .cloned()
        };
        if clip_arg(&mut input.clip, arg, &mut value)? {
            continue;
        }
        match arg.as_str() {
            "--file" if op == Op::Compare => input.file = value()?,
            "--field" if op == Op::Compare => input.field = value()?,
            "--a" if op == Op::Compare => input.a = value()?,
            "--b" if op == Op::Compare => input.b = value()?,
            flag if flag.starts_with("--") => {
                input.clip.start.push(game_arg(flag, options, value)?);
            }
            path if input.clip.out.is_none() => input.clip.out = Some(path.to_owned()),
            extra => return Err(format!("one output path only, not also {extra}")),
        }
    }
    input.clip.check()?;
    Ok(input)
}

/// What `clip` and `compare` made, for people.
fn gif_text(op: Op, gif: &Gif) -> String {
    let (first, last) = (
        gif.frames.first().unwrap_or(&0),
        gif.frames.last().unwrap_or(&0),
    );
    let (op, n, stride, file) = (op.name(), gif.frames.len(), gif.stride, &gif.out);
    let mut out = format!("{op}: {n} frames ({first}..{last}, every {stride}) → {file} ");
    let (width, height, bytes, digest) = (gif.width, gif.height, gif.bytes, &gif.digest);
    let _ = writeln!(out, "({width}×{height}, {bytes} bytes)\n  sha256 {digest}");
    if let Some(cut) = gif.cut_at {
        let _ = writeln!(out, "  cut at frame {cut} (max_frames)");
    }
    out
}

/// `clip`'s answer, for people.
pub fn text(output: &ClipOutput) -> String {
    let mut out = gif_text(Op::Clip, &output.gif);
    let (frames, screen) = (output.run_frames, &output.top_screen);
    let _ = writeln!(out, "  the run: {frames} frames, ending on {screen}");
    out
}

/// `compare`'s answer, for people.
pub fn compare_text(output: &CompareOutput) -> String {
    let mut out = gif_text(Op::Compare, &output.gif);
    let (same, differing) = (output.same_pictures, output.differing);
    let _ = writeln!(
        out,
        "  same pictures: {same}; numbers that differ: {differing}"
    );
    let show =
        |n: &Option<serde_json::Number>| n.as_ref().map_or("-".to_owned(), ToString::to_string);
    for row in output.numbers.iter().filter(|row| row.differs) {
        let _ = writeln!(out, "  {}: {} | {}", row.path, show(&row.a), show(&row.b));
    }
    out
}

#[cfg(test)]
mod tests;
