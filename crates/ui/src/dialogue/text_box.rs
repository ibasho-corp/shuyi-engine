//! A dialogue's text box: its text word-wrapped into pages, typed out at
//! the player's text speed and faster while the key that goes on is held
//! ([`TextBox`]); what it shows ([`TextView`]: the page as revealed, the
//! replies of a choice, the question before skipping a scene, the marker
//! that waits for a key); and its glyph look ([`glyph::paint`]).

pub mod glyph;

use crate::prelude::*;

use crate::hurry::{HURRY_DELAY, HURRY_FACTOR, HurryClock};
use crate::text::{LineSpacing, StyledText};
use crate::widgets::menu::MenuView;
use crate::widgets::word_wrap;
use shuyi_assets::font::CellWidths;

/// Reveal speed multiplier while the key that goes on is held (the
/// [`HurryClock`]'s default factor).
pub const FAST_FORWARD: f32 = HURRY_FACTOR;
/// Seconds that key must be held on a page before it reveals faster, so
/// the tap that turned the page doesn't speed the next one up (the
/// [`HurryClock`]'s default delay).
pub const FAST_FORWARD_DELAY: f32 = HURRY_DELAY;
/// The marker that says "press to go on" is lit for this long, then out
/// for as long, while a page waits.
pub const BLINK_S: f32 = 0.5;

/// The text box's state: the text, wrapped, the page on screen and how
/// much of it is revealed.
#[derive(Debug, Clone, PartialEq)]
pub struct TextBox {
    /// The text, word-wrapped.
    lines: Vec<String>,
    /// The rows the box has for its text; longer text pages.
    rows: usize,
    /// The empty rows between two lines.
    spacing: LineSpacing,
    /// Which page of `lines` is shown.
    page: usize,
    /// Characters of the page revealed so far (fractional between frames).
    shown: f32,
    /// How long the key that goes on has been held on this page, for the
    /// fast-forward ([`FAST_FORWARD_DELAY`]).
    hurry: HurryClock,
    /// Seconds since the page was fully revealed, for the blinking marker.
    waiting: f32,
}

/// Characters on a page.
fn page_len(lines: &[String]) -> f32 {
    let n: usize = lines.iter().map(|l| l.chars().count()).sum();
    // Pages are a few hundred characters at most, so this is exact.
    #[expect(clippy::cast_precision_loss, reason = "at most a few hundred")]
    let n = n as f32;
    n
}

impl TextBox {
    /// `text` wrapped at `width` cells ([`word_wrap`], a wide character of
    /// `widths` two cells: [`Ctx::widths`](crate::Ctx::widths)), `per_page`
    /// lines a page, on its first page with nothing revealed yet. With
    /// [lines spaced](Self::set_line_spacing), `per_page` is the rows of
    /// the box, and a page has the lines that fit them.
    pub fn new(text: &str, width: usize, per_page: usize, widths: &CellWidths) -> Self {
        Self {
            lines: word_wrap(text, width, widths),
            rows: per_page.max(1),
            spacing: LineSpacing::default(),
            page: 0,
            shown: 0.0,
            hurry: HurryClock::default(),
            waiting: 0.0,
        }
    }

    /// The empty rows between the lines ([`set_line_spacing`](Self::set_line_spacing)):
    /// what [`TextView::spacing`] takes.
    pub fn line_spacing(&self) -> LineSpacing {
        self.spacing
    }

    /// Spaces the lines `spacing` apart from now: a screen calls it each
    /// update with [`Ctx::line_spacing`](crate::Ctx::line_spacing). A page
    /// then has the lines its rows hold. On a change the pages are worked
    /// out again, and the box shows the page with the line its old page
    /// started with: all of it if the old one was revealed, else revealed
    /// as far as the old one was.
    pub fn set_line_spacing(&mut self, spacing: LineSpacing) {
        if spacing == self.spacing {
            return;
        }
        let revealed = self.is_revealed() && !self.lines.is_empty();
        let first = self.page * self.per_page();
        self.spacing = spacing;
        self.page = first / self.per_page();
        if revealed {
            self.reveal();
        } else if self.shown > 0.0 {
            let start = (self.page * self.per_page()).min(first);
            self.shown += page_len(&self.lines[start..first.min(self.lines.len())]);
            self.shown = self.shown.min(page_len(self.page_lines()));
        }
    }

    /// Lines per page: at least one, however far apart.
    fn per_page(&self) -> usize {
        self.spacing.lines_in(self.rows).max(1)
    }

    /// The lines of the page on screen, in full.
    pub fn page_lines(&self) -> &[String] {
        let start = (self.page * self.per_page()).min(self.lines.len());
        let end = (start + self.per_page()).min(self.lines.len());
        &self.lines[start..end]
    }

    /// How many of the page's characters are revealed, with the part of
    /// the next one typed so far.
    pub fn progress(&self) -> f32 {
        self.shown
    }

    /// How many of the page's characters are revealed.
    pub fn shown(&self) -> usize {
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "shown is between 0 and the page length"
        )]
        let shown = self.shown as usize;
        shown
    }

    /// Whether the whole page is revealed.
    pub fn is_revealed(&self) -> bool {
        self.shown >= page_len(self.page_lines())
    }

    /// Reveals the whole page at once.
    pub fn reveal(&mut self) {
        self.shown = page_len(self.page_lines());
    }

    /// Turns to the next page, if there is one: returns whether it did.
    pub fn next_page(&mut self) -> bool {
        if self.is_last_page() {
            return false;
        }
        self.page += 1;
        self.start_page();
        true
    }

    /// Whether the page on screen is the last: [`next_page`](Self::next_page)
    /// has none to turn to.
    pub fn is_last_page(&self) -> bool {
        (self.page + 1) * self.per_page() >= self.lines.len()
    }

    /// What the key that goes on does: reveals the page being typed
    /// ([`Step::Revealed`]), else turns to the next page
    /// ([`Step::NextPage`]), else says the box is [`Step::Done`] and leaves
    /// it as it is (its owner moves on to the next line, or closes it).
    pub fn confirm(&mut self) -> Step {
        if !self.is_revealed() {
            self.reveal();
            Step::Revealed
        } else if self.next_page() {
            Step::NextPage
        } else {
            Step::Done
        }
    }

    /// Shows the last page, all of it revealed (the line a choice answers).
    pub fn to_last_page(&mut self) {
        self.page = self.lines.len().saturating_sub(1) / self.per_page();
        self.reveal();
    }

    /// The page starts over: nothing revealed, no key held, not waiting.
    fn start_page(&mut self) {
        self.shown = 0.0;
        self.hurry.reset();
        self.waiting = 0.0;
    }

    /// The key that goes on is no longer counted as held (the box waits on
    /// something else).
    pub fn release(&mut self) {
        self.hurry.release();
    }

    /// `dt` seconds on, with the key that goes on `held` or not.
    pub fn hold(&mut self, held: bool, dt: f32) {
        self.hurry.hold(held, dt);
    }

    /// `dt` seconds of typing at `chars_per_s` (`None`: the whole page at
    /// once), faster for the part of them past [`FAST_FORWARD_DELAY`] of
    /// holding; once the page is revealed, the time it has waited.
    ///
    /// It is a rate, not a [`Tween`](shuyi_core::Tween): the player's text
    /// speed may change in the middle of a page, and holding the key
    /// speeds it up, where a tween runs from one value to another in a set
    /// time. A game that wants a reveal eased over a set time tweens the
    /// count of characters itself.
    pub fn type_on(&mut self, dt: f32, chars_per_s: Option<f32>) {
        if self.is_revealed() {
            self.waiting += dt;
            return;
        }
        // The part of this frame past the delay goes faster.
        let dt = self.hurry.passing(dt);
        let len = page_len(self.page_lines());
        self.shown = match chars_per_s {
            Some(speed) => (self.shown + dt * speed).min(len),
            None => len,
        };
    }

    /// Whether the marker that says "press to go on" is lit: it blinks
    /// while the page waits.
    pub fn marker_lit(&self) -> bool {
        self.waiting % (2.0 * BLINK_S) < BLINK_S
    }
}

/// What the key that goes on did to a text box ([`TextBox::confirm`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// The page was being typed: now it is all revealed.
    Revealed,
    /// The page was revealed: the next one is on screen, typing.
    NextPage,
    /// The last page was revealed: the box is done.
    Done,
}

/// What the text box shows. Build it with [`TextView::new`] and assign the
/// rest (ADR-0039).
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct TextView {
    /// Whether the text is narration (nobody says it).
    pub narration: bool,
    /// The page on screen, word-wrapped, in full. At a choice, the last
    /// page of the line being answered.
    pub lines: Vec<String>,
    /// The empty rows between two of [`lines`](Self::lines)
    /// ([`TextBox::line_spacing`]): none by default.
    pub spacing: LineSpacing,
    /// How many of the page's characters are revealed, from its start.
    pub shown: usize,
    /// The replies, while a choice is open.
    pub choices: Option<MenuView>,
    /// The "Skip scene?" question, while it is open: shown instead of the
    /// text.
    pub skip: Option<SkipView>,
    /// The page, all shown, waiting for the key that goes on.
    pub waiting: Option<WaitView>,
}

impl TextView {
    /// The page `lines`, its first `shown` characters revealed: the lines
    /// on rows with none between, not narration, with no replies, no skip question and not waiting.
    pub fn new(lines: Vec<String>, shown: usize) -> Self {
        Self {
            narration: false,
            lines,
            spacing: LineSpacing::default(),
            shown,
            choices: None,
            skip: None,
            waiting: None,
        }
    }

    /// The revealed part of each line of the page.
    pub fn revealed(&self) -> Vec<String> {
        let mut budget = self.shown;
        let mut revealed = Vec::new();
        for line in &self.lines {
            revealed.push(line.chars().take(budget).collect());
            budget = budget.saturating_sub(line.chars().count());
        }
        revealed
    }
}

/// The question asked before skipping the scene.
///
/// Kind 3 of ADR-0039: build it with [`SkipView::new`].
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct SkipView {
    /// The question.
    pub question: String,
    /// How to answer, with the keys (each in a key span:
    /// [`Ctx::text_styled`](crate::Ctx::text_styled)).
    pub answers: StyledText,
}

impl SkipView {
    /// The question `question`, answered as `answers` says.
    pub fn new(question: impl Into<String>, answers: impl Into<StyledText>) -> Self {
        Self {
            question: question.into(),
            answers: answers.into(),
        }
    }
}

/// What shows while a page waits for the key that goes on. Build it with
/// [`WaitView::new`] and assign the rest (ADR-0039).
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct WaitView {
    /// The name of the key that goes on, in a key span
    /// ([`Ctx::text_styled`](crate::Ctx::text_styled)).
    pub key: StyledText,
    /// How to open the log, if its action has a key, the key in a key span.
    pub log_hint: Option<StyledText>,
    /// Whether the marker that says "press to go on" is lit: it blinks.
    pub marker: bool,
}

impl WaitView {
    /// Waiting for the key named `key`, the marker lit as `marker` says,
    /// with no log hint.
    pub fn new(key: impl Into<StyledText>, marker: bool) -> Self {
        Self {
            key: key.into(),
            log_hint: None,
            marker,
        }
    }
}

#[cfg(test)]
mod tests;
