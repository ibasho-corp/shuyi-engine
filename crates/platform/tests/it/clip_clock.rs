//! A screen plays a clip on the game's clock in whole milliseconds
//! (`Ctx::clock_ms`, ADR-0198), with no conversion of its own: the time a
//! Harness waits is the time the clip has played (ticket 2173).

use std::any::Any;

use shuyi_assets::anim::{AnimationClip, ClipFrame, frame_at};
use shuyi_assets::image::{ImageInfo, ImageRect, ImageTable};
use shuyi_platform::harness::Harness;
use shuyi_ui::frame::glyph_buffer::{GlyphBuffer, Layer, Rect, Sprite};
use shuyi_ui::screen::{FrameInput, Screen, Transition};
use shuyi_ui::toy::{self, Action, Toy, ToyCtx};
use shuyi_ui::{Game, GameHooks};

/// A frame of the water clip: 16 pixels square, `column` across.
fn water(column: u32) -> ClipFrame<ImageRect> {
    let show = ImageRect {
        x: column * 16,
        y: 0,
        w: 16,
        h: 16,
    };
    ClipFrame { show, ms: 250 }
}

/// A screen showing a clip of three frames from the first frame it sees.
struct Water {
    clip: AnimationClip,
    /// The game's clock when the clip started.
    started_ms: Option<u64>,
    /// What it last passed to `frame_at`.
    elapsed_ms: u64,
}

impl Screen<Toy> for Water {
    fn name(&self) -> &'static str {
        "water"
    }

    fn update(&mut self, ctx: &mut ToyCtx, _: &FrameInput<Action>) -> Transition<Toy> {
        let now = ctx.clock_ms();
        let started = *self.started_ms.get_or_insert(now);
        self.elapsed_ms = now - started;
        Transition::None
    }

    fn draw(&self, _: &ToyCtx, buf: &mut GlyphBuffer) {
        let table = ImageTable::new([("water.png", ImageInfo::new(48, 16))].into());
        let image = table.id("water.png");
        let shown = frame_at(&self.clip, self.elapsed_ms);
        if let (Some(image), Some(shown)) = (image, shown) {
            let dest = Rect::new(0, 0, 16, 16);
            buf.add_sprite(Sprite::new(image, Rect::from(*shown), dest, Layer::Under));
        }
    }

    fn as_any(&self) -> Option<&dyn Any> {
        Some(self)
    }
}

#[test]
fn a_clip_plays_on_the_time_the_harness_waits_in_whole_milliseconds() {
    let clip = AnimationClip::new(vec![water(0), water(1), water(2)]);
    let screen = Water {
        clip,
        started_ms: None,
        elapsed_ms: 0,
    };
    let mut h = Harness::new(Game::new(
        toy::ctx(),
        Box::new(screen),
        GameHooks::default(),
    ));
    // The clip starts at the screen's first update.
    h.wait(0.25);
    let before = h.screen::<Water>().map(|w| (w.started_ms, w.elapsed_ms));
    let Some((Some(started), before)) = before else {
        panic!("the screen isn't shown, or hasn't updated");
    };
    let clock = h.ctx().clock_ms();
    assert_eq!(clock, started + before);
    h.wait(0.5);
    let Some(water) = h.screen::<Water>() else {
        panic!("the screen isn't shown");
    };
    assert_eq!(water.elapsed_ms, before + 500);
    assert_eq!(h.ctx().clock_ms(), clock + 500);
}
