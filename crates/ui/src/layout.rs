//! Rows and columns that place a screen's widgets: a tree of [`Node`]s,
//! each with a [`Style`], solved into a rectangle for each node with a key
//! ([`layout`], or [`layout_widgets`] for nodes as big as their widgets).
//! It is a small part of CSS flexbox, in whole units of the frame: cells
//! for a glyph look, pixels for a sprite look. The same tree and the same
//! room give the same rectangles on every machine.
//!
//! ```
//! use shuyi_ui::frame::Rect;
//! use shuyi_ui::layout::{Edges, Length, Node, NodeKey, Style, layout};
//! use shuyi_ui::widgets::Size;
//!
//! const TITLE: NodeKey = NodeKey(0);
//! const LIST: NodeKey = NodeKey(1);
//! const NOTE: NodeKey = NodeKey(2);
//!
//! // A title over a list and a note beside it, twice as wide as the list.
//! let part = |grow| Style::row().with_width(Length::Fill).with_grow(grow);
//! let screen = Node::new(
//!     Style::column().with_padding(Edges::all(1)).with_gap(1),
//!     vec![
//!         Node::leaf(Size { w: 5, h: 1 }).keyed(TITLE),
//!         Node::new(
//!             Style::row().with_height(Length::Fill),
//!             vec![
//!                 Node::new(part(1), vec![]).keyed(LIST),
//!                 Node::new(part(2), vec![]).keyed(NOTE),
//!             ],
//!         ),
//!     ],
//! );
//! let places = layout(&screen, Size { w: 34, h: 12 });
//! assert_eq!(places.rect(TITLE), Rect::new(1, 1, 32, 1));
//! // 32 cells in shares of 1 and 2: 10 and 21, and the cell left over
//! // goes to the first.
//! assert_eq!(places.rect(LIST), Rect::new(1, 3, 11, 8));
//! assert_eq!(places.rect(NOTE), Rect::new(12, 3, 21, 8));
//! assert_eq!(places.overflows(), []);
//! ```
//!
//! **How a node gets its size.** Along its parent's
//! [`direction`](Style::direction), a node takes its [`Length`]. What the
//! children leave is shared between those that [grow](Style::grow), by
//! weight; units a division leaves go to the first of them, one each.
//! Across the direction, a node is as big as its `Length` says, and a
//! [`Length::Fit`] one is stretched under [`Align::Stretch`].
//!
//! **Nothing shrinks.** A node too big for its place is cut at its
//! parent's inner edge and listed in [`Layout::overflows`]. A text that
//! should wrap into what its neighbours leave is a [`Length::Fill`].
//!
//! A negative length, gap, padding or margin counts as 0.

mod solve;

use alloc::collections::BTreeMap;

use crate::ctx::{Ctx, GameData};
use crate::frame::glyph_buffer::Rect;
use crate::prelude::*;
use crate::widgets::contract::{Size, Widget};

/// Which node of a layout a rectangle is for ([`Layout::rect`]). A screen
/// names its own in constants.
///
/// Kind 1 of ADR-0039: a plain value.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct NodeKey(pub u16);

/// Which way a node's children follow each other.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Direction {
    /// Left to right.
    #[default]
    Row,
    /// Top to bottom.
    Column,
}

/// How long a node is along one axis, its padding included and its margin
/// not, before [`Style::min`] and [`Style::max`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Length {
    /// As long as what it holds: its children, or its widget's
    /// [`measure`](Widget::measure).
    #[default]
    Fit,
    /// This many units.
    Fixed(i32),
    /// Along the parent's direction, a share of what the other children
    /// leave, by its [`grow`](Style::grow) (at least 1); across it, all
    /// there is. In a parent that is itself `Fit`, the parent makes room
    /// for what it holds.
    Fill,
    /// This many hundredths of the parent's length inside its padding,
    /// rounded down. In a parent that is itself `Fit`, the parent makes
    /// room for what it holds.
    Percent(u16),
}

/// Where a node's children go across its direction.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Align {
    /// At the top of a row, or the left of a column.
    Start,
    /// In the middle; an odd unit goes after.
    Center,
    /// At the bottom of a row, or the right of a column.
    End,
    /// From edge to edge: a [`Length::Fit`] child is made that long, and
    /// one of another length is at the start.
    #[default]
    Stretch,
}

/// Where the units no child takes go, along a node's direction.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Justify {
    /// After the children, which start at the left of a row or the top of
    /// a column.
    #[default]
    Start,
    /// Half before the children and half after; an odd unit goes after.
    Center,
    /// Before the children.
    End,
    /// Between the children, the first gaps one longer where they don't
    /// divide evenly. One child alone is at the start.
    SpaceBetween,
}

/// Units on each side of a node, inside it ([`Style::padding`]) or around
/// it ([`Style::margin`]).
///
/// Kind 1 of ADR-0039: a plain value.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct Edges {
    /// On the left.
    pub left: i32,
    /// Above.
    pub top: i32,
    /// On the right.
    pub right: i32,
    /// Below.
    pub bottom: i32,
}

impl Edges {
    /// None on any side.
    pub const ZERO: Self = Self::all(0);

    /// `units` on every side.
    pub const fn all(units: i32) -> Self {
        Self {
            left: units,
            top: units,
            right: units,
            bottom: units,
        }
    }
}

/// How a node is sized and how it places its children.
///
/// Kind 2 of ADR-0039: start from [`Style::row`] or [`Style::column`].
///
/// `Start` and `End` ([`Align`], [`Justify`]) mean left and right along a
/// horizontal axis (`justify` in a row, `align` in a column) in every
/// language.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct Style {
    /// Which way its children follow each other.
    pub direction: Direction,
    /// How wide it is. `Fit` by default.
    pub width: Length,
    /// How tall it is. `Fit` by default.
    pub height: Length,
    /// Its share of the units its parent's children leave along the
    /// parent's direction, by weight. 0, the default, takes none, but
    /// counts as 1 on a [`Length::Fill`].
    pub grow: u16,
    /// The smallest it gets, whatever its length; it wins over `max`.
    pub min: Size,
    /// The largest it gets. `i32::MAX` each way by default.
    pub max: Size,
    /// The units kept free inside it, around its children.
    pub padding: Edges,
    /// The units kept free around it. Two margins side by side add up.
    pub margin: Edges,
    /// The units between two of its children, and between two lines of
    /// them.
    pub gap: i32,
    /// Where its children go across its direction.
    pub align: Align,
    /// Where the units no child takes go along its direction.
    pub justify: Justify,
    /// Whether children that don't fit along its direction start another
    /// line, under the last in a row and to its right in a column. A line
    /// is as thick as its thickest child, and the lines start at the top
    /// or the left. Off by default.
    pub wrap: bool,
}

impl Default for Style {
    fn default() -> Self {
        Self::row()
    }
}

impl Style {
    /// Children left to right, everything else at its default.
    pub const fn row() -> Self {
        Self {
            direction: Direction::Row,
            width: Length::Fit,
            height: Length::Fit,
            grow: 0,
            min: Size { w: 0, h: 0 },
            max: Size {
                w: i32::MAX,
                h: i32::MAX,
            },
            padding: Edges::ZERO,
            margin: Edges::ZERO,
            gap: 0,
            align: Align::Stretch,
            justify: Justify::Start,
            wrap: false,
        }
    }

    /// Children top to bottom, everything else at its default.
    pub const fn column() -> Self {
        let mut style = Self::row();
        style.direction = Direction::Column;
        style
    }

    /// The same style with this [`width`](Self::width).
    #[must_use]
    pub const fn with_width(mut self, width: Length) -> Self {
        self.width = width;
        self
    }

    /// The same style with this [`height`](Self::height).
    #[must_use]
    pub const fn with_height(mut self, height: Length) -> Self {
        self.height = height;
        self
    }

    /// The same style with this [`grow`](Self::grow).
    #[must_use]
    pub const fn with_grow(mut self, grow: u16) -> Self {
        self.grow = grow;
        self
    }

    /// The same style with this [`min`](Self::min).
    #[must_use]
    pub const fn with_min(mut self, min: Size) -> Self {
        self.min = min;
        self
    }

    /// The same style with this [`max`](Self::max).
    #[must_use]
    pub const fn with_max(mut self, max: Size) -> Self {
        self.max = max;
        self
    }

    /// The same style with this [`padding`](Self::padding).
    #[must_use]
    pub const fn with_padding(mut self, padding: Edges) -> Self {
        self.padding = padding;
        self
    }

    /// The same style with this [`margin`](Self::margin).
    #[must_use]
    pub const fn with_margin(mut self, margin: Edges) -> Self {
        self.margin = margin;
        self
    }

    /// The same style with this [`gap`](Self::gap).
    #[must_use]
    pub const fn with_gap(mut self, gap: i32) -> Self {
        self.gap = gap;
        self
    }

    /// The same style with this [`align`](Self::align).
    #[must_use]
    pub const fn with_align(mut self, align: Align) -> Self {
        self.align = align;
        self
    }

    /// The same style with this [`justify`](Self::justify).
    #[must_use]
    pub const fn with_justify(mut self, justify: Justify) -> Self {
        self.justify = justify;
        self
    }

    /// The same style with this [`wrap`](Self::wrap).
    #[must_use]
    pub const fn with_wrap(mut self, wrap: bool) -> Self {
        self.wrap = wrap;
        self
    }
}

/// A box of a layout: a style, and the boxes in it.
///
/// Kind 2 of ADR-0039: build it with [`Node::new`], [`Node::leaf`] or
/// [`Node::widget`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct Node {
    /// How it is sized, and how it places its children.
    pub style: Style,
    /// The boxes in it, in order.
    pub children: Vec<Node>,
    /// What [`Layout::rect`] finds it by. A node without one only places
    /// its children, or keeps room empty.
    pub key: Option<NodeKey>,
    /// How big what it shows is, for a node with no children. A widget
    /// given to [`layout_widgets`] under its key measures itself instead.
    pub content: Size,
}

impl Node {
    /// A box of `children`, placed as `style` says.
    pub const fn new(style: Style, children: Vec<Node>) -> Self {
        Self {
            style,
            children,
            key: None,
            content: Size { w: 0, h: 0 },
        }
    }

    /// A box with something `content` big in it: a line of text, a
    /// picture.
    pub const fn leaf(content: Size) -> Self {
        let mut node = Self::new(Style::row(), Vec::new());
        node.content = content;
        node
    }

    /// A box for the widget [`layout_widgets`] is given under `key`.
    pub const fn widget(key: NodeKey) -> Self {
        let mut node = Self::leaf(Size { w: 0, h: 0 });
        node.key = Some(key);
        node
    }

    /// The same box with `key`.
    #[must_use]
    pub fn keyed(mut self, key: NodeKey) -> Self {
        self.key = Some(key);
        self
    }

    /// The same box with `style`.
    #[must_use]
    pub fn styled(mut self, style: Style) -> Self {
        self.style = style;
        self
    }
}

/// Where each node with a key goes ([`layout`]).
///
/// Kind 8 of ADR-0039: its fields are private.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct Layout {
    rects: BTreeMap<NodeKey, Rect>,
    overflows: Vec<NodeKey>,
}

impl Layout {
    /// Where the node of `key` goes, from the top-left of the room; an
    /// empty rectangle at (0, 0) if no node has it. Of two nodes with one
    /// key, the later in the tree.
    pub fn rect(&self, key: NodeKey) -> Rect {
        self.get(key).unwrap_or(Rect::new(0, 0, 0, 0))
    }

    /// The layout of these rectangles, for a test of what reads one.
    #[cfg(test)]
    pub(crate) fn of(rects: impl IntoIterator<Item = (NodeKey, Rect)>) -> Self {
        Self {
            rects: rects.into_iter().collect(),
            overflows: Vec::new(),
        }
    }

    /// [`rect`](Self::rect), or `None` if no node has `key`.
    pub fn get(&self, key: NodeKey) -> Option<Rect> {
        self.rects.get(&key).copied()
    }

    /// Every key and its rectangle, in the keys' order.
    pub fn iter(&self) -> impl Iterator<Item = (NodeKey, Rect)> + '_ {
        self.rects.iter().map(|(&key, &rect)| (key, rect))
    }

    /// The nodes with a key that don't fit, in tree order: cut at the edge
    /// of their parent, or smaller than the content or the widget they
    /// hold needs.
    pub fn overflows(&self) -> &[NodeKey] {
        &self.overflows
    }
}

/// Solves the tree under `root` in the room `available`. The root takes
/// all of it, whatever its own `width`, `height` and `margin` say. The
/// module's docs have an example and the rules.
pub fn layout(root: &Node, available: Size) -> Layout {
    solve::solve(root, available, &mut |node, _| node.content)
}

/// [`layout`] with `widgets` in it: a node without children whose key is
/// in `widgets` holds that widget, as big as it
/// [measures](Widget::measure) in the room the node has.
///
/// The sizes are in the unit the widgets measure in: cells, or console
/// pixels for a [`TextLabel`](crate::widgets::TextLabel), so one layout
/// holds widgets of one unit.
pub fn layout_widgets<G: GameData>(
    ctx: &Ctx<G>,
    root: &Node,
    available: Size,
    widgets: &[(NodeKey, &dyn Widget<G>)],
) -> Layout {
    solve::solve(root, available, &mut |node, room| {
        let widget = widgets.iter().find(|(key, _)| Some(*key) == node.key);
        widget.map_or(node.content, |(_, widget)| widget.measure(ctx, room))
    })
}

#[cfg(test)]
mod tests;
