//~ `Stage` doesn't say whose move it is
//~ write `impl Sides for Stage`
//~ `side_to_move` and `turn`
//~ https://shuyi.dev/learn/book/rules-as-commands/
//! A game's code with its rules, their `impl Sides` missing (ticket 2510).

use shuyi::core::TurnRules;

/// The game's state.
#[derive(Debug, Clone)]
struct Stage {
    turn: u32,
}

impl TurnRules for Stage {
    type Command = u8;
    type Event = u8;
    type Error = String;
    type Outcome = ();

    fn check(&self, _command: &u8) -> Result<(), String> {
        Ok(())
    }

    fn apply(&mut self, command: &u8) -> Result<Vec<u8>, String> {
        self.turn += 1;
        Ok(vec![*command])
    }

    fn legal_commands(&self) -> Vec<u8> {
        vec![0]
    }

    fn outcome(&self) -> Option<()> {
        None
    }
}

fn main() {
    let mut stage = Stage { turn: 0 };
    let _ = shuyi::core::play(&mut stage, &mut [], 10);
}
