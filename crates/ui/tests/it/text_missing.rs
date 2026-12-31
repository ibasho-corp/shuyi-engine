//! A character no font can draw in a text run, named in the log of a
//! debug build once.
use std::rc::Rc;

use shuyi_assets::font::{FontAtlasDef, FontId, FontTable};
use shuyi_assets::image::{ImageInfo, ImageTable};
use shuyi_platform::harness::{FRAME_DT, Harness};
use shuyi_ui::frame::text::TextStyle;
use shuyi_ui::frame::{Cell, GlyphBuffer, Rect, Rgb};
use shuyi_ui::log::{LogCategory, LogLevel};
use shuyi_ui::toy::{self, Action, Toy, ToyCtx};
use shuyi_ui::{DEBUG_TOOLS, FrameInput, Game, GameHooks, Screen, Transition};

/// A screen of text runs, each a font and its text, the last in a scene
/// behind the cells.
struct Runs(Vec<(FontId, &'static str)>);

impl Screen<Toy> for Runs {
    fn name(&self) -> &'static str {
        "runs"
    }

    fn update(&mut self, _: &mut ToyCtx, _: &FrameInput<Action>) -> Transition<Toy> {
        Transition::None
    }

    fn draw(&self, ctx: &ToyCtx, buf: &mut GlyphBuffer) {
        let run = |buf: &mut GlyphBuffer, y: i32, (font, text): (FontId, &str)| {
            if let Some(face) = ctx.game.fonts.get(font) {
                buf.add_text(face, text, (0, y), &TextStyle::new(font));
            }
        };
        let Some((last, runs)) = self.0.split_last() else {
            return;
        };
        for (y, r) in (0..).step_by(16).zip(runs) {
            run(buf, y, *r);
        }
        let black = Rgb::new(0, 0, 0);
        let mut scene = GlyphBuffer::new(10, 2, Cell::new(' ', black, black));
        run(&mut scene, 0, *last);
        buf.set_backdrop(Rc::new(scene), Rect::new(0, 4, 10, 2), (0.0, 0.0), 1);
    }
}

/// The fonts `fonts/title`, of `C`, `a`, `f` and `?`, and `fonts/accents`,
/// of `é`, on one page.
fn fonts() -> (FontTable, [FontId; 2]) {
    let images = ImageTable::new([("fonts/cells.png", ImageInfo::new(32, 16))].into());
    let page = images
        .id("fonts/cells.png")
        .unwrap_or_else(|| unreachable!());
    let title = [('C', 0), ('a', 1), ('f', 2), ('?', 3)].into();
    let title = FontAtlasDef::new(8, 16, title, 4);
    let accents = FontAtlasDef::new(8, 16, [('é', 0)].into(), 4);
    let mut fonts = FontTable::new();
    let ids = [("fonts/title", title), ("fonts/accents", accents)]
        .map(|(id, font)| fonts.insert_cells(id, &font, page));
    (fonts, ids)
}

/// What a game showing `runs` in `fonts` warns of in 60 frames, but for
/// what the toy itself does.
fn warnings(fonts: FontTable, runs: Vec<(FontId, &'static str)>) -> Vec<String> {
    let mut ctx = toy::ctx();
    ctx.game.fonts = fonts;
    let mut h = Harness::new(Game::new(ctx, Box::new(Runs(runs)), GameHooks::default()));
    for _ in 0..60 {
        h.frame(&[], FRAME_DT);
    }
    h.log()
        .lines()
        .filter(|l| l.level == LogLevel::Warn && l.category == LogCategory::Assets)
        .map(|l| l.text.clone())
        .collect()
}

#[test]
fn a_debug_build_names_each_missing_character_of_a_font_once() {
    let (fonts, [title, accents]) = fonts();
    let runs = vec![
        (title, "Café"),
        (title, "éñ"),
        (accents, "éa"),
        (title, "ü"),
    ];
    let mut want = vec![
        "fonts/title: neither the font nor its fallbacks can draw 'é' (U+00E9) of the text \
         \"Café\"",
        "fonts/title: neither the font nor its fallbacks can draw 'ñ' (U+00F1) of the text \
         \"éñ\"",
        "fonts/accents: neither the font nor its fallbacks can draw 'a' (U+0061) of the text \
         \"éa\"",
        // In the scene behind the cells.
        "fonts/title: neither the font nor its fallbacks can draw 'ü' (U+00FC) of the text \
         \"ü\"",
    ];
    if !DEBUG_TOOLS {
        want.clear();
    }
    assert_eq!(warnings(fonts, runs), want);
}

#[test]
fn a_character_a_fallback_draws_is_not_logged() {
    let (mut fonts, [title, accents]) = fonts();
    fonts.set_fallbacks(title, &[accents]).unwrap();
    let runs = vec![(title, "Café"), (title, "é")];
    assert_eq!(warnings(fonts, runs), Vec::<String>::new());
}
