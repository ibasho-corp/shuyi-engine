//! An options screen: the player's settings one per row, changed with the
//! cursor's left and right keys, and rows that do something (open a
//! screen, ask a question). The game gives the rows ([`OptionRow`]), each
//! a label key and a typed value: on or off ([`RowValue::Toggle`]), one of
//! several text keys ([`RowValue::Choice`]) or of several names shown as
//! written ([`RowValue::Names`]: the languages, each by its own name), a
//! volume ([`RowValue::Volume`]), or something Confirm does
//! ([`RowValue::Action`]). The engine's own settings come as rows ready
//! made ([`OptionRow::text_speed`], [`OptionRow::fullscreen`],
//! [`OptionRow::frame_cap`], [`OptionRow::scale`],
//! [`OptionRow::text_size`], a volume per sound group
//! ([`OptionRow::volumes`]), [`OptionRow::language`], [`OptionRow::theme`],
//! [`OptionRow::restore_defaults`]). A change of the language shows on
//! every screen at once, and Discard puts it back.
//!
//! A change shows at once but is saved only when the player keeps it:
//! leaving with anything changed asks whether to keep it, throw it away or
//! stay ([`LeaveChoice`]). A row whose value isn't a setting
//! ([`OptionRow::unsaved`]) is kept or put back with them. A volume goes
//! from 0 to [`MAX_VOLUME`]: left and right move its slider, Confirm opens
//! a box to type the exact number ([`NumberBox`]). Whatever does something
//! big asks first ([`Question`]).
//!
//! **The look is a skin.** This module decides what the screen shows and
//! does, and says it as plain data: an [`OptionsView`]
//! ([`OptionsScreen::view`]). [`glyph::paint`] draws that view as glyphs,
//! unless the game gives another painter ([`OptionsScreen::painted_by`]).
//! Nothing here knows a cell, a colour or a position, so another look (a
//! bought UI pack, another device's screen) is another painter of the same
//! view. Tests of what happened read the view or the settings; only the
//! painters' tests read cells.
//!
//! **The pointer** works beside the keys, never instead of them
//! (ADR-0134): hover moves the focus to a row, a click on a row does what
//! Confirm does there, and a click on the `◄` or `►` round a focused
//! value does what Left or Right does. A click on a volume's label opens
//! its box holding the volume, with arrows that step it by one, Done and
//! Cancel beside it. An open question takes the pointer alone
//! ([`Ask::point`]), and so does the box: a click outside either does what
//! Cancel does. The Back mark leaves, as Cancel does. [`glyph::paint`]
//! records the hit areas (its module says which, and under which key), and
//! a game's own painter records the same.

pub mod glyph;
pub mod view;

use crate::prelude::*;
use crate::text::StyledText;
use alloc::format;
use alloc::rc::Rc;
use core::fmt;
pub use view::{BoxMarksView, OptionsView, RowView, ValueView};

use shuyi_assets::keymap::{ActionSet, UiAction};

use super::{BackMark, clicked_outside, text_keys_help};
use crate::audio::MenuSound;
use crate::audio::groups::{MASTER, MUSIC, SFX, UI, VOICE};
use crate::ctx::{Ctx, GameData};
use crate::frame::console::ScaleMode;
use crate::frame::glyph_buffer::GlyphBuffer;
use crate::frame::hit::{Hit, WidgetKey, grid_cell};
use crate::input::fixed::{TextKey, text_key};
use crate::input::pointer::PointerInput;
use crate::profiles::ProfileId;
use crate::screen::{FrameInput, Screen, Transition};
use crate::settings::{GameSettings, MAX_SHAKE_STRENGTH, MAX_VOLUME, Motion, TextSpeed};
use crate::widgets::ask::{NO_MARK, YES_MARK};
use crate::widgets::count::{CANCEL_KEY, DONE_KEY};
use crate::widgets::{Ask, ListCursor};

/// Text key ([`Ctx::text`]) of the screen title.
pub const TITLE: &str = "options.title";
/// Text key of the question asked on leaving with changes.
pub const LEAVE_QUESTION: &str = "options.question.keep";
/// Text key of how a yes/no question is answered, with the keys
/// ([`Ask::yes_no`]).
pub const QUESTION_ANSWERS: &str = "options.question.answers";
/// Text key of the message if something couldn't be saved.
pub const NOT_SAVED_MESSAGE: &str = "options.message.not_saved";
/// Text key of the message once the defaults are back.
pub const RESTORED_MESSAGE: &str = "options.message.restored";
/// Text keys of an on/off value: off, then on.
pub const ON_OFF: [&str; 2] = ["options.value.off", "options.value.on"];
/// Text key of the help line on a row whose value the cursor changes.
pub const HELP_CHANGE: &str = "options.help.change";
/// Text key of the Fullscreen row's name ([`OptionRow::fullscreen`]).
pub const FULLSCREEN_ROW: &str = "options.row.fullscreen";
/// Text key of the Show frame rate row's name
/// ([`OptionRow::show_frame_rate`]).
pub const SHOW_FRAME_RATE_ROW: &str = "options.row.show_frame_rate";
/// Text key of the Text size row's name ([`OptionRow::text_size`]).
pub const TEXT_SIZE_ROW: &str = "options.row.text_size";
/// Text key of the help line on a volume.
pub const HELP_VOLUME: &str = "options.help.volume";
/// Text key of the help line while the volume box is open on a
/// controller.
pub const HELP_NUMBER_PAD: &str = "options.help.number_pad";
/// Text key of the help line while a yes/no question is open.
pub const HELP_QUESTION: &str = "options.help.question";
/// Text key of the help line while the question asked on leaving is open.
pub const HELP_LEAVE: &str = "options.help.leave";
/// Text key of the help line on a row that opens a screen.
pub const HELP_OPEN: &str = "options.help.open";
/// Text key of the Frame rate row's label ([`OptionRow::frame_cap`]).
pub const FRAME_CAP_ROW: &str = "options.row.frame_cap";
/// Text key of the Picture row's label ([`OptionRow::scale`]).
pub const SCALE_ROW: &str = "options.row.scale";
/// Text key of the Language row's label ([`OptionRow::language`]).
pub const LANGUAGE_ROW: &str = "options.row.language";
/// Text key of the Colors row's label ([`OptionRow::theme`]).
pub const THEME_ROW: &str = "options.row.theme";
/// What the Colors row calls the palette the game starts with, as a theme's
/// file would be named.
const FIRST_THEME: &str = "default";

/// How far the cursor's left and right keys move a volume's slider.
/// *Tunable.*
pub const VOLUME_STEP: u8 = 5;
/// The most digits the volume box takes.
const MAX_DIGITS: usize = 3;
/// The widget key of the rows' hit areas: the default one.
const ROWS_WIDGET: WidgetKey = WidgetKey(0);
/// The widget key of the question asked on leaving ([`LeaveChoice::ask`]):
/// another than the rows'.
pub const LEAVE_WIDGET: WidgetKey = WidgetKey(1);
/// The widget key of a yes/no question ([`Question::ask`]).
pub const QUESTION_WIDGET: WidgetKey = WidgetKey(2);
/// The widget key of the volume box: the frame round it
/// ([`Hit::OUTSIDE`]), the box ([`Hit::AREA`]), then its marks
/// ([`BoxMark`]).
pub const BOX_WIDGET: WidgetKey = WidgetKey(3);

/// What a click on the volume box lands on: each one's item under
/// [`BOX_WIDGET`] is its place here.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum BoxMark {
    /// `◄`: the number one less.
    Down,
    /// `►`: the number one more.
    Up,
    /// Keeps the number.
    Done,
    /// Leaves the volume as it was.
    Cancel,
}

impl BoxMark {
    /// Every mark, in the order of their items.
    pub const ALL: [Self; 4] = [Self::Down, Self::Up, Self::Done, Self::Cancel];

    /// Its hit area's item under [`BOX_WIDGET`].
    pub const fn item(self) -> u32 {
        self as u32
    }

    /// The mark `hit` is on, if any.
    fn at(hit: Hit) -> Option<Self> {
        let mut all = Self::ALL.into_iter();
        all.find(|mark| hit.widget == BOX_WIDGET && hit.item == mark.item())
    }
}

/// [`TextSpeed::ALL`] with their text keys, as [`OptionRow::choice`] takes
/// them.
const TEXT_SPEEDS: [(TextSpeed, &str); 4] = [
    (TextSpeed::Slow, TextSpeed::Slow.key()),
    (TextSpeed::Normal, TextSpeed::Normal.key()),
    (TextSpeed::Fast, TextSpeed::Fast.key()),
    (TextSpeed::Instant, TextSpeed::Instant.key()),
];
/// [`Motion::ALL`] with their text keys.
const MOTIONS: [(Motion, &str); 2] = [
    (Motion::Full, Motion::Full.key()),
    (Motion::Reduced, Motion::Reduced.key()),
];
/// [`ScaleMode::ALL`] with their text keys.
const SCALE_MODES: [(ScaleMode, &str); 2] = [
    (ScaleMode::Integer, ScaleMode::Integer.key()),
    (ScaleMode::Fit, ScaleMode::Fit.key()),
];

/// One row of an options screen, as the game gives it.
#[non_exhaustive]
pub struct OptionRow<G: GameData> {
    /// The text key of its label; also what names the row (the focus).
    pub key: &'static str,
    /// What it shows beside its label, and what changes it.
    pub value: RowValue<G>,
    /// Whether a blank row comes before it (the first row of a group).
    pub starts_group: bool,
    /// Whether its value isn't one of the settings, so the screen keeps or
    /// puts it back itself on leaving (a campaign's own level, say).
    pub unsaved: bool,
}

/// A row's function that reads something.
type Read<G, T> = Rc<dyn Fn(&Ctx<G>) -> T>;
/// A row's function that puts a value in, and says whether anything changed.
type Write<G, T> = Rc<dyn Fn(&mut Ctx<G>, T) -> bool>;
/// A row's function that does something.
type Run<G, T> = Rc<dyn Fn(&mut Ctx<G>) -> T>;

/// What a row shows beside its label, and what changes it. Build it with
/// [`RowValue::toggle`], [`choice`](RowValue::choice),
/// [`names`](RowValue::names), [`volume`](RowValue::volume) or
/// [`action`](RowValue::action): kinds of
/// row and their fields may come, and never break a game (ADR-0039).
#[non_exhaustive]
pub enum RowValue<G: GameData> {
    /// On or off: the cursor's left key turns it off, the right key on,
    /// Confirm the other way.
    #[non_exhaustive]
    Toggle {
        /// Whether it is on.
        get: Read<G, bool>,
        /// Turns it on or off; whether anything changed.
        set: Write<G, bool>,
    },
    /// One of several values: the cursor's keys step through them,
    /// stopping at the ends, and Confirm goes round.
    #[non_exhaustive]
    Choice {
        /// The text keys of the values offered, in the order they step.
        values: Read<G, Vec<&'static str>>,
        /// Which of them the row shows.
        get: Read<G, usize>,
        /// Puts value `i` in; whether anything changed.
        set: Write<G, usize>,
        /// What the row shows, if not the text of its value's key: a value
        /// with a number in it (the frame cap's "60 FPS").
        shown: Option<Read<G, String>>,
    },
    /// One of several names, shown as written rather than looked up as
    /// text keys (ADR-0020: a label that is text, not a key): a language's
    /// own name. It steps, previews and is put back as a
    /// [`Choice`](Self::Choice) is.
    #[non_exhaustive]
    Names {
        /// The names offered, in the order they step.
        values: Read<G, Vec<String>>,
        /// Which of them the row shows.
        get: Read<G, usize>,
        /// Puts value `i` in; whether anything changed.
        set: Write<G, usize>,
    },
    /// A volume, 0 to [`MAX_VOLUME`]: the keys move its slider by
    /// [`VOLUME_STEP`], Confirm opens a box to type the number.
    #[non_exhaustive]
    Volume {
        /// The volume.
        get: Read<G, u8>,
        /// Sets it; whether anything changed.
        set: Write<G, u8>,
    },
    /// Something Confirm does.
    #[non_exhaustive]
    Action {
        /// What the row shows beside its label, if anything (the layout
        /// in use, say).
        value: Read<G, Option<String>>,
        /// What Confirm on it does.
        confirm: Run<G, RowAction<G>>,
        /// The text key of the help line while it has the focus.
        help: Read<G, &'static str>,
    },
}

impl<G: GameData> RowValue<G> {
    /// An on-or-off row: `get` says whether it is on, `set` turns it on or
    /// off.
    pub fn toggle(
        get: impl Fn(&Ctx<G>) -> bool + 'static,
        set: impl Fn(&mut Ctx<G>, bool) -> bool + 'static,
    ) -> Self {
        RowValue::Toggle {
            get: Rc::new(get),
            set: Rc::new(set),
        }
    }

    /// A row of one of `values`: `get` says which it shows, `set` puts one
    /// in.
    pub fn choice(
        values: impl Fn(&Ctx<G>) -> Vec<&'static str> + 'static,
        get: impl Fn(&Ctx<G>) -> usize + 'static,
        set: impl Fn(&mut Ctx<G>, usize) -> bool + 'static,
    ) -> Self {
        RowValue::Choice {
            values: Rc::new(values),
            get: Rc::new(get),
            set: Rc::new(set),
            shown: None,
        }
    }

    /// A row of one of `values`, as [`choice`](Self::choice) is, that
    /// shows what `shown` says rather than the text of its value's key: a
    /// value with a number in it.
    pub fn choice_shown(
        values: impl Fn(&Ctx<G>) -> Vec<&'static str> + 'static,
        get: impl Fn(&Ctx<G>) -> usize + 'static,
        set: impl Fn(&mut Ctx<G>, usize) -> bool + 'static,
        shown: impl Fn(&Ctx<G>) -> String + 'static,
    ) -> Self {
        RowValue::Choice {
            values: Rc::new(values),
            get: Rc::new(get),
            set: Rc::new(set),
            shown: Some(Rc::new(shown)),
        }
    }

    /// A row of one of the names `values` gives, shown as written: `get`
    /// says which it shows, `set` puts one in. A game that labels a
    /// machine translation builds its own language row with it, on
    /// [`Ctx::languages_offered`].
    pub fn names(
        values: impl Fn(&Ctx<G>) -> Vec<String> + 'static,
        get: impl Fn(&Ctx<G>) -> usize + 'static,
        set: impl Fn(&mut Ctx<G>, usize) -> bool + 'static,
    ) -> Self {
        RowValue::Names {
            values: Rc::new(values),
            get: Rc::new(get),
            set: Rc::new(set),
        }
    }

    /// A volume row: `get` reads the volume, `set` sets it.
    pub fn volume(
        get: impl Fn(&Ctx<G>) -> u8 + 'static,
        set: impl Fn(&mut Ctx<G>, u8) -> bool + 'static,
    ) -> Self {
        RowValue::Volume {
            get: Rc::new(get),
            set: Rc::new(set),
        }
    }

    /// A row Confirm does `confirm` on, showing `value` beside its label
    /// and `help` while it has the focus.
    pub fn action(
        value: impl Fn(&Ctx<G>) -> Option<String> + 'static,
        confirm: impl Fn(&mut Ctx<G>) -> RowAction<G> + 'static,
        help: impl Fn(&Ctx<G>) -> &'static str + 'static,
    ) -> Self {
        RowValue::Action {
            value: Rc::new(value),
            confirm: Rc::new(confirm),
            help: Rc::new(help),
        }
    }
}

/// What Confirm on an [`RowValue::Action`] row does.
#[non_exhaustive]
pub enum RowAction<G: GameData> {
    /// Opens a screen over the options.
    Open(Box<dyn Screen<G>>),
    /// Asks first.
    Ask(Question<G>),
    /// Nothing can be done here: the denied sound, and this message under
    /// the panel if there is one.
    Refuse(Option<&'static str>),
}

/// A yes/no question asked before something that can't be taken back with
/// one key ([`Ask::yes_no`] while it is open).
#[non_exhaustive]
pub struct Question<G: GameData> {
    /// The text key of the question; also what names it
    /// ([`OptionsScreen::asking`]).
    pub key: &'static str,
    /// Does it, on a yes: the text key of the message to show.
    pub yes: Run<G, &'static str>,
}

impl<G: GameData> Clone for Question<G> {
    fn clone(&self) -> Self {
        Self {
            key: self.key,
            yes: Rc::clone(&self.yes),
        }
    }
}

impl<G: GameData> fmt::Debug for Question<G> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // check-text: not player text, the type name for Debug
        f.debug_tuple("Question").field(&self.key).finish()
    }
}

impl<G: GameData> Question<G> {
    /// The question of the text key `key`, doing `yes` on a yes.
    pub fn new(key: &'static str, yes: impl Fn(&mut Ctx<G>) -> &'static str + 'static) -> Self {
        Self {
            key,
            yes: Rc::new(yes),
        }
    }

    /// The question as it is asked: yes on Confirm, no on Cancel, its keys
    /// named under it ([`QUESTION_ANSWERS`]), keyed [`QUESTION_WIDGET`].
    pub fn ask(&self) -> Ask<bool> {
        Ask::yes_no(self.key, QUESTION_ANSWERS).keyed(QUESTION_WIDGET)
    }
}

impl<G: GameData> OptionRow<G> {
    /// A row labelled by the text key `key`, showing `value`.
    pub fn new(key: &'static str, value: RowValue<G>) -> Self {
        Self {
            key,
            value,
            starts_group: false,
            unsaved: false,
        }
    }

    /// The same row, first of a group: a blank row comes before it.
    #[must_use]
    pub fn starting_group(mut self) -> Self {
        self.starts_group = true;
        self
    }

    /// The same row, whose value isn't one of the settings: the screen
    /// keeps it or puts it back itself on leaving.
    #[must_use]
    pub fn unsaved(mut self) -> Self {
        self.unsaved = true;
        self
    }

    /// A row labelled by the text key `key` of one of `values`, each a
    /// value of a setting and the text key it shows: `get` reads the value
    /// in use, `set` puts one in and says whether anything changed. The
    /// cursor's keys step through them in order, stopping at the ends, and
    /// Confirm goes round. A value `get` gives that isn't among them shows
    /// as the first. Inside a `vec!` of rows, name the game
    /// (`OptionRow::<MyGame>::choice`) if a closure reads the game's own
    /// settings or data.
    ///
    /// ```
    /// # use shuyi_ui::screens::options::OptionRow;
    /// # use shuyi_ui::toy::Toy;
    /// #[derive(Debug, Clone, Copy, PartialEq)]
    /// enum Pace {
    ///     Calm,
    ///     Steady,
    ///     Brisk,
    /// }
    /// const PACES: &[(Pace, &str)] = &[
    ///     (Pace::Calm, "options.value.calm"),
    ///     (Pace::Steady, "options.value.steady"),
    ///     (Pace::Brisk, "options.value.brisk"),
    /// ];
    /// let row = OptionRow::<Toy>::choice(
    ///     "options.row.pace",
    ///     PACES,
    ///     |ctx| {
    ///         let speed = usize::from(ctx.settings().game.speed);
    ///         PACES.get(speed).map_or(Pace::Steady, |&(pace, _)| pace)
    ///     },
    ///     |ctx, pace| ctx.preview_settings(|s| s.game.speed = pace as u8),
    /// );
    /// # let _ = row;
    /// ```
    pub fn choice<T: Copy + PartialEq + 'static>(
        key: &'static str,
        values: &'static [(T, &'static str)],
        get: impl Fn(&Ctx<G>) -> T + 'static,
        set: impl Fn(&mut Ctx<G>, T) -> bool + 'static,
    ) -> Self {
        Self::new(
            key,
            RowValue::choice(
                move |_| values.iter().map(|&(_, text)| text).collect(),
                move |ctx| {
                    let now = get(ctx);
                    values.iter().position(|&(v, _)| v == now).unwrap_or(0)
                },
                move |ctx, i| values.get(i).is_some_and(|&(v, _)| set(ctx, v)),
            ),
        )
    }

    /// The speed text is revealed at ([`TextSpeed`], in the settings).
    pub fn text_speed() -> Self {
        Self::choice(
            "options.row.text_speed",
            &TEXT_SPEEDS,
            |ctx| ctx.settings().text_speed,
            |ctx, speed| ctx.preview_settings(|s| s.text_speed = speed),
        )
    }

    /// The most frames a second the platform shows (the frame cap, in the
    /// settings), labelled Frame rate ([`FRAME_CAP_ROW`]): it steps through
    /// the game's choices
    /// ([`GameSettings::FRAME_CAP_CHOICES`]), each shown as "60 FPS"
    /// ([`FPS_KEY`](crate::frame_cap::FPS_KEY)) or "Unlimited"
    /// ([`UNLIMITED_KEY`](crate::frame_cap::UNLIMITED_KEY)). A cap that
    /// isn't among them (set in code) shows as it is, and steps from the
    /// first. The platform applies a change from the next frame, before
    /// the player keeps it.
    pub fn frame_cap() -> Self {
        Self::new(
            FRAME_CAP_ROW,
            RowValue::choice_shown(
                |_| {
                    let choices = <G::Settings as GameSettings>::FRAME_CAP_CHOICES;
                    choices.iter().map(|cap| cap.key()).collect()
                },
                |ctx| {
                    let choices = <G::Settings as GameSettings>::FRAME_CAP_CHOICES;
                    let cap = ctx.settings().frame_cap;
                    choices.iter().position(|&c| c == cap).unwrap_or(0)
                },
                |ctx, i| {
                    let choices = <G::Settings as GameSettings>::FRAME_CAP_CHOICES;
                    let cap = choices.get(i).copied();
                    ctx.preview_settings(|s| s.frame_cap = cap.unwrap_or(s.frame_cap))
                },
                |ctx| ctx.settings().frame_cap.name(ctx),
            ),
        )
    }

    /// How the frame fills the window ([`ScaleMode`], in the settings),
    /// labelled Picture ([`SCALE_ROW`]): sharp pixels at a whole scale, or
    /// the whole screen filled. It shows the one in use
    /// ([`Ctx::scale_mode`]). Stepping to the game's own
    /// ([`GameData::default_scale`]) is no pick, so the settings are then
    /// as they were ([`Settings::scale`](crate::settings::Settings::scale)
    /// is `None`). A device that shows its display 1:1 has no use for the
    /// row.
    pub fn scale() -> Self {
        Self::choice(SCALE_ROW, &SCALE_MODES, Ctx::scale_mode, |ctx, picked| {
            let own = ctx.game.default_scale();
            ctx.preview_settings(|s| s.scale = Some(picked).filter(|&m| m != own))
        })
    }

    /// The language screen text is shown in (in the settings), labelled
    /// Language ([`LANGUAGE_ROW`]): it steps through the languages the
    /// game offers, each by its own name ([`Ctx::languages_offered`]: the
    /// source, then the packs; the debug language only with debug tools),
    /// shows the language in use (the first tag of its chain that is
    /// offered), and sets [`Settings::language`](crate::settings::Settings::language)
    /// as a preview: every screen changes at once, and Discard puts it
    /// back.
    pub fn language() -> Self {
        Self::new(
            LANGUAGE_ROW,
            RowValue::<G>::names(
                |ctx| {
                    let offered = ctx.languages_offered().into_iter();
                    offered.map(|(_, name)| name).collect()
                },
                |ctx| {
                    let offered = ctx.languages_offered();
                    let chain = ctx.game.lang().chain(&ctx.lang);
                    chain
                        .iter()
                        .find_map(|tag| offered.iter().position(|(code, _)| code == tag))
                        .unwrap_or(0)
                },
                |ctx, i| {
                    let Some((code, _)) = ctx.languages_offered().into_iter().nth(i) else {
                        return false;
                    };
                    ctx.preview_settings(|s| s.language = Some(code))
                },
            ),
        )
    }

    /// The colors the game draws with, labelled Colors ([`THEME_ROW`]): it
    /// steps through the palette the game starts with, then its themes by
    /// name ([`GameData::named_themes`]; on the short path, the files of
    /// `themes/`), and sets
    /// [`Settings::named_theme`](crate::settings::Settings::named_theme) as
    /// a preview: the frame changes at once. Each shows the text
    /// `theme.<name>` (`theme.default` for the first), or its bare name
    /// where the game's text has none.
    pub fn theme() -> Self {
        Self::new(
            THEME_ROW,
            RowValue::<G>::names(
                |ctx| {
                    let themes = ctx.game.named_themes();
                    let names = core::iter::once(FIRST_THEME).chain(themes);
                    names.map(|name| theme_label(ctx, name)).collect()
                },
                |ctx| {
                    let picked = ctx.settings().named_theme.as_deref();
                    let names = ctx.game.named_themes();
                    let at = names.iter().position(|&name| Some(name) == picked);
                    at.map_or(0, |i| i + 1)
                },
                |ctx, i| {
                    let names = ctx.game.named_themes();
                    let picked = i.checked_sub(1).and_then(|i| names.get(i));
                    let picked = picked.map(|&name| name.to_owned());
                    ctx.preview_settings(|s| s.named_theme = picked)
                },
            ),
        )
    }

    /// Whether the game fills the screen (in the settings). The options
    /// screen leaves it out where the game isn't in a window
    /// ([`OptionsScreen::rows`]).
    pub fn fullscreen() -> Self {
        Self::new(
            FULLSCREEN_ROW,
            RowValue::toggle(
                |ctx| ctx.settings().fullscreen,
                |ctx, on| ctx.preview_settings(|s| s.fullscreen = on),
            ),
        )
    }

    /// Whether the frame shows the frames a second in its top-right corner
    /// (in the settings,
    /// [`Settings::show_frame_rate`](crate::settings::Settings::show_frame_rate)).
    pub fn show_frame_rate() -> Self {
        Self::new(
            SHOW_FRAME_RATE_ROW,
            RowValue::toggle(
                |ctx| ctx.settings().show_frame_rate,
                |ctx, on| ctx.preview_settings(|s| s.show_frame_rate = on),
            ),
        )
    }

    /// How big the text is (in the settings,
    /// [`Settings::text_size`](crate::settings::Settings::text_size)): one
    /// of the sizes the game offers ([`GameData::text_sizes`]), each by its
    /// label. The frame has it from the next drawing on, and Discard puts
    /// it back. The options screen leaves the row out where there is one
    /// size ([`OptionsScreen::rows`]).
    pub fn text_size() -> Self {
        Self::new(
            TEXT_SIZE_ROW,
            RowValue::choice(
                |ctx| ctx.text_sizes().iter().map(|size| size.label).collect(),
                |ctx| {
                    let picked = usize::from(ctx.settings().text_size);
                    // Past the list, the first is drawn.
                    if picked < ctx.text_sizes().len() {
                        picked
                    } else {
                        0
                    }
                },
                |ctx, i| {
                    let picked = u8::try_from(i).unwrap_or(0);
                    ctx.preview_settings(|s| s.text_size = picked)
                },
            ),
        )
    }

    /// How loud everything plays: the [`MASTER`] group's volume (in the
    /// settings).
    pub fn master_volume() -> Self {
        Self::new(
            "options.row.master_volume",
            RowValue::volume(
                |ctx| ctx.volume(MASTER),
                |ctx, v| ctx.preview_volume(MASTER, v),
            ),
        )
    }

    /// How loud the music plays: the [`MUSIC`] group's volume (in the
    /// settings). A game's own sound group gets its row the same way, with
    /// its id, in the game's rows:
    ///
    /// ```
    /// # use shuyi_ui::screens::options::{OptionRow, RowValue};
    /// # use shuyi_ui::toy::Toy;
    /// const AMBIENCE: &str = "ambience";
    /// let row = OptionRow::<Toy>::new(
    ///     "options.row.ambience_volume",
    ///     RowValue::volume(|ctx| ctx.volume(AMBIENCE), |ctx, v| {
    ///         ctx.preview_volume(AMBIENCE, v)
    ///     }),
    /// );
    /// # let _ = row;
    /// ```
    pub fn music_volume() -> Self {
        Self::new(
            "options.row.music_volume",
            RowValue::volume(
                |ctx| ctx.volume(MUSIC),
                |ctx, v| ctx.preview_volume(MUSIC, v),
            ),
        )
    }

    /// How loud the sounds play: the [`SFX`] group's volume (in the
    /// settings), which the menus' sounds are under too.
    pub fn sound_volume() -> Self {
        Self::new(
            "options.row.sound_volume",
            RowValue::volume(|ctx| ctx.volume(SFX), |ctx, v| ctx.preview_volume(SFX, v)),
        )
    }

    /// How loud the menus' sounds play: the [`UI`] group's volume (in the
    /// settings), under the sound volume.
    pub fn ui_volume() -> Self {
        Self::new(
            "options.row.ui_volume",
            RowValue::volume(|ctx| ctx.volume(UI), |ctx, v| ctx.preview_volume(UI, v)),
        )
    }

    /// The volume rows most games show, in order: master, music, sound and
    /// voice.
    pub fn volumes() -> Vec<Self> {
        vec![
            Self::master_volume(),
            Self::music_volume(),
            Self::sound_volume(),
            Self::voice_volume(),
        ]
    }

    /// Whether voice clips play (in the settings). Turning it off stops
    /// the voice that is playing.
    pub fn voices() -> Self {
        Self::new(
            "options.row.voices",
            RowValue::toggle(
                |ctx| ctx.settings().voices,
                |ctx, on| ctx.preview_settings(|s| s.voices = on),
            ),
        )
    }

    /// How loud voice clips play: the [`VOICE`] group's volume (in the
    /// settings).
    pub fn voice_volume() -> Self {
        Self::new(
            "options.row.voice_volume",
            RowValue::volume(
                |ctx| ctx.volume(VOICE),
                |ctx, v| ctx.preview_volume(VOICE, v),
            ),
        )
    }

    /// How much the frame moves on its own ([`Motion`], in the settings):
    /// Full or Reduced.
    pub fn motion() -> Self {
        Self::choice(
            "options.row.motion",
            &MOTIONS,
            |ctx| ctx.settings().motion,
            |ctx, motion| ctx.preview_settings(|s| s.motion = motion),
        )
    }

    /// How strongly the frame shakes, 0 to
    /// [`MAX_SHAKE_STRENGTH`] (in the settings): a slider, as a volume's.
    pub fn shake_strength() -> Self {
        Self::new(
            "options.row.shake_strength",
            RowValue::volume(
                |ctx| ctx.settings().shake_strength,
                |ctx, v| ctx.preview_settings(|s| s.shake_strength = v.min(MAX_SHAKE_STRENGTH)),
            ),
        )
    }

    /// Whether the frame may flash at full strength (in the settings).
    pub fn flashing() -> Self {
        Self::new(
            "options.row.flashing",
            RowValue::toggle(
                |ctx| ctx.settings().flashing,
                |ctx, on| ctx.preview_settings(|s| s.flashing = on),
            ),
        )
    }

    /// Puts every setting back to its default but the layout, asking
    /// first; kept or thrown away on leaving, like any change.
    pub fn restore_defaults() -> Self {
        Self::new(
            "options.row.restore_defaults",
            RowValue::action(
                |_| None,
                |_| {
                    RowAction::Ask(Question::new("options.question.restore", |ctx| {
                        ctx.preview_settings(|s| *s = s.restored());
                        RESTORED_MESSAGE
                    }))
                },
                |_| "options.help.restore",
            ),
        )
    }

    /// Whether the cursor's left and right keys change its value.
    pub fn is_setting(&self) -> bool {
        !matches!(self.value, RowValue::Action { .. })
    }

    /// The text key of the help line while it has the focus.
    fn help(&self, ctx: &Ctx<G>) -> &'static str {
        match &self.value {
            RowValue::Toggle { .. } | RowValue::Choice { .. } | RowValue::Names { .. } => {
                HELP_CHANGE
            }
            RowValue::Volume { .. } => HELP_VOLUME,
            RowValue::Action { help, .. } => help(ctx),
        }
    }

    /// The value it shows now, as an index: a choice's, on (1) or off (0),
    /// the volume; `None` for a row that only does something.
    fn index(&self, ctx: &Ctx<G>) -> Option<usize> {
        match &self.value {
            RowValue::Toggle { get, .. } => Some(usize::from(get(ctx))),
            RowValue::Choice { get, .. } | RowValue::Names { get, .. } => Some(get(ctx)),
            RowValue::Volume { get, .. } => Some(usize::from(get(ctx))),
            RowValue::Action { .. } => None,
        }
    }

    /// Puts back the value [`index`](Self::index) said it had.
    fn put_back(&self, ctx: &mut Ctx<G>, index: usize) {
        match &self.value {
            RowValue::Toggle { set, .. } => {
                set(ctx, index == 1);
            }
            RowValue::Choice { set, .. } | RowValue::Names { set, .. } => {
                set(ctx, index);
            }
            RowValue::Volume { set, .. } => {
                set(ctx, u8::try_from(index).unwrap_or(MAX_VOLUME));
            }
            RowValue::Action { .. } => {}
        }
    }
}

/// What the Colors row shows for the theme `name`: the text
/// `theme.<name>`, or `name` where the game's text has none.
fn theme_label<G: GameData>(ctx: &Ctx<G>, name: &str) -> String {
    let key = format!("theme.{name}");
    if ctx.game.lang().has(&key) {
        ctx.text(&key).to_owned()
    } else {
        name.to_owned()
    }
}

/// Steps a row of `n` values (a [`RowValue::Choice`] or
/// [`RowValue::Names`]) whose `get` and `set` these are, one on
/// (`forward`) or back, `wrap` going round: whether anything changed.
fn step_values<G: GameData>(
    ctx: &mut Ctx<G>,
    n: usize,
    get: &dyn Fn(&Ctx<G>) -> usize,
    set: &dyn Fn(&mut Ctx<G>, usize) -> bool,
    forward: bool,
    wrap: bool,
) -> bool {
    let to = stepped_index(n, get(ctx), forward, wrap);
    set(ctx, to)
}

/// `n` values' index one step after (`forward`) or before `current`,
/// stopping at the ends (`wrap`: going round instead).
fn stepped_index(n: usize, current: usize, forward: bool, wrap: bool) -> usize {
    if n == 0 {
        return current;
    }
    let mut cursor = ListCursor::new(n).at(current);
    cursor.step(forward, wrap, |_| true);
    cursor.focus()
}

/// `all`'s value one step after (`forward`) or before `current`, stopping
/// at the ends (`wrap`: going round instead). A value not in `all` steps
/// from the first.
pub fn stepped<T: Copy + PartialEq>(all: &[T], current: T, forward: bool, wrap: bool) -> T {
    let i = all.iter().position(|&v| v == current).unwrap_or(0);
    let to = stepped_index(all.len(), i, forward, wrap);
    all.get(to).copied().unwrap_or(current)
}

/// A volume one slider step ([`VOLUME_STEP`]) up or down, within 0 to
/// [`MAX_VOLUME`].
fn stepped_volume(volume: u8, forward: bool) -> u8 {
    if forward {
        volume.saturating_add(VOLUME_STEP).min(MAX_VOLUME)
    } else {
        volume.saturating_sub(VOLUME_STEP)
    }
}

/// The box that takes a volume's exact number. From the keyboard the
/// digits are typed (the game's keys do nothing meanwhile; the text box's
/// fixed keys finish, delete and cancel). Opened with a controller button
/// or a click it holds the volume, and the cursor and the arrows round it
/// step it by one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NumberBox {
    /// What is typed so far (in a stepped box, the number).
    digits: String,
    /// Whether it is stepped: a controller or a click opened it.
    stepped: bool,
}

impl NumberBox {
    /// The number in the box, at most [`MAX_VOLUME`]; `None` while empty.
    pub fn value(&self) -> Option<u8> {
        let typed: u32 = self.digits.parse().ok()?;
        Some(u8::try_from(typed.min(u32::from(MAX_VOLUME))).unwrap_or(MAX_VOLUME))
    }

    /// The digits in the box.
    pub fn digits(&self) -> &str {
        &self.digits
    }
}

/// An answer to the question asked on leaving with changes
/// ([`LEAVE_QUESTION`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LeaveChoice {
    /// Save the changes and leave.
    Keep,
    /// Put every setting back as it was when the screen opened, and leave.
    Discard,
    /// Stay on the screen.
    Back,
}

impl LeaveChoice {
    /// Every answer, in the order shown.
    pub const ALL: [LeaveChoice; 3] = [LeaveChoice::Keep, LeaveChoice::Discard, LeaveChoice::Back];

    /// The text key of its name.
    pub const fn key(self) -> &'static str {
        match self {
            LeaveChoice::Keep => "options.leave.keep",
            LeaveChoice::Discard => "options.leave.discard",
            LeaveChoice::Back => "options.leave.back",
        }
    }

    /// The question asked on leaving with changes ([`LEAVE_QUESTION`]):
    /// every answer, focused on staying, which Cancel answers too, keyed
    /// [`LEAVE_WIDGET`].
    pub fn ask() -> Ask<LeaveChoice> {
        let answers = LeaveChoice::ALL.map(|choice| (choice, choice.key()));
        Ask::new(LEAVE_QUESTION, answers)
            .focused_on(LeaveChoice::Back)
            .cancelled_by(LeaveChoice::Back)
            .keyed(LEAVE_WIDGET)
    }
}

/// The game's rows, as they are now: the ones `ctx` shows, top to bottom.
pub type Rows<G> = Rc<dyn Fn(&Ctx<G>) -> Vec<OptionRow<G>>>;

/// What paints the screen's view: [`glyph::paint`], or the game's own
/// ([`OptionsScreen::painted_by`]).
pub type Paint<G> = fn(&Ctx<G>, &OptionsView, &mut GlyphBuffer);

/// The options screen. Cancel and the Back mark close it, asking first if
/// anything changed.
pub struct OptionsScreen<G: GameData> {
    /// The game's rows.
    rows: Rows<G>,
    /// What paints the view.
    paint: Paint<G>,
    /// The focused row's key; the first row's until the cursor moves.
    row: Option<&'static str>,
    /// The profile in use when the screen opened, and its settings as they
    /// were (taken on the screen's first frame, and again when another
    /// profile is in use), for Discard.
    opened_with: Option<(ProfileId, crate::settings::Settings<G::Settings>)>,
    /// The values of the rows that aren't settings, by key, when the
    /// screen opened (taken with `opened_with`), for Discard.
    opened_unsaved: Vec<(&'static str, usize)>,
    /// The question asked on leaving, while it is open.
    leaving: Option<Ask<LeaveChoice>>,
    /// The question open, if any, and how it is asked.
    asking: Option<(Question<G>, Ask<bool>)>,
    /// The volume box, while it is open on the focused volume row.
    typing: Option<NumberBox>,
    /// The text key of the message under the panel, if any.
    message: Option<&'static str>,
    /// The Back mark.
    back: BackMark,
}

impl<G: GameData> fmt::Debug for OptionsScreen<G> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // check-text: not player text, the type name for Debug
        f.debug_struct("OptionsScreen")
            .field("row", &self.row)
            .field("opened_unsaved", &self.opened_unsaved)
            .field("leaving", &self.leaving)
            .field("asking", &self.asking)
            .field("typing", &self.typing)
            .field("message", &self.message)
            .finish_non_exhaustive()
    }
}

impl<G: GameData> OptionsScreen<G> {
    /// Name reported by [`Screen::name`].
    pub const NAME: &str = "options";

    /// The screen of `rows`, its first row focused.
    pub fn new(rows: impl Fn(&Ctx<G>) -> Vec<OptionRow<G>> + 'static) -> Self {
        Self {
            rows: Rc::new(rows),
            paint: glyph::paint,
            row: None,
            opened_with: None,
            opened_unsaved: Vec::new(),
            leaving: None,
            asking: None,
            typing: None,
            message: None,
            back: BackMark::default(),
        }
    }

    /// The same screen with its view painted by `paint` instead of
    /// [`glyph::paint`]: a game's look for a device of its own.
    #[must_use]
    pub fn painted_by(mut self, paint: Paint<G>) -> Self {
        self.paint = paint;
        self
    }

    /// The same screen focused on the row `key` (on the first row while
    /// that one isn't shown).
    #[must_use]
    pub fn focused_on(mut self, key: &'static str) -> Self {
        self.row = Some(key);
        self
    }

    /// The rows `ctx` shows, top to bottom: the game's, less the
    /// Fullscreen row ([`OptionRow::fullscreen`]'s key) where the game
    /// isn't in a window ([`PlatformFacts::windowed`]): a device that is
    /// always full screen; and less the Text size row
    /// ([`OptionRow::text_size`]'s key) where there is one size
    /// ([`Ctx::text_sizes`]).
    ///
    /// [`PlatformFacts::windowed`]: crate::PlatformFacts::windowed
    pub fn rows(&self, ctx: &Ctx<G>) -> Vec<OptionRow<G>> {
        let mut rows = (self.rows)(ctx);
        if !ctx.platform.windowed {
            rows.retain(|row| row.key != FULLSCREEN_ROW);
        }
        if ctx.text_sizes().len() < 2 {
            rows.retain(|row| row.key != TEXT_SIZE_ROW);
        }
        rows
    }

    /// The focused row's key (`""` with no rows).
    pub fn focus(&self, ctx: &Ctx<G>) -> &'static str {
        let rows = self.rows(ctx);
        let shown = |key| rows.iter().any(|r| r.key == key);
        match self.row {
            Some(key) if shown(key) => key,
            _ => rows.first().map_or("", |r| r.key),
        }
    }

    /// The focused row.
    fn focused_row(&self, ctx: &Ctx<G>) -> Option<OptionRow<G>> {
        let key = self.focus(ctx);
        self.rows(ctx).into_iter().find(|r| r.key == key)
    }

    /// The key of the question open, if any.
    pub fn asking(&self) -> Option<&'static str> {
        self.asking.as_ref().map(|(question, _)| question.key)
    }

    /// The answer in focus while the question asked on leaving with
    /// changes is open.
    pub fn leaving(&self) -> Option<LeaveChoice> {
        self.leaving.as_ref().and_then(Ask::focus)
    }

    /// Whether any setting, or any row that isn't one, differs from when
    /// the screen opened (the layout aside: it is saved when picked).
    pub fn changed(&self, ctx: &Ctx<G>) -> bool {
        self.opened_with.as_ref().is_some_and(|(_, opened)| {
            let opened = opened.clone().with_layout_of(ctx.settings());
            opened != *ctx.settings() || self.unsaved_changed(ctx)
        })
    }

    /// Whether a row that isn't a setting shows another value than when the
    /// screen opened.
    fn unsaved_changed(&self, ctx: &Ctx<G>) -> bool {
        let rows = self.rows(ctx);
        self.opened_unsaved.iter().any(|&(key, was)| {
            rows.iter()
                .find(|r| r.key == key)
                .is_some_and(|r| r.index(ctx) != Some(was))
        })
    }

    /// The volume box, while it is open.
    pub fn typing(&self) -> Option<&NumberBox> {
        self.typing.as_ref()
    }

    /// The text key of the message under the panel, if any.
    pub fn message(&self) -> Option<&str> {
        self.message
    }

    /// What `row` shows beside its name. (The volume box, while open, is
    /// the screen's: [`view`](Self::view).)
    pub fn value(ctx: &Ctx<G>, row: &OptionRow<G>) -> ValueView {
        let words = |text: String| ValueView::Text {
            text,
            adjustable: row.is_setting(),
        };
        match &row.value {
            RowValue::Toggle { get, .. } => {
                words(ctx.text(ON_OFF[usize::from(get(ctx))]).to_owned())
            }
            RowValue::Choice {
                shown: Some(shown), ..
            } => words(shown(ctx)),
            RowValue::Choice { values, get, .. } => {
                let values = values(ctx);
                match values.get(get(ctx)).or(values.first()) {
                    Some(key) => words(ctx.text(key).to_owned()),
                    // Nothing to choose from: nothing to show.
                    None => ValueView::None,
                }
            }
            RowValue::Names { values, get, .. } => {
                let values = values(ctx);
                // A name it says it has no such value of: its first.
                let name = values.get(get(ctx)).or(values.first()).cloned();
                name.map_or(ValueView::None, words)
            }
            RowValue::Volume { get, .. } => ValueView::Volume {
                level: get(ctx),
                max: MAX_VOLUME,
            },
            RowValue::Action { value, .. } => value(ctx).map_or(ValueView::None, words),
        }
    }

    /// The screen as it is now, as plain data for a skin to paint
    /// ([`glyph::paint`]): every row with its name and value, the row in
    /// focus, the volume box if it is open, the message, the question and
    /// the help line, all in the player's language and naming their keys.
    pub fn view(&self, ctx: &Ctx<G>) -> OptionsView {
        let focus = self.focus(ctx);
        let rows = self.rows(ctx).into_iter().map(|row| {
            let focused = row.key == focus;
            let value = match self.typing.as_ref().filter(|_| focused) {
                Some(typing) => ValueView::NumberBox {
                    digits: typing.digits.clone(),
                    typing: !typing.stepped,
                },
                None => Self::value(ctx, &row),
            };
            RowView {
                key: row.key,
                label: ctx.text(row.key).to_owned(),
                value,
                focused,
                starts_group: row.starts_group,
            }
        });
        OptionsView {
            title: ctx.text(TITLE).to_owned(),
            rows: rows.collect(),
            message: self.message.map(|key| ctx.text(key).to_owned()),
            question: self.asking.as_ref().map(|(_, ask)| ask.view(ctx)),
            leaving: self.leaving.as_ref().map(|ask| ask.view(ctx)),
            help: self.help(ctx),
            box_marks: self
                .typing
                .as_ref()
                .filter(|b| b.stepped && ctx.pointer_reaches())
                .map(|_| {
                    BoxMarksView::new(
                        ctx.text_or(DONE_KEY, YES_MARK),
                        ctx.text_or(CANCEL_KEY, NO_MARK),
                    )
                }),
            back: self.back.view(ctx),
        }
    }

    /// Moves the focus one row up or down, wrapping.
    fn move_row(&mut self, ctx: &mut Ctx<G>, down: bool) {
        let keys: Vec<_> = self.rows(ctx).iter().map(|r| r.key).collect();
        self.row = Some(stepped(&keys, self.focus(ctx), down, true));
        self.message = None;
        ctx.audio.menu(MenuSound::Move);
    }

    /// Steps the focused row's value one on (`forward`) or back; `wrap`
    /// goes round at the ends. If that changed anything, plays the move
    /// sound (at the new volume, for the sound volume).
    fn change(&mut self, ctx: &mut Ctx<G>, forward: bool, wrap: bool) {
        let Some(row) = self.focused_row(ctx) else {
            return;
        };
        let changed = match row.value {
            RowValue::Toggle { get, set } => {
                let to = stepped(&[false, true], get(ctx), forward, wrap);
                set(ctx, to)
            }
            RowValue::Choice {
                values, get, set, ..
            } => {
                let n = values(ctx).len();
                step_values(ctx, n, get.as_ref(), set.as_ref(), forward, wrap)
            }
            RowValue::Names { values, get, set } => {
                let n = values(ctx).len();
                step_values(ctx, n, get.as_ref(), set.as_ref(), forward, wrap)
            }
            RowValue::Volume { get, set } => {
                let to = stepped_volume(get(ctx), forward);
                set(ctx, to)
            }
            RowValue::Action { .. } => false,
        };
        if changed {
            self.message = None;
            ctx.audio.menu(MenuSound::Move);
        }
    }

    /// Opens the volume box on the focused volume row: empty, to type in;
    /// or, opened with a controller button or a click (`stepped`), holding
    /// the volume.
    fn open_box(&mut self, ctx: &mut Ctx<G>, volume: u8, stepped: bool) {
        let digits = if stepped {
            volume.to_string()
        } else {
            String::new()
        };
        self.typing = Some(NumberBox { digits, stepped });
        ctx.audio.menu(MenuSound::Select);
    }

    /// Closes the volume box. `keep`: its number becomes the volume (an
    /// empty box keeps the volume as it was).
    fn close_box(&mut self, ctx: &mut Ctx<G>, keep: bool) {
        let value = self.typing.take().and_then(|b| b.value()).filter(|_| keep);
        let Some(value) = value else {
            ctx.audio.menu(MenuSound::Cancel);
            return;
        };
        ctx.audio.menu(MenuSound::Select);
        let Some(RowValue::Volume { set, .. }) = self.focused_row(ctx).map(|r| r.value) else {
            return;
        };
        if set(ctx, value) {
            self.message = None;
            ctx.audio.menu(MenuSound::Move);
        }
    }

    /// Steps the number of the volume box one up or down.
    fn step_box(&mut self, ctx: &mut Ctx<G>, up: bool) {
        let Some(b) = &mut self.typing else { return };
        let now = b.value().unwrap_or(0);
        let to = if up {
            now.saturating_add(1).min(MAX_VOLUME)
        } else {
            now.saturating_sub(1)
        };
        if to != now {
            b.digits = to.to_string();
            ctx.audio.menu(MenuSound::Move);
        }
    }

    /// This frame's pointer while the volume box is open: a click on one of
    /// its marks, or outside it, which cancels. Returns whether it closed.
    fn point_box(&mut self, ctx: &mut Ctx<G>, pointer: Option<&PointerInput>) -> bool {
        let clicked = pointer.and_then(|p| p.clicked);
        match clicked.and_then(BoxMark::at) {
            Some(BoxMark::Down) => self.step_box(ctx, false),
            Some(BoxMark::Up) => self.step_box(ctx, true),
            Some(BoxMark::Done) => self.close_box(ctx, true),
            Some(BoxMark::Cancel) => self.close_box(ctx, false),
            None if clicked_outside(pointer, BOX_WIDGET) => self.close_box(ctx, false),
            None => {}
        }
        self.typing.is_none()
    }

    /// One frame of the volume box, its pointer aside.
    fn type_number(&mut self, ctx: &mut Ctx<G>, input: &FrameInput<G::Action>) {
        if self.typing.as_ref().is_some_and(|b| b.stepped) {
            for &action in &input.actions {
                let up = match action.ui() {
                    Some(UiAction::Up | UiAction::Right) => true,
                    Some(UiAction::Down | UiAction::Left) => false,
                    Some(UiAction::Confirm) => return self.close_box(ctx, true),
                    Some(UiAction::Cancel) => return self.close_box(ctx, false),
                    _ => continue,
                };
                self.step_box(ctx, up);
            }
            return;
        }
        for &c in input.text() {
            let Some(b) = &mut self.typing else { return };
            if c.is_ascii_digit() && b.digits.len() < MAX_DIGITS {
                b.digits.push(c);
            } else {
                ctx.audio.menu(MenuSound::Denied);
            }
        }
        for &chord in input.pressed_chords() {
            match text_key(chord) {
                Some(TextKey::Done) => return self.close_box(ctx, true),
                Some(TextKey::Cancel) => return self.close_box(ctx, false),
                Some(TextKey::Delete) => {
                    let Some(b) = &mut self.typing else { return };
                    if b.digits.pop().is_some() {
                        ctx.audio.menu(MenuSound::Cancel);
                    }
                }
                None => {}
            }
        }
    }

    /// Confirm on the focused row (`stepped`: with a controller button or
    /// a click, which can't type a number).
    fn confirm(&mut self, ctx: &mut Ctx<G>, stepped: bool) -> Transition<G> {
        self.message = None;
        let Some(row) = self.focused_row(ctx) else {
            return Transition::None;
        };
        match row.value {
            RowValue::Volume { get, .. } => {
                let volume = get(ctx);
                self.open_box(ctx, volume, stepped);
            }
            RowValue::Action { confirm, .. } => match confirm(ctx) {
                RowAction::Open(screen) => {
                    ctx.audio.menu(MenuSound::Select);
                    return Transition::Push(screen);
                }
                RowAction::Ask(question) => {
                    let ask = question.ask();
                    self.asking = Some((question, ask));
                    ctx.audio.menu(MenuSound::Select);
                }
                RowAction::Refuse(message) => {
                    self.message = message;
                    ctx.audio.menu(MenuSound::Denied);
                }
            },
            RowValue::Toggle { .. } | RowValue::Choice { .. } | RowValue::Names { .. } => {
                self.change(ctx, true, true);
            }
        }
        Transition::None
    }

    /// An action while a question is open: Confirm does it, Cancel backs
    /// out; either closes the question (and returns `true`). Nothing else
    /// does anything.
    fn answer(&mut self, ctx: &mut Ctx<G>, action: G::Action) -> bool {
        let Some((_, ask)) = &mut self.asking else {
            return true;
        };
        let Some(yes) = ask.handle(action, &mut ctx.audio) else {
            return false;
        };
        self.answer_with(ctx, yes);
        true
    }

    /// `yes` or no, answered to the open question (by a key or the
    /// pointer), which closes.
    fn answer_with(&mut self, ctx: &mut Ctx<G>, yes: bool) {
        let Some((question, _)) = self.asking.take() else {
            return;
        };
        if yes {
            self.message = Some((question.yes)(ctx));
            ctx.audio.menu(MenuSound::Select);
        } else {
            ctx.audio.menu(MenuSound::Cancel);
        }
    }

    /// Cancel on the rows: leaves, or with anything changed asks whether
    /// to keep the changes, focused on staying.
    fn leave(&mut self, ctx: &mut Ctx<G>) -> Transition<G> {
        if self.changed(ctx) {
            self.leaving = Some(LeaveChoice::ask());
            self.message = None;
            ctx.audio.menu(MenuSound::Select);
            return Transition::None;
        }
        ctx.audio.menu(MenuSound::Cancel);
        Transition::Pop
    }

    /// An action while the question asked on leaving is open: the cursor
    /// moves between the answers, Confirm picks one, Cancel stays. Returns
    /// the transition and whether the question closed.
    fn answer_leave(&mut self, ctx: &mut Ctx<G>, action: G::Action) -> (Transition<G>, bool) {
        let Some(ask) = &mut self.leaving else {
            return (Transition::None, true);
        };
        let Some(choice) = ask.handle(action, &mut ctx.audio) else {
            return (Transition::None, false);
        };
        (self.leave_with(ctx, choice), true)
    }

    /// `choice`, answered to the question asked on leaving (by a key or
    /// the pointer), which closes.
    fn leave_with(&mut self, ctx: &mut Ctx<G>, choice: LeaveChoice) -> Transition<G> {
        self.leaving = None;
        match choice {
            LeaveChoice::Keep => {
                if ctx.keep_settings().is_err() {
                    self.message = Some(NOT_SAVED_MESSAGE);
                    ctx.audio.menu(MenuSound::Denied);
                    return Transition::None;
                }
                ctx.audio.menu(MenuSound::Select);
                Transition::Pop
            }
            LeaveChoice::Discard => {
                if let Some((_, opened)) = self.opened_with.clone() {
                    // Saves only if something else was saved meanwhile;
                    // the screen closes either way.
                    let _ = ctx.restore_settings(&opened);
                    self.put_back_unsaved(ctx);
                }
                ctx.audio.menu(MenuSound::Cancel);
                Transition::Pop
            }
            LeaveChoice::Back => {
                ctx.audio.menu(MenuSound::Cancel);
                Transition::None
            }
        }
    }

    /// This frame's pointer, before its actions: an open question takes
    /// it alone; with no box or question open, hover focuses a row, a
    /// click on a row does what Confirm does on it (a volume's box opens
    /// holding the volume), one on its arrows what Left or Right does, and
    /// one on the Back mark what Cancel does.
    /// Returns the transition when what it did ends the frame's input (an
    /// answer, or a click that opened a box, a question or a screen).
    fn point(&mut self, ctx: &mut Ctx<G>, pointer: Option<&PointerInput>) -> Option<Transition<G>> {
        let pointer = pointer?;
        if let Some(ask) = &mut self.leaving {
            let choice = ask.point(Some(pointer), &mut ctx.audio)?;
            return Some(self.leave_with(ctx, choice));
        }
        // (The volume box takes the frame before the pointer: `update`.)
        if let Some((_, ask)) = &mut self.asking {
            let yes = ask.point(Some(pointer), &mut ctx.audio)?;
            self.answer_with(ctx, yes);
            return Some(Transition::None);
        }
        if self.back.clicked(Some(pointer)) {
            return Some(self.leave(ctx));
        }
        let keys: Vec<_> = self.rows(ctx).iter().map(|r| r.key).collect();
        let at = |hit: Option<Hit>| {
            let hit = hit.filter(|h| h.widget == ROWS_WIDGET)?;
            let (i, part) = grid_cell(hit.item)?;
            Some((*keys.get(i)?, part))
        };
        if let Some((key, part)) = at(pointer.clicked) {
            self.row = Some(key);
            match part {
                0 => {
                    let transition = self.confirm(ctx, true);
                    let opened = self.asking.is_some() || self.typing.is_some();
                    if opened || !matches!(transition, Transition::None) {
                        return Some(transition);
                    }
                }
                1 | 2 => self.change(ctx, part == 2, false),
                _ => {}
            }
            return None;
        }
        if pointer.moved
            && let Some((key, _)) = at(pointer.over)
            && key != self.focus(ctx)
        {
            self.row = Some(key);
            self.message = None;
            ctx.audio.menu(MenuSound::Move);
        }
        None
    }

    /// Puts each row that isn't a setting back as it was when the screen
    /// opened.
    fn put_back_unsaved(&self, ctx: &mut Ctx<G>) {
        for &(key, was) in &self.opened_unsaved {
            if let Some(row) = self.rows(ctx).into_iter().find(|r| r.key == key) {
                row.put_back(ctx, was);
            }
        }
    }

    /// The bottom help line, naming the keys of the active keymap (or
    /// their buttons, on a controller): what Confirm does on the focused
    /// row, if anything.
    pub fn help(&self, ctx: &Ctx<G>) -> StyledText {
        match &self.typing {
            // Typing: the text box's own keys.
            Some(b) if !b.stepped => text_keys_help(ctx),
            Some(_) => ctx.text_styled(HELP_NUMBER_PAD, &[]),
            None => {
                let key = if self.leaving.is_some() {
                    HELP_LEAVE
                } else if self.asking.is_some() {
                    HELP_QUESTION
                } else {
                    self.focused_row(ctx).map_or(HELP_CHANGE, |r| r.help(ctx))
                };
                ctx.text_styled(key, &[])
            }
        }
    }

    /// Takes what Discard puts back: on the first frame, and on the first
    /// after another profile came into use under the screen (switched on a
    /// screen opened from it), whose settings are its own.
    fn take_opened(&mut self, ctx: &Ctx<G>) {
        let profile = ctx.profiles().current();
        if matches!(&self.opened_with, Some((taken, _)) if *taken == profile) {
            return;
        }
        self.opened_with = Some((profile, ctx.settings().clone()));
        let rows = self.rows(ctx);
        let unsaved = rows.iter().filter(|r| r.unsaved);
        self.opened_unsaved = unsaved
            .filter_map(|r| Some((r.key, r.index(ctx)?)))
            .collect();
    }
}

impl<G: GameData> Screen<G> for OptionsScreen<G> {
    fn name(&self) -> &'static str {
        Self::NAME
    }

    /// Its rows, its questions and the volume box on a controller.
    fn actions(&self) -> Option<Vec<G::Action>> {
        Some(crate::input::ui_actions(crate::input::NAVIGATION))
    }

    fn update(&mut self, ctx: &mut Ctx<G>, input: &FrameInput<G::Action>) -> Transition<G> {
        self.take_opened(ctx);
        if self.typing.is_some() {
            // The game's keys do nothing while the box is open.
            if !self.point_box(ctx, input.pointer()) {
                self.type_number(ctx, input);
            }
            return Transition::None;
        }
        if let Some(transition) = self.point(ctx, input.pointer()) {
            return transition;
        }
        for &action in &input.actions {
            if self.leaving.is_some() {
                let (transition, closed) = self.answer_leave(ctx, action);
                if closed {
                    // The answer ends this frame's keys.
                    return transition;
                }
                continue;
            }
            if self.asking.is_some() {
                // The answer ends this frame's keys.
                if self.answer(ctx, action) {
                    break;
                }
                continue;
            }
            match action.ui() {
                Some(UiAction::Up) => self.move_row(ctx, false),
                Some(UiAction::Down) => self.move_row(ctx, true),
                Some(UiAction::Left) => self.change(ctx, false, false),
                Some(UiAction::Right) => self.change(ctx, true, false),
                Some(UiAction::Confirm) => {
                    let transition = self.confirm(ctx, input.pad_pressed());
                    if !matches!(transition, Transition::None) {
                        return transition;
                    }
                    if self.asking.is_some() || self.typing.is_some() {
                        // The key that asked isn't the answer, and the
                        // key that opened the box types nothing.
                        break;
                    }
                }
                Some(UiAction::Cancel) => {
                    let transition = self.leave(ctx);
                    if !matches!(transition, Transition::None) {
                        return transition;
                    }
                    // The key that asked isn't the answer.
                    break;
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
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod pointer_tests;
