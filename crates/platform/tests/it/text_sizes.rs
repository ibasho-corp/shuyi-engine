//! What the check of each text size ([`check_text_sizes`]) finds, on the
//! toy offering two: 80 × 40 cells, and 40 × 20 twice as big.

use shuyi_assets::font::{FontAtlasDef, FontTable};
use shuyi_assets::image::{ImageInfo, ImageTable};
use shuyi_platform::harness::{Harness, ScreenStop, TextSizeProblem, check_text_sizes};
use shuyi_ui::frame::glyph_buffer::{GlyphBuffer, Rect};
use shuyi_ui::frame::text::TextStyle;
use shuyi_ui::frame::{EngineColor, Rgb};
use shuyi_ui::screen::{FrameInput, Screen, Transition};
use shuyi_ui::settings::TextSpeed;
use shuyi_ui::toy::{self, Action, Toy, ToyCtx};
use shuyi_ui::{Game, GameHooks, IdleMotion};

/// A screen drawn by the function it holds.
struct Drawn(fn(&ToyCtx, &mut GlyphBuffer));

impl Screen<Toy> for Drawn {
    // check-text: not player text, the screen's id
    fn name(&self) -> &'static str {
        "drawn"
    }

    fn update(&mut self, _: &mut ToyCtx, _: &FrameInput<Action>) -> Transition<Toy> {
        Transition::None
    }

    fn draw(&self, ctx: &ToyCtx, buf: &mut GlyphBuffer) {
        (self.0)(ctx, buf);
    }
}

/// The toy offering its two sizes, at a screen drawn by `draw`.
fn toy_at(draw: fn(&ToyCtx, &mut GlyphBuffer)) -> Harness<Toy> {
    let mut ctx = toy::ctx();
    ctx.game = Toy::default().with_two_text_sizes();
    ctx.console = ctx.game.console;
    Harness::new(Game::new(ctx, Box::new(Drawn(draw)), GameHooks::default()))
}

/// The screen [`Drawn`], from the start.
fn here() -> ScreenStop<Toy> {
    ScreenStop::new("drawn", |_| {})
}

/// What the check says of `draw` at `stop`.
fn found(draw: fn(&ToyCtx, &mut GlyphBuffer), stop: ScreenStop<Toy>) -> Vec<String> {
    let problems = check_text_sizes(|| toy_at(draw), &[stop]);
    problems.iter().map(ToString::to_string).collect()
}

fn ink(ctx: &ToyCtx) -> Rgb {
    ctx.palette.engine(EngineColor::Text)
}

/// A mark in the 80th column at every size, and a text that fits both.
fn for_80_columns(ctx: &ToyCtx, buf: &mut GlyphBuffer) {
    buf.print_fg(0, 0, ctx.text("menu.title"), ink(ctx));
    buf.print_fg(79, 3, "9", ink(ctx));
}

#[test]
fn a_screen_laid_out_for_80_columns_fails_at_40_only() {
    let at_79 = "drawn at toy.size.large: no room for \"9\" at column 79, row 3";
    assert_eq!(found(for_80_columns, here()), [at_79]);
}

/// A text of the toy's in 8 cells, at every size.
fn cut_short(ctx: &ToyCtx, buf: &mut GlyphBuffer) {
    let text = ctx.text("layout_picker.right_handed");
    buf.print_cut(2, 1, 8, text, ink(ctx));
}

#[test]
fn a_text_cut_to_its_cells_is_named_by_its_key() {
    let at = |size| {
        format!(
            "drawn at toy.size.{size}: no room for \"Right-handed\" at column 2, row 1 \
             (text key layout_picker.right_handed)"
        )
    };
    assert_eq!(found(cut_short, here()), [at("normal"), at("large")]);
}

#[test]
fn a_stop_reads_no_text_that_starts_in_the_cells_it_skips() {
    let skipping = here().with_skip(|console| {
        // Only at the smaller size's 80 columns.
        let wide = console.cols == 80;
        vec![Rect::new(2, if wide { 1 } else { 2 }, 1, 1)]
    });
    let found = found(cut_short, skipping);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].starts_with("drawn at toy.size.large: "));
}

/// A text run of one cell to the right of the frame's last whole one.
fn a_run_past_the_edge(ctx: &ToyCtx, buf: &mut GlyphBuffer) {
    let Some(font) = ctx.game.fonts.id("fonts/title") else {
        return;
    };
    let Some(face) = ctx.game.fonts.get(font) else {
        return;
    };
    let right = buf.pixel_bounds().w - 8;
    buf.add_text(face, "Menu", (right, 40), &TextStyle::new(font));
    buf.add_text(face, "Menu", (0, 0), &TextStyle::new(font));
}

#[test]
fn a_cut_text_run_is_found_at_the_cell_it_starts_in() {
    let start = || {
        let mut h = toy_at(a_run_past_the_edge);
        let images = ImageTable::new([("fonts/cells.png", ImageInfo::new(32, 16))].into());
        let page = images.id("fonts/cells.png").unwrap();
        let glyphs = [('M', 0), ('e', 1), ('n', 2), ('u', 3)].into();
        let mut fonts = FontTable::new();
        fonts.insert_cells("fonts/title", &FontAtlasDef::new(8, 16, glyphs, 4), page);
        h.ctx_mut().game.fonts = fonts;
        h
    };
    let problems = check_text_sizes(start, &[here()]);
    let problems: Vec<String> = problems.iter().map(ToString::to_string).collect();
    let expected = [
        "drawn at toy.size.normal: no room for \"Menu\" at column 79, row 2 \
         (text key menu.title)",
        "drawn at toy.size.large: no room for \"Menu\" at column 39, row 1 \
         (text key menu.title)",
    ];
    assert_eq!(problems, expected);
}

#[test]
fn a_stop_that_ends_on_another_screen_is_found_and_not_read() {
    let problems = check_text_sizes(|| toy_at(cut_short), &[ScreenStop::new("menu", |_| {})]);
    let shown: Vec<String> = problems.iter().map(ToString::to_string).collect();
    let expected = [
        "menu at toy.size.normal: its script ended on drawn",
        "menu at toy.size.large: its script ended on drawn",
    ];
    assert_eq!(shown, expected);
    let missed = TextSizeProblem::Missed {
        screen: "menu",
        size: "toy.size.normal",
        console: None,
        shown: "",
    };
    assert_ne!(problems[0], missed);
    assert_eq!(
        missed.to_string(),
        "menu at toy.size.normal: its script ended on no screen"
    );
}

/// The size is in use before the script runs, its text boxes are instant,
/// and no idle motion plays over the frame read.
#[test]
fn a_script_runs_at_the_size_it_is_looked_at_in() {
    let start = || {
        let mut h = toy_at(for_80_columns);
        h.ctx_mut().idle_motion = IdleMotion::On;
        h
    };
    let stop = ScreenStop::new("drawn", |h| {
        let (ctx, picked) = (h.ctx(), h.ctx().settings().text_size);
        assert_eq!(ctx.console.cols, [80, 40][usize::from(picked)]);
        assert_eq!(ctx.settings().text_speed, TextSpeed::Instant);
        assert_eq!(ctx.idle_motion, IdleMotion::Off);
    });
    assert_eq!(check_text_sizes(start, &[stop]).len(), 1);
}
