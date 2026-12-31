//! Paths over a square grid: where a walker can go on a budget and the
//! cheapest path there ([`reachable`]), how far every tile is from a set
//! of goals ([`flow_field`]), and the cheapest path from one tile to
//! another ([`find_path`]). Four-way by default; eight-way on a
//! [`Topology::Square8`] ([`reachable_on`], [`flow_field_on`],
//! [`PathOptions::with_topology`]). The game says what a tile costs with a
//! cost function; the rules of who may stand where stay the game's.
//!
//! An eight-way walk round a wall, cutting no corner:
//!
//! ```
//! use shuyi_core::{Diagonals, PathOptions, Pos, Topology, find_path};
//!
//! // A 5 × 3 room; the wall stands on (2, 0) and (2, 1).
//! let wall = |p: Pos| p.x == 2 && p.y < 2;
//! let cost = |p: Pos| (!wall(p)).then_some(1);
//! let eight = Topology::Square8(Diagonals::OCTILE);
//! let options = PathOptions::default().with_topology(eight);
//! let path = find_path(5, 3, Pos::new(0, 0), Pos::new(4, 0), options, cost).unwrap();
//!
//! assert!(path.reached);
//! // Two diagonals (14 each) and four straight steps (10 each).
//! assert_eq!(path.cost, 68);
//! assert_eq!(path.tiles.len(), 7);
//! assert!(path.tiles.iter().all(|&p| !wall(p)));
//! // Each step is one the topology allows: none passes the wall's corner.
//! let open = |p: Pos| p.x >= 0 && p.y >= 0 && p.x < 5 && p.y < 3 && !wall(p);
//! for pair in path.tiles.windows(2) {
//!     assert!(eight.step_weight(pair[0], pair[1], open).is_some());
//! }
//! // Four-way, the same walk is eight steps.
//! let four = find_path(5, 3, Pos::new(0, 0), Pos::new(4, 0), PathOptions::default(), cost);
//! assert_eq!(four.map(|p| p.cost), Some(8));
//! ```
//!
//! Where some tiles end a move when entered (a zone of control),
//! [`reachable_with_stops`] keeps them in the reach and walks no further,
//! and [`walk_cost`] checks a path drawn tile by tile.
//!
//! # Rules
//!
//! - **Steps.** A [`Topology`] says which tiles are one step apart.
//!   [`Topology::Square4`], the default, steps the four grid directions
//!   ([`Dir`](crate::Dir)), each of weight 1. [`Topology::Square8`] steps
//!   the eight of [`Dir8`], with its [`Diagonals`]' weights:
//!   one for a straight step, one for a diagonal step. A step from `a` to
//!   `b` costs its weight times the cost of the tile it enters: the cost
//!   function's answer for `b`, or no step at all when it answers `None`.
//!   The start costs nothing. The cost function is only asked about tiles
//!   inside the grid.
//! - **Corners.** A diagonal step passes two straight tiles beside it. Its
//!   [`Corners`] rule says when it may: both open ([`Corners::BothOpen`],
//!   the default: no cutting corners), at least one ([`Corners::OneOpen`])
//!   or always ([`Corners::Always`]). A tile is open when it is inside the
//!   grid and the cost function answers `Some` for it.
//! - **Budget.** [`reachable`] keeps the tiles whose cheapest cost is at
//!   most the budget.
//! - **Determinism.** [`reachable`] and [`flow_field`] (and their `_on`
//!   forms) are one Dijkstra. Its queue is ordered by `(cost, y, x)`,
//!   neighbours are visited in [`Dir8::ALL`] order (the
//!   straight ones alone for four-way, [`Dir::ALL`](crate::Dir::ALL)'s
//!   order), and a tile's recorded predecessor only changes for a strictly
//!   cheaper cost. So among equally cheap paths to a tile, the one through
//!   the neighbour expanded first wins, every time. When every step costs
//!   at least 1, tiles are expanded in `(cost, y, x)` order, so that
//!   neighbour is the one with the smallest `(cost, y, x)` among those on a
//!   cheapest path. Steps that cost 0 can reach a tile at the cost being
//!   expanded but with a smaller `(y, x)` than tiles already expanded at
//!   that cost, so then the order is only cheapest first.
//! - **A\*.** [`find_path`] is an A\* through [`search`], with the
//!   heuristic `h = least_cost × topology.distance(tile, to)`
//!   ([`PathOptions::least_cost`], [`Topology::distance`]). Its queue is
//!   ordered by `(f, h, y, x)`, smallest first, where `f = g + h`, `g` is
//!   the cost so far, `h` saturates at `u32::MAX`, and `f` is counted in
//!   64 bits, so it never overflows; neighbours are
//!   visited in the same order as the Dijkstra's, a tile's predecessor
//!   changes only for a strictly cheaper `g`, and each tile is expanded
//!   once. It stops when `to` is expanded. With `least_cost` at most every
//!   tile's cost the heuristic is consistent, so an expanded tile's cost
//!   is final and the path is a cheapest one; a tile that costs less than
//!   `least_cost` still gets a valid path, but maybe not the cheapest (and
//!   none when only a path near `u32::MAX` reaches the goal and the tile
//!   was expanded by a dearer way). No step past `u32::MAX` is queued, so
//!   a goal past it never ends the search.
//!   With a `least_cost` of 0, `h` is 0 and the order is the Dijkstra's
//!   `(cost, y, x)`: a Dijkstra that stops at the goal.
//! - **Partial paths.** With [`PathOptions::partial`] on and `to` out of
//!   reach (or off the grid), [`find_path`] ends on the expanded tile
//!   nearest `to` by [`Topology::distance`], then the cheapest, then the
//!   smallest `(y, x)`, with [`TilePath::reached`] `false`. That may be
//!   `from` alone. A `from` off the grid has no path at all.
//! - **Stops.** [`reachable_with_stops`] walks on from every tile but the
//!   stopping ones, and from the start even if it stops. A stopping tile is
//!   entered from its cheapest neighbour of that walk; among equally cheap
//!   ones, the first in [`Dir8::ALL`] order, read from the
//!   stopping tile towards the neighbour (not the Dijkstra's tie above).
//! - A cost that would pass `u32::MAX` is no step.

use alloc::collections::BinaryHeap;
use alloc::vec;
use alloc::vec::Vec;
use core::cmp::Reverse;
use core::fmt;

use crate::grid::{Dir8, Grid, Pos, TileSet};

mod find;
mod topology;

pub use find::{Found, PathOptions, TilePath, find_path, search};
pub use topology::{Corners, Diagonals, Topology};

/// Where a walker can go from one tile on a budget, with the cheapest path
/// to each tile. Built by [`reachable`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reach {
    topology: Topology,
    origin: Pos,
    budget: u32,
    cost: Grid<Option<u32>>,
    prev: Grid<Option<Pos>>,
    /// The tiles of the reach that end a move.
    stops: TileSet,
}

impl Reach {
    /// The tile the walk starts on.
    pub fn origin(&self) -> Pos {
        self.origin
    }

    /// The budget the walk had.
    pub fn budget(&self) -> u32 {
        self.budget
    }

    /// How the walk stepped.
    pub fn topology(&self) -> Topology {
        self.topology
    }

    /// The cheapest cost to reach `pos`, or `None` if it is out of reach.
    pub fn cost(&self, pos: Pos) -> Option<u32> {
        self.cost.get(pos).copied().flatten()
    }

    /// Whether `pos` is within reach.
    pub fn contains(&self, pos: Pos) -> bool {
        self.cost(pos).is_some()
    }

    /// Whether `pos` is within reach and ends a move: a walker may enter it
    /// but not go on. Only [`reachable_with_stops`] and its `_on` form make
    /// such tiles, and the origin is never one, since it can be left.
    pub fn is_stop(&self, pos: Pos) -> bool {
        self.stops.contains(pos)
    }

    /// Every tile within reach, the origin included (unless it lies outside
    /// the grid).
    pub fn tiles(&self) -> TileSet {
        let mut set = TileSet::new(self.cost.width(), self.cost.height());
        for (pos, cost) in self.cost.positions().zip(self.cost.cells()) {
            if cost.is_some() {
                set.insert(pos);
            }
        }
        set
    }

    /// The cheapest path from the origin to `dest`, both included, or
    /// `None` if `dest` is out of reach. Deterministic (see the module
    /// docs).
    pub fn path_to(&self, dest: Pos) -> Option<Vec<Pos>> {
        self.cost(dest)?;
        let mut path = vec![dest];
        let mut cur = dest;
        while let Some(&Some(p)) = self.prev.get(cur) {
            path.push(p);
            cur = p;
        }
        path.reverse();
        Some(path)
    }
}

/// Where a walker on `start` can go with `budget` to spend on a
/// `width × height` grid, where entering a tile costs `cost(tile)` (`None`:
/// it can't be entered). A start outside the grid reaches nothing.
pub fn reachable(
    width: u16,
    height: u16,
    start: Pos,
    budget: u32,
    cost: impl Fn(Pos) -> Option<u32>,
) -> Reach {
    reachable_on(Topology::Square4, width, height, start, budget, cost)
}

/// [`reachable`] on any [`Topology`]: where a walker on `start` can go with
/// `budget` to spend, stepping as `topology` says. A step costs its weight
/// times the cost of the tile it enters.
pub fn reachable_on(
    topology: Topology,
    width: u16,
    height: u16,
    start: Pos,
    budget: u32,
    cost: impl Fn(Pos) -> Option<u32>,
) -> Reach {
    let found = dijkstra(topology, width, height, [start], budget, |_| Some(0), cost);
    Reach {
        topology,
        origin: start,
        budget,
        cost: found.cost,
        prev: found.prev,
        stops: TileSet::new(width, height),
    }
}

/// [`reachable`] where some tiles may be entered but end the move there, a
/// zone of control: `stops(tile)` says which. The walk goes on from every
/// other tile, and from the start even if it stops. A stopping tile costs
/// what [`reachable`]'s tiles do, is entered from its cheapest neighbour of
/// the walk (the first in [`Dir::ALL`](crate::Dir::ALL) order on a tie,
/// read from the stopping tile towards the neighbour), and is kept when
/// that is within budget. A tile `cost` answers `None` for is closed,
/// whatever `stops` says.
///
/// ```
/// use shuyi_core::{Pos, reachable_with_stops};
///
/// // A corridor with a guard's zone on its third tile.
/// let reach = reachable_with_stops(
///     5,
///     1,
///     Pos::new(0, 0),
///     4,
///     |_| Some(1),
///     |p| p.x == 2,
/// );
/// assert!(reach.is_stop(Pos::new(2, 0)));
/// assert_eq!(reach.cost(Pos::new(2, 0)), Some(2));
/// assert!(!reach.contains(Pos::new(3, 0)));
/// ```
pub fn reachable_with_stops(
    width: u16,
    height: u16,
    start: Pos,
    budget: u32,
    cost: impl Fn(Pos) -> Option<u32>,
    stops: impl Fn(Pos) -> bool,
) -> Reach {
    reachable_with_stops_on(Topology::Square4, width, height, start, budget, cost, stops)
}

/// [`reachable_with_stops`] on any [`Topology`]: a step costs its weight
/// times the cost of the tile it enters, and a stopping tile's neighbours
/// are those a step of `topology` joins to it, its corner rule applied. The
/// tie is broken in [`Dir8::ALL`] order, whose straight
/// steps are in [`Dir::ALL`](crate::Dir::ALL)'s.
pub fn reachable_with_stops_on(
    topology: Topology,
    width: u16,
    height: u16,
    start: Pos,
    budget: u32,
    cost: impl Fn(Pos) -> Option<u32>,
    stops: impl Fn(Pos) -> bool,
) -> Reach {
    let may_leave = |pos: Pos| pos == start || !stops(pos);
    let mut found = dijkstra(
        topology,
        width,
        height,
        [start],
        budget,
        |pos| may_leave(pos).then_some(0),
        &cost,
    );
    let open = |q: Pos| inside(width, height, q) && cost(q).is_some();
    let mut stopping = TileSet::new(width, height);
    for pos in found.cost.positions() {
        let Some(&Some(total)) = found.cost.get(pos) else {
            continue;
        };
        if may_leave(pos) {
            continue;
        }
        stopping.insert(pos);
        // The Dijkstra's predecessor is the neighbour it expanded first;
        // the stop's is the first in direction order.
        let entry = Dir8::ALL
            .into_iter()
            .map(|dir| pos.step8(dir))
            .find(|&from| {
                let Some(&Some(so_far)) = found.cost.get(from) else {
                    return false;
                };
                let step = topology
                    .step_weight(from, pos, open)
                    .zip(cost(pos))
                    .and_then(|(weight, entry)| entry.checked_mul(weight))
                    .and_then(|step| so_far.checked_add(step));
                may_leave(from) && step == Some(total)
            });
        if let Some(slot) = found.prev.get_mut(pos) {
            *slot = entry;
        }
    }
    Reach {
        topology,
        origin: start,
        budget,
        cost: found.cost,
        prev: found.prev,
        stops: stopping,
    }
}

/// Why a path is not a walk: the tile it goes wrong at, and how. Built by
/// [`walk_cost`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StepError {
    /// The place in the path of the offending tile: the tile stepped to, or
    /// for [`StepErrorKind::Stopped`] the stopping tile the path leaves. 0
    /// for [`StepErrorKind::Empty`].
    pub index: usize,
    /// What is wrong with it.
    pub kind: StepErrorKind,
}

/// What a [`StepError`] found wrong.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum StepErrorKind {
    /// The path has no tiles.
    Empty,
    /// The tile isn't one step from the one before, or the step is a
    /// diagonal the corner rule forbids.
    NotAdjacent,
    /// The tile can't be entered.
    Closed,
    /// The path goes on from a stopping tile it entered.
    Stopped,
}

impl fmt::Display for StepError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let index = self.index;
        match self.kind {
            StepErrorKind::Empty => f.write_str("the path is empty"),
            StepErrorKind::NotAdjacent => {
                write!(f, "tile {index} isn't one step from the tile before it")
            }
            StepErrorKind::Closed => write!(f, "tile {index} can't be entered"),
            StepErrorKind::Stopped => write!(f, "the walk must stop at tile {index}"),
        }
    }
}

impl core::error::Error for StepError {}

/// What a walk along `path` (the start first) costs, or the first step that
/// goes wrong: every step is to a four-way neighbour, every tile entered
/// has a `cost` (`None`: closed), and no step leaves a stopping tile the
/// path entered after its start. The start costs nothing. The budget is the
/// caller's to check. `cost` is also asked about whatever tiles the path
/// names, so it answers `None` off the map. A total past `u32::MAX` stays
/// there.
///
/// ```
/// use shuyi_core::{Pos, StepError, StepErrorKind, walk_cost};
///
/// let path = [Pos::new(0, 0), Pos::new(1, 0), Pos::new(2, 0)];
/// assert_eq!(walk_cost(&path, |_| Some(2), |_| false), Ok(4));
/// assert_eq!(
///     walk_cost(&path, |_| Some(2), |p| p.x == 1),
///     Err(StepError {
///         index: 1,
///         kind: StepErrorKind::Stopped
///     })
/// );
/// ```
///
/// # Errors
///
/// [`StepError`] at the first step that goes wrong, or for an empty path.
pub fn walk_cost(
    path: &[Pos],
    cost: impl Fn(Pos) -> Option<u32>,
    stops: impl Fn(Pos) -> bool,
) -> Result<u32, StepError> {
    walk_cost_on(Topology::Square4, path, cost, stops)
}

/// [`walk_cost`] on any [`Topology`]: every step is one
/// [`Topology::step_weight`] allows, and costs its weight times the cost of
/// the tile it enters.
///
/// # Errors
///
/// [`StepError`] at the first step that goes wrong, or for an empty path.
pub fn walk_cost_on(
    topology: Topology,
    path: &[Pos],
    cost: impl Fn(Pos) -> Option<u32>,
    stops: impl Fn(Pos) -> bool,
) -> Result<u32, StepError> {
    if path.is_empty() {
        return Err(StepError {
            index: 0,
            kind: StepErrorKind::Empty,
        });
    }
    let mut total: u32 = 0;
    for (before, pair) in path.windows(2).enumerate() {
        let (from, to) = (pair[0], pair[1]);
        let index = before + 1;
        if before > 0 && stops(from) {
            return Err(StepError {
                index: before,
                kind: StepErrorKind::Stopped,
            });
        }
        // The tile stepped to counts as open here, so that a closed one is
        // told apart from a tile out of step; it is never its own corner.
        let weight = topology
            .step_weight(from, to, |q| q == to || cost(q).is_some())
            .ok_or(StepError {
                index,
                kind: StepErrorKind::NotAdjacent,
            })?;
        let entry = cost(to).ok_or(StepError {
            index,
            kind: StepErrorKind::Closed,
        })?;
        total = total.saturating_add(entry.saturating_mul(weight));
    }
    Ok(total)
}

/// How far every tile of a `width × height` grid is from the nearest of
/// `goals`: the cost of the cheapest walk from the tile onto a goal, where
/// entering a tile costs `cost(tile)`, as in [`reachable`], and there is no
/// budget. A goal is 0 from itself. A tile that can't be entered has no
/// distance (unless it is a goal), and neither has a tile with no walk to a
/// goal: a goal that can't be entered is never walked onto. Goals outside
/// the grid are left out.
pub fn flow_field(
    width: u16,
    height: u16,
    goals: impl IntoIterator<Item = Pos>,
    cost: impl Fn(Pos) -> Option<u32>,
) -> Grid<Option<u32>> {
    flow_field_on(Topology::Square4, width, height, goals, cost)
}

/// [`flow_field`] on any [`Topology`]: how far every tile is from the
/// nearest of `goals`, stepping as `topology` says. A step costs its weight
/// times the cost of the tile walked onto.
pub fn flow_field_on(
    topology: Topology,
    width: u16,
    height: u16,
    goals: impl IntoIterator<Item = Pos>,
    cost: impl Fn(Pos) -> Option<u32>,
) -> Grid<Option<u32>> {
    // Searched from the goals outwards, so each step is a walk's step
    // backwards: from a tile to the neighbour a walker comes from. It pays
    // for the tile walked onto, and the walker must be able to stand on the
    // neighbour.
    let found = dijkstra(topology, width, height, goals, u32::MAX, &cost, |pos| {
        cost(pos).map(|_| 0)
    });
    found.cost
}

/// What [`dijkstra`] found: each tile's cheapest cost and the tile it was
/// reached from.
struct Search {
    cost: Grid<Option<u32>>,
    prev: Grid<Option<Pos>>,
}

/// The one Dijkstra over a grid (see the module docs): from every tile of
/// `sources` at cost 0, a step of `topology` from a tile `a` to a tile `b`
/// costs its weight times `leave(a) + enter(b)` (no step if either is
/// `None`), and only costs within `budget` are kept. A tile is open, to
/// step onto or for a diagonal to pass, when it is in bounds and `enter`
/// answers `Some` for it.
fn dijkstra(
    topology: Topology,
    width: u16,
    height: u16,
    sources: impl IntoIterator<Item = Pos>,
    budget: u32,
    leave: impl Fn(Pos) -> Option<u32>,
    enter: impl Fn(Pos) -> Option<u32>,
) -> Search {
    let mut cost = Grid::filled(width, height, None);
    let mut prev = Grid::filled(width, height, None);
    let mut queue: BinaryHeap<Reverse<(u32, i32, i32)>> = BinaryHeap::new();
    for source in sources {
        if let Some(c) = cost.get_mut(source) {
            *c = Some(0);
            queue.push(Reverse((0, source.y, source.x)));
        }
    }
    // Tiles already expanded: their cost and predecessor are final.
    let mut done = TileSet::new(width, height);
    while let Some(Reverse((c, y, x))) = queue.pop() {
        let pos = Pos::new(x, y);
        if !done.insert(pos) {
            continue; // A stale entry: `pos` was expanded at a lower cost.
        }
        let Some(out) = leave(pos) else {
            continue;
        };
        // A corner is open whether or not it was expanded; a tile already
        // expanded is never stepped onto, and `enter` isn't asked about it.
        let corner = |q: Pos| (inside(width, height, q) && enter(q).is_some()).then_some(());
        let look = |q: Pos| {
            if !inside(width, height, q) || done.contains(q) {
                return None;
            }
            enter(q)
        };
        for (next, weight, entry) in topology.steps_by(pos, corner, look) {
            let step = entry
                .checked_add(out)
                .and_then(|step| step.checked_mul(weight));
            let Some(next_cost) = step
                .and_then(|step| c.checked_add(step))
                .filter(|&total| total <= budget)
            else {
                continue;
            };
            let Some(slot) = cost.get_mut(next) else {
                continue;
            };
            if slot.is_none_or(|old| next_cost < old) {
                *slot = Some(next_cost);
                if let Some(p) = prev.get_mut(next) {
                    *p = Some(pos);
                }
                queue.push(Reverse((next_cost, next.y, next.x)));
            }
        }
    }
    Search { cost, prev }
}

/// Whether `pos` is a tile of a `width × height` grid.
fn inside(width: u16, height: u16, pos: Pos) -> bool {
    pos.x >= 0 && pos.y >= 0 && pos.x < i32::from(width) && pos.y < i32::from(height)
}

#[cfg(test)]
mod tests;
