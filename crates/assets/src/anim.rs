//! Animation clips (ADR-0004 §3): frames shown one after another, each for
//! a number of milliseconds, in an order and a number of times. The frame
//! shown is a pure function of the clip and the time since it started
//! ([`frame_at`]), as a cinematic's shot is: no timer to advance, no state
//! to keep but when the clip started.
//!
//! - [`AnimationClip`] is the frames ([`ClipFrame`]: what is shown, and for
//!   how long), a [`Direction`] and a [`Repeat`]. What a frame shows is
//!   generic: a rectangle of a picture ([`ImageRect`], the default), a
//!   tile id, a frame number of a sheet.
//! - [`AnimationSet`] is the asset kind (ADR-0019): a picture and its
//!   clips by name, read from a RON file beside the picture by
//!   [`AnimationSetRon`] (`animation-set`).
//!
//! **The order.** With `n` frames:
//!
//! - [`Direction::Forward`] shows `0, 1, …, n - 1`;
//! - [`Direction::Reverse`] shows `n - 1, …, 1, 0`;
//! - [`Direction::PingPong`] shows `0, 1, …, n - 1`, then `n - 2, …, 1`: a
//!   cycle of `2n - 2` frames (one when `n` is 1), so a loop never shows an
//!   end frame twice running.
//!
//! [`Repeat::Loop`] plays the cycle for ever; [`Repeat::Once`] plays it
//! once and [`Repeat::Times`] `n` times, then holds an end frame:
//! `Forward` its last frame, `Reverse` and `PingPong` the first (where
//! their cycles end). A clip whose cycle is 0 ms long (every frame 0 ms,
//! built in code: the file format refuses it) shows the first frame of its
//! order, ended or not. No time panics or overflows: lengths are summed as `u64`,
//! saturating.
//!
//! ```
//! use shuyi_assets::anim::{AnimationClip, ClipFrame, Direction, Repeat, frame_at};
//!
//! let frames = vec![
//!     ClipFrame { show: 'a', ms: 100 },
//!     ClipFrame { show: 'b', ms: 100 },
//!     ClipFrame { show: 'c', ms: 100 },
//! ];
//! let wave = AnimationClip::new(frames).with_direction(Direction::PingPong);
//! // a b c b, a b c b, …: a cycle of 400 ms.
//! assert_eq!(wave.cycle_ms(), 400);
//! let shown: String = (0..8).filter_map(|i| frame_at(&wave, i * 100)).collect();
//! assert_eq!(shown, "abcbabcb");
//! // Once, it ends where its cycle ends, on `a`.
//! let once = wave.with_repeat(Repeat::Once);
//! assert_eq!(once.length_ms(), Some(400));
//! assert_eq!(frame_at(&once, 399), Some(&'b'));
//! assert_eq!(frame_at(&once, 400), Some(&'a'));
//! assert!(once.ended(400));
//! ```
//!
//! **A set file**, `anim/water.ron` beside `anim/water.png`:
//!
//! ```ron
//! (
//!     image: "water.png",
//!     clips: {
//!         "waves": (frames: [
//!             (show: (x: 0, y: 0, w: 16, h: 16), ms: 250),
//!             (show: (x: 16, y: 0, w: 16, h: 16), ms: 250),
//!         ]),
//!         "splash": (frames: [
//!             (show: (x: 0, y: 16, w: 16, h: 16), ms: 100),
//!         ], repeat: Once),
//!     },
//! )
//! ```
//!
//! `image` is the picture's path from the set file's folder, as the audio
//! manifest names its sounds: [`AnimationSet::image_path`] gives its path
//! in the bundle. `direction` and `repeat` may be left out (`Forward`,
//! `Loop`); an unknown field is an error.
use crate::prelude::*;

use alloc::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::error::ContentError;
use crate::format::{self, AssetKind, AssetPath, DecodeCx, Encode, TextFormat, join};
use crate::image::{ImageInfo, ImageRect, read_info};
use crate::ron::{parse_ron, pretty_config, to_string_pretty};

/// One frame of a clip: what it shows, and for how many milliseconds.
///
/// A plain value (ADR-0039 kind 1): its two fields are its whole meaning.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClipFrame<F> {
    /// What is shown: a rectangle of the set's picture, by default.
    pub show: F,
    /// How long, in milliseconds. A file's frames last at least 1.
    pub ms: u32,
}

/// The order a clip shows its frames in (the module's docs say each).
///
/// A closed set (ADR-0039 kind 6): the three orders every engine compared
/// in ADR-0004 offers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Direction {
    /// First to last.
    #[default]
    Forward,
    /// Last to first.
    Reverse,
    /// First to last, then back, the ends shown once a cycle.
    PingPong,
}

/// How many times a clip plays its cycle.
///
/// A closed set (ADR-0039 kind 6): for ever, once, or a number of times.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Repeat {
    /// For ever.
    #[default]
    Loop,
    /// Once, then the end frame is held.
    Once,
    /// This many times, then the end frame is held. A file's is at least 1.
    Times(u16),
}

/// A clip: frames, the order they are shown in, and how many times.
///
/// Data read from a file (ADR-0039 kind 5): build one in code with
/// [`AnimationClip::new`], then [`with_direction`](Self::with_direction)
/// and [`with_repeat`](Self::with_repeat). A field added later is
/// `#[serde(default)]`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct AnimationClip<F = ImageRect> {
    /// The frames. A file's clip has at least one.
    pub frames: Vec<ClipFrame<F>>,
    /// Their order: [`Direction::Forward`] when a file leaves it out.
    #[serde(default)]
    pub direction: Direction,
    /// How many times: [`Repeat::Loop`] when a file leaves it out.
    #[serde(default)]
    pub repeat: Repeat,
}

impl<F> AnimationClip<F> {
    /// The clip of `frames`, [`Forward`](Direction::Forward), in a
    /// [`Loop`](Repeat::Loop).
    #[must_use]
    pub const fn new(frames: Vec<ClipFrame<F>>) -> Self {
        Self {
            frames,
            direction: Direction::Forward,
            repeat: Repeat::Loop,
        }
    }

    /// This clip, in the order `direction`.
    #[must_use]
    pub fn with_direction(mut self, direction: Direction) -> Self {
        self.direction = direction;
        self
    }

    /// This clip, played as `repeat` says.
    #[must_use]
    pub fn with_repeat(mut self, repeat: Repeat) -> Self {
        self.repeat = repeat;
        self
    }

    /// How many frames one cycle shows: `n` forward or in reverse, `2n - 2`
    /// in ping-pong (one when `n` is 1), 0 with no frame.
    fn cycle_len(&self) -> usize {
        let n = self.frames.len();
        match self.direction {
            Direction::PingPong if n > 1 => 2 * n - 2,
            _ => n,
        }
    }

    /// The index in `frames` of the `k`th frame of a cycle
    /// (`k < cycle_len()`).
    fn order(&self, k: usize) -> usize {
        let n = self.frames.len();
        match self.direction {
            Direction::Forward => k,
            Direction::Reverse => n - 1 - k,
            Direction::PingPong if k < n => k,
            Direction::PingPong => 2 * n - 2 - k,
        }
    }

    /// The milliseconds one cycle lasts: one pass of its order (in
    /// ping-pong, the inner frames count twice). Saturates at `u64::MAX`.
    #[must_use]
    pub fn cycle_ms(&self) -> u64 {
        (0..self.cycle_len()).fold(0_u64, |sum, k| {
            sum.saturating_add(u64::from(self.frames[self.order(k)].ms))
        })
    }

    /// How long it plays before it holds its end frame: `None` for a
    /// [`Loop`](Repeat::Loop), one cycle for [`Once`](Repeat::Once), `n`
    /// cycles for [`Times(n)`](Repeat::Times). Saturates at `u64::MAX`.
    #[must_use]
    pub fn length_ms(&self) -> Option<u64> {
        match self.repeat {
            Repeat::Loop => None,
            Repeat::Once => Some(self.cycle_ms()),
            Repeat::Times(n) => Some(self.cycle_ms().saturating_mul(u64::from(n))),
        }
    }

    /// Whether it has ended `elapsed_ms` after it started: from
    /// [`length_ms`](Self::length_ms) on, never for a
    /// [`Loop`](Repeat::Loop).
    #[must_use]
    pub fn ended(&self, elapsed_ms: u64) -> bool {
        self.length_ms().is_some_and(|length| elapsed_ms >= length)
    }

    /// The index in `frames` of the frame shown `elapsed_ms` after the clip
    /// started, as the module's docs say; `None` only for a clip with no
    /// frame.
    #[must_use]
    pub fn index_at(&self, elapsed_ms: u64) -> Option<usize> {
        let n = self.frames.len();
        if n == 0 {
            return None;
        }
        let cycle = self.cycle_ms();
        if cycle == 0 {
            return Some(self.order(0));
        }
        if self.ended(elapsed_ms) {
            return Some(match self.direction {
                Direction::Forward => n - 1,
                Direction::Reverse | Direction::PingPong => 0,
            });
        }
        // `into < cycle`, the sum of the cycle's frames: one of them ends
        // after it.
        let into = elapsed_ms % cycle;
        let mut end = 0_u64;
        (0..self.cycle_len()).map(|k| self.order(k)).find(|&index| {
            end = end.saturating_add(u64::from(self.frames[index].ms));
            into < end
        })
    }
}

/// What `clip` shows `elapsed_ms` after it started ([`AnimationClip::index_at`]);
/// `None` only for a clip with no frame.
///
/// A game that steps in time keeps the step each thing's clip started at,
/// and passes [`shuyi_core::timer::ms_from_steps`]`(step - start_step)`:
/// the engine's one rule from steps to milliseconds. A turn game or a
/// screen passes the milliseconds since the clip started on the game's
/// clock, `shuyi_ui`'s `Ctx::clock_ms` (ADR-0198), and draws the
/// rectangle shown as a sprite's `src` through `shuyi_ui`'s
/// `From<ImageRect> for Rect`.
#[must_use]
pub fn frame_at<F>(clip: &AnimationClip<F>, elapsed_ms: u64) -> Option<&F> {
    let index = clip.index_at(elapsed_ms)?;
    clip.frames.get(index).map(|frame| &frame.show)
}

/// A picture and its clips by name: the asset kind (ADR-0019) of a set
/// file, read by [`AnimationSetRon`].
///
/// Data read from a file (ADR-0039 kind 5): build one in code with
/// [`AnimationSet::new`]. A field added later is `#[serde(default)]`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct AnimationSet {
    /// The picture's path from the set file's folder, as written
    /// (`water.png` beside it, `sheets/water.png` below it).
    pub image: String,
    /// The clips, by name. Each frame shows a rectangle of the picture.
    pub clips: BTreeMap<String, AnimationClip>,
}

impl AssetKind for AnimationSet {
    const NAME: &str = "animation set";
}

impl AnimationSet {
    /// The set of `clips` over the picture `image` (its path from the set
    /// file's folder).
    #[must_use]
    pub fn new(image: impl Into<String>, clips: BTreeMap<String, AnimationClip>) -> Self {
        Self {
            image: image.into(),
            clips,
        }
    }

    /// The clip named `name`, if the set has it.
    #[must_use]
    pub fn clip(&self, name: &str) -> Option<&AnimationClip> {
        self.clips.get(name)
    }

    /// The picture's path in the bundle, for a set file in the folder `dir`
    /// ([`AssetPath::dir`]: `"anim"` for `anim/water.ron`): what
    /// [`ImageTable::id`](crate::image::ImageTable::id) takes.
    #[must_use]
    pub fn image_path(&self, dir: &str) -> String {
        join(dir, &self.image)
    }
}

/// The animation set file (`animation-set`, `.ron`): an [`AnimationSet`]
/// in RON, checked against its picture, which the bundle must hold at
/// [`AnimationSet::image_path`]. Every problem is reported: a set with no
/// clip, a clip named `""`, with no frame, with a frame of 0 ms or played
/// `Times(0)`, an `image` that isn't a path inside the set's folder, and a
/// frame's rectangle empty or outside the picture.
///
/// It writes the RON a person writes, too ([`Encode`]).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AnimationSetRon;

impl TextFormat for AnimationSetRon {
    type Asset = AnimationSet;

    fn id(&self) -> &'static str {
        "animation-set"
    }

    fn read(
        &self,
        file: &AssetPath,
        text: &str,
        cx: &DecodeCx<'_>,
    ) -> Result<AnimationSet, Vec<ContentError>> {
        let set: AnimationSet = parse_ron(file.shown(), text).map_err(|e| vec![e])?;
        let on_file = |message: String| ContentError::new(file.shown(), message);
        let mut errors: Vec<ContentError> = clip_problems(&set).into_iter().map(on_file).collect();
        match image_problem(&set.image) {
            Some(problem) => errors.push(on_file(problem)),
            None => match picture(&set.image_path(file.dir()), cx) {
                Ok(info) => errors.extend(rect_problems(&set, info).into_iter().map(on_file)),
                Err(e) => errors.push(e),
            },
        }
        if errors.is_empty() {
            Ok(set)
        } else {
            Err(errors)
        }
    }
}

impl Encode for AnimationSetRon {
    fn encode(&self, asset: &AnimationSet) -> Vec<u8> {
        to_string_pretty(asset, pretty_config())
            .unwrap_or_default()
            .into_bytes()
    }
}

/// The problems of the set's clips, each naming its clip.
fn clip_problems(set: &AnimationSet) -> Vec<String> {
    if set.clips.is_empty() {
        return vec!["no clip: a set has at least one".to_owned()];
    }
    let mut problems = Vec::new();
    for (name, clip) in &set.clips {
        if name.is_empty() {
            problems.push("a clip is named \"\": name it".to_owned());
        }
        if clip.frames.is_empty() {
            problems.push(format!("clip {name:?}: no frame"));
        }
        for (i, frame) in clip.frames.iter().enumerate() {
            if frame.ms == 0 {
                problems.push(format!(
                    "clip {name:?}: frame {i} lasts 0 milliseconds; a frame lasts at least 1"
                ));
            }
        }
        if clip.repeat == Repeat::Times(0) {
            problems.push(format!(
                "clip {name:?}: Times(0) never plays; repeat at least once"
            ));
        }
    }
    problems
}

/// What is wrong with `image` as a path from the set's folder, if anything.
fn image_problem(image: &str) -> Option<String> {
    if image.is_empty() {
        Some("image is empty: name the picture, from the set's folder".to_owned())
    } else if image.starts_with('/') {
        Some(format!(
            "image {image:?} starts with /: name it from the set's folder"
        ))
    } else if image.split('/').any(|part| part == "..") {
        Some(format!(
            "image {image:?} leaves the set's folder: name a picture inside it"
        ))
    } else {
        None
    }
}

/// The size of the picture at `path` in `cx`'s bundle, or the error on the
/// picture: missing, or not a picture.
fn picture(path: &str, cx: &DecodeCx<'_>) -> Result<ImageInfo, ContentError> {
    let bytes = cx
        .bytes(path)
        .ok_or_else(|| ContentError::new(cx.shown(path), format::NOT_FOUND))?;
    read_info(&bytes).map_err(|message| ContentError::new(cx.shown(path), message))
}

/// The problems of the frames' rectangles in a picture of size `info`,
/// each naming its clip and frame.
fn rect_problems(set: &AnimationSet, info: ImageInfo) -> Vec<String> {
    let mut problems = Vec::new();
    for (name, clip) in &set.clips {
        for (i, frame) in clip.frames.iter().enumerate() {
            let r = frame.show;
            if r.w == 0 || r.h == 0 {
                problems.push(format!(
                    "clip {name:?}: frame {i} is empty ({} × {} pixels)",
                    r.w, r.h
                ));
            } else if u64::from(r.x) + u64::from(r.w) > u64::from(info.width)
                || u64::from(r.y) + u64::from(r.h) > u64::from(info.height)
            {
                problems.push(format!(
                    "clip {name:?}: frame {i} ({} × {} pixels at {}, {}) lies outside the \
                     picture's {} × {}",
                    r.w, r.h, r.x, r.y, info.width, info.height
                ));
            }
        }
    }
    problems
}

#[cfg(test)]
mod tests;
