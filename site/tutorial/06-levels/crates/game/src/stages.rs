//! The game's one stage: the puzzle. The title ([`crate::title`]) starts
//! it, and its part of the game's data is [`Own`].

use shuyi::assets::lighting::Lighting;
use shuyi::prelude::*;
// ANCHOR: uses
use shuyi::ui::screens::levels::LevelSelect;
// ANCHOR_END: uses

use crate::Data;
use crate::board::Board;
use crate::level::{self, Level};

/// The stages' ids, in order.
pub fn names() -> &'static [&'static str] {
    &["board"]
}

// ANCHOR: own
/// The game's own part of its data.
#[derive(Debug)]
pub struct Own {
    /// Every level, in the order they are played.
    pub levels: Vec<Level>,
    /// The lights a level may be in: none, so the default, which changes
    /// nothing.
    pub lights: Lighting,
}

/// Reads the game's own part from its files.
pub fn own(bundle: &Bundle) -> Result<Own, Vec<ContentError>> {
    Ok(Own {
        levels: level::read_all(bundle)?,
        lights: Lighting::default(),
    })
}
// ANCHOR_END: own

// ANCHOR: levels
/// The engine's level select: as many levels as the list has, each played
/// on a board.
pub fn levels() -> LevelSelect<Data> {
    LevelSelect::new(
        |ctx| ctx.game.own.levels.len(),
        |ctx, n| Box::new(Board::new(ctx, n)),
    )
}
// ANCHOR_END: levels

// ANCHOR: first
/// What the title starts: the level select.
pub fn first(_: &mut Ctx<Data>) -> Option<Box<dyn Screen<Data>>> {
    Some(Box::new(levels()))
}
// ANCHOR_END: first

// ANCHOR: screens
/// Every screen the game can show past the title, for the check that its
/// controls fit each target.
pub fn screens(ctx: &mut Ctx<Data>) -> Vec<Box<dyn Screen<Data>>> {
    vec![Box::new(levels()), Box::new(Board::new(ctx, 0))]
}
// ANCHOR_END: screens

/// The game's tools: the engine's, for a game on the short path.
#[cfg(feature = "tools")]
pub fn tools() -> shuyi_cli::BasicTools<crate::action::Action, Own> {
    shuyi_cli::BasicTools::new(crate::game())
}
