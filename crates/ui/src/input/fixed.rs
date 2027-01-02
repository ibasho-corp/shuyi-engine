//! The keys no player can rebind (ADR-0036, and rule 5 of the
//! `shuyi-input` skill's *The rules*): plain `Escape` backs out of the Key bindings screen's
//! "Press a key…" and plain `Delete` empties a slot there, so neither can
//! be bound ([`Chord::is_reserved`]); and a text box's own `Enter`,
//! `Backspace` and `Escape`, and the keys that move its caret. Which action a fixed key also triggers in
//! play is the game's data ([`ActionSet::fixed_keys`]).
//!
//! Generic over the game's actions.
//!
//! [`ActionSet::fixed_keys`]: shuyi_assets::keymap::ActionSet::fixed_keys

use crate::prelude::*;
use shuyi_assets::keymap::{Chord, Key};

/// The chord that backs out of the Key bindings screen's "Press a key…"
/// without changing anything.
const CAPTURE_ABORT: Chord = Chord::plain(Key::Escape);

/// The chord that empties the highlighted slot on the Key bindings screen.
const CLEAR_SLOT: Chord = Chord::plain(Key::Delete);

/// Whether `chord` backs out of the Key bindings screen's "Press a key…"
/// without changing anything. The screen asks this
/// rather than naming the key (the `keyboard-input` skill).
pub fn is_capture_abort(chord: Chord) -> bool {
    chord == CAPTURE_ABORT
}

/// Whether `chord` empties the highlighted slot on the Key bindings screen.
pub fn is_clear_slot(chord: Chord) -> bool {
    chord == CLEAR_SLOT
}

/// The name of the [`is_capture_abort`] key, for help text.
pub fn capture_abort_key_name() -> String {
    CAPTURE_ABORT.to_string()
}

/// The name of the [`is_clear_slot`] key, for help text.
pub fn clear_slot_key_name() -> String {
    CLEAR_SLOT.to_string()
}

/// A text box's own keys (the lead's name, 0801): fixed like `Escape` for
/// Cancel, since while a player types, every letter key is a letter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextKey {
    /// `Enter`: keep the text.
    Done,
    /// `Backspace`: delete the last character.
    Delete,
    /// `Escape`: close the box, text unchanged.
    Cancel,
}

/// The text-box key `chord` is, if any (Shift or not).
pub fn text_key(chord: Chord) -> Option<TextKey> {
    match chord.key {
        Key::Enter => Some(TextKey::Done),
        Key::Backspace => Some(TextKey::Delete),
        Key::Escape => Some(TextKey::Cancel),
        _ => None,
    }
}

/// What a text box's caret keys do, and the edits a system's own shortcuts
/// ask for. Fixed like [`TextKey`]; each that moves the caret selects what
/// it passes over when `select` is set.
///
/// Kind 6 of ADR-0039: more edits may come, so a `match` on it has a `_` arm.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum EditKey {
    /// A character to the left; with a selection it lets go of, to its start.
    Left {
        /// Whether what it passes over is selected.
        select: bool,
    },
    /// A character to the right; with a selection it lets go of, to its end.
    Right {
        /// Whether what it passes over is selected.
        select: bool,
    },
    /// To the start of the text.
    Home {
        /// Whether what it passes over is selected.
        select: bool,
    },
    /// To the end of the text.
    End {
        /// Whether what it passes over is selected.
        select: bool,
    },
    /// To the start of the word the caret is in or after.
    WordLeft {
        /// Whether what it passes over is selected.
        select: bool,
    },
    /// To the end of the word the caret is in or before.
    WordRight {
        /// Whether what it passes over is selected.
        select: bool,
    },
    /// Deletes the character after the caret, or the selection.
    DeleteForward,
    /// Deletes back to the start of the word, or the selection.
    DeleteWordBack,
    /// Selects the whole text.
    SelectAll,
    /// Takes the last step back.
    Undo,
    /// Does again the last step taken back.
    Redo,
}

/// The edit the key `chord` is in a text box, if any: the left and right
/// arrows, `Home` and `End`, selecting with Shift, and `Delete`, Shift or
/// not. No chord gives the other edits: a [`Chord`] has no Ctrl.
pub fn edit_key(chord: Chord) -> Option<EditKey> {
    let select = chord.shift;
    match chord.key {
        Key::Left => Some(EditKey::Left { select }),
        Key::Right => Some(EditKey::Right { select }),
        Key::Home => Some(EditKey::Home { select }),
        Key::End => Some(EditKey::End { select }),
        Key::Delete => Some(EditKey::DeleteForward),
        _ => None,
    }
}

/// The names of the text-box keys, for its help line: done, delete and
/// cancel.
pub fn text_key_names() -> [String; 3] {
    [Key::Enter, Key::Backspace, Key::Escape].map(|key| Chord::plain(key).to_string())
}
