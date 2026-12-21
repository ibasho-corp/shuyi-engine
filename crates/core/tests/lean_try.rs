//! A lean try keeps no command (ticket 4050): a try of a million commands
//! allocates what a try of ten does, where a try that keeps them grows a
//! vector of them. It counts this thread's own calls to the heap
//! (`global::thread_reading`): the test harness's thread allocates beside
//! it. A release build doesn't count, and the test then has nothing to read.

use std::collections::BTreeMap;

use shuyi_alloc_count::global;
use shuyi_core::bots::playtest::{Entrant, Measure, Measures, play_try, play_try_lean};
use shuyi_core::bots::{Bot, Report};
use shuyi_core::{Sides, TurnRules};

/// A game of `limit` moves of one command each.
struct Walk {
    at: u32,
    limit: u32,
}

impl TurnRules for Walk {
    type Command = u64;
    type Event = ();
    type Error = ();
    type Outcome = u32;

    fn check(&self, _: &u64) -> Result<(), ()> {
        Ok(())
    }

    fn apply(&mut self, _: &u64) -> Result<Vec<()>, ()> {
        self.at += 1;
        Ok(Vec::new())
    }

    fn legal_commands(&self) -> Vec<u64> {
        vec![0]
    }

    fn outcome(&self) -> Option<u32> {
        (self.at >= self.limit).then_some(self.at)
    }
}

impl Sides for Walk {
    type Side = u8;

    fn side_to_move(&self) -> u8 {
        0
    }

    fn turn(&self) -> u32 {
        self.at + 1
    }
}

struct Nothing;

impl Measure<Walk> for Nothing {
    fn observe(&mut self, _: &Walk, _: &u64, _: &[()]) {}

    fn finish(self: Box<Self>, _: &Report<Walk>, _: &Walk) -> Measures {
        BTreeMap::new()
    }
}

struct Walker;

impl Entrant<u32, Walk> for Walker {
    fn name(&self) -> &'static str {
        "walker"
    }

    fn start(&self, limit: &u32, _: u64) -> Walk {
        Walk {
            at: 0,
            limit: *limit,
        }
    }

    fn bots(&self, _: u64) -> Vec<(u8, Box<dyn Bot<Walk>>)> {
        vec![(0, Box::new(|_: &Walk| 7u64))]
    }

    fn measure(&self) -> Box<dyn Measure<Walk>> {
        Box::new(Nothing)
    }
}

/// The calls to the heap of `play`, if this build counts.
fn allocs(play: impl FnOnce()) -> Option<u32> {
    global::thread_reading()?;
    play();
    global::thread_reading().map(|calls| calls.allocs)
}

#[test]
fn a_lean_try_of_a_million_commands_allocates_no_command_vector() {
    let lean = |limit: u32| {
        allocs(|| {
            let played = play_try_lean(&limit, &Walker, 1, u32::MAX).unwrap();
            assert_eq!(played.commands, limit);
        })
    };
    let (Some(short), Some(long)) = (lean(10), lean(1_000_000)) else {
        return; // a build that doesn't count the heap
    };
    assert_eq!(long, short, "a longer lean try allocated more");
    // The same try that keeps its commands grows a vector of them.
    let kept = allocs(|| {
        let played = play_try(&1_000_000, &Walker, 1, u32::MAX).unwrap();
        assert_eq!(played.commands, 1_000_000);
    })
    .unwrap();
    assert!(kept > long, "{kept} against {long}");
}
