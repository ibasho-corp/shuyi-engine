//! How units move on a grid map: a unit that can still
//! act steps on the spot, and a moving unit glides from tile to tile along
//! its path, its legs going, turned the way it walks. Every timing is
//! here.
//!
//! All of it is a look: the rules, the camera and the
//! sounds go by the tile a walk is on, which changes at each tile's edge.
//! How fast a walk goes is the look's too: each skin's setting
//! ([`GridSkin::walk`](super::GridSkin::walk)).
//!
//! Which frame shows is the engine's own timing ([`idle_frame`], [`gait`]),
//! or a game's as data: [`UnitClips`], a clip for standing and one for
//! walking, read from a file of the game's (`shuyi_assets::ron::Ron`).

use serde::{Deserialize, Serialize};
use shuyi_assets::anim::{AnimationClip, ClipFrame, frame_at};
use shuyi_core::Pos;

#[cfg(not(feature = "std"))]
use crate::float::Float;

/// Which way a unit is turned. A look only: never a rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Facing {
    /// Towards the camera: every unit that isn't walking.
    #[default]
    Down,
    /// To the left.
    Left,
    /// To the right.
    Right,
    /// Away from the camera.
    Up,
}

impl Facing {
    /// Its name in text for tests: `down`, `left`, `right` or `up`.
    pub const fn name(self) -> &'static str {
        match self {
            Facing::Down => "down",
            Facing::Left => "left",
            Facing::Right => "right",
            Facing::Up => "up",
        }
    }
}

/// The walking frame of a unit standing with its feet together.
pub const STANDING_FRAME: u8 = 1;

/// How long each frame of a unit stepping on the spot shows, in
/// milliseconds. *Tunable.*
pub const IDLE_STEP_MS: u64 = 250;

/// The frames of a unit stepping on the spot, one per [`IDLE_STEP_MS`]:
/// standing, one foot, standing, the other foot. It starts on the standing
/// frame.
pub const IDLE_FRAMES: [u8; 4] = [STANDING_FRAME, 2, STANDING_FRAME, 0];

/// How long each frame of a walking unit shows, in seconds. *Tunable.*
pub const WALK_FRAME_S: f32 = 0.1;

/// The frames of a walking unit, one per [`WALK_FRAME_S`]: one foot,
/// standing, the other foot, standing. It starts with a foot forward.
pub const WALK_FRAMES: [u8; 4] = [0, STANDING_FRAME, 2, STANDING_FRAME];

/// The frame of a unit stepping on the spot at `clock_ms` on the screen's
/// animation clock. Every such unit steps together.
pub fn idle_frame(clock_ms: u64) -> u8 {
    let step = usize::try_from((clock_ms / IDLE_STEP_MS) % 4).unwrap_or(0);
    IDLE_FRAMES.get(step).copied().unwrap_or(STANDING_FRAME)
}

/// How many steps of a path of `len` tiles a walk has taken once it has
/// gone `tiles` tiles: a step is taken as its tile is reached (at most all
/// of them; none for a negative or NaN distance).
pub fn steps(len: usize, tiles: f32) -> usize {
    let all = len.saturating_sub(1);
    (1..=u16::try_from(all).unwrap_or(u16::MAX))
        .take_while(|&k| f32::from(k) <= tiles)
        .count()
}

/// The tile of `path` a walk is on once it has gone `tiles` tiles: the one
/// [`steps`] steps along it, so a negative or NaN distance is its first
/// tile. `None` for no path.
pub fn tile_at(path: &[Pos], tiles: f32) -> Option<Pos> {
    path.get(steps(path.len(), tiles)).copied()
}

/// Whether a walk of `len` tiles (its start among them) that has gone
/// `tiles` tiles is on its last one; a negative or NaN distance counts as
/// none, as [`steps`] has it. A path of one tile or none has arrived.
pub fn arrived(len: usize, tiles: f32) -> bool {
    steps(len, tiles) + 1 >= len
}

/// How many tiles a walk of `len` tiles entered going from `from_tiles` to
/// `to_tiles` tiles, such as in one frame, for a sound on each: the
/// [`steps`] between them, 0 if it went back. A negative or NaN distance
/// counts as none.
pub fn entered(len: usize, from_tiles: f32, to_tiles: f32) -> usize {
    steps(len, to_tiles).saturating_sub(steps(len, from_tiles))
}

/// How a unit between two tiles of its walk looks.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Gait {
    /// The way it walks.
    pub facing: Facing,
    /// Its walking frame.
    pub frame: u8,
    /// How far it is from the tile it left towards the next, in tiles
    /// across and down.
    pub offset: (f32, f32),
}

/// The way a step from `from` to `to` goes: left or right if it goes
/// across at all, else up or down.
pub fn facing(from: Pos, to: Pos) -> Facing {
    if to.x > from.x {
        Facing::Right
    } else if to.x < from.x {
        Facing::Left
    } else if to.y < from.y {
        Facing::Up
    } else {
        Facing::Down
    }
}

/// The look of a unit that has walked `tiles` tiles along `path` (its
/// start first) at `pace` tiles per second, beside the tile [`steps`] puts
/// it on; `None` once it has arrived (or has nowhere to go): it then
/// stands, facing the camera.
pub fn gait(path: &[Pos], tiles: f32, pace: f32) -> Option<Gait> {
    walking(path, tiles, |tiles| {
        let len = u64::try_from(WALK_FRAMES.len()).unwrap_or(1);
        let shown = shown(tiles, pace, WALK_FRAME_S) % len;
        WALK_FRAMES[usize::try_from(shown).unwrap_or(0)]
    })
}

/// A unit's frames as data: the clip it plays standing and the one it
/// plays walking, each of frame numbers of its sheet. A game reads it from
/// a file of its own (`shuyi_assets::ron::Ron`); a clip the file leaves
/// out is the default's.
///
/// Data read from a file (ADR-0039 kind 5): build one with
/// [`Default`], then [`with_idle`](Self::with_idle) and
/// [`with_walk`](Self::with_walk). A field added later is
/// `#[serde(default)]`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
#[non_exhaustive]
pub struct UnitClips {
    /// Standing, on the screen's clock: every unit plays it together.
    pub idle: AnimationClip<u8>,
    /// Walking, by how far the walk has gone.
    pub walk: AnimationClip<u8>,
}

/// [`WALK_FRAME_S`] in milliseconds.
const WALK_FRAME_MS: u32 = 100;

impl Default for UnitClips {
    /// The engine's own timing: [`IDLE_FRAMES`] at [`IDLE_STEP_MS`] each,
    /// and [`WALK_FRAMES`] at [`WALK_FRAME_S`] each, both forward in a
    /// loop. Its frames are what [`idle_frame`] and [`gait`] give.
    fn default() -> Self {
        let clip = |frames: [u8; 4], ms: u32| {
            AnimationClip::new(frames.map(|show| ClipFrame { show, ms }).to_vec())
        };
        Self {
            idle: clip(IDLE_FRAMES, u32::try_from(IDLE_STEP_MS).unwrap_or(u32::MAX)),
            walk: clip(WALK_FRAMES, WALK_FRAME_MS),
        }
    }
}

impl UnitClips {
    /// These clips, standing as `idle` says.
    #[must_use]
    pub fn with_idle(mut self, idle: AnimationClip<u8>) -> Self {
        self.idle = idle;
        self
    }

    /// These clips, walking as `walk` says.
    #[must_use]
    pub fn with_walk(mut self, walk: AnimationClip<u8>) -> Self {
        self.walk = walk;
        self
    }

    /// The frame of a unit standing at `clock_ms` on the screen's
    /// animation clock: the idle clip's then, or [`STANDING_FRAME`] for a
    /// clip with no frame.
    #[must_use]
    pub fn idle_frame(&self, clock_ms: u64) -> u8 {
        frame_at(&self.idle, clock_ms)
            .copied()
            .unwrap_or(STANDING_FRAME)
    }

    /// As [`gait`], with the frame from the walk clip ([`STANDING_FRAME`]
    /// for a clip with no frame). When each of its frames lasts the same
    /// time, the frames shown are counted as [`gait`] counts them, so the
    /// legs keep that time at any pace; otherwise the clip plays on the
    /// walk's own time, `tiles / pace` seconds (none at a pace that isn't
    /// a positive number).
    #[must_use]
    pub fn gait(&self, path: &[Pos], tiles: f32, pace: f32) -> Option<Gait> {
        walking(path, tiles, |tiles| {
            let t = match even_ms(&self.walk) {
                Some(ms) => {
                    let frame_s = f32::from(ms) / 1000.0;
                    shown(tiles, pace, frame_s).saturating_mul(u64::from(ms))
                }
                None if pace.is_finite() && pace > 0.0 => floor(tiles / pace * 1000.0),
                None => 0,
            };
            frame_at(&self.walk, t).copied().unwrap_or(STANDING_FRAME)
        })
    }
}

/// The time every frame of `clip` lasts, if they all last the same and it
/// fits a `u16`; `None` for a clip with no frame.
fn even_ms(clip: &AnimationClip<u8>) -> Option<u16> {
    let ms = clip.frames.first()?.ms;
    let even = clip.frames.iter().all(|frame| frame.ms == ms);
    even.then(|| u16::try_from(ms).ok()).flatten()
}

/// The look of a unit `tiles` tiles along `path`, as [`gait`] says, its
/// frame `frame` of the distance (0 for a negative or non-finite one).
fn walking(path: &[Pos], tiles: f32, frame: impl FnOnce(f32) -> u8) -> Option<Gait> {
    let taken = steps(path.len(), tiles);
    let (from, to) = (*path.get(taken)?, *path.get(taken + 1)?);
    let tiles = if tiles.is_finite() {
        tiles.max(0.0)
    } else {
        0.0
    };
    // `taken` is at most `tiles`, and small: exact in f32.
    let part = (tiles - f32::from(u16::try_from(taken).unwrap_or(u16::MAX))).clamp(0.0, 1.0);
    let toward = |a: i32, b: i32| match b.cmp(&a) {
        core::cmp::Ordering::Less => -part,
        core::cmp::Ordering::Equal => 0.0,
        core::cmp::Ordering::Greater => part,
    };
    Some(Gait {
        facing: facing(from, to),
        frame: frame(tiles),
        offset: (toward(from.x, to.x), toward(from.y, to.y)),
    })
}

/// Whole frames of `frame_s` seconds shown while a unit walks `tiles`
/// tiles (a clean distance) at `pace` tiles per second.
fn shown(tiles: f32, pace: f32, frame_s: f32) -> u64 {
    floor(tiles * frames_per_tile(pace, frame_s))
}

/// `x` rounded down to a whole number: 0 below 0 or for NaN, `u64::MAX`
/// past it.
fn floor(x: f32) -> u64 {
    // Rust's cast from a float saturates, and is 0 for NaN: what is
    // wanted here.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let whole = x.floor() as u64;
    whole
}

/// How many frames of `frame_s` seconds show while a unit crosses a tile
/// at `pace` tiles per second (none at a pace of zero or one that isn't a
/// number).
fn frames_per_tile(pace: f32, frame_s: f32) -> f32 {
    let per_tile = 1.0 / (pace * frame_s);
    if per_tile.is_finite() { per_tile } else { 0.0 }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    use crate::prelude::*;

    fn p(x: i32, y: i32) -> Pos {
        Pos::new(x, y)
    }

    /// A pace of 5 tiles a second: two walking frames a tile.
    const PACE: f32 = 5.0;

    #[test]
    fn a_facing_has_a_name_and_a_unit_stands_on_frame_1() {
        let names = [
            (Facing::Down, "down"),
            (Facing::Left, "left"),
            (Facing::Right, "right"),
            (Facing::Up, "up"),
        ];
        for (facing, name) in names {
            assert_eq!(facing.name(), name);
        }
        assert_eq!((Facing::default(), STANDING_FRAME), (Facing::Down, 1));
    }

    #[test]
    fn a_unit_steps_on_the_spot_every_quarter_second() {
        // Standing, a foot, standing, the other foot, and again.
        let frames: Vec<u8> = (0..9).map(|k| idle_frame(k * 250)).collect();
        assert_eq!(frames, [1, 2, 1, 0, 1, 2, 1, 0, 1]);
        assert_eq!(idle_frame(249), 1);
        assert_eq!(idle_frame(250), 2);
        assert_eq!(idle_frame(499), 2);
        assert_eq!(idle_frame(999), 0);
        assert!(idle_frame(u64::MAX) <= 2);
        assert_eq!(IDLE_STEP_MS, 250);
    }

    #[test]
    fn a_step_is_taken_as_its_tile_is_reached() {
        assert_eq!(steps(4, 0.0), 0);
        assert_eq!(steps(4, 0.99), 0);
        assert_eq!(steps(4, 1.0), 1);
        assert_eq!(steps(4, 2.5), 2);
        assert_eq!(steps(4, 3.0), 3);
        assert_eq!(steps(4, 99.0), 3);
        assert_eq!(steps(4, -1.0), 0);
        assert_eq!(steps(4, f32::NAN), 0);
        assert_eq!(steps(1, 5.0), 0);
        assert_eq!(steps(0, 5.0), 0);
    }

    #[test]
    fn a_walk_changes_frame_every_100_ms_at_any_pace() {
        assert!((WALK_FRAME_S - 0.1).abs() < 1e-6);
        let path = [p(1, 1), p(2, 1), p(3, 1)];
        // Two frames a tile: a foot, standing; the other foot, standing.
        let frame = |tiles| gait(&path, tiles, PACE).map(|g| g.frame);
        assert_eq!(frame(0.0), Some(0));
        assert_eq!(frame(0.25), Some(0));
        assert_eq!(frame(0.5), Some(1));
        assert_eq!(frame(0.75), Some(1));
        assert_eq!(frame(1.0), Some(2));
        assert_eq!(frame(1.5), Some(1));
        assert_eq!(frame(2.0), None);
        // The legs keep their time at any pace: at 10 tiles a second a
        // frame lasts a whole tile; at 2.5, a quarter of one.
        let at = |tiles, pace| gait(&path, tiles, pace).map(|g| g.frame);
        assert_eq!(
            (at(0.9, 10.0), at(1.0, 10.0), at(1.9, 10.0)),
            (Some(0), Some(1), Some(1))
        );
        assert_eq!(
            (at(0.2, 2.5), at(0.25, 2.5), at(0.5, 2.5)),
            (Some(0), Some(1), Some(2))
        );
        // A pace that isn't a positive number: the first frame.
        for bad in [0.0, -3.0, f32::NAN, f32::INFINITY] {
            assert_eq!(at(1.5, bad), Some(0), "{bad}");
        }
        let path: Vec<Pos> = (0..6).map(|x| p(x, 0)).collect();
        assert_eq!(gait(&path, 2.25, PACE).map(|g| g.frame), Some(0));
        assert_eq!(gait(&path, 4.75, PACE).map(|g| g.frame), Some(1));
    }

    #[test]
    fn a_walker_faces_the_way_it_goes_and_glides_to_the_next_tile() {
        // Right, up, left, down.
        let path = [p(1, 1), p(2, 1), p(2, 0), p(1, 0), p(1, 1)];
        let at = |tiles| gait(&path, tiles, PACE).map(|g| (g.facing, g.offset));
        assert_eq!(at(0.0), Some((Facing::Right, (0.0, 0.0))));
        assert_eq!(at(0.25), Some((Facing::Right, (0.25, 0.0))));
        assert_eq!(at(0.75), Some((Facing::Right, (0.75, 0.0))));
        assert_eq!(at(1.0), Some((Facing::Up, (0.0, 0.0))));
        assert_eq!(at(1.5), Some((Facing::Up, (0.0, -0.5))));
        assert_eq!(at(2.5), Some((Facing::Left, (-0.5, 0.0))));
        assert_eq!(at(3.25), Some((Facing::Down, (0.0, 0.25))));
        // Arrived, or nowhere to go: it stands.
        assert_eq!(at(4.0), None);
        assert_eq!(at(99.0), None);
        assert_eq!(gait(&[p(1, 1)], 0.5, PACE), None);
        assert_eq!(gait(&[], 0.5, PACE), None);
        // A bad distance counts as none walked.
        assert_eq!(at(-3.0), at(0.0));
        assert_eq!(at(f32::NAN), at(0.0));
        assert_eq!(at(f32::NEG_INFINITY), at(0.0));
        assert_eq!(at(f32::INFINITY), None);
        // A step that isn't to a neighbour still goes one way, a tile at
        // most.
        assert_eq!(facing(p(0, 0), p(3, -3)), Facing::Right);
        assert_eq!(facing(p(0, 0), p(-3, 3)), Facing::Left);
        assert_eq!(facing(p(0, 0), p(0, 0)), Facing::Down);
        assert_eq!(facing(p(0, 0), p(0, 1)), Facing::Down);
        let far = gait(&[p(0, 0), p(5, -5)], 0.5, PACE).unwrap();
        assert_eq!(far.offset, (0.5, -0.5));
    }

    prop_compose! {
        /// A path of up to 12 tiles, each next to the one before.
        fn any_path()(
            start in (-20..20i32, -20..20i32),
            turns in prop::collection::vec(0u8..4, 0..12),
        ) -> Vec<Pos> {
            let mut path = vec![p(start.0, start.1)];
            let mut at = (start.0, start.1);
            for turn in turns {
                let (dx, dy) = [(1, 0), (-1, 0), (0, 1), (0, -1)][usize::from(turn)];
                at = (at.0 + dx, at.1 + dy);
                path.push(p(at.0, at.1));
            }
            path
        }
    }

    /// The clip of `frames`, each `(frame, ms)`, forward in a loop.
    fn clip(frames: &[(u8, u32)]) -> AnimationClip<u8> {
        AnimationClip::new(
            frames
                .iter()
                .map(|&(show, ms)| ClipFrame { show, ms })
                .collect(),
        )
    }

    #[test]
    fn the_default_clips_stand_and_walk_as_the_engines_timing() {
        let clips = UnitClips::default();
        assert_eq!(u64::from(WALK_FRAME_MS), 100);
        assert!((WALK_FRAME_S * 1000.0 - 100.0).abs() < 1e-4);
        for clock in 0..=10_000 {
            assert_eq!(clips.idle_frame(clock), idle_frame(clock), "{clock}");
        }
        assert_eq!(clips.idle_frame(u64::MAX), idle_frame(u64::MAX));
    }

    #[test]
    fn a_walk_clip_of_uneven_frames_plays_on_the_walks_time() {
        // Frame 0 for 100 ms, then frame 2 for 300: a 400 ms cycle.
        let clips = UnitClips::default().with_walk(clip(&[(0, 100), (2, 300)]));
        let path: Vec<Pos> = (0..4).map(|x| p(x, 0)).collect();
        let frame = |tiles| clips.gait(&path, tiles, PACE).map(|g| g.frame);
        // At 5 tiles a second: 50 ms, 200 ms and 450 ms into the walk.
        assert_eq!(frame(0.25), Some(0));
        assert_eq!(frame(1.0), Some(2));
        assert_eq!(frame(2.25), Some(0));
        // The rest of the look is the engine's.
        let walked = clips.gait(&path, 1.5, PACE).map(|g| (g.facing, g.offset));
        let engine = gait(&path, 1.5, PACE).map(|g| (g.facing, g.offset));
        assert_eq!(walked, engine);
        assert_eq!(clips.gait(&path, 3.0, PACE), None);
        // A bad distance or pace: the clip's start.
        for (tiles, pace) in [(-1.0, PACE), (f32::NAN, PACE), (1.5, 0.0), (1.5, f32::NAN)] {
            assert_eq!(clips.gait(&path, tiles, pace).map(|g| g.frame), Some(0));
        }
        // At 2.5 tiles a second, 0.2 tiles is 80 ms into the walk.
        assert_eq!(clips.gait(&path, 0.2, 2.5).map(|g| g.frame), Some(0));
        // At a pace of 0 the walk has no time: the clip's start, not
        // wherever the longest time would land (115 ms into this one).
        let short = UnitClips::default().with_walk(clip(&[(0, 100), (2, 150)]));
        assert_eq!(short.gait(&path, 1.5, 0.0).map(|g| g.frame), Some(0));
        // A frame too long for the even count takes the walk's time too.
        let slow = UnitClips::default().with_walk(clip(&[(2, 70_000), (0, 70_000)]));
        assert_eq!(slow.gait(&path, 2.5, PACE).map(|g| g.frame), Some(2));
    }

    #[test]
    fn an_even_walk_clip_keeps_its_time_at_any_pace() {
        // Three frames of 200 ms: at 2.5 tiles a second, two a tile.
        let clips = UnitClips::default().with_walk(clip(&[(2, 200), (1, 200), (0, 200)]));
        let path: Vec<Pos> = (0..4).map(|x| p(x, 0)).collect();
        let frame = |tiles| clips.gait(&path, tiles, 2.5).map(|g| g.frame);
        assert_eq!(
            [0.0, 0.49, 0.5, 1.0, 1.5, 2.0].map(frame),
            [2, 2, 1, 0, 2, 1].map(Some)
        );
        // Frames counted as `gait` counts them, not the walk's time: at 2.7
        // tiles and 9 tiles a second the count rounds to 2 frames shown,
        // the time to 300 ms (a third frame).
        let even = UnitClips::default().gait(&path, 2.7, 9.0);
        assert_eq!(gait(&path, 2.7, 9.0).map(|g| g.frame), Some(2));
        assert_eq!(even.map(|g| g.frame), Some(2));
    }

    #[test]
    fn an_empty_clip_stands() {
        let clips = UnitClips::default()
            .with_idle(clip(&[]))
            .with_walk(clip(&[]));
        assert_eq!(clips.idle_frame(1234), STANDING_FRAME);
        let path = [p(0, 0), p(1, 0)];
        assert_eq!(
            clips.gait(&path, 0.5, PACE).map(|g| g.frame),
            Some(STANDING_FRAME)
        );
        // Every frame 0 ms: the clip's first.
        let still = UnitClips::default().with_walk(clip(&[(2, 0), (0, 0)]));
        assert_eq!(still.gait(&path, 0.5, PACE).map(|g| g.frame), Some(2));
    }

    #[test]
    fn a_file_that_leaves_a_clip_out_gets_the_defaults() {
        let text = "(idle: (frames: [(show: 1, ms: 500), (show: 0, ms: 500)]))";
        let read: UnitClips = ron::from_str(text).unwrap_or_else(|e| panic!("{e}"));
        let idle = clip(&[(1, 500), (0, 500)]);
        assert_eq!(read, UnitClips::default().with_idle(idle));
        assert_eq!(read.walk, UnitClips::default().walk);
        let none: UnitClips = ron::from_str("()").unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(none, UnitClips::default());
        assert!(ron::from_str::<UnitClips>("(run: ())").is_err());
    }

    /// A pace, now and then one that isn't a positive number.
    fn any_pace() -> impl Strategy<Value = f32> {
        prop_oneof![
            8 => 0.1f32..20.0,
            1 => Just(0.0f32),
            1 => Just(-2.0f32),
            1 => Just(f32::NAN),
            1 => Just(f32::INFINITY),
        ]
    }

    proptest! {
        /// The default clips walk as the engine's timing does, on any path,
        /// at any distance and pace.
        #[test]
        fn the_default_walk_clip_gives_what_gait_gives(
            path in any_path(),
            tiles in prop_oneof![9 => -2.0f32..16.0, 1 => Just(f32::NAN)],
            pace in any_pace(),
        ) {
            let clips = UnitClips::default();
            prop_assert_eq!(clips.gait(&path, tiles, pace), gait(&path, tiles, pace));
        }

        /// For any path, at any moment of the walk, the unit is shown
        /// within one tile of the path tile it is on, towards the next
        /// one and never past it, with a frame its sheet has; once the
        /// walk is over it is on the path's last tile with no offset.
        #[test]
        fn a_walker_stays_within_a_tile_of_its_path_and_ends_on_its_last_tile(
            path in any_path(),
            tiles in -2.0f32..16.0,
        ) {
            let taken = steps(path.len(), tiles);
            prop_assert!(taken < path.len());
            let on = path[taken];
            if let Some(g) = gait(&path, tiles, PACE) {
                let next = path[taken + 1];
                let (dx, dy) = g.offset;
                prop_assert!((0.0..1.0).contains(&dx.abs().max(dy.abs())), "{:?}", g);
                // Towards the next tile, along one axis.
                prop_assert!(dx == 0.0 || dy == 0.0, "{:?}", g);
                prop_assert!(dx * f32::from(i16::try_from(next.x - on.x).unwrap_or(0)) >= 0.0);
                prop_assert!(dy * f32::from(i16::try_from(next.y - on.y).unwrap_or(0)) >= 0.0);
                prop_assert_eq!(g.facing, facing(on, next));
                prop_assert!(g.frame <= 2);
            } else {
                prop_assert_eq!(Some(&on), path.last());
            }
            // Long enough, and it has arrived.
            let end = f32::from(u8::try_from(path.len()).unwrap_or(u8::MAX));
            prop_assert_eq!(gait(&path, end, PACE), None);
            prop_assert_eq!(path.get(steps(path.len(), end)), path.last());
        }

        /// The progress helpers say what `steps` says, for any path and
        /// distance, NaN and negative ones too.
        #[test]
        fn walk_progress_is_as_steps_has_it(
            path in prop_oneof![9 => any_path(), 1 => Just(Vec::new())],
            a in prop_oneof![9 => -2.0f32..16.0, 1 => Just(f32::NAN)],
            b in prop_oneof![9 => -2.0f32..16.0, 1 => Just(f32::NAN)],
        ) {
            let len = path.len();
            prop_assert_eq!(tile_at(&path, a), path.get(steps(len, a)).copied());
            prop_assert_eq!(arrived(len, a), steps(len, a) + 1 >= len);
            let between = steps(len, b).saturating_sub(steps(len, a));
            prop_assert_eq!(entered(len, a, b), between);
            if a > b {
                prop_assert_eq!(entered(len, a, b), 0);
            }
        }
    }

    #[test]
    fn a_walk_is_followed_to_its_end() {
        let path = [p(0, 0), p(1, 0), p(2, 0)];
        assert_eq!(tile_at(&path, 0.9), Some(p(0, 0)));
        assert_eq!(tile_at(&path, 1.0), Some(p(1, 0)));
        assert_eq!(tile_at(&[], 1.0), None);
        assert!(!arrived(3, 1.9) && arrived(3, 2.0));
        assert!(arrived(1, 0.0) && arrived(0, 0.0));
        assert_eq!(entered(3, 0.5, 9.0), 2);
        assert_eq!(entered(3, 9.0, 0.5), 0);
        assert_eq!(entered(3, f32::NAN, 1.5), 1);
    }
}
