//! Which widget of a laid-out screen has the focus, and where a direction
//! takes it: a [`FocusMap`] works the moves out from where the widgets sit
//! in a [`Layout`], and a [`Focus`] over it holds the widget that has the
//! focus now.
//!
//! **The focused widget gets each direction first, and only one it leaves
//! unused goes to [`Focus::pass`].** A widget says so itself: its
//! [`handle`](crate::widgets::Widget::handle) answers
//! [`Handled::Unused`](crate::widgets::Handled::Unused), and never for a
//! direction it [`keeps`](crate::widgets::Widget::keeps). With a `Menu`'s
//! own `handle`, a direction is unused when its `focus()` is the same after
//! as before. The screen shows the focus by setting
//! [`MenuView::active`](crate::widgets::MenuView::active), or
//! [`PaintCtx::focused`](crate::widgets::PaintCtx::focused) for any widget,
//! from [`Focus::at`].
//!
//! Two menus side by side, with the pointer:
//!
//! ```
//! use shuyi_assets::keymap::{ActionSet, UiAction};
//! use shuyi_ui::FrameInput;
//! use shuyi_ui::audio::MenuSound;
//! use shuyi_ui::focus::{Focus, FocusMap, FocusNode};
//! use shuyi_ui::frame::WidgetKey;
//! use shuyi_ui::layout::{Node, NodeKey, Style, layout_widgets};
//! use shuyi_ui::toy::{self, Action, Toy, ToyCtx};
//! use shuyi_ui::widgets::{Handled, Menu, MenuItem, MenuView, Size, Widget, WidgetInput};
//!
//! /// A shop: what it sells, and the bag beside it.
//! struct Shop {
//!     menus: [Menu; 2],
//!     focus: Focus,
//! }
//!
//! /// Menu `i`'s place in the layout: its widget key's number.
//! fn node(i: u16) -> NodeKey {
//!     NodeKey(i)
//! }
//!
//! impl Shop {
//!     fn new(ctx: &ToyCtx) -> Self {
//!         let menu = |key, items: [&str; 2]| {
//!             Menu::new(items.map(MenuItem::new).to_vec()).keyed(WidgetKey(key))
//!         };
//!         let menus = [menu(0, ["Hoe", "Can"]), menu(1, ["Turnip", "Melon"])];
//!         let tree = Node::new(
//!             Style::row().with_gap(1),
//!             vec![Node::widget(node(0)), Node::widget(node(1))],
//!         );
//!         let widgets: [(NodeKey, &dyn Widget<Toy>); 2] =
//!             [(node(0), &menus[0]), (node(1), &menus[1])];
//!         let places = layout_widgets(ctx, &tree, Size { w: 40, h: 8 }, &widgets);
//!         let nodes = widgets.map(|(key, menu)| FocusNode::new(key).keeps(menu.keeps()));
//!         let map = FocusMap::new(&places, nodes.to_vec()).expect("two menus side by side");
//!         Self { focus: Focus::new(map), menus }
//!     }
//!
//!     fn update(&mut self, ctx: &mut ToyCtx, input: &FrameInput<Action>) {
//!         // The pointer takes the focus to the menu it is over, then the
//!         // menus take it.
//!         self.focus.point(input.pointer(), |widget| Some(node(widget.0)));
//!         for menu in &mut self.menus {
//!             Widget::handle(menu, ctx, &WidgetInput::new(None, input.pointer()));
//!         }
//!         for &action in &input.actions {
//!             let Some(at) = self.focus.at() else { return };
//!             let menu = &mut self.menus[usize::from(at.0)];
//!             let handled = Widget::handle(menu, ctx, &WidgetInput::new(Some(action), None));
//!             let dir = action.ui().and_then(UiAction::dir);
//!             if let (Handled::Unused, Some(dir)) = (handled, dir)
//!                 && self.focus.pass(dir)
//!             {
//!                 ctx.audio.menu(MenuSound::Move);
//!             }
//!         }
//!     }
//!
//!     fn views(&self) -> [MenuView; 2] {
//!         [0, 1].map(|i| {
//!             let mut view = self.menus[usize::from(i)].view();
//!             view.active = self.focus.at() == Some(node(i));
//!             view
//!         })
//!     }
//! }
//!
//! let mut ctx = toy::ctx();
//! let mut shop = Shop::new(&ctx);
//! let press = |actions: &[Action]| FrameInput::new(actions.to_vec(), 1.0 / 60.0, vec![]);
//! shop.update(&mut ctx, &press(&[Action::CursorDown, Action::CursorRight]));
//! assert_eq!(shop.focus.at(), Some(node(1)));
//! assert_eq!(shop.views().map(|view| view.active), [false, true]);
//! assert_eq!(shop.menus[0].focus(), 1, "the menu left keeps its own place");
//! assert_eq!(shop.focus.map().unreachable(), []);
//! ```

use alloc::collections::{BTreeMap, BTreeSet};

use shuyi_core::Dir;

use crate::frame::glyph_buffer::Rect;
use crate::frame::hit::WidgetKey;
use crate::input::pointer::PointerInput;
use crate::layout::{Layout, NodeKey};
use crate::prelude::*;

/// A node of a layout that takes the focus: the directions its widget
/// keeps, and the neighbours set by hand.
///
/// Kind 8 of ADR-0039: its fields are private.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct FocusNode {
    key: NodeKey,
    keeps: BTreeSet<Dir>,
    neighbours: BTreeMap<Dir, NodeKey>,
}

impl FocusNode {
    /// The node of `key`, which gives every direction away and has no
    /// neighbour set by hand.
    pub const fn new(key: NodeKey) -> Self {
        Self {
            key,
            keeps: BTreeSet::new(),
            neighbours: BTreeMap::new(),
        }
    }

    /// The same node, its widget using `dirs` itself and never giving them
    /// away ([`Widget::keeps`](crate::widgets::Widget::keeps)): Up and Down
    /// for a menu that wraps.
    #[must_use]
    pub fn keeps(mut self, dirs: &[Dir]) -> Self {
        self.keeps = dirs.iter().copied().collect();
        self
    }

    /// The same node with `dir` leading to the node of `key`, wherever the
    /// two sit. Passed over while that node has no room on the screen.
    #[must_use]
    pub fn neighbour(mut self, dir: Dir, key: NodeKey) -> Self {
        self.neighbours.insert(dir, key);
        self
    }

    /// Its node's key.
    pub const fn key(&self) -> NodeKey {
        self.key
    }
}

/// Why a [`FocusMap`] can't be made.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum FocusError {
    /// The layout has no node of this key.
    #[error("the layout has no {0:?}")]
    Unplaced(NodeKey),
    /// The key is listed twice.
    #[error("{0:?} is listed twice")]
    Twice(NodeKey),
    /// A neighbour set by hand is the node itself, or isn't listed.
    #[error("the {dir:?} neighbour of {node:?} is {neighbour:?}, which is not another node listed")]
    Neighbour {
        /// The node it is set on.
        node: NodeKey,
        /// The direction it is set for.
        dir: Dir,
        /// The neighbour.
        neighbour: NodeKey,
    },
    /// The two nodes overlap: of a panel and a menu in it, only the menu
    /// takes the focus.
    #[error("{0:?} and {1:?} overlap: only one of them can take the focus")]
    Overlap(NodeKey, NodeKey),
}

/// A [`FocusNode`] and its rectangle.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Placed {
    node: FocusNode,
    rect: Rect,
}

/// Where the focus is, as an index in the map's nodes, and the way back: the
/// direction that returns to the node it came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Place {
    at: usize,
    back: Option<(Dir, usize)>,
}

impl Place {
    /// On node `at`, with no way back.
    const fn on(at: usize) -> Self {
        Self { at, back: None }
    }
}

/// A rectangle seen along a direction: its near and its far edge, growing
/// that way, and its two edges across. In `i64`, so no edge overflows.
struct Seen {
    near: i64,
    far: i64,
    across: (i64, i64),
}

impl Seen {
    fn new(rect: Rect, dir: Dir) -> Self {
        let edges = |start: i32, len: i32| (i64::from(start), i64::from(start) + i64::from(len));
        let (x, y) = (edges(rect.x, rect.w), edges(rect.y, rect.h));
        let ((near, far), across) = match dir {
            Dir::Right => (x, y),
            Dir::Down => (y, x),
            Dir::Left => ((-x.1, -x.0), y),
            Dir::Up => ((-y.1, -y.0), x),
        };
        Self { near, far, across }
    }

    /// Units the two share across the direction; the gap between them,
    /// negated, when they share none.
    fn shared(&self, other: &Self) -> i64 {
        self.across.1.min(other.across.1) - self.across.0.max(other.across.0)
    }
}

/// Where each direction takes the focus between the widgets of a layout,
/// worked out from where they sit.
///
/// The nodes' order breaks ties: give them as the tree has them.
///
/// Kind 8 of ADR-0039: its fields are private.
///
/// ```
/// use shuyi_core::Dir;
/// use shuyi_ui::focus::{FocusError, FocusMap, FocusNode};
/// use shuyi_ui::layout::{Node, NodeKey, Style, layout};
/// use shuyi_ui::widgets::Size;
///
/// // A list beside a panel.
/// let [list, panel] = [NodeKey(0), NodeKey(1)];
/// let part = |key, h| Node::leaf(Size { w: 8, h }).keyed(key);
/// let tree = Node::new(Style::row().with_gap(1), vec![part(list, 9), part(panel, 4)]);
/// let places = layout(&tree, Size { w: 20, h: 9 });
/// let map = FocusMap::new(&places, vec![FocusNode::new(list), FocusNode::new(panel)])?;
/// assert_eq!(map.first(), Some(list));
/// assert_eq!(map.next(list, Dir::Right), Some(panel));
/// assert_eq!(map.next(panel, Dir::Right), None);
/// assert_eq!(map.wrapping().next(panel, Dir::Right), Some(list));
/// # Ok::<(), FocusError>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct FocusMap {
    nodes: Vec<Placed>,
    wraps: bool,
}

impl FocusMap {
    /// The map of `nodes` where `layout` places them.
    ///
    /// # Errors
    ///
    /// A key the layout doesn't hold or that is listed twice, a neighbour
    /// that isn't another of `nodes`, or two nodes that overlap.
    pub fn new(layout: &Layout, nodes: Vec<FocusNode>) -> Result<Self, FocusError> {
        let mut placed: Vec<Placed> = Vec::with_capacity(nodes.len());
        for node in nodes {
            let key = node.key;
            let rect = layout.get(key).ok_or(FocusError::Unplaced(key))?;
            for other in &placed {
                if other.node.key == key {
                    return Err(FocusError::Twice(key));
                }
                if other.rect.intersect(&rect).is_some() {
                    return Err(FocusError::Overlap(other.node.key, key));
                }
            }
            placed.push(Placed { node, rect });
        }
        let map = Self {
            nodes: placed,
            wraps: false,
        };
        for Placed { node, .. } in &map.nodes {
            for (&dir, &neighbour) in &node.neighbours {
                if neighbour == node.key || map.index(neighbour).is_none() {
                    return Err(FocusError::Neighbour {
                        node: node.key,
                        dir,
                        neighbour,
                    });
                }
            }
        }
        Ok(map)
    }

    /// The same map, where a move past the last node of a line comes round
    /// to the first.
    #[must_use]
    pub fn wrapping(mut self) -> Self {
        self.wraps = true;
        self
    }

    /// The first node with room on the screen: one whose rectangle isn't
    /// empty.
    pub fn first(&self) -> Option<NodeKey> {
        self.first_shown().map(|at| self.key(at))
    }

    /// Where `dir` leads from the node of `from`, by the first of these that
    /// gives a node with room on the screen:
    ///
    /// 1. the neighbour set by hand;
    /// 2. of the nodes wholly beyond its edge that way, one level with it
    ///    before one that isn't, then the nearest (the gap along the
    ///    direction and the gap across it, added), then the one level with
    ///    it over the most units, then the first listed;
    /// 3. on a [`wrapping`](Self::wrapping) map, of the nodes level with it,
    ///    the one furthest the other way;
    /// 4. none.
    ///
    /// It doesn't ask whether the node keeps `dir`, nor know the way back:
    /// [`Focus::pass`] does.
    pub fn next(&self, from: NodeKey, dir: Dir) -> Option<NodeKey> {
        let from = self.index(from)?;
        let to = self.by_hand(from, dir).or_else(|| self.by_place(from, dir));
        to.map(|to| self.key(to))
    }

    /// The nodes no sequence of directions gives the focus, starting on
    /// [`first`](Self::first), in the nodes' order: for a test to hold
    /// empty. The directions move as [`Focus::pass`] does, so a direction a
    /// node keeps leads nowhere. A node cut off the screen is listed.
    pub fn unreachable(&self) -> Vec<NodeKey> {
        let mut open: Vec<Place> = self.first_shown().map(Place::on).into_iter().collect();
        // The way back can hide a node from a direction, so a node is looked
        // at once for each way into it.
        let mut seen = BTreeSet::new();
        while let Some(place) = open.pop() {
            if seen.insert(place) {
                open.extend(Dir::ALL.iter().filter_map(|&dir| self.step(place, dir)));
            }
        }
        let reached: BTreeSet<usize> = seen.iter().map(|place| place.at).collect();
        let left = (0..self.nodes.len()).filter(|at| !reached.contains(at));
        left.map(|at| self.key(at)).collect()
    }

    /// Where `dir` takes the focus from `place`, if it moves: nowhere if the
    /// node keeps `dir`, else the neighbour set by hand, the way back, and
    /// where the nodes sit, in that order.
    fn step(&self, place: Place, dir: Dir) -> Option<Place> {
        let Place { at, back } = place;
        if self.nodes[at].node.keeps.contains(&dir) {
            return None;
        }
        let back = back
            .filter(|&(way, to)| way == dir && self.beyond(at, to, dir).is_some())
            .map(|(_, to)| to);
        let to = self
            .by_hand(at, dir)
            .or(back)
            .or_else(|| self.by_place(at, dir))?;
        Some(Place {
            at: to,
            back: Some((dir.opposite(), at)),
        })
    }

    fn key(&self, at: usize) -> NodeKey {
        self.nodes[at].node.key
    }

    fn index(&self, key: NodeKey) -> Option<usize> {
        self.nodes.iter().position(|n| n.node.key == key)
    }

    /// The node of `key`, if it has room on the screen.
    fn shown(&self, key: NodeKey) -> Option<usize> {
        self.index(key).filter(|&at| self.has_room(at))
    }

    fn first_shown(&self) -> Option<usize> {
        (0..self.nodes.len()).find(|&at| self.has_room(at))
    }

    fn has_room(&self, at: usize) -> bool {
        !self.nodes[at].rect.is_empty()
    }

    /// The neighbour set by hand.
    fn by_hand(&self, from: usize, dir: Dir) -> Option<usize> {
        self.shown(*self.nodes[from].node.neighbours.get(&dir)?)
    }

    /// Nodes `from` and `to` seen along `dir`, if `to` is wholly beyond.
    fn beyond(&self, from: usize, to: usize, dir: Dir) -> Option<(Seen, Seen)> {
        let [here, there] = [from, to].map(|at| Seen::new(self.nodes[at].rect, dir));
        (there.near >= here.far).then_some((here, there))
    }

    /// The best node beyond `from`, or round the line on a wrapping map.
    fn by_place(&self, from: usize, dir: Dir) -> Option<usize> {
        let others = || (0..self.nodes.len()).filter(|&to| to != from && self.has_room(to));
        let best = others()
            .filter_map(|to| {
                let (here, there) = self.beyond(from, to, dir)?;
                let shared = here.shared(&there);
                // Where it starts stands for the gap along: each is measured
                // from the same edge. Plus the gap across.
                let distance = there.near + (-shared).max(0);
                Some(((shared <= 0, distance, -shared.max(0)), to))
            })
            // The first listed of those equally good.
            .min()
            .map(|(_, to)| to);
        if best.is_some() || !self.wraps {
            return best;
        }
        let here = Seen::new(self.nodes[from].rect, dir);
        others()
            .map(|to| (Seen::new(self.nodes[to].rect, dir), to))
            .filter(|(there, _)| here.shared(there) > 0)
            .min_by_key(|(there, _)| there.near)
            .map(|(_, to)| to)
    }
}

/// Which widget of a screen has the focus. The module's docs show a screen
/// that uses one.
///
/// Kind 8 of ADR-0039: its fields are private.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Focus {
    map: FocusMap,
    place: Option<Place>,
}

impl Focus {
    /// The focus on `map`'s [`first`](FocusMap::first) node.
    pub fn new(map: FocusMap) -> Self {
        Self {
            place: map.first_shown().map(Place::on),
            map,
        }
    }

    /// The node with the focus: `None` only when none has room on the
    /// screen.
    pub fn at(&self) -> Option<NodeKey> {
        self.place.map(|place| self.map.key(place.at))
    }

    /// The map it moves on.
    pub const fn map(&self) -> &FocusMap {
        &self.map
    }

    /// Gives the node of `key` the focus, and forgets the way back.
    /// `false`, and nothing changes, for a key that isn't in the map or has
    /// no room on the screen.
    pub fn set(&mut self, key: NodeKey) -> bool {
        let Some(at) = self.map.shown(key) else {
            return false;
        };
        self.place = Some(Place::on(at));
        true
    }

    /// Moves the focus by `dir`, which the focused widget left unused.
    /// Returns whether it moved, so the screen plays
    /// [`MenuSound::Move`](crate::audio::MenuSound::Move).
    ///
    /// A direction the node [keeps](FocusNode::keeps) never moves it. The
    /// one opposite to the last move goes back where that move came from, if
    /// that is the way it lies: down from the second tab to the page, then
    /// up, is the second tab again. A neighbour set by hand comes before the
    /// way back, and every other direction goes as [`FocusMap::next`] says.
    pub fn pass(&mut self, dir: Dir) -> bool {
        let next = self.place.and_then(|place| self.map.step(place, dir));
        if next.is_some() {
            self.place = next;
        }
        next.is_some()
    }

    /// Gives the focus to the widget the frame's pointer moved over or
    /// clicked, `node` saying which node a widget key is. Returns whether
    /// the focus moved. A pointer that stays still never takes the focus
    /// back from the directions. Call it before the widgets take the pointer
    /// ([`Menu::point`](crate::widgets::Menu::point)).
    pub fn point(
        &mut self,
        pointer: Option<&PointerInput>,
        node: impl Fn(WidgetKey) -> Option<NodeKey>,
    ) -> bool {
        let hit = pointer.and_then(|p| p.clicked.or(p.over.filter(|_| p.moved)));
        let key = hit.and_then(|hit| node(hit.widget));
        key.is_some_and(|key| self.at() != Some(key) && self.set(key))
    }

    /// Moves on `map` from now on, after a new layout: the focus stays on
    /// its node if the map has it with room on the screen, else goes to the
    /// first. The way back is forgotten.
    pub fn rebuild(&mut self, map: FocusMap) {
        let kept = self.at().and_then(|key| map.shown(key));
        self.place = kept.or_else(|| map.first_shown()).map(Place::on);
        self.map = map;
    }
}

#[cfg(test)]
mod tests;
