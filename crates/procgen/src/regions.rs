//! The open regions of a generated map, and their repair, so every open
//! tile can reach every other.
//!
//! - [`regions`](fn@regions): the four-connected regions of
//!   [`Cell::Open`] tiles;
//! - [`repair`]: keeps the largest region alone, or joins the others to it
//!   with corridors.

use alloc::vec::Vec;

use serde::{Deserialize, Serialize};
use shuyi_core::grid::{Grid, Pos, TileSet};

use crate::carve::{Cell, corridor};

/// The regions of open tiles that are joined by their sides, in the order
/// of each one's first tile, row-major.
///
/// Each region is a [`TileSet`] the size of the map, so a map of very many
/// tiny regions takes memory for each.
#[must_use]
pub fn regions(cells: &Grid<Cell>) -> Vec<TileSet> {
    let mut seen = TileSet::new(cells.width(), cells.height());
    let mut found = Vec::new();
    for first in cells.positions() {
        if cells.get(first) != Some(&Cell::Open) || !seen.insert(first) {
            continue;
        }
        let mut region = TileSet::new(cells.width(), cells.height());
        region.insert(first);
        let mut todo = Vec::from([first]);
        while let Some(pos) = todo.pop() {
            for next in cells.neighbors4(pos) {
                if cells.get(next) == Some(&Cell::Open) && seen.insert(next) {
                    region.insert(next);
                    todo.push(next);
                }
            }
        }
        found.push(region);
    }
    found
}

/// How [`repair`] leaves a map in one region.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub enum Repair {
    /// Every region but the largest (the first of them on a tie) is filled
    /// with [`Cell::Solid`].
    KeepLargest,
    /// Each other region is joined to the largest by an L-shaped corridor,
    /// the horizontal leg first, from its first tile to the nearest tile of
    /// the largest (by Manhattan distance, the first row-major on a tie).
    Connect,
}

/// Changes `cells` so that [`regions`](fn@regions) finds at most one.
///
/// ```
/// use shuyi_core::grid::Grid;
/// use shuyi_procgen::{Cell, Repair, regions, repair};
///
/// // Two open tiles with rock between them.
/// let cells = [Cell::Open, Cell::Solid, Cell::Open].to_vec();
/// let mut map = Grid::from_cells(3, 1, cells).unwrap();
/// repair(&mut map, Repair::Connect);
/// assert_eq!(regions(&map).len(), 1);
/// ```
pub fn repair(cells: &mut Grid<Cell>, how: Repair) {
    let found = regions(cells);
    let mut largest: Option<&TileSet> = None;
    for region in &found {
        if largest.is_none_or(|best| region.len() > best.len()) {
            largest = Some(region);
        }
    }
    let Some(largest) = largest else {
        return;
    };
    for region in found.iter().filter(|&region| region != largest) {
        match how {
            Repair::KeepLargest => {
                for pos in region.iter() {
                    if let Some(cell) = cells.get_mut(pos) {
                        *cell = Cell::Solid;
                    }
                }
            }
            Repair::Connect => {
                if let Some(from) = region.iter().next()
                    && let Some(to) = nearest(largest, from)
                {
                    corridor(cells, from, to, true);
                }
            }
        }
    }
}

/// The tile of `region` nearest `from`, the first row-major on a tie.
fn nearest(region: &TileSet, from: Pos) -> Option<Pos> {
    region.iter().min_by_key(|&pos| Pos::manhattan(from, pos))
}
