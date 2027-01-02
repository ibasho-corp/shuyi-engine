//! The game's binary: the engine's macroquad backend runs it in a window.

// A release build on Windows is a GUI program: no console window.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use shuyi::prelude::run_game;

/// The game, its online play linked to this machine: where the launch says
/// its server is, and the backend's WebSocket.
#[cfg(feature = "online")]
fn main() {
    run_game(trails::game_of(trails::online::launch::own));
}

/// The game without online play.
#[cfg(not(feature = "online"))]
fn main() {
    run_game(trails::game());
}
