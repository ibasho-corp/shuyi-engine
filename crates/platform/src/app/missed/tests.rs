//! The time a running game missed: how it adds up, and that each stretch of
//! it reaches the screen once, never as steps.

use alloc::boxed::Box;
use alloc::rc::Rc;
use alloc::vec::Vec;
use core::cell::RefCell;

use proptest::prelude::*;
use shuyi_ui::frame::glyph_buffer::GlyphBuffer;
use shuyi_ui::screen::{FrameInput, Screen, Transition};
use shuyi_ui::settings::Background;
use shuyi_ui::toy::{self, Action, Toy, ToyCtx};
use shuyi_ui::{Game, GameHooks};

use super::*;
use crate::app::tests::LookOfToy;
use crate::app::{App, Progress, Start};
use crate::harness::Harness;
use crate::headless::HeadlessPlatform;
use crate::tick::MAX_STEPS;
use crate::{Card, Millis, SystemEvent};
use AwayCause::{LateFrame, Suspended, Unfocused};
use SystemEvent::{FocusGained, FocusLost, Resume, Suspend};

/// What the screen saw in each update: the steps due, and the time missed.
type Log = Rc<RefCell<Vec<(u32, Option<Away>)>>>;

/// A screen that notes its steps and the time it is told it missed.
struct Listens(Log);

impl Screen<Toy> for Listens {
    fn name(&self) -> &'static str {
        "listens"
    }

    fn update(&mut self, _: &mut ToyCtx, input: &FrameInput<Action>) -> Transition<Toy> {
        self.0.borrow_mut().push((input.ticks(), input.away()));
        Transition::None
    }

    fn draw(&self, _: &ToyCtx, _: &mut GlyphBuffer) {}
}

fn game() -> (Game<Toy>, Log) {
    let log = Log::default();
    let screen = Box::new(Listens(Rc::clone(&log)));
    (Game::new(toy::ctx(), screen, GameHooks::default()), log)
}

/// A game running on the headless backend, one frame in at time 0.
struct Run {
    app: App<Toy>,
    p: HeadlessPlatform,
    now: u64,
    log: Log,
}

impl Run {
    /// One that pauses without focus if `pauses`.
    fn new(pauses: bool) -> Self {
        let (game, log) = game();
        let mut app = App::running(game);
        let keep = Background::KEEP_RUNNING;
        app.set_background(if pauses { keep.paused() } else { keep });
        let p = HeadlessPlatform::new();
        let mut run = Self {
            app,
            p,
            now: 0,
            log,
        };
        run.frame(0, &[]);
        run
    }

    /// A frame `ms` after the last one, in which the system says `events`.
    fn frame(&mut self, ms: u64, events: &[SystemEvent]) {
        self.now += ms;
        for event in events {
            self.p.push_system(event.clone());
        }
        let _ = self.app.frame(&mut self.p, Millis(self.now));
    }

    /// The times missed the screen was told.
    fn told(&self) -> Vec<Away> {
        self.log
            .borrow()
            .iter()
            .filter_map(|(_, away)| *away)
            .collect()
    }

    /// The last update's steps and time missed.
    fn last(&self) -> (u32, Option<Away>) {
        self.log.borrow().last().copied().unwrap_or_default()
    }
}

#[test]
fn a_late_frame_is_told_what_its_four_steps_left() {
    let mut run = Run::new(false);
    run.frame(2_500, &[]);
    assert_eq!(
        run.last(),
        (MAX_STEPS, None),
        "it may not be the last late one"
    );
    run.frame(17, &[]);
    // 2.5 s less 4/60 s: 2433.3 ms.
    assert_eq!(run.last(), (1, Some(Away::new(2_433, LateFrame))));
    run.frame(17, &[]);
    assert_eq!(run.told().len(), 1);
}

#[test]
fn a_frame_of_four_steps_misses_nothing_and_one_of_five_a_step() {
    let mut run = Run::new(false);
    run.frame(83, &[]);
    run.frame(0, &[]);
    assert_eq!(run.told(), []);
    let mut run = Run::new(false);
    run.frame(84, &[]);
    run.frame(0, &[]);
    assert_eq!(run.told(), [Away::new(16, LateFrame)]);
}

#[test]
fn late_frames_in_a_row_are_told_as_one() {
    let mut run = Run::new(false);
    for _ in 0..3 {
        run.frame(1_000, &[]);
    }
    assert_eq!(run.told(), []);
    run.frame(10, &[]);
    // Three times 56 steps of a sixtieth.
    assert_eq!(run.told(), [Away::new(2_800, LateFrame)]);
}

#[test]
fn a_game_always_late_is_told_every_sixty_frames() {
    let mut run = Run::new(false);
    for frame in 1..=2 * u64::from(LATE_FRAMES) {
        // Six steps a frame: two are dropped.
        run.frame(100, &[]);
        let told = frame / u64::from(LATE_FRAMES);
        assert_eq!(run.told().len() as u64, told, "frame {frame}");
    }
    assert_eq!(run.told(), [Away::new(2_000, LateFrame); 2]);
}

#[test]
fn a_suspend_is_told_whole_in_the_first_frame_after_the_resume() {
    let mut run = Run::new(false);
    run.frame(0, &[Suspend]);
    run.frame(400_000, &[]);
    run.frame(200_000, &[Resume]);
    assert_eq!(run.last(), (0, Some(Away::new(600_000, Suspended))));
    run.frame(17, &[]);
    assert_eq!(run.last(), (1, None));
    assert_eq!(run.told().len(), 1);
}

#[test]
fn a_resume_with_no_suspend_tells_the_time_since_the_last_frame() {
    let mut run = Run::new(false);
    run.frame(600_000, &[Resume]);
    assert_eq!(run.last(), (0, Some(Away::new(600_000, Suspended))));
    run.frame(17, &[]);
    // A resume at once tells nothing.
    run.frame(0, &[Resume]);
    assert_eq!(run.told().len(), 1);
}

#[test]
fn a_pause_without_focus_is_told_when_the_focus_is_back() {
    let mut run = Run::new(true);
    run.frame(0, &[FocusLost]);
    run.frame(1_000, &[]);
    run.frame(59_000, &[FocusGained]);
    assert_eq!(run.last(), (0, Some(Away::new(60_000, Unfocused))));
    // A game that goes on without focus misses nothing.
    let mut run = Run::new(false);
    run.frame(0, &[FocusLost]);
    run.frame(17, &[]);
    run.frame(17, &[FocusGained]);
    assert_eq!(run.told(), []);
}

/// A hidden tab is suspended and loses its focus, in either order: one time
/// missed, whose cause is the suspend, whether the game pauses or not.
#[test]
fn a_hidden_tab_is_told_once_as_suspended() {
    for pauses in [false, true] {
        for hide in [[FocusLost, Suspend], [Suspend, FocusLost]] {
            for show in [[Resume, FocusGained], [FocusGained, Resume]] {
                let mut run = Run::new(pauses);
                run.frame(0, &hide);
                run.frame(600_000, &show);
                run.frame(17, &[]);
                let case = alloc::format!("{hide:?} {show:?} pauses: {pauses}");
                assert_eq!(run.told(), [Away::new(600_000, Suspended)], "{case}");
            }
        }
    }
}

#[test]
fn a_sleep_the_frame_clock_missed_is_told_in_the_next_frame() {
    let mut run = Run::new(false);
    run.p.sleep(Duration::from_secs(600));
    run.frame(17, &[]);
    assert_eq!(run.last(), (1, Some(Away::new(600_000, Suspended))));
    run.frame(17, &[]);
    assert_eq!(run.told().len(), 1);
    // Beside a late frame, both are one, told at once.
    run.p.sleep(Duration::from_secs(1));
    run.frame(1_000, &[]);
    assert_eq!(run.last(), (MAX_STEPS, Some(Away::new(1_933, Suspended))));
    // Under a millisecond is none.
    run.p.sleep(Duration::from_micros(999));
    run.frame(17, &[]);
    assert_eq!(run.told().len(), 2);
}

#[test]
fn a_sleep_while_paused_waits_for_the_focus() {
    let mut run = Run::new(true);
    run.frame(0, &[FocusLost]);
    run.p.sleep(Duration::from_secs(60));
    run.frame(1_000, &[]);
    assert_eq!(run.told(), []);
    run.frame(1_000, &[FocusGained]);
    assert_eq!(run.told(), [Away::new(62_000, Suspended)]);
}

#[test]
fn years_missed_are_a_number_like_any_other() {
    let mut run = Run::new(false);
    let years = 100 * 365 * 86_400_000;
    run.p.sleep(Duration::from_millis(years));
    run.frame(17, &[]);
    assert_eq!(run.last(), (1, Some(Away::new(years, Suspended))));
    run.p.sleep(Duration::MAX);
    run.frame(17, &[]);
    assert_eq!(run.last(), (1, Some(Away::new(u64::MAX, Suspended))));
    // The frame clock set back: no time, and none missed.
    run.now -= 20;
    run.frame(0, &[]);
    assert_eq!(run.last(), (0, None));
}

/// What passes while the game loads isn't the game's: its time starts after.
#[test]
fn nothing_is_missed_before_the_game_runs() {
    let (game, log) = game();
    let mut game = Some(game);
    let mut steps = 3;
    let start = Start::in_steps(
        Card::text("Toy"),
        |toy: &Toy| toy.look(),
        move |_| {
            let mut game = game.take();
            move || {
                steps -= 1;
                match game.take_if(|_| steps == 0) {
                    Some(game) => Progress::done(Ok(game)),
                    None => Progress::Wait,
                }
            }
        },
    );
    let mut app = App::new(start);
    let mut p = HeadlessPlatform::new();
    let mut now = 0;
    while app.is_loading() {
        p.sleep(Duration::from_secs(60));
        p.push_system(Suspend);
        p.push_system(Resume);
        now += 60_000;
        let _ = app.frame(&mut p, Millis(now));
    }
    for _ in 0..2 {
        now += 17;
        let _ = app.frame(&mut p, Millis(now));
    }
    assert_eq!(*log.borrow(), [(0, None), (1, None)]);
}

#[test]
fn a_harness_fakes_a_sleep_and_a_suspend() {
    let (game, log) = game();
    let mut h = Harness::new(game);
    let before = log.borrow().len();
    h.away(Duration::from_secs(3_600)).wait(0.1);
    let told = |from: usize| -> Vec<Away> {
        log.borrow()[from..]
            .iter()
            .filter_map(|(_, away)| *away)
            .collect()
    };
    assert_eq!(told(before), [Away::new(3_600_000, Suspended)]);
    let before = log.borrow().len();
    // The frame of the suspend is a sixtieth of the ten minutes' first second.
    h.system(Suspend).frame(&[], 599.983_4);
    assert_eq!(log.borrow().len(), before);
    h.system(Resume);
    assert_eq!(
        log.borrow()[before],
        (1, Some(Away::new(600_000, Suspended)))
    );
    h.wait(0.1);
    assert_eq!(told(before).len(), 1);
}

/// One frame of a run: how long after the last, how long the computer slept
/// before it, and what the system says in it.
fn frames() -> impl Strategy<Value = Vec<(u64, u64, Vec<SystemEvent>)>> {
    let ms = || prop_oneof![4 => 0..90_u64, 1 => 0..700_000_u64];
    let slept = prop_oneof![6 => Just(0), 1 => 0..700_000_u64];
    let event = prop::sample::select(alloc::vec![Suspend, Resume, FocusLost, FocusGained]);
    let events = prop_oneof![3 => Just(Vec::new()), 1 => prop::collection::vec(event, 1..4)];
    prop::collection::vec((ms(), slept, events), 1..80)
}

/// Whether the clock starts anew in a frame with `events`: at a resume, and
/// at a focus that ends a pause.
fn restarts(focused: &mut bool, pauses: bool, events: &[SystemEvent]) -> bool {
    let mut anew = false;
    for event in events {
        match event {
            Resume => anew = true,
            FocusLost => *focused = false,
            FocusGained => {
                anew |= pauses && !*focused;
                *focused = true;
            }
            _ => {}
        }
    }
    anew
}

proptest! {
    /// Whatever happens, the steps run, the time told or still to tell, and
    /// the part of a step owed (or dropped as the clock started anew) are
    /// the time that passed, exactly.
    #[test]
    fn no_time_is_lost_or_counted_twice(frames in frames(), pauses: bool) {
        let mut run = Run::new(pauses);
        let step = MS * 1_000 / u64::from(STEPS_PER_SECOND);
        let (mut passed, mut dropped) = (0, 0);
        let mut focused = true;
        for (ms, slept, events) in frames {
            let owed = run.app.clock.ticks.owed();
            let restarts = restarts(&mut focused, pauses, &events);
            run.p.sleep(Duration::from_millis(slept));
            passed += (ms + slept) * MS;
            run.frame(ms, &events);
            if restarts {
                dropped += owed;
            }
            let steps: u64 = run.log.borrow().iter().map(|(ticks, _)| u64::from(*ticks)).sum();
            let told: u64 = run.told().iter().map(|away| away.ms).sum();
            let waiting = run.app.missed.ms * MS + run.app.missed.part;
            let owed = run.app.clock.ticks.owed();
            prop_assert_eq!(steps * step + told * MS + waiting + owed + dropped, passed);
        }
    }
}

#[test]
fn under_a_millisecond_is_told_with_what_completes_it() {
    let mut missed = Missed::default();
    let half = Duration::from_micros(500);
    missed.add(half, Suspended);
    assert_eq!(missed.take(), None);
    missed.add(half, Suspended);
    assert_eq!(missed.take(), Some(Away::new(1, Suspended)));
}
