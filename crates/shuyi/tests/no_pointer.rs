//! A game that takes no pointer (ADR-0288), on the short path: it says
//! `BasicGame::no_pointer`, and a click then picks nothing on an engine
//! screen and shows no hand. The same game without the statement answers
//! both.

use shuyi::prelude::{AppInfo, BasicData, BasicGame, GameData, Layer};
use shuyi::ui::input::CursorShape;
use shuyi::ui::screens::key_bindings::KeyBindingsScreen;

shuyi::action_set! {
    /// The six, and the box pusher's undo.
    pub enum Action: UiAction + {
        /// Take back the last move.
        Undo: optional repeat,
    }
}

type Data = BasicData<Action>;

/// The box pusher's files (`site/tutorial/10-ship`).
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
    (
        "keymap.ron",
        include_bytes!("../../../site/tutorial/10-ship/crates/game/files/keymap.ron"),
    ),
    (
        "palette.ron",
        include_bytes!("../../../site/tutorial/10-ship/crates/game/files/palette.ron"),
    ),
];

/// The game, opening on its Key bindings screen.
fn game() -> BasicGame<Action> {
    let app = AppInfo::new("Keys Only", "dev.shuyi.keys-only", "0.1.0");
    BasicGame::new(app, Layer::table("files", FILES), |ctx| {
        Box::new(KeyBindingsScreen::all(ctx))
    })
}

/// The first pixel of the frame shown that a pointer can click.
fn a_clickable_pixel(h: &shuyi::platform::harness::Harness<Data>) -> (i32, i32) {
    let buffer = h.game().buffer();
    let (width, height) = buffer.spec().px();
    (0..height)
        .flat_map(|y| (0..width).map(move |x| (x, y)))
        .find(|&(x, y)| CursorShape::over(buffer.hit_at(x, y)) == CursorShape::Hand)
        .unwrap_or_else(|| panic!("no hit area: {}", h.snapshot()))
}

#[test]
fn a_game_says_it_takes_no_pointer_where_it_is_built() {
    let taking = game().ctx().unwrap_or_else(|why| panic!("{why}"));
    assert!(taking.game.takes_pointer());
    let keys_only = game().no_pointer().ctx().unwrap();
    assert!(!keys_only.game.takes_pointer());
}

#[test]
fn a_click_picks_a_slot_only_in_a_game_that_takes_a_pointer() {
    for takes in [true, false] {
        let mut h = if takes {
            game().harness()
        } else {
            game().no_pointer().harness()
        };
        let (x, y) = a_clickable_pixel(&h);
        h.point(x, y);
        let hand = if takes {
            CursorShape::Hand
        } else {
            CursorShape::Arrow
        };
        assert_eq!(h.cursor_shape(), hand, "{takes}");
        let before = h.snapshot();
        // Confirm's second key.
        h.click_text("Space");
        assert_eq!(h.snapshot() != before, takes, "{}", h.snapshot());
    }
}
