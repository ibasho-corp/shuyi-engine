//! A game that takes no controller (ADR-0246), on the short path: its
//! action set marks one action `optional`, its keymap file binds no
//! button, and it says `BasicGame::no_controller`. Its player leaves the
//! Key bindings screen with keys only; the same game without the
//! statement is held there for its buttons.

use shuyi::assets::keymap::ActionSet;
use shuyi::prelude::{AppInfo, BasicData, BasicGame, GameData, Layer};
use shuyi::ui::screens::key_bindings::{KeyBindingsScreen, Side};

shuyi::action_set! {
    /// The six, and a shortcut the player may leave with no key.
    pub enum Action: UiAction + {
        /// Take back the last move.
        Undo: optional repeat,
    }
}

type Data = BasicData<Action>;

/// The box pusher's files (`site/tutorial/10-ship`), with a keymap that
/// binds no button.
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
    ("keymap.ron", include_bytes!("no_controller/keymap.ron")),
    (
        "palette.ron",
        include_bytes!("../../../site/tutorial/10-ship/crates/game/files/palette.ron"),
    ),
];

/// The game, opening on its Key bindings screen: popping it quits.
fn game() -> BasicGame<Action> {
    let app = AppInfo::new("Keys Only", "dev.shuyi.keys-only", "0.1.0");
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
fn a_game_says_it_takes_no_controller_where_it_is_built() {
    let taking = game().ctx().unwrap_or_else(|why| panic!("{why}"));
    assert!(taking.game.takes_controller() && taking.shows_controller());
    let keys_only = game().no_controller().ctx().unwrap();
    assert!(!keys_only.game.takes_controller() && !keys_only.shows_controller());
}

#[test]
fn its_player_leaves_the_key_bindings_screen_with_keys_only() {
    let mut h = game().no_controller().harness();
    let screen = bindings(&h);
    assert!(screen.is_keyboard_only());
    assert_eq!(screen.side(), Side::Keyboard);
    let view = screen.view(h.ctx());
    // No controller side: no switch, key columns, and the optional action
    // under its own heading with nothing bound.
    assert_eq!(view.switch, None);
    assert_eq!(view.columns, ["Key 1", "Key 2", "Key 3"]);
    let groups: Vec<(&str, Vec<&str>)> = view
        .groups
        .iter()
        .map(|g| {
            (
                g.heading.as_str(),
                g.rows.iter().map(|r| r.label.as_str()).collect(),
            )
        })
        .collect();
    assert_eq!(
        groups,
        [
            (
                "Must have a key",
                vec!["Up", "Down", "Left", "Right", "Confirm", "Cancel"]
            ),
            ("Optional", vec!["Undo"]),
        ]
    );
    let undo = view.row(Action::Undo).unwrap();
    assert!(undo.unmapped && !undo.blocks_leaving);
    // The frame names no controller and no button.
    let frame = h.snapshot();
    assert!(!frame.contains("Controller"), "{frame}");
    assert!(!frame.contains("Button"), "{frame}");
    // A controller's button changes nothing of what the screen shows.
    h.pad("North");
    assert_eq!(bindings(&h).side(), Side::Keyboard);
    // Cancel leaves: every required action has a key, and that is enough.
    assert!(Action::ALL.iter().any(|a| a.is_required()));
    h.act(Action::Cancel);
    assert!(h.quit_requested(), "{}", h.snapshot());
}

#[test]
fn the_same_game_taking_a_controller_is_held_for_its_buttons() {
    let mut h = game().harness();
    assert!(!bindings(&h).is_keyboard_only());
    assert!(bindings(&h).view(h.ctx()).switch.is_some());
    h.act(Action::Cancel);
    assert!(!h.quit_requested());
    let screen = bindings(&h);
    assert_eq!(screen.side(), Side::Controller);
    assert_eq!(screen.message(), Some("Give Up a button first"));
}
