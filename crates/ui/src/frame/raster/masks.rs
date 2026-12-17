//! A buffer's masks in the raster ([`Masking`]): one flag a pixel of the
//! picture being drawn, made the first time a sprite marks it.

use crate::prelude::*;

use crate::frame::glyph_buffer::{MaskId, Masking};

/// The masks of the buffer being drawn into a picture `width` × `height`.
pub(super) struct Masks {
    width: u32,
    height: u32,
    set: [Option<Vec<bool>>; MaskId::COUNT as usize],
}

impl Masks {
    /// A picture's masks, all empty.
    pub(super) fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            set: Default::default(),
        }
    }

    /// The flag of pixel `(x, y)`, the nearest pixel on the picture when it
    /// is off it; `false` for a mask nothing marked or an empty picture.
    fn has(&self, mask: MaskId, x: i64, y: i64) -> bool {
        let Some(set) = &self.set[usize::from(mask.index())] else {
            return false;
        };
        if self.width == 0 || self.height == 0 {
            return false;
        }
        let clamp = |v: i64, size: u32| usize::try_from(v.clamp(0, i64::from(size) - 1));
        match (clamp(x, self.width), clamp(y, self.height)) {
            (Ok(x), Ok(y)) => set[y * self.width as usize + x],
            _ => false,
        }
    }

    /// Sets pixel `(x, y)` in `mask`; off the picture it does nothing.
    fn mark(&mut self, mask: MaskId, x: i64, y: i64) {
        let (Ok(x), Ok(y)) = (u32::try_from(x), u32::try_from(y)) else {
            return;
        };
        if x >= self.width || y >= self.height {
            return;
        }
        let size = self.width as usize * self.height as usize;
        let set = self.set[usize::from(mask.index())].get_or_insert_with(|| vec![false; size]);
        set[y as usize * self.width as usize + x as usize] = true;
    }

    /// Whether a sprite drawn as `masking` shows its pixel at `(x, y)`, a
    /// console pixel being `scale` of the picture's: anywhere when it is
    /// free or marks, where the mask is set for `Inside`, and on the mask's
    /// edge for `Edge` ([`Masking::Edge`]).
    pub(super) fn shows(&self, masking: Masking, (x, y): (i64, i64), scale: i64) -> bool {
        match masking {
            Masking::Inside(mask) => self.has(mask, x, y),
            Masking::Edge(mask, width) => {
                let d = i64::from(width) * scale;
                d > 0
                    && self.has(mask, x, y)
                    && [(d, 0), (-d, 0), (0, d), (0, -d)]
                        .iter()
                        .any(|&(dx, dy)| !self.has(mask, x + dx, y + dy))
            }
            Masking::Free | Masking::Marks(_) => true,
        }
    }

    /// What a sprite drawn as `masking` leaves in the masks where it
    /// covers `(x, y)` with a texel of alpha `alpha` (0 to 255).
    pub(super) fn leave(&mut self, masking: Masking, (x, y): (i64, i64), alpha: u8) {
        if let Masking::Marks(mask) = masking
            && alpha > 0
        {
            self.mark(mask, x, y);
        }
    }
}
