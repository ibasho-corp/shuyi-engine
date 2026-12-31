//! What the game draws into: the window, but for the columns a window that
//! fills the screen has past it on Windows ([`win32`](super::win32),
//! ticket 4647). Everything that asks how big the window is, or sets the
//! camera the window is drawn with, asks here, never macroquad's
//! `screen_width`, `screen_height` and `set_default_camera`.

// The backend's `unsafe` (game ADR-0034): macroquad's clip is only
// reachable through `get_internal_gl`.
#![allow(unsafe_code)]

use macroquad::camera::{set_camera, set_default_camera};
use macroquad::color::Color;
use macroquad::math::Mat4;
use macroquad::miniquad;
use macroquad::shapes::draw_rectangle;
use macroquad::window::{
    clear_background, get_internal_gl, screen_dpi_scale, screen_height, screen_width,
};

use crate::render::viewport_camera;

/// The screen's size in pixels, while the window fills it with columns past
/// it: `None` where the window is what is drawn into.
#[allow(clippy::cast_precision_loss)] // a screen's side
pub(crate) fn filled() -> Option<(f32, f32)> {
    #[cfg(windows)]
    let filled = super::win32::filled().map(|(w, h)| (w as f32, h as f32));
    #[cfg(not(windows))]
    let filled = None;
    filled
}

/// Its size in the camera's units, logical pixels.
pub(crate) fn size() -> (f32, f32) {
    filled().map_or_else(
        || (screen_width(), screen_height()),
        |(w, h)| {
            let dpi = screen_dpi_scale();
            (w / dpi, h / dpi)
        },
    )
}

/// Its size in pixels.
pub(crate) fn pixels() -> (f32, f32) {
    filled().unwrap_or_else(miniquad::window::screen_size)
}

/// Its projection: a unit a logical pixel, `y` down, as macroquad's default
/// camera's.
pub(crate) fn matrix() -> Mat4 {
    let ((width, height), dpi) = (pixels(), miniquad::window::dpi_scale());
    Mat4::orthographic_rh_gl(0.0, width / dpi, height / dpi, 0.0, -1.0, 1.0)
}

/// Sets the camera the window is drawn with: macroquad's default one, or
/// its view on the screen's pixels alone. macroquad then clips to the
/// window's size as miniquad rounds it, a row short of the screen at 175 %,
/// so the clip is set too, for the rest of the frame.
pub(crate) fn set_window_camera() {
    match filled() {
        None => set_default_camera(),
        Some((w, h)) => {
            #[allow(clippy::cast_possible_truncation)] // whole pixels
            let viewport = (0, 0, w as i32, h as i32);
            set_camera(&viewport_camera(size(), viewport, None));
            // macroquad counts a clip's rows from the top of miniquad's
            // height: this one starts at the window's bottom row.
            #[allow(clippy::cast_possible_truncation)] // whole pixels
            let top = (miniquad::window::screen_size().1 - h) as i32;
            // SAFETY: called on macroquad's thread, within a frame, and the
            // reference is dropped at once.
            unsafe { get_internal_gl() }
                .quad_gl
                .scissor(Some((0, top, viewport.2, viewport.3)));
        }
    }
}

/// Clears the window to `color`. macroquad's clear leaves out the rows
/// miniquad rounds off, so they are painted.
pub(crate) fn clear(color: Color) {
    clear_background(color);
    if filled().is_some() {
        let (w, h) = size();
        draw_rectangle(0.0, 0.0, w, h, color);
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    /// What only this module may ask macroquad: each counts the columns
    /// past the screen, or the pixels miniquad rounds off.
    const ASKED_HERE: [&str; 5] = [
        "screen_width()",
        "screen_height()",
        "screen_size()",
        "set_default_camera()",
        "get_screen_data()",
    ];

    /// The lines of the `.rs` files under `folder` that ask one of them.
    fn askers(folder: &Path, found: &mut Vec<String>) {
        for entry in std::fs::read_dir(folder).expect("a source folder") {
            let path = entry.expect("an entry").path();
            if path.is_dir() {
                askers(&path, found);
            } else if path.extension().is_some_and(|e| e == "rs")
                && !path.ends_with("window/view.rs")
            {
                let text = std::fs::read_to_string(&path).expect("a source file");
                let code = text
                    .lines()
                    .filter(|line| !line.trim_start().starts_with("//"));
                let asks = code.filter(|line| ASKED_HERE.iter().any(|ask| line.contains(ask)));
                found.extend(asks.map(|line| format!("{}: {}", path.display(), line.trim())));
            }
        }
    }

    #[test]
    fn only_this_module_asks_macroquad_for_the_windows_size_and_camera() {
        let mut found = Vec::new();
        askers(
            &Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
            &mut found,
        );
        assert!(found.is_empty(), "ask `window::view` instead: {found:#?}");
    }
}
