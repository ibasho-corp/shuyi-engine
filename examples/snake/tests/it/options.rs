//! The Options screen on the short path: the game's own setting and its
//! color theme, each a row, seen in the frame and kept for the next start;
//! and the title in the game's own font.

use shuyi::prelude::test::Harness;
use shuyi::prelude::{EngineColor, Rgb, UiAction};
use snake::Data;

use crate::at_title;

/// The game started again on what `h`'s storage kept.
fn next_start(h: &mut Harness<Data>) -> Harness<Data> {
    let kept = std::mem::take(&mut h.ctx_mut().storage).into_computer();
    let game = snake::game();
    let ctx = game.ctx().unwrap_or_else(|e| panic!("{e}"));
    let started = game.game(ctx.with_storage(kept));
    game.harness_on(started.unwrap_or_else(|e| panic!("{e}")))
}

/// A floor cell of a new run's board: its glyph, and its color behind it.
fn floor(h: &mut Harness<Data>) -> (char, Rgb) {
    h.act(UiAction::Confirm);
    let cell = h.game().buffer().get(2, 2).copied();
    let cell = cell.unwrap_or_else(|| panic!("no cell"));
    (cell.glyph, cell.bg)
}

#[test]
fn the_picked_theme_and_the_games_own_setting_are_there_at_the_next_start() {
    use UiAction::{Cancel, Confirm, Down, Left, Right, Up};
    const NIGHT: Rgb = Rgb::new(0x16, 0x16, 0x1c);
    const PAPER: Rgb = Rgb::new(0xe6, 0xdf, 0xcc);
    assert_eq!(floor(&mut at_title(1)), ('·', NIGHT));
    let mut h = at_title(1);
    h.act(Up);
    assert_eq!(h.screens(), ["title", "options"]);
    insta::assert_snapshot!("options", h.snapshot());
    // Colors: the frame changes at once.
    h.act(Right);
    assert_eq!(h.ctx().palette.engine(EngineColor::Panel), PAPER);
    assert!(h.snapshot().contains("Paper"), "{}", h.snapshot());
    // Floor dots off; then back, keeping both.
    h.act(Down).act(Confirm).act(Cancel);
    h.act(Left).act(Left).act(Confirm);
    assert_eq!(h.screens(), ["title"], "{}", h.snapshot());
    let mut next = next_start(&mut h);
    assert!(!next.ctx().settings().game.dots);
    assert_eq!(floor(&mut next), (' ', PAPER));
}

#[test]
fn the_title_is_drawn_in_the_font_of_its_files() {
    let h = at_title(1);
    let said: Vec<&str> = (h.game().buffer().texts().iter())
        .map(|run| run.text.as_str())
        .collect();
    assert_eq!(said, ["Snake"]);
}
