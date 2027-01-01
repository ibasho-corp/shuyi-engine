//! The glyph look of the level select: the console cleared, the title
//! centered near the top, the menu
//! ([`menu::glyph::paint`](crate::widgets::menu::glyph::paint), which
//! records the rows' hit areas for the pointer) centered under it, and the
//! help line on the last row. A menu taller than the rows left between the
//! title and the help scrolls, keeping the focus in view, so a Playdate's
//! 15 rows show a long list too. The Back mark is in the top left corner
//! ([`paint_back_mark`]). A [`layout`] places the three. Everything
//! about the look lives here;
//! nothing here decides what the screen shows. Another look is another
//! `paint` of the same view.

use super::view::LevelSelectView;
use crate::ctx::{Ctx, GameData};
use crate::frame::color::EngineColor;
use crate::frame::draw::PanelKind;
use crate::frame::glyph_buffer::{Cell, GlyphBuffer, Rect};
use crate::layout::{Align, Edges, Layout, Length, Node, NodeKey, Style, layout};
use crate::prelude::*;
use crate::screens::{line_node, paint_back_mark, print_in, print_in_styled};
use crate::widgets::list::{Scroll, window_for};
use crate::widgets::menu::glyph as menu;
use crate::widgets::{MenuView, Size};
use shuyi_assets::lang::text_width;

/// Consoles at least this tall leave three rows above the title; shorter
/// ones one.
const ROOMY: u16 = 24;

/// The title's line.
const TITLE: NodeKey = NodeKey(0);
/// The menu's box, and the rows it may take.
const MENU: NodeKey = NodeKey(1);
/// The help line.
const HELP: NodeKey = NodeKey(2);

/// Where the parts of `view` go on `buf`: the title and the help line a
/// row each, the menu all the rows between them, a blank one on each side.
fn places<G: GameData>(ctx: &Ctx<G>, view: &LevelSelectView, buf: &GlyphBuffer) -> Layout {
    let top = if buf.height() >= ROOMY { 3 } else { 1 };
    let widths = buf.widths();
    let (w, _) = menu::size(ctx, &view.menu);
    // An item and the box's border at the least: a longer menu scrolls.
    let menu = Node::leaf(Size { w, h: 3 }).styled(Style::row().with_height(Length::Fill));
    let screen = Node::new(
        Style::column()
            .with_padding(Edges { top, ..Edges::ZERO })
            .with_gap(1)
            .with_align(Align::Center),
        vec![
            line_node(text_width(&view.title, widths)).keyed(TITLE),
            menu.keyed(MENU),
            line_node(view.help.width(widths)).keyed(HELP),
        ],
    );
    let Rect { w, h, .. } = buf.bounds();
    layout(&screen, Size { w, h })
}

/// Paints the level select's `view` over the whole of `buf`: on a console
/// 24 rows or taller, the title on row 3, otherwise on row 1; the
/// menu a blank row under it; the help on the last row, a blank row under
/// the menu at least. The title is in [`Highlight`](EngineColor::Highlight)
/// and the help in [`TextDim`](EngineColor::TextDim), on
/// [`Background`](EngineColor::Background).
pub fn paint<G: GameData>(ctx: &Ctx<G>, view: &LevelSelectView, buf: &mut GlyphBuffer) {
    let c = |e| ctx.palette.engine(e);
    let bg = c(EngineColor::Background);
    buf.fill_rect(buf.bounds(), Cell::new(' ', bg, bg));
    let places = places(ctx, view, buf);
    let highlight = c(EngineColor::Highlight);
    print_in(buf, places.rect(TITLE), &view.title, highlight, bg);
    let at = places.rect(MENU);
    // The rows the items may take: the menu's, less its box's border.
    let room = usize::try_from(at.h - 2).unwrap_or(0).max(1);
    menu::paint(ctx, &fit(&view.menu, room), buf, at.x, at.y);
    if let Some(back) = &view.back {
        let on = (PanelKind::Menu, bg);
        paint_back_mark(ctx, back, buf, (0, 0), on, &ctx.widget_look());
    }
    let dim = ctx.palette.text_colors_on(c(EngineColor::TextDim), bg);
    print_in_styled(buf, places.rect(HELP), &view.help, dim);
}

/// `menu` showing at most `room` items, the focused one among them: all of
/// them if they fit ([`window_for`] gives the whole list then).
fn fit(menu: &MenuView, room: usize) -> MenuView {
    let focus = menu.items.iter().position(|i| i.focused).unwrap_or(0);
    let rows = vec![1; menu.items.len()];
    let window = window_for(&rows, focus, room, Scroll::KeepInView, 0);
    let mut shown = menu.clone();
    shown.first_shown = window.start;
    shown.shown = window.len();
    shown
}
