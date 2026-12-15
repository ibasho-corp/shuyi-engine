//! What a stage is built for, named in its type (ADR-0009 §3).
//!
//! Each answer to the *Perspective* concern is a marker type that
//! implements [`Perspective`]: [`TopDownGrid`] for a top-down map of
//! tiles, and [`TopDown`] for free movement seen from above. A stage, a
//! world layer and a camera are generic over `P: Perspective`, and a kit
//! built for one answer takes only its marker. So a controller built for
//! a top-down stage, put in a stage of another perspective, doesn't
//! compile, and the error names both markers.
//!
//! The markers are plain types, so the simulation's kits can name them
//! here, below any drawing. How a 2D marker lays its tiles on the screen,
//! its `Projection`, is `shuyi-ui`'s: its trait `Perspective2d`, in
//! `shuyi_ui::frame::perspective`, gives each 2D marker its projection.
//! A 3D marker implements `Perspective` alone.
//!
//! Other crates add markers of their own: `Isometric` and `SideView`
//! (tickets 1126 and 1127), the 3D markers of `shuyi-3d` (3101) and the
//! dungeon crawler's `FirstPersonGrid` (2741).
//!
//! ```
//! use shuyi_core::perspective::{Perspective, TopDown};
//!
//! // A kit for free movement seen from above takes only `TopDown`.
//! fn steer<P: Perspective>(_stage: P) -> &'static str {
//!     P::NAME
//! }
//!
//! assert_eq!(steer(TopDown), "top-down");
//! ```

use core::fmt::Debug;
use core::hash::Hash;

/// A perspective: one answer to how a stage is seen, as a marker type
/// with no data (ADR-0009 §3).
///
/// A stage, a world layer or a camera is generic over `P: Perspective`,
/// and a kit built for one perspective takes only its marker. A crate
/// adds a perspective by implementing this for a marker of its own: a
/// unit struct, `Copy` and `Default`, so a stage can hold it for free.
pub trait Perspective: Copy + Default + Debug + Eq + Hash + Send + Sync + 'static {
    /// The perspective's name in tools and messages: its answer's id under
    /// the *Perspective* concern of the module catalog (`docs/modules.ron`,
    /// the `--perspective` of `shuyi new`), such as `top-down-grid`.
    const NAME: &'static str;
}

/// A top-down map of tiles: things stand on whole tiles and move from
/// tile to tile, seen from above (the tactics kit's grid, ADR-0003 §6).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct TopDownGrid;

impl Perspective for TopDownGrid {
    const NAME: &'static str = "top-down-grid";
}

/// Free movement seen from above: things move by fractions of a tile, in
/// any direction on the ground's plane (the top-down controller, 3610).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct TopDown;

impl Perspective for TopDown {
    const NAME: &'static str = "top-down";
}

#[cfg(test)]
mod tests {
    use super::*;

    fn name_of<P: Perspective>(_marker: P) -> &'static str {
        P::NAME
    }

    #[test]
    fn each_marker_is_a_perspective_with_its_own_name() {
        assert_eq!(name_of(TopDownGrid), "top-down-grid");
        assert_eq!(name_of(TopDown), "top-down");
        assert_ne!(TopDownGrid::NAME, TopDown::NAME);
    }

    #[test]
    fn a_marker_holds_no_data() {
        assert_eq!(core::mem::size_of::<TopDownGrid>(), 0);
        assert_eq!(core::mem::size_of::<TopDown>(), 0);
    }
}
