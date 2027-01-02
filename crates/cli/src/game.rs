//! What the commands that run the game need from it: [`GameTools`].
//!
//! The `shuyi` binary knows no game. A game gives its tools in a program
//! of its own, which runs [`crate::main_with`] with them; `shuyi.ron`
//! names that program ([`crate::project::GameProgram`]) and `shuyi` runs
//! it with `cargo run` for the commands that run the game: `frame-png`,
//! `lang-status`, `font-atlas` (which keeps the characters the game's text
//! uses; `--no-text` runs it without the game), and the contract's
//! `check`, `run`, `scene`, `replay`, `playtest`, `autobalance`,
//! `import`, `bake` and `voice make`.

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use shuyi_assets::ContentError;
use shuyi_assets::audio::{AudioManifest, Files};
use shuyi_assets::bundle::Bundle;
use shuyi_assets::font::FontAtlasDef;
use shuyi_assets::format::Formats;
use shuyi_assets::lang::Lang;
use shuyi_assets::onebit::PatternMapDef;
use shuyi_assets::pack::Bake;
use shuyi_assets::palette::PaletteDef;
use shuyi_ui::frame::console::ScaleMode;
use shuyi_ui::input::fit::Controls;

use shuyi_core::bots::playtest::{
    Check, PlayedTry, PlaytestReport, TickEntrant, Tried, Tries, play_tick_try,
};
use shuyi_core::tick::TickSim;
use shuyi_core::{BalanceSettings, Balanced, Knob, Made, autobalance_beating};
use shuyi_platform::session::{SessionRecord, Stamps};
use shuyi_ui::frame::glyph_buffer::GlyphBuffer;
use shuyi_ui::{Ctx, Game, GameData, Screen, TextFault};

use crate::contract::autobalance::AutobalanceInput;
use crate::contract::codes::{self, Code};
use crate::contract::import::Importers;
use crate::contract::playtest::{DEFAULT_TRIES, PlaytestInput, Summary};
use crate::contract::replay::{PanicAt, Record, ReplayRun, caught};
use crate::contract::session::Session;
use crate::contract::voice::GameVoices;
use crate::frame_png::{Capture, Script, Shot, then_frames};
use crate::project::Project;

/// An option a game adds to `frame-png`. Build it with
/// [`GameOption::new`] (ADR-0039).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct GameOption {
    /// The flag (`--light`).
    pub flag: &'static str,
    /// What its value is called in the usage text (`NAME`), if it takes
    /// one.
    pub value: Option<&'static str>,
    /// What it does, for the usage text (lines after the first are
    /// indented under it).
    pub help: &'static str,
}

impl GameOption {
    /// The flag `flag`, explained by `help`, taking no value
    /// ([`with_value`](Self::with_value) names one).
    #[must_use]
    pub const fn new(flag: &'static str, help: &'static str) -> Self {
        Self {
            flag,
            value: None,
            help,
        }
    }

    /// The option with its value called `value` in the usage text.
    #[must_use]
    pub const fn with_value(self, value: Option<&'static str>) -> Self {
        Self { value, ..self }
    }
}

/// A game option as given.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct GameArg {
    /// Its flag.
    pub flag: String,
    /// Its value, if it takes one.
    #[serde(default)]
    pub value: Option<String>,
}

/// The game's start option `flag`, one of `options`, with its value from
/// `value` if it takes one.
///
/// # Errors
/// `unknown option: {flag}` if the game doesn't offer `flag`, or what
/// `value` fails with.
pub fn game_arg(
    flag: &str,
    options: &[GameOption],
    value: impl FnOnce() -> Result<String, String>,
) -> Result<GameArg, String> {
    let option = options
        .iter()
        .find(|option| option.flag == flag)
        .ok_or_else(|| format!("unknown option: {flag}"))?;
    let value = option.value.map(|_| value()).transpose()?;
    Ok(GameArg {
        flag: flag.to_owned(),
        value,
    })
}

/// Checks that the start options `start` are ones the game offers
/// (`options`): each names one, has a value if it takes one and has none
/// if it takes none. Every operation that starts the game calls it first,
/// whether the options came from the command line or from JSON.
///
/// # Errors
/// What is wrong with the first option that is not right.
pub fn check_start(options: &[GameOption], start: &[GameArg]) -> Result<(), String> {
    for arg in start {
        let option = options
            .iter()
            .find(|option| option.flag == arg.flag)
            .ok_or_else(|| format!("unknown option: {}", arg.flag))?;
        match (option.value, &arg.value) {
            (Some(_), None) => return Err(format!("{} needs a value", arg.flag)),
            (None, Some(_)) => return Err(format!("{} takes no value", arg.flag)),
            _ => {}
        }
    }
    Ok(())
}

/// One screen a game lists, as [`GameTools::draw_screens`] drew it. Build
/// it with [`DrawnScreen::new`] (ADR-0039).
#[non_exhaustive]
pub struct DrawnScreen<'a> {
    /// The screen's name.
    pub name: &'a str,
    /// The frame it drew; `None` if it panicked first, or drew none.
    pub buffer: Option<&'a GlyphBuffer>,
    /// The faults of the text it asked for.
    pub faults: Vec<TextFault>,
    /// The panic drawing it ended in.
    pub panic: Option<PanicAt>,
}

impl<'a> DrawnScreen<'a> {
    /// The screen `name`, with nothing drawn, no fault and no panic.
    pub fn new(name: &'a str) -> Self {
        Self {
            name,
            buffer: None,
            faults: Vec::new(),
            panic: None,
        }
    }
}

/// The name the faults and the panic of making the screens go by
/// ([`draw_each_screen`]).
const AS_MADE: &str = "as the screens are made";

/// Makes every screen a game lists on a context.
type Listed<'a, G> = dyn Fn(&mut Ctx<G>) -> Vec<Box<dyn Screen<G>>> + 'a;

/// Makes the game showing a screen.
type ShownAt<'a, G> = dyn Fn(Ctx<G>, Box<dyn Screen<G>>) -> Result<Game<G>, String> + 'a;

/// Draws each screen `screens` makes, once, and hands it to `each`: what a
/// game's [`GameTools::draw_screens`] is made of. Each screen is made on a
/// context of its own from `ctx`, which `game` turns into the game showing
/// it; its text's faults are collected and a panic is caught. What the
/// screens asked for as they were made is handed first, under
/// "as the screens are made". An error (of `ctx` or of `game`) stops it.
pub fn draw_each_screen<G: GameData>(
    ctx: &mut dyn FnMut() -> Result<Ctx<G>, String>,
    screens: &Listed<'_, G>,
    game: &ShownAt<'_, G>,
    each: &mut dyn FnMut(DrawnScreen<'_>),
) -> Result<(), String> {
    for at in 0.. {
        let mut own = ctx()?;
        own.collect_text_faults();
        let all = match caught(|| screens(&mut own)) {
            Ok(all) => all,
            Err(panic) => {
                let mut drawn = DrawnScreen::new(AS_MADE);
                drawn.faults = own.take_text_faults();
                drawn.panic = Some(panic);
                each(drawn);
                break;
            }
        };
        let made = own.take_text_faults();
        if at == 0 && !made.is_empty() {
            let mut drawn = DrawnScreen::new(AS_MADE);
            drawn.faults = made;
            each(drawn);
        }
        let Some(screen) = all.into_iter().nth(at) else {
            break;
        };
        let mut drawn = DrawnScreen::new(screen.name());
        match caught(|| game(own, screen)) {
            Ok(shown) => {
                let mut shown = shown?;
                drawn.panic = caught(|| {
                    shown.frame(&[], 0.0);
                })
                .err();
                drawn.faults = shown.ctx_mut().take_text_faults();
                drawn.buffer = drawn.panic.is_none().then(|| shown.buffer());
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

/// A game's languages, for `lang-status`. Build it with
/// [`GameLang::new`] (ADR-0039).
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct GameLang {
    /// The game's English and its packs, with the data's and dialogue's
    /// English.
    pub lang: Lang,
    /// The variants of a pack's line, in the pack files' order (`text_m`,
    /// `text_f`: `["m", "f"]`).
    pub variants: Vec<String>,
}

impl GameLang {
    /// The game's languages `lang`, a pack's line in the variants
    /// `variants`.
    pub fn new(lang: Lang, variants: Vec<String>) -> Self {
        Self { lang, variants }
    }
}

/// What a game bakes into its pack ([`GameTools::bake`]). Build it with
/// [`GameBake::new`] (ADR-0039).
#[derive(Debug)]
#[non_exhaustive]
pub struct GameBake {
    /// Which assets of which kinds, and the game's stamp.
    pub bake: Bake,
    /// The bundle of its sources: the layers it ships for the target.
    pub bundle: Bundle,
    /// The formats its loaders read the sources with (the pack's own are
    /// added to them).
    pub formats: Formats,
    /// The folder of the bundle its language packs are in (`lang`), if
    /// the game says: what `bake --lang` leaves languages out of
    /// ([`with_languages`](Self::with_languages)).
    pub languages: Option<String>,
}

impl GameBake {
    /// The bake `bake` of the sources `bundle`, read with `formats`.
    pub fn new(bake: Bake, bundle: Bundle, formats: Formats) -> Self {
        Self {
            bake,
            bundle,
            formats,
            languages: None,
        }
    }

    /// The same bake, of a game whose language packs are in the folder
    /// `dir` of its bundle (`lang`, each pack in `lang/<tag>/`), so
    /// `bake --lang` can make a build in one language. A game that doesn't
    /// say can't be baked for one.
    #[must_use]
    pub fn with_languages(mut self, dir: impl Into<String>) -> Self {
        self.languages = Some(dir.into());
        self
    }
}

/// The audio a game ships on a target whose export bakes it
/// ([`GameTools::audio`]). Build it with [`GameAudio::new`] (ADR-0039).
#[non_exhaustive]
pub struct GameAudio {
    /// The cues it ships there. A music cue left out isn't baked, and plays
    /// as silence there, with a warning.
    pub manifest: AudioManifest,
    /// How to read their files. Where the game can't read its music folder
    /// (`music` is `None`), it is read from the project's root.
    pub files: Files<'static>,
}

impl GameAudio {
    /// The cues of `manifest`, read with `files`.
    pub fn new(manifest: AudioManifest, files: Files<'static>) -> Self {
        Self { manifest, files }
    }
}

/// A skin's one-bit look ([`GameTools::one_bit`]): its palette of roles
/// and the pattern map beside it (ADR-0008 §4). Build it with
/// [`OneBitSkin::new`] (ADR-0039).
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct OneBitSkin {
    /// The palette's file, as messages show it.
    pub palette_file: String,
    /// The palette: each role's colour.
    pub palette: PaletteDef,
    /// The pattern map's file, as messages show it
    /// (`files/palette@onebit.ron`).
    pub map_file: String,
    /// The pattern map.
    pub map: PatternMapDef,
}

impl OneBitSkin {
    /// The palette `palette` from the file `palette_file`, and the pattern
    /// map `map` from `map_file`.
    pub fn new(
        palette_file: impl Into<String>,
        palette: PaletteDef,
        map_file: impl Into<String>,
        map: PatternMapDef,
    ) -> Self {
        Self {
            palette_file: palette_file.into(),
            palette,
            map_file: map_file.into(),
            map,
        }
    }
}

/// What `playtest` plays on one of the game's stages
/// ([`GameTools::playtest_plan`]): its entrants, its checks, and how one
/// try is played. The command picks the entrants asked for, plays their
/// tries on every core, times them and judges them once. Build it with
/// [`PlaytestPlan::new`] and assign the rest (ADR-0039).
#[non_exhaustive]
pub struct PlaytestPlan {
    /// Shown at the top of the report: the stage and its tier, say.
    pub title: String,
    /// Every entrant, in report order: its name and a label (a mode), if
    /// any.
    pub entrants: Vec<(String, Option<String>)>,
    /// Named groups of entrants (`"all"`), which `--entrant` takes too.
    pub groups: BTreeMap<String, Vec<String>>,
    /// The entrants that play when `--entrant` isn't given (all of them
    /// if empty).
    pub default_entrants: Vec<String>,
    /// The checks over the entrants that play, given their names: a
    /// check naming an entrant who doesn't play is left out. None at all
    /// is a plain bot run: nothing is judged, and it passes when every
    /// try played.
    pub checks: PlaytestChecks,
    /// One try: of the entrant at that index of
    /// [`entrants`](Self::entrants), from that seed, stopped at that turn
    /// if it hasn't ended, with the commands applied and its record for
    /// `replay`, if the game keeps one. Tries run on several threads at
    /// once, in any order; most simply
    /// [`play_try`](shuyi_core::bots::playtest::play_try).
    pub play: PlayTry,
    /// Each entrant's summary items, in [`entrants`](Self::entrants)
    /// order, printed on its line: `won 83/100 · turns median 12`. An
    /// entrant past the end, or with none, has no summary.
    pub summary: Vec<Vec<Summary>>,
    /// Lines on the stage, printed under the title: what it was set up
    /// with, say. Empty from [`new`](Self::new). A line with a line break
    /// is split there, and one equal to the title is refused.
    pub notes: Vec<String>,
    /// Lines of the game's own under each entrant's, worked out from its
    /// tries: a table by piece or card, say ([`PlaytestLines`]).
    pub lines: Option<PlaytestLines>,
    /// Whether a try keeps its commands, `true` by default. `false` for a
    /// try of millions of turns: the command keeps no record of a try
    /// (the count of its commands stays), and [`play`](Self::play) should
    /// play it with
    /// [`play_try_lean`](shuyi_core::bots::playtest::play_try_lean), which
    /// holds no command in memory either.
    pub keep_commands: bool,
}

impl PlaytestPlan {
    /// The plan titled `title`: `entrants` judged by `checks`, a try played
    /// by `play`. It has no [`groups`](Self::groups) and no
    /// [`summary`](Self::summary), [`notes`](Self::notes) or
    /// [`lines`](Self::lines), and every entrant plays unless
    /// `--entrant` says ([`default_entrants`](Self::default_entrants)
    /// empty).
    pub fn new(
        title: impl Into<String>,
        entrants: Vec<(String, Option<String>)>,
        checks: PlaytestChecks,
        play: PlayTry,
    ) -> Self {
        Self {
            title: title.into(),
            entrants,
            groups: BTreeMap::new(),
            default_entrants: Vec::new(),
            checks,
            play,
            summary: Vec::new(),
            notes: Vec::new(),
            lines: None,
            keep_commands: true,
        }
    }

    /// The plan titled `title` of a game that steps in time: `entrants`
    /// play `stage`, judged by `checks`, each try played by
    /// [`play_tick_try`] and stopped after the steps the tries' `turns`
    /// say. A try's commands are its steps, and its record, if the entrant
    /// keeps one, is its [`TickRecord`](shuyi_core::tick::TickRecord) in
    /// RON, which `replay` reads back.
    pub fn ticks<St, S>(
        title: impl Into<String>,
        stage: St,
        entrants: Vec<Box<dyn TickEntrant<St, S> + Send + Sync>>,
        checks: PlaytestChecks,
    ) -> Self
    where
        St: Send + Sync + 'static,
        S: TickSim + 'static,
    {
        let names = entrants
            .iter()
            .map(|e| (e.name().to_owned(), None))
            .collect();
        let play: PlayTry = Box::new(move |entrant, seed, steps| {
            let played = play_tick_try(&stage, &*entrants[entrant], seed, steps);
            let record = played.record.as_ref().map(ron::to_string).transpose();
            let mut one = PlayedTry::new(played.tried, 0);
            one.commands = one.tried.turns;
            one.record = record.map_err(|e| format!("its record: {e}"))?;
            Ok(one)
        });
        Self::new(title, names, checks, play)
    }
}

/// A plan's checks ([`PlaytestPlan::checks`]): given the names of the
/// entrants that play, the checks over them.
pub type PlaytestChecks = Box<dyn Fn(&[&str]) -> Vec<Check> + Send + Sync>;

/// A plan's own lines of an entrant ([`PlaytestPlan::lines`]): given its
/// index in [`PlaytestPlan::entrants`] and its tries in seed order, the
/// lines printed under its own. Called once for each entrant that played,
/// after the tries are judged (again from the joined tries by a merge), so
/// lines that depend only on these never depend on the thread count.
pub type PlaytestLines = Box<dyn Fn(usize, &[Tried]) -> Vec<String> + Send + Sync>;

/// A plan's one try ([`PlaytestPlan::play`]): entrant index, seed, the
/// turn it stops at (a tick game's: the steps).
pub type PlayTry = Box<dyn Fn(usize, u64, u32) -> Result<PlayedTry, String> + Send + Sync>;

/// What `autobalance` searches on one of the game's stages
/// ([`GameTools::autobalance_plan`]): who plays it and how they are judged,
/// as a [`PlaytestPlan`] says, and the stage it may change, its type the
/// game's ([`Tunable`]). The command picks the entrants asked for and runs
/// the search (`shuyi_core::autobalance_beating`), each setting's tries
/// played on every core and judged once. Build it with [`AutobalancePlan::new`]
/// and assign the rest (ADR-0039).
#[non_exhaustive]
pub struct AutobalancePlan {
    /// Shown at the top of the answer: the stage and its tier, say.
    pub title: String,
    /// Every entrant, in report order: its name and a label (a mode), if
    /// any.
    pub entrants: Vec<(String, Option<String>)>,
    /// Named groups of entrants (`"all"`), which `--entrant` takes too.
    pub groups: BTreeMap<String, Vec<String>>,
    /// The entrants that play when `--entrant` isn't given (all of them
    /// if empty).
    pub default_entrants: Vec<String>,
    /// The checks over the entrants that play, given their names: the
    /// bands the search lands them in.
    pub checks: PlaytestChecks,
    /// The stage as authored, its knobs, how a try is played on a changed
    /// stage and how one is written: most simply a boxed [`Tunable`].
    pub stage: Box<dyn TunableStage>,
}

impl AutobalancePlan {
    /// The plan titled `title`: `entrants` judged by `checks` on `stage`.
    /// It has no [`groups`](Self::groups), and every entrant plays unless
    /// `--entrant` says ([`default_entrants`](Self::default_entrants)
    /// empty).
    pub fn new(
        title: impl Into<String>,
        entrants: Vec<(String, Option<String>)>,
        checks: PlaytestChecks,
        stage: Box<dyn TunableStage>,
    ) -> Self {
        Self {
            title: title.into(),
            entrants,
            groups: BTreeMap::new(),
            default_entrants: Vec::new(),
            checks,
            stage,
        }
    }
}

/// The stage an [`AutobalancePlan`] may change, of the game's stage
/// definition type `S`: the command never sees `S`, only what the search
/// found ([`TunableStage`]). Build it with [`Tunable::new`] (ADR-0039).
#[non_exhaustive]
pub struct Tunable<S> {
    /// The stage as authored.
    pub stage: S,
    /// What the search may change, in the order it tries them.
    pub knobs: Vec<Box<dyn Knob<S>>>,
    /// One try on a stage: the stage (as authored, or changed by the
    /// knobs), the entrant at that index of the plan's entrants, the seed,
    /// the turn it stops at. Tries run on several threads at once, in any
    /// order; most simply
    /// [`play_try`](shuyi_core::bots::playtest::play_try).
    pub play: StagePlay<S>,
    /// Writes a changed stage back to the game's files (`--apply`): the
    /// files written, as the game shows them.
    pub write: StageWrite<S>,
}

impl<S> Tunable<S> {
    /// The stage `stage`, changed by `knobs`, a try on it played by `play`
    /// and a changed one written by `write`.
    pub fn new(
        stage: S,
        knobs: Vec<Box<dyn Knob<S>>>,
        play: StagePlay<S>,
        write: StageWrite<S>,
    ) -> Self {
        Self {
            stage,
            knobs,
            play,
            write,
        }
    }
}

/// A [`Tunable`]'s one try: the stage, entrant index, seed, the turn it
/// stops at.
pub type StagePlay<S> = Box<dyn Fn(&S, usize, u64, u32) -> Result<PlayedTry, String> + Send + Sync>;

/// A [`Tunable`]'s writer: the files it wrote of a changed stage.
pub type StageWrite<S> = Box<dyn Fn(&S) -> Result<Vec<String>, String>>;

/// How the search has a setting played: given one try on the stage of
/// that setting (entrant index, seed, the turn it stops at) and the tries
/// to play, their report, judged. `autobalance` plays them on its threads.
pub type Evaluate<'a> = dyn FnMut(
        &(dyn Fn(usize, u64, u32) -> Result<PlayedTry, String> + Sync),
        &Tries,
    ) -> Result<PlaytestReport, String>
    + 'a;

/// [`Evaluate`], told the distance the setting has to beat, if the search
/// asks no more of it: once the entrants that played are that far from
/// their bands, their report may be answered without playing the rest
/// (`shuyi_core::autobalance_beating`).
pub type EvaluateBeating<'a> = dyn FnMut(
        &(dyn Fn(usize, u64, u32) -> Result<PlayedTry, String> + Sync),
        &Tries,
        Option<u64>,
    ) -> Result<PlaytestReport, String>
    + 'a;

/// A [`Tunable`] of any stage type, as `autobalance` runs it.
pub trait TunableStage {
    /// The search over the stage (`shuyi_core::autobalance_by`) as
    /// `settings` say, each setting played by `evaluate`, asking
    /// `should_stop` before each run; with `apply`, the stage found is
    /// written if it changed.
    fn search(
        &self,
        settings: &BalanceSettings,
        evaluate: &mut Evaluate<'_>,
        should_stop: &mut dyn FnMut() -> bool,
        apply: bool,
    ) -> Result<Searched, String>;

    /// [`search`](Self::search) with an `evaluate` that may cut a run
    /// short: what `autobalance` calls. It finds the same, sooner. Unless a
    /// stage overrides it, as [`Tunable`] does, every run is played whole.
    fn search_beating(
        &self,
        settings: &BalanceSettings,
        evaluate: &mut EvaluateBeating<'_>,
        should_stop: &mut dyn FnMut() -> bool,
        apply: bool,
    ) -> Result<Searched, String> {
        let whole = &mut |one: &(dyn Fn(usize, u64, u32) -> Result<PlayedTry, String> + Sync),
                          tries: &Tries| evaluate(one, tries, None);
        self.search(settings, whole, should_stop, apply)
    }
}

/// What [`TunableStage::search`] found.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Searched {
    /// The changes, the reports before and after and why it stopped; the
    /// stage itself stays the game's.
    pub balanced: Balanced<()>,
    /// With `apply`: the files the game wrote (none if nothing changed),
    /// or why it couldn't.
    pub written: Option<Result<Vec<String>, String>>,
}

impl<S: Clone + Sync> TunableStage for Tunable<S> {
    fn search(
        &self,
        settings: &BalanceSettings,
        evaluate: &mut Evaluate<'_>,
        should_stop: &mut dyn FnMut() -> bool,
        apply: bool,
    ) -> Result<Searched, String> {
        let whole = &mut |one: &(dyn Fn(usize, u64, u32) -> Result<PlayedTry, String> + Sync),
                          tries: &Tries,
                          _: Option<u64>| evaluate(one, tries);
        self.search_beating(settings, whole, should_stop, apply)
    }

    fn search_beating(
        &self,
        settings: &BalanceSettings,
        evaluate: &mut EvaluateBeating<'_>,
        should_stop: &mut dyn FnMut() -> bool,
        apply: bool,
    ) -> Result<Searched, String> {
        let knobs: Vec<&dyn Knob<S>> = self.knobs.iter().map(AsRef::as_ref).collect();
        let play = &self.play;
        let found = autobalance_beating(
            &self.stage,
            &knobs,
            settings,
            |stage, tries, beat| {
                let one = |e: usize, seed: u64, turns: u32| play(stage, e, seed, turns);
                evaluate(&one, tries, beat)
            },
            should_stop,
        )?;
        let written = apply.then(|| {
            if found.changes.is_empty() {
                Ok(Vec::new())
            } else {
                (self.write)(&found.stage)
            }
        });
        Ok(Searched {
            balanced: Balanced {
                stage: (),
                changes: found.changes,
                before: found.before,
                after: found.after,
                stop: found.stop,
                evaluations: found.evaluations,
            },
            written,
        })
    }
}

/// What a game gives the commands that run it. Only `frame-png`'s and
/// `lang-status`'s parts are required; a contract operation whose part a
/// game leaves out answers that the game's tools don't offer it.
#[diagnostic::on_unimplemented(
    message = "`{Self}` is not a game's tools: it doesn't implement `GameTools`",
    label = "write `impl GameTools for {Self}`, or use the engine's `BasicTools`",
    note = "only `frame_options`, `frame` and `lang` are required; every other operation has a default that says the game doesn't offer it",
    note = "the book's chapter: https://shuyi.dev/learn/book/tools-for-agents/"
)]
pub trait GameTools {
    /// The options the game adds to `frame-png`, which also start its
    /// game for `run`, `scene` and `playtest` (none: `&[]`).
    fn frame_options(&self) -> &[GameOption];

    /// What else `frame-png --help` says about the game's pictures.
    fn frame_notes(&self) -> &'static str {
        ""
    }

    /// Starts the game in its Harness as `options` say, plays `script`
    /// and paints the frame, each console pixel `scale` × `scale` (the
    /// game's choice if `None`).
    fn frame(
        &self,
        options: &[GameArg],
        script: &Script,
        scale: Option<u32>,
    ) -> Result<Shot, String>;

    /// `frame-png --every --count`: as [`frame`](Self::frame), the frames
    /// of `capture` after the script, in order. The default plays the
    /// game again for each ([`then_frames`]); a game whose `frame` is slow
    /// gives its own that plays it once.
    fn frames(
        &self,
        options: &[GameArg],
        script: &Script,
        scale: Option<u32>,
        capture: Capture,
    ) -> Result<Vec<Shot>, String> {
        (0..capture.count)
            .map(|i| self.frame(options, &then_frames(script, capture.frame_of(i)), scale))
            .collect()
    }

    /// `frame-png --target <id>` on a one-bit target: as
    /// [`frame`](Self::frame), but painted as the target's display shows
    /// it, most simply with [`to_one_bit`](shuyi_ui::frame::onebit::to_one_bit)
    /// and [`one_bit_picture`](crate::frame_png::one_bit_picture), each of
    /// its pixels `scale` × `scale` (1 if `None`).
    fn frame_one_bit(
        &self,
        target: &str,
        options: &[GameArg],
        script: &Script,
        scale: Option<u32>,
    ) -> Result<Shot, String> {
        let _ = (target, options, script, scale);
        Err(unsupported(
            "frame-png --target on a one-bit target",
            "frame_one_bit",
        ))
    }

    /// The game's languages.
    fn lang(&self) -> Result<GameLang, String>;

    /// `check`: every error of every validator of the game's content,
    /// each with its file and, when known, its line.
    fn check(&self) -> Result<Vec<ContentError>, String> {
        Err(unsupported("check", "check"))
    }

    /// `run` and `scene`: the game started headless as `options` say
    /// (its [`frame_options`](Self::frame_options)), most simply a
    /// [`Headless`](crate::contract::session::Headless) over its Harness.
    fn session(&self, options: &[GameArg]) -> Result<Box<dyn Session>, String> {
        let _ = options;
        Err(unsupported("run and scene", "session"))
    }

    /// `compare`: as [`session`](Self::session), with the text of the
    /// game's file `file` (its path in the game's files) changed by `edit`
    /// before the game loads, most simply a layer of that one file laid
    /// over the game's files. An error names the file: it isn't there or
    /// isn't text, or `edit`'s error.
    fn session_edited(
        &self,
        options: &[GameArg],
        file: &str,
        edit: &dyn Fn(&str) -> Result<String, String>,
    ) -> Result<Box<dyn Session>, String> {
        let _ = (options, file, edit);
        Err(unsupported("compare", "session_edited"))
    }

    /// `bench` on a one-bit target: the game started headless as `options`
    /// say on target `target` (its console and its buttons), each frame
    /// converted as the device converts it, most simply a
    /// [`Headless`](crate::contract::session::Headless) over its Harness on
    /// that target with a
    /// [`set_present_hook`](shuyi_platform::harness::Harness::set_present_hook)
    /// that runs [`to_one_bit`](shuyi_ui::frame::onebit::to_one_bit) on the
    /// frame. Left at its default, `bench` measures [`session`](Self::session)
    /// there and says the frames weren't converted.
    fn session_on(&self, target: &str, options: &[GameArg]) -> Result<Box<dyn Session>, String> {
        let _ = (target, options);
        Err(unsupported("bench on a one-bit target", "session_on"))
    }

    /// `run --session` and `scene --session`: the game's real start, made
    /// ready to play `record`, most simply a
    /// [`Headless`](crate::contract::session::Headless) over
    /// [`Harness::from_session`](shuyi_platform::harness::Harness::from_session),
    /// its error as text. The engine plays it. Give [`made`](Self::made)
    /// too, so a record another build made is refused as such.
    fn session_from(
        &self,
        record: &SessionRecord,
        stamps: Stamps,
    ) -> Result<Box<dyn Session>, String> {
        let _ = (record, stamps);
        Err(unsupported(
            "run --session and scene --session",
            "session_from",
        ))
    }

    /// `replay`: `record`, in the game's record format, re-run by its
    /// rules (for a turn game, [`turns`](crate::contract::replay::turns);
    /// for a tick game, [`ticks`](crate::contract::replay::ticks)).
    fn replay(&self, record: &Record) -> Result<ReplayRun, String> {
        let _ = record;
        Err(unsupported("replay", "replay"))
    }

    /// This build's stamp (`shuyi_core::made`): the game's word for its
    /// build and the fingerprint of the bundle it ships, most simply
    /// `Made::new(stamp, bundle.fingerprint())`. `replay` refuses a record
    /// stamped otherwise, and `playtest` keeps it in its history. `None`,
    /// the default: no record is checked.
    fn made(&self) -> Option<Made> {
        None
    }

    /// `playtest --stage`: the ids of the game's playtest stages, in the
    /// order `--every-stage` plays them. Empty, the default: one unnamed
    /// stage.
    fn playtest_stages(&self) -> Vec<String> {
        Vec::new()
    }

    /// `playtest`: the plan of `stage` (one of
    /// [`playtest_stages`](Self::playtest_stages), `None` if there are
    /// none), started as `input`'s game options say. Its numbers are those
    /// the tries are played with, the game's defaults filled in. A game's
    /// bot run is a plan too: one entrant and no checks.
    fn playtest_plan(
        &self,
        stage: Option<&str>,
        input: &PlaytestInput,
    ) -> Result<PlaytestPlan, String> {
        let _ = (stage, input);
        Err(unsupported("playtest", "playtest_plan"))
    }

    /// `playtest`: how many tries, from which seed, stopped at which turn,
    /// when the input doesn't say. The engine's defaults
    /// ([`DEFAULT_TRIES`]) unless the game has its own.
    fn playtest_defaults(&self) -> Tries {
        DEFAULT_TRIES
    }

    /// `autobalance`: the plan of `stage` (one of
    /// [`playtest_stages`](Self::playtest_stages), `None` if there are
    /// none), started as `input`'s game options say. Its numbers are those
    /// the search runs with, the defaults filled in.
    fn autobalance_plan(
        &self,
        stage: Option<&str>,
        input: &AutobalanceInput,
    ) -> Result<AutobalancePlan, String> {
        let _ = (stage, input);
        Err(unsupported("autobalance", "autobalance_plan"))
    }

    /// `import`: the kinds and formats to read a file with. The engine's
    /// standard ones unless the game adds its own. `patch` checks its
    /// edits with them too, and edits a file of a kind added with
    /// [`Importers::map_kind`] or [`Importers::kind_written_back`] through
    /// its value.
    fn importers(&self) -> Importers {
        Importers::standard()
    }

    /// `check --target`: the game's keymap and every screen it can show,
    /// for the check that its controls fit each target (ADR-0008 §3), most
    /// simply a [`GameControls`](shuyi_ui::input::fit::GameControls).
    /// `None`, the default, doesn't offer them: `check --target` then
    /// checks the display alone and says so. An error (the game's files
    /// don't load) fails the check.
    fn controls(&self) -> Option<Result<Box<dyn Controls>, String>> {
        None
    }

    /// `check --target`: how the game's frame fills a window until the
    /// player picks, which each target's `scale` in `shuyi.ron` is compared
    /// with: its settings' `GameSettings::DEFAULT_SCALE`, or what
    /// `BasicGame::scale_mode` gives. `None`, the default, doesn't offer
    /// it: `check --target` then says the scale isn't compared.
    fn scale(&self) -> Option<ScaleMode> {
        None
    }

    /// `check`: the game's font atlas, for the check that it draws every
    /// character of the game's text ([`lang`](Self::lang);
    /// `shuyi_assets::font::undrawn`), most simply the atlas it loads.
    /// `None`, the default, doesn't offer it: `check` then says the text
    /// isn't checked against it. An error (the atlas doesn't load) fails
    /// the check.
    fn font_atlas(&self) -> Option<Result<FontAtlasDef, String>> {
        None
    }

    /// `check`: draws each screen the game lists once, headless, with its
    /// text's faults collected
    /// ([`Ctx::collect_text_faults`](shuyi_ui::Ctx::collect_text_faults)),
    /// and hands each to `each`. `None`, the default, doesn't offer it:
    /// `check` then says no screen was drawn. An error (the game's files
    /// don't load) fails the check.
    fn draw_screens(&self, each: &mut dyn FnMut(DrawnScreen<'_>)) -> Option<Result<(), String>> {
        let _ = each;
        None
    }

    /// `check --target` on a one-bit target: the skin's palette and its
    /// pattern map for `target`, for the check that every role has
    /// patterns and the roles that tell things apart stay distinct
    /// (ADR-0008 §4; `shuyi_assets::onebit::check`). `None`, the default,
    /// doesn't offer them, and `check --target` says they weren't checked.
    /// An error (the files don't load) fails the check.
    fn one_bit(&self, _target: &str) -> Option<Result<OneBitSkin, String>> {
        None
    }

    /// `bake` and `check --baked`: what the game bakes for `target`
    /// (`None` for its default bundle), from which bundle, read with which
    /// formats. The target is the game's to pick layers and kinds by.
    fn bake(&self, target: Option<&str>) -> Result<GameBake, String> {
        let _ = target;
        Err(unsupported("bake and check --baked", "bake"))
    }

    /// `export` on a target that bakes its audio (the Playdate's): the sounds
    /// and music the game ships on `target`, whose profile's id it is. A game
    /// that leaves this at its default is silent there.
    fn audio(&self, target: &str) -> Result<GameAudio, String> {
        let _ = target;
        Err(unsupported("audio for a target that bakes it", "audio"))
    }

    /// `voice make`: where the game's voice clips go and the clips its plan
    /// wants, each with its cast voice
    /// ([`GameVoices::from_plan`](crate::contract::voice::GameVoices::from_plan)
    /// over its `Cast<VoiceSettings>` and `voice::plan`). A game that
    /// leaves this at its default has no voices to make.
    fn voices(&self) -> Result<GameVoices, String> {
        Err(unsupported("voice make", "voices"))
    }
}

/// What [`unsupported`]'s errors start with, which
/// [`is_unsupported`] tells them by.
const UNSUPPORTED: &str = "the game's tools don't offer ";

/// What a game whose tools don't offer `op` answers: they lack the
/// method `method`.
pub fn unsupported(op: &str, method: &str) -> String {
    format!("{UNSUPPORTED}{op} (GameTools::{method})")
}

/// Whether `error`, from a [`GameTools`] method, is [`unsupported`]'s:
/// the game left the method at its default.
pub fn is_unsupported(error: &str) -> bool {
    error.starts_with(UNSUPPORTED)
}

/// The problem code of `error`, from a [`GameTools`] method:
/// [`codes::NOT_OFFERED`] if [`is_unsupported`], else
/// [`codes::GAME_ERROR`].
pub fn code_of(error: &str) -> Code {
    if is_unsupported(error) {
        codes::NOT_OFFERED
    } else {
        codes::GAME_ERROR
    }
}

/// Runs `command` with `args` in the game's tool program of `project`
/// and returns its exit code; 3 if there is none, or cargo doesn't start
/// ([`codes::PROJECT_FILE`], [`codes::TOOLCHAIN`]).
pub fn run_in_game_program(project: &Project, command: &str, args: &[String]) -> u8 {
    let Some(program) = &project.config.game else {
        return crate::contract::cli::no_game(command, args);
    };
    match crate::cargo_command()
        .args(program.cargo_args(command, args))
        .current_dir(&project.root)
        .status()
    {
        Ok(status) => status
            .code()
            .and_then(|code| u8::try_from(code).ok())
            .unwrap_or(1),
        Err(e) => crate::contract::cli::setup_failed(
            command,
            args,
            codes::TOOLCHAIN,
            &format!("cannot run cargo: {e}"),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shuyi_core::bots::playtest::Band;

    /// A game that adds nothing to `frame-png`.
    struct Plain;

    impl GameTools for Plain {
        fn frame_options(&self) -> &[GameOption] {
            &[]
        }

        fn frame(&self, _: &[GameArg], _: &Script, _: Option<u32>) -> Result<Shot, String> {
            Err("no frame".to_owned())
        }

        fn lang(&self) -> Result<GameLang, String> {
            Ok(GameLang {
                lang: Lang::default(),
                variants: Vec::new(),
            })
        }
    }

    #[test]
    fn a_game_adds_no_options_or_notes_unless_it_says_so() {
        assert_eq!(Plain.frame_options(), &[]);
        assert_eq!(Plain.frame_notes(), "");
        let got = Plain.lang().unwrap().variants;
        assert!(got.is_empty(), "{got:?}");
        assert!(Plain.frame(&[], &Script::default(), None).is_err());
    }

    #[test]
    fn a_game_offers_no_contract_operation_unless_it_says_so() {
        assert_eq!(
            Plain.check().unwrap_err(),
            "the game's tools don't offer check (GameTools::check)"
        );
        let session = Plain.session(&[]).err().unwrap();
        assert_eq!(
            session,
            "the game's tools don't offer run and scene (GameTools::session)"
        );
        let on = Plain.session_on("playdate", &[]).err().unwrap();
        assert_eq!(
            on,
            "the game's tools don't offer bench on a one-bit target (GameTools::session_on)"
        );
        let record = Record {
            file: "a.ron".to_owned(),
            text: String::new(),
        };
        assert!(
            Plain
                .replay(&record)
                .unwrap_err()
                .contains("GameTools::replay")
        );
        let playtest = Plain
            .playtest_plan(None, &PlaytestInput::default())
            .err()
            .unwrap();
        assert!(playtest.contains("GameTools::playtest_plan"));
        let balance = Plain
            .autobalance_plan(None, &AutobalanceInput::default())
            .err()
            .unwrap();
        assert_eq!(
            balance,
            "the game's tools don't offer autobalance (GameTools::autobalance_plan)"
        );
        let got = Plain.playtest_stages();
        assert!(got.is_empty(), "{got:?}");
        assert_eq!(Plain.playtest_defaults(), DEFAULT_TRIES);
        assert_eq!(Plain.importers().kinds(), Importers::standard().kinds());
        assert_eq!(Plain.made(), None);
        assert!(Plain.controls().is_none());
        assert!(Plain.font_atlas().is_none());
        assert!(Plain.one_bit("playdate").is_none());
        assert_eq!(
            Plain
                .frame_one_bit("playdate", &[], &Script::default(), None)
                .unwrap_err(),
            "the game's tools don't offer frame-png --target on a one-bit target \
             (GameTools::frame_one_bit)"
        );
        assert_eq!(
            Plain.bake(Some("desktop")).unwrap_err(),
            "the game's tools don't offer bake and check --baked (GameTools::bake)"
        );
    }

    #[test]
    fn a_method_left_at_its_default_is_told_from_the_games_own_errors() {
        let error = Plain
            .playtest_plan(None, &PlaytestInput::default())
            .err()
            .unwrap();
        assert!(is_unsupported(&error));
        assert_eq!(code_of(&error), codes::NOT_OFFERED);
        assert!(!is_unsupported("records/a.ron: no turn 4"));
        assert_eq!(code_of("records/a.ron: no turn 4"), codes::GAME_ERROR);
    }

    #[test]
    fn with_no_game_tool_program_a_command_that_runs_the_game_exits_3() {
        let project = Project {
            root: std::path::PathBuf::from("."),
            config: crate::project::Config::default(),
        };
        assert_eq!(run_in_game_program(&project, "frame-png", &[]), 3);
    }

    #[test]
    fn each_new_gives_the_literal_it_replaces() {
        const SEED: GameOption = GameOption::new("--seed", "seed it").with_value(Some("N"));
        let literal = GameOption {
            flag: "--seed",
            value: Some("N"),
            help: "seed it",
        };
        assert_eq!(SEED, literal);
        let plain = GameOption::new("--hard", "harder");
        assert_eq!(
            (plain.flag, plain.value, plain.help),
            ("--hard", None, "harder")
        );
        let lang = GameLang::new(Lang::default(), vec!["m".to_owned()]);
        assert_eq!(lang.variants, ["m"]);
        let skin = OneBitSkin::new(
            "p.ron",
            PaletteDef::default(),
            "m.ron",
            PatternMapDef::default(),
        );
        let literal = OneBitSkin {
            palette_file: "p.ron".to_owned(),
            palette: PaletteDef::default(),
            map_file: "m.ron".to_owned(),
            map: PatternMapDef::default(),
        };
        assert_eq!(skin, literal);
        let made = GameBake::new(Bake::new("v1"), Bundle::new(Vec::new()), Formats::new());
        let literal = GameBake {
            bake: Bake::new("v1"),
            bundle: Bundle::new(Vec::new()),
            formats: Formats::new(),
            languages: None,
        };
        assert_eq!(format!("{made:?}"), format!("{literal:?}"));
        assert_eq!(
            made.with_languages("lang").languages.as_deref(),
            Some("lang")
        );
    }

    #[test]
    fn a_plan_starts_with_no_groups_and_every_entrant_by_default() {
        let entrants = vec![
            ("a".to_owned(), None),
            ("b".to_owned(), Some("hard".to_owned())),
        ];
        let plan = PlaytestPlan::new(
            "stage",
            entrants.clone(),
            Box::new(|names| vec![Check::rate(names[0], Vec::new(), Band { min: 0, max: 100 })]),
            Box::new(|_, _, _| Err("no try".to_owned())),
        );
        assert_eq!(plan.title, "stage");
        assert_eq!(plan.entrants, entrants);
        assert!(plan.groups.is_empty() && plan.default_entrants.is_empty());
        assert_eq!((plan.checks)(&["a"]).len(), 1);
        assert_eq!((plan.play)(0, 0, 1).unwrap_err(), "no try");
        let tunable = Tunable::new(
            7_u32,
            Vec::new(),
            Box::new(|stage: &u32, _, _, _| Err(format!("stage {stage}"))),
            Box::new(|_: &u32| Ok(vec!["s.ron".to_owned()])),
        );
        assert_eq!(tunable.stage, 7);
        assert!(tunable.knobs.is_empty());
        assert_eq!((tunable.play)(&3, 0, 0, 1).unwrap_err(), "stage 3");
        assert_eq!((tunable.write)(&3).unwrap(), ["s.ron"]);
        let plan = AutobalancePlan::new(
            "tuned",
            entrants.clone(),
            Box::new(|_| Vec::new()),
            Box::new(tunable),
        );
        assert_eq!(plan.title, "tuned");
        assert_eq!(plan.entrants, entrants);
        assert!(plan.groups.is_empty() && plan.default_entrants.is_empty());
        let got = (plan.checks)(&["a"]);
        assert!(got.is_empty(), "{got:?}");
    }

    /// Lowers the stage's one number.
    struct Lower;

    impl Knob<i64> for Lower {
        fn name(&self) -> &'static str {
            "lower"
        }

        fn range(&self) -> std::ops::RangeInclusive<i32> {
            0..=9
        }

        fn apply(&self, stage: &i64, step: i32) -> Option<i64> {
            Some(stage - i64::from(step))
        }

        fn describe(&self, step: i32) -> String {
            format!("{step} lower")
        }
    }

    /// A game's own stage, which knows [`TunableStage::search`] alone.
    struct Own(Tunable<i64>);

    impl TunableStage for Own {
        fn search(
            &self,
            settings: &BalanceSettings,
            evaluate: &mut Evaluate<'_>,
            should_stop: &mut dyn FnMut() -> bool,
            apply: bool,
        ) -> Result<Searched, String> {
            self.0.search(settings, evaluate, should_stop, apply)
        }
    }

    #[test]
    fn a_stage_that_knows_no_early_stop_plays_whole_runs_for_the_same_answer() {
        let tunable = || {
            Tunable::new(
                9_i64,
                vec![Box::new(Lower) as Box<dyn Knob<i64>>],
                Box::new(|&stage: &i64, _, seed, _| {
                    let tried = shuyi_core::bots::playtest::Tried {
                        seed,
                        outcome: None,
                        turns: 1,
                        measures: [(
                            "won".to_owned(),
                            i64::from(seed % 10 >= stage.unsigned_abs()),
                        )]
                        .into(),
                    };
                    Ok(PlayedTry::new(tried, 1))
                }),
                Box::new(|_: &i64| Ok(vec!["s.ron".to_owned()])),
            )
        };
        let won = shuyi_core::bots::playtest::Condition::new("won").with_min(Some(1));
        let checks = [Check::rate("a", vec![won], Band { min: 30, max: 60 })];
        let settings = BalanceSettings::new(Tries::new(10)).with_quick(10);
        let search = |stage: &dyn TunableStage| {
            let mut beats = Vec::new();
            let found = stage.search_beating(
                &settings,
                &mut |one, tries, beat| {
                    beats.push(beat.is_some());
                    let played: Result<Vec<_>, String> =
                        tries.seeds().map(|s| Ok(one(0, s, 1)?.tried)).collect();
                    let parts = vec![("a".to_owned(), played?)];
                    shuyi_core::bots::playtest::judge(parts, &checks).map_err(|e| e.to_string())
                },
                &mut || false,
                true,
            );
            (found.unwrap(), beats)
        };
        let (own, whole) = search(&Own(tunable()));
        let (cut, told) = search(&tunable());
        assert_eq!(own, cut);
        assert_eq!(own.balanced.changes[0].step, 2);
        assert_eq!(own.written, Some(Ok(vec!["s.ron".to_owned()])));
        // 9 whole, 8 and 7 against the best so far, then 8 again is known.
        assert_eq!(told, [false, true, true]);
        assert_eq!(whole, [false; 3]);
    }
}

#[cfg(test)]
mod start_tests {
    use super::*;

    const OPTIONS: [GameOption; 2] = [
        GameOption::new("--hard", "harder"),
        GameOption::new("--seed", "seed it").with_value(Some("N")),
    ];

    fn arg(flag: &str, value: Option<&str>) -> GameArg {
        GameArg {
            flag: flag.to_owned(),
            value: value.map(str::to_owned),
        }
    }

    #[test]
    fn nothing_given_is_fine_with_or_without_options() {
        assert_eq!(check_start(&[], &[]), Ok(()));
        assert_eq!(check_start(&OPTIONS, &[]), Ok(()));
    }

    #[test]
    fn every_option_given_right_passes() {
        let start = [arg("--hard", None), arg("--seed", Some("7"))];
        assert_eq!(check_start(&OPTIONS, &start), Ok(()));
    }

    #[test]
    fn a_wrong_option_is_named() {
        let err = |start: &[GameArg]| check_start(&OPTIONS, start).unwrap_err();
        assert_eq!(err(&[arg("--hrad", None)]), "unknown option: --hrad");
        assert_eq!(err(&[arg("--seed", None)]), "--seed needs a value");
        assert_eq!(err(&[arg("--hard", Some("1"))]), "--hard takes no value");
        assert_eq!(
            check_start(&[], &[arg("--hard", None)]).unwrap_err(),
            "unknown option: --hard"
        );
    }
}
