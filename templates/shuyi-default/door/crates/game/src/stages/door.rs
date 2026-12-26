//! The door: the game's actions, the engine's six moves and `Travel`,
//! which takes a move between two stages that no part of the template
//! declares ([`super::door`]). `shuyi new` wrote it because this game's
//! flow has such a move; its README lists them. `files/keymap.ron` binds
//! `Travel` like every other action, and the player rebinds it.
//!
//! The menus take the six moves for their own
//! ([`ActionSet::ui`](shuyi::prelude::ActionSet::ui)); `Travel` is no
//! menu's. `shuyi::action_set!` writes the enum and its `ActionSet` impl.

#[cfg(test)]
use shuyi::prelude::{ActionSet, UiAction};

shuyi::action_set! {
    /// Everything a player of the game can ask for.
    pub enum Action: UiAction + {
        /// Go through the door to the next stage.
        Travel,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_action_has_its_own_name_and_the_six_moves_are_the_menus() {
        for &action in Action::ALL {
            assert_eq!(Action::from_name(action.name()), Some(action));
        }
        for &ui in UiAction::ALL {
            assert_eq!(Action::for_ui(ui).and_then(Action::ui), Some(ui));
        }
        assert_eq!(Action::Travel.ui(), None);
        assert!(!Action::Travel.is_repeatable());
    }
}
