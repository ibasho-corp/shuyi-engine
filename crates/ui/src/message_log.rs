//! The player's message log: what happened, in a few lines under the map
//! ("The rat bites you. ×3"), and every kept line in a history screen.
//! (The developer's log, lines with a level and a category, is
//! [`log`](crate::log).)
//!
//! A [`MessageLog`] holds [`LogLine`]s: a text key with the values of its
//! placeholders, not text, so a log kept in a save reads in whatever
//! language the player has then. A line that repeats the one before it is
//! folded into it, with a count, and the log keeps no more lines than its
//! cap.
//!
//! [`LogBox`](crate::widgets::LogBox) shows its last lines in a rectangle,
//! and [`LogHistory`](crate::screens::log_history::LogHistory) every line.
//! Both show the lines of the log's current [turn](MessageLog::turn) in
//! their own colour and older ones dimmed.
//!
//! The text keys the engine asks a game for, where it shows a log:
//! [`LOG_REPEAT`], and for the history screen those of
//! [`log_history`](crate::screens::log_history).
//!
//! ```
//! use shuyi_ui::message_log::{LogLine, MessageLog};
//!
//! let mut log = MessageLog::new().with_cap(50);
//! log.set_turn(7);
//! let bite = LogLine::new("fight.bites").with_key("foe", "foe.rat");
//! log.push(bite.clone());
//! log.push(bite);
//! assert_eq!(log.len(), 1);
//! assert_eq!(log.entries().next().map(|e| (e.count, e.turn)), Some((2, 7)));
//! ```

use alloc::collections::VecDeque;

use serde::{Deserialize, Serialize};
use shuyi_assets::font::CellWidths;
use shuyi_assets::text::NO_BREAK_SPACE;

use crate::ctx::{Ctx, GameData};
use crate::frame::color::{EngineColor, Palette, Rgb};
use crate::frame::glyph_buffer::GlyphBuffer;
use crate::prelude::*;
use crate::text::{Arg, StyledText, TextRole, ToArg};

/// The text key of a folded line's count, with `{n}`: `×{n}`.
pub const LOG_REPEAT: &str = "log.repeat";

/// How many lines a new log keeps.
pub const DEFAULT_CAP: usize = 200;

/// The value of a line's placeholder.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub enum LogArg {
    /// A whole number, which a plural chooses by.
    Int(i64),
    /// Text shown as it is, whatever it holds: a name the player typed.
    /// Never read as a key or as markup.
    Text(String),
    /// A text key, shown as its text in the player's language: a creature's
    /// name.
    Key(String),
}

impl From<Arg> for LogArg {
    fn from(arg: Arg) -> Self {
        match arg {
            Arg::Int(n) => Self::Int(n),
            Arg::Text(text) => Self::Text(text),
            other => Self::Text(other.to_string()),
        }
    }
}

/// The colour of a line, from the palette.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub enum LogColor {
    /// One of the engine's colours.
    Engine(EngineColor),
    /// A colour of the game's palette, by its name. A name the palette
    /// lacks paints as [`EngineColor::Bright`].
    Palette(String),
}

impl LogColor {
    /// Its colour in `palette`.
    pub fn rgb(&self, palette: &Palette) -> Rgb {
        match self {
            Self::Engine(color) => palette.engine(*color),
            Self::Palette(name) => palette
                .lookup(name)
                .unwrap_or_else(|| palette.engine(EngineColor::Bright)),
        }
    }
}

/// One thing that happened: a text key, the values of its placeholders and
/// its colour.
///
/// Kind 3 of ADR-0039: build it with [`LogLine::new`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LogLine {
    /// The text key.
    pub key: String,
    /// Each placeholder's name and its value.
    pub args: Vec<(String, LogArg)>,
    /// Its colour while its turn is the current one;
    /// [`EngineColor::Bright`] without one.
    pub color: Option<LogColor>,
}

impl LogLine {
    /// The line of `key`, with no values, in no colour of its own.
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            args: Vec::new(),
            color: None,
        }
    }

    /// The same line with `{name}` filled by `value`, a number or text
    /// shown as it is.
    #[must_use]
    pub fn with_arg(mut self, name: impl Into<String>, value: impl ToArg) -> Self {
        self.args.push((name.into(), value.to_arg().into()));
        self
    }

    /// The same line with `{name}` filled by the text of `key` in the
    /// player's language.
    #[must_use]
    pub fn with_key(mut self, name: impl Into<String>, key: impl Into<String>) -> Self {
        self.args.push((name.into(), LogArg::Key(key.into())));
        self
    }

    /// The same line in `color`.
    #[must_use]
    pub fn with_color(mut self, color: LogColor) -> Self {
        self.color = Some(color);
        self
    }
}

/// A line the log keeps.
///
/// Kind 3 of ADR-0039: a log makes it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LogEntry {
    /// What happened.
    pub line: LogLine,
    /// The turn or step it last came on.
    pub turn: u64,
    /// How many times in a row it came.
    pub count: u32,
}

impl LogEntry {
    /// What it says in the player's language: its key's text, its values
    /// filled in (each key's name in a [`TextRole::Key`] span), then its
    /// count if it came more than once.
    pub fn text<G: GameData>(&self, ctx: &Ctx<G>) -> StyledText {
        let args: Vec<(&str, Arg)> = self
            .line
            .args
            .iter()
            .map(|(name, value)| {
                let value = match value {
                    LogArg::Int(n) => Arg::Int(*n),
                    LogArg::Text(text) => Arg::Text(text.clone()),
                    LogArg::Key(key) => Arg::Text(ctx.text(key).to_owned()),
                };
                (name.as_str(), value)
            })
            .collect();
        let args: Vec<(&str, &dyn ToArg)> = args
            .iter()
            .map(|(name, value)| (*name, value as &dyn ToArg))
            .collect();
        let mut text = ctx.text_styled(&self.line.key, &args);
        if self.count > 1 {
            // The count never wraps onto a line of its own.
            let mut space = [0; 4];
            text.push_plain(NO_BREAK_SPACE.encode_utf8(&mut space));
            text.append(&ctx.text_styled(LOG_REPEAT, &[("n", &self.count)]));
        }
        text
    }
}

/// The lines of what happened, oldest first. It is plain data a save can
/// keep (it serializes), and no more than [`cap`](Self::cap) lines long.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "Saved")]
pub struct MessageLog {
    cap: usize,
    turn: u64,
    entries: VecDeque<LogEntry>,
}

/// A log as a save wrote it, which may hold more lines than its cap.
#[derive(Deserialize)]
struct Saved {
    cap: usize,
    turn: u64,
    entries: VecDeque<LogEntry>,
}

impl From<Saved> for MessageLog {
    fn from(saved: Saved) -> Self {
        let mut log = Self {
            cap: saved.cap,
            turn: saved.turn,
            entries: saved.entries,
        };
        log.trim();
        log
    }
}

impl Default for MessageLog {
    fn default() -> Self {
        Self::new()
    }
}

impl MessageLog {
    /// An empty log on turn 0 that keeps [`DEFAULT_CAP`] lines.
    pub fn new() -> Self {
        Self {
            cap: DEFAULT_CAP,
            turn: 0,
            entries: VecDeque::new(),
        }
    }

    /// The same log keeping at most `cap` lines.
    #[must_use]
    pub fn with_cap(mut self, cap: usize) -> Self {
        self.set_cap(cap);
        self
    }

    /// The most lines it keeps.
    pub fn cap(&self) -> usize {
        self.cap
    }

    /// Keeps at most `cap` lines from now on, dropping the oldest ones past
    /// it now.
    pub fn set_cap(&mut self, cap: usize) {
        self.cap = cap;
        self.trim();
    }

    /// The turn or step it is now.
    pub fn turn(&self) -> u64 {
        self.turn
    }

    /// Says it is turn (or step) `turn`: lines pushed from now on come on
    /// it, and the lines that came on another are shown dimmed.
    pub fn set_turn(&mut self, turn: u64) {
        self.turn = turn;
    }

    /// Adds `line` on the current turn. A line equal to the newest one (its
    /// key, values and colour) is folded into it: the count goes up and it
    /// comes on this turn. A full log drops its oldest line.
    pub fn push(&mut self, line: LogLine) {
        match self.entries.back_mut() {
            Some(last) if last.line == line => {
                last.count = last.count.saturating_add(1);
                last.turn = self.turn;
            }
            _ => {
                self.entries.push_back(LogEntry {
                    line,
                    turn: self.turn,
                    count: 1,
                });
                self.trim();
            }
        }
    }

    /// How many lines it keeps now.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether it has no line.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Its lines, oldest first.
    pub fn entries(&self) -> impl DoubleEndedIterator<Item = &LogEntry> {
        self.entries.iter()
    }

    /// Drops every line.
    pub fn clear(&mut self) {
        self.entries.clear();
    }

    fn trim(&mut self) {
        let past = self.entries.len().saturating_sub(self.cap);
        self.entries.drain(..past);
    }

    /// The newest `most` rows it shows `width` cells wide, oldest first:
    /// each line wrapped, with the game's empty rows between the rows of
    /// one line ([`Ctx::line_spacing`]), and fewer rows if it has no more.
    pub(crate) fn newest_rows<G: GameData>(
        &self,
        ctx: &Ctx<G>,
        widths: &CellWidths,
        width: usize,
        most: usize,
    ) -> Vec<LogRow> {
        let mut rows = VecDeque::new();
        let spacing = ctx.line_spacing();
        for entry in self.entries.iter().rev() {
            if rows.len() >= most {
                break;
            }
            let color = entry.line.color.clone();
            let color = color.unwrap_or(LogColor::Engine(EngineColor::Bright));
            let lines = entry.text(ctx).wrap(width, widths);
            for text in spacing.spread(lines, StyledText::new).into_iter().rev() {
                rows.push_front(LogRow {
                    text,
                    color: color.clone(),
                    current: entry.turn == self.turn,
                });
            }
        }
        let past = rows.len().saturating_sub(most);
        rows.into_iter().skip(past).collect()
    }
}

/// One row of a shown log: a line, or a part of a wrapped one.
///
/// Kind 3 of ADR-0039: a log's views make it.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct LogRow {
    /// Its text.
    pub text: StyledText,
    /// Its line's colour.
    pub color: LogColor,
    /// Whether its line came on the current turn. A skin dims the others.
    pub current: bool,
}

impl LogRow {
    /// Paints it at `(x, y)` on `bg`: a row of the current turn in its
    /// colour, its spans in their roles' colours, an older one all in
    /// [`EngineColor::TextDim`].
    pub(crate) fn paint<G: GameData>(
        &self,
        ctx: &Ctx<G>,
        buf: &mut GlyphBuffer,
        (x, y): (i32, i32),
        bg: Rgb,
    ) {
        let palette = &ctx.palette;
        if self.current {
            let colors = palette.text_colors_on(self.color.rgb(palette), bg);
            buf.print_styled(x, y, &self.text, colors);
        } else {
            let dim = palette.engine(EngineColor::TextDim);
            let colors = |_: Option<TextRole>| (dim, Some(bg));
            buf.print_styled(x, y, &self.text, colors);
        }
    }
}

#[cfg(test)]
mod tests;
