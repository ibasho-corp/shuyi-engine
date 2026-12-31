//! `autobalance` through the tool contract (`shuyi_cli::contract::autobalance`):
//! the stage `balance.ron` tunes, whose foe never trips, searched on
//! threads until the walker sees it stumble as often as `balance.ron`'s
//! band wants, as the core's search finds it on one thread; the time
//! limit, and `--apply` writing the tuning found.

use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

use hello_grid::Hello;
use hello_grid::rules::{Side, Stage, Tuning};
use hello_grid::tools::{
    BALANCE_FILE, ENTRANTS, HeadStart, HelloTools, Hero, Trip, autobalance_plan, balance, knobs,
    playtest_checks,
};
use shuyi::core::prelude::Bot;
use shuyi::prelude::test::{BalanceSettings, Change, Entrant, Measure, Stop, Tries, play_try};
use shuyi_cli::prelude::{
    AutobalanceInput, AutobalanceOutput, AutobalancePlan, GameArg, GameLang, GameOption, GameTools,
    Script, Shot, Tunable, autobalance,
};

/// Seeds 0 to 49 decide, quick runs of 10, at most 40 runs: the search of
/// `balance.rs`.
fn input(more: impl FnOnce(&mut AutobalanceInput)) -> AutobalanceInput {
    let mut input = AutobalanceInput::default();
    input.tries = Some(50);
    input.quick = Some(10);
    input.budget = Some(40);
    more(&mut input);
    input
}

/// What `autobalance` found on `game` with `input`, which ran, its times
/// left out.
fn found(game: &dyn GameTools, input: &AutobalanceInput) -> AutobalanceOutput {
    let answer = autobalance(game, input);
    assert!(answer.error.is_none(), "{:?}", answer.error);
    let mut output = answer.result.unwrap_or_else(|| panic!("no result"));
    (output.seconds, output.seconds_per_try) = (0.0, 0.0);
    output
}

#[test]
fn balance_ron_starts_from_a_foe_that_never_trips() {
    let file = balance().unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        file.tuning,
        Tuning {
            trip_percent: 0,
            foe_waits: 0
        }
    );
    assert_eq!(file.checks.len(), 1);
}

#[test]
fn the_tool_contract_finds_what_the_core_finds_on_one_thread() {
    let output = found(&HelloTools, &input(|i| i.threads = Some(4)));
    assert!(output.in_bands);
    assert_eq!(output.stop, Stop::InBands);
    assert_eq!(
        output.changes,
        [Change::new(
            "trip",
            4,
            "the foe trips 20% of the time, not 0%"
        )]
    );
    assert_eq!(output.written, None);
    assert_eq!(
        output.title,
        "the stage (files/stage.map), tuned as balance.ron says"
    );
    // The core's search over the same stage, knobs, heroes and checks.
    let game = Hello::load().unwrap_or_else(|e| panic!("{e:?}"));
    let file = balance().unwrap_or_else(|e| panic!("{e}"));
    let stage =
        Stage::with_tuning(&game.stage_map, 0, file.tuning).unwrap_or_else(|e| panic!("{e}"));
    let (trip, head_start) = knobs(file.tuning);
    let entrants: Vec<&dyn Entrant<Stage, Stage>> = ENTRANTS
        .iter()
        .map(|e| e as &dyn Entrant<Stage, Stage>)
        .collect();
    let mut checks = playtest_checks().unwrap_or_else(|e| panic!("{e}"));
    checks.extend(file.checks);
    let settings = BalanceSettings::new(Tries::new(50)).with_evaluations(40);
    assert_eq!(output.settings, settings);
    let core = shuyi::prelude::test::autobalance(
        &stage,
        &[&trip, &head_start],
        &entrants,
        &checks,
        &settings,
    )
    .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(output.changes, core.changes);
    assert_eq!((output.before, output.after), (core.before, core.after));
    assert_eq!(
        (output.stop, output.evaluations),
        (core.stop, core.evaluations)
    );
}

#[test]
fn what_it_finds_is_the_same_on_one_thread_or_four() {
    let one = found(&HelloTools, &input(|i| i.threads = Some(1)));
    let four = found(&HelloTools, &input(|i| i.threads = Some(4)));
    assert_eq!(one, four);
}

#[test]
fn a_time_of_0_keeps_the_stage_as_authored_and_the_command_fails() {
    let answer = autobalance(&HelloTools, &input(|i| i.time = Some(0)));
    assert_eq!(answer.exit_code(), 1);
    let output = answer.result.unwrap_or_else(|| panic!("no result"));
    assert_eq!((output.stop, output.evaluations), (Stop::Stopped, 1));
    assert!(output.changes.is_empty(), "{:?}", output.changes);
    assert!(!output.in_bands);
    assert_eq!(answer.limits.len(), 1);
}

#[test]
fn the_command_exits_0_in_every_band_and_1_out_of_them() {
    let code = |args: &[&str]| {
        let args = ["autobalance", "--tries", "50", "--quick", "10"]
            .iter()
            .chain(args)
            .map(|a| (*a).to_owned());
        shuyi_cli::prelude::main_with(args, Some(&HelloTools))
    };
    assert_eq!(code(&["--budget", "40", "--threads", "4"]), 0);
    assert_eq!(code(&["--budget", "40", "--json"]), 0);
    assert_eq!(code(&["--budget", "3"]), 1);
    assert_eq!(code(&["--time", "0"]), 1);
    assert_eq!(code(&["--quick", "0"]), 2);
}

#[test]
fn autobalance_takes_no_start_option() {
    let with_option = input(|i| {
        i.start.push(GameArg {
            flag: "--stage".to_owned(),
            value: None,
        });
    });
    let error = autobalance(&HelloTools, &with_option).error;
    assert_eq!(
        error.as_deref(),
        Some("autobalance takes no start option, not --stage")
    );
}

/// Hello, Grid's tools, its autobalance writing `balance.ron` to a file of
/// the test's own.
struct WritesTo(PathBuf);

impl GameTools for WritesTo {
    fn frame_options(&self) -> &[GameOption] {
        HelloTools.frame_options()
    }

    fn frame(
        &self,
        options: &[GameArg],
        script: &Script,
        scale: Option<u32>,
    ) -> Result<Shot, String> {
        HelloTools.frame(options, script, scale)
    }

    fn lang(&self) -> Result<GameLang, String> {
        HelloTools.lang()
    }

    fn autobalance_plan(
        &self,
        _stage: Option<&str>,
        _input: &AutobalanceInput,
    ) -> Result<AutobalancePlan, String> {
        autobalance_plan(self.0.clone())
    }
}

#[test]
fn apply_writes_the_tuning_found_to_balance_ron() {
    let dir = std::env::temp_dir().join(format!("hello-grid-balance-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join(BALANCE_FILE);
    let output = found(&WritesTo(file.clone()), &input(|i| i.apply = true));
    assert_eq!(output.written, Some(vec![BALANCE_FILE.to_owned()]));
    let written = std::fs::read_to_string(&file).unwrap();
    let read: hello_grid::tools::Balance = ron::from_str(&written).unwrap();
    assert_eq!(
        read.tuning,
        Tuning {
            trip_percent: 20,
            foe_waits: 0
        }
    );
    assert_eq!(
        read.checks,
        balance().unwrap_or_else(|e| panic!("{e}")).checks
    );
    assert_eq!(
        written,
        hello_grid::tools::balance_text(&read).unwrap_or_else(|e| panic!("{e}"))
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

/// A hero of [`ENTRANTS`], counting the tries it starts.
struct Counted {
    hero: Hero,
    tries: &'static AtomicU32,
}

impl Entrant<Stage, Stage> for Counted {
    fn name(&self) -> &str {
        self.hero.name
    }

    fn start(&self, stage: &Stage, seed: u64) -> Stage {
        self.tries.fetch_add(1, Ordering::Relaxed);
        self.hero.start(stage, seed)
    }

    fn bots(&self, seed: u64) -> Vec<(Side, Box<dyn Bot<Stage>>)> {
        self.hero.bots(seed)
    }

    fn measure(&self) -> Box<dyn Measure<Stage>> {
        self.hero.measure()
    }
}

/// Hello, Grid's tools, whose autobalance's heroes are [`Counted`].
struct Counting(&'static AtomicU32);

impl GameTools for Counting {
    fn frame_options(&self) -> &[GameOption] {
        HelloTools.frame_options()
    }

    fn frame(
        &self,
        options: &[GameArg],
        script: &Script,
        scale: Option<u32>,
    ) -> Result<Shot, String> {
        HelloTools.frame(options, script, scale)
    }

    fn lang(&self) -> Result<GameLang, String> {
        HelloTools.lang()
    }

    fn autobalance_plan(
        &self,
        stage: Option<&str>,
        input: &AutobalanceInput,
    ) -> Result<AutobalancePlan, String> {
        let mut plan = HelloTools.autobalance_plan(stage, input)?;
        let (stage, trip, head_start) = authored();
        let heroes = ENTRANTS.map(|hero| Counted {
            hero,
            tries: self.0,
        });
        plan.stage = Box::new(Tunable::new(
            stage,
            vec![Box::new(trip), Box::new(head_start)],
            Box::new(move |stage, entrant, seed, turns| {
                play_try(stage, &heroes[entrant], seed, turns).map_err(|e| e.to_string())
            }),
            Box::new(|_: &Stage| Ok(Vec::new())),
        ));
        Ok(plan)
    }
}

/// The stage `balance.ron` tunes, and its knobs.
fn authored() -> (Stage, Trip, HeadStart) {
    let game = Hello::load().unwrap_or_else(|e| panic!("{e:?}"));
    let tuning = balance().unwrap_or_else(|e| panic!("{e}")).tuning;
    let stage = Stage::with_tuning(&game.stage_map, 0, tuning).unwrap_or_else(|e| panic!("{e}"));
    let (trip, head_start) = knobs(tuning);
    (stage, trip, head_start)
}

#[test]
fn a_setting_that_cant_win_is_dropped_for_the_same_answer_in_fewer_tries() {
    static WHOLE: AtomicU32 = AtomicU32::new(0);
    static CUT: AtomicU32 = AtomicU32::new(0);
    // On one thread, so no entrant plays only to keep a thread busy.
    let output = found(&Counting(&CUT), &input(|i| i.threads = Some(1)));
    // The core's search, which plays every run whole.
    let (stage, trip, head_start) = authored();
    let heroes = ENTRANTS.map(|hero| Counted {
        hero,
        tries: &WHOLE,
    });
    let mut checks = playtest_checks().unwrap_or_else(|e| panic!("{e}"));
    checks.extend(balance().unwrap_or_else(|e| panic!("{e}")).checks);
    let whole = shuyi::prelude::test::autobalance(
        &stage,
        &[&trip, &head_start],
        &[&heroes[0], &heroes[1]],
        &checks,
        &output.settings,
    )
    .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        (&output.changes, output.stop, output.evaluations),
        (&whole.changes, whole.stop, whole.evaluations)
    );
    assert_eq!((output.before, output.after), (whole.before, whole.after));
    let tries = [&WHOLE, &CUT].map(|tries| tries.load(Ordering::Relaxed));
    assert_eq!(tries, [360, 310]);
}
