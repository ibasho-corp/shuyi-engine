//! Which folder the voices play from, on real folders, with the toy whose
//! speed setting picks the voices' language.

use shuyi_platform::headless::HeadlessPlatform;
use shuyi_platform::{Card, Look, Millis, Setup, Start};
use shuyi_ui::audio::AudioRequest;
use shuyi_ui::toy::{self, Toy, Voice};

use super::*;

fn code(tag: &str) -> LangCode {
    LangCode::new(tag).unwrap()
}

fn look(toy: &Toy) -> Look<'_> {
    static FONT: std::sync::OnceLock<shuyi_assets::font::FontAtlasDef> = std::sync::OnceLock::new();
    let font = FONT.get_or_init(|| {
        shuyi_assets::font::FontAtlasDef::new(8, 16, std::collections::BTreeMap::default(), 16)
    });
    Look::new(font, &toy.images)
}

/// The languages the speeds stand for; any other speed names none.
const LANGS: [(u8, &str); 4] = [(11, "en"), (12, "fr"), (13, "pt-BR"), (14, "de")];

/// A manifest with a clip of the toy's first line.
fn manifest() -> String {
    toy::ctx().game.manifest(&[(0, "Only")])
}

/// A voice folder with a manifest in each of `langs`, and what a game says
/// of it: its own language is `en`.
fn voices(langs: &[&str]) -> (tempfile::TempDir, VoiceFiles) {
    let dir = tempfile::tempdir().unwrap();
    for lang in langs {
        std::fs::create_dir(dir.path().join(lang)).unwrap();
        std::fs::write(dir.path().join(lang).join("voice.ron"), manifest()).unwrap();
    }
    let folder = dir.path().display().to_string().replace('\\', "/");
    let folder: &'static str = folder.leak();
    (dir, VoiceFiles::new(folder, "en", "voice.ron"))
}

/// The toy running, its voices in the language of `speed`, with the
/// manifest of `en` in its setup, as `run` reads it.
fn running(speed: u8) -> (App<Toy>, HeadlessPlatform) {
    let start = Start::new(Card::text("Toy"), look, move |setup: Setup| {
        let mut ctx = toy::ctx();
        ctx.game.voice_lang = |settings, _| {
            let lang = LANGS.iter().find(|(s, _)| *s == settings.game.speed)?;
            LangCode::new(lang.1)
        };
        let mut ctx = setup.ctx(ctx);
        ctx.preview_settings(|s| s.game.speed = speed);
        Ok(toy::game_on(ctx))
    })
    .before_load(|setup| setup.voice_manifest = Some(manifest()));
    let (mut app, mut platform) = (App::new(start), HeadlessPlatform::new());
    let _ = app.frame(&mut platform, Millis(0));
    let _ = app.frame(&mut platform, Millis(16));
    assert!(app.game().is_some());
    (app, platform)
}

/// Whether the game has voices after its next frame.
fn has_voices(app: &mut App<Toy>, platform: &mut HeadlessPlatform) -> bool {
    let _ = app.frame(platform, Millis(1000));
    app.game().unwrap().ctx().has_voices()
}

fn set_speed(app: &mut App<Toy>, speed: u8) {
    let ctx = app.game_mut().unwrap().ctx_mut();
    assert!(ctx.preview_settings(|s| s.game.speed = speed));
}

#[test]
fn a_wider_languages_folder_is_tried_and_the_source_languages_only_if_named() {
    let tried = |wanted, source| languages(&code(wanted), &code(source));
    assert_eq!(tried("fr", "en"), ["fr"]);
    assert_eq!(tried("pt-BR", "en"), ["pt-BR", "pt"]);
    assert_eq!(tried("zh-Hant-TW", "en"), ["zh-Hant-TW", "zh-Hant", "zh"]);
    assert_eq!(tried("en", "en"), ["en"], "named");
    assert_eq!(tried("en-GB", "en"), ["en-GB"], "not named");
}

/// Acceptance: with folders `en` and `fr`, the setting changed plays the
/// next line from the new folder, and the voice that sounded stops.
#[test]
fn a_changed_setting_plays_from_the_other_folder() {
    let (_kept, files) = voices(&["en", "fr"]);
    let mut folder = VoiceFolder::new(Some(files));
    let (mut app, mut platform) = running(11);
    let dir = folder.follow(&mut app).unwrap().to_owned();
    assert_eq!(dir, format!("{}/en", files.folder));
    assert!(has_voices(&mut app, &mut platform));
    assert_eq!(folder.follow(&mut app), None, "the same answer");

    let line = app.game().unwrap().ctx().game.lines().swap_remove(0);
    app.game_mut().unwrap().ctx_mut().play_voice(&line);
    let _ = app.frame(&mut platform, Millis(1016));
    set_speed(&mut app, 12);
    let dir = folder.follow(&mut app).unwrap().to_owned();
    assert_eq!(dir, format!("{}/fr", files.folder));
    assert_eq!(folder.dir(), dir);
    let _ = app.frame(&mut platform, Millis(1032));
    assert_eq!(app.audio().first(), Some(&AudioRequest::StopVoice));
    app.game_mut().unwrap().ctx_mut().play_voice(&line);
    let _ = app.frame(&mut platform, Millis(1048));
    assert_eq!(app.audio(), [AudioRequest::play_voice(line, Voice::Only)]);
}

/// Acceptance: a language with no folder is silent, though the source
/// language has one, and the log has no line about it.
#[test]
fn a_language_with_no_folder_has_no_voices_and_no_line_in_the_log() {
    let (_kept, files) = voices(&["en"]);
    let mut folder = VoiceFolder::new(Some(files));
    let (mut app, mut platform) = running(14);
    assert_eq!(folder.follow(&mut app), None);
    assert!(!has_voices(&mut app, &mut platform));
    set_speed(&mut app, 11);
    assert!(folder.follow(&mut app).is_some());
    assert!(has_voices(&mut app, &mut platform));
    set_speed(&mut app, 14);
    assert_eq!(folder.follow(&mut app), None);
    assert!(!has_voices(&mut app, &mut platform), "gone again");
    assert_eq!(app.log().lines().count(), 0);
}

/// Acceptance: `pt-BR` with only a folder `pt` plays from `pt`.
#[test]
fn a_region_plays_from_its_languages_folder() {
    let (_kept, files) = voices(&["en", "pt"]);
    let mut folder = VoiceFolder::new(Some(files));
    let (mut app, mut platform) = running(13);
    let dir = folder.follow(&mut app).unwrap();
    assert_eq!(dir, format!("{}/pt", files.folder));
    assert!(has_voices(&mut app, &mut platform));
}

/// Acceptance: a game that names no language plays from the one folder it
/// gives, whose manifest its setup had: nothing is read again. One that
/// stops naming a language goes back to that folder.
#[test]
fn a_game_that_names_no_language_keeps_its_one_folder() {
    let (_kept, files) = voices(&["en", "fr"]);
    let mut folder = VoiceFolder::new(Some(files));
    let (mut app, mut platform) = running(1);
    assert_eq!(folder.follow(&mut app), None);
    assert_eq!(folder.dir(), format!("{}/en", files.folder));
    assert!(has_voices(&mut app, &mut platform));
    set_speed(&mut app, 12);
    assert!(folder.follow(&mut app).is_some());
    set_speed(&mut app, 1);
    let dir = folder.follow(&mut app).unwrap();
    assert_eq!(dir, format!("{}/en", files.folder));
}

#[test]
fn a_game_without_voices_reads_nothing() {
    let mut folder = VoiceFolder::new(None);
    let (mut app, _) = running(12);
    assert_eq!(folder.follow(&mut app), None);
    assert_eq!(folder.dir(), "");
}

/// On the web a manifest takes frames to come: what plays is the old
/// folder's no more, and there are no voices until it is there.
#[test]
fn a_manifest_on_its_way_leaves_no_voices_until_it_is_there() {
    let (_kept, files) = voices(&["en"]);
    let mut folder = VoiceFolder::new(Some(files));
    let (mut app, mut platform) = running(12);
    assert!(has_voices(&mut app, &mut platform), "the old folder's");
    let mut waits = 2;
    let found = move |_: &mut Context<'_>| {
        if waits > 0 {
            waits -= 1;
            return Poll::Pending;
        }
        Poll::Ready(Some(Found {
            dir: "voice/fr".to_owned(),
            manifest: manifest(),
        }))
    };
    folder.wanted = Some(code("fr"));
    folder.reading = Some(Box::pin(std::future::poll_fn(found)));
    assert_eq!(folder.take_read(&mut app, true), None);
    assert!(!has_voices(&mut app, &mut platform));
    assert_eq!(folder.follow(&mut app), None);
    assert_eq!(folder.dir(), format!("{}/en", files.folder));
    assert_eq!(folder.follow(&mut app), Some("voice/fr"));
    assert!(has_voices(&mut app, &mut platform));
    assert_eq!(folder.follow(&mut app), None, "read once");
}

/// A manifest that is there and can't be read isn't passed over for a wider
/// language's.
#[test]
fn a_manifest_that_cannot_be_read_leaves_no_voices() {
    let (kept, files) = voices(&["en", "pt"]);
    std::fs::create_dir_all(kept.path().join("pt-BR/voice.ron")).unwrap();
    let mut folder = VoiceFolder::new(Some(files));
    let (mut app, mut platform) = running(13);
    assert_eq!(folder.follow(&mut app), None);
    assert!(!has_voices(&mut app, &mut platform));
}
