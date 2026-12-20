//~ `repeat optional` is no flag of an action in `action_set!`
//~ `optional repeat` (both, in that order)
//! A game's actions written with `action_set!`, an action's two flags in
//! the other order: one spelling only (ADR-0246).

shuyi::action_set! {
    /// Everything a player can ask for.
    pub enum Action: UiAction + {
        /// Step to the next unit, again and again while held.
        NextUnit: repeat optional,
    }
}

fn main() {
    let _ = Action::NextUnit;
}
