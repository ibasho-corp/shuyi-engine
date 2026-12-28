//! The player's settings over two starts on one storage: the engine saves
//! its own and the game's look, and reads the records the game wrote
//! before the engine did (`tests/fixtures/settings/`).

use hello_grid::settings::Prefs;
use hello_grid::{Hello, MapLook};
use shuyi::prelude::Ctx;
use shuyi::prelude::audio::groups::{MUSIC, SFX};
use shuyi::prelude::text::LangCode;
use shuyi::ui::frame::console::ScaleMode;
use shuyi::ui::frame_cap::FrameCap;
use shuyi::ui::profiles::ProfileId;
use shuyi::ui::settings::{Motion, SETTINGS_KEY, Settings, TextSpeed};
use shuyi::ui::storage::{MemoryStorage, Storage};

/// The game started on `storage`.
fn start(storage: Box<dyn Storage>) -> Ctx<Hello> {
    hello_grid::ctx(0).with_storage(storage)
}

#[test]
fn the_next_start_has_the_voices_the_layout_and_the_look() {
    let mut ctx = start(Box::new(MemoryStorage::new()));
    ctx.change_settings(|s| {
        s.voices = false;
        s.volumes.set(MUSIC, 12);
        s.game.look = MapLook::Tiles;
    })
    .unwrap();
    let layout = ctx.shown_layout().unwrap();
    ctx.choose_layout(layout).unwrap();
    let kept = ctx.settings().clone();
    let mut again = start(ctx.storage.into_computer());
    assert_eq!(*again.settings(), kept);
    assert!(!again.settings().voices);
    assert_eq!(again.settings().layout(), Some(layout));
    assert_eq!(again.settings().game.look, MapLook::Tiles);
    assert_eq!(again.take_warnings(), Vec::<String>::new());
}

#[test]
fn the_records_from_before_the_engine_saved_its_own_read_whole() {
    let mut expected = Settings::<Prefs>::default();
    expected.game.look = MapLook::Tiles;
    expected.text_speed = TextSpeed::Fast;
    expected.fullscreen = true;
    // The linear volumes of the oldest records read where they sound the
    // same.
    let mut oldest = expected.clone();
    oldest.volumes.set(MUSIC, 85);
    oldest.volumes.set(SFX, 97);
    let text = include_str!("../fixtures/settings/linear_volumes.ron");
    assert_eq!(Settings::from_ron(text), Ok(oldest));
    expected.volumes.set(MUSIC, 3);
    expected.volumes.set(SFX, 7);
    expected.frame_cap = FrameCap::Off;
    expected.scale = Some(ScaleMode::Fit);
    expected.language = LangCode::new("ja");
    expected.motion = Motion::Reduced;
    expected.shake_strength = 40;
    expected.flashing = false;
    let text = include_str!("../fixtures/settings/before_4161.ron");
    assert_eq!(Settings::from_ron(text), Ok(expected.clone()));
    // And the game starts on it.
    let mut storage = MemoryStorage::new();
    storage
        .write(&ProfileId::FIRST.key(SETTINGS_KEY), text)
        .unwrap();
    assert_eq!(*start(Box::new(storage)).settings(), expected);
}
