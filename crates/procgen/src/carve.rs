//! Level generators over a grid of [`Cell`]s: rooms joined by corridors.
//!
//! - [`rooms`]: rooms by binary space partition, each pair of halves
//!   joined by an L-shaped corridor, so every room reaches every other.
//!
//! A generator takes the map's size, its rules (settings a game reads from
//! a file) and the draws it makes (`&mut impl RandomSource`, a
//! [`SimRng`](shuyi_core::rng::SimRng) in a game). It never panics: a map
//! with no inner tile (a width or height under 3), no room that fits, or
//! rules that fail [`RoomRules::check`] gives an all-[`Cell::Solid`] grid.
//! The outer ring of tiles stays solid. The same draws give the same map in
//! every version (ADR-0185): the order of the draws is part of it.
//!
//! A game turns the cells into its own terrain with
//! [`Grid::map`](shuyi_core::grid::Grid::map), and keeps a generated map's
//! regions connected with [`repair`](fn@crate::regions::repair).

use alloc::vec::Vec;
use core::fmt;

use serde::{Deserialize, Serialize};
use shuyi_core::grid::{Grid, Pos};
use shuyi_core::rng::RandomSource;

#[cfg(test)]
mod tests;

/// What a generated tile is. A closed set: a game maps it to its own
/// terrain.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Cell {
    /// Rock or wall.
    Solid,
    /// Floor a piece can stand on.
    Open,
}

/// The rules of [`rooms`], as settings a game reads from a file (ADR-0009
/// §4). Left-out fields take their [`Default`], unknown ones are refused,
/// and reading checks what [`check`](RoomRules::check) checks. Code sets
/// the fields of a `default()` and calls `check`.
///
/// ```
/// use shuyi_procgen::RoomRules;
///
/// let rules: RoomRules = ron::from_str("(max_room: 6)")?;
/// assert_eq!((rules.min_room, rules.max_room), (4, 6));
/// let e = ron::from_str::<RoomRules>("(max_depth: 17)").unwrap_err();
/// assert!(e.to_string().contains("max_depth"));
/// # Ok::<(), ron::error::SpannedError>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "RawRoomRules")]
#[non_exhaustive]
pub struct RoomRules {
    /// The narrowest a part of a split may be across the cut. At least
    /// `min_room + 2`.
    pub min_leaf: u16,
    /// The narrowest a room may be. At least 1.
    pub min_room: u16,
    /// The widest a room may be.
    pub max_room: u16,
    /// How many splits deep the partition may go. At most 16.
    pub max_depth: u8,
}

/// The deepest a partition goes.
const DEEPEST: u8 = 16;

impl Default for RoomRules {
    fn default() -> Self {
        Self {
            min_leaf: 8,
            min_room: 4,
            max_room: 10,
            max_depth: 5,
        }
    }
}

impl RoomRules {
    /// Whether the rules can be followed.
    ///
    /// # Errors
    ///
    /// A [`RulesError`] naming the first field that is out of range:
    /// `max_depth` over 16, `min_room` 0 or over `max_room`, or `min_leaf`
    /// under `min_room + 2`.
    pub fn check(&self) -> Result<(), RulesError> {
        let broke = |field, rule| Err(RulesError { field, rule });
        if self.max_depth > DEEPEST {
            return broke("max_depth", "must be at most 16");
        }
        if self.min_room == 0 {
            return broke("min_room", "must be at least 1");
        }
        if self.min_room > self.max_room {
            return broke("min_room", "must be at most max_room");
        }
        if u32::from(self.min_leaf) < u32::from(self.min_room) + 2 {
            return broke("min_leaf", "must be at least min_room + 2");
        }
        Ok(())
    }
}

/// [`RoomRules`] as written in a file, before the check.
#[derive(Deserialize)]
#[serde(rename = "RoomRules", default, deny_unknown_fields)]
struct RawRoomRules {
    min_leaf: u16,
    min_room: u16,
    max_room: u16,
    max_depth: u8,
}

impl Default for RawRoomRules {
    fn default() -> Self {
        let RoomRules {
            min_leaf,
            min_room,
            max_room,
            max_depth,
        } = RoomRules::default();
        Self {
            min_leaf,
            min_room,
            max_room,
            max_depth,
        }
    }
}

impl TryFrom<RawRoomRules> for RoomRules {
    type Error = RulesError;

    fn try_from(raw: RawRoomRules) -> Result<Self, RulesError> {
        let rules = Self {
            min_leaf: raw.min_leaf,
            min_room: raw.min_room,
            max_room: raw.max_room,
            max_depth: raw.max_depth,
        };
        rules.check()?;
        Ok(rules)
    }
}

/// A rule a generator's settings broke.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct RulesError {
    field: &'static str,
    rule: &'static str,
}

impl RulesError {
    /// The field that is out of range.
    #[must_use]
    pub fn field(&self) -> &'static str {
        self.field
    }

    /// What the field must be.
    #[must_use]
    pub fn rule(&self) -> &'static str {
        self.rule
    }
}

impl fmt::Display for RulesError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}", self.field, self.rule)
    }
}

impl core::error::Error for RulesError {}

/// A rectangle of open floor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Room {
    /// Its top-left tile.
    pub origin: Pos,
    /// Tiles across.
    pub width: u16,
    /// Tiles down.
    pub height: u16,
}

impl Room {
    /// The tile at `origin + (width / 2, height / 2)`, rounded down: where
    /// corridors meet it.
    #[must_use]
    pub fn center(&self) -> Pos {
        Pos::new(
            self.origin.x + i32::from(self.width / 2),
            self.origin.y + i32::from(self.height / 2),
        )
    }
}

/// What [`rooms`] makes: the map, and the rooms in it, for a game to place
/// its stairs, foes and things by.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Rooms {
    /// The map.
    pub cells: Grid<Cell>,
    /// The rooms, in the order they were made.
    pub rooms: Vec<Room>,
}

/// Rooms by binary space partition, joined by corridors.
///
/// The inner tiles are split in two, a leaf wider than tall or square by a
/// vertical cut and a taller one by a horizontal cut, while it is less than
/// `max_depth` splits deep and the side being cut is at least
/// `2 * min_leaf`. Each leaf left gets one room, unless it is under
/// `min_room + 2` across, and keeps a tile of margin on every side, so no
/// two rooms touch. The two halves of each split are joined by an L-shaped
/// corridor between the nearest pair of their rooms' centres.
///
/// ```
/// use shuyi_core::SimRng;
/// use shuyi_procgen::{Cell, RoomRules, rooms};
///
/// let floor = rooms(48, 32, &RoomRules::default(), &mut SimRng::new(7));
/// let start = floor.rooms[0].center();
/// assert_eq!(floor.cells.get(start), Some(&Cell::Open));
/// ```
#[must_use]
pub fn rooms(width: u16, height: u16, rules: &RoomRules, rng: &mut impl RandomSource) -> Rooms {
    let mut made = Rooms {
        cells: Grid::filled(width, height, Cell::Solid),
        rooms: Vec::new(),
    };
    if width >= 3 && height >= 3 && rules.check().is_ok() {
        let inner = Leaf {
            origin: Pos::new(1, 1),
            width: width - 2,
            height: height - 2,
        };
        partition(inner, 0, *rules, rng, &mut made);
    }
    made
}

/// A rectangle of the partition.
#[derive(Clone, Copy)]
struct Leaf {
    origin: Pos,
    width: u16,
    height: u16,
}

/// Splits `leaf`, or gives it its room, adding to `made`.
fn partition(
    leaf: Leaf,
    depth: u8,
    rules: RoomRules,
    rng: &mut impl RandomSource,
    made: &mut Rooms,
) {
    let vertical = leaf.width >= leaf.height;
    let side = if vertical { leaf.width } else { leaf.height };
    if depth >= rules.max_depth || u32::from(side) < 2 * u32::from(rules.min_leaf) {
        furnish(leaf, rules, rng, made);
        return;
    }
    // `side >= 2 * min_leaf`, so neither subtraction wraps.
    let spare = side - 2 * rules.min_leaf;
    let first = rules.min_leaf + at_most(rng, spare);
    let (mut a, mut b) = (leaf, leaf);
    if vertical {
        a.width = first;
        b.width = side - first;
        b.origin.x += i32::from(first);
    } else {
        a.height = first;
        b.height = side - first;
        b.origin.y += i32::from(first);
    }
    let start = made.rooms.len();
    partition(a, depth + 1, rules, rng, made);
    let middle = made.rooms.len();
    partition(b, depth + 1, rules, rng, made);
    join(start, middle, rng, made);
}

/// A draw in `0..=top`.
fn at_most(rng: &mut impl RandomSource, top: u16) -> u16 {
    // Under `top + 1`, so it fits `u16`.
    u16::try_from(rng.roll_below(u32::from(top) + 1)).unwrap_or(top)
}

/// The room of a leaf that isn't split, if one fits.
fn furnish(leaf: Leaf, rules: RoomRules, rng: &mut impl RandomSource, made: &mut Rooms) {
    let smallest = u32::from(rules.min_room) + 2;
    if u32::from(leaf.width) < smallest || u32::from(leaf.height) < smallest {
        return;
    }
    let choices = rules.max_room - rules.min_room;
    let width = (rules.min_room + at_most(rng, choices)).min(leaf.width - 2);
    let height = (rules.min_room + at_most(rng, choices)).min(leaf.height - 2);
    let x = leaf.origin.x + 1 + i32::from(at_most(rng, leaf.width - 2 - width));
    let y = leaf.origin.y + 1 + i32::from(at_most(rng, leaf.height - 2 - height));
    let room = Room {
        origin: Pos::new(x, y),
        width,
        height,
    };
    let far = Pos::new(x + i32::from(width) - 1, y + i32::from(height) - 1);
    open(&mut made.cells, room.origin, far);
    made.rooms.push(room);
}

/// Joins the rooms `start..middle` to the rooms `middle..`, by a corridor
/// between the nearest two centres (the first such pair on a tie). Nothing
/// when either half has no room.
fn join(start: usize, middle: usize, rng: &mut impl RandomSource, made: &mut Rooms) {
    let (before, second) = made.rooms.split_at(middle);
    let first = before.get(start..).unwrap_or_default();
    let nearest = first
        .iter()
        .flat_map(|a| second.iter().map(move |b| (a.center(), b.center())))
        .min_by_key(|&(a, b)| Pos::manhattan(a, b));
    if let Some((from, to)) = nearest {
        let horizontal_first = rng.roll_below(2) == 0;
        corridor(&mut made.cells, from, to, horizontal_first);
    }
}

/// Opens an L-shaped corridor from `from` to `to`, the horizontal leg
/// first or the vertical one. It stays in the box the two span.
pub(crate) fn corridor(cells: &mut Grid<Cell>, from: Pos, to: Pos, horizontal_first: bool) {
    let corner = if horizontal_first {
        Pos::new(to.x, from.y)
    } else {
        Pos::new(from.x, to.y)
    };
    open(cells, from, corner);
    open(cells, corner, to);
}

/// Opens every tile of the rectangle with corners `a` and `b`, in either
/// order.
fn open(cells: &mut Grid<Cell>, a: Pos, b: Pos) {
    for y in a.y.min(b.y)..=a.y.max(b.y) {
        for x in a.x.min(b.x)..=a.x.max(b.x) {
            if let Some(cell) = cells.get_mut(Pos::new(x, y)) {
                *cell = Cell::Open;
            }
        }
    }
}
