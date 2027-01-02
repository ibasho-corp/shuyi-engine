//! The Key bindings screen: every action of the game's rows
//! ([`KeyRow`]) with its [`SLOTS`] key slots for the layout in use, or, on
//! its controller [`Side`], its [`SLOTS`] button slots. A row at the top switches between
//! the two. Confirm on a slot captures the next key or button pressed into
//! it; one taken from another slot moves; leaving is blocked while a
//! required action has no key or no button; Restore defaults asks first.
//! A bare Shift, Ctrl or Alt goes in the slot when it is let go with no
//! key or modifier down after it; a key after it is captured instead
//! (ADR-0217).
//!
//! The screen edits a copy of the layout's [`LayoutBindings`] and of the
//! [`PadBindings`] and hands them to [`Ctx`] when it closes, so it is steered
//! with the keys and buttons the player had when they opened it: moving
//! every cursor key elsewhere can't trap them here.
//!
//! No controller button is fixed, so the screen works with only a
//! controller: a button goes in the slot when it is let go, holding any
//! button backs out of a capture, and when the controller was used last
//! Confirm on a slot offers [`CHOICES`] (change it or clear it). A second
//! button pressed while the first is held makes the slot a button chord
//! of the two. A button of the capture still held
//! when it ends does nothing when let go: on a pad whose buttons act when
//! let go (the Playdate's B), it would otherwise back out of the screen.
//!
//! On a platform with no keyboard ([`Keyboard::Absent`], the Playdate) the
//! screen shows the controller side alone: no switch, and leaving asks
//! only that every required action has a button.
//!
//! In a game that takes no controller ([`GameData::takes_controller`]),
//! on a platform with a keyboard, the screen shows the keys alone
//! ([`Ctx::shows_controller`], ADR-0246): no switch and no button slots,
//! and leaving asks only that every required action has a key. The
//! controller's saved buttons stay as they were.
//!
//! In a game played with the pointer alone
//! ([`GameData::is_pointer_only`], ADR-0332) no action needs a key: leaving
//! is never blocked, and [`KeyBindingsScreen::all`] lists every action as
//! optional. It takes no controller either.
//!
//! Capture is the one place that reads raw key presses
//! ([`FrameInput::pressed_chords`]), the keys let go
//! ([`FrameInput::released_keys`]) and raw button presses
//! ([`FrameInput::pressed_buttons`]); which keys back out or clear a slot is
//! asked of `input` ([`is_capture_abort`], [`is_clear_slot`]), and a
//! button's name of [`PadKind::button_name`], never named here.
//!
//! **The look is a skin.** This module decides what the screen
//! shows and does, and says it as plain data: a [`KeyBindingsView`]
//! ([`KeyBindingsScreen::view`]). [`glyph::paint`] draws that view as
//! glyphs, unless the game gives another painter
//! ([`KeyBindingsScreen::painted_by`]). Tests of what happened read the
//! view; only the painters' tests read cells.
//!
//! **The pointer** works beside the keys (ADR-0134): hover moves the focus
//! to a slot, to Restore defaults or to the switch; a click on an empty
//! slot or on Restore defaults does what Confirm does there, one on a
//! filled slot opens the [`CHOICES`], so it can be cleared, one on a side
//! of the switch shows that side, and one on the Back mark leaves, as
//! Cancel does. With the [`CHOICES`] open, hover moves their focus and a
//! click takes a line. The "restore the defaults?" question takes the
//! pointer alone ([`Ask::point`]). A click outside either does what Cancel
//! does, and while a slot waits for a key or a button a click anywhere
//! backs out. [`glyph::paint`] records the hit areas (its module says
//! which, and under which key), and a game's own painter records the same.

pub mod glyph;
pub mod view;

use crate::prelude::*;
use crate::text::StyledText;
use crate::text::ToArg;
pub use view::{
    ChoicesView, GroupView, KeyBindingsView, RestoreView, RowView, SlotView, SwitchView,
};

use alloc::borrow::Cow;
use core::fmt;

use shuyi_core::Dir;

use crate::widgets::grid_cursor::{GoalColumn, GridCursor};
use shuyi_assets::keymap::{ActionSet, Button, ButtonChord, Chord, Key, Layout, SLOTS, UiAction};

use super::{BackMark, clicked_outside, layout_picker};
use crate::audio::MenuSound;
use crate::ctx::{CHORD_JOIN_TEXT, Ctx, GameData, Keyboard};
use crate::frame::glyph_buffer::GlyphBuffer;
use crate::frame::hit::{Hit, WidgetKey, grid_cell};
use crate::input::bindings::{LayoutBindings, PadBindings, keys_required};
use crate::input::fixed::{
    capture_abort_key_name, clear_slot_key_name, is_capture_abort, is_clear_slot,
};
use crate::input::help_keys::{HelpKeys, SEPARATOR};
use crate::input::keymap::Keymap;
use crate::input::pad::PadKind;
use crate::input::pointer::PointerInput;
use crate::input::state::Device;
use crate::screen::{FrameInput, Screen, Transition};
use crate::widgets::{Ask, AskView};

/// What a row of the Key bindings screen sits under.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum RowGroup {
    /// The actions that must keep a key (or a button), under the screen's
    /// own heading for them.
    Required,
    /// The other actions of the main key group.
    Optional,
    /// A key group of its own, whose keys may overlap the rest's,
    /// under the heading with this text key.
    Shared(&'static str),
}

/// One row of the Key bindings screen, as the game gives it: the action,
/// the text key of its player-facing label (`Unit info`) and what it sits
/// under. Rows of one group come together, in the order the screen lists
/// them.
pub type KeyRow<A> = (A, &'static str, RowGroup);

/// Which bindings the screen shows and edits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    /// The keys of the layout in use.
    Keyboard,
    /// The controller's buttons (one setup for both layouts).
    Controller,
}

impl Side {
    /// The text key of what a slot on this side shows while it waits.
    fn prompt(self) -> &'static str {
        match self {
            Self::Keyboard => CAPTURE_PROMPT,
            Self::Controller => CAPTURE_BUTTON_PROMPT,
        }
    }
}

/// The text key of what a slot shows while it waits for a key.
pub const CAPTURE_PROMPT: &str = "key_bindings.press_a_key";

/// The text key of what a slot shows while it waits for a controller
/// button.
pub const CAPTURE_BUTTON_PROMPT: &str = "key_bindings.press_a_button";

/// Text key of the screen's title.
pub const TITLE: &str = "key_bindings.title";
/// Text key of the switch row's name for the keyboard side, which the
/// layout's name follows.
pub const KEYBOARD_SIDE: &str = "key_bindings.keyboard";
/// Text key of the switch row's name for the controller side.
pub const CONTROLLER_SIDE: &str = "key_bindings.controller";
/// Text key of the heading over the required actions, on the keyboard
/// side.
pub const REQUIRED_HEADING: &str = "key_bindings.must_have_key";
/// Text key of the heading over the required actions, on the controller
/// side.
pub const REQUIRED_BUTTON_HEADING: &str = "key_bindings.must_have_button";
/// Text key of the heading over the optional actions.
pub const OPTIONAL_HEADING: &str = "key_bindings.optional";
/// Text key of the row under the actions that puts the shown side's
/// defaults back.
pub const RESTORE_DEFAULTS: &str = "key_bindings.restore_defaults";
/// Text key of the help while a slot waits for a key.
pub const CAPTURE_HELP: &str = "key_bindings.capture_help";
/// Text key of the help for backing out of a capture with only a
/// controller.
pub const HOLD_TO_CANCEL: &str = "key_bindings.hold_to_cancel";
/// Text keys of what Confirm on a slot offers when the controller was used
/// last: put another key or button in it, or empty it.
pub const CHOICES: [&str; 2] = ["key_bindings.change", "key_bindings.clear"];
/// The widget key of the [`CHOICES`]' hit areas: another than the table's
/// (the default one).
pub const CHOICES_WIDGET: WidgetKey = WidgetKey(1);
/// The widget key of the "restore the defaults?" question.
pub const RESTORE_WIDGET: WidgetKey = WidgetKey(2);
/// Text key of what shows when the key pressed for a slot is reserved.
pub const RESERVED_MESSAGE: &str = "key_bindings.reserved";
/// How long the row that just lost its key to another slot stays
/// highlighted, in seconds (*tunable*).
pub const MOVED_FLASH_SECS: f32 = 1.5;
/// How long a controller button is held to back out of a capture, in
/// seconds (*tunable*). Let go sooner, it goes in the slot.
pub const HOLD_TO_CANCEL_SECS: f32 = 1.0;

/// What paints the screen's view: [`glyph::paint`], or the game's own
/// ([`KeyBindingsScreen::painted_by`]).
pub type Paint<G> = fn(&Ctx<G>, &KeyBindingsView<<G as GameData>::Action>, &mut GlyphBuffer);

/// The controller buttons being pressed for a slot: the first to go down,
/// for how many seconds it has been held, and the second, if one went down
/// while it was held (a chord).
#[derive(Debug, Clone, Copy, PartialEq)]
struct Held {
    first: Button,
    secs: f32,
    second: Option<Button>,
}

impl Held {
    /// What the buttons make: the first alone, or the chord of the two.
    fn chord(self) -> Option<ButtonChord> {
        match self.second {
            Some(second) => ButtonChord::pair(self.first, second),
            None => Some(ButtonChord::single(self.first)),
        }
    }

    /// Whether `button` is one of them.
    fn has(self, button: Button) -> bool {
        self.first == button || self.second == Some(button)
    }
}

/// Whether `action` is one the game takes for a move (up, down, left,
/// right): what moves the focus.
fn is_cursor<A: ActionSet>(action: A) -> bool {
    matches!(
        action.ui(),
        Some(UiAction::Up | UiAction::Down | UiAction::Left | UiAction::Right)
    )
}

/// The player-facing name of `action` (its row's label) in `ctx`'s
/// language; its keymap name for an action not on the screen (Debug).
pub fn label<'a, G: GameData>(
    ctx: &'a Ctx<G>,
    rows: &[KeyRow<G::Action>],
    action: G::Action,
) -> &'a str {
    rows.iter()
        .find(|&&(a, ..)| a == action)
        .map_or(action.name(), |&(_, key, _)| ctx.text(key))
}

/// The blocked-leave message for `action` on `side` (`Give Cancel a key
/// first`, `Give Cancel a button first`).
pub fn blocked_message<G: GameData>(
    ctx: &Ctx<G>,
    rows: &[KeyRow<G::Action>],
    side: Side,
    action: G::Action,
) -> String {
    let key = match side {
        Side::Keyboard => "key_bindings.blocked_key",
        Side::Controller => "key_bindings.blocked_button",
    };
    ctx.text_with(key, &[("action", &label(ctx, rows, action))])
}

/// The rows of [`KeyBindingsScreen::all`]: every action of `A` the player
/// can rebind that has a [label](ActionSet::label_key), those that must
/// keep a key first ([`keys_required`]: none if the game is `pointer_only`),
/// each group in [`ALL`](ActionSet::ALL)'s order.
fn all_rows<A: ActionSet>(pointer_only: bool) -> Vec<KeyRow<A>> {
    let labelled = || {
        A::ALL
            .iter()
            .filter(|a| a.is_rebindable())
            .filter_map(|&a| Some((a, a.label_key()?)))
    };
    let required = labelled()
        .filter(|&(a, _)| keys_required(a, pointer_only))
        .map(|(a, label)| (a, label, RowGroup::Required));
    let optional = labelled()
        .filter(|&(a, _)| !keys_required(a, pointer_only))
        .map(|(a, label)| (a, label, RowGroup::Optional));
    required.chain(optional).collect()
}

/// The Key bindings screen for one layout and the controller. Cancel saves
/// and closes it, unless a required action has no key or no button.
pub struct KeyBindingsScreen<G: GameData> {
    /// The game's rows, in the order the screen lists them: the game's
    /// own table ([`new`](Self::new)) or built from its actions
    /// ([`all`](Self::all)).
    rows: Cow<'static, [KeyRow<G::Action>]>,
    /// What paints the view.
    paint: Paint<G>,
    /// Whether the platform has a keyboard: without one only the
    /// controller side is shown.
    keyboard: Keyboard,
    /// Whether the controller side is shown at all
    /// ([`Ctx::shows_controller`]): not in a game that takes no
    /// controller, where only the keys are.
    controller: bool,
    /// The layout being edited.
    layout: Layout,
    /// The keymap the screen was opened with: what steers it (`Game` keeps
    /// using it until the edits are saved on leaving) and what its help
    /// text names.
    opened_with: Keymap<G::Action>,
    /// Which bindings are shown.
    side: Side,
    /// The edited copy of the layout's keys, saved on leaving.
    bindings: LayoutBindings<G::Action>,
    /// The edited copy of the controller's buttons, saved on leaving.
    pad: PadBindings<G::Action>,
    /// The focus: a row per entry of `rows`, [`SLOTS`] wide, then Restore
    /// defaults ([`restore_row`](Self::restore_row)) and the switch
    /// ([`switch_row`](Self::switch_row)), a cell each. The column chosen
    /// is kept while on a row without slots.
    cursor: GridCursor,
    /// Whether the focused slot is waiting for a key or button.
    capturing: bool,
    /// The controller buttons held since they went down during a capture.
    held: Option<Held>,
    /// Buttons of a capture that ended while they were held: the screen
    /// does nothing until they are let go.
    releasing: Vec<Button>,
    /// The focused line of [`CHOICES`], while they are open.
    choice: Option<usize>,
    /// The message under the panel, if any.
    message: Option<String>,
    /// The action that just lost a key to another slot, and the seconds its
    /// row stays highlighted.
    moved: Option<(G::Action, f32)>,
    /// The "restore the defaults?" question, while it is open.
    restoring: Option<Ask<bool>>,
    /// The Back mark.
    back: BackMark,
    /// Set when a capture ends with a cursor key or button held: cursor
    /// moves are ignored until none is, because the one just pressed for
    /// the slot (or held to back out) may be one under the opened-with
    /// keymap, still down and repeating.
    await_release: bool,
    /// A modifier that went down while capturing with no key or modifier
    /// down after it: let go so, it goes in the slot (ADR-0217).
    modifier: Option<Chord>,
}

impl<G: GameData> fmt::Debug for KeyBindingsScreen<G> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // check-text: not player text, the type name for Debug
        f.debug_struct("KeyBindingsScreen")
            .field("layout", &self.layout)
            .field("side", &self.side)
            .field("cursor", &self.cursor)
            .field("capturing", &self.capturing)
            .field("choice", &self.choice)
            .field("restoring", &self.restoring.as_ref().map(Ask::key))
            .finish_non_exhaustive()
    }
}

impl<G: GameData> Clone for KeyBindingsScreen<G> {
    fn clone(&self) -> Self {
        Self {
            rows: self.rows.clone(),
            paint: self.paint,
            keyboard: self.keyboard,
            controller: self.controller,
            layout: self.layout,
            opened_with: self.opened_with.clone(),
            side: self.side,
            bindings: self.bindings.clone(),
            pad: self.pad.clone(),
            cursor: self.cursor.clone(),
            capturing: self.capturing,
            held: self.held,
            releasing: self.releasing.clone(),
            choice: self.choice,
            message: self.message.clone(),
            moved: self.moved,
            restoring: self.restoring.clone(),
            await_release: self.await_release,
            modifier: self.modifier,
            back: self.back,
        }
    }
}

impl<G: GameData> KeyBindingsScreen<G> {
    /// Name reported by [`Screen::name`].
    pub const NAME: &str = "key_bindings";

    /// The screen listing `rows`, for the layout in use (the keymap file's
    /// first if none is chosen yet), focused on the first action's first
    /// slot, showing the side the player pressed last: the controller's
    /// buttons after a button press, else the keys. With no keyboard
    /// ([`Keyboard::Absent`]) it shows the controller's alone, and in a
    /// game that takes no controller the keys alone
    /// ([`Ctx::shows_controller`]).
    pub fn new(ctx: &Ctx<G>, rows: &'static [KeyRow<G::Action>]) -> Self {
        Self::listing(ctx, Cow::Borrowed(rows))
    }

    /// The screen listing every action the player can rebind that has a
    /// [label](ActionSet::label_key): those that must keep a key under
    /// [`RowGroup::Required`], then the others under
    /// [`RowGroup::Optional`], each in [`ALL`](ActionSet::ALL)'s order (all
    /// optional in a game played with the pointer alone). The rows are built once, here, and kept in the screen. A set made with
    /// `shuyi::action_set!` labels every action; one that shares keys
    /// ([`RowGroup::Shared`]) gives its rows to [`new`](Self::new).
    pub fn all(ctx: &Ctx<G>) -> Self {
        Self::listing(ctx, Cow::Owned(all_rows(ctx.game.is_pointer_only())))
    }

    /// The screen listing `rows`, as [`new`](Self::new) says.
    fn listing(ctx: &Ctx<G>, rows: Cow<'static, [KeyRow<G::Action>]>) -> Self {
        // The loader refuses a keymap without layouts.
        let layout = ctx.shown_layout().unwrap_or(Layout::named("none"));
        let controller = ctx.shows_controller();
        let side = match ctx.device {
            _ if ctx.platform.keyboard == Keyboard::Absent => Side::Controller,
            _ if !controller => Side::Keyboard,
            Device::Keyboard => Side::Keyboard,
            Device::Pad(_) => Side::Controller,
        };
        let mut screen = Self {
            rows,
            paint: glyph::paint,
            keyboard: ctx.platform.keyboard,
            controller,
            layout,
            opened_with: ctx.keymap.clone(),
            side,
            bindings: ctx.layout_bindings(layout),
            pad: ctx.pad_bindings(),
            cursor: GridCursor::default(),
            capturing: false,
            held: None,
            releasing: Vec::new(),
            choice: None,
            message: None,
            moved: None,
            restoring: None,
            back: BackMark::default(),
            await_release: false,
            modifier: None,
        };
        // One cell each under the actions: Restore defaults, and the
        // switch where there is one.
        let under = 1 + usize::from(screen.has_switch());
        let mut widths = alloc::vec![SLOTS; screen.rows.len()];
        widths.resize(screen.rows.len() + under, 1);
        screen.cursor = GridCursor::new(widths).goal_column(GoalColumn::Keep);
        screen
    }

    /// The same screen with its view painted by `paint` instead of
    /// [`glyph::paint`]: a game's look for a device of its own.
    #[must_use]
    pub fn painted_by(mut self, paint: Paint<G>) -> Self {
        self.paint = paint;
        self
    }

    /// Whether only the controller side is shown: the platform has no
    /// keyboard, so there is no switch.
    pub fn is_controller_only(&self) -> bool {
        self.keyboard == Keyboard::Absent
    }

    /// Whether only the keys are shown: the game takes no controller
    /// ([`Ctx::shows_controller`]), so there is no switch and no button
    /// slot, and leaving asks for keys only.
    pub fn is_keyboard_only(&self) -> bool {
        !self.controller
    }

    /// Whether the screen has both sides, and so the row that switches
    /// between them.
    fn has_switch(&self) -> bool {
        !self.is_controller_only() && !self.is_keyboard_only()
    }

    /// The same screen editing `bindings` instead of the saved ones.
    #[must_use]
    pub fn with_bindings(mut self, bindings: LayoutBindings<G::Action>) -> Self {
        self.bindings = bindings;
        self
    }

    /// The edited keys (saved when the screen closes).
    pub fn bindings(&self) -> &LayoutBindings<G::Action> {
        &self.bindings
    }

    /// The edited controller buttons (saved when the screen closes).
    pub fn pad_bindings(&self) -> &PadBindings<G::Action> {
        &self.pad
    }

    /// Which bindings are shown.
    pub fn side(&self) -> Side {
        self.side
    }

    /// The focused action and slot; `None` on Restore defaults and on the
    /// keyboard / controller switch.
    pub fn focus(&self) -> Option<(G::Action, usize)> {
        let (row, slot) = self.cursor.focus();
        self.rows.get(row).map(|&(action, ..)| (action, slot))
    }

    /// Whether the focus is on the keyboard / controller switch.
    pub fn is_on_switch(&self) -> bool {
        self.has_switch() && self.cursor.focus().0 == self.switch_row()
    }

    /// The cursor's row of Restore defaults, the row after the actions.
    fn restore_row(&self) -> usize {
        self.rows.len()
    }

    /// The cursor's row of the keyboard / controller switch: above the
    /// first action, so one up from it and one down from Restore defaults.
    fn switch_row(&self) -> usize {
        self.rows.len() + 1
    }

    /// Whether the focused slot is waiting for a key or button.
    pub fn is_capturing(&self) -> bool {
        self.capturing
    }

    /// The focused line of [`CHOICES`], while they are open.
    pub fn choice(&self) -> Option<usize> {
        self.choice
    }

    /// Whether the screen is asking before it restores the defaults.
    pub fn is_asking_restore(&self) -> bool {
        self.restoring.is_some()
    }

    /// The question asked before restoring the shown side's defaults.
    pub fn restore_question(&self, ctx: &Ctx<G>) -> String {
        Self::restore_view(ctx, &self.restore_ask(), self.layout, ctx.help_keys()).text
    }

    /// The question asked before restoring the shown side's defaults, as
    /// it opens: yes on Confirm, no on Cancel.
    fn restore_ask(&self) -> Ask<bool> {
        let key = match self.side {
            Side::Keyboard => "key_bindings.restore_keys",
            Side::Controller => "key_bindings.restore_buttons",
        };
        Ask::yes_no(key, "key_bindings.restore_answers").keyed(RESTORE_WIDGET)
    }

    /// `ask`'s view, the keyboard's question naming `layout` and its
    /// answers' keys those of `keys`.
    fn restore_view(
        ctx: &Ctx<G>,
        ask: &Ask<bool>,
        layout: Layout,
        keys: HelpKeys<'_, G::Action>,
    ) -> AskView<bool> {
        let layout = layout_picker::label(ctx, layout);
        ask.view_with_keys(ctx, keys, &[("layout", &layout)])
    }

    /// The message under the panel, if any.
    pub fn message(&self) -> Option<&str> {
        self.message.as_deref()
    }

    /// The names in `action`'s slots on the shown side; buttons as the
    /// controller used last names them (an Xbox pad's names until one is
    /// used).
    fn slot_names(&self, ctx: &Ctx<G>, action: G::Action) -> [Option<String>; SLOTS] {
        match self.side {
            Side::Keyboard => self
                .bindings
                .slots(action)
                .map(|c| c.map(|c| c.to_string())),
            Side::Controller => {
                let kind = match ctx.device {
                    Device::Pad(kind) => kind,
                    Device::Keyboard => PadKind::default(),
                };
                let join = ctx.text(CHORD_JOIN_TEXT);
                let name = |b| kind.chord_name(b, join);
                self.pad.slots(action).map(|b| b.map(name))
            }
        }
    }

    /// Whether `action` has nothing in any slot on the shown side.
    fn is_unmapped(&self, action: G::Action) -> bool {
        match self.side {
            Side::Keyboard => self.bindings.is_unmapped(action),
            Side::Controller => self.pad.is_unmapped(action),
        }
    }

    /// A required action the player can rebind that has nothing on
    /// `side`: the first such row of the screen, else the first such
    /// action of the set that has no row (one [`all`](Self::all) leaves
    /// out for its missing label, or a game's table leaves out), so no
    /// required action is ever saved with nothing. None in a game played
    /// with the pointer alone ([`keys_required`]).
    fn first_unmapped(&self, ctx: &Ctx<G>, side: Side) -> Option<G::Action> {
        let mut unmapped = match side {
            Side::Keyboard => self.bindings.unmapped_required(),
            Side::Controller => self.pad.unmapped_required(),
        };
        unmapped.retain(|&action| keys_required(action, ctx.game.is_pointer_only()));
        let mut rows = self.rows.iter().map(|&(action, ..)| action);
        rows.find(|action| unmapped.contains(action))
            .or_else(|| unmapped.into_iter().find(|a| a.is_rebindable()))
    }

    /// Counts the moved-row highlight down by `dt` seconds (a frame's:
    /// finite and at least 0).
    fn tick(&mut self, dt: f32) {
        if let Some((_, left)) = &mut self.moved {
            *left -= dt;
            if *left <= 0.0 {
                self.moved = None;
            }
        }
    }

    /// Moves the focus one row up or down, wrapping: the actions, Restore
    /// defaults, the switch (unless there is none), and the first action
    /// again.
    fn move_row(&mut self, ctx: &mut Ctx<G>, down: bool) {
        let dir = if down { Dir::Down } else { Dir::Up };
        self.cursor.step(dir, true, |_, _| true);
        self.message = None;
        ctx.audio.menu(MenuSound::Move);
    }

    /// Left or right: on the switch, shows the keyboard (left) or the
    /// controller (right); on a slot, moves the focus one slot, stopping at
    /// the ends. Does nothing on Restore defaults.
    fn move_across(&mut self, ctx: &mut Ctx<G>, right: bool) {
        if self.is_on_switch() {
            let side = if right {
                Side::Controller
            } else {
                Side::Keyboard
            };
            self.show(ctx, side);
            return;
        }
        let dir = if right { Dir::Right } else { Dir::Left };
        if self.cursor.step(dir, false, |_, _| true) {
            self.message = None;
            ctx.audio.menu(MenuSound::Move);
        }
    }

    /// Shows `side`, if it isn't shown already.
    fn show(&mut self, ctx: &mut Ctx<G>, side: Side) {
        if side != self.side {
            self.side = side;
            self.message = None;
            self.moved = None;
            ctx.audio.menu(MenuSound::Move);
        }
    }

    /// Whether the focused slot holds a key or a button.
    fn is_slot_filled(&self, ctx: &Ctx<G>) -> bool {
        self.focus()
            .is_some_and(|(action, slot)| self.slot_names(ctx, action)[slot].is_some())
    }

    /// Confirm: on a slot, starts capturing (after the controller was used,
    /// or with a click on a filled slot (`clicked`), opens the [`CHOICES`]
    /// instead); on Restore defaults, asks whether to restore; on the
    /// switch, shows the other side.
    fn confirm(&mut self, ctx: &mut Ctx<G>, clicked: bool) {
        self.message = None;
        if self.is_on_switch() {
            let other = match self.side {
                Side::Keyboard => Side::Controller,
                Side::Controller => Side::Keyboard,
            };
            self.show(ctx, other);
            return;
        }
        if self.focus().is_none() {
            self.restoring = Some(self.restore_ask());
        } else if matches!(ctx.device, Device::Pad(_)) || clicked && self.is_slot_filled(ctx) {
            self.choice = Some(0);
        } else {
            self.capturing = true;
        }
        ctx.audio.menu(MenuSound::Select);
    }

    /// An action while the [`CHOICES`] are open: up and down move between
    /// them, Confirm takes the focused one (capture, or empty the slot) and
    /// Cancel closes them. Returns whether they closed.
    fn answer_choice(&mut self, ctx: &mut Ctx<G>, action: G::Action) -> bool {
        let Some(line) = self.choice else {
            return true;
        };
        match action.ui() {
            Some(UiAction::Up | UiAction::Down) => {
                self.choice = Some((line + 1) % CHOICES.len());
                ctx.audio.menu(MenuSound::Move);
                return false;
            }
            Some(UiAction::Confirm) => {
                self.take_choice(ctx, line);
                return true;
            }
            Some(UiAction::Cancel) => ctx.audio.menu(MenuSound::Cancel),
            _ => return false,
        }
        self.choice = None;
        true
    }

    /// Takes line `line` of the [`CHOICES`] (from Confirm or a click):
    /// captures, or empties the slot; either closes them.
    fn take_choice(&mut self, ctx: &mut Ctx<G>, line: usize) {
        self.choice = None;
        if line == 0 {
            self.capturing = true;
            ctx.audio.menu(MenuSound::Select);
        } else if !self.clear_slot(ctx) {
            ctx.audio.menu(MenuSound::Select);
        }
    }

    /// This frame's pointer while the [`CHOICES`] are open: hover moves
    /// their focus, a click takes a line, and one outside them does what
    /// Cancel does. Returns whether they closed.
    fn point_choices(&mut self, ctx: &mut Ctx<G>, pointer: Option<&PointerInput>) -> bool {
        let Some(pointer) = pointer else {
            return false;
        };
        let line = |hit: Option<Hit>| {
            let hit = hit.filter(|h| h.widget == CHOICES_WIDGET)?;
            let line = usize::try_from(hit.item()?).ok()?;
            (line < CHOICES.len()).then_some(line)
        };
        if let Some(line) = line(pointer.clicked) {
            self.take_choice(ctx, line);
            return true;
        }
        if clicked_outside(Some(pointer), CHOICES_WIDGET) {
            self.choice = None;
            ctx.audio.menu(MenuSound::Cancel);
            return true;
        }
        if pointer.moved
            && let Some(line) = line(pointer.over)
            && self.choice != Some(line)
        {
            self.choice = Some(line);
            ctx.audio.menu(MenuSound::Move);
        }
        false
    }

    /// This frame's pointer with nothing open on the table: hover moves the
    /// focus to a slot, to Restore defaults or to the switch; a click on a
    /// slot or on Restore defaults focuses it and does what Confirm does
    /// (on a filled slot, opens the [`CHOICES`]), one on a side of the
    /// switch focuses the switch and shows that side. Returns whether what
    /// it did ends the frame's input (a capture, the choices or the
    /// question opened).
    fn point(&mut self, ctx: &mut Ctx<G>, pointer: Option<&PointerInput>) -> bool {
        let Some(pointer) = pointer else {
            return false;
        };
        let (n, has_switch) = (self.rows.len(), self.has_switch());
        // A hit of the table: the row and the slot, or the switch's side.
        let target = |hit: Option<Hit>| {
            let hit = hit.filter(|h| h.widget == WidgetKey::default())?;
            let (row, col) = grid_cell(hit.item)?;
            let fits = match row {
                _ if row < n => col < SLOTS,
                _ if row == n => col == 0,
                _ if row == n + 1 => has_switch && col < 2,
                _ => false,
            };
            fits.then_some((row, col))
        };
        if let Some((row, col)) = target(pointer.clicked) {
            self.focus_hit(row, col);
            if row == self.switch_row() {
                let side = if col == 0 {
                    Side::Keyboard
                } else {
                    Side::Controller
                };
                self.show(ctx, side);
                return false;
            }
            self.confirm(ctx, true);
            return self.capturing || self.restoring.is_some() || self.choice.is_some();
        }
        if pointer.moved
            && let Some((row, col)) = target(pointer.over)
        {
            let before = self.cursor.focus();
            self.focus_hit(row, col);
            if self.cursor.focus() != before {
                self.message = None;
                ctx.audio.menu(MenuSound::Move);
            }
        }
        false
    }

    /// Puts the focus where the pointer hit the table: on the slot `col`
    /// of an action's `row`, else on the row, the chosen slot kept.
    fn focus_hit(&mut self, row: usize, col: usize) {
        if row < self.rows.len() {
            self.cursor.set_focus(row, col);
        } else {
            self.cursor.enter_row(row);
        }
    }

    /// An action while the restore question is open: Confirm restores the
    /// shown side's defaults, Cancel backs out; either closes the question
    /// (and returns `true`). Nothing else does anything.
    fn answer_restore(&mut self, ctx: &mut Ctx<G>, action: G::Action) -> bool {
        let Some(ask) = &mut self.restoring else {
            return true;
        };
        let Some(yes) = ask.handle(action, &mut ctx.audio) else {
            return false;
        };
        self.restore_with(ctx, yes);
        true
    }

    /// `yes` or no, answered to the restore question (by a key or the
    /// pointer), which closes.
    fn restore_with(&mut self, ctx: &mut Ctx<G>, yes: bool) {
        self.restoring = None;
        if !yes {
            ctx.audio.menu(MenuSound::Cancel);
            return;
        }
        let def = ctx.game.keymap_def();
        match self.side {
            Side::Keyboard => self.bindings = LayoutBindings::defaults(def, self.layout),
            Side::Controller => self.pad = PadBindings::defaults(def),
        }
        self.moved = None;
        ctx.audio.menu(MenuSound::Select);
    }

    /// Empties the focused slot on the shown side. Returns whether it held
    /// anything.
    fn clear_slot(&mut self, ctx: &mut Ctx<G>) -> bool {
        let Some((action, slot)) = self.focus() else {
            return false;
        };
        if self.slot_names(ctx, action)[slot].is_none() {
            return false;
        }
        match self.side {
            Side::Keyboard => self.bindings.clear(action, slot),
            Side::Controller => self.pad.clear(action, slot),
        }
        self.message = None;
        ctx.audio.menu(MenuSound::Select);
        true
    }

    /// Ends the capture with nothing changed.
    fn abort_capture(&mut self, ctx: &mut Ctx<G>) {
        self.end_capture();
        ctx.audio.menu(MenuSound::Cancel);
    }

    /// Ends the capture, clearing what belongs to it.
    fn end_capture(&mut self) {
        self.capturing = false;
        self.held = None;
        self.modifier = None;
        self.message = None;
    }

    /// The capture took something that was in slot `from`, if any: ends it
    /// and lights up the action that lost it.
    fn captured(&mut self, ctx: &mut Ctx<G>, from: Option<(G::Action, usize)>) {
        self.end_capture();
        self.moved = from.map(|(lost, _)| (lost, MOVED_FLASH_SECS));
        ctx.audio.menu(MenuSound::Select);
    }

    /// A key pressed while capturing. Returns whether capturing ended.
    fn capture(&mut self, ctx: &mut Ctx<G>, chord: Chord) -> bool {
        // A modifier goes down before the key it shifts: it waits, and
        // goes in the slot only when let go with nothing down after it
        // (`capture_modifier`). Any key after it drops it.
        self.modifier = chord.key.is_modifier().then_some(chord);
        if is_clear_slot(chord) || chord.key.is_modifier() {
            return false;
        }
        if is_capture_abort(chord) {
            self.abort_capture(ctx);
            return true;
        }
        self.take(ctx, chord)
    }

    /// The waiting modifier, let go this frame (`released`) with no key or
    /// modifier down after it, goes in the slot. Returns whether capturing
    /// ended.
    fn capture_modifier(&mut self, ctx: &mut Ctx<G>, released: &[Key]) -> bool {
        match self.modifier {
            // A modifier always goes down plain (ADR-0213 §3): the chord
            // pressed is the one to bind.
            Some(chord) if released.contains(&chord.key) => {
                self.modifier = None;
                self.take(ctx, chord)
            }
            _ => false,
        }
    }

    /// `chord` goes in the focused slot of the keyboard side. Returns
    /// whether capturing ended.
    fn take(&mut self, ctx: &mut Ctx<G>, chord: Chord) -> bool {
        let Some((action, slot)) = self.focus() else {
            self.end_capture();
            return true;
        };
        if self.side == Side::Controller {
            // A slot waiting for a button takes no key.
            return false;
        }
        let Ok(from) = self.bindings.bind(action, slot, chord) else {
            self.message = Some(ctx.text(RESERVED_MESSAGE).to_owned());
            ctx.audio.menu(MenuSound::Denied);
            return false;
        };
        self.captured(ctx, from);
        true
    }

    /// This frame's controller buttons while capturing: the first button
    /// to go down is watched, and a second that goes down while it is held.
    /// When either is let go, the first alone, or the chord of the two,
    /// goes in a slot that waits for a button. The first held alone for
    /// [`HOLD_TO_CANCEL_SECS`] backs out of the capture with nothing
    /// changed.
    fn capture_buttons(&mut self, ctx: &mut Ctx<G>, input: &FrameInput<G::Action>) {
        let fresh = self.held.is_none();
        let mut pressed = input.pressed_buttons().iter().copied();
        if fresh {
            self.held = pressed.next().map(|first| Held {
                first,
                secs: 0.0,
                second: None,
            });
        }
        let Some(mut held) = self.held else {
            return;
        };
        if held.second.is_none() {
            held.second = pressed.find(|&b| b != held.first);
        }
        let released = input.released_buttons();
        if released.iter().any(|&b| held.has(b)) {
            self.held = None;
            let still_down = [Some(held.first), held.second].into_iter().flatten();
            self.releasing = still_down.filter(|b| !released.contains(b)).collect();
            if let Some(chord) = held.chord() {
                self.tapped(ctx, chord);
            }
            return;
        }
        // The frame it went down in doesn't count.
        if !fresh {
            held.secs += input.dt();
        }
        self.held = Some(held);
        if held.second.is_none() && held.secs >= HOLD_TO_CANCEL_SECS {
            self.abort_capture(ctx);
            self.releasing = vec![held.first];
        }
    }

    /// `chord` (a button, or two) was pressed and let go while capturing:
    /// on the controller side it goes in the focused slot.
    fn tapped(&mut self, ctx: &mut Ctx<G>, chord: ButtonChord) {
        let (Side::Controller, Some((action, slot))) = (self.side, self.focus()) else {
            return;
        };
        // The focused action is rebindable and its slot exists.
        if let Ok(from) = self.pad.bind(action, slot, chord) {
            self.captured(ctx, from);
        }
    }

    /// Cancel: saves and returns `true` if every required action has a key
    /// and a button (only a button, with no keyboard; only a key, in a
    /// game that takes no controller; neither, in one played with the
    /// pointer alone), on the screen or not; otherwise
    /// shows the side that lacks one and names the first action that
    /// does, those on the screen first (the shown side first).
    fn leave(&mut self, ctx: &mut Ctx<G>) -> bool {
        let other = match self.side {
            Side::Keyboard => Side::Controller,
            Side::Controller => Side::Keyboard,
        };
        let sides = if self.is_controller_only() {
            &[Side::Controller][..]
        } else if self.is_keyboard_only() {
            &[Side::Keyboard][..]
        } else {
            &[self.side, other][..]
        };
        let blocked = sides
            .iter()
            .find_map(|&side| Some((side, self.first_unmapped(ctx, side)?)));
        if let Some((side, action)) = blocked {
            self.side = side;
            self.message = Some(blocked_message(ctx, &self.rows, side, action));
            ctx.audio.menu(MenuSound::Denied);
            return false;
        }
        // If saving fails the keys and buttons still apply for this session.
        if self.bindings != ctx.layout_bindings(self.layout) {
            let _ = ctx.set_layout_bindings(self.layout, self.bindings.clone());
        }
        if self.pad != ctx.pad_bindings() {
            let _ = ctx.set_pad_bindings(self.pad.clone());
        }
        ctx.audio.menu(MenuSound::Cancel);
        true
    }

    /// The bottom help line, naming the keys the screen was opened with
    /// (or their buttons, on a controller): the same as `ctx`'s until the
    /// screen closes.
    pub fn help(&self, ctx: &Ctx<G>) -> StyledText {
        let km = ctx.help_keys().of(&self.opened_with);
        let on_pad = matches!(ctx.device, Device::Pad(_));
        if self.capturing {
            let what = ctx.text(match self.side {
                Side::Keyboard => CAPTURE_HELP,
                Side::Controller => CAPTURE_BUTTON_PROMPT,
            });
            let hold = on_pad || self.side == Side::Controller;
            let hold = hold.then(|| ctx.text(HOLD_TO_CANCEL).into());
            let back = (!on_pad).then(|| {
                let key = capture_abort_key_name();
                let keys = [("key", &key as &dyn ToArg)];
                ctx.text_styled_with_keys(
                    "key_bindings.help_capture_back",
                    ctx.help_keys(),
                    &[],
                    &keys,
                )
            });
            let mut line = StyledText::from(what);
            for hint in [hold, back].into_iter().flatten() {
                line.push_plain(SEPARATOR).append(&hint);
            }
            return line;
        }
        if self.restoring.is_some() {
            return ctx.text_styled_with_keys("key_bindings.help_restore", km, &[], &[]);
        }
        if self.choice.is_some() {
            return ctx.text_styled("key_bindings.help_choice", &[]);
        }
        if self.is_on_switch() {
            return ctx.text_styled("key_bindings.help_switch", &[]);
        }
        let on_slot = self.focus().is_some();
        if on_slot && on_pad {
            return ctx.text_styled("key_bindings.help_slot_pad", &[]);
        }
        if on_slot {
            let clear = clear_slot_key_name();
            let keys = [("clear", &clear as &dyn ToArg)];
            return ctx.text_styled_with_keys("key_bindings.help_slot", km, &[], &keys);
        }
        ctx.text_styled_with_keys("key_bindings.help_restore_row", km, &[], &[])
    }

    /// The screen as it is now, as plain data for a skin to paint
    /// ([`glyph::paint`]): the switch, the slot columns, every action with
    /// what its slots hold, the restore row, the message, the question or
    /// the choices open, and the help line, all in the player's language
    /// and naming their keys.
    pub fn view(&self, ctx: &Ctx<G>) -> KeyBindingsView<G::Action> {
        let columns = (0..SLOTS).map(|j| match self.side {
            Side::Keyboard => ctx.text_with("key_bindings.key_column", &[("n", &(j + 1))]),
            Side::Controller => ctx.text_with("key_bindings.button_column", &[("n", &(j + 1))]),
        });
        let mut groups: Vec<GroupView<G::Action>> = Vec::new();
        let mut last = None;
        for (i, &(_, _, group)) in self.rows.iter().enumerate() {
            if last != Some(group) {
                last = Some(group);
                groups.push(GroupView {
                    heading: self.group_heading(ctx, group),
                    required: group == RowGroup::Required,
                    rows: Vec::new(),
                });
            }
            if let Some(group) = groups.last_mut() {
                group.rows.push(self.row_view(ctx, i));
            }
        }
        let km = ctx.help_keys().of(&self.opened_with);
        KeyBindingsView {
            title: ctx.text(TITLE).to_owned(),
            switch: self.has_switch().then(|| SwitchView {
                keyboard: format!(
                    "{}{SEPARATOR}{}",
                    ctx.text(KEYBOARD_SIDE),
                    layout_picker::label(ctx, self.layout)
                ),
                controller: ctx.text(CONTROLLER_SIDE).to_owned(),
                shown: self.side,
                focused: self.is_on_switch(),
            }),
            columns: columns.collect(),
            groups,
            restore: RestoreView {
                label: ctx.text(RESTORE_DEFAULTS).to_owned(),
                focused: self.cursor.focus().0 == self.restore_row(),
            },
            not_mapped: ctx.help_keys().not_mapped().to_owned(),
            message: self.message.clone(),
            question: self
                .restoring
                .as_ref()
                .map(|ask| Self::restore_view(ctx, ask, self.layout, km)),
            choices: self.choice.map(|focused| ChoicesView {
                lines: CHOICES.map(|key| ctx.text(key).to_owned()).to_vec(),
                focused,
                slot: self.cursor.focus().1,
            }),
            help: self.help(ctx),
            back: self.back.view(ctx),
        }
    }

    /// The heading over the rows of `group`.
    fn group_heading(&self, ctx: &Ctx<G>, group: RowGroup) -> String {
        let key = match (group, self.side) {
            (RowGroup::Shared(heading), _) => heading,
            (RowGroup::Required, Side::Keyboard) => REQUIRED_HEADING,
            (RowGroup::Required, Side::Controller) => REQUIRED_BUTTON_HEADING,
            (RowGroup::Optional, _) => OPTIONAL_HEADING,
        };
        ctx.text(key).to_owned()
    }

    /// Row `i` of `rows`, as the screen shows it.
    fn row_view(&self, ctx: &Ctx<G>, i: usize) -> RowView<G::Action> {
        let (action, label, _) = self.rows[i];
        let label = ctx.text(label);
        let (row, slot) = self.cursor.focus();
        let focused = row == i;
        let fixed = match self.side {
            Side::Keyboard => Keymap::fixed_chords_for(action)
                .iter()
                .map(ToString::to_string)
                .collect(),
            Side::Controller => Vec::new(),
        };
        let slots = self.slot_names(ctx, action).into_iter().enumerate();
        let slots = slots.map(|(j, name)| match name {
            _ if focused && slot == j && self.capturing => {
                SlotView::Capturing(ctx.text(self.side.prompt()).to_owned())
            }
            Some(name) => SlotView::Bound(name),
            None => SlotView::Empty,
        });
        let unmapped = self.is_unmapped(action);
        RowView {
            action,
            label: label.to_owned(),
            fixed,
            slots: slots.collect(),
            focus: focused.then_some(slot),
            unmapped,
            blocks_leaving: unmapped && keys_required(action, ctx.game.is_pointer_only()),
            lost_key: self.moved.is_some_and(|(lost, _)| lost == action),
        }
    }
}

impl<G: GameData> Screen<G> for KeyBindingsScreen<G> {
    fn name(&self) -> &'static str {
        Self::NAME
    }

    /// Its rows and slots, and its questions; the keys and buttons it captures are not actions.
    fn actions(&self) -> Option<Vec<G::Action>> {
        Some(crate::input::ui_actions(crate::input::NAVIGATION))
    }

    fn update(&mut self, ctx: &mut Ctx<G>, input: &FrameInput<G::Action>) -> Transition<G> {
        self.tick(input.dt());
        if !self.releasing.is_empty() {
            // What the capture's buttons do when let go isn't for here.
            let up = input.released_buttons();
            self.releasing.retain(|b| !up.contains(b));
            self.await_release &= <G::Action as ActionSet>::ALL
                .iter()
                .any(|&a| is_cursor(a) && input.is_held(a));
            return Transition::None;
        }
        if self.capturing {
            // Keys let go and pressed while suspended never came: the press
            // the waiting modifier was is no longer the one held.
            if input.resumed() {
                self.modifier = None;
            }
            // This frame's actions and repeats are ignored: the key or
            // button is for the slot. A click is no key: it backs out, on
            // its release, or the release would click a slot again.
            if input.pointer().is_some_and(|p| p.released) {
                self.abort_capture(ctx);
            } else if !input.pressed_chords().iter().any(|&c| self.capture(ctx, c))
                && !self.capture_modifier(ctx, input.released_keys())
            {
                self.capture_buttons(ctx, input);
            }
            if !self.capturing {
                self.await_release = <G::Action as ActionSet>::ALL
                    .iter()
                    .any(|&a| is_cursor(a) && input.is_held(a));
            }
            return Transition::None;
        }
        if let Some(ask) = &mut self.restoring {
            if let Some(yes) = ask.point(input.pointer(), &mut ctx.audio) {
                self.restore_with(ctx, yes);
                return Transition::None;
            }
            for &action in &input.actions {
                if self.answer_restore(ctx, action) {
                    break;
                }
            }
            return Transition::None;
        }
        if self.choice.is_some() {
            if self.point_choices(ctx, input.pointer()) {
                return Transition::None;
            }
            for &action in &input.actions {
                if self.answer_choice(ctx, action) {
                    break;
                }
            }
            return Transition::None;
        }
        if input.pressed_chords().iter().any(|&c| is_clear_slot(c)) {
            self.clear_slot(ctx);
        }
        if self.back.clicked(input.pointer()) {
            return if self.leave(ctx) {
                Transition::Pop
            } else {
                Transition::None
            };
        }
        if self.point(ctx, input.pointer()) {
            // As for Confirm: nothing after it this frame counts.
            return Transition::None;
        }
        self.await_release &= <G::Action as ActionSet>::ALL
            .iter()
            .any(|&a| is_cursor(a) && input.is_held(a));
        for &action in &input.actions {
            match action.ui() {
                _ if self.await_release && is_cursor(action) => {}
                Some(UiAction::Up) => self.move_row(ctx, false),
                Some(UiAction::Down) => self.move_row(ctx, true),
                Some(UiAction::Left) => self.move_across(ctx, false),
                Some(UiAction::Right) => self.move_across(ctx, true),
                Some(UiAction::Confirm) => {
                    self.confirm(ctx, false);
                    if self.capturing || self.restoring.is_some() || self.choice.is_some() {
                        // The key that confirmed isn't the key to bind (or
                        // the answer), and nothing after it this frame
                        // counts.
                        break;
                    }
                }
                Some(UiAction::Cancel) if self.leave(ctx) => return Transition::Pop,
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
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod pointer_tests;
