use super::*;
use crate::audio::{AudioQueue, AudioRequest};
use proptest::prelude::*;
use shuyi_assets::audio::{CreditRef, MusicCue};

/// A manifest whose pool `day` is `tracks`, each with its length in
/// seconds.
fn manifest(tracks: &[(&str, u32)]) -> AudioManifest {
    let mut manifest = AudioManifest::default();
    manifest.music_fade_ms = 500;
    for &(cue, seconds) in tracks {
        let credit = CreditRef::Credit("c".into());
        let track = MusicCue::new(format!("{cue}.ogg"), seconds * 1000, credit);
        manifest.music.insert(cue.into(), track);
    }
    let cues = tracks.iter().map(|&(cue, _)| cue.to_owned()).collect();
    manifest.pools.insert("day".into(), cues);
    manifest
}

fn three() -> AudioManifest {
    manifest(&[("a", 10), ("b", 20), ("c", 30)])
}

fn play(cue: &str) -> RotationAsk {
    RotationAsk::Play {
        cue: cue.into(),
        fade_in_ms: 3000,
    }
}

const STOP: RotationAsk = RotationAsk::Stop { fade_ms: 3000 };

fn start(manifest: &AudioManifest, first: &str) -> (Rotation, RotationAsk) {
    Rotation::from_pool(manifest, "day", first, RotationTimes::new(), 0.0)
        .expect("the pool has tracks")
}

#[test]
fn a_track_fades_out_as_it_ends_and_the_next_waits_out_the_quiet() {
    let (mut rotation, first) = start(&three(), "a");
    assert_eq!(first, play("a"));
    assert!(rotation.is_playing());
    assert_eq!(rotation.tick(6.9), None);
    assert_eq!(rotation.tick(7.0), Some(STOP));
    assert!(!rotation.is_playing());
    assert_eq!(rotation.track(), "b");
    assert_eq!(rotation.tick(14.9), None);
    assert_eq!(rotation.tick(15.0), Some(play("b")));
    // Through the third and round to the first.
    assert_eq!(rotation.tick(32.0), Some(STOP));
    assert_eq!(rotation.tick(40.0), Some(play("c")));
    assert_eq!(rotation.tick(67.0), Some(STOP));
    assert_eq!(rotation.tick(75.0), Some(play("a")));
}

#[test]
fn a_late_frame_moves_on_one_step() {
    let (mut rotation, _) = start(&three(), "c");
    assert_eq!(rotation.tick(500.0), Some(STOP));
    assert_eq!(rotation.tick(500.0), Some(play("a")));
    assert_eq!(rotation.tick(500.0), None);
}

#[test]
fn a_resume_replays_the_track_but_not_the_quiet() {
    let (mut rotation, _) = start(&three(), "a");
    assert_eq!(rotation.resume(5.0), Some(play("a")));
    assert_eq!(rotation.tick(11.9), None, "the track's whole length again");
    assert_eq!(rotation.tick(12.0), Some(STOP));
    assert_eq!(rotation.resume(13.0), None);
    assert_eq!(rotation.tick(20.0), Some(play("b")));
}

#[test]
fn a_pool_of_one_track_repeats_it() {
    let (mut rotation, _) = start(&manifest(&[("a", 10)]), "a");
    assert_eq!(rotation.tick(7.0), Some(STOP));
    assert_eq!(rotation.tick(15.0), Some(play("a")));
}

#[test]
fn an_empty_or_unknown_pool_has_no_rotation() {
    let times = RotationTimes::default();
    let mut none = manifest(&[]);
    assert_eq!(Rotation::from_pool(&none, "day", "a", times, 0.0), None);
    assert_eq!(Rotation::from_pool(&none, "night", "a", times, 0.0), None);
    // Nor has one whose cues are no music.
    none.pools.insert("day".into(), vec!["gone".into()]);
    assert_eq!(Rotation::from_pool(&none, "day", "gone", times, 0.0), None);
}

#[test]
fn a_first_the_pool_hasnt_is_its_first_track() {
    let (rotation, first) = start(&three(), "gone");
    assert_eq!((rotation.track(), first), ("a", play("a")));
}

#[test]
fn a_time_that_is_no_number_asks_for_nothing() {
    let (mut rotation, _) =
        Rotation::from_pool(&three(), "day", "a", RotationTimes::new(), f64::NAN)
            .expect("the pool has tracks");
    for now in [f64::NAN, f64::INFINITY] {
        assert_eq!(rotation.tick(now), None);
        assert_eq!(rotation.resume(now), None);
    }
    assert_eq!(rotation.tick(7.0), Some(STOP), "it started at 0");
}

#[test]
fn the_times_are_the_callers() {
    let mut times = RotationTimes::new();
    times.fade_out_s = 1.0;
    times.quiet_s = f32::NAN;
    times.fade_in_ms = 200;
    let (mut rotation, first) =
        Rotation::from_pool(&three(), "day", "a", times, 100.0).expect("the pool has tracks");
    let quick = |cue: &str| RotationAsk::Play {
        cue: cue.into(),
        fade_in_ms: 200,
    };
    assert_eq!(first, quick("a"));
    assert_eq!(
        rotation.tick(109.0),
        Some(RotationAsk::Stop { fade_ms: 1000 })
    );
    assert_eq!(rotation.tick(110.0), Some(quick("b")));
}

#[test]
fn an_ask_is_the_musics_request() {
    let mut audio = AudioQueue::<()>::default();
    let manifest = three();
    play("a").ask(&mut audio, &manifest);
    STOP.ask(&mut audio, &manifest);
    let switch = MusicSwitch::after_fade(500).with_in_ms(3000);
    assert_eq!(
        audio.take(),
        [
            AudioRequest::play_music("a", Some(switch)),
            AudioRequest::stop_music_with(3000),
        ]
    );
}

proptest! {
    /// Over a pool of two or more, no track plays twice in a row, however
    /// the frames fall and whatever the pool lists twice.
    #[test]
    fn no_track_plays_twice_in_a_row(
        listed in prop::collection::vec(0..4_usize, 2..8),
        first in 0..4_usize,
        frames in prop::collection::vec(0.0..40.0_f64, 1..60),
    ) {
        let names = ["a", "b", "c", "d"];
        let mut pool = manifest(&[("a", 1), ("b", 10), ("c", 20), ("d", 30)]);
        let cues = listed.iter().map(|&i| names[i].to_owned()).collect();
        pool.pools.insert("day".into(), cues);
        prop_assume!(listed.iter().any(|&i| i != listed[0]));
        let (mut rotation, ask) = start(&pool, names[first]);
        let mut asks = vec![ask];
        let mut now = 0.0;
        for dt in frames {
            now += dt;
            asks.extend(rotation.tick(now));
        }
        let played: Vec<&str> = asks
            .iter()
            .filter_map(|ask| match ask {
                RotationAsk::Play { cue, .. } => Some(cue.as_str()),
                RotationAsk::Stop { .. } => None,
            })
            .collect();
        prop_assert!(played.windows(2).all(|w| w[0] != w[1]), "{played:?}");
    }
}
