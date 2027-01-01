//! Frames built by hand: an advance only on a frame with steps due, the
//! merged record, the player's commands between, and steps owed cut in
//! slices, with time for one a frame, for some and for all.

use proptest::prelude::*;
use serde::Serialize;

use super::*;
use crate::input::sample::Action;
use crate::perf::PerfClock;
use crate::work::WorkSlice;

/// A bed of herbs: it grows by its count of plants each step, so where a
/// plant comes between two advances shows in the leaves.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
struct Bed {
    plants: u64,
    leaves: u64,
    /// The steps played, and the most there are.
    steps: u64,
    last: u64,
}

/// What can happen to the bed.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Command {
    Advance(u32),
    Plant,
}

impl TurnRules for Bed {
    type Command = Command;
    /// The steps advanced: 0 for a plant.
    type Event = u32;
    type Error = &'static str;
    type Outcome = ();

    fn check(&self, command: &Command) -> Result<(), &'static str> {
        match command {
            Command::Advance(steps) if self.steps + u64::from(*steps) > self.last => {
                Err("the season is over")
            }
            Command::Plant if self.plants == 9 => Err("the bed is full"),
            Command::Advance(_) | Command::Plant => Ok(()),
        }
    }

    fn apply(&mut self, command: &Command) -> Result<Vec<u32>, &'static str> {
        self.check(command)?;
        match command {
            Command::Advance(steps) => {
                self.steps += u64::from(*steps);
                self.leaves += self.plants * u64::from(*steps);
                Ok(vec![*steps])
            }
            Command::Plant => {
                self.plants += 1;
                Ok(vec![0])
            }
        }
    }

    fn legal_commands(&self) -> Vec<Command> {
        vec![Command::Plant]
    }

    fn outcome(&self) -> Option<()> {
        None
    }
}

/// An empty record, and a frame that sent no advance: typed, as a bare `[]`
/// is ambiguous where another crate compares lists too.
const NO_COMMANDS: [Command; 0] = [];
const NO_STEPS: [u32; 0] = [];

/// A bed of one plant in a season with no end.
fn bed() -> Bed {
    Bed {
        plants: 1,
        leaves: 0,
        steps: 0,
        last: u64::MAX,
    }
}

/// Two advances as one, while their steps fit in a command.
fn merge(a: &Command, b: &Command) -> Option<Command> {
    match (a, b) {
        (Command::Advance(a), Command::Advance(b)) => a.checked_add(*b).map(Command::Advance),
        _ => None,
    }
}

/// Time for the bed, recorded.
fn time() -> TimedTurns<Bed> {
    TimedTurns::new(Command::Advance, merge).recording()
}

/// A frame with `ticks` steps due.
fn frame(ticks: u32) -> FrameInput<Action> {
    FrameInput::new(Vec::new(), 0.0, Vec::new()).with_ticks(ticks)
}

/// The time for `more` slices after a frame's first, on a test's clock: it
/// reads 100 µs at the start, then 300, 600, 1,000 and 1,500.
fn time_for(more: usize) -> WorkTime {
    let ends = [200, 500, 900, 1_400];
    let length = ends.get(more).map_or(0, |end| end - 100);
    WorkSlice::new(length, PerfClock::fake()).start()
}

/// Work whose time is never used up.
fn no_end() -> WorkTime {
    WorkSlice::new(u64::MAX, PerfClock::fake()).start()
}

/// Runs a frame of `ticks` steps with `work`'s time: the steps of each
/// advance it sent.
fn run(time: &mut TimedTurns<Bed>, bed: &mut Bed, ticks: u32, work: WorkTime) -> Vec<u32> {
    let done = time.update(&frame(ticks), work, |command| bed.apply(command));
    assert_eq!(done.refused, None);
    done.events
}

/// The steps done and the total, while some are owed.
fn progress(time: &TimedTurns<Bed>) -> Option<(u64, u64)> {
    time.catching_up().map(|owed| (owed.done, owed.total))
}

#[test]
fn a_frame_advances_by_its_steps_and_one_with_none_sends_nothing() {
    let (mut time, mut bed) = (time(), bed());
    let sent: Vec<_> = [1, 0, 4, 0]
        .map(|ticks| run(&mut time, &mut bed, ticks, no_end()))
        .into();
    assert_eq!(sent, [vec![1], vec![], vec![4], vec![]]);
    assert_eq!((bed.steps, time.steps_left()), (5, 0));
}

#[test]
fn the_record_merges_advances_in_a_row_and_keeps_the_players_commands_between() {
    let (mut time, mut bed) = (time(), bed());
    let start = bed.clone();
    for _ in 0..3 {
        run(&mut time, &mut bed, 2, WorkTime::none());
    }
    let planted = time.send(Command::Plant, |command| bed.apply(command));
    assert_eq!(planted, Ok(vec![0]));
    run(&mut time, &mut bed, 1, WorkTime::none());
    run(&mut time, &mut bed, 1, WorkTime::none());
    let record = [Command::Advance(6), Command::Plant, Command::Advance(2)];
    assert_eq!(time.record(), record);
    assert_eq!(bed.leaves, 6 + 2 * 2);
    time.check_record(&start, &bed);
}

#[test]
fn an_advance_the_player_sends_is_never_merged() {
    let (mut time, mut bed) = (time(), bed());
    run(&mut time, &mut bed, 1, WorkTime::none());
    let sent = time.send(Command::Advance(5), |command| bed.apply(command));
    assert_eq!(sent, Ok(vec![5]));
    run(&mut time, &mut bed, 1, WorkTime::none());
    assert_eq!(time.record(), [1, 5, 1].map(Command::Advance));
}

#[test]
fn a_merge_refused_keeps_both_advances() {
    let mut time = TimedTurns::<Bed>::new(Command::Advance, |_, _| None).recording();
    let mut bed = bed();
    run(&mut time, &mut bed, 1, WorkTime::none());
    run(&mut time, &mut bed, 2, WorkTime::none());
    assert_eq!(time.record(), [1, 2].map(Command::Advance));
    time.check_record(&super::tests::bed(), &bed);
}

#[test]
fn a_record_taken_goes_on_empty_and_none_is_kept_until_asked() {
    let (mut time, mut bed) = (time(), bed());
    run(&mut time, &mut bed, 3, WorkTime::none());
    let kept = bed.clone();
    assert_eq!(time.take_record(), [Command::Advance(3)]);
    assert_eq!(time.record(), NO_COMMANDS);
    run(&mut time, &mut bed, 2, WorkTime::none());
    assert_eq!(time.record(), [Command::Advance(2)]);
    time.check_record(&kept, &bed);

    let mut unrecorded = TimedTurns::<Bed>::new(Command::Advance, merge);
    run(&mut unrecorded, &mut bed, 2, WorkTime::none());
    let _ = unrecorded.send(Command::Plant, |command| bed.apply(command));
    assert_eq!(unrecorded.record(), NO_COMMANDS);
    assert_eq!(unrecorded.take_record(), NO_COMMANDS);
}

#[test]
#[should_panic(expected = "do its merged advances add up?")]
fn a_merge_that_loses_steps_fails_the_check_of_the_record() {
    let mut time = TimedTurns::<Bed>::new(Command::Advance, |a, _| Some(a.clone())).recording();
    let (start, mut bed) = (bed(), bed());
    run(&mut time, &mut bed, 1, WorkTime::none());
    run(&mut time, &mut bed, 1, WorkTime::none());
    time.check_record(&start, &bed);
}

#[test]
fn steps_owed_are_one_slice_a_frame_with_no_clock_and_live_steps_wait() {
    let (mut time, mut bed) = (time().with_slice(100), bed());
    time.owe(250);
    assert_eq!((progress(&time), time.steps_left()), (Some((0, 250)), 250));
    assert_eq!(run(&mut time, &mut bed, 2, WorkTime::none()), [100]);
    assert_eq!(
        (progress(&time), time.steps_left()),
        (Some((100, 250)), 152)
    );
    // A frame with no step due catches up too, and more may be owed.
    assert_eq!(run(&mut time, &mut bed, 0, WorkTime::none()), [100]);
    time.owe(10);
    assert_eq!(progress(&time), Some((200, 260)));
    assert_eq!(run(&mut time, &mut bed, 1, WorkTime::none()), [60]);
    assert_eq!((progress(&time), time.steps_left()), (None, 3));
    // The live steps that waited join the next.
    assert_eq!(run(&mut time, &mut bed, 0, WorkTime::none()), NO_STEPS);
    assert_eq!(run(&mut time, &mut bed, 1, WorkTime::none()), [4]);
    assert_eq!((bed.steps, time.steps_left()), (264, 0));
    assert_eq!(time.record(), [Command::Advance(264)]);
}

#[test]
fn slices_go_on_until_the_time_is_used_and_at_least_one_is_sent() {
    let (mut time, mut bed) = (time().with_slice(10), bed());
    time.owe(1_000);
    assert_eq!(run(&mut time, &mut bed, 1, time_for(0)), [10]);
    assert_eq!(run(&mut time, &mut bed, 1, time_for(1)), [10, 10]);
    assert_eq!(run(&mut time, &mut bed, 1, time_for(3)), [10; 4]);
    let used_up = WorkSlice::new(0, PerfClock::fake()).start();
    assert_eq!(run(&mut time, &mut bed, 1, used_up), [10]);
    // The second read, 300, is the end to the microsecond: none is left.
    let just_used = WorkSlice::new(200, PerfClock::fake()).start();
    assert_eq!(run(&mut time, &mut bed, 1, just_used), [10]);
    // Time that never ends does all the rest, and no live step yet.
    assert_eq!(run(&mut time, &mut bed, 1, no_end()), [10; 91]);
    assert_eq!((progress(&time), time.steps_left()), (None, 6));
}

#[test]
fn the_context_gives_a_frame_the_time_the_platform_set_and_none_without() {
    let mut ctx = crate::toy::ctx();
    let (mut time, mut bed) = (time().with_slice(10), bed());
    time.owe(1_000);
    assert_eq!(run(&mut time, &mut bed, 0, ctx.work_time()), [10]);
    // Time for three slices more, in each frame anew.
    ctx.set_work_slice(Some(WorkSlice::new(1_300, PerfClock::fake())));
    assert_eq!(run(&mut time, &mut bed, 0, ctx.work_time()), [10; 4]);
    assert_eq!(run(&mut time, &mut bed, 0, ctx.work_time()), [10; 4]);
    ctx.set_work_slice(None);
    assert_eq!(run(&mut time, &mut bed, 0, ctx.work_time()), [10]);
    assert_eq!(progress(&time), Some((100, 1_000)));
}

#[test]
fn owing_nothing_is_not_catching_up_and_a_slice_of_none_is_one_step() {
    let (mut time, mut bed) = (time().with_slice(0), bed());
    time.owe(0);
    assert_eq!(progress(&time), None);
    time.owe(2);
    assert_eq!(run(&mut time, &mut bed, 0, WorkTime::none()), [1]);
    assert_eq!(run(&mut time, &mut bed, 0, WorkTime::none()), [1]);
    assert_eq!(progress(&time), None);
}

#[test]
fn a_slice_is_ten_minutes_unless_the_game_says() {
    let (mut time, mut bed) = (time(), bed());
    time.owe(u64::from(DEFAULT_SLICE) + 1);
    assert_eq!(run(&mut time, &mut bed, 0, no_end()), [36_000, 1]);
}

#[test]
fn the_players_command_comes_between_two_slices() {
    let (mut time, mut bed) = (time().with_slice(10), bed());
    let start = bed.clone();
    time.owe(20);
    run(&mut time, &mut bed, 1, WorkTime::none());
    let _ = time.send(Command::Plant, |command| bed.apply(command));
    run(&mut time, &mut bed, 1, WorkTime::none());
    let record = [Command::Advance(10), Command::Plant, Command::Advance(10)];
    assert_eq!(time.record(), record);
    assert_eq!(bed.leaves, 10 + 2 * 10);
    time.check_record(&start, &bed);
}

#[test]
fn a_command_refused_is_not_recorded_and_an_advance_refused_drops_the_steps() {
    let (mut time, mut bed) = (time().with_slice(10), bed());
    bed.plants = 9;
    let full = time.send(Command::Plant, |command| bed.apply(command));
    assert_eq!(full, Err("the bed is full"));
    bed.last = 25;
    time.owe(40);
    let done = time.update(&frame(3), no_end(), |command| bed.apply(command));
    assert_eq!(done.events, [10, 10]);
    assert_eq!(done.refused, Some("the season is over"));
    assert_eq!((progress(&time), time.steps_left()), (None, 0));
    assert_eq!(time.record(), [Command::Advance(20)]);
}

#[test]
fn a_refused_command_leaves_the_advances_around_it_as_one() {
    let (mut time, mut bed) = (time(), bed());
    bed.plants = 9;
    run(&mut time, &mut bed, 1, WorkTime::none());
    assert!(time.send(Command::Plant, |c| bed.apply(c)).is_err());
    run(&mut time, &mut bed, 1, WorkTime::none());
    assert_eq!(time.record(), [Command::Advance(2)]);
}

#[test]
fn more_steps_than_a_command_holds_are_sent_in_two() {
    assert_eq!(at_most(7, 9), 7);
    assert_eq!(at_most(9, 7), 7);
    assert_eq!(at_most(u64::from(u32::MAX) + 1, u32::MAX), u32::MAX);
}

/// 24 hours of steps.
const DAY: u32 = 24 * 60 * 60 * shuyi_core::STEPS_PER_SECOND;

proptest! {
    /// Frames of any steps with presses between: the merged record gives the
    /// live state, and so does every command as it was sent.
    #[test]
    fn a_merged_record_replays_to_the_unmerged_runs_state(
        frames in proptest::collection::vec((0u32..5, any::<bool>()), 0..60),
        owed in 0u64..500,
        slice in 1u32..90,
    ) {
        let (mut time, mut live) = (time().with_slice(slice), bed());
        let mut sent = Vec::new();
        time.owe(owed);
        for (ticks, plants) in frames {
            let done = time.update(&frame(ticks), WorkTime::none(), |command| {
                sent.push(command.clone());
                live.apply(command)
            });
            prop_assert_eq!(done.refused, None);
            if plants && time.send(Command::Plant, |c| live.apply(c)).is_ok() {
                sent.push(Command::Plant);
            }
        }
        let mut unmerged = bed();
        for command in &sent {
            prop_assert!(unmerged.apply(command).is_ok());
        }
        prop_assert_eq!(state_hash(&unmerged), state_hash(&live));
        time.check_record(&bed(), &live);
        // No two advances in a row are left.
        let advance = |command: &Command| matches!(command, Command::Advance(_));
        prop_assert!(!time.record().windows(2).any(|two| two.iter().all(advance)));
    }

    /// A day owed, in slices of any size, is one advance of a day.
    #[test]
    fn a_day_in_slices_of_any_size_is_one_advance_of_a_day(slice in 2_000u32..=DAY + 1) {
        let (mut time, mut sliced) = (time().with_slice(slice), bed());
        time.owe(u64::from(DAY));
        let mut frames = 0;
        while time.catching_up().is_some() {
            let sent = run(&mut time, &mut sliced, 0, WorkTime::none());
            prop_assert_eq!(sent.len(), 1);
            frames += 1;
        }
        prop_assert_eq!(frames, DAY.div_ceil(slice));
        let mut whole = bed();
        prop_assert!(whole.apply(&Command::Advance(DAY)).is_ok());
        prop_assert_eq!(state_hash(&sliced), state_hash(&whole));
        prop_assert_eq!(time.record(), [Command::Advance(DAY)]);
    }
}
