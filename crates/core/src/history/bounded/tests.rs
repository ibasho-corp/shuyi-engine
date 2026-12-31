//! Tests of the bounded history against a plain one of the same commands.

use alloc::string::{String, ToString};
use alloc::sync::Arc;
use alloc::vec;
use core::sync::atomic::{AtomicUsize, Ordering};

use proptest::prelude::*;

use super::*;
use crate::history::History;
use crate::rng::SimRng;

/// A toy game with no end: each command adds to a total and rolls the dice
/// once, so a command replayed twice, left out or out of order shows. Adding
/// 0 is refused.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Dice {
    total: u32,
    last: u8,
    rng: SimRng,
}

impl TurnRules for Dice {
    type Command = u32;
    type Event = u8;
    type Error = ();
    type Outcome = ();

    fn check(&self, add: &u32) -> Result<(), ()> {
        if *add == 0 { Err(()) } else { Ok(()) }
    }

    fn apply(&mut self, add: &u32) -> Result<Vec<u8>, ()> {
        self.check(add)?;
        self.total += add;
        self.last = self.rng.roll_percent();
        Ok(vec![self.last])
    }

    fn legal_commands(&self) -> Vec<u32> {
        vec![1]
    }

    fn outcome(&self) -> Option<()> {
        None
    }
}

/// One game with its plain history, its bounded one, and the live state.
struct Both {
    game: Dice,
    plain: History<Dice>,
    bounded: BoundedHistory<Dice>,
}

impl Both {
    fn new(keep: usize) -> Self {
        let game = Dice {
            total: 0,
            last: 0,
            rng: SimRng::new(7),
        };
        Both {
            plain: History::new(game.clone()),
            bounded: BoundedHistory::new(game.clone(), keep),
            game,
        }
    }

    /// The two after `count` commands: 1, 2, 3 and so on.
    fn played(keep: usize, count: u32) -> Self {
        let mut both = Both::new(keep);
        for add in 1..=count {
            both.push(add);
        }
        both
    }

    /// Applies `add` (a refused one too) and records it in both.
    fn push(&mut self, add: u32) {
        let _ = self.game.apply(&add);
        self.plain.push(add);
        self.bounded.push(add, &self.game);
    }

    /// Rewinds both to `n`, and the live game with them.
    fn rewind(&mut self, n: usize) {
        let there = self.plain.rewind_to(n).unwrap();
        assert_eq!(self.bounded.rewind_to(n).as_ref(), Ok(&there), "point {n}");
        self.game = there;
    }

    /// Where the checkpoint is.
    fn checkpoint(&self) -> Option<usize> {
        self.bounded.checkpoint.as_ref().map(|c| c.point)
    }

    /// Checks the bounded history's rules, and each of its points against
    /// the plain one's.
    fn check(&self) {
        let (oldest, latest) = (self.bounded.oldest(), self.bounded.latest());
        let keep = self.bounded.keep();
        assert_eq!(latest, self.plain.len());
        assert_eq!(self.bounded.commands(), &self.plain.commands()[oldest..]);
        assert!(latest - oldest < 2 * keep, "{oldest} to {latest}");
        let due = (latest - oldest >= keep).then_some(oldest + keep);
        assert_eq!(self.checkpoint(), due);
        for n in 0..oldest {
            assert_eq!(self.bounded.state_at(n), Err(NoSuchPoint(n)));
        }
        for n in oldest..=latest + 2 {
            assert_eq!(self.bounded.state_at(n), Ok(self.plain.state_at(n)), "{n}");
        }
        assert_eq!(self.bounded.replay(), self.plain.replay()[oldest..]);
    }
}

/// The saved text of `history`.
fn saved(history: &BoundedHistory<Dice>) -> String {
    ron::to_string(history).unwrap()
}

/// Why reading `text` is refused.
fn refusal(text: &str) -> String {
    ron::from_str::<BoundedHistory<Dice>>(text)
        .unwrap_err()
        .to_string()
}

#[test]
fn a_new_one_has_its_first_point_only() {
    let mut both = Both::new(3);
    both.check();
    assert_eq!(both.bounded.keep(), 3);
    assert_eq!(both.bounded.rewind_to(0), Err(NoSuchPoint(0)));
    assert_eq!(both.bounded.state_at(0), Ok(both.game));
}

#[test]
fn a_checkpoint_comes_at_keep_commands_and_the_oldest_go_at_twice_as_many() {
    // The commands applied, then the oldest point and the checkpoint.
    let expected = [
        (2, 0, None),
        (3, 0, Some(3)),
        (5, 0, Some(3)),
        (6, 3, Some(6)),
        (8, 3, Some(6)),
        (9, 6, Some(9)),
    ];
    for (count, oldest, checkpoint) in expected {
        let both = Both::played(3, count);
        both.check();
        assert_eq!(both.bounded.oldest(), oldest, "after {count}");
        assert_eq!(both.checkpoint(), checkpoint, "after {count}");
    }
}

#[test]
fn keeping_one_reaches_back_one_command() {
    let mut both = Both::played(1, 4);
    both.check();
    assert_eq!((both.bounded.oldest(), both.bounded.latest()), (3, 4));
    both.rewind(3);
    both.check();
    assert_eq!(both.bounded.commands(), &[] as &[u32]);
}

#[test]
fn keeping_none_counts_as_one() {
    let both = Both::played(0, 4);
    assert_eq!(both.bounded, Both::played(1, 4).bounded);
    assert_eq!(both.bounded.keep(), 1);
}

#[test]
fn a_rewind_keeps_a_checkpoint_it_doesnt_pass() {
    // Points 3 to 8, the checkpoint at 6.
    for (n, checkpoint) in [(7, Some(6)), (6, Some(6)), (5, None), (3, None)] {
        let mut both = Both::played(3, 8);
        both.rewind(n);
        both.check();
        assert_eq!(both.bounded.latest(), n);
        assert_eq!(both.checkpoint(), checkpoint, "rewound to {n}");
        for add in 1..=7 {
            both.push(add);
            both.check();
        }
    }
}

#[test]
fn a_rewind_out_of_reach_is_refused_and_changes_nothing() {
    let mut both = Both::played(3, 8);
    for n in [0, 2, 8, 9] {
        assert_eq!(both.bounded.rewind_to(n), Err(NoSuchPoint(n)));
        both.check();
    }
}

/// A game that counts the commands applied to it and to every clone of it.
#[derive(Debug, Clone)]
struct Counted(Arc<AtomicUsize>);

impl TurnRules for Counted {
    type Command = ();
    type Event = ();
    type Error = ();
    type Outcome = ();

    fn check(&self, (): &()) -> Result<(), ()> {
        Ok(())
    }

    fn apply(&mut self, (): &()) -> Result<Vec<()>, ()> {
        self.0.fetch_add(1, Ordering::Relaxed);
        Ok(Vec::new())
    }

    fn legal_commands(&self) -> Vec<()> {
        vec![()]
    }

    fn outcome(&self) -> Option<()> {
        None
    }
}

#[test]
fn a_push_never_applies_a_command() {
    let applied = Arc::new(AtomicUsize::new(0));
    let game = Counted(applied.clone());
    let mut history = BoundedHistory::new(game.clone(), 100);
    for _ in 0..10_000 {
        history.push((), &game);
        assert!(history.commands().len() < 200);
    }
    assert_eq!(applied.load(Ordering::Relaxed), 0);
    assert_eq!((history.oldest(), history.latest()), (9_900, 10_000));
    // The fixture does count: a point past the checkpoint is replayed from
    // it, and one before it from the oldest.
    history.push((), &game);
    history.state_at(10_001).unwrap();
    assert_eq!(applied.load(Ordering::Relaxed), 1);
    history.state_at(9_902).unwrap();
    assert_eq!(applied.load(Ordering::Relaxed), 3);
}

#[test]
fn it_is_saved_whole() {
    let text = saved(&Both::played(2, 5).bounded);
    assert!(
        text.starts_with("(keep:2,start:(point:2,state:(total:3,"),
        "{text}"
    );
    assert!(
        text.contains(",commands:[3,4,5],checkpoint:Some((point:4,state:(total:10,"),
        "{text}"
    );
}

#[test]
fn a_saved_form_that_breaks_the_rules_is_refused() {
    // Points 3 to 7: four commands, the checkpoint at 6.
    let good = saved(&Both::played(3, 7).bounded);
    let change = |from: &str, to: &str| {
        assert_eq!(good.matches(from).count(), 1, "{from} in {good}");
        refusal(&good.replace(from, to))
    };
    let twice = "fewer than twice";
    let checkpoint = "checkpoint is missing or at the wrong point";
    let cases = [
        (change("keep:3", "keep:0"), "at least 1"),
        // Four commands are twice 2, and past twice 1.
        (change("keep:3", "keep:2"), twice),
        (change("keep:3", "keep:1"), twice),
        // Four commands are fewer than 5: no checkpoint is due.
        (change("keep:3", "keep:5"), checkpoint),
        (change("[4,5,6,7]", "[4,5]"), checkpoint),
        (change("point:6", "point:5"), checkpoint),
        (change("point:6", "point:7"), checkpoint),
        (
            change("point:3", &alloc::format!("point:{}", usize::MAX - 3)),
            "past the largest number",
        ),
    ];
    for (refused, why) in cases {
        assert!(refused.contains(why), "{refused}: {why}");
    }
    let cut = good.split(",checkpoint:").next().unwrap();
    let missing = refusal(&alloc::format!("{cut},checkpoint:None)"));
    assert!(missing.contains(checkpoint), "{missing}");
}

/// What a game does to its history.
#[derive(Debug, Clone)]
enum Op {
    /// Applies and records a command.
    Push(u32),
    /// Goes back this far through the points it can reach, in percent.
    Rewind(usize),
    /// Saves it and reads it back.
    Reload,
}

fn op() -> impl Strategy<Value = Op> {
    prop_oneof![
        8 => (0u32..4).prop_map(Op::Push),
        1 => (0usize..100).prop_map(Op::Rewind),
        1 => Just(Op::Reload),
    ]
}

proptest! {
    /// Each rule and each point holds after every push, rewind and reload,
    /// in any order.
    #[test]
    fn it_gives_what_a_plain_history_gives(
        keep in 1usize..8,
        ops in prop::collection::vec(op(), 0..60),
    ) {
        let mut both = Both::new(keep);
        for op in ops {
            match op {
                Op::Push(add) => both.push(add),
                Op::Rewind(percent) => {
                    let held = both.bounded.commands().len();
                    if held > 0 {
                        both.rewind(both.bounded.oldest() + held * percent / 100);
                    }
                }
                Op::Reload => {
                    let read = ron::from_str(&saved(&both.bounded)).unwrap();
                    prop_assert_eq!(&both.bounded, &read);
                    both.bounded = read;
                }
            }
            both.check();
        }
    }
}
