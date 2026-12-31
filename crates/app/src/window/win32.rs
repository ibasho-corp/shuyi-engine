//! The window on Windows, through the system: its size, and full screen
//! kept in the desktop's composition.
//!
//! **Its size.** miniquad 0.4.11 keeps the framebuffer's size as the client
//! area divided by the display's scale, cut to a whole number, then
//! multiplied back (`update_dimensions`): at 175 % a client area 1550 pixels
//! wide reads as 1548. A record of that size would shrink the window a
//! little at every launch, so the record reads the client area itself.
//!
//! **Full screen.** miniquad fills the screen with a popup window of exactly
//! its size. Graphics drivers take an OpenGL window whose client area is
//! exactly the screen out of the desktop's composition: the desktop then
//! holds an old frame of the game or none, and shows it as an overlay (the
//! snipping tool, a notification, Alt+Tab) forces the window back. Measured
//! in ticket 4647: a style other than a popup, or non-client rows past the
//! screen, change nothing; a client area larger than the screen stays
//! composed. So [`Composed`] makes the window [`BEYOND`] columns wider
//! and cuts them off with a window region, and [`filled`] is what the game
//! draws into: the screen, without them. They are on the right, where
//! neither OpenGL's rows, counted from the bottom, nor the mouse, counted
//! from the top left, move.

// The backend's `unsafe` (game ADR-0034, ADR-0104): Win32 calls that read
// the window's rectangles and style, and set its rectangle and region.
#![allow(unsafe_code)]

use winapi::shared::windef::{HWND, RECT};
use winapi::um::wingdi::{CreateRectRgn, DeleteObject};
use winapi::um::winuser::{
    GWL_STYLE, GetClientRect, GetSystemMetrics, GetWindowLongPtrW, GetWindowRect, IsIconic,
    SM_CXSCREEN, SM_CYSCREEN, SWP_NOACTIVATE, SWP_NOZORDER, SetWindowPos, SetWindowRgn, WS_POPUP,
};

/// How many columns the window that fills the screen has past the screen's
/// right edge.
const BEYOND: i32 = 2;

/// A rectangle in device pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Area {
    x: i32,
    y: i32,
    w: i32,
    h: i32,
}

impl Area {
    const fn of(rect: RECT) -> Self {
        Self {
            x: rect.left,
            y: rect.top,
            w: rect.right - rect.left,
            h: rect.bottom - rect.top,
        }
    }

    /// The window that fills the screen `self` and stays composed.
    const fn filling(self) -> Self {
        Self {
            w: self.w + BEYOND,
            ..self
        }
    }
}

/// What the picture of a window of this `style` and client area is, on the
/// screen `screen`: the screen's size if the window is the one that fills
/// it, `None` for any other window, whose picture is its client area.
fn picture(style: u32, client: (i32, i32), screen: Area) -> Option<(i32, i32)> {
    let filling = screen.filling();
    (style & WS_POPUP != 0 && client == (filling.w, filling.h)).then_some((screen.w, screen.h))
}

/// Where a window of this `style` at `window` must go to fill `screen` and
/// stay composed: `None` if it is there, or doesn't fill the screen.
/// miniquad gives a window that fills the screen, and no other, the popup
/// style.
fn mended(style: u32, window: Area, screen: Area) -> Option<Area> {
    let filling = screen.filling();
    (style & WS_POPUP != 0 && window != filling).then_some(filling)
}

/// The screen miniquad fills: the primary one.
fn screen() -> Area {
    // SAFETY: a call with no pointer, which can't fail for these two.
    let (w, h) = unsafe { (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN)) };
    Area { x: 0, y: 0, w, h }
}

/// `hwnd`'s style.
fn style_of(hwnd: HWND) -> u32 {
    // SAFETY: `hwnd` is a live window of this thread.
    let style = unsafe { GetWindowLongPtrW(hwnd, GWL_STYLE) };
    // A style is 32 bits, whatever the pointer's size.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let style = style as u32;
    style
}

/// The rectangle `read` writes for `hwnd`, if the system answers.
fn read(hwnd: HWND, read: unsafe extern "system" fn(HWND, *mut RECT) -> i32) -> Option<Area> {
    let mut rect = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    // SAFETY: `hwnd` is a live window of this thread, and `rect` is a
    // `RECT` it may write.
    (unsafe { read(hwnd, &raw mut rect) } != 0).then(|| Area::of(rect))
}

/// The size of what is drawn in miniquad's window, in device pixels, if the
/// window exists and the system answers: its client area, or the screen's
/// size when it fills the screen.
pub(crate) fn client_size() -> Option<(i32, i32)> {
    let hwnd = crate::drops::miniquad_window()?;
    let client = read(hwnd, GetClientRect)?;
    let client = (client.w, client.h);
    Some(picture(style_of(hwnd), client, screen()).unwrap_or(client))
}

/// The screen's size in device pixels while the window fills it, `None`
/// for a window that doesn't.
pub(crate) fn filled() -> Option<(i32, i32)> {
    let hwnd = crate::drops::miniquad_window()?;
    let client = read(hwnd, GetClientRect)?;
    picture(style_of(hwnd), (client.w, client.h), screen())
}

/// Keeps the window that fills the screen in the desktop's composition.
#[derive(Debug, Default)]
pub(crate) struct Composed {
    /// Whether the window has the region that cuts it to the screen.
    cut: bool,
}

impl Composed {
    /// Makes a window that fills the screen exactly the one that stays
    /// composed, and takes the region off one that no longer fills it.
    /// Asked before each frame is drawn, since miniquad carries a change of
    /// mode out later than it is asked, just before the next frame: so no
    /// frame is shown in a window the driver would take.
    pub(crate) fn keep(&mut self) {
        let Some(hwnd) = crate::drops::miniquad_window() else {
            return;
        };
        // SAFETY: `hwnd` is a live window of this thread.
        if unsafe { IsIconic(hwnd) } != 0 {
            return;
        }
        let (style, screen) = (style_of(hwnd), screen());
        if style & WS_POPUP == 0 {
            if std::mem::take(&mut self.cut) {
                // SAFETY: as above; a null region is none.
                unsafe { SetWindowRgn(hwnd, std::ptr::null_mut(), 1) };
            }
            return;
        }
        let window = read(hwnd, GetWindowRect);
        let Some(to) = window.and_then(|window| mended(style, window, screen)) else {
            return;
        };
        // SAFETY: as above. The system owns the region once it is set, and
        // it is deleted here if it wasn't.
        unsafe {
            let region = CreateRectRgn(0, 0, screen.w, screen.h);
            if SetWindowRgn(hwnd, region, 0) == 0 {
                DeleteObject(region.cast());
            }
            let quiet = SWP_NOZORDER | SWP_NOACTIVATE;
            SetWindowPos(hwnd, std::ptr::null_mut(), to.x, to.y, to.w, to.h, quiet);
        }
        self.cut = true;
    }
}

#[cfg(test)]
mod tests {
    use winapi::um::winuser::{WS_CAPTION, WS_SYSMENU, WS_VISIBLE};

    use super::*;

    /// miniquad's two styles (`get_win_style`).
    const FULL: u32 = WS_POPUP | WS_SYSMENU | WS_VISIBLE;
    const WINDOWED: u32 = WS_CAPTION | WS_SYSMENU;

    const fn area(x: i32, y: i32, w: i32, h: i32) -> Area {
        Area { x, y, w, h }
    }

    /// The primary screen, a small one, and ones left of it and above it.
    const SCREENS: [Area; 4] = [
        area(0, 0, 2560, 1600),
        area(0, 0, 1366, 768),
        area(-1920, 0, 1920, 1080),
        area(300, -1080, 1920, 1080),
    ];

    /// The guard of ticket 4647: a popup of exactly the screen's size is
    /// what drivers take out of the desktop's composition.
    #[test]
    fn a_window_that_fills_the_screen_is_never_exactly_the_screen() {
        for screen in SCREENS {
            let to = mended(FULL, screen, screen).expect("an exact window is mended");
            assert_ne!((to.w, to.h), (screen.w, screen.h));
            // It starts at the screen's corner and covers all of it.
            assert_eq!((to.x, to.y), (screen.x, screen.y));
            assert!(to.w > screen.w && to.h >= screen.h);
            // Once there it is left alone.
            assert_eq!(mended(FULL, to, screen), None);
        }
    }

    #[test]
    fn a_window_of_an_older_screen_size_is_mended_too() {
        let old = area(0, 0, 1920, 1080).filling();
        assert_eq!(mended(FULL, old, SCREENS[0]), Some(area(0, 0, 2562, 1600)));
    }

    #[test]
    fn a_window_that_does_not_fill_the_screen_is_left_alone() {
        for window in [SCREENS[0], area(100, 100, 800, 600)] {
            assert_eq!(mended(WINDOWED, window, SCREENS[0]), None);
        }
    }

    #[test]
    fn the_picture_of_a_window_that_fills_the_screen_is_the_screens_size() {
        for screen in SCREENS {
            let to = screen.filling();
            assert_eq!(
                picture(FULL, (to.w, to.h), screen),
                Some((screen.w, screen.h))
            );
        }
        // Its own client area is any other window's.
        let screen = SCREENS[0];
        assert_eq!(picture(FULL, (800, 600), screen), None);
        assert_eq!(picture(WINDOWED, (2562, 1600), screen), None);
    }
}
