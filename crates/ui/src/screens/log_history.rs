//! Every line a [`MessageLog`] keeps, oldest at the top, opening on the
//! newest. Up and Down (and the wheel) scroll it by whole rows; Cancel,
//! Confirm or a click on the Back mark pops back to the screen below
//! (ADR-0018).
//!
//! A game pushes one on its own action, with a copy of its log:
//!
//! ```
//! use shuyi_ui::message_log::MessageLog;
//! use shuyi_ui::screens::log_history::LogHistory;
//! use shuyi_ui::{GameData, Transition};
//!
//! fn open<G: GameData>(log: &MessageLog) -> Transition<G> {
//!     Transition::Push(Box::new(LogHistory::new(log.clone())))
//! }
//! ```
//!
//! Its text is the engine's keys ([`LOG_TITLE`], [`LOG_HELP`],
//! [`LOG_EMPTY`], and [`LOG_REPEAT`](crate::message_log::LOG_REPEAT) for a
//! folded line), in the game's language files.
//!
//! **The look is a skin.** It says what it shows as plain data, a
//! [`LogHistoryView`], and [`glyph`] paints it.

pub mod glyph;

use shuyi_assets::keymap::{ActionSet, UiAction};

use crate::ctx::{Ctx, GameData};
use crate::frame::glyph_buffer::GlyphBuffer;
use crate::message_log::{LogRow, MessageLog};
use crate::prelude::*;
use crate::screen::{FrameInput, Screen, Transition};
use crate::screens::{BackMark, BackView};
use crate::text::StyledText;
use crate::widgets::ListCursor;

/// The text key of the screen's title.
pub const LOG_TITLE: &str = "log.title";
/// The text key of its help line, which may name the player's keys by
/// their actions (`{Cursor}`, `{Cancel}`).
pub const LOG_HELP: &str = "log.help";
/// The text key of what it says of a log with no line.
pub const LOG_EMPTY: &str = "log.empty";

/// The rows of the console the title, the help and the blank rows beside
/// them take.
const AROUND: u16 = 4;

/// The history screen, as it is this frame.
///
/// Kind 3 of ADR-0039: the screen makes it.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct LogHistoryView {
    /// Its title.
    pub title: String,
    /// The rows shown, oldest first.
    pub rows: Vec<LogRow>,
    /// What it says instead of rows, if the log has none.
    pub empty: Option<String>,
    /// Whether there are older rows above.
    pub above: bool,
    /// Whether there are newer rows below.
    pub below: bool,
    /// The help line.
    pub help: StyledText,
    /// The Back mark, where a click can reach it.
    pub back: Option<BackView>,
}

/// The screen of every line of the log it was given.
#[derive(Debug, Clone)]
pub struct LogHistory {
    log: MessageLog,
    /// Over the rows; none until it is first updated, which shows the
    /// newest.
    cursor: Option<ListCursor>,
    back: BackMark,
}

impl LogHistory {
    /// Its [`Screen::name`].
    // check-text: not player text, the screen's id
    pub const NAME: &str = "log_history";

    /// The history of `log`.
    pub fn new(log: MessageLog) -> Self {
        Self {
            log,
            cursor: None,
            back: BackMark::default(),
        }
    }

    /// The log it shows.
    pub fn log(&self) -> &MessageLog {
        &self.log
    }

    /// Every row of the log on `ctx`'s console, the cursor over them, and
    /// how many of them the screen shows.
    fn rows<G: GameData>(&self, ctx: &Ctx<G>) -> (Vec<LogRow>, ListCursor, usize) {
        // A blank column at each side, and one for the scroll marks.
        let width = usize::from(ctx.console.cols.saturating_sub(3));
        let shown = usize::from(ctx.console.rows.saturating_sub(AROUND)).max(1);
        let rows = self.log.newest_rows(ctx, ctx.widths(), width, usize::MAX);
        let mut cursor = self
            .cursor
            .clone()
            .unwrap_or_else(|| ListCursor::new(rows.len()).at(rows.len().saturating_sub(1)));
        cursor.set_len(rows.len());
        (rows, cursor, shown)
    }

    /// The screen as it is now, as plain data for a skin to paint.
    pub fn view<G: GameData>(&self, ctx: &Ctx<G>) -> LogHistoryView {
        let (mut rows, mut cursor, shown) = self.rows(ctx);
        let window = cursor.window(shown);
        let (above, below) = (window.start > 0, window.end < rows.len());
        rows.truncate(window.end);
        rows.drain(..window.start);
        LogHistoryView {
            title: ctx.text(LOG_TITLE).to_owned(),
            empty: rows.is_empty().then(|| ctx.text(LOG_EMPTY).to_owned()),
            rows,
            above,
            below,
            help: ctx.text_styled(LOG_HELP, &[]),
            back: self.back.view(ctx),
        }
    }
}

impl<G: GameData> Screen<G> for LogHistory {
    fn name(&self) -> &'static str {
        Self::NAME
    }

    fn actions(&self) -> Option<Vec<G::Action>> {
        Some(crate::input::ui_actions(&[
            UiAction::Up,
            UiAction::Down,
            UiAction::Confirm,
            UiAction::Cancel,
        ]))
    }

    fn update(&mut self, ctx: &mut Ctx<G>, input: &FrameInput<G::Action>) -> Transition<G> {
        if self.back.clicked(input.pointer()) {
            return Transition::Pop;
        }
        let (_, mut cursor, shown) = self.rows(ctx);
        cursor.window(shown);
        // A notch away from the player shows older rows.
        let wheel = input.pointer().map_or(0, |pointer| pointer.wheel);
        cursor.scroll_by(wheel.saturating_neg(), shown, |_| true);
        let mut transition = Transition::None;
        for &action in &input.actions {
            match action.ui() {
                Some(UiAction::Up) => {
                    cursor.scroll_by(-1, shown, |_| true);
                }
                Some(UiAction::Down) => {
                    cursor.scroll_by(1, shown, |_| true);
                }
                Some(UiAction::Confirm | UiAction::Cancel) => {
                    transition = Transition::Pop;
                    break;
                }
                _ => {}
            }
        }
        self.cursor = Some(cursor);
        transition
    }

    fn draw(&self, ctx: &Ctx<G>, buf: &mut GlyphBuffer) {
        glyph::paint(ctx, &self.view(ctx), buf);
    }

    fn as_any(&self) -> Option<&dyn core::any::Any> {
        Some(self)
    }

    fn as_any_mut(&mut self) -> Option<&mut dyn core::any::Any> {
        Some(self)
    }
}
