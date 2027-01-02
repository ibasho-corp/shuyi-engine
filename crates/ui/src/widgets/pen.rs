//! A pen for a panel of the game's own: [`PanelPen`] opens a box and prints
//! text, numbers and bars in it, each in a role ([`PenRole`]), never a
//! color. One painter written with it is right on a screen with colors and
//! on a black and white one, as the engine's own widgets are
//! ([`WidgetLook`]).

use crate::ctx::{Ctx, GameData};
use crate::frame::color::{ColorSet, EngineColor, Palette, Rgb};
use crate::frame::draw::{FocusRow, PanelKind, PanelLook};
use crate::frame::glyph_buffer::{BoxStyle, Cell, GlyphBuffer, Rect};
use crate::prelude::*;
use crate::widgets::look::WidgetLook;

/// What a text or a bar of a panel is, for the look to color
/// ([`WidgetLook::color`]).
///
/// Kind 6 of ADR-0039: more roles may come, so a `match` on it has a `_`
/// arm.
#[derive(Copy, Clone, PartialEq, Eq, Debug, Hash)]
#[non_exhaustive]
pub enum PenRole<C> {
    /// Plain text.
    Text,
    /// What stands out: a heading, the value that counts.
    Highlight,
    /// What matters less: help, a unit, the empty part of a bar.
    Hint,
    /// Something going wrong.
    Warning,
    /// What can't be chosen. Its text has the look's
    /// [`off_mark`](WidgetLook::off_mark) before it, if there is one.
    Off,
    /// A color of the game's palette, on a look that has them
    /// ([`WidgetLook::game_colors`]); on one that doesn't, it is
    /// [`Text`](Self::Text). What it says needs a word or a sign too.
    Game(C),
}

/// A panel being painted: its box is drawn as the pen
/// [opens](Self::open), and each method paints one thing inside.
///
/// A position is a cell of the panel's inside, `(0, 0)` its top left. As in
/// a menu, the first and the last column inside the border stay free, for a
/// mark and for air: column 0 is two cells from the panel's edge, and
/// [`size`](Self::size) counts the columns between. Whatever the position,
/// the methods paint nothing outside the panel's inside, but for the two
/// ends of a [`rule`](Self::rule). A text too long for it is noted as lost
/// ([`GlyphBuffer::lost_text`]).
///
/// ```
/// use shuyi_ui::frame::{Cell, GlyphBuffer, Rgb};
/// use shuyi_ui::platform_facts::ScreenColor;
/// use shuyi_ui::toy::ToyCtx;
/// use shuyi_ui::widgets::{PanelPen, PenRole};
///
/// fn crop(ctx: &ToyCtx, buf: &mut GlyphBuffer) {
///     let screen = buf.bounds();
///     let mut pen = PanelPen::open(ctx, buf, screen, Some("Crop"));
///     let (w, _) = pen.size();
///     let days = pen.right(w, 0, PenRole::Highlight, "3 d");
///     pen.cut(0, 0, days - 1, PenRole::Text, "Pumpkin");
///     pen.meter(0, 1, w, 5, 10);
/// }
///
/// let mut ctx = shuyi_ui::toy::ctx();
/// let painted = |ctx: &ToyCtx| {
///     let (white, black) = (Rgb::new(255, 255, 255), Rgb::new(0, 0, 0));
///     let mut buf = GlyphBuffer::new(14, 4, Cell::new(' ', white, black));
///     crop(ctx, &mut buf);
///     let row = |y| (0..14).map(|x| buf.get(x, y).unwrap().glyph).collect::<String>();
///     (0..4).map(row).collect::<Vec<_>>()
/// };
/// let color = ["┌─ Crop ─────┐", "│ Pumpk… 3 d │", "│ █████░░░░░ │", "└────────────┘"];
/// assert_eq!(painted(&ctx), color);
/// ctx.platform.screen = ScreenColor::OneBit;
/// let one_bit = ["╔═ Crop ═════╗", "║ Pumpk… 3 d ║", "║ █████░░░░░ ║", "╚════════════╝"];
/// assert_eq!(painted(&ctx), one_bit);
/// ```
///
/// Kind 8 of ADR-0039: its fields are private.
pub struct PanelPen<'a, G: GameData> {
    ctx: &'a Ctx<G>,
    buf: &'a mut GlyphBuffer,
    look: WidgetLook,
    boxed: PanelLook,
    kind: PanelKind,
    panel: Rect,
    /// The focused row being painted, and its bar's color.
    bar: Option<(i32, Rgb)>,
}

impl<'a, G: GameData> PanelPen<'a, G> {
    /// Draws the box of a panel on the cells `rect` of `buf`, `title` in its
    /// top border, and gives the pen that paints its inside. The box is in
    /// the screen's look ([`Ctx::widget_look`]), as the game gives back a
    /// [`PanelKind::Game`] ([`GameData::panel_look`]): in the frame it names,
    /// on a screen with colors. Where that look puts a
    /// [`TitlePlate`](crate::frame::draw::TitlePlate) behind the title, keep
    /// `rect.y` at [`rows_above`](crate::frame::draw::TitlePlate::rows_above)
    /// or lower, or the screen's top cuts the plate.
    pub fn open(
        ctx: &'a Ctx<G>,
        buf: &'a mut GlyphBuffer,
        rect: Rect,
        title: Option<&str>,
    ) -> Self {
        Self::open_in(ctx, &ctx.widget_look(), PanelKind::Game, buf, rect, title)
    }

    /// [`open`](Self::open) in `look`, for a box of `kind`: a widget takes
    /// the look it is painted with
    /// ([`PaintCtx::look`](crate::widgets::PaintCtx::look)), and a game's
    /// panel may change the lines of the screen's.
    pub fn open_in(
        ctx: &'a Ctx<G>,
        look: &WidgetLook,
        kind: PanelKind,
        buf: &'a mut GlyphBuffer,
        rect: Rect,
        title: Option<&str>,
    ) -> Self {
        let boxed = look.asked(ctx, kind, look.panel(&ctx.palette));
        buf.panel(rect, &boxed, title);
        Self {
            ctx,
            buf,
            look: *look,
            boxed,
            kind,
            panel: rect,
            bar: None,
        }
    }

    /// The columns and the rows there are to paint in: the panel's less its
    /// border, and less the free column on each side. Never below 0.
    pub fn size(&self) -> (i32, i32) {
        let less = |n: i32, border| n.saturating_sub(border).max(0);
        (less(self.panel.w, 4), less(self.panel.h, 2))
    }

    /// Prints `text` from `(x, y)`, and returns the column after it, whether
    /// or not all of it was inside.
    pub fn text(&mut self, x: i32, y: i32, role: PenRole<G::Colors>, text: &str) -> i32 {
        let (end, from_x) = self.unmarked(x, y, role, text);
        if from_x && matches!(role, PenRole::Off) {
            let color = self.color(y, role);
            self.mark_off(x, y, color);
        }
        end
    }

    /// [`text`](Self::text) with no mark of what is off, and whether what it
    /// printed starts at `x`.
    pub(super) fn unmarked(
        &mut self,
        x: i32,
        y: i32,
        role: PenRole<G::Colors>,
        text: &str,
    ) -> (i32, bool) {
        let (cols, rows) = self.size();
        let on_a_row = (0..rows).contains(&y);
        let mut at = i64::from(x);
        let mut first = None;
        let mut shown = String::new();
        for c in text.chars() {
            let next = at + i64::try_from(self.buf.widths().of_char(c)).unwrap_or(0);
            // A wide character half inside isn't.
            if on_a_row && at >= 0 && next <= i64::from(cols) {
                first = first.or(i32::try_from(at).ok());
                shown.push(c);
            }
            at = next;
        }
        let color = self.color(y, role);
        if let Some(first) = first {
            let cell = self.rect(first, y, 1, 1);
            self.buf.print_fg(cell.x, cell.y, &shown, color);
        }
        if shown.len() < text.len() {
            let cell = self.rect(x, y, 1, 1);
            self.buf.note_lost((cell.x, cell.y), text);
        }
        let end = i32::try_from(at).unwrap_or(i32::MAX);
        (end, first == Some(x))
    }

    /// [`text`](Self::text) in at most `w` cells, and never past the last
    /// column: a longer one ends in `…` ([`cut`](crate::frame::draw::cut)).
    pub fn cut(&mut self, x: i32, y: i32, w: i32, role: PenRole<G::Colors>, text: &str) -> i32 {
        let (cols, _) = self.size();
        let room = w.min(cols.saturating_sub(x));
        let at = self.rect(x, y, 1, 1);
        let room = usize::try_from(room).unwrap_or(0);
        let shown = self.buf.cut_text((at.x, at.y), text, room);
        self.text(x, y, role, &shown)
    }

    /// Prints `text` to end at column `x`, its last cell the one before:
    /// `size().0` is the panel's right side, and an `x` past it counts as
    /// it. One longer than the room on its left ends in `…`. Returns the
    /// column it starts in, for a [`cut`](Self::cut) of what stands before
    /// it.
    pub fn right(&mut self, x: i32, y: i32, role: PenRole<G::Colors>, text: &str) -> i32 {
        let end = x.min(self.size().0);
        let at = self.rect(0, y, 1, 1);
        let room = usize::try_from(end).unwrap_or(0);
        let shown = self.buf.cut_text((at.x, at.y), text, room);
        let start = end.saturating_sub(self.buf.text_cells(&shown));
        self.text(start, y, role, &shown);
        start
    }

    /// A bar of `w` cells from `(x, y)` that shows `filled` of `of`: `█` in
    /// the text's role, then `░` in the hint's ([`GlyphBuffer::meter`]). One
    /// that would leave the inside is shorter, its share the same.
    pub fn meter(&mut self, x: i32, y: i32, w: i32, filled: u32, of: u32) {
        self.meter_in((PenRole::Text, PenRole::Hint), x, y, w, filled, of);
    }

    /// [`meter`](Self::meter) in the roles `(full, empty)`.
    pub fn meter_in(
        &mut self,
        (full, empty): (PenRole<G::Colors>, PenRole<G::Colors>),
        x: i32,
        y: i32,
        w: i32,
        filled: u32,
        of: u32,
    ) {
        let (cols, rows) = self.size();
        let inside = Rect::new(0, 0, cols, rows);
        let Some(bar) = Rect::new(x, y, w, 1).intersect(&inside) else {
            return;
        };
        let bg = self.background(y);
        let full = Cell::new('█', self.color(y, full), bg);
        let empty = Cell::new('░', self.color(y, empty), bg);
        let cells = self.rect(bar.x, bar.y, bar.w, bar.h);
        self.buf.meter(cells, filled, of, full, empty);
    }

    /// A line across the panel on row `y`, from border to border. It joins
    /// a border in single lines, as a menu's does.
    pub fn rule(&mut self, y: i32) {
        if let Some(cells) = self.row(y) {
            let palette = &self.ctx.palette;
            self.look.rule_on(palette, self.buf, cells, &self.boxed);
        }
    }

    /// Row `y` as the one the focus is on: a bar from border to border, then
    /// what `paint` prints on that row, all in the bar's text color, then the
    /// game's own way of showing it ([`GameData::focus_row`]), over the
    /// finished row. A row that isn't `enabled` has the color and the mark of
    /// what can't be chosen. A row outside the panel isn't painted.
    ///
    /// `paint` gets this pen, its positions the panel's still: the same
    /// closure paints the row without the focus.
    pub fn focus_row(&mut self, y: i32, enabled: bool, paint: impl FnOnce(&mut Self)) {
        let Some(cells) = self.row(y) else {
            return;
        };
        let role = if enabled {
            self.look.bar
        } else {
            self.look.bar_off
        };
        let (text, bar) = (self.boxed.bg, self.ctx.palette.engine(role));
        self.buf.fill_rect(cells, Cell::new(' ', text, bar));
        let outer = self.bar.replace((y, bar));
        if !enabled {
            self.mark_off(0, y, text);
        }
        paint(self);
        self.bar = outer;
        let row = FocusRow::new(self.kind, cells, self.boxed.bg).with_enabled(enabled);
        self.ctx.focus_row(self.buf, &row);
    }

    /// The buffer the panel is in, for what the pen has no method for: a
    /// picture, a hit area. Its positions are the buffer's: see
    /// [`rect`](Self::rect). Nothing keeps it inside the panel.
    pub fn buffer(&mut self) -> &mut GlyphBuffer {
        self.buf
    }

    /// The cells of the [buffer](Self::buffer) that `w` by `h` cells from
    /// `(x, y)` are, inside the panel or not.
    pub fn rect(&self, x: i32, y: i32, w: i32, h: i32) -> Rect {
        let left = self.panel.x.saturating_add(2);
        let top = self.panel.y.saturating_add(1);
        Rect::new(left.saturating_add(x), top.saturating_add(y), w, h)
    }

    /// The mark of what is off for the whole of row `y`, as a focused row
    /// that isn't enabled has it.
    pub(super) fn mark_off_row(&mut self, y: i32) {
        if self.row(y).is_some() {
            let color = self.color(y, PenRole::Off);
            self.mark_off(0, y, color);
        }
    }

    /// `glyph` on row `y`, in the free column right of the inside.
    pub(super) fn margin_mark(&mut self, y: i32, glyph: char) {
        if self.row(y).is_some() {
            let cell = self.rect(self.size().0, y, 1, 1);
            let mark = Cell::new(glyph, self.color(y, PenRole::Text), self.background(y));
            self.buf.set(cell.x, cell.y, mark);
        }
    }

    /// The buffer's cells of row `y` from border to border, if it is in the
    /// panel.
    pub(super) fn row(&self, y: i32) -> Option<Rect> {
        let w = self.panel.w.saturating_sub(2);
        let inside = w > 0 && (0..self.size().1).contains(&y);
        inside.then(|| self.rect(-1, y, w, 1))
    }

    /// The color of `role` on row `y`: the bar's text on the focused one.
    fn color(&self, y: i32, role: PenRole<G::Colors>) -> Rgb {
        match self.bar {
            Some((row, _)) if row == y => self.boxed.bg,
            _ => self.look.color(&self.ctx.palette, role),
        }
    }

    /// What is behind row `y`: the bar on the focused one.
    fn background(&self, y: i32) -> Rgb {
        match self.bar {
            Some((row, bar)) if row == y => bar,
            _ => self.boxed.bg,
        }
    }

    /// The look's mark of what can't be chosen, if it has one, in the cell
    /// before column `x`.
    fn mark_off(&mut self, x: i32, y: i32, color: Rgb) {
        if let Some(mark) = self.look.off_mark {
            let cell = self.rect(x - 1, y, 1, 1);
            self.buf
                .set(cell.x, cell.y, Cell::new(mark, color, self.background(y)));
        }
    }
}

impl WidgetLook {
    /// The color of `role` in `palette`: the look's own for each role, and a
    /// color of the game's where the look [has them](Self::game_colors).
    ///
    /// ```
    /// use shuyi_ui::frame::EngineColor;
    /// use shuyi_ui::widgets::{PenRole, WidgetLook};
    /// let palette = &shuyi_ui::toy::ctx().palette;
    /// let accent = PenRole::Game(EngineColor::Accent);
    /// let (color, one_bit) = (WidgetLook::GLYPH, WidgetLook::ONE_BIT);
    /// assert_eq!(color.color(palette, accent), palette.get(EngineColor::Accent));
    /// assert_eq!(one_bit.color(palette, accent), palette.engine(EngineColor::Text));
    /// ```
    pub fn color<C: ColorSet>(&self, palette: &Palette, role: PenRole<C>) -> Rgb {
        palette.engine(match role {
            PenRole::Game(color) if self.game_colors => return palette.get(color),
            PenRole::Text | PenRole::Game(_) => EngineColor::Text,
            PenRole::Highlight => self.highlight,
            PenRole::Hint => self.hint,
            PenRole::Warning => self.warning,
            PenRole::Off => self.off,
        })
    }

    /// A rule on `cells`, the inside of one row of a box drawn in `boxed`. It
    /// joins the border where that is in single lines: a picture has none to
    /// join, and no sign joins a single line to a double one here.
    pub(crate) fn rule_on(
        &self,
        palette: &Palette,
        buf: &mut GlyphBuffer,
        cells: Rect,
        boxed: &PanelLook,
    ) {
        let line = Cell::new('─', palette.engine(self.rule), boxed.bg);
        buf.fill_rect(cells, line);
        if boxed.frame.is_none() && boxed.style == BoxStyle::Single {
            let end = |glyph| Cell::new(glyph, boxed.border, boxed.bg);
            buf.set(cells.x.saturating_sub(1), cells.y, end('├'));
            buf.set(cells.x.saturating_add(cells.w), cells.y, end('┤'));
        }
    }
}

#[cfg(test)]
mod tests;
