//! The save slots screen: every slot of the player's profile with its
//! label, how long it was played and when it was written, over
//! [`SaveSlots`].
//!
//! [`SaveSlotsScreen::load`] lists the autosave and the numbered slots, and
//! pops with a [`SlotLoaded`] once the player loads one.
//! [`SaveSlotsScreen::save`] lists the numbered slots (never the autosave),
//! and pops with a [`SlotSaved`] once the save is written. A screen below
//! reads either in [`Screen::uncovered`].
//!
//! Confirm on a slot that holds something asks what to do with it, with the
//! question widget ([`Ask`]): overwriting and deleting ask before they do
//! it, a slot another version wrote is not loaded, and a damaged one says
//! so. A row under the slots goes back, as Cancel does, and the pointer
//! alone reaches everything: rows, answers, the wheel and the `▲` and `▼`
//! marks of a list longer than the console.
//!
//! **Its text** is the keys of [`ENGLISH`]. A game needs none of them: one
//! its text lacks shows the English here, and one its text has is shown
//! from the game and its language packs.
//!
//! **The look is a skin.** The screen says what it shows as a
//! [`SaveSlotsView`], and [`glyph::paint`] draws it unless the game gives
//! another painter ([`SaveSlotsScreen::painted_by`]).

pub mod glyph;
pub mod view;

use crate::prelude::*;
use core::fmt;
pub use view::{SaveSlotsView, SlotRowView};

use serde::Serialize;
use serde::de::DeserializeOwned;
use shuyi_assets::keymap::{ActionSet as _, UiAction};
use shuyi_assets::message::Arg;
use shuyi_core::WallTime;
use shuyi_core::save::SaveFormat;

use crate::audio::MenuSound;
use crate::ctx::{Ctx, GameData};
use crate::frame::glyph_buffer::GlyphBuffer;
use crate::frame::hit::{Hit, WidgetKey};
use crate::input::help_keys::{help_line_styled, key_name};
use crate::input::pointer::PointerInput;
use crate::message_log::{LogArg, LogLine};
use crate::saves::{SaveSlots, Slot, SlotHeader, SlotState};
use crate::screen::{FrameInput, Screen, Transition};
use crate::storage::{Kept, StorageError};
use crate::text::{StyledText, ToArg};
use crate::widgets::ask::{AnswerView, AskView};
use crate::widgets::{Ask, ListCursor};

/// Every text key of the screen, with its built-in English. The questions
/// and answers name the slot as `{slot}`.
pub const ENGLISH: &[(&str, &str)] = &[
    ("slots.title.save", "Save game"),
    ("slots.title.load", "Load game"),
    ("slots.auto", "Autosave"),
    ("slots.slot", "Slot {n}"),
    ("slots.empty", "Empty"),
    ("slots.damaged", "Damaged"),
    ("slots.other_version", "Made by another version"),
    ("slots.back", "Back"),
    ("slots.help.choose", "choose"),
    ("slots.help.back", "back"),
    ("slots.answer.load", "Load"),
    ("slots.answer.overwrite", "Overwrite"),
    ("slots.answer.delete", "Delete"),
    ("slots.answer.back", "Back"),
    ("slots.answer.yes", "Yes"),
    ("slots.answer.no", "No"),
    ("slots.question.load", "{slot}"),
    (
        "slots.question.other",
        "{slot} was made by another version of the game.",
    ),
    ("slots.question.overwrite", "Overwrite {slot}?"),
    (
        "slots.question.overwrite_damaged",
        "{slot} is damaged. Overwrite it?",
    ),
    (
        "slots.question.overwrite_other",
        "{slot} was made by another version. Overwrite it?",
    ),
    ("slots.question.delete", "Delete {slot}?"),
    (
        "slots.question.recover",
        "{slot} is damaged. Load the copy from before?",
    ),
    ("slots.message.damaged", "This slot is damaged."),
    ("slots.message.other", "Made by another version of the game."),
    ("slots.message.not_saved", "The game couldn't be saved."),
    ("slots.message.not_read", "The saves couldn't be read."),
    ("slots.message.not_deleted", "The slot couldn't be deleted."),
];

/// The widget key of the rows' hit areas.
pub const ROWS_WIDGET: WidgetKey = WidgetKey(0);
/// The widget key of the question and its answers.
pub const QUESTION_WIDGET: WidgetKey = WidgetKey(1);
/// The widget key of the scroll marks: item 0 is `▲`, item 1 `▼`.
pub const SCROLL_WIDGET: WidgetKey = WidgetKey(2);

/// What the screen pops with once a save is loaded.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct SlotLoaded<F> {
    /// The slot it came from.
    pub slot: Slot,
    /// The save, moved up to this build's version if it was older.
    pub save: F,
}

impl<F> SlotLoaded<F> {
    /// `save`, loaded from `slot`.
    pub fn new(slot: Slot, save: F) -> Self {
        Self { slot, save }
    }
}

/// What the screen pops with once the save is written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct SlotSaved {
    /// The slot it is in.
    pub slot: Slot,
}

impl SlotSaved {
    /// Saved into `slot`.
    pub fn new(slot: Slot) -> Self {
        Self { slot }
    }
}

/// An answer to one of the screen's questions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum SlotAnswer {
    /// Load the slot.
    Load,
    /// Write over it.
    Overwrite,
    /// Delete it (which asks again).
    Delete,
    /// Close the question.
    Back,
    /// Do what was asked.
    Yes,
    /// Don't.
    No,
}

impl SlotAnswer {
    /// The text key of its name.
    pub const fn key(self) -> &'static str {
        match self {
            Self::Load => "slots.answer.load",
            Self::Overwrite => "slots.answer.overwrite",
            Self::Delete => "slots.answer.delete",
            Self::Back => "slots.answer.back",
            Self::Yes => "slots.answer.yes",
            Self::No => "slots.answer.no",
        }
    }
}

/// The text of `key` in the player's language, or its built-in English in a
/// game whose text lacks it, filled from `args`.
fn say<G: GameData>(ctx: &Ctx<G>, key: &str, args: &[(&str, &dyn ToArg)]) -> String {
    if ctx.game.lang().has(key) {
        return ctx.text_with(key, args);
    }
    let english = ENGLISH.iter().find(|(k, _)| *k == key);
    ctx.fill_text(english.map_or(key, |(_, text)| text), "en", args)
}

/// The name of `slot`: "Slot 2", "Autosave".
fn slot_name<G: GameData>(ctx: &Ctx<G>, slot: Slot) -> String {
    match slot {
        Slot::Numbered(n) => say(ctx, "slots.slot", &[("n", &n)]),
        Slot::Auto => say(ctx, "slots.auto", &[]),
    }
}

/// A header's label in the player's language; empty for a key the game's
/// text no longer has, as an update may leave one.
fn label_text<G: GameData>(ctx: &Ctx<G>, label: &LogLine) -> String {
    let known = |key: &str| ctx.game.lang().has(key);
    if !known(&label.key) {
        return String::new();
    }
    let args: Vec<(&str, Arg)> = label
        .args
        .iter()
        .map(|(name, value)| {
            let value = match value {
                LogArg::Int(n) => Arg::Int(*n),
                LogArg::Text(text) => Arg::Text(text.clone()),
                LogArg::Key(key) if known(key) => Arg::Text(ctx.text(key).to_owned()),
                LogArg::Key(key) => Arg::Text(key.clone()),
            };
            (name.as_str(), value)
        })
        .collect();
    let args: Vec<(&str, &dyn ToArg)> = args.iter().map(|(n, v)| (*n, v as &dyn ToArg)).collect();
    ctx.text_with(&label.key, &args)
}

/// `steps` at `rate` a second as hours and minutes, `2:05`; empty for none.
fn played_text(steps: u64, rate: u32) -> String {
    if steps == 0 {
        return String::new();
    }
    let minutes = steps / u64::from(rate.max(1)) / 60;
    format!("{}:{:02}", minutes / 60, minutes % 60)
}

/// The date of `at`, `2026-12-31`, in UTC: the engine knows no time zone.
fn date_text(at: WallTime) -> String {
    // Howard Hinnant's `civil_from_days`, for days since 1970.
    let z = at.0 / 86_400_000 + 719_468;
    let (era, doe) = (z / 146_097, z % 146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + u64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}")
}

/// What the screen is open for.
enum Mode<F> {
    Load,
    Save { save: F, header: SlotHeader },
}

/// The question that is open, about one slot.
struct Asking {
    slot: Slot,
    key: &'static str,
    answers: &'static [SlotAnswer],
    ask: Ask<SlotAnswer>,
}

impl Asking {
    fn new(
        slot: Slot,
        key: &'static str,
        answers: &'static [SlotAnswer],
        focus: SlotAnswer,
    ) -> Self {
        let cancel = if answers.contains(&SlotAnswer::Back) {
            SlotAnswer::Back
        } else {
            SlotAnswer::No
        };
        let ask = Ask::new(key, answers.iter().map(|&a| (a, a.key())))
            .focused_on(focus)
            .cancelled_by(cancel)
            .keyed(QUESTION_WIDGET);
        Self {
            slot,
            key,
            answers,
            ask,
        }
    }

    fn view<G: GameData>(&self, ctx: &Ctx<G>) -> AskView<SlotAnswer> {
        let name = slot_name(ctx, self.slot);
        let answers = self.answers.iter().map(|&answer| {
            let mut view = AnswerView::new(answer, say(ctx, answer.key(), &[]));
            view.focused = self.ask.focus() == Some(answer);
            view
        });
        let mut view = AskView::new(say(ctx, self.key, &[("slot", &name)]), answers.collect());
        view.widget = QUESTION_WIDGET;
        view
    }
}

const LOAD_MENU: &[SlotAnswer] = &[SlotAnswer::Load, SlotAnswer::Delete, SlotAnswer::Back];
const OTHER_MENU: &[SlotAnswer] = &[SlotAnswer::Delete, SlotAnswer::Back];
const SAVE_MENU: &[SlotAnswer] = &[SlotAnswer::Overwrite, SlotAnswer::Delete, SlotAnswer::Back];
const YES_NO: &[SlotAnswer] = &[SlotAnswer::Yes, SlotAnswer::No];

/// Another painter for the screen ([`SaveSlotsScreen::painted_by`]).
pub type SaveSlotsPainter<G> = fn(&Ctx<G>, &SaveSlotsView, &mut GlyphBuffer);

/// The screen over the player's save slots of format `F`: see the
/// [module](self).
///
/// ```
/// use shuyi_ui::message_log::LogLine;
/// use shuyi_ui::saves::SlotHeader;
/// use shuyi_ui::screens::save_slots::{SaveSlotsScreen, SlotLoaded};
/// use shuyi_ui::{Ctx, GameData, Screen, Transition};
/// use shuyi_ui::screen::ScreenResult;
/// # use serde::{Deserialize, Serialize};
/// # #[derive(Serialize, Deserialize)]
/// # struct Run { version: u32, floor: u32 }
/// # impl shuyi_core::save::SaveFormat for Run {
/// #     const NAME: &'static str = "Run";
/// #     const VERSION: u32 = 1;
/// # }
///
/// /// The pause menu's "Save game" row.
/// fn save<G: GameData>(run: Run) -> Transition<G> {
///     let header = SlotHeader::new(LogLine::new("run.floor"), 3600);
///     Transition::Push(Box::new(SaveSlotsScreen::save(3, run, header)))
/// }
///
/// /// The title's "Load game" row, and what it does with the answer.
/// fn load<G: GameData>() -> Transition<G> {
///     Transition::Push(Box::new(SaveSlotsScreen::<G, Run>::load(3)))
/// }
///
/// fn uncovered(result: Option<ScreenResult>) -> Option<Run> {
///     Some(result?.take::<SlotLoaded<Run>>()?.save)
/// }
/// ```
pub struct SaveSlotsScreen<G: GameData, F> {
    mode: Mode<F>,
    count: u8,
    steps_a_second: u32,
    focus: usize,
    /// The slots as last listed; `None`: not listed yet.
    rows: Option<Result<Vec<(Slot, SlotState)>, StorageError>>,
    asking: Option<Asking>,
    message: Option<&'static str>,
    paint: SaveSlotsPainter<G>,
}

impl<G: GameData, F> fmt::Debug for SaveSlotsScreen<G, F> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // check-text: not player text, the type name for Debug
        f.debug_struct("SaveSlotsScreen")
            .field("count", &self.count)
            .field("focus", &self.focus)
            .finish_non_exhaustive()
    }
}

impl<G: GameData, F: SaveFormat + Serialize + DeserializeOwned + 'static> SaveSlotsScreen<G, F> {
    /// Its [`Screen::name`].
    // check-text: not player text, the screen's id
    pub const NAME: &str = "save_slots";

    fn open(count: u8, mode: Mode<F>) -> Self {
        Self {
            mode,
            count,
            steps_a_second: 60,
            focus: 0,
            rows: None,
            asking: None,
            message: None,
            paint: glyph::paint,
        }
    }

    /// The screen that loads one of `count` numbered slots or the autosave.
    pub fn load(count: u8) -> Self {
        Self::open(count, Mode::Load)
    }

    /// The screen that writes `save`, shown as `header` says, into one of
    /// `count` numbered slots. The screen sets the header's time.
    pub fn save(count: u8, save: F, header: SlotHeader) -> Self {
        Self::open(count, Mode::Save { save, header })
    }

    /// The same screen showing played time at `steps` of the game a second
    /// (60 unless said).
    #[must_use]
    pub fn at_steps_a_second(mut self, steps: u32) -> Self {
        self.steps_a_second = steps;
        self
    }

    /// The same screen painted by `paint`, which records the hit areas
    /// [`glyph::paint`] records.
    #[must_use]
    pub fn painted_by(mut self, paint: SaveSlotsPainter<G>) -> Self {
        self.paint = paint;
        self
    }

    fn saving(&self) -> bool {
        matches!(self.mode, Mode::Save { .. })
    }

    /// The slots as storage has them now, those this mode shows.
    fn list(&self, ctx: &mut Ctx<G>) -> Result<Vec<(Slot, SlotState)>, StorageError> {
        let mut listed = SaveSlots::<F>::of(&mut ctx.storage, self.count).list()?;
        if self.saving() {
            listed.retain(|(slot, _)| *slot != Slot::Auto);
        }
        Ok(listed)
    }

    fn listed(&mut self, ctx: &mut Ctx<G>) -> &[(Slot, SlotState)] {
        if self.rows.is_none() {
            let rows = self.list(ctx);
            if rows.is_err() {
                self.message = Some("slots.message.not_read");
            }
            self.rows = Some(rows);
        }
        match &self.rows {
            Some(Ok(rows)) => rows,
            _ => &[],
        }
    }

    /// The screen as it is now, as plain data for a skin to paint: a row a
    /// slot, then the row that goes back.
    pub fn view(&self, ctx: &Ctx<G>) -> SaveSlotsView {
        // Before the first update there is nothing listed to show.
        let listed = match &self.rows {
            Some(Ok(rows)) => rows.as_slice(),
            _ => &[],
        };
        let mut rows: Vec<SlotRowView> = listed
            .iter()
            .map(|(slot, state)| {
                let mut row = SlotRowView::new(Some(*slot), slot_name(ctx, *slot));
                match state {
                    SlotState::Saved(header) | SlotState::Migratable(header) => {
                        row.label = label_text(ctx, &header.label);
                        row.played = played_text(header.played_steps, self.steps_a_second);
                        row.saved = header.saved_at.map(date_text).unwrap_or_default();
                    }
                    SlotState::Empty => row.label = say(ctx, "slots.empty", &[]),
                    SlotState::OtherVersion(_) => {
                        row.label = say(ctx, "slots.other_version", &[]);
                    }
                    SlotState::Unreadable(_) => row.label = say(ctx, "slots.damaged", &[]),
                }
                row.enabled = self.saving() || *state != SlotState::Empty;
                row
            })
            .collect();
        rows.push(SlotRowView::new(None, say(ctx, "slots.back", &[])));
        if let Some(row) = rows.get_mut(self.focus) {
            row.focused = true;
        }
        let title = if self.saving() {
            "slots.title.save"
        } else {
            "slots.title.load"
        };
        SaveSlotsView {
            title: say(ctx, title, &[]),
            rows,
            question: self.asking.as_ref().map(|asking| asking.view(ctx)),
            message: self.message.map(|key| say(ctx, key, &[])),
            help: help(ctx),
        }
    }

    /// Confirm on the row in focus.
    fn chosen(&mut self, ctx: &mut Ctx<G>) -> Transition<G> {
        let focus = self.focus;
        let Some((slot, state)) = self.listed(ctx).get(focus).cloned() else {
            ctx.audio.menu(MenuSound::Cancel);
            return Transition::Pop;
        };
        if self.saving() {
            if state == SlotState::Empty {
                return self.write(ctx, slot, false);
            }
            let read = SaveSlots::<F>::of(&mut ctx.storage, self.count).read(slot);
            let key = match read.save {
                Kept::Failed(_) => {
                    return self.refused(ctx, "slots.message.not_read");
                }
                Kept::OtherVersion(_) => "slots.question.overwrite_other",
                Kept::Damaged(_) | Kept::Recovered(_) => "slots.question.overwrite_damaged",
                _ if matches!(state, SlotState::Unreadable(_)) => {
                    "slots.question.overwrite_damaged"
                }
                _ => "slots.question.overwrite",
            };
            self.asking = Some(Asking::new(slot, key, SAVE_MENU, SlotAnswer::Back));
        } else {
            self.asking = Some(match state {
                SlotState::Empty => {
                    ctx.audio.menu(MenuSound::Denied);
                    return Transition::None;
                }
                SlotState::OtherVersion(_) => {
                    Asking::new(slot, "slots.question.other", OTHER_MENU, SlotAnswer::Back)
                }
                _ => Asking::new(slot, "slots.question.load", LOAD_MENU, SlotAnswer::Load),
            });
        }
        ctx.audio.menu(MenuSound::Select);
        Transition::None
    }

    fn refused(&mut self, ctx: &mut Ctx<G>, message: &'static str) -> Transition<G> {
        ctx.audio.menu(MenuSound::Denied);
        self.message = Some(message);
        Transition::None
    }

    /// Writes the save into `slot`; `allowed` once the player said yes.
    fn write(&mut self, ctx: &mut Ctx<G>, slot: Slot, allowed: bool) -> Transition<G> {
        let Mode::Save { save, header } = &self.mode else {
            return Transition::None;
        };
        let header = header.clone().with_saved_at(ctx.wall_time());
        let mut slots = SaveSlots::of(&mut ctx.storage, self.count);
        let wrote = if allowed {
            slots.overwrite(slot, save, header)
        } else {
            slots.write(slot, save, header)
        };
        self.rows = None;
        if wrote.is_err() {
            return self.refused(ctx, "slots.message.not_saved");
        }
        ctx.audio.menu(MenuSound::Select);
        Transition::pop_with(SlotSaved::new(slot))
    }

    /// Loads `slot`; `recovered` once the player took the copy.
    fn read(&mut self, ctx: &mut Ctx<G>, slot: Slot, recovered: bool) -> Transition<G> {
        let read = SaveSlots::<F>::of(&mut ctx.storage, self.count).read(slot);
        let message = match read.save {
            Kept::Recovered(_) if !recovered => {
                let key = "slots.question.recover";
                self.asking = Some(Asking::new(slot, key, YES_NO, SlotAnswer::Yes));
                return Transition::None;
            }
            Kept::Save(save) | Kept::Recovered(save) => {
                ctx.audio.menu(MenuSound::Select);
                return Transition::pop_with(SlotLoaded::new(slot, save));
            }
            Kept::OtherVersion(_) => "slots.message.other",
            Kept::Damaged(_) => "slots.message.damaged",
            _ => "slots.message.not_read",
        };
        self.rows = None;
        self.refused(ctx, message)
    }

    fn answered(
        &mut self,
        ctx: &mut Ctx<G>,
        asking: &Asking,
        answer: SlotAnswer,
    ) -> Transition<G> {
        let slot = asking.slot;
        match answer {
            SlotAnswer::Load => return self.read(ctx, slot, false),
            SlotAnswer::Overwrite => return self.write(ctx, slot, true),
            SlotAnswer::Delete => {
                let key = "slots.question.delete";
                self.asking = Some(Asking::new(slot, key, YES_NO, SlotAnswer::No));
                ctx.audio.menu(MenuSound::Select);
            }
            SlotAnswer::Yes if asking.key == "slots.question.recover" => {
                return self.read(ctx, slot, true);
            }
            SlotAnswer::Yes => {
                self.rows = None;
                let deleted = SaveSlots::<F>::of(&mut ctx.storage, self.count).delete(slot);
                if deleted.is_err() {
                    return self.refused(ctx, "slots.message.not_deleted");
                }
                ctx.audio.menu(MenuSound::Select);
            }
            SlotAnswer::Back | SlotAnswer::No => ctx.audio.menu(MenuSound::Cancel),
        }
        Transition::None
    }

    /// Moves the focus `by` rows, round the ends if `wrap`.
    fn step(&mut self, ctx: &mut Ctx<G>, by: i32, wrap: bool) {
        let len = self.listed(ctx).len() + 1;
        let mut cursor = ListCursor::new(len).at(self.focus);
        for _ in 0..by.unsigned_abs() {
            if cursor.step(by > 0, wrap, |_| true) {
                ctx.audio.menu(MenuSound::Move);
            }
        }
        self.focus = cursor.focus();
    }

    /// What one action, or a click as its Confirm, does.
    fn act(&mut self, ctx: &mut Ctx<G>, action: UiAction) -> Transition<G> {
        self.message = None;
        match action {
            UiAction::Up => self.step(ctx, -1, true),
            UiAction::Down => self.step(ctx, 1, true),
            UiAction::Confirm => return self.chosen(ctx),
            UiAction::Cancel => {
                ctx.audio.menu(MenuSound::Cancel);
                return Transition::Pop;
            }
            _ => {}
        }
        Transition::None
    }

    /// The pointer on the rows and the scroll marks.
    fn point(&mut self, ctx: &mut Ctx<G>, pointer: &PointerInput) -> Transition<G> {
        if pointer.wheel != 0 {
            self.step(ctx, -pointer.wheel, false);
        }
        let item = |hit: Option<Hit>, widget| hit.filter(|h| h.widget == widget)?.item();
        match item(pointer.clicked, SCROLL_WIDGET) {
            Some(0) => self.step(ctx, -1, false),
            Some(_) => self.step(ctx, 1, false),
            None => {}
        }
        let rows = self.listed(ctx).len() + 1;
        let row = |hit| usize::try_from(item(hit, ROWS_WIDGET)?).ok();
        if let Some(i) = row(pointer.clicked).filter(|&i| i < rows) {
            self.focus = i;
            return self.act(ctx, UiAction::Confirm);
        }
        if pointer.moved
            && let Some(i) = row(pointer.over).filter(|&i| i < rows && i != self.focus)
        {
            self.focus = i;
            ctx.audio.menu(MenuSound::Move);
        }
        Transition::None
    }
}

/// The help line: the keys that choose and go back.
fn help<G: GameData>(ctx: &Ctx<G>) -> StyledText {
    let key = |ui| {
        let actions = crate::input::ui_actions::<G::Action>(&[ui]);
        actions.first().map(|&a| key_name(ctx.help_keys(), a))
    };
    let choose = say(ctx, "slots.help.choose", &[]);
    let back = say(ctx, "slots.help.back", &[]);
    help_line_styled(&[
        (key(UiAction::Confirm), &choose),
        (key(UiAction::Cancel), &back),
    ])
}

impl<G, F> Screen<G> for SaveSlotsScreen<G, F>
where
    G: GameData,
    F: SaveFormat + Serialize + DeserializeOwned + 'static,
{
    fn name(&self) -> &'static str {
        Self::NAME
    }

    fn actions(&self) -> Option<Vec<G::Action>> {
        Some(crate::input::ui_actions(crate::input::NAVIGATION))
    }

    fn update(&mut self, ctx: &mut Ctx<G>, input: &FrameInput<G::Action>) -> Transition<G> {
        self.listed(ctx);
        let actions = input.actions.iter().filter_map(|&a| a.ui());
        if let Some(mut asking) = self.asking.take() {
            let mut answer = asking.ask.point(input.pointer(), &mut ctx.audio);
            for &action in &input.actions {
                if answer.is_some() {
                    break;
                }
                self.message = None;
                answer = asking.ask.handle(action, &mut ctx.audio);
            }
            let transition = match answer {
                Some(answer) => self.answered(ctx, &asking, answer),
                None => {
                    self.asking = Some(asking);
                    Transition::None
                }
            };
            self.listed(ctx);
            return transition;
        }
        if let Some(pointer) = input.pointer() {
            let transition = self.point(ctx, pointer);
            if !matches!(transition, Transition::None) || self.asking.is_some() {
                return transition;
            }
        }
        for action in actions {
            let transition = self.act(ctx, action);
            // The first action that opens or leaves ends the frame's.
            if !matches!(transition, Transition::None) || self.asking.is_some() {
                return transition;
            }
        }
        self.listed(ctx);
        Transition::None
    }

    /// Lists again: the screen above may have saved.
    fn uncovered(
        &mut self,
        ctx: &mut Ctx<G>,
        _: Option<crate::screen::ScreenResult>,
    ) -> Transition<G> {
        self.rows = None;
        self.listed(ctx);
        Transition::None
    }

    fn draw(&self, ctx: &Ctx<G>, buf: &mut GlyphBuffer) {
        (self.paint)(ctx, &self.view(ctx), buf);
    }
}

#[cfg(test)]
mod tests;
