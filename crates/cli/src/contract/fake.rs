//! A game and a session made up for the contract's tests: each answer is
//! what the test sets.

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::ops::RangeInclusive;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use shuyi_assets::ContentError;
use shuyi_assets::audio::{AudioManifest, Bytes as AudioBytes, CreditRef, Files, SoundCue};
use shuyi_assets::bundle::{Bundle, Layer};
use shuyi_assets::font::FontAtlasDef;
use shuyi_assets::format::Formats;
use shuyi_assets::lang::{Lang, LangPackRon, from_bundle};
use shuyi_assets::names::Names;
use shuyi_assets::pack::Bake;
use shuyi_assets::palette::PaletteDef;
use shuyi_ui::frame::console::ScaleMode;
use shuyi_ui::input::KeymapDef;
use shuyi_ui::input::fit::{Controls, GameControls, ScreenActions};
use shuyi_ui::toy::Action;

use shuyi_core::bots::playtest::{Band, Check, Condition, PlayedTry, Tried, Tries, Want};
use shuyi_core::{ContentHash, Knob, Made};

use super::autobalance::AutobalanceInput;
use super::perf::PerfRead;
use super::playtest::{DEFAULT_TRIES, PlaytestInput, Summary};
use super::replay::{Record, ReplayRun, ReplayStep, turns};
use super::session::{Dropped, Event, LogEntry, ModuleEntry, Scene, Session, Sound};
use crate::frame_png::{Image, Script, Shot, Step};
use crate::game::{
    AutobalancePlan, DrawnScreen, GameArg, GameAudio, GameBake, GameLang, GameOption, GameTools,
    OneBitSkin, PlaytestChecks, PlaytestLines, PlaytestPlan, Tunable, unsupported,
};
use shuyi_platform::script::wait_frames;
use shuyi_ui::perf::{FrameRecord, HeapSnapshot, PerfRing};

/// A session that counts frames as the Harness does (two a key, sixty a
/// second of waiting) and shows what it was given.
#[derive(Debug, Clone, PartialEq)]
pub struct FakeSession {
    /// Frames run.
    pub frames: u32,
    /// The open screens.
    pub screens: Vec<String>,
    /// The quit's frame.
    pub quit: Option<u32>,
    /// The scene, or why there is none.
    pub scene: Result<Scene, String>,
    /// The log's lines.
    pub log: Vec<LogEntry>,
    /// How many lines the log dropped.
    pub log_dropped: u32,
    /// The modules installed.
    pub modules: Vec<ModuleEntry>,
    /// The frames' records it measured, oldest first, numbered from 0.
    pub perf: Vec<FrameRecord>,
    /// Whether [`Session::set_perf`] turned perf on.
    pub perf_on: bool,
    /// The heap snapshots it takes, in turn: each
    /// [`Session::heap_snapshot`] takes the first left.
    pub snapshots: Vec<HeapSnapshot>,
    /// What [`Session::play`] panics with, if anything: a game that
    /// panics.
    pub panics: Option<&'static str>,
    /// The step that can't play, counted from 1, and why, if one can't:
    /// [`Session::play`] plays the steps before it, then answers
    /// `step N: why`.
    pub fails: Option<(usize, &'static str)>,
}

impl FakeSession {
    /// A session on screen `top`, with a scene of `text`.
    pub fn on(top: &str, text: &str) -> Self {
        Self {
            frames: 0,
            screens: vec![top.to_owned()],
            quit: None,
            scene: Ok(Scene {
                screen: top.to_owned(),
                kind: "grid map".to_owned(),
                text: text.to_owned(),
                data: serde_json::json!({ "turn": 1 }),
                shape: None,
            }),
            log: Vec::new(),
            log_dropped: 0,
            modules: Vec::new(),
            perf: Vec::new(),
            perf_on: false,
            snapshots: Vec::new(),
            panics: None,
            fails: None,
        }
    }
}

impl Session for FakeSession {
    fn play(&mut self, script: &Script) -> Result<(), String> {
        if let Some(message) = self.panics {
            panic!("{message}");
        }
        for (i, step) in script.steps.iter().enumerate() {
            if let Some((n, why)) = self.fails
                && n == i + 1
            {
                return Err(format!("step {n}: {why}"));
            }
            self.frames += match step {
                Step::Keys(keys) | Step::Pad(keys) => {
                    2 * u32::try_from(keys.split_whitespace().count()).unwrap_or(0)
                }
                Step::Act(_) => 2,
                Step::Wait(seconds) => wait_frames(*seconds),
                // Drawn again, as the Harness does: no frame passes.
                Step::Debug(_) => 0,
                // A step a later engine adds: a frame.
                _ => 1,
            };
        }
        Ok(())
    }

    fn idle(&mut self, frames: u32) {
        self.frames += frames;
    }

    fn actions(&self) -> Vec<String> {
        ["Up", "Down", "Left", "Right", "Confirm", "Cancel"]
            .map(str::to_owned)
            .to_vec()
    }

    fn frame_count(&self) -> u32 {
        self.frames
    }

    fn screens(&self) -> Vec<String> {
        self.screens.clone()
    }

    fn quit_frame(&self) -> Option<u32> {
        self.quit
    }

    fn snapshot(&self) -> String {
        "AB\n--- colours ---\nab\n".to_owned()
    }

    fn events(&self) -> Vec<Event> {
        vec![Event::Opened {
            frame: 1,
            screen: self.screens.last().cloned().unwrap_or_default(),
        }]
    }

    fn sounds(&self) -> Vec<Sound> {
        let click = Sound {
            frame: 1,
            cue: "click".to_owned(),
        };
        vec![click.clone(), click]
    }

    fn dropped_sounds(&self) -> Vec<Dropped> {
        vec![Dropped {
            frame: 1,
            cue: "click".to_owned(),
            why: "gap".to_owned(),
        }]
    }

    fn scene(&self) -> Result<Scene, String> {
        self.scene.clone()
    }

    fn log(&self) -> Vec<LogEntry> {
        self.log.clone()
    }

    fn log_dropped(&self) -> u32 {
        self.log_dropped
    }

    fn modules(&self) -> Vec<ModuleEntry> {
        self.modules.clone()
    }

    fn set_perf(&mut self, on: bool) {
        self.perf_on = on;
    }

    /// Its records, read from a ring that keeps them all.
    fn perf(&self, since: u64, max: u32) -> PerfRead {
        if self.perf.is_empty() {
            return PerfRead::none(since);
        }
        let mut ring = PerfRing::new(self.perf.len());
        for record in &self.perf {
            ring.push(record.clone());
        }
        PerfRead::of(&ring, since).first(max)
    }

    fn heap_snapshot(&mut self) -> Option<HeapSnapshot> {
        (!self.snapshots.is_empty()).then(|| self.snapshots.remove(0))
    }

    /// A picture one pixel high, a pixel wide per frame run, each
    /// `scale` × `scale`.
    fn picture(&self, scale: Option<u32>) -> Result<Image, String> {
        let scale = scale.unwrap_or(1);
        let (width, height) = (self.frames.max(1) * scale, scale);
        Ok(Image {
            width,
            height,
            rgba: vec![255; width as usize * height as usize * 4],
        })
    }
}

/// The stamp of engine `engine`, game `game` and content `content`.
pub fn stamp(engine: &str, game: &str, content: ContentHash) -> Made {
    let mut made = Made::new(game, content);
    made.engine = engine.to_owned();
    made
}

/// A counter's rules that panic on command 9, unless fixed (the second
/// field): what a `turns` record of the [`Fake`] runs, `turns 1,1,9`.
#[derive(Debug, Clone, serde::Serialize)]
pub struct Brittle(pub u32, pub bool);

/// The line of [`Brittle`]'s panic, for the tests that read its place.
pub const BRITTLE_LINE: u32 = line!() + 14;

impl shuyi_core::TurnRules for Brittle {
    type Command = u32;
    type Event = u32;
    type Error = String;
    type Outcome = u32;

    fn check(&self, _: &u32) -> Result<(), String> {
        Ok(())
    }

    fn apply(&mut self, add: &u32) -> Result<Vec<u32>, String> {
        self.0 += add.min(&1);
        assert!(*add != 9 || self.1, "nine is too many");
        self.0 += add.saturating_sub(1);
        Ok(vec![self.0])
    }

    fn legal_commands(&self) -> Vec<u32> {
        vec![1, 9]
    }

    fn outcome(&self) -> Option<u32> {
        (self.0 >= 10).then_some(self.0)
    }
}

/// A game whose tools answer what the test sets.
pub struct Fake {
    /// `check`'s answer.
    pub check: Result<Vec<ContentError>, String>,
    /// `session`'s session, or why there is none.
    pub session: Result<FakeSession, String>,
    /// What starting a session panics with, if anything: a game whose
    /// first screen panics.
    pub start_panics: Option<&'static str>,
    /// `replay`: a run of the record's text, a hash a line.
    pub replay: Result<(), String>,
    /// This build's stamp, or none.
    pub made: Option<Made>,
    /// Whether its rules are fixed: a `turns` record's command 9 then
    /// adds 9 instead of panicking ([`Brittle`]).
    pub fixed: bool,
    /// Its playtest, or why its plan doesn't load.
    pub playtest: Result<FakePlaytest, String>,
    /// The inputs its playtest plans were asked for with, in turn.
    pub planned: Mutex<Vec<PlaytestInput>>,
    /// Its autobalance, or why its plan doesn't load.
    pub balance: Result<FakeBalance, String>,
    /// The inputs its autobalance plans were asked for with, in turn.
    pub balanced: Mutex<Vec<AutobalanceInput>>,
    /// The stages its autobalance wrote, in turn.
    pub wrote: Arc<Mutex<Vec<u32>>>,
    /// The files `bake` bakes (its names table and palette are baked), or
    /// none if it doesn't offer `bake`.
    pub sources: Option<&'static [(&'static str, &'static [u8])]>,
    /// The folder of `sources` its language packs are in, if its bake names
    /// one (`bake --lang`).
    pub languages: Option<&'static str>,
    /// Whether it offers its controls (a keymap with no table of a
    /// target's, and a title screen that declares nothing), or why they
    /// don't load; `None`: it doesn't offer them.
    pub controls: Option<Result<(), String>>,
    /// The scale its game draws; `None`: it doesn't offer it.
    pub scale: Option<ScaleMode>,
    /// Whether the game whose controls it offers takes no controller
    /// (`GameData::takes_controller` is `false`); it takes one by default.
    pub no_controller: bool,
    /// Whether that game takes no pointer (`GameData::takes_pointer` is
    /// `false`); it takes one by default.
    pub no_pointer: bool,
    /// Its one-bit skin, or why it doesn't load; `None`: it doesn't offer
    /// one.
    pub one_bit: Option<Result<OneBitSkin, String>>,
    /// Its languages (empty English by default), or why they don't load.
    pub lang: Result<Lang, String>,
    /// Its font atlas, or why it doesn't load; `None`: it doesn't offer
    /// one. An empty atlas by default, which the empty text needs nothing
    /// of.
    pub font_atlas: Option<Result<FontAtlasDef, String>>,
    /// The sound files it ships on every target that bakes its audio, by
    /// name, a cue each, and no music; `None`: it doesn't offer audio.
    pub sounds: Option<Vec<(String, Vec<u8>)>>,
}

/// A game's sources: a names table, a palette and a picture.
pub static SOURCES: &[(&str, &[u8])] = &[
    ("data/names.ron", br#"{"hero": "Ana"}"#),
    ("data/palette.ron", br##"{"black": "#000000"}"##),
    ("images/a.png", b"not really a picture"),
];

/// The sources of a game in five languages: [`SOURCES`], its English, and
/// packs `fr`, `ja` (with its own picture), `pt` and `pt-BR`.
pub static SPOKEN: &[(&str, &[u8])] = &[
    ("data/names.ron", br#"{"hero": "Ana"}"#),
    ("data/palette.ron", br##"{"black": "#000000"}"##),
    ("en.ron", br#"{"title": "Moon"}"#),
    ("images/a.png", b"not really a picture"),
    (
        "lang/fr/lang.ron",
        br#"(name: "Francais", made_by: Machine)"#,
    ),
    ("lang/fr/ui.ron", b"[]"),
    ("lang/ja/files/images/a.png", b"its picture"),
    (
        "lang/ja/lang.ron",
        br#"(name: "Nihongo", made_by: Machine)"#,
    ),
    ("lang/ja/ui.ron", b"[]"),
    (
        "lang/pt-BR/lang.ron",
        br#"(name: "Portugues do Brasil", made_by: Machine)"#,
    ),
    ("lang/pt-BR/ui.ron", b"[]"),
    (
        "lang/pt/lang.ron",
        br#"(name: "Portugues", made_by: Machine)"#,
    ),
    ("lang/pt/ui.ron", b"[]"),
];

impl Fake {
    /// A game whose sources are `sources`, with its languages in `lang/`
    /// read from them and named to its bake.
    pub fn spoken(sources: &'static [(&'static str, &'static [u8])]) -> Self {
        let bundle = Bundle::new(vec![Layer::table("base", sources)]);
        let packs = LangPackRon::unlimited().source_file("en.ron");
        let lang = from_bundle(&Formats::standard(), &bundle, "lang", packs, |_| Ok(()));
        Self {
            sources: Some(sources),
            languages: Some("lang"),
            lang: lang.map_err(|errors| format!("{errors:?}")),
            ..Self::default()
        }
    }
}

impl Default for Fake {
    fn default() -> Self {
        Self {
            check: Ok(Vec::new()),
            session: Ok(FakeSession::on("stage", "map")),
            start_panics: None,
            replay: Ok(()),
            made: None,
            fixed: false,
            playtest: Ok(FakePlaytest::default()),
            planned: Mutex::new(Vec::new()),
            balance: Ok(FakeBalance::default()),
            balanced: Mutex::new(Vec::new()),
            wrote: Arc::new(Mutex::new(Vec::new())),
            sources: Some(SOURCES),
            languages: None,
            controls: None,
            scale: None,
            no_controller: false,
            no_pointer: false,
            one_bit: None,
            lang: Ok(Lang::default()),
            font_atlas: Some(Ok(FontAtlasDef::default())),
            sounds: None,
        }
    }
}

/// The fake's playtest. Its entrants are `walk` and `run` (labelled
/// `fast`), both in the group `all`. Its checks are a rate each, that
/// half its tries or more be won (floored there too), and that `run`'s
/// turns be lower than `walk`'s. Each try ends `outcome` (unfinished if
/// `None`), `walk`'s at the turn limit and `run`'s a turn sooner, won
/// unless its stage's name starts with `hard`; the try of seed `fail`
/// fails, and each takes `sleep`. A try applies two commands a turn, and
/// `walk` keeps a record of each, `(seed: N)`; `run` keeps none. `walk`'s
/// summary is the sum of `won` and the median of `turns`; `run` has none.
/// With `unchecked`, it has no checks: a plain bot run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FakePlaytest {
    /// Its stages.
    pub stages: Vec<String>,
    /// Its default tries.
    pub defaults: Tries,
    /// The entrants that play when none is asked for.
    pub default_entrants: Vec<String>,
    /// How a try ends.
    pub outcome: Option<&'static str>,
    /// The seed whose try fails.
    pub fail: Option<u64>,
    /// How long each try takes.
    pub sleep: Duration,
    /// Whether it has no checks.
    pub unchecked: bool,
    /// Its note on the stage: with one, it has a table of each entrant's
    /// tries in two rows too.
    pub note: Option<&'static str>,
}

impl Default for FakePlaytest {
    fn default() -> Self {
        Self {
            stages: Vec::new(),
            defaults: DEFAULT_TRIES,
            default_entrants: Vec::new(),
            outcome: Some("Won"),
            fail: None,
            sleep: Duration::ZERO,
            unchecked: false,
            note: None,
        }
    }
}

/// The fake's autobalance: its playtest's entrants and checks on a stage
/// that is a number, `hard`, the try of seed `s` won when `s % 10`
/// reaches it. Over seeds in tens, `hard` 5 or less is in the checks'
/// band (half the tries or more won). Its knob, `ease`, lowers it a step
/// at a time; writing a stage records it in [`Fake::wrote`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FakeBalance {
    /// The stage as authored.
    pub hard: u32,
    /// Why writing fails, if it does.
    pub write_fails: Option<&'static str>,
    /// Whether every try reaches the turn limit unfinished (won or lost
    /// all the same).
    pub unfinished: bool,
}

impl Default for FakeBalance {
    /// Hard 8: two tries in ten won.
    fn default() -> Self {
        Self {
            hard: 8,
            write_fails: None,
            unfinished: false,
        }
    }
}

/// The fake's knob: a step lowers `hard` by one.
struct Ease {
    from: u32,
}

impl Knob<u32> for Ease {
    fn name(&self) -> &'static str {
        "ease"
    }

    fn range(&self) -> RangeInclusive<i32> {
        -i32::try_from(self.from).unwrap_or(0)..=0
    }

    fn apply(&self, hard: &u32, step: i32) -> Option<u32> {
        hard.checked_add_signed(step)
    }

    fn describe(&self, step: i32) -> String {
        format!("{} easier", step.unsigned_abs())
    }
}

/// The fake's table of an entrant's tries, a row a measure, each naming the
/// entrant's index.
pub fn fake_table(entrant: usize, tries: &[Tried]) -> Vec<String> {
    let total = |name: &str| {
        tries
            .iter()
            .filter_map(|t| t.measures.get(name))
            .sum::<i64>()
    };
    ["won", "turns"]
        .map(|name| format!("entrant {entrant} {name}: {}", total(name)))
        .to_vec()
}

/// The fake's checks over the entrants that play, `names`.
pub fn fake_checks(names: &[&str]) -> Vec<Check> {
    let mut checks: Vec<Check> = names
        .iter()
        .map(|&name| {
            Check::rate(
                name.to_owned(),
                vec![Condition::new("won").with_min(Some(1))],
                Band { min: 50, max: 100 },
            )
            .with_floor(Some(50))
        })
        .collect();
    if names.contains(&"walk") && names.contains(&"run") {
        checks.push(Check::median("run", "turns", Want::Lower, "walk"));
    }
    checks
}

/// The fake's start option.
pub const OPTIONS: [GameOption; 1] = [GameOption {
    flag: "--seed",
    value: Some("N"),
    help: "seed it\nwith N",
}];

impl GameTools for Fake {
    fn frame_options(&self) -> &[GameOption] {
        &OPTIONS
    }

    fn frame(&self, _: &[GameArg], _: &Script, _: Option<u32>) -> Result<Shot, String> {
        Err("no frame".to_owned())
    }

    fn lang(&self) -> Result<GameLang, String> {
        Ok(GameLang {
            lang: self.lang.clone()?,
            variants: Vec::new(),
        })
    }

    fn check(&self) -> Result<Vec<ContentError>, String> {
        self.check.clone()
    }

    fn session(&self, _: &[GameArg]) -> Result<Box<dyn Session>, String> {
        if let Some(message) = self.start_panics {
            panic!("{message}");
        }
        let session = self.session.clone()?;
        Ok(Box::new(session))
    }

    /// Each line of the record is a step's hash; a line `refused` is a
    /// refused command. A first line `made <engine> <game> <content>` is
    /// its stamp ([`stamp`]).
    fn replay(&self, record: &Record) -> Result<ReplayRun, String> {
        self.replay.clone()?;
        if let Some(commands) = record.text.strip_prefix("turns ") {
            let commands: Vec<u32> = (commands.split(','))
                .map(|c| c.trim().parse().map_err(|e| format!("{c}: {e}")))
                .collect::<Result<_, String>>()?;
            return turns(&record.file, Brittle(0, self.fixed), &commands);
        }
        let mut lines = record.text.lines().peekable();
        let made = lines.next_if(|line| line.starts_with("made ")).map(|line| {
            let parts: Vec<&str> = line.split(' ').collect();
            let content = parts.get(3).and_then(|c| c.parse().ok());
            stamp(
                parts[1],
                parts.get(2).unwrap_or(&""),
                content.unwrap_or_default(),
            )
        });
        let steps = (0..)
            .zip(lines)
            .map(|(step, line)| {
                let mut done =
                    ReplayStep::new(step, (step > 0).then(|| format!("Step{step}")), line);
                done.events = vec!["Moved".to_owned()];
                done.refused = (line == "refused").then(|| "no".to_owned());
                done
            })
            .collect();
        Ok(ReplayRun {
            record: record.file.clone(),
            steps,
            outcome: Some("Won".to_owned()),
            made,
        })
    }

    fn made(&self) -> Option<Made> {
        self.made.clone()
    }

    fn playtest_stages(&self) -> Vec<String> {
        self.playtest.as_ref().map_or_default(|p| p.stages.clone())
    }

    fn playtest_defaults(&self) -> Tries {
        self.playtest.as_ref().map_or(DEFAULT_TRIES, |p| p.defaults)
    }

    fn playtest_plan(
        &self,
        stage: Option<&str>,
        input: &PlaytestInput,
    ) -> Result<PlaytestPlan, String> {
        if let Ok(mut planned) = self.planned.lock() {
            planned.push(input.clone());
        }
        let fake = self.playtest.clone()?;
        let won = i64::from(!stage.is_some_and(|s| s.starts_with("hard")));
        let (outcome, fail, sleep) = (fake.outcome, fake.fail, fake.sleep);
        let checks: PlaytestChecks = if fake.unchecked {
            Box::new(|_| Vec::new())
        } else {
            Box::new(fake_checks)
        };
        let notes = fake.note.into_iter().map(str::to_owned).collect();
        let lines: Option<PlaytestLines> = fake.note.map(|_| Box::new(fake_table) as PlaytestLines);
        Ok(PlaytestPlan {
            title: format!("the fake on {}", stage.unwrap_or("its stage")),
            entrants: vec![
                ("walk".to_owned(), None),
                ("run".to_owned(), Some("fast".to_owned())),
            ],
            groups: [("all".to_owned(), vec!["walk".to_owned(), "run".to_owned()])].into(),
            default_entrants: fake.default_entrants,
            checks,
            play: Box::new(move |entrant, seed, turns| {
                std::thread::sleep(sleep);
                if fail == Some(seed) {
                    return Err("refused".to_owned());
                }
                // `run` ends a turn sooner than `walk`.
                let turns = turns.saturating_sub(u32::try_from(entrant).unwrap_or(0));
                let tried = Tried {
                    seed,
                    outcome: outcome.map(str::to_owned),
                    turns,
                    measures: [("won".to_owned(), won), ("turns".to_owned(), turns.into())].into(),
                };
                let mut one = PlayedTry::new(tried, turns * 2);
                if entrant == 0 {
                    one.record = Some(format!("(seed: {seed})"));
                }
                Ok(one)
            }),
            summary: vec![vec![Summary::sum("won"), Summary::median("turns")]],
            notes,
            lines,
            keep_commands: true,
        })
    }

    fn autobalance_plan(
        &self,
        stage: Option<&str>,
        input: &AutobalanceInput,
    ) -> Result<AutobalancePlan, String> {
        if let Ok(mut balanced) = self.balanced.lock() {
            balanced.push(input.clone());
        }
        let fake = self.balance.clone()?;
        let (wrote, unfinished, fails) =
            (Arc::clone(&self.wrote), fake.unfinished, fake.write_fails);
        Ok(AutobalancePlan {
            title: format!("the fake on {}", stage.unwrap_or("its stage")),
            entrants: vec![
                ("walk".to_owned(), None),
                ("run".to_owned(), Some("fast".to_owned())),
            ],
            groups: [("all".to_owned(), vec!["walk".to_owned(), "run".to_owned()])].into(),
            default_entrants: Vec::new(),
            checks: Box::new(fake_checks),
            stage: Box::new(Tunable {
                stage: fake.hard,
                knobs: vec![Box::new(Ease { from: fake.hard })],
                play: Box::new(move |&hard, entrant, seed, turns| {
                    // `run` ends a turn sooner than `walk`.
                    let turns = turns.saturating_sub(u32::try_from(entrant).unwrap_or(0));
                    let won = i64::from(seed % 10 >= u64::from(hard));
                    let outcome = if won == 1 { "Won" } else { "Lost" };
                    let tried = Tried {
                        seed,
                        outcome: (!unfinished).then(|| outcome.to_owned()),
                        turns,
                        measures: [("won".to_owned(), won), ("turns".to_owned(), turns.into())]
                            .into(),
                    };
                    Ok(PlayedTry::new(tried, turns * 2))
                }),
                write: Box::new(move |&hard| {
                    if let Some(e) = fails {
                        return Err(e.to_owned());
                    }
                    if let Ok(mut wrote) = wrote.lock() {
                        wrote.push(hard);
                    }
                    Ok(vec!["stage.ron".to_owned()])
                }),
            }),
        })
    }

    fn controls(&self) -> Option<Result<Box<dyn Controls>, String>> {
        let offered = self.controls.clone()?;
        if let Err(e) = offered {
            return Some(Err(e));
        }
        let title = ScreenActions::<Action>::undeclared("title");
        let game = GameControls::new(KeymapDef::default())
            .with(title)
            .with_controller(!self.no_controller)
            .with_pointer(!self.no_pointer);
        Some(Ok(Box::new(game)))
    }

    fn scale(&self) -> Option<ScaleMode> {
        self.scale
    }

    fn one_bit(&self, _target: &str) -> Option<Result<OneBitSkin, String>> {
        self.one_bit.clone()
    }

    fn font_atlas(&self) -> Option<Result<FontAtlasDef, String>> {
        self.font_atlas.clone()
    }

    /// One screen with nothing wrong in it.
    fn draw_screens(&self, each: &mut dyn FnMut(DrawnScreen<'_>)) -> Option<Result<(), String>> {
        each(DrawnScreen::new("fake"));
        Some(Ok(()))
    }

    /// Its sounds, read from a copy of them kept for the rest of the test
    /// run, since `GameAudio` reads with `'static` functions.
    fn audio(&self, _target: &str) -> Result<GameAudio, String> {
        fn shown(file: &str) -> String {
            format!("sounds/{file}")
        }
        fn kept(_: &str) -> bool {
            false
        }
        let sounds = self
            .sounds
            .clone()
            .ok_or_else(|| unsupported("audio for a target that bakes it", "audio"))?;
        let mut manifest = AudioManifest::default();
        for (name, _) in &sounds {
            let cue = SoundCue::new(vec![name.clone()], 100, CreditRef::Own);
            manifest.sounds.insert(name.clone(), cue);
        }
        let table: &'static BTreeMap<String, Vec<u8>> =
            Box::leak(Box::new(sounds.into_iter().collect()));
        let read: &'static dyn Fn(&str) -> AudioBytes = Box::leak(Box::new(|file: &str| {
            table.get(file).map(|b| Cow::Owned(b.clone()))
        }));
        Ok(GameAudio::new(
            manifest,
            Files::new(read, &shown, &kept, "music"),
        ))
    }

    fn bake(&self, target: Option<&str>) -> Result<GameBake, String> {
        let sources = self.sources.ok_or("no bake")?;
        let game = GameBake::new(
            Bake::new(format!("fake for {}", target.unwrap_or("all")))
                .asset::<Names>("data/names")
                .asset::<PaletteDef>("data/palette")
                .first("images/"),
            Bundle::new(vec![Layer::table("base", sources)]),
            Formats::standard(),
        );
        Ok(match self.languages {
            Some(dir) => game.with_languages(dir),
            None => game,
        })
    }
}

/// The file at a path held unreadable while it lives: opened shared with
/// no other reader on Windows, its permissions none on Unix (its own put
/// back as it ends).
pub struct Unreadable {
    #[cfg(windows)]
    _held: std::fs::File,
    #[cfg(unix)]
    path: std::path::PathBuf,
    /// The file's own permissions, put back as it ends.
    #[cfg(unix)]
    before: std::fs::Permissions,
}

/// The file at `path` held [`Unreadable`]; `None` where it can't be (a
/// superuser reads a file whatever its permissions, and other systems).
pub fn unreadable(path: &std::path::Path) -> Option<Unreadable> {
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        let held = std::fs::OpenOptions::new()
            .read(true)
            .share_mode(0)
            .open(path)
            .ok()?;
        Some(Unreadable { _held: held })
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let before = std::fs::metadata(path).ok()?.permissions();
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o000)).ok()?;
        let held = Unreadable {
            path: path.to_owned(),
            before,
        };
        std::fs::read(path).is_err().then_some(held)
    }
    #[cfg(not(any(windows, unix)))]
    {
        let _ = path;
        None
    }
}

#[cfg(unix)]
impl Drop for Unreadable {
    fn drop(&mut self) {
        let _ = std::fs::set_permissions(&self.path, self.before.clone());
    }
}
