//! The frame's whole-frame fields (ADR-0230): a [`Veil`] over everything,
//! the [`TransitionNote`] the snapshot prints while a look plays, and the
//! shake's offset. They are look only: no cell cuts them,
//! every painter draws the veil and the shake, and filling the whole frame
//! with a solid cell (how a frame is cleared) removes them.

use crate::prelude::*;

use super::GlyphBuffer;
use crate::frame::color::Rgb;

/// One colour over the whole frame, drawn last: over the backdrop, the
/// cells and every item, and never cut by cells. A screen transition's
/// [`Fade`](crate::frame::transition::TransitionLook::Fade) draws through
/// it. `alpha` 255 hides the frame, 0 draws as no veil.
///
/// ```
/// use shuyi_ui::frame::{Cell, GlyphBuffer, Rect, Rgb, Veil};
/// let black = Rgb::new(0, 0, 0);
/// let mut buf = GlyphBuffer::new(4, 2, Cell::new(' ', black, black));
/// buf.set_veil(Some(Veil::new(black, 128)));
/// assert_eq!(buf.veil().map(|v| v.alpha), Some(128));
/// // Clearing the frame removes it.
/// buf.fill_rect(buf.bounds(), Cell::new(' ', black, black));
/// assert_eq!(buf.veil(), None);
/// ```
#[derive(Copy, Clone, PartialEq, Eq, Debug, Hash)]
#[non_exhaustive]
pub struct Veil {
    /// Its colour.
    pub color: Rgb,
    /// How much of the frame it hides: 255 all, 0 none.
    pub alpha: u8,
}

impl Veil {
    /// A veil of `color` hiding `alpha` / 255 of the frame.
    pub const fn new(color: Rgb, alpha: u8) -> Self {
        Self { color, alpha }
    }
}

/// Which screen transition look a frame shows and how far it is, for the
/// snapshot (`--- transition: fade 375/1000 ---`) and for agents reading
/// it. Painters ignore it.
#[derive(Copy, Clone, PartialEq, Eq, Debug, Hash)]
#[non_exhaustive]
pub struct TransitionNote {
    /// The look's name
    /// ([`TransitionLook::name`](crate::frame::transition::TransitionLook::name)).
    pub look: &'static str,
    /// How far it is, in thousandths.
    pub permille: u16,
}

impl TransitionNote {
    /// The note of look `look` at `permille` thousandths.
    pub const fn new(look: &'static str, permille: u16) -> Self {
        Self { look, permille }
    }
}

/// A frame's whole-frame fields, kept boxed by the buffer (`None` when
/// all are at their defaults), so a frame without them, nearly every
/// frame, stays small.
#[derive(Copy, Clone, PartialEq, Eq, Debug, Default)]
pub(super) struct WholeFrame {
    veil: Option<Veil>,
    note: Option<TransitionNote>,
    shake: (i32, i32),
}

impl GlyphBuffer {
    /// Draws `veil` over the whole frame, or no veil with `None`
    /// ([`Veil`]). Filling the whole buffer with a solid cell removes it.
    pub fn set_veil(&mut self, veil: Option<Veil>) {
        self.change_whole(|whole| whole.veil = veil);
    }

    /// The veil drawn over the whole frame, if any.
    pub fn veil(&self) -> Option<Veil> {
        self.whole.as_deref().and_then(|whole| whole.veil)
    }

    /// Says which transition look the frame shows and how far it is, or
    /// that none plays with `None`. Filling the whole buffer with a solid
    /// cell removes it.
    pub fn set_transition_note(&mut self, note: Option<TransitionNote>) {
        self.change_whole(|whole| whole.note = note);
    }

    /// The transition look the frame shows, if any
    /// ([`set_transition_note`](Self::set_transition_note)).
    pub fn transition_note(&self) -> Option<TransitionNote> {
        self.whole.as_deref().and_then(|whole| whole.note)
    }

    /// Moves the whole frame by `(dx, dy)` whole console pixels as it is
    /// painted: its backdrop, cells and items, never its veil
    /// ([`shake`](crate::frame::shake)). Every painter draws it so; what
    /// moves past an edge is cut off or drawn over what is around the
    /// console, and the edge left bare shows the clear colour. Filling the
    /// whole buffer with a solid cell sets it back to `(0, 0)`.
    ///
    /// ```
    /// use shuyi_ui::frame::{Cell, GlyphBuffer, Rgb};
    /// let black = Rgb::new(0, 0, 0);
    /// let mut buf = GlyphBuffer::new(4, 2, Cell::new(' ', black, black));
    /// buf.set_shake(3, -1);
    /// assert_eq!(buf.shake(), (3, -1));
    /// buf.fill_rect(buf.bounds(), Cell::new(' ', black, black));
    /// assert_eq!(buf.shake(), (0, 0));
    /// ```
    pub fn set_shake(&mut self, dx: i32, dy: i32) {
        self.change_whole(|whole| whole.shake = (dx, dy));
    }

    /// How far the whole frame is moved as it is painted, in whole console
    /// pixels ([`set_shake`](Self::set_shake)): `(0, 0)` unless it shakes.
    pub fn shake(&self) -> (i32, i32) {
        self.whole.as_deref().map_or((0, 0), |whole| whole.shake)
    }

    /// Changes the whole-frame fields with `change`, keeping `None` for
    /// none, so two frames without them are equal.
    fn change_whole(&mut self, change: impl FnOnce(&mut WholeFrame)) {
        let mut whole = self.whole.take().map_or_else(WholeFrame::default, |w| *w);
        change(&mut whole);
        self.whole = (whole != WholeFrame::default()).then(|| Box::new(whole));
    }

    /// Shows all of `other` in place of this frame (its cells, items,
    /// backdrop, veil, note and shake), keeping this frame's painted pictures
    /// (with those `other` shows), widths and key caps: a frame kept from
    /// before, shown again in the buffer its owner draws into.
    pub(crate) fn show_frame_of(&mut self, other: &GlyphBuffer) {
        let pictures = core::mem::take(&mut self.pictures);
        let widths = self.widths.clone();
        let key_caps = self.key_caps.take();
        self.clone_from(other);
        self.pictures = pictures;
        self.absorb_pictures(other);
        self.widths = widths;
        self.key_caps = key_caps;
    }
}
