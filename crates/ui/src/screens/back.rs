//! The Back mark: what a player with a mouse or a finger alone clicks to
//! leave a screen that Cancel leaves. The screen holds a [`BackMark`],
//! shows it in its view as a [`BackView`] and does on its click what it
//! does on Cancel; the skin paints it ([`paint_back_mark`]).

use crate::ctx::{Ctx, GameData};
use crate::frame::color::{EngineColor, Rgb};
use crate::frame::draw::PanelKind;
use crate::frame::glyph_buffer::{GlyphBuffer, Rect};
use crate::frame::hit::{Hit, WidgetKey};
use crate::input::pointer::PointerInput;
use crate::prelude::*;
use crate::widgets::look::WidgetLook;

/// The text key of the Back mark's name.
pub const BACK_KEY: &str = "screen.back";
/// The widget key of the Back mark's hit area, on every screen that has
/// one.
pub const BACK_WIDGET: WidgetKey = WidgetKey(u16::MAX - 1);

/// The Back mark, as it is this frame.
///
/// Kind 4 of ADR-0039: build it with [`BackView::new`].
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct BackView {
    /// Its name in the player's language ("Back"); empty in a game without
    /// its text ([`BACK_KEY`]).
    pub label: String,
    /// Whether the pointer is over it.
    pub hovered: bool,
}

impl BackView {
    /// The mark named `label`, the pointer elsewhere.
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            hovered: false,
        }
    }
}

/// A screen's Back mark: whether the pointer is over it.
#[derive(Debug, Clone, Copy)]
pub(crate) struct BackMark {
    /// The widget key of its hit area.
    widget: WidgetKey,
    hovered: bool,
}

impl Default for BackMark {
    fn default() -> Self {
        Self::keyed(BACK_WIDGET)
    }
}

impl BackMark {
    /// The mark whose hit area is under `widget`: one of a frame round
    /// other screens, which have theirs under [`BACK_WIDGET`].
    pub(crate) const fn keyed(widget: WidgetKey) -> Self {
        Self {
            widget,
            hovered: false,
        }
    }

    /// The mark as plain data, where a click can reach it
    /// ([`Ctx::pointer_reaches`]).
    pub(crate) fn view<G: GameData>(self, ctx: &Ctx<G>) -> Option<BackView> {
        ctx.pointer_reaches().then(|| BackView {
            hovered: self.hovered,
            ..BackView::new(ctx.text_or(BACK_KEY, ""))
        })
    }

    /// Takes the frame's `pointer`: whether it clicked the mark.
    pub(crate) fn clicked(&mut self, pointer: Option<&PointerInput>) -> bool {
        let Some(pointer) = pointer else {
            return false;
        };
        let on = |hit: Option<Hit>| hit.is_some_and(|h| h.widget == self.widget);
        let clicked = on(pointer.clicked);
        if pointer.moved || clicked {
            // A click may open a question over the screen: the mark isn't
            // left lit under it.
            self.hovered = on(pointer.over) && !clicked;
        }
        clicked
    }
}

/// Paints the Back mark ` ◄ Back ` from the cell `at` on `bg`, the
/// background of a box of `kind`, as a focus bar while the pointer is over
/// it, and records its cells under [`BACK_WIDGET`]. A game's own painter
/// of a screen calls it, or records the same.
pub fn paint_back_mark<G: GameData>(
    ctx: &Ctx<G>,
    view: &BackView,
    buf: &mut GlyphBuffer,
    at: (i32, i32),
    on: (PanelKind, Rgb),
    look: &WidgetLook,
) {
    paint_mark(ctx, (view, BACK_WIDGET), buf, at, on, look);
}

/// [`paint_back_mark`] with its hit under `widget`.
pub(super) fn paint_mark<G: GameData>(
    ctx: &Ctx<G>,
    (view, widget): (&BackView, WidgetKey),
    buf: &mut GlyphBuffer,
    at: (i32, i32),
    (kind, bg): (PanelKind, Rgb),
    look: &WidgetLook,
) {
    let c = |e| ctx.palette.engine(e);
    let (x, y) = at;
    let shown = format!("◄ {}", view.label);
    let shown = shown.trim_end();
    let cells = Rect::new(x, y, buf.text_cells(shown) + 2, 1);
    buf.hit_cells(cells, widget, 0);
    if view.hovered {
        ctx.focus_bar(buf, (kind, bg), at, shown, (bg, c(look.bar)));
    } else {
        buf.print(x + 1, y, shown, c(EngineColor::Text), bg);
    }
}

/// Whether `pointer` clicked outside the box keyed `widget`
/// ([`Hit::OUTSIDE`]).
pub(crate) fn clicked_outside(pointer: Option<&PointerInput>, widget: WidgetKey) -> bool {
    let clicked = pointer.and_then(|p| p.clicked);
    clicked.is_some_and(|h| h.widget == widget && h.item == Hit::OUTSIDE)
}

#[cfg(test)]
mod tests;
