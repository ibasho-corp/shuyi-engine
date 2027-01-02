//! A turn game's tools: its own record replayed, and its own check.

use std::sync::atomic::{AtomicU32, Ordering};

use shuyi_core::Made;

use super::*;
use crate::contract::check::{CheckInput, check};
use crate::contract::replay::{ReplayInput, replay, replay_text};

/// A count up to 8, a command at a time: 0 is refused, and 100 panics.
#[derive(Debug, Clone, Serialize)]
struct Tally(u64);

impl TurnRules for Tally {
    type Command = u64;
    type Event = Said;
    type Error = String;
    type Outcome = u64;

    fn check(&self, add: &u64) -> Result<(), String> {
        let refused = || "nothing to add".to_owned();
        (*add > 0).then_some(()).ok_or_else(refused)
    }

    fn apply(&mut self, add: &u64) -> Result<Vec<Said>, String> {
        assert!(*add < 100, "too much at once");
        self.check(add)?;
        self.0 += add;
        Ok(vec![Said::Counted(self.0)])
    }

    fn legal_commands(&self) -> Vec<u64> {
        vec![1, 2, 3]
    }

    fn outcome(&self) -> Option<u64> {
        (self.0 >= 8).then_some(self.0)
    }
}

/// The game's own record of a tally: where it starts, past the part's seed.
#[derive(Serialize, serde::Deserialize)]
struct TallyRecord {
    from: u64,
    adds: Vec<u64>,
    made: Option<Made>,
}

/// The turn game's tools.
fn turn_tools() -> BasicTools<UiAction, Luck> {
    BasicTools::new(staged(GOOD)).with_turn_replay(
        |luck, record: &TallyRecord| Ok(Tally(luck.seed + record.from)),
        |record| &record.adds,
        |record| record.made.clone(),
    )
}

/// The RON of a record of `adds` from 2, stamped `made`.
fn recorded(adds: &[u64], made: Option<Made>) -> String {
    let adds = adds.to_vec();
    ron::to_string(&TallyRecord {
        from: 2,
        adds,
        made,
    })
    .unwrap()
}

/// `text` as the record `tally.ron`.
fn record(text: String) -> Record {
    let file = "tally.ron".to_owned();
    Record { file, text }
}

#[test]
fn a_turn_record_replays_as_turns_plays_it_from_the_games_part() {
    let tools = turn_tools();
    let run = tools
        .replay(&record(recorded(&[3, 0, 4], tools.made())))
        .unwrap();
    // The first state is the part's seed 1 and the record's 2.
    let mut direct = turns("tally.ron", Tally(3), &[3, 0, 4]).unwrap();
    direct.made = tools.made();
    assert_eq!(run, direct);
    assert_eq!(run.outcome.as_deref(), Some("10"));
    assert_eq!(run.steps[1].events, ["Counted(6)"]);
    assert_eq!(run.steps[2].refused.as_deref(), Some("nothing to add"));
    // A record with no stamp gives none.
    let run = tools.replay(&record(recorded(&[], None))).unwrap();
    assert_eq!((run.steps.len(), run.made), (1, None));
}

#[test]
fn a_turn_record_that_doesnt_parse_names_its_file() {
    let error = turn_tools()
        .replay(&record("(nope".to_owned()))
        .unwrap_err();
    assert!(error.starts_with("tally.ron: "), "{error}");
}

#[test]
fn the_last_replay_given_is_the_games() {
    let tick = TickRecord::new(staged(GOOD).made(), 5);
    let tick = record(ron::to_string(&tick).unwrap());
    let turn = record(recorded(&[1], None));
    let ticks = |tools: BasicTools<UiAction, Luck>| {
        tools.with_replay(|_, seed| Ok(Sum(seed)), |_| None::<Said>)
    };
    let tools = ticks(turn_tools());
    assert!(tools.replay(&tick).is_ok());
    assert!(tools.replay(&turn).is_err());
    let tools = ticks(BasicTools::new(staged(GOOD))).with_turn_replay(
        |_, record: &TallyRecord| Ok(Tally(record.from)),
        |record| &record.adds,
        |_| None,
    );
    assert!(tools.replay(&turn).is_ok());
    assert!(tools.replay(&tick).is_err());
}

#[test]
fn replay_text_answers_as_replay_of_the_file_does() {
    let tools = turn_tools();
    let dir = std::env::temp_dir().join(format!("shuyi-tally-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let other = Made::new("another build", staged(GOOD).bundle().fingerprint());
    let cases = [
        (recorded(&[3, 4], tools.made()), None),
        (recorded(&[3, 4], Some(other)), Some("SH3007")),
        (recorded(&[3, 100, 4], tools.made()), None),
    ];
    for (n, (text, code)) in cases.iter().enumerate() {
        std::fs::write(dir.join("tally.ron"), text).unwrap();
        let of_file = replay(&tools, &dir, &ReplayInput::new("tally.ron"));
        let of_text = replay_text(&tools, "tally.ron", text);
        assert_eq!(of_text, of_file);
        assert_eq!(of_text.code.as_deref(), *code, "{of_text:?}");
        assert_eq!(of_text.ok, n == 0, "{of_text:?}");
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

/// The plan of `autobalance` is the one made of the game's part, with the
/// playtest's tries; without one, it isn't offered.
#[test]
fn autobalance_tunes_the_plan_of_the_games_part() {
    use crate::contract::fake::{Fake, FakeBalance};
    let plan = |luck: &Luck| {
        let fake = Fake {
            balance: Ok(FakeBalance::default()),
            ..Fake::default()
        };
        let mut plan = fake.autobalance_plan(None, &AutobalanceInput::default())?;
        plan.title = format!("seed {}", luck.seed);
        Ok(plan)
    };
    let tools = BasicTools::new(staged(GOOD)).with_autobalance(plan);
    let made = tools.autobalance_plan(None, &AutobalanceInput::default());
    assert_eq!(made.map(|plan| plan.title), Ok("seed 1".to_owned()));
    let none = BasicTools::new(staged(GOOD));
    let error = none.autobalance_plan(None, &AutobalanceInput::default());
    assert!(error.is_err_and(|e| crate::game::is_unsupported(&e)));
}

/// A problem on `palette.ron` that says `message`.
fn problem(message: &str) -> ContentError {
    ContentError::new("files/palette.ron", message)
}

#[test]
fn the_games_own_check_runs_once_its_files_load() {
    let own = |luck: &Luck| {
        let seed = format!("seed {}", luck.seed);
        Ok(vec![problem(&seed), problem("a doubt").as_warning()])
    };
    let tools = BasicTools::new(staged(GOOD)).with_check(own);
    assert_eq!(
        tools.check(),
        Ok(vec![problem("seed 1"), problem("a doubt").as_warning()])
    );
    let answer = check(&tools, &CheckInput::default());
    assert!(!answer.ok);
    let out = answer.result.unwrap();
    assert_eq!((out.errors.len(), out.warnings.len()), (1, 1), "{out:?}");
    // A warning alone passes.
    let doubts =
        BasicTools::new(staged(GOOD)).with_check(|_| Ok(vec![problem("a doubt").as_warning()]));
    assert!(check(&doubts, &CheckInput::default()).ok);
    // Files that don't load: their problems alone.
    let plain = BasicTools::new(staged(BROKEN)).check().unwrap();
    assert_eq!(plain.len(), 1, "{plain:?}");
    let broken = BasicTools::new(staged(BROKEN)).with_check(own);
    assert_eq!(broken.check(), Ok(plain));
    // A check that fails fails `check`, and with none there are no problems.
    let failing = BasicTools::new(staged(GOOD)).with_check(|_| Err("a bug".to_owned()));
    assert_eq!(failing.check(), Err("a bug".to_owned()));
    assert_eq!(BasicTools::new(staged(GOOD)).check(), Ok(Vec::new()));
}

#[test]
fn one_check_reads_the_games_part_once() {
    static READS: AtomicU32 = AtomicU32::new(0);
    let app = shuyi_platform::AppInfo::new("Demo", "com.example.demo", "0.1.0");
    let game: BasicGame<UiAction, Luck> = BasicGame::with_own(
        app,
        Layer::table("files", GOOD),
        |_| {
            READS.fetch_add(1, Ordering::Relaxed);
            Ok(Luck { seed: 1 })
        },
        |_| Box::new(Title),
    );
    let tools = BasicTools::new(game).with_check(|luck| Ok(vec![problem(&luck.seed.to_string())]));
    let before = READS.load(Ordering::Relaxed);
    assert_eq!(tools.check(), Ok(vec![problem("1")]));
    assert_eq!(READS.load(Ordering::Relaxed) - before, 1);
}
