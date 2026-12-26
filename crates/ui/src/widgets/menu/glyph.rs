//! The glyph look of a [`Menu`](super::Menu): paints a [`MenuView`] as a
//! single-line box of text rows with the focused one as a bar and, when
//! its items have notes, the focused item's note under a rule. A menu that
//! scrolls shows its window, with a mark on the border where more items
//! are out of the box. Everything
//! about the look lives here; nothing here decides what the menu shows.
//! It records where it painted as hit areas, the box and each row shown,
//! for the pointer ([`crate::frame::hit`]).
//! Another look is another `paint` of the same view.

use super::view::{MenuItemView, MenuView, SuffixKind};
use crate::ctx::{Ctx, GameData};
use crate::frame::color::{EngineColor, Palette};
use crate::frame::draw::{FocusRow, PanelKind, PanelLook};
use crate::frame::glyph_buffer::{BoxStyle, Cell, GlyphBuffer, Rect};
use crate::frame::hit::Hit;
use crate::prelude::*;
use shuyi_assets::font::CellWidths;
use shuyi_assets::lang::text_width;

/// What each item's label says, in the player's language: the view's
/// labels as [`Ctx::label`] words them, in order.
fn labels<G: GameData>(ctx: &Ctx<G>, view: &MenuView) -> Vec<String> {
    view.items.iter().map(|i| ctx.label(&i.label)).collect()
}

/// Cells `label` and the suffix of `item` take, measured with `widths`.
fn width(item: &MenuItemView, label: &str, widths: &CellWidths) -> usize {
    let suffix = item
        .suffix
        .as_ref()
        .map_or(0, |(t, _)| text_width(t, widths) + 1);
    text_width(label, widths) + suffix
}

/// Cells the note of `item` takes, measured with `widths`.
fn note_width(item: &MenuItemView, widths: &CellWidths) -> usize {
    item.note.as_ref().map_or(0, |n| text_width(n, widths))
}

/// Whether the menu has a note row: some item has a note.
fn has_notes(view: &MenuView) -> bool {
    view.items.iter().any(|i| i.note.is_some())
}

/// Box size in cells: the widest label in the player's language (or note,
/// so the box keeps its width as the focus moves or the menu scrolls) plus
/// a space and a border on each side, by one row per item shown plus the
/// border, and a rule and a note row if any item has a note.
pub fn size<G: GameData>(ctx: &Ctx<G>, view: &MenuView) -> (i32, i32) {
    size_with(view, &labels(ctx, view), ctx.widths())
}

/// [`size`], the labels worded as `labels` and measured with `widths`.
fn size_with(view: &MenuView, labels: &[String], widths: &CellWidths) -> (i32, i32) {
    let widest = view
        .items
        .iter()
        .zip(labels)
        .map(|(i, label)| width(i, label, widths).max(note_width(i, widths)))
        .max()
        .unwrap_or(0);
    let w = i32::try_from(widest).unwrap_or(i32::MAX).saturating_add(4);
    let notes = if has_notes(view) { 2 } else { 0 };
    let h = i32::try_from(view.shown_items().len())
        .unwrap_or(i32::MAX)
        .saturating_add(2 + notes);
    (w, h)
}

/// The colour of the text after a label: the warning colour for a
/// warning, dim for an aside.
pub const fn suffix_color(kind: SuffixKind) -> EngineColor {
    match kind {
        SuffixKind::Warning => EngineColor::Warning,
        SuffixKind::Aside => EngineColor::TextDim,
    }
}

/// Paints `view` with its top-left corner at `(x, y)`: a
/// [`Panel`](EngineColor::Panel) box with a [`Border`](EngineColor::Border)
/// single line, items in [`Text`](EngineColor::Text), disabled ones in
/// [`TextDim`](EngineColor::TextDim), and the focused one as a bar of panel
/// text on [`Focus`](EngineColor::Focus) (on the border's color for a
/// disabled one: a menu that browses disabled items). Under the items, if
/// any has a note: a border rule and the focused item's note in text. A
/// scrolled menu paints only the items it shows, with a `▲` in the top
/// border if there are more above and a `▼` in the border under them if
/// there are more below, in text. Labels are in the player's language
/// ([`Ctx::label`]). It records the box as a hit area of the view's
/// widget ([`Hit::AREA`]), then each row shown as its item's index. The
/// box is drawn in the look the game gives a [`PanelKind::Menu`] from
/// [`look`] ([`Ctx::panel_look`]).
pub fn paint<G: GameData>(ctx: &Ctx<G>, view: &MenuView, buf: &mut GlyphBuffer, x: i32, y: i32) {
    let look = ctx.panel_look(PanelKind::Menu, look(ctx));
    if let Some(row) = paint_rows(ctx, view, buf, (x, y), &look) {
        ctx.focus_row(buf, &row);
    }
}

/// The look [`paint`] gives a menu's box: single lines in the palette's
/// border colour, its text colour on its panel colour.
pub fn look<G: GameData>(ctx: &Ctx<G>) -> PanelLook {
    let color = |e| ctx.palette.engine(e);
    PanelLook::new(
        BoxStyle::Single,
        color(EngineColor::Text),
        color(EngineColor::Panel),
    )
    .with_border(color(EngineColor::Border))
}

/// [`paint`] in the box `look`: start from [`look`] and
/// change what differs, such as a picture frame
/// ([`PanelLook::with_frame`]) or the background. The rows' background is
/// `look.bg`; the focus bar and the text keep the palette's colours. With
/// a frame, the note's rule has no joins in the border.
pub fn paint_with<G: GameData>(
    ctx: &Ctx<G>,
    view: &MenuView,
    buf: &mut GlyphBuffer,
    x: i32,
    y: i32,
    look: &PanelLook,
) {
    paint_rows(ctx, view, buf, (x, y), look);
}

/// [`paint_with`], returning the focused row it painted as a bar, if one
/// is shown, for the game ([`Ctx::focus_row`]).
fn paint_rows<G: GameData>(
    ctx: &Ctx<G>,
    view: &MenuView,
    buf: &mut GlyphBuffer,
    (x, y): (i32, i32),
    look: &PanelLook,
) -> Option<FocusRow> {
    let palette: &Palette = &ctx.palette;
    let mut focused = None;
    let color = |e| palette.engine(e);
    let bg = look.bg;
    let labels = labels(ctx, view);
    let (w, h) = size_with(view, &labels, buf.widths());
    let rect = Rect::new(x, y, w, h);
    buf.panel(rect, look, None);
    buf.hit_cells(rect, view.widget, Hit::AREA);
    let first = view.first_shown.min(view.items.len());
    let shown = view.shown_items().iter().zip(&labels[first..]);
    for ((row, index), (item, label)) in (y + 1..).zip(first..).zip(shown) {
        let index = u32::try_from(index).unwrap_or(Hit::AREA);
        buf.hit_cells(Rect::new(x + 1, row, w - 2, 1), view.widget, index);
        let (fg, row_bg) = match (item.focused, item.enabled) {
            (true, false) => (bg, color(EngineColor::Border)),
            (false, false) => (color(EngineColor::TextDim), bg),
            (true, true) => (bg, color(EngineColor::Focus)),
            (false, true) => (color(EngineColor::Text), bg),
        };
        let cells = Rect::new(x + 1, row, w - 2, 1);
        buf.fill_rect(cells, Cell::new(' ', fg, row_bg));
        if item.focused {
            let focus = FocusRow::new(PanelKind::Menu, cells, bg).with_enabled(item.enabled);
            focused = Some(focus);
        }
        buf.print(x + 2, row, label, fg, row_bg);
        if let Some((text, kind)) = &item.suffix {
            let at = x + 3 + buf.text_cells(label);
            // On the focus bar the colour would vanish: keep the bar's.
            let fg = if item.focused {
                fg
            } else {
                color(suffix_color(*kind))
            };
            buf.print(at, row, text, fg, row_bg);
        }
    }
    let notes = if has_notes(view) { 2 } else { 0 };
    let mark = |buf: &mut GlyphBuffer, row, glyph| {
        buf.set(
            x + w - 2,
            row,
            Cell::new(glyph, color(EngineColor::Text), bg),
        );
    };
    if has_notes(view) {
        let rule = y + h - 3;
        let border = look.border;
        buf.fill_rect(Rect::new(x + 1, rule, w - 2, 1), Cell::new('─', border, bg));
        if look.frame.is_none() {
            buf.set(x, rule, Cell::new('├', border, bg));
            buf.set(x + w - 1, rule, Cell::new('┤', border, bg));
        }
        if let Some(note) = view.focused().and_then(|i| i.note.as_ref()) {
            buf.print(x + 2, rule + 1, note, color(EngineColor::Text), bg);
        }
    }
    if view.more_above() {
        mark(buf, y, '▲');
    }
    if view.more_below() {
        mark(buf, y + h - 1 - notes, '▼');
    }
    focused
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::frame::color::tests::engine_palette;
    use crate::toy::ToyCtx;

    /// The toy's context, painting in the engine's test palette.
    fn ctx() -> ToyCtx {
        let mut c = crate::toy::ctx();
        c.palette = engine_palette();
        c
    }

    fn size(view: &MenuView) -> (i32, i32) {
        super::size(&ctx(), view)
    }

    fn item(label: &str, enabled: bool, focused: bool) -> MenuItemView {
        MenuItemView {
            label: label.into(),
            suffix: None,
            note: None,
            enabled,
            focused,
        }
    }

    fn painted(view: &MenuView) -> (GlyphBuffer, Palette) {
        let c = ctx();
        let p = c.palette.clone();
        let (w, h) = size(view);
        let blank = Cell::new(
            ' ',
            p.engine(EngineColor::Text),
            p.engine(EngineColor::Background),
        );
        let mut buf = GlyphBuffer::new(
            u16::try_from(w + 2).unwrap(),
            u16::try_from(h + 2).unwrap(),
            blank,
        );
        paint(&c, view, &mut buf, 1, 1);
        (buf, p)
    }

    fn row(buf: &GlyphBuffer, y: i32) -> String {
        (0..i32::from(buf.width()))
            .map(|x| buf.get(x, y).map_or(' ', |c| c.glyph))
            .collect()
    }

    #[test]
    fn the_box_is_the_widest_item_plus_a_space_and_border_each_side() {
        assert_eq!(size(&MenuView::new(vec![])), (4, 2));
        let view = MenuView::new(vec![item("a", true, true), item("bcd", false, false)]);
        assert_eq!(size(&view), (7, 4));
        // A suffix counts, with the space before it.
        let mut with = item("ab", true, true);
        with.suffix = Some(("(x)".to_owned(), SuffixKind::Warning));
        assert_eq!(size(&MenuView::new(vec![with])), (10, 3));
    }

    #[test]
    fn items_are_painted_one_to_a_row_inside_the_border() {
        let view = MenuView::new(vec![item("Move", true, false), item("Wait", true, true)]);
        let (buf, _) = painted(&view);
        assert_eq!(row(&buf, 1).trim(), "┌──────┐");
        assert_eq!(row(&buf, 2).trim(), "│ Move │");
        assert_eq!(row(&buf, 3).trim(), "│ Wait │");
        assert_eq!(row(&buf, 4).trim(), "└──────┘");
    }

    #[test]
    fn the_focused_item_is_a_bar_and_a_disabled_one_is_dim() {
        let view = MenuView::new(vec![
            item("Move", true, false),
            item("Attack", false, false),
            item("Wait", true, true),
        ]);
        let (buf, p) = painted(&view);
        let bar = p.engine(EngineColor::Focus);
        let at = |x, y| *buf.get(x, y).unwrap();
        // The bar fills the row inside the border, in the panel's colour.
        assert_eq!(at(2, 4).bg, bar);
        assert_eq!(at(2, 4).fg, p.engine(EngineColor::Panel));
        assert_eq!(at(8, 4).bg, bar);
        assert_ne!(at(2, 2).bg, bar);
        assert_eq!(at(3, 2).fg, p.engine(EngineColor::Text));
        assert_eq!(at(3, 3).fg, p.engine(EngineColor::TextDim));
        assert_ne!(at(3, 3).bg, bar);
    }

    #[test]
    fn the_focused_items_note_shows_under_a_rule_at_the_widest_notes_width() {
        let mut brace = item("Brace", true, true);
        brace.note = Some("self: Def +5".to_owned());
        let mut push = item("Nudge", false, false);
        push.note = Some("push 1 tile, 5 on impact".to_owned());
        let view = MenuView::new(vec![brace, push]);
        // As wide as the longest note, whichever item has the focus.
        assert_eq!(size(&view), (28, 6));
        let (buf, p) = painted(&view);
        assert_eq!(row(&buf, 4).trim(), "├──────────────────────────┤");
        assert_eq!(row(&buf, 5).trim(), "│ self: Def +5             │");
        assert_eq!(row(&buf, 6).trim(), "└──────────────────────────┘");
        assert_eq!(buf.get(3, 5).unwrap().fg, p.engine(EngineColor::Text));
    }

    #[test]
    fn a_focused_disabled_item_is_a_muted_bar_with_its_note() {
        let mut brace = item("Brace", true, false);
        brace.note = Some("self".to_owned());
        let mut push = item("Nudge", false, true);
        push.note = Some("push".to_owned());
        push.suffix = Some(("no uses left".to_owned(), SuffixKind::Warning));
        let view = MenuView::new(vec![brace, push]);
        let (buf, p) = painted(&view);
        let at = |x, y| *buf.get(x, y).unwrap();
        assert_eq!(at(2, 3).bg, p.engine(EngineColor::Border));
        assert_eq!(at(3, 3).fg, p.engine(EngineColor::Panel));
        // The reason takes the bar's colour too.
        assert_eq!(at(9, 3).fg, p.engine(EngineColor::Panel));
        assert_eq!(row(&buf, 5).trim(), "│ push               │");
    }

    #[test]
    fn a_scrolled_menu_marks_the_border_where_more_items_are() {
        let mut items: Vec<_> = (0..5)
            .map(|i| item(&format!("{i}"), true, i == 2))
            .collect();
        items[2].note = Some("two".to_owned());
        let mut view = MenuView::new(items);
        (view.first_shown, view.shown) = (1, 3);
        assert_eq!(size(&view), (7, 7));
        let (buf, _) = painted(&view);
        assert_eq!(row(&buf, 1).trim(), "┌────▲┐");
        assert_eq!(row(&buf, 2).trim(), "│ 1   │");
        assert_eq!(row(&buf, 4).trim(), "│ 3   │");
        // With notes, the mark below is on the rule.
        assert_eq!(row(&buf, 5).trim(), "├────▼┤");
        assert_eq!(row(&buf, 6).trim(), "│ two │");
        assert_eq!(row(&buf, 7).trim(), "└─────┘");
    }

    #[test]
    fn a_menu_without_notes_has_no_rule() {
        let view = MenuView::new(vec![item("Wait", true, true)]);
        assert_eq!(size(&view), (8, 3));
    }

    #[test]
    fn a_suffix_keeps_its_colour_except_on_the_focus_bar() {
        let mut broken = item("Sword", false, false);
        broken.suffix = Some(("(broken)".to_owned(), SuffixKind::Warning));
        let mut focused = item("Axe", true, true);
        focused.suffix = Some(("(worn)".to_owned(), SuffixKind::Warning));
        let view = MenuView::new(vec![broken, focused]);
        let (buf, p) = painted(&view);
        let at = |x, y| *buf.get(x, y).unwrap();
        // After the label and a space: column 3 + 5 on the first row.
        assert_eq!(row(&buf, 2).trim(), "│ Sword (broken) │");
        assert_eq!(at(9, 2).glyph, '(');
        assert_eq!(at(9, 2).fg, p.engine(EngineColor::Warning));
        assert_eq!(at(7, 3).glyph, '(');
        assert_eq!(at(7, 3).fg, p.engine(EngineColor::Panel));
    }

    #[test]
    fn a_menu_in_a_framed_look_has_its_background_and_no_joins() {
        use crate::frame::color::Rgb;
        use crate::frame::draw::PanelFrame;
        use crate::frame::slice::{Borders, NineSlice};
        use shuyi_assets::image::{ImageInfo, ImageRect, ImageTable, Picture};
        let table = ImageTable::new([("frame.png", ImageInfo::new(9, 9))].into());
        let rect = ImageRect {
            x: 0,
            y: 0,
            w: 9,
            h: 9,
        };
        let picture = Picture {
            image: table.id("frame.png").unwrap(),
            rect,
        };
        let frame = PanelFrame::new(NineSlice::new(picture, Borders::uniform(3)));
        let painter = ctx();
        let mut look = super::look(&painter).with_frame(Some(frame));
        let plum = Rgb::new(58, 44, 54);
        look.bg = plum;
        let mut brace = item("Brace", true, false);
        brace.note = Some("self: Def +5".to_owned());
        let view = MenuView::new(vec![brace, item("Wait", true, true)]);
        let (wide, tall) = size(&view);
        let blank = Cell::new(' ', plum, plum);
        let mut buf = GlyphBuffer::new(
            u16::try_from(wide).unwrap(),
            u16::try_from(tall).unwrap(),
            blank,
        );
        paint_with(&painter, &view, &mut buf, 0, 0, &look);
        // No lines: the rule keeps its `─` but not its joins.
        assert_eq!(row(&buf, 0).trim(), "");
        assert_eq!(buf.get(0, 3).unwrap().glyph, ' ');
        assert_eq!(buf.get(1, 3).unwrap().glyph, '─');
        // The unfocused row is on the look's background; the bar isn't.
        assert_eq!(buf.get(3, 1).unwrap().bg, plum);
        assert_eq!(
            buf.get(3, 2).unwrap().bg,
            painter.palette.engine(EngineColor::Focus)
        );
        assert_ne!(buf.sprites().len(), 0);
        // `paint` is `paint_with` in `look`.
        let (mut plain, mut with) = (buf.clone(), buf);
        paint(&painter, &view, &mut plain, 0, 0);
        paint_with(&painter, &view, &mut with, 0, 0, &super::look(&painter));
        assert_eq!(plain, with);
    }

    #[test]
    fn paint_hands_the_focused_item_to_the_game_and_paint_with_does_not() {
        let c = crate::toy::marked();
        let view = MenuView::new(vec![item("Go", true, false), item("Stay", false, true)]);
        let dark = crate::frame::color::Rgb::new(0, 0, 0);
        let blank = Cell::new(' ', dark, dark);
        let mut buf = GlyphBuffer::new(20, 6, blank);
        paint(&c, &view, &mut buf, 1, 1);
        let rows = crate::toy::marked_rows(&buf);
        assert_eq!(rows, [(PanelKind::Menu, Rect::new(2, 3, 6, 1))]);
        assert_eq!(crate::toy::marked_text(&buf)[0].1, " Stay ");
        // The game's own menus paint their focus themselves.
        let mut given = GlyphBuffer::new(20, 6, blank);
        paint_with(&c, &view, &mut given, 1, 1, &look(&c));
        assert_eq!(crate::toy::marked_rows(&given), []);
    }

    #[test]
    fn a_frame_thicker_than_a_cell_shows_nothing_over_the_inside() {
        // 6-pixel borders at zoom 3: 18 console pixels, past an 8 by 16
        // cell.
        let mut c = ctx();
        let thick = c.game.whole_card_frame(6, 3);
        c.game.frames.insert("panel".into(), thick);
        let mut view = MenuView::new(vec![
            item("Continue", true, true),
            item("Quit", true, false),
        ]);
        view.items[0].note = Some("Back to the game".into());
        let (w, h) = size(&view);
        let blank = Cell::new(
            ' ',
            c.palette.engine(EngineColor::Text),
            c.palette.engine(EngineColor::Background),
        );
        let mut buf = GlyphBuffer::new(40, 12, blank);
        paint(&c, &view, &mut buf, 2, 2);
        let r = Rect::new(2, 2, w, h);
        assert_ne!(crate::toy::card_sprites_over(&buf, r).len(), 0);
        let inside = Rect::new(r.x + 1, r.y + 1, r.w - 2, r.h - 2);
        assert_eq!(crate::toy::card_sprites_over(&buf, inside), []);
        // With a frame, the note's rule has no joins.
        assert!(!row(&buf, 2 + 3).contains('├'));
    }

    #[test]
    fn a_framed_menu_and_paint_with() {
        let c = crate::toy::framed();
        let view = MenuView::new(vec![item("Go", true, true)]);
        let dark = crate::frame::color::Rgb::new(0, 0, 0);
        let blank = Cell::new(' ', dark, dark);
        let mut buf = GlyphBuffer::new(20, 6, blank);
        paint(&c, &view, &mut buf, 1, 1);
        let kind = crate::toy::kind_tile(PanelKind::Menu);
        assert_eq!(crate::toy::framed_tiles(&buf), [kind].into());
        insta::assert_snapshot!(buf.to_snapshot(&c.palette));
        let mut given = GlyphBuffer::new(20, 6, blank);
        paint_with(&c, &view, &mut given, 1, 1, &look(&c));
        assert!(crate::toy::framed_tiles(&given).is_empty());
    }
}
