//! The glyph look of a [`Card`](super::Card): an empty box whose border
//! says its state. With the focus it is in the focus colour with a `►` in
//! the top border, under the pointer in the highlight with a `·`, held
//! down in the rules' colour with a `■`, and disabled it is dim. The
//! screen paints what is inside, over it.

use super::CardView;
use crate::ctx::{Ctx, GameData};
use crate::frame::draw::PanelKind;
use crate::frame::glyph_buffer::{Cell, GlyphBuffer, Rect};
use crate::widgets::look::WidgetLook;

/// Paints the box of `view` in `rect`, in the game's look, and records the
/// card's hit area on it.
pub fn paint<G: GameData>(ctx: &Ctx<G>, view: &CardView, buf: &mut GlyphBuffer, rect: Rect) {
    paint_in(ctx, view, buf, rect, &ctx.widget_look());
}

/// [`paint`] in `look`.
pub fn paint_in<G: GameData>(
    ctx: &Ctx<G>,
    view: &CardView,
    buf: &mut GlyphBuffer,
    rect: Rect,
    look: &WidgetLook,
) {
    let (role, mark) = if view.disabled {
        let role = if view.focused { look.bar_off } else { look.off };
        (role, look.off_mark.or(view.focused.then_some('►')))
    } else if view.pressed {
        (look.rule, Some('■'))
    } else if view.focused {
        (look.bar, Some('►'))
    } else if view.hover {
        (look.highlight, Some('·'))
    } else {
        (look.border, None)
    };
    let color = ctx.palette.engine(role);
    let panel = look.panel(&ctx.palette).with_border(color);
    let boxed = look.asked(ctx, PanelKind::Menu, panel);
    buf.panel(rect, &boxed, None);
    if let Some(mark) = mark {
        buf.set(rect.x + 1, rect.y, Cell::new(mark, color, boxed.bg));
    }
    buf.hit_cells(rect, view.widget, 0);
}
