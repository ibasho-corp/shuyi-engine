//! The context's services on the toy game: text, keys and layouts,
//! voices, music picks, settings and profiles; and what a game gets when
//! it leaves [`GameData`]'s defaults alone.

use super::*;

use shuyi_assets::keymap::{Button, Chord, Key, RepeatDef};

use crate::audio::AudioRequest;
use crate::audio::groups::{MASTER, MUSIC, SFX, UI, VOICE};
use crate::input::help_keys::key_name;
use crate::storage::{FaultyStorage, MemoryStorage};
use crate::toy::{Action, DEBUG_LANG, LEFT_HANDED, Prefs, RIGHT_HANDED, Theme, Toy, ToyCtx, Voice};
use crate::toy::{ctx, first_launch};

/// The toy's settings.
type Settings = crate::settings::Settings<Prefs>;

fn code(code: &str) -> LangCode {
    LangCode::new(code).unwrap()
}

/// A storage whose every operation fails.
fn failing() -> FaultyStorage {
    FaultyStorage::new().failing_all()
}

/// A first launch on `storage`.
fn launch(storage: impl Storage + 'static) -> ToyCtx {
    first_launch().with_storage(Box::new(storage))
}

#[test]
fn a_new_ctx_starts_on_the_games_palette_console_and_picker_keys() {
    let c = first_launch();
    let toy = Toy::new();
    let day = Palette::new::<EngineColor>(toy.palette_def()).unwrap();
    assert_eq!(c.palette, day);
    assert_eq!(c.console, ConsoleSpec::text(40, 20));
    assert_eq!(c.keymap, Keymap::layout_picker(toy.keymap_def()));
    assert_eq!(c.layout(), None);
    assert_eq!(c.saved_layout(), None);
    assert_eq!(c.device, Device::Keyboard);
    assert_eq!(*c.settings(), Settings::default());
    assert_eq!(c.profiles().all().len(), 1);
    assert_eq!(c.profiles().all()[0].name, "Player 1");
    assert_eq!(c.debug_tools, crate::DEBUG_TOOLS);
    assert_eq!(c.idle_motion, IdleMotion::Off);
    assert_eq!(c.platform, PlatformFacts::default());
    assert_eq!(c.key_prompt, KeyPrompt::Off);
    assert_eq!(c.music_seed, DEFAULT_MUSIC_SEED);
    assert_eq!(c.music_clock, None);
    let found = c.audio.pending();
    assert!(found.is_empty(), "{found:?}");
    assert!(c.clock_s.abs() < f64::EPSILON);
    assert!(c.settings().voices);
    assert!(!c.has_voices());
    assert_eq!(c.lang, LangCode::default());
    assert!(c.game.applied.is_empty(), "nothing loaded yet");
}

#[test]
fn a_palette_lacking_colors_is_refused_with_their_names() {
    let toy = Toy::new();
    let mut def = toy.palette_def().clone();
    def.colors.remove("text");
    def.colors.remove("border");
    let err = Ctx::new(toy.with_palette(def).without_themes()).unwrap_err();
    assert_eq!(err, ["text", "border"]);
}

#[test]
fn text_comes_from_the_language_in_use() {
    let mut c = ctx();
    assert_eq!(c.text("home.greeting"), "Hello, {name}");
    c.lang = code(DEBUG_LANG);
    assert_eq!(c.effective_lang(), &code(DEBUG_LANG));
    assert_eq!(c.text("home.greeting"), "HELLO, {name}");
    // Stale and missing entries are the source's, English.
    assert_eq!(c.text("menu.title"), "Menu");
    assert_eq!(c.text("profile.numbered"), "Player {n}");
    // The debug language is only for builds with debug tools.
    c.debug_tools = false;
    assert_eq!(c.effective_lang(), &LangCode::default());
    assert_eq!(c.text("home.greeting"), "Hello, {name}");
    // Another language with no pack is English, debug tools or not.
    c.lang = code("zz");
    assert_eq!(c.effective_lang(), &code("zz"));
    assert_eq!(c.text("home.greeting"), "Hello, {name}");
}

#[test]
#[cfg(debug_assertions)]
#[should_panic(expected = "text key not in the source text: \"home.nope\"")]
fn an_unknown_text_key_panics_in_debug_builds() {
    let c = ctx();
    let _ = c.text("home.nope");
}

#[test]
fn text_with_fills_values_then_the_keys_actions_are_on() {
    let mut c = ctx();
    assert_eq!(
        c.text_with("home.help", &[]),
        "f opens · d quits · arrows {Nope}"
    );
    assert_eq!(
        c.text_with("home.greeting", &[("name", &"Mei")]),
        "Hello, Mei"
    );
    // A value named like an action fills it instead.
    assert_eq!(
        c.text_with("home.help", &[("Confirm", &7)]),
        "7 opens · d quits · arrows {Nope}"
    );
    c.use_layout(LEFT_HANDED);
    assert_eq!(
        c.text_with("home.help", &[]),
        "j opens · k quits · w\u{a0}a\u{a0}s\u{a0}d {Nope}"
    );
    c.lang = code(DEBUG_LANG);
    assert_eq!(c.text_with("home.greeting", &[("name", &1)]), "HELLO, 1");
}

/// The toy with two messages in English, `keys.count` (a plural) and
/// `keys.turn` (a select on the device), and a `ru` pack that lacks both;
/// the player's language `ru`.
fn russian_ctx() -> ToyCtx {
    let pack = r#"(
        info: (name: "Русский", made_by: Machine),
        ui: {"menu.title": (key: "menu.title", source: "Menu", text: "Меню")},
        data: {},
        lines: {},
    )"#;
    let toy = Toy::default().with_lang(|mut english| {
        let count = "{n, plural, one {# key} other {# keys}}";
        english.insert("keys.count".into(), count.into());
        let turn = "{device, select, playdate {Crank {Confirm}} other {Turn}} on {target}";
        english.insert("keys.turn".into(), turn.into());
        let pack = ron::from_str(pack).unwrap();
        Lang::new(english, [(code("ru"), pack)].into())
    });
    let mut c = Ctx::new(toy).unwrap();
    c.use_layout(crate::toy::RIGHT_HANDED);
    c.lang = code("ru");
    c
}

#[test]
fn a_text_the_pack_lacks_is_filled_by_the_rules_of_the_language_it_is_in() {
    let c = russian_ctx();
    assert_eq!(c.text("menu.title"), "Меню");
    // English's rules, not Russian's: 21 is `one` in Russian.
    assert_eq!(c.text_with("keys.count", &[("n", &21)]), "21 keys");
    assert_eq!(c.text_with("keys.count", &[("n", &1u8)]), "1 key");
    let label = crate::text::Label::key("keys.count").with_arg("n", 21);
    assert_eq!(c.label(&label), "21 keys");
    // Text the caller has is filled by the language it names.
    let ru = "{n, plural, one {# ключ} few {# ключа} many {# ключей} other {# ключа}}";
    assert_eq!(c.fill_text(ru, "ru", &[("n", &21)]), "21 ключ");
    assert_eq!(c.fill_text(ru, "ru", &[("n", &22)]), "22 ключа");
    assert_eq!(c.fill_text(ru, "en", &[("n", &21)]), "21 ключа");
}

#[test]
fn a_select_on_the_device_chooses_by_the_device_pressed_last() {
    let mut c = russian_ctx();
    let tip = "{device, select, playdate {A {Confirm}} other {B}}";
    assert_eq!(c.text_with("keys.turn", &[]), "Turn on desktop");
    assert_eq!(c.fill_text(tip, "en", &[]), "B");
    c.device = Device::Pad(crate::input::pad::PadKind::Playdate);
    let crank = c.text_with("keys.turn", &[]);
    assert!(
        crank.starts_with("Crank ") && crank.ends_with(" on desktop"),
        "{crank}"
    );
    assert!(c.fill_text(tip, "en", &[]).starts_with("A "));
    // The key's name in the chosen branch is a key span.
    let styled = c.text_styled("keys.turn", &[]);
    assert_eq!(styled.spans()[1].role, Some(crate::text::TextRole::Key));
    // A value the caller passes under the same name wins.
    assert_eq!(c.fill_text(tip, "en", &[("device", &"keyboard")]), "B");
    c.platform.target = "web".into();
    assert!(c.text_with("keys.turn", &[]).ends_with(" on web"));
    c.device = Device::Keyboard;
    assert_eq!(c.fill_text("{device}", "en", &[]), "keyboard");
}

#[test]
fn every_device_has_a_value_a_message_knows() {
    let mut devices = vec![Device::Keyboard];
    devices.extend(
        crate::input::pad::PadKind::ALL
            .iter()
            .map(|&k| Device::Pad(k)),
    );
    let mut values: Vec<&str> = devices.iter().map(|d| d.message_value()).collect();
    let mut known = shuyi_assets::message::DEVICES.to_vec();
    values.sort_unstable();
    known.sort_unstable();
    assert_eq!(values, known);
}

#[test]
fn a_label_is_a_keys_text_in_the_players_language_or_text_as_it_is() {
    use crate::text::Label;
    let mut c = ctx();
    let greeting = Label::key("home.greeting").with_arg("name", "Mei");
    assert_eq!(c.label(&greeting), "Hello, Mei");
    assert_eq!(
        c.label(&Label::key("home.help")),
        "f opens · d quits · arrows {Nope}"
    );
    assert_eq!(c.label(&Label::from("home.greeting")), "home.greeting");
    // Text takes no values.
    assert_eq!(
        c.label(&Label::from("{name}").with_arg("name", 1)),
        "{name}"
    );
    c.lang = code(DEBUG_LANG);
    assert_eq!(c.label(&greeting), "HELLO, Mei");
}

#[test]
fn help_keys_name_keys_on_the_device_with_the_languages_words() {
    let mut c = ctx();
    assert_eq!(c.help_keys().not_mapped(), "! not mapped");
    assert_eq!(c.help_keys().device(), Device::Keyboard);
    let cursor_keys = crate::input::help_keys::cursor_keys_name;
    assert_eq!(cursor_keys(c.help_keys()), "arrows");
    c.lang = code(DEBUG_LANG);
    assert_eq!(cursor_keys(c.help_keys()), "ARROWS");
    c.device = Device::Pad(crate::input::pad::PadKind::Xbox);
    assert_eq!(c.help_keys().device(), c.device);
    c.keymap = Keymap::new([], RepeatDef::default());
    assert_eq!(key_name(c.help_keys(), Action::Confirm), "! not mapped");
}

#[test]
fn music_picks_roll_afresh_each_time_from_the_seed() {
    let mut c = ctx();
    c.music_seed = 0x29;
    let manifest = c.game.audio.clone();
    let expected: Vec<_> = (0..32)
        .map(|n| pick_from_pool(&manifest, "fights", 0x29 ^ n).map(str::to_owned))
        .collect();
    let picked: Vec<_> = (0..32).map(|_| c.pick_music("fights")).collect();
    assert_eq!(picked, expected);
    assert!(picked.iter().all(Option::is_some));
    // An unknown pool picks nothing, but counts as a pick.
    assert_eq!(c.pick_music("nope"), None);
    let next = pick_from_pool(&manifest, "fights", 0x29 ^ 0x21).map(str::to_owned);
    assert_eq!(c.pick_music("fights"), next);
}

fn play(line: &LineId, variant: Voice) -> AudioRequest<Voice> {
    AudioRequest::PlayVoice {
        line: line.clone(),
        variant,
    }
}

/// A line with a clip is asked for; one without, or with voices off, is
/// not.
#[test]
fn only_lines_with_a_playable_clip_are_said() {
    let mut c = ctx();
    let lines = c.game.lines();
    // No manifest yet: nothing has a voice.
    c.play_voice(&lines[0]);
    assert!(!c.has_voice(&lines[0]));
    let found = c.audio.pending();
    assert!(found.is_empty(), "{found:?}");
    let manifest = c.game.manifest(&[(0, "Only")]);
    c.set_voice_manifest(&manifest);
    let found = c.take_warnings();
    assert!(found.is_empty(), "{found:?}");
    assert!(c.has_voice(&lines[0]));
    assert!(!c.has_voice(&lines[1]));
    c.play_voice(&lines[0]);
    c.play_voice(&lines[1]);
    c.stop_voice();
    assert_eq!(
        c.audio.take(),
        [play(&lines[0], Voice::Only), AudioRequest::StopVoice]
    );
    c.play_voice(&lines[0]);
    // Turning voices off stops the one playing; the clips are still there.
    assert!(c.preview_settings(|s| s.voices = false));
    assert_eq!(
        c.audio.take(),
        [play(&lines[0], Voice::Only), AudioRequest::StopVoice]
    );
    assert!(c.has_voices());
    assert!(!c.has_voice(&lines[0]));
    c.play_voice(&lines[0]);
    c.preload_voices(&lines);
    let found = c.audio.pending();
    assert!(found.is_empty(), "{found:?}");
    // Stopping is always passed on: a voice may still be playing.
    c.stop_voice();
    assert_eq!(c.audio.take(), [AudioRequest::StopVoice]);
}

/// A line whose words change plays the clip of the game's variant.
#[test]
fn a_split_line_plays_the_games_variant() {
    let mut c = ctx();
    let lines = c.game.lines();
    let manifest = c.game.manifest(&[(1, "Low"), (1, "High")]);
    c.set_voice_manifest(&manifest);
    let found = c.take_warnings();
    assert!(found.is_empty(), "{found:?}");
    c.game.voice = Voice::Low;
    c.play_voice(&lines[1]);
    c.game.voice = Voice::High;
    c.play_voice(&lines[1]);
    assert_eq!(
        c.audio.take(),
        [play(&lines[1], Voice::Low), play(&lines[1], Voice::High)]
    );
}

#[test]
fn preload_lists_the_playable_clips_in_script_order() {
    let mut c = ctx();
    let lines = c.game.lines();
    let manifest = c.game.manifest(&[(1, "Only"), (0, "Only")]);
    c.set_voice_manifest(&manifest);
    c.preload_voices(&lines);
    let expected = vec![
        (lines[0].clone(), Voice::Only),
        (lines[1].clone(), Voice::Only),
    ];
    assert_eq!(
        c.audio.take(),
        [AudioRequest::PreloadVoices { lines: expected }]
    );
    let none = c.game.manifest(&[]);
    c.set_voice_manifest(&none);
    c.preload_voices(&lines);
    c.preload_voices(&[]);
    assert!(c.audio.pending().is_empty(), "nothing playable: no request");
}

/// Another language's manifest in place of the one there is: the voice
/// stops and what was loaded ahead is let go; with none, nothing had to.
#[test]
fn a_replaced_manifest_lets_the_old_languages_voices_go() {
    let mut c = ctx();
    let lines = c.game.lines();
    let first = c.game.manifest(&[(0, "Only")]);
    let second = c.game.manifest(&[(1, "Only")]);
    c.replace_voice_manifest(Some(&first));
    assert!(c.has_voice(&lines[0]));
    assert!(c.audio.pending().is_empty(), "there were none");
    let let_go = [
        AudioRequest::StopVoice,
        AudioRequest::PreloadVoices { lines: vec![] },
        AudioRequest::KeepVoices { lines: vec![] },
    ];
    c.replace_voice_manifest(Some(&second));
    assert_eq!(c.audio.take(), let_go);
    assert!(!c.has_voice(&lines[0]) && c.has_voice(&lines[1]));
    c.replace_voice_manifest(None);
    assert_eq!(c.audio.take(), let_go);
    assert!(!c.has_voices());
    let found = c.take_warnings();
    assert!(found.is_empty(), "{found:?}");
}

/// The game answers from the settings and the language text is shown in.
#[test]
fn the_voices_language_is_the_games_answer() {
    let mut c = ctx();
    assert_eq!(c.voice_lang(), None);
    c.game.voice_lang = |settings, shown| (settings.game.speed == 7).then(|| shown.clone());
    assert_eq!(c.voice_lang(), None);
    c.preview_settings(|s| s.game.speed = 7);
    assert_eq!(c.voice_lang().as_ref(), Some(c.effective_lang()));
}

/// Acceptance (3213): the kept set leaves out unplayable lines, is sent
/// even empty (it lets the clips go), and isn't sent with voices off.
#[test]
fn keep_voices_sends_the_playable_set_even_empty_but_not_with_voices_off() {
    let mut c = ctx();
    let lines = c.game.lines();
    let manifest = c.game.manifest(&[(0, "Only")]);
    c.set_voice_manifest(&manifest);
    c.keep_voices(&lines);
    c.keep_voices(&lines[1..2]);
    c.keep_voices(&[]);
    assert_eq!(
        c.audio.take(),
        [
            AudioRequest::KeepVoices {
                lines: vec![(lines[0].clone(), Voice::Only)]
            },
            AudioRequest::KeepVoices { lines: vec![] },
            AudioRequest::KeepVoices { lines: vec![] },
        ],
        "line 1 has no clip; an empty set is still sent"
    );
    assert!(c.preview_settings(|s| s.voices = false));
    c.audio.take();
    c.keep_voices(&lines);
    c.keep_voices(&[]);
    let found = c.audio.pending();
    assert!(found.is_empty(), "voices off: nothing sent, {found:?}");
}

#[test]
fn a_manifest_the_game_refuses_leaves_no_voices_and_a_warning() {
    let mut c = ctx();
    let lines = c.game.lines();
    c.set_voice_manifest(&c.game.manifest(&[(0, "Only")]));
    assert!(c.has_voice(&lines[0]));
    c.set_voice_manifest("not ron");
    let warnings = c.take_warnings();
    assert_eq!(warnings.len(), 1);
    assert!(
        warnings[0].starts_with("no voices: voice.ron:1"),
        "{warnings:?}"
    );
    assert!(!c.has_voice(&lines[0]), "the earlier manifest is gone");
    let found = c.take_warnings();
    assert!(found.is_empty(), "{found:?}");
}

/// A group's volume is the player's, else its default; set back to the
/// default it leaves the settings, so a slider moved away and back is no
/// change.
#[test]
fn a_volume_set_back_to_its_default_is_no_change() {
    let mut c = ctx();
    let defaults = [MASTER, MUSIC, SFX, VOICE, UI].map(|g| c.volume(g));
    assert_eq!(defaults, [100, 97, 97, 97, 100]);
    assert!(c.preview_volume(MUSIC, 40));
    assert!(!c.preview_volume(MUSIC, 40), "the same again");
    assert_eq!(c.volume(MUSIC), 40);
    assert_eq!(c.settings().volumes.get(MUSIC), Some(40));
    assert!(c.preview_volume(MUSIC, 97));
    assert!(c.settings().volumes.is_empty());
    assert_eq!(*c.settings(), Settings::default());
    // Over 100 is 100: `ui`'s default.
    assert!(c.preview_volume(UI, 40));
    assert!(c.preview_volume(UI, 250));
    assert_eq!(c.volume(UI), 100);
    assert!(c.settings().volumes.is_empty());
    assert!(!c.preview_volume(UI, 100));
}

/// The context's groups are the game's: its menus' cues play in `ui`.
#[test]
fn the_sound_groups_are_the_games() {
    let mut c = ctx();
    assert_eq!(c.sound_groups().sound_group("ui_move"), UI);
    let config = crate::audio::AudioConfig {
        cursor_cue: "tick",
        ..crate::audio::AudioConfig::DEFAULT
    };
    c.sound_groups = crate::audio::SoundGroups::new(&config, c.game.audio_manifest());
    assert_eq!(c.sound_groups().sound_group("tick"), UI);
}

/// A volume loaded at its group's default reads as none set: an old save
/// at the old 80 reads as the defaults.
#[test]
fn a_volume_loaded_at_its_default_is_dropped() {
    let mut storage = MemoryStorage::new();
    let old = "Toy(music_volume: 35, sound_volume: 80)";
    let key = ProfileId::FIRST.key(SETTINGS_KEY);
    storage.write(&key, old).unwrap();
    let c = launch(storage);
    assert_eq!((c.volume(MUSIC), c.volume(SFX)), (85, 97));
    assert_eq!(c.settings().volumes.get(SFX), None, "97 is the default");
    let set: Vec<_> = c.settings().volumes.iter().collect();
    assert_eq!(set, [(MUSIC, 85)]);
}

/// In a debug build a group there isn't is a bug in the caller.
#[test]
#[cfg(debug_assertions)]
#[should_panic(expected = "no sound group \"ambience\"")]
fn a_volume_of_a_group_there_isnt_panics_in_a_debug_build() {
    let _ = ctx().volume("ambience");
}

/// Turning voices on, or changing another setting, stops nothing.
#[test]
fn only_turning_voices_off_stops_the_voice() {
    let mut c = ctx();
    c.preview_settings(|s| s.voices = false);
    assert_eq!(c.audio.take(), [AudioRequest::StopVoice]);
    c.preview_settings(|s| s.voices = true);
    c.preview_volume(VOICE, 10);
    c.preview_volume(MUSIC, 10);
    let found = c.audio.pending();
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn use_layout_switches_without_saving() {
    let mut c = first_launch();
    c.use_layout(LEFT_HANDED);
    assert_eq!(c.layout(), Some(LEFT_HANDED));
    let def = c.game.keymap_def().clone();
    assert_eq!(c.keymap, Keymap::for_layout(&def, LEFT_HANDED));
    assert_eq!(
        c.keymap_for(RIGHT_HANDED),
        Keymap::for_layout(&def, RIGHT_HANDED)
    );
    assert_eq!(c.storage.read(SETTINGS_KEY), Ok(None));
    assert_eq!(c.saved_layout(), None);
    assert_eq!(c.with_layout(RIGHT_HANDED).layout(), Some(RIGHT_HANDED));
}

#[test]
fn choose_layout_saves_it_in_the_settings_and_saved_layout_reads_it_back() {
    for layout in [RIGHT_HANDED, LEFT_HANDED] {
        let mut c = first_launch();
        assert_eq!(c.choose_layout(layout), Ok(()));
        assert_eq!(c.layout(), Some(layout));
        assert_eq!(c.settings().layout(), Some(layout));
        let saved = c.storage.read(SETTINGS_KEY).unwrap().unwrap();
        assert_eq!(saved, c.settings().to_ron());
        assert_eq!(c.saved_layout(), Some(layout));
        assert_eq!(c.storage.read("layout"), Ok(None), "never the old key");
    }
}

#[test]
fn the_shown_layout_is_the_one_in_use_else_the_files_first() {
    let c = first_launch();
    assert_eq!(c.shown_layout(), Some(RIGHT_HANDED));
    assert_eq!(c.with_layout(LEFT_HANDED).shown_layout(), Some(LEFT_HANDED));
}

#[test]
fn a_saved_layout_the_keymap_doesnt_list_is_ignored() {
    let mut storage = MemoryStorage::new();
    let first = ProfileId::FIRST;
    storage
        .write(&first.key(SETTINGS_KEY), "Toy(layout: Some(\"Vim\"))")
        .unwrap();
    storage.write(&first.key("layout"), "Dvorak").unwrap();
    let c = launch(storage);
    assert_eq!(c.saved_layout(), None);
    assert_eq!(c.settings().layout(), None);
    // The old key still counts when the settings name an unknown one, and
    // spaces around it don't matter.
    let mut storage = MemoryStorage::new();
    storage
        .write(&first.key(SETTINGS_KEY), "Toy(layout: Some(\"Vim\"))")
        .unwrap();
    storage
        .write(&first.key("layout"), " LeftHanded\n")
        .unwrap();
    let c = launch(storage);
    assert_eq!(c.saved_layout(), Some(LEFT_HANDED));
    assert_eq!(c.settings().layout(), Some(LEFT_HANDED));
    // A layout of the settings beats the old key's.
    let mut storage = MemoryStorage::new();
    storage
        .write(
            &first.key(SETTINGS_KEY),
            "Toy(layout: Some(\"RightHanded\"))",
        )
        .unwrap();
    storage.write(&first.key("layout"), "LeftHanded").unwrap();
    assert_eq!(launch(storage).saved_layout(), Some(RIGHT_HANDED));
}

#[test]
fn settings_are_saved_on_change_and_loaded_with_the_storage() {
    let mut c = ctx();
    assert_eq!(*c.settings(), Settings::default());
    // Nothing changed: nothing written.
    assert_eq!(c.change_settings(|_| {}), Ok(()));
    assert_eq!(c.storage.read(SETTINGS_KEY), Ok(None));
    c.change_settings(|s| {
        s.volumes.set(MUSIC, 3);
        s.game.speed = 5;
    })
    .unwrap();
    assert_eq!(c.volume(MUSIC), 3);
    let saved = c.storage.read(SETTINGS_KEY).unwrap().unwrap();
    assert_eq!(saved, c.settings().to_ron());
    let storage = core::mem::take(&mut c.storage).into_computer();
    let mut again = first_launch().with_storage(storage);
    assert_eq!(again.settings(), c.settings());
    let found = again.take_warnings();
    assert!(found.is_empty(), "{found:?}");
    // The game was told what it loaded.
    assert_eq!(again.game.applied, [(5, None)]);
}

/// The game is told of every change, with what came before; the theme
/// changes the palette.
#[test]
fn a_change_is_applied_to_the_game_and_the_theme_to_the_palette() {
    let mut c = ctx();
    let day = c.palette.clone();
    c.change_settings(|s| s.game.speed = 2).unwrap();
    assert_eq!(c.game.applied, [(2, Some(0))]);
    assert_eq!(c.palette, day);
    c.change_settings(|s| s.theme = Theme::Night).unwrap();
    assert_eq!(c.game.applied[1], (2, Some(2)));
    let night = Palette::new::<EngineColor>(c.game.theme_def(Theme::Night).unwrap()).unwrap();
    assert_eq!(c.palette, night);
    c.change_settings(|s| s.theme = Theme::Day).unwrap();
    assert_eq!(c.palette, day);
    // A theme loaded with the settings is applied too.
    c.change_settings(|s| s.theme = Theme::Night).unwrap();
    let storage = core::mem::take(&mut c.storage).into_computer();
    assert_eq!(first_launch().with_storage(storage).palette, night);
}

/// A game that says nothing of themes by name has none.
#[test]
fn a_game_has_no_themes_by_name_until_it_gives_them() {
    let c = ctx();
    assert_eq!(c.game.named_themes(), [""; 0]);
    assert_eq!(c.game.named_theme("night"), None);
}

/// A previewed change applies at once and is saved only when kept;
/// restoring puts it back and saves nothing unless the storage holds
/// something else.
#[test]
fn previewed_settings_are_saved_only_when_kept() {
    let mut c = ctx();
    assert!(!c.preview_settings(|_| {}));
    let before = c.settings().clone();
    assert!(c.preview_settings(|s| {
        s.theme = Theme::Night;
        s.fullscreen = true;
    }));
    assert!(c.settings().fullscreen);
    assert_ne!(
        c.palette.engine(EngineColor::Text),
        c.palette_for(Theme::Day)
    );
    assert_eq!(c.storage.read(SETTINGS_KEY), Ok(None));
    // Put back: as before, nothing written.
    c.restore_settings(&before).unwrap();
    assert_eq!(*c.settings(), before);
    assert_eq!(
        c.palette.engine(EngineColor::Text),
        c.palette_for(Theme::Day)
    );
    assert_eq!(c.storage.read(SETTINGS_KEY), Ok(None));
    // Kept: written; keeping again writes nothing new.
    c.preview_volume(MUSIC, 3);
    c.keep_settings().unwrap();
    let saved = c.storage.read(SETTINGS_KEY).unwrap().unwrap();
    assert_eq!(
        Settings::from_ron(&saved).unwrap().volumes.get(MUSIC),
        Some(3)
    );
    c.storage.write(SETTINGS_KEY, "marker").unwrap();
    c.keep_settings().unwrap();
    assert_eq!(c.storage.read(SETTINGS_KEY).unwrap().unwrap(), "marker");
    // Restoring what storage holds writes it.
    c.restore_settings(&before).unwrap();
    let saved = c.storage.read(SETTINGS_KEY).unwrap().unwrap();
    assert_eq!(Settings::from_ron(&saved), Ok(before));
    // A layout picked meanwhile saves only the layout.
    c.preview_volume(MUSIC, 9);
    c.choose_layout(LEFT_HANDED).unwrap();
    let saved = c.storage.read(SETTINGS_KEY).unwrap().unwrap();
    let saved = Settings::from_ron(&saved).unwrap();
    assert_eq!(
        (saved.volumes.get(MUSIC), saved.layout()),
        (None, Some(LEFT_HANDED))
    );
    assert_eq!(c.volume(MUSIC), 9);
}

impl ToyCtx {
    /// The text color of `theme`'s palette.
    fn palette_for(&self, theme: Theme) -> crate::frame::color::Rgb {
        let def = self.game.theme_def(theme).unwrap();
        Palette::new::<EngineColor>(def)
            .unwrap()
            .engine(EngineColor::Text)
    }
}

#[test]
fn change_settings_cant_change_the_layout() {
    let mut c = ctx();
    c.choose_layout(LEFT_HANDED).unwrap();
    c.change_settings(|s| *s = Settings::default()).unwrap();
    assert_eq!(c.settings().layout(), Some(LEFT_HANDED));
    assert_eq!(c.layout(), Some(LEFT_HANDED));
    assert!(!c.preview_settings(|s| *s = Settings::default().with_layout(RIGHT_HANDED)));
}

/// A launch over `storage` whose window opened filling the screen.
fn launch_fullscreen(storage: impl Storage + 'static) -> ToyCtx {
    let mut ctx = first_launch();
    ctx.platform = PlatformFacts::default().with_window_mode(crate::WindowMode::Fullscreen);
    ctx.with_storage(Box::new(storage))
}

#[test]
fn the_fullscreen_setting_starts_as_the_window_opened_and_one_toggle_turns_it_off() {
    let mut c = launch_fullscreen(MemoryStorage::new());
    assert!(c.settings().fullscreen);
    c.change_settings(|s| s.fullscreen = !s.fullscreen).unwrap();
    assert!(!c.settings().fullscreen);
    assert!(!launch(MemoryStorage::new()).settings().fullscreen);
    assert!(launch_fullscreen(failing()).settings().fullscreen);
}

#[test]
fn a_saved_fullscreen_setting_wins_over_the_mode_the_window_opened_in() {
    for (saved, fullscreen) in [
        ("(fullscreen:false)", false),
        ("(fullscreen:true)", true),
        ("(voices:false)", true),
        ("nonsense", true),
    ] {
        let mut storage = MemoryStorage::new();
        storage
            .write(&ProfileId::FIRST.key(SETTINGS_KEY), saved)
            .unwrap();
        let c = launch_fullscreen(storage);
        assert_eq!(c.settings().fullscreen, fullscreen, "{saved}");
    }
}

#[test]
fn unreadable_settings_give_the_defaults_and_a_warning() {
    let mut storage = MemoryStorage::new();
    storage
        .write(&ProfileId::FIRST.key(SETTINGS_KEY), "nonsense")
        .unwrap();
    let mut c = launch(storage);
    assert_eq!(*c.settings(), Settings::default());
    let warnings = c.take_warnings();
    assert_eq!(warnings.len(), 1);
    assert!(
        warnings[0].starts_with("settings: unreadable: ")
            && warnings[0].ends_with(", using the defaults"),
        "{warnings:?}"
    );
}

#[test]
fn an_unreadable_part_of_the_games_leaves_the_engines_settings_and_a_warning() {
    let mut storage = MemoryStorage::new();
    let saved = "(fullscreen:true,layout:Some(\"LeftHanded\"),game:(speed:\"fast\"))";
    storage
        .write(&ProfileId::FIRST.key(SETTINGS_KEY), saved)
        .unwrap();
    let mut c = launch(storage);
    assert!(c.settings().fullscreen);
    assert_eq!(c.saved_layout(), Some(LEFT_HANDED));
    assert_eq!(c.settings().game, Prefs::default());
    let warnings = c.take_warnings();
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    assert!(
        warnings[0].starts_with("settings: the game's settings: unreadable: "),
        "{warnings:?}"
    );
}

#[test]
fn a_failing_storage_leaves_the_defaults_and_a_warning_for_each() {
    let mut c = launch(failing());
    assert_eq!(c.player_keys(), &PlayerKeys::default());
    assert_eq!(
        c.take_warnings(),
        [
            "profiles: can't be read: storage error: down",
            "keybindings: can't be read, using the default keys: storage error: down",
            "settings: can't be read: storage error: down, using the defaults",
            "debug_view: can't be read: storage error: down"
        ]
    );
    assert_eq!(*c.settings(), Settings::default());
    let found = c.take_warnings();
    assert!(found.is_empty(), "{found:?}");
    // A failed save still changes the settings, and switches the layout.
    assert!(c.change_settings(|s| s.volumes.set(SFX, 1)).is_err());
    assert_eq!(c.volume(SFX), 1);
    assert!(c.choose_layout(LEFT_HANDED).is_err());
    assert_eq!(c.layout(), Some(LEFT_HANDED));
}

/// `Info` on `g` instead of its default key.
fn info_on_g(c: &ToyCtx, layout: Layout) -> LayoutBindings<Action> {
    let mut b = c.layout_bindings(layout);
    assert_eq!(b.bind(Action::Info, 0, Chord::plain(Key::G)), Ok(None));
    b
}

#[test]
fn set_layout_bindings_saves_and_switches_the_layout_in_use() {
    let mut c = ctx();
    let def = c.game.keymap_def().clone();
    let b = info_on_g(&c, RIGHT_HANDED);
    assert_eq!(c.set_layout_bindings(RIGHT_HANDED, b.clone()), Ok(()));
    assert_eq!(c.keymap, b.keymap(def.repeat).with_default_pad(&def));
    assert_eq!(c.layout_bindings(RIGHT_HANDED), b);
    let saved = c.storage.read(KEYBINDINGS_KEY).unwrap().unwrap();
    assert_eq!(saved, c.player_keys().to_ron());
    // The other layout's keys change only the saved bindings.
    let before = c.keymap.clone();
    let left = info_on_g(&c, LEFT_HANDED);
    c.set_layout_bindings(LEFT_HANDED, left.clone()).unwrap();
    assert_eq!(c.keymap, before);
    c.use_layout(LEFT_HANDED);
    assert_eq!(c.keymap, left.keymap(def.repeat).with_default_pad(&def));
    assert_eq!(c.keymap_for(RIGHT_HANDED), before);
    // They load with the storage, already in use for a layout in use.
    let storage = core::mem::take(&mut c.storage).into_computer();
    let mut again = ctx().with_storage(storage);
    assert_eq!(again.layout_bindings(RIGHT_HANDED), b);
    assert_eq!(again.keymap, b.keymap(def.repeat).with_default_pad(&def));
    let found = again.take_warnings();
    assert!(found.is_empty(), "{found:?}");
    // A failed save still switches them.
    let mut failing = launch(failing()).with_layout(LEFT_HANDED);
    assert!(
        failing
            .set_layout_bindings(LEFT_HANDED, left.clone())
            .is_err()
    );
    assert_eq!(
        failing.keymap,
        left.keymap(def.repeat).with_default_pad(&def)
    );
}

#[test]
fn set_pad_bindings_applies_in_every_layout_and_before_one_is_chosen() {
    let mut c = ctx();
    let mut b = c.pad_bindings();
    assert!(b.bind(Action::Info, 1, Button::RightStickPress).is_ok());
    assert_eq!(c.set_pad_bindings(b.clone()), Ok(()));
    assert_eq!(c.pad_bindings(), b);
    assert_eq!(
        c.keymap.pad_action(Button::RightStickPress),
        Some(Action::Info)
    );
    let saved = c.storage.read(KEYBINDINGS_KEY).unwrap().unwrap();
    assert_eq!(saved, c.player_keys().to_ron());
    c.use_layout(LEFT_HANDED);
    assert_eq!(
        c.keymap.pad_action(Button::RightStickPress),
        Some(Action::Info)
    );
    // Before a layout is chosen: the layout picker's keys, these buttons.
    let mut none = first_launch();
    assert_eq!(none.set_pad_bindings(b.clone()), Ok(()));
    assert_eq!(none.layout(), None);
    let def = none.game.keymap_def().clone();
    assert_eq!(none.keymap, Keymap::layout_picker(&def).with_pad(b.pairs()));
    // They load with the storage.
    let storage = core::mem::take(&mut none.storage).into_computer();
    let again = first_launch().with_storage(storage);
    assert_eq!(again.pad_bindings(), b);
    // A failed save still applies them.
    let mut failing = launch(failing());
    assert!(failing.set_pad_bindings(b.clone()).is_err());
    assert_eq!(failing.pad_bindings(), b);
}

/// ADR-0332: a game played with the pointer alone loads the player's keys
/// as they were saved, an unbound action and all.
#[test]
fn a_pointer_only_game_loads_an_unbound_action_as_saved() {
    for pointer_only in [true, false] {
        let mut c = ctx();
        let mut b = c.layout_bindings(RIGHT_HANDED);
        b.clear(Action::Confirm, 0);
        c.set_layout_bindings(RIGHT_HANDED, b.clone()).unwrap();
        let storage = core::mem::take(&mut c.storage).into_computer();
        let mut toy = Toy::new();
        toy.pointer_only = pointer_only;
        let mut again = Ctx::new(toy).unwrap().with_storage(storage);
        let kept = again.layout_bindings(RIGHT_HANDED);
        assert_eq!(kept == b, pointer_only);
        assert_eq!(again.take_warnings().is_empty(), pointer_only);
    }
}

#[test]
fn repaired_keys_leave_a_warning() {
    let mut storage = MemoryStorage::new();
    storage
        .write(&ProfileId::FIRST.key(KEYBINDINGS_KEY), "nonsense")
        .unwrap();
    let mut c = launch(storage);
    let warnings = c.take_warnings();
    assert_eq!(warnings.len(), 1);
    assert!(
        warnings[0].starts_with("keybindings: unreadable"),
        "{warnings:?}"
    );
}

/// A first launch makes `Player 1`, named by the game's text, and moves
/// the game's keys from before profiles into it.
#[test]
fn a_first_launch_makes_the_first_profile_and_moves_the_old_keys_into_it() {
    let mut storage = MemoryStorage::new();
    storage.write(SETTINGS_KEY, "Toy(speed: 6)").unwrap();
    storage.write("seen", "a").unwrap();
    let mut toy = Toy::new();
    toy.old_keys = vec![SETTINGS_KEY.to_owned(), "seen".to_owned()];
    let c = Ctx::new(toy).unwrap().with_storage(Box::new(storage));
    assert_eq!(c.profiles().all()[0].name, "Player 1");
    assert_eq!(c.settings().game.speed, 6);
    assert_eq!(c.storage.read("seen"), Ok(Some("a".to_owned())));
    assert_eq!(c.storage.computer().read("seen"), Ok(None));
}

/// Each profile has its own settings, keys and layout; a switch loads
/// them, and is what the next launch opens on.
#[test]
fn switching_profiles_switches_their_settings_keys_and_layout() {
    let mut c = launch(MemoryStorage::new());
    c.choose_layout(LEFT_HANDED).unwrap();
    c.change_settings(|s| s.game.speed = 3).unwrap();
    let b = info_on_g(&c, LEFT_HANDED);
    c.set_layout_bindings(LEFT_HANDED, b.clone()).unwrap();
    let mei = c.add_profile("Mei").unwrap();
    assert_eq!(
        c.profiles().current(),
        ProfileId::FIRST,
        "adding doesn't switch"
    );
    c.switch_profile(mei).unwrap();
    assert_eq!(c.storage.profile(), mei);
    assert_eq!(*c.settings(), Settings::default());
    assert_eq!(c.layout(), None);
    let def = c.game.keymap_def().clone();
    assert_eq!(c.keymap, Keymap::layout_picker(&def));
    assert_eq!(c.game.applied.last(), Some(&(0, None)));
    c.change_settings(|s| s.game.speed = 8).unwrap();
    c.switch_profile(ProfileId::FIRST).unwrap();
    assert_eq!(c.settings().game.speed, 3);
    assert_eq!(c.layout(), Some(LEFT_HANDED));
    assert_eq!(c.layout_bindings(LEFT_HANDED), b);
    assert_eq!(c.keymap, c.keymap_for(LEFT_HANDED));
    c.switch_profile(mei).unwrap();
    // The next launch opens on the profile used last.
    let storage = core::mem::take(&mut c.storage).into_computer();
    let again = first_launch().with_storage(storage);
    assert_eq!(again.profiles().current(), mei);
    assert_eq!(again.settings().game.speed, 8);
}

#[test]
fn profiles_are_renamed_and_deleted_with_their_keys() {
    let mut c = launch(MemoryStorage::new());
    let mei = c.add_profile("Mei").unwrap();
    assert_eq!(c.add_profile("mei"), Err(ProfileError::NameTaken));
    c.rename_profile(mei, "Odo").unwrap();
    assert_eq!(c.profiles().get(mei).unwrap().name, "Odo");
    assert_eq!(c.rename_profile(mei, " "), Err(ProfileError::NameEmpty));
    c.switch_profile(mei).unwrap();
    c.change_settings(|s| s.game.speed = 4).unwrap();
    assert!(
        c.storage
            .computer()
            .read(&mei.key(SETTINGS_KEY))
            .unwrap()
            .is_some()
    );
    // Deleting the one in use uses the first one left.
    c.delete_profile(mei).unwrap();
    assert_eq!(c.profiles().all().len(), 1);
    assert_eq!(c.profiles().current(), ProfileId::FIRST);
    assert_eq!(c.storage.profile(), ProfileId::FIRST);
    assert_eq!(c.settings().game.speed, 0);
    assert_eq!(c.storage.computer().read(&mei.key(SETTINGS_KEY)), Ok(None));
    assert_eq!(
        c.delete_profile(ProfileId::FIRST),
        Err(ProfileError::LastOne)
    );
    // Deleting another keeps the one in use.
    let kim = c.add_profile("Kim").unwrap();
    c.change_settings(|s| s.game.speed = 2).unwrap();
    c.delete_profile(kim).unwrap();
    assert_eq!(c.settings().game.speed, 2);
}

#[test]
fn a_list_that_cant_be_saved_changes_nothing() {
    let mut storage = MemoryStorage::new();
    let two = "Profiles(version: 1, profiles: [(id: 1, name: \"A\"), (id: 2, name: \"B\")], \
               current: 1, next_id: 3)";
    storage.write(profiles::PROFILES_KEY, two).unwrap();
    let mut c = launch(
        FaultyStorage::over(storage)
            .failing_writes()
            .with_error("full"),
    );
    let full = ProfileError::Storage(StorageError::Backend("full".into()));
    assert_eq!(c.add_profile("C"), Err(full.clone()));
    assert_eq!(c.profiles().all().len(), 2);
    let b = c.profiles().all()[1].id;
    assert_eq!(c.rename_profile(b, "D"), Err(full.clone()));
    assert_eq!(c.profiles().get(b).unwrap().name, "B");
    assert_eq!(c.delete_profile(b), Err(full.clone()));
    assert_eq!(c.profiles().all().len(), 2);
    // A switch happens anyway.
    assert_eq!(c.switch_profile(b), Err(full));
    assert_eq!(c.profiles().current(), b);
    assert_eq!(c.storage.profile(), b);
}

/// A game that leaves every default alone.
#[derive(Debug)]
struct Bare(Toy);

impl GameData for Bare {
    type Action = Action;
    type Colors = EngineColor;
    type Voice = Voice;
    type Settings = Prefs;
    fn lang(&self) -> &Lang {
        self.0.lang()
    }
    fn keymap_def(&self) -> &KeymapDef<Action> {
        self.0.keymap_def()
    }
    fn audio_manifest(&self) -> &AudioManifest {
        self.0.audio_manifest()
    }
    fn palette_def(&self) -> &PaletteDef {
        self.0.palette_def()
    }
    fn console(&self) -> ConsoleSpec {
        self.0.console()
    }
    fn theme_def(&self, theme: Theme) -> Option<&PaletteDef> {
        self.0.theme_def(theme)
    }
    fn voice_variant(&self) -> Voice {
        Voice::Only
    }
}

#[test]
fn a_game_that_leaves_the_defaults_has_no_debug_language_voices_or_old_keys() {
    let bare = Bare(Toy::new());
    assert_eq!(bare.debug_lang(), None);
    assert!(bare.voices("(clips: [])").is_err());
    let found = bare.keys_before_profiles();
    assert!(found.is_empty(), "{found:?}");
    assert_eq!(bare.old_layout_key(), None);
    // It takes a controller and a pointer: a game says when it doesn't.
    assert!(bare.takes_controller());
    assert!(bare.takes_pointer());
    assert!(!bare.is_pointer_only());
    // No fonts, and the same empty table every time: nothing is made.
    assert_eq!(bare.fonts(), &FontTable::new());
    assert!(core::ptr::eq(bare.fonts(), bare.fonts()));
    let mut c = Ctx::new(bare).unwrap();
    assert_eq!(c.game.wide_font(&c.settings, &c.lang), None, "the pack's");
    assert_eq!(c.voice_lang(), None, "the game's own one folder");
    c.lang = code(DEBUG_LANG);
    c.debug_tools = false;
    assert_eq!(
        c.text("home.greeting"),
        "HELLO, {name}",
        "no debug language"
    );
    c.set_voice_manifest("(clips: [])");
    assert_eq!(c.take_warnings(), ["no voices: this game has no voices"]);
    c.storage.write("layout", "LeftHanded").unwrap();
    assert_eq!(c.saved_layout(), None, "no old layout key");
    // Settings change with no game to tell.
    c.change_settings(|s| s.game.speed = 1).unwrap();
    assert_eq!(c.settings().game.speed, 1);
    // A focused row stays the engine's bar: the game paints nothing.
    let black = c.palette.engine(EngineColor::Background);
    let mut buf = GlyphBuffer::new(8, 1, Cell::new(' ', black, black));
    let row = FocusRow::new(PanelKind::Options, Rect::new(0, 0, 5, 1), black);
    c.focus_row(&mut buf, &row);
    assert_eq!(buf.items().len(), 0);
}

/// The toy written in Japanese, with an English pack that translates its
/// greeting only, and the toy's debug language.
fn in_japanese() -> Toy {
    use shuyi_assets::dialogue::{DialogueLimits, NoTokens};
    use shuyi_assets::lang::{PackRules, SourceLang, pack_from_sources};
    let ui: alloc::collections::BTreeMap<String, String> = [
        ("home.greeting", "こんにちは、{name}"),
        ("profile.numbered", "プレイヤー{n}"),
    ]
    .map(|(k, v)| (k.to_owned(), v.to_owned()))
    .into();
    let rules = PackRules::new(
        |_, _| None,
        &NoTokens,
        DialogueLimits::new(40, 3).with_max_text(200),
        &CellWidths::NARROW,
    );
    let en_ui = r#"[(key: "home.greeting", source: "こんにちは、{name}", text: "Hi, {name}")]"#;
    let info = r#"(name: "English", made_by: Machine)"#;
    let en = pack_from_sources(("en/lang.ron", info), ("en/ui.ron", en_ui), &ui, &rules);
    let lang = Lang::new(ui, [(code("en"), en.unwrap())].into())
        .with_source_lang(SourceLang::new(code("ja"), "日本語"));
    Toy::new().with_lang(|_| lang)
}

#[test]
fn a_game_written_in_japanese_starts_in_japanese_and_falls_back_to_it() {
    let mut c = Ctx::new(in_japanese()).unwrap();
    assert_eq!(c.lang, code("ja"));
    assert_eq!(c.text("home.greeting"), "こんにちは、{name}");
    assert_eq!(c.profiles().all()[0].name, "プレイヤー1");
    c.lang = code("en");
    assert_eq!(c.text("home.greeting"), "Hi, {name}");
    // A key the pack lacks shows in Japanese.
    assert_eq!(c.text("profile.numbered"), "プレイヤー{n}");
    // The debug language without debug tools is the source.
    c.lang = code(DEBUG_LANG);
    c.debug_tools = false;
    assert_eq!(c.effective_lang(), &code("ja"));
}

#[test]
fn a_line_logged_waits_with_its_level_and_category_until_taken() {
    let mut c = ctx();
    c.log(LogLevel::Info, LogCategory::Game, "hello");
    let (lines, dropped) = c.take_log();
    assert_eq!(
        lines,
        [LogLine {
            frame: 0,
            level: LogLevel::Info,
            category: LogCategory::Game,
            text: "hello".to_owned(),
        }]
    );
    assert_eq!(dropped, 0);
    assert_eq!(c.take_log(), (Vec::new(), 0));
}

#[test]
fn a_build_keeps_the_info_and_debug_lines_as_it_has_debug_tools() {
    let mut c = ctx();
    for level in [
        LogLevel::Error,
        LogLevel::Warn,
        LogLevel::Info,
        LogLevel::Debug,
    ] {
        c.log(level, LogCategory::Game, level.name());
    }
    let kept: Vec<LogLevel> = c.take_log().0.iter().map(|line| line.level).collect();
    let mut expected = vec![LogLevel::Error, LogLevel::Warn];
    if crate::DEBUG_TOOLS {
        expected.extend([LogLevel::Info, LogLevel::Debug]);
    }
    assert_eq!(kept, expected);
}

#[test]
fn saved_data_that_cant_be_read_is_logged_by_what_it_is_about() {
    let mut c = launch(failing());
    c.set_voice_manifest("not a manifest");
    let (lines, _) = c.take_log();
    let said: Vec<_> = lines.iter().map(|l| (l.level, l.category)).collect();
    assert_eq!(
        said,
        [
            (LogLevel::Warn, LogCategory::Storage),
            (LogLevel::Warn, LogCategory::Input),
            (LogLevel::Warn, LogCategory::Storage),
            (LogLevel::Warn, LogCategory::Storage),
            (LogLevel::Warn, LogCategory::Audio),
        ]
    );
}

#[test]
fn too_many_lines_waiting_drop_the_oldest_and_count_them() {
    let mut c = ctx();
    for n in 0..=LOG_LINES {
        c.log(LogLevel::Debug, LogCategory::Game, format!("{n}"));
    }
    let (lines, dropped) = c.take_log();
    assert_eq!(lines.len(), LOG_LINES);
    assert_eq!(lines[0].text, "1");
    assert_eq!(dropped, 1);
}

#[test]
fn take_warnings_takes_every_line_and_gives_the_warnings_and_errors() {
    let mut c = ctx();
    c.log(LogLevel::Info, LogCategory::Game, "info");
    c.log(LogLevel::Warn, LogCategory::Game, "warn");
    c.log(LogLevel::Debug, LogCategory::Game, "debug");
    c.log(LogLevel::Error, LogCategory::Game, "error");
    assert_eq!(c.take_warnings(), ["warn", "error"]);
    assert_eq!(c.take_log(), (Vec::new(), 0));
}

#[test]
fn a_modules_state_is_found_by_its_type_and_none_is_there_otherwise() {
    let mut c = ctx();
    assert_eq!(c.module_state::<u32>(), None);
    let mut install = module::Install::new(&mut c, "counter");
    install.state(3_u32);
    install.state("label");
    assert!(install.finish().is_ok());
    assert_eq!(c.module_state::<u32>(), Some(&3));
    assert_eq!(c.module_state::<&str>(), Some(&"label"));
    assert_eq!(c.module_state::<u64>(), None);
    if let Some(n) = c.module_state_mut::<u32>() {
        *n += 1;
    }
    assert_eq!(c.module_state::<u32>(), Some(&4));
    assert_eq!(c.module_state_mut::<u64>(), None);
}

#[test]
fn requests_about_the_players_files_queue_until_the_platform_takes_them() {
    let mut ctx = ctx();
    assert_eq!(ctx.take_file_requests(), []);
    ctx.offer_file("farm.ron", "(hay: 3)");
    ctx.ask_for_file(&[".ron", ".txt"]);
    ctx.open_storage_folder(Folder::Exports);
    let taken = ctx.take_file_requests();
    assert!(matches!(
        &taken[0],
        FileRequest::Offer { name, text, .. } if name == "farm.ron" && text == "(hay: 3)"
    ));
    assert!(matches!(&taken[1], FileRequest::Ask { accept, .. } if accept == &[".ron", ".txt"]));
    assert_eq!(taken[2], FileRequest::OpenFolder(Folder::Exports));
    assert_eq!(ctx.take_file_requests(), []);
}

/// A game with a default layout starts in it, and keeps it on a switch
/// to a profile, just added, that has none of its own (ticket 2401). It
/// is used, not chosen: nothing saves it into the profile.
#[test]
fn a_profile_with_no_layout_keeps_the_games_default() {
    let mut toy = Toy::new();
    toy.default_layout = Some(LEFT_HANDED);
    let mut c = Ctx::new(toy)
        .unwrap()
        .with_storage(Box::new(MemoryStorage::new()));
    assert_eq!(c.layout(), Some(LEFT_HANDED));
    assert_eq!(c.keymap, c.keymap_for(LEFT_HANDED));
    c.choose_layout(RIGHT_HANDED).unwrap();
    let mei = c.add_profile("Mei").unwrap();
    assert_eq!(c.layout(), Some(RIGHT_HANDED), "adding doesn't switch");
    c.switch_profile(mei).unwrap();
    assert_eq!(c.layout(), Some(LEFT_HANDED));
    assert_eq!(c.keymap, c.keymap_for(LEFT_HANDED));
    assert_ne!(c.keymap.chords_for(Action::Cancel), Vec::<Chord>::new());
    assert_eq!(c.saved_layout(), None, "the default isn't saved");
    // The first profile keeps the layout it chose.
    c.switch_profile(ProfileId::FIRST).unwrap();
    assert_eq!(c.layout(), Some(RIGHT_HANDED));
    assert_eq!(c.keymap, c.keymap_for(RIGHT_HANDED));
    // A launch on it opens in the layout it saved, not the default.
    let storage = core::mem::take(&mut c.storage).into_computer();
    let mut toy = Toy::new();
    toy.default_layout = Some(LEFT_HANDED);
    let again = Ctx::new(toy).unwrap().with_storage(storage);
    assert_eq!(again.layout(), Some(RIGHT_HANDED));
    assert_eq!(again.keymap, again.keymap_for(RIGHT_HANDED));
}

/// A default layout the keymap file lacks is no default: the layout
/// picker's keys, as for a game with none.
#[test]
fn a_default_layout_the_keymap_lacks_is_ignored() {
    let mut toy = Toy::new();
    toy.default_layout = Some(Layout::named("Nowhere"));
    let mut c = Ctx::new(toy)
        .unwrap()
        .with_storage(Box::new(MemoryStorage::new()));
    let def = c.game.keymap_def().clone();
    assert_eq!(c.layout(), None);
    assert_eq!(c.keymap, Keymap::layout_picker(&def));
    let mei = c.add_profile("Mei").unwrap();
    c.switch_profile(mei).unwrap();
    assert_eq!(c.layout(), None);
    assert_eq!(c.keymap, Keymap::layout_picker(&def));
}

/// A layout the game set stays over a new storage, even the default one;
/// a layout worked out from a profile is worked out again from the next.
#[test]
fn a_new_storage_works_out_the_layout_again_unless_the_game_set_it() {
    let left_default = || {
        let mut toy = Toy::new();
        toy.default_layout = Some(LEFT_HANDED);
        Ctx::new(toy).unwrap()
    };
    // A storage whose profile saved the right-handed layout.
    let saved_right = || {
        let mut c = left_default().with_storage(Box::new(MemoryStorage::new()));
        c.choose_layout(RIGHT_HANDED).unwrap();
        core::mem::take(&mut c.storage).into_computer()
    };
    let set = left_default()
        .with_layout(LEFT_HANDED)
        .with_storage(saved_right());
    assert_eq!(set.layout(), Some(LEFT_HANDED), "the game set it");
    let c = left_default().with_storage(saved_right());
    assert_eq!(c.layout(), Some(RIGHT_HANDED));
    let c = c.with_storage(Box::new(MemoryStorage::new()));
    assert_eq!(c.layout(), Some(LEFT_HANDED), "no choice: the default");
    assert_eq!(c.keymap, c.keymap_for(LEFT_HANDED));
    // The player's new keys and the player's choice are the profile's,
    // not the game's.
    let mut c = left_default().with_storage(Box::new(MemoryStorage::new()));
    let b = info_on_g(&c, LEFT_HANDED);
    c.set_layout_bindings(LEFT_HANDED, b).unwrap();
    let mut c = c.with_storage(saved_right());
    assert_eq!(c.layout(), Some(RIGHT_HANDED), "after new keys");
    c.choose_layout(RIGHT_HANDED).unwrap();
    let c = c.with_storage(Box::new(MemoryStorage::new()));
    assert_eq!(c.layout(), Some(LEFT_HANDED), "after a choice");
}

/// A profile with no layout of its own keeps the one in use when the
/// game's default moves (a short-path game's keymap file reordered), while
/// the keymap file still has it.
#[test]
fn a_moved_default_leaves_the_layout_in_use() {
    let mut toy = Toy::new();
    toy.default_layout = Some(LEFT_HANDED);
    let mut c = Ctx::new(toy)
        .unwrap()
        .with_storage(Box::new(MemoryStorage::new()));
    assert_eq!(c.layout(), Some(LEFT_HANDED));
    c.game.default_layout = Some(RIGHT_HANDED);
    c.refresh_keymap();
    assert_eq!(c.layout(), Some(LEFT_HANDED));
    assert_eq!(c.keymap, c.keymap_for(LEFT_HANDED));
    // A profile switched to takes the new default.
    let mei = c.add_profile("Mei").unwrap();
    c.switch_profile(mei).unwrap();
    assert_eq!(c.layout(), Some(RIGHT_HANDED));
}

/// Two different frames cut from the toy's card.
fn two_frames(c: &ToyCtx) -> (PanelFrame, PanelFrame) {
    (
        c.game.card_frame(PanelKind::Options),
        c.game.card_frame(PanelKind::Question),
    )
}

#[test]
fn a_double_lined_box_wears_focus_else_panel_else_nothing() {
    let mut c = ctx();
    let (panel, focus) = two_frames(&c);
    assert_eq!(c.panel_frame(BoxStyle::Double), None);
    assert_eq!(c.panel_frame(BoxStyle::Single), None);
    c.game.frames.insert("panel".into(), panel);
    assert_eq!(c.panel_frame(BoxStyle::Double), Some(panel));
    assert_eq!(c.panel_frame(BoxStyle::Single), Some(panel));
    c.game.frames.insert("focus".into(), focus);
    assert_eq!(c.panel_frame(BoxStyle::Double), Some(focus));
    assert_eq!(c.panel_frame(BoxStyle::Single), Some(panel));
    // "focus" alone frames only the double-lined boxes.
    c.game.frames.remove("panel");
    assert_eq!(c.panel_frame(BoxStyle::Single), None);
}

#[test]
fn the_default_look_wears_the_named_frame_and_keeps_one_given() {
    let mut c = ctx();
    let (panel, focus) = two_frames(&c);
    let white = Rgb::new(255, 255, 255);
    let single = PanelLook::new(BoxStyle::Single, white, Rgb::new(0, 0, 0));
    assert_eq!(c.panel_look(PanelKind::Options, single), single);
    c.game.frames.insert("panel".into(), panel);
    let framed = c.panel_look(PanelKind::Options, single);
    assert_eq!(framed, single.with_frame(Some(panel)));
    // A look that has a frame keeps it.
    let own = single.with_frame(Some(focus));
    assert_eq!(c.panel_look(PanelKind::Menu, own), own);
}

#[test]
fn idle_motion_shows_only_with_the_switch_on_and_the_players_motion_full() {
    use crate::settings::Motion;
    let mut seen = Vec::new();
    for idle in [IdleMotion::Off, IdleMotion::On] {
        for motion in Motion::ALL {
            let mut c = crate::toy::ctx();
            c.idle_motion = idle;
            let _ = c.preview_settings(|s| s.motion = motion);
            seen.push(c.shows_idle_motion());
        }
    }
    assert_eq!(seen, [false, false, true, false]);
}

#[test]
fn the_time_away_runs_from_the_saves_time_to_the_systems() {
    let mut c = ctx();
    let written = Some(WallTime(1_000_000));
    assert_eq!(c.wall_time(), None);
    assert_eq!(c.away_since(written, 600), AwayFor(0), "no clock");

    let now = Some(WallTime(1_090_000));
    c.set_wall_time(now);
    assert_eq!(c.wall_time(), now);
    assert_eq!(c.away_since(written, 600), AwayFor(90));
    assert_eq!(c.away_since(written, 60), AwayFor(60), "the limit");
    assert_eq!(c.away_since(None, 600), AwayFor(0), "no time in the save");

    c.set_wall_time(None);
    assert_eq!(c.wall_time(), None);
}
