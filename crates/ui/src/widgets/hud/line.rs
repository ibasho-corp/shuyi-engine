//! Elements of one line: [`Counter`], [`ObjectiveLine`] and [`Prompt`].

use serde::Serialize;
use shuyi_assets::keymap::ActionSet;
use shuyi_assets::lang::text_width;
use shuyi_assets::message::numbers::NumberStyle;
use shuyi_core::Tween;

use super::{HudIcon, strip};
use crate::ctx::{Ctx, GameData};
use crate::frame::blend::Blend;
use crate::frame::color::EngineColor;
use crate::frame::glyph_buffer::{Cell, GlyphBuffer, Rect};
use crate::input::help_keys::{key_name, key_styled};
use crate::prelude::*;
use crate::settings::Motion;
use crate::text::{Label, StyledText};
use crate::widgets::contract::{PaintCtx, Size};

/// The steps a counter's number stands out for after it changed.
const PULSE_STEPS: u32 = 24;

/// A size in cells: `text` with a free cell on each side, after an icon as
/// big as `icon`, if any.
fn line_size<G: GameData>(ctx: &Ctx<G>, icon: Option<Size>, text: &str) -> Size {
    let text = i32::try_from(text_width(text, ctx.widths())).unwrap_or(i32::MAX);
    let (w, h) = icon.map_or((0, 1), |icon| (icon.w + 1, icon.h));
    Size {
        w: text.saturating_add(w + 2),
        h: h.max(1),
    }
}

/// An icon and a number, which stands out for a moment when it changes:
/// coins, arrows, lives.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Counter {
    icon: HudIcon,
    value: i64,
    changed: Option<u32>,
}

impl Counter {
    /// The counter of `icon` at `value`.
    pub fn new(icon: HudIcon, value: i64) -> Self {
        Self {
            icon,
            value,
            changed: None,
        }
    }

    /// Its number now.
    pub fn value(&self) -> i64 {
        self.value
    }

    /// Its number is `value` from step `now`. The same one again changes
    /// nothing, so a screen may call it each frame.
    pub fn set(&mut self, value: i64, now: u32) {
        if value != self.value {
            (self.value, self.changed) = (value, Some(now));
        }
    }

    /// What it shows at step `now`, for the player of `ctx`.
    pub fn view<G: GameData>(&self, ctx: &Ctx<G>, now: u32) -> CounterView {
        let pulse = self.changed.map_or(0, |since| {
            let fade = if ctx.settings().motion == Motion::Reduced {
                Tween::new(u8::MAX, 0, 0).with_delay(PULSE_STEPS)
            } else {
                Tween::new(u8::MAX, 0, PULSE_STEPS)
            };
            fade.value_at(now.saturating_sub(since))
        });
        CounterView {
            icon: self.icon,
            value: self.value,
            text: ctx.number(self.value, NumberStyle::Integer),
            pulse,
        }
    }
}

/// What a [`Counter`] shows at one step.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub struct CounterView {
    /// Its icon.
    pub icon: HudIcon,
    /// Its number.
    pub value: i64,
    /// The number as the player's language writes it.
    pub text: String,
    /// How much it stands out: 255 as it changes, 0 at rest.
    pub pulse: u8,
}

impl CounterView {
    pub(super) fn cells<G: GameData>(&self, ctx: &Ctx<G>) -> Size {
        line_size(ctx, Some(self.icon.size(ctx)), &self.text)
    }

    pub(super) fn draw<G: GameData>(&self, paint: &PaintCtx<'_, G>, buf: &mut GlyphBuffer) {
        let (rect, palette) = (paint.rect, &paint.ctx.palette);
        let bg = strip(paint.ctx, buf, rect);
        let text = palette.engine(EngineColor::Text);
        let icon = Rect {
            x: rect.x + 1,
            w: self.icon.size(paint.ctx).w,
            ..rect
        };
        self.icon.paint(paint, buf, icon, (text, false));
        let (x, y) = (icon.x + icon.w + 1, rect.y + (rect.h - 1) / 2);
        let room = usize::try_from(rect.x + rect.w - x).unwrap_or(0);
        let shown = buf.cut_text((x, y), &self.text, room);
        // Where no color tells, the number is on a bar while it pulses.
        let (fg, behind) = if paint.look.game_colors {
            let bright = palette.engine(paint.look.highlight);
            (Blend::Alpha.mix(text, bright, self.pulse), bg)
        } else if self.pulse > 0 {
            (bg, text)
        } else {
            (text, bg)
        };
        buf.print(x, y, &shown, fg, behind);
    }
}

/// What the player is to do now, in one line.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct ObjectiveLine {
    /// What it says: a count in it is an argument of its text
    /// (`"Light the lamps ({lit} of {all})"`).
    pub text: Label,
    /// Whether it is done.
    pub done: bool,
}

impl ObjectiveLine {
    /// The objective `text`, not done yet.
    pub fn new(text: Label) -> Self {
        Self { text, done: false }
    }

    /// What it shows, for the player of `ctx`.
    pub fn view<G: GameData>(&self, ctx: &Ctx<G>) -> ObjectiveView {
        ObjectiveView {
            text: ctx.label(&self.text),
            done: self.done,
        }
    }
}

/// What an [`ObjectiveLine`] shows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub struct ObjectiveView {
    /// Its text, in the player's language.
    pub text: String,
    /// Whether it is done.
    pub done: bool,
}

impl ObjectiveView {
    /// Its mark: a check once done, by its shape as well as its color.
    const fn mark(&self) -> &'static str {
        if self.done { "√" } else { "►" }
    }

    pub(super) fn cells<G: GameData>(&self, ctx: &Ctx<G>) -> Size {
        let mark = i32::try_from(text_width(self.mark(), ctx.widths())).unwrap_or(1);
        line_size(ctx, Some(Size { w: mark, h: 1 }), &self.text)
    }

    pub(super) fn draw<G: GameData>(&self, paint: &PaintCtx<'_, G>, buf: &mut GlyphBuffer) {
        let (rect, color) = (paint.rect, |role| paint.ctx.palette.engine(role));
        strip(paint.ctx, buf, rect);
        buf.print_fg(rect.x + 1, rect.y, self.mark(), color(paint.look.highlight));
        let x = rect.x + 2 + buf.text_cells(self.mark());
        let room = usize::try_from(rect.x + rect.w - x).unwrap_or(0);
        let shown = buf.cut_text((x, rect.y), &self.text, room);
        let role = if self.done {
            paint.look.hint
        } else {
            EngineColor::Text
        };
        buf.print_fg(x, rect.y, &shown, color(role));
    }
}

/// A key and what it does here: "`E` Open the door". It names the key the
/// player has for the action, or the button on a controller, as a key cap
/// where the game draws them ([`GameData::key_caps`]).
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Prompt<A> {
    /// The action.
    pub action: A,
    /// What it does here.
    pub text: Label,
}

impl<A: ActionSet> Prompt<A> {
    /// The prompt that `action` does `text`.
    pub fn new(action: A, text: Label) -> Self {
        Self { action, text }
    }

    /// What it shows, for the keys and the language of `ctx`'s player.
    pub fn view<G: GameData<Action = A>>(&self, ctx: &Ctx<G>) -> PromptView {
        PromptView {
            action: self.action.name(),
            key: key_name(ctx.help_keys(), self.action),
            text: ctx.label(&self.text),
        }
    }
}

/// What a [`Prompt`] shows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub struct PromptView {
    /// The action's name in the keymap.
    pub action: &'static str,
    /// The player's key or button for it.
    pub key: String,
    /// What it does here, in the player's language.
    pub text: String,
}

impl PromptView {
    /// The key as a skin draws it, and a space.
    fn cap<G: GameData>(&self, ctx: &Ctx<G>) -> StyledText {
        let mut cap = key_styled(ctx.help_keys(), &self.key);
        cap.push_plain(" ");
        cap
    }

    pub(super) fn cells<G: GameData>(&self, ctx: &Ctx<G>) -> Size {
        let cap = self.cap(ctx).width(&ctx.frame_widths());
        let size = line_size(ctx, None, &self.text);
        Size {
            w: size.w.saturating_add(i32::try_from(cap).unwrap_or(0)),
            ..size
        }
    }

    pub(super) fn draw<G: GameData>(&self, paint: &PaintCtx<'_, G>, buf: &mut GlyphBuffer) {
        let (rect, palette) = (paint.rect, &paint.ctx.palette);
        let bg = strip(paint.ctx, buf, rect);
        let fg = palette.engine(EngineColor::Text);
        let cap = self.cap(paint.ctx);
        buf.print_styled(rect.x + 1, rect.y, &cap, palette.text_colors_on(fg, bg));
        let cap = i32::try_from(cap.width(buf.widths())).unwrap_or(0);
        let x = rect.x + 1 + cap;
        let room = usize::try_from(rect.x + rect.w - x).unwrap_or(0);
        let shown = buf.cut_text((x, rect.y), &self.text, room);
        buf.print_fg(x, rect.y, &shown, fg);
        // The last cell is free, also after a text that was cut.
        let end = rect.x + rect.w - 1;
        if x + buf.text_cells(&shown) < end {
            buf.set(end, rect.y, Cell::new(' ', bg, bg));
        }
    }
}
