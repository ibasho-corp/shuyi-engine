//! The game's stages, in order: the title's Confirm starts the first. The
//! intro ([`intro`]) is the game's one stage, the cinematic of
//! `files/intro.ron`, and its part of the game's data is [`Own`].

pub mod intro;

use shuyi::prelude::text::StyledText;
use shuyi::prelude::*;

/// The game's actions: the engine's six moves.
pub use shuyi::prelude::UiAction as Action;

use crate::Data;

/// The stages' ids, in order.
pub fn names() -> &'static [&'static str] {
    &["intro"]
}

/// The stages' own part of the game's data.
pub type Own = intro::Own;

/// Reads the stages' own part from the game's files.
pub fn own(bundle: &Bundle) -> Result<Own, Vec<ContentError>> {
    intro::own(bundle)
}

/// The title's line that says how to play.
pub fn play(ctx: &Ctx<Data>) -> Option<StyledText> {
    Some(ctx.text_styled("title.play", &[]))
}

/// The screen the title starts: the stage's first.
pub fn start(ctx: &mut Ctx<Data>) -> Option<Box<dyn Screen<Data>>> {
    Some(intro::first(ctx))
}

/// Every screen the stages can show, for the check that the game's
/// controls fit each target.
pub fn screens(ctx: &mut Ctx<Data>) -> Vec<Box<dyn Screen<Data>>> {
    intro::screens(ctx)
}

/// The game's record of its play for a crash report: none, as a
/// cinematic has no rules to replay.
pub fn crash_record() -> Option<shuyi::platform::CrashRecord<Data>> {
    None
}

/// The game's tools: the engine's, for a game on the short path, with
/// `import` and `patch` reading the cinematic's file.
#[cfg(feature = "tools")]
pub fn tools() -> shuyi_cli::prelude::BasicTools<Action, Own> {
    use shuyi::assets::cinematic::{CinematicFile, CinematicRon};

    shuyi_cli::prelude::BasicTools::new(crate::game()).with_importers(|mut importers| {
        // The registry has no other cinematic format to clash with.
        let _ = importers
            .formats
            .register(CinematicRon::<intro::Shot>::new());
        importers.kind::<CinematicFile<intro::Shot>>(|c| format!("{} shot(s)", c.shots.len()))
    })
}
