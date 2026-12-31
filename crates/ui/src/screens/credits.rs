//! The credits screen: every third-party work a game uses, grouped by kind,
//! each with its title, author, license and source link, which is what
//! CC BY asks for. It shows the [`Credits`] the game hands it (what
//! `shuyi_assets::credits::merge` makes of the audio manifest and the
//! credits file).
//!
//! The list rolls up by itself, a row at a time, rests at the bottom and
//! starts again from the top. Confirm stops and restarts the rolling; Up,
//! Down and the wheel stop it and scroll by hand; Cancel pops. With
//! [`Motion::Reduced`] it starts stopped. It is rolled by the frames' times
//! ([`FrameInput::dt`]), never a clock.
//!
//! ```
//! use shuyi_assets::credits::{CreditEntry, CreditGroup, Credits};
//! use shuyi_ui::screens::credits::{CreditsPlace, CreditsScreen};
//! use shuyi_ui::{GameData, Ctx, Transition};
//!
//! fn open<G: GameData>(ctx: &Ctx<G>) -> Transition<G> {
//!     let tiles = CreditEntry::new(
//!         CreditGroup::Art,
//!         "Meadow tiles",
//!         "Ann",
//!         "CC0-1.0",
//!         "https://example.org/tiles",
//!     );
//!     let screen = CreditsScreen::new(ctx, &Credits::new(vec![tiles]))
//!         .with_section(CreditsPlace::Last, "credits.thanks", ["credits.thanks.all"])
//!         .with_music("title");
//!     Transition::Push(Box::new(screen))
//! }
//! ```
//!
//! Its words are text keys ([`TITLE`], [`ENTRY`], [`NONE`] and the rest),
//! in the game's language files. A link is shown as text.
//!
//! **The look is a skin.** The screen says what it shows as a
//! [`CreditsView`] ([`CreditsScreen::view`]), and [`glyph::paint`] draws it,
//! unless the game gives another painter ([`CreditsScreen::painted_by`]).

pub mod glyph;
pub mod view;

use shuyi_assets::credits::{CreditEntry, CreditGroup, Credits};
use shuyi_assets::keymap::{ActionSet, UiAction};
use shuyi_assets::text::word_wrap;

use crate::audio::MenuSound;
use crate::ctx::{Ctx, GameData};
use crate::frame::console::ConsoleSpec;
use crate::frame::glyph_buffer::GlyphBuffer;
use crate::input::help_keys::SEPARATOR;
use crate::prelude::*;
use crate::screen::{FrameInput, Screen, Transition};
use crate::settings::Motion;
pub use view::{CreditRowKind, CreditRowView, CreditsView};

/// Text key ([`Ctx::text`]) of the screen's title.
pub const TITLE: &str = "credits.title";
/// Text key of the music's heading.
pub const GROUP_MUSIC: &str = "credits.group.music";
/// Text key of the sound effects' heading.
pub const GROUP_SOUND_EFFECTS: &str = "credits.group.sound_effects";
/// Text key of the pictures' heading.
pub const GROUP_ART: &str = "credits.group.art";
/// Text key of the fonts' heading.
pub const GROUP_FONTS: &str = "credits.group.fonts";
/// Text key of the software's heading.
pub const GROUP_SOFTWARE: &str = "credits.group.software";
/// Text key of an entry's first line, with `{title}` and `{author}`.
pub const ENTRY: &str = "credits.entry";
/// Text key of the help line while the list rolls.
pub const HELP_ROLLING: &str = "credits.help.rolling";
/// Text key of the help line while it is stopped.
pub const HELP_STOPPED: &str = "credits.help.stopped";
/// Text key of the line shown when there is nothing to credit.
pub const NONE: &str = "credits.none";

/// Seconds between rows while the list rolls, unless
/// [`CreditsScreen::rolling`] says other.
pub const ROW_SECS: f32 = 0.5;
/// Seconds the list rests at its top before it rolls, and at its bottom
/// before it starts again, unless [`CreditsScreen::rolling`] says other.
pub const REST_SECS: f32 = 2.0;

/// The text key of the heading `group`'s credits go under.
pub fn heading(group: CreditGroup) -> &'static str {
    match group {
        CreditGroup::Music => GROUP_MUSIC,
        CreditGroup::SoundEffects => GROUP_SOUND_EFFECTS,
        CreditGroup::Art => GROUP_ART,
        CreditGroup::Fonts => GROUP_FONTS,
        // Software, and a group added later until it has its heading.
        _ => GROUP_SOFTWARE,
    }
}

/// Where a section of the game's own words goes in the list
/// ([`CreditsScreen::with_section`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum CreditsPlace {
    /// Above the first group.
    First,
    /// Above this group (whether or not it has entries).
    Before(CreditGroup),
    /// Under this group.
    After(CreditGroup),
    /// Under the last group.
    Last,
}

/// How much of the list a look shows, and the cells each kind of row is
/// wrapped to. [`glyph::layout`] gives the glyph look's.
///
/// Kind 2 of ADR-0039: build it with [`CreditsLayout::new`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct CreditsLayout {
    /// Rows of the list on screen at once.
    pub rows: usize,
    /// Cells a heading is wrapped to.
    pub heading: usize,
    /// Cells an entry's title, and a section's line, is wrapped to.
    pub entry: usize,
    /// Cells an entry's license and link are wrapped to.
    pub detail: usize,
}

impl CreditsLayout {
    /// `rows` rows on screen, wrapped to `widths`: a heading's, an entry's
    /// and a detail's.
    pub const fn new(rows: usize, widths: [usize; 3]) -> Self {
        let [heading, entry, detail] = widths;
        Self {
            rows,
            heading,
            entry,
            detail,
        }
    }

    /// The cells a row of `kind` is wrapped to.
    pub const fn width(&self, kind: CreditRowKind) -> usize {
        match kind {
            CreditRowKind::Heading => self.heading,
            CreditRowKind::Entry | CreditRowKind::Section => self.entry,
            CreditRowKind::Detail => self.detail,
        }
    }
}

/// What paints the screen's view: [`glyph::paint`], or the game's own
/// ([`CreditsScreen::painted_by`]).
pub type Paint<G> = fn(&Ctx<G>, &CreditsView, &mut GlyphBuffer);

/// The layout of a look on a console ([`CreditsScreen::painted_by`]).
pub type LayoutOn = fn(ConsoleSpec) -> CreditsLayout;

/// A section of the game's own words.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Section {
    place: CreditsPlace,
    heading: String,
    lines: Vec<String>,
}

/// The rows of the list as they are wrapped now.
type Rows = Vec<CreditRowView>;

/// The credits screen.
pub struct CreditsScreen<G: GameData> {
    entries: Vec<CreditEntry>,
    sections: Vec<Section>,
    /// Asked for on the first update, then none.
    music: Option<String>,
    row_secs: f32,
    rest_secs: f32,
    /// Index of the first row on screen.
    top: usize,
    /// Whether the list is rolling by itself.
    rolling: bool,
    /// Seconds until the list rolls its next row.
    wait: f32,
    paint: Paint<G>,
    layout: LayoutOn,
}

/// The rows of `text` of `kind`, wrapped; a blank row for no text.
fn add<G: GameData>(
    ctx: &Ctx<G>,
    rows: &mut Rows,
    layout: &CreditsLayout,
    kind: CreditRowKind,
    text: &str,
) {
    if text.is_empty() {
        rows.push(CreditRowView::new(kind, String::new()));
        return;
    }
    let width = layout.width(kind).max(1);
    for line in word_wrap(text, width, ctx.widths()) {
        rows.push(CreditRowView::new(kind, line));
    }
}

impl<G: GameData> CreditsScreen<G> {
    /// Its [`Screen::name`], which `shuyi verify --complete` looks for.
    // check-text: not player text, the screen's id
    pub const NAME: &str = "credits";

    /// The screen showing the top of `credits`, about to roll; stopped with
    /// [`Motion::Reduced`].
    pub fn new(ctx: &Ctx<G>, credits: &Credits) -> Self {
        Self {
            entries: credits.entries.clone(),
            sections: Vec::new(),
            music: None,
            row_secs: ROW_SECS,
            rest_secs: REST_SECS,
            top: 0,
            rolling: ctx.settings().motion != Motion::Reduced,
            wait: REST_SECS,
            paint: glyph::paint,
            layout: glyph::layout,
        }
    }

    /// The screen asking for the music `cue` as it opens.
    #[must_use]
    pub fn with_music(mut self, cue: impl Into<String>) -> Self {
        self.music = Some(cue.into());
        self
    }

    /// The screen with a section of the game's own words at `place`: a
    /// `heading` and `lines`, each a text key. Sections at one place keep
    /// the order given.
    #[must_use]
    pub fn with_section<S: Into<String>>(
        mut self,
        place: CreditsPlace,
        heading: impl Into<String>,
        lines: impl IntoIterator<Item = S>,
    ) -> Self {
        self.sections.push(Section {
            place,
            heading: heading.into(),
            lines: lines.into_iter().map(Into::into).collect(),
        });
        self
    }

    /// The screen rolling a row every `row_secs`, resting `rest_secs` at the
    /// top and the bottom. A time that isn't a number is none.
    #[must_use]
    pub fn rolling(mut self, row_secs: f32, rest_secs: f32) -> Self {
        self.row_secs = row_secs.max(0.0);
        self.rest_secs = rest_secs.max(0.0);
        self.wait = self.rest_secs;
        self
    }

    /// The screen painted by `paint`, whose rows and widths `layout` gives.
    #[must_use]
    pub fn painted_by(mut self, paint: Paint<G>, layout: LayoutOn) -> Self {
        self.paint = paint;
        self.layout = layout;
        self
    }

    /// Whether the list is rolling by itself.
    pub fn is_rolling(&self) -> bool {
        self.rolling
    }

    /// The whole list, wrapped for `ctx`'s console and in its language.
    fn rows(&self, ctx: &Ctx<G>, layout: &CreditsLayout) -> Rows {
        let mut rows = Vec::new();
        self.sections_at(ctx, &mut rows, layout, CreditsPlace::First);
        for group in CreditGroup::ALL {
            self.sections_at(ctx, &mut rows, layout, CreditsPlace::Before(group));
            self.group(ctx, &mut rows, layout, group);
            self.sections_at(ctx, &mut rows, layout, CreditsPlace::After(group));
        }
        self.sections_at(ctx, &mut rows, layout, CreditsPlace::Last);
        // No blank row at the end.
        rows.pop();
        if rows.is_empty() {
            add(ctx, &mut rows, layout, CreditRowKind::Entry, ctx.text(NONE));
        }
        rows
    }

    /// `group`'s heading, a blank row and its entries, each with a blank row
    /// after it; nothing for a group with none.
    fn group(&self, ctx: &Ctx<G>, rows: &mut Rows, layout: &CreditsLayout, group: CreditGroup) {
        let mut entries = self.entries.iter().filter(|e| e.group == group).peekable();
        if entries.peek().is_none() {
            return;
        }
        let kind = CreditRowKind::Heading;
        add(ctx, rows, layout, kind, ctx.text(heading(group)));
        add(ctx, rows, layout, kind, "");
        for e in entries {
            let by = ctx.text_with(ENTRY, &[("title", &e.title), ("author", &e.author)]);
            add(ctx, rows, layout, CreditRowKind::Entry, &by);
            let parts = [e.license.as_str(), e.source.as_str()];
            let detail: Vec<&str> = parts.into_iter().filter(|p| !p.is_empty()).collect();
            if !detail.is_empty() {
                let detail = detail.join(SEPARATOR);
                add(ctx, rows, layout, CreditRowKind::Detail, &detail);
            }
            add(ctx, rows, layout, CreditRowKind::Entry, "");
        }
    }

    /// The sections at `place`: each its heading, a blank row, its lines and
    /// a blank row.
    fn sections_at(
        &self,
        ctx: &Ctx<G>,
        rows: &mut Rows,
        layout: &CreditsLayout,
        place: CreditsPlace,
    ) {
        for section in self.sections.iter().filter(|s| s.place == place) {
            let kind = CreditRowKind::Heading;
            add(ctx, rows, layout, kind, ctx.text(&section.heading));
            add(ctx, rows, layout, kind, "");
            for line in &section.lines {
                add(ctx, rows, layout, CreditRowKind::Section, ctx.text(line));
            }
            add(ctx, rows, layout, CreditRowKind::Section, "");
        }
    }

    /// The rows shown now, how far down the list can go, and the layout.
    fn measured(&self, ctx: &Ctx<G>) -> (Rows, usize, CreditsLayout) {
        let layout = (self.layout)(ctx.console);
        let rows = self.rows(ctx, &layout);
        let max_top = rows.len().saturating_sub(layout.rows.max(1));
        (rows, max_top, layout)
    }

    /// Scrolls `by` rows (down when positive), with the menu's tick; nothing
    /// and no sound at an end.
    fn scroll(&mut self, ctx: &mut Ctx<G>, max_top: usize, by: i32) {
        let step = usize::try_from(by.unsigned_abs()).unwrap_or(usize::MAX);
        let to = if by > 0 {
            self.top.saturating_add(step).min(max_top)
        } else {
            self.top.saturating_sub(step)
        };
        if to != self.top {
            self.top = to;
            ctx.audio.menu(MenuSound::Move);
        }
    }

    /// Lets `dt` seconds pass while the list rolls: a row every `row_secs`,
    /// a rest at the bottom, then the top again and a rest there. Silent. A
    /// list that fits stays put.
    ///
    /// One frame rolls at most once round the list (every row and the jump
    /// back to the top), so a huge frame time can't keep it busy; a frame
    /// longer than that puts the list back at its top, resting.
    fn roll(&mut self, max_top: usize, dt: f32) {
        if !self.rolling || max_top == 0 {
            return;
        }
        self.wait -= dt;
        for _ in 0..=max_top {
            if self.wait > 0.0 {
                return;
            }
            if self.top < max_top {
                self.top += 1;
                self.wait += if self.top < max_top {
                    self.row_secs
                } else {
                    self.rest_secs
                };
            } else {
                self.top = 0;
                self.wait += self.rest_secs;
            }
        }
        if self.wait <= 0.0 {
            self.top = 0;
            self.wait = self.rest_secs;
        }
    }

    /// The screen as it is now, as plain data for a skin to paint.
    pub fn view(&self, ctx: &Ctx<G>) -> CreditsView {
        let (mut rows, max_top, layout) = self.measured(ctx);
        let top = self.top.min(max_top);
        rows.drain(..top);
        rows.truncate(layout.rows.max(1));
        let help = if self.rolling {
            HELP_ROLLING
        } else {
            HELP_STOPPED
        };
        let mut view = CreditsView::new(ctx.text(TITLE), ctx.text_styled(help, &[]));
        view.rows = rows;
        view.more_above = top > 0;
        view.more_below = top < max_top;
        view
    }
}

impl<G: GameData> Screen<G> for CreditsScreen<G> {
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
        if let Some(cue) = self.music.take() {
            ctx.audio.play_music(&cue);
        }
        let (_, max_top, _) = self.measured(ctx);
        self.top = self.top.min(max_top);
        self.roll(max_top, input.dt());
        // A notch away from the player shows the rows before.
        let wheel = input.pointer().map_or(0, |pointer| pointer.wheel);
        if wheel != 0 {
            self.rolling = false;
            self.scroll(ctx, max_top, wheel.saturating_neg());
        }
        for &action in &input.actions {
            match action.ui() {
                Some(ui @ (UiAction::Up | UiAction::Down)) => {
                    // Scrolling by hand takes over from the rolling.
                    self.rolling = false;
                    let by = if ui == UiAction::Up { -1 } else { 1 };
                    self.scroll(ctx, max_top, by);
                }
                Some(UiAction::Confirm) => {
                    self.rolling = !self.rolling;
                    self.wait = self.row_secs;
                    ctx.audio.menu(MenuSound::Select);
                }
                Some(UiAction::Cancel) => {
                    ctx.audio.menu(MenuSound::Cancel);
                    return Transition::Pop;
                }
                _ => {}
            }
        }
        Transition::None
    }

    fn draw(&self, ctx: &Ctx<G>, buf: &mut GlyphBuffer) {
        (self.paint)(ctx, &self.view(ctx), buf);
    }

    fn as_any(&self) -> Option<&dyn core::any::Any> {
        Some(self)
    }

    fn as_any_mut(&mut self) -> Option<&mut dyn core::any::Any> {
        Some(self)
    }
}

#[cfg(test)]
mod tests;
