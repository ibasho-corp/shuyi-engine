//! Shuyi Engine, by its front door (ADR-0009 §6). A game depends on this
//! crate alone and turns on the features of the modules it wants, each
//! off by default; `docs/modules.md` lists them by concern, and `shuyi
//! add <module>` turns one on.
//!
//! - [`core`], [`assets`], [`ui`], [`platform`] and [`app`]: the default
//!   engine's crates, `shuyi-core` to `shuyi-app`, under short names
//!   (`app`, the macroquad backend, on every target but WASI, which has no
//!   window, and with its feature, on by default; a game on a device without
//!   `std` turns the default features off);
//! - [`prelude`]: what a game on the short path names, with
//!   [`run_game`](prelude::run_game), and its domains (ADR-0161):
//!   `prelude::grid`, `prelude::text`, `prelude::audio` and
//!   `prelude::test`; the rules' is `core::prelude`;
//! - [`files!`]: a folder of the game's files, embedded in the program
//!   (with `std`);
//! - [`action_set!`]: a game's actions, the engine's six moves and its own,
//!   with their `ActionSet` impl written for them;
//! - [`enabled_modules`]: the [`Module`] of each module turned on, which
//!   the game installs once.
//! - `script` (feature `script`): `shuyi-script`, rules from scripts,
//!   which the game's rules call.
//! - `net` (feature `net`): `shuyi-net`, the transport a game's online
//!   play talks through, and an in-memory network for its tests; with
//!   `app`, `net::connect` links the game to a server over the backend's
//!   WebSocket client.
//! - `procgen` (feature `procgen`): `shuyi-procgen`, maps made from a seed
//!   for grid games: noise in integers, the same on every target.
//! - `ecs` (feature `ecs`): `shuyi-ecs`, an ECS a stage keeps its things
//!   in, beside the default arena: entities, components as plain structs,
//!   queries, resources, change detection, commands and a schedule.
//! - `system-languages` (feature, on by default): the macroquad backend
//!   reads the system's preferred languages on a desktop (`sys-locale`),
//!   so a new player starts in the system's language when the game has
//!   it. Off, a desktop game starts in its source language until the
//!   player picks one; the web reads the browser's either way.
//! - `grid`, `dialogue`, `cinematic` and `bots` (features, on by default):
//!   the default engine's kits (ADR-0173), parts of its crates that some
//!   kinds of game don't use: `ui::grid` and `prelude::grid`,
//!   `ui::dialogue` and the dialogue preview, `ui::cinematic`, and
//!   `core::bots` and `core::threat`. A game that turns the default
//!   features off names the kits it uses.
//!
//! # A whole game
//!
//! A game of one screen that shows a line of its text and quits when the
//! player cancels. Its files, its English, font, keys and palette, are a
//! table of embedded bytes here; a game made with `shuyi new` embeds its
//! `files/` folder with [`files!`] instead.
//!
//! ```no_run
//! use shuyi::prelude::*;
//!
//! type Data = BasicData<UiAction>;
//!
//! /// The game's one screen: a line of its text, until the player cancels.
//! struct Hello;
//!
//! impl Screen<Data> for Hello {
//!     fn name(&self) -> &'static str {
//!         "hello"
//!     }
//!     fn actions(&self) -> Option<Vec<UiAction>> {
//!         Some(vec![UiAction::Cancel])
//!     }
//!     fn update(&mut self, _: &mut Ctx<Data>, input: &FrameInput<UiAction>) -> Transition<Data> {
//!         if input.actions.contains(&UiAction::Cancel) {
//!             Transition::Quit
//!         } else {
//!             Transition::None
//!         }
//!     }
//!     fn draw(&self, ctx: &Ctx<Data>, buf: &mut GlyphBuffer) {
//!         let ink = ctx.palette.engine(EngineColor::Text);
//!         let paper = ctx.palette.engine(EngineColor::Panel);
//!         buf.print(1, 1, ctx.text("title.subtitle"), ink, paper);
//!     }
//! }
//!
//! # const EN: &[u8] = include_bytes!("../../../templates/shuyi-default/base/crates/game/files/en.ron");
//! # const ATLAS_PNG: &[u8] = include_bytes!("../../../templates/shuyi-default/base/crates/game/files/font/atlas.png");
//! # const ATLAS_RON: &[u8] = include_bytes!("../../../templates/shuyi-default/base/crates/game/files/font/atlas.ron");
//! # const KEYMAP: &[u8] = include_bytes!("../../../templates/shuyi-default/base/crates/game/files/keymap.ron");
//! # const PALETTE: &[u8] = include_bytes!("../../../templates/shuyi-default/base/crates/game/files/palette.ron");
//! // The game's files, by path.
//! static FILES: &[(&str, &[u8])] = &[
//!     ("en.ron", EN),
//!     ("font/atlas.png", ATLAS_PNG),
//!     ("font/atlas.ron", ATLAS_RON),
//!     ("keymap.ron", KEYMAP),
//!     ("palette.ron", PALETTE),
//! ];
//!
//! /// The game: who it is, its files and its first screen.
//! fn game() -> BasicGame<UiAction> {
//!     let app = AppInfo::new("Hello", "com.example.hello", "0.1.0");
//!     BasicGame::new(app, Layer::table("files", FILES), |_| Box::new(Hello))
//! }
//!
//! fn main() {
//!     run_game(game());
//! }
//! ```
//!
//! Its test drives the same game headless, through the Harness (a game's
//! tests get it with `shuyi-cli`, or `shuyi-platform`'s `harness`
//! feature):
//!
//! ```
//! use shuyi::prelude::*;
//!
//! # type Data = BasicData<UiAction>;
//! #
//! # /// The game's one screen: a line of its text, until the player cancels.
//! # struct Hello;
//! #
//! # impl Screen<Data> for Hello {
//! #     fn name(&self) -> &'static str {
//! #         "hello"
//! #     }
//! #     fn actions(&self) -> Option<Vec<UiAction>> {
//! #         Some(vec![UiAction::Cancel])
//! #     }
//! #     fn update(&mut self, _: &mut Ctx<Data>, input: &FrameInput<UiAction>) -> Transition<Data> {
//! #         if input.actions.contains(&UiAction::Cancel) {
//! #             Transition::Quit
//! #         } else {
//! #             Transition::None
//! #         }
//! #     }
//! #     fn draw(&self, ctx: &Ctx<Data>, buf: &mut GlyphBuffer) {
//! #         let ink = ctx.palette.engine(EngineColor::Text);
//! #         let paper = ctx.palette.engine(EngineColor::Panel);
//! #         buf.print(1, 1, ctx.text("title.subtitle"), ink, paper);
//! #     }
//! # }
//! #
//! # const EN: &[u8] = include_bytes!("../../../templates/shuyi-default/base/crates/game/files/en.ron");
//! # const ATLAS_PNG: &[u8] = include_bytes!("../../../templates/shuyi-default/base/crates/game/files/font/atlas.png");
//! # const ATLAS_RON: &[u8] = include_bytes!("../../../templates/shuyi-default/base/crates/game/files/font/atlas.ron");
//! # const KEYMAP: &[u8] = include_bytes!("../../../templates/shuyi-default/base/crates/game/files/keymap.ron");
//! # const PALETTE: &[u8] = include_bytes!("../../../templates/shuyi-default/base/crates/game/files/palette.ron");
//! # static FILES: &[(&str, &[u8])] = &[
//! #     ("en.ron", EN),
//! #     ("font/atlas.png", ATLAS_PNG),
//! #     ("font/atlas.ron", ATLAS_RON),
//! #     ("keymap.ron", KEYMAP),
//! #     ("palette.ron", PALETTE),
//! # ];
//! # fn game() -> BasicGame<UiAction> {
//! #     let app = AppInfo::new("Hello", "com.example.hello", "0.1.0");
//! #     BasicGame::new(app, Layer::table("files", FILES), |_| Box::new(Hello))
//! # }
//! let mut h = game().harness();
//! assert_eq!(h.screens(), ["hello"]);
//! h.act(UiAction::Cancel);
//! assert!(h.quit_requested());
//! ```
#![cfg_attr(docsrs, feature(doc_cfg))]
#![cfg_attr(not(feature = "std"), no_std)]

extern crate alloc;

mod action_set_macro;
#[doc(hidden)]
pub use action_set_macro::__action_set;
#[cfg(all(feature = "app", not(target_os = "wasi")))]
pub use shuyi_app as app;
pub use shuyi_assets as assets;
/// Embeds a folder of the game's files in the program: `shuyi-assets`'
/// [`files!`](shuyi_assets::files), which [`Layer::dir`](shuyi_assets::Layer::dir)
/// makes a layer of.
pub use shuyi_assets::files;
pub use shuyi_core as core;
#[cfg(feature = "ecs")]
pub use shuyi_ecs as ecs;
#[cfg(feature = "net")]
pub mod net;
pub use shuyi_platform as platform;
#[cfg(feature = "procgen")]
pub use shuyi_procgen as procgen;
#[cfg(feature = "script")]
pub use shuyi_script as script;
pub use shuyi_ui as ui;

use alloc::boxed::Box;
use alloc::vec::Vec;

use shuyi_ui::GameData;
use shuyi_ui::module::Module;

/// What a game on the short path names (ADR-0036): `shuyi-platform`'s
/// prelude, with its `grid`, `text`, `audio` and `test` domains
/// (ADR-0161), and [`run_game`](shuyi_app::run_game), which runs it from a
/// plain `main`.
///
/// # Example
///
/// One `use` names every type a game on the short path writes: the game,
/// its files, its screens and what they read and answer.
///
/// ```no_run
/// use shuyi::prelude::*;
///
/// type Data = BasicData<UiAction>;
///
/// struct Hello;
///
/// impl Screen<Data> for Hello {
///     fn name(&self) -> &'static str {
///         "hello"
///     }
///     fn update(&mut self, _: &mut Ctx<Data>, _: &FrameInput<UiAction>) -> Transition<Data> {
///         Transition::None
///     }
///     fn draw(&self, _: &Ctx<Data>, _: &mut GlyphBuffer) {}
/// }
///
/// # static FILES: &[(&str, &[u8])] = &[];
/// fn main() {
///     let app = AppInfo::new("Hello", "com.example.hello", "0.1.0");
///     run_game(BasicGame::new(app, Layer::table("files", FILES), |_| Box::new(Hello)));
/// }
/// ```
pub mod prelude {
    pub use crate::action_set;
    #[cfg(all(feature = "app", not(target_os = "wasi")))]
    pub use shuyi_app::run_game;
    pub use shuyi_platform::prelude::*;
}

/// The [`Module`] of each module whose feature is on, made with its
/// defaults, in the catalog's order: empty with no feature on. A game
/// installs them once, with [`Game::with_modules`](shuyi_ui::Game::with_modules)
/// or [`BasicGame::modules`](shuyi_platform::BasicGame::modules), so
/// turning a module on needs no change to its code. A module that needs
/// arguments is not here: the game installs it, as its README says.
pub fn enabled_modules<G: GameData>() -> Vec<Box<dyn Module<G>>> {
    // A module's ticket adds its line here, behind its feature:
    // `#[cfg(feature = "<name>")] modules.push(Box::new(...));`.
    Vec::new()
}

/// The top-down grid guide, `docs/guides/top-down-grid.md`, whose code
/// runs as this crate's doc test. Only `cargo test --doc`
/// builds it.
#[cfg(doctest)]
#[doc = include_str!("../../../docs/guides/top-down-grid.md")]
pub struct TopDownGridGuide;

#[cfg(test)]
mod tests {
    use shuyi_ui::toy::{Toy, game};

    use super::enabled_modules;

    #[test]
    fn every_module_turned_on_installs_beside_the_others() {
        // With every feature on (CI's modules job), the engine's modules
        // have names and states of their own: none is a `ModuleError`.
        let modules = enabled_modules::<Toy>();
        let names: Vec<&str> = modules.iter().map(|m| m.name()).collect();
        let game = game()
            .with_modules(modules)
            .unwrap_or_else(|e| panic!("{e}"));
        let installed: Vec<&str> = game.modules().iter().map(|m| m.name).collect();
        assert_eq!(installed, names);
    }

    #[test]
    fn the_prelude_names_a_clip_its_frame_and_a_sort_key() {
        // Ticket 2877: what the book and the skills teach a screen that
        // draws a clip, by the prelude's path.
        use crate::prelude::{AnimationClip, AnimationSet, SortKey, frame_at};
        let _: fn(&AnimationClip<u16>, u64) -> Option<&u16> = frame_at::<u16>;
        let _: Option<&AnimationSet> = None;
        assert_eq!(SortKey::band(1).z, 1);
    }

    #[test]
    #[cfg(all(feature = "app", not(target_os = "wasi")))]
    fn the_prelude_names_the_short_path_and_run_game() {
        use crate::prelude::{BasicGame, UiAction, run_game};
        let _: fn(BasicGame<UiAction>) = run_game::<UiAction, (), ()>;
    }
}
