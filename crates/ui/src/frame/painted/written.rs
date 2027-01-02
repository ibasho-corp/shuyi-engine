//! What was written of an RGBA picture, rectangle by rectangle, since a
//! revision: how a painter that has one of them knows which part to upload.

use super::PxRect;
use crate::prelude::*;

/// How many rectangles a [`Written`] tells apart; past it the two oldest
/// become one around both. *Tunable.*
const KEPT: usize = 8;

/// The writes since `since`, oldest first: each rectangle, and the revision
/// it moved the picture to. Empty for a picture last written whole, or
/// whose revision was set: nothing is known of what it was before.
#[derive(Default)]
pub(super) struct Written {
    since: u32,
    rects: Vec<(u32, PxRect)>,
}

impl Written {
    /// The whole picture was written, or is another: `revision` is the
    /// first that names it.
    pub(super) fn whole(&mut self, revision: u32) {
        self.since = revision;
        self.rects.clear();
    }

    /// `rect` was written, which moved the picture to `revision`.
    pub(super) fn add(&mut self, rect: PxRect, revision: u32) {
        if self.rects.len() == KEPT {
            let (_, oldest) = self.rects.remove(0);
            self.rects[0].1 = around(oldest, self.rects[0].1);
        }
        self.rects.push((revision, rect));
    }

    /// The smallest rectangle around all that was written after `old`, in a
    /// picture now at `revision`; `None` if `old` is none of the revisions
    /// it knows.
    pub(super) fn after(&self, old: u32, revision: u32) -> Option<PxRect> {
        // Ages, as a revision wraps.
        let age = |of: u32| revision.wrapping_sub(of);
        if age(old) > age(self.since) {
            return None;
        }
        let newer = self.rects.iter().filter(|&&(at, _)| age(at) < age(old));
        let all = newer.map(|&(_, rect)| rect).reduce(around);
        Some(all.unwrap_or(PxRect::new(0, 0, 0, 0)))
    }
}

/// The smallest rectangle around two that lie in a picture, neither empty.
fn around(a: PxRect, b: PxRect) -> PxRect {
    let (x, y) = (a.x.min(b.x), a.y.min(b.y));
    let (right, bottom) = ((a.x + a.w).max(b.x + b.w), (a.y + a.h).max(b.y + b.h));
    PxRect::new(x, y, right - x, bottom - y)
}
