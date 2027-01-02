//! **Trails**: Shuyi Engine's light-trail arena, on the short path. Eight
//! riders on a grid, each leaving a solid trail behind it; a rider that
//! meets a wall, a trail or another head crashes, and the last one riding
//! wins the round. One player against seven bots, round after round.
//!
//! Its rules ([`rules`]) come in two speeds: a [`rules::Round`] moves every
//! rider one cell a step, as a server's room will step it 15 times a
//! second, and [`rules::Offline`] is a `TickSim` the engine's `TickDriver`
//! steps 60 times a second, which latches the player's turns, fills the
//! other seats with the bots ([`bots::bot_input`]) and steps its round
//! every few steps. A title, the arena ([`screens::Stage`]) with the line
//! of wins over it, the engine's pause menu, and the end of each round
//! shown over the arena until the next begins on its own.
//!
//! Its files are in `files/`, embedded: the engine's (the text, the keys,
//! the palette, the font, the sounds and the tile's picture) and its own
//! part ([`Own`]): the arena and the game's numbers. Who the game is, as
//! its `shuyi.ron` says, is [`app_info`]; with the `tools` feature, `tools`
//! hands it to the engine's tools.
//!
//! Online, with the feature `room`, `room::Trails` is the same rules as a
//! room of eight seats (ADR-0155), bots in the empty ones; with `server`,
//! the binary `trails-server` serves its rooms over WebSocket; and with
//! `online`, the title's "Play online" rides in one (`online`).

pub mod app_info;
pub mod bots;
#[cfg(feature = "online")]
pub mod online;
#[cfg(feature = "room")]
pub mod room;
pub mod rules;
pub mod screens;
#[cfg(feature = "tools")]
pub mod tools;

use std::sync::OnceLock;

use shuyi::assets::format::Formats;
use shuyi::assets::ron::Ron;
use shuyi::core::prelude::{Made, TerrainId};
use shuyi::prelude::grid::MapText;
use shuyi::prelude::*;

use rules::{Arena, ArenaMap, Feature, Offline, Tuning};

/// The game's files, embedded.
// check-text: not player text, a folder
static FILES: Embedded = shuyi::files!("$CARGO_MANIFEST_DIR/files");

/// The arena, in the game's files.
// check-text: not player text, a file name
pub const ARENA: &str = "arena.map";
/// The game's numbers, in the game's files.
// check-text: not player text, a file name
pub const TUNING: &str = "tuning.ron";
/// The white tile every cell of the arena is painted from, in the game's
/// files.
// check-text: not player text, a file name
pub const TILE: &str = "tile.png";

/// The game's console: 50 × 15 cells of 8 × 16 pixels, 400 × 240, which
/// the Playdate's screen fits at scale 1. The arena is painted over it in
/// pictures of 6 × 6 pixels ([`screens::ARENA_PX`]).
pub const CONSOLE: ConsoleSpec = ConsoleSpec::text(50, 15);

/// The game's own part of its data: the arena, its numbers and the next
/// game's seed.
#[derive(Debug)]
pub struct Own {
    /// The arena.
    pub arena: Arena,
    /// The game's numbers.
    pub tuning: Tuning,
    /// The seed of the next game's luck.
    pub seed: u64,
    /// Online play: the room's game, and how this machine reaches a server.
    #[cfg(feature = "online")]
    pub online: online::Online,
}

impl Own {
    /// The seed of a new game's luck: each game the next one.
    pub fn next_seed(&mut self) -> u64 {
        let seed = self.seed;
        self.seed = self.seed.wrapping_add(1);
        seed
    }

    /// A new game for `players` players against bots, its luck from the
    /// next seed.
    pub fn next_game(&mut self, players: u8) -> (u64, Offline) {
        let seed = self.next_seed();
        // `own` checked the tuning, so this makes a game.
        let offline = Offline::new(&self.arena, &self.tuning, seed, players)
            .unwrap_or_else(|e| panic!("{TUNING}: {e}"));
        (seed, offline)
    }
}

/// The game's own part, read from its files: an arena the rules can ride,
/// numbers that make a game, and the tile's picture. The first game's seed
/// is 1.
pub fn own(bundle: &Bundle) -> Result<Own, Vec<ContentError>> {
    let mut formats = Formats::standard();
    // The standard registry has neither kind: none is refused.
    let _ = formats.register(MapText::<TerrainId, Feature>::new(
        rules::FORMAT,
        rules::terrain_named,
    ));
    let _ = formats.register(Ron::<Tuning>::new());
    // Both files' errors at once, when either is wrong.
    let (map, tuning) = formats.load_all::<(ArenaMap, Tuning)>(bundle, [ARENA, TUNING])?;
    let mut errors = Vec::new();
    let arena = Arena::new(&map).map_err(|e| errors.push(ContentError::new(ARENA, e)));
    if let Err(e) = tuning.check() {
        errors.push(ContentError::new(TUNING, e));
    }
    if !bundle.has(TILE) {
        // check-text: not player text, an error in the game's files for its author
        errors.push(ContentError::new(
            TILE,
            "missing: the arena's cells are painted from it",
        ));
    }
    #[cfg(feature = "online")]
    let online = online::Online::load(bundle, &mut errors);
    match arena {
        Ok(arena) if errors.is_empty() => Ok(Own {
            arena,
            tuning,
            seed: 1,
            #[cfg(feature = "online")]
            online,
        }),
        _ => Err(errors),
    }
}

/// The game's data and state, which its screens share: the engine's, read
/// from `files/`, with the moves of `files/keymap.ron` as its actions, and
/// its own part.
pub type Data = BasicData<UiAction, Own>;

/// What reads the game's own part from its files ([`own`]).
pub type OwnPart = fn(&Bundle) -> Result<Own, Vec<ContentError>>;

/// The game: who it is ([`app_info::APP`]), its files and its part of them,
/// its console, its title first, and every screen it can show. Without
/// focus a game waits in the engine's pause menu, opened over the arena;
/// nothing else stops ([`Background`]), as a server's room rides on.
pub fn game() -> BasicGame<UiAction, Own> {
    game_of(own)
}

/// The game with its own part read by `own`: [`own`], or one that says how
/// this machine plays online (`online::launch::own`, the window's).
pub fn game_of(own: OwnPart) -> BasicGame<UiAction, Own> {
    // check-text: not player text, a folder
    BasicGame::with_own(app_info::APP, Layer::dir("files", FILES), own, |_| {
        Box::new(screens::Title::new())
    })
    .console(CONSOLE)
    .screens(screens::every)
    .modules(|_| shuyi::enabled_modules())
    .background(Background::KEEP_RUNNING)
    // check-text: not player text, the screen's id
    .pause_on_focus_lost("arena")
}

/// What made this build, for its records: the game's id and version and
/// the fingerprint of the files it ships, computed once. A record keeps it,
/// and `replay` refuses one another build made.
pub fn made() -> Made {
    static MADE: OnceLock<Made> = OnceLock::new();
    MADE.get_or_init(|| game().made()).clone()
}
