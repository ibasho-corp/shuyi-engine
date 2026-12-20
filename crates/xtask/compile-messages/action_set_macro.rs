//~ `repaet` is no flag of an action in `action_set!`
//~ write `repeat` (it repeats while held), `optional` (the player may leave it with no key), `optional repeat` (both, in that order), or nothing
//! A game's actions written with `action_set!`, one flag misspelled
//! (ticket 4124).

shuyi::action_set! {
    /// Everything a player can ask for.
    pub enum Action: UiAction + {
        /// Take back the last move.
        Undo: repaet,
    }
}

fn main() {
    let _ = Action::Undo;
}
