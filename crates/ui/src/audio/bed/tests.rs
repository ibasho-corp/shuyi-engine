use super::*;
use crate::audio::AudioRequest;

type Audio = AudioQueue<()>;

const DT: f32 = 0.125;

fn start(id: u32, cue: &str) -> AudioRequest<()> {
    AudioRequest::StartSound {
        id: SoundId(id),
        cue: cue.into(),
        volume: 0.0,
    }
}

fn volume(id: u32, volume: f32) -> AudioRequest<()> {
    AudioRequest::SoundVolume {
        id: SoundId(id),
        volume,
    }
}

fn stop(id: u32) -> AudioRequest<()> {
    AudioRequest::StopSound { id: SoundId(id) }
}

/// A frame of screen `owner`, as [`Game`](crate::Game) runs one.
fn frame(
    bed: &mut SoundBed,
    audio: &mut Audio,
    owner: &'static str,
    cue: Option<&str>,
    hushed: bool,
) -> Vec<AudioRequest<()>> {
    bed.play(audio, owner, cue, hushed, DT);
    audio.advance(DT);
    audio.take()
}

/// A frame in which no screen plays the bed.
fn ticked(bed: &mut SoundBed, audio: &mut Audio) -> Vec<AudioRequest<()>> {
    bed.tick(audio, DT);
    audio.advance(DT);
    audio.take()
}

/// A bed of `rain`, faded all the way in.
fn raining() -> (SoundBed, Audio) {
    let (mut bed, mut audio) = (SoundBed::new(), Audio::default());
    for _ in 0..5 {
        frame(&mut bed, &mut audio, "farm", Some("rain"), false);
    }
    (bed, audio)
}

#[test]
fn a_new_bed_starts_silent_and_fades_in_once() {
    let (mut bed, mut audio) = (SoundBed::default(), Audio::default());
    let mut farm = |bed: &mut SoundBed| frame(bed, &mut audio, "farm", Some("rain"), false);
    assert_eq!(farm(&mut bed), [start(1, "rain")]);
    assert_eq!(bed.cue(), Some("rain"));
    for level in [0.25, 0.5, 0.75, 1.0] {
        assert_eq!(farm(&mut bed), [volume(1, level)]);
    }
    assert_eq!(farm(&mut bed), []);
}

#[test]
fn another_cue_fades_the_first_out_over_the_fade_and_starts_silent() {
    let (mut bed, mut audio) = raining();
    bed.play(&mut audio, "farm", Some("forest"), false, DT);
    assert_eq!(audio.take(), [start(2, "forest")]);
    // The rain falls over half a second, then stops.
    for level in [0.75, 0.5, 0.25] {
        audio.advance(DT);
        assert_eq!(audio.take(), [volume(1, level)]);
    }
    audio.advance(DT);
    assert_eq!(audio.take(), [stop(1)]);
    assert_eq!(bed.cue(), Some("forest"));
}

#[test]
fn a_screen_that_asks_for_none_fades_the_bed_out() {
    let (mut bed, mut audio) = raining();
    assert_eq!(
        frame(&mut bed, &mut audio, "menu", None, false),
        [volume(1, 0.75)]
    );
    assert_eq!(bed.cue(), None);
    for _ in 0..2 {
        frame(&mut bed, &mut audio, "menu", None, false);
    }
    assert_eq!(frame(&mut bed, &mut audio, "menu", None, false), [stop(1)]);
    assert_eq!(ticked(&mut bed, &mut audio), []);
}

#[test]
fn two_screens_asking_for_the_same_bed_never_restart_it() {
    let (mut bed, mut audio) = raining();
    audio.set_owner(1);
    for _ in 0..3 {
        assert_eq!(frame(&mut bed, &mut audio, "barn", Some("rain"), false), []);
    }
    audio.release(1);
    audio.set_owner(0);
    assert_eq!(frame(&mut bed, &mut audio, "farm", Some("rain"), false), []);
    assert_eq!(bed.cue(), Some("rain"));
}

/// A bed whose file couldn't be opened asks nothing more, however often its
/// screen plays it, and another bed plays.
#[test]
fn a_bed_whose_sound_failed_asks_for_nothing_more() {
    let (mut bed, mut audio) = raining();
    audio.stop_sound(SoundId(1), 1000);
    audio.sound_failed("rain");
    assert!(!audio.sound_is_live(SoundId(1)), "fading or not");
    assert_eq!(audio.take(), [stop(1)]);
    for _ in 0..3 {
        assert_eq!(frame(&mut bed, &mut audio, "farm", Some("rain"), false), []);
    }
    assert_eq!(
        audio.take_problems(),
        Vec::<String>::new(),
        "said elsewhere"
    );
    let next = frame(&mut bed, &mut audio, "farm", Some("forest"), false);
    assert!(
        matches!(&next[..], [AudioRequest::StartSound { cue, .. }] if cue == "forest"),
        "{next:?}"
    );
    audio.set_manifest(&shuyi_assets::audio::AudioManifest::default());
    let again = audio.start_sound("rain");
    assert!(
        audio.sound_is_live(again),
        "a manifest set again forgets it"
    );
}

#[test]
fn a_leave_by_another_owner_changes_nothing() {
    let (mut bed, mut audio) = raining();
    let before = bed.clone();
    bed.leave(&mut audio, "barn");
    audio.advance(DT);
    assert_eq!(audio.take(), []);
    assert_eq!(bed, before);

    bed.leave(&mut audio, "farm");
    assert_eq!(bed.cue(), None);
    audio.advance(DT);
    assert_eq!(audio.take(), [volume(1, 0.75)]);
}

#[test]
fn a_hush_and_back_goes_on_with_ticks_alone() {
    let (mut bed, mut audio) = raining();
    let mut play =
        |bed: &mut SoundBed, hushed| frame(bed, &mut audio, "farm", Some("rain"), hushed);
    assert_eq!(play(&mut bed, true), [volume(1, 0.75)]);
    assert_eq!(play(&mut bed, true), [volume(1, 0.5)]);
    assert_eq!(ticked(&mut bed, &mut audio), [volume(1, 0.25)]);
    assert_eq!(ticked(&mut bed, &mut audio), [volume(1, 0.0)]);
    assert_eq!(ticked(&mut bed, &mut audio), []);
    assert!(audio.sound_is_live(SoundId(1)), "the loop goes on");

    let back = frame(&mut bed, &mut audio, "farm", Some("rain"), false);
    assert_eq!(back, [volume(1, 0.25)]);
    for level in [0.5, 0.75, 1.0] {
        assert_eq!(ticked(&mut bed, &mut audio), [volume(1, level)]);
    }
    assert_eq!(ticked(&mut bed, &mut audio), []);
}

#[test]
fn play_and_tick_in_one_frame_move_it_once_in_either_order() {
    let (mut bed, mut audio) = raining();
    bed.play(&mut audio, "farm", Some("rain"), true, DT);
    bed.tick(&mut audio, DT);
    assert_eq!(audio.take(), [volume(1, 0.75)]);
    audio.advance(DT);
    bed.tick(&mut audio, DT);
    bed.play(&mut audio, "farm", Some("rain"), true, DT);
    assert_eq!(audio.take(), [volume(1, 0.5)]);
    // Nor does a bed move in the frame it starts.
    bed.play(&mut audio, "farm", Some("forest"), false, DT);
    bed.tick(&mut audio, DT);
    assert_eq!(audio.take(), [start(2, "forest")]);
}

#[test]
fn a_bed_started_hushed_stays_silent() {
    let (mut bed, mut audio) = (SoundBed::new(), Audio::default());
    assert_eq!(
        frame(&mut bed, &mut audio, "farm", Some("rain"), true),
        [start(1, "rain")]
    );
    assert_eq!(frame(&mut bed, &mut audio, "farm", Some("rain"), true), []);
}

#[test]
fn a_pause_and_a_resume_leave_the_bed_as_it_was() {
    let (mut bed, mut audio) = raining();
    audio.pause_sounds();
    assert_eq!(
        frame(&mut bed, &mut audio, "farm", Some("rain"), false),
        [AudioRequest::PauseSounds]
    );
    audio.resume_sounds();
    assert_eq!(
        frame(&mut bed, &mut audio, "farm", Some("rain"), false),
        [AudioRequest::ResumeSounds]
    );
}

#[test]
fn a_bed_whose_sound_was_stopped_is_forgotten_and_started_again() {
    let (mut bed, mut audio) = raining();
    audio.release(0);
    assert_eq!(audio.take(), [stop(1)]);
    bed.tick(&mut audio, DT);
    assert_eq!(bed.cue(), None);
    assert_eq!(
        frame(&mut bed, &mut audio, "farm", Some("rain"), false),
        [start(2, "rain")]
    );
}

#[test]
fn a_bad_frame_time_moves_nothing() {
    let (mut bed, mut audio) = raining();
    for dt in [f32::NAN, -1.0, f32::INFINITY, 0.0] {
        bed.play(&mut audio, "farm", Some("rain"), true, dt);
        bed.tick(&mut audio, dt);
        audio.advance(dt);
    }
    assert_eq!(audio.take(), []);
}

#[test]
fn a_bed_that_is_off_plays_nothing() {
    let (mut bed, mut audio) = (SoundBed::off(), Audio::default());
    assert_eq!(frame(&mut bed, &mut audio, "farm", Some("rain"), false), []);
    assert_eq!(bed.cue(), None);
}

#[test]
fn the_fade_is_the_beds_own() {
    let mut audio = Audio::default();
    let mut bed = SoundBed::new().with_fade_s(0.25);
    frame(&mut bed, &mut audio, "farm", Some("rain"), false);
    assert_eq!(
        frame(&mut bed, &mut audio, "farm", Some("rain"), false),
        [volume(1, 0.5)]
    );

    // No fade: full volume on the next frame, and stopped at once.
    for seconds in [0.0, f32::NAN, -1.0] {
        let mut audio = Audio::default();
        let mut bed = SoundBed::new().with_fade_s(seconds);
        frame(&mut bed, &mut audio, "farm", Some("rain"), false);
        assert_eq!(
            frame(&mut bed, &mut audio, "farm", Some("rain"), false),
            [volume(1, 1.0)]
        );
        bed.leave(&mut audio, "farm");
        assert_eq!(audio.take(), [stop(1)]);
    }
}
