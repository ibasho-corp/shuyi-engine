//! Floating text: a damage number or a word that rises from a cell or a
//! point and fades over a few steps.
//!
//! A screen keeps a [`FloatingTexts`], [`push`](FloatingTexts::push)es a
//! [`Floating`] when something happens, and paints
//! [`view`](FloatingTexts::view) with [`paint`] after what it is over.
//! Nothing is updated: where a text is, and how faded, come from the step
//! it started on and the step asked for, through
//! [`shuyi_core::Tween`], so the same steps give the same frame on every
//! platform. The step is a count the screen keeps of the frames or ticks
//! it is given, never a clock. It is a look, never a rule: no simulation
//! reads it.
//!
//! Under [`Motion::Reduced`] a text doesn't rise but keeps its time. It
//! fades by its colour stepping toward what is under it; on a one-bit
//! screen it blinks in its last quarter instead.
//!
//! ```
//! use shuyi_ui::floating::{Floating, FloatingAt, FloatingTexts};
//! use shuyi_ui::text::Label;
//!
//! let mut texts = FloatingTexts::new();
//! let at = FloatingAt::Cell { x: 4, y: 2 };
//! // From step 10, for 30 steps, rising 12 pixels.
//! let hit = Label::key("fight.hit").with_arg("n", 7);
//! texts.push(Floating::new(hit, at, 10).lasting(30).rising(12));
//! assert_eq!(texts.len(), 1);
//! texts.drop_finished(41);
//! assert!(texts.is_empty());
//! ```

use shuyi_core::{Ease, Family, Tween};

use crate::ctx::{Ctx, GameData};
use crate::frame::{Blend, EngineColor, GlyphBuffer, GlyphStyle, Palette};
use crate::platform_facts::ScreenColor;
use crate::prelude::*;
use crate::settings::Motion;
use crate::text::Label;

/// Where a text starts: it stands on this place, centred across it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum FloatingAt {
    /// A console cell: the text starts in it.
    Cell {
        /// Its column.
        x: i32,
        /// Its row.
        y: i32,
    },
    /// A console pixel: the text's bottom edge starts on it.
    Point {
        /// Pixels right of the console's left edge.
        x: i32,
        /// Pixels below its top edge.
        y: i32,
    },
}

/// The steps a [`Floating`] lasts unless [`lasting`](Floating::lasting)
/// says otherwise.
pub const LASTS: u32 = 60;

/// A text to float: what it says, where, when, for how long, how far it
/// rises and in which colour.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Floating {
    /// What it says: a text key and its arguments, put in the player's
    /// language when it is shown, or text as it is.
    pub text: Label,
    /// Where it starts.
    pub at: FloatingAt,
    /// The step it starts on.
    pub started: u32,
    /// How many steps it lasts: it is shown from `started` up to and
    /// including `started + lasts`.
    pub lasts: u32,
    /// How many console pixels it has risen by its last step.
    pub rise: u16,
    /// The palette's colour it is written in.
    pub role: EngineColor,
}

impl Floating {
    /// `text` at `at` from step `started`, in the palette's highlight
    /// colour, lasting [`LASTS`] steps without rising.
    pub fn new(text: Label, at: FloatingAt, started: u32) -> Self {
        Self {
            text,
            at,
            started,
            lasts: LASTS,
            rise: 0,
            role: EngineColor::Highlight,
        }
    }

    /// The same lasting `steps` steps.
    #[must_use]
    pub fn lasting(mut self, steps: u32) -> Self {
        self.lasts = steps;
        self
    }

    /// The same rising `pixels` console pixels by its last step.
    #[must_use]
    pub fn rising(mut self, pixels: u16) -> Self {
        self.rise = pixels;
        self
    }

    /// The same written in `role`.
    #[must_use]
    pub fn colored(mut self, role: EngineColor) -> Self {
        self.role = role;
        self
    }

    /// Whether its last step is before `now`.
    fn is_over(&self, now: u32) -> bool {
        now > self.started.saturating_add(self.lasts)
    }
}

/// A floating text as it is at one step: what [`paint`] draws.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct FloatingView {
    /// Its text, in the player's language.
    pub text: String,
    /// The console pixel its middle is on.
    pub x: i32,
    /// The console pixel its bottom edge is on, risen.
    pub y: i32,
    /// How strongly it is written: 255 is its colour, less is that much
    /// nearer to what is under it.
    pub alpha: u8,
    /// `false` while it blinks off.
    pub shown: bool,
    /// The palette's colour it is written in.
    pub role: EngineColor,
    /// The step it started on.
    pub started: u32,
}

/// The floating texts a screen keeps, oldest first.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct FloatingTexts {
    texts: Vec<Floating>,
}

impl FloatingTexts {
    /// None yet.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds `text`, painted over the ones before it.
    pub fn push(&mut self, text: Floating) {
        self.texts.push(text);
    }

    /// The texts kept, oldest first.
    pub fn texts(&self) -> &[Floating] {
        &self.texts
    }

    /// How many are kept.
    pub fn len(&self) -> usize {
        self.texts.len()
    }

    /// Whether none is kept.
    pub fn is_empty(&self) -> bool {
        self.texts.is_empty()
    }

    /// Forgets those whose last step is before `now`: call it as the
    /// screen counts its steps.
    pub fn drop_finished(&mut self, now: u32) {
        self.texts.retain(|text| !text.is_over(now));
    }

    /// Those showing at step `now`, as they are then, for the player of
    /// `ctx`: their language, their motion setting and their screen.
    pub fn view<G: GameData>(&self, ctx: &Ctx<G>, now: u32) -> Vec<FloatingView> {
        let still = ctx.settings().motion == Motion::Reduced;
        let blinks = ctx.platform.screen == ScreenColor::OneBit;
        let (cell_w, cell_h) = (i32::from(ctx.console.cell_w), i32::from(ctx.console.cell_h));
        self.texts
            .iter()
            .filter(|text| now >= text.started && !text.is_over(now))
            .map(|text| {
                let elapsed = now - text.started;
                let (x, y) = match text.at {
                    FloatingAt::Cell { x, y } => (
                        x.saturating_mul(cell_w).saturating_add(cell_w / 2),
                        y.saturating_add(1).saturating_mul(cell_h),
                    ),
                    FloatingAt::Point { x, y } => (x, y),
                };
                let rise = if still { 0 } else { i32::from(text.rise) };
                let risen = Tween::new(0, rise, text.lasts)
                    .with_ease(Ease::Out(Family::Quad))
                    .value_at(elapsed);
                FloatingView {
                    text: ctx.label(&text.text),
                    x,
                    y: y.saturating_sub(risen),
                    alpha: if blinks {
                        u8::MAX
                    } else {
                        alpha(elapsed, text.lasts)
                    },
                    shown: !blinks || blink(elapsed, text.lasts),
                    role: text.role,
                    started: text.started,
                }
            })
            .collect()
    }
}

/// The alpha `elapsed` steps into `lasts`: whole for the first half, then
/// two thirds, then a third for the last quarter.
fn alpha(elapsed: u32, lasts: u32) -> u8 {
    match u64::from(elapsed) * 4 / u64::from(lasts.max(1)) {
        0 | 1 => u8::MAX,
        2 => 170,
        _ => 85,
    }
}

/// Whether a blinking text shows `elapsed` steps into `lasts`: always
/// before the last quarter, then off and on by sixteenths, off first.
fn blink(elapsed: u32, lasts: u32) -> bool {
    let sixteenth = u64::from(elapsed) * 16 / u64::from(lasts.max(1));
    sixteenth < 12 || sixteenth % 2 == 1
}

/// Draws `views` into `buf`, the later ones over the earlier: each
/// character in its own cell, moved off the grid to the pixel. The cells'
/// backgrounds are kept, and a picture over the glyphs still covers them.
pub fn paint(palette: &Palette, views: &[FloatingView], buf: &mut GlyphBuffer) {
    let spec = buf.spec();
    // A console of no pixels would divide by nothing.
    let (cell_w, cell_h) = (i32::from(spec.cell_w).max(1), i32::from(spec.cell_h).max(1));
    for view in views.iter().filter(|view| view.shown) {
        let cells = buf.text_cells(&view.text);
        let left = view.x.saturating_sub(cells.saturating_mul(cell_w) / 2);
        let top = view.y.saturating_sub(cell_h);
        let (column, row) = (left.div_euclid(cell_w), top.div_euclid(cell_h));
        let style = GlyphStyle::new(
            i8::try_from(left.rem_euclid(cell_w)).unwrap_or(0),
            i8::try_from(top.rem_euclid(cell_h)).unwrap_or(0),
            false,
        );
        let color = palette.engine(view.role);
        let mut at = column;
        for glyph in view.text.chars() {
            let wide = buf.text_cells(glyph.encode_utf8(&mut [0; 4]));
            let Some(under) = buf.get(at, row).map(|cell| cell.bg) else {
                at = at.saturating_add(wide);
                continue;
            };
            let fg = Blend::Alpha.mix(under, color, view.alpha);
            buf.print_fg(at, row, glyph.encode_utf8(&mut [0; 4]), fg);
            buf.set_glyph_style(at, row, style);
            at = at.saturating_add(wide);
        }
    }
}

#[cfg(test)]
mod tests;
