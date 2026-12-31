//! The last lines of a [`MessageLog`] in a rectangle, newest at the bottom,
//! wrapped to its width: the few lines under a roguelike's map. Lines of
//! the log's current turn are in their own colour, older ones dimmed.
//!
//! Up, Down and the wheel scroll it by whole rows, where the screen gives
//! it them; [`push`](LogBox::push) brings it back to the newest.
//!
//! ```
//! use shuyi_ui::message_log::{LogLine, MessageLog};
//! use shuyi_ui::widgets::{LogBox, Size};
//!
//! let mut messages = LogBox::new(MessageLog::new(), Size { w: 40, h: 3 });
//! messages.push(LogLine::new("door.opens"));
//! assert_eq!(messages.log().len(), 1);
//! ```

pub mod glyph;

use shuyi_assets::font::CellWidths;
use shuyi_assets::keymap::{ActionSet, UiAction};
use shuyi_core::Dir;

use crate::ctx::{Ctx, GameData};
use crate::frame::glyph_buffer::GlyphBuffer;
use crate::frame::hit::WidgetKey;
use crate::message_log::{LogLine, LogRow, MessageLog};
use crate::prelude::*;
use crate::widgets::contract::{Handled, PaintCtx, Size, Widget, WidgetInput};

/// What a [`LogBox`] shows, as plain data.
///
/// Kind 3 of ADR-0039: the box makes it.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct LogView {
    /// The rows shown, oldest first: no more than the box has, and a skin
    /// puts the last one on its bottom row.
    pub rows: Vec<LogRow>,
    /// Whether there are older rows above them.
    pub above: bool,
    /// Whether there are newer rows below them.
    pub below: bool,
}

/// A box of the newest lines of a log it holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogBox {
    log: MessageLog,
    size: Size,
    /// How many rows the newest one is below the box.
    back: usize,
    widget: WidgetKey,
}

impl LogBox {
    /// The box of `log`, `size` cells big: its last column is for the marks
    /// that say there are rows above or below.
    pub fn new(log: MessageLog, size: Size) -> Self {
        Self {
            log,
            size,
            back: 0,
            widget: WidgetKey::default(),
        }
    }

    /// The same box recording under `widget`, for a screen with several.
    #[must_use]
    pub fn with_key(mut self, widget: WidgetKey) -> Self {
        self.widget = widget;
        self
    }

    /// The log it shows: what a save keeps.
    pub fn log(&self) -> &MessageLog {
        &self.log
    }

    /// The log it shows, to set its turn or clear it. A push through here
    /// leaves the box where the player scrolled it, counted from the
    /// newest row.
    pub fn log_mut(&mut self) -> &mut MessageLog {
        &mut self.log
    }

    /// Adds `line` to the log ([`MessageLog::push`]) and shows the newest
    /// rows again.
    pub fn push(&mut self, line: LogLine) {
        self.log.push(line);
        self.back = 0;
    }

    /// How many rows the player has scrolled back from the newest.
    pub fn scrolled_back(&self) -> usize {
        self.back
    }

    /// What it shows now, in the language `ctx` has.
    pub fn view<G: GameData>(&self, ctx: &Ctx<G>) -> LogView {
        self.view_in(ctx, ctx.widths(), self.size)
    }

    /// [`view`](Self::view) of a box `size` big, in cells `widths` wide.
    fn view_in<G: GameData>(&self, ctx: &Ctx<G>, widths: &CellWidths, size: Size) -> LogView {
        let (width, height) = room(size);
        // One row more than the box and the scroll take, to know of rows
        // above.
        let most = self.back.saturating_add(height).saturating_add(1);
        let mut rows = self.log.newest_rows(ctx, widths, width, most);
        // A scroll past the oldest row stops there.
        let back = self.back.min(rows.len().saturating_sub(height));
        rows.truncate(rows.len() - back);
        let above = rows.len() > height;
        rows.drain(..rows.len().saturating_sub(height));
        LogView {
            rows,
            above,
            below: back > 0,
        }
    }

    /// Scrolls `rows` rows back (older), or forward if negative, stopping
    /// at the ends. Returns whether it moved.
    fn scroll<G: GameData>(&mut self, ctx: &Ctx<G>, rows: i64) -> bool {
        let by = usize::try_from(rows.unsigned_abs()).unwrap_or(usize::MAX);
        let to = if rows >= 0 {
            let (width, height) = room(self.size);
            let to = self.back.saturating_add(by);
            let all = self
                .log
                .newest_rows(ctx, ctx.widths(), width, to.saturating_add(height));
            to.min(all.len().saturating_sub(height))
        } else {
            self.back.saturating_sub(by)
        };
        let moved = to != self.back;
        self.back = to;
        moved
    }
}

/// The text's width and the rows of a box `size` big.
fn room(size: Size) -> (usize, usize) {
    let width = usize::try_from(size.w.saturating_sub(1)).unwrap_or(0);
    (width, usize::try_from(size.h).unwrap_or(0))
}

impl<G: GameData> Widget<G> for LogBox {
    fn kind(&self) -> &'static str {
        "log_box"
    }

    fn key(&self) -> WidgetKey {
        self.widget
    }

    fn measure(&self, _: &Ctx<G>, room: Size) -> Size {
        Size {
            w: self.size.w.min(room.w),
            h: self.size.h.min(room.h),
        }
    }

    fn handle(&mut self, ctx: &mut Ctx<G>, input: &WidgetInput<'_, G::Action>) -> Handled {
        // A notch away from the player shows older rows.
        let wheel = input.pointer.map_or(0, |pointer| pointer.wheel);
        let turned = wheel != 0 && self.scroll(ctx, i64::from(wheel));
        match input.action.and_then(ActionSet::ui) {
            Some(UiAction::Up) => {
                self.scroll(ctx, 1);
                Handled::Used
            }
            Some(UiAction::Down) => {
                self.scroll(ctx, -1);
                Handled::Used
            }
            _ => Handled::used_if(turned),
        }
    }

    fn keeps(&self) -> &'static [Dir] {
        &[Dir::Up, Dir::Down]
    }

    fn paint(&self, paint: &PaintCtx<'_, G>, buf: &mut GlyphBuffer) {
        let size = Size {
            w: paint.rect.w,
            h: paint.rect.h,
        };
        let view = self.view_in(paint.ctx, buf.widths(), size);
        glyph::paint(paint.ctx, &view, buf, paint.rect);
    }
}

#[cfg(test)]
mod tests;
