//! A bounded history in a binary form that doesn't describe itself: core
//! has no such format, so its round trip is tested here.

use serde::{Deserialize, Serialize};
use shuyi_core::{BoundedHistory, TurnRules};

/// A game whose one command adds to a number.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Sum(u32);

impl TurnRules for Sum {
    type Command = u32;
    type Event = ();
    type Error = ();
    type Outcome = ();

    fn check(&self, _: &u32) -> Result<(), ()> {
        Ok(())
    }

    fn apply(&mut self, add: &u32) -> Result<Vec<()>, ()> {
        self.0 += add;
        Ok(Vec::new())
    }

    fn legal_commands(&self) -> Vec<u32> {
        vec![1]
    }

    fn outcome(&self) -> Option<()> {
        None
    }
}

#[test]
fn a_bounded_history_survives_a_binary_form() {
    let mut game = Sum(0);
    let mut history = BoundedHistory::new(game.clone(), 3);
    // With no checkpoint, with one, and after commands were dropped.
    for add in 0..8 {
        let bytes = postcard::to_allocvec(&history).unwrap();
        let back: BoundedHistory<Sum> = postcard::from_bytes(&bytes).unwrap();
        assert_eq!(back, history);
        game.apply(&add).unwrap();
        history.push(add, &game);
    }
    assert_eq!(history.oldest(), 3);
}
