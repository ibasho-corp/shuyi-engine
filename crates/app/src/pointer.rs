//! The mouse and touches (ADR-0134): reads macroquad's mouse
//! each frame and gives [`RawInputEvent`]'s pointer events, in console
//! pixels of the frame last drawn.
//!
//! The rules are pure, and tested without a window:
//! - **where** ([`console_px`]): macroquad's mouse is in logical pixels;
//!   times the DPI factor it is in the physical pixels the frame is placed
//!   in ([`placement`]), and the placement's inverse gives console pixels;
//! - **what** ([`PointerReader::events`]): the place when it changes, a
//!   press inside the frame and its release wherever it happens, then the
//!   wheel, and a lifted finger leaves. The other buttons ([`OTHER`]) are
//!   keys (ADR-0213): each press inside the frame is a
//!   [`RawInputEvent::Down`] of its key, and its release an `Up`;
//! - **how far** ([`Notches`]): the wheel's raw deltas in whole notches.
//!
//! [`PointerReader::read`] is the thin shell that asks macroquad.
//! macroquad 0.4 knows only the left, right and middle buttons (miniquad
//! drops the side buttons on every platform, and the web's as `Unknown`),
//! so the back and forward buttons are read beside it (2419): on the web
//! from the engine's `shuyi_mouse` plugin (`web`), on Windows from
//! `GetAsyncKeyState` while the window has the focus (`windows`). Linux and
//! macOS don't read them: miniquad's X11 backend drops buttons 8 and 9, and
//! its macOS backend reads every other button as the middle one.
//!
//! macroquad turns touches into the left button (its
//! `simulate_mouse_with_touch`, on by default on native and the web), and
//! moves the mouse to the touch, so a tap is a press and a release where
//! the finger was. It reports no pointer leaving the window (miniquad's
//! Windows backend has that code commented out): off the window the
//! pointer stays where it was last, which hover following motion only makes
//! harmless.

use macroquad::input::{
    MouseButton, is_mouse_button_down, is_mouse_button_pressed, is_mouse_button_released,
    mouse_position, touches,
};
use macroquad::window::screen_dpi_scale;
use shuyi_ui::RawInputEvent;
use shuyi_ui::frame::console::{ConsoleSpec, ScaleMode, frame_of};
use shuyi_ui::input::{Chord, Key};

use crate::render::placement;

#[cfg(target_arch = "wasm32")]
mod web;
#[cfg(any(windows, test))]
mod windows;

/// One wheel notch in the unit a wheel event's `y` comes in on this build's
/// platform, positive away from the player everywhere:
/// - the web: `-deltaY` (`crates/cli/web/mq_js_bundle.js`), in CSS pixels
///   since the bundle never reads `deltaMode` (Firefox gives lines only to
///   a page that does). Measured on 2026-11-22 in Chromium 156 on
///   Windows: 100 a notch (three notches gave one `deltaY` of 300, in
///   pixels). Firefox was not measured; it is said to give about 100 to
///   120 a notch. A trackpad gives small steps;
/// - Windows: `WM_MOUSEWHEEL`'s delta, 120 a notch (miniquad 0.4.11,
///   `src/native/windows.rs`);
/// - macOS: a wheel's lines times 10, and a trackpad's pixels
///   (`src/native/macos.rs`);
/// - Linux, on X11 as `shuyi-app` keeps it: 1 a notch, buttons 4 and 5
///   (`src/native/linux_x11.rs`).
const NOTCH: f32 = if cfg!(target_arch = "wasm32") {
    100.0
} else if cfg!(windows) {
    120.0
} else if cfg!(target_os = "macos") {
    10.0
} else {
    1.0
};

/// What turns a wheel event's `x`, the sideways wheel, into "positive to the
/// right" on this build's platform. Its unit is the wheel's own
/// ([`NOTCH`]). As miniquad 0.4.11 gives it:
/// - Windows: `WM_MOUSEHWHEEL`'s delta as it is, which Microsoft documents
///   as positive to the right (`src/native/windows.rs`;
///   <https://learn.microsoft.com/en-us/windows/win32/inputdev/wm-mousehwheel>);
/// - the web: `-deltaX` (`crates/cli/web/mq_js_bundle.js`), and `deltaX` is
///   positive to the right
///   (<https://developer.mozilla.org/en-US/docs/Web/API/WheelEvent/deltaX>);
/// - macOS: `scrollingDeltaX` (`src/native/macos.rs`), positive for a
///   scroll to the left, as its `scrollingDeltaY` is positive away from
///   the player;
/// - Linux on X11: 1 for button 6 and -1 for button 7
///   (`src/native/linux_x11.rs`), and button 6 is the scroll to the left.
///
/// Read from miniquad's code and those pages, and not measured on macOS or
/// Linux.
const RIGHT: f32 = if cfg!(windows) { 1.0 } else { -1.0 };

/// The mouse buttons other than the primary, as keys: bit `i` of a
/// [`Reading`]'s `other_*` masks is `OTHER[i]`.
pub(crate) const OTHER: [Key; 4] = [
    Key::MouseRight,
    Key::MouseMiddle,
    Key::MouseBack,
    Key::MouseForward,
];

/// The back and forward buttons since the last read, bit 0 back and bit 1
/// forward, as `web` and `windows` read them.
#[cfg(any(windows, target_arch = "wasm32", test))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct SideMasks {
    /// Which went down.
    pub pressed: u32,
    /// Which went up.
    pub released: u32,
    /// Which are down now.
    pub down: u32,
}

#[cfg(any(windows, target_arch = "wasm32", test))]
impl SideMasks {
    /// `reading`'s other buttons with these: back and forward are bits 2
    /// and 3 of [`OTHER`].
    fn put_in(self, reading: &mut Reading) {
        let bits = |mask: u32| u8::try_from(mask & 0b11).unwrap_or(0) << 2;
        reading.other_pressed |= bits(self.pressed);
        reading.other_released |= bits(self.released);
        reading.other_down |= bits(self.down);
    }
}

/// What macroquad says of the mouse in one frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Reading {
    /// Where the mouse is, in logical pixels (`mouse_position`).
    pub at: (f32, f32),
    /// The window's size in logical pixels.
    pub window: (f32, f32),
    /// Physical pixels per logical pixel.
    pub dpi: f32,
    /// Whether the left button (or a touch) went down this frame.
    pub pressed: bool,
    /// Whether it went up this frame.
    pub released: bool,
    /// Whether it is down now.
    pub down: bool,
    /// The fingers on the screen, or lifted this frame.
    pub touches: usize,
    /// The wheel's raw vertical delta this frame, every event's added up
    /// ([`turned`](Self::turned)).
    pub wheel: f32,
    /// The wheel's raw sideways delta this frame, in the same unit,
    /// positive to the right ([`RIGHT`]).
    pub wheel_x: f32,
    /// Which of the [`OTHER`] buttons went down this frame, a bit each.
    pub other_pressed: u8,
    /// Which went up this frame.
    pub other_released: u8,
    /// Which are down now.
    pub other_down: u8,
}

/// The console pixel of a `spec` frame shown as `mode` under the mouse a
/// `reading` gives, placed as
/// [`Renderer::draw`](crate::render::Renderer::draw) places it; `None` in
/// the letterbox.
pub(crate) fn console_px(
    spec: ConsoleSpec,
    mode: ScaleMode,
    reading: &Reading,
) -> Option<(i32, i32)> {
    let dpi = reading.dpi;
    let physical = (reading.at.0 * dpi, reading.at.1 * dpi);
    placement(spec, mode, reading.window, dpi).frame_px(frame_of(spec), physical)
}

/// The wheel's raw deltas in whole notches of `unit`, the rest kept for
/// the next, so a trackpad's small steps scroll too.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Notches {
    unit: f32,
    rest: f32,
}

impl Notches {
    /// Notches of `unit` raw steps (more than 0).
    pub(crate) fn new(unit: f32) -> Self {
        Self { unit, rest: 0.0 }
    }

    /// The whole notches `delta` completes, towards zero; what is left
    /// waits for the next delta.
    pub(crate) fn turn(&mut self, delta: f32) -> i32 {
        if !delta.is_finite() {
            return 0;
        }
        self.rest += delta;
        let whole = (self.rest / self.unit).trunc();
        self.rest -= whole * self.unit;
        // Saturating: no real delta comes near.
        #[allow(clippy::cast_possible_truncation)]
        let notches = whole as i32;
        notches
    }
}

/// What the reader keeps between frames.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct PointerReader {
    /// The place last sent, `None` before the first and after it left.
    place: Option<(i32, i32)>,
    /// Whether a press was sent and its release not yet.
    held: bool,
    /// Whether the press held came from a finger.
    touch: bool,
    /// Which [`OTHER`] buttons had their press sent and not yet their
    /// release, a bit each.
    other_held: u8,
    /// Whether the press held was sent in input kept for the game, which it
    /// hasn't played ([`Held`](crate::pacing::Held)), and whether a focus
    /// loss took it back.
    kept: KeptPress,
    notches: Notches,
    /// The sideways wheel's, in the same unit.
    notches_x: Notches,
    /// The side buttons down at the last read, on Windows.
    #[cfg(windows)]
    side: windows::SideButtons,
}

impl Default for PointerReader {
    fn default() -> Self {
        Self::new(NOTCH)
    }
}

impl PointerReader {
    /// A reader of a wheel whose notch is `notch` raw steps.
    pub(crate) fn new(notch: f32) -> Self {
        Self {
            place: None,
            held: false,
            touch: false,
            other_held: 0,
            kept: KeptPress::None,
            notches: Notches::new(notch),
            notches_x: Notches::new(notch),
            #[cfg(windows)]
            side: windows::SideButtons::default(),
        }
    }

    /// Says whether the press held is in input kept for the game, not yet
    /// played: a focus loss then takes it back
    /// ([`PointerFrame::release_all`]) rather than letting it go.
    pub(crate) fn set_press_kept(&mut self, kept: bool) {
        self.kept = if kept {
            KeptPress::Kept
        } else {
            KeptPress::None
        };
    }

    /// Whether a focus loss took back the kept press since
    /// [`set_press_kept`](Self::set_press_kept).
    pub(crate) fn kept_taken_back(&self) -> bool {
        self.kept == KeptPress::TakenBack
    }

    /// The pointer's events in a frame `reading` gives, over the last frame
    /// drawn, whose console was `spec` shown as its mode (none before the
    /// first game frame).
    /// In order (ADR-0134 §2): the place, if it changed (`PointerLeft` into
    /// the letterbox), the press, the release, the other buttons' presses
    /// and releases as keys (ADR-0213), the wheel, and after a finger's
    /// release, `PointerLeft`.
    ///
    /// A press outside the frame is dropped; every press sent gets its
    /// release, wherever it happens, even one macroquad never reported
    /// (the button is up and no release came).
    ///
    /// The frame's sets alone, which the tests read: the backend takes the
    /// buttons in the order they happened (`crate::keys::merge`), through
    /// the same [`begin`](Self::begin) and [`PointerFrame`].
    #[cfg(test)]
    pub(crate) fn events(
        &mut self,
        drawn: Option<(ConsoleSpec, ScaleMode)>,
        reading: &Reading,
    ) -> Vec<RawInputEvent> {
        let mut out = Vec::new();
        if let Some(mut frame) = self.begin(drawn, reading, &mut out) {
            frame.buttons(reading, &mut out);
            frame.end(reading, &mut out);
        }
        out
    }

    /// The start of a frame `reading` gives, over the last frame drawn
    /// (`drawn`; none before the first game frame, which reads nothing):
    /// the place, if it changed, into `out`, and the frame the buttons'
    /// events go through.
    pub(crate) fn begin(
        &mut self,
        drawn: Option<(ConsoleSpec, ScaleMode)>,
        reading: &Reading,
        out: &mut Vec<RawInputEvent>,
    ) -> Option<PointerFrame<'_>> {
        let (spec, mode) = drawn?;
        let place = console_px(spec, mode, reading);
        if place != self.place {
            out.push(match place {
                Some((x, y)) => RawInputEvent::PointerMoved { x, y },
                None => RawInputEvent::PointerLeft,
            });
            self.place = place;
        }
        Some(PointerFrame {
            reader: self,
            inside: place.is_some(),
            touch: reading.touches > 0,
            lifted: false,
            sent: Vec::new(),
            taken_back: Vec::new(),
        })
    }
}

/// Whether the reader's press held is in input kept for the game
/// ([`PointerReader::set_press_kept`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum KeptPress {
    /// Not in the kept input, or none held.
    None,
    /// In the kept input, not yet played.
    Kept,
    /// Kept, and taken back by a focus loss.
    TakenBack,
}

/// A button of the mouse: the primary, or one of the [`OTHER`] by its bit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Button {
    /// The left button, or a finger.
    Primary,
    /// The [`OTHER`] button of this bit.
    Other(u8),
}

impl Button {
    /// The button macroquad's `button` is; `None` for one it doesn't know.
    pub(crate) fn of(button: MouseButton) -> Option<Self> {
        match button {
            MouseButton::Left => Some(Self::Primary),
            MouseButton::Right => Some(Self::Other(1)),
            MouseButton::Middle => Some(Self::Other(2)),
            MouseButton::Unknown => None,
        }
    }
}

/// One frame of the pointer, between [`PointerReader::begin`] and
/// [`end`](Self::end): its buttons go down and up through it, each by the
/// rules of [`PointerReader::events`].
#[derive(Debug)]
pub(crate) struct PointerFrame<'a> {
    reader: &'a mut PointerReader,
    /// Whether the pointer is inside the frame drawn.
    inside: bool,
    /// Whether a finger is on the screen, or lifted this frame.
    touch: bool,
    /// Whether a finger's press was let go this frame.
    lifted: bool,
    /// The buttons whose press was sent in this frame and is held, with
    /// where in the frame's events it went.
    sent: Vec<(Button, usize)>,
    /// Where the presses a focus loss cut short went: taken back.
    taken_back: Vec<usize>,
}

impl PointerFrame<'_> {
    /// `button` went down: its press, if the pointer is inside the frame,
    /// after the release of a press of it still held (its release was
    /// never reported).
    pub(crate) fn press(&mut self, button: Button, out: &mut Vec<RawInputEvent>) {
        if self.holds(button) {
            self.release(button, out);
        }
        if !self.inside {
            return;
        }
        self.sent.push((button, out.len()));
        match button {
            Button::Primary => {
                out.push(RawInputEvent::PointerDown);
                self.reader.held = true;
                self.reader.touch = self.touch;
            }
            Button::Other(bit) => {
                out.push(RawInputEvent::Down(Chord::plain(other_key(bit))));
                self.reader.other_held |= bit;
            }
        }
    }

    /// `button` went up: the release of its press, if one was sent.
    pub(crate) fn release(&mut self, button: Button, out: &mut Vec<RawInputEvent>) {
        self.sent.retain(|&(b, _)| b != button);
        if !self.holds(button) {
            return;
        }
        match button {
            Button::Primary => {
                out.push(RawInputEvent::PointerUp);
                self.reader.held = false;
                self.lifted |= self.reader.touch;
            }
            Button::Other(bit) => {
                out.push(RawInputEvent::Up(other_key(bit)));
                self.reader.other_held &= !bit;
            }
        }
    }

    /// Every button's press held let go, as the window lost focus. A
    /// primary press sent in this frame is taken back instead
    /// ([`taken_back`](Self::taken_back)): the player never finished it,
    /// so it is no click, and a new press after the focus came back holds
    /// what is held then; a finger's leaves, as a lifted one does. So is
    /// one sent in an earlier frame whose input is still kept for the game
    /// ([`kept_taken_back`](PointerReader::kept_taken_back)). The
    /// other buttons are keys, let go as keys are, so a click finished
    /// before the focus loss keeps them held. A right button still held is
    /// also the pointer's secondary press (ADR-0274), which the player never
    /// finished: the pointer leaves before its release, so it is no click.
    pub(crate) fn release_all(&mut self, out: &mut Vec<RawInputEvent>) {
        let primary = self.sent.iter().position(|&(b, _)| b == Button::Primary);
        if let Some(i) = primary {
            let (_, at) = self.sent.remove(i);
            self.taken_back.push(at);
            self.reader.held = false;
            self.lifted |= self.reader.touch;
        } else if self.reader.held && self.reader.kept == KeptPress::Kept {
            self.reader.kept = KeptPress::TakenBack;
            self.reader.held = false;
            self.lifted |= self.reader.touch;
        }
        let buttons = (0..OTHER.len()).map(|i| Button::Other(1 << i));
        for button in std::iter::once(Button::Primary).chain(buttons) {
            if button == Button::Other(1) && self.holds(button) {
                out.push(RawInputEvent::PointerLeft);
            }
            self.release(button, out);
        }
    }

    /// Where in the frame's events the presses a focus loss cut short
    /// went, for the frame to take them out.
    pub(crate) fn taken_back(&self) -> &[usize] {
        &self.taken_back
    }

    /// `button`'s press, let go in this frame, held again with nothing
    /// sent: its release was taken back.
    pub(crate) fn hold_again(&mut self, button: Button) {
        match button {
            Button::Primary => self.reader.held = true,
            Button::Other(bit) => self.reader.other_held |= bit,
        }
    }

    /// Whether a press of `button` was sent and its release not yet.
    fn holds(&self, button: Button) -> bool {
        match button {
            Button::Primary => self.reader.held,
            Button::Other(bit) => self.reader.other_held & bit != 0,
        }
    }

    /// The buttons' events of the frame `reading` gives, from its sets, the
    /// primary's first: for each button, the release of a press held from
    /// before if it went down and up (let go before this frame's press),
    /// the press, and the
    /// release of a press held whose button is up now, reported or not.
    pub(crate) fn buttons(&mut self, reading: &Reading, out: &mut Vec<RawInputEvent>) {
        let primary = (
            Button::Primary,
            reading.pressed,
            reading.released,
            reading.down,
        );
        let others = (0..OTHER.len()).map(|i| {
            let bit = 1 << i;
            let has = |mask: u8| mask & bit != 0;
            (
                Button::Other(bit),
                has(reading.other_pressed),
                has(reading.other_released),
                has(reading.other_down),
            )
        });
        for (button, pressed, released, down) in std::iter::once(primary).chain(others) {
            // A press of a button held, with no release, is the same press.
            if pressed && (released || !self.holds(button)) {
                self.press(button, out);
            }
            if self.holds(button) && !down {
                self.release(button, out);
            }
        }
    }

    /// The end of the frame `reading` gives: the wheel, then the sideways
    /// wheel, and after a finger's release, `PointerLeft` (a finger has no
    /// hover: once lifted, it is nowhere).
    pub(crate) fn end(self, reading: &Reading, out: &mut Vec<RawInputEvent>) {
        let reader = self.reader;
        let notches = reader.notches.turn(reading.wheel);
        if notches != 0 {
            out.push(RawInputEvent::Wheel(notches));
        }
        let sideways = reader.notches_x.turn(reading.wheel_x);
        if sideways != 0 {
            out.push(RawInputEvent::WheelX(sideways));
        }
        if self.lifted && !reader.held && reader.place.is_some() {
            out.push(RawInputEvent::PointerLeft);
            reader.place = None;
        }
    }
}

impl Reading {
    /// This reading with the frame's wheel, as its events gave it: the raw
    /// sideways delta, then the vertical.
    pub(crate) fn turned(self, (x, y): (f32, f32)) -> Self {
        Self {
            wheel: y,
            wheel_x: x * RIGHT,
            ..self
        }
    }

    /// Whether `button` is down at the frame's end.
    pub(crate) fn has_down(&self, button: Button) -> bool {
        match button {
            Button::Primary => self.down,
            Button::Other(bit) => self.other_down & bit != 0,
        }
    }

    /// Whether `button` went down in the frame.
    pub(crate) fn has_pressed(&self, button: Button) -> bool {
        match button {
            Button::Primary => self.pressed,
            Button::Other(bit) => self.other_pressed & bit != 0,
        }
    }
}

/// The key of the [`OTHER`] button of `bit`.
fn other_key(bit: u8) -> Key {
    OTHER[bit.trailing_zeros() as usize % OTHER.len()]
}

/// The [`OTHER`] buttons macroquad reports for which `ask` says yes, a
/// bit each: the right and the middle.
fn other_mask(ask: impl Fn(MouseButton) -> bool) -> u8 {
    u8::from(ask(MouseButton::Right)) | (u8::from(ask(MouseButton::Middle)) << 1)
}

impl PointerReader {
    /// This frame's mouse, from macroquad, with the side buttons where this
    /// platform reads them; `focused` is whether the window has the focus.
    pub(crate) fn read(&mut self, focused: bool) -> Reading {
        let reading = read_macroquad();
        #[cfg(windows)]
        let reading = {
            let mut reading = reading;
            self.side.read(focused).put_in(&mut reading);
            reading
        };
        #[cfg(target_arch = "wasm32")]
        let reading = {
            let mut reading = reading;
            web::read().put_in(&mut reading);
            reading
        };
        #[cfg(not(windows))]
        let _ = (&self, focused);
        reading
    }
}

/// This frame's mouse, as macroquad reports it. Not the wheel, of which
/// macroquad keeps the last event alone: [`Reading::turned`] puts it in.
fn read_macroquad() -> Reading {
    Reading {
        at: mouse_position(),
        window: crate::window::view::size(),
        dpi: screen_dpi_scale(),
        pressed: is_mouse_button_pressed(MouseButton::Left),
        released: is_mouse_button_released(MouseButton::Left),
        down: is_mouse_button_down(MouseButton::Left),
        touches: touches().len(),
        wheel: 0.0,
        wheel_x: 0.0,
        other_pressed: other_mask(is_mouse_button_pressed),
        other_released: other_mask(is_mouse_button_released),
        other_down: other_mask(is_mouse_button_down),
    }
}

#[cfg(test)]
mod tests {
    use RawInputEvent::{PointerDown, PointerLeft, PointerUp, Wheel};

    use super::*;

    /// Bit of `OTHER`: the right button, the middle one, back, forward.
    const RIGHT: u8 = 1;
    const MIDDLE: u8 = 2;
    const FORWARD: u8 = 8;

    fn down(key: Key) -> RawInputEvent {
        RawInputEvent::Down(Chord::plain(key))
    }

    /// 100 × 32 text cells: 800 × 512 console pixels.
    const WIDE: ConsoleSpec = ConsoleSpec::text(100, 32);

    /// `WIDE`, drawn at a whole scale.
    const DRAWN: Option<(ConsoleSpec, ScaleMode)> = Some((WIDE, ScaleMode::Integer));

    fn moved(x: i32, y: i32) -> RawInputEvent {
        RawInputEvent::PointerMoved { x, y }
    }

    /// The mouse at `at` logical pixels over a 1920 × 1080 window at a DPI
    /// factor of 1: `WIDE` at 2x, bars of 160 left and right, 28 above and
    /// below.
    fn over(at: (f32, f32)) -> Reading {
        Reading {
            at,
            window: (1920.0, 1080.0),
            dpi: 1.0,
            ..Reading::default()
        }
    }

    #[test]
    fn the_mouse_inside_the_frame_is_in_console_pixels() {
        assert_eq!(
            console_px(WIDE, ScaleMode::Integer, &over((160.0, 28.0))),
            Some((0, 0))
        );
        assert_eq!(
            console_px(WIDE, ScaleMode::Integer, &over((161.9, 29.9))),
            Some((0, 0))
        );
        assert_eq!(
            console_px(WIDE, ScaleMode::Integer, &over((162.0, 30.0))),
            Some((1, 1))
        );
        assert_eq!(
            console_px(WIDE, ScaleMode::Integer, &over((1759.0, 1051.0))),
            Some((799, 511))
        );
    }

    #[test]
    fn a_click_in_each_corner_of_a_scaled_screen_reaches_the_corners_pixel() {
        // A screen `WIDE` fills at 2x, whose sides miniquad would round
        // down at 175 %: full screen hands its exact size over
        // (`window::view`), divided by the display's scale.
        let (w, h) = (1600.0, 1024.0);
        for dpi in [1.0, 1.25, 1.5, 1.75] {
            let at = |x: f32, y: f32| Reading {
                at: (x / dpi, y / dpi),
                window: (w / dpi, h / dpi),
                dpi,
                ..Reading::default()
            };
            let px = |x, y| console_px(WIDE, ScaleMode::Integer, &at(x, y));
            assert_eq!(px(0.5, 0.5), Some((0, 0)), "at {dpi}");
            assert_eq!(px(w - 0.5, 0.5), Some((799, 0)), "at {dpi}");
            assert_eq!(px(0.5, h - 0.5), Some((0, 511)), "at {dpi}");
            assert_eq!(px(w - 0.5, h - 0.5), Some((799, 511)), "at {dpi}");
        }
    }

    #[test]
    fn a_frame_that_fills_the_window_maps_by_its_fraction() {
        // 1280 × 720: `WIDE` at 720 / 512 = 1.40625, 1125 × 720 at (77, 0).
        let filled = |at: (f32, f32)| Reading {
            at,
            window: (1280.0, 720.0),
            dpi: 1.0,
            ..Reading::default()
        };
        let px = |at| console_px(WIDE, ScaleMode::Fit, &filled(at));
        assert_eq!(px((77.0, 0.0)), Some((0, 0)));
        assert_eq!(px((78.5, 1.5)), Some((1, 1)));
        assert_eq!(px((640.0, 360.0)), Some((400, 256)));
        assert_eq!(px((1201.9, 719.9)), Some((799, 511)));
        assert_eq!(px((76.0, 360.0)), None);
        assert_eq!(px((1202.0, 360.0)), None);
        // The same window at a whole scale: 1×, bars of 240 and 104.
        let whole = console_px(WIDE, ScaleMode::Integer, &filled((640.0, 360.0)));
        assert_eq!(whole, Some((400, 256)));
        assert_eq!(
            console_px(WIDE, ScaleMode::Integer, &filled((100.0, 50.0))),
            None
        );
    }

    #[test]
    fn the_letterbox_is_outside_the_frame() {
        for at in [
            (159.0, 500.0),
            (1760.0, 500.0),
            (900.0, 27.0),
            (900.0, 1052.0),
        ] {
            assert_eq!(
                console_px(WIDE, ScaleMode::Integer, &over(at)),
                None,
                "{at:?}"
            );
        }
    }

    #[test]
    fn at_a_dpi_factor_of_1_75_the_mouse_is_placed_in_physical_pixels() {
        // A 2560 × 1440 screen at 175 %: 1462.857… × 822.857… logical
        // pixels. Physically `WIDE` fits at 2x: 1600 × 1024, bars of 480
        // and 208.
        let scaled = |at: (f32, f32)| Reading {
            at,
            window: (2560.0 / 1.75, 1440.0 / 1.75),
            dpi: 1.75,
            ..Reading::default()
        };
        assert_eq!(
            console_px(
                WIDE,
                ScaleMode::Integer,
                &scaled((480.5 / 1.75, 208.5 / 1.75))
            ),
            Some((0, 0))
        );
        // The middle of the window is the middle of the frame.
        assert_eq!(
            console_px(
                WIDE,
                ScaleMode::Integer,
                &scaled((1280.5 / 1.75, 720.5 / 1.75))
            ),
            Some((400, 256))
        );
        // The last physical pixel of the frame, and the first past it.
        let last = (2079.5 / 1.75, 1231.5 / 1.75);
        assert_eq!(
            console_px(WIDE, ScaleMode::Integer, &scaled(last)),
            Some((799, 511))
        );
        assert_eq!(
            console_px(WIDE, ScaleMode::Integer, &scaled((2080.5 / 1.75, 700.0))),
            None
        );
        assert_eq!(
            console_px(WIDE, ScaleMode::Integer, &scaled((479.5 / 1.75, 400.0))),
            None
        );
    }

    #[test]
    fn before_the_first_game_frame_there_is_no_pointer() {
        let mut reader = PointerReader::new(120.0);
        let press = Reading {
            pressed: true,
            down: true,
            wheel: 120.0,
            ..over((900.0, 500.0))
        };
        assert_eq!(reader.events(None, &press), []);
    }

    /// The sideways wheel keeps its own rest: a trackpad's small steps
    /// add up to a notch, and the wheel's own notches are untouched.
    #[test]
    fn the_sideways_wheel_turns_in_its_own_notches_after_the_wheels() {
        use RawInputEvent::WheelX;
        let mut reader = PointerReader::new(120.0);
        let mut turn = |wheel, wheel_x| {
            let reading = Reading {
                wheel,
                wheel_x,
                ..over((161.0, 29.0))
            };
            reader.events(DRAWN, &reading)
        };
        assert_eq!(turn(0.0, 240.0), [moved(0, 0), WheelX(2)]);
        assert_eq!(turn(0.0, -80.0), [], "part of a notch");
        assert_eq!(turn(0.0, -80.0), [WheelX(-1)]);
        assert_eq!(turn(120.0, 0.0), [Wheel(1)], "the wheel alone");
        assert_eq!(turn(-120.0, 160.0), [Wheel(-1), WheelX(1)]);
    }

    #[test]
    fn the_place_is_sent_when_its_console_pixel_changes() {
        let mut reader = PointerReader::new(120.0);
        let mut at = |x, y| reader.events(DRAWN, &over((x, y)));
        assert_eq!(at(161.0, 29.0), [moved(0, 0)]);
        assert_eq!(at(161.5, 29.5), [], "the same console pixel");
        assert_eq!(at(165.0, 29.0), [moved(2, 0)]);
        assert_eq!(at(10.0, 10.0), [PointerLeft], "into the letterbox");
        assert_eq!(at(20.0, 10.0), [], "it left once");
        assert_eq!(at(165.0, 29.0), [moved(2, 0)], "back where it was");
    }

    #[test]
    fn a_press_and_a_release_in_one_frame_give_the_place_the_press_the_release() {
        let mut reader = PointerReader::new(120.0);
        let click = Reading {
            pressed: true,
            released: true,
            wheel: -120.0,
            ..over((961.0, 541.0))
        };
        assert_eq!(
            reader.events(DRAWN, &click),
            [moved(400, 256), PointerDown, PointerUp, Wheel(-1)]
        );
    }

    #[test]
    fn a_press_is_held_until_its_release_wherever_that_happens() {
        let mut reader = PointerReader::new(120.0);
        let press = Reading {
            pressed: true,
            down: true,
            ..over((961.0, 541.0))
        };
        assert_eq!(reader.events(DRAWN, &press), [moved(400, 256), PointerDown]);
        let held = Reading {
            down: true,
            ..over((10.0, 10.0))
        };
        assert_eq!(reader.events(DRAWN, &held), [PointerLeft]);
        let release = Reading {
            released: true,
            ..over((10.0, 10.0))
        };
        assert_eq!(
            reader.events(DRAWN, &release),
            [PointerUp],
            "in the letterbox"
        );
    }

    #[test]
    fn a_press_outside_the_frame_is_dropped_and_so_is_its_release() {
        let mut reader = PointerReader::new(120.0);
        let press = Reading {
            pressed: true,
            down: true,
            ..over((10.0, 10.0))
        };
        assert_eq!(reader.events(DRAWN, &press), []);
        let release = Reading {
            released: true,
            ..over((961.0, 541.0))
        };
        assert_eq!(reader.events(DRAWN, &release), [moved(400, 256)]);
    }

    #[test]
    fn a_release_never_reported_is_sent_once_the_button_is_up() {
        let mut reader = PointerReader::new(120.0);
        let press = Reading {
            pressed: true,
            down: true,
            ..over((961.0, 541.0))
        };
        let _ = reader.events(DRAWN, &press);
        assert_eq!(reader.events(DRAWN, &over((961.0, 541.0))), [PointerUp]);
        assert_eq!(reader.events(DRAWN, &over((961.0, 541.0))), []);
    }

    #[test]
    fn a_release_and_a_new_press_in_one_frame_end_the_old_press_first() {
        let mut reader = PointerReader::new(120.0);
        let press = Reading {
            pressed: true,
            down: true,
            ..over((961.0, 541.0))
        };
        let _ = reader.events(DRAWN, &press);
        let again = Reading {
            released: true,
            ..press
        };
        assert_eq!(reader.events(DRAWN, &again), [PointerUp, PointerDown]);
        let up = Reading {
            released: true,
            ..over((961.0, 541.0))
        };
        assert_eq!(reader.events(DRAWN, &up), [PointerUp]);
    }

    #[test]
    fn the_release_of_a_touch_is_followed_by_pointer_left() {
        let mut reader = PointerReader::new(120.0);
        let tap = Reading {
            pressed: true,
            released: true,
            touches: 1,
            wheel: 240.0,
            ..over((961.0, 541.0))
        };
        assert_eq!(
            reader.events(DRAWN, &tap),
            [
                moved(400, 256),
                PointerDown,
                PointerUp,
                Wheel(2),
                PointerLeft
            ]
        );
        // The next tap at the same place comes in again.
        assert_eq!(
            reader.events(DRAWN, &tap),
            [
                moved(400, 256),
                PointerDown,
                PointerUp,
                Wheel(2),
                PointerLeft
            ]
        );
        // A finger held, then lifted a frame later.
        let down = Reading {
            pressed: true,
            down: true,
            touches: 1,
            ..over((161.0, 29.0))
        };
        assert_eq!(reader.events(DRAWN, &down), [moved(0, 0), PointerDown]);
        let lifted = Reading {
            released: true,
            touches: 1,
            ..over((161.0, 29.0))
        };
        assert_eq!(reader.events(DRAWN, &lifted), [PointerUp, PointerLeft]);
    }

    #[test]
    fn a_mouse_release_keeps_its_hover() {
        let mut reader = PointerReader::new(120.0);
        let click = Reading {
            pressed: true,
            released: true,
            ..over((961.0, 541.0))
        };
        let _ = reader.events(DRAWN, &click);
        assert_eq!(reader.events(DRAWN, &over((961.0, 541.0))), []);
    }

    #[test]
    fn a_right_click_is_the_down_and_up_of_its_key_after_the_primarys() {
        let mut reader = PointerReader::new(120.0);
        let both = Reading {
            pressed: true,
            released: true,
            other_pressed: RIGHT,
            other_released: RIGHT,
            wheel: 120.0,
            ..over((961.0, 541.0))
        };
        assert_eq!(
            reader.events(DRAWN, &both),
            [
                moved(400, 256),
                PointerDown,
                PointerUp,
                down(Key::MouseRight),
                RawInputEvent::Up(Key::MouseRight),
                Wheel(1)
            ]
        );
    }

    #[test]
    fn each_other_button_is_held_until_its_release_wherever_that_happens() {
        let mut reader = PointerReader::new(120.0);
        let press = Reading {
            other_pressed: MIDDLE | FORWARD,
            other_down: MIDDLE | FORWARD,
            ..over((961.0, 541.0))
        };
        assert_eq!(
            reader.events(DRAWN, &press),
            [
                moved(400, 256),
                down(Key::MouseMiddle),
                down(Key::MouseForward)
            ]
        );
        let held = Reading {
            other_down: MIDDLE | FORWARD,
            ..over((10.0, 10.0))
        };
        assert_eq!(reader.events(DRAWN, &held), [PointerLeft]);
        // Forward let go in the letterbox; middle never reported let go.
        let forward_up = Reading {
            other_released: FORWARD,
            other_down: MIDDLE,
            ..over((10.0, 10.0))
        };
        assert_eq!(
            reader.events(DRAWN, &forward_up),
            [RawInputEvent::Up(Key::MouseForward)]
        );
        assert_eq!(
            reader.events(DRAWN, &over((10.0, 10.0))),
            [RawInputEvent::Up(Key::MouseMiddle)]
        );
        assert_eq!(reader.events(DRAWN, &over((10.0, 10.0))), []);
    }

    #[test]
    fn an_other_press_outside_the_frame_is_dropped_and_so_is_its_release() {
        let mut reader = PointerReader::new(120.0);
        let press = Reading {
            other_pressed: RIGHT,
            other_down: RIGHT,
            ..over((10.0, 10.0))
        };
        assert_eq!(reader.events(DRAWN, &press), []);
        let release = Reading {
            other_released: RIGHT,
            ..over((961.0, 541.0))
        };
        assert_eq!(reader.events(DRAWN, &release), [moved(400, 256)]);
        assert_eq!(reader.events(None, &press), [], "before the first frame");
    }

    #[test]
    fn an_other_release_and_a_new_press_in_one_frame_end_the_old_press_first() {
        let mut reader = PointerReader::new(120.0);
        let press = Reading {
            other_pressed: RIGHT,
            other_down: RIGHT,
            ..over((961.0, 541.0))
        };
        let _ = reader.events(DRAWN, &press);
        let again = Reading {
            other_released: RIGHT,
            ..press
        };
        assert_eq!(
            reader.events(DRAWN, &again),
            [RawInputEvent::Up(Key::MouseRight), down(Key::MouseRight)]
        );
    }

    #[test]
    fn the_side_buttons_are_the_last_two_bits() {
        const BACK: u8 = 4;
        let mut reading = Reading {
            other_pressed: RIGHT,
            other_down: RIGHT,
            ..Reading::default()
        };
        let side = SideMasks {
            pressed: 1,
            released: 2,
            down: 1 | 4,
        };
        side.put_in(&mut reading);
        assert_eq!(reading.other_pressed, RIGHT | BACK);
        assert_eq!(reading.other_released, FORWARD);
        assert_eq!(reading.other_down, RIGHT | BACK, "no bit past forward");
        assert_eq!(OTHER[2], Key::MouseBack);
        assert_eq!(OTHER[3], Key::MouseForward);
    }

    #[test]
    fn a_back_press_read_on_the_side_is_the_down_and_up_of_its_key() {
        let mut reader = PointerReader::new(120.0);
        let mut reading = over((961.0, 541.0));
        SideMasks {
            pressed: 1,
            released: 1,
            down: 0,
        }
        .put_in(&mut reading);
        assert_eq!(
            reader.events(DRAWN, &reading),
            [
                moved(400, 256),
                down(Key::MouseBack),
                RawInputEvent::Up(Key::MouseBack)
            ]
        );
    }

    #[test]
    fn macroquads_right_and_middle_are_the_first_two_bits() {
        assert_eq!(other_mask(|b| b == MouseButton::Right), RIGHT);
        assert_eq!(other_mask(|b| b == MouseButton::Middle), MIDDLE);
        assert_eq!(other_mask(|b| b == MouseButton::Left), 0);
        assert_eq!(OTHER.map(Key::is_mouse), [true; 4]);
    }

    /// The notches of `deltas` one after the other, on a wheel of `unit`.
    fn notches(unit: f32, deltas: &[f32]) -> Vec<i32> {
        let mut wheel = Notches::new(unit);
        deltas.iter().map(|&d| wheel.turn(d)).collect()
    }

    #[test]
    fn the_wheel_turns_in_whole_notches_of_each_platforms_unit() {
        // Windows: 120 a notch, and a fine wheel's 40s.
        assert_eq!(
            notches(120.0, &[120.0, -240.0, 40.0, 40.0, 40.0]),
            [1, -2, 0, 0, 1]
        );
        // Linux on X11: 1 a notch.
        assert_eq!(notches(1.0, &[1.0, -1.0, 3.0]), [1, -1, 3]);
        // macOS: a wheel's lines times 10, a trackpad's pixels.
        assert_eq!(
            notches(10.0, &[10.0, 3.5, 3.5, 3.5, -20.5]),
            [1, 0, 0, 1, -2]
        );
        // The web: about 100 a notch, a trackpad's small steps.
        assert_eq!(
            notches(100.0, &[100.0, -100.0, 30.0, 30.0, 30.0, 30.0]),
            [1, -1, 0, 0, 0, 1]
        );
    }

    #[test]
    fn the_wheels_rest_is_kept_and_turning_back_takes_it_away() {
        assert_eq!(notches(120.0, &[100.0, -100.0, 100.0, 100.0]), [0, 0, 0, 1]);
        assert_eq!(notches(120.0, &[-100.0, -100.0, -30.0]), [0, -1, 0]);
        assert_eq!(notches(120.0, &[f32::NAN, f32::INFINITY, 120.0]), [0, 0, 1]);
    }

    #[test]
    fn this_builds_notch_is_its_platforms() {
        let expected = if cfg!(target_arch = "wasm32") {
            100.0
        } else if cfg!(windows) {
            120.0
        } else if cfg!(target_os = "macos") {
            10.0
        } else {
            1.0
        };
        assert!((NOTCH - expected).abs() < f32::EPSILON);
        assert_eq!(PointerReader::default(), PointerReader::new(expected));
    }
}
