//! A game played with the pointer alone (ADR-0332), on the short path: its
//! keymap file binds the six moves, which its action set requires, to
//! nothing, and it says `BasicGame::pointer_only`. Its player leaves the Key
//! bindings screen with a click, and their keys are kept as saved; the same
//! game without the statement is held there for its first unbound action.

use shuyi::prelude::{AppInfo, BasicData, BasicGame, GameData, Layer};
use shuyi::ui::screens::BACK_WIDGET;
use shuyi::ui::screens::key_bindings::KeyBindingsScreen;

shuyi::action_set! {
    /// The six, and the box pusher's undo.
    pub enum Action: UiAction + {
        /// Take back the last move.
        Undo: optional repeat,
    }
}

type Data = BasicData<Action>;

/// The box pusher's files (`site/tutorial/10-ship`), with a keymap that
/// binds nothing.
static FILES: &[(&str, &[u8])] = &[
    (
        "en.ron",
        include_bytes!("../../../site/tutorial/10-ship/crates/game/files/en.ron"),
    ),
    (
        "font/atlas.png",
        include_bytes!("../../../site/tutorial/10-ship/crates/game/files/font/atlas.png"),
    ),
    (
        "font/atlas.ron",
        include_bytes!("../../../site/tutorial/10-ship/crates/game/files/font/atlas.ron"),
    ),
    ("keymap.ron", include_bytes!("pointer_only/keymap.ron")),
    (
        "palette.ron",
        include_bytes!("../../../site/tutorial/10-ship/crates/game/files/palette.ron"),
    ),
];

/// The game, opening on its Key bindings screen: popping it quits.
fn game() -> BasicGame<Action> {
    let app = AppInfo::new("Clicks Only", "dev.shuyi.clicks-only", "0.1.0");
    BasicGame::new(app, Layer::table("files", FILES), |ctx| {
        Box::new(KeyBindingsScreen::all(ctx))
    })
}

/// The Key bindings screen on top of `h`'s game.
fn bindings(h: &shuyi::platform::harness::Harness<Data>) -> &KeyBindingsScreen<Data> {
    h.screen::<KeyBindingsScreen<Data>>()
        .unwrap_or_else(|| panic!("no Key bindings screen: {:?}", h.screens()))
}

#[test]
fn a_game_says_it_is_pointer_only_where_it_is_built() {
    let keys = game().ctx().unwrap_or_else(|why| panic!("{why}"));
    assert!(!keys.game.is_pointer_only() && keys.shows_controller());
    let clicked = game().pointer_only().ctx().unwrap();
    assert!(clicked.game.is_pointer_only() && !clicked.shows_controller());
}

#[test]
fn its_player_leaves_the_key_bindings_screen_with_nothing_bound() {
    let mut h = game().pointer_only().harness();
    let view = bindings(&h).view(h.ctx());
    // Every action is optional, and none holds the player.
    let headings: Vec<&str> = view.groups.iter().map(|g| g.heading.as_str()).collect();
    assert_eq!(headings, ["Optional"]);
    let rows = &view.groups[0].rows;
    assert_eq!(rows.len(), 7);
    assert!(rows.iter().all(|r| r.unmapped && !r.blocks_leaving));
    h.click_hit(BACK_WIDGET, 0);
    assert!(h.quit_requested(), "{}", h.snapshot());
}

#[test]
fn the_same_game_without_the_statement_is_held_for_its_first_action() {
    let mut h = game().no_controller().harness();
    h.click_hit(BACK_WIDGET, 0);
    assert!(!h.quit_requested());
    assert_eq!(bindings(&h).message(), Some("Give Up a key first"));
}
