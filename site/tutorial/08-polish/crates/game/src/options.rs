//! The options: the engine's screen, with the rows the game wants, and the
//! engine's Key bindings screen, where the player rebinds every action.

// ANCHOR: uses
use shuyi::prelude::*;
use shuyi::ui::screens::key_bindings::KeyBindingsScreen;
use shuyi::ui::screens::options::{self, OptionRow, RowAction, RowValue};

use crate::Data;
// ANCHOR_END: uses

// ANCHOR: rows
/// The options' rows: the frame rate, the keys, and Restore defaults.
pub fn option_rows(_: &Ctx<Data>) -> Vec<OptionRow<Data>> {
    vec![
        OptionRow::frame_cap(),
        OptionRow::new(
            "options.row.key_bindings",
            RowValue::action(
                |_| None,
                |ctx| RowAction::Open(Box::new(KeyBindingsScreen::all(ctx))),
                |_| options::HELP_OPEN,
            ),
        )
        .starting_group(),
        OptionRow::restore_defaults().starting_group(),
    ]
}
// ANCHOR_END: rows
