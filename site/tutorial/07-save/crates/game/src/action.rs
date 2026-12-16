//! What a player can ask for: `UiAction`'s six moves and Undo, every one
//! rebindable, their default keys and buttons in `files/keymap.ron`.

// ANCHOR: action
shuyi::action_set! {
    /// Everything a player can ask for.
    pub enum Action: UiAction + {
        /// Take back the last move.
        Undo: repeat,
    }
}
// ANCHOR_END: action
