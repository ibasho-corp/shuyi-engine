//! Which tiles are one step apart, and what a step weighs: four-way
//! ([`Topology::Square4`], the default) or eight-way with a corner rule
//! ([`Topology::Square8`]).

use serde::{Deserialize, Serialize};

use crate::grid::{Dir8, Pos};

/// How a walker steps between the tiles of a square grid. Four-way is the
/// default, and what [`reachable`](super::reachable) and
/// [`flow_field`](super::flow_field) use.
///
/// ```
/// use shuyi_core::{Diagonals, Pos, Topology};
///
/// let open = |_: Pos| true;
/// let four: Vec<_> = Topology::Square4.steps(Pos::new(0, 0), open).collect();
/// assert_eq!(four.len(), 4);
/// let eight = Topology::Square8(Diagonals::OCTILE);
/// assert_eq!(eight.steps(Pos::new(0, 0), open).count(), 8);
/// assert_eq!(eight.distance(Pos::new(0, 0), Pos::new(3, 1)), 10 * 2 + 14);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub enum Topology {
    /// The four directions of [`Dir`](crate::Dir), each step of weight 1.
    #[default]
    Square4,
    /// The eight directions of [`Dir8`], with the weights and the corner
    /// rule of its [`Diagonals`].
    Square8(Diagonals),
}

/// An eight-way grid's step weights and corner rule. A step's cost is its
/// weight times what the tiles cost, so the weights are whole numbers the
/// game picks: [`Diagonals::OCTILE`] (10 and 14, close to 1 and √2) or
/// [`Diagonals::KING`] (1 and 1, a king's step). A weight of 0 counts as
/// 1 wherever a weight is read, since a saved `Diagonals` can hold 0.
///
/// ```
/// use shuyi_core::{Corners, Diagonals};
///
/// // Costs 2 and 3, cutting corners when one side is open.
/// let rule = Diagonals::KING
///     .with_straight(2)
///     .with_diagonal(3)
///     .with_corners(Corners::OneOpen);
/// assert_eq!((rule.straight, rule.diagonal), (2, 3));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub struct Diagonals {
    /// The weight of a step along one axis.
    pub straight: u32,
    /// The weight of a diagonal step.
    pub diagonal: u32,
    /// When a diagonal step may pass the two tiles beside it.
    pub corners: Corners,
}

impl Diagonals {
    /// Octile weights: 10 a straight step and 14 a diagonal one, with no
    /// cutting of corners ([`Corners::BothOpen`]).
    pub const OCTILE: Diagonals = Diagonals {
        straight: 10,
        diagonal: 14,
        corners: Corners::BothOpen,
    };

    /// A king's step: 1 for every step, diagonal or not, with no cutting
    /// of corners ([`Corners::BothOpen`]).
    pub const KING: Diagonals = Diagonals {
        straight: 1,
        diagonal: 1,
        corners: Corners::BothOpen,
    };

    /// The same, with the weight of a straight step.
    #[must_use]
    pub const fn with_straight(mut self, straight: u32) -> Self {
        self.straight = straight;
        self
    }

    /// The same, with the weight of a diagonal step.
    #[must_use]
    pub const fn with_diagonal(mut self, diagonal: u32) -> Self {
        self.diagonal = diagonal;
        self
    }

    /// The same, with the corner rule.
    #[must_use]
    pub const fn with_corners(mut self, corners: Corners) -> Self {
        self.corners = corners;
        self
    }

    /// The straight weight as read: 0 counts as 1.
    const fn straight_weight(self) -> u32 {
        if self.straight == 0 { 1 } else { self.straight }
    }

    /// The diagonal weight as read: 0 counts as 1.
    const fn diagonal_weight(self) -> u32 {
        if self.diagonal == 0 { 1 } else { self.diagonal }
    }
}

/// When a diagonal step may pass between the two straight tiles beside it
/// (its corners). A tile is open when the cost function answers `Some`
/// for it. Four-way is [`Topology::Square4`], so there is no `Never`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub enum Corners {
    /// Only when both are open: no cutting corners.
    #[default]
    BothOpen,
    /// When at least one is open: a walker squeezes past a wall's corner,
    /// but not between two.
    OneOpen,
    /// Always, even between two walls.
    Always,
}

impl Topology {
    /// Each tile one step from `from` that `open` answers `true` for, with
    /// the step's weight, in [`Dir8::ALL`] order. [`Topology::Square4`]
    /// gives only the straight steps (so [`Dir::ALL`](crate::Dir::ALL)'s
    /// order), each of weight 1. A diagonal step also needs its two corner
    /// tiles open as its [`Corners`] rule says. Bounds are `open`'s job.
    pub fn steps(self, from: Pos, open: impl Fn(Pos) -> bool) -> impl Iterator<Item = (Pos, u32)> {
        Dir8::ALL.into_iter().filter_map(move |dir| {
            let look = |q: Pos| open(q).then_some(());
            self.step_toward(from, dir, &|_, q| look(q), &look)
                .map(|(to, weight, ())| (to, weight))
        })
    }

    /// [`Topology::steps`], where `look` answers `Some` for a tile that
    /// may be stepped onto, with what the caller wants of it, and
    /// `corner(to, beside)` whether a corner the diagonal onto `to` passes
    /// is open: the tile stepped to, since a search that walks backwards
    /// starts its walker there. Each is asked once a step. The searches
    /// ask the rule for a step through them, and skip the tiles they have
    /// expanded in `look` alone.
    pub(crate) fn steps_by<T>(
        self,
        from: Pos,
        corner: impl Fn(Pos, Pos) -> Option<()>,
        look: impl Fn(Pos) -> Option<T>,
    ) -> impl Iterator<Item = (Pos, u32, T)> {
        Dir8::ALL
            .into_iter()
            .filter_map(move |dir| self.step_toward(from, dir, &corner, &look))
    }

    /// The weight of one step from `from` to `to`, or `None` when `to`
    /// isn't one step away, `open` answers `false` for it, or the corner
    /// rule forbids it: it always agrees with [`Topology::steps`]. A
    /// game's rules check their own moves with it.
    pub fn step_weight(self, from: Pos, to: Pos, open: impl Fn(Pos) -> bool) -> Option<u32> {
        let delta = (to.x.checked_sub(from.x)?, to.y.checked_sub(from.y)?);
        let dir = Dir8::ALL.into_iter().find(|d| d.delta() == delta)?;
        let look = |q: Pos| open(q).then_some(());
        self.step_toward(from, dir, &|_, q| look(q), &look)
            .map(|(_, weight, ())| weight)
    }

    /// The least total weight from `a` to `b` on an open map, and never
    /// more than any path's (it saturates). [`Topology::Square4`] is the
    /// Manhattan distance; [`Topology::Square8`] is `straight × (hi − lo) +
    /// min(diagonal, 2 × straight) × lo`, where `lo` and `hi` are the
    /// smaller and the larger of the two coordinates' differences: the
    /// Chebyshev distance with [`Diagonals::KING`], the octile one with
    /// [`Diagonals::OCTILE`]. Where a diagonal weighs less than a straight
    /// step, two diagonals zig-zag past a straight one, so `straight` there
    /// is `min(straight, diagonal)`: a bound that a path the map's edges
    /// or the odd step leave no room to zig-zag may pass.
    pub fn distance(self, a: Pos, b: Pos) -> u32 {
        let (dx, dy) = (a.x.abs_diff(b.x), a.y.abs_diff(b.y));
        match self {
            Topology::Square4 => dx.saturating_add(dy),
            Topology::Square8(rule) => {
                let (lo, hi) = (dx.min(dy), dx.max(dy));
                let straight = rule.straight_weight().min(rule.diagonal_weight());
                let diagonal = rule
                    .diagonal_weight()
                    .min(rule.straight_weight().saturating_mul(2));
                straight
                    .saturating_mul(hi - lo)
                    .saturating_add(diagonal.saturating_mul(lo))
            }
        }
    }

    /// The step from `from` in direction `dir`, if this topology has it
    /// and `look` and `corner` let it be taken, with what `look` answered
    /// for the tile.
    pub(crate) fn step_toward<T>(
        self,
        from: Pos,
        dir: Dir8,
        corner: &impl Fn(Pos, Pos) -> Option<()>,
        look: &impl Fn(Pos) -> Option<T>,
    ) -> Option<(Pos, u32, T)> {
        let (dx, dy) = dir.delta();
        let to = Pos::new(from.x.checked_add(dx)?, from.y.checked_add(dy)?);
        let (weight, corners) = match self {
            Topology::Square4 if dir.is_diagonal() => return None,
            Topology::Square4 => (1, Corners::Always),
            Topology::Square8(rule) if dir.is_diagonal() => (rule.diagonal_weight(), rule.corners),
            Topology::Square8(rule) => (rule.straight_weight(), Corners::Always),
        };
        let found = look(to)?;
        let open = |q: Pos| corner(to, q).is_some();
        let beside = [Pos::new(to.x, from.y), Pos::new(from.x, to.y)];
        let corners_ok = match corners {
            Corners::BothOpen => beside.iter().all(|&c| open(c)),
            Corners::OneOpen => beside.iter().any(|&c| open(c)),
            Corners::Always => true,
        };
        corners_ok.then_some((to, weight, found))
    }
}
