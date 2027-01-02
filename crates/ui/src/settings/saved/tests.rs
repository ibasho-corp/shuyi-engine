//! The saved form: every setting reads back, the forms games wrote before
//! the engine saved its own settings read with every value kept, and a
//! part that can't be read takes nothing else with it.

use super::*;
use crate::audio::groups::{MUSIC, SFX, VOICE};
use crate::input::sample::LEFT_HANDED;
use crate::toy::{Prefs, Theme};
use shuyi_assets::lang::LangCode;

fn volumes(set: &[(&str, u8)]) -> Volumes {
    let mut volumes = Volumes::default();
    for &(group, volume) in set {
        volumes.set(group, volume);
    }
    volumes
}

/// Settings with every one of the engine's off its default. Neither this
/// nor the check below has a `..`: a new setting doesn't compile until it
/// is here.
fn all_changed<S: GameSettings>(theme: S::Theme, game: S) -> Settings<S> {
    let changed = Settings {
        text_speed: TextSpeed::Instant,
        fullscreen: true,
        theme,
        named_theme: Some("dusk".to_owned()),
        volumes: volumes(&[("ambience", 30), (MUSIC, 0)]),
        voices: false,
        frame_cap: FrameCap::Fps(144),
        scale: Some(ScaleMode::Fit),
        layout: Some(LEFT_HANDED),
        language: LangCode::new("pt-BR"),
        motion: Motion::Reduced,
        shake_strength: 40,
        flashing: false,
        show_frame_rate: true,
        text_size: 2,
        game,
    };
    let Settings {
        text_speed,
        fullscreen,
        theme: _,
        named_theme,
        volumes,
        voices,
        frame_cap,
        scale,
        layout,
        language,
        motion,
        shake_strength,
        flashing,
        show_frame_rate,
        text_size,
        game: _,
    } = Settings::<S>::default();
    assert_ne!(changed.text_speed, text_speed);
    assert_ne!(changed.fullscreen, fullscreen);
    assert_ne!(changed.named_theme, named_theme);
    assert_ne!(changed.volumes, volumes);
    assert_ne!(changed.voices, voices);
    assert_ne!(changed.frame_cap, frame_cap);
    assert_ne!(changed.scale, scale);
    assert_ne!(changed.layout, layout);
    assert_ne!(changed.language, language);
    assert_ne!(changed.motion, motion);
    assert_ne!(changed.shake_strength, shake_strength);
    assert_ne!(changed.flashing, flashing);
    assert_ne!(changed.show_frame_rate, show_frame_rate);
    assert_ne!(changed.text_size, text_size);
    changed
}

fn prefs(speed: u8) -> Prefs {
    Prefs {
        speed,
        ..Prefs::default()
    }
}

#[test]
fn every_setting_is_saved_and_reads_back() {
    let none = all_changed((), ());
    assert_eq!(Settings::from_ron(&none.to_ron()), Ok(none));
    let toy = all_changed(Theme::Night, prefs(7));
    assert_ne!(toy.theme, Theme::default());
    assert_ne!(toy.game, Prefs::default());
    assert_eq!(Settings::from_ron(&toy.to_ron()), Ok(toy));
}

#[test]
fn the_record_has_the_engines_fields_at_its_top_and_the_games_in_game() {
    let toy = all_changed(Theme::Night, prefs(7));
    assert_eq!(
        toy.to_ron(),
        "(text_speed:Instant,fullscreen:true,volumes:{\"ambience\":30,\"music\":0},\
         voices:false,frame_cap:Fps(144),scale:Some(fit),layout:Some(\"LeftHanded\"),\
         language:Some(\"pt-BR\"),motion:Reduced,shake_strength:40,flashing:false,\
          show_frame_rate:true,text_size:2,theme:Night,named_theme:Some(\"dusk\"),\
          game:(speed:7))"
    );
    // The engine's fields read without the game's types.
    let (engines, _) = Settings::<()>::read(&toy.to_ron());
    assert_eq!(engines, all_changed((), ()));
}

#[test]
fn the_form_of_a_game_with_no_settings_reads_whole() {
    let read = Settings::<()>::from_ron(include_str!(
        "../../../tests/fixtures/settings/no_settings.ron"
    ));
    let expected = Settings {
        text_speed: TextSpeed::Fast,
        named_theme: None,
        volumes: volumes(&[("ambience", 30), (SFX, 12)]),
        // Written before the settings were added: off, and the first size.
        show_frame_rate: false,
        text_size: 0,
        ..all_changed((), ())
    };
    assert_eq!(read, Ok(expected));
    let read = Settings::<()>::from_ron(include_str!(
        "../../../tests/fixtures/settings/no_settings_linear_volumes.ron"
    ));
    let expected = Settings {
        text_speed: TextSpeed::Fast,
        fullscreen: true,
        volumes: volumes(&[(MUSIC, 85), (SFX, 97), (VOICE, 100)]),
        ..Settings::default()
    };
    assert_eq!(read, Ok(expected));
}

/// The settings of a game whose old form has a version, and reads five.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
struct Versioned {
    animations: bool,
    zoom: i32,
}

impl Default for Versioned {
    fn default() -> Self {
        Self {
            animations: true,
            zoom: 4,
        }
    }
}

/// What [`Versioned`]'s game reads itself of its old form.
#[derive(Deserialize)]
struct OldVersioned {
    version: u32,
    animations: bool,
    zoom: i32,
    #[serde(default, deserialize_with = "old_volume")]
    music_volume: Option<u8>,
    #[serde(default, deserialize_with = "old_volume")]
    sound_volume: Option<u8>,
    #[serde(default, deserialize_with = "old_volume")]
    voice_volume: Option<u8>,
}

impl GameSettings for Versioned {
    type Theme = Theme;

    fn from_old_ron(text: &str, mut settings: Settings<Self>) -> Result<Settings<Self>, String> {
        let old: OldVersioned = value(text)?;
        if !(1..=5).contains(&old.version) {
            return Err(format!("version {} isn't 5", old.version));
        }
        // This game's volumes are a share of full, so an old one keeps its
        // number, and 80 was the default.
        for (group, volume) in [
            (MUSIC, old.music_volume),
            (SFX, old.sound_volume),
            (VOICE, old.voice_volume),
        ] {
            match volume {
                Some(80) => {
                    settings.volumes.remove(group);
                }
                Some(volume) => settings.volumes.set(group, volume),
                None => {}
            }
        }
        settings.game = Self {
            animations: old.animations,
            // The zoom was a step before version 5.
            zoom: if old.version < 5 {
                old.zoom * 2
            } else {
                old.zoom
            },
        };
        Ok(settings)
    }
}

#[test]
fn a_game_reads_its_own_older_versions() {
    let game = Versioned {
        animations: false,
        zoom: 2,
    };
    let expected = Settings::<Versioned> {
        text_speed: TextSpeed::Slow,
        fullscreen: true,
        theme: Theme::Night,
        volumes: volumes(&[(MUSIC, 35), (VOICE, 10)]),
        voices: false,
        layout: Some(LEFT_HANDED),
        game,
        ..Settings::default()
    };
    let read = Settings::from_ron(include_str!(
        "../../../tests/fixtures/settings/versioned_2.ron"
    ));
    assert_eq!(read, Ok(expected.clone()));
    let expected = Settings {
        text_speed: TextSpeed::Fast,
        volumes: volumes(&[(MUSIC, 35), (SFX, 0)]),
        language: LangCode::new("ja"),
        ..expected
    };
    let read = Settings::from_ron(include_str!(
        "../../../tests/fixtures/settings/versioned_5.ron"
    ));
    assert_eq!(read, Ok(expected.clone()));
    // Written again, it is in the engine's form.
    assert_eq!(Settings::from_ron(&expected.to_ron()), Ok(expected));
    // A version the game can't read leaves the engine's settings.
    let (read, why) =
        Settings::<Versioned>::read("(version:6,fullscreen:true,animations:false,zoom:2)");
    assert!(read.fullscreen);
    assert_eq!(read.game, Versioned::default());
    assert_eq!(why, ["the game's settings: version 6 isn't 5"]);
}

#[test]
fn a_part_that_cant_be_read_leaves_the_others() {
    let (read, why) = Settings::<Prefs>::read("(fullscreen:true,theme:Dusk,game:(speed:\"fast\"))");
    let expected = Settings {
        fullscreen: true,
        ..Settings::default()
    };
    assert_eq!(read, expected);
    assert_eq!(why.len(), 2, "{why:?}");
    assert!(why[0].starts_with("the theme: unreadable: "), "{why:?}");
    assert!(
        why[1].starts_with("the game's settings: unreadable: "),
        "{why:?}"
    );
    // `from_ron` reads the whole form or nothing.
    assert_eq!(
        Settings::<Prefs>::from_ron("(theme:Dusk)"),
        Err(why[0].clone())
    );
    // The same in a save from before `game`.
    let (read, why) = Settings::<Prefs>::read("Toy(fullscreen:true,speed:\"fast\")");
    assert_eq!(read, expected);
    assert_eq!(why.len(), 1, "{why:?}");
    // One of the engine's fields: the whole record is at its defaults.
    let (read, why) = Settings::<Prefs>::read("(fullscreen:maybe,game:(speed:3))");
    assert_eq!(read, Settings::default());
    assert!(
        why.len() == 1 && why[0].starts_with("unreadable: "),
        "{why:?}"
    );
}

/// A part RON can't write is `None` in the record, in a release build.
/// Written as `game:None`, it would read as a part that can't be read.
#[test]
fn a_part_that_cant_be_written_is_left_out() {
    let text = ron::to_string(&Record::default()).unwrap();
    assert!(
        !text.contains("theme:") && !text.contains("game:"),
        "{text}"
    );
    let read = Settings::<Prefs>::read(&text);
    assert_eq!(read, (Settings::default(), Vec::new()), "{text}");
}

#[test]
fn an_engine_field_reads_bare_or_as_an_option() {
    let read = |text| Settings::<()>::from_ron(text).map(|s| (s.voices, s.shake_strength));
    assert_eq!(read("(voices:false,shake_strength:5)"), Ok((false, 5)));
    let some = "(voices:Some(false),shake_strength:Some(5))";
    assert_eq!(read(some), Ok((false, 5)));
    assert_eq!(read("(voices:None,shake_strength:None)"), Ok((true, 100)));
    assert_eq!(read("()"), Ok((true, 100)));
    assert!(read("(voices:Some(3))").is_err());
}

#[test]
fn the_name_before_a_record_is_any_or_none() {
    for text in ["(speed:3)", "Toy(speed:3)", " Settings (speed:3)"] {
        let read = Settings::<Prefs>::from_ron(text).map(|s| s.game.speed);
        assert_eq!(read, Ok(3), "{text}");
    }
    assert_eq!(unnamed("nonsense"), "nonsense");
}
