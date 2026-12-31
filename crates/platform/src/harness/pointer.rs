//! The Harness's pointer: a test moves it, clicks (with the right button,
//! or with a key held: ADR-0213), double-clicks, holds a press, turns the
//! wheel either way and clicks a menu row by its words, each step a frame
//! of [`FRAME_DT`], as [`Harness::keys`] presses keys.

use crate::alloc_prelude::*;
use alloc::format;

use shuyi_ui::frame::GlyphBuffer;
use shuyi_ui::frame::hit::WidgetKey;
use shuyi_ui::input::{Chord, Key};
use shuyi_ui::{GameData, RawInputEvent};

use super::{FRAME_DT, Harness, parse};
use crate::script::{At, ClickAt};

impl<G: GameData> Harness<G> {
    /// Moves the pointer to the console pixel `(x, y)`: a frame with
    /// [`RawInputEvent::PointerMoved`].
    pub fn point(&mut self, x: i32, y: i32) -> &mut Self {
        self.pointer = Some((x, y));
        self.frame(&[RawInputEvent::PointerMoved { x, y }], FRAME_DT)
    }

    /// Clicks the console pixel `(x, y)`: [`point`](Self::point) there
    /// when the pointer is elsewhere, then a frame with the press and one
    /// with the release.
    pub fn click(&mut self, x: i32, y: i32) -> &mut Self {
        if self.pointer != Some((x, y)) {
            self.point(x, y);
        }
        self.frame(&[RawInputEvent::PointerDown], FRAME_DT);
        self.frame(&[RawInputEvent::PointerUp], FRAME_DT)
    }

    /// Clicks the right mouse button at the console pixel `(x, y)`:
    /// [`point`](Self::point) there when the pointer is elsewhere, then a
    /// frame with [`Key::MouseRight`] down and one with it up, as the
    /// platform sends it and a keymap binds it (ADR-0213). Over a hit
    /// area, the release's frame has it in
    /// [`PointerInput::secondary_clicked`](shuyi_ui::input::PointerInput::secondary_clicked).
    pub fn right_click(&mut self, x: i32, y: i32) -> &mut Self {
        if self.pointer != Some((x, y)) {
            self.point(x, y);
        }
        let right = Chord::plain(Key::MouseRight);
        self.frame(&[RawInputEvent::Down(right)], FRAME_DT);
        self.frame(&[RawInputEvent::Up(right.key)], FRAME_DT)
    }

    /// [`click`](Self::click)s `(x, y)` with `held` (a key, `"Shift"`)
    /// held: it goes down a frame before the press and up a frame after
    /// the release, so the click's
    /// [`PointerInput::held`](shuyi_ui::input::PointerInput::held) has the
    /// actions it is bound to (ADR-0213).
    ///
    /// # Panics
    ///
    /// On a chord [`Chord::parse`] rejects.
    pub fn click_holding(&mut self, x: i32, y: i32, held: &str) -> &mut Self {
        let held = parse(held);
        self.frame(&[RawInputEvent::Down(held)], FRAME_DT);
        self.click(x, y);
        self.frame(&[RawInputEvent::Up(held.key)], FRAME_DT)
    }

    /// Turns the wheel `notches` (positive away from the player) in one
    /// frame.
    pub fn wheel(&mut self, notches: i32) -> &mut Self {
        self.frame(&[RawInputEvent::Wheel(notches)], FRAME_DT)
    }

    /// Turns the wheel `notches` sideways (positive to the right) in one
    /// frame: [`RawInputEvent::WheelX`].
    pub fn wheel_x(&mut self, notches: i32) -> &mut Self {
        self.frame(&[RawInputEvent::WheelX(notches)], FRAME_DT)
    }

    /// Double-clicks the console pixel `(x, y)`: two [`click`](Self::click)s
    /// there, four frames, so the second press comes two frames after the
    /// first and its frame has
    /// [`PointerInput::double_clicked`](shuyi_ui::input::PointerInput::double_clicked)
    /// when both land on one hit area.
    pub fn double_click(&mut self, x: i32, y: i32) -> &mut Self {
        self.click(x, y).click(x, y)
    }

    /// Holds a press on the console pixel `(x, y)` for `seconds` of
    /// frames, as [`hold`](Self::hold) holds a key:
    /// [`point`](Self::point) there when the pointer is elsewhere, the
    /// press in the first of those frames, then the release in one more.
    /// Held over a hit area, it repeats
    /// ([`PointerInput::repeats`](shuyi_ui::input::PointerInput::repeats))
    /// at the keymap's repeat: with the default, first 300 ms after the
    /// press's frame, then every 55 ms.
    pub fn hold_at(&mut self, x: i32, y: i32, seconds: f32) -> &mut Self {
        if self.pointer != Some((x, y)) {
            self.point(x, y);
        }
        self.advance(&[RawInputEvent::PointerDown], seconds);
        self.frame(&[RawInputEvent::PointerUp], FRAME_DT)
    }

    /// The pointer leaves the frame, in one frame.
    pub fn leave_pointer(&mut self) -> &mut Self {
        self.pointer = None;
        self.frame(&[RawInputEvent::PointerLeft], FRAME_DT)
    }

    /// Moves the pointer over the centre of `widget`'s `item`'s hit area
    /// ([`GlyphBuffer::hit_centre`]): what a test hovers that has no words.
    ///
    /// # Panics
    ///
    /// If no such area is on the frame.
    pub fn point_hit(&mut self, widget: WidgetKey, item: u32) -> &mut Self {
        let (x, y) = self.hit_pixel(widget, item);
        self.point(x, y)
    }

    /// [`click`](Self::click)s the centre of `widget`'s `item`'s hit area,
    /// as [`point_hit`](Self::point_hit) aims.
    ///
    /// # Panics
    ///
    /// If no such area is on the frame.
    pub fn click_hit(&mut self, widget: WidgetKey, item: u32) -> &mut Self {
        let (x, y) = self.hit_pixel(widget, item);
        self.click(x, y)
    }

    fn hit_pixel(&self, widget: WidgetKey, item: u32) -> (i32, i32) {
        let buffer = self.game().buffer();
        buffer.hit_centre(widget, item).unwrap_or_else(|| {
            panic!(
                "Harness: no hit area of {widget:?} item {item}: {:?}",
                buffer.hits()
            )
        })
    }

    /// Where the script's plan takes the pointer to be.
    pub(crate) fn pointer_at(&self) -> Option<(i32, i32)> {
        self.pointer
    }

    /// The place of the click `at` aims at, in the frame shown.
    pub(crate) fn click_place(&self, click: &ClickAt) -> Result<(i32, i32), String> {
        let game = self.app().game();
        let buffer = game.ok_or("click: the game is still loading")?.buffer();
        let At::Text(text) = &click.at else {
            return click.hit_in(buffer);
        };
        text_pixel(buffer, text).ok_or_else(|| {
            format!(
                "click_text: {text:?} isn't shown at frame {}",
                self.frame_count()
            )
        })
    }

    /// [`click`](Self::click)s the centre pixel of the first cell of the
    /// first run of `text` in the frame shown ([`Game::buffer`]), top row
    /// first: so a test clicks a menu row by its words.
    ///
    /// # Panics
    ///
    /// If `text` isn't shown.
    ///
    /// [`Game::buffer`]: shuyi_ui::Game::buffer
    pub fn click_text(&mut self, text: &str) -> &mut Self {
        let Some((x, y)) = text_pixel(self.game().buffer(), text) else {
            panic!("Harness: {text:?} isn't shown");
        };
        self.click(x, y)
    }
}

/// The centre pixel of the cell [`find_text`] finds.
fn text_pixel(buffer: &GlyphBuffer, text: &str) -> Option<(i32, i32)> {
    let (col, row) = find_text(buffer, text)?;
    let (cw, ch) = buffer.spec().cell_px();
    Some((col * cw + cw / 2, row * ch + ch / 2))
}

/// The cell `text` starts in, the first run of it, top row first: a wide
/// character's second cell is no character of its own.
fn find_text(buffer: &GlyphBuffer, text: &str) -> Option<(i32, i32)> {
    let wanted: Vec<char> = text.chars().collect();
    if wanted.is_empty() {
        return None;
    }
    (0..i32::from(buffer.height())).find_map(|y| {
        let cells: Vec<(i32, char)> = (0..i32::from(buffer.width()))
            .filter_map(|x| {
                let cell = buffer.get(x, y)?;
                (!cell.is_continuation()).then_some((x, cell.glyph))
            })
            .collect();
        cells
            .windows(wanted.len())
            .find(|run| run.iter().map(|c| c.1).eq(wanted.iter().copied()))
            .map(|run| (run[0].0, y))
    })
}
