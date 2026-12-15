//! The 2D perspectives' look: [`Perspective2d`] gives each 2D marker of
//! [`shuyi_core::perspective`] the [`Projection`] its tiles are laid out
//! by (ADR-0009 §3, ADR-0003 §6).
//!
//! The markers sit in `shuyi-core`, below any drawing, so the simulation's
//! kits can name them; the projection is the drawing side's, and is here.
//! A world layer or a camera generic over `P: Perspective2d` reads `P`'s
//! projection from the type, and a 3D marker, which implements
//! [`Perspective`] alone, can't be put in one.
//!
//! With the `grid` feature (on by default), as [`Projection`] is.
//!
//! ```
//! use shuyi_core::perspective::TopDownGrid;
//! use shuyi_ui::frame::perspective::Perspective2d;
//! use shuyi_ui::grid::Projection;
//!
//! fn lay_out<P: Perspective2d>() -> Projection {
//!     P::PROJECTION
//! }
//!
//! assert_eq!(lay_out::<TopDownGrid>(), Projection::TopDown);
//! ```

use shuyi_core::perspective::{Perspective, TopDown, TopDownGrid};

use crate::grid::Projection;

/// A perspective drawn in 2D: a [`Perspective`] whose tiles are laid on
/// the screen by a [`Projection`].
///
/// A crate that adds a 2D marker implements this for it beside
/// [`Perspective`]; a 3D marker doesn't.
pub trait Perspective2d: Perspective {
    /// How this perspective's tiles are laid on the screen.
    const PROJECTION: Projection;
}

impl Perspective2d for TopDownGrid {
    const PROJECTION: Projection = Projection::TopDown;
}

/// Free movement seen from above lays its ground out as the grid does:
/// in squares, in rows and columns.
impl Perspective2d for TopDown {
    const PROJECTION: Projection = Projection::TopDown;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn projection_of<P: Perspective2d>(_marker: P) -> Projection {
        P::PROJECTION
    }

    #[test]
    fn each_top_down_marker_is_drawn_top_down() {
        assert_eq!(projection_of(TopDownGrid), Projection::TopDown);
        assert_eq!(projection_of(TopDown), Projection::TopDown);
    }
}
