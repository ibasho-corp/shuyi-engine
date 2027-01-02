//! [`BasicGame`]: a game on the short path (ADR-0036), described once for
//! its binary, its tools and its tests. It holds what the engine can't
//! read from the game's files: who it is ([`AppInfo`]), its files,
//! its first screen and, if it has them, its console, its own part,
//! every screen it can show, the modules it installs and its record of
//! its play for a crash report. From it come
//! its data ([`BasicGame::data`]), its context ([`BasicGame::ctx`]), its
//! [`Game`] and how a backend starts it ([`BasicGame::start`]), and, with
//! the `dialogue` feature, its dialogue preview for a writer
//! (`BasicGame::preview_start`).

use crate::alloc_prelude::*;
use alloc::{format, vec};
use core::fmt::{self, Debug};

use shuyi_assets::ContentError;
use shuyi_assets::bundle::{Bundle, Layer};
use shuyi_assets::format::{Formats, RegisterError};
use shuyi_assets::keymap::ActionSet;
use shuyi_assets::lang::{LangPack, SourceLang, pack_files};
use shuyi_assets::pack::Bake;
use shuyi_core::Made;
use shuyi_ui::basic::{BasicData, BasicReload, LANG_DIR, Own};
#[cfg(feature = "dialogue")]
use shuyi_ui::dialogue::preview::{DialogueFolder, DialoguePreview, PreviewGame};
use shuyi_ui::frame::ConsoleSpec;
use shuyi_ui::frame::console::ScaleMode;
use shuyi_ui::module::{Module, ModuleError};
use shuyi_ui::settings::{Background, GameSettings};
use shuyi_ui::{Ctx, Game, GameData, GameHooks, Screen};

use crate::app::{Card, CrashRecord, Progress, Start, SystemHook};
use crate::app_info::AppInfo;
use crate::arrivals::Arrivals;
use crate::platform::Look;

/// The screen a game on the short path starts on, made on its context.
pub type First<A, T, P = ()> =
    fn(&mut Ctx<BasicData<A, T, P>>) -> Box<dyn Screen<BasicData<A, T, P>>>;

/// Every screen a game on the short path can show, overlays on their own,
/// for the check that its controls fit each target.
pub type Screens<A, T, P = ()> =
    fn(&mut Ctx<BasicData<A, T, P>>) -> Vec<Box<dyn Screen<BasicData<A, T, P>>>>;

/// The modules a game on the short path installs, made on its context
/// each time its [`Game`] is, so a module can be made from the game's own
/// part (`ctx.game.own`): `|_| shuyi::enabled_modules()`, for those its
/// features turn on.
pub type Modules<A, T, P = ()> =
    fn(&Ctx<BasicData<A, T, P>>) -> Vec<Box<dyn Module<BasicData<A, T, P>>>>;

/// What adds a game's or its modules' formats to a set
/// ([`BasicGame::formats`]).
type AddFormats = fn(&mut Formats) -> Result<(), RegisterError>;

/// The console of a game that doesn't say: 48 × 24 cells of 8 × 16 pixels.
pub const BASIC_CONSOLE: ConsoleSpec = ConsoleSpec::text(48, 24);

/// A game on the short path: its data is a [`BasicData`] of actions `A`,
/// its own part `T`, read from one layer of files, and its own settings
/// `P` (`()`: none).
///
/// # Example
///
/// A game described once: who it is, its files, its first screen and every
/// screen it can show. Its binary runs it (`shuyi_app::run_game`); its
/// tools and its tests read the same description.
///
/// ```
/// use shuyi_platform::prelude::*;
///
/// type Data = BasicData<UiAction>;
///
/// /// A line of the game's text, until the player cancels.
/// struct Hello;
///
/// impl Screen<Data> for Hello {
///     fn name(&self) -> &'static str {
///         "hello"
///     }
///     fn actions(&self) -> Option<Vec<UiAction>> {
///         Some(vec![UiAction::Cancel])
///     }
///     fn update(&mut self, _: &mut Ctx<Data>, input: &FrameInput<UiAction>) -> Transition<Data> {
///         if input.actions.contains(&UiAction::Cancel) {
///             Transition::Quit
///         } else {
///             Transition::None
///         }
///     }
///     fn draw(&self, ctx: &Ctx<Data>, buf: &mut GlyphBuffer) {
///         let ink = ctx.palette.engine(EngineColor::Text);
///         let paper = ctx.palette.engine(EngineColor::Panel);
///         buf.print(1, 1, ctx.text("title.subtitle"), ink, paper);
///     }
/// }
///
/// # const EN: &[u8] = include_bytes!("../../ui/src/basic/template_en.ron");
/// # const ATLAS_PNG: &[u8] = include_bytes!("../../../templates/shuyi-default/base/crates/game/files/font/atlas.png");
/// # const ATLAS_RON: &[u8] = include_bytes!("../../../templates/shuyi-default/base/crates/game/files/font/atlas.ron");
/// # const KEYMAP: &[u8] = include_bytes!("../../../templates/shuyi-default/base/crates/game/files/keymap.ron");
/// # const PALETTE: &[u8] = include_bytes!("../../../templates/shuyi-default/base/crates/game/files/palette.ron");
/// // The game's files, by path: its English, font, keys and palette.
/// static FILES: &[(&str, &[u8])] = &[
///     ("en.ron", EN),
///     ("font/atlas.png", ATLAS_PNG),
///     ("font/atlas.ron", ATLAS_RON),
///     ("keymap.ron", KEYMAP),
///     ("palette.ron", PALETTE),
/// ];
///
/// /// Who the game is: its name, its id and its version.
/// const APP: AppInfo = AppInfo::new("Hello", "com.example.hello", "0.1.0");
///
/// fn game() -> BasicGame<UiAction> {
///     BasicGame::new(APP, Layer::table("files", FILES), |_| Box::new(Hello))
///         .screens(|_| vec![Box::new(Hello)])
///         .console(ConsoleSpec::text(40, 20))
/// }
///
/// assert_eq!(game().name(), "Hello");
/// // Its files read, and its context made from them.
/// let ctx = game().ctx().unwrap();
/// assert_eq!(ctx.text("title.subtitle"), "made with Shuyi Engine");
/// assert_eq!(ctx.console, ConsoleSpec::text(40, 20));
/// ```
pub struct BasicGame<A: ActionSet, T: Debug + 'static = (), P: GameSettings<Theme = ()> = ()> {
    app: AppInfo,
    files: Layer,
    /// Why its files couldn't be read, if they couldn't.
    unreadable: Option<&'static str>,
    /// A layer laid over `files`, if it has one.
    over: Option<Layer>,
    /// Its private files, read before every other layer, if it has them.
    private: Option<Layer>,
    own: Own<T>,
    /// What adds its formats, if it has its own.
    formats: Option<AddFormats>,
    first: First<A, T, P>,
    console: ConsoleSpec,
    screens: Option<Screens<A, T, P>>,
    modules: Option<Modules<A, T, P>>,
    crash_record: Option<CrashRecord<BasicData<A, T, P>>>,
    /// Whether a crash report holds its record in a build without debug
    /// tools too.
    record_in_release: bool,
    /// What it does without focus, if it says.
    background: Option<Background>,
    /// How its frame fills the window until the player picks, if it says.
    scale: Option<ScaleMode>,
    /// Its hook for the system's events, if it has one.
    on_system: Option<SystemHook<BasicData<A, T, P>>>,
    /// The screen over which a lost focus opens the pause menu, if it
    /// names one.
    pause_over: Option<&'static str>,
    /// What it says it is played with.
    played: Played,
    /// The language it is written in.
    written_in: fn() -> SourceLang,
}

/// What a game on the short path says it is played with.
#[derive(Debug, Clone, Copy)]
struct Played {
    /// Whether it takes a controller.
    controller: bool,
    /// Whether it takes a pointer.
    pointer: bool,
    /// Whether it is played with the pointer alone.
    pointer_only: bool,
}

/// What a game on the short path is painted with: its font and pictures.
fn look<A: ActionSet, T: Debug + 'static, P: GameSettings<Theme = ()>>(
    data: &BasicData<A, T, P>,
) -> Look<'_> {
    Look::new(&data.font, &data.images)
}

/// The steps of a load of the files in `bundle`: they wait until every one
/// has arrived ([`Arrivals::whole`]), the card counting them, then `load`
/// runs whole, in one step. Where nothing arrives in time that step is the
/// first, and gives no count.
fn once_arrived<G: GameData>(
    bundle: Bundle,
    load: impl FnOnce() -> Result<Game<G>, String>,
) -> impl FnMut() -> Progress<G> {
    let mut arrivals = Arrivals::whole(&bundle);
    let mut load = Some(load);
    move || {
        if let Some(wait) = arrivals.poll(&bundle) {
            return wait;
        }
        let past = || Err("the game's load ran past its end".to_owned());
        Progress::done(load.take().map_or_else(past, |load| load()))
    }
}

impl<A: ActionSet, P: GameSettings<Theme = ()>> BasicGame<A, (), P> {
    /// The game `app` (its name, and the storage its saves are kept
    /// under), its files in `files`, starting on the screen `first` makes.
    pub fn new(app: AppInfo, files: Layer, first: First<A, (), P>) -> Self {
        // No part of its own: there is none to read.
        Self::with_own(app, files, |_| Ok(()), first)
    }
}

impl<A: ActionSet, T: Debug + 'static, P: GameSettings<Theme = ()>> BasicGame<A, T, P> {
    /// As [`BasicGame::new`], for a game with a part of its own, which
    /// `own` reads from its files ([`BasicData::own`]).
    pub fn with_own(app: AppInfo, files: Layer, own: Own<T>, first: First<A, T, P>) -> Self {
        Self {
            app,
            files,
            unreadable: None,
            over: None,
            private: None,
            own,
            formats: None,
            first,
            console: BASIC_CONSOLE,
            screens: None,
            modules: None,
            crash_record: None,
            record_in_release: false,
            background: None,
            scale: None,
            on_system: None,
            pause_over: None,
            played: Played {
                controller: true,
                pointer: true,
                pointer_only: false,
            },
            written_in: SourceLang::default,
        }
    }

    /// The same game, written in the language `source` gives, English until
    /// said: its `en.ron` is in that language, and `lang/` holds the others,
    /// English among them if it has one.
    ///
    /// ```
    /// use shuyi_assets::lang::{LangCode, SourceLang};
    ///
    /// // `BasicGame::written_in(french)`
    /// fn french() -> SourceLang {
    ///     SourceLang::new(LangCode::new("fr").expect("a tag"), "Français")
    /// }
    /// assert_eq!(french().code.as_str(), "fr");
    /// ```
    #[must_use]
    pub fn written_in(mut self, source: fn() -> SourceLang) -> Self {
        self.written_in = source;
        self
    }

    /// The same game, reading with the formats and import settings `add`
    /// adds to the engine's ([`BasicData::formats`]): its own, or a
    /// module's (`[package.metadata.shuyi]`'s `formats`). None until said,
    /// and a second call replaces the first's; a game with several adds them
    /// all in one function. Its data, its bake and its one-bit skin read with
    /// [`format_set`](Self::format_set), so a file of a registered format or
    /// section is read the same everywhere; an error `add` gives is a
    /// problem of each. The languages (`en.ron` and `lang/`) are read with
    /// the engine's own formats, whatever `add` adds.
    ///
    /// Its own part is read by a function that gets the bundle alone
    /// ([`Own`]): one that reads a file of such a format asks the game for
    /// the set.
    ///
    /// ```
    /// use shuyi_platform::prelude::*;
    /// use shuyi_assets::format::{Formats, RegisterError};
    /// use shuyi_assets::image::PngInfo;
    ///
    /// /// What a module's `formats` does: here, PNG under its own id.
    /// fn module(formats: &mut Formats) -> Result<(), RegisterError> {
    ///     formats.replace(PngInfo).map(drop)
    /// }
    ///
    /// # struct Hello;
    /// # impl Screen<BasicData<UiAction>> for Hello {
    /// #     fn name(&self) -> &'static str { "hello" }
    /// #     fn update(&mut self, _: &mut Ctx<BasicData<UiAction>>, _: &FrameInput<UiAction>)
    /// #         -> Transition<BasicData<UiAction>> { Transition::None }
    /// #     fn draw(&self, _: &Ctx<BasicData<UiAction>>, _: &mut GlyphBuffer) {}
    /// # }
    /// const APP: AppInfo = AppInfo::new("Hello", "com.example.hello", "0.1.0");
    /// static FILES: &[(&str, &[u8])] = &[];
    /// let game: BasicGame<UiAction> =
    ///     BasicGame::new(APP, Layer::table("files", FILES), |_| Box::new(Hello))
    ///         .formats(module);
    /// assert!(game.format_set().is_ok());
    /// ```
    #[must_use]
    pub fn formats(mut self, add: fn(&mut Formats) -> Result<(), RegisterError>) -> Self {
        self.formats = Some(add);
        self
    }

    /// What [`formats`](Self::formats) was given, to add to a set that
    /// starts from other formats than [`format_set`](Self::format_set)'s.
    pub fn added_formats(&self) -> Option<AddFormats> {
        self.formats
    }

    /// The formats it reads with: [`BasicData::formats`], then what
    /// [`formats`](Self::formats) adds; or why that couldn't be added.
    pub fn format_set(&self) -> Result<Formats, Vec<ContentError>> {
        let mut formats = BasicData::<A, T, P>::formats();
        if let Some(add) = self.formats {
            add(&mut formats).map_err(|e| {
                let message = format!("the game's formats (BasicGame::formats): {e}");
                vec![ContentError::new(self.files.name, message)]
            })?;
        }
        Ok(formats)
    }

    /// The same game, doing `policy` without focus ([`Start::background`]):
    /// until said, its settings' [`GameSettings::BACKGROUND`]. `()`'s keeps
    /// it running with its sound, at no more than 30 frames a second; a type
    /// of the game's own has no cap there unless it says one. A policy said
    /// here keeps the cap only if it has one
    /// ([`Background::with_frame_cap`]).
    ///
    /// [`GameSettings::BACKGROUND`]: shuyi_ui::settings::GameSettings::BACKGROUND
    #[must_use]
    pub fn background(mut self, policy: Background) -> Self {
        self.background = Some(policy);
        self
    }

    /// The same game, its frame filling the window by `mode` until the
    /// player picks ([`OptionRow::scale`]): its loading card, its first
    /// frame and "Restore defaults". Until said, its settings'
    /// [`GameSettings::DEFAULT_SCALE`], a whole scale
    /// ([`ScaleMode::Integer`]) unless they say otherwise. A game says it
    /// in one place: its files don't load ([`data`](Self::data)) when both
    /// its settings and this do. Its `shuyi.ron`'s targets say the same
    /// `scale`.
    ///
    /// [`OptionRow::scale`]: shuyi_ui::screens::options::OptionRow::scale
    /// [`GameSettings::DEFAULT_SCALE`]: shuyi_ui::settings::GameSettings::DEFAULT_SCALE
    #[must_use]
    pub fn scale(mut self, mode: ScaleMode) -> Self {
        self.scale = Some(mode);
        self
    }

    /// The same game, with `hook` its hook for the system's events
    /// ([`Start::on_system`]; none until said): on
    /// [`FocusLost`](crate::SystemEvent::FocusLost) it may open a pause menu.
    #[must_use]
    pub fn on_system(mut self, hook: SystemHook<BasicData<A, T, P>>) -> Self {
        self.on_system = Some(hook);
        self
    }

    /// The same game, where the window losing focus while the screen named
    /// `screen` is on top (its stage) opens the engine's pause menu over it
    /// ([`Start::pause_on_focus_lost`]; nothing until said). The screen
    /// reads the menu's [`RunChoice`] as it is uncovered.
    ///
    /// [`RunChoice`]: shuyi_ui::screens::run::RunChoice
    #[must_use]
    pub fn pause_on_focus_lost(mut self, screen: &'static str) -> Self {
        self.pause_over = Some(screen);
        self
    }

    /// The same game, taking no controller: one played with a mouse and
    /// keys alone ([`GameData::takes_controller`], which its data then
    /// answers `false`). Where the platform has a keyboard, help text
    /// names keys, the Key bindings screen has no controller side and
    /// leaving it needs only a key for each required action. `shuyi check
    /// --target` refuses it a target with no keyboard (`SH3027`). A button
    /// its keymap file still binds keeps acting.
    ///
    /// [`GameData::takes_controller`]: shuyi_ui::GameData::takes_controller
    #[must_use]
    pub fn no_controller(mut self) -> Self {
        self.played.controller = false;
        self
    }

    /// The same game, taking no pointer: one played with keys or a
    /// controller alone ([`GameData::takes_pointer`], which its data then
    /// answers `false`). A click, the wheel and the other mouse buttons do
    /// nothing in it and no hand is shown. `shuyi check --target` refuses it
    /// a touch-screen target with neither a keyboard nor a table of buttons.
    ///
    /// [`GameData::takes_pointer`]: shuyi_ui::GameData::takes_pointer
    #[must_use]
    pub fn no_pointer(mut self) -> Self {
        self.played.pointer = false;
        self
    }

    /// The same game, played with the pointer alone: every screen of it is
    /// played by clicking or tapping ([`GameData::is_pointer_only`], which
    /// its data then answers `true`). No action needs a key, so its keymap
    /// file may bind each to `[]`, and it takes no controller. `shuyi check
    /// --target` refuses it a target with neither a pointer nor a touch
    /// screen. Said beside [`no_pointer`](Self::no_pointer), its data
    /// doesn't load: nothing would play it.
    ///
    /// [`GameData::is_pointer_only`]: shuyi_ui::GameData::is_pointer_only
    #[must_use]
    pub fn pointer_only(mut self) -> Self {
        self.played.pointer_only = true;
        self
    }

    /// The same game on `console` ([`BASIC_CONSOLE`] until said).
    #[must_use]
    pub fn console(mut self, console: ConsoleSpec) -> Self {
        self.console = console;
        self
    }

    /// The same game, with `screens` every screen it can show (its first
    /// alone until said).
    #[must_use]
    pub fn screens(mut self, screens: Screens<A, T, P>) -> Self {
        self.screens = Some(screens);
        self
    }

    /// The same game, with the modules `modules` makes on its context
    /// installed in its [`Game`] (none until said).
    #[must_use]
    pub fn modules(mut self, modules: Modules<A, T, P>) -> Self {
        self.modules = Some(modules);
        self
    }

    /// The same game, with `hook` its record of its play in a crash
    /// report ([`Start::crash_record`]; none until said).
    #[must_use]
    pub fn crash_record(mut self, hook: CrashRecord<BasicData<A, T, P>>) -> Self {
        self.crash_record = Some(hook);
        self
    }

    /// The same game, with its record of its play in a crash report in a
    /// build without debug tools too, where the panic at a frame named by
    /// `SHUYI_PANIC_AT_FRAME` is honoured as well. Until said, only a build
    /// with debug tools adds the record: together they write the game's
    /// state on demand, which a shipped game gives anyone who runs it.
    #[must_use]
    pub fn crash_record_in_release(mut self) -> Self {
        self.record_in_release = true;
        self
    }

    /// Whether its crash reports hold its record in a build without debug
    /// tools too ([`crash_record_in_release`](Self::crash_record_in_release)).
    pub fn records_play_in_release(&self) -> bool {
        self.record_in_release
    }

    /// Who it is.
    pub fn app(&self) -> AppInfo {
        self.app
    }

    /// Its name: the window's title and the loading card's line.
    pub fn name(&self) -> &'static str {
        self.app.name
    }

    /// The name its saves are kept under.
    pub fn storage_name(&self) -> &'static str {
        self.app.storage
    }

    /// How its frame fills the window until the player picks
    /// ([`scale`](Self::scale)).
    pub fn scale_mode(&self) -> ScaleMode {
        self.scale.unwrap_or(P::DEFAULT_SCALE)
    }

    /// Why its scale is said twice, if it is: by its settings, with another
    /// default than the engine's, and by [`scale`](Self::scale).
    // check-text: not player text, an error for the game's author
    fn scale_said_twice(&self) -> Option<String> {
        let said = P::DEFAULT_SCALE;
        let here = self.scale?;
        (said != <() as GameSettings>::DEFAULT_SCALE).then(|| {
            format!(
                "the scale is said twice: GameSettings::DEFAULT_SCALE is {said:?} and \
                 BasicGame::scale is {here:?}; keep one"
            )
        })
    }

    /// Why nothing plays it, if it says so: with the pointer alone, and
    /// with no pointer.
    // check-text: not player text, an error for the game's author
    fn played_by_nothing(&self) -> Option<&'static str> {
        (self.played.pointer_only && !self.played.pointer).then_some(
            "the game says BasicGame::pointer_only and BasicGame::no_pointer: nothing would \
             play it; keep one",
        )
    }

    /// The console it starts on.
    pub fn console_spec(&self) -> ConsoleSpec {
        self.console
    }

    /// The same game, whose files couldn't be read, for `why`: its data is
    /// that one problem, which the platform shows in place of the game. A
    /// packed build whose pack beside the program is missing says so here
    /// (`shuyi_app::pack_beside_program`).
    #[must_use]
    pub fn files_unreadable(mut self, why: &'static str) -> Self {
        self.unreadable = Some(why);
        self
    }

    /// The same game with `layer` laid over its files: a folder on disk
    /// (`shuyi_app::watched_layer`, `cargo shuyi run --watch`), or a mod.
    #[must_use]
    pub fn over(mut self, layer: Layer) -> Self {
        self.over = Some(layer);
        self
    }

    /// The same game with `layer` as its private files (ADR-0111): files it
    /// may not hand out, kept in a second repository checked out beside its
    /// own. `layer` is marked private ([`Layer::private`]) and read before
    /// every other layer, so a file there replaces the public one at its
    /// path, also the one of a folder laid [`over`](Self::over) the files
    /// (`cargo shuyi run --watch`'s), and a file only there is added. A
    /// second call replaces the first's layer.
    #[must_use]
    pub fn private(mut self, layer: Layer) -> Self {
        self.private = Some(layer.private());
        self
    }

    /// Its files, as a bundle of their one layer, under the one laid
    /// [`over`](Self::over) them if it has one, under its
    /// [`private`](Self::private) files if it has them.
    pub fn bundle(&self) -> Bundle {
        let layers = self.private.into_iter().chain(self.over);
        Bundle::new(layers.chain([self.files]).collect())
    }

    /// Its data from its files, or every problem of every file; or why its
    /// files couldn't be read at all
    /// ([`files_unreadable`](Self::files_unreadable)); or that both its
    /// settings and [`scale`](Self::scale) say how it fills the window.
    pub fn data(&self) -> Result<BasicData<A, T, P>, Vec<ContentError>> {
        if let Some(why) = self.unreadable {
            return Err(vec![ContentError::new(self.files.name, why)]);
        }
        if let Some(why) = self.scale_said_twice() {
            return Err(vec![ContentError::new(self.files.name, why)]);
        }
        if let Some(why) = self.played_by_nothing() {
            return Err(vec![ContentError::new(self.files.name, why)]);
        }
        let formats = self.format_set()?;
        let source = (self.written_in)();
        let data = BasicData::load_in(self.bundle(), self.console, self.own, formats, source)?;
        let data = data.scale(self.scale_mode());
        let data = if self.played.controller {
            data
        } else {
            data.no_controller()
        };
        let data = if self.played.pointer {
            data
        } else {
            data.no_pointer()
        };
        Ok(if self.played.pointer_only {
            data.pointer_only()
        } else {
            data
        })
    }

    /// Its context, in its keymap file's first layout
    /// ([`BasicData`]'s [default layout](shuyi_ui::GameData::default_layout));
    /// or every problem of its files, one per line.
    pub fn ctx(&self) -> Result<Ctx<BasicData<A, T, P>>, String> {
        let data = self.data().map_err(|errors| {
            let lines: Vec<String> = errors.iter().map(ToString::to_string).collect();
            lines.join("\n")
        })?;
        Ctx::new(data)
            .map_err(|missing| format!("the palette lacks colours: {}", missing.join(", ")))
    }

    /// The game on `ctx`, at its first screen, with its
    /// [`modules`](Self::modules) installed; or why one could not be. With
    /// debug tools on (in a build with them, [`shuyi_ui::DEBUG_TOOLS`], and
    /// on `ctx`), [`BasicReload`] comes first: its files reload as they
    /// change on disk (`cargo shuyi run --watch`), and a new own part
    /// starts it over at its first screen.
    pub fn game(
        &self,
        mut ctx: Ctx<BasicData<A, T, P>>,
    ) -> Result<Game<BasicData<A, T, P>>, ModuleError> {
        let reload = shuyi_ui::DEBUG_TOOLS && ctx.debug_tools;
        let first = (self.first)(&mut ctx);
        let modules = self.modules.map(|modules| modules(&ctx));
        let mut game = Game::new(ctx, first, GameHooks::default());
        if reload {
            game = game.with_module(BasicReload::new(self.first))?;
        }
        match modules {
            Some(modules) => game.with_modules(modules),
            None => Ok(game),
        }
    }

    /// The game on `ctx` at `first` in place of its first screen, with its
    /// [`modules`](Self::modules) installed and no reload of its files:
    /// what `check` draws each of [`every_screen`](Self::every_screen) in.
    pub fn game_at(
        &self,
        ctx: Ctx<BasicData<A, T, P>>,
        first: Box<dyn Screen<BasicData<A, T, P>>>,
    ) -> Result<Game<BasicData<A, T, P>>, ModuleError> {
        let modules = self.modules.map(|modules| modules(&ctx));
        let game = Game::new(ctx, first, GameHooks::default());
        match modules {
            Some(modules) => game.with_modules(modules),
            None => Ok(game),
        }
    }

    /// Every screen it can show ([`screens`](Self::screens)), made on
    /// `ctx`.
    pub fn every_screen(
        &self,
        ctx: &mut Ctx<BasicData<A, T, P>>,
    ) -> Vec<Box<dyn Screen<BasicData<A, T, P>>>> {
        match self.screens {
            Some(screens) => screens(ctx),
            None => vec![(self.first)(ctx)],
        }
    }

    /// What made this build, for its records: its id and version as the
    /// game's word, and the fingerprint of its files.
    pub fn made(&self) -> Made {
        Made::new(self.pack_stamp(), self.bundle().fingerprint())
    }

    /// The stamp of a pack of its files (ADR-0023): its id and version,
    /// since the shapes of its own kinds change only with it. A pack baked
    /// with another stamp is refused, with "bake it again".
    pub fn pack_stamp(&self) -> String {
        self.app.pack_stamp()
    }

    /// What a pack of its files bakes ([`BasicData::bake`], and each
    /// language pack in [`LANG_DIR`]), stamped
    /// [`pack_stamp`](Self::pack_stamp): what `cargo shuyi bake` and a
    /// release export write, and what its data reads back
    /// ([`format_set`](Self::format_set)).
    pub fn bake(&self) -> Bake {
        let bake = BasicData::<A, T, P>::bake(self.pack_stamp());
        pack_files(&self.bundle(), LANG_DIR)
            .into_iter()
            .fold(bake, Bake::asset::<LangPack>)
    }

    /// How a backend starts it: a card with its name, then its context on
    /// the platform and its first screen. Where its files arrive in time (a
    /// release build for the web, whose page streams the pack), the card
    /// stays until all of them have, a bar counting its folders and root
    /// files ([`Arrivals::whole`]). A file that doesn't load, or a
    /// module that can't be installed, is the load's error, which the
    /// platform shows in place of the game. A session record of it carries
    /// its [`made`](Self::made), and each frame's hash the state hash of its
    /// screens ([`Screen::state_hash`]). A crash report carries its
    /// [`crash_record`](Self::crash_record), if it has one; the start, its
    /// [`background`](Self::background) policy, its [`scale`](Self::scale),
    /// its [`on_system`](Self::on_system) hook and the screen it
    /// [pauses over](Self::pause_on_focus_lost), if it says them.
    pub fn start(self) -> Start<BasicData<A, T, P>> {
        let made = self.made();
        let (crash_record, background, scale, on_system, pause_over) = (
            self.crash_record,
            self.background,
            self.scale,
            self.on_system,
            self.pause_over,
        );
        let card = Card::text(self.app.name);
        let mut start = Start::in_steps(card, look::<A, T, P>, move |setup| {
            once_arrived(self.bundle(), move || {
                let ctx = self.ctx()?;
                self.game(setup.ctx(ctx)).map_err(|e| e.to_string())
            })
        })
        .made(made)
        .state_hash(Game::state_hash);
        start.crash_record = crash_record;
        start.background = background;
        start.scale = scale;
        start.on_system = on_system;
        start.pause_over = pause_over;
        start
    }

    /// Its dialogue preview on `ctx` ([`DialoguePreview`]): the scenes of
    /// the `.dlg` files of `folder`, played as `preview` says, read again
    /// when one changes ([`DialogueFolder`] over `folder`). Its
    /// [`modules`](Self::modules) are installed, and no debug screen: it is
    /// a writer's program. Or why a module could not be installed.
    #[cfg(feature = "dialogue")]
    pub fn preview_game<V: PreviewGame<BasicData<A, T, P>>>(
        &self,
        ctx: Ctx<BasicData<A, T, P>>,
        folder: Layer,
        preview: V,
    ) -> Result<Game<BasicData<A, T, P>>, ModuleError> {
        let root = DialoguePreview::new(&ctx, preview);
        let modules = self.modules.map(|modules| modules(&ctx));
        let game = Game::new(ctx, Box::new(root), GameHooks::default()).with_debug_screens(false);
        let game = match modules {
            Some(modules) => game.with_modules(modules)?,
            None => game,
        };
        game.with_module(DialogueFolder::new(folder))
    }

    /// How a backend starts its dialogue preview
    /// ([`preview_game`](Self::preview_game)) over `folder`, as
    /// [`start`](Self::start) starts the game: its card, until its files
    /// have arrived, then the preview.
    /// A folder that couldn't be read (its `Err`, what went wrong), a file
    /// of the game's that doesn't load, or a module that can't be
    /// installed, is the load's error, which the platform shows in place of
    /// the preview. A `.dlg` file dropped on the window joins the folder
    /// ([`drop_scenes`](shuyi_ui::dialogue::preview::drop_scenes)): on the
    /// web, which has no folders, `folder` is an empty layer the writer
    /// drops their scenes in.
    #[cfg(feature = "dialogue")]
    pub fn preview_start<V: PreviewGame<BasicData<A, T, P>>>(
        self,
        folder: Result<Layer, String>,
        preview: V,
    ) -> Start<BasicData<A, T, P>> {
        let made = self.made();
        let scale = self.scale_mode();
        let card = Card::text(self.app.name);
        let start = Start::in_steps(card, look::<A, T, P>, move |setup| {
            once_arrived(self.bundle(), move || {
                let folder = folder?;
                let ctx = self.ctx()?;
                self.preview_game(setup.ctx(ctx), folder, preview)
                    .map_err(|e| e.to_string())
            })
        })
        .made(made)
        .scale(scale)
        .state_hash(Game::state_hash);
        #[cfg(feature = "std")]
        let start = start.on_system(dropped_scenes::<A, T, P>);
        start
    }

    /// Its dialogue preview ([`preview_game`](Self::preview_game)) over
    /// `folder` in the test Harness.
    ///
    /// # Panics
    ///
    /// As [`harness`](Self::harness).
    #[cfg(all(any(test, feature = "harness"), feature = "dialogue"))]
    pub fn preview_harness<V: PreviewGame<BasicData<A, T, P>>>(
        &self,
        folder: Layer,
        preview: V,
    ) -> crate::harness::Harness<BasicData<A, T, P>> {
        let ctx = self
            .ctx()
            .unwrap_or_else(|errors| panic!("the game's files:\n{errors}"));
        let game = self
            .preview_game(ctx, folder, preview)
            .unwrap_or_else(|e| panic!("the game's modules: {e}"));
        let harness = crate::harness::Harness::new(game);
        #[cfg(feature = "std")]
        let harness = harness.with_system_hook(dropped_scenes::<A, T, P>);
        harness
    }

    /// The game in the test Harness, at its first screen.
    ///
    /// # Panics
    ///
    /// If its files don't load, or a module can't be installed: the panic
    /// gives every problem.
    #[cfg(any(test, feature = "harness"))]
    pub fn harness(&self) -> crate::harness::Harness<BasicData<A, T, P>> {
        let ctx = self
            .ctx()
            .unwrap_or_else(|errors| panic!("the game's files:\n{errors}"));
        let game = self
            .game(ctx)
            .unwrap_or_else(|e| panic!("the game's modules: {e}"));
        self.harness_on(game)
    }

    /// `game`, one of its [`game`](Self::game)s, in the test Harness, with
    /// its [`background`](Self::background) policy, its
    /// [`on_system`](Self::on_system) hook and the screen it
    /// [pauses over](Self::pause_on_focus_lost) as [`start`](Self::start)
    /// gives them a device.
    #[cfg(any(test, feature = "harness"))]
    pub fn harness_on(
        &self,
        game: Game<BasicData<A, T, P>>,
    ) -> crate::harness::Harness<BasicData<A, T, P>> {
        let mut harness = crate::harness::Harness::new(game);
        if let Some(policy) = self.background {
            harness = harness.with_background(policy);
        }
        if let Some(hook) = self.on_system {
            harness = harness.with_system_hook(hook);
        }
        if let Some(screen) = self.pause_over {
            harness = harness.with_pause_on_focus_lost(screen);
        }
        harness
    }
}

/// The dialogue preview's hook for the system's events: the `.dlg` files
/// of a drop join its folder ([`drop_scenes`](shuyi_ui::dialogue::preview::drop_scenes)).
#[cfg(all(feature = "std", feature = "dialogue"))]
fn dropped_scenes<A: ActionSet, T: Debug + 'static, P: GameSettings<Theme = ()>>(
    game: &mut Game<BasicData<A, T, P>>,
    event: crate::SystemEvent,
) {
    if let crate::SystemEvent::FilesDropped(files) = event {
        let files = files
            .into_iter()
            .map(|file| (file.name().to_owned(), file.into_bytes()));
        shuyi_ui::dialogue::preview::drop_scenes(game, files);
    }
}

// By hand: a derive would ask `A` and `T` to be `Clone` and `Copy`, and
// every field already is.
impl<A: ActionSet, T: Debug + 'static, P: GameSettings<Theme = ()>> Clone for BasicGame<A, T, P> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<A: ActionSet, T: Debug + 'static, P: GameSettings<Theme = ()>> Copy for BasicGame<A, T, P> {}

impl<A: ActionSet, T: Debug + 'static, P: GameSettings<Theme = ()>> Debug for BasicGame<A, T, P> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("BasicGame")
            .field("app", &self.app)
            .field("files", &self.files.name)
            .field("console", &self.console)
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests;
