//! Which pieces could strike a piece if it stood on a tile, for every tile
//! a cursor visits: [`ThreatPlanner`] for one piece that may move, and
//! [`ThreatAreas`] for pieces where they stand. Each other piece's moves
//! are searched once and kept, and searched again only when the piece
//! asked about could change them.

use alloc::vec::Vec;

use super::{Ranges, strike_area};
use crate::grid::{Pos, TileSet};
use crate::path::{Reach, Topology};

/// Where the pieces stand for one search of a piece's moves: where the
/// game's state has them, but for at most one, taken off the board or put
/// on another tile. [`ThreatPlanner`] and [`ThreatAreas`] hand it to the
/// game's search, which asks it [`tile_of`](Self::tile_of) each piece.
///
/// ```
/// use shuyi_core::{Pos, threat::Standing};
///
/// let home = Pos::new(1, 1);
/// assert_eq!(Standing::in_place().tile_of('a', home), Some(home));
/// assert_eq!(Standing::without('a').tile_of('a', home), None);
/// let moved = Standing::with('a', Pos::new(4, 0));
/// assert_eq!(moved.tile_of('a', home), Some(Pos::new(4, 0)));
/// assert_eq!(moved.tile_of('b', home), Some(home));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Standing<P> {
    /// The piece that isn't where the state has it, and its tile, if any.
    moved: Option<(P, Option<Pos>)>,
}

impl<P: Copy + Ord> Standing<P> {
    /// Every piece where the state has it.
    pub const fn in_place() -> Self {
        Self { moved: None }
    }

    /// `piece` off the board, every other piece in place.
    pub const fn without(piece: P) -> Self {
        Self {
            moved: Some((piece, None)),
        }
    }

    /// `piece` on `at`, every other piece in place.
    pub const fn with(piece: P, at: Pos) -> Self {
        Self {
            moved: Some((piece, Some(at))),
        }
    }

    /// The tile `piece` stands on, when the state has it on `tile`, or
    /// `None` when it is off the board.
    pub fn tile_of(&self, piece: P, tile: Pos) -> Option<Pos> {
        match self.moved {
            Some((moved, at)) if moved == piece => at,
            _ => Some(tile),
        }
    }
}

/// How a piece gets about this turn, as the game's search answers it: the
/// tiles it can reach and those it can stop on ([`new`](Self::new)), or the
/// one tile of a piece that never moves ([`fixed`](Self::fixed)).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Moves {
    /// `None` for a piece that never moves.
    reach: Option<Reach>,
    stops: TileSet,
}

impl Moves {
    /// The moves of `reach`, which can stop on each of its tiles but those
    /// `held` answers `true` for: the ones another piece stands on. A piece
    /// can always stay on the tile it starts on.
    pub fn new(reach: Reach, held: impl Fn(Pos) -> bool) -> Self {
        let tiles = reach.tiles();
        let mut stops = TileSet::new(tiles.width(), tiles.height());
        for tile in tiles.iter() {
            if tile == reach.origin() || !held(tile) {
                stops.insert(tile);
            }
        }
        Self {
            reach: Some(reach),
            stops,
        }
    }

    /// A piece that never moves, on `at` of a `width × height` grid. It
    /// strikes from there alone, whatever the others do, so it is never
    /// searched again.
    pub fn fixed(width: u16, height: u16, at: Pos) -> Self {
        let mut stops = TileSet::new(width, height);
        stops.insert(at);
        Self { reach: None, stops }
    }

    /// The tiles it can stop on.
    pub fn stops(&self) -> &TileSet {
        &self.stops
    }
}

/// A piece that may strike: its ranges, its kept moves and what it strikes
/// from them.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Striker<P> {
    piece: P,
    ranges: Vec<(u32, u32)>,
    moves: Moves,
    area: TileSet,
}

impl<P> Striker<P> {
    fn new(piece: P, ranges: Vec<(u32, u32)>, moves: Moves) -> Self {
        let area = strike_area(&moves.stops, &ranges);
        Self {
            piece,
            ranges,
            moves,
            area,
        }
    }

    /// Whether it strikes the target on `at`, when its moves with the
    /// target off the board settle it; `None` when they don't. `zone` is
    /// the target's (see [`ThreatPlanner`]).
    ///
    /// The target only takes moves away. So a tile outside the area kept
    /// is never struck. And a tile inside it is, when one of the stops that
    /// strike it has a path the target isn't in the way of. That holds for
    /// every such stop when no kept move comes near `at`.
    fn settles(&self, at: Pos, zone: Option<Topology>) -> Option<bool> {
        if !self.area.contains(at) {
            return Some(false);
        }
        let Some(reach) = &self.moves.reach else {
            return Some(true);
        };
        // As `strike_area`: a tile in range, and the stop itself.
        let strikes = |from: Pos| from == at || in_range(&self.ranges, from, at);
        let clear = |from: Pos| {
            reach
                .path_to(from)
                .is_some_and(|path| keeps_clear(&path, at, zone))
        };
        let mut stops = self.moves.stops.iter();
        stops
            .any(|from| strikes(from) && clear(from))
            .then_some(true)
    }

    /// Whether its moves, searched with a piece on `at` whose zone is
    /// `zone`, are the same with that piece off the board: none comes one
    /// step from `at`, so the search never tried that tile, nor onto a
    /// tile of the zone, so none was ended there.
    fn is_clear_of(&self, at: Pos, zone: Option<Topology>) -> bool {
        let Some(reach) = &self.moves.reach else {
            return true;
        };
        let comes_next_to = |steps| next_to(at, steps).any(|tile| reach.contains(tile));
        !comes_next_to(reach.topology()) && !zone.is_some_and(comes_next_to)
    }
}

/// Whether one of `ranges` covers the distance from `from` to `at`.
fn in_range(ranges: &Ranges, from: Pos, at: Pos) -> bool {
    let distance = Pos::manhattan(from, at);
    ranges
        .iter()
        .any(|&(min, max)| (min..=max).contains(&distance))
}

/// The tiles one step of `steps` from `at`, on or off the grid.
fn next_to(at: Pos, steps: Topology) -> impl Iterator<Item = Pos> {
    steps.steps(at, |_| true).map(|(tile, _)| tile)
}

/// Whether a piece on `at` whose zone is `zone` is in the way of no step of
/// `path`: none enters its tile, none passes it by a diagonal (its tile may
/// close the corner), and none goes on from a tile of its zone. The path's
/// first tile is the walker's own, which it may always leave.
fn keeps_clear(path: &[Pos], at: Pos, zone: Option<Topology>) -> bool {
    let ends_a_move = |tile: Pos| zone.is_some_and(|z| next_to(at, z).any(|t| t == tile));
    path.windows(2).enumerate().all(|(n, step)| {
        let (from, to) = (step[0], step[1]);
        // A straight step's corners are its own two tiles.
        let crossed = [to, Pos::new(from.x, to.y), Pos::new(to.x, from.y)];
        !crossed.contains(&at) && (n == 0 || !ends_a_move(from))
    })
}

/// Which pieces could strike one piece, the *target*, if it stood on a
/// tile, for any number of tiles: what a player reads while the cursor
/// moves over the places a piece could go.
///
/// Each other piece's moves are searched once, with the target off the
/// board, and [`threats_at`](Self::threats_at) answers from them when it
/// can. Only when they don't settle a tile is that one piece searched
/// again, with the target on the tile. The answers are always those of
/// searching every piece again for every tile.
///
/// # What the game answers
///
/// - `pieces`: those that may strike the target, most often the other
///   side's. The target itself is left out.
/// - `ranges(piece)`: its strike ranges ([`Ranges`]).
/// - `search(piece, standing)`: its [`Moves`] with every piece where
///   [`standing`](Standing) has it, most often from
///   [`reachable_with_stops`](crate::reachable_with_stops).
/// - `zone`: `None`, or, for a target that ends the moves of pieces next
///   to it, which tiles those are: one step of a [`Topology`] away
///   ([`Topology::Square4`]: four tiles).
///
/// # Rules
///
/// - The target only takes moves away, and only there: no piece stops on
///   its tile, its tile may be closed, and tiles of its `zone` may end a
///   move. A target that opens a tile, makes one cheaper or changes tiles
///   farther away gets wrong answers. A zone wider than the real one costs
///   searches, never an answer.
/// - It answers for the state it was made in. Make a new one after each
///   command.
///
/// ```
/// use shuyi_core::threat::{Moves, Standing, ThreatPlanner};
/// use shuyi_core::{Pos, reachable};
///
/// // A 7 × 1 corridor: the hero on its right end, a wolf on its left end
/// // that walks 3 and bites the next tile.
/// let pieces = [("hero", Pos::new(6, 0)), ("wolf", Pos::new(0, 0))];
/// let mut searches = 0;
/// let mut search = |piece, standing: Standing<&'static str>| {
///     searches += 1;
///     let start = pieces.iter().find(|p| p.0 == piece).unwrap().1;
///     let held = |tile| {
///         let mut others = pieces.iter().filter(|p| p.0 != piece);
///         others.any(|&(other, at)| standing.tile_of(other, at) == Some(tile))
///     };
///     let reach = reachable(7, 1, start, 3, |tile| (!held(tile)).then_some(1));
///     Moves::new(reach, held)
/// };
/// let planner = ThreatPlanner::new("hero", None, ["wolf"], |_| vec![(1, 1)], &mut search);
/// assert_eq!(planner.threats_at(Pos::new(4, 0), &mut search), ["wolf"]);
/// assert!(planner.threats_at(Pos::new(5, 0), &mut search).is_empty());
/// assert_eq!(searches, 1);
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThreatPlanner<P> {
    target: P,
    zone: Option<Topology>,
    strikers: Vec<Striker<P>>,
}

impl<P: Copy + Ord> ThreatPlanner<P> {
    /// A planner for `target`: searches each of `pieces` once, with
    /// `target` off the board. See the type's docs for each argument.
    pub fn new(
        target: P,
        zone: Option<Topology>,
        pieces: impl IntoIterator<Item = P>,
        mut ranges: impl FnMut(P) -> Vec<(u32, u32)>,
        mut search: impl FnMut(P, Standing<P>) -> Moves,
    ) -> Self {
        let others = pieces.into_iter().filter(|&piece| piece != target);
        let strikers = others
            .map(|piece| {
                let moves = search(piece, Standing::without(target));
                Striker::new(piece, ranges(piece), moves)
            })
            .collect();
        Self {
            target,
            zone,
            strikers,
        }
    }

    /// [`new`](Self::new) for the pieces and ranges of `areas`, made in this
    /// same state, where `target` stands on `at`. A piece whose kept moves
    /// come neither next to `at` nor onto a tile of `zone` moves just the
    /// same with `target` off the board, so it isn't searched again.
    pub fn with_areas(
        areas: &ThreatAreas<P>,
        target: P,
        at: Pos,
        zone: Option<Topology>,
        mut search: impl FnMut(P, Standing<P>) -> Moves,
    ) -> Self {
        let others = areas.strikers.iter().filter(|kept| kept.piece != target);
        let strikers = others
            .map(|kept| {
                if kept.is_clear_of(at, zone) {
                    return kept.clone();
                }
                let moves = search(kept.piece, Standing::without(target));
                Striker::new(kept.piece, kept.ranges.clone(), moves)
            })
            .collect();
        Self {
            target,
            zone,
            strikers,
        }
    }

    /// The piece it answers for.
    pub fn target(&self) -> P {
        self.target
    }

    /// The pieces that could strike the target if it stood on `at`, in the
    /// order they were given. `search` is the one the planner was made
    /// with; it is asked only for a piece the kept moves don't settle.
    pub fn threats_at(&self, at: Pos, mut search: impl FnMut(P, Standing<P>) -> Moves) -> Vec<P> {
        let strikes = |striker: &&Striker<P>| {
            striker.settles(at, self.zone).unwrap_or_else(|| {
                let moves = search(striker.piece, Standing::with(self.target, at));
                strike_area(&moves.stops, &striker.ranges).contains(at)
            })
        };
        let threats = self.strikers.iter().filter(strikes);
        threats.map(|striker| striker.piece).collect()
    }
}

/// The strike areas of a side's pieces, each searched once with every piece
/// in place: which of them could strike a piece where it stands
/// ([`threats_to`](Self::threats_to)), and all the tiles they strike
/// ([`union`](Self::union)). It lends its searches to a
/// [`ThreatPlanner`] ([`ThreatPlanner::with_areas`]). It answers for the
/// state it was made in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThreatAreas<P> {
    strikers: Vec<Striker<P>>,
}

impl<P: Copy + Ord> ThreatAreas<P> {
    /// Searches each of `pieces` once, every piece in place. The arguments
    /// are [`ThreatPlanner`]'s.
    pub fn new(
        pieces: impl IntoIterator<Item = P>,
        mut ranges: impl FnMut(P) -> Vec<(u32, u32)>,
        mut search: impl FnMut(P, Standing<P>) -> Moves,
    ) -> Self {
        let strikers = pieces
            .into_iter()
            .map(|piece| {
                let moves = search(piece, Standing::in_place());
                Striker::new(piece, ranges(piece), moves)
            })
            .collect();
        Self { strikers }
    }

    /// The pieces that could strike `piece` on `at`, the tile it stands on,
    /// in the order they were given, `piece` itself left out. For any other
    /// tile, ask a [`ThreatPlanner`]: `piece` would be in the way of other
    /// moves there.
    pub fn threats_to(&self, piece: P, at: Pos) -> Vec<P> {
        let others = self.strikers.iter().filter(|kept| kept.piece != piece);
        let threats = others.filter(|kept| kept.area.contains(at));
        threats.map(|kept| kept.piece).collect()
    }

    /// Every tile one of the pieces strikes, for a map that shades all the
    /// danger at once. It searches nothing. With no pieces it is an empty
    /// `0 × 0` set, as [`Threats::zone`](super::Threats::zone) is.
    pub fn union(&self) -> TileSet {
        let mut areas = self.strikers.iter().map(|kept| &kept.area);
        let Some(first) = areas.next() else {
            return TileSet::new(0, 0);
        };
        let mut union = first.clone();
        for area in areas {
            union.union_with(area);
        }
        union
    }
}

#[cfg(test)]
mod tests;
