//! `BasicGame` over a pack that arrives in parts, as a page streams it
//! (ticket 3390): its card counts and waits, and the game loads once the
//! whole pack is there, whatever arrives when.

use super::*;
use crate::app::Loader;
use crate::arrivals::tests::Streaming;
use crate::session::Stamps;

/// The demo over a pack of `files`, its index alone arrived.
fn streamed(
    files: &'static [(&'static str, &'static [u8])],
) -> (&'static Streaming, BasicGame<UiAction>) {
    let loose = demo(files);
    let baked = loose.bake().bake(&Data::formats(), &loose.bundle(), None);
    let baked = baked.unwrap_or_else(|e| panic!("{e:?}"));
    let (source, layer) = Streaming::of(baked.bytes, &loose.pack_stamp());
    let game = BasicGame::new(DEMO, layer, |_| Box::new(Hello));
    (source, game)
}

/// The demo's start and its preview's, each over a pack of its own, with
/// the first screen it shows.
fn both() -> [(&'static Streaming, Start<Data>, &'static str); 2] {
    let (game_source, game) = streamed(GOOD);
    let (preview_source, preview) = streamed(WITH_PREVIEW);
    let preview = preview.preview_start(Ok(scenes("Hi.")), DemoPreview);
    [
        (game_source, game.start(), "hello"),
        (preview_source, preview, "dialogue_preview"),
    ]
}

/// The app's next frame, 16 ms after the last.
fn next(app: &mut App<Data>, p: &mut HeadlessPlatform, ms: &mut u64) {
    let _ = app.frame(p, Millis(*ms));
    *ms += 16;
}

/// Checks that `app` waits, its card on the screen with no error: how many
/// of its files and folders the card counts as arrived.
fn waits(app: &App<Data>, p: &HeadlessPlatform) -> u32 {
    assert!(app.is_loading(), "{:?}", app.errors());
    assert_eq!(app.errors(), None);
    assert_eq!(p.last_frame(), Some(&Presented::Card(Card::text("Demo"))));
    // `en.ron`, `font`, `keymap.ron` and `palette.ron`.
    let (done, of) = p.card_count().unwrap_or_else(|| panic!("no count"));
    assert_eq!(of, 4);
    done
}

#[test]
fn it_waits_for_its_whole_pack_with_a_count_then_shows_its_first_screen() {
    for (source, start, first) in both() {
        let mut app = App::new(start);
        let (mut p, mut ms) = (HeadlessPlatform::new(), 0);
        next(&mut app, &mut p, &mut ms);
        for _ in 0..3 {
            next(&mut app, &mut p, &mut ms);
            assert_eq!(waits(&app, &p), 0, "{first}: the index alone");
        }
        source.half();
        for _ in 0..3 {
            next(&mut app, &mut p, &mut ms);
            assert!((1..4).contains(&waits(&app, &p)), "{first}: half");
        }
        source.all();
        next(&mut app, &mut p, &mut ms);
        let game = app.game().unwrap_or_else(|| panic!("{:?}", app.errors()));
        assert_eq!(game.top_screen(), Some(first));
        assert_eq!(p.card_count(), None, "the game's frame");
    }
}

#[test]
fn a_pack_that_breaks_half_way_ends_in_the_missing_files_error() {
    for (source, start, first) in both() {
        let mut app = App::new(start);
        let (mut p, mut ms) = (HeadlessPlatform::new(), 0);
        next(&mut app, &mut p, &mut ms);
        source.half();
        next(&mut app, &mut p, &mut ms);
        let _ = waits(&app, &p);
        source.fail();
        next(&mut app, &mut p, &mut ms);
        assert!(!app.is_loading(), "{first} waits on");
        let errors = app.errors().unwrap_or_else(|| panic!("{first} started"));
        let missing = "file not found in asset bundle: a layer has it but can't read it now";
        assert!(
            errors
                .lines()
                .any(|line| line.starts_with("files/palette.ron") && line.contains(missing)),
            "{errors}"
        );
        assert!(!errors.contains("PNG"), "{errors}");
        assert!(!errors.contains("files/en.ron"), "{errors}");
    }
}

#[test]
fn its_starts_load_in_steps() {
    let preview = demo(WITH_PREVIEW).preview_start(Ok(scenes("Hi.")), DemoPreview);
    for start in [demo(GOOD).start(), preview] {
        assert!(matches!(start.load, Loader::Steps(_)));
    }
}

#[test]
fn embedded_files_load_in_one_step_of_the_second_frame_with_no_count() {
    let preview = demo(WITH_PREVIEW).preview_start(Ok(scenes("Hi.")), DemoPreview);
    for start in [demo(GOOD).start(), preview] {
        let mut app = App::new(start);
        let (mut p, mut ms) = (HeadlessPlatform::new(), 0);
        next(&mut app, &mut p, &mut ms);
        assert!(app.is_loading());
        next(&mut app, &mut p, &mut ms);
        assert!(app.game().is_some(), "{:?}", app.errors());
        assert_eq!((app.load_steps(), app.load_progress()), (1, None));
    }
}

#[test]
fn a_run_recorded_as_its_pack_arrived_plays_back_over_its_files() {
    let (source, game) = streamed(GOOD);
    let recording = Harness::start_recording(game.start());
    let mut h = recording.unwrap_or_else(|e| panic!("{e}"));
    h.frame(&[], FRAME_DT);
    source.half();
    h.frame(&[], FRAME_DT);
    assert!(h.app().is_loading());
    source.all();
    h.frame(&[], FRAME_DT);
    assert!(!h.app().is_loading());
    h.wait(0.25);
    h.keys("Backspace");
    assert!(h.quit_requested());
    let record = h.session().unwrap_or_else(|| panic!("not recording"));
    let played = Harness::from_session(demo(GOOD).start(), record, Stamps::Check);
    let mut played = played.unwrap_or_else(|e| panic!("{e}"));
    let answer = played.play_all().clone();
    assert_eq!(answer.first_difference, None, "{answer:?}");
    assert!(
        answer.frames > 0 && answer.frames == answer.of,
        "{answer:?}"
    );
    assert!(played.quit_requested());
}
