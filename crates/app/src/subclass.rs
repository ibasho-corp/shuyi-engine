//! The backend's own procedure in front of miniquad's on Windows
//! (ADR-0104): it subclasses miniquad's window once it exists, answers what
//! miniquad 0.4.11 handles wrong or not at all (a drop, the session's end),
//! and hands every other message on.

// The backend's `unsafe` (game ADR-0034, ADR-0104): the Win32 calls that
// find the window and swap its procedure.
#![allow(unsafe_code)]

#[cfg(test)]
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicPtr, Ordering};

use winapi::shared::minwindef::{BOOL, FALSE, LPARAM, LRESULT, TRUE, UINT, WPARAM};
use winapi::shared::windef::{HWND, HWND__};
use winapi::um::processthreadsapi::GetCurrentThreadId;
use winapi::um::shellapi::HDROP;
use winapi::um::winuser::{
    CallWindowProcW, EnumThreadWindows, GWLP_WNDPROC, GetClassNameW, SetWindowLongPtrW, WINDOWPOS,
    WM_DROPFILES, WM_ENDSESSION, WM_WINDOWPOSCHANGING, WNDPROC,
};

/// The class miniquad registers its main window under
/// (`src/native/windows.rs`, `create_window`).
const MINIQUAD_CLASS: &str = "MINIQUADAPP";
/// [`MINIQUAD_CLASS`] in UTF-16, as `GetClassNameW` writes it.
const MINIQUAD_CLASS_UTF16: [u16; MINIQUAD_CLASS.len()] = ascii_to_utf16(MINIQUAD_CLASS);

/// An ASCII string's UTF-16 units, one per byte.
const fn ascii_to_utf16<const N: usize>(text: &str) -> [u16; N] {
    let bytes = text.as_bytes();
    assert!(bytes.len() == N && text.is_ascii());
    let mut units = [0u16; N];
    let mut i = 0;
    while i < N {
        units[i] = bytes[i] as u16;
        i += 1;
    }
    units
}

/// Whether a window class's name, in UTF-16, is miniquad's: no `String`
/// made, since this runs for each window until miniquad's is found.
fn is_miniquad_class(units: &[u16]) -> bool {
    units == MINIQUAD_CLASS_UTF16
}

/// Whether miniquad's window has this module's procedure.
static INSTALLED: AtomicBool = AtomicBool::new(false);
/// miniquad's own procedure, which every other message goes on to.
static PREVIOUS: AtomicIsize = AtomicIsize::new(0);

/// Gives miniquad's window this module's procedure, once: the window is
/// made on this thread, before the first frame. The backend does it as it
/// starts, and each look for a drop.
pub(crate) fn install() {
    if INSTALLED.load(Ordering::Relaxed) {
        return;
    }
    let Some(hwnd) = miniquad_window() else {
        return;
    };
    install_on(hwnd);
    INSTALLED.store(true, Ordering::Relaxed);
}

/// Gives `hwnd`, a window of this thread, this module's procedure.
pub(crate) fn install_on(hwnd: HWND) {
    // SAFETY: `hwnd` is a live window of this thread, and `procedure` has
    // the signature of a window procedure.
    let mine: unsafe extern "system" fn(HWND, UINT, WPARAM, LPARAM) -> LRESULT = procedure;
    let previous = unsafe { SetWindowLongPtrW(hwnd, GWLP_WNDPROC, (mine as usize).cast_signed()) };
    PREVIOUS.store(previous, Ordering::Relaxed);
}

/// miniquad's main window, null until [`miniquad_window`] first finds it.
///
/// miniquad makes one window, on the game's thread, before the first
/// frame, and it lives for the whole run, so once found it is kept rather than looked for again every
/// frame. A miss is not kept: before miniquad has made its
/// window, the next call looks again.
static WINDOW: AtomicPtr<HWND__> = AtomicPtr::new(std::ptr::null_mut());

/// How many times [`miniquad_window`] has listed the thread's windows.
#[cfg(test)]
static ENUMERATIONS: AtomicUsize = AtomicUsize::new(0);

/// miniquad's main window, if this thread has made it: also the window
/// whose size the window's record reads (`crate::window`). The thread's
/// windows are listed only until it is found.
pub(crate) fn miniquad_window() -> Option<HWND> {
    cached(&WINDOW, enumerate)
}

/// The window `slot` holds, or else the one `search` finds, kept in `slot`
/// when it finds one.
fn cached(slot: &AtomicPtr<HWND__>, search: impl FnOnce() -> Option<HWND>) -> Option<HWND> {
    let kept = slot.load(Ordering::Relaxed);
    if !kept.is_null() {
        return Some(kept);
    }
    let found = search()?;
    slot.store(found, Ordering::Relaxed);
    Some(found)
}

/// Lists this thread's windows for miniquad's.
fn enumerate() -> Option<HWND> {
    #[cfg(test)]
    ENUMERATIONS.fetch_add(1, Ordering::Relaxed);
    let mut found: HWND = std::ptr::null_mut();
    // SAFETY: `find` reads `found` through the pointer it is handed, which
    // lives until `EnumThreadWindows` returns.
    unsafe {
        EnumThreadWindows(
            GetCurrentThreadId(),
            Some(find),
            std::ptr::from_mut(&mut found) as LPARAM,
        );
    }
    (!found.is_null()).then_some(found)
}

/// `EnumThreadWindows`'s callback: stops at miniquad's window and writes it
/// to the `HWND` that `found` points at.
unsafe extern "system" fn find(hwnd: HWND, found: LPARAM) -> BOOL {
    let mut class = [0u16; 64];
    // SAFETY: `class` holds as many units as it says.
    let len = unsafe { GetClassNameW(hwnd, class.as_mut_ptr(), 64) };
    let len = usize::try_from(len).unwrap_or(0);
    if !is_miniquad_class(&class[..len]) {
        return TRUE;
    }
    // SAFETY: `miniquad_window` hands a pointer to its `HWND`.
    unsafe { *(found as *mut HWND) = hwnd };
    FALSE
}

/// The window's procedure: a drop and the session's end are the backend's
/// (`crate::drops`, `crate::session_end`), every other message miniquad's,
/// but where the window goes when it fills the screen is
/// `crate::window::win32`'s to say first.
unsafe extern "system" fn procedure(
    hwnd: HWND,
    message: UINT,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let miniquad = |message, wparam, lparam| {
        // SAFETY: `PREVIOUS` holds the procedure `SetWindowLongPtrW` replaced,
        // a window procedure (or none, which `CallWindowProcW` refuses).
        unsafe {
            let previous: WNDPROC = std::mem::transmute(PREVIOUS.load(Ordering::Relaxed));
            CallWindowProcW(previous, hwnd, message, wparam, lparam)
        }
    };
    match message {
        WM_WINDOWPOSCHANGING => {
            // SAFETY: Windows passes this message a `WINDOWPOS` the procedure
            // may change, and `hwnd` is live.
            crate::window::win32::moving(hwnd, unsafe { &mut *(lparam as *mut WINDOWPOS) });
        }
        WM_DROPFILES => {
            // SAFETY: Windows hands a `WM_DROPFILES` its drop in `wparam`.
            unsafe { crate::drops::dropped(wparam as HDROP) };
            return 0;
        }
        // With a `wparam` of 0 another program refused, and the session
        // goes on.
        WM_ENDSESSION if wparam != 0 => {
            crate::session_end::ending(hwnd, |message| {
                miniquad(message, 0, 0);
            });
            return 0;
        }
        _ => {}
    }
    miniquad(message, wparam, lparam)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    use winapi::um::libloaderapi::GetModuleHandleW;
    use winapi::um::winuser::{
        CreateWindowExW, DefWindowProcW, DestroyWindow, RegisterClassW, WNDCLASSW,
        WS_OVERLAPPEDWINDOW,
    };

    fn utf16(text: &str) -> Vec<u16> {
        text.encode_utf16().collect()
    }

    /// A window of miniquad's class made on this thread, not shown.
    pub(crate) fn window() -> HWND {
        static CLASS: std::sync::Once = std::sync::Once::new();
        let class: Vec<u16> = utf16(MINIQUAD_CLASS).into_iter().chain([0]).collect();
        // SAFETY: a null name asks for this program's module; the class's
        // name is nul-terminated and outlives each call (Windows copies
        // it), and `DefWindowProcW` is a window procedure.
        let window = unsafe {
            let instance = GetModuleHandleW(std::ptr::null());
            CLASS.call_once(|| {
                let mut description: WNDCLASSW = std::mem::zeroed();
                description.lpfnWndProc = Some(DefWindowProcW);
                description.hInstance = instance;
                description.lpszClassName = class.as_ptr();
                assert_ne!(RegisterClassW(&raw const description), 0);
            });
            CreateWindowExW(
                0,
                class.as_ptr(),
                class.as_ptr(),
                WS_OVERLAPPEDWINDOW,
                0,
                0,
                100,
                100,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                instance,
                std::ptr::null_mut(),
            )
        };
        assert!(!window.is_null());
        window
    }

    #[test]
    fn the_class_comparison_matches_miniquads_name_only() {
        assert!(is_miniquad_class(&utf16(MINIQUAD_CLASS)));
        assert!(!is_miniquad_class(&utf16("SHUYIAPP___")));
        assert!(!is_miniquad_class(&utf16("MINIQUAD")));
        assert!(!is_miniquad_class(&utf16("MINIQUADAPPX")));
        assert!(!is_miniquad_class(&[]));
    }

    #[test]
    fn a_found_window_is_kept_and_a_miss_is_looked_for_again() {
        let slot = AtomicPtr::new(std::ptr::null_mut());
        let mut searches = 0;
        for _ in 0..3 {
            let found = cached(&slot, || {
                searches += 1;
                None
            });
            assert_eq!(found, None);
        }
        assert_eq!(searches, 3, "a miss is looked for again");
        let window: HWND = std::ptr::NonNull::dangling().as_ptr();
        for _ in 0..100 {
            let found = cached(&slot, || {
                searches += 1;
                Some(window)
            });
            assert_eq!(found, Some(window));
        }
        assert_eq!(searches, 4, "once found, the window is kept");
    }

    /// The real lookup on a window of miniquad's class made on this thread:
    /// the thread's windows are listed while none is found, and once only
    /// after (the only test that calls [`miniquad_window`], since the
    /// window it finds is kept for the process).
    #[test]
    fn the_thread_s_windows_are_listed_until_miniquads_is_found() {
        let before = ENUMERATIONS.load(Ordering::Relaxed);
        assert_eq!(miniquad_window(), None);
        assert_eq!(miniquad_window(), None);
        assert_eq!(ENUMERATIONS.load(Ordering::Relaxed) - before, 2);

        let window = window();
        let before = ENUMERATIONS.load(Ordering::Relaxed);
        for _ in 0..100 {
            assert_eq!(miniquad_window(), Some(window));
        }
        assert_eq!(ENUMERATIONS.load(Ordering::Relaxed) - before, 1);
        // SAFETY: the window is this thread's, and nothing uses it after.
        unsafe { DestroyWindow(window) };
    }
}
