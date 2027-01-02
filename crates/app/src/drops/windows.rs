//! Drops on Windows, read by the backend itself (ADR-0104).
//!
//! miniquad 0.4.11 reads a `WM_DROPFILES` with `std::fs::read(..).unwrap()`,
//! so a dropped folder panics inside its window procedure, and it never
//! calls `files_dropped_event`, so macroquad never sees a drop there at
//! all. The backend's own procedure ([`subclass`]) hands the message here
//! (miniquad never sees it): each path is read with [`super::read`], which
//! leaves out a folder or a file it can't read, and the files are kept
//! until the next [`take`].

// The backend's `unsafe` (game ADR-0034, ADR-0104): the Win32 calls that
// read the drop's paths.
#![allow(unsafe_code)]

use std::path::PathBuf;
use std::sync::Mutex;

use winapi::um::shellapi::{DragFinish, DragQueryFileW, HDROP};

use super::Raw;
use crate::subclass;

/// The files dropped since the last [`take`].
static PENDING: Mutex<Vec<Raw>> = Mutex::new(Vec::new());

/// The files dropped since the last call, subclassing miniquad's window
/// first if it isn't yet.
pub(crate) fn take() -> Vec<Raw> {
    subclass::install();
    let mut pending = PENDING
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    std::mem::take(&mut *pending)
}

/// Reads the files of `hdrop`, and frees it.
///
/// # Safety
///
/// `hdrop` is the drop of a `WM_DROPFILES` not yet finished.
pub(crate) unsafe fn dropped(hdrop: HDROP) {
    // SAFETY: the caller's.
    let files = super::read(unsafe { paths(hdrop) });
    // SAFETY: the drop is read, and `DragFinish` frees it once.
    unsafe { DragFinish(hdrop) };
    PENDING
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .extend(files);
}

/// Each path of the drop, however long.
///
/// # Safety
///
/// `hdrop` is the drop of a `WM_DROPFILES` not yet finished.
unsafe fn paths(hdrop: HDROP) -> Vec<PathBuf> {
    use std::os::windows::ffi::OsStringExt;
    // SAFETY: `u32::MAX` asks the drop for its count.
    let count = unsafe { DragQueryFileW(hdrop, u32::MAX, std::ptr::null_mut(), 0) };
    (0..count)
        .filter_map(|i| {
            // SAFETY: a null buffer asks the path's length, without its nul.
            let len = unsafe { DragQueryFileW(hdrop, i, std::ptr::null_mut(), 0) };
            let mut path = vec![0u16; usize::try_from(len).ok()? + 1];
            let size = u32::try_from(path.len()).ok()?;
            // SAFETY: `path` holds `size` units.
            let written = unsafe { DragQueryFileW(hdrop, i, path.as_mut_ptr(), size) };
            path.truncate(usize::try_from(written).ok()?);
            (!path.is_empty()).then(|| PathBuf::from(std::ffi::OsString::from_wide(&path)))
        })
        .collect()
}
