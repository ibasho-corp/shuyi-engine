//! The fixture stage `fixture-b`: one screen, blank. Cancel goes back to the title.

use std::any::Any;

use shuyi::prelude::*;

use crate::Data;
use crate::stages::Action;

/// The stage's part of the game's data: none.
pub type Own = ();

/// Reads the stage's part: there is none to read.
pub fn own(_: &Bundle) -> Result<Own, Vec<ContentError>> {
    Ok(())
}

/// The stage, as the flow starts it.
pub fn first(_: &mut Ctx<Data>) -> Box<dyn Screen<Data>> {
    Box::new(Fixture)
}

/// Every screen the stage can show.
pub fn screens(ctx: &mut Ctx<Data>) -> Vec<Box<dyn Screen<Data>>> {
    vec![first(ctx)]
}

/// The stage's record of its play for a crash report: none.
pub fn crash_record(_: &Game<Data>) -> Option<String> {
    None
}

/// The stage's tools: the engine's.
#[cfg(feature = "tools")]
pub type Tools = shuyi_cli::BasicTools<Action, crate::stages::Own>;

/// The tools of `game`, the stage adding nothing to them.
#[cfg(feature = "tools")]
pub fn tools(game: BasicGame<Action, crate::stages::Own>) -> Tools {
    Tools::new(game)
}

/// The stage's one screen.
#[derive(Debug, Clone, Copy, Default)]
pub struct Fixture;

impl Screen<Data> for Fixture {
    // check-text: not player text, the screen's id
    fn name(&self) -> &'static str {
        "fixture_b"
    }

    fn actions(&self) -> Option<Vec<Action>> {
        Some(vec![Action::Cancel])
    }

    fn update(&mut self, _: &mut Ctx<Data>, input: &FrameInput<Action>) -> Transition<Data> {
        if input.actions.contains(&Action::Cancel) {
            return Transition::Pop;
        }
        Transition::None
    }

    fn draw(&self, ctx: &Ctx<Data>, buf: &mut GlyphBuffer) {
        let bg = ctx.palette.engine(EngineColor::Background);
        buf.fill_rect(buf.bounds(), Cell::new(' ', bg, bg));
    }

    fn as_any(&self) -> Option<&dyn Any> {
        Some(self)
    }

    fn as_any_mut(&mut self) -> Option<&mut dyn Any> {
        Some(self)
    }
}
