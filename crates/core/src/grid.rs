//! Grid geometry: positions, the four directions, a rectangular grid and
//! sets of its tiles, and the terrain a tile is.

use alloc::vec;
use alloc::vec::Vec;

use core::fmt;

use serde::{Deserialize, Serialize};

/// A point, a vector of two integers: a tile position. Signed so neighbour
/// maths can go negative before bounds checks; `(0, 0)` is the top-left
/// tile, `x` grows right, `y` grows down.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize,
)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[doc(alias = "Vec2")]
#[doc(alias = "Vector2")]
#[doc(alias = "IVec2")]
#[doc(alias = "Point")]
pub struct Pos {
    /// Column.
    pub x: i32,
    /// Row.
    pub y: i32,
}

/// A terrain: its index in the game's table of terrains. The engine knows
/// no terrain of its own; a game's map is a [`Grid`] of these, and its
/// skins look each one up in the game's table.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize,
)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct TerrainId(pub u16);

/// A game's terrains by name: each [`TerrainId`]'s name, the word a
/// `.map` legend writes for it (`TerrainId(0)` is the first). The rules'
/// half of a game's table of terrains (its skin keeps the looks), built in
/// a `const` with [`TerrainNames::new`] (ADR-0039).
///
/// ```
/// use shuyi_core::{TerrainId, TerrainNames};
///
/// pub const NAMES: TerrainNames = TerrainNames::new(&["floor", "wall"]);
///
/// assert_eq!(NAMES.named("wall"), Some(TerrainId(1)));
/// assert_eq!(NAMES.name(TerrainId(0)), Some("floor"));
/// assert_eq!(NAMES.named("lava"), None);
/// // What a `.map` reader takes: `MapText::new(FORMAT, move |n| NAMES.named(n))`.
/// let named = move |n: &str| NAMES.named(n);
/// assert_eq!(named("floor"), Some(TerrainId(0)));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct TerrainNames {
    names: &'static [&'static str],
}

impl TerrainNames {
    /// The terrains named `names`, by [`TerrainId`]: the first is
    /// `TerrainId(0)`. Past `u16::MAX + 1` names, the rest have no id.
    #[must_use]
    pub const fn new(names: &'static [&'static str]) -> Self {
        Self { names }
    }

    /// The terrain a legend's word `name` names, if the game has it.
    #[must_use]
    pub fn named(&self, name: &str) -> Option<TerrainId> {
        let index = self.names.iter().position(|&n| n == name)?;
        u16::try_from(index).ok().map(TerrainId)
    }

    /// The name of terrain `id`, if the game has it.
    #[must_use]
    pub fn name(&self, id: TerrainId) -> Option<&'static str> {
        self.names.get(usize::from(id.0)).copied()
    }

    /// Every name, by [`TerrainId`].
    #[must_use]
    pub const fn names(&self) -> &'static [&'static str] {
        self.names
    }
}

impl Pos {
    /// Creates a position.
    pub const fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }

    /// Manhattan (4-way) distance between `a` and `b`.
    pub fn manhattan(a: Pos, b: Pos) -> u32 {
        a.x.abs_diff(b.x) + a.y.abs_diff(b.y)
    }

    /// The adjacent position in direction `dir` (may be out of bounds).
    #[must_use]
    pub fn step(self, dir: Dir) -> Pos {
        let (dx, dy) = dir.delta();
        Pos::new(self.x + dx, self.y + dy)
    }

    /// The adjacent position in one of the eight directions `dir`, a
    /// diagonal included (may be out of bounds).
    #[must_use]
    pub fn step8(self, dir: Dir8) -> Pos {
        let (dx, dy) = dir.delta();
        Pos::new(self.x + dx, self.y + dy)
    }

    /// Chebyshev (8-way, a king's) distance between `a` and `b`: the
    /// larger of the two coordinates' differences.
    pub fn chebyshev(a: Pos, b: Pos) -> u32 {
        a.x.abs_diff(b.x).max(a.y.abs_diff(b.y))
    }
}

/// One of the four grid directions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub enum Dir {
    /// `+x`.
    Right,
    /// `+y`.
    Down,
    /// `-x`.
    Left,
    /// `-y`.
    Up,
}

impl Dir {
    /// Every direction in the fixed order used for deterministic iteration.
    pub const ALL: [Dir; 4] = [Dir::Right, Dir::Down, Dir::Left, Dir::Up];

    /// The `(dx, dy)` offset of one step in this direction.
    pub const fn delta(self) -> (i32, i32) {
        match self {
            Dir::Right => (1, 0),
            Dir::Down => (0, 1),
            Dir::Left => (-1, 0),
            Dir::Up => (0, -1),
        }
    }

    /// The way back: the direction whose [`delta`](Dir::delta) is this
    /// one's negated. A snake or a light trail refuses a turn into it.
    #[must_use]
    pub const fn opposite(self) -> Dir {
        match self {
            Dir::Right => Dir::Left,
            Dir::Down => Dir::Up,
            Dir::Left => Dir::Right,
            Dir::Up => Dir::Down,
        }
    }
}

/// One of the eight grid directions: the four of [`Dir`] and the four
/// diagonals between them. Four-way games use [`Dir`]; an eight-way game
/// moves with these ([`Pos::step8`], [`Topology`](crate::path::Topology)).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub enum Dir8 {
    /// `+x`.
    Right,
    /// `+x`, `+y`.
    DownRight,
    /// `+y`.
    Down,
    /// `-x`, `+y`.
    DownLeft,
    /// `-x`.
    Left,
    /// `-x`, `-y`.
    UpLeft,
    /// `-y`.
    Up,
    /// `+x`, `-y`.
    UpRight,
}

impl Dir8 {
    /// Every direction in the fixed order used for deterministic
    /// iteration: clockwise from [`Dir8::Right`], as [`Dir::ALL`] is, so
    /// the straight ones come in [`Dir::ALL`]'s order.
    pub const ALL: [Dir8; 8] = [
        Dir8::Right,
        Dir8::DownRight,
        Dir8::Down,
        Dir8::DownLeft,
        Dir8::Left,
        Dir8::UpLeft,
        Dir8::Up,
        Dir8::UpRight,
    ];

    /// The `(dx, dy)` offset of one step in this direction.
    pub const fn delta(self) -> (i32, i32) {
        match self {
            Dir8::Right => (1, 0),
            Dir8::DownRight => (1, 1),
            Dir8::Down => (0, 1),
            Dir8::DownLeft => (-1, 1),
            Dir8::Left => (-1, 0),
            Dir8::UpLeft => (-1, -1),
            Dir8::Up => (0, -1),
            Dir8::UpRight => (1, -1),
        }
    }

    /// Whether the step moves along both axes at once.
    pub const fn is_diagonal(self) -> bool {
        matches!(
            self,
            Dir8::DownRight | Dir8::DownLeft | Dir8::UpLeft | Dir8::UpRight
        )
    }
}

impl From<Dir> for Dir8 {
    fn from(dir: Dir) -> Self {
        match dir {
            Dir::Right => Dir8::Right,
            Dir::Down => Dir8::Down,
            Dir::Left => Dir8::Left,
            Dir::Up => Dir8::Up,
        }
    }
}

/// A `width × height` rectangle of cells, stored row-major. The cell count
/// always equals `width * height`; deserialising checks it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(try_from = "RawGrid<T>")]
pub struct Grid<T> {
    width: u16,
    height: u16,
    cells: Vec<T>,
}

impl<T> Grid<T> {
    /// Builds a grid from row-major `cells`; `None` if the count is not
    /// `width * height`.
    pub fn from_cells(width: u16, height: u16, cells: Vec<T>) -> Option<Self> {
        (cells.len() == usize::from(width) * usize::from(height)).then_some(Self {
            width,
            height,
            cells,
        })
    }

    /// A `width × height` grid with every cell set to `value`.
    pub fn filled(width: u16, height: u16, value: T) -> Self
    where
        T: Clone,
    {
        Self {
            width,
            height,
            cells: vec![value; usize::from(width) * usize::from(height)],
        }
    }

    /// Number of columns.
    pub fn width(&self) -> u16 {
        self.width
    }

    /// Number of rows.
    pub fn height(&self) -> u16 {
        self.height
    }

    /// Every cell, row-major.
    pub fn cells(&self) -> &[T] {
        &self.cells
    }

    /// Whether `pos` is inside the grid.
    pub fn in_bounds(&self, pos: Pos) -> bool {
        pos.x >= 0 && pos.y >= 0 && pos.x < i32::from(self.width) && pos.y < i32::from(self.height)
    }

    /// The cell at `pos`, or `None` if out of bounds.
    pub fn get(&self, pos: Pos) -> Option<&T> {
        self.cells.get(self.index(pos)?)
    }

    /// The cell at `pos` for writing, or `None` if out of bounds.
    pub fn get_mut(&mut self, pos: Pos) -> Option<&mut T> {
        let i = self.index(pos)?;
        self.cells.get_mut(i)
    }

    /// The row-major index of `pos`, or `None` if out of bounds.
    fn index(&self, pos: Pos) -> Option<usize> {
        if !self.in_bounds(pos) {
            return None;
        }
        // In bounds, so both coordinates are non-negative and small.
        let x = usize::try_from(pos.x).ok()?;
        let y = usize::try_from(pos.y).ok()?;
        Some(y * usize::from(self.width) + x)
    }

    /// The in-bounds neighbours of `pos`, in [`Dir::ALL`] order.
    pub fn neighbors4(&self, pos: Pos) -> impl Iterator<Item = Pos> + '_ {
        Dir::ALL
            .into_iter()
            .map(move |d| pos.step(d))
            .filter(|&p| self.in_bounds(p))
    }

    /// The in-bounds neighbours of `pos`, diagonals included, in
    /// [`Dir8::ALL`] order. It knows no costs, so it has no corner rule:
    /// a path's steps are [`Topology::steps`](crate::path::Topology::steps).
    pub fn neighbors8(&self, pos: Pos) -> impl Iterator<Item = Pos> + '_ {
        Dir8::ALL
            .into_iter()
            .map(move |d| pos.step8(d))
            .filter(|&p| self.in_bounds(p))
    }

    /// Every position, row-major (the order of [`Grid::cells`]).
    pub fn positions(&self) -> impl Iterator<Item = Pos> + use<T> {
        let (w, h) = (i32::from(self.width), i32::from(self.height));
        (0..h).flat_map(move |y| (0..w).map(move |x| Pos::new(x, y)))
    }

    /// A grid of the same size whose every cell is `f` of this one's, in
    /// row-major order: how a game turns samples (a noise grid's, say)
    /// into its own terrain.
    pub fn map<U>(&self, f: impl FnMut(&T) -> U) -> Grid<U> {
        Grid {
            width: self.width,
            height: self.height,
            cells: self.cells.iter().map(f).collect(),
        }
    }
}

/// A [`Grid`] as written in a save, before its cell count is checked.
#[derive(Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
struct RawGrid<T> {
    width: u16,
    height: u16,
    cells: Vec<T>,
}

/// A saved grid whose cell count is not `width * height`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GridSizeError;

impl fmt::Display for GridSizeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("the grid's cell count is not width × height")
    }
}

impl<T> TryFrom<RawGrid<T>> for Grid<T> {
    type Error = GridSizeError;

    fn try_from(raw: RawGrid<T>) -> Result<Self, GridSizeError> {
        Grid::from_cells(raw.width, raw.height, raw.cells).ok_or(GridSizeError)
    }
}

/// A set of tiles of a `width × height` map, stored as a bitset. Iterates in
/// row-major order. Positions outside the map are never members.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TileSet {
    width: u16,
    height: u16,
    words: Vec<u64>,
}

impl TileSet {
    /// An empty set for a `width × height` map.
    pub fn new(width: u16, height: u16) -> Self {
        let bits = usize::from(width) * usize::from(height);
        Self {
            width,
            height,
            words: vec![0; bits.div_ceil(64)],
        }
    }

    /// Map width.
    pub fn width(&self) -> u16 {
        self.width
    }

    /// Map height.
    pub fn height(&self) -> u16 {
        self.height
    }

    /// Whether `pos` is in the set.
    pub fn contains(&self, pos: Pos) -> bool {
        self.bit(pos)
            .is_some_and(|(w, mask)| self.words.get(w).is_some_and(|word| word & mask != 0))
    }

    /// Adds `pos`; returns whether it was newly added (`false` if already a
    /// member or outside the map).
    pub fn insert(&mut self, pos: Pos) -> bool {
        let Some((w, mask)) = self.bit(pos) else {
            return false;
        };
        let Some(word) = self.words.get_mut(w) else {
            return false;
        };
        let added = *word & mask == 0;
        *word |= mask;
        added
    }

    /// Adds every member of `other` that lies inside this set's map. Two
    /// sets of one size are joined a word at a time.
    pub fn union_with(&mut self, other: &TileSet) {
        if self.same_size(other) {
            for (a, b) in self.words.iter_mut().zip(&other.words) {
                *a |= *b;
            }
        } else {
            for pos in other.iter() {
                self.insert(pos);
            }
        }
    }

    /// Keeps only the members that `other` holds too. Two sets of one size
    /// are met a word at a time.
    pub fn intersect_with(&mut self, other: &TileSet) {
        if self.same_size(other) {
            for (a, b) in self.words.iter_mut().zip(&other.words) {
                *a &= *b;
            }
        } else {
            let gone: Vec<Pos> = self.iter().filter(|&pos| !other.contains(pos)).collect();
            for pos in gone {
                self.clear(pos);
            }
        }
    }

    /// Takes out every member that `other` holds. Two sets of one size are
    /// taken apart a word at a time.
    pub fn difference_with(&mut self, other: &TileSet) {
        if self.same_size(other) {
            for (a, b) in self.words.iter_mut().zip(&other.words) {
                *a &= !*b;
            }
        } else {
            for pos in other.iter() {
                self.clear(pos);
            }
        }
    }

    /// Adds the tiles of row `y` from `x0` to `x1`, both included, clipped
    /// to the map: a word at a time. Nothing when `x0 > x1` or `y` is off
    /// the map. Only the strike areas of `threat` use it, so it builds with
    /// them (`bots`).
    #[cfg(any(test, feature = "bots"))]
    pub(crate) fn insert_row_span(&mut self, y: i32, x0: i32, x1: i32) {
        let Some(y) = u16::try_from(y).ok().filter(|&y| y < self.height) else {
            return;
        };
        let x1 = x1.min(i32::from(self.width) - 1);
        let (Ok(x0), Ok(x1)) = (usize::try_from(x0.max(0)), usize::try_from(x1)) else {
            return;
        };
        if x0 > x1 {
            return;
        }
        let row = usize::from(y) * usize::from(self.width);
        let (first, last) = (row + x0, row + x1);
        let head = u64::MAX << (first % 64);
        let tail = u64::MAX >> (63 - last % 64);
        let Some(words) = self.words.get_mut(first / 64..=last / 64) else {
            return;
        };
        match words {
            [only] => *only |= head & tail,
            [start, middle @ .., end] => {
                *start |= head;
                middle.fill(u64::MAX);
                *end |= tail;
            }
            [] => {}
        }
    }

    /// Number of members.
    pub fn len(&self) -> usize {
        self.words.iter().map(|w| w.count_ones() as usize).sum()
    }

    /// Whether the set has no members.
    pub fn is_empty(&self) -> bool {
        self.words.iter().all(|&w| w == 0)
    }

    /// Every member, row-major.
    pub fn iter(&self) -> impl Iterator<Item = Pos> + '_ {
        Members {
            words: &self.words,
            next_word: 0,
            word: 0,
            width: usize::from(self.width),
            index: 0,
            x: 0,
            y: 0,
        }
    }

    /// Whether `other` is laid out as this set is: one width, one height.
    fn same_size(&self, other: &TileSet) -> bool {
        self.width == other.width && self.height == other.height
    }

    /// Takes `pos` out, if it is a member.
    fn clear(&mut self, pos: Pos) {
        if let Some((w, mask)) = self.bit(pos)
            && let Some(word) = self.words.get_mut(w)
        {
            *word &= !mask;
        }
    }

    /// The word index and bit mask of `pos`, or `None` outside the map.
    fn bit(&self, pos: Pos) -> Option<(usize, u64)> {
        let x = u16::try_from(pos.x).ok().filter(|&x| x < self.width)?;
        let y = u16::try_from(pos.y).ok().filter(|&y| y < self.height)?;
        let index = usize::from(y) * usize::from(self.width) + usize::from(x);
        Some((index / 64, 1 << (index % 64)))
    }
}

/// The members of a [`TileSet`], row-major: skips empty words, takes each
/// set bit by its trailing zeros, and moves `x` and `y` on from the last
/// member, dividing only when a member starts a new row.
struct Members<'a> {
    words: &'a [u64],
    /// The word after the one in `word`.
    next_word: usize,
    /// What is left of the current word: the members not yet given.
    word: u64,
    width: usize,
    /// The tile index of (`x`, `y`).
    index: usize,
    x: usize,
    y: usize,
}

impl Iterator for Members<'_> {
    type Item = Pos;

    fn next(&mut self) -> Option<Pos> {
        while self.word == 0 {
            self.word = *self.words.get(self.next_word)?;
            self.next_word += 1;
        }
        let index = (self.next_word - 1) * 64 + self.word.trailing_zeros() as usize;
        self.word &= self.word - 1;
        self.x += index - self.index;
        self.index = index;
        // `width` is not 0 here: a map of width 0 has no words.
        if self.x >= self.width {
            self.y += self.x / self.width;
            self.x %= self.width;
        }
        // Both fit: x < width and y < height, each at most u16::MAX.
        Some(Pos::new(
            i32::try_from(self.x).ok()?,
            i32::try_from(self.y).ok()?,
        ))
    }
}

#[cfg(test)]
mod tests {
    use alloc::collections::BTreeSet;
    use alloc::string::ToString;

    use proptest::prelude::*;

    use super::*;

    const NAMES: TerrainNames = TerrainNames::new(&["floor", "wall", "goal"]);

    #[test]
    fn a_terrains_name_and_its_id_round_trip() {
        for (i, &name) in NAMES.names().iter().enumerate() {
            let id = TerrainId(u16::try_from(i).unwrap());
            assert_eq!(NAMES.named(name), Some(id), "{name}");
            assert_eq!(NAMES.name(id), Some(name));
        }
        assert_eq!(NAMES.named("wall"), Some(TerrainId(1)));
    }

    #[test]
    fn an_unknown_name_or_id_is_none() {
        assert_eq!(NAMES.named("lava"), None);
        assert_eq!(NAMES.named(""), None);
        assert_eq!(NAMES.named("Wall"), None);
        assert_eq!(NAMES.name(TerrainId(3)), None);
        assert_eq!(TerrainNames::new(&[]).named("floor"), None);
    }

    #[test]
    fn opposite_negates_the_delta_and_twice_is_itself() {
        for dir in Dir::ALL {
            let (dx, dy) = dir.delta();
            assert_eq!(dir.opposite().delta(), (-dx, -dy), "{dir:?}");
            assert_ne!(dir.opposite(), dir);
            assert_eq!(dir.opposite().opposite(), dir);
        }
        assert_eq!(Dir::Right.opposite(), Dir::Left);
        assert_eq!(Dir::Down.opposite(), Dir::Up);
        assert_eq!(Dir::Left.opposite(), Dir::Right);
        assert_eq!(Dir::Up.opposite(), Dir::Down);
    }

    fn grid(w: u16, h: u16) -> Grid<u32> {
        let n = u32::from(w) * u32::from(h);
        Grid::from_cells(w, h, (0..n).collect()).unwrap_or_else(|| unreachable!())
    }

    fn p(x: i32, y: i32) -> Pos {
        Pos::new(x, y)
    }

    #[test]
    fn manhattan_distance() {
        assert_eq!(Pos::manhattan(Pos::new(0, 0), Pos::new(3, 4)), 7);
        assert_eq!(Pos::manhattan(Pos::new(3, 4), Pos::new(0, 0)), 7);
        assert_eq!(Pos::manhattan(Pos::new(-2, 5), Pos::new(1, 1)), 7);
        assert_eq!(Pos::manhattan(Pos::new(2, 2), Pos::new(2, 2)), 0);
    }

    #[test]
    fn step_follows_dir_delta() {
        let p = Pos::new(5, 5);
        assert_eq!(p.step(Dir::Right), Pos::new(6, 5));
        assert_eq!(p.step(Dir::Down), Pos::new(5, 6));
        assert_eq!(p.step(Dir::Left), Pos::new(4, 5));
        assert_eq!(p.step(Dir::Up), Pos::new(5, 4));
    }

    #[test]
    fn from_cells_checks_count() {
        assert!(Grid::from_cells(2, 3, vec![0; 6]).is_some());
        assert!(Grid::from_cells(2, 3, vec![0; 5]).is_none());
        assert!(Grid::from_cells(2, 3, vec![0; 7]).is_none());
        let g = Grid::from_cells(0, 0, Vec::<u8>::new());
        assert!(g.is_some_and(|g| !g.in_bounds(Pos::new(0, 0))));
    }

    #[test]
    fn dimensions_and_cells() {
        let g = grid(3, 2);
        assert_eq!((g.width(), g.height()), (3, 2));
        assert_eq!(g.cells(), &[0, 1, 2, 3, 4, 5]);
    }

    #[test]
    fn bounds_and_get() {
        let g = grid(3, 2);
        assert!(g.in_bounds(Pos::new(0, 0)));
        assert!(g.in_bounds(Pos::new(2, 1)));
        assert!(!g.in_bounds(Pos::new(3, 0)));
        assert!(!g.in_bounds(Pos::new(0, 2)));
        assert!(!g.in_bounds(Pos::new(-1, 0)));
        assert!(!g.in_bounds(Pos::new(0, -1)));
        assert_eq!(g.get(Pos::new(0, 0)), Some(&0));
        assert_eq!(g.get(Pos::new(2, 0)), Some(&2));
        assert_eq!(g.get(Pos::new(1, 1)), Some(&4));
        assert_eq!(g.get(Pos::new(2, 1)), Some(&5));
        assert_eq!(g.get(Pos::new(3, 0)), None);
        assert_eq!(g.get(Pos::new(-1, 1)), None);
    }

    #[test]
    fn filled_and_get_mut() {
        let mut g = Grid::filled(3, 2, 7u8);
        assert_eq!((g.width(), g.height()), (3, 2));
        assert_eq!(g.cells(), &[7; 6]);
        if let Some(c) = g.get_mut(Pos::new(2, 1)) {
            *c = 9;
        }
        if let Some(c) = g.get_mut(Pos::new(1, 0)) {
            *c = 5;
        }
        assert_eq!(g.cells(), &[7, 5, 7, 7, 7, 9]);
        assert!(g.get_mut(Pos::new(3, 0)).is_none());
        assert!(g.get_mut(Pos::new(0, -1)).is_none());
    }

    #[test]
    fn neighbors_in_fixed_order() {
        let g = grid(3, 3);
        let n: Vec<Pos> = g.neighbors4(Pos::new(1, 1)).collect();
        assert_eq!(
            n,
            [
                Pos::new(2, 1),
                Pos::new(1, 2),
                Pos::new(0, 1),
                Pos::new(1, 0)
            ]
        );
        let corner: Vec<Pos> = g.neighbors4(Pos::new(0, 0)).collect();
        assert_eq!(corner, [Pos::new(1, 0), Pos::new(0, 1)]);
        let far: Vec<Pos> = g.neighbors4(Pos::new(2, 2)).collect();
        assert_eq!(far, [Pos::new(1, 2), Pos::new(2, 1)]);
    }

    #[test]
    fn dir8_runs_clockwise_from_right_and_keeps_dirs_order() {
        let deltas: Vec<(i32, i32)> = Dir8::ALL.iter().map(|d| d.delta()).collect();
        assert_eq!(
            deltas,
            [
                (1, 0),
                (1, 1),
                (0, 1),
                (-1, 1),
                (-1, 0),
                (-1, -1),
                (0, -1),
                (1, -1)
            ]
        );
        let diagonal: Vec<bool> = Dir8::ALL.iter().map(|d| d.is_diagonal()).collect();
        assert_eq!(
            diagonal,
            [false, true, false, true, false, true, false, true]
        );
        // The straight ones are `Dir::ALL`, in its order, and `From` agrees.
        let straight: Vec<Dir8> = Dir8::ALL.into_iter().filter(|d| !d.is_diagonal()).collect();
        assert_eq!(straight, Dir::ALL.map(Dir8::from));
        for dir in Dir::ALL {
            assert_eq!(Dir8::from(dir).delta(), dir.delta(), "{dir:?}");
        }
        assert_eq!(Dir8::ALL.iter().collect::<BTreeSet<_>>().len(), 8);
    }

    #[test]
    fn step8_follows_the_delta_and_chebyshev_counts_king_steps() {
        let o = p(5, 5);
        assert_eq!(o.step8(Dir8::DownRight), p(6, 6));
        assert_eq!(o.step8(Dir8::UpLeft), p(4, 4));
        assert_eq!(o.step8(Dir8::DownLeft), p(4, 6));
        assert_eq!(o.step8(Dir8::UpRight), p(6, 4));
        for dir in Dir::ALL {
            assert_eq!(o.step8(dir.into()), o.step(dir));
        }
        for dir in Dir8::ALL {
            assert_eq!(Pos::chebyshev(o, o.step8(dir)), 1, "{dir:?}");
        }
        assert_eq!(Pos::chebyshev(p(0, 0), p(3, 4)), 4);
        assert_eq!(Pos::chebyshev(p(3, -4), p(0, 0)), 4);
        assert_eq!(Pos::chebyshev(p(-2, 5), p(1, 1)), 4);
        assert_eq!(Pos::chebyshev(p(2, 2), p(2, 2)), 0);
        assert_eq!(Pos::chebyshev(p(i32::MIN, 0), p(i32::MAX, 0)), u32::MAX);
    }

    #[test]
    fn neighbors8_in_fixed_order() {
        let g = grid(3, 3);
        let middle: Vec<Pos> = g.neighbors8(p(1, 1)).collect();
        assert_eq!(
            middle,
            [
                p(2, 1),
                p(2, 2),
                p(1, 2),
                p(0, 2),
                p(0, 1),
                p(0, 0),
                p(1, 0),
                p(2, 0)
            ]
        );
        let corner: Vec<Pos> = g.neighbors8(p(0, 0)).collect();
        assert_eq!(corner, [p(1, 0), p(1, 1), p(0, 1)]);
        let far: Vec<Pos> = g.neighbors8(p(2, 2)).collect();
        assert_eq!(far, [p(1, 2), p(1, 1), p(2, 1)]);
        assert_eq!(g.neighbors8(p(3, 3)).collect::<Vec<_>>(), [p(2, 2)]);
    }

    #[test]
    fn positions_are_row_major() {
        let g = grid(2, 2);
        let p: Vec<Pos> = g.positions().collect();
        assert_eq!(
            p,
            [
                Pos::new(0, 0),
                Pos::new(1, 0),
                Pos::new(0, 1),
                Pos::new(1, 1)
            ]
        );
        for (pos, cell) in g.positions().zip(g.cells()) {
            assert_eq!(g.get(pos), Some(cell));
        }
    }

    #[test]
    fn map_keeps_the_size_and_the_order() {
        let g = grid(3, 2);
        let mut seen = Vec::new();
        let m = g.map(|&c| {
            seen.push(c);
            i64::from(c) * 10 - 1
        });
        assert_eq!((m.width(), m.height()), (3, 2));
        assert_eq!(m.cells(), [-1, 9, 19, 29, 39, 49]);
        assert_eq!(seen, g.cells(), "row-major, once each");
        for pos in g.positions() {
            assert_eq!(
                m.get(pos).copied(),
                g.get(pos).map(|&c| i64::from(c) * 10 - 1)
            );
        }
        let empty: Grid<u8> = Grid::filled(0, 4, 1);
        let mapped = empty.map(|_| 'x');
        assert_eq!(
            (mapped.width(), mapped.height(), mapped.cells()),
            (0, 4, &[][..])
        );
    }

    #[test]
    fn grid_serde_round_trips_and_checks_the_cell_count() {
        let g = grid(3, 2);
        let text = ron::to_string(&g).unwrap();
        assert_eq!(text, "(width:3,height:2,cells:[0,1,2,3,4,5])");
        assert_eq!(ron::from_str::<Grid<u32>>(&text).unwrap(), g);
        let bad = ron::from_str::<Grid<u32>>("(width:3,height:2,cells:[0,1])");
        assert!(bad.unwrap_err().to_string().contains("not width × height"));
        assert_eq!(ron::from_str::<Pos>("(x:-1,y:4)").unwrap(), Pos::new(-1, 4));
    }

    #[test]
    fn tile_set_basics() {
        let mut set = TileSet::new(10, 10);
        assert_eq!((set.width(), set.height()), (10, 10));
        assert!(set.is_empty(), "{set:?}");
        assert_eq!(set.len(), 0);
        assert!(set.insert(p(4, 6)));
        assert!(!set.insert(p(4, 6)));
        assert!(set.insert(p(3, 6)));
        assert!(set.insert(p(9, 9)));
        assert!(set.insert(p(0, 0)));
        for outside in [p(-1, 0), p(10, 0), p(0, 10), p(0, -1), p(10, 10)] {
            assert!(!set.insert(outside));
            assert!(!set.contains(outside));
        }
        assert!(!set.is_empty(), "{set:?}");
        assert_eq!(set.len(), 4);
        assert!(set.contains(p(4, 6)));
        assert!(set.contains(p(3, 6)));
        assert!(!set.contains(p(5, 6)));
        assert!(!set.contains(p(6, 4)));
        // Row-major, across the 64-bit word boundary (index 63 | 64).
        let members: Vec<Pos> = set.iter().collect();
        assert_eq!(members, [p(0, 0), p(3, 6), p(4, 6), p(9, 9)]);
    }

    #[test]
    fn tile_set_word_boundaries() {
        // 3 × 43 = 129 tiles: three words, the last with one bit.
        let mut set = TileSet::new(3, 43);
        let all: Vec<Pos> = (0..43).flat_map(|y| (0..3).map(move |x| p(x, y))).collect();
        for &pos in &all {
            assert!(set.insert(pos));
        }
        assert_eq!(set.len(), 129);
        assert_eq!(set.iter().collect::<Vec<_>>(), all);
        assert!(!set.contains(p(0, 43)));
        let found = TileSet::new(0, 0);
        assert!(found.is_empty(), "{found:?}");
        assert_eq!(TileSet::new(0, 5).iter().count(), 0);
    }

    #[test]
    fn tile_set_union() {
        let mut a = TileSet::new(3, 2);
        a.insert(p(0, 0));
        let mut b = TileSet::new(4, 4);
        b.insert(p(2, 1));
        b.insert(p(3, 3)); // Outside `a`'s map: dropped.
        b.insert(p(0, 0));
        a.union_with(&b);
        assert_eq!(a.iter().collect::<Vec<_>>(), [p(0, 0), p(2, 1)]);
        assert_eq!(a.len(), 2);
        // One width, another height: the rows past `a`'s are dropped, not
        // ORed into the bits after its last tile.
        let mut taller = TileSet::new(3, 4);
        taller.insert(p(1, 3));
        a.union_with(&taller);
        assert_eq!(a.iter().collect::<Vec<_>>(), [p(0, 0), p(2, 1)]);
    }

    #[test]
    fn a_one_tile_set_unions_meets_and_spans() {
        let mut a = TileSet::new(1, 1);
        let mut b = TileSet::new(1, 1);
        b.insert_row_span(0, -5, 5);
        assert_eq!(b.iter().collect::<Vec<_>>(), [p(0, 0)]);
        a.intersect_with(&b);
        assert!(a.is_empty(), "{a:?}");
        a.union_with(&b);
        assert_eq!(a, b);
        a.difference_with(&b);
        assert!(a.is_empty(), "{a:?}");
        for (y, x0, x1) in [(1, 0, 0), (-1, 0, 0), (0, 1, 3), (0, -3, -1), (0, 0, -1)] {
            a.insert_row_span(y, x0, x1);
        }
        assert!(a.is_empty(), "{a:?}");
    }

    #[test]
    fn a_row_across_a_word_boundary() {
        // 65 wide: row 0 is bits 0..=64, so its last tile opens word 1,
        // and row 1 runs on from bit 65.
        let mut set = TileSet::new(65, 3);
        set.insert_row_span(0, 60, 70);
        set.insert_row_span(1, -1, 1);
        let members: Vec<Pos> = set.iter().collect();
        let expected: Vec<Pos> = (60..65)
            .map(|x| p(x, 0))
            .chain((0..2).map(|x| p(x, 1)))
            .collect();
        assert_eq!(members, expected);
        let mut whole = TileSet::new(65, 3);
        whole.insert_row_span(2, 0, 64);
        whole.insert_row_span(1, 0, 64);
        assert_eq!(whole.len(), 130);
        assert!(!whole.contains(p(0, 0)));
        assert!(whole.contains(p(64, 2)));
    }

    #[test]
    fn iter_skips_an_empty_word_between_members() {
        // 10 × 20 = 200 tiles over four words; word 1 (tiles 64..128) is empty.
        let mut set = TileSet::new(10, 20);
        for pos in [p(3, 6), p(9, 0), p(8, 12), p(9, 19)] {
            set.insert(pos);
        }
        assert_eq!(set.words.get(1), Some(&0));
        assert_eq!(
            set.iter().collect::<Vec<_>>(),
            [p(9, 0), p(3, 6), p(8, 12), p(9, 19)]
        );
        let other = TileSet::new(10, 20);
        let mut met = set.clone();
        met.intersect_with(&other);
        assert!(met.is_empty(), "{met:?}");
    }

    proptest! {
        #[test]
        fn neighbors_stay_in_bounds(w in 0u16..20, h in 0u16..20, x in -3i32..25, y in -3i32..25) {
            let g = grid(w, h);
            let pos = Pos::new(x, y);
            for n in g.neighbors4(pos) {
                prop_assert!(g.in_bounds(n));
                prop_assert_eq!(Pos::manhattan(pos, n), 1);
            }
            if g.in_bounds(pos) {
                let expected = Dir::ALL.iter().filter(|&&d| g.in_bounds(pos.step(d))).count();
                prop_assert_eq!(g.neighbors4(pos).count(), expected);
            }
            for n in g.neighbors8(pos) {
                prop_assert!(g.in_bounds(n));
                prop_assert_eq!(Pos::chebyshev(pos, n), 1);
            }
            let expected = Dir8::ALL.iter().filter(|&&d| g.in_bounds(pos.step8(d))).count();
            prop_assert_eq!(g.neighbors8(pos).count(), expected);
        }

        #[test]
        fn tile_set_matches_a_btree_set(
            w in 0u16..20,
            h in 0u16..20,
            ops in prop::collection::vec((-2i32..22, -2i32..22), 0..60),
        ) {
            let mut set = TileSet::new(w, h);
            let mut model = BTreeSet::new();
            for (x, y) in ops {
                let pos = p(x, y);
                let inside = x >= 0 && y >= 0 && x < i32::from(w) && y < i32::from(h);
                let added = inside && model.insert((y, x));
                prop_assert_eq!(set.insert(pos), added);
            }
            prop_assert_eq!(set.len(), model.len());
            prop_assert_eq!(set.is_empty(), model.is_empty());
            let members: Vec<(i32, i32)> = set.iter().map(|q| (q.y, q.x)).collect();
            prop_assert_eq!(members, model.into_iter().collect::<Vec<_>>());
        }

        /// Spans, unions, meets and differences of two sets, of one size or
        /// two, against a `BTreeSet` of `(y, x)`: rows of up to 140 tiles
        /// cross one or two word boundaries.
        #[test]
        fn tile_set_ops_match_a_btree_set(
            (w, h) in (0u16..140, 0u16..6),
            (other_w, other_h) in (prop::option::of(0u16..140), prop::option::of(0u16..6)),
            spans in prop::collection::vec((-2i32..8, -3i32..145, -3i32..145), 0..6),
            other_spans in prop::collection::vec((-2i32..8, -3i32..145, -3i32..145), 0..6),
            op in 0u8..3,
        ) {
            // Each side of the other set is this one's half the time, so one
            // size, one side alike and two sizes all come up.
            let (ow, oh) = (other_w.unwrap_or(w), other_h.unwrap_or(h));
            let span_model = |w: u16, h: u16, spans: &[(i32, i32, i32)]| {
                let mut set = TileSet::new(w, h);
                let mut model = BTreeSet::new();
                for &(y, x0, x1) in spans {
                    set.insert_row_span(y, x0, x1);
                    if (0..i32::from(h)).contains(&y) {
                        model.extend((x0.max(0)..=x1.min(i32::from(w) - 1)).map(|x| (y, x)));
                    }
                }
                (set, model)
            };
            let (mut set, model) = span_model(w, h, &spans);
            let (other, other_model) = span_model(ow, oh, &other_spans);
            let members = |set: &TileSet| set.iter().map(|q| (q.y, q.x)).collect::<Vec<_>>();
            prop_assert_eq!(members(&set), model.iter().copied().collect::<Vec<_>>());
            prop_assert_eq!(set.len(), model.len());
            let expected: BTreeSet<(i32, i32)> = match op {
                0 => {
                    set.union_with(&other);
                    let inside = |&&(y, x): &&(i32, i32)| x < i32::from(w) && y < i32::from(h);
                    model.union(&other_model.iter().filter(inside).copied().collect()).copied().collect()
                }
                1 => {
                    set.intersect_with(&other);
                    model.intersection(&other_model).copied().collect()
                }
                _ => {
                    set.difference_with(&other);
                    model.difference(&other_model).copied().collect()
                }
            };
            prop_assert_eq!(members(&set), expected.iter().copied().collect::<Vec<_>>());
            prop_assert_eq!(set.len(), expected.len());
            prop_assert_eq!((set.width(), set.height()), (w, h));
        }
    }
}
