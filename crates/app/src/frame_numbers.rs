//! The frame's number, drawn large over the game, and a log of each
//! picture handed to the system: with `SHUYI_FRAMES=<path>` in a build with
//! debug tools (one without doesn't read the variable). A picture shown
//! after a newer one is then a number that falls, to the eye and in a
//! recording of the screen, and the log says what the game showed when.
//! Under the digits it is drawn again for a program to read, as squares: a
//! white and a black one, which say how a dimmed picture reads, then the
//! number's lowest 12 bits, the highest first, white for 1.
//!
//! The log has a line a picture: the milliseconds since the start, the
//! frame's number, `again` for a picture shown again (Windows' snipping
//! tool takes its still, `window::still`) or `new`, whether the window has
//! the focus, and the size drawn. A file that can't be created is one
//! warning in the log, and the number is drawn all the same.

use std::ffi::OsString;
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::Path;

use macroquad::color::{BLACK, WHITE, YELLOW};
use macroquad::shapes::draw_rectangle;
use macroquad::text::{draw_text, measure_text};

use crate::window::view;

/// The variable that names the log.
const VAR: &str = "SHUYI_FRAMES";

/// A square's side, in logical pixels.
const SQUARE: f32 = 32.0;

/// The squares of `number`, whether each is white.
fn squares(number: u32) -> [bool; 14] {
    std::array::from_fn(|at| match at {
        0 => true,
        1 => false,
        bit => number >> (13 - bit) & 1 == 1,
    })
}

/// The number of the frame shown, and where each picture is logged.
#[derive(Debug, Default)]
pub(crate) struct FrameNumbers {
    /// Whether the number is drawn: the variable is set.
    on: bool,
    /// The log, or none if it can't be written.
    file: Option<BufWriter<File>>,
    /// The number of the last frame the game ran.
    number: u32,
    /// The number of the last picture shown.
    shown: Option<u32>,
}

impl FrameNumbers {
    /// As the variable asks, in a build with debug tools.
    pub(crate) fn start() -> Self {
        let path = shuyi_ui::DEBUG_TOOLS
            .then(|| std::env::var_os(VAR))
            .flatten();
        Self::to(path)
    }

    /// Numbers drawn and logged to `path`, if there is one.
    fn to(path: Option<OsString>) -> Self {
        let path = path.filter(|path| !path.is_empty());
        let on = path.is_some();
        let file = path.and_then(|path| {
            let path = Path::new(&path);
            File::create(path)
                .map(BufWriter::new)
                .inspect_err(|e| {
                    log::warn!(target: "platform", "can't write {}: {e}", path.display());
                })
                .ok()
        });
        Self {
            on,
            file,
            ..Self::default()
        }
    }

    /// The game ran a frame.
    pub(crate) fn ran(&mut self) {
        self.number = self.number.wrapping_add(1);
    }

    /// Over a picture just drawn: the number, and its line in the log, at
    /// `now` in seconds.
    pub(crate) fn show(&mut self, now: f64, focused: bool) {
        if !self.on {
            return;
        }
        let (text, size) = (self.number.to_string(), 160_u16);
        let (width, height) = view::size();
        let wide = measure_text(&text, None, size, 1.0).width;
        let (x, y) = ((width - wide) / 2.0, height / 2.0);
        draw_rectangle(x - 20.0, y - 120.0, wide + 40.0, 150.0, BLACK);
        draw_text(&text, x, y, f32::from(size), YELLOW);
        let mut x = width / 2.0 - 7.0 * SQUARE;
        for white in squares(self.number) {
            let color = if white { WHITE } else { BLACK };
            draw_rectangle(x, y + 40.0, SQUARE, SQUARE, color);
            x += SQUARE;
        }
        self.log(now, focused, view::pixels());
    }

    /// Writes a picture's line, and gives the log up if it can't.
    fn log(&mut self, now: f64, focused: bool, (width, height): (f32, f32)) {
        let again = self.shown.replace(self.number) == Some(self.number);
        let Some(file) = &mut self.file else {
            return;
        };
        let line = format!(
            "{:.1} {} {} {} {width}x{height}",
            now * 1000.0,
            self.number,
            if again { "again" } else { "new" },
            if focused { "focused" } else { "unfocused" },
        );
        if writeln!(file, "{line}")
            .and_then(|()| file.flush())
            .is_err()
        {
            log::warn!(target: "platform", "the log of frames can't be written");
            self.file = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_picture_has_its_line_and_a_held_one_says_so() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("frames.log");
        let mut numbers = FrameNumbers::to(Some(path.clone().into_os_string()));
        for (ran, focused) in [(true, true), (true, true), (false, true), (false, false)] {
            if ran {
                numbers.ran();
            }
            numbers.log(0.5, focused, (2560.0, 1600.0));
        }
        assert_eq!(
            std::fs::read_to_string(path).unwrap(),
            "500.0 1 new focused 2560x1600\n\
             500.0 2 new focused 2560x1600\n\
             500.0 2 again focused 2560x1600\n\
             500.0 2 again unfocused 2560x1600\n"
        );
    }

    #[test]
    fn the_squares_are_the_references_and_the_lowest_12_bits() {
        let read = |number| {
            squares(number)
                .iter()
                .fold(0_u32, |sum, &white| sum * 2 + u32::from(white))
        };
        let (references, bits) = (0b10 << 12, 0xfff);
        for number in [0, 1, 5, 2730, 4095, 4096, 70_000] {
            assert_eq!(read(number), references | (number & bits));
        }
    }

    #[test]
    fn without_the_variable_nothing_is_on() {
        assert!(!FrameNumbers::to(None).on);
        assert!(!FrameNumbers::to(Some(OsString::new())).on);
    }

    #[test]
    fn a_log_that_cannot_be_made_still_draws_the_number() {
        let dir = tempfile::tempdir().unwrap();
        let numbers = FrameNumbers::to(Some(dir.path().join("no/such").into_os_string()));
        assert!(numbers.on && numbers.file.is_none());
    }
}
