//! The text size the player picks (ticket 2323): the frame, the console
//! screens read, and the options row.

use super::*;

use crate::frame::Rgb;
use crate::frame::console::TextSize;
use crate::platform_facts::StoragePlace;
use crate::screens::key_bindings::KeyBindingsScreen;
use crate::screens::layout_picker::LayoutPickerScreen;
use crate::screens::levels::LevelSelect;
use crate::screens::options::{OptionsScreen, TEXT_SIZE_ROW};
use crate::screens::profiles::ProfilesScreen;
use crate::toy::{Action, KEY_ROWS, LEGEND, Toy, ToyCtx, ctx, game_on, option_rows};

/// The toy's context offering two sizes, the player's pick saved as
/// `picked`.
fn two_sizes(picked: u8) -> ToyCtx {
    let mut ctx = ctx();
    ctx.game = Toy::default().with_two_text_sizes();
    ctx.console = ctx.game.console();
    ctx.preview_settings(|s| s.text_size = picked);
    ctx
}

const SMALL: ConsoleSpec = ConsoleSpec::text(80, 40);
const LARGE: ConsoleSpec = ConsoleSpec {
    cols: 40,
    rows: 20,
    cell_w: 16,
    cell_h: 32,
};

/// Fails unless the frame and the context both have `spec` and `scale`.
#[track_caller]
fn assert_size(game: &Game<Toy>, spec: ConsoleSpec, scale: u8) {
    let (buffer, ctx) = (game.buffer(), game.ctx());
    assert_eq!((buffer.spec(), buffer.glyph_scale()), (spec, scale));
    assert_eq!((ctx.console, ctx.glyph_scale()), (spec, scale));
}

fn options(game: &mut Game<Toy>) {
    let screen = OptionsScreen::new(option_rows).focused_on(TEXT_SIZE_ROW);
    game.push(Box::new(screen));
}

/// Whether the options screen on top shows the row.
fn has_row(game: &Game<Toy>) -> bool {
    let screen = game.screen::<OptionsScreen<Toy>>().unwrap();
    let rows = screen.rows(game.ctx());
    rows.iter().any(|row| row.key == TEXT_SIZE_ROW)
}

#[test]
fn a_game_offering_no_sizes_keeps_its_console_whatever_is_saved() {
    for picked in [0, 1] {
        let mut ctx = ctx();
        ctx.preview_settings(|s| s.text_size = picked);
        let mut game = game_on(ctx);
        assert_size(&game, ConsoleSpec::text(40, 20), 1);
        options(&mut game);
        assert!(!has_row(&game));
    }
    let mut none = ctx();
    none.game.text_sizes.clear();
    assert_eq!(none.text_sizes().len(), 1);
    assert_size(&game_on(none), ConsoleSpec::text(40, 20), 1);
}

#[test]
fn the_saved_size_is_the_first_frames_and_one_past_the_list_is_the_first() {
    assert_size(&game_on(two_sizes(0)), SMALL, 1);
    assert_size(&game_on(two_sizes(1)), LARGE, 2);
    assert_size(&game_on(two_sizes(2)), SMALL, 1);
}

#[test]
fn a_first_size_may_be_bigger_than_the_consoles_own() {
    let mut ctx = two_sizes(0);
    ctx.game.text_sizes.remove(0);
    assert_size(&game_on(ctx), LARGE, 2);
}

#[test]
fn the_row_changes_the_next_frame_and_discard_puts_it_back() {
    let mut game = game_on(two_sizes(0));
    options(&mut game);
    assert!(has_row(&game));
    let mut press = |action| {
        game.act(action);
        game.frame(&[], 0.1);
        (game.buffer().spec(), game.ctx().settings().text_size)
    };
    assert_eq!(press(Action::CursorRight), (LARGE, 1));
    // The last one: it stops there, and comes back.
    assert_eq!(press(Action::CursorRight), (LARGE, 1));
    assert_eq!(press(Action::CursorLeft), (SMALL, 0));
    assert_eq!(press(Action::CursorRight), (LARGE, 1));
    // Leaving asks, on Back: Discard is one to the left.
    press(Action::Cancel);
    press(Action::CursorLeft);
    assert_eq!(press(Action::Confirm), (SMALL, 0));
    assert_size(&game, SMALL, 1);
}

#[test]
fn the_row_shows_the_first_size_for_one_past_the_list() {
    let mut game = game_on(two_sizes(2));
    options(&mut game);
    let shown = |game: &Game<Toy>| {
        let view = game.screen::<OptionsScreen<Toy>>().unwrap();
        format!("{:?}", view.view(game.ctx()))
    };
    let mut at_first = game_on(two_sizes(0));
    options(&mut at_first);
    assert_eq!(shown(&game), shown(&at_first));
    assert!(!shown(&game).contains("\"Large\""));
    game.act(Action::CursorRight);
    assert_eq!(game.ctx().settings().text_size, 1);
    assert!(shown(&game).contains("\"Large\""));
}

#[test]
fn one_past_a_list_of_three_steps_from_the_first() {
    // Each size saved, and what one step to the right makes it: the last
    // stays, and the one past it counts as the first.
    for (picked, next) in [(0, 1), (1, 2), (2, 2), (3, 1)] {
        let mut ctx = two_sizes(picked);
        ctx.game.text_sizes.push(TextSize::new("toy.size.large", 3));
        let mut game = game_on(ctx);
        options(&mut game);
        game.act(Action::CursorRight);
        assert_eq!(game.ctx().settings().text_size, next, "from {picked}");
    }
}

#[test]
fn a_one_bit_screen_keeps_the_console_and_has_no_row() {
    let mut ctx = two_sizes(1);
    let color = ctx.platform.screen;
    ctx.platform.screen = ScreenColor::OneBit;
    let mut game = game_on(ctx);
    assert_size(&game, SMALL, 1);
    options(&mut game);
    assert!(!has_row(&game));
    // The same game on a screen with colours has the size saved.
    game.ctx_mut().platform.screen = color;
    game.redraw();
    assert_size(&game, LARGE, 2);
    assert!(has_row(&game));
}

#[test]
fn a_change_of_size_stops_a_look_and_keeps_no_frame_of_the_old_size() {
    let mut ctx = two_sizes(0);
    ctx.idle_motion = IdleMotion::On;
    let mut game = game_on(ctx);
    let fade = TransitionLook::fade(400, Rgb::new(0, 0, 0));
    game.ctx_mut().transition_look(fade);
    game.frame(&[], 0.1);
    assert!(game.transition().is_some() && game.stack_frame.is_some());
    game.ctx_mut().preview_settings(|s| s.text_size = 1);
    game.redraw();
    assert!(game.transition().is_none());
    assert_eq!(
        game.stack_frame.as_ref().map(GlyphBuffer::spec),
        Some(LARGE)
    );
    // The frame is the one a game started at that size draws.
    let mut fresh = two_sizes(1);
    fresh.idle_motion = IdleMotion::On;
    assert_eq!(game.buffer(), game_on(fresh).buffer());
}

#[test]
fn the_new_frame_watches_for_lost_text_as_the_old_did() {
    let mut game = game_on(two_sizes(0));
    game.buffer.watch_lost_text(true);
    game.ctx_mut().preview_settings(|s| s.text_size = 1);
    game.redraw();
    assert!(game.buffer().watches_lost_text());
}

#[test]
fn the_toys_options_at_each_size() {
    for (picked, name) in [(0, "normal"), (1, "large")] {
        let mut game = game_on(two_sizes(picked));
        options(&mut game);
        let frame = game.buffer().to_snapshot(&game.ctx().palette);
        insta::assert_snapshot!(format!("options_{name}"), frame);
    }
    let size = TextSize::new("toy.size.large", 2);
    assert_eq!(size.on(SMALL), (LARGE, 2));
}

/// The engine's other screens that place their parts by the console's
/// size, at the bigger text size.
#[test]
fn the_profiles_and_the_levels_at_the_large_size() {
    let mut ctx = two_sizes(1);
    let place = StoragePlace::Folder("C:/Users/odo/Documents/My Games/farm".to_owned());
    ctx.platform = ctx.platform.clone().with_storage_place(place);
    let mut game = game_on(ctx);
    let profiles = ProfilesScreen::new(game.ctx()).with_place();
    game.push(Box::new(profiles));
    let profiles = game.buffer().to_snapshot(&game.ctx().palette);
    insta::assert_snapshot!("profiles_large", profiles);
    // More levels than its rows: the list scrolls, the help line stays.
    let levels = LevelSelect::<Toy>::new(|_| 30, |ctx, _| Box::new(ProfilesScreen::new(ctx)));
    game.push(Box::new(levels.with_options(option_rows)));
    let levels = game.buffer().to_snapshot(&game.ctx().palette);
    insta::assert_snapshot!("levels_large", levels);
}

/// The two screens with a look of their own for a narrow console.
#[test]
fn the_key_bindings_and_the_layout_picker_at_the_large_size() {
    let mut game = game_on(two_sizes(1));
    let keys = KeyBindingsScreen::new(game.ctx(), &KEY_ROWS);
    game.push(Box::new(keys));
    let keys = game.buffer().to_snapshot(&game.ctx().palette);
    insta::assert_snapshot!("key_bindings_large", keys);
    let picker = LayoutPickerScreen::change(game.ctx(), &LEGEND);
    game.push(Box::new(picker));
    let picker = game.buffer().to_snapshot(&game.ctx().palette);
    insta::assert_snapshot!("layout_picker_large", picker);
}

#[test]
fn a_game_watches_its_frame_for_lost_text_while_told_to() {
    let mut game = game_on(two_sizes(0));
    game.watch_lost_text(true);
    assert!(game.buffer().watches_lost_text());
    game.watch_lost_text(false);
    assert!(!game.buffer().watches_lost_text());
}
