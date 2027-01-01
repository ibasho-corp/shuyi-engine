//! A turn game whose time moves by itself (`TimedTurns`), its screen driven
//! by the Harness and by `App` on a platform that gives its frames time:
//! clicks between the advances, and steps owed cut in slices.

use std::any::Any;

use serde::Serialize;
use shuyi_core::TurnRules;
use shuyi_platform::harness::Harness;
use shuyi_platform::headless::HeadlessPlatform;
use shuyi_platform::{App, Millis};
use shuyi_ui::frame::glyph_buffer::GlyphBuffer;
use shuyi_ui::perf::PerfClock;
use shuyi_ui::screen::{FrameInput, Screen, Transition};
use shuyi_ui::toy::{self, Action, Toy, ToyCtx};
use shuyi_ui::work::WorkSlice;
use shuyi_ui::{Game, GameHooks, TimedTurns};

/// A mine that digs as many ores a step as it has drills.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
struct Mine {
    drills: u64,
    ore: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Command {
    Advance(u32),
    Drill,
}

impl TurnRules for Mine {
    type Command = Command;
    type Event = ();
    type Error = ();
    type Outcome = ();

    fn check(&self, _: &Command) -> Result<(), ()> {
        Ok(())
    }

    fn apply(&mut self, command: &Command) -> Result<Vec<()>, ()> {
        match command {
            Command::Advance(steps) => self.ore += self.drills * u64::from(*steps),
            Command::Drill => self.drills += 1,
        }
        Ok(Vec::new())
    }

    fn legal_commands(&self) -> Vec<Command> {
        vec![Command::Drill]
    }

    fn outcome(&self) -> Option<()> {
        None
    }
}

fn merge(a: &Command, b: &Command) -> Option<Command> {
    match (a, b) {
        (Command::Advance(a), Command::Advance(b)) => a.checked_add(*b).map(Command::Advance),
        _ => None,
    }
}

/// The mine's screen: Confirm buys a drill, before the frame's time moves.
struct Dig {
    mine: Mine,
    time: TimedTurns<Mine>,
    /// The commands sent each frame.
    sent: Vec<Vec<Command>>,
    /// The steps done and the total after each frame, while some are owed.
    progress: Vec<Option<(u64, u64)>>,
}

const START: Mine = Mine { drills: 1, ore: 0 };

impl Dig {
    /// The mine with `owed` steps to catch up on, 100 a slice.
    fn owing(owed: u64) -> Self {
        let mut time = TimedTurns::new(Command::Advance, merge)
            .with_slice(100)
            .recording();
        time.owe(owed);
        Self {
            mine: START,
            time,
            sent: Vec::new(),
            progress: Vec::new(),
        }
    }

    fn game(self) -> Game<Toy> {
        Game::new(toy::ctx(), Box::new(self), GameHooks::default())
    }
}

impl Screen<Toy> for Dig {
    fn name(&self) -> &'static str {
        "dig"
    }

    fn update(&mut self, ctx: &mut ToyCtx, input: &FrameInput<Action>) -> Transition<Toy> {
        let (mine, mut sent) = (&mut self.mine, Vec::new());
        let mut sink = |command: &Command| {
            sent.push(command.clone());
            mine.apply(command)
        };
        for _ in input.presses().iter().filter(|a| **a == Action::Confirm) {
            let _ = self.time.send(Command::Drill, &mut sink);
        }
        self.time.update(input, ctx.work_time(), &mut sink);
        self.sent.push(sent);
        let owed = self.time.catching_up();
        self.progress.push(owed.map(|owed| (owed.done, owed.total)));
        Transition::None
    }

    fn draw(&self, _: &ToyCtx, _: &mut GlyphBuffer) {}

    fn as_any(&self) -> Option<&dyn Any> {
        Some(self)
    }
}

/// The mine's screen, on top of `game`.
fn dig(game: &Game<Toy>) -> &Dig {
    let Some(dig) = game.screen::<Dig>() else {
        panic!("the mine isn't shown");
    };
    dig
}

#[test]
fn a_press_between_two_advances_is_applied_between_them() {
    let mut h = Harness::new(Dig::owing(0).game());
    h.wait(0.5);
    let before = dig(h.game()).mine.ore;
    h.act(Action::Confirm);
    h.wait(0.5);
    let dig = dig(h.game());
    let [
        Command::Advance(first),
        Command::Drill,
        Command::Advance(then),
    ] = dig.time.record()
    else {
        panic!("not a drill between two advances: {:?}", dig.time.record());
    };
    // One drill until the press, two after it.
    assert_eq!(before, u64::from(*first));
    assert_eq!(dig.mine.ore, before + 2 * u64::from(*then));
    dig.time.check_record(&START, &dig.mine);
}

#[test]
fn a_frame_of_the_harness_does_one_slice_of_the_steps_owed_and_no_live_step() {
    let mut h = Harness::new(Dig::owing(250).game());
    h.wait(0.2);
    let dig = dig(h.game());
    let slices = [100, 100, 50].map(|steps| vec![Command::Advance(steps)]);
    assert_eq!(dig.sent.get(..3), Some(&slices[..]));
    let progress = [Some((100, 250)), Some((200, 250)), None];
    assert_eq!(dig.progress.get(..3), Some(&progress[..]));
    // The live steps that waited are played after.
    let live: u64 = dig.sent[3..]
        .iter()
        .flatten()
        .map(|command| match command {
            Command::Advance(steps) => u64::from(*steps),
            Command::Drill => 0,
        })
        .sum();
    assert_eq!(dig.mine.ore, 250 + live);
    let left = usize::try_from(dig.time.steps_left()).unwrap_or(usize::MAX);
    assert!(usize::try_from(live).unwrap_or(0) + left + 1 >= dig.sent.len());
}

/// The commands of the first frame on a platform whose frames have time for
/// three slices more, `record`ed or not.
fn first_frame(prepare: impl FnOnce(&mut App<Toy>)) -> Vec<Command> {
    let mut app = App::running(Dig::owing(1_000).game());
    prepare(&mut app);
    // The clock reads 100 at the start, then 300, 600, 1,000 and 1,500.
    let slice = WorkSlice::new(1_300, PerfClock::fake());
    let mut platform = HeadlessPlatform::new().with_work_slice(slice);
    let _ = app.frame(&mut platform, Millis(0));
    let Some(game) = app.game() else {
        panic!("the game isn't running");
    };
    dig(game).sent.concat()
}

#[test]
fn a_platform_that_times_the_frame_gives_it_more_slices_but_not_a_recorded_run() {
    let slice = Command::Advance(100);
    assert_eq!(first_frame(|_| ()), vec![slice.clone(); 4]);
    let recorded = first_frame(|app| assert!(app.record()));
    assert_eq!(recorded, std::slice::from_ref(&slice));
    assert_eq!(first_frame(|app| app.hash_frames(true)), [slice]);
}
