//! Point-to-point paths: the one generic A\* ([`search`]) and the grid's
//! path from one tile to another on it ([`find_path`]).

use alloc::collections::btree_map::Entry;
use alloc::collections::{BTreeMap, BinaryHeap};
use alloc::vec::Vec;
use core::cell::RefCell;
use core::cmp::Reverse;
use core::ops::Add;

use crate::grid::{Pos, TileSet};

use super::{Topology, inside};

/// What [`search`] found: the nodes it expanded, in order, with the cost
/// and the predecessor each was expanded at, and whether it reached the
/// goal.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Found<N, C> {
    nodes: BTreeMap<N, Node<N, C>>,
    expanded: Vec<N>,
    reached: bool,
}

/// One node [`search`] has seen.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Node<N, C> {
    /// The cheapest cost found so far, final once `done`.
    cost: C,
    /// The heuristic's answer, asked once.
    h: C,
    prev: Option<N>,
    done: bool,
}

impl<N: Ord + Copy, C: Copy> Found<N, C> {
    /// Whether the goal was expanded: the search stopped on it.
    pub fn reached(&self) -> bool {
        self.reached
    }

    /// Every node expanded, in the order it was: the start first, and the
    /// goal last when it was reached.
    pub fn expanded(&self) -> &[N] {
        &self.expanded
    }

    /// The cost `node` was expanded at, or `None` if it wasn't expanded.
    /// With a consistent heuristic it is the cheapest cost to `node`.
    pub fn cost(&self, node: N) -> Option<C> {
        self.nodes
            .get(&node)
            .filter(|found| found.done)
            .map(|found| found.cost)
    }

    /// The path from the start to `node`, both included, or `None` if
    /// `node` wasn't expanded. Its steps' costs add up to
    /// [`Found::cost`].
    pub fn path_to(&self, node: N) -> Option<Vec<N>> {
        self.cost(node)?;
        let mut path = alloc::vec![node];
        let mut cur = node;
        while let Some(prev) = self.nodes.get(&cur).and_then(|found| found.prev) {
            path.push(prev);
            cur = prev;
        }
        path.reverse();
        Some(path)
    }
}

/// The one A\* (the module docs of [`path`](super) give its rules): from
/// `start` towards `goal`, where `neighbours(n, g)` lists the nodes one
/// step from `n`, which is being expanded at cost `g`, with each step's
/// cost, and `heuristic(n)` guesses the cost left from `n` to `goal`. It
/// stops when `goal` is expanded, or when no node is left. A caller with a
/// limit on the cost leaves out the steps that would pass it, so no node
/// past it is ever queued: [`find_path`] keeps every cost within
/// `u32::MAX` that way.
///
/// It is generic over the node `N` and the cost `C`, whose `Default` is a
/// cost of nothing (0, or [`Fx::ZERO`](crate::Fx)). The queue is ordered
/// by `(f, h, n)`, smallest first, where `f = g + h` and `g` is the cost
/// so far, so ties are broken by `N`'s order: a grid orders its tiles by
/// `(y, x)`. A node's predecessor changes only for a strictly cheaper `g`,
/// and each node is expanded once. With a heuristic that never guesses
/// more than a step costs plus the guess from where it leads (consistent),
/// each node is expanded at its cheapest cost; with `heuristic` always
/// `C::default()` the search is a Dijkstra that stops at `goal`.
///
/// `C` must hold every sum the search makes (`g + step` and `g + h`):
/// [`find_path`] counts in `u64` for that.
///
/// ```
/// use shuyi_core::path::search;
///
/// // A line of five nodes, 0 to 4, each step costing 3.
/// let found = search(
///     0u8,
///     4,
///     |n, _| [n.checked_sub(1), n.checked_add(1).filter(|&m| m <= 4)].into_iter().flatten().map(|m| (m, 3u32)),
///     |n| 3 * u32::from(4 - n),
/// );
/// assert!(found.reached());
/// assert_eq!(found.cost(4), Some(12));
/// assert_eq!(found.path_to(4), Some(vec![0, 1, 2, 3, 4]));
/// ```
pub fn search<N, C, I>(
    start: N,
    goal: N,
    mut neighbours: impl FnMut(N, C) -> I,
    mut heuristic: impl FnMut(N) -> C,
) -> Found<N, C>
where
    N: Ord + Copy,
    C: Ord + Add<Output = C> + Copy + Default,
    I: IntoIterator<Item = (N, C)>,
{
    let mut nodes = BTreeMap::new();
    let mut queue = BinaryHeap::new();
    let h = heuristic(start);
    nodes.insert(
        start,
        Node {
            cost: C::default(),
            h,
            prev: None,
            done: false,
        },
    );
    queue.push(Reverse((C::default() + h, h, start)));
    let mut expanded = Vec::new();
    let mut reached = false;
    while let Some(Reverse((_, _, n))) = queue.pop() {
        let Some(found) = nodes.get_mut(&n) else {
            continue;
        };
        if found.done {
            continue; // A stale entry: `n` was expanded at a lower cost.
        }
        found.done = true;
        let g = found.cost;
        expanded.push(n);
        if n == goal {
            reached = true;
            break;
        }
        for (next, step) in neighbours(n, g) {
            let cost = g + step;
            match nodes.entry(next) {
                Entry::Vacant(slot) => {
                    let h = heuristic(next);
                    slot.insert(Node {
                        cost,
                        h,
                        prev: Some(n),
                        done: false,
                    });
                    queue.push(Reverse((cost + h, h, next)));
                }
                Entry::Occupied(mut slot) => {
                    let seen = slot.get_mut();
                    if seen.done || cost >= seen.cost {
                        continue;
                    }
                    seen.cost = cost;
                    seen.prev = Some(n);
                    queue.push(Reverse((cost + seen.h, seen.h, next)));
                }
            }
        }
    }
    Found {
        nodes,
        expanded,
        reached,
    }
}

/// How [`find_path`] walks: its [`Topology`], the least any tile costs to
/// enter (for the A\*'s heuristic), and whether a goal out of reach gives
/// a partial path. Four-way, a least cost of 1 and no partial path by
/// default.
///
/// ```
/// use shuyi_core::{Diagonals, PathOptions, Topology};
///
/// let options = PathOptions::DEFAULT
///     .with_topology(Topology::Square8(Diagonals::KING))
///     .with_partial(true);
/// assert_eq!(options.least_cost, 1);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct PathOptions {
    /// Which tiles are one step apart, and what a step weighs.
    pub topology: Topology,
    /// The least any tile costs to enter: 1 for most games. The A\*'s
    /// heuristic is `least_cost × topology.distance(tile, to)`. With 0 the
    /// search is a Dijkstra that stops at the goal. A game whose tiles cost
    /// less than this still gets a valid path, but maybe not the cheapest:
    /// each tile is expanded once, maybe by a dearer way. So when only a
    /// path near `u32::MAX` reaches the goal, the dearer way may pass the
    /// limit and find none.
    pub least_cost: u32,
    /// Whether a goal out of reach gives the path to the expanded tile
    /// nearest it (the module docs' *Partial paths*) instead of `None`.
    pub partial: bool,
}

impl PathOptions {
    /// Four-way, a least cost of 1 and no partial path: the `Default`.
    pub const DEFAULT: PathOptions = PathOptions {
        topology: Topology::Square4,
        least_cost: 1,
        partial: false,
    };

    /// The same, on `topology`.
    #[must_use]
    pub const fn with_topology(mut self, topology: Topology) -> Self {
        self.topology = topology;
        self
    }

    /// The same, with the least any tile costs to enter.
    #[must_use]
    pub const fn with_least_cost(mut self, least_cost: u32) -> Self {
        self.least_cost = least_cost;
        self
    }

    /// The same, giving a partial path or not.
    #[must_use]
    pub const fn with_partial(mut self, partial: bool) -> Self {
        self.partial = partial;
        self
    }
}

impl Default for PathOptions {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// A path [`find_path`] found.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct TilePath {
    /// The tiles from `from` to the last one, both included.
    pub tiles: Vec<Pos>,
    /// What the path costs, as [`reachable_on`](super::reachable_on)
    /// counts it: each step's weight times the cost of the tile it enters.
    pub cost: u32,
    /// Whether the path ends on the goal; `false` for a partial path.
    pub reached: bool,
}

/// A tile as [`search`] orders it: by `(y, x)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct RowMajor {
    y: i32,
    x: i32,
}

impl RowMajor {
    fn of(pos: Pos) -> Self {
        RowMajor { y: pos.y, x: pos.x }
    }

    fn pos(self) -> Pos {
        Pos::new(self.x, self.y)
    }
}

/// The cheapest path on a `width × height` grid from `from` to `to`, where
/// entering a tile costs `cost(tile)` (`None`: it can't be entered), as in
/// [`reachable`](super::reachable), and steps are `options`' topology's.
/// An A\* that stops at the goal (the module docs give its rules and its
/// order). `None` when `from` is off the grid, or when `to` can't be
/// reached and `options.partial` is off; with it on, the path to the
/// expanded tile nearest `to`.
///
/// ```
/// use shuyi_core::{PathOptions, Pos, find_path};
///
/// let path = find_path(4, 1, Pos::new(0, 0), Pos::new(3, 0), PathOptions::default(), |_| Some(2)).unwrap();
/// assert_eq!(path.cost, 6);
/// assert_eq!(path.tiles.len(), 4);
/// ```
pub fn find_path(
    width: u16,
    height: u16,
    from: Pos,
    to: Pos,
    options: PathOptions,
    cost: impl Fn(Pos) -> Option<u32>,
) -> Option<TilePath> {
    find_path_by(width, height, from, to, options, |_, to| cost(to))
}

/// [`find_path`] with a rule for each step, as
/// [`reachable_by`](super::reachable_by) takes it: `step(from, to)` is what
/// entering `to` from `from` costs (`None`: that step isn't allowed), and
/// `options.least_cost` is the least any step costs.
///
/// ```
/// use shuyi_core::{PathOptions, Pos, find_path_by};
///
/// // A door between (0, 0) and (1, 0) that opens from the right only.
/// let step = |from: Pos, to: Pos| (!(from.x == 0 && to.x == 1 && from.y == 0)).then_some(1);
/// let options = PathOptions::default();
/// let round = find_path_by(2, 2, Pos::new(0, 0), Pos::new(1, 0), options, step);
/// assert_eq!(round.map(|p| p.cost), Some(3));
/// let through = find_path_by(2, 2, Pos::new(1, 0), Pos::new(0, 0), options, step);
/// assert_eq!(through.map(|p| p.cost), Some(1));
/// ```
pub fn find_path_by(
    width: u16,
    height: u16,
    from: Pos,
    to: Pos,
    options: PathOptions,
    step: impl Fn(Pos, Pos) -> Option<u32>,
) -> Option<TilePath> {
    if !inside(width, height, from) {
        return None;
    }
    let topology = options.topology;
    // The tiles expanded: `search` asks for a tile's neighbours once, as it
    // expands it, and never steps back onto one, so the rule isn't asked
    // about stepping onto them again.
    let expanded = RefCell::new(TileSet::new(width, height));
    let (step, closed) = (&step, &expanded);
    let found = search(
        RowMajor::of(from),
        RowMajor::of(to),
        move |tile: RowMajor, g: u64| {
            closed.borrow_mut().insert(tile.pos());
            let at = tile.pos();
            let corner = move |_: Pos, q: Pos| {
                (inside(width, height, q) && step(at, q).is_some()).then_some(())
            };
            let look = move |p: Pos| {
                if !inside(width, height, p) || closed.borrow().contains(p) {
                    return None;
                }
                step(at, p)
            };
            topology
                .steps_by(at, corner, look)
                .filter_map(move |(next, weight, entry)| {
                    let step = u64::from(entry.checked_mul(weight)?);
                    // A cost past `u32::MAX` is no step, as in `reachable_on`:
                    // no tile is queued past it, so none ends the search.
                    u32::try_from(g + step)
                        .is_ok()
                        .then_some((RowMajor::of(next), step))
                })
        },
        |tile: RowMajor| {
            u64::from(
                options
                    .least_cost
                    .saturating_mul(topology.distance(tile.pos(), to)),
            )
        },
    );
    // Every cost the search keeps is within `u32::MAX` (no step past it).
    // Only an expanded tile has a cost, and the goal is expanded only when
    // the search reached it.
    let cost_at = |tile: RowMajor| u32::try_from(found.cost(tile)?).ok();
    let goal = RowMajor::of(to);
    let (end, path_cost, reached) = match cost_at(goal) {
        Some(c) => (goal, c, true),
        _ if options.partial => {
            let (end, c) = found
                .expanded()
                .iter()
                .filter_map(|&tile| Some((tile, cost_at(tile)?)))
                .min_by_key(|&(tile, c)| (topology.distance(tile.pos(), to), c, tile))?;
            (end, c, false)
        }
        _ => return None,
    };
    let tiles = found.path_to(end)?.into_iter().map(RowMajor::pos).collect();
    Some(TilePath {
        tiles,
        cost: path_cost,
        reached,
    })
}
