//! A game that saves only as it stops, in its window (ticket 4633): its
//! screen writes the key `screen` (`Screen::stopping`) and its hook the key
//! `hook` on `SystemEvent::QuitRequested`. It writes `playing` once it runs.
//! `tests/session_end.rs` ends it as the system does, and looks for both.
//! To try a sign-out by hand: start it, sign out of the computer, and look
//! for `p1-screen.ron` in the folder it prints.

use shuyi_assets::bundle::Layer;
use shuyi_assets::keymap::UiAction;
use shuyi_platform::{AppInfo, BasicGame, Storage as _, SystemEvent};
use shuyi_ui::Ctx;
use shuyi_ui::basic::BasicData;
use shuyi_ui::frame::glyph_buffer::GlyphBuffer;
use shuyi_ui::screen::{FrameInput, Screen, Transition};

include!("../../ui/src/basic/template_files.rs");

type Data = BasicData<UiAction>;

/// The one screen: it has played `frames` frames.
#[derive(Default)]
struct Play {
    frames: u32,
}

impl Screen<Data> for Play {
    fn name(&self) -> &'static str {
        "play"
    }

    fn update(&mut self, ctx: &mut Ctx<Data>, _: &FrameInput<UiAction>) -> Transition<Data> {
        self.frames += 1;
        if self.frames == 1 {
            write(ctx, "playing", "yes");
        }
        Transition::None
    }

    fn draw(&self, _: &Ctx<Data>, _: &mut GlyphBuffer) {}

    fn stopping(&mut self, ctx: &mut Ctx<Data>) {
        write(ctx, "screen", "saved");
    }
}

/// Keeps `text` under `key`, or ends the game: a test then sees no key.
fn write(ctx: &mut Ctx<Data>, key: &str, text: &str) {
    if let Err(e) = ctx.storage.write(key, text) {
        panic!("{key} not written: {e}");
    }
}

fn main() {
    let app = AppInfo::new("Stop and save", "com.example.stop-save", "0.1.0");
    let game = BasicGame::new(app, Layer::table("files", GOOD), |_| {
        Box::new(Play::default())
    })
    .on_system(|game, event| {
        if event == SystemEvent::QuitRequested {
            write(game.ctx_mut(), "hook", "saved");
        }
    });
    // The web keeps no folder of saves.
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(folder) = shuyi_app::storage::data_dir(game.storage_name()) {
        eprintln!("its saves are in {}", folder.display());
    }
    shuyi_app::run_game(game);
}
