//! The glyph look of the debug screens: the debug menu ([`paint`]), the
//! glyph sampler ([`sampler`]), the scene camera (`paint_camera`, with
//! the `cinematic` feature), the sprite test ([`paint_sprite_test`]), the Debug key's hint ([`paint_hint`]), the debug view's screen
//! ([`paint_view`]) and its gizmos over the frame ([`paint_gizmos`]).

#[cfg(feature = "cinematic")]
use alloc::rc::Rc;

#[cfg(feature = "cinematic")]
use super::camera::SceneCameraView;
use super::gizmo::{Gizmo, Gizmos};
use super::sprite_test::SpriteTestView;
use super::view::DebugViewView;
use super::{DebugMenuView, SamplePanels};
use crate::ctx::{Ctx, GameData};
use crate::frame::color::{EngineColor, Palette};
use crate::frame::console::ConsoleSpec;
#[cfg(feature = "cinematic")]
use crate::frame::draw::PanelLook;
use crate::frame::gizmo::{GizmoItem, GizmoShape, LabelText};
use crate::frame::glyph_buffer::{BoxStyle, Cell, GlyphBuffer, Rect};
use crate::prelude::*;
use crate::screens::{center_x, print_centered, print_centered_styled};
use crate::text::StyledText;
use crate::widgets::menu;

/// Row of the debug menu's title.
const MENU_TITLE_ROW: i32 = 9;

/// Paints the debug menu's `view` over the whole of `buf`: the title, the
/// menu centred under it and the help line at the bottom.
pub fn paint<G: GameData>(ctx: &Ctx<G>, view: &DebugMenuView, buf: &mut GlyphBuffer) {
    let c = |e| ctx.palette.engine(e);
    let black = c(EngineColor::Background);
    buf.fill_rect(buf.bounds(), Cell::new(' ', c(EngineColor::Text), black));
    let hi = c(EngineColor::Highlight);
    print_centered(buf, MENU_TITLE_ROW, &view.title, hi, black);
    let (w, _) = menu::glyph::size(ctx, &view.menu);
    let x = center_x(buf, usize::try_from(w).unwrap_or(0));
    menu::glyph::paint(ctx, &view.menu, buf, x, MENU_TITLE_ROW + 2);
    let bottom = i32::from(buf.height()) - 1;
    let colors = ctx.palette.text_colors_on(c(EngineColor::TextDim), black);
    print_centered_styled(buf, bottom, &view.help, colors);
}

/// Paints the "Debug view" screen's `view` over the whole of `buf`, as
/// the debug menu is painted: the title, whether the game is paused under
/// it, the menu centred under that, the line saying no channel is offered
/// (if none is) under the menu, and the help line at the bottom.
pub fn paint_view<G: GameData>(ctx: &Ctx<G>, view: &DebugViewView, buf: &mut GlyphBuffer) {
    let c = |e| ctx.palette.engine(e);
    let black = c(EngineColor::Background);
    let dim = c(EngineColor::TextDim);
    buf.fill_rect(buf.bounds(), Cell::new(' ', c(EngineColor::Text), black));
    let hi = c(EngineColor::Highlight);
    print_centered(buf, MENU_TITLE_ROW, &view.title, hi, black);
    let colors = || ctx.palette.text_colors_on(dim, black);
    print_centered_styled(buf, MENU_TITLE_ROW + 1, &view.status, colors());
    let (w, h) = menu::glyph::size(ctx, &view.menu);
    let x = center_x(buf, usize::try_from(w).unwrap_or(0));
    menu::glyph::paint(ctx, &view.menu, buf, x, MENU_TITLE_ROW + 2);
    if let Some(empty) = &view.empty {
        print_centered(buf, MENU_TITLE_ROW + 3 + h, empty, dim, black);
    }
    let bottom = i32::from(buf.height()) - 1;
    print_centered_styled(buf, bottom, &view.help, colors());
}

/// Adds the debug view's `gizmos` to `buf` (ADR-0085), in the order
/// handed in, over everything drawn so far: each as an
/// [`Item::Gizmo`](crate::frame::Item::Gizmo) in its role's engine colour
/// from `palette` ([`GizmoRole::color`](super::GizmoRole::color)), never
/// the game's own. A label prints its text into the cells from the one
/// holding its pixel, keeping their backgrounds, and its item's clip is
/// those cells.
pub fn paint_gizmos(palette: &Palette, gizmos: &Gizmos, buf: &mut GlyphBuffer) {
    let (cell_w, cell_h) = (
        i32::from(buf.spec().cell_w).max(1),
        i32::from(buf.spec().cell_h).max(1),
    );
    for drawn in gizmos.drawn() {
        let color = palette.engine(drawn.role.color());
        let shape = match &drawn.gizmo {
            Gizmo::Rect { rect } => GizmoShape::Rect { rect: *rect },
            Gizmo::Line { from, to } => GizmoShape::Line {
                from: *from,
                to: *to,
            },
            Gizmo::Cross { at, size } => GizmoShape::Cross {
                at: *at,
                size: *size,
            },
            Gizmo::Circle { center, radius } => GizmoShape::Circle {
                center: *center,
                radius: *radius,
            },
            Gizmo::Label { at, text } => GizmoShape::Label {
                at: *at,
                text: LabelText::new(text),
            },
        };
        let mut item = GizmoItem::new(drawn.channel.id(), drawn.role, shape, color);
        if let GizmoShape::Label { at, text } = shape {
            let (cx, cy) = (at.0.div_euclid(cell_w), at.1.div_euclid(cell_h));
            let len = buf.text_cells(text.as_str());
            buf.print_fg(cx, cy, text.as_str(), color);
            item.clip = Rect::new(
                cx.saturating_mul(cell_w),
                cy.saturating_mul(cell_h),
                len.saturating_mul(cell_w),
                cell_h,
            );
        }
        buf.add_gizmo(item);
    }
}

/// Left column of the scene camera's title and the lines under it.
#[cfg(feature = "cinematic")]
const CAMERA_LEFT: i32 = 2;

/// Paints the scene camera's `view` over the whole of `buf`: the title,
/// the zoom and the help line; the picture through the window in a frame,
/// the caption over it and the text box over its corner.
#[cfg(feature = "cinematic")]
pub fn paint_camera(palette: &Palette, view: &SceneCameraView, buf: &mut GlyphBuffer) {
    let c = |e| palette.engine(e);
    let (black, text, hi) = (
        c(EngineColor::Background),
        c(EngineColor::Text),
        c(EngineColor::Highlight),
    );
    buf.fill_rect(buf.bounds(), Cell::new(' ', text, black));
    buf.print(CAMERA_LEFT, 0, &view.title, hi, black);
    let bottom = i32::from(buf.height()) - 1;
    let dim = c(EngineColor::TextDim);
    buf.print_styled(
        CAMERA_LEFT,
        bottom,
        &view.help,
        palette.text_colors_on(dim, black),
    );
    buf.print(CAMERA_LEFT, 2, &view.info, text, black);
    let Some((picture, frame)) = &view.shown else {
        return;
    };

    let window = view.layout.window;
    let border = Rect::new(window.x - 1, window.y - 1, window.w + 2, window.h + 2);
    let edge = PanelLook::new(BoxStyle::Single, text, black).with_border(c(EngineColor::Border));
    buf.panel(border, &edge, None);
    buf.fill_rect(window, Cell::see_through(' ', text));
    buf.set_backdrop(Rc::clone(picture), window, frame.origin_px, frame.zoom);
    // Glyphs over the scene, with no box behind them.
    buf.print_fg(window.x + 1, window.y, &view.caption, hi);

    let text_box = view.layout.text_box;
    let panel = c(EngineColor::Panel);
    let look = PanelLook::new(BoxStyle::Double, text, panel).with_border(c(EngineColor::Focus));
    buf.panel(text_box, &look, None);
    for (row, line) in (text_box.y + 1..).zip(&view.box_text) {
        buf.print(text_box.x + 2, row, line, text, panel);
    }
}

/// Left column of the sprite test's title and help line.
const SPRITE_LEFT: i32 = 2;

/// Paints the sprite test's `view` over the whole of `buf`: the title and
/// the help line; then what is missing, or each shot with its label, the
/// see-through one over a panel, the lines over the one under the glyphs,
/// and the text box, drawn after every sprite, so it cuts the last one.
pub fn paint_sprite_test(palette: &Palette, view: &SpriteTestView, buf: &mut GlyphBuffer) {
    let c = |e| palette.engine(e);
    let (black, text, dim, panel) = (
        c(EngineColor::Background),
        c(EngineColor::Text),
        c(EngineColor::TextDim),
        c(EngineColor::Panel),
    );
    buf.fill_rect(buf.bounds(), Cell::new(' ', text, black));
    let hi = c(EngineColor::Highlight);
    buf.print(SPRITE_LEFT, 0, &view.title, hi, black);
    let bottom = i32::from(buf.height()) - 1;
    let colors = palette.text_colors_on(dim, black);
    buf.print_styled(SPRITE_LEFT, bottom, &view.help, colors);
    if let Some(missing) = &view.missing {
        buf.print(SPRITE_LEFT, 2, missing, text, black);
        return;
    }
    buf.fill_rect(view.panel, Cell::new(' ', text, panel));
    buf.draw_box(view.panel, BoxStyle::Single, c(EngineColor::Border), panel);
    for shot in &view.shots {
        buf.print(shot.at.0, shot.at.1, &shot.label, dim, black);
        buf.add_sprite(shot.sprite);
    }
    let (x, y) = view.over_at;
    for (row, line) in (y..).zip(&view.over_text) {
        buf.print_fg(x, row, line, black);
    }
    buf.fill_rect(view.text_box, Cell::new(' ', text, panel));
    let focus = c(EngineColor::Focus);
    buf.draw_box(view.text_box, BoxStyle::Double, focus, panel);
    for (row, line) in (view.text_box.y + 1..).zip(&view.box_text) {
        buf.print(view.text_box.x + 2, row, line, text, panel);
    }
}

/// Prints `hint` (a screen's view holds the [`hint`](super::hint))
/// right-aligned on row `y`, one cell in from the edge, its key a key cap
/// where `buf` draws caps, unless those cells or the one before them
/// already hold text.
pub fn paint_hint(palette: &Palette, hint: &StyledText, buf: &mut GlyphBuffer, y: i32) {
    let len = i32::try_from(hint.width(buf.widths())).unwrap_or(i32::MAX);
    let x = i32::from(buf.width()) - 1 - len;
    let free = (x - 1..x + len).all(|cx| buf.get(cx, y).is_some_and(|c| c.glyph == ' '));
    if free {
        let dim = palette.engine(EngineColor::TextDim);
        let colors = palette.text_colors_on(dim, palette.engine(EngineColor::Background));
        buf.print_styled(x, y, hint, colors);
    }
}

/// Glyphs per sampler row; each glyph is followed by a blank cell.
pub const GLYPHS_PER_ROW: usize = 48;
/// Width of one palette swatch column (`██ name`).
pub const SWATCH_W: i32 = 19;
/// Longest colour name shown in a swatch column; longer names are cut.
const SWATCH_NAME_W: usize = SWATCH_W as usize - 5;
/// Swatch columns across the console.
pub const SWATCH_COLUMNS: i32 = 5;

/// Row of the "Palette" heading: right after the glyph grid's own title and
/// rows, no blank row between. Computed from `glyphs` (rather than a fixed
/// constant) so the bottom half doesn't waste rows the top half didn't use,
/// however many glyphs the font ends up with.
pub fn palette_top(glyphs: &[char]) -> i32 {
    let glyph_rows: i32 = glyphs
        .chunks(GLYPHS_PER_ROW)
        .count()
        .try_into()
        .unwrap_or(i32::MAX);
    1 + glyph_rows
}

/// Row where the sample panels start, for `palette`'s size and `glyphs`'
/// row count: the palette title, its swatch rows, then the sample sentence,
/// with no blank rows between (every row here is scarce once the palette is
/// large).
pub fn panels_top(palette: &Palette, glyphs: &[char]) -> i32 {
    panels_top_for(palette.iter().count(), glyphs)
}

/// [`panels_top`] for a palette of `colours` colours.
pub fn panels_top_for(colours: usize, glyphs: &[char]) -> i32 {
    let swatch_rows: i32 = colours
        .div_ceil(SWATCH_COLUMNS as usize)
        .try_into()
        .unwrap_or(i32::MAX);
    palette_top(glyphs) + 2 + swatch_rows
}

/// A buffer of a console of `spec`: the top half shows every glyph in
/// `glyphs` in a grid; the bottom half shows every palette colour as a
/// swatch plus its name, a line of sample text and the game's `panels`.
pub fn sampler(
    spec: ConsoleSpec,
    palette: &Palette,
    glyphs: &[char],
    panels: SamplePanels,
) -> GlyphBuffer {
    let c = |e| palette.engine(e);
    let (text, dim, black) = (
        c(EngineColor::Text),
        c(EngineColor::TextDim),
        c(EngineColor::Background),
    );
    let mut b = GlyphBuffer::with_spec(spec, Cell::new(' ', text, black));

    // check-text: not player text (debug tools are English only)
    let title = format!("Glyphs ({})", glyphs.len());
    b.print(1, 0, &title, c(EngineColor::Highlight), black);
    for (row, chunk) in (1..).zip(glyphs.chunks(GLYPHS_PER_ROW)) {
        for (col, &g) in (0..).zip(chunk) {
            b.print(2 + col * 2, row, &g.to_string(), text, black);
        }
    }

    let bottom = palette_top(glyphs);
    let colors: Vec<_> = palette.iter().collect();
    // check-text: not player text (debug tools are English only)
    let title = format!("Palette ({})", colors.len());
    b.print(1, bottom, &title, c(EngineColor::Highlight), black);
    for (i, &(name, rgb)) in (0..).zip(&colors) {
        let (x, y) = (
            1 + i % SWATCH_COLUMNS * SWATCH_W,
            bottom + 1 + i / SWATCH_COLUMNS,
        );
        b.print(x, y, "██", rgb, black);
        let name: String = name.chars().take(SWATCH_NAME_W).collect();
        b.print(x + 3, y, &name, dim, black);
    }

    let panels_top = panels_top(palette, glyphs);
    b.print(
        1,
        panels_top - 1,
        // check-text: not player text (debug tools are English only)
        "The quick brown fox jumps over the lazy dog. 0123456789 ÀÉÎÕÜ àéîõü ß ¿¡ «» ← ↑ → ↓",
        text,
        black,
    );
    panels(&mut b, palette, panels_top);
    b
}
