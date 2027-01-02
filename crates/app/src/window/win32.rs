//! The window on Windows, through the system: its size, and full screen
//! and every other mode kept in the desktop's composition.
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
//! snipping tool, a notification, Alt+Tab) forces the window back. As
//! measured, a style other than a popup, or non-client rows past the
//! screen, change nothing; a client area larger than the screen stays
//! composed. So [`Composed`] makes the window [`BEYOND`] columns wider
//! and cuts them off with a window region, and [`filled`] is what the game
//! draws into: the screen, without them. They are on the right, where
//! neither OpenGL's rows, counted from the bottom, nor the mouse, counted
//! from the top left, move.
//!
//! **Every window.** Windows may still show a composed window's buffers
//! itself, on a plane of the display's, and go back and forth as it likes.
//! At each change an NVIDIA driver was seen to show one or two frames older
//! than the last, a window that fills the screen and any other alike. A
//! layered window (`WS_EX_LAYERED`), fully opaque, is always composed, and
//! never went back. So [`Composed`] layers the window, whatever its mode.

// The backend's `unsafe` (game ADR-0034, ADR-0104): Win32 calls that read
// the window's rectangles and style, and set its rectangle and region.
#![allow(unsafe_code)]

use std::sync::atomic::{AtomicPtr, Ordering};

use winapi::shared::minwindef::{LPARAM, LRESULT, WPARAM};
use winapi::shared::windef::{HHOOK__, HWND, RECT};
use winapi::um::processthreadsapi::GetCurrentThreadId;
use winapi::um::wingdi::{CreateRectRgn, DeleteObject};
use winapi::um::winuser::{
    CBT_CREATEWNDW, CallNextHookEx, GWL_EXSTYLE, GWL_STYLE, GetClientRect, GetSystemMetrics,
    GetWindowLongPtrW, GetWindowRect, HCBT_CREATEWND, IsIconic, LWA_ALPHA, SM_CXSCREEN,
    SM_CYSCREEN, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, SetLayeredWindowAttributes,
    SetWindowLongPtrW, SetWindowPos, SetWindowRgn, SetWindowsHookExW, UnhookWindowsHookEx, WH_CBT,
    WINDOWPOS, WS_EX_LAYERED, WS_POPUP,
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
    let hwnd = crate::subclass::miniquad_window()?;
    let client = read(hwnd, GetClientRect)?;
    let client = (client.w, client.h);
    Some(picture(style_of(hwnd), client, screen()).unwrap_or(client))
}

/// The screen's size in device pixels while the window fills it, `None`
/// for a window that doesn't.
pub(crate) fn filled() -> Option<(i32, i32)> {
    let hwnd = crate::subclass::miniquad_window()?;
    let client = read(hwnd, GetClientRect)?;
    picture(style_of(hwnd), (client.w, client.h), screen())
}

/// The hook of [`open_composed`], null when there is none.
static OPENING: AtomicPtr<HHOOK__> = AtomicPtr::new(std::ptr::null_mut());

/// Makes the window miniquad is about to open on this thread, which fills
/// the screen, one that stays composed from the start: a driver takes a
/// window of exactly the screen before the first frame, where [`Composed`]
/// first sees it. Windows hands a hook a window's first rectangle to
/// change (`HCBT_CREATEWND`).
pub(crate) fn open_composed() {
    // SAFETY: `opening` is a hook procedure of this program, for this
    // thread alone, and it takes itself off.
    let hook = unsafe {
        SetWindowsHookExW(
            WH_CBT,
            Some(opening),
            std::ptr::null_mut(),
            GetCurrentThreadId(),
        )
    };
    OPENING.store(hook, Ordering::Relaxed);
}

/// [`open_composed`]'s hook: widens the first window made that fills the
/// screen, and takes itself off.
unsafe extern "system" fn opening(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code == HCBT_CREATEWND {
        // SAFETY: for this code Windows passes a `CBT_CREATEWNDW` whose
        // `CREATESTRUCTW` the hook may change.
        let made = unsafe { &mut *(*(lparam as *const CBT_CREATEWNDW)).lpcs };
        let screen = screen();
        let window = Area {
            x: screen.x,
            y: screen.y,
            w: made.cx,
            h: made.cy,
        };
        let to = mended(made.style.cast_unsigned(), window, screen);
        if let Some(to) = to.filter(|_| window == screen) {
            (made.x, made.y, made.cx, made.cy) = (to.x, to.y, to.w, to.h);
            let hook = OPENING.swap(std::ptr::null_mut(), Ordering::Relaxed);
            // SAFETY: the hook set in `open_composed`, taken off once.
            unsafe { UnhookWindowsHookEx(hook) };
            return 0;
        }
    }
    // SAFETY: what this hook was handed, passed on.
    unsafe { CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam) }
}

/// Before Windows moves or sizes `hwnd` to `to`: a window about to be made
/// exactly the screen is made wider instead. miniquad sets that size at
/// each change of mode, and again after a start in full screen, and a
/// driver takes the window if a slow frame (the game loading) follows.
pub(crate) fn moving(hwnd: HWND, to: &mut WINDOWPOS) {
    let asked = Area {
        x: to.x,
        y: to.y,
        w: to.cx,
        h: to.cy,
    };
    let screen = screen();
    if to.flags & (SWP_NOSIZE | SWP_NOMOVE) == 0
        && asked == screen
        && let Some(wider) = mended(style_of(hwnd), asked, screen)
    {
        to.cx = wider.w;
    }
}

/// Whether `hwnd` is layered.
fn is_layered(hwnd: HWND) -> bool {
    // SAFETY: `hwnd` is a live window of this thread.
    let style = unsafe { GetWindowLongPtrW(hwnd, GWL_EXSTYLE) };
    style & WS_EX_LAYERED.cast_signed() as isize != 0
}

/// Makes `hwnd` a layered window, fully opaque: one Windows always
/// composes.
fn layer(hwnd: HWND) {
    if is_layered(hwnd) {
        return;
    }
    // SAFETY: as above. A layered window shows nothing until it is told how
    // opaque it is, so both are done together.
    unsafe {
        let style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        SetWindowLongPtrW(
            hwnd,
            GWL_EXSTYLE,
            style | WS_EX_LAYERED.cast_signed() as isize,
        );
        SetLayeredWindowAttributes(hwnd, 0, u8::MAX, LWA_ALPHA);
    }
}

/// Keeps the window in the desktop's composition.
#[derive(Debug, Default)]
pub(crate) struct Composed {
    /// Whether the window has the region that cuts it to the screen.
    cut: bool,
}

impl Composed {
    /// Layers the window, makes one that fills the screen exactly the one
    /// that drivers leave composed, and takes the region off one that no longer fills it.
    /// Asked before each frame is drawn, since miniquad carries a change of
    /// mode out later than it is asked, just before the next frame.
    pub(crate) fn keep(&mut self) {
        if let Some(hwnd) = crate::subclass::miniquad_window() {
            self.keep_window(hwnd);
        }
    }

    /// [`keep`](Self::keep) on `hwnd`.
    fn keep_window(&mut self, hwnd: HWND) {
        layer(hwnd);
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
        let Some(window) = read(hwnd, GetWindowRect) else {
            return;
        };
        let to = mended(style, window, screen);
        if to.is_none() && self.cut {
            return;
        }
        let to = to.unwrap_or(window);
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
    use winapi::um::winuser::{
        CreateWindowExW, DestroyWindow, GetLayeredWindowAttributes, GetWindowRgnBox, WS_CAPTION,
        WS_SYSMENU, WS_VISIBLE,
    };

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

    /// A popup of exactly the screen's size is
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

    /// The size of `hwnd`'s region, `None` without one.
    fn region(hwnd: HWND) -> Option<(i32, i32)> {
        read(hwnd, GetWindowRgnBox).map(|cut| (cut.w, cut.h))
    }

    /// How opaque `hwnd` is, `None` for a window that isn't layered.
    fn opacity(hwnd: HWND) -> Option<u8> {
        let (mut alpha, mut flags) = (0, 0);
        // SAFETY: a live window of this thread, and null where null is
        // allowed.
        let told = unsafe {
            GetLayeredWindowAttributes(hwnd, std::ptr::null_mut(), &raw mut alpha, &raw mut flags)
        };
        (is_layered(hwnd) && told != 0 && flags & LWA_ALPHA != 0).then_some(alpha)
    }

    /// The whole path on a real window, never shown: opened to fill the
    /// screen, put back to exactly the screen as miniquad does, and made a
    /// window again.
    #[test]
    fn a_real_window_opens_and_stays_wider_than_the_screen_and_cut_to_it() {
        let screen = screen();
        let class: Vec<u16> = "STATIC\0".encode_utf16().collect();
        open_composed();
        // SAFETY: a system class, its name nul-terminated, and null where
        // null is allowed.
        let hwnd = unsafe {
            CreateWindowExW(
                0,
                class.as_ptr(),
                class.as_ptr(),
                WS_POPUP,
                0,
                0,
                screen.w,
                screen.h,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            )
        };
        assert!(!hwnd.is_null());
        assert_eq!(read(hwnd, GetWindowRect), Some(screen.filling()));
        assert!(OPENING.load(Ordering::Relaxed).is_null(), "the hook is off");

        let mut composed = Composed::default();
        assert_eq!(opacity(hwnd), None);
        composed.keep_window(hwnd);
        assert_eq!(region(hwnd), Some((screen.w, screen.h)));
        assert_eq!(opacity(hwnd), Some(u8::MAX));

        // SAFETY: the window is this thread's, here and below.
        unsafe {
            let quiet = SWP_NOZORDER | SWP_NOACTIVATE;
            let none = std::ptr::null_mut();
            SetWindowPos(hwnd, none, 0, 0, screen.w, screen.h, quiet);
        }
        composed.keep_window(hwnd);
        assert_eq!(read(hwnd, GetWindowRect), Some(screen.filling()));
        assert_eq!(region(hwnd), Some((screen.w, screen.h)));

        // What miniquad asks is widened before Windows does it; a move
        // alone, or a window's size, is left as it is.
        let widened = |cx: i32, flags: u32| {
            // SAFETY: a `WINDOWPOS` is plain numbers and pointers.
            let mut to: WINDOWPOS = unsafe { std::mem::zeroed() };
            (to.cx, to.cy, to.flags) = (cx, screen.h, flags);
            moving(hwnd, &mut to);
            to.cx
        };
        assert_eq!(widened(screen.w, 0), screen.filling().w);
        assert_eq!(widened(screen.w, SWP_NOSIZE), screen.w);
        assert_eq!(widened(500, 0), 500);

        // SAFETY: as above.
        unsafe { SetWindowLongPtrW(hwnd, GWL_STYLE, isize::try_from(WINDOWED).unwrap()) };
        composed.keep_window(hwnd);
        assert_eq!(region(hwnd), None);
        assert_eq!(opacity(hwnd), Some(u8::MAX), "a window is layered too");
        assert_eq!(widened(screen.w, 0), screen.w);
        // SAFETY: as above; nothing uses it after.
        unsafe { DestroyWindow(hwnd) };
    }
}
