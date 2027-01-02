//! The frame's whole-frame fields (ADR-0230): a [`Veil`] over everything,
//! the [`TransitionNote`] the snapshot prints while a look plays, and the
//! shake's offset. They are look only: no cell cuts them,
//! every painter draws the veil and the shake, and filling the whole frame
//! with a solid cell (how a frame is cleared) removes them.

use crate::prelude::*;

use super::{GlyphBuffer, Item, LostText};
use crate::frame::color::Rgb;
use crate::frame::painted::HeldPictures;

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

/// What a frame has beside its cells and items. Its look is only its veil,
/// note, shake and glyph scale: the text it noted is no part of it.
#[derive(Clone, Debug)]
pub(super) struct WholeFrame {
    veil: Option<Veil>,
    note: Option<TransitionNote>,
    shake: (i32, i32),
    /// How many console pixels a pixel of the font is, 1 or more.
    pub(super) glyph_scale: u8,
    /// The text that didn't fit, or `None` while nothing watches.
    pub(super) lost: Option<Vec<LostText>>,
}

impl WholeFrame {
    /// What a frame that has none of it shows.
    const PLAIN: Self = Self {
        veil: None,
        note: None,
        shake: (0, 0),
        glyph_scale: 1,
        lost: None,
    };

    /// Whether the two frames show the same.
    fn looks_as(&self, other: &Self) -> bool {
        (self.veil, self.note, self.shake, self.glyph_scale)
            == (other.veil, other.note, other.shake, other.glyph_scale)
    }

    /// Whether there is nothing to keep.
    fn is_plain(&self) -> bool {
        self.lost.is_none() && self.looks_as(&Self::PLAIN)
    }
}

/// A buffer's [`WholeFrame`], boxed, and `None` when plain, so nearly every
/// frame stays small, as each is moved about. Equal by what it shows.
#[derive(Clone, Debug, Default)]
pub(super) struct Whole(Option<Box<WholeFrame>>);

impl PartialEq for Whole {
    fn eq(&self, other: &Self) -> bool {
        let plain = &WholeFrame::PLAIN;
        let (a, b) = (self.get(), other.get());
        a.unwrap_or(plain).looks_as(b.unwrap_or(plain))
    }
}

impl Whole {
    /// The fields, or `None` when all are plain.
    pub(super) fn get(&self) -> Option<&WholeFrame> {
        self.0.as_deref()
    }

    /// The text noted, while something watches.
    pub(super) fn lost_mut(&mut self) -> Option<&mut Vec<LostText>> {
        self.0.as_deref_mut()?.lost.as_mut()
    }

    /// Changes the fields with `change`.
    pub(super) fn change(&mut self, change: impl FnOnce(&mut WholeFrame)) {
        if let Some(whole) = self.0.as_deref_mut() {
            change(whole);
            if whole.is_plain() {
                self.0 = None;
            }
        } else {
            let mut whole = WholeFrame::PLAIN;
            change(&mut whole);
            if !whole.is_plain() {
                self.0 = Some(Box::new(whole));
            }
        }
    }

    /// Removes what a cleared frame loses: the veil, the note and the
    /// shake. The buffer keeps its glyph scale and what it noted.
    pub(super) fn clear(&mut self) {
        self.change(|whole| {
            (whole.veil, whole.note, whole.shake) = (None, None, (0, 0));
        });
    }
}

impl GlyphBuffer {
    /// Draws `veil` over the whole frame, or no veil with `None`
    /// ([`Veil`]). Filling the whole buffer with a solid cell removes it.
    pub fn set_veil(&mut self, veil: Option<Veil>) {
        self.whole.change(|whole| whole.veil = veil);
    }

    /// The veil drawn over the whole frame, if any.
    pub fn veil(&self) -> Option<Veil> {
        self.whole.get().and_then(|whole| whole.veil)
    }

    /// Says which transition look the frame shows and how far it is, or
    /// that none plays with `None`. Filling the whole buffer with a solid
    /// cell removes it.
    pub fn set_transition_note(&mut self, note: Option<TransitionNote>) {
        self.whole.change(|whole| whole.note = note);
    }

    /// The transition look the frame shows, if any
    /// ([`set_transition_note`](Self::set_transition_note)).
    pub fn transition_note(&self) -> Option<TransitionNote> {
        self.whole.get().and_then(|whole| whole.note)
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
        self.whole.change(|whole| whole.shake = (dx, dy));
    }

    /// How far the whole frame is moved as it is painted, in whole console
    /// pixels ([`set_shake`](Self::set_shake)): `(0, 0)` unless it shakes.
    pub fn shake(&self) -> (i32, i32) {
        self.whole.get().map_or((0, 0), |whole| whole.shake)
    }

    /// Shows all of `other` in place of this frame (its cells, items,
    /// backdrop, veil, note and shake), keeping this frame's painted pictures,
    /// widths and key caps: a frame kept from before, shown again in the
    /// buffer its owner draws into. Where `other`, or its backdrop's scene,
    /// shows a picture this frame lacks or has painted otherwise,
    /// `other`'s is shown, and this frame's waits in `held`.
    pub(crate) fn show_frame_of(&mut self, other: &GlyphBuffer, held: &mut HeldPictures) {
        let pictures = core::mem::take(&mut self.pictures);
        let widths = self.widths.clone();
        let key_caps = self.key_caps.take();
        self.clone_from(other);
        self.pictures = pictures;
        let scene = other.backdrop().map(|backdrop| backdrop.scene().items());
        for item in other.items().iter().chain(scene.into_iter().flatten()) {
            if let Item::Painted(p) = item
                && let Some(old) = other.pictures.get(p.picture)
            {
                held.show(&mut self.pictures, p.picture, old);
            }
        }
        self.widths = widths;
        self.key_caps = key_caps;
    }
}
