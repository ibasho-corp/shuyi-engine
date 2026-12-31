//! [`BasicTools`]: the [`GameTools`] of a game on the short path
//! (ADR-0036), from its `BasicGame`: `frame-png`, `lang-status`, the
//! contract's `check`, `run` and `scene` (a session, or one played from a
//! session record), the font atlas `check` checks the text against, the
//! controls `check --target` checks, and the bake of its files that `bake`
//! and a release export write (`BasicGame::bake`).
//!
//! A game with a stage adds what it has, each a function of its own types:
//! the stage's scene ([`BasicTools::with_scene`]) and events
//! ([`BasicTools::with_events`]), a `--seed` ([`BasicTools::with_seed`]), the replay
//! of a tick record ([`BasicTools::with_replay`]), the playtest of its pilots
//! ([`BasicTools::with_playtest`]) and its look on a one-bit screen
//! ([`BasicTools::with_one_bit`]). A game with stages to playtest, turn bots
//! or importers writes its own `GameTools` and calls these methods for the
//! rest.
//!
//! `import` and `patch` read the game's files with
//! [`GameTools::importers`]: the engine's standard kinds, the keymap of the
//! game's actions, the English in `en.ron` and the engine's colours
//! required of `palette.ron`, as the game loads them, with the formats
//! of `BasicGame::formats`. Its own kinds, and formats only the tools read,
//! are added by [`BasicTools::with_importers`].

use std::collections::BTreeMap;
use std::fmt::{self, Debug};
use std::panic::{RefUnwindSafe, UnwindSafe};
use std::sync::Arc;

use schemars::JsonSchema;
use serde::Serialize;
use shuyi_assets::ContentError;
use shuyi_assets::bundle::Layer;
use shuyi_assets::font::FontAtlasDef;
use shuyi_assets::format::{AssetPath, DecodeCx, TextFormat};
use shuyi_assets::keymap::{ActionSet, KeymapDef, KeymapRon};
use shuyi_assets::lang::English;
use shuyi_assets::onebit::PatternMapDef;
use shuyi_assets::palette::{PaletteDef, PaletteRon};
use shuyi_assets::ron::Ron;
use shuyi_core::Made;
use shuyi_core::bots::playtest::Tries;
use shuyi_core::tick::{TickRecord, TickSim};
use shuyi_platform::BasicGame;
use shuyi_platform::harness::Harness;
use shuyi_platform::session::{SessionRecord, Stamps};
use shuyi_ui::basic::{BasicData, ENGLISH_RON, FONT_PNG, PALETTE_RON};
use shuyi_ui::frame::EngineColor;
use shuyi_ui::input::fit::{Controls, GameControls, ScreenActions};
use shuyi_ui::{GameData, IdleMotion, Screen};

use crate::contract::import::Importers;
use crate::contract::playtest::{DEFAULT_TRIES, PlaytestInput};
use crate::contract::replay::{Record, ReplayRun, caught, ticks};
use crate::contract::session::{Headless, Scene, Session};
use crate::frame_png::{Image, Painter, Script, Shot};
use crate::game::{
    DrawnScreen, GameArg, GameBake, GameLang, GameOption, GameTools, OneBitSkin, PlaytestPlan,
    unsupported,
};

/// The pattern map a one-bit screen paints the skin with, beside
/// `palette.ron`, unless the game names its own
/// ([`BasicTools::with_one_bit_from`]).
// check-text: not player text, a file name
pub const PATTERN_MAP: &str = "palette@onebit.ron";

/// The option [`BasicTools::with_seed`] adds.
const SEED: [GameOption; 1] = [GameOption::new(
    "--seed",
    "seed the game's luck with N (the game's own seed if not given)",
)
.with_value(Some("N"))];

/// A function the tools keep: shared with each session they start, and as
/// safe to send, share and unwind past as the `fn`s it calls.
type Kept<F> = Arc<F>;

/// What the game says of a Harness: its scene, or its events.
type Of<A, T, R> =
    Kept<dyn Fn(&Harness<BasicData<A, T>>) -> R + Send + Sync + UnwindSafe + RefUnwindSafe>;

/// A tick record of the game replayed from its own part: the record's file
/// and the record.
type Replays<T> = Kept<
    dyn Fn(&T, &str, &TickRecord) -> Result<ReplayRun, String>
        + Send
        + Sync
        + UnwindSafe
        + RefUnwindSafe,
>;

/// What makes the playtest's plan of the game's part.
type PlanOf<T> = fn(&T) -> Result<PlaytestPlan, String>;

/// A format that reads only a file named `name` as `named` does: any other
/// is read by `others`, or, with none, isn't of the kind.
struct ByName<F> {
    name: &'static str,
    named: F,
    others: Option<F>,
}

impl<F: TextFormat> TextFormat for ByName<F> {
    type Asset = F::Asset;

    fn id(&self) -> &'static str {
        self.named.id()
    }

    fn read(
        &self,
        file: &AssetPath,
        text: &str,
        cx: &DecodeCx<'_>,
    ) -> Result<F::Asset, Vec<ContentError>> {
        let format = if file.name() == self.name {
            Some(&self.named)
        } else {
            self.others.as_ref()
        };
        // No errors of its own: every `.ron` file would list one.
        format.map_or_else(|| Err(Vec::new()), |format| format.read(file, text, cx))
    }
}

/// The tools of a game on the short path.
pub struct BasicTools<A: ActionSet, T: Debug + 'static = ()> {
    game: BasicGame<A, T>,
    /// The stage's scene ([`with_scene`](Self::with_scene)).
    scene: Option<Of<A, T, Result<Scene, String>>>,
    /// The stage's events ([`with_events`](Self::with_events)).
    events: Option<Of<A, T, Vec<String>>>,
    /// What sets the seed in the game's part ([`with_seed`](Self::with_seed)).
    seed: Option<fn(&mut T, u64)>,
    /// The tick record's replay ([`with_replay`](Self::with_replay)).
    replay: Option<Replays<T>>,
    /// The pattern map's file ([`with_one_bit`](Self::with_one_bit)).
    one_bit: Option<&'static str>,
    /// The playtest's plan and tries ([`with_playtest`](Self::with_playtest)).
    playtest: Option<(PlanOf<T>, Tries)>,
    /// The game's own formats and kinds ([`with_importers`](Self::with_importers)).
    importers: Option<fn(Importers) -> Importers>,
}

impl<A: ActionSet, T: Debug + 'static> Debug for BasicTools<A, T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("BasicTools")
            .field("game", &self.game)
            .field("scene", &self.scene.is_some())
            .field("events", &self.events.is_some())
            .field("seed", &self.seed.is_some())
            .field("replay", &self.replay.is_some())
            .field("one_bit", &self.one_bit)
            .field("playtest", &self.playtest.map(|(_, tries)| tries))
            .field("importers", &self.importers.is_some())
            .finish()
    }
}

/// `errors`, one per line, each as `check` prints it.
fn in_lines(errors: &[ContentError]) -> String {
    let lines: Vec<String> = errors.iter().map(ToString::to_string).collect();
    lines.join("\n")
}

impl<A: ActionSet, T: Debug + 'static> BasicTools<A, T> {
    /// The tools of `game`: with no scene, no events, no options, no replay
    /// and no one-bit look until the builder's methods give them.
    pub fn new(game: BasicGame<A, T>) -> Self {
        Self {
            game,
            scene: None,
            events: None,
            seed: None,
            replay: None,
            one_bit: None,
            playtest: None,
            importers: None,
        }
    }

    /// These tools, `run` and `scene` answering the scene of the stage
    /// screen `S` when one is on the stack: its name, `kind` (`grid map`,
    /// or the game's own word), and the map's text and the data `scene`
    /// gives of it (`Scene::new(..).with_data(..)`). With no `S` on the
    /// stack, the scene is the error "no run is open". `S` is found as the
    /// Harness finds a screen: it gives itself in `Screen::as_any`.
    #[must_use]
    pub fn with_scene<S, D>(mut self, kind: &'static str, scene: fn(&S) -> (String, D)) -> Self
    where
        S: Screen<BasicData<A, T>> + 'static,
        D: Serialize + JsonSchema + 'static,
    {
        self.scene = Some(Arc::new(move |h| {
            let stage = h.screen::<S>().ok_or_else(|| {
                format!("no run is open (the top screen is `{}`)", h.top_screen())
            })?;
            let (text, data) = scene(stage);
            Scene::new(stage.name(), kind, text).with_data(&data)
        }));
        self
    }

    /// These tools, a session's events those of the stage screen `S`, each
    /// as its `Debug` text: none while no `S` is on the stack (found as
    /// [`with_scene`](Self::with_scene) finds it).
    #[must_use]
    pub fn with_events<S, E>(self, events: fn(&S) -> &[E]) -> Self
    where
        S: 'static,
        E: Debug + 'static,
    {
        self.keep_events(move |stage: &S| events(stage).iter().map(|e| format!("{e:?}")).collect())
    }

    /// As [`with_events`](Self::with_events), each event in the words `events` gives.
    #[must_use]
    pub fn with_events_in_words<S: 'static>(self, events: fn(&S) -> Vec<String>) -> Self {
        self.keep_events(events)
    }

    /// These tools, the events of the stage `S` from `events`.
    fn keep_events<S: 'static>(
        mut self,
        events: impl Fn(&S) -> Vec<String> + Send + Sync + UnwindSafe + RefUnwindSafe + 'static,
    ) -> Self {
        self.events = Some(Arc::new(move |h| h.screen::<S>().map_or_default(&events)));
        self
    }

    /// These tools, `frame-png`, `run` and `scene` taking `--seed N`, which
    /// `seed` sets in the game's part before its first screen opens.
    #[must_use]
    pub fn with_seed(mut self, seed: fn(&mut T, u64)) -> Self {
        self.seed = Some(seed);
        self
    }

    /// These tools, `replay` reading a [`TickRecord`] in RON and playing it
    /// with [`ticks`]: its first state `first` of the game's part and the
    /// record's seed, its outcome's `Debug` text that of `outcome` after the
    /// last step.
    #[must_use]
    pub fn with_replay<S, O>(
        mut self,
        first: fn(&T, u64) -> Result<S, String>,
        outcome: fn(&S) -> Option<O>,
    ) -> Self
    where
        S: TickSim + 'static,
        S::Event: Debug,
        O: Debug + 'static,
    {
        self.replay = Some(Arc::new(move |own, file, record| {
            let sim = first(own, record.seed())?;
            let outcome = |sim: &S| outcome(sim).map(|o| format!("{o:?}"));
            Ok(ticks::<A, S>(file, sim, record, outcome))
        }));
        self
    }

    /// These tools, `playtest` playing the plan `plan` makes of the game's
    /// part (most simply [`PlaytestPlan::ticks`]), `tries` when `playtest`
    /// doesn't say. The game has one unnamed stage.
    #[must_use]
    pub fn with_playtest(mut self, plan: PlanOf<T>, tries: Tries) -> Self {
        self.playtest = Some((plan, tries));
        self
    }

    /// These tools, `check --target` checking the game's look on every
    /// one-bit target with `palette.ron` and [`PATTERN_MAP`] beside it.
    #[must_use]
    pub fn with_one_bit(self) -> Self {
        self.with_one_bit_from(PATTERN_MAP)
    }

    /// As [`with_one_bit`](Self::with_one_bit), the pattern map read from `map`.
    #[must_use]
    pub fn with_one_bit_from(mut self, map: &'static str) -> Self {
        self.one_bit = Some(map);
        self
    }

    /// These tools, `import` and `patch` reading the game's own kinds too:
    /// `add` registers its formats and kinds on top of the short path's
    /// ([`GameTools::importers`]), as
    /// `importers.formats.register(..)` and `importers.kind::<K>(summary)`.
    /// A format given to `BasicGame::formats` is there already: only its
    /// kind is left to add.
    #[must_use]
    pub fn with_importers(mut self, add: fn(Importers) -> Importers) -> Self {
        self.importers = Some(add);
        self
    }

    /// The game in the Harness, at its first screen, with its background
    /// policy and its hook for the system's events (`BasicGame::harness_on`);
    /// or its files' problems, one per line, or the module that can't be
    /// installed.
    pub fn harness(&self) -> Result<Harness<BasicData<A, T>>, String> {
        self.harness_with(None)
    }

    /// As [`harness`](Self::harness), its part's seed set to `seed` (the
    /// game's `--seed`); an error if the tools take no seed
    /// ([`with_seed`](Self::with_seed)).
    pub fn harness_seeded(&self, seed: u64) -> Result<Harness<BasicData<A, T>>, String> {
        if self.seed.is_none() {
            return Err("the game's tools take no seed (BasicTools::seed)".to_owned());
        }
        self.harness_with(Some(seed))
    }

    /// The game in the Harness, its part's seed set to `seed` if given.
    fn harness_with(&self, seed: Option<u64>) -> Result<Harness<BasicData<A, T>>, String> {
        self.harness_of_game(&self.game, seed)
    }

    /// `game` in the Harness, its part's seed set to `seed` if given.
    fn harness_of_game(
        &self,
        game: &BasicGame<A, T>,
        seed: Option<u64>,
    ) -> Result<Harness<BasicData<A, T>>, String> {
        let mut ctx = game.ctx()?;
        if let (Some(set), Some(seed)) = (self.seed, seed) {
            set(&mut ctx.game.own, seed);
        }
        let started = game.game(ctx);
        Ok(game.harness_on(started.map_err(|e| e.to_string())?))
    }

    /// The seed `options` give: its `--seed`, if the tools take one; an
    /// error naming any other option.
    fn seed_of(&self, options: &[GameArg]) -> Result<Option<u64>, String> {
        let mut seed = None;
        for option in options {
            match (option.flag.as_str(), option.value.as_deref()) {
                ("--seed", Some(n)) if self.seed.is_some() => {
                    seed = Some(n.parse().map_err(|_| format!("--seed {n}: not a number"))?);
                }
                (flag, _) => return Err(format!("unknown option {flag}")),
            }
        }
        Ok(seed)
    }

    /// The game in the Harness as `options` say ([`seed_of`](Self::seed_of)).
    fn harness_of(&self, options: &[GameArg]) -> Result<Harness<BasicData<A, T>>, String> {
        self.harness_with(self.seed_of(options)?)
    }

    /// The scene of the stage in `h`, as `run` and `scene` answer it.
    pub fn scene_of(&self, h: &Harness<BasicData<A, T>>) -> Result<Scene, String> {
        match &self.scene {
            Some(scene) => scene(h),
            None => Err(format!(
                "the game's tools give no scene (the top screen is `{}`)",
                h.top_screen()
            )),
        }
    }

    /// What happened in the rules of the stage in `h`, as a session's
    /// events say it: none without [`with_events`](Self::with_events).
    pub fn events_of(&self, h: &Harness<BasicData<A, T>>) -> Vec<String> {
        self.events
            .as_ref()
            .map_or_else(Vec::new, |events| events(h))
    }

    /// A session of `harness`, with the stage's scene and events and the
    /// game's picture.
    fn session_of(&self, harness: Harness<BasicData<A, T>>) -> Box<dyn Session> {
        let mut session =
            Headless::new(harness).with_picture(|h, scale| Self::picture(h, scale.unwrap_or(1)));
        if let Some(scene) = &self.scene {
            let scene = Arc::clone(scene);
            session = session.with_scene(move |h| scene(h));
        }
        if let Some(events) = &self.events {
            let events = Arc::clone(events);
            session = session.with_events(move |h| events(h));
        }
        Box::new(session)
    }

    /// The skin's palette and the pattern map `map`: the game's look on a
    /// one-bit target.
    fn one_bit_skin(&self, map: &str) -> Result<OneBitSkin, String> {
        let bundle = self.game.bundle();
        let formats = self.game.format_set().map_err(|e| in_lines(&e))?;
        let palette = formats.load::<PaletteDef>(&bundle, PALETTE_RON);
        let patterns = formats.load::<PatternMapDef>(&bundle, map);
        Ok(OneBitSkin::new(
            bundle.display_path(PALETTE_RON),
            palette.map_err(|e| in_lines(&e))?,
            bundle.display_path(map),
            patterns.map_err(|e| in_lines(&e))?,
        ))
    }

    /// The frame `h` shows, each console pixel `scale` × `scale` pixels,
    /// painted with the game's font and pictures.
    pub fn picture(h: &Harness<BasicData<A, T>>, scale: u32) -> Result<Image, String> {
        let ctx = h.ctx();
        let data = &ctx.game;
        let png = data.bundle.bytes(FONT_PNG).ok_or("no font atlas picture")?;
        let clear = data.blank_cell(&ctx.palette).bg;
        let painter = Painter::new(
            data.font.clone(),
            &png,
            &data.images,
            |path| data.bundle.bytes(path),
            clear,
        )?;
        Ok(painter.render(h.game().buffer(), scale))
    }
}

/// The name the faults and the panic of making the screens go by
/// ([`GameTools::draw_screens`]).
const AS_MADE: &str = "as the screens are made";

impl<A: ActionSet, T: Debug + 'static> BasicTools<A, T> {
    /// [`GameTools::draw_screens`].
    fn draw_each(&self, each: &mut dyn FnMut(DrawnScreen<'_>)) -> Result<(), String> {
        for at in 0.. {
            let mut ctx = self.game.ctx()?;
            ctx.collect_text_faults();
            let screens = match caught(|| self.game.every_screen(&mut ctx)) {
                Ok(screens) => screens,
                Err(panic) => {
                    let mut drawn = DrawnScreen::new(AS_MADE);
                    drawn.faults = ctx.take_text_faults();
                    drawn.panic = Some(panic);
                    each(drawn);
                    break;
                }
            };
            let made = ctx.take_text_faults();
            if at == 0 && !made.is_empty() {
                let mut drawn = DrawnScreen::new(AS_MADE);
                drawn.faults = made;
                each(drawn);
            }
            let Some(screen) = screens.into_iter().nth(at) else {
                break;
            };
            let name = screen.name();
            let mut drawn = DrawnScreen::new(name);
            match caught(|| self.game.game_at(ctx, screen)) {
                Ok(game) => {
                    let mut game = game.map_err(|e| e.to_string())?;
                    drawn.panic = caught(|| {
                        game.frame(&[], 0.0);
                    })
                    .err();
                    drawn.faults = game.ctx_mut().take_text_faults();
                    drawn.buffer = drawn.panic.is_none().then(|| game.buffer());
                    each(drawn);
                }
                Err(panic) => {
                    drawn.panic = Some(panic);
                    each(drawn);
                }
            }
        }
        Ok(())
    }
}

impl<A: ActionSet, T: Debug + 'static> GameTools for BasicTools<A, T> {
    /// `--seed N` if the tools take one ([`BasicTools::with_seed`]), else none.
    fn frame_options(&self) -> &[GameOption] {
        if self.seed.is_some() { &SEED } else { &[] }
    }

    fn frame(
        &self,
        options: &[GameArg],
        script: &Script,
        scale: Option<u32>,
    ) -> Result<Shot, String> {
        let mut h = self.harness_of(options)?;
        // As on a platform: a screen transition look plays (ADR-0230).
        h.ctx_mut().idle_motion = IdleMotion::On;
        script.try_play(&mut h)?;
        Ok(Shot::of_game(
            Self::picture(&h, scale.unwrap_or(1))?,
            h.game(),
        ))
    }

    fn lang(&self) -> Result<GameLang, String> {
        let data = self.game.data().map_err(|errors| in_lines(&errors))?;
        Ok(GameLang {
            lang: data.lang().clone(),
            variants: Vec::new(),
        })
    }

    fn check(&self) -> Result<Vec<ContentError>, String> {
        Ok(self.game.data().err().unwrap_or_default())
    }

    fn session(&self, options: &[GameArg]) -> Result<Box<dyn Session>, String> {
        Ok(self.session_of(self.harness_of(options)?))
    }

    /// The file changed in a layer of its own, `compare`, laid over the
    /// game's files in place of any layer laid there
    /// (`BasicGame::over`).
    fn session_edited(
        &self,
        options: &[GameArg],
        file: &str,
        edit: &dyn Fn(&str) -> Result<String, String>,
    ) -> Result<Box<dyn Session>, String> {
        let seed = self.seed_of(options)?;
        let text = self
            .game
            .bundle()
            .file(file)
            .ok_or_else(|| format!("{file}: no such text file in the game's files"))?;
        let edited = edit(&text).map_err(|e| format!("{file}: {e}"))?;
        let files = BTreeMap::from([(file.to_owned(), edited.into_bytes())]);
        let layer = Layer::owned("compare".to_owned(), files).map_err(|e| e.to_string())?;
        let game = self.game.over(layer);
        Ok(self.session_of(self.harness_of_game(&game, seed)?))
    }

    /// The record played from the game's real start (`BasicGame::start`).
    fn session_from(
        &self,
        record: &SessionRecord,
        stamps: Stamps,
    ) -> Result<Box<dyn Session>, String> {
        let harness =
            Harness::from_session(self.game.start(), record, stamps).map_err(|e| e.to_string())?;
        Ok(self.session_of(harness))
    }

    /// A [`TickRecord`] in RON, replayed step by step from the first state
    /// [`BasicTools::with_replay`] builds; unsupported without it.
    fn replay(&self, record: &Record) -> Result<ReplayRun, String> {
        let replay = self
            .replay
            .as_ref()
            .ok_or_else(|| unsupported("replay", "replay"))?;
        let parsed: TickRecord =
            ron::from_str(&record.text).map_err(|e| format!("{}: {e}", record.file))?;
        let data = self.game.data().map_err(|errors| in_lines(&errors))?;
        replay(&data.own, &record.file, &parsed)
    }

    /// The plan [`BasicTools::with_playtest`] makes of the game's part;
    /// unsupported without it.
    fn playtest_plan(
        &self,
        stage: Option<&str>,
        input: &PlaytestInput,
    ) -> Result<PlaytestPlan, String> {
        let _ = (stage, input);
        let (plan, _) = self
            .playtest
            .ok_or_else(|| unsupported("playtest", "playtest_plan"))?;
        let data = self.game.data().map_err(|errors| in_lines(&errors))?;
        plan(&data.own)
    }

    /// The tries [`BasicTools::with_playtest`] gives, else the engine's.
    fn playtest_defaults(&self) -> Tries {
        self.playtest.map_or(DEFAULT_TRIES, |(_, tries)| tries)
    }

    /// The engine's standard kinds, and the game's keymap, English and
    /// palette read as it loads them (`BasicData::formats`): the English
    /// and the engine's colours by file name, `en.ron` and `palette.ron`.
    /// Then the game's own: the formats it loads with
    /// (`BasicGame::formats`), and [`BasicTools::with_importers`]'s.
    fn importers(&self) -> Importers {
        let mut importers = Importers::standard();
        let colors = EngineColor::ALL.iter().map(|color| color.name());
        // Each replaces the standard one of its kind, or is the first of
        // its kind: none is refused.
        let _ = importers.formats.replace(ByName {
            name: PALETTE_RON,
            named: PaletteRon::requiring(colors),
            others: Some(PaletteRon::default()),
        });
        let _ = importers.formats.register(KeymapRon::<A>::new());
        let _ = importers.formats.register(ByName {
            name: ENGLISH_RON,
            named: Ron::<English>::new(),
            others: None,
        });
        if let Some(add) = self.game.added_formats() {
            // An error of `add` is the load's and the bake's to say
            // (`BasicGame::format_set`): the importers have nowhere to.
            let _ = add(&mut importers.formats);
        }
        let importers = importers
            .kind::<KeymapDef<A>>(|keymap| format!("{} layout(s)", keymap.layouts.len()))
            .kind::<English>(|english| format!("{} text(s)", english.0.len()));
        match self.importers {
            Some(add) => add(importers),
            None => importers,
        }
    }

    /// `BasicGame::made`, which its session records carry.
    fn made(&self) -> Option<Made> {
        Some(self.game.made())
    }

    /// The font atlas it loads, which `check` checks its text against.
    fn font_atlas(&self) -> Option<Result<FontAtlasDef, String>> {
        let data = self.game.data().map_err(|errors| in_lines(&errors));
        Some(data.map(|data| data.font))
    }

    /// Its keymap and every screen it can show (`BasicGame::screens`), and
    /// whether it takes a controller (`BasicGame::no_controller`) and a
    /// pointer (`BasicGame::no_pointer`).
    fn controls(&self) -> Option<Result<Box<dyn Controls>, String>> {
        let controls = self.game.ctx().map(|mut ctx| {
            let keymap = ctx.game.keymap_def().clone();
            let takes = ctx.game.takes_controller();
            let pointer = ctx.game.takes_pointer();
            let screens = self.game.every_screen(&mut ctx);
            let game = screens.iter().fold(
                GameControls::new(keymap)
                    .with_controller(takes)
                    .with_pointer(pointer),
                |game, screen| game.with(ScreenActions::of(screen.as_ref())),
            );
            Box::new(game) as Box<dyn Controls>
        });
        Some(controls)
    }

    /// Each screen of `BasicGame::every_screen`, made on a context of its
    /// own and drawn as the game's first screen, its modules installed. What
    /// the screens asked for as they were made is handed first, under
    /// [`AS_MADE`].
    fn draw_screens(&self, each: &mut dyn FnMut(DrawnScreen<'_>)) -> Option<Result<(), String>> {
        Some(self.draw_each(each))
    }

    /// Its palette and pattern map ([`BasicTools::with_one_bit`]), the same on
    /// every one-bit target; not offered without them.
    fn one_bit(&self, _target: &str) -> Option<Result<OneBitSkin, String>> {
        self.one_bit.map(|map| self.one_bit_skin(map))
    }

    /// Its files, baked as `BasicGame::bake` says and read back with its
    /// formats (`BasicGame::format_set`), the same on every target.
    fn bake(&self, target: Option<&str>) -> Result<GameBake, String> {
        let _ = target;
        Ok(GameBake::new(
            self.game.bake(),
            self.game.bundle(),
            self.game.format_set().map_err(|e| in_lines(&e))?,
        ))
    }
}

#[cfg(test)]
mod tests;
