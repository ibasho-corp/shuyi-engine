//! The glyph look of the Key bindings screen: paints a [`KeyBindingsView`]
//! as a panel of text rows, a column per slot, with the focused slot as a
//! bar. Everything about the look lives here (where things go, the box
//! characters, the colours); nothing here decides what the screen shows or
//! does. Another look is another `paint` of the same view.
//!
//! It is laid out for a 100 × 32 console (`PANEL`) and fits another
//! (`Layout`): the panel keeps its 2-cell margin and reaches down to the
//! row over the message. On a narrower panel the label column is only as
//! wide as the longest label, with its keys that can't change if the slots
//! keep `SLOT_MIN_W` cells for a name (else those keys are cut), and the
//! slot columns share the rest. Every slot is still shown: a key name too
//! long for its column is cut, its last cell a `…`, and the not-mapped
//! note, with no room after the slots, is written over them (they are all
//! empty when it shows). Where that leaves a name fewer than `SLOT_LEAST_W`
//! cells, each action takes two rows, its slots under its label, and the
//! help line may take two as well.
//!
//! A look whose title plate reaches past the panel's top row moves the
//! panel down until the plate is on the screen
//! ([`TitlePlate::rows_above`](crate::frame::draw::TitlePlate::rows_above)),
//! its bottom where it was, unless no row of the list would be left.
//!
//! Rows that don't fit the panel scroll: the list moves up
//! just enough to keep the focused row (or Restore defaults) on the panel,
//! and a `▲` or `▼` on the panel's right border says rows are hidden above
//! or below.
//!
//! It records the pointer's hit areas under the default widget key, each
//! as a [`grid_item`]: each slot shown as `grid_item(i, j)`, `i` the row's
//! place in [`KeyBindingsView::rows`] and `j` the slot; Restore defaults
//! as `grid_item(n, 0)` and the switch's keyboard and controller sides as
//! `grid_item(n + 1, 0)` and `grid_item(n + 1, 1)`, `n` the number of
//! action rows. The choices record the whole frame ([`Hit::OUTSIDE`]),
//! their box ([`Hit::AREA`]) and each line, as its index, under
//! [`CHOICES_WIDGET`]. The Back mark is on the row over the panel
//! ([`paint_back_mark`]). A game's own painter records the same.

use super::view::{ChoicesView, KeyBindingsView, RowView, SlotView, SwitchView};
use super::{CHOICES_WIDGET, Side};
use crate::ctx::{Ctx, GameData};
use crate::frame::color::{EngineColor, Rgb};
use crate::frame::draw::{FocusRow, PanelKind, PanelLook};
use crate::frame::glyph_buffer::{BoxStyle, Cell, GlyphBuffer, Rect};
use crate::frame::hit::{Hit, WidgetKey, grid_item};
use crate::prelude::*;
use crate::screens::{
    clear_of_plate, help_rows, paint_back_mark, paint_scroll_marks, print_centered,
    print_centered_styled,
};
use crate::widgets::ask;
use crate::widgets::list::{Scroll, window_for};
use core::ops::Range;
use shuyi_assets::font::CellWidths;
use shuyi_assets::lang::text_width;

/// The panel, in cells, on a 100 × 32 console: at most this wide, with a
/// margin of `PANEL.x` cells either side, and down to the row over the
/// message ([`Layout`]).
const PANEL: Rect = Rect::new(2, 1, 96, 29);
/// Column of the action labels, from the panel's left edge.
const LABEL_DX: i32 = 4;
/// Column of the title and the group headings, from the panel's left edge:
/// two cells left of the labels.
const HEADING_DX: i32 = 2;
/// Cells from the labels' column to the first slot's highlight bar, on a
/// panel as wide as [`PANEL`].
const LABEL_W: i32 = 23;
/// Rows under the panel: the message's and the help line's.
const BELOW_PANEL: i32 = 2;
/// Row of the keyboard / controller switch.
const SWITCH_Y: i32 = PANEL.y + 1;
/// Row of the slot columns' headings, right under the switch; the first
/// group's heading is on the next row.
const COLUMNS_Y: i32 = PANEL.y + 2;
/// Cells a slot's key name may take on a panel as wide as [`PANEL`] (the
/// longest chord name fits).
const SLOT_W: usize = 15;
/// Columns from one slot to the next on a panel as wide as [`PANEL`]: the
/// name, a cell before it and two after it.
const SLOT_PITCH: i32 = 18;
/// Cells a slot's name keeps on a narrower panel before the label column
/// gives up room for the keys that can't change ("Backspace" fits).
const SLOT_MIN_W: usize = 9;
/// Cells a slot's name keeps beside the labels: with fewer, the slots go
/// under them.
const SLOT_LEAST_W: usize = 3;
/// Cells between the switch's two names.
const SWITCH_GAP: i32 = 4;
/// What an empty slot shows.
const EMPTY_SLOT: &str = "·";
/// The box of the choices, in cells: a line each and the border.
const CHOICE_W: i32 = 12;
const CHOICE_H: i32 = 4;

/// Where things go across a console of a given size.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Layout {
    /// The panel: [`PANEL`] on a 100 × 32 console.
    panel: Rect,
    /// Column of the action labels.
    label_x: i32,
    /// Column of the first slot's highlight bar; its text starts one cell
    /// in.
    slots_x: i32,
    /// Columns from one slot to the next.
    pitch: i32,
    /// Cells a slot's key name may take.
    name_w: usize,
    /// Rows an action takes: 1, or 2 with its slots under its label.
    row_h: i32,
    /// Rows everything under the switch is further down: 1 where the
    /// switch's second name has a row of its own.
    down: i32,
    /// Rows the panel is under [`PANEL`]'s top, for its title's plate.
    lower: i32,
}

impl Layout {
    /// The layout of `view` on a console of `width` × `height` cells: the
    /// panel as wide as the console allows up to [`PANEL`]'s width,
    /// centred; on a narrower panel, the label column as wide as the
    /// longest label (measured with `widths`) and the slots sharing the
    /// rest.
    fn new<A: Copy + PartialEq>(
        view: &KeyBindingsView<A>,
        width: u16,
        height: u16,
        widths: &CellWidths,
    ) -> Self {
        let (width, height) = (i32::from(width), i32::from(height));
        let w = PANEL.w.min(width - 2 * PANEL.x).max(0);
        let h = (height - PANEL.y - BELOW_PANEL).max(0);
        let panel = Rect::new((width - w) / 2, PANEL.y, w, h);
        let label_x = panel.x + LABEL_DX;
        if w >= PANEL.w {
            return Self {
                panel,
                label_x,
                slots_x: label_x + LABEL_W,
                pitch: SLOT_PITCH,
                name_w: SLOT_W,
                row_h: 1,
                down: 0,
                lower: 0,
            };
        }
        let narrow = |with_fixed| {
            let slots_x = label_x + LABEL_W.min(widest_label(view, with_fixed, widths) + 2);
            let slots = to_i32(view.columns.len().max(1));
            let pitch = SLOT_PITCH.min((right(panel) - slots_x) / slots).max(0);
            Self {
                panel,
                label_x,
                slots_x,
                pitch,
                name_w: to_usize(pitch - SLOT_PITCH + to_i32(SLOT_W)),
                row_h: 1,
                down: 0,
                lower: 0,
            }
        };
        let with_fixed = narrow(true);
        if with_fixed.name_w >= SLOT_MIN_W {
            return with_fixed;
        }
        let beside = narrow(false);
        if beside.name_w >= SLOT_LEAST_W {
            return beside;
        }
        // As wide as the console, and a row less, for a help line of two.
        let panel = Rect::new(0, PANEL.y, width, (h - 1).max(0));
        let label_x = panel.x + LABEL_DX;
        // A slot's name starts under the first letter of the label.
        let slots_x = label_x - 1;
        let slots = to_i32(view.columns.len().max(1));
        let pitch = SLOT_PITCH.min((right(panel) - slots_x) / slots).max(0);
        let switch = view.switch.as_ref().map_or(0, |switch| {
            let name = |name: &str| to_i32(text_width(name, widths));
            name(&switch.keyboard) + SWITCH_GAP + name(&switch.controller)
        });
        Self {
            panel,
            label_x,
            slots_x,
            pitch,
            name_w: to_usize(pitch - SLOT_PITCH + to_i32(SLOT_W)),
            row_h: 2,
            down: i32::from(label_x + switch >= right(panel)),
            lower: 0,
        }
    }

    /// This layout with its panel's top on row `top` or lower, as far as
    /// it leaves the switch, the columns' headings and one action on it.
    fn lowered(mut self, top: i32) -> Self {
        let least = 4 + self.down + self.row_h;
        let lower = (top - self.panel.y).min(self.panel.h - least).max(0);
        self.lower += lower;
        self.panel.y += lower;
        self.panel.h -= lower;
        self
    }

    /// Cells for a label and its keys that can't change: up to a cell
    /// before the first slot, or to the border over the slots.
    fn label_room(&self) -> usize {
        let end = if self.row_h > 1 {
            self.right()
        } else {
            self.slots_x - 1
        };
        to_usize(end - self.label_x)
    }

    /// The row of an action's slots, its label on row `y`.
    fn slots_y(&self, y: i32) -> i32 {
        y + self.row_h - 1
    }

    /// Left edge of slot `i`'s highlight bar.
    fn slot_x(&self, i: usize) -> i32 {
        self.slots_x + to_i32(i) * self.pitch
    }

    /// Column of the title and the group headings.
    fn heading_x(&self) -> i32 {
        self.panel.x + HEADING_DX
    }

    /// Row of the message, right under the panel and over the help line.
    fn message_row(&self) -> i32 {
        self.panel.y + self.panel.h
    }

    /// Column of the panel's right border.
    fn right(&self) -> i32 {
        right(self.panel)
    }
}

/// Column of `panel`'s right border.
fn right(panel: Rect) -> i32 {
    panel.x + panel.w - 1
}

/// `n` as an `i32`, the largest one if it is larger.
fn to_i32(n: usize) -> i32 {
    i32::try_from(n).unwrap_or(i32::MAX)
}

/// `n` as a `usize`, 0 if it is below 0.
fn to_usize(n: i32) -> usize {
    usize::try_from(n).unwrap_or(0)
}

/// The text of a row's keys that can't change, after its label.
fn fixed_text<A>(row: &RowView<A>) -> String {
    format!("+ {}", row.fixed.join("/"))
}

/// Cells the widest action label takes; `with_fixed`, with two cells and
/// its keys that can't change, if it has any; measured with `widths`.
fn widest_label<A: Copy + PartialEq>(
    view: &KeyBindingsView<A>,
    with_fixed: bool,
    widths: &CellWidths,
) -> i32 {
    let width = |row: &RowView<A>| {
        let label = text_width(&row.label, widths);
        if row.fixed.is_empty() || !with_fixed {
            label
        } else {
            label + 2 + text_width(&fixed_text(row), widths)
        }
    };
    to_i32(view.rows().map(width).max().unwrap_or(0))
}

/// The console rows of what is listed under the columns' headings: each
/// group's heading, each action, and Restore defaults.
#[derive(Debug, PartialEq, Eq)]
struct Rows {
    /// Row of each group's heading.
    headings: Vec<i32>,
    /// Row of each action, in the order of [`KeyBindingsView::rows`].
    actions: Vec<i32>,
    /// Row of Restore defaults.
    restore: i32,
    /// Rows each action takes ([`Layout::row_h`]).
    row_h: i32,
}

/// Places the groups one under the other: a heading, then its actions; a
/// blank row between groups and before Restore defaults. An action takes
/// `row_h` rows.
fn place<A>(view: &KeyBindingsView<A>, row_h: i32) -> Rows {
    let mut y = COLUMNS_Y + 1;
    let (mut headings, mut actions) = (Vec::new(), Vec::new());
    for (i, group) in view.groups.iter().enumerate() {
        if i > 0 {
            y += 1;
        }
        headings.push(y);
        y += 1;
        for _ in &group.rows {
            actions.push(y);
            y += row_h;
        }
    }
    Rows {
        headings,
        actions,
        restore: y + 1,
        row_h,
    }
}

/// The first console row the list may use: under the columns' headings.
const FIRST_ROW: i32 = COLUMNS_Y + 1;

/// How many console rows `placed` takes, from [`FIRST_ROW`] to Restore
/// defaults, the blank ones between the groups too.
fn lines(placed: &Rows) -> usize {
    to_usize(placed.restore - FIRST_ROW + 1)
}

/// The rows of `placed` (`view`'s rows, one a console row, counted from
/// [`FIRST_ROW`]) shown on a panel whose last inner row is `last`: all of
/// them while Restore defaults fits; else moved up just enough that the
/// focused action (or Restore defaults) is on row `last` or above
/// ([`window_for`], keeping no window).
fn window<A: Copy + PartialEq>(
    view: &KeyBindingsView<A>,
    placed: &Rows,
    last: i32,
) -> Range<usize> {
    let focused = view
        .rows()
        .zip(&placed.actions)
        .find_map(|(row, &y)| row.focused().then_some(y + placed.row_h - 1))
        .or_else(|| view.restore.focused.then_some(placed.restore));
    let focus = focused.map_or(0, |y| to_usize(y - FIRST_ROW));
    let room = to_usize(last - FIRST_ROW + 1);
    let heights = vec![1; lines(placed)];
    window_for(&heights, focus, room, Scroll::KeepInView, 0)
}

/// `placed` moved up by `window`'s first row, its rows outside
/// `FIRST_ROW..=last` marked with `None`, an action's unless all of it is
/// inside; then moved down by `down`.
fn shown(
    placed: &Rows,
    window: &Range<usize>,
    last: i32,
    down: i32,
) -> (Vec<Option<i32>>, Vec<Option<i32>>, Option<i32>) {
    let by = to_i32(window.start);
    let on = |y: i32, h: i32| {
        let y = y - by;
        (y >= FIRST_ROW && y + h - 1 <= last).then_some(y + down)
    };
    (
        placed.headings.iter().map(|&y| on(y, 1)).collect(),
        placed
            .actions
            .iter()
            .map(|&y| on(y, placed.row_h))
            .collect(),
        on(placed.restore, 1),
    )
}

/// Paints `view` over the whole of `buf`.
pub fn paint<G: GameData>(ctx: &Ctx<G>, view: &KeyBindingsView<G::Action>, buf: &mut GlyphBuffer) {
    let c = |e| ctx.palette.engine(e);
    let (black, bg) = (c(EngineColor::Background), c(EngineColor::Panel));
    let (text, dim) = (c(EngineColor::Text), c(EngineColor::TextDim));
    let bar = c(EngineColor::Focus);
    buf.fill_rect(buf.bounds(), Cell::new(' ', text, black));
    let look = PanelLook::new(BoxStyle::Single, text, bg)
        .with_border(c(EngineColor::Border))
        .with_title(c(EngineColor::Highlight));
    let look = ctx.panel_look(PanelKind::KeyBindings, look);
    let at = Layout::new(view, buf.width(), buf.height(), buf.widths());
    let at = at.lowered(clear_of_plate(
        PANEL.y,
        look.plate.as_ref(),
        buf.spec(),
        i32::MAX,
    ));
    buf.panel(at.panel, &look, Some(&view.title));
    // What the box shows prints on the background the game gave it.
    let bg = look.bg;
    let n = view.rows().count();
    if let Some(switch) = &view.switch {
        paint_switch(ctx, buf, (switch, bg), &at, n + 1);
    }

    for (j, heading) in view.columns.iter().enumerate() {
        // Over the gap after the slot too, a cell short of the next one.
        let (x, y) = (at.slot_x(j) + 1, COLUMNS_Y + at.lower + at.down);
        let heading = buf.cut_text((x, y), heading, to_usize(at.pitch - 2));
        buf.print(x, y, &heading, dim, bg);
    }
    let placed = place(view, at.row_h);
    // `place`'s rows are the panel's at [`PANEL`]'s top: `by` moves them.
    let by = at.down + at.lower;
    let last = at.panel.y + at.panel.h - 2 - by;
    let window = window(view, &placed, last);
    let (headings, actions, restore) = shown(&placed, &window, last, by);
    let mut rows = view.rows().zip(&actions).enumerate();
    for (group, heading_y) in view.groups.iter().zip(&headings) {
        if let Some(y) = *heading_y {
            buf.print(at.heading_x(), y, &group.heading, bar, bg);
        }
        for _ in &group.rows {
            if let Some((i, (row, &Some(y)))) = rows.next() {
                paint_row(ctx, buf, view, (row, bg), &at, y);
                for j in 0..row.slots.len() {
                    let w = to_i32(at.name_w) + 1;
                    let slot = Rect::new(at.slot_x(j), at.slots_y(y), w, 1);
                    buf.hit_cells(slot, WidgetKey::default(), grid_item(i, j));
                }
            }
        }
    }
    if let Some(y) = restore {
        let width = Rect::new(at.panel.x + 1, y, at.panel.w - 2, 1);
        buf.hit_cells(width, WidgetKey::default(), grid_item(n, 0));
    }
    match restore {
        Some(y) if view.restore.focused => {
            let kind = (PanelKind::KeyBindings, bg);
            let label = &view.restore.label;
            ctx.focus_bar(buf, kind, (at.label_x - 1, y), label, (bg, bar));
        }
        Some(y) => {
            buf.print(at.label_x, y, &view.restore.label, text, bg);
        }
        None => {}
    }
    if let Some(back) = &view.back {
        let on = (PanelKind::KeyBindings, black);
        paint_back_mark(ctx, back, buf, (at.panel.x, 0), on, &ctx.widget_look());
    }
    let colors = (c(EngineColor::Border), bg);
    let rows = (FIRST_ROW + by, last + by);
    paint_scroll_marks(buf, at.right(), rows, &window, lines(&placed), colors);

    if let Some(message) = &view.message {
        let row = at.message_row();
        print_centered(buf, row, message, c(EngineColor::Warning), black);
    }
    if let Some(question) = &view.question {
        ask::glyph::paint_in(ctx, question, buf);
    }
    if let Some(choices) = &view.choices {
        let focused_y = view
            .rows()
            .zip(&actions)
            .find_map(|(row, &y)| y.filter(|_| row.focused()));
        if let Some(y) = focused_y {
            paint_choices(ctx, buf, choices, &at, at.slots_y(y));
        }
    }
    let bottom = i32::from(buf.height()) - 1;
    let colors = ctx.palette.text_colors_on(dim, black);
    if at.row_h == 1 {
        print_centered_styled(buf, bottom, &view.help, colors);
        return;
    }
    let help = help_rows(&view.help, usize::from(buf.width()), buf.widths());
    for (y, row) in (bottom + 1 - to_i32(help.len())..).zip(&help) {
        print_centered_styled(buf, y, row, &colors);
    }
}

/// Paints the keyboard / controller switch from the labels' column: the
/// shown side highlighted (as a bar while the focus is on the switch), the
/// other dim, on a row of its own where [`Layout::down`] says.
/// Records each side (its name and a cell either side) as
/// `grid_item(row, 0)` and `grid_item(row, 1)`.
fn paint_switch<G: GameData>(
    ctx: &Ctx<G>,
    buf: &mut GlyphBuffer,
    (switch, bg): (&SwitchView, Rgb),
    at: &Layout,
    row: usize,
) {
    let c = |e| ctx.palette.engine(e);
    let bar = c(EngineColor::Focus);
    let mut x = at.label_x;
    for (col, (side, name)) in [
        (Side::Keyboard, switch.keyboard.as_str()),
        (Side::Controller, switch.controller.as_str()),
    ]
    .into_iter()
    .enumerate()
    {
        let y = SWITCH_Y + at.lower + to_i32(col) * at.down;
        let w = buf.text_cells(name) + 2;
        let side_rect = Rect::new(x - 1, y, w, 1);
        buf.hit_cells(side_rect, WidgetKey::default(), grid_item(row, col));
        if side != switch.shown {
            buf.print(x, y, name, c(EngineColor::TextDim), bg);
        } else if switch.focused {
            let kind = (PanelKind::KeyBindings, bg);
            ctx.focus_bar(buf, kind, (x - 1, y), name, (bg, bar));
        } else {
            buf.print(x, y, name, c(EngineColor::Highlight), bg);
        }
        if at.down == 0 {
            x += buf.text_cells(name) + SWITCH_GAP;
        }
    }
}

/// Paints `row` on console row `y`: its label (a highlight colour if the
/// cursor is on it, white if it just lost its key), the keys it has that
/// can't change, its slots (the one the cursor is on a bar) and, if
/// nothing is in any, the note.
fn paint_row<G: GameData>(
    ctx: &Ctx<G>,
    buf: &mut GlyphBuffer,
    view: &KeyBindingsView<G::Action>,
    (row, bg): (&RowView<G::Action>, Rgb),
    at: &Layout,
    y: i32,
) {
    let c = |e| ctx.palette.engine(e);
    let (text, dim) = (c(EngineColor::Text), c(EngineColor::TextDim));
    let label_fg = if row.focused() {
        c(EngineColor::Highlight)
    } else if row.lost_key {
        c(EngineColor::Bright)
    } else {
        text
    };
    let room = at.label_room();
    let label = buf.cut_text((at.label_x, y), &row.label, room);
    let label_w = buf.print(at.label_x, y, &label, label_fg, bg);
    if !row.fixed.is_empty() {
        let used = usize::from(label_w) + 2;
        let x = at.label_x + i32::from(label_w) + 2;
        let fixed = buf.cut_text((x, y), &fixed_text(row), room.saturating_sub(used));
        buf.print(x, y, &fixed, dim, bg);
    }
    let y = at.slots_y(y);
    if let (Some(j), 2..) = (row.focus, at.row_h)
        && let Some(SlotView::Capturing(prompt)) = row.slots.get(j)
    {
        paint_prompt(ctx, buf, prompt, (at, j, y), bg);
        return;
    }
    let note_x = row.unmapped.then(|| note_x(view, row, at, buf.widths()));
    for (j, slot) in row.slots.iter().enumerate() {
        let x = at.slot_x(j);
        if row.focus == Some(j) {
            let shown = match slot {
                SlotView::Capturing(prompt) => prompt.as_str(),
                SlotView::Bound(name) => name.as_str(),
                SlotView::Empty => "",
            };
            let w = at.name_w;
            let shown = buf.cut_text((x + 1, y), shown, w);
            let pad = w.saturating_sub(text_width(&shown, buf.widths()));
            let bar = format!(" {shown}{}", " ".repeat(pad));
            buf.print(x, y, &bar, bg, c(EngineColor::Focus));
            let cells = Rect::new(x, y, buf.text_cells(&bar), 1);
            ctx.focus_row(buf, &FocusRow::new(PanelKind::KeyBindings, cells, bg));
        } else if let SlotView::Bound(name) = slot {
            let name = buf.cut_text((x + 1, y), name, at.name_w);
            buf.print(x + 1, y, &name, text, bg);
        } else if note_x.is_none_or(|n| n == after_slots(row, at)) {
            buf.print(x + 1, y, EMPTY_SLOT, dim, bg);
        }
    }
    if let Some(x) = note_x {
        let fg = if row.blocks_leaving {
            c(EngineColor::Warning)
        } else {
            dim
        };
        let note = buf.cut_text((x, y), &view.not_mapped, to_usize(at.right() - x));
        buf.print(x, y, &note, fg, bg);
    }
}

/// Paints `prompt`, what slot `j` waits for, alone on the slots' row `y`:
/// a slot under its label can be too narrow for it. The bar starts at the
/// slot, or further left where it would reach the panel's border.
fn paint_prompt<G: GameData>(
    ctx: &Ctx<G>,
    buf: &mut GlyphBuffer,
    prompt: &str,
    (at, j, y): (&Layout, usize, i32),
    bg: Rgb,
) {
    let room = to_usize(at.right() - at.slots_x - 2);
    let shown = buf.cut_text((at.slots_x + 1, y), prompt, room);
    let bar = format!(" {shown} ");
    let cells = buf.text_cells(&bar);
    let x = at.slot_x(j).min(at.right() - cells).max(at.slots_x);
    buf.print(x, y, &bar, bg, ctx.palette.engine(EngineColor::Focus));
    let cells = Rect::new(x, y, cells, 1);
    ctx.focus_row(buf, &FocusRow::new(PanelKind::KeyBindings, cells, bg));
}

/// The column of `row`'s not-mapped note: a cell after its slots if it fits
/// there before the panel's right border; else over its slots (all empty),
/// a cell into the first, or after the bar of the slot the cursor is on if
/// it would cover the note. Its length is measured with `widths`.
fn note_x<A>(view: &KeyBindingsView<A>, row: &RowView<A>, at: &Layout, widths: &CellWidths) -> i32 {
    let len = to_i32(text_width(&view.not_mapped, widths));
    let after = after_slots(row, at);
    if after + len <= at.right() {
        return after;
    }
    let first = at.slots_x + 1;
    match row.focus {
        Some(j) if at.slot_x(j) < first + len => at.slot_x(j) + at.pitch - 1,
        _ => first,
    }
}

/// The column a cell after `row`'s last slot.
fn after_slots<A>(row: &RowView<A>, at: &Layout) -> i32 {
    at.slot_x(row.slots.len()) + 1
}

/// Paints `choices` in a double-bordered box under the slot on console row
/// `slot_y` (over it on the last rows, where it wouldn't fit; left of it at
/// the panel's right edge), the focused line as a bar.
fn paint_choices<G: GameData>(
    ctx: &Ctx<G>,
    buf: &mut GlyphBuffer,
    choices: &ChoicesView,
    at: &Layout,
    slot_y: i32,
) {
    let c = |e| ctx.palette.engine(e);
    let (bg, bar) = (c(EngineColor::Panel), c(EngineColor::Focus));
    let below = slot_y + 1;
    let y = if below + CHOICE_H < at.panel.y + at.panel.h {
        below
    } else {
        slot_y - CHOICE_H
    };
    let x = at.slot_x(choices.slot).min(at.right() - CHOICE_W);
    let rect = Rect::new(x, y, CHOICE_W, CHOICE_H);
    let look = PanelLook::new(BoxStyle::Double, c(EngineColor::Text), bg).with_border(bar);
    let look = ctx.panel_look(PanelKind::KeyBindings, look);
    buf.panel(rect, &look, None);
    // What the box shows prints on the background the game gave it.
    let bg = look.bg;
    buf.hit(buf.pixel_bounds(), CHOICES_WIDGET, Hit::OUTSIDE);
    buf.hit_cells(rect, CHOICES_WIDGET, Hit::AREA);
    let inner = usize::try_from(CHOICE_W - 3).unwrap_or(0);
    for (i, choice) in (0..).zip(&choices.lines) {
        let (x, y) = (rect.x + 1, rect.y + 1 + i);
        let item = u32::try_from(i).unwrap_or(u32::MAX);
        buf.hit_cells(Rect::new(x, y, CHOICE_W - 2, 1), CHOICES_WIDGET, item);
        if usize::try_from(i).is_ok_and(|i| i == choices.focused) {
            let shown = format!(" {choice:<inner$}");
            buf.print(x, y, &shown, bg, bar);
            let cells = Rect::new(x, y, buf.text_cells(&shown), 1);
            ctx.focus_row(buf, &FocusRow::new(PanelKind::KeyBindings, cells, bg));
        } else {
            buf.print(x + 1, y, choice, c(EngineColor::Text), bg);
        }
    }
}

#[cfg(test)]
mod tests;
