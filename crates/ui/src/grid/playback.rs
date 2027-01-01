//! Showing a move a computer side made ([`MovePlayback`]): the camera
//! slides to the piece, the screen marks it for a moment, then it walks its
//! path a tile at a time, and all of it plays faster while the player holds
//! a key.
//!
//! The rules have applied the move already. The playback is a pure function
//! of a path, the camera's two origins, a [`MovePacing`] and its own clock:
//! it holds no units. The screen draws its pieces itself, the moving one at
//! [`tile`](MovePlayback::tile) with [`gait`](MovePlayback::gait), and owns
//! its camera: it copies [`camera`](MovePlayback::camera) until the walk
//! starts, then follows the walker
//! ([`Camera::follow`](super::Camera::follow)). What comes after the move
//! (an attack, say) is the screen's too, once
//! [`done`](MovePlayback::done).
//!
//! ```
//! use shuyi_core::Pos;
//! use shuyi_ui::grid::{MovePacing, MovePlayback, WalkSpeeds};
//!
//! let path: Vec<Pos> = (1..=4).map(|x| Pos::new(x, 1)).collect();
//! let speeds = WalkSpeeds::of(8.0);
//! let pan = (Pos::new(0, 0), Pos::new(2, 0));
//! let mut shown = MovePlayback::new(path, pan, MovePacing::new(speeds));
//!
//! // Each frame: sounds first, for the tiles this tick enters.
//! let mut heard = 0;
//! while !shown.done() {
//!     let (dt, held) = (1.0 / 60.0, false);
//!     heard += shown.tiles_entered(dt, held);
//!     shown.tick(dt, held);
//! }
//! assert_eq!((heard, shown.tile()), (3, Some(Pos::new(4, 1))));
//! ```

use shuyi_core::{Lerp, Pos};

use super::skin::WalkSpeeds;
use super::walk::{self, Gait};
#[cfg(not(feature = "std"))]
use crate::float::Float;
use crate::input::frame_seconds;
use crate::prelude::*;

/// How long the camera's slide to a moving piece lasts, in seconds.
/// *Tunable.*
const PAN_S: f32 = 0.25;
/// How long the piece is marked before it walks, in seconds. *Tunable.*
const MARK_S: f32 = 0.2;
/// How much faster the slide and the mark play while the key is held.
/// *Tunable.*
const FAST: f32 = 4.0;
/// Seconds short of the end that count as the end: what adding up frames
/// of `f32` seconds can leave over.
const END_SLACK_S: f32 = 1e-4;

/// How long the parts of a [`MovePlayback`] take: how long the player
/// watches a move, never what the move does.
///
/// A time that isn't a finite number of 0 or more counts as 0, a walk
/// speed that isn't a positive number takes no time, and a
/// [`fast`](Self::fast) or a held speed that isn't one hurries nothing.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct MovePacing {
    /// The camera sliding to the piece, in seconds. It takes this long
    /// even when the camera has nowhere to go.
    pub pan: f32,
    /// The piece marked before it walks, in seconds.
    pub mark: f32,
    /// Walking speed, in tiles per second.
    pub walk: f32,
    /// Walking speed while the key is held, in tiles per second.
    pub held_walk: f32,
    /// How much faster the pan and the mark play while the key is held.
    pub fast: f32,
}

impl MovePacing {
    /// A 0.25 s pan and a 0.2 s mark, both 4 times as fast while the key
    /// is held, then a walk at `speeds`' [`normal`](WalkSpeeds::normal),
    /// or its [`held`](WalkSpeeds::held).
    pub const fn new(speeds: WalkSpeeds) -> Self {
        Self {
            pan: PAN_S,
            mark: MARK_S,
            walk: speeds.normal,
            held_walk: speeds.held,
            fast: FAST,
        }
    }

    /// This pacing with a pan of `seconds`.
    #[must_use]
    pub const fn with_pan(mut self, seconds: f32) -> Self {
        self.pan = seconds;
        self
    }

    /// This pacing with a mark of `seconds`.
    #[must_use]
    pub const fn with_mark(mut self, seconds: f32) -> Self {
        self.mark = seconds;
        self
    }

    /// This pacing with the pan and the mark `factor` times as fast while
    /// the key is held.
    #[must_use]
    pub const fn with_fast(mut self, factor: f32) -> Self {
        self.fast = factor;
        self
    }

    /// This pacing at the player's `speed` for a computer side's turn: the
    /// pan and the mark take `speed` times less, and with the key held they
    /// play at [`fast`](Self::fast) instead of `speed`, not on top of it (at
    /// `speed` past `fast`, holding changes neither). The walk keeps its own
    /// speeds. A `speed` that isn't a positive number changes nothing.
    #[must_use]
    pub fn at_speed(mut self, speed: f32) -> Self {
        if positive(speed) {
            self.pan /= speed;
            self.mark /= speed;
            self.fast = self.fast.max(speed) / speed;
        }
        self
    }

    /// The pan's and the mark's speed-up, 1 for none.
    fn hurry(self, held: bool) -> f32 {
        if held && positive(self.fast) {
            self.fast
        } else {
            1.0
        }
    }

    /// The walk's speed-up, 1 for none.
    fn walk_hurry(self, held: bool) -> f32 {
        if held && positive(self.walk) && positive(self.held_walk) {
            self.held_walk / self.walk
        } else {
            1.0
        }
    }
}

/// Whether `x` is a finite number above 0.
fn positive(x: f32) -> bool {
    x.is_finite() && x > 0.0
}

/// One move being shown: see the [module](self)'s docs.
///
/// Each frame the screen asks [`tiles_entered`](Self::tiles_entered) (or
/// [`entered`](Self::entered)) for its step sounds, then
/// [`tick`](Self::tick)s with the same arguments, and draws.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct MovePlayback {
    path: Vec<Pos>,
    /// The camera's origin when the move starts, and once panned.
    pan: (Pos, Pos),
    pacing: MovePacing,
    /// Seconds played.
    t: f32,
}

impl MovePlayback {
    /// The move along `path`, the piece's start tile first (that tile
    /// alone if it stays where it is), with the camera panning from the
    /// origin `pan.0` to `pan.1`.
    pub fn new(path: Vec<Pos>, pan: (Pos, Pos), pacing: MovePacing) -> Self {
        Self {
            path,
            pan,
            pacing,
            t: 0.0,
        }
    }

    /// The path shown, its start first.
    pub fn path(&self) -> &[Pos] {
        &self.path
    }

    /// How long its parts take.
    pub fn pacing(&self) -> MovePacing {
        self.pacing
    }

    /// Seconds played, with the key's hurry counted in.
    pub fn time(&self) -> f32 {
        self.t
    }

    /// When the walk starts: after the pan and the mark.
    pub fn walk_start(&self) -> f32 {
        frame_seconds(self.pacing.pan) + frame_seconds(self.pacing.mark)
    }

    /// How long the whole move takes with no key held.
    pub fn total(&self) -> f32 {
        let walk = if positive(self.pacing.walk) {
            tiles(self.steps()) / self.pacing.walk
        } else {
            0.0
        };
        self.walk_start() + walk
    }

    /// Whether it has played out.
    pub fn done(&self) -> bool {
        self.t >= self.total()
    }

    /// Pans from the origin `pan.0` to `pan.1` instead (the view was
    /// resized), in the same time as before.
    pub fn repan(&mut self, pan: (Pos, Pos)) {
        self.pan = pan;
    }

    /// Moves the clock on by a frame of `dt` seconds, with the key that
    /// hurries `held` or not. While it is held, the pan and the mark play
    /// [`MovePacing::fast`] times faster and the piece walks at
    /// [`MovePacing::held_walk`]: a frame that reaches the walk's start
    /// hurries each side of it its own way. A `dt` that is not finite or is
    /// negative counts as 0.
    pub fn tick(&mut self, dt: f32, held: bool) {
        self.t = self.advanced(dt, held);
    }

    /// The camera's origin: a straight slide over the pan, a tile at a
    /// time, then where the pan ends.
    pub fn camera(&self) -> Pos {
        let len = frame_seconds(self.pacing.pan);
        if self.t >= len {
            return self.pan.1;
        }
        // The part done, in 1/65536 (`Lerp`'s whole).
        #[expect(clippy::cast_possible_truncation, reason = "0 to 65 536")]
        let k = (self.t / len * 65_536.0).round() as i32;
        let (from, to) = self.pan;
        let (x, y) = Lerp::mix((from.x, from.y), (to.x, to.y), k);
        Pos::new(x, y)
    }

    /// Whether the piece is marked: from the end of the pan until it walks,
    /// and from the start when the camera's two origins are the same.
    pub fn marked(&self) -> bool {
        let panned = self.pan.0 == self.pan.1 || self.t >= frame_seconds(self.pacing.pan);
        panned && !self.walking()
    }

    /// Whether the walk has started (it stays so once the piece has
    /// arrived): from here the screen's camera follows the piece.
    pub fn walking(&self) -> bool {
        self.t >= self.walk_start()
    }

    /// The tile of the path the piece is on; `None` for an empty path.
    pub fn tile(&self) -> Option<Pos> {
        self.path.get(self.steps_at(self.t)).copied()
    }

    /// How many tiles the piece has walked: 0 until it walks, the path's
    /// steps once done. With [`path`](Self::path) and
    /// [`MovePacing::walk`], what a game's own walk clip takes
    /// ([`UnitClips::gait`](super::UnitClips::gait)).
    pub fn walked(&self) -> f32 {
        if self.done() {
            tiles(self.steps())
        } else {
            self.walked_at(self.t).max(0.0)
        }
    }

    /// How the piece looks between two tiles ([`walk::gait`]); `None`
    /// before it walks and once it has arrived, when it stands.
    pub fn gait(&self) -> Option<Gait> {
        if !self.walking() || self.done() {
            return None;
        }
        walk::gait(&self.path, self.walked(), self.pacing.walk)
    }

    /// How many tiles the piece enters in the next [`tick`](Self::tick)
    /// with the same arguments, for a sound on each.
    pub fn tiles_entered(&self, dt: f32, held: bool) -> usize {
        self.entered(dt, held).len()
    }

    /// Those tiles, in the order it enters them.
    pub fn entered(&self, dt: f32, held: bool) -> &[Pos] {
        let from = self.steps_at(self.t);
        let to = self.steps_at(self.advanced(dt, held));
        self.path.get(from + 1..=to).unwrap_or_default()
    }

    /// The path's steps.
    fn steps(&self) -> usize {
        self.path.len().saturating_sub(1)
    }

    /// The clock after [`tick`](Self::tick).
    fn advanced(&self, dt: f32, held: bool) -> f32 {
        let dt = frame_seconds(dt);
        let hurry = self.pacing.hurry(held);
        let to_walk = (self.walk_start() - self.t).max(0.0);
        let panned = dt * hurry;
        let t = if panned <= to_walk {
            self.t + panned
        } else {
            // What is left of the frame once the walk starts.
            let left = (panned - to_walk) / hurry;
            self.t + to_walk + left * self.pacing.walk_hurry(held)
        };
        let total = self.total();
        if t >= total - END_SLACK_S { total } else { t }
    }

    /// The tiles walked at time `t`, negative before the walk starts.
    fn walked_at(&self, t: f32) -> f32 {
        (t - self.walk_start()) * self.pacing.walk
    }

    /// The path steps taken at time `t`: all of them once played out,
    /// whatever rounding leaves of the last tile.
    fn steps_at(&self, t: f32) -> usize {
        if t >= self.total() {
            self.steps()
        } else {
            walk::steps(self.path.len(), self.walked_at(t))
        }
    }
}

/// `steps` as a distance in tiles.
fn tiles(steps: usize) -> f32 {
    f32::from(u16::try_from(steps).unwrap_or(u16::MAX))
}

#[cfg(test)]
mod tests;
