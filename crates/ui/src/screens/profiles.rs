//! A player profiles screen: the profiles, the one in use marked, then a
//! row that adds one. It lets the people who share a computer each keep
//! their own settings and saves under a name, on the [`Ctx`] profile
//! functions ([`Ctx::add_profile`] and the rest).
//!
//! Confirm on a profile opens what can be done to it ([`ProfileAction`]):
//! use it, rename it, delete it (asking first, focus on No; never the only
//! profile). Adding asks for a name and uses the new profile; it starts
//! from the default options. Then the screen closes, or opens what the
//! game gives ([`ProfilesScreen::opening_after_add`]: its first-launch
//! setup, say). A name is typed on the keyboard or spelled on the letter
//! grid with a controller ([`crate::widgets::name_entry`]), up to
//! [`MAX_NAME_CHARS`], not another profile's. Cancel in a name box with a
//! name typed and not kept asks whether to keep it, throw it away or go
//! back, focus on going back.
//!
//! **Saves as files** (opt in; off by default).
//! [`exporting`](ProfilesScreen::exporting) adds the
//! [`Export`](UiAction::Export) action on a profile: a file the player
//! keeps, holding the profile's saves and options as a save bundle
//! ([`crate::storage::export`]). [`importing`](ProfilesScreen::importing)
//! adds [`Import`](UiAction::Import): the game's own import screen opens.
//! [`with_place`](ProfilesScreen::with_place) shows where the saves are,
//! and adds [`OpenFolder`](UiAction::OpenFolder). Each is declared only
//! where the platform says where it keeps the saves
//! ([`PlatformFacts::storage_place`](crate::PlatformFacts::storage_place));
//! the place line and the folder only where that is a folder. A game maps
//! its own actions to the three, and hands the screen the platform's
//! answer to an export ([`heard`](ProfilesScreen::heard)) from its system
//! hook.
//!
//! **The look is a skin.** This module says what the screen shows as a
//! [`ProfilesView`] ([`ProfilesScreen::view`]); [`glyph::paint`] draws it,
//! unless the game gives another painter ([`ProfilesScreen::painted_by`]).
//! Tests of what happened read the view or the profiles.
//!
//! **The pointer** works beside the keys (ADR-0134). With nothing open,
//! hover moves the focus to a row and a click does what Confirm does on
//! it. A box that is open takes the pointer instead, each under its own
//! widget key: the menu of what can be done ([`Menu::point_with_sound`]),
//! the name grid ([`NameEntry::point`]) and the two questions
//! ([`Ask::point`]); a click outside it does what Cancel does there, and
//! never reaches a row under it. In the typing box the pointer places the
//! caret and selects ([`NameBox::point`]).
//! The Back mark leaves, as Cancel does. [`glyph::paint`] records
//! the hit areas (its module says which), and a game's own painter records
//! the same.

pub mod glyph;
pub mod view;

use crate::prelude::*;
use crate::text::StyledText;
use core::fmt;
pub use view::{ActionsView, PlaceView, ProfilesView, RowView};

use shuyi_assets::keymap::{ActionSet, UiAction};
use shuyi_core::made::{ContentHash, Made};

use super::options::LeaveChoice;
use super::{BackMark, clicked_outside, text_keys_help};
use crate::audio::MenuSound;
use crate::ctx::{Ctx, GameData};
use crate::frame::glyph_buffer::GlyphBuffer;
use crate::frame::hit::{Hit, WidgetKey};
use crate::input::help_keys::{SEPARATOR, help_line_styled, key_name};
use crate::input::pointer::PointerInput;
use crate::platform_facts::StoragePlace;
use crate::player_files::{Folder, Offered};
use crate::profiles::{MAX_NAME_CHARS, MAX_PROFILES, ProfileError, ProfileId, ProfileStore};
use crate::screen::{FrameInput, Screen, Transition};
use crate::storage::bundle::SaveBundle;
use crate::storage::export::{ExportNotice, Exported, export_name};
use crate::widgets::name_entry::{self, NameBox, NameEntry, NameEvent, NameRules, finished};
use crate::widgets::{Ask, ListCursor, Menu, MenuEvent, MenuItem};

/// Text key ([`Ctx::text`]) of the screen title.
pub const TITLE: &str = "profile.title";
/// Text key of the words marking the profile in use.
pub const CURRENT: &str = "profile.current";
/// Text key of the row that adds a profile.
pub const ADD: &str = "profile.add";
/// Text key of the name box's title.
pub const NAME_BOX: &str = "profile.name_box";
/// Text key of the question asked before deleting, with `{name}`.
pub const DELETE_QUESTION: &str = "profile.question.delete";
/// Text key of the question asked on backing out of a name box.
pub const KEEP_QUESTION: &str = "profile.question.keep";
/// Text key of the message when the name is another profile's.
pub const NAME_TAKEN_MESSAGE: &str = "profile.message.name_taken";
/// Text key of the message when there are the most profiles already, with
/// `{n}`.
pub const TOO_MANY_MESSAGE: &str = "profile.message.too_many";
/// Text key of the message if the profiles couldn't be saved.
pub const NOT_SAVED_MESSAGE: &str = "profile.message.not_saved";
/// Text key of the help line on a profile.
pub const HELP_LIST: &str = "profile.help.list";
/// Text key of the help line on the row that adds one.
pub const HELP_ADD: &str = "profile.help.add";
/// Text key of the help line on the row that adds one, with the most
/// profiles already.
pub const HELP_NONE: &str = "profile.help.none";
/// Text key of the help line while a profile's actions are open.
pub const HELP_ACTIONS: &str = "profile.help.actions";
/// Text key of the help line while a question is open.
pub const HELP_QUESTION: &str = "profile.help.question";

/// Text key of the words before the folder of the saves, in the place line.
pub const PLACE: &str = "profile.place";
/// Text key of the word naming the export action in the help line.
pub const HELP_EXPORT: &str = "profile.help.export";
/// Text key of the word naming the import action in the help line.
pub const HELP_IMPORT: &str = "profile.help.import";
/// Text key of the word naming the open-folder action in the help line.
pub const HELP_OPEN_FOLDER: &str = "profile.help.open_folder";
/// Text key of the message once a file downloaded, with `{file}`.
pub const DOWNLOADED_MESSAGE: &str = "profile.message.downloaded";
/// Text key of the message once a file is written in the exports folder,
/// with `{file}`.
pub const WRITTEN_MESSAGE: &str = "profile.message.written";
/// Text key of the message if a profile couldn't be exported.
pub const EXPORT_FAILED_MESSAGE: &str = "profile.message.export_failed";

/// The widget key of the rows' hit areas: the default one.
const ROWS_WIDGET: WidgetKey = WidgetKey(0);
/// The widget key of the menu of what can be done to a profile.
pub const ACTIONS_WIDGET: WidgetKey = WidgetKey(1);
/// The widget key of the name grid.
pub const GRID_WIDGET: WidgetKey = WidgetKey(2);
/// The widget key of the question asked before deleting
/// ([`DeleteChoice::ask`]).
pub const DELETE_WIDGET: WidgetKey = WidgetKey(3);
/// The widget key of the question asked on backing out of a name box.
pub const KEEP_WIDGET: WidgetKey = WidgetKey(4);
/// The widget key of a name box, typed in or the grid: the frame round it
/// ([`Hit::OUTSIDE`]) and the box ([`Hit::AREA`]).
pub const NAME_WIDGET: WidgetKey = WidgetKey(5);

/// What a profile's name may hold: letters and digits (the engine names a
/// profile `Player 2`), up to [`MAX_NAME_CHARS`].
pub const NAME_RULES: NameRules = NameRules {
    max_chars: MAX_NAME_CHARS,
    digits: true,
};

/// One row of the screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RowKind {
    /// A profile.
    Profile(ProfileId),
    /// Adds a profile.
    Add,
}

/// What can be done to a profile.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ProfileAction {
    /// Use it (not offered for the one in use).
    Switch,
    /// Rename it.
    Rename,
    /// Delete it (not offered for the only profile).
    Delete,
}

impl ProfileAction {
    /// The text key of its name.
    pub const fn key(self) -> &'static str {
        match self {
            ProfileAction::Switch => "profile.action.switch",
            ProfileAction::Rename => "profile.action.rename",
            ProfileAction::Delete => "profile.action.delete",
        }
    }
}

/// An answer to the question asked before deleting.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeleteChoice {
    /// Delete it.
    Yes,
    /// Don't.
    No,
}

impl DeleteChoice {
    /// Every answer, in the order shown.
    pub const ALL: [DeleteChoice; 2] = [DeleteChoice::Yes, DeleteChoice::No];

    /// The text key of its name.
    pub const fn key(self) -> &'static str {
        match self {
            DeleteChoice::Yes => "profile.answer.yes",
            DeleteChoice::No => "profile.answer.no",
        }
    }

    /// The question asked before deleting ([`DELETE_QUESTION`]): focused
    /// on No, which Cancel answers too, keyed [`DELETE_WIDGET`].
    pub fn ask() -> Ask<DeleteChoice> {
        let answers = DeleteChoice::ALL.map(|choice| (choice, choice.key()));
        Ask::new(DELETE_QUESTION, answers)
            .focused_on(DeleteChoice::No)
            .cancelled_by(DeleteChoice::No)
            .keyed(DELETE_WIDGET)
    }
}

/// The question asked on backing out of a name box with a name typed
/// ([`KEEP_QUESTION`]): focused on going back, which Cancel answers too,
/// keyed [`KEEP_WIDGET`].
fn keep_question() -> Ask<LeaveChoice> {
    let answers = LeaveChoice::ALL.map(|choice| (choice, choice.key()));
    Ask::new(KEEP_QUESTION, answers)
        .focused_on(LeaveChoice::Back)
        .cancelled_by(LeaveChoice::Back)
        .keyed(KEEP_WIDGET)
}

/// What a name box is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NamePurpose {
    /// A new profile.
    Add,
    /// A new name for this profile.
    Rename(ProfileId),
}

/// Where the name is typed.
#[derive(Debug, Clone, PartialEq, Eq)]
enum NameInput {
    /// On the keyboard.
    Typing(NameBox),
    /// On the letter grid (a controller).
    Grid(NameEntry),
}

impl NameInput {
    fn name(&self) -> &str {
        match self {
            NameInput::Typing(b) => b.name(),
            NameInput::Grid(e) => e.name(),
        }
    }
}

/// An open name box.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Naming {
    purpose: NamePurpose,
    /// The name it opened with: the profile's, or nothing for a new one.
    original: String,
    input: NameInput,
    /// The question asked on backing out, while it is open.
    leaving: Option<Ask<LeaveChoice>>,
}

impl Naming {
    /// Whether a name is typed that isn't kept: not blank, and not the one
    /// the box opened with.
    fn unkept(&self) -> bool {
        finished(self.input.name()).is_some_and(|name| name != self.original)
    }
}

/// What paints the screen's view: [`glyph::paint`], or the game's own
/// ([`ProfilesScreen::painted_by`]).
pub type Paint<G> = fn(&Ctx<G>, &ProfilesView, &mut GlyphBuffer);

/// What opens once a profile is added and in use, in the screen's place
/// ([`ProfilesScreen::opening_after_add`]).
pub type AfterAdd<G> = fn(&mut Ctx<G>) -> Box<dyn Screen<G>>;

/// Makes the screen that opens to import a file
/// ([`ProfilesScreen::importing`]).
pub type OpenImport<G> = fn(&mut Ctx<G>) -> Box<dyn Screen<G>>;

/// Makes the stamp of an exported file ([`ProfilesScreen::stamped_by`]).
pub type Stamp<G> = fn(&Ctx<G>) -> Made;

/// What a screen offers of the saves as files, and what the platform has
/// for it.
struct Files<G: GameData> {
    /// The start of an exported file's name, once exporting is on.
    prefix: Option<String>,
    stamp: Option<Stamp<G>>,
    import: Option<OpenImport<G>>,
    place: bool,
    /// Whether the platform has files a player reaches.
    reachable: bool,
    /// The folder of the saves, where the platform has one.
    folder: Option<String>,
    notice: ExportNotice,
}

impl<G: GameData> Files<G> {
    fn new(ctx: &Ctx<G>) -> Self {
        let place = &ctx.platform.storage_place;
        Self {
            prefix: None,
            stamp: None,
            import: None,
            place: false,
            reachable: !place.is_unknown(),
            folder: match place {
                StoragePlace::Folder(path) => Some(path.clone()),
                _ => None,
            },
            notice: ExportNotice::new(),
        }
    }

    fn exports(&self) -> bool {
        self.reachable && self.prefix.is_some()
    }

    fn imports(&self) -> bool {
        self.reachable && self.import.is_some()
    }

    /// The folder to show and open, if the screen is asked to.
    fn shown_folder(&self) -> Option<&str> {
        self.folder.as_deref().filter(|_| self.place)
    }

    /// The actions of the three that are on.
    fn actions(&self) -> Vec<UiAction> {
        let on = [
            (self.exports(), UiAction::Export),
            (self.imports(), UiAction::Import),
            (self.shown_folder().is_some(), UiAction::OpenFolder),
        ];
        on.into_iter()
            .filter_map(|(on, action)| on.then_some(action))
            .collect()
    }
}

/// The profiles, the one in use marked, and a row to add one. Cancel or
/// the Back mark closes it.
pub struct ProfilesScreen<G: GameData> {
    /// What paints the view.
    paint: Paint<G>,
    /// What opens once a profile is added, if anything.
    after_add: Option<AfterAdd<G>>,
    /// The focused row: a profile's place in the list, or the list's
    /// length for the row that adds one.
    rows: ListCursor,
    /// The focused profile's actions, while open.
    actions: Option<Menu<ProfileAction>>,
    /// The name box, while open.
    naming: Option<Naming>,
    /// The profile asked about and the question, while the question asked
    /// before deleting is open.
    deleting: Option<(ProfileId, Ask<DeleteChoice>)>,
    /// The text key of the message under the panel, if any.
    message: Option<&'static str>,
    /// The saves as files.
    files: Files<G>,
    /// The Back mark.
    back: BackMark,
}

impl<G: GameData> fmt::Debug for ProfilesScreen<G> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // check-text: not player text, the type name for Debug
        f.debug_struct("ProfilesScreen")
            .field("rows", &self.rows)
            .field("actions", &self.actions)
            .field("naming", &self.naming)
            .field("deleting", &self.deleting)
            .field("message", &self.message)
            .field("notice", &self.files.notice)
            .finish_non_exhaustive()
    }
}

impl<G: GameData> ProfilesScreen<G> {
    /// Name reported by [`Screen::name`].
    pub const NAME: &str = "profiles";

    /// The screen focused on the profile in use.
    pub fn new(ctx: &Ctx<G>) -> Self {
        let profiles = ctx.profiles();
        let current = profiles
            .all()
            .iter()
            .position(|p| p.id == profiles.current());
        Self {
            paint: glyph::paint,
            after_add: None,
            rows: ListCursor::new(Self::rows(ctx).len()).at(current.unwrap_or(0)),
            actions: None,
            naming: None,
            deleting: None,
            message: None,
            files: Files::new(ctx),
            back: BackMark::default(),
        }
    }

    /// The same screen with the [`Export`](UiAction::Export) action on a
    /// profile: it offers the player a file holding the profile's saves,
    /// named `<prefix>-<name>-<n>.ron` ([`export_name`]).
    /// The file is stamped `prefix` with no content fingerprint unless
    /// [`stamped_by`](Self::stamped_by) says otherwise.
    #[must_use]
    pub fn exporting(mut self, prefix: impl Into<String>) -> Self {
        self.files.prefix = Some(prefix.into());
        self
    }

    /// The same screen stamping what it exports with `stamp`: the game's
    /// version and its content's fingerprint, which an import compares
    /// with its own build's.
    #[must_use]
    pub fn stamped_by(mut self, stamp: Stamp<G>) -> Self {
        self.files.stamp = Some(stamp);
        self
    }

    /// The same screen with the [`Import`](UiAction::Import) action, on a
    /// profile and on the row that adds one: it pushes the screen `open`
    /// makes, the game's own import screen.
    #[must_use]
    pub fn importing(mut self, open: OpenImport<G>) -> Self {
        self.files.import = Some(open);
        self
    }

    /// The same screen with a line saying where the saves are, and the
    /// [`OpenFolder`](UiAction::OpenFolder) action, where the platform
    /// keeps them in a folder.
    #[must_use]
    pub fn with_place(mut self) -> Self {
        self.files.place = true;
        self
    }

    /// The platform's answer to an export, from the game's system hook
    /// (`SystemEvent::FileOffered`): the screen says where the file went
    /// until the cursor moves.
    pub fn heard(&mut self, offered: &Offered) {
        self.files.notice.heard(offered);
    }

    /// What the last export said, while the screen shows it.
    pub fn exported(&self) -> Option<&Exported> {
        self.files.notice.shown()
    }

    /// The same screen with its view painted by `paint` instead of
    /// [`glyph::paint`]: a game's look for a device of its own.
    #[must_use]
    pub fn painted_by(mut self, paint: Paint<G>) -> Self {
        self.paint = paint;
        self
    }

    /// The same screen opening the screen `open` makes in its place once a
    /// profile is added (and in use), instead of closing: the game's
    /// first-launch setup for the new profile, say.
    #[must_use]
    pub fn opening_after_add(mut self, open: AfterAdd<G>) -> Self {
        self.after_add = Some(open);
        self
    }

    /// Every row, top to bottom.
    pub fn rows(ctx: &Ctx<G>) -> Vec<RowKind> {
        let profiles = ctx.profiles().all().iter();
        let mut rows: Vec<RowKind> = profiles.map(|p| RowKind::Profile(p.id)).collect();
        rows.push(RowKind::Add);
        rows
    }

    /// The focused row.
    pub fn focused(&self, ctx: &Ctx<G>) -> RowKind {
        let rows = Self::rows(ctx);
        rows.get(self.rows.focus()).copied().unwrap_or(RowKind::Add)
    }

    /// The focused profile, if a profile row is focused.
    fn focused_profile(&self, ctx: &Ctx<G>) -> Option<ProfileId> {
        match self.focused(ctx) {
            RowKind::Profile(id) => Some(id),
            RowKind::Add => None,
        }
    }

    /// What can be done to `id`: use it unless it is in use, rename it,
    /// delete it unless it is the only one.
    pub fn actions_for(ctx: &Ctx<G>, id: ProfileId) -> Vec<ProfileAction> {
        let profiles = ctx.profiles();
        let mut actions = Vec::new();
        if profiles.current() != id {
            actions.push(ProfileAction::Switch);
        }
        actions.push(ProfileAction::Rename);
        if profiles.all().len() > 1 {
            actions.push(ProfileAction::Delete);
        }
        actions
    }

    /// Whether another profile may be added.
    fn can_add(ctx: &Ctx<G>) -> bool {
        ctx.profiles().all().len() < MAX_PROFILES
    }

    /// What the name box is for, while it is open.
    pub fn naming(&self) -> Option<NamePurpose> {
        self.naming.as_ref().map(|n| n.purpose)
    }

    /// The name typed so far, while the name box is open.
    pub fn typed(&self) -> Option<&str> {
        self.naming.as_ref().map(|n| n.input.name())
    }

    /// The text key of the message under the panel, if any.
    pub fn message(&self) -> Option<&str> {
        self.message
    }

    /// The screen as it is now, as plain data for a skin to paint
    /// ([`glyph::paint`]).
    pub fn view(&self, ctx: &Ctx<G>) -> ProfilesView {
        let profiles = ctx.profiles();
        let can_add = Self::can_add(ctx);
        let focus = self.rows.focus();
        let rows = Self::rows(ctx).into_iter().enumerate().map(|(i, kind)| {
            let focused = i == focus;
            match kind {
                RowKind::Profile(id) => RowView {
                    kind,
                    label: profile_name(ctx, id),
                    current: id == profiles.current(),
                    focused,
                    enabled: true,
                },
                RowKind::Add => RowView {
                    kind,
                    label: ctx.text(ADD).to_owned(),
                    current: false,
                    focused,
                    enabled: can_add,
                },
            }
        });
        let actions = self.actions.as_ref().zip(self.focused_profile(ctx));
        let title = ctx.text(NAME_BOX);
        let (typing, grid) = match self.naming.as_ref().map(|n| &n.input) {
            Some(NameInput::Typing(b)) => (Some(b.view(ctx, title)), None),
            Some(NameInput::Grid(e)) => (None, Some(e.view(ctx, title))),
            None => (None, None),
        };
        let leaving = self.naming.as_ref().and_then(|n| n.leaving.as_ref());
        ProfilesView {
            title: ctx.text(TITLE).to_owned(),
            rows: rows.collect(),
            current_mark: ctx.text(CURRENT).to_owned(),
            actions: actions.map(|(menu, id)| ActionsView {
                title: profile_name(ctx, id),
                menu: menu.view(),
            }),
            typing,
            grid,
            leaving: leaving.map(|ask| ask.view(ctx)),
            deleting: self.deleting.as_ref().map(|(id, ask)| {
                let name = profile_name(ctx, *id);
                ask.view_with_keys(ctx, ctx.help_keys(), &[("name", &name)])
            }),
            message: self.said(ctx),
            help: self.help(ctx),
            back: self.back.view(ctx),
            place: self.files.shown_folder().map(|path| PlaceView {
                label: ctx.text(PLACE).to_owned(),
                path: path.to_owned(),
            }),
        }
    }

    /// The message under the panel: the screen's own, else where the last
    /// export went.
    fn said(&self, ctx: &Ctx<G>) -> Option<String> {
        if let Some(key) = self.message {
            return Some(match key {
                TOO_MANY_MESSAGE => ctx.text_with(key, &[("n", &MAX_PROFILES)]),
                key => ctx.text(key).to_owned(),
            });
        }
        self.files.notice.shown().map(|exported| match exported {
            Exported::Downloaded(file) => ctx.text_with(DOWNLOADED_MESSAGE, &[("file", file)]),
            Exported::Written(file) => ctx.text_with(WRITTEN_MESSAGE, &[("file", file)]),
            Exported::Failed => ctx.text(EXPORT_FAILED_MESSAGE).to_owned(),
        })
    }

    /// The bottom help line, naming the keys of the active keymap (or the
    /// text box's own keys while typing).
    pub fn help(&self, ctx: &Ctx<G>) -> StyledText {
        let key = match &self.naming {
            Some(n) if n.leaving.is_some() => HELP_QUESTION,
            Some(Naming {
                input: NameInput::Typing(_),
                ..
            }) => return text_keys_help(ctx),
            Some(_) => name_entry::HELP_GRID,
            None if self.deleting.is_some() => HELP_QUESTION,
            None if self.actions.is_some() => HELP_ACTIONS,
            None => match self.focused(ctx) {
                RowKind::Add if Self::can_add(ctx) => HELP_ADD,
                RowKind::Add => HELP_NONE,
                RowKind::Profile(_) => HELP_LIST,
            },
        };
        let mut line = ctx.text_styled(key, &[]);
        if self.naming.is_none() && self.deleting.is_none() && self.actions.is_none() {
            let files = self.file_hints(ctx);
            if !files.is_empty() {
                line.push_plain(SEPARATOR).append(&help_line_styled(&files));
            }
        }
        line
    }

    /// The help hints of the file actions that do something on the focused
    /// row, each with its key.
    fn file_hints<'a>(&self, ctx: &'a Ctx<G>) -> Vec<(Option<String>, &'a str)> {
        let on_profile = self.focused_profile(ctx).is_some();
        let actions = self.files.actions().into_iter();
        actions
            .filter_map(|ui| {
                let text = match ui {
                    UiAction::Export if on_profile => HELP_EXPORT,
                    UiAction::Import => HELP_IMPORT,
                    UiAction::OpenFolder => HELP_OPEN_FOLDER,
                    _ => return None,
                };
                let action = G::Action::for_ui(ui)?;
                Some((Some(key_name(ctx.help_keys(), action)), ctx.text(text)))
            })
            .collect()
    }

    /// Exports the focused profile, if the screen does that.
    fn export(&mut self, ctx: &mut Ctx<G>) {
        let Some(id) = self.focused_profile(ctx) else {
            return;
        };
        let Some(prefix) = self
            .files
            .prefix
            .as_deref()
            .filter(|_| self.files.exports())
        else {
            return;
        };
        let file = export_name(prefix, &profile_name(ctx, id), id, "");
        let made = match self.files.stamp {
            Some(stamp) => stamp(ctx),
            None => Made::new(prefix, ContentHash::default()),
        };
        self.message = None;
        let entries = ProfileStore::of(ctx.storage.computer_mut(), id).entries(|_| true);
        if let Ok(entries) = entries {
            ctx.offer_file(&file, SaveBundle::new(made, entries).to_text());
            self.files.notice.offered(file);
            ctx.audio.menu(MenuSound::Select);
        } else {
            self.files.notice.failed();
            ctx.audio.menu(MenuSound::Denied);
        }
    }

    /// A file action with the list on its own. `Some` when it opened the
    /// import screen.
    fn file_action(&mut self, ctx: &mut Ctx<G>, ui: UiAction) -> Option<Transition<G>> {
        match ui {
            UiAction::Export => self.export(ctx),
            UiAction::Import => {
                let open = self.files.import.filter(|_| self.files.imports())?;
                self.message = None;
                self.files.notice.clear();
                ctx.audio.menu(MenuSound::Select);
                return Some(Transition::Push(open(ctx)));
            }
            UiAction::OpenFolder if self.files.shown_folder().is_some() => {
                // The exports folder once a file was written there.
                let folder = match self.files.notice.shown() {
                    Some(Exported::Written(_)) => Folder::Exports,
                    _ => Folder::Storage,
                };
                ctx.open_storage_folder(folder);
                ctx.audio.menu(MenuSound::Select);
            }
            _ => {}
        }
        None
    }

    /// Opens the name box for `purpose`, starting from `name`: the letter
    /// grid if a controller button opened it (`pad`), on the pages of
    /// `ctx`'s language ([`Ctx::name_grid`]), else the typing box. It plays
    /// nothing: the key that opened it did.
    fn open_name(&mut self, ctx: &Ctx<G>, purpose: NamePurpose, name: &str, pad: bool) {
        let input = if pad {
            let grid = NameEntry::new(name, NAME_RULES).with_pages(ctx.name_grid().to_vec());
            NameInput::Grid(grid.keyed(GRID_WIDGET))
        } else {
            NameInput::Typing(NameBox::new(name, NAME_RULES).keyed(NAME_WIDGET))
        };
        self.naming = Some(Naming {
            purpose,
            original: name.to_owned(),
            input,
            leaving: None,
        });
    }

    /// Confirm on the list (`pad`: with a controller button).
    fn confirm(&mut self, ctx: &mut Ctx<G>, pad: bool) {
        match self.focused(ctx) {
            RowKind::Profile(id) => {
                let items = Self::actions_for(ctx, id)
                    .into_iter()
                    .map(|action| MenuItem::keyed(action.key()).with_value(action));
                self.actions = Some(Menu::new(items.collect()).keyed(ACTIONS_WIDGET));
                ctx.audio.menu(MenuSound::Select);
            }
            RowKind::Add if Self::can_add(ctx) => {
                self.open_name(ctx, NamePurpose::Add, "", pad);
                ctx.audio.menu(MenuSound::Select);
            }
            RowKind::Add => {
                self.message = Some(TOO_MANY_MESSAGE);
                ctx.audio.menu(MenuSound::Denied);
            }
        }
    }

    /// An action while the focused profile's actions are open.
    fn act(&mut self, ctx: &mut Ctx<G>, action: G::Action, pad: bool) -> Transition<G> {
        let event = match &mut self.actions {
            Some(menu) => menu.handle_with_sound(action, &mut ctx.audio),
            None => None,
        };
        self.act_on(ctx, event, pad)
    }

    /// What the actions menu's `event` (from a key or the pointer) does.
    fn act_on(
        &mut self,
        ctx: &mut Ctx<G>,
        event: Option<MenuEvent<ProfileAction>>,
        pad: bool,
    ) -> Transition<G> {
        let Some(id) = self.focused_profile(ctx) else {
            self.actions = None;
            return Transition::None;
        };
        match event {
            None => {}
            Some(MenuEvent::Cancelled) => self.actions = None,
            Some(MenuEvent::Chosen(chosen)) => {
                self.actions = None;
                match chosen {
                    ProfileAction::Switch => return Self::switch(ctx, id),
                    ProfileAction::Rename => {
                        let name = profile_name(ctx, id);
                        self.open_name(ctx, NamePurpose::Rename(id), &name, pad);
                    }
                    ProfileAction::Delete => self.deleting = Some((id, DeleteChoice::ask())),
                }
            }
        }
        Transition::None
    }

    /// Uses the profile `id` and closes the screen: what is under it then
    /// shows its options and saves.
    fn switch(ctx: &mut Ctx<G>, id: ProfileId) -> Transition<G> {
        // The switch happens even if the list can't be saved (the next
        // launch then opens on the profile used before).
        let _ = ctx.switch_profile(id);
        Transition::Pop
    }

    /// The message for `error`, refused by the profiles.
    fn refused(&mut self, ctx: &mut Ctx<G>, error: &ProfileError) {
        self.message = Some(match error {
            ProfileError::NameTaken => NAME_TAKEN_MESSAGE,
            ProfileError::TooMany => TOO_MANY_MESSAGE,
            _ => NOT_SAVED_MESSAGE,
        });
        ctx.audio.menu(MenuSound::Denied);
    }

    /// Keeps the name typed: adds the profile (then uses it and closes, or
    /// opens what the game gives) or renames one. A name the profiles
    /// refuse leaves the box open with a message.
    fn keep_name(&mut self, ctx: &mut Ctx<G>) -> Transition<G> {
        let Some(naming) = &self.naming else {
            return Transition::None;
        };
        let Some(name) = finished(naming.input.name()) else {
            ctx.audio.menu(MenuSound::Denied);
            return Transition::None;
        };
        match naming.purpose {
            NamePurpose::Rename(id) => {
                if let Err(e) = ctx.rename_profile(id, &name) {
                    self.refused(ctx, &e);
                    return Transition::None;
                }
            }
            NamePurpose::Add => match ctx.add_profile(&name) {
                Ok(id) => {
                    self.naming = None;
                    self.message = None;
                    let _ = ctx.switch_profile(id);
                    return match self.after_add {
                        Some(open) => Transition::Replace(open(ctx)),
                        None => Transition::Pop,
                    };
                }
                Err(e) => {
                    self.refused(ctx, &e);
                    return Transition::None;
                }
            },
        }
        self.naming = None;
        self.message = None;
        Transition::None
    }

    /// The name box asked to close (Cancel): with a name typed and not
    /// kept it asks first, focused on going back; otherwise it closes.
    fn cancel_name(&mut self, ctx: &mut Ctx<G>) {
        let Some(naming) = &mut self.naming else {
            return;
        };
        if naming.unkept() {
            naming.leaving = Some(keep_question());
            ctx.audio.menu(MenuSound::Select);
        } else {
            self.naming = None;
            self.message = None;
            ctx.audio.menu(MenuSound::Cancel);
        }
    }

    /// One frame of the name box (no question open).
    fn type_name(&mut self, ctx: &mut Ctx<G>, input: &FrameInput<G::Action>) -> Transition<G> {
        if clicked_outside(input.pointer(), NAME_WIDGET) {
            self.cancel_name(ctx);
            return Transition::None;
        }
        let Some(naming) = &mut self.naming else {
            return Transition::None;
        };
        let event = match &mut naming.input {
            NameInput::Typing(b) => {
                b.point(input.pointer(), ctx);
                b.handle(input, ctx)
            }
            NameInput::Grid(e) => {
                let mut event = e.point(input.pointer(), ctx);
                for &action in &input.actions {
                    if event != NameEvent::Open {
                        break;
                    }
                    event = e.handle(action, ctx);
                }
                event
            }
        };
        match event {
            NameEvent::Open => Transition::None,
            NameEvent::Done => self.keep_name(ctx),
            NameEvent::Cancel => {
                self.cancel_name(ctx);
                Transition::None
            }
        }
    }

    /// An action while the question asked on backing out of the name box
    /// is open: the cursor moves between the answers, Confirm picks one,
    /// Cancel goes back to the box. Returns the transition and whether the
    /// question closed.
    fn answer_leave(&mut self, ctx: &mut Ctx<G>, action: G::Action) -> (Transition<G>, bool) {
        let Some(ask) = self.naming.as_mut().and_then(|n| n.leaving.as_mut()) else {
            return (Transition::None, true);
        };
        let Some(choice) = ask.handle(action, &mut ctx.audio) else {
            return (Transition::None, false);
        };
        (self.leave_name_with(ctx, choice), true)
    }

    /// `choice`, answered to the question asked on backing out of the name
    /// box (by a key or the pointer), which closes.
    fn leave_name_with(&mut self, ctx: &mut Ctx<G>, choice: LeaveChoice) -> Transition<G> {
        if let Some(naming) = &mut self.naming {
            naming.leaving = None;
        }
        match choice {
            LeaveChoice::Keep => self.keep_name(ctx),
            LeaveChoice::Discard => {
                self.naming = None;
                self.message = None;
                ctx.audio.menu(MenuSound::Cancel);
                Transition::None
            }
            LeaveChoice::Back => {
                ctx.audio.menu(MenuSound::Cancel);
                Transition::None
            }
        }
    }

    /// An action while the question asked before deleting is open. Returns
    /// whether the question closed.
    fn answer_delete(&mut self, ctx: &mut Ctx<G>, action: G::Action) -> bool {
        let Some((_, ask)) = &mut self.deleting else {
            return true;
        };
        let Some(choice) = ask.handle(action, &mut ctx.audio) else {
            return false;
        };
        self.delete_with(ctx, choice);
        true
    }

    /// `choice`, answered to the question asked before deleting (by a key
    /// or the pointer), which closes.
    fn delete_with(&mut self, ctx: &mut Ctx<G>, choice: DeleteChoice) {
        let Some((id, _)) = self.deleting.take() else {
            return;
        };
        if choice == DeleteChoice::No {
            ctx.audio.menu(MenuSound::Cancel);
            return;
        }
        match ctx.delete_profile(id) {
            Ok(()) => {
                // Another profile is under the cursor now.
                self.files.notice.clear();
                ctx.audio.menu(MenuSound::Select);
            }
            Err(e) => self.refused(ctx, &e),
        }
        // A row fewer: the focus stays in the list. (The cursor learns the
        // new number of rows on the next move.)
        let profiles = ctx.profiles().all().len();
        self.rows = self
            .rows
            .clone()
            .at(self.rows.focus().min(profiles.saturating_sub(1)));
    }

    /// This frame's pointer, before its actions (the name box, which reads
    /// its own, aside). A box or a question open takes it alone: the menu
    /// of what can be done, or a question. With nothing open, hover moves
    /// the focus to a row and a click does what Confirm does on it (as
    /// from the keys). Returns the transition when what it did ends the
    /// frame's input (an answer, a choice, or a click that opened a box).
    fn point(&mut self, ctx: &mut Ctx<G>, pointer: Option<&PointerInput>) -> Option<Transition<G>> {
        let pointer = pointer?;
        if let Some(naming) = &mut self.naming {
            let choice = naming
                .leaving
                .as_mut()?
                .point(Some(pointer), &mut ctx.audio)?;
            return Some(self.leave_name_with(ctx, choice));
        }
        if let Some((_, ask)) = &mut self.deleting {
            let choice = ask.point(Some(pointer), &mut ctx.audio)?;
            self.delete_with(ctx, choice);
            return Some(Transition::None);
        }
        if let Some(menu) = &mut self.actions {
            if clicked_outside(Some(pointer), ACTIONS_WIDGET) {
                self.actions = None;
                ctx.audio.menu(MenuSound::Cancel);
                return Some(Transition::None);
            }
            let event = menu.point_with_sound(Some(pointer), &mut ctx.audio)?;
            return Some(self.act_on(ctx, Some(event), false));
        }
        if self.back.clicked(Some(pointer)) {
            ctx.audio.menu(MenuSound::Cancel);
            return Some(Transition::Pop);
        }
        let n = Self::rows(ctx).len();
        let row = |hit: Option<Hit>| {
            let hit = hit.filter(|h| h.widget == ROWS_WIDGET)?;
            let i = usize::try_from(hit.item()?).ok()?;
            (i < n).then_some(i)
        };
        if let Some(i) = row(pointer.clicked) {
            // Another row than the focused one moves the cursor.
            if i != self.rows.focus() {
                self.files.notice.clear();
            }
            self.rows.set_len(n);
            self.rows = core::mem::take(&mut self.rows).at(i);
            self.confirm(ctx, false);
            let opened = self.actions.is_some() || self.naming.is_some();
            return opened.then_some(Transition::None);
        }
        if pointer.moved
            && let Some(i) = row(pointer.over)
            && i != self.rows.focus()
        {
            self.rows.set_len(n);
            self.rows = core::mem::take(&mut self.rows).at(i);
            self.message = None;
            self.files.notice.clear();
            ctx.audio.menu(MenuSound::Move);
        }
        None
    }

    /// Moves the focus one row up or down, wrapping.
    fn move_row(&mut self, ctx: &mut Ctx<G>, down: bool) {
        self.rows.set_len(Self::rows(ctx).len());
        if self.rows.step(down, true, |_| true) {
            ctx.audio.menu(MenuSound::Move);
        }
        self.message = None;
        self.files.notice.clear();
    }
}

/// The name the player gave the profile `id` (empty if there is none).
fn profile_name<G: GameData>(ctx: &Ctx<G>, id: ProfileId) -> String {
    let profile = ctx.profiles().get(id);
    // check-text: not a data name (the player typed it)
    profile.map_or_default(|p| p.name.clone())
}

impl<G: GameData> Screen<G> for ProfilesScreen<G> {
    fn name(&self) -> &'static str {
        Self::NAME
    }

    /// Its rows, its menus and questions, the name grid, and the file
    /// actions that are on.
    fn actions(&self) -> Option<Vec<G::Action>> {
        let mut ui = crate::input::NAVIGATION.to_vec();
        ui.extend(self.files.actions());
        Some(crate::input::ui_actions(&ui))
    }

    fn update(&mut self, ctx: &mut Ctx<G>, input: &FrameInput<G::Action>) -> Transition<G> {
        let transition = self.frame(ctx, input);
        // Each frame that ends with the typing box open takes typed text,
        // whatever it did (opened it, refused a name, came back from the
        // question): the IME stays on while the box is open.
        let typing_box = self
            .naming
            .as_ref()
            .is_some_and(|n| n.leaving.is_none() && matches!(n.input, NameInput::Typing(_)));
        if typing_box && matches!(transition, Transition::None) {
            ctx.takes_text();
        }
        transition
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

impl<G: GameData> ProfilesScreen<G> {
    /// One frame of the screen ([`Screen::update`]).
    fn frame(&mut self, ctx: &mut Ctx<G>, input: &FrameInput<G::Action>) -> Transition<G> {
        let typing = self.naming.as_ref().is_some_and(|n| n.leaving.is_none());
        if typing {
            // The game's keys do nothing while the box is open (on the
            // grid they are its cursor, and the pointer spells on it).
            return self.type_name(ctx, input);
        }
        if let Some(transition) = self.point(ctx, input.pointer()) {
            return transition;
        }
        for &action in &input.actions {
            if self.naming.is_some() {
                let (transition, closed) = self.answer_leave(ctx, action);
                if closed {
                    // The answer ends this frame's keys.
                    return transition;
                }
                continue;
            }
            if self.deleting.is_some() {
                if self.answer_delete(ctx, action) {
                    break;
                }
                continue;
            }
            if self.actions.is_some() {
                let transition = self.act(ctx, action, input.pad_pressed());
                if !matches!(transition, Transition::None) {
                    return transition;
                }
                if self.actions.is_none() {
                    // The key that chose isn't the next box's.
                    break;
                }
                continue;
            }
            match action.ui() {
                Some(UiAction::Up) => self.move_row(ctx, false),
                Some(UiAction::Down) => self.move_row(ctx, true),
                Some(UiAction::Confirm) => {
                    self.confirm(ctx, input.pad_pressed());
                    // The key that opened something isn't its first.
                    if self.actions.is_some() || self.naming.is_some() {
                        break;
                    }
                }
                Some(UiAction::Cancel) => {
                    ctx.audio.menu(MenuSound::Cancel);
                    return Transition::Pop;
                }
                Some(ui) => {
                    if let Some(transition) = self.file_action(ctx, ui) {
                        return transition;
                    }
                }
                None => {}
            }
        }
        Transition::None
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod pointer_tests;

#[cfg(test)]
mod files_tests;
