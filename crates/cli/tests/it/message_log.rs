//! The player's message log as `frame-png` paints it (ticket 2766), in the
//! template's font: the box of its last lines, older ones dimmed, and the
//! history screen. Review a change with `cargo insta review`; the `.png`
//! beside the `.snap` is the picture.

use shuyi_assets::font::FontAtlasDef;
use shuyi_assets::image::ImageTable;
use shuyi_cli::codec::encode_png;
use shuyi_cli::frame_png::Painter;
use shuyi_ui::frame::color::{EngineColor, Palette};
use shuyi_ui::frame::glyph_buffer::{Cell, Rect};
use shuyi_ui::frame::{ConsoleSpec, GlyphBuffer, Rgb};
use shuyi_ui::message_log::{LogColor, LogLine, MessageLog};
use shuyi_ui::screens::log_history::LogHistory;
use shuyi_ui::toy::{self, ToyCtx};
use shuyi_ui::widgets::{LogBox, PaintCtx, Size, Widget};
use shuyi_ui::{GameData as _, Screen as _};

const ATLAS: &str =
    include_str!("../../../../templates/shuyi-default/base/crates/game/files/font/atlas.ron");
const ATLAS_PNG: &[u8] =
    include_bytes!("../../../../templates/shuyi-default/base/crates/game/files/font/atlas.png");

/// The toy's context in colours a picture can be read in, on a small
/// console.
fn ctx() -> ToyCtx {
    let mut ctx = toy::ctx();
    ctx.console = ConsoleSpec::text(40, 12);
    let mut def = ctx.game.palette_def().clone();
    for (color, rgb) in [
        (EngineColor::Panel, [30, 34, 48]),
        (EngineColor::Background, [14, 16, 24]),
        (EngineColor::Text, [200, 200, 200]),
        (EngineColor::TextDim, [110, 114, 128]),
        (EngineColor::Bright, [255, 255, 255]),
        (EngineColor::Warning, [250, 150, 40]),
        (EngineColor::Highlight, [250, 220, 90]),
    ] {
        def.colors.insert(color.name().to_owned(), rgb);
    }
    ctx.palette = Palette::new::<EngineColor>(&def).unwrap_or_else(|e| panic!("{e:?}"));
    ctx
}

/// Turns 1 to 12, then on turn 13 the rat's bite three times and a long
/// line.
fn log() -> MessageLog {
    let mut log = MessageLog::new();
    for n in 1..=12 {
        log.set_turn(n);
        log.push(LogLine::new("toy.log.turn").with_arg("n", n));
    }
    log.set_turn(13);
    let bite = LogLine::new("toy.log.bites")
        .with_key("foe", "toy.log.rat")
        .with_color(LogColor::Engine(EngineColor::Warning));
    for _ in 0..3 {
        log.push(bite.clone());
    }
    log.push(
        LogLine::new("toy.log.say")
            .with_arg("who", "An old traveller")
            .with_arg("words", "the north gate is shut until spring"),
    );
    log
}

fn png(buf: &GlyphBuffer) -> Vec<u8> {
    let atlas: FontAtlasDef = ron::from_str(ATLAS).unwrap_or_else(|e| panic!("{e}"));
    let images = ImageTable::default();
    let painter = Painter::new(
        atlas,
        ATLAS_PNG,
        &images,
        |_| None::<&[u8]>,
        Rgb::new(0, 0, 0),
    )
    .unwrap_or_else(|e| panic!("{e}"));
    let image = painter.render(buf, 2);
    encode_png(image.width, image.height, &image.rgba).unwrap_or_else(|e| panic!("{e}"))
}

fn blank(ctx: &ToyCtx) -> GlyphBuffer {
    let bg = ctx.palette.engine(EngineColor::Background);
    GlyphBuffer::with_spec(ctx.console, Cell::new(' ', bg, bg))
}

#[test]
fn frame_png_shows_the_log_box_with_older_lines_dimmed() {
    let ctx = ctx();
    let mut messages = LogBox::new(log(), Size { w: 40, h: 6 });
    // The next turn: the lines before it are older ones now.
    messages.log_mut().set_turn(14);
    messages.push(LogLine::new("toy.log.coins").with_arg("n", 2));
    let mut buf = blank(&ctx);
    messages.paint(&PaintCtx::new(&ctx, Rect::new(0, 6, 40, 6)), &mut buf);
    insta::assert_binary_snapshot!("message_log_box.png", png(&buf));
}

#[test]
fn frame_png_shows_the_history_screen() {
    let ctx = ctx();
    let mut buf = blank(&ctx);
    LogHistory::new(log()).draw(&ctx, &mut buf);
    insta::assert_binary_snapshot!("message_log_history.png", png(&buf));
}
