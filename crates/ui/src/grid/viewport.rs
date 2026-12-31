//! A cursor on a map bigger than the screen: the [`Viewport`] keeps the
//! [`Cursor`], the [`Camera`], the view's size and the map's together, so
//! a move scrolls the camera by itself; [`cycle`] picks the next of a set
//! of tiles to jump to.
//!
//! All of it is a screen's view, never the rules' state: no rule reads it.

use shuyi_core::{Dir, Pos};

use super::{Camera, Cursor};

/// The cursor and the camera over one map, shown in a view of a number of
/// tiles (across, down). Its moves keep the camera following the cursor.
///
/// A view of 0 or fewer tiles shows nothing and breaks nothing:
/// [`refit`](Self::refit) it to a real size and the cursor shows again.
///
/// # Example
///
/// ```
/// use shuyi_core::{Dir, Pos};
/// use shuyi_ui::grid::{Viewport, cycle};
///
/// let mut port = Viewport::new(Pos::new(0, 0), (40, 30), (12, 8));
/// assert!(!port.step(Dir::Left)); // the map's edge
/// for _ in 0..11 {
///     assert!(port.step(Dir::Right));
/// }
/// assert_eq!(port.camera.origin, Pos::new(3, 0)); // scrolled to keep up
/// let units = [Pos::new(30, 20), Pos::new(2, 1)];
/// port.jump(cycle(&units, port.cursor.pos, true).unwrap());
/// assert_eq!(port.cursor.pos, Pos::new(2, 1));
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct Viewport {
    /// The cursor.
    pub cursor: Cursor,
    /// The camera.
    pub camera: Camera,
    view: (i32, i32),
    map: (u16, u16),
    margin: i32,
}

impl Viewport {
    /// The cursor on `at` of a `map` (across, down), shown in a view of
    /// `view` tiles, the camera centred on it as far as the map allows.
    /// The margin is [`Camera::MARGIN`].
    pub fn new(at: Pos, map: (u16, u16), view: (i32, i32)) -> Self {
        Self {
            cursor: Cursor::new(at),
            camera: Camera::centered_on(at, map.0, map.1, view),
            view,
            map,
            margin: Camera::MARGIN,
        }
    }

    /// The same, its camera keeping the cursor `margin` tiles from the
    /// view's edges ([`Camera::follow`]'s margin).
    #[must_use]
    pub fn with_margin(mut self, margin: i32) -> Self {
        self.margin = margin;
        self
    }

    /// The view's size in tiles, across and down.
    pub fn view(&self) -> (i32, i32) {
        self.view
    }

    /// The map's size in tiles, across and down.
    pub fn map(&self) -> (u16, u16) {
        self.map
    }

    /// Moves the cursor one tile `dir` ([`Cursor::step`]), and the camera
    /// after it. Returns whether it moved: at the map's edge it doesn't,
    /// and nothing changes.
    pub fn step(&mut self, dir: Dir) -> bool {
        let moved = self.cursor.step(dir, self.map.0, self.map.1);
        if moved {
            self.follow(self.cursor.pos);
        }
        moved
    }

    /// Jumps the cursor to `pos` ([`Cursor::jump`]), and the camera after
    /// it.
    pub fn jump(&mut self, pos: Pos) {
        self.cursor.jump(pos);
        self.follow(pos);
    }

    /// Scrolls the camera alone after `pos`, such as a piece walking.
    pub fn follow(&mut self, pos: Pos) {
        self.camera = self.followed(pos);
    }

    /// Where [`follow`](Self::follow) would put the camera; nothing moves.
    #[must_use]
    pub fn followed(&self, pos: Pos) -> Camera {
        let mut camera = self.camera;
        camera.follow(pos, self.map.0, self.map.1, self.view, self.margin);
        camera
    }

    /// The camera centred on `pos` as far as the map allows; nothing
    /// moves.
    #[must_use]
    pub fn centered(&self, pos: Pos) -> Camera {
        Camera::centered_on(pos, self.map.0, self.map.1, self.view)
    }

    /// Takes a view of a new size, the camera centred on the cursor.
    /// Returns `false`, changing nothing, if the size is the same.
    pub fn refit(&mut self, view: (i32, i32)) -> bool {
        if view == self.view {
            return false;
        }
        self.view = view;
        self.camera = self.centered(self.cursor.pos);
        true
    }

    /// Advances the cursor's pulse by `dt` seconds ([`Cursor::tick`]).
    pub fn tick(&mut self, dt: f32) {
        self.cursor.tick(dt);
    }
}

/// The next of `tiles` after `from` in reading order (row by row, left to
/// right), or, not `forward`, the last before it, wrapping at the ends.
/// The tiles needn't be sorted, and `from` needn't be one of them. `None`
/// for no tiles; one tile is always the answer.
pub fn cycle(tiles: &[Pos], from: Pos, forward: bool) -> Option<Pos> {
    let order = |tile: &Pos| (tile.y, tile.x);
    let from = order(&from);
    let all = tiles.iter().copied();
    if forward {
        let after = all.clone().filter(|tile| order(tile) > from);
        after.min_by_key(order).or_else(|| all.min_by_key(order))
    } else {
        let before = all.clone().filter(|tile| order(tile) < from);
        before.max_by_key(order).or_else(|| all.max_by_key(order))
    }
}

#[cfg(test)]
mod tests;
