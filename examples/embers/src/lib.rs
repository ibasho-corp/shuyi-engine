//! **Embers**: Shuyi Engine's idle game, on the short path. Matches make
//! embers, campfires make matches, kilns make campfires and furnaces make
//! kilns; banking the fire starts it again, hotter by its coals. It burns
//! on while the player is away.
//!
//! Its rules ([`rules::Hearth`]) are a turn game's: a second's wait is a
//! command, as a purchase is, so a record of the commands plays back to the
//! same fire. They count in `BigNum`s, past what an `i64` holds. The fire
//! ([`screens::Fire`]) moves the time with the engine's `TimedTurns`, keeps
//! the save, and shows a menu. [`game`] says all the engine needs to know,
//! with who the game is ([`app_info`]): `src/main.rs` runs it, and
//! `examples/tools.rs` hands it to the engine's tools (`embers::tools`,
//! with the `tools` feature).

pub mod app_info;
pub mod rules;
pub mod screens;
#[cfg(feature = "tools")]
pub mod tools;

use shuyi::prelude::*;

/// The game's files, embedded.
// check-text: not player text, a folder
static FILES: Embedded = shuyi::files!("$CARGO_MANIFEST_DIR/files");

/// The game's console: 50 × 15 cells of 8 × 16 pixels, 400 × 240.
pub const CONSOLE: ConsoleSpec = ConsoleSpec::text(50, 15);

/// The game's data and state, which its screens share: the engine's, read
/// from `files/`.
pub type Data = BasicData<UiAction>;

/// The game: who it is ([`app_info::APP`]), its files, its console, its
/// title first, and every screen it can show. Without focus it burns on.
pub fn game() -> BasicGame<UiAction> {
    // check-text: not player text, a folder
    BasicGame::new(app_info::APP, Layer::dir("files", FILES), |_| {
        Box::new(screens::Title)
    })
    .console(CONSOLE)
    .screens(screens::every)
    .modules(|_| shuyi::enabled_modules())
}
