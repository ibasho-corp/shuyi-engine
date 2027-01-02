//! The graphics chip's time on the frame rate line (ticket 4631), in a
//! window: a game that lays as many see-through rectangles over the whole
//! frame as its first argument says (none unless given), first with the
//! line off, then with it on. It prints what it measured and ends:
//!
//! ```text
//! cargo run --release -p shuyi-app --example gpu_time -- 400
//! 400 layers: 73 fps with the line off, 87 fps with it on, gpu 12227 µs, 0 errors of OpenGL
//! ```
//!
//! It exits 1 at an error of OpenGL's while the line is on, or a time of 0.
//! A chip without timer queries has no time, which is no failure.

use std::process::ExitCode;
use std::sync::atomic::{AtomicBool, Ordering};

use shuyi_assets::bundle::Layer as Files;
use shuyi_assets::keymap::UiAction;
use shuyi_platform::{AppInfo, BasicGame};
use shuyi_ui::Ctx;
use shuyi_ui::basic::BasicData;
use shuyi_ui::frame::glyph_buffer::GlyphBuffer;
use shuyi_ui::frame::{Layer, Overlay, Rgb};
use shuyi_ui::frame_cap::FrameCap;
use shuyi_ui::screen::{FrameInput, Screen, Transition};

include!("../../ui/src/basic/template_files.rs");

type Data = BasicData<UiAction>;

/// How long the line is off, and then on, in milliseconds: on, a whole
/// second is measured in it, on a slow machine too.
const PHASE_MS: u64 = 4_000;

/// Whether what was measured is wrong.
static FAILED: AtomicBool = AtomicBool::new(false);

/// The one screen.
struct Load {
    layers: u32,
    /// The frames played, so that each differs from the last.
    frames: u32,
    /// When it began, and when the line was turned on.
    began: Option<u64>,
    on: Option<u64>,
    /// The frames a second with the line off.
    fps_off: u16,
    /// The errors of OpenGL's while the line is on.
    errors: u32,
}

impl Screen<Data> for Load {
    fn name(&self) -> &'static str {
        "load"
    }

    fn update(&mut self, ctx: &mut Ctx<Data>, _: &FrameInput<UiAction>) -> Transition<Data> {
        self.frames += 1;
        // At rest it would show 20 frames a second.
        ctx.keep_awake();
        let now = ctx.clock_ms();
        let errors = gl_errors();
        let (fps, gpu_us) = ctx.pacing().map_or((0, None), |p| (p.fps, p.gpu_us));
        let Some(on) = self.on else {
            let began = *self.began.get_or_insert_with(|| {
                ctx.preview_settings(|s| s.frame_cap = FrameCap::Off);
                now
            });
            if now - began >= PHASE_MS {
                self.fps_off = fps;
                self.on = Some(now);
                ctx.preview_settings(|s| s.show_frame_rate = true);
            }
            return Transition::None;
        };
        self.errors += errors;
        if now - on < PHASE_MS {
            return Transition::None;
        }
        let gpu = gpu_us.map_or_else(|| "no gpu time".to_owned(), |us| format!("gpu {us} µs"));
        eprintln!(
            "{} layers: {} fps with the line off, {fps} fps with it on, {gpu}, {} errors of OpenGL",
            self.layers, self.fps_off, self.errors
        );
        FAILED.store(self.errors > 0 || gpu_us == Some(0), Ordering::Relaxed);
        Transition::Quit
    }

    fn draw(&self, _: &Ctx<Data>, buffer: &mut GlyphBuffer) {
        let whole = buffer.pixel_bounds();
        for layer in 0..self.layers {
            let [shade, ..] = (self.frames + layer).to_le_bytes();
            let color = Rgb::new(shade, 90, 160);
            buffer.add_overlay(Overlay::new(whole, color, Layer::Over).with_opacity(8));
        }
    }
}

/// The errors OpenGL has kept since the last call.
#[cfg(not(target_arch = "wasm32"))]
fn gl_errors() -> u32 {
    use macroquad::miniquad::gl;

    let mut errors = 0;
    // A context that is lost says so without end.
    while errors < 100 {
        // SAFETY: called within a frame, on the thread of the window's
        // context, and every OpenGL has the call.
        #[allow(unsafe_code)]
        let error = unsafe { gl::glGetError() };
        if error == 0 {
            break;
        }
        eprintln!("an error of OpenGL's: {error:#06x}");
        errors += 1;
    }
    errors
}

/// The web has no timer.
#[cfg(target_arch = "wasm32")]
fn gl_errors() -> u32 {
    0
}

/// How many layers the first argument asks for.
fn layers() -> u32 {
    let asked = std::env::args().nth(1);
    asked.and_then(|n| n.parse().ok()).unwrap_or(0)
}

fn main() -> ExitCode {
    let app = AppInfo::new("The graphics chip's time", "com.example.gpu-time", "0.1.0");
    let game = BasicGame::new(app, Files::table("files", GOOD), |_| {
        Box::new(Load {
            layers: layers(),
            frames: 0,
            began: None,
            on: None,
            fps_off: 0,
            errors: 0,
        })
    });
    shuyi_app::run_game(game);
    ExitCode::from(u8::from(FAILED.load(Ordering::Relaxed)))
}
