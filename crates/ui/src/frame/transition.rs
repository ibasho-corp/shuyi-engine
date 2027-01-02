//! Screen transition looks (ADR-0230): how a change of screen is painted,
//! from the last frame shown to the new one. A screen asks for one with
//! [`Ctx::transition_look`](crate::Ctx::transition_look) in the update
//! that returns its [`Transition`](crate::screen::Transition), and
//! [`Game`](crate::Game) plays it: each frame it draws the screens, then
//! [`compose`]s the frame shown at the look's [`progress`].
//!
//! A look changes what is painted, never what happened: the stack has
//! changed when the screen asked, and tests of what happened read the
//! stack and the state. Integers only, so a look is the same frame on
//! every target.
//!
//! - [`TransitionLook::Cut`], the default: the new frame at once.
//! - [`TransitionLook::Fade`]: the old frame goes under a [`Veil`] of one
//!   colour, then the new one comes out from under it.
//! - [`TransitionLook::Wipe`]: the new frame comes in from an [`Edge`],
//!   a column (or a row) of cells at a time.
//! - [`TransitionLook::Dissolve`]: the new frame's cells show one by one
//!   in a 4 × 4 Bayer order, the one-bit screen's way of changing a
//!   picture.
//!
//! A wipe and a dissolve take each cell, and the items over it, from one
//! frame or the other ([`GlyphBuffer::copy_from`]), or, `through` a
//! colour, from a frame of blank cells of that colour half way. The
//! backdrop is the new frame's throughout: where it changes with the
//! screen, a fade looks right.
//!
//! ```
//! use shuyi_ui::frame::transition::{Edge, TransitionLook, compose, progress};
//! use shuyi_ui::frame::{Cell, GlyphBuffer, Rgb};
//! let (black, white) = (Rgb::new(0, 0, 0), Rgb::new(255, 255, 255));
//! let from = GlyphBuffer::new(4, 2, Cell::new('a', white, black));
//! let to = GlyphBuffer::new(4, 2, Cell::new('b', white, black));
//! // Half way through a fade, the frame is all veil.
//! let fade = TransitionLook::fade(400, black);
//! assert_eq!(progress(200, fade.ms()), 500);
//! let mut shown = to.clone();
//! compose(fade, &from, &mut shown, 500);
//! assert_eq!(shown.veil().map(|v| v.alpha), Some(255));
//! // A quarter into a wipe from the left, its first column is the new frame's.
//! let mut shown = to.clone();
//! compose(TransitionLook::wipe(400, Edge::Left), &from, &mut shown, 250);
//! let row: String = (0..4).map(|x| shown.get(x, 0).unwrap().glyph).collect();
//! assert_eq!(row, "baaa");
//! ```

use crate::prelude::*;
use alloc::collections::BTreeSet;

use shuyi_core::ease::{Ease, Easing, ONE};

use crate::frame::color::Rgb;
use crate::frame::glyph_buffer::{Cell, GlyphBuffer, Item, Rect, TransitionNote, Veil};
use crate::frame::onebit::BAYER;
use crate::frame::painted::{HeldPictures, PaintedId};

/// How a change of screen is painted. Plain data: a screen builds one
/// with [`fade`](Self::fade), [`wipe`](Self::wipe) or
/// [`dissolve`](Self::dissolve) and hands it to
/// [`Ctx::transition_look`](crate::Ctx::transition_look). A look of 0 ms
/// is a cut.
#[derive(Copy, Clone, PartialEq, Eq, Debug, Hash, Default)]
#[non_exhaustive]
pub enum TransitionLook {
    /// The new frame at once.
    #[default]
    Cut,
    /// The old frame fades into `through` in the first half, and the new
    /// one out of it in the second, over `ms` milliseconds.
    Fade {
        /// How long it plays, in milliseconds.
        ms: u16,
        /// The colour it fades through.
        through: Rgb,
    },
    /// The new frame comes in from `edge` over `ms` milliseconds, a
    /// column of cells at a time (a row, from the top or the bottom).
    Wipe {
        /// How long it plays, in milliseconds.
        ms: u16,
        /// The edge the new frame comes in from.
        edge: Edge,
        /// A colour to wipe through: blank cells of it wipe over the old
        /// frame in the first half, and the new frame over them in the
        /// second. `None` wipes straight to the new frame.
        through: Option<Rgb>,
    },
    /// The new frame's cells show one by one over `ms` milliseconds, in
    /// the 4 × 4 Bayer order the one-bit screen dithers in.
    Dissolve {
        /// How long it plays, in milliseconds.
        ms: u16,
        /// A colour to dissolve through, as a [`Wipe`](Self::Wipe)'s.
        through: Option<Rgb>,
    },
}

/// The edge of the screen a [wipe](TransitionLook::Wipe)'s new frame
/// comes in from.
#[derive(Copy, Clone, PartialEq, Eq, Debug, Hash)]
pub enum Edge {
    /// From the left: the first columns change first.
    Left,
    /// From the right.
    Right,
    /// From the top: the first rows change first.
    Top,
    /// From the bottom.
    Bottom,
}

impl TransitionLook {
    /// A fade through `through` over `ms` milliseconds.
    pub const fn fade(ms: u16, through: Rgb) -> Self {
        Self::Fade { ms, through }
    }

    /// A wipe from `edge` over `ms` milliseconds, straight to the new
    /// frame ([`through`](Self::through) to wipe through a colour).
    pub const fn wipe(ms: u16, edge: Edge) -> Self {
        Self::Wipe {
            ms,
            edge,
            through: None,
        }
    }

    /// A dissolve over `ms` milliseconds, straight to the new frame
    /// ([`through`](Self::through) to dissolve through a colour).
    pub const fn dissolve(ms: u16) -> Self {
        Self::Dissolve { ms, through: None }
    }

    /// This look through `color`: a fade's colour, or the blank cells a
    /// wipe or a dissolve goes through half way. A cut stays a cut.
    #[must_use]
    pub const fn through(self, color: Rgb) -> Self {
        match self {
            Self::Fade { ms, .. } => Self::Fade { ms, through: color },
            Self::Wipe { ms, edge, .. } => Self::Wipe {
                ms,
                edge,
                through: Some(color),
            },
            Self::Dissolve { ms, .. } => Self::Dissolve {
                ms,
                through: Some(color),
            },
            Self::Cut => Self::Cut,
        }
    }

    /// Its name, as a frame's snapshot and `frame-png` print it: `cut`,
    /// `fade`, `wipe` or `dissolve`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Cut => "cut",
            Self::Fade { .. } => "fade",
            Self::Wipe { .. } => "wipe",
            Self::Dissolve { .. } => "dissolve",
        }
    }

    /// How long it plays, in milliseconds: 0 for a cut.
    pub const fn ms(self) -> u16 {
        match self {
            Self::Cut => 0,
            Self::Fade { ms, .. } | Self::Wipe { ms, .. } | Self::Dissolve { ms, .. } => ms,
        }
    }

    /// Whether it plays as a cut: a [`Cut`](Self::Cut), or a look of 0 ms.
    pub const fn is_cut(self) -> bool {
        self.ms() == 0
    }
}

/// How far a look of `ms` milliseconds is, `elapsed_ms` after it started,
/// in thousandths: eased in and out ([`Ease::Smooth`], scaled from and to
/// thousandths, to the nearest). 1000 once the time is up, and for a look
/// of 0 ms.
///
/// ```
/// use shuyi_ui::frame::transition::progress;
/// assert_eq!(progress(0, 400), 0);
/// assert_eq!(progress(100, 400), 156);
/// assert_eq!(progress(200, 400), 500);
/// assert_eq!(progress(400, 400), 1000);
/// assert_eq!(progress(5, 0), 1000);
/// ```
pub fn progress(elapsed_ms: u32, ms: u16) -> u16 {
    if ms == 0 {
        return 1000;
    }
    let linear = (u64::from(elapsed_ms) * 1000 / u64::from(ms)).min(1000);
    // In 1/65536, as the curve takes it: at most `ONE`.
    let p = i32::try_from(linear * 65_536 / 1000).unwrap_or(ONE);
    let eased = i64::from(Ease::Smooth.ease(p)).clamp(0, i64::from(ONE));
    let permille = (eased * 1000 + i64::from(ONE / 2)) / i64::from(ONE);
    u16::try_from(permille).unwrap_or(1000)
}

/// Makes `to`, which holds the new frame as the screens drew it, the
/// frame shown `permille` thousandths of the way through `look` from
/// `from`, the last frame shown before it. Pure: the same inputs give the
/// same frame. It sets `to`'s [transition note](TransitionNote) to the
/// look and `permille`. Two frames of different sizes
/// ([`spec`](GlyphBuffer::spec)s) compose as a cut, and so does a
/// [cut](TransitionLook::is_cut): `to` as drawn, with no note.
///
/// - A [`Fade`](TransitionLook::Fade): below 500, `to` becomes a copy of
///   `from` under a [`Veil`] of `through` whose alpha rises from 0 to
///   255; from 500, `to` as drawn, under a veil falling from 255 to 0.
/// - A [`Wipe`](TransitionLook::Wipe): the first `permille × cols / 1000`
///   columns from its edge show `to` (rows, `permille × rows / 1000`, for
///   [`Top`](Edge::Top) and [`Bottom`](Edge::Bottom)), and the rest are
///   copied from `from` ([`GlyphBuffer::copy_from`]).
/// - A [`Dissolve`](TransitionLook::Dissolve): cell `(x, y)` shows `to`
///   where its rank in the 4 × 4 Bayer order is below `permille × 16 /
///   1000`, so none of it at 0 and all at 1000; the others are copied
///   from `from`, all in one copy.
/// - `through` a colour, a wipe or a dissolve plays in two halves: below
///   500 it runs at `permille × 2` from `from` to a frame of blank cells
///   of that colour (no items, no backdrop, so a see-through cell of
///   `from` shows none in that half), and from 500 at
///   `(permille − 500) × 2` from that frame to `to`.
///
/// A cell copied from `from` comes with the parts of `from`'s items over
/// it, and `to`'s items there are cut. A see-through cell copied from
/// `from` shows `to`'s backdrop. `to` keeps its own widths and key caps,
/// and its painted pictures but for these, which are `from`'s: in a fade's
/// first half, each one `from` shows that `to` lacks or has painted
/// otherwise; in a wipe or a dissolve, each one a cell copied shows that
/// `to` lacks. `to`'s own are gone then: [`Game`](crate::Game), which
/// draws into `to` again, holds them and gives them back before the
/// screens draw (ADR-0078 §3).
pub fn compose(look: TransitionLook, from: &GlyphBuffer, to: &mut GlyphBuffer, permille: u16) {
    compose_holding(look, from, to, permille, &mut HeldPictures::default());
}

/// [`compose`], with `to`'s own pictures put in `held` where it shows
/// `from`'s: the caller gives them back
/// ([`give_back`](HeldPictures::give_back)) before `to` is drawn into
/// again. `held` is one look's, from its first frame to its last.
pub(crate) fn compose_holding(
    look: TransitionLook,
    from: &GlyphBuffer,
    to: &mut GlyphBuffer,
    permille: u16,
    held: &mut HeldPictures,
) {
    if look.is_cut() || from.spec() != to.spec() {
        return;
    }
    let permille = permille.min(1000);
    match look {
        TransitionLook::Cut => {}
        TransitionLook::Fade { through, .. } => {
            let alpha = if permille < 500 {
                to.show_frame_of(from, held);
                u32::from(permille) * 255 / 500
            } else {
                u32::from(1000 - permille) * 255 / 500
            };
            let alpha = u8::try_from(alpha).unwrap_or(u8::MAX);
            to.set_veil(Some(Veil::new(through, alpha)));
        }
        TransitionLook::Wipe { through, .. } | TransitionLook::Dissolve { through, .. } => {
            match through {
                None => keep_old(look, from, to, permille, held),
                Some(color) => {
                    let blank = Cell::new(' ', color, color);
                    if permille < 500 {
                        // The new frame is the blank one, in this half.
                        to.fill_rect(to.bounds(), blank);
                        keep_old(look, from, to, permille * 2, held);
                    } else {
                        let blank = GlyphBuffer::with_spec(to.spec(), blank);
                        keep_old(look, &blank, to, (permille - 500) * 2, held);
                    }
                }
            }
        }
    }
    to.set_transition_note(Some(TransitionNote::new(look.name(), permille)));
}

/// Copies into `new` the cells of `old` a wipe or a dissolve still shows
/// `permille` thousandths of the way through it, in one copy, and notes
/// in `held` the pictures they brought.
fn keep_old(
    look: TransitionLook,
    old: &GlyphBuffer,
    new: &mut GlyphBuffer,
    permille: u16,
    held: &mut HeldPictures,
) {
    let kept = old_cells(look, new.width(), new.height(), permille);
    let lacked: BTreeSet<PaintedId> = old
        .items()
        .iter()
        .filter_map(|item| match item {
            Item::Painted(p) if new.pictures().get(p.picture).is_none() => Some(p.picture),
            _ => None,
        })
        .collect();
    new.copy_cells_from(old, &kept);
    for id in lacked {
        held.added(new.pictures_mut(), id);
    }
}

/// The cells of a `cols × rows` frame that still show the old frame
/// `permille` thousandths of the way through `look`, a wipe or a
/// dissolve, as rectangles that neither overlap nor touch side by side
/// (a dissolve's are runs of cells along a row, a run lengthened down
/// the rows below it while they have the same: so at 0, the whole frame).
fn old_cells(look: TransitionLook, cols: u16, rows: u16, permille: u16) -> Vec<Rect> {
    let (cols, rows) = (i32::from(cols), i32::from(rows));
    // At most `cols` or `rows`, so in `i32`.
    let part = |of: i32| of * i32::from(permille) / 1000;
    let mut old = Vec::new();
    match look {
        TransitionLook::Wipe { edge, .. } => {
            let rect = match edge {
                Edge::Left => Rect::new(part(cols), 0, cols - part(cols), rows),
                Edge::Right => Rect::new(0, 0, cols - part(cols), rows),
                Edge::Top => Rect::new(0, part(rows), cols, rows - part(rows)),
                Edge::Bottom => Rect::new(0, 0, cols, rows - part(rows)),
            };
            old.push(rect);
        }
        TransitionLook::Dissolve { .. } => {
            let shown = u32::from(permille) * 16 / 1000;
            // A place in the 4 × 4 order: 0 to 3.
            let at = |v: i32| usize::try_from(v & 3).unwrap_or_default();
            // The rectangles that reach the row before, by index in `old`.
            let mut open: Vec<usize> = Vec::new();
            for y in 0..rows {
                let ranks = &BAYER[at(y)];
                let keeps = |x: i32| ranks[at(x)] >= shown;
                let mut reaching = Vec::new();
                // The first column of `from..` that keeps (or doesn't).
                let first = |from: i32, is: bool| (from..cols).find(|&x| keeps(x) == is);
                let mut x = 0;
                while let Some(start) = first(x, true) {
                    x = first(start, false).unwrap_or(cols);
                    // A run under one just like it lengthens it.
                    let above = open.iter().copied().find(|&i| {
                        old.get(i)
                            .is_some_and(|r: &Rect| (r.x, r.x + r.w) == (start, x))
                    });
                    if let Some(i) = above
                        && let Some(rect) = old.get_mut(i)
                    {
                        rect.h += 1;
                        reaching.push(i);
                    } else {
                        reaching.push(old.len());
                        old.push(Rect::new(start, y, x - start, 1));
                    }
                }
                open = reaching;
            }
        }
        TransitionLook::Cut | TransitionLook::Fade { .. } => {}
    }
    old.retain(|r| !r.is_empty());
    old
}

#[cfg(test)]
mod tests;
