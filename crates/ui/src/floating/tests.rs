use super::*;
use crate::frame::{Cell, ConsoleSpec, Rgb};
use crate::toy;

fn at(x: i32, y: i32) -> FloatingAt {
    FloatingAt::Point { x, y }
}

#[test]
fn unsaid_it_lasts_sixty_steps_without_rising() {
    let text = Floating::new(Label::Text("7".into()), at(0, 0), 3);
    assert_eq!((text.lasts, text.rise), (60, 0));
    assert_eq!(LASTS, 60);
}

/// A text pushed at step 10 for 30 steps, rising 12 pixels.
fn one() -> FloatingTexts {
    let mut texts = FloatingTexts::new();
    texts.push(
        Floating::new(Label::Text("7".into()), at(100, 80), 10)
            .lasting(30)
            .rising(12),
    );
    texts
}

fn blank() -> GlyphBuffer {
    let black = Rgb::new(0, 0, 0);
    GlyphBuffer::with_spec(ConsoleSpec::text(20, 6), Cell::new(' ', black, black))
}

#[test]
fn it_starts_in_place_eases_up_by_rise_and_is_gone_after_its_last_step() {
    let ctx = toy::ctx();
    let texts = one();
    let y = |now| texts.view(&ctx, now).first().map(|v| v.y);
    assert_eq!(y(9), None, "not yet started");
    assert_eq!(y(10), Some(80));
    // Eased out: three quarters of the way at half the time.
    assert_eq!(y(25), Some(71));
    assert_eq!(y(40), Some(68));
    assert_eq!(y(41), None);
    assert_eq!(texts.view(&ctx, 10)[0].x, 100);
}

#[test]
fn finished_ones_are_dropped() {
    let mut texts = one();
    texts.push(Floating::new(Label::Text("8".into()), at(0, 0), 20).lasting(30));
    texts.drop_finished(40);
    assert_eq!((texts.len(), texts.is_empty()), (2, false));
    texts.drop_finished(41);
    assert_eq!(texts.texts()[0].text, Label::Text("8".into()));
    texts.drop_finished(u32::MAX);
    assert!(texts.is_empty());
}

#[test]
fn a_cells_text_stands_in_the_cell() {
    let ctx = toy::ctx();
    let mut texts = FloatingTexts::new();
    let cell = FloatingAt::Cell { x: 2, y: 3 };
    texts.push(Floating::new(Label::Text("ab".into()), cell, 0).lasting(10));
    let (w, h) = (i32::from(ctx.console.cell_w), i32::from(ctx.console.cell_h));
    let view = &texts.view(&ctx, 0)[0];
    assert_eq!((view.x, view.y), (2 * w + w / 2, 4 * h));
}

#[test]
fn a_key_is_said_in_the_players_language_with_its_arguments() {
    let ctx = toy::ctx();
    let mut texts = FloatingTexts::new();
    let label = Label::key("over.score").with_arg("score", 12);
    texts.push(
        Floating::new(label, at(0, 0), 0)
            .lasting(1)
            .colored(EngineColor::Warning),
    );
    let view = &texts.view(&ctx, 0)[0];
    assert_eq!(view.text, "Score 12");
    assert_eq!(view.role, EngineColor::Warning);
}

#[test]
fn it_fades_by_alpha_steps_from_whole_to_a_third() {
    let ctx = toy::ctx();
    let texts = one();
    let alpha = |now| texts.view(&ctx, now)[0].alpha;
    assert_eq!([alpha(10), alpha(24)], [255, 255]);
    assert_eq!([alpha(25), alpha(32)], [170, 170]);
    assert_eq!([alpha(33), alpha(40)], [85, 85]);
    assert!(texts.view(&ctx, 40)[0].shown);
}

#[test]
fn on_a_one_bit_screen_it_blinks_in_its_last_quarter_instead() {
    let mut ctx = toy::ctx();
    ctx.platform.screen = ScreenColor::OneBit;
    let mut texts = FloatingTexts::new();
    texts.push(Floating::new(Label::Text("7".into()), at(0, 0), 0).lasting(16));
    let shown: Vec<bool> = (0..=16).map(|t| texts.view(&ctx, t)[0].shown).collect();
    let mut want = vec![true; 12];
    want.extend([false, true, false, true, false]);
    assert_eq!(shown, want);
    assert_eq!(texts.view(&ctx, 16)[0].alpha, 255);
    let mut buf = blank();
    paint(&ctx.palette, &texts.view(&ctx, 12), &mut buf);
    assert_eq!(buf, blank(), "nothing is painted while it blinks off");
}

#[test]
fn reduced_motion_holds_it_still_for_the_same_time() {
    let mut ctx = toy::ctx();
    ctx.preview_settings(|s| s.motion = Motion::Reduced);
    let texts = one();
    assert_eq!(texts.view(&ctx, 40)[0].y, 80);
    assert_eq!(texts.view(&ctx, 41), []);
}

#[test]
fn it_is_painted_to_the_pixel_keeping_the_background() {
    let ctx = toy::ctx();
    let mut texts = FloatingTexts::new();
    // Two cells wide, centred on pixel 43, its bottom on 40.
    texts.push(Floating::new(Label::Text("ab".into()), at(43, 40), 0).lasting(8));
    let mut buf = blank();
    let under = Rgb::new(0, 0, 90);
    buf.set(4, 1, Cell::new('.', under, under));
    paint(&ctx.palette, &texts.view(&ctx, 0), &mut buf);
    // Left 35, top 24, on 8 by 16 cells: cell (4, 1), 3 right and 8 down.
    let a = *buf.get(4, 1).unwrap();
    assert_eq!((a.glyph, a.bg), ('a', under));
    assert_eq!(a.fg, ctx.palette.engine(EngineColor::Highlight));
    assert_eq!(buf.glyph_style(4, 1), GlyphStyle::new(3, 8, false));
    assert_eq!(buf.get(5, 1).unwrap().glyph, 'b');
    // Faded, its colour is nearer the background's.
    paint(&ctx.palette, &texts.view(&ctx, 8), &mut buf);
    let faded = buf.get(4, 1).unwrap().fg;
    assert_eq!(faded, Blend::Alpha.mix(under, a.fg, 85));
    assert_ne!(faded, a.fg);
}

#[test]
fn a_text_off_the_console_is_clipped() {
    let ctx = toy::ctx();
    let mut texts = FloatingTexts::new();
    texts.push(Floating::new(Label::Text("abcd".into()), at(1, 17), 0).lasting(8));
    texts.push(Floating::new(Label::Text("up".into()), at(40, -30), 0).lasting(8));
    let mut buf = blank();
    paint(&ctx.palette, &texts.view(&ctx, 0), &mut buf);
    assert_eq!(buf.get(0, 0).unwrap().glyph, 'c');
    assert_eq!(buf.get(1, 0).unwrap().glyph, 'd');
    assert_eq!(buf.glyph_styles().count(), 2);
}

/// Two texts at once, part way up and fading: the golden scene, the same
/// on every platform.
#[test]
fn two_texts_at_once() {
    let ctx = toy::ctx();
    let mut texts = FloatingTexts::new();
    let cell = FloatingAt::Cell { x: 3, y: 4 };
    texts.push(
        Floating::new(Label::Text("-12".into()), cell, 0)
            .lasting(30)
            .rising(20),
    );
    let word = Floating::new(Label::Text("Miss!".into()), at(100, 70), 12)
        .lasting(30)
        .rising(20);
    texts.push(word.colored(EngineColor::Warning));
    let mut buf = blank();
    paint(&ctx.palette, &texts.view(&ctx, 25), &mut buf);
    insta::assert_snapshot!(buf.to_snapshot(&ctx.palette));
}
