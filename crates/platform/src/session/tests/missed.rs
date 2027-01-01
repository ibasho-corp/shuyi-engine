//! The time missed (ADR-0308) in a record: the frames' times, the system's
//! events and how long the computer slept give a playback the same, with no
//! clock.

use core::time::Duration;

use shuyi_core::{Away, AwayCause};
use shuyi_ui::frame::glyph_buffer::GlyphBuffer;

use super::*;
use crate::SystemEvent;

/// An idle game's screen: it earns one a millisecond missed, up to a limit
/// of its own, and one a step.
#[derive(Default)]
struct Earns {
    earned: u64,
    told: Vec<Away>,
}

impl Screen<Toy> for Earns {
    fn name(&self) -> &'static str {
        "earns"
    }

    fn update(&mut self, _: &mut ToyCtx, input: &FrameInput<Action>) -> Transition<Toy> {
        self.earned += u64::from(input.ticks());
        if let Some(away) = input.away() {
            self.earned += away.ms.min(1_000_000);
            self.told.push(away);
        }
        Transition::None
    }

    fn draw(&self, _: &ToyCtx, _: &mut GlyphBuffer) {}

    fn as_any(&self) -> Option<&dyn core::any::Any> {
        Some(self)
    }
}

fn earning() -> Start<Toy> {
    start_of(|ctx| Game::new(ctx, Box::new(Earns::default()), GameHooks::default()))
        .state_hash(|game| Some(StateHash(game.screen::<Earns>()?.earned)))
}

fn told(app: &App<Toy>) -> Vec<Away> {
    let earns = app.game().and_then(|game| game.screen::<Earns>());
    earns.unwrap_or_else(|| panic!("not running")).told.clone()
}

#[test]
fn a_playback_hears_the_same_time_missed_with_no_clock() {
    let mut app = App::new(earning());
    assert!(app.record());
    let mut p = HeadlessPlatform::new();
    let mut now = 0;
    // The card and the load, a sleep, a late frame, a suspend.
    let frames = [
        (16, 5_000, None),
        (16, 0, None),
        (16, 600_000, None),
        (2_500, 0, None),
        (16, 0, Some(SystemEvent::Suspend)),
        (60_000, 0, Some(SystemEvent::Resume)),
        (16, 0, None),
    ];
    for (ms, slept, event) in frames {
        now += ms;
        p.sleep(Duration::from_millis(slept));
        if let Some(event) = event {
            p.push_system(event);
        }
        let _ = app.frame(&mut p, Millis(now));
    }
    let heard = told(&app);
    let times: Vec<_> = heard.iter().map(|away| (away.ms, away.cause)).collect();
    // The late frame's part waits for the suspend, and is told with it: 2.5 s
    // less four steps, and the sixteen ms and the minute of the suspend.
    let expected = [
        (600_000, AwayCause::Suspended),
        (2_433 + 60_016, AwayCause::Suspended),
    ];
    assert_eq!(times, expected);

    let record = app.take_session().unwrap_or_default();
    let slept: Vec<_> = record.frames.iter().filter_map(|f| f.slept).collect();
    assert_eq!(slept, [600_000], "nothing of the load's");
    let read = SessionRecord::from_ron(&record.to_ron());
    assert_eq!(read.as_ref(), Ok(&record));
    let (again, _, answers) = play(earning(), &record);
    assert_same(&answers);
    assert_eq!(told(&again), heard);
}

#[test]
fn a_harness_records_a_faked_sleep() {
    let mut h = Harness::start_recording(earning()).unwrap();
    h.away(Duration::from_secs(3_600)).wait(0.5);
    let heard = told(h.app());
    assert_eq!(heard, [Away::new(3_600_000, AwayCause::Suspended)]);
    let record = h.session().unwrap().clone();
    let mut again = Harness::from_session(earning(), &record, Stamps::Ignore).unwrap();
    assert_eq!(again.play_all().first_difference, None);
    assert_eq!(told(again.app()), heard);
}
