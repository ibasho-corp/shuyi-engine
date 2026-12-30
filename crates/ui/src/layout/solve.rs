//! The solver behind [`layout`](super::layout): how big each node wants to
//! be, then where it goes.
//!
//! Lengths are pairs, `[width, height]`, indexed by axis, so a row and a
//! column are the same code with the axes swapped.

use alloc::collections::BTreeMap;

use super::{Align, Direction, Edges, Justify, Layout, Length, Node, Style};
use crate::frame::glyph_buffer::Rect;
use crate::prelude::*;
use crate::widgets::contract::Size;

/// A width and a height, by axis.
type Pair = [i32; 2];

/// How big what a leaf holds is, in the room given.
type Measure<'a> = dyn FnMut(&Node, Size) -> Size + 'a;

/// What a node wants, by the node, the room it was asked for and the
/// lengths already settled: a deep tree asks the same more than once.
type Wants = BTreeMap<(*const Node, Pair, [Option<i32>; 2]), Pair>;

/// Solves the tree under `root` in `available`, each leaf's content sized
/// by `measure`.
pub(super) fn solve(root: &Node, available: Size, measure: &mut Measure<'_>) -> Layout {
    let mut solver = Solver {
        measure,
        wants: Wants::new(),
        layout: Layout::default(),
    };
    let all = Rect::new(0, 0, available.w.max(0), available.h.max(0));
    solver.place(root, all, false);
    solver.layout
}

/// A child in its parent's flow.
struct Item<'a> {
    node: &'a Node,
    /// Its margins along the flow, both sides together.
    ends: i32,
    /// Its margins across the flow, both sides together.
    sides: i32,
    /// Its length along the flow before it grows or is clamped.
    base: i32,
    /// Its share of what is left over.
    weight: u16,
    /// Its length along the flow if nothing grows: what breaks a line.
    natural: i32,
    /// The least it takes along the flow, a `Fill` giving way.
    least: i32,
    /// Its length along the flow.
    main: i32,
    /// The length across the flow it wants, before it is stretched.
    cross: i32,
}

/// The room a node's children are placed in, and which of its lengths are
/// settled: one that isn't is the most it may be.
#[derive(Clone, Copy)]
struct Inner {
    room: Pair,
    settled: [bool; 2],
}

struct Solver<'m, 'f> {
    measure: &'m mut Measure<'f>,
    wants: Wants,
    layout: Layout,
}

impl Solver<'_, '_> {
    /// How big `node` wants to be in `room` (its margin left out), given
    /// the lengths `known`. A `Fill` or a `Percent` is as long as what it
    /// holds: the parent settles those.
    fn want(&mut self, node: &Node, room: Pair, known: [Option<i32>; 2]) -> Pair {
        let style = &node.style;
        let known = [0, 1].map(|a| {
            known[a].or(match length(style, a) {
                Length::Fixed(units) => Some(clamp(style, a, units)),
                _ => None,
            })
        });
        if let [Some(w), Some(h)] = known {
            return [w, h];
        }
        let asked = (core::ptr::from_ref(node), room, known);
        if let Some(&want) = self.wants.get(&asked) {
            return want;
        }
        let padding = both(style.padding);
        let outer = [0, 1].map(|a| known[a].unwrap_or_else(|| clamp(style, a, room[a])));
        let inner = [0, 1].map(|a| less(outer[a], padding[a]));
        let content = if node.children.is_empty() {
            self.content(node, inner)
        } else {
            let settled = known.map(|length| length.is_some());
            self.children(
                node,
                Inner {
                    room: inner,
                    settled,
                },
            )
        };
        let want = [0, 1].map(|a| {
            known[a].unwrap_or_else(|| clamp(style, a, content[a].saturating_add(padding[a])))
        });
        self.wants.insert(asked, want);
        want
    }

    /// How big what the leaf `node` holds is, in `room`.
    fn content(&mut self, node: &Node, room: Pair) -> Pair {
        let [w, h] = room;
        let size = (self.measure)(node, Size { w, h });
        [size.w.max(0), size.h.max(0)]
    }

    /// How much of `inner` the children of `node` take together.
    fn children(&mut self, node: &Node, mut inner: Inner) -> Pair {
        let (main, cross) = axes(&node.style);
        let gap = node.style.gap.max(0);
        if !inner.settled[main] {
            let lines = self.flow(node, inner);
            let longest = |of: fn(&Item<'_>) -> i32| {
                let lines = lines.iter().map(|line| taken(line, gap, of));
                lines.max().unwrap_or(0)
            };
            // Longer than the room only where the `Fill`s can't give way.
            let most = inner.room[main].max(longest(|i| i.least));
            inner.room[main] = longest(|i| i.natural).min(most);
            inner.settled[main] = true;
        }
        let lines = self.flow(node, inner);
        let gaps = gap.saturating_mul(count(lines.len()) - 1);
        let thick = lines.iter().map(|line| thickness(line));
        inner.room[cross] = thick.fold(gaps, i32::saturating_add);
        inner.room
    }

    /// The children of `node` in lines, each with its length along the
    /// flow and the one it wants across it.
    fn flow<'n>(&mut self, node: &'n Node, inner: Inner) -> Vec<Vec<Item<'n>>> {
        let style = &node.style;
        let (main, cross) = axes(style);
        let gap = style.gap.max(0);
        let mut lines: Vec<Vec<Item<'n>>> = Vec::new();
        let mut line: Vec<Item<'n>> = Vec::new();
        for child in &node.children {
            line.push(self.item(style, child, inner));
            let over = style.wrap && taken(&line, gap, |i| i.natural) > inner.room[main];
            if over && line.len() > 1 {
                let last = line.split_off(line.len() - 1);
                lines.push(core::mem::replace(&mut line, last));
            }
        }
        lines.push(line);
        for line in &mut lines {
            if inner.settled[main] {
                let room = less(inner.room[main], taken(line, gap, |_| 0));
                grow(line, main, room);
            }
            for item in line {
                let mut room = inner.room;
                room[main] = less(room[main], item.ends);
                room[cross] = less(room[cross], item.sides);
                let mut known = [None; 2];
                known[main] = Some(item.main);
                let child = &item.node.style;
                item.cross = match length(child, cross) {
                    Length::Percent(_) if inner.settled[cross] => {
                        across(style, child, 0, (0, inner.room[cross]))
                    }
                    _ => self.want(item.node, room, known)[cross],
                };
            }
        }
        lines
    }

    /// `child` as the flow of a parent of style `parent` starts with it,
    /// before anything grows.
    fn item<'n>(&mut self, parent: &Style, child: &'n Node, inner: Inner) -> Item<'n> {
        let (main, cross) = axes(parent);
        let style = &child.style;
        let margin = both(style.margin);
        let room = [0, 1].map(|a| less(inner.room[a], margin[a]));
        // Its length across the flow where that is settled already: a
        // text's height depends on its width.
        let mut known = [None; 2];
        if inner.settled[cross] && !parent.wrap {
            let wanted = match length(style, cross) {
                Length::Fill | Length::Percent(_) => Some(0),
                Length::Fit => Some(self.want(child, room, known)[cross]),
                Length::Fixed(_) => None,
            };
            known[cross] = wanted
                .map(|wanted| across(parent, style, wanted, (room[cross], inner.room[cross])));
        }
        let fill = length(style, main) == Length::Fill;
        let base = match length(style, main) {
            Length::Fixed(units) => units.max(0),
            Length::Percent(of) if inner.settled[main] => percent(of, inner.room[main]),
            Length::Fill if inner.settled[main] => 0,
            _ => self.want(child, room, known)[main],
        };
        let natural = if fill && parent.wrap {
            self.want(child, room, known)[main]
        } else {
            clamp(style, main, base)
        };
        Item {
            node: child,
            ends: margin[main],
            sides: margin[cross],
            base,
            weight: style.grow.max(u16::from(fill)),
            natural,
            least: clamp(style, main, if fill { 0 } else { base }),
            main: clamp(style, main, base),
            cross: 0,
        }
    }

    /// Puts `node` in `rect`, and its children in it. `cut` says that
    /// `rect` is smaller than the node was to be.
    fn place(&mut self, node: &Node, rect: Rect, cut: bool) {
        let style = &node.style;
        let padding = both(style.padding);
        let room = [less(rect.w, padding[0]), less(rect.h, padding[1])];
        let small = node.children.is_empty() && {
            let content = self.content(node, room);
            content[0] > room[0] || content[1] > room[1]
        };
        if let Some(key) = node.key {
            self.layout.rects.insert(key, rect);
            if cut || small {
                self.layout.overflows.push(key);
            }
        }
        // Where the children start, and the edge they are cut at.
        let start = [
            rect.x + style.padding.left.max(0).min(rect.w),
            rect.y + style.padding.top.max(0).min(rect.h),
        ];
        let end = [start[0] + room[0], start[1] + room[1]];
        let (main, cross) = axes(style);
        let gap = style.gap.max(0);
        let settled = [true; 2];
        let mut line_at = start[cross];
        for line in self.flow(node, Inner { room, settled }) {
            let thick = if style.wrap {
                thickness(&line)
            } else {
                room[cross]
            };
            let free = less(room[main], taken(&line, gap, |i| i.main));
            let gaps = count(line.len()) - 1;
            let mut at = start[main].saturating_add(before(style.justify, free));
            for (i, item) in (0..).zip(&line) {
                let child = &item.node.style;
                let beside = less(thick, item.sides);
                let mut want = [0; 2];
                want[main] = item.main;
                want[cross] = across(style, child, item.cross, (beside, room[cross]));
                let lead = [child.margin.left.max(0), child.margin.top.max(0)];
                let mut from = [0; 2];
                from[main] = at.saturating_add(lead[main]);
                from[cross] = line_at
                    .saturating_add(lead[cross])
                    .saturating_add(aligned(style.align, less(beside, want[cross])));
                let from = [0, 1].map(|a| from[a].min(end[a]));
                let size = [0, 1].map(|a| want[a].min(end[a] - from[a]));
                let place = Rect::new(from[0], from[1], size[0], size[1]);
                self.place(item.node, place, size != want);
                let mut step = gap.saturating_add(item.main).saturating_add(item.ends);
                if style.justify == Justify::SpaceBetween && i < gaps {
                    step = step.saturating_add(share(free, gaps, i));
                }
                at = at.saturating_add(step);
            }
            line_at = line_at.saturating_add(thick).saturating_add(gap);
        }
    }
}

/// Shares the units of `room` that `line` leaves between its children that
/// grow, by weight. As in flexbox, one that its `min` or `max` stops keeps
/// that length, and the others share again. The units left by the division
/// go to the first ones, one each, so they take exactly what there is.
fn grow(line: &mut [Item<'_>], main: usize, room: i32) {
    let sum = |lengths: &mut dyn Iterator<Item = i32>| lengths.map(i64::from).sum::<i64>();
    let room = i64::from(room);
    if sum(&mut line.iter().map(|i| i.main)) >= room {
        return;
    }
    let mut open: Vec<usize> = (0..line.len()).filter(|&i| line[i].weight > 0).collect();
    // Each round stops one at least, so there are no more rounds than these.
    for _ in 0..open.len() {
        let fixed = (0..line.len()).filter(|i| !open.contains(i));
        let used =
            sum(&mut fixed.map(|i| line[i].main)) + sum(&mut open.iter().map(|&i| line[i].base));
        let free = (room - used).max(0);
        let weights: i64 = open.iter().map(|&i| i64::from(line[i].weight)).sum();
        let part = |item: &Item<'_>| free * i64::from(item.weight) / weights;
        let mut spare = free - open.iter().map(|&i| part(&line[i])).sum::<i64>();
        // How far each is from its share, once its `min` and `max` hold.
        let mut held = Vec::with_capacity(open.len());
        for &i in &open {
            let one = i64::from(spare > 0);
            spare -= one;
            let item = &mut line[i];
            let long = i64::from(item.base) + part(item) + one;
            item.main = clamp(&item.node.style, main, fit(long));
            held.push(i64::from(item.main) - long);
        }
        let off: i64 = held.iter().sum();
        if off == 0 {
            return;
        }
        let mut held = held.into_iter();
        open.retain(|_| held.next().is_some_and(|by| by.signum() != off.signum()));
    }
}

/// How long a child of style `child`, which wants `wanted`, is across the
/// flow of a parent of style `parent`: `beside` is its line's thickness
/// less its margins, `room` the parent's length inside its padding.
fn across(parent: &Style, child: &Style, wanted: i32, (beside, room): (i32, i32)) -> i32 {
    let (_, cross) = axes(parent);
    match length(child, cross) {
        Length::Percent(of) => clamp(child, cross, percent(of, room)),
        Length::Fill => clamp(child, cross, beside),
        Length::Fit if parent.align == Align::Stretch => clamp(child, cross, wanted.max(beside)),
        _ => wanted,
    }
}

/// The axis the children of a node of `style` follow, then the other.
const fn axes(style: &Style) -> (usize, usize) {
    match style.direction {
        Direction::Row => (0, 1),
        Direction::Column => (1, 0),
    }
}

/// `style`'s length along `axis`.
const fn length(style: &Style, axis: usize) -> Length {
    if axis == 0 { style.width } else { style.height }
}

/// `units` along `axis`, held between `style`'s `min` and `max`.
fn clamp(style: &Style, axis: usize, units: i32) -> i32 {
    let (min, max) = if axis == 0 {
        (style.min.w, style.max.w)
    } else {
        (style.min.h, style.max.h)
    };
    units.min(max).max(min).max(0)
}

/// What `edges` take of a width and of a height.
fn both(edges: Edges) -> Pair {
    let sum = |a: i32, b: i32| a.max(0).saturating_add(b.max(0));
    [sum(edges.left, edges.right), sum(edges.top, edges.bottom)]
}

/// What `line` takes along its flow, its margins and gaps included, each
/// child as long as `of` says.
fn taken(line: &[Item<'_>], gap: i32, of: impl Fn(&Item<'_>) -> i32) -> i32 {
    let gaps = gap.saturating_mul((count(line.len()) - 1).max(0));
    line.iter().fold(gaps, |sum, item| {
        sum.saturating_add(of(item)).saturating_add(item.ends)
    })
}

/// How thick `line` is: its thickest child, margins included.
fn thickness(line: &[Item<'_>]) -> i32 {
    let thick = line.iter().map(|i| i.cross.saturating_add(i.sides));
    thick.max().unwrap_or(0)
}

/// The units before the first child, of `free` ones.
const fn before(justify: Justify, free: i32) -> i32 {
    match justify {
        Justify::Start | Justify::SpaceBetween => 0,
        Justify::Center => free / 2,
        Justify::End => free,
    }
}

/// How far from its line's start a child is that leaves `free` units.
const fn aligned(align: Align, free: i32) -> i32 {
    match align {
        Align::Start | Align::Stretch => 0,
        Align::Center => free / 2,
        Align::End => free,
    }
}

/// The part of `units` that place `at` of `places` gets, the first ones a
/// unit more where they don't divide evenly.
fn share(units: i32, places: i32, at: i32) -> i32 {
    units / places + i32::from(at < units % places)
}

/// `of` hundredths of `units`, rounded down.
fn percent(of: u16, units: i32) -> i32 {
    fit(i64::from(units) * i64::from(of) / 100)
}

/// `units` less `taken`, 0 at the least.
fn less(units: i32, taken: i32) -> i32 {
    units.saturating_sub(taken).max(0)
}

/// `units` as an `i32`, the largest one if it is larger.
fn fit(units: i64) -> i32 {
    i32::try_from(units).unwrap_or(i32::MAX)
}

/// `len` as an `i32`.
fn count(len: usize) -> i32 {
    i32::try_from(len).unwrap_or(i32::MAX)
}
