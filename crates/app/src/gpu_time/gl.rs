//! OpenGL's timer queries, over `miniquad::gl`. miniquad's own
//! `ElapsedQuery` never gives a result (`WORKAROUNDS.md`).

// The backend's `unsafe` (game ADR-0034): OpenGL's calls.
#![allow(unsafe_code)]

use core::ffi::CStr;

use macroquad::miniquad::{Backend, gl};
use macroquad::window::get_internal_gl;

use super::{Ids, Queries, SLOTS, has_timer};

/// The extension that gives an OpenGL older than 3.3 the same calls.
const EXTENSION: &CStr = c"GL_ARB_timer_query";

/// The window's OpenGL context. Used only on macroquad's thread, within a
/// frame, where that context is the current one; and but for
/// [`supported`](Queries::supported), only once it said yes: miniquad panics
/// at a call the driver lacks.
#[derive(Debug, Default)]
pub(crate) struct Gl;

impl Queries for Gl {
    fn supported(&mut self) -> bool {
        // SAFETY: called on macroquad's thread, within a frame, and the
        // reference is dropped at once.
        let info = unsafe { get_internal_gl() }.quad_context.info();
        matches!(info.backend, Backend::OpenGl) && has_timer(&info.gl_version_string, names_it)
    }

    fn make(&mut self) -> Option<Ids> {
        let mut ids = [0; SLOTS];
        #[allow(clippy::cast_possible_truncation, clippy::cast_possible_wrap)] // a few
        let count = SLOTS as i32;
        // SAFETY: the context is current and has the call, and `ids` has room
        // for the `count` names written.
        unsafe { gl::glGenQueries(count, ids.as_mut_ptr()) };
        (!ids.contains(&0)).then_some(ids)
    }

    fn begin(&mut self, id: u32) {
        // SAFETY: the context is current and has the call; a wrong `id` is an
        // error of OpenGL's, not of memory.
        unsafe { gl::glBeginQuery(gl::GL_TIME_ELAPSED, id) };
    }

    fn end(&mut self) {
        // SAFETY: the context is current and has the call.
        unsafe { gl::glEndQuery(gl::GL_TIME_ELAPSED) };
    }

    fn answer(&mut self, id: u32) -> Option<u64> {
        let mut there = 0;
        // SAFETY: the context is current and has the call, which writes one
        // number into `there`.
        unsafe { gl::glGetQueryObjectiv(id, gl::GL_QUERY_RESULT_AVAILABLE, &raw mut there) };
        if there == 0 {
            return None;
        }
        let mut ns = 0;
        // SAFETY: as above, into `ns`. The answer is there, so it waits for
        // nothing.
        unsafe { gl::glGetQueryObjectui64v(id, gl::GL_QUERY_RESULT, &raw mut ns) };
        Some(ns)
    }

    fn delete(&mut self, ids: &Ids) {
        #[allow(clippy::cast_possible_truncation, clippy::cast_possible_wrap)] // a few
        let count = SLOTS as i32;
        // SAFETY: the context is current and has the call, which reads the
        // `count` names of `ids`.
        unsafe { gl::glDeleteQueries(count, ids.as_ptr()) };
    }
}

/// Whether the context, of `version`, names [`EXTENSION`]: one by one from
/// OpenGL 3.0 on, where a core context has no list, and in one list before,
/// where the call for one is missing.
fn names_it(version: (u32, u32)) -> bool {
    if version < (3, 0) {
        // SAFETY: the context is current, and every OpenGL has the call.
        return unsafe { text(gl::glGetString(gl::GL_EXTENSIONS)) }
            .is_some_and(|list| list.to_bytes().split(|b| *b == b' ').any(is_it));
    }
    let mut count = 0;
    // SAFETY: the context is current, every OpenGL has the call, and it
    // writes one number into `count`.
    unsafe { gl::glGetIntegerv(gl::GL_NUM_EXTENSIONS, &raw mut count) };
    (0..u32::try_from(count).unwrap_or(0)).any(|at| {
        // SAFETY: the context is current, and OpenGL 3.0 has the call.
        unsafe { text(gl::glGetStringi(gl::GL_EXTENSIONS, at)) }
            .is_some_and(|name| is_it(name.to_bytes()))
    })
}

/// Whether `name` is [`EXTENSION`].
fn is_it(name: &[u8]) -> bool {
    name == EXTENSION.to_bytes()
}

/// The text at `at`, one of OpenGL's own.
///
/// # Safety
///
/// `at` is null, or a text that ends with a nul and is never freed.
unsafe fn text(at: *const u8) -> Option<&'static CStr> {
    // SAFETY: the caller's.
    (!at.is_null()).then(|| unsafe { CStr::from_ptr(at.cast()) })
}
