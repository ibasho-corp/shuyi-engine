//! A console that grows by whole cells to the window's shape
//! ([`Aspect::Expand`], [`expand`]): the same cells at the same scale, more
//! of them where the game's own console leaves bars.

use super::place::{MAX_DRAW_PX, ScaleMode, scale};
use super::{ConsoleSpec, frame_of};

/// What a game's console does in a window of another shape
/// ([`GameData::aspect`](crate::GameData::aspect)).
///
/// ```
/// use shuyi_ui::frame::console::{Aspect, ConsoleSpec, ScaleMode, expand};
/// let own = ConsoleSpec::text(100, 32);
/// let aspect = Aspect::expand(200, 64);
/// let full_hd = expand(own, aspect, ScaleMode::Integer, (1920, 1080));
/// assert_eq!(full_hd, own.sized(120, 33));
/// ```
#[derive(Copy, Clone, PartialEq, Eq, Debug, Default)]
#[non_exhaustive]
pub enum Aspect {
    /// It stays the game's size, with bars around it.
    #[default]
    Keep,
    /// It grows by whole cells to fill the window's shape, from the game's
    /// own size, the smallest, up to these. Build it with
    /// [`Aspect::expand`].
    #[non_exhaustive]
    Expand {
        /// The most columns; fewer than the game's console has count as
        /// its own.
        max_cols: u16,
        /// The most rows; fewer than the game's console has count as its
        /// own.
        max_rows: u16,
    },
}

impl Aspect {
    /// [`Aspect::Expand`], up to `max_cols × max_rows` cells.
    pub const fn expand(max_cols: u16, max_rows: u16) -> Self {
        Self::Expand { max_cols, max_rows }
    }

    /// The console of `cols × rows` of `own`'s cells, held between `own`
    /// and the bounds: this aspect's, and what [`MAX_DRAW_PX`] pixels hold.
    pub(crate) fn hold(self, own: ConsoleSpec, cols: u16, rows: u16) -> ConsoleSpec {
        let Self::Expand { max_cols, max_rows } = self else {
            return own;
        };
        let side = |cells: u16, own: u16, max: u16, cell: u16| {
            let drawn = MAX_DRAW_PX / u32::from(cell.max(1));
            let drawn = u16::try_from(drawn).unwrap_or(u16::MAX);
            cells.min(max).min(drawn).max(own)
        };
        own.sized(
            side(cols, own.cols, max_cols, own.cell_w),
            side(rows, own.rows, max_rows, own.cell_h),
        )
    }
}

/// The console a game whose own is `spec` has in a `window` (width, height,
/// in window pixels), its frame scaled as `mode`: `spec` itself with
/// [`Aspect::Keep`], and with [`Aspect::Expand`] as many whole cells as the
/// window holds at the scale `spec` gets there ([`scale`]), from `spec`'s
/// own up to the aspect's, and to [`MAX_DRAW_PX`] pixels a side.
/// [`place`](super::place()) then gives the grown console that same scale.
/// A window that shows nothing of `spec`, or is too small for it at a whole
/// scale, gives `spec`.
pub fn expand(
    spec: ConsoleSpec,
    aspect: Aspect,
    mode: ScaleMode,
    window: (u32, u32),
) -> ConsoleSpec {
    let by = scale(mode, frame_of(spec), window);
    if by.num == 0 {
        return spec;
    }
    let cells = |space: u32, cell: u16| {
        let cell = u64::from(by.num) * u64::from(cell.max(1));
        let cells = u64::from(space) * u64::from(by.den) / cell;
        u16::try_from(cells).unwrap_or(u16::MAX)
    };
    let (cols, rows) = (cells(window.0, spec.cell_w), cells(window.1, spec.cell_h));
    aspect.hold(spec, cols, rows)
}

#[cfg(test)]
mod tests;
