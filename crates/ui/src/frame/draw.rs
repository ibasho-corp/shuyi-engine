//! Drawing helpers on [`GlyphBuffer`] that skins repeat: a [`panel`] with
//! a title set into its top border, a [`meter`] bar that shows how full
//! something is, a line [`print_centered`] in a rectangle and a line
//! [`print_cut`] to a width (with [`cut`], the text it prints). A panel
//! may wear a picture frame ([`PanelFrame`]) and a plate behind its title
//! ([`TitlePlate`]).
//!
//! Each counts cells as [`GlyphBuffer::print`] does: one a `char`, two a
//! wide one ([`GlyphBuffer::widths`]).
//!
//! [`panel`]: GlyphBuffer::panel
//! [`meter`]: GlyphBuffer::meter
//! [`print_centered`]: GlyphBuffer::print_centered
//! [`print_cut`]: GlyphBuffer::print_cut

use crate::prelude::*;

use shuyi_assets::font::CellWidths;
use shuyi_assets::lang::text_width;

use crate::frame::color::Rgb;
use crate::frame::console::ConsoleSpec;
use crate::frame::glyph_buffer::{
    BoxStyle, Cell, GlyphBuffer, Layer, Rect, Sprite, cells_to_px, subtract,
};
use crate::frame::slice::{CenterFill, NineSlice, nine_slice_sprites};

/// Cells of a panel's top border left of its title: the corner and one
/// line.
const TITLE_DX: i32 = 2;

/// Cells of a panel's top border that a title never covers: a corner and
/// a line on each side ([`TITLE_DX`] each), and a space each side of the
/// title.
pub(crate) const TITLE_FRAME: i32 = 6;

/// `text` in at most `w` cells, measured with `widths`: cut, its last cell
/// a `…`, if it is longer. A wide character that would reach that cell
/// goes too. For a cut with no mark,
/// [`clip_cells`](shuyi_assets::text::clip_cells).
///
/// ```
/// use shuyi_assets::font::CellWidths;
/// use shuyi_ui::frame::draw::cut;
/// let narrow = &CellWidths::NARROW;
/// assert_eq!(cut("Backspace", 5, narrow), "Back…");
/// assert_eq!(cut("Enter", 5, narrow), "Enter");
/// assert_eq!(cut("あいう", 5, &CellWidths::wide(['あ', 'い', 'う'])), "あい…");
/// ```
pub fn cut(text: &str, w: usize, widths: &CellWidths) -> String {
    if text_width(text, widths) <= w {
        return text.to_owned();
    }
    let room = w.saturating_sub(1);
    let mut used = 0;
    let kept: String = text
        .chars()
        .take_while(|&c| {
            used += widths.of_char(c);
            used <= room
        })
        .collect();
    if w == 0 { kept } else { kept + "…" }
}

/// How many of a meter's `cells` are full when it shows `filled` of `of`.
///
/// The rule every meter shares: `cells × filled / of` rounded half up, but
/// a meter that is not empty (`filled > 0`) shows at least one full cell
/// and one that is not full (`filled < of`) at least one empty cell, so
/// "almost dead" and "almost full" never look like "dead" and "full". With
/// one cell, the rounding alone decides. `filled` past `of` counts as
/// `of`; an `of` of 0 is an empty meter.
///
/// ```
/// use shuyi_ui::frame::draw::meter_fill;
/// assert_eq!(meter_fill(10, 1, 100), 1); // 0.1 would round to 0
/// assert_eq!(meter_fill(10, 99, 100), 9); // 9.9 would round to 10
/// assert_eq!(meter_fill(10, 25, 100), 3); // 2.5 rounds up
/// ```
pub fn meter_fill(cells: u32, filled: u32, of: u32) -> u32 {
    if of == 0 {
        return 0;
    }
    let (cells, filled, of) = (
        u128::from(cells),
        u128::from(filled.min(of)),
        u128::from(of),
    );
    let rounded = (2 * cells * filled + of) / (2 * of);
    let shown = if cells >= 2 && filled > 0 && filled < of {
        rounded.clamp(1, cells - 1)
    } else {
        rounded
    };
    // At most `cells`, which came from a u32.
    u32::try_from(shown).unwrap_or(u32::MAX)
}

/// A panel's frame drawn from a picture: a [`NineSlice`]
/// laid over the panel's border cells, reaching `outset` console pixels
/// past the panel on every side. A picture whose corners are wider than a
/// cell keeps them off the text that way: the frame moves out, the text
/// stays on its cells.
///
/// Kind 2 of ADR-0039: build it with [`PanelFrame::new`] and its `with_`
/// methods.
#[derive(Copy, Clone, PartialEq, Eq, Debug, Hash)]
#[non_exhaustive]
pub struct PanelFrame {
    /// The picture, in nine slices. Its middle is never drawn: the inside
    /// stays the panel's background cells.
    pub slice: NineSlice,
    /// How far the frame reaches past the panel on each side, in console
    /// pixels.
    pub outset: u16,
}

impl PanelFrame {
    /// A frame of `slice` over the panel's own edge.
    pub const fn new(slice: NineSlice) -> Self {
        Self { slice, outset: 0 }
    }

    /// This frame reaching `outset` console pixels past the panel.
    #[must_use]
    pub const fn with_outset(self, outset: u16) -> Self {
        Self { outset, ..self }
    }
}

/// A plate behind a panel's title: a picture with two end
/// caps (its [`NineSlice`]'s left and right borders) and a body stretched
/// to the title's width, `pad` console pixels wider on each side. The
/// title's row sits `text_top` picture pixels down from the plate's top,
/// so a plate taller than a cell reaches above and below it. Its caps
/// and its height count its slice's whole zoom ([`NineSlice::scale`]),
/// a half step ([`NineSlice::half_step`]) drawn inside that size.
///
/// Kind 2 of ADR-0039: build it with [`TitlePlate::new`] and its `with_`
/// methods.
#[derive(Copy, Clone, PartialEq, Eq, Debug, Hash)]
#[non_exhaustive]
pub struct TitlePlate {
    /// The picture: its left and right borders are the caps; its top and
    /// bottom are usually 0.
    pub slice: NineSlice,
    /// Console pixels of body on each side of the title.
    pub pad: u16,
    /// Picture pixels from the plate's top to the top of the title's row.
    pub text_top: u16,
}

impl TitlePlate {
    /// A plate of `slice`, the title on its top row, with no padding.
    pub const fn new(slice: NineSlice) -> Self {
        Self {
            slice,
            pad: 0,
            text_top: 0,
        }
    }

    /// This plate with `pad` console pixels of body each side of the title.
    #[must_use]
    pub const fn with_pad(self, pad: u16) -> Self {
        Self { pad, ..self }
    }

    /// This plate with the title's row `text_top` picture pixels down.
    #[must_use]
    pub const fn with_text_top(self, text_top: u16) -> Self {
        Self { text_top, ..self }
    }

    /// The rows of a console of `spec` this plate reaches above its
    /// title's row: [`text_top`](Self::text_top) picture pixels at the
    /// slice's zoom, rounded up to whole rows. A box with a title goes no
    /// higher than this row, or the screen's top cuts its plate: a plate
    /// is never pulled down, as its rim would cross the title. The
    /// engine's screens place their titled boxes by it; a game that places
    /// one itself (a text box, a name entry) does the same.
    ///
    /// ```
    /// use shuyi_assets::image::{ImageInfo, ImageRect, ImageTable, Picture};
    /// use shuyi_ui::frame::console::ConsoleSpec;
    /// use shuyi_ui::frame::draw::TitlePlate;
    /// use shuyi_ui::frame::slice::{Borders, NineSlice};
    /// let table = ImageTable::new([("plate.png", ImageInfo::new(16, 8))].into());
    /// let rect = ImageRect { x: 0, y: 0, w: 16, h: 8 };
    /// let picture = Picture { image: table.id("plate.png").unwrap(), rect };
    /// // 3 picture pixels over the title's row, drawn at twice their size.
    /// let slice = NineSlice::new(picture, Borders::uniform(3)).with_zoom(2);
    /// let plate = TitlePlate::new(slice).with_text_top(3);
    /// // 6 console pixels: one row of 16, two of 4.
    /// assert_eq!(plate.rows_above(ConsoleSpec::text(100, 32)), 1);
    /// let small = ConsoleSpec { cols: 40, rows: 20, cell_w: 4, cell_h: 4 };
    /// assert_eq!(plate.rows_above(small), 2);
    /// ```
    #[must_use]
    pub fn rows_above(&self, spec: ConsoleSpec) -> u16 {
        let reach = u64::from(self.text_top) * u64::from(self.slice.scale());
        let rows = reach.div_ceil(u64::from(spec.cell_h).max(1));
        u16::try_from(rows).unwrap_or(u16::MAX)
    }
}

/// How a [`GlyphBuffer::panel`] looks: its border's style and colour, its
/// title's colour, and the text colour and background it is cleared to;
/// and, if set, a picture frame in place of the lines and a plate behind
/// the title.
///
/// Kind 2 of ADR-0039: build it with [`PanelLook::new`] and its `with_` methods.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
#[non_exhaustive]
pub struct PanelLook {
    /// The border's lines.
    pub style: BoxStyle,
    /// The border's colour.
    pub border: Rgb,
    /// The title's colour.
    pub title: Rgb,
    /// The colour the inside is cleared to, for text printed keeping it.
    pub text: Rgb,
    /// The background, inside and under the border and the title.
    pub bg: Rgb,
    /// A picture frame drawn in place of the lines, keeping its own
    /// colours (`border` is not applied to it).
    pub frame: Option<PanelFrame>,
    /// A plate drawn behind the title.
    pub plate: Option<TitlePlate>,
}

impl PanelLook {
    /// A panel in `style` with everything in `fg` on `bg`.
    pub const fn new(style: BoxStyle, fg: Rgb, bg: Rgb) -> Self {
        Self {
            style,
            border: fg,
            title: fg,
            text: fg,
            bg,
            frame: None,
            plate: None,
        }
    }

    /// This look with its border drawn from `frame`, or in lines if `None`.
    #[must_use]
    pub const fn with_frame(self, frame: Option<PanelFrame>) -> Self {
        Self { frame, ..self }
    }

    /// This look with `plate` behind its title, or none if `None`.
    #[must_use]
    pub const fn with_plate(self, plate: Option<TitlePlate>) -> Self {
        Self { plate, ..self }
    }

    /// This look with its border in `border`.
    #[must_use]
    pub const fn with_border(self, border: Rgb) -> Self {
        Self { border, ..self }
    }

    /// This look with its title in `title`.
    #[must_use]
    pub const fn with_title(self, title: Rgb) -> Self {
        Self { title, ..self }
    }
}

/// The name of the frame the engine's single-lined boxes wear
/// ([`GameData::nine_slice`](crate::ctx::GameData::nine_slice)).
pub const PANEL_FRAME: &str = "panel";

/// The name of the frame the engine's double-lined boxes wear, or
/// [`PANEL_FRAME`]'s when the game has none
/// ([`GameData::nine_slice`](crate::ctx::GameData::nine_slice)).
pub const FOCUS_FRAME: &str = "focus";

/// Which of the engine's boxes a [`PanelLook`] is for, so a game gives
/// each its own look ([`GameData::panel_look`](crate::ctx::GameData::panel_look),
/// asked through [`Ctx::panel_look`](crate::ctx::Ctx::panel_look)): a
/// picture frame on some, a plate behind a title on others, the engine's
/// lines where it gives back the look it was handed.
///
/// Kind 6 of ADR-0039: more boxes may come, so a `match` on it has a `_`
/// arm.
#[derive(Copy, Clone, PartialEq, Eq, Debug, Hash)]
#[non_exhaustive]
pub enum PanelKind {
    /// The options screen's panel (`screens::options::glyph::paint`).
    Options,
    /// The key bindings screen's panel and the box of a key's choices
    /// (`screens::key_bindings::glyph::paint`).
    KeyBindings,
    /// Each keyboard layout's panel on the layout picker
    /// (`screens::layout_picker::glyph::paint`).
    LayoutPicker,
    /// The profiles screen's panel and its box of a profile's actions
    /// (`screens::profiles::glyph::paint`).
    Profiles,
    /// The dialogue text box (`dialogue::text_box::glyph::paint`), its
    /// speaker's name in the title's place: a [`TitlePlate`] sits behind
    /// it.
    TextBox,
    /// The question widget's box (`widgets::ask::glyph::paint_in`).
    Question,
    /// The name entry's typing box and its grid of letters
    /// (`widgets::name_entry::glyph::paint_typing_in` and `paint_grid_in`).
    NameEntry,
    /// A menu widget's box (`widgets::menu::glyph::paint`; `paint_with`
    /// keeps the look its caller gives).
    Menu,
    /// A panel of the game's own, opened with a
    /// [`PanelPen`](crate::widgets::PanelPen).
    Game,
}

/// The focused row of one of the engine's boxes, just painted as a bar of
/// cells ([`GlyphBuffer::bar_label`]): what the game is handed to paint it
/// its own way, a picture behind it or a pointer beside it
/// ([`GameData::focus_row`](crate::ctx::GameData::focus_row), asked
/// through [`Ctx::focus_row`](crate::ctx::Ctx::focus_row)).
///
/// Kind 2 of ADR-0039: build it with [`FocusRow::new`] and its `with_` methods.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
#[non_exhaustive]
pub struct FocusRow {
    /// The box it is in.
    pub kind: PanelKind,
    /// The bar's cells: a menu's row (taller with pictures) or a button, the
    /// label inside them.
    pub cells: Rect,
    /// The background of the box around it ([`PanelLook::bg`], as the game
    /// gave it).
    pub bg: Rgb,
    /// Whether the row can be chosen; a disabled one is dimmed.
    pub enabled: bool,
}

impl FocusRow {
    /// The enabled focused row on `cells` of a box of `kind` whose inside
    /// is `bg`.
    pub const fn new(kind: PanelKind, cells: Rect, bg: Rgb) -> Self {
        Self {
            kind,
            cells,
            bg,
            enabled: true,
        }
    }

    /// This row, enabled or not.
    #[must_use]
    pub const fn with_enabled(self, enabled: bool) -> Self {
        Self { enabled, ..self }
    }
}

impl GlyphBuffer {
    /// A panel: clears `rect` to `look.text` on `look.bg`, frames it in
    /// `look.style` and `look.border`, and sets `title`, if any, into the
    /// top border in `look.title`, two cells from the left with a space
    /// each side of it. A title that doesn't fit is [`cut`]; the border
    /// keeps a line and its corner on each side.
    ///
    /// ```
    /// use shuyi_ui::frame::draw::PanelLook;
    /// use shuyi_ui::frame::{BoxStyle, Cell, GlyphBuffer, Rgb};
    /// let (white, black) = (Rgb::new(255, 255, 255), Rgb::new(0, 0, 0));
    /// let look = PanelLook::new(BoxStyle::Single, white, black);
    /// let mut buf = GlyphBuffer::new(12, 3, Cell::new(' ', white, black));
    /// buf.panel(buf.bounds(), &look, Some("Shop"));
    /// let top: String = (0..12).map(|x| buf.get(x, 0).unwrap().glyph).collect();
    /// assert_eq!(top, "┌─ Shop ───┐");
    /// ```
    ///
    /// With a [`PanelFrame`] the border is the picture
    /// ([`panel_border`](Self::panel_border)), and with a [`TitlePlate`]
    /// the plate is drawn behind the title's text: both are sprites under
    /// the glyphs, and the cells stay as they are without them.
    pub fn panel(&mut self, rect: Rect, look: &PanelLook, title: Option<&str>) {
        self.fill_rect(rect, Cell::new(' ', look.text, look.bg));
        self.panel_border(rect, look);
        let Some(title) = title else {
            return;
        };
        let room = usize::try_from(rect.w.saturating_sub(TITLE_FRAME)).unwrap_or(0);
        let x = rect.x.saturating_add(TITLE_DX);
        // With no room at all, nothing is printed and the title is lost.
        let text = self.cut_text((x.saturating_add(1), rect.y), title, room);
        if room > 0 {
            let shown = format!(" {text} ");
            self.print(x, rect.y, &shown, look.title, look.bg);
            if let Some(plate) = look.plate {
                let cells = self.text_cells(&text);
                self.title_plate(&plate, Rect::new(x.saturating_add(1), rect.y, cells, 1));
            }
        }
    }

    /// `label` as a bar from column `x` of row `y`: a space either side of
    /// it, in `fg` on `bar`. The focused row of a list, an answer or a tab
    /// is one, the label itself a cell right of `x`. Returns how many cells
    /// were written, as [`print`](Self::print) does.
    ///
    /// ```
    /// use shuyi_ui::frame::{Cell, GlyphBuffer, Rgb};
    /// let (white, blue) = (Rgb::new(255, 255, 255), Rgb::new(0, 0, 200));
    /// let mut buf = GlyphBuffer::new(8, 1, Cell::new('.', white, white));
    /// assert_eq!(buf.bar_label(1, 0, "Yes", white, blue), 5);
    /// let row: String = (0..8).map(|x| buf.get(x, 0).unwrap().glyph).collect();
    /// assert_eq!(row, ". Yes ..");
    /// ```
    pub fn bar_label(&mut self, x: i32, y: i32, label: &str, fg: Rgb, bar: Rgb) -> u16 {
        self.print(x, y, &format!(" {label} "), fg, bar)
    }

    /// The border of a panel on `rect`: [`draw_box`](Self::draw_box) in
    /// `look.style` and `look.border`, or, with `look.frame`, the frame's
    /// picture.
    ///
    /// A picture frame sets the border cells to blanks in `look.text` on
    /// `look.bg`, then lays the frame's corners and edges (never its
    /// middle) over the panel's pixels widened by its
    /// [`outset`](PanelFrame::outset), but never past the buffer's edge (a
    /// panel at the edge keeps its corners whole), in [`Layer::Under`]. A
    /// panel whose own cells go past the buffer keeps its frame's full
    /// size, cut by the buffer's edge. No part of it
    /// lies over the inside cells (`rect` less one cell on each side), so
    /// a highlight drawn there as cell backgrounds still shows. Like
    /// `draw_box`, it leaves the inside cells as they are.
    pub fn panel_border(&mut self, rect: Rect, look: &PanelLook) {
        let Some(frame) = look.frame else {
            self.draw_box(rect, look.style, look.border, look.bg);
            return;
        };
        if rect.is_empty() {
            return;
        }
        let blank = Cell::new(' ', look.text, look.bg);
        let (right, bottom) = (rect.x + rect.w - 1, rect.y + rect.h - 1);
        self.fill_rect(Rect::new(rect.x, rect.y, rect.w, 1), blank);
        self.fill_rect(Rect::new(rect.x, bottom, rect.w, 1), blank);
        self.fill_rect(Rect::new(rect.x, rect.y, 1, rect.h), blank);
        self.fill_rect(Rect::new(right, rect.y, 1, rect.h), blank);
        let spec = self.spec();
        let px = |r: Rect| cells_to_px(spec, r.x.into(), r.y.into(), r.w.into(), r.h.into());
        let (Some(outer), inside) = (
            px(rect),
            px(Rect::new(rect.x + 1, rect.y + 1, rect.w - 2, rect.h - 2)),
        ) else {
            return;
        };
        let out = i32::from(frame.outset);
        let widened = Rect::new(
            outer.x.saturating_sub(out),
            outer.y.saturating_sub(out),
            outer.w.saturating_add(2 * out),
            outer.h.saturating_add(2 * out),
        );
        // A panel inside the buffer whose outset alone would poke past its
        // edge keeps its corners; one that is itself past the edge (sliding
        // off the screen) keeps its frame's size, cut by the buffer.
        let bounds = self.pixel_bounds();
        let inside_buffer = outer.intersect(&bounds) == Some(outer);
        let dest = match widened.intersect(&bounds) {
            Some(cut) if inside_buffer => cut,
            _ => widened,
        };
        let slice = frame.slice.with_center(CenterFill::Empty);
        for sprite in nine_slice_sprites(&slice, dest, self.pixel_bounds(), Layer::Under) {
            let (parts, n) = match inside.filter(|r| !r.is_empty()) {
                Some(hole) => subtract(sprite.clip, hole),
                None => ([sprite.clip; 4], 1),
            };
            for &clip in &parts[..usize::from(n)] {
                self.add_sprite(Sprite { clip, ..sprite });
            }
        }
    }

    /// A [`TitlePlate`] behind the text on the cells `text` (its first
    /// row): its body `text`'s width plus the plate's `pad` on each side,
    /// its caps beyond, its top `text_top` picture pixels above the text's
    /// row, in [`Layer::Under`]. [`panel`](Self::panel) draws one behind
    /// its title; a skin that prints a title of its own (centred, say)
    /// puts one behind it with this.
    pub fn title_plate(&mut self, plate: &TitlePlate, text: Rect) {
        let spec = self.spec();
        let Some(at) = cells_to_px(spec, text.x.into(), text.y.into(), text.w.into(), 1) else {
            return;
        };
        let slice = &plate.slice;
        let zoom = i64::from(slice.scale());
        let caps = slice
            .borders
            .fitted(slice.picture.rect.w, slice.picture.rect.h);
        let pad = i64::from(plate.pad);
        let left = i64::from(at.x) - pad - i64::from(caps.left) * zoom;
        let wide = i64::from(at.w) + 2 * pad + i64::from(caps.left + caps.right) * zoom;
        let top = i64::from(at.y) - i64::from(plate.text_top) * zoom;
        let tall = i64::from(slice.picture.rect.h) * zoom;
        let fit = |v: i64| i32::try_from(v).ok();
        let dest = || Some(Rect::new(fit(left)?, fit(top)?, fit(wide)?, fit(tall)?));
        if let Some(dest) = dest() {
            self.nine_slice(slice, dest, Layer::Under);
        }
    }

    /// A meter: each row of `rect` is `rect.w` cells, the first
    /// [`meter_fill`] of them `full` and the rest `empty`, showing `filled`
    /// of `of`.
    ///
    /// ```
    /// use shuyi_ui::frame::{Cell, GlyphBuffer, Rect, Rgb};
    /// let (white, black) = (Rgb::new(255, 255, 255), Rgb::new(0, 0, 0));
    /// let mut buf = GlyphBuffer::new(10, 1, Cell::new(' ', white, black));
    /// let (full, empty) = (Cell::new('█', white, black), Cell::new('░', white, black));
    /// buf.meter(buf.bounds(), 12, 20, full, empty);
    /// let row: String = (0..10).map(|x| buf.get(x, 0).unwrap().glyph).collect();
    /// assert_eq!(row, "██████░░░░");
    /// ```
    pub fn meter(&mut self, rect: Rect, filled: u32, of: u32, full: Cell, empty: Cell) {
        if rect.is_empty() {
            return;
        }
        let cells = u32::try_from(rect.w).unwrap_or(0);
        let shown = i32::try_from(meter_fill(cells, filled, of)).unwrap_or(rect.w);
        self.fill_rect(Rect::new(rect.x, rect.y, shown, rect.h), full);
        let unfilled = Rect::new(rect.x.saturating_add(shown), rect.y, rect.w - shown, rect.h);
        self.fill_rect(unfilled, empty);
    }

    /// Prints `text` in `fg` on the middle row of `rect` (the upper of two
    /// middles), centred across it (a cell left of the middle when the
    /// cells left over are odd) and [`cut`] to its width, keeping each
    /// cell's background. Returns how many cells were written.
    ///
    /// ```
    /// use shuyi_ui::frame::{Cell, GlyphBuffer, Rect, Rgb};
    /// let (white, black) = (Rgb::new(255, 255, 255), Rgb::new(0, 0, 0));
    /// let mut buf = GlyphBuffer::new(9, 1, Cell::new('.', white, black));
    /// buf.print_centered(buf.bounds(), "Paused", white);
    /// let row: String = (0..9).map(|x| buf.get(x, 0).unwrap().glyph).collect();
    /// assert_eq!(row, ".Paused..");
    /// ```
    pub fn print_centered(&mut self, rect: Rect, text: &str, fg: Rgb) -> u16 {
        if rect.is_empty() {
            self.cut_text((rect.x, rect.y), text, 0);
            return 0;
        }
        let y = rect.y.saturating_add((rect.h - 1) / 2);
        let width = usize::try_from(rect.w).unwrap_or(0);
        let shown = self.cut_text((rect.x, y), text, width);
        let len = self.text_cells(&shown).min(rect.w);
        let x = rect.x.saturating_add((rect.w - len) / 2);
        self.print_fg(x, y, &shown, fg)
    }

    /// Prints `text` in `fg` from `(x, y)` in at most `width` cells,
    /// [`cut`] if it is longer, keeping each cell's background: a
    /// [`print_fg`](Self::print_fg) of [`cut`]. Returns how many cells
    /// were written.
    ///
    /// ```
    /// use shuyi_ui::frame::{Cell, GlyphBuffer, Rgb};
    /// let (white, black) = (Rgb::new(255, 255, 255), Rgb::new(0, 0, 0));
    /// let mut buf = GlyphBuffer::new(8, 1, Cell::new('.', white, black));
    /// buf.print_cut(0, 0, 5, "Backspace", white);
    /// let row: String = (0..8).map(|x| buf.get(x, 0).unwrap().glyph).collect();
    /// assert_eq!(row, "Back…...");
    /// ```
    pub fn print_cut(&mut self, x: i32, y: i32, width: usize, text: &str, fg: Rgb) -> u16 {
        let shown = self.cut_text((x, y), text, width);
        self.print_fg(x, y, &shown, fg)
    }
}

#[cfg(test)]
mod tests;
