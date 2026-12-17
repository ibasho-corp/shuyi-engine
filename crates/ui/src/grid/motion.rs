//! Moving tiles: which still pictures of a tileset play a clip
//! ([`AnimationClip`]) instead, on the screen's animation clock
//! ([`MapScene::clock_ms`](super::MapScene::clock_ms)).
//!
//! A [`TileMotion`] maps a still picture's rectangle to a clip and its
//! [`TilePhase`]: whether every tile showing that picture shows the same
//! frame, or each starts its clip at an offset of its own (the same on
//! every run). The sprite skin takes one
//! ([`SpriteSkin::with_motion`](super::SpriteSkin::with_motion)) and passes
//! every rectangle of its ground through [`TileMotion::picture`], so the
//! tileset ([`TerrainTiles`](shuyi_assets::tileset::TerrainTiles)) keeps
//! its still pictures and gains no field.
//!
//! Moving water is a set file of clips whose first frames are the still
//! pictures ([`AnimationSet`], `anim/water.ron`), and one call:
//!
//! ```
//! use shuyi_assets::anim::{AnimationClip, AnimationSet, ClipFrame};
//! use shuyi_assets::image::{ImageInfo, ImageRect, ImageTable};
//! use shuyi_core::Pos;
//! use shuyi_ui::grid::{TileMotion, TilePhase};
//!
//! let cell = |x| ImageRect { x, y: 0, w: 16, h: 16 };
//! let frames = vec![
//!     ClipFrame { show: cell(0), ms: 250 },
//!     ClipFrame { show: cell(16), ms: 250 },
//! ];
//! let set = AnimationSet::new(
//!     "water.png",
//!     [("waves".to_owned(), AnimationClip::new(frames))].into(),
//! );
//! let images = ImageTable::new([("anim/water.png", ImageInfo::new(32, 16))].into());
//! let water = images.id("anim/water.png").unwrap();
//! let motion = TileMotion::from_set(&set, "anim", water, TilePhase::Together).unwrap();
//! // The still picture is the clip's first frame, and moves on.
//! assert_eq!(motion.picture(cell(0), Pos::new(3, 4), 0), cell(0));
//! assert_eq!(motion.picture(cell(0), Pos::new(3, 4), 250), cell(16));
//! // A picture with no clip stays still.
//! assert_eq!(motion.picture(cell(16), Pos::new(3, 4), 250), cell(16));
//! ```

use crate::prelude::*;
use alloc::collections::BTreeMap;

use shuyi_assets::anim::{AnimationClip, AnimationSet, frame_at};
use shuyi_assets::image::{ImageId, ImageRect};
use shuyi_core::Pos;

/// Whether the tiles showing one moving picture move in step.
///
/// Its own set of ways (ADR-0039 kind 6), which may grow: a wave across
/// the map, say.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum TilePhase {
    /// Every tile shows the same frame at once.
    #[default]
    Together,
    /// Each tile starts the clip at an offset of its own, found from its
    /// map position: the same on every run and every platform, and kept
    /// when the view pans.
    ByTile,
}

/// Still pictures that play a clip instead, each with its [`TilePhase`]
/// ([module docs](self)).
///
/// Built only through its functions (ADR-0039 kind 8): [`TileMotion::new`],
/// [`insert`](Self::insert) and [`from_set`](Self::from_set).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TileMotion {
    /// The clip and phase of each still picture that moves.
    clips: BTreeMap<ImageRect, (AnimationClip, TilePhase)>,
}

impl TileMotion {
    /// No picture moves.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            clips: BTreeMap::new(),
        }
    }

    /// Whether no picture moves.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.clips.is_empty()
    }

    /// The still picture `still` plays `clip` instead, in `phase`. A later
    /// insert for the same rectangle wins. A clip with no frame leaves the
    /// picture still.
    pub fn insert(&mut self, still: ImageRect, clip: AnimationClip, phase: TilePhase) {
        self.clips.insert(still, (clip, phase));
    }

    /// Each clip of `set` moves the picture that is its first frame, as
    /// written, in `phase`. `dir` is the set file's folder
    /// ([`AssetPath::dir`](shuyi_assets::format::AssetPath::dir): `"anim"`
    /// for `anim/water.ron`), from which the set names its picture, and
    /// `image` the picture the tiles are in.
    ///
    /// # Errors
    ///
    /// Every problem, each naming what it is about, joined by lines: a set
    /// whose picture isn't `image` (its frames would be rectangles of
    /// another picture), a clip with no frame, and two clips with the same
    /// first frame.
    pub fn from_set(
        set: &AnimationSet,
        dir: &str,
        image: ImageId,
        phase: TilePhase,
    ) -> Result<Self, String> {
        let mut problems = Vec::new();
        let path = set.image_path(dir);
        if path != image.path() {
            problems.push(format!(
                "the set's picture is {path:?}, not the tiles' {:?}",
                image.path()
            ));
        }
        let mut motion = Self::new();
        let mut first: BTreeMap<ImageRect, &str> = BTreeMap::new();
        for (name, clip) in &set.clips {
            let Some(still) = clip.frames.first().map(|f| f.show) else {
                problems.push(format!("clip {name:?}: no frame"));
                continue;
            };
            if let Some(other) = first.insert(still, name) {
                problems.push(format!(
                    "clips {other:?} and {name:?} start on the same frame \
                     ({} × {} pixels at {}, {}): which moves it?",
                    still.w, still.h, still.x, still.y
                ));
            }
            motion.insert(still, clip.clone(), phase);
        }
        if problems.is_empty() {
            Ok(motion)
        } else {
            Err(problems.join("\n"))
        }
    }

    /// The picture shown for `still` on the map tile `at` at `clock_ms` on
    /// the screen's clock: `still` when it has no clip (or an empty one);
    /// otherwise the clip's frame at `clock_ms`, plus, in
    /// [`TilePhase::ByTile`], the tile's own offset (less than one cycle).
    #[must_use]
    pub fn picture(&self, still: ImageRect, at: Pos, clock_ms: u64) -> ImageRect {
        let Some((clip, phase)) = self.clips.get(&still) else {
            return still;
        };
        let t = match phase {
            TilePhase::Together => clock_ms,
            TilePhase::ByTile => clock_ms.saturating_add(offset(clip, at)),
        };
        frame_at(clip, t).copied().unwrap_or(still)
    }
}

/// How far into `clip` the tile `at` starts it, in [`TilePhase::ByTile`]:
/// its position's hash ([`shuyi_core::state_hash`], the same on every
/// platform) modulo the clip's cycle; 0 for a cycle of 0 ms.
fn offset(clip: &AnimationClip, at: Pos) -> u64 {
    // A `Pos` always hashes; an error would count as 0.
    let hash = shuyi_core::state_hash(&at).map_or(0, |h| h.0);
    hash.checked_rem(clip.cycle_ms()).unwrap_or(0)
}

#[cfg(test)]
mod tests;
