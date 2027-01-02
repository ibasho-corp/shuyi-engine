//! Shuyi Engine's UI, independent of any window or platform.
//! So far:
//!
//! - the [`frame`] every screen draws into (a console of glyph cells the
//!   game sizes, pictures, a backdrop, colors by name, the text form the
//!   snapshot tests read and the one-bit renderer);
//! - [`input`]: a game's actions from keys and controller buttons through
//!   a keymap, held keys and repeat, the player's saved bindings and the
//!   names of keys in help text;
//! - [`basic`]: [`BasicData`], a ready-made [`GameData`] read from the
//!   files every game on the short path has;
//! - [`screen`]s on a stack, the context they share ([`ctx`]: [`Ctx`],
//!   with the game's part in it, [`GameData`]) and the frame loop
//!   ([`game`]: [`Game`]), a stage's rules run in fixed steps
//!   ([`tick`]: `TickDriver`), a turn game's time moved by itself
//!   ([`timed_turns`]: [`TimedTurns`]) and the time a frame has for long
//!   work ([`work`]), with the player's [`settings`] and
//!   [`profiles`], [`storage`], [`saves`] in slots, [`audio`] requests
//!   and the music, and
//!   [`text`] placeholders;
//! - the [`frame_cap`]: the most frames a second the platform shows, the
//!   game's default and the player's setting, asked for and confirmed by
//!   the platform's report;
//! - a [`module`] from outside the default engine joining a running
//!   [`Game`]: its hooks and its state on the [`Ctx`];
//! - a `toy` game to try things on (the `toy` feature); the test Harness
//!   that drives a game without a window is `shuyi_platform::harness`;
//! - the [`system_keyboard`] a text box may ask the platform for;
//! - the [`platform_facts`]: where the game runs, which screens read
//!   instead of a `cfg!` ([`Ctx::platform`]);
//! - [`player_files`]: a file the game hands the player, one it asks them
//!   for, and a folder of its own it opens ([`Ctx::offer_file`]);
//! - the engine's [`log`]: lines with a level, a category and a frame,
//!   given through [`Ctx::log`];
//! - the player's [`message_log`]: what happened, in the player's
//!   language, repeats folded;
//! - [`perf`]: frame times and the spans a game marks
//!   ([`Ctx::span`]), as data, in debug builds;
//! - the float methods `core` lacks, for the `no_std` build ([`float`]);
//! - [`ease`]: `shuyi_core`'s integer ease curves for a skin that works in
//!   floats.
//!
//! - [`floating`] text: a number or a word that rises and fades;
//! - [`widgets`] screens are built from (that module lists them);
//! - a [`layout`] of rows and columns that places them, in whole cells or
//!   pixels, and the [`focus`] that moves between them by where they sit;
//! - [`screens`] any game can use, with the game's rows (that module
//!   lists them);
//! - one-time [`tips`] and which have been shown;
//! - the developer's [`debug`] screens;
//! - a [`hurry`] clock for something timed the player can hurry by
//!   holding a key and finish with a press.
//!
//! **The default engine's kits** (ADR-0173), each behind a feature of
//! the same name, on by default: a game that doesn't use one turns the
//! default features off and names the others.
//!
#![cfg_attr(
    feature = "dialogue",
    doc = "- [`dialogue`]: a `.dlg` scene played one text box at a time;"
)]
#![cfg_attr(
    feature = "cinematic",
    doc = "- [`cinematic`]s: a timeline of a game's shots, each frame drawn from
  the time alone;"
)]
#![cfg_attr(
    feature = "grid",
    doc = "- the tactics kit's [`grid`] map: a scene of the visible tiles generic
  over the game's units, the glyph and sprite skins that paint it (the
  game's units by its own painter), the tile camera, the virtual
  cursor, a path that follows it and how long a walk is shown."
)]
#![cfg_attr(docsrs, feature(doc_cfg))]
#![cfg_attr(not(feature = "std"), no_std)]

extern crate alloc;

/// What `std`'s prelude gives for free, for the `no_std` build.
mod prelude {
    pub use alloc::borrow::ToOwned;
    pub use alloc::boxed::Box;
    pub use alloc::string::{String, ToString};
    pub use alloc::vec::Vec;
    pub use alloc::{format, vec};

    #[cfg(not(feature = "std"))]
    pub use crate::float::{Float, Round};
}

pub mod audio;
pub mod basic;
#[cfg(feature = "cinematic")]
pub mod cinematic;
pub mod ctx;
pub mod debug;
#[cfg(feature = "dialogue")]
pub mod dialogue;
pub mod ease;
pub mod float;
pub mod floating;
pub mod focus;
pub mod frame;
pub mod frame_cap;
pub mod game;
#[cfg(feature = "grid")]
pub mod grid;
pub mod hurry;
pub mod input;
pub mod layout;
pub mod log;
pub mod message_log;
pub mod module;
pub mod perf;
pub mod platform_facts;
pub mod player_files;
pub mod profiles;
pub mod saves;
pub mod screen;
pub mod screens;
pub mod settings;
pub mod storage;
pub mod system_keyboard;
pub mod text;
pub mod tick;
pub mod timed_turns;
pub mod tips;
#[cfg(any(test, feature = "toy"))]
pub mod toy;
pub mod widgets;
pub mod work;

pub use basic::BasicData;
pub use ctx::{Ctx, GameData, IdleMotion, KeyPrompt, Keyboard, TextFault, TextSource};
pub use game::{FrameOutput, Game, GameHooks, RawInputEvent, STEP_DT, ScreenHook};
pub use hurry::HurryClock;
pub use platform_facts::{
    FileDrops, FilePicker, GraphicsTier, PlatformFacts, ScreenColor, StoragePlace, WindowMode,
};
pub use screen::{FrameInput, Screen, ScreenResult, ScreenStack, Transition};
pub use timed_turns::TimedTurns;

/// Whether this build offers the developer's tools: debug builds, and
/// release builds with the `debug-tools` feature. Then the keys of the
/// actions no player can rebind (a debug key) stay out of the player's
/// reach; otherwise those keys are free to bind.
pub const DEBUG_TOOLS: bool = cfg!(any(debug_assertions, feature = "debug-tools"));
