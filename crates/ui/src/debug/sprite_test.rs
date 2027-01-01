//! The sprite test: one picture drawn as sprite items in each way a
//! [`Sprite`] can be, for checking by eye that a renderer draws them right
//! on a real window, a new backend, the web build or a console. The layout
//! is for a small picture, such as the engine's 16 × 16 test card
//! ([`raster::test_card`](crate::frame::raster::test_card)), on a console
//! at least 82 cells wide and 20 rows high.
//!
//! The game gives the id of a picture its bundle loads, and what to say
//! when it has none. The screen says what it shows as a [`SpriteTestView`]
//! and [`glyph::paint_sprite_test`](super::glyph::paint_sprite_test) draws
//! it.

use crate::prelude::*;

use shuyi_assets::image::{ImageId, ImageInfo};
use shuyi_assets::keymap::{ActionSet, UiAction};

use super::{help_line, key_span};
use crate::audio::MenuSound;
use crate::ctx::{Ctx, GameData};
use crate::frame::console::ConsoleSpec;
use crate::frame::glyph_buffer::{GlyphBuffer, Layer, PxRect, Rect, Sprite};
use crate::input::help_keys::key_name;
use crate::screen::{FrameInput, Screen, Transition};
use crate::text::StyledText;

/// Rows of the first line of pictures: its labels, and the pictures' top.
const ROW_A: (i32, i32) = (2, 3);
/// The same for the second line.
const ROW_B: (i32, i32) = (11, 12);
/// The biggest scale shown.
const BIG: i32 = 5;
/// Opacity of the see-through picture: half.
const HALF: u8 = 128;
/// Column of the picture drawn under the glyphs.
const UNDER_COL: i32 = 66;

/// One way the picture is drawn.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct SpriteShot {
    /// What it shows.
    pub label: String,
    /// The cell its label starts at.
    pub at: (i32, i32),
    /// The sprite, in console pixels.
    pub sprite: Sprite,
}

/// What the sprite test shows.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct SpriteTestView {
    /// Its title.
    pub title: String,
    /// The help line, each key in a key span.
    pub help: StyledText,
    /// What to say without a picture; then there are no shots.
    pub missing: Option<String>,
    /// The ways the picture is drawn, in drawing order.
    pub shots: Vec<SpriteShot>,
    /// The panel behind the see-through shot.
    pub panel: Rect,
    /// The lines printed over the shot under the glyphs.
    pub over_text: Vec<String>,
    /// The cell those lines start at.
    pub over_at: (i32, i32),
    /// The box drawn after every sprite, which cuts the last shot.
    pub text_box: Rect,
    /// The lines in that box.
    pub box_text: Vec<String>,
}

/// Shows a picture as sprites in each way one can be drawn; Cancel closes.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct SpriteTestScreen {
    /// The picture and its size; `None` if the game has none to show.
    card: Option<(ImageId, ImageInfo)>,
    /// What to say without it.
    missing: String,
}

impl SpriteTestScreen {
    /// Name reported by [`Screen::name`].
    pub const NAME: &str = "sprite_test";

    /// The test of `card`, a picture of the game's bundle and its size;
    /// `missing` is what it says without one.
    pub fn new(card: Option<(ImageId, ImageInfo)>, missing: String) -> Self {
        Self { card, missing }
    }

    /// What the screen shows on a console of `spec`, naming the key of the
    /// device used last.
    pub fn view<G: GameData>(&self, ctx: &Ctx<G>, spec: ConsoleSpec) -> SpriteTestView {
        let km = ctx.help_keys();
        let back = G::Action::for_ui(UiAction::Cancel).map(|a| key_span(&key_name(km, a)));
        SpriteTestView {
            // check-text: not player text (debug tools are English only)
            title: "Sprite test (debug)".to_owned(),
            // check-text: not player text (debug tools are English only)
            help: help_line(&[(back, "back")]),
            missing: self.card.is_none().then(|| self.missing.clone()),
            shots: self.card.map_or_else(Vec::new, |card| shots(card, spec)),
            panel: Rect::new(2, ROW_B.1, 14, 7),
            // check-text: not player text (debug tools are English only)
            over_text: [
                "The glyphs",
                "are drawn",
                "over this",
                "picture.",
                "♣♠♥♦≈•▲▼◄►",
            ]
            .map(str::to_owned)
            .to_vec(),
            over_at: (UNDER_COL, ROW_A.1),
            // Over the last picture's right half, from its third row down.
            text_box: Rect::new(27, ROW_B.1 + 3, 16, 4),
            // check-text: not player text (debug tools are English only)
            box_text: ["A text box", "drawn later"].map(str::to_owned).to_vec(),
        }
    }
}

/// The picture `card` in each way it is shown, on a console of `spec`.
fn shots((card, info): (ImageId, ImageInfo), spec: ConsoleSpec) -> Vec<SpriteShot> {
    let px = |v: u32| i32::try_from(v).unwrap_or(i32::MAX);
    let (width, height) = (px(info.width), px(info.height));
    let (cell_w, cell_h) = spec.cell_px();
    // A shot of the whole picture at `scale`, its top-left at cell `to`,
    // its label at cell `at`.
    let shot = |label: &str, at: (i32, i32), to: (i32, i32), scale: i32| {
        let dest: PxRect = Rect::new(
            to.0 * cell_w,
            to.1 * cell_h,
            width.saturating_mul(scale),
            height.saturating_mul(scale),
        );
        let whole = Rect::new(0, 0, width, height);
        SpriteShot {
            label: label.to_owned(),
            at,
            sprite: Sprite::new(card, whole, dest, Layer::Over),
        }
    };
    let first =
        |label: &str, col: i32, scale: i32| shot(label, (col, ROW_A.0), (col, ROW_A.1), scale);
    // check-text: not player text (debug tools are English only)
    let mut flipped = first("flipped", 32, BIG);
    flipped.sprite.flip_x = true;
    // The quarter is rounded up, so a picture one pixel across shows it.
    // check-text: not player text (debug tools are English only)
    let mut quarter = first("top-right quarter", 46, BIG);
    let (half_w, half_h) = (width - width / 2, height - height / 2);
    quarter.sprite.src = Rect::new(width - half_w, 0, half_w, half_h);
    // check-text: not player text (debug tools are English only)
    let mut under = first("under the glyphs", UNDER_COL, BIG);
    under.sprite.layer = Layer::Under;
    // Inside the panel's border, a cell clear of it on each side.
    // check-text: not player text (debug tools are English only)
    let mut half = shot("half opacity", (2, ROW_B.0), (4, ROW_B.1 + 1), BIG);
    half.sprite.opacity = HALF;
    vec![
        first("1x", 2, 1),
        first("3x", 8, 3),
        first("5x", 18, BIG),
        flipped,
        quarter,
        under,
        half,
        // check-text: not player text (debug tools are English only)
        shot(
            "cut by a box drawn after it",
            (22, ROW_B.0),
            (22, ROW_B.1 + 1),
            BIG,
        ),
    ]
}

impl<G: GameData> Screen<G> for SpriteTestScreen {
    fn name(&self) -> &'static str {
        Self::NAME
    }

    /// Cancel closes it.
    fn actions(&self) -> Option<Vec<G::Action>> {
        Some(crate::input::ui_actions(&[UiAction::Cancel]))
    }

    fn update(&mut self, ctx: &mut Ctx<G>, input: &FrameInput<G::Action>) -> Transition<G> {
        let cancel = |a: &G::Action| a.ui() == Some(UiAction::Cancel);
        if input.actions.iter().any(cancel) {
            ctx.audio.menu(MenuSound::Cancel);
            Transition::Pop
        } else {
            Transition::None
        }
    }

    fn draw(&self, ctx: &Ctx<G>, buf: &mut GlyphBuffer) {
        let view = self.view(ctx, buf.spec());
        super::glyph::paint_sprite_test(&ctx.palette, &view, buf);
    }

    /// Found by its type, so a test reads what it shows (`Harness::screen`).
    fn as_any(&self) -> Option<&dyn core::any::Any> {
        Some(self)
    }
}

#[cfg(test)]
mod tests;
