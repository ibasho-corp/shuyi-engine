use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use proptest::prelude::*;
use serde::{Deserialize, Serialize};

use super::*;
use crate::story::{StoryDecls, Value};
use crate::tick::{ActionId, SeatInput, TickInput, TickSim};
use crate::{HashError, StateHash, state_hash};

/// A game's own step.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
enum Act {
    A,
    B,
    Walk(u8),
}

fn name(n: &str) -> VarName {
    VarName::new(n).unwrap()
}

fn set(var: &str, value: &str) -> EventStep<Act> {
    EventStep::set(name(var), Expr::parse(value).unwrap())
}

fn when(test: &str, then: Vec<EventStep<Act>>, otherwise: Vec<EventStep<Act>>) -> EventStep<Act> {
    EventStep::when(Test::parse(test).unwrap(), then, otherwise)
}

fn book(sequences: Vec<EventSequence<Act>>) -> BTreeMap<String, EventSequence<Act>> {
    sequences.into_iter().map(|s| (s.id.clone(), s)).collect()
}

fn story() -> StoryState {
    StoryDecls::new().bool("$open", false).int("$n", 0).start()
}

/// Runs `runner` once and gives the cues it pushed.
fn run(
    runner: &mut SequenceRunner,
    sequences: &BTreeMap<String, EventSequence<Act>>,
    story: &mut StoryState,
) -> Vec<Cue<Act>> {
    let mut out = Vec::new();
    runner.run(sequences, story, &mut out).unwrap();
    out
}

#[test]
fn a_do_a_wait_and_a_set_give_their_cues_at_their_steps() {
    let sequences = book(vec![EventSequence::new(
        "gate",
        vec![
            EventStep::Do(Act::A),
            EventStep::Wait(3),
            set("$open", "true"),
            EventStep::Do(Act::B),
        ],
    )]);
    let mut story = story();
    let mut runner = SequenceRunner::start("gate");
    // Started, with nothing run yet and nothing waited on: not done.
    assert!(!runner.is_done());
    assert_eq!(run(&mut runner, &sequences, &mut story), [Cue::Do(Act::A)]);
    assert_eq!(runner.waiting(), Some(&Waiting::Steps(3)));
    assert!(!runner.is_done());
    runner.advance(2);
    assert_eq!(run(&mut runner, &sequences, &mut story), []);
    assert_eq!(story.get("$open"), Some(&Value::Bool(false)));
    runner.advance(1);
    assert_eq!(run(&mut runner, &sequences, &mut story), [Cue::Do(Act::B)]);
    assert_eq!(story.get("$open"), Some(&Value::Bool(true)));
    assert!(runner.is_done());
    assert_eq!(run(&mut runner, &sequences, &mut story), []);
}

#[test]
fn an_await_and_a_dialogue_wait_until_finish() {
    let sequences = book(vec![EventSequence::new(
        "talk",
        vec![
            EventStep::Await(Act::Walk(3)),
            EventStep::Dialogue("greeting".into()),
            EventStep::Do(Act::B),
        ],
    )]);
    let mut story = story();
    let mut runner = SequenceRunner::start("talk");
    assert_eq!(
        run(&mut runner, &sequences, &mut story),
        [Cue::Await(Act::Walk(3))]
    );
    assert_eq!(runner.waiting(), Some(&Waiting::Await));
    runner.advance(100);
    assert_eq!(run(&mut runner, &sequences, &mut story), []);
    runner.finish().unwrap();
    assert_eq!(
        run(&mut runner, &sequences, &mut story),
        [Cue::Dialogue("greeting".into())]
    );
    assert_eq!(
        runner.waiting(),
        Some(&Waiting::Dialogue("greeting".into()))
    );
    assert_eq!(run(&mut runner, &sequences, &mut story), []);
    runner.finish().unwrap();
    assert_eq!(run(&mut runner, &sequences, &mut story), [Cue::Do(Act::B)]);
    assert!(runner.is_done());
}

#[test]
fn a_sequence_whose_last_step_waits_ends_at_the_run_after_it() {
    let sequences = book(vec![EventSequence::new(
        "s",
        vec![EventStep::Await(Act::A)],
    )]);
    let mut story = story();
    let mut runner = SequenceRunner::start("s");
    run(&mut runner, &sequences, &mut story);
    assert!(!runner.is_done());
    runner.finish().unwrap();
    // Nothing waits, but the runner is still in the sequence until it runs.
    assert_eq!(runner.waiting(), None);
    assert!(!runner.is_done());
    assert_eq!(run(&mut runner, &sequences, &mut story), []);
    assert!(runner.is_done());
    assert_eq!(runner.sequences().count(), 0);
}

#[test]
fn finish_with_nothing_to_finish_is_an_error_and_changes_nothing() {
    let sequences = book(vec![EventSequence::new(
        "s",
        vec![EventStep::Wait(2), EventStep::Do(Act::A)],
    )]);
    let mut story = story();
    // Not started yet, waiting on a `Wait`, and done.
    let mut runner = SequenceRunner::start("s");
    let before = runner.clone();
    assert_eq!(runner.finish(), Err(SequenceError::NothingToFinish));
    assert_eq!(runner, before);
    run(&mut runner, &sequences, &mut story);
    let before = runner.clone();
    assert_eq!(runner.finish(), Err(SequenceError::NothingToFinish));
    assert_eq!(runner, before);
    runner.advance(2);
    run(&mut runner, &sequences, &mut story);
    assert!(runner.is_done());
    assert_eq!(runner.finish(), Err(SequenceError::NothingToFinish));
    assert_eq!(runner, SequenceRunner::default());
    assert_eq!(
        SequenceError::NothingToFinish.to_string(),
        "nothing to finish: the sequence waits on no Await or Dialogue"
    );
}

#[test]
fn advance_with_no_wait_does_nothing_and_extra_steps_are_not_kept() {
    let sequences = book(vec![EventSequence::new(
        "s",
        vec![
            EventStep::Await(Act::A),
            EventStep::Wait(2),
            EventStep::Wait(2),
            EventStep::Do(Act::B),
        ],
    )]);
    let mut story = story();
    let mut runner = SequenceRunner::start("s");
    run(&mut runner, &sequences, &mut story);
    let before = runner.clone();
    runner.advance(5);
    assert_eq!(runner, before);
    runner.finish().unwrap();
    run(&mut runner, &sequences, &mut story);
    // Five steps end the first wait, and none carry to the second.
    runner.advance(5);
    run(&mut runner, &sequences, &mut story);
    assert_eq!(runner.waiting(), Some(&Waiting::Steps(2)));
    runner.advance(u32::MAX);
    assert_eq!(run(&mut runner, &sequences, &mut story), [Cue::Do(Act::B)]);
}

#[test]
fn a_wait_of_zero_built_in_code_does_not_wait() {
    let sequences = book(vec![EventSequence::new(
        "s",
        vec![EventStep::Wait(0), EventStep::Do(Act::A)],
    )]);
    let mut runner = SequenceRunner::start("s");
    assert_eq!(
        run(&mut runner, &sequences, &mut story()),
        [Cue::Do(Act::A)]
    );
    assert!(runner.is_done());
}

#[test]
fn if_reads_its_test_when_the_runner_reaches_it() {
    let sequences = book(vec![EventSequence::new(
        "s",
        vec![
            EventStep::Await(Act::Walk(0)),
            when(
                "$n >= 2",
                vec![EventStep::Do(Act::A), set("$open", "true")],
                vec![EventStep::Do(Act::B)],
            ),
            EventStep::Do(Act::Walk(9)),
        ],
    )]);
    for (n, then) in [(1, false), (2, true), (5, true)] {
        let mut story = story();
        let mut runner = SequenceRunner::start("s");
        run(&mut runner, &sequences, &mut story);
        // Set while the runner waits: the test reads it when reached.
        story.set(name("$n"), Value::Int(n));
        runner.finish().unwrap();
        let cues = run(&mut runner, &sequences, &mut story);
        let first = if then { Act::A } else { Act::B };
        assert_eq!(cues, [Cue::Do(first), Cue::Do(Act::Walk(9))], "{n}");
        assert_eq!(story.get("$open"), Some(&Value::Bool(then)));
    }
}

#[test]
fn an_if_waits_inside_a_branch_and_an_empty_branch_goes_on() {
    let sequences = book(vec![EventSequence::new(
        "s",
        vec![
            when(
                "$n == 0",
                vec![when("not $open", vec![EventStep::Wait(1)], vec![])],
                vec![],
            ),
            when("$open", vec![EventStep::Do(Act::A)], vec![]),
            EventStep::Do(Act::B),
        ],
    )]);
    let mut story = story();
    let mut runner = SequenceRunner::start("s");
    assert_eq!(run(&mut runner, &sequences, &mut story), []);
    assert_eq!(runner.waiting(), Some(&Waiting::Steps(1)));
    runner.advance(1);
    assert_eq!(run(&mut runner, &sequences, &mut story), [Cue::Do(Act::B)]);
    assert!(runner.is_done());
}

#[test]
fn a_test_naming_a_character_reads_nobody_there() {
    let sequences = book(vec![EventSequence::new(
        "s",
        vec![when(
            "scout",
            vec![EventStep::Do(Act::A)],
            vec![EventStep::Do(Act::B)],
        )],
    )]);
    let mut runner = SequenceRunner::start("s");
    assert_eq!(
        run(&mut runner, &sequences, &mut story()),
        [Cue::Do(Act::B)]
    );
}

#[test]
fn set_reads_its_expression_over_the_story() {
    let sequences = book(vec![EventSequence::new(
        "s",
        vec![
            set("$n", "$n + 2"),
            set("$n", "$n + 1"),
            set("$open", "$n == 3"),
            // A variable the story lacks has no value: nothing is set.
            set("$n", "$gone"),
        ],
    )]);
    let mut story = story();
    run(&mut SequenceRunner::start("s"), &sequences, &mut story);
    assert_eq!(story.get("$n"), Some(&Value::Int(3)));
    assert_eq!(story.get("$open"), Some(&Value::Bool(true)));
}

#[test]
fn run_plays_another_sequence_and_comes_back() {
    let sequences = book(vec![
        EventSequence::new(
            "outer",
            vec![
                EventStep::Do(Act::A),
                EventStep::Run("inner".into()),
                EventStep::Do(Act::B),
            ],
        ),
        EventSequence::new(
            "inner",
            vec![EventStep::Do(Act::Walk(1)), EventStep::Wait(1)],
        ),
    ]);
    let mut story = story();
    let mut runner = SequenceRunner::start("outer");
    assert_eq!(
        run(&mut runner, &sequences, &mut story),
        [Cue::Do(Act::A), Cue::Do(Act::Walk(1))]
    );
    assert_eq!(runner.sequences().collect::<Vec<_>>(), ["outer", "inner"]);
    runner.advance(1);
    assert_eq!(run(&mut runner, &sequences, &mut story), [Cue::Do(Act::B)]);
    assert!(runner.is_done());
}

/// A chain of `n` sequences, `s0` running `s1` … running the last, which
/// gives cue `A`.
fn chain(n: usize) -> BTreeMap<String, EventSequence<Act>> {
    book(
        (0..n)
            .map(|i| {
                let step = if i + 1 == n {
                    EventStep::Do(Act::A)
                } else {
                    EventStep::Run(format!("s{}", i + 1))
                };
                EventSequence::new(format!("s{i}"), vec![step])
            })
            .collect(),
    )
}

#[test]
fn max_depth_sequences_run_and_one_more_is_refused() {
    let deepest = chain(MAX_DEPTH);
    let mut runner = SequenceRunner::start("s0");
    assert_eq!(run(&mut runner, &deepest, &mut story()), [Cue::Do(Act::A)]);
    assert!(runner.is_done());

    let too_deep = chain(MAX_DEPTH + 1);
    let mut runner = SequenceRunner::start("s0");
    let mut out = Vec::new();
    let error = runner.run(&too_deep, &mut story(), &mut out);
    let last = format!("s{MAX_DEPTH}");
    assert_eq!(error, Err(SequenceError::TooDeep(last.clone())));
    assert_eq!(runner.sequences().count(), MAX_DEPTH);
    // It stays at the step that failed.
    let again = runner.run(&too_deep, &mut story(), &mut out);
    assert_eq!(again, Err(SequenceError::TooDeep(last)));
    assert_eq!(out, []);
}

#[test]
fn an_unknown_sequence_is_an_error_and_the_runner_stays() {
    let sequences = book(vec![EventSequence::new(
        "s",
        vec![EventStep::Do(Act::A), EventStep::Run("gone".into())],
    )]);
    let mut out = Vec::new();
    let mut nowhere = SequenceRunner::start("nowhere");
    assert_eq!(
        nowhere.run(&sequences, &mut story(), &mut out),
        Err(SequenceError::Unknown("nowhere".into()))
    );
    assert_eq!(nowhere, SequenceRunner::start("nowhere"));
    let mut runner = SequenceRunner::start("s");
    assert_eq!(
        runner.run(&sequences, &mut story(), &mut out),
        Err(SequenceError::Unknown("gone".into()))
    );
    assert_eq!(out, [Cue::Do(Act::A)]);
    assert_eq!(runner.sequences().collect::<Vec<_>>(), ["s"]);
    assert_eq!(
        SequenceError::Unknown("gone".into()).to_string(),
        "no sequence \"gone\""
    );
}

#[test]
fn a_place_that_is_no_step_is_lost() {
    let with_if = book(vec![EventSequence::new(
        "s",
        vec![when("true", vec![EventStep::Wait(1)], vec![])],
    )]);
    let mut runner = SequenceRunner::start("s");
    run(&mut runner, &with_if, &mut story());
    runner.advance(1);
    // The sequence changed since: its `If` is gone.
    let changed = book(vec![EventSequence::new("s", vec![EventStep::Do(Act::A)])]);
    let mut out = Vec::new();
    assert_eq!(
        runner.run(&changed, &mut story(), &mut out),
        Err(SequenceError::Lost("s".into()))
    );
    assert_eq!(out, []);
}

#[test]
fn a_place_past_a_shortened_list_is_lost_not_done() {
    let long = book(vec![EventSequence::new(
        "s",
        vec![
            EventStep::Do(Act::A),
            EventStep::Wait(1),
            set("$open", "true"),
        ],
    )]);
    let mut story = story();
    let mut runner = SequenceRunner::start("s");
    run(&mut runner, &long, &mut story);
    runner.advance(1);
    // The sequence lost its last two steps since: the place is past its end.
    let short = book(vec![EventSequence::new("s", vec![EventStep::Do(Act::A)])]);
    let before = runner.clone();
    let mut out = Vec::new();
    assert_eq!(
        runner.run(&short, &mut story, &mut out),
        Err(SequenceError::Lost("s".into()))
    );
    assert_eq!(runner, before);
    assert!(!runner.is_done());
}

#[test]
fn one_run_takes_at_most_max_steps_and_the_next_goes_on() {
    let many = usize::try_from(MAX_STEPS).unwrap() + 100;
    let sequences = book(vec![EventSequence::new(
        "s",
        vec![EventStep::Do(Act::A); many],
    )]);
    let mut story = story();
    let mut runner = SequenceRunner::start("s");
    let first = run(&mut runner, &sequences, &mut story);
    assert_eq!(first.len(), usize::try_from(MAX_STEPS).unwrap());
    assert!(!runner.is_done());
    assert_eq!(runner.waiting(), None);
    let second = run(&mut runner, &sequences, &mut story);
    assert_eq!(second.len(), 100);
    assert!(runner.is_done());
}

#[test]
fn runs_that_fan_out_are_bounded_by_max_steps_a_call() {
    // Each of 15 levels runs the next four times: 4^15 cues in all, from
    // 61 written steps, with never more than 16 sequences held at once.
    let mut sequences: Vec<EventSequence<Act>> = (0..15)
        .map(|i| {
            EventSequence::new(
                format!("s{i}"),
                vec![EventStep::Run(format!("s{}", i + 1)); 4],
            )
        })
        .collect();
    sequences.push(EventSequence::new("s15", vec![EventStep::Do(Act::A)]));
    let sequences = book(sequences);
    let mut runner = SequenceRunner::start("s0");
    let cues = run(&mut runner, &sequences, &mut story());
    assert!(cues.len() <= usize::try_from(MAX_STEPS).unwrap());
    assert_eq!(cues.first(), Some(&Cue::Do(Act::A)));
    assert!(!runner.is_done());
}

#[test]
fn the_errors_say_what_went_wrong() {
    assert_eq!(
        SequenceError::TooDeep("s".into()).to_string(),
        format!("running \"s\" would hold more than {MAX_DEPTH} sequences at once")
    );
    assert_eq!(
        SequenceError::Lost("s".into()).to_string(),
        "the runner's place in \"s\" is no step of it; the sequence changed since"
    );
}

/// The steps of [`saved_mid_wait_and_mid_await_runs_on_the_same`].
fn walk_and_wait() -> BTreeMap<String, EventSequence<Act>> {
    book(vec![
        EventSequence::new(
            "s",
            vec![
                EventStep::Do(Act::A),
                EventStep::Wait(3),
                when(
                    "$n == 0",
                    vec![EventStep::Run("inner".into())],
                    vec![EventStep::Do(Act::B)],
                ),
                set("$open", "true"),
                EventStep::Do(Act::B),
            ],
        ),
        EventSequence::new(
            "inner",
            vec![EventStep::Await(Act::Walk(4)), set("$n", "$n + 1")],
        ),
    ])
}

/// What a runner does over `moves` (`true` finishes, `false` advances
/// one), saved to RON and read back before each move that `save` picks:
/// the cues, and each move's hash of the runner and the story.
fn play(
    sequences: &BTreeMap<String, EventSequence<Act>>,
    moves: &[bool],
    save: &dyn Fn(usize) -> bool,
) -> (Vec<Cue<Act>>, Vec<StateHash>) {
    let mut runner = SequenceRunner::start("s");
    let mut story = story();
    let mut cues = Vec::new();
    let mut hashes = Vec::new();
    runner.run(sequences, &mut story, &mut cues).unwrap();
    for (i, &finish) in moves.iter().enumerate() {
        if save(i) {
            let text = ron::to_string(&(&runner, &story)).unwrap();
            (runner, story) = ron::from_str(&text).unwrap();
        }
        if finish {
            let _ = runner.finish();
        } else {
            runner.advance(1);
        }
        runner.run(sequences, &mut story, &mut cues).unwrap();
        hashes.push(state_hash(&(&runner, &story)).unwrap());
    }
    (cues, hashes)
}

#[test]
fn saved_mid_wait_and_mid_await_runs_on_the_same() {
    let sequences = walk_and_wait();
    // Three steps of the wait, then the walk is done.
    let moves = [false, false, false, true, false];
    let straight = play(&sequences, &moves, &|_| false);
    assert_eq!(
        straight.0,
        [Cue::Do(Act::A), Cue::Await(Act::Walk(4)), Cue::Do(Act::B)]
    );
    // Saved mid-wait (before the second move) and mid-await (before the
    // fourth).
    let saved = play(&sequences, &moves, &|i| i == 1 || i == 3);
    assert_eq!(saved, straight);
}

#[test]
fn pending_gives_the_cue_waited_on_again_after_a_load() {
    let sequences = walk_and_wait();
    let mut story = story();
    let mut runner = SequenceRunner::start("s");
    run(&mut runner, &sequences, &mut story);
    // Waiting on a `Wait`: nothing for the game to start again.
    assert_eq!(runner.pending(&sequences), None);
    runner.advance(3);
    let cues = run(&mut runner, &sequences, &mut story);
    assert_eq!(cues, [Cue::Await(Act::Walk(4))]);
    let text = ron::to_string(&runner).unwrap();
    let loaded: SequenceRunner = ron::from_str(&text).unwrap();
    assert_eq!(loaded.pending(&sequences), Some(Cue::Await(Act::Walk(4))));
    let scene = book(vec![EventSequence::new(
        "s",
        vec![EventStep::Do(Act::A), EventStep::Dialogue("hi".into())],
    )]);
    let mut talk = SequenceRunner::start("s");
    run(&mut talk, &scene, &mut story);
    assert_eq!(talk.pending(&scene), Some(Cue::Dialogue("hi".into())));
    // Finished, or its sequence changed: nothing.
    talk.finish().unwrap();
    assert_eq!(talk.pending(&scene), None);
    assert_eq!(loaded.pending(&scene), None);
}

#[test]
fn pending_follows_the_saved_wait_when_the_step_changed() {
    let old = book(vec![EventSequence::new(
        "s",
        vec![EventStep::Dialogue("old".into()), EventStep::Await(Act::A)],
    )]);
    let mut story = story();
    let mut talk = SequenceRunner::start("s");
    run(&mut talk, &old, &mut story);
    // The step became another scene, then a walk: the cue is still the
    // scene the runner waits on, which `finish` then ends.
    for changed in [EventStep::Dialogue("new".into()), EventStep::Await(Act::B)] {
        let new = book(vec![EventSequence::new("s", vec![changed])]);
        assert_eq!(talk.pending(&new), Some(Cue::Dialogue("old".into())));
    }
    talk.finish().unwrap();
    run(&mut talk, &old, &mut story);
    assert_eq!(talk.waiting(), Some(&Waiting::Await));
    // An `Await` whose step became a scene: no cue; the game decides.
    let new = book(vec![EventSequence::new(
        "s",
        vec![EventStep::Do(Act::A), EventStep::Dialogue("x".into())],
    )]);
    assert_eq!(talk.pending(&new), None);
    assert_eq!(talk.pending(&old), Some(Cue::Await(Act::A)));
}

#[test]
fn a_runner_saves_as_ron_and_reads_back_equal() {
    let sequences = walk_and_wait();
    let mut runner = SequenceRunner::start("s");
    let mut story = story();
    run(&mut runner, &sequences, &mut story);
    runner.advance(3);
    run(&mut runner, &sequences, &mut story);
    assert_eq!(runner.waiting(), Some(&Waiting::Await));
    let text = ron::to_string(&runner).unwrap();
    let back: SequenceRunner = ron::from_str(&text).unwrap();
    assert_eq!(back, runner);
    assert_eq!(state_hash(&back).unwrap(), state_hash(&runner).unwrap());
}

/// A step of the property tests' sequences: a `Do`, a `Wait` or a `Set`.
fn simple_step() -> impl Strategy<Value = EventStep<Act>> {
    prop_oneof![
        (0_u8..4).prop_map(|n| EventStep::Do(Act::Walk(n))),
        (1_u32..4).prop_map(EventStep::Wait),
        (-3_i64..4).prop_map(|n| EventStep::set(name("$n"), Expr::Int(n))),
        any::<bool>().prop_map(|b| EventStep::set(name("$open"), Expr::Bool(b))),
    ]
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(128))]

    #[test]
    fn saving_and_loading_at_any_point_changes_nothing(
        steps in proptest::collection::vec(simple_step(), 0..24),
        saves in proptest::collection::vec(any::<bool>(), 64),
    ) {
        let sequences = book(vec![EventSequence::new("s", steps)]);
        let moves = [false; 64];
        let straight = play(&sequences, &moves, &|_| false);
        let saved = play(&sequences, &moves, &|i| saves[i]);
        prop_assert_eq!(saved, straight);
    }
}

/// A toy tick game: a guard who walks to a gate (`Await`), a pause, and
/// the gate open from then on. Action 0 starts the sequence; the guard
/// arrives the step after it was told to walk.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
struct Gate {
    runner: Option<SequenceRunner>,
    story: StoryState,
    walking: bool,
    bells: u32,
}

impl Gate {
    fn new() -> Self {
        Self {
            runner: None,
            story: story(),
            walking: false,
            bells: 0,
        }
    }

    fn sequences() -> BTreeMap<String, EventSequence<Act>> {
        book(vec![EventSequence::new(
            "s",
            vec![
                EventStep::Await(Act::Walk(2)),
                EventStep::Wait(2),
                set("$open", "true"),
                EventStep::Do(Act::A),
            ],
        )])
    }
}

impl TickSim for Gate {
    type Event = Cue<Act>;

    fn step(&mut self, input: &TickInput) -> Vec<Cue<Act>> {
        let sequences = Self::sequences();
        let mut cues = Vec::new();
        if input.is_pressed(0, ActionId(0)) && self.runner.is_none() {
            self.runner = Some(SequenceRunner::start("s"));
        } else if let Some(runner) = &mut self.runner {
            runner.advance(1);
            if self.walking {
                self.walking = false;
                runner.finish().unwrap();
            }
        }
        if let Some(runner) = &mut self.runner {
            runner.run(&sequences, &mut self.story, &mut cues).unwrap();
        }
        for cue in &cues {
            match cue {
                Cue::Await(Act::Walk(_)) => self.walking = true,
                Cue::Do(Act::A) => self.bells += 1,
                _ => {}
            }
        }
        cues
    }

    fn hash(&self) -> Result<StateHash, HashError> {
        state_hash(self)
    }
}

#[test]
fn a_tick_game_runs_a_sequence_and_replays_to_the_same_hash() {
    let start = TickInput::one(SeatInput::new(vec![ActionId(0)], vec![], vec![]));
    let idle = TickInput::one(SeatInput::new(vec![], vec![], vec![]));
    let inputs: Vec<&TickInput> = [&start].into_iter().chain([&idle; 6]).collect();

    let mut game = Gate::new();
    let mut events = Vec::new();
    let mut hashes = Vec::new();
    for input in &inputs {
        events.push(game.step(input));
        hashes.push(game.hash());
    }
    // Step 0 walks; step 1 the walk is done and the wait starts; steps 2
    // and 3 count it; step 3 opens the gate and rings.
    assert_eq!(events[0], [Cue::Await(Act::Walk(2))]);
    assert!(events[1..3].iter().all(Vec::is_empty));
    assert_eq!(events[3], [Cue::Do(Act::A)]);
    assert_eq!(game.story.get("$open"), Some(&Value::Bool(true)));
    assert_eq!(game.bells, 1);
    assert!(game.runner.as_ref().is_some_and(SequenceRunner::is_done));

    // A replay from a save taken mid-sequence gives the same hashes.
    let mut replay = Gate::new();
    let mut again = Vec::new();
    for (i, input) in inputs.iter().enumerate() {
        if i == 2 {
            let text = ron::to_string(&replay).unwrap();
            replay = ron::from_str(&text).unwrap();
        }
        replay.step(input);
        again.push(replay.hash());
    }
    assert_eq!(again, hashes);
}
