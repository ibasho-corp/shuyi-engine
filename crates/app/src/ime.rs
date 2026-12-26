//! The input method (IME) a Japanese or Chinese player types with: on only
//! while a text box takes typed text ([`Frame::typing`]), its window just
//! under the box's caret.
//!
//! miniquad leaves the IME on for the window from the start, so a player
//! whose IME is in its typing mode would have the game's letter keys go to
//! it in play. The first frame turns it off. The calls work on Windows; in
//! miniquad 0.4.11 they do nothing on macOS, Linux (X11 and Wayland) and
//! the web, where the IME stays as the system leaves it.
//!
//! [`Frame::typing`]: shuyi_platform::Frame::typing

use shuyi_ui::frame::console::{ConsoleSpec, ScaleMode, frame_of};

use crate::render::placement;

/// A call to make to the IME.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ImeCall {
    /// Turn it on (`true`) or off.
    Enable(bool),
    /// Put its window's top left at this window pixel.
    Position(i32, i32),
}

/// Whether the backend last turned the IME on, from miniquad's default
/// (on).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Ime {
    on: bool,
}

impl Ime {
    /// The IME as miniquad leaves it: on.
    pub(crate) const fn new() -> Self {
        Self { on: true }
    }

    /// The calls a frame needs: `typing` says whether a text box takes
    /// typed text, `at` where its window goes (the pixel under the caret),
    /// if the frame said. Turns the IME on when typing starts and off when
    /// it ends, and in play calls nothing more. While typing it places the
    /// window each frame the caret is known, moved or not: miniquad 0.4.11
    /// puts it back at the system's caret when a composition starts
    /// (`WM_IME_STARTCOMPOSITION`, from `GetCaretPos`), which no event
    /// tells the game, so the next frame puts it under the name again.
    pub(crate) fn frame(&mut self, typing: bool, at: Option<(i32, i32)>) -> Vec<ImeCall> {
        let mut calls = Vec::new();
        if typing != self.on {
            self.on = typing;
            calls.push(ImeCall::Enable(typing));
        }
        if typing && let Some((x, y)) = at {
            calls.push(ImeCall::Position(x, y));
        }
        calls
    }
}

/// The window pixel, in physical pixels, at the left of the cell just
/// under the caret cell `caret` of a `spec` console shown as `mode` in a
/// window `logical` pixels big at a DPI factor of `dpi`: placed as the
/// renderer places the frame ([`placement`]), so the IME's list opens
/// under the name, not over it.
pub(crate) fn caret_px(
    spec: ConsoleSpec,
    mode: ScaleMode,
    (logical, dpi): ((f32, f32), f32),
    caret: (i32, i32),
) -> (i32, i32) {
    let placed = placement(spec, mode, logical, dpi);
    let (cell_w, cell_h) = spec.cell_px();
    let frame = frame_of(spec);
    let (num, den) = (
        i64::from(placed.scale.num.max(1)),
        i64::from(placed.scale.den.max(1)),
    );
    let axis = |edge: i32, frame_px: i64| {
        let px = i64::from(edge) + frame_px * num / den;
        i32::try_from(px).unwrap_or(if px < 0 { i32::MIN } else { i32::MAX })
    };
    // The caret's cell, kept inside the frame, then the row under it.
    let col = i64::from(caret.0).clamp(0, i64::from(spec.cols));
    let row = (i64::from(caret.1) + 1).clamp(0, i64::from(spec.rows));
    let x = (col * i64::from(cell_w)).min(i64::from(frame.0));
    let y = (row * i64::from(cell_h)).min(i64::from(frame.1));
    (axis(placed.x, x), axis(placed.y, y))
}

#[cfg(test)]
mod tests {
    use super::*;
    use ImeCall::{Enable, Position};

    #[test]
    fn the_first_frame_turns_the_ime_off_and_play_leaves_it_off() {
        let mut ime = Ime::new();
        assert_eq!(ime.frame(false, None), [Enable(false)]);
        assert_eq!(ime.frame(false, None), []);
        assert_eq!(ime.frame(false, Some((1, 2))), [], "no box takes text");
    }

    #[test]
    fn typing_turns_it_on_at_the_caret_and_places_it_each_frame() {
        let mut ime = Ime::new();
        ime.frame(false, None);
        assert_eq!(
            ime.frame(true, Some((40, 80))),
            [Enable(true), Position(40, 80)]
        );
        // Again at the same place: a composition started since may have
        // moved it to the system's caret.
        assert_eq!(ime.frame(true, Some((40, 80))), [Position(40, 80)]);
        assert_eq!(ime.frame(true, Some((48, 80))), [Position(48, 80)]);
        assert_eq!(ime.frame(true, None), [], "no caret said: it stays");
        assert_eq!(ime.frame(false, Some((48, 80))), [Enable(false)]);
        assert_eq!(ime.frame(false, None), [], "nothing changed");
        assert_eq!(
            ime.frame(true, Some((48, 80))),
            [Enable(true), Position(48, 80)]
        );
    }

    #[test]
    fn with_no_caret_it_only_turns_on() {
        let mut ime = Ime::new();
        ime.frame(false, None);
        assert_eq!(ime.frame(true, None), [Enable(true)]);
        assert_eq!(ime.frame(true, None), []);
        assert_eq!(ime.frame(true, Some((3, 4))), [Position(3, 4)]);
    }

    #[test]
    fn a_first_frame_that_types_only_places_it() {
        let mut ime = Ime::new();
        assert_eq!(ime.frame(true, Some((5, 6))), [Position(5, 6)]);
    }

    #[test]
    fn the_caret_pixel_is_under_its_cell_as_the_frame_is_placed() {
        // A 40 × 24 console of 8 × 16 cells: 320 × 384.
        let spec = ConsoleSpec::text(40, 24);
        // A window that fits it twice, centred: 640 × 768 in 700 × 800.
        let window = ((700.0, 800.0), 1.0);
        assert_eq!(
            caret_px(spec, ScaleMode::Integer, window, (0, 0)),
            (30, 16 + 32)
        );
        assert_eq!(
            caret_px(spec, ScaleMode::Integer, window, (10, 3)),
            (30 + 160, 16 + 4 * 32)
        );
        // At a DPI factor of 2 the window is 1400 × 1600 physical pixels:
        // four times, centred.
        let hi_dpi = ((700.0, 800.0), 2.0);
        assert_eq!(
            caret_px(spec, ScaleMode::Integer, hi_dpi, (10, 3)),
            (60 + 320, 32 + 4 * 64)
        );
        // A caret past the frame keeps to its edge.
        assert_eq!(
            caret_px(spec, ScaleMode::Integer, window, (99, 99)),
            (30 + 640, 16 + 768)
        );
    }

    #[test]
    fn the_caret_pixel_follows_a_fitted_frame() {
        let spec = ConsoleSpec::text(40, 24);
        // A window 1.5 times the frame: fitted at 3/2, at (0, 0).
        let window = ((480.0, 576.0), 1.0);
        let placed = placement(spec, ScaleMode::Fit, window.0, window.1);
        assert_eq!((placed.x, placed.y, placed.w, placed.h), (0, 0, 480, 576));
        assert_eq!(caret_px(spec, ScaleMode::Fit, window, (10, 3)), (120, 96));
    }
}
