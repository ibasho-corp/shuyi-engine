//! The console growing to the window (ticket 2376): the frame, the context
//! the screens read, and the player's text size over both.

use super::*;

use crate::frame::console::Aspect;
use crate::toy::{Toy, ToyCtx, ctx, game_on};

/// The toy's own console: 320 × 320 pixels.
const OWN: ConsoleSpec = ConsoleSpec::text(40, 20);

/// The toy's context with a console that does `aspect`, offering a second
/// text size twice as big, the player's pick saved as `picked`.
fn growing(aspect: Aspect, picked: u8) -> ToyCtx {
    let mut ctx = ctx();
    let sizes = Toy::default().with_two_text_sizes().text_sizes;
    ctx.game.text_sizes = sizes;
    ctx.game.aspect = aspect;
    ctx.preview_settings(|s| s.text_size = picked);
    ctx
}

/// Fails unless the frame and the context both have `cols × rows` cells,
/// each `scale` times the toy's.
#[track_caller]
fn assert_cells(game: &Game<Toy>, (cols, rows): (u16, u16), scale: u8) {
    let by = u16::from(scale);
    let spec = ConsoleSpec {
        cols,
        rows,
        cell_w: OWN.cell_w * by,
        cell_h: OWN.cell_h * by,
    };
    assert_eq!((game.buffer().spec(), game.ctx().console), (spec, spec));
    assert_eq!(game.buffer().glyph_scale(), scale);
}

#[test]
fn a_console_that_keeps_its_size_hears_no_window_and_no_cells() {
    let mut game = game_on(growing(Aspect::Keep, 0));
    game.fit_window((1280, 720), ScaleMode::Fit);
    assert_cells(&game, (40, 20), 1);
    game.set_frame_cells(60, 30);
    assert_cells(&game, (40, 20), 1);
    assert_eq!(game.frame_cells(), (40, 20));
}

#[test]
fn the_cells_set_are_held_to_the_aspects_bounds() {
    let mut game = game_on(growing(Aspect::expand(80, 30), 0));
    assert_cells(&game, (40, 20), 1);
    for (set, held) in [
        ((60, 25), (60, 25)),
        ((u16::MAX, u16::MAX), (80, 30)),
        ((0, u16::MAX), (40, 30)),
        ((81, 1), (80, 20)),
        ((0, 0), (40, 20)),
    ] {
        game.set_frame_cells(set.0, set.1);
        assert_eq!(game.frame_cells(), held, "{set:?}");
        assert_cells(&game, held, 1);
    }
}

#[test]
fn a_grown_console_is_drawn_at_once_and_only_when_it_changes() {
    let mut game = game_on(growing(Aspect::expand(80, 40), 0));
    let drawn = game.buffer().to_snapshot(&game.ctx().palette);
    assert!(drawn.contains('H'), "{drawn}");
    game.fit_window((640, 320), ScaleMode::Integer);
    assert_cells(&game, (80, 20), 1);
    let grown = game.buffer().to_snapshot(&game.ctx().palette);
    assert!(grown.contains('H'), "{grown}");
    // The same cells: the frame stays as it was, not drawn again.
    let marked = Cell {
        glyph: '#',
        ..game.ctx().game.blank_cell(&game.ctx().palette)
    };
    game.buffer.fill_rect(Rect::new(0, 0, 1, 1), marked);
    game.fit_window((647, 335), ScaleMode::Integer);
    assert_eq!(game.buffer().get(0, 0).map(|cell| cell.glyph), Some('#'));
}

#[test]
fn a_resize_and_a_text_size_give_one_console_in_either_order() {
    let aspect = Aspect::expand(80, 40);
    let pick = |game: &mut Game<Toy>| {
        game.ctx_mut().preview_settings(|s| s.text_size = 1);
        game.redraw();
    };
    let window = (710, 330);
    let mut resized_first = game_on(growing(aspect, 0));
    resized_first.fit_window(window, ScaleMode::Integer);
    assert_cells(&resized_first, (80, 20), 1);
    pick(&mut resized_first);
    let mut picked_first = game_on(growing(aspect, 0));
    pick(&mut picked_first);
    assert_cells(&picked_first, (20, 10), 2);
    picked_first.fit_window(window, ScaleMode::Integer);
    for game in [&resized_first, &picked_first] {
        assert_cells(game, (40, 10), 2);
        assert_eq!(game.frame_cells(), (80, 20));
    }
    assert_eq!(resized_first.buffer(), picked_first.buffer());
}
