//! The glyph look of a [`Menu`](super::Menu): paints a [`MenuView`] as a
//! single-line box of text rows with the focused one as a bar and, when
//! its items have notes, the focused item's note under a rule. A menu that
//! scrolls shows its window, with a mark on the border where more items
//! are out of the box. In a menu with pictures every
//! row is as tall as the tallest, the labels in a column beside them.
//! Everything
//! about the look lives here; nothing here decides what the menu shows.
//! It records where it painted as hit areas, the box and each row shown,
//! for the pointer ([`crate::frame::hit`]).
//! Another look is another `paint` of the same view.

use super::view::{MenuItemView, MenuView, SuffixKind};
use crate::ctx::{Ctx, GameData};
use crate::frame::color::EngineColor;
use crate::frame::draw::{FocusRow, PanelKind, PanelLook, TITLE_FRAME};
use crate::frame::glyph_buffer::{BoxStyle, Cell, GlyphBuffer, Rect};
use crate::frame::hit::Hit;
use crate::prelude::*;
use crate::widgets::list::{ListCursor, Scroll};
use crate::widgets::look::WidgetLook;
use crate::widgets::picture;
use shuyi_assets::font::CellWidths;
use shuyi_assets::lang::text_width;

/// What a menu's box holds besides its items: a title in its top border, a
/// footer in its bottom one, and how many rows it may take.
///
/// Kind 2 of ADR-0039: build it with [`MenuFrame::new`] and its other
/// methods.
///
/// ```
/// use shuyi_ui::widgets::menu::glyph::{MenuFrame, size, size_in};
/// use shuyi_ui::widgets::{MenuItemView, MenuView};
/// let ctx = shuyi_ui::toy::ctx();
/// let day = |n: i32| MenuItemView::new(shuyi_ui::text::Label::Text(format!("Day {n}")));
/// let view = MenuView::new((1..=12).map(day).collect());
/// assert_eq!(size(&ctx, &view), (10, 14));
/// let frame = MenuFrame::new().with_title("Calendar").fitting(6);
/// assert_eq!(size_in(&ctx, &view, &frame), (14, 8));
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct MenuFrame {
    /// Set into the top border, two cells in.
    pub title: Option<String>,
    /// Set into the middle of the bottom border.
    pub footer: Option<String>,
    /// The most rows inside the border, the rule and the note among them;
    /// `None` for as many as the menu shows.
    pub rows: Option<usize>,
}

impl MenuFrame {
    /// No title, no footer, and as tall as the menu.
    pub const fn new() -> Self {
        Self {
            title: None,
            footer: None,
            rows: None,
        }
    }

    /// With `title` in the top border.
    #[must_use]
    pub fn with_title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// With `footer` in the bottom border.
    #[must_use]
    pub fn with_footer(mut self, footer: impl Into<String>) -> Self {
        self.footer = Some(footer.into());
        self
    }

    /// At most `rows` rows inside the border, and never less than an item.
    /// A menu that needs more scrolls, with the focus in the middle
    /// ([`Scroll::Centered`]); one that fits keeps the items it shows.
    #[must_use]
    pub const fn fitting(mut self, rows: usize) -> Self {
        self.rows = Some(rows);
        self
    }

    /// The first item of `view` the box shows, and how many, each item
    /// `row_h` rows tall.
    fn window(&self, view: &MenuView, row_h: usize) -> (usize, usize) {
        let first = view.first_shown.min(view.items.len());
        let shown = view.shown_items().len();
        let room = self.rows.map(|rows| rows.saturating_sub(note_rows(view)));
        match room.map(|room| room / row_h) {
            Some(room) if shown > room.max(1) => {
                let focus = view.items.iter().position(|i| i.focused);
                let mut cursor = ListCursor::new(view.items.len())
                    .scrolling(Scroll::Centered)
                    .at(focus.unwrap_or(first));
                let window = cursor.window(room);
                (window.start, window.len())
            }
            _ => (first, shown),
        }
    }
}

/// Rows the rule and the note take, if any item has a note.
fn note_rows(view: &MenuView) -> usize {
    if has_notes(view) { 2 } else { 0 }
}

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

/// The cells the pictures of `view` take on cells of `cell` pixels: the
/// column left of the labels, the gap included (0 with no picture), and the
/// height of every row.
fn pictured(view: &MenuView, cell: (i32, i32)) -> (usize, usize) {
    let (cols, rows) = (view.items.iter().filter_map(|i| i.picture))
        .map(|p| picture::cells(p, cell))
        .fold((0, 1), |(w, h), (cols, rows)| {
            (w.max(cols + 1), h.max(rows))
        });
    let cells = |n| usize::try_from(n).unwrap_or(0);
    (cells(cols), cells(rows))
}

/// Box size in cells: the widest label in the player's language (or note,
/// so the box keeps its width as the focus moves or the menu scrolls) plus
/// a space and a border on each side, by one row per item shown plus the
/// border, and a rule and a note row if any item has a note.
pub fn size<G: GameData>(ctx: &Ctx<G>, view: &MenuView) -> (i32, i32) {
    size_in(ctx, view, &MenuFrame::new())
}

/// [`size`] in `frame`: as wide as its title and its footer need too, the
/// text and six cells, and no taller than it says.
pub fn size_in<G: GameData>(ctx: &Ctx<G>, view: &MenuView, frame: &MenuFrame) -> (i32, i32) {
    let cell = ctx.console.cell_px();
    size_with(view, &labels(ctx, view), ctx.widths(), frame, cell)
}

/// [`size_in`], the labels worded as `labels` and measured with `widths`.
fn size_with(
    view: &MenuView,
    labels: &[String],
    widths: &CellWidths,
    frame: &MenuFrame,
    cell: (i32, i32),
) -> (i32, i32) {
    let (beside, row_h) = pictured(view, cell);
    let widest = view
        .items
        .iter()
        .zip(labels)
        .map(|(i, label)| (beside + width(i, label, widths)).max(note_width(i, widths)))
        .max()
        .unwrap_or(0);
    let cells = |n: usize| i32::try_from(n).unwrap_or(i32::MAX);
    let w = [&frame.title, &frame.footer]
        .into_iter()
        .flatten()
        .map(|text| cells(text_width(text, widths)).saturating_add(TITLE_FRAME))
        .fold(cells(widest).saturating_add(4), i32::max);
    let (_, shown) = frame.window(view, row_h);
    (w, cells(shown * row_h + note_rows(view)).saturating_add(2))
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
    let look = ctx.widget_look();
    paint_in(ctx, view, buf, (x, y), &look, &MenuFrame::new());
}

/// [`paint`] in `look` and in `frame`, its top-left corner at `at`: a
/// game's own menu takes the engine's look for its screen with
/// [`Ctx::widget_look`]. The box is [`size_in`] big, its title in the
/// look's [`highlight`](WidgetLook::highlight) and its footer in text.
pub fn paint_in<G: GameData>(
    ctx: &Ctx<G>,
    view: &MenuView,
    buf: &mut GlyphBuffer,
    at: (i32, i32),
    look: &WidgetLook,
    frame: &MenuFrame,
) {
    let boxed = look.asked(ctx, PanelKind::Menu, look.panel(&ctx.palette));
    if let Some(row) = paint_rows(ctx, view, buf, at, (&boxed, look, frame)) {
        ctx.focus_row(buf, &row);
    }
}

/// The look [`paint`] gives a menu's box: on a screen with colours, single
/// lines in the palette's border colour, its text colour on its panel
/// colour ([`Ctx::widget_look`]).
pub fn look<G: GameData>(ctx: &Ctx<G>) -> PanelLook {
    ctx.widget_look().panel(&ctx.palette)
}

/// [`paint`] in the box `look`: start from [`look`] and
/// change what differs, such as a picture frame
/// ([`PanelLook::with_frame`]) or the background. The rows' background is
/// `look.bg`; the focus bar and the text keep the palette's colours. With
/// a frame or in double lines, the note's rule has no joins in the border.
pub fn paint_with<G: GameData>(
    ctx: &Ctx<G>,
    view: &MenuView,
    buf: &mut GlyphBuffer,
    x: i32,
    y: i32,
    look: &PanelLook,
) {
    let roles = ctx.widget_look();
    paint_rows(ctx, view, buf, (x, y), (look, &roles, &MenuFrame::new()));
}

/// [`paint_with`] in the box `boxed`, its rows in `look`'s roles, in
/// `frame`. Returns the focused row it painted as a bar, if one is shown,
/// for the game ([`Ctx::focus_row`]).
fn paint_rows<G: GameData>(
    ctx: &Ctx<G>,
    view: &MenuView,
    buf: &mut GlyphBuffer,
    (x, y): (i32, i32),
    (boxed, look, frame): (&PanelLook, &WidgetLook, &MenuFrame),
) -> Option<FocusRow> {
    let mut focused = None;
    let color = |e| ctx.palette.engine(e);
    let bg = boxed.bg;
    let labels = labels(ctx, view);
    let cell = buf.spec().cell_px();
    let (w, h) = size_with(view, &labels, buf.widths(), frame, cell);
    let (beside, row_h) = pictured(view, cell);
    let (beside, tall) = (
        i32::try_from(beside).unwrap_or(0),
        i32::try_from(row_h).unwrap_or(1),
    );
    let rect = Rect::new(x, y, w, h);
    buf.panel(rect, boxed, frame.title.as_deref());
    if let Some(footer) = &frame.footer {
        // The box is wide enough for it (`size_with`).
        let text = format!(" {footer} ");
        let at = Rect::centered_in(rect, buf.text_cells(&text), 1).x;
        buf.print(at, y + h - 1, &text, color(EngineColor::Text), bg);
    }
    buf.hit_cells(rect, view.widget, Hit::AREA);
    let (first, count) = frame.window(view, row_h);
    let shown = view.items.iter().zip(&labels).skip(first).take(count);
    let rows = (y + 1..).step_by(row_h);
    for ((top, index), (item, label)) in rows.zip(first..).zip(shown) {
        let index = u32::try_from(index).unwrap_or(Hit::AREA);
        let cells = Rect::new(x + 1, top, w - 2, tall);
        buf.hit_cells(cells, view.widget, index);
        let (fg, row_bg) = match (item.focused, item.enabled) {
            (true, false) => (bg, color(look.bar_off)),
            (false, false) => (color(look.off), bg),
            (true, true) => (bg, color(look.bar)),
            (false, true) => (color(EngineColor::Text), bg),
        };
        buf.fill_rect(cells, Cell::new(' ', fg, row_bg));
        if item.focused {
            let focus = FocusRow::new(PanelKind::Menu, cells, bg).with_enabled(item.enabled);
            focused = Some(focus);
        }
        // The text is on the middle row of a tall one.
        let row = top + (tall - 1) / 2;
        if let Some(picture) = item.picture {
            picture::paint(buf, picture, (x + 2, top), tall, !item.enabled);
        }
        if let Some(mark) = look.off_mark.filter(|_| !item.enabled) {
            buf.set(x + 1, row, Cell::new(mark, fg, row_bg));
        }
        buf.print(x + 2 + beside, row, label, fg, row_bg);
        if let Some((text, kind)) = &item.suffix {
            let at = x + 3 + beside + buf.text_cells(label);
            // On the focus bar the colour would vanish: keep the bar's.
            let fg = if item.focused {
                fg
            } else {
                color(look.suffix(*kind))
            };
            buf.print(at, row, text, fg, row_bg);
        }
    }
    let mark = |buf: &mut GlyphBuffer, row, glyph| {
        buf.set(
            x + w - 2,
            row,
            Cell::new(glyph, color(EngineColor::Text), bg),
        );
    };
    if has_notes(view) {
        let rule = y + h - 3;
        let line = color(look.rule);
        buf.fill_rect(Rect::new(x + 1, rule, w - 2, 1), Cell::new('─', line, bg));
        if boxed.frame.is_none() && boxed.style == BoxStyle::Single {
            let border = boxed.border;
            buf.set(x, rule, Cell::new('├', border, bg));
            buf.set(x + w - 1, rule, Cell::new('┤', border, bg));
        }
        if let Some(note) = view.focused().and_then(|i| i.note.as_ref()) {
            buf.print(x + 2, rule + 1, note, color(EngineColor::Text), bg);
        }
    }
    if first > 0 {
        mark(buf, y, '▲');
    }
    if first + count < view.items.len() {
        let under = if has_notes(view) { 3 } else { 1 };
        mark(buf, y + h - under, '▼');
    }
    focused
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::frame::color::Palette;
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
            picture: None,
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
