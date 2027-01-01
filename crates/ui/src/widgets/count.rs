//! A how-many question over the screen: a line of text and a number from 1
//! to a most that up and down change ("Sell how many turnips?"), taken by
//! Confirm or backed out of by Cancel.
//!
//! The screen holds a [`Count`] while the question is open and hands it
//! each action ([`Count::handle`]) and the frame's pointer
//! ([`Count::point`]). What the question shows is [`Count::view`], plain
//! data, and [`glyph::paint_in`] draws that view in a box over whatever is
//! under it. A survival game's "Drop how many arrows?" and a crafting
//! bench's "Make how many?" are the same widget. The number never wraps
//! round, and it starts at 1 ([`Count::at`] starts it elsewhere).
//!
//! The pointer answers it alone: a press on an arrow steps once and a
//! held one repeats, a notch of the wheel over the box steps, a click on
//! Done takes the number, and one on Cancel or outside the box backs out.
//! Done and Cancel are shown where the target has a pointer or touch.

mod contract;
pub mod glyph;
pub mod view;

use crate::prelude::*;
use crate::text::ToArg;
pub use view::CountView;

use shuyi_assets::keymap::{ActionSet, UiAction};

use crate::audio::{AudioQueue, MenuSound};
use crate::ctx::{Ctx, GameData};
use crate::frame::hit::{Hit, WidgetKey};
use crate::input::help_keys::HelpKeys;
use crate::input::pointer::PointerInput;

/// The text key of the Done mark.
pub(crate) const DONE_KEY: &str = "count.done";
/// The text key of the Cancel mark.
pub(crate) const CANCEL_KEY: &str = "count.cancel";

/// The item of the up arrow's hit area.
const UP: u32 = 0;
/// The item of the down arrow's.
const DOWN: u32 = 1;
/// The item of the Done mark's.
const DONE: u32 = 2;
/// The item of the Cancel mark's.
const CANCEL: u32 = 3;

/// What a [`Count`] answers, once.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CountEvent {
    /// Confirm, or a click on Done: the number to take.
    Chosen(usize),
    /// Cancel, a click on its mark, or a click outside the box.
    Cancelled,
}

/// A question and a number from 1 to a most.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Count {
    /// The text key of the question.
    key: &'static str,
    /// The number now, in `1..=max`.
    value: usize,
    /// The most it takes, at least 1.
    max: usize,
    /// The key its skin records its hit areas under.
    widget: WidgetKey,
}

impl Count {
    /// What it reacts to ([`handle`](Self::handle)), for the screen that
    /// shows it to declare
    /// ([`Screen::actions`](crate::screen::Screen::actions)).
    pub const ACTIONS: &[UiAction] = crate::input::NAVIGATION;

    /// The item of the hit area covering the whole frame under the
    /// question's widget key: a click on it is a click outside the box.
    pub const OUTSIDE: u32 = Hit::OUTSIDE;

    /// The question of the text key `key`, from 1 to `max`, at 1. A `max`
    /// of 0 counts as 1.
    pub fn new(key: &'static str, max: usize) -> Self {
        Self {
            key,
            value: 1,
            max: max.max(1),
            widget: WidgetKey::default(),
        }
    }

    /// The same question at `n`, clamped to `1..=max`.
    #[must_use]
    pub fn at(mut self, n: usize) -> Self {
        self.value = n.clamp(1, self.max);
        self
    }

    /// The same question with the widget key `widget` (0 by default): its
    /// skin records its hit areas under it, so a screen tells the
    /// pointer's hits on it from those on its rows.
    #[must_use]
    pub fn keyed(mut self, widget: WidgetKey) -> Self {
        self.widget = widget;
        self
    }

    /// Its widget key ([`keyed`](Self::keyed)).
    pub fn widget(&self) -> WidgetKey {
        self.widget
    }

    /// The text key of the question; also what names it.
    pub fn key(&self) -> &'static str {
        self.key
    }

    /// The number now.
    pub fn value(&self) -> usize {
        self.value
    }

    /// The most it takes.
    pub fn max(&self) -> usize {
        self.max
    }

    /// An action while the question is open. Up adds 1 and Down takes 1,
    /// with the menu's move sound on `audio` when the number changed; at an
    /// end nothing happens. Confirm gives [`CountEvent::Chosen`] and Cancel
    /// [`CountEvent::Cancelled`], whose sounds are the screen's to play:
    /// what it does may still be refused. Anything else gives nothing.
    pub fn handle<A: ActionSet, V>(
        &mut self,
        action: A,
        audio: &mut AudioQueue<V>,
    ) -> Option<CountEvent> {
        match action.ui()? {
            UiAction::Up => self.step(1, audio),
            UiAction::Down => self.step(-1, audio),
            UiAction::Confirm => return Some(CountEvent::Chosen(self.value)),
            UiAction::Cancel => return Some(CountEvent::Cancelled),
            _ => {}
        }
        None
    }

    /// Takes this frame's pointer ([`FrameInput::pointer`]), beside the
    /// actions ([`handle`](Self::handle)). A press on an arrow steps once,
    /// and each repeat of a held one once more; a notch of the wheel over
    /// the box steps once, away from the player adding. Both play the
    /// move sound as the keys do. A click on Done gives
    /// [`CountEvent::Chosen`]; one on Cancel, or outside the box
    /// ([`OUTSIDE`](Self::OUTSIDE)), [`CountEvent::Cancelled`]. A hit area
    /// is this question's when it has its key ([`keyed`](Self::keyed)).
    ///
    /// [`FrameInput::pointer`]: crate::input::FrameInput::pointer
    pub fn point<V>(
        &mut self,
        pointer: Option<&PointerInput>,
        audio: &mut AudioQueue<V>,
    ) -> Option<CountEvent> {
        let pointer = pointer?;
        match self.mine(pointer.clicked).map(|hit| hit.item) {
            Some(DONE) => return Some(CountEvent::Chosen(self.value)),
            Some(CANCEL | Self::OUTSIDE) => return Some(CountEvent::Cancelled),
            _ => {}
        }
        let over = self.mine(pointer.over)?.item;
        if over == Self::OUTSIDE {
            return None;
        }
        // A click on an arrow is its press: stepping on it too would count
        // one too many.
        let presses = isize::from(pointer.pressed) + isize::from(pointer.repeats);
        let arrow = match over {
            UP => presses,
            DOWN => -presses,
            _ => 0,
        };
        let wheel = isize::try_from(pointer.wheel).unwrap_or(0);
        self.step(arrow.saturating_add(wheel), audio);
        None
    }

    /// `hit`, if it is one of this question's.
    fn mine(&self, hit: Option<Hit>) -> Option<Hit> {
        hit.filter(|hit| hit.widget == self.widget)
    }

    /// Moves the number `by`, stopping at the ends, with the move sound
    /// when it changed.
    fn step<V>(&mut self, by: isize, audio: &mut AudioQueue<V>) {
        let value = self.value.saturating_add_signed(by).clamp(1, self.max);
        if value != self.value {
            self.value = value;
            audio.menu(MenuSound::Move);
        }
    }

    /// The question as it is now, as plain data for a skin to paint
    /// ([`glyph::paint_in`]), in the player's language naming the active
    /// keys. It has the Done and Cancel marks where the target has a
    /// pointer or touch.
    pub fn view<G: GameData>(&self, ctx: &Ctx<G>) -> CountView {
        self.view_with_keys(ctx, ctx.help_keys(), &[])
    }

    /// [`view`](Self::view), naming the keys `keys` has rather than the
    /// active ones, and filling the question's placeholders from `args`
    /// ([`Ctx::text_with_keys`]).
    pub fn view_with_keys<G: GameData>(
        &self,
        ctx: &Ctx<G>,
        keys: HelpKeys<'_, G::Action>,
        args: &[(&str, &dyn ToArg)],
    ) -> CountView {
        let mut view = CountView::new(ctx.text_with_keys(self.key, keys, args), self.max);
        view.value = self.value;
        if ctx.platform.pointer || ctx.platform.touch {
            view.marks = Some([DONE_KEY, CANCEL_KEY].map(|key| ctx.text(key).to_owned()));
        }
        view.widget = self.widget;
        view
    }
}

#[cfg(test)]
mod tests;
