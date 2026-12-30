//! The system's time (ADR-0275): counted by the frames from a reading, held
//! by a record, and the time away of a save loaded in a later run.

use shuyi_core::save::SaveFormat;
use shuyi_core::{AwayFor, WallTime};
use shuyi_ui::storage::{Kept, KeptSave};

use super::*;
use crate::Progress;

/// The start of the first run, on the system's clock.
const T: u64 = 1_800_000_000_000;
/// The longest the toy counts, in seconds: its data would say it.
const LIMIT: u64 = 8 * 3_600;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Idle {
    version: u32,
    written: Option<WallTime>,
}

impl SaveFormat for Idle {
    const NAME: &'static str = "Idle";
    const VERSION: u32 = 1;
}

/// The seconds away the load found: the rules' state here.
type Away = Rc<RefCell<Option<AwayFor>>>;

/// A start whose load reads the save, works out the time away and writes the
/// save anew: what an idle game does. Its state's hash is the time away.
fn idle() -> (Start<Toy>, Away) {
    let away = Away::default();
    let found = Rc::clone(&away);
    let start = start_of(move |mut ctx| {
        let mut kept = KeptSave::<Idle>::new("idle");
        let written = match kept.read(&ctx.storage) {
            Kept::Save(save) => save.written,
            _ => None,
        };
        let seconds = ctx.away_since(written, LIMIT);
        *found.borrow_mut() = Some(seconds);
        ctx.music_seed = seconds.0;
        let save = Idle {
            version: Idle::VERSION,
            written: ctx.wall_time(),
        };
        assert_eq!(kept.write(&mut ctx.storage, &save), Ok(()));
        toy::game_on(ctx)
    })
    .state_hash(|game| Some(StateHash(game.ctx().music_seed)));
    (start, away)
}

/// Runs [`idle`] for four frames from `at` on the system's clock, over the
/// `storage` a run before left: the record, its store, and the time away.
fn run_at(
    at: Option<u64>,
    storage: BTreeMap<String, String>,
) -> (SessionRecord, BTreeMap<String, String>, AwayFor) {
    let mut memory = MemoryStorage::new();
    for (key, value) in storage {
        assert_eq!(memory.write(&key, &value), Ok(()));
    }
    let mut p = HeadlessPlatform::new().with_storage(Box::new(memory));
    if let Some(at) = at {
        p.set_wall_time(WallTime(at));
    }
    let (start, away) = idle();
    let (record, app) = record_on(start, &mut p, timed(4, &[]));
    let away = away.borrow().unwrap_or_else(|| panic!("no load"));
    (record, store(app), away)
}

#[test]
fn a_save_loaded_later_gives_the_seconds_up_to_the_games_limit() {
    let (_, first, away) = run_at(Some(T), BTreeMap::new());
    assert_eq!(away, AwayFor(0), "no save yet");
    let loaded_at = |at| run_at(at, first.clone()).2;
    assert_eq!(loaded_at(Some(T + 3_600_000)), AwayFor(3_600));
    assert_eq!(loaded_at(Some(T + 100 * 3_600_000)), AwayFor(LIMIT));
    assert_eq!(loaded_at(Some(T - 3_600_000)), AwayFor(0), "set back");
    assert_eq!(loaded_at(None), AwayFor(0), "no clock");
}

#[test]
fn a_load_after_a_time_away_plays_back_the_same_with_no_clock() {
    let (_, first, _) = run_at(Some(T), BTreeMap::new());
    let (record, wrote, away) = run_at(Some(T + 3_600_000), first);
    assert_eq!(away, AwayFor(3_600));
    let read = SessionRecord::from_ron(&record.to_ron());
    assert_eq!(read.as_ref(), Ok(&record));
    let walls: Vec<_> = record.frames.iter().map(|f| f.wall).collect();
    assert_eq!(walls, [Some(WallTime(T + 3_600_000)), None, None, None]);

    let (start, again) = idle();
    let (app, _, answers) = play(start, &record);
    assert_same(&answers);
    assert_eq!(*again.borrow(), Some(AwayFor(3_600)));
    assert_eq!(store(app), wrote, "the save it writes holds the same time");
}

/// The time at each frame, and the readings its record holds: the platform
/// answers `read` (frame, time) and the frames are at `frames`.
fn counted(frames: &[u64], read: &[(usize, u64)]) -> (Vec<Option<u64>>, Vec<Option<u64>>) {
    let mut app = App::running(toy::game());
    assert!(app.record());
    let mut p = HeadlessPlatform::new();
    let mut seen = Vec::new();
    for (i, now) in frames.iter().enumerate() {
        if let Some((_, at)) = read.iter().find(|(frame, _)| *frame == i) {
            p.set_wall_time(WallTime(*at));
        }
        let _ = app.frame(&mut p, Millis(*now));
        let game = app.game().unwrap_or_else(|| panic!("not running"));
        seen.push(game.ctx().wall_time().map(|t| t.0));
    }
    let record = app.take_session().unwrap_or_default();
    let walls = record.frames.iter().map(|f| f.wall.map(|t| t.0));
    (seen, walls.collect())
}

#[test]
fn the_time_goes_on_with_the_frames_until_the_systems_is_over_a_second_away() {
    // Up to a second from the count, either way, is no news.
    let (seen, walls) = counted(
        &[0, 100, 200, 300, 400],
        &[(1, T), (2, T + 1_100), (3, T - 800), (4, T + 1_301)],
    );
    let count = [None, Some(T), Some(T + 100), Some(T + 200), Some(T + 1_301)];
    assert_eq!(seen, count);
    assert_eq!(walls, [None, Some(T), None, None, Some(T + 1_301)]);
}

#[test]
fn a_clock_set_back_and_a_sleep_start_the_count_anew() {
    let (seen, walls) = counted(&[0, 10, 20, 30], &[(0, T), (1, T - 60_000), (3, T + 9_000)]);
    let times = [T, T - 60_000, T - 59_990, T + 9_000].map(Some);
    assert_eq!(seen, times);
    assert_eq!(walls, [Some(T), Some(T - 60_000), None, Some(T + 9_000)]);
}

/// A step back of the frame clock counts nothing, and the next step counts
/// from there, as the game's own time does: the time never falls.
#[test]
fn a_frame_clock_that_goes_back_never_takes_the_time_back() {
    let (seen, _) = counted(&[0, 5_000, 2_000], &[(0, T)]);
    assert_eq!(seen, [T, T + 5_000, T + 5_000].map(Some));
    let (seen, _) = counted(&[50, 20, 60], &[(0, T)]);
    assert_eq!(seen, [T, T, T + 40].map(Some));
}

#[test]
fn a_driver_with_a_clock_of_its_own_counts_on_it() {
    let mut app = App::running(toy::game());
    let mut p = HeadlessPlatform::new();
    p.set_wall_time(WallTime(T));
    let _ = app.frame_after(&mut p, 0.25);
    let _ = app.frame_after(&mut p, 0.5);
    let game = app.game().unwrap_or_else(|| panic!("not running"));
    assert_eq!(game.ctx().wall_time(), Some(WallTime(T + 500)));
}

/// A frame that goes on with a load is one with the frame before in a
/// record, so it takes no reading: one it took would play back too early.
#[test]
fn a_load_that_waited_takes_no_reading_until_it_is_over() {
    let waits = |times: u32| {
        Start::in_steps(Card::text("Toy"), look, move |setup: Setup| {
            let mut left = times;
            let mut setup = Some(setup);
            move || {
                if left > 0 {
                    left -= 1;
                    return Progress::Wait;
                }
                let setup = setup.take().unwrap_or_else(|| panic!("called again"));
                Progress::done(Ok(toy::game_on(setup.ctx(toy::ctx()))))
            }
        })
    };
    let mut app = App::new(waits(2));
    assert!(app.record());
    let mut p = HeadlessPlatform::new();
    let mut seen = Vec::new();
    for (now, at) in [
        (0, T),
        (10, T),
        (20, T + 5_000),
        (30, T + 5_000),
        (40, T + 5_000),
    ] {
        p.set_wall_time(WallTime(at));
        let _ = app.frame(&mut p, Millis(now));
        seen.push(app.game().and_then(|game| game.ctx().wall_time()));
    }
    let record = app.take_session().unwrap_or_default();
    let walls: Vec<_> = record.frames.iter().filter_map(|f| f.wall).collect();
    assert_eq!(walls, [WallTime(T), WallTime(T + 5_000)]);
    assert_eq!(seen.last(), Some(&Some(WallTime(T + 5_000))));

    let mut again = App::new(waits(0));
    let mut played = HeadlessPlatform::from_session(&record);
    assert_same(&play_out(
        &mut Playback::new(&record),
        &record,
        &mut again,
        &mut played,
    ));
    let game = again.game().unwrap_or_else(|| panic!("not running"));
    assert_eq!(game.ctx().wall_time(), Some(WallTime(T + 5_000)));
}

#[test]
fn a_harness_is_given_the_time_and_has_none_before() {
    let mut h = crate::harness::Harness::new(toy::game());
    h.frame(&[], 0.5);
    assert_eq!(h.ctx().wall_time(), None);
    assert_eq!(h.ctx().away_since(Some(WallTime(T)), LIMIT), AwayFor(0));
    h.set_wall_time(WallTime(T));
    assert_eq!(h.ctx().wall_time(), Some(WallTime(T)));
    h.frame(&[], 0.5).frame(&[], 0.5);
    assert_eq!(h.ctx().wall_time(), Some(WallTime(T + 500)));
    assert_eq!(h.ctx().away_since(None, LIMIT), AwayFor(0));
}

/// A time a test sets holds in the frames after it, however near it is to
/// the count, and its record plays back the same.
#[test]
fn a_time_set_within_a_second_of_the_count_holds_and_plays_back() {
    let (start, _) = idle();
    let mut h = crate::harness::Harness::start_recording(start).unwrap();
    let mut seen = Vec::new();
    for set in [Some(T), Some(T - 500), None] {
        if let Some(at) = set {
            h.set_wall_time(WallTime(at));
            assert_eq!(h.ctx().wall_time(), Some(WallTime(at)));
        }
        h.frame(&[], 0.25);
        seen.push(h.ctx().wall_time());
    }
    let times = [T, T - 500, T - 250].map(|at| Some(WallTime(at)));
    assert_eq!(seen, times);
    let record = h.session().unwrap().clone();
    let mut app = App::new(idle().0);
    let mut p = HeadlessPlatform::from_session(&record);
    let mut playback = Playback::new(&record);
    let mut played = Vec::new();
    while let Some(answer) = playback.next(&mut app, &mut p) {
        assert!(answer.is_ok(), "{answer:?}");
        played.push(app.game().and_then(|game| game.ctx().wall_time()));
    }
    assert!(played.ends_with(&times), "{played:?}");
}

/// Only the next answer is taken so: a later one as near is no news, and a
/// frame with no answer goes on waiting for one.
#[test]
fn one_reading_starts_the_count_anew_however_near() {
    let mut app = App::running(toy::game());
    let mut p = HeadlessPlatform::new();
    let mut at = |app: &mut App<Toy>, now, read: Option<u64>| {
        if let Some(read) = read {
            p.set_wall_time(WallTime(read));
        }
        let _ = app.frame(&mut p, Millis(now));
        app.game().and_then(|game| game.ctx().wall_time())
    };
    assert_eq!(at(&mut app, 0, Some(T)), Some(WallTime(T)));
    app.take_next_wall_time();
    assert_eq!(at(&mut app, 10, None), Some(WallTime(T + 10)));
    assert_eq!(at(&mut app, 20, Some(T - 300)), Some(WallTime(T - 300)));
    assert_eq!(at(&mut app, 30, Some(T)), Some(WallTime(T - 290)));
}
