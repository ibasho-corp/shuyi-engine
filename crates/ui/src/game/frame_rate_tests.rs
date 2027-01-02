//! The frame rate line the player turns on (ticket 4630).

use super::*;

use crate::frame::Rgb;
use crate::frame::console::ConsoleSpec;
use crate::frame_cap::{FrameCap, Pacing};
use crate::screens::options::{OptionRow, OptionsScreen};
use crate::toy::{Action, Toy, ctx, game_on};

/// The toy game on a console of `cols` by `rows`, the line on or off, its
/// debug tools on or off.
fn game_of(cols: u16, rows: u16, on: bool, debug_tools: bool) -> Game<Toy> {
    let mut ctx = ctx();
    ctx.debug_tools = debug_tools;
    ctx.console = ConsoleSpec::text(cols, rows);
    ctx.preview_settings(|s| s.show_frame_rate = on);
    game_on(ctx)
}

fn game(on: bool) -> Game<Toy> {
    game_of(40, 12, on, false)
}

/// A frame of `dt` seconds after a report of `fps`.
fn frame(game: &mut Game<Toy>, fps: u16, dt: f32) {
    gpu_frame(game, fps, None, dt);
}

/// [`frame`], the report with the graphics chip's time.
fn gpu_frame(game: &mut Game<Toy>, fps: u16, gpu_us: Option<u32>, dt: f32) {
    let mut report = Pacing::new(FrameCap::Fps(60), 0);
    report.fps = fps;
    report.gpu_us = gpu_us;
    game.set_pacing(report);
    game.frame(&[], dt);
}

/// The top row.
fn top(game: &Game<Toy>) -> String {
    let buffer = game.buffer();
    (0..i32::from(buffer.width()))
        .filter_map(|x| buffer.get(x, 0).map(|cell| cell.glyph))
        .collect()
}

#[test]
fn a_report_of_60_shows_in_the_top_right_corner_of_each_console() {
    for (cols, rows) in [(40, 12), (100, 32), (20, 2), (6, 1)] {
        let mut game = game_of(cols, rows, true, false);
        assert!(!top(&game).contains("fps"), "nothing was measured yet");
        frame(&mut game, 60, 0.1);
        assert!(top(&game).ends_with("60 fps"), "{cols}: {:?}", top(&game));
    }
}

#[test]
fn a_console_too_narrow_for_the_line_shows_none() {
    for cols in [1, 5] {
        let mut on = game_of(cols, 3, true, false);
        let mut off = game_of(cols, 3, false, false);
        frame(&mut on, 60, 0.1);
        frame(&mut off, 60, 0.1);
        assert_eq!(on.buffer(), off.buffer(), "{cols}");
    }
}

#[test]
fn the_graphics_chips_time_follows_the_rate_to_a_tenth_of_a_millisecond() {
    for (us, shown) in [
        (2_300, "gpu 2.3 ms"),
        (2_349, "gpu 2.3 ms"),
        (2_350, "gpu 2.4 ms"),
        (960, "gpu 1.0 ms"),
        (12, "gpu 0.0 ms"),
        (u32::MAX, "gpu 4294967.2 ms"),
    ] {
        let mut game = game(true);
        gpu_frame(&mut game, 60, Some(us), 0.1);
        let want = format!("60 fps  {shown}");
        assert!(top(&game).ends_with(&want), "{us}: {:?}", top(&game));
    }
    let mut game = game(true);
    gpu_frame(&mut game, 60, None, 0.1);
    assert!(top(&game).ends_with("60 fps"), "{:?}", top(&game));
}

#[test]
fn a_console_too_narrow_for_both_shows_the_rate_alone() {
    for (cols, both) in [(18, true), (17, false), (6, false)] {
        let mut game = game_of(cols, 3, true, false);
        gpu_frame(&mut game, 60, Some(2_300), 0.1);
        let want = if both { "60 fps  gpu 2.3 ms" } else { "60 fps" };
        assert!(top(&game).ends_with(want), "{cols}: {:?}", top(&game));
        assert_eq!(top(&game).contains("gpu"), both, "{cols}");
    }
}

#[test]
fn the_graphics_chips_time_is_taken_once_a_second_with_the_rate() {
    let mut game = game(true);
    gpu_frame(&mut game, 60, None, 0.125);
    gpu_frame(&mut game, 60, Some(2_300), 0.5);
    assert!(top(&game).ends_with("60 fps"), "{:?}", top(&game));
    gpu_frame(&mut game, 60, Some(2_300), 0.5);
    assert!(top(&game).ends_with("gpu 2.3 ms"), "{:?}", top(&game));
    gpu_frame(&mut game, 60, Some(9_900), 0.5);
    assert!(top(&game).ends_with("gpu 2.3 ms"), "{:?}", top(&game));
}

#[test]
fn off_or_before_a_report_the_frame_is_the_same() {
    let mut off = game(false);
    let mut unmeasured = game(true);
    frame(&mut off, 60, 0.1);
    frame(&mut unmeasured, 0, 0.1);
    assert_eq!(off.buffer(), unmeasured.buffer());
    let mut off = game(false);
    let on = game(true);
    assert_eq!(off.buffer(), on.buffer());
    frame(&mut off, 60, 0.1);
    assert!(!top(&off).contains("fps"));
}

#[test]
fn the_number_is_taken_once_a_second() {
    let mut game = game(true);
    // Measured only after a while: the second starts at the number taken.
    for _ in 0..8 {
        frame(&mut game, 0, 0.25);
    }
    frame(&mut game, 60, 0.125);
    let first = game.buffer().clone();
    for fps in [58, 61] {
        frame(&mut game, fps, 0.25);
        assert_eq!(game.buffer(), &first, "{fps} within the second");
    }
    // 1 s after the number was taken.
    frame(&mut game, 57, 0.25);
    frame(&mut game, 57, 0.25);
    assert!(top(&game).ends_with("57 fps"), "{:?}", top(&game));
}

#[test]
fn a_transition_look_starts_from_the_screens_drawing_without_the_line() {
    let mut game = game(true);
    game.ctx_mut().idle_motion = IdleMotion::On;
    frame(&mut game, 60, 0.1);
    assert!(top(&game).ends_with("60 fps"));
    // Turned off as a look starts: the look's first frame is the screens
    // as they were, with no line left in them.
    let ctx = game.ctx_mut();
    ctx.preview_settings(|s| s.show_frame_rate = false);
    ctx.transition_look(TransitionLook::fade(400, Rgb::new(0, 0, 0)));
    game.redraw();
    assert!(game.transition().is_some());
    assert!(!top(&game).contains("fps"), "{:?}", top(&game));
}

#[test]
fn it_shows_with_debug_tools_on_too_and_goes_when_turned_off() {
    let mut game = game_of(40, 12, true, true);
    frame(&mut game, 144, 0.1);
    assert!(top(&game).ends_with("144 fps"));
    game.ctx_mut()
        .preview_settings(|s| s.show_frame_rate = false);
    frame(&mut game, 144, 0.1);
    assert!(!top(&game).contains("fps"));
    // Turned on again, it takes the number of the moment.
    game.ctx_mut()
        .preview_settings(|s| s.show_frame_rate = true);
    frame(&mut game, 30, 0.1);
    assert!(top(&game).ends_with(" 30 fps"));
}

#[test]
fn the_row_turns_the_line_on_at_once_and_discard_turns_it_off() {
    let mut game = game(false);
    let options = OptionsScreen::new(|_| vec![OptionRow::show_frame_rate()]);
    game.push(Box::new(options));
    let press = |game: &mut Game<Toy>, action: Action| {
        game.act(action);
        frame(game, 60, 0.1);
    };
    press(&mut game, Action::Confirm);
    assert!(game.ctx().settings().show_frame_rate);
    assert!(top(&game).ends_with("60 fps"), "{:?}", top(&game));
    // Leaving asks, on Back: Discard is one to the left.
    press(&mut game, Action::Cancel);
    press(&mut game, Action::CursorLeft);
    press(&mut game, Action::Confirm);
    assert!(!game.ctx().settings().show_frame_rate);
    assert!(!top(&game).contains("fps"));
}

#[test]
fn the_toy_with_the_line() {
    let mut game = game(true);
    frame(&mut game, 60, 0.1);
    insta::assert_snapshot!(game.buffer().to_snapshot(&game.ctx().palette));
}

#[test]
fn the_toys_options_with_the_row() {
    let mut game = game_of(60, 30, false, false);
    let options =
        OptionsScreen::new(crate::toy::option_rows).focused_on("options.row.show_frame_rate");
    game.push(Box::new(options));
    game.redraw();
    insta::assert_snapshot!(game.buffer().to_snapshot(&game.ctx().palette));
}
