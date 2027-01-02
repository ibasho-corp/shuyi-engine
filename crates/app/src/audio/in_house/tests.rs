//! The backend with no device: the test thread calls the callback's side itself, so
//! that what comes out is exact, and it runs on any machine.

use std::time::{Duration, Instant};

use shuyi_platform::audio::player::RATE_ONE;
use shuyi_sound::read_all;

use super::outbox::NOTHING;

use super::*;

const RATE: u32 = 48_000;

/// A stereo 16-bit WAV at `RATE` of `frames` frames, left counting up from 1, right
/// counting down from -1.
pub(super) fn wav(frames: i16) -> Vec<u8> {
    wav_at(RATE, frames)
}

fn wav_at(rate: u32, frames: i16) -> Vec<u8> {
    let bytes = u32::try_from(frames).unwrap_or(0) * 4;
    let mut w = Vec::new();
    w.extend_from_slice(b"RIFF");
    w.extend_from_slice(&(36 + bytes).to_le_bytes());
    w.extend_from_slice(b"WAVEfmt ");
    w.extend_from_slice(&16u32.to_le_bytes());
    w.extend_from_slice(&1u16.to_le_bytes());
    w.extend_from_slice(&2u16.to_le_bytes());
    w.extend_from_slice(&rate.to_le_bytes());
    w.extend_from_slice(&(rate * 4).to_le_bytes());
    w.extend_from_slice(&4u16.to_le_bytes());
    w.extend_from_slice(&16u16.to_le_bytes());
    w.extend_from_slice(b"data");
    w.extend_from_slice(&bytes.to_le_bytes());
    for frame in 1..=frames {
        w.extend_from_slice(&frame.to_le_bytes());
        w.extend_from_slice(&(-frame).to_le_bytes());
    }
    w
}

/// The backend, its engine made here with no output, and the callback's side.
fn backend() -> (InHouse, AudioSide) {
    backend_at(RATE)
}

/// The same, on an output of `rate`.
fn backend_at(rate: u32) -> (InHouse, AudioSide) {
    let (engine, side) = sides(rate);
    (
        InHouse {
            engine: Some(engine),
            ..InHouse::default()
        },
        side,
    )
}

/// `frames` frames from the callback's side, left channel.
fn left(side: &mut AudioSide, frames: usize) -> Vec<i16> {
    let mut out = vec![0; frames * 2];
    side.fill(&mut out);
    out.iter().step_by(2).copied().collect()
}

fn effect(backend: &mut InHouse, bytes: &[u8]) -> Clip {
    backend
        .load_effect("", bytes)
        .unwrap_or_else(|e| panic!("{e}"))
}

/// A track of `bytes`, as `poll_music` makes one.
fn stream(bytes: Vec<u8>) -> Clip {
    clip_of(Track::new("track.ogg", bytes).unwrap_or_else(|e| panic!("{e}")))
}

/// Gives the worker time to do what `done` looks for, while the mix runs.
fn until(side: &mut AudioSide, what: &str, mut done: impl FnMut(&mut AudioSide) -> bool) {
    let start = Instant::now();
    while !done(side) {
        assert!(start.elapsed() < Duration::from_secs(20), "{what}");
        std::thread::sleep(Duration::from_millis(1));
    }
}

#[test]
fn a_sound_loaded_before_the_first_play_comes_out_exact() {
    let (mut backend, mut side) = backend();
    let clip = effect(&mut backend, &wav(3));
    assert_eq!(left(&mut side, 2), [0, 0], "nothing asked yet");
    let playing = backend.play(&clip, 1.0, false);
    assert!(playing.is_some());
    assert_eq!(left(&mut side, 5), [1, 2, 3, 0, 0]);
}

#[test]
fn a_sound_loaded_after_the_mixer_moved_plays_at_once() {
    let (mut backend, mut side) = backend();
    let first = effect(&mut backend, &wav(1));
    backend.play(&first, 1.0, false);
    left(&mut side, 4);
    // The hand-over and the play go together: the play finds its sound.
    let second = effect(&mut backend, &wav(3));
    backend.play(&second, 1.0, false);
    assert_eq!(left(&mut side, 4), [1, 2, 3, 0]);
}

/// The audio thread may run between two plays of a frame: what the frame starts
/// reaches it only when the frame closes, all at once (ticket 3089).
#[test]
fn a_frames_plays_reach_the_mix_together_when_it_closes() {
    let (mut backend, mut side) = backend();
    let clip = effect(&mut backend, &wav(100));
    backend.play(&clip, 1.0, false);
    left(&mut side, 1);
    backend.frame(true);
    let a = backend.play(&clip, 1.0, true);
    assert_eq!(left(&mut side, 1), [2], "the first play goes on alone");
    let b = backend.play(&clip, 1.0, true);
    assert!(a.is_some() && b.is_some());
    assert_eq!(left(&mut side, 1), [3]);
    backend.frame(false);
    assert_eq!(
        left(&mut side, 1),
        [4 + 1 + 1],
        "both copies from their first frame"
    );
    backend.stop_playing(a);
    assert_eq!(left(&mut side, 1), [5 + 2], "out of a frame, sent at once");
}

#[test]
fn copies_stop_alone_and_volumes_reach_one() {
    let (mut backend, mut side) = backend();
    let clip = effect(&mut backend, &wav(100));
    let a = backend.play(&clip, 1.0, true);
    let b = backend.play(&clip, 1.0, true);
    assert_eq!(left(&mut side, 2), [2, 4]);
    backend.stop_playing(a);
    assert_eq!(left(&mut side, 1), [3]);
    backend.set_playing_volume(&b, 0.0);
    // After its short ramp it is gone, still playing.
    left(&mut side, 48_000 / 100);
    assert_eq!(left(&mut side, 1), [0]);
    assert!(
        backend
            .engine()
            .outbox
            .is_playing(b.unwrap_or_else(|| panic!("played")))
    );
}

#[test]
fn a_pause_holds_where_it_is_and_a_resume_goes_on_from_there() {
    let (mut backend, mut side) = backend();
    let clip = effect(&mut backend, &wav(9));
    let playing = backend.play(&clip, 1.0, false);
    assert_eq!(left(&mut side, 2), [1, 2]);
    assert_eq!(backend.pause(&playing), Ok(()));
    assert_eq!(left(&mut side, 3), [0, 0, 0]);
    assert_eq!(backend.resume(&playing), Ok(()));
    assert_eq!(left(&mut side, 2), [3, 4]);
}

#[test]
fn a_rate_goes_with_the_sounds_next_play() {
    let (mut backend, mut side) = backend();
    let clip = effect(&mut backend, &wav(9));
    assert_eq!(backend.set_rate(&clip, RATE_ONE * 2), Ok(()));
    backend.play(&clip, 1.0, false);
    assert_eq!(left(&mut side, 3), [1, 3, 5]);
}

#[test]
fn with_every_voice_busy_a_sound_is_skipped_and_said_and_what_plays_goes_on() {
    let (mut backend, mut side) = backend();
    let clip = effect(&mut backend, &wav(100));
    let voices: Vec<_> = (0..VOICES)
        .map(|_| backend.play(&clip, 1.0, true))
        .collect();
    assert!(voices.iter().all(Option::is_some));
    assert_eq!(backend.play(&clip, 1.0, true), None);
    assert_eq!(backend.said, ["no voice is free: a sound was skipped"]);
    let all = i16::try_from(VOICES).unwrap_or(0);
    assert_eq!(left(&mut side, 2), [all, all * 2], "no voice was stolen");
}

#[test]
fn a_file_that_is_neither_format_is_an_error_not_a_crash() {
    let (mut backend, _side) = backend();
    let refused = backend.load_effect("", b"not a sound");
    assert_eq!(refused.err().as_deref(), Some(UNREAD));
    let refused = backend.load_effect("", b"RIFF too short");
    assert!(refused.is_err());
    assert!(Track::new("bad.ogg", b"OggS is all it has".to_vec()).is_err());
}

#[test]
fn a_track_streams_from_the_ring_with_its_first_frames_ready() {
    let (mut backend, mut side) = backend();
    let clip = stream(wav(4));
    backend.play(&clip, 1.0, false);
    // Decoded before the play was sent: nothing is late.
    assert_eq!(left(&mut side, 6), [1, 2, 3, 4, 0, 0]);
    assert_eq!(backend.length(&clip), None, "only an OGG file says");
}

/// A track the mix pulls far past what its ring holds, as an output with no device
/// does catching up on the time without one, waits where it was and is heard again,
/// its voice playing on: an underrun is a gap, never an end (ticket 3365). At another
/// rate than the mix's, so that a stall lands between two frames too.
#[test]
fn a_track_run_dry_by_a_burst_of_the_mix_is_heard_again() {
    let (mut backend, mut side) = backend();
    let clip = stream(wav_at(44_100, 30_000));
    let playing = backend.play(&clip, 1.0, true);
    assert!(
        left(&mut side, 480).iter().any(|s| *s != 0),
        "heard at first"
    );
    // Four rings' worth at once, a third of a second here: what a quiet output
    // pulled at its first loss. The worker is held for it, as its turn skips a list
    // it can't lock: a debug build's mix of that much is slow enough on some machines
    // for the worker to top the ring up through it, and the case is then never
    // played (ticket 4223).
    let stalled = {
        let list = backend
            .engine()
            .feedings
            .list
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let capacity = list.iter().map(|f| f.capacity).max().unwrap_or(0);
        assert!(capacity > 0, "the track is being fed");
        left(&mut side, 4 * capacity);
        list.iter().map(|f| f.feeder.underrun_frames()).sum::<u64>()
    };
    assert!(
        stalled > 0,
        "the burst ran its ring dry: the case is the one meant"
    );
    let mut heard = 0;
    until(&mut side, "the track was never heard again", |side| {
        backend.tidy();
        heard = if left(side, 480).iter().any(|s| *s != 0) {
            heard + 1
        } else {
            0
        };
        std::thread::sleep(Duration::from_millis(5));
        heard >= 40
    });
    let voice = playing.unwrap_or_else(|| panic!("played"));
    assert!(
        backend.engine().outbox.is_playing(voice),
        "its voice plays on"
    );
}

#[test]
fn a_looped_track_comes_round_on_the_exact_frame() {
    let (mut backend, mut side) = backend();
    let clip = stream(wav(3));
    backend.play(&clip, 1.0, true);
    let mut heard = Vec::new();
    until(&mut side, "the loop never came round", |side| {
        heard.extend(left(side, 16).into_iter().filter(|sample| *sample != 0));
        heard.len() >= 300
    });
    for (index, sample) in heard.iter().enumerate() {
        assert_eq!(
            *sample,
            i16::try_from(index % 3 + 1).unwrap_or(0),
            "{index}"
        );
    }
}

#[test]
fn a_stopped_track_gives_its_stream_back_and_a_new_one_can_start() {
    let (mut backend, mut side) = backend();
    // More starts than there are slots: each comes back for the next.
    for _ in 0..STREAMS * 3 {
        let clip = stream(wav(50));
        assert!(
            backend.play(&clip, 1.0, true).is_some(),
            "{:?}",
            backend.said
        );
        left(&mut side, 1);
        backend.stop(&clip);
        until(&mut side, "the stream never came back", |side| {
            left(side, 1);
            let engine = backend.engine.as_mut().unwrap_or_else(|| panic!("made"));
            engine.collect();
            engine.sweep();
            engine.collect();
            engine.live.is_empty() && engine.outbox.away() == 0
        });
    }
    assert!(backend.said.is_empty(), "{:?}", backend.said);
}

#[test]
fn playing_a_track_again_starts_it_over_alone() {
    let (mut backend, mut side) = backend();
    let clip = stream(wav(100));
    backend.play(&clip, 1.0, false);
    assert_eq!(left(&mut side, 2), [1, 2]);
    backend.play(&clip, 1.0, false);
    assert_eq!(left(&mut side, 2), [1, 2], "the old one stopped first");
}

#[test]
fn volumes_become_the_mixers_units_held_to_what_a_voice_can_take() {
    assert_eq!(level(0.0), 0);
    assert_eq!(level(1.0), UNITY);
    assert_eq!(level(0.5), UNITY / 2);
    assert_eq!(level(-1.0), 0);
    assert_eq!(level(4.0), UNITY);
    assert_eq!(level(f32::NAN), 0);
}

/// `frames` frames as [`wav`]'s, made as samples rather than read from a file.
fn samples(frames: i16) -> SharedSamples {
    let samples = (1..=frames).flat_map(|frame| [frame, -frame]).collect();
    let samples = Samples::new(RATE, 2, samples);
    SharedSamples::new(samples.unwrap_or_else(|e| panic!("{e}")))
}

/// What `future` gives: every load here is done when it returns.
fn block_on<F: std::future::Future>(future: F) -> F::Output {
    let mut future = std::pin::pin!(future);
    let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
    loop {
        if let std::task::Poll::Ready(value) = future.as_mut().poll(&mut cx) {
            return value;
        }
    }
}

#[test]
fn an_added_sound_mixes_as_the_same_samples_as_a_cue_of_the_manifest() {
    use shuyi_assets::audio::{AudioManifest, CreditRef, Files, SoundCue};
    use shuyi_platform::audio::SoundRequest;
    use shuyi_platform::audio::player::Player;
    let bytes = wav(50);
    let mut manifest = AudioManifest::default();
    let cue = SoundCue::new(vec!["filed.wav".to_owned()], 100, CreditRef::Own);
    manifest.sounds.insert("filed".to_owned(), cue);
    let read = |file: &str| (file == "filed.wav").then(|| std::borrow::Cow::Owned(bytes.clone()));
    let files = Files::new(
        &read,
        &|file: &str| file.to_owned(),
        &|_: &str| false,
        "music",
    );
    let play = |cue: &str| SoundRequest::sound(cue, 0.5);
    let mut heard = Vec::new();
    for requests in [
        vec![play("filed")],
        vec![SoundRequest::add("made", samples(50)), play("made")],
    ] {
        let (mut backend, mut side) = backend();
        let (music, voice) = ("music".to_owned(), "voice".to_owned());
        let load = Player::load(&mut backend, manifest.clone(), &files, music, voice);
        let mut player = block_on(load);
        player.play(&mut backend, &requests, &[], 0.0);
        let found = player.take_warnings();
        assert!(found.is_empty(), "{found:?}");
        let mut out = vec![0; 60 * 2];
        side.fill(&mut out);
        heard.push(out);
        assert!(backend.said.is_empty(), "{:?}", backend.said);
    }
    assert_eq!(heard[0], heard[1]);
    // At half volume, rounded to the nearest, both channels, then silence after
    // its 50 frames.
    assert_eq!(heard[0][..4], [1, 0, 1, -1]);
    assert_eq!(heard[0][98..100], [25, -25]);
    assert_eq!(heard[0][100..], [0; 20]);
}

/// A backend with `both.wav` loaded for two cues, and each cue's sound.
fn two_cues_of_one_file() -> (InHouse, AudioSide, Clip, Clip) {
    let (mut backend, side) = backend();
    let read = |_: &str| Some(std::borrow::Cow::Owned(wav(2_000)));
    let files = Files::new(&read, &|file| file.to_owned(), &|_| false, "music");
    let mut load = || {
        let loaded = block_on(backend.load_sound_file("both.wav", &files));
        loaded.unwrap_or_else(|e| panic!("{e}"))
    };
    let (a, b) = (load(), load());
    (backend, side, a, b)
}

#[test]
fn two_cues_of_one_file_share_its_place_and_nothing_else() {
    let (backend, _side, a, b) = two_cues_of_one_file();
    let (Clip::Effect { id: first, .. }, Clip::Effect { id: second, .. }) = (&a, &b) else {
        panic!("sounds of the bank");
    };
    assert_eq!(first, second);
    assert_eq!(backend.banked.len(), 1);
    // A rate is the next play's of its own cue.
    let (mut backend, mut side, a, b) = two_cues_of_one_file();
    assert_eq!(backend.set_rate(&b, RATE_ONE * 2), Ok(()));
    backend.play(&a, 1.0, false);
    assert_eq!(left(&mut side, 3), [1, 2, 3]);
    backend.play(&b, 1.0, false);
    assert_eq!(left(&mut side, 3), [4 + 1, 5 + 3, 6 + 5]);
    // A stop too.
    backend.stop(&b);
    assert_eq!(left(&mut side, 2), [7, 8]);
    // And a volume, once its ramp is over.
    backend.play(&b, 1.0, false);
    backend.set_volume(&b, 0.0);
    left(&mut side, 480);
    assert_eq!(left(&mut side, 2), [489, 490]);
}

#[test]
fn a_missing_and_a_damaged_file_give_one_warning_each_and_the_rest_play() {
    use shuyi_assets::audio::{AudioManifest, CreditRef, SoundCue};
    use shuyi_platform::audio::SoundRequest;
    use shuyi_platform::audio::player::Player;
    let read = |file: &str| match file {
        "good.wav" => Some(wav(3).into()),
        // As much of an Ogg file as the library is ever given.
        "bad.ogg" => Some(b"OggS"[..].into()),
        "worse.flac" => Some(b"no FLAC file"[..].into()),
        _ => None,
    };
    let files = Files::new(&read, &|file| file.to_owned(), &|_| false, "music");
    let mut manifest = AudioManifest::default();
    for file in ["bad.ogg", "good.wav", "missing.wav", "worse.flac"] {
        let cue = SoundCue::new(vec![file.to_owned()], 100, CreditRef::Own);
        manifest.sounds.insert(file.to_owned(), cue);
    }
    let (mut backend, mut side) = backend();
    let mut player = Player::unloaded(manifest, "music".to_owned(), "voice".to_owned());
    until(&mut side, "the sounds never loaded", |_| {
        block_on(player.load_waiting(&mut backend, &files, 8)) == 0
    });
    let mut warnings = player.take_warnings();
    warnings.sort();
    assert_eq!(warnings.len(), 3, "{warnings:?}");
    assert!(warnings[0].starts_with("sound \"bad.ogg\": bad.ogg: "));
    assert_eq!(
        warnings[1],
        format!("sound \"missing.wav\": missing.wav: {ABSENT}")
    );
    assert!(warnings[2].contains("not a readable FLAC file"));
    assert_eq!(backend.banked.keys().collect::<Vec<_>>(), ["good.wav"]);
    player.play(
        &mut backend,
        &[SoundRequest::sound("good.wav", 1.0)],
        &[],
        0.0,
    );
    assert_eq!(left(&mut side, 4), [1, 2, 3, 0]);
}

/// A browser that reads every file, at once.
pub(super) struct Reads;

impl vets::Browser for Reads {
    fn ask(&mut self, _bytes: &[u8]) -> u32 {
        0
    }
    fn answer(&self, _number: u32) -> Option<bool> {
        Some(true)
    }
}

/// A game's hook may hand over other bytes the next time it is asked for a file: the
/// bank gets those the browser read.
#[test]
fn the_bank_gets_the_very_bytes_the_browser_read() {
    let reads = Cell::new(0);
    let read = |_: &str| {
        reads.set(reads.get() + 1);
        Some(match reads.get() {
            1 => wav(2_000).into(),
            _ => b"RIFF, and nothing a library reads"[..].into(),
        })
    };
    let files = Files::new(&read, &|file| file.to_owned(), &|_| false, "music");
    let (mut backend, mut side) = backend();
    backend.coming = Some(Box::new(|| false));
    until(&mut side, "the file never loaded", |_| {
        backend.load_ahead(&["changes.wav"], &files);
        !backend.still_arriving("changes.wav", &files)
    });
    let clip = block_on(backend.load_sound_file("changes.wav", &files));
    let clip = clip.unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(reads.get(), 1);
    backend.play(&clip, 1.0, false);
    assert_eq!(left(&mut side, 3), [1, 2, 3]);
}

/// Before any sound is there, and once.
#[test]
fn the_output_opens_when_told_and_once() {
    let opened = Arc::new(Mutex::new(0));
    let count = Arc::clone(&opened);
    let mut backend = InHouse {
        open_with: Some((
            RATE,
            Box::new(move |config, fill| {
                *count.lock().unwrap() += 1;
                (Output::null(config, fill), None)
            }),
        )),
        ..InHouse::default()
    };
    assert_eq!(*opened.lock().unwrap(), 0);
    backend.open_output();
    assert_eq!(*opened.lock().unwrap(), 1);
    effect(&mut backend, &wav(3));
    assert_eq!(*opened.lock().unwrap(), 1);
}

/// An output whose device wakes late calls back seconds after a track was started,
/// and the mix plays it from its first frame then: the music's clock doesn't count
/// the time before as played. Here the callback isn't called until 12.0
/// on the player's clock, for a track started at 10.0; from the frame after its first
/// callback the clock runs, behind the track by no more than that frame, never ahead.
#[test]
fn the_musics_clock_waits_for_an_output_that_calls_back_late() {
    use shuyi_assets::audio::{AudioManifest, CreditRef, Files, MusicCue};
    use shuyi_platform::audio::player::Player;
    use shuyi_ui::audio::MusicCommand;
    let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
    let written = std::fs::write(dir.path().join("theme.wav"), wav(4_000));
    written.unwrap_or_else(|e| panic!("{e}"));
    let mut manifest = AudioManifest::default();
    let cue = MusicCue::new("theme.wav".to_owned(), 1_000, CreditRef::Own);
    manifest.music.insert("theme".to_owned(), cue);
    let files = Files::new(
        &|_: &str| None,
        &|file: &str| file.to_owned(),
        &|_: &str| false,
        "music",
    );
    let folder = dir.path().to_string_lossy().into_owned();
    let (mut backend, mut side) = backend();
    let load = Player::load(&mut backend, manifest, &files, folder.clone(), folder);
    let mut player = block_on(load);
    let start = [
        MusicCommand::Load {
            cue: "theme".to_owned(),
        },
        MusicCommand::start("theme", 1.0),
    ];
    player.play(&mut backend, &[], &start, 10.0);
    let loading = Instant::now();
    while player.music_playing(10.0).is_none() {
        assert!(loading.elapsed() < Duration::from_secs(20), "never loaded");
        std::thread::sleep(Duration::from_millis(1));
        player.play(&mut backend, &[], &[], 10.0);
    }
    // No callback yet: the frames go by, and nothing has been heard.
    for now in [10.5, 11.0, 11.5, 12.0] {
        player.play(&mut backend, &[], &[], now);
        assert_eq!(player.music_playing(now), Some(("theme", 0.0)), "{now}");
    }
    // The device wakes: the track from its first frame.
    assert_eq!(left(&mut side, 4), [1, 2, 3, 4]);
    player.play(&mut backend, &[], &[], 12.5);
    assert_eq!(player.music_playing(12.5), Some(("theme", 0.0)), "taken");
    player.play(&mut backend, &[], &[], 14.0);
    assert_eq!(player.music_playing(14.0), Some(("theme", 1.5)));
    let found = player.take_warnings();
    assert!(found.is_empty(), "{found:?}");
}

/// The output opens before its stream (ticket 3370): the backend opens it at the
/// first play, the game's frames go on, and the callback isn't called until the
/// device wakes. Here the backend makes its engine and output itself, as in a game,
/// on an output whose callback reaches the mix only once `awake` is set, two seconds
/// on the player's clock after the play. Nothing mixes before that, the play waits
/// in the mixer's queue, the track is heard from its first frame, and the music's
/// clock counts from the frame that saw the play taken.
#[test]
fn the_musics_clock_waits_for_an_output_that_opened_before_its_stream() {
    use std::sync::Mutex;
    use std::sync::atomic::AtomicBool;

    use shuyi_assets::audio::{AudioManifest, CreditRef, Files, MusicCue};
    use shuyi_platform::audio::player::Player;
    use shuyi_ui::audio::MusicCommand;
    let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
    let written = std::fs::write(dir.path().join("theme.wav"), wav(4_000));
    written.unwrap_or_else(|e| panic!("{e}"));
    let mut manifest = AudioManifest::default();
    let cue = MusicCue::new("theme.wav".to_owned(), 1_000, CreditRef::Own);
    manifest.music.insert("theme".to_owned(), cue);
    let files = Files::new(
        &|_: &str| None,
        &|file: &str| file.to_owned(),
        &|_: &str| false,
        "music",
    );
    let folder = dir.path().to_string_lossy().into_owned();
    let awake = Arc::new(AtomicBool::new(false));
    let heard = Arc::new(Mutex::new(Vec::new()));
    let (waking, hearing) = (Arc::clone(&awake), Arc::clone(&heard));
    let mut backend = InHouse {
        open_with: Some((
            RATE,
            Box::new(move |config, mut fill| {
                let (awake, heard) = (Arc::clone(&waking), Arc::clone(&hearing));
                let output = Output::null(config, move |out: &mut [i16]| {
                    if !awake.load(Ordering::Acquire) {
                        out.fill(0);
                        return;
                    }
                    fill(out);
                    let mut heard = heard.lock().unwrap_or_else(PoisonError::into_inner);
                    if heard.len() < 8 {
                        heard.extend(out.iter().step_by(2).copied());
                    }
                });
                (output, None)
            }),
        )),
        ..InHouse::default()
    };
    let load = Player::load(&mut backend, manifest, &files, folder.clone(), folder);
    let mut player = block_on(load);
    let start = [
        MusicCommand::Load {
            cue: "theme".to_owned(),
        },
        MusicCommand::start("theme", 1.0),
    ];
    player.play(&mut backend, &[], &start, 10.0);
    let loading = Instant::now();
    while player.music_playing(10.0).is_none() {
        assert!(loading.elapsed() < Duration::from_secs(20), "never loaded");
        std::thread::sleep(Duration::from_millis(1));
        player.play(&mut backend, &[], &[], 10.0);
    }
    assert!(backend.engine.is_some(), "the play opened the output");
    // The stream isn't there yet: the frames go by, and nothing is mixed or heard.
    for now in [10.5, 11.0, 11.5, 12.0] {
        player.play(&mut backend, &[], &[], now);
        std::thread::sleep(Duration::from_millis(20));
        assert_eq!(player.music_playing(now), Some(("theme", 0.0)), "{now}");
    }
    let unmixed = heard.lock().unwrap_or_else(PoisonError::into_inner).len();
    assert_eq!(unmixed, 0, "nothing mixed before the stream");
    // The device wakes: the clock starts at the frame that sees the play taken.
    awake.store(true, Ordering::Release);
    let waking = Instant::now();
    while player.music_playing(13.0) != Some(("theme", 0.5)) {
        assert!(waking.elapsed() < Duration::from_secs(20), "never taken");
        assert_eq!(player.music_playing(12.5), Some(("theme", 0.0)));
        std::thread::sleep(Duration::from_millis(1));
        player.play(&mut backend, &[], &[], 12.5);
    }
    player.play(&mut backend, &[], &[], 14.0);
    assert_eq!(player.music_playing(14.0), Some(("theme", 1.5)));
    // The play is taken inside the callback, before the block it mixed is kept.
    let recording = Instant::now();
    let first = loop {
        let first = heard.lock().unwrap_or_else(PoisonError::into_inner).clone();
        if first.len() >= 4 {
            break first;
        }
        assert!(recording.elapsed() < Duration::from_secs(20), "never heard");
        std::thread::sleep(Duration::from_millis(1));
    };
    assert_eq!(first[..4], [1, 2, 3, 4], "from its first frame: {first:?}");
    let found = player.take_warnings();
    assert!(found.is_empty(), "{found:?}");
    assert!(backend.said.is_empty(), "{:?}", backend.said);
}

#[test]
fn a_sound_removed_stops_and_gives_its_place_back() {
    let (mut backend, mut side) = backend();
    // The mixer moves to the callback with the first play.
    let first = effect(&mut backend, &wav(1));
    backend.play(&first, 1.0, false);
    left(&mut side, 2);
    let clip = backend
        .add_sound(&samples(100))
        .unwrap_or_else(|e| panic!("{e}"));
    backend.play(&clip, 1.0, false);
    assert_eq!(left(&mut side, 2), [1, 2]);
    backend.remove_sound(clip);
    assert_eq!(left(&mut side, 2), [0, 0]);
    let engine = backend.engine();
    engine.collect();
    assert_eq!(
        engine.outbox.away(),
        0,
        "the bank's sound came back to be freed"
    );
    // Its place in the bank is free for the next.
    let again = backend
        .add_sound(&samples(3))
        .unwrap_or_else(|e| panic!("{e}"));
    backend.play(&again, 1.0, false);
    assert_eq!(left(&mut side, 4), [1, 2, 3, 0]);
    assert!(backend.said.is_empty(), "{:?}", backend.said);
}

#[test]
fn samples_written_as_a_wav_read_back_the_same() {
    // Samples a game made, written as a WAV for a device that reads files, read back by the WAV adapter as the same samples.
    let every: Vec<i16> = (i16::MIN..=i16::MAX).step_by(97).collect();
    for (rate, channels) in [(1, 1), (8_000, 2), (11_025, 1), (44_100, 2), (192_000, 1)] {
        for written in [Vec::new(), vec![i16::MIN, i16::MAX], every.clone()] {
            let Ok(made) = Samples::new(rate, channels, written.clone()) else {
                continue;
            };
            let limits = Limits::default();
            let back = WavSource::new(made.to_wav().as_slice(), &limits)
                .and_then(|mut source| read_all(&mut source, &limits))
                .unwrap_or_else(|e| panic!("{e}"));
            assert_eq!(back.samples(), written.as_slice());
            assert_eq!(back.format().rate, rate);
            assert_eq!(u32::from(back.format().channels.count()), channels);
            let pcm = pcm_of(&made).unwrap_or_else(|e| panic!("{e}"));
            assert_eq!(*pcm, back);
        }
    }
}

/// What the sound gates recorded natively until ticket 4222, checked with no device
/// (ADR-0260): a looped effect holds every frame of its joins.
#[test]
fn a_looped_effect_comes_round_on_the_exact_frame() {
    let (mut backend, mut side) = backend();
    let clip = effect(&mut backend, &wav(3));
    let playing = backend.play(&clip, 1.0, true);
    assert_eq!(left(&mut side, 8), [1, 2, 3, 1, 2, 3, 1, 2]);
    backend.stop_playing(playing);
    left(&mut side, 480);
    assert_eq!(left(&mut side, 2), [0, 0]);
}

/// An Ogg effect comes out as its decode, which on every system is within two steps of
/// what a decoder apart from ours makes (`decoded_peak` in the gates' budget). A decode
/// isn't the same to the bit on each: its floats go through the system's own `sin` and
/// `cos`. CI's `decoder:` cells hold every sample, on Linux alone; here every 97th is,
/// left and right in turn, from a file that `cargo xtask sound-parity corpus --oracle`
/// holds to that decoder.
#[test]
fn an_ogg_effect_comes_out_as_decoded_near_another_decoders_on_every_system() {
    let bytes = include_bytes!("../../../../../tools/sound-parity/corpus/fmt_44k_s.ogg");
    let whole = decoded(bytes);
    let oracle = include_bytes!("../../../../../tools/sound-parity/corpus/fmt_44k_s.ogg.every97");
    let oracle = oracle.chunks(2).map(|b| i16::from_le_bytes([b[0], b[1]]));
    assert_eq!(whole.len(), 114_660);
    assert_eq!(oracle.len(), whole.len().div_ceil(97));
    for (at, (ours, theirs)) in whole.iter().step_by(97).zip(oracle).enumerate() {
        let apart = (i32::from(*ours) - i32::from(theirs)).abs();
        assert!(apart <= 2, "sample {}: {ours}, not {theirs}", at * 97);
    }
    let (mut backend, mut side) = backend_at(44_100);
    let clip = effect(&mut backend, bytes);
    backend.play(&clip, 1.0, false);
    let mut out = vec![0; whole.len()];
    side.fill(&mut out);
    assert_eq!(out, whole);
}

/// A mono effect at half the output's rate: each frame, then halfway to the next, on
/// both sides.
#[test]
fn a_mono_effect_at_22_khz_is_resampled_to_the_output() {
    let bytes = include_bytes!("../../../../../tools/sound-parity/corpus/fmt_22k_m.ogg");
    let mono = decoded(bytes);
    let (mut backend, mut side) = backend_at(44_100);
    let clip = effect(&mut backend, bytes);
    backend.play(&clip, 1.0, false);
    let mut out = vec![0; (mono.len() - 1) * 4];
    side.fill(&mut out);
    for (at, (frames, pair)) in out.chunks(4).zip(mono.windows(2)).enumerate() {
        let (now, next) = (i32::from(pair[0]), i32::from(pair[1]));
        assert_eq!([frames[0], frames[1]], [pair[0]; 2], "{at}");
        assert_eq!(frames[2], frames[3], "{at}");
        let off = now + next - 2 * i32::from(frames[2]);
        assert!(off.abs() <= 1, "{at}: {frames:?} between {pair:?}");
    }
}

/// A sound's pause, resume, volume, stop and rate, asked of the player as a game's
/// frame asks them, reach the mix.
#[test]
fn the_players_pause_volume_and_rate_reach_the_mix() {
    use shuyi_assets::audio::{AudioManifest, CreditRef, Files, SoundCue};
    use shuyi_platform::audio::SoundRequest;
    use shuyi_platform::audio::player::Player;
    let bytes = wav(2000);
    let mut manifest = AudioManifest::default();
    let cue = SoundCue::new(vec!["ramp.wav".to_owned()], 100, CreditRef::Own);
    manifest.sounds.insert("ramp".to_owned(), cue);
    let read = |file: &str| (file == "ramp.wav").then(|| std::borrow::Cow::Owned(bytes.clone()));
    let files = Files::new(
        &read,
        &|file: &str| file.to_owned(),
        &|_: &str| false,
        "music",
    );
    let (mut backend, mut side) = backend();
    let (music, voice) = ("music".to_owned(), "voice".to_owned());
    let mut player = block_on(Player::load(&mut backend, manifest, &files, music, voice));
    let id = shuyi_ui::audio::AudioQueue::<()>::default().start_sound("ramp");
    let mut heard = Vec::new();
    for (request, skip) in [
        (SoundRequest::start(id, "ramp", 1.0), 0),
        (SoundRequest::PauseSounds, 0),
        (SoundRequest::ResumeSounds, 0),
        // Past its short ramp, half of each frame: the 1,000th is 500.
        (SoundRequest::Volume { id, volume: 0.5 }, 995),
        (SoundRequest::Stop { id }, 480),
    ] {
        player.play(&mut backend, &[request], &[], 0.0);
        left(&mut side, skip);
        heard.extend(left(&mut side, 2));
    }
    assert_eq!(heard, [1, 2, 0, 0, 3, 4, 500, 501, 0, 0]);
    player.set_rate(&mut backend, "ramp", RATE_ONE * 2);
    let again = SoundRequest::sound("ramp", 1.0);
    player.play(&mut backend, &[again], &[], 0.0);
    assert_eq!(left(&mut side, 3), [1, 3, 5]);
    assert!(player.take_warnings().is_empty() && backend.said.is_empty());
}

/// A player over `backend` whose music and voice folder holds `written`, each a
/// file and its samples' level, with a track for each `track_…`, a looped cue that
/// streams for each `bed_…`, and a clip for the rest.
fn player_beside(
    backend: &mut InHouse,
    written: &[(&str, Vec<u8>)],
) -> (
    shuyi_platform::audio::player::Player<InHouse>,
    tempfile::TempDir,
) {
    use shuyi_assets::audio::{AudioManifest, CreditRef, MusicCue, SoundCue};
    let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
    let mut manifest = AudioManifest::default();
    for (file, bytes) in written {
        let done = std::fs::write(dir.path().join(file), bytes);
        done.unwrap_or_else(|e| panic!("{e}"));
        let (cue, name) = (file.to_string(), file.to_string());
        if file.starts_with("track_") {
            let track = MusicCue::new(name, 1_000, CreditRef::Own);
            manifest.music.insert(cue, track);
        } else if file.starts_with("bed_") {
            let bed = SoundCue::new(vec![name], 100, CreditRef::Own);
            let bed = bed.with_looped(true).with_streams(true);
            manifest.sounds.insert(cue, bed);
        }
    }
    let folder = dir.path().to_string_lossy().into_owned();
    let player = shuyi_platform::audio::player::Player::unloaded(manifest, folder.clone(), folder);
    backend.frame(false);
    (player, dir)
}

/// Waits until every ring holds half of what it can, as the worker keeps them for a
/// device, which takes its time: a test that reads faster would hear them run dry.
fn fed(backend: &mut InHouse) {
    let waiting = Instant::now();
    loop {
        let list = &backend.engine().feedings.list;
        let list = list.lock().unwrap_or_else(PoisonError::into_inner);
        if list.iter().all(|f| f.feeder.room() <= f.capacity / 2) {
            return;
        }
        drop(list);
        assert!(waiting.elapsed() < Duration::from_secs(20), "never fed");
        std::thread::sleep(Duration::from_millis(1));
    }
}

/// A looped sound that streams comes round with no frame lost or doubled, as the
/// same file kept decoded does; its stop gives its stream back, and its next start
/// opens it again.
#[test]
fn a_sound_that_streams_comes_round_exactly_and_gives_its_stream_back() {
    use shuyi_platform::audio::SoundRequest;
    let frames = 1_000_i16;
    let (mut backend, mut side) = backend();
    let files = [("bed_river", wav(frames))];
    let (mut player, _dir) = player_beside(&mut backend, &files);
    let mut queue = shuyi_ui::audio::AudioQueue::<()>::default();
    for pass in 0..2_u8 {
        let id = queue.start_sound("bed_river");
        let start = SoundRequest::start(id, "bed_river", 1.0).with_pick(0, 100);
        let mut now = f64::from(pass) * 100.0;
        player.play(&mut backend, &[start], &[], now);
        // The mix runs on while the thread reads the file, then it rises.
        until(&mut side, "never as loud as it is", |side| {
            now += 0.05;
            player.play(&mut backend, &[], &[], now);
            fed(&mut backend);
            let heard = left(side, 512);
            heard.windows(2).all(|two| two[1] == two[0] % frames + 1)
        });
        assert_eq!(free_streams(backend.engine()), STREAMS - 1);
        let heard: Vec<i16> = (0..12)
            .flat_map(|_| {
                fed(&mut backend);
                left(&mut side, 512)
            })
            .collect();
        for two in heard.windows(2) {
            assert_eq!(two[1], two[0] % frames + 1, "at a join or not");
        }
        player.play(&mut backend, &[SoundRequest::Stop { id }], &[], now);
        for _ in 0..4 {
            round(&mut backend, &mut side, 512);
        }
        assert_eq!(free_streams(backend.engine()), STREAMS, "given back");
        assert_eq!(left(&mut side, 2), [0, 0]);
    }
    assert!(player.take_warnings().is_empty() && backend.said.is_empty());
}

/// The most a game plays from streams at once: a crossfade of two tracks, one of two
/// beds that stream, and a voice. There is room for them, and a stream past the last
/// is refused with a line, and cuts nothing off.
#[test]
fn two_tracks_two_streamed_beds_and_a_voice_all_have_a_stream() {
    use shuyi_platform::audio::SoundRequest;
    use shuyi_ui::audio::MusicCommand;
    let (mut backend, mut side) = backend();
    let files: Vec<_> = [
        "track_a", "track_b", "bed_a", "bed_b", "voice_a", "bed_c", "bed_d",
    ]
    .into_iter()
    .zip(0..)
    .map(|(file, bit)| {
        // The voice, which plays once, lasts past the test.
        let frames = if file == "voice_a" { 480_000 } else { 20_000 };
        (file, steady(1 << bit, frames).to_wav())
    })
    .collect();
    let (mut player, _dir) = player_beside(&mut backend, &files);
    let mut queue = shuyi_ui::audio::AudioQueue::<()>::default();
    let mut start =
        |cue: &str| SoundRequest::start(queue.start_sound(cue), cue, 1.0).with_pick(0, 100);
    let tracks = ["track_a", "track_b"].map(|cue| {
        let load = MusicCommand::Load {
            cue: cue.to_owned(),
        };
        [load, MusicCommand::start(cue, 1.0)]
    });
    let asked = [
        start("bed_a"),
        start("bed_b"),
        SoundRequest::voice("voice_a"),
    ];
    // A voice that comes late is given up on, so the clock stands until it is there.
    player.play(&mut backend, &asked, &tracks.concat(), 0.0);
    until(&mut side, "five streams", |_| {
        std::thread::sleep(Duration::from_millis(5));
        player.play(&mut backend, &[], &[], 0.0);
        free_streams(backend.engine()) == STREAMS - 5
    });
    let mut now = 0.0;
    // A frame half a second after the last, and what is heard a while after it.
    let mut hear = |backend: &mut InHouse, requests: &[SoundRequest]| {
        now += 0.5;
        player.play(backend, requests, &[], now);
        for _ in 0..8 {
            fed(backend);
            round(backend, &mut side, 128);
        }
        fed(backend);
        round(backend, &mut side, 1)[0]
    };
    // A bed that comes late rises once the mix has it: as many frames as its
    // thread needs.
    let waiting = Instant::now();
    let soon = |what: &str| assert!(waiting.elapsed() < Duration::from_secs(20), "{what}");
    while hear(&mut backend, &[]) != 0b1_1111 {
        soon("never five at once");
    }
    assert!(backend.said.is_empty(), "{:?}", backend.said);
    // One more has the last stream, and the next none.
    let sixth = start("bed_c");
    hear(&mut backend, &[sixth]);
    while hear(&mut backend, &[]) != 0b11_1111 {
        soon("never the sixth");
    }
    let seventh = start("bed_d");
    let mut heard = vec![hear(&mut backend, &[seventh])];
    while backend.said.is_empty() {
        soon("never refused");
        heard.push(hear(&mut backend, &[]));
    }
    heard.push(hear(&mut backend, &[]));
    assert!(heard.iter().all(|&h| h == 0b11_1111), "cut off: {heard:?}");
    assert_eq!(backend.said, ["no stream is free"]);
}

/// The parity gates' file with a region: a second at 440 Hz, a second at 880 Hz, and
/// `LOOPSTART` and `LOOPLENGTH` naming the second second.
const INTRO_LOOP: &[u8] = include_bytes!("../../../../../tools/sound-parity/corpus/intro_loop.ogg");

/// `bytes` decoded whole, as the mixer would hear them played once.
fn decoded(bytes: &[u8]) -> Vec<i16> {
    let limits = Limits::default();
    let pcm = VorbisSource::new(bytes, &limits).and_then(|mut s| read_all(&mut s, &limits));
    pcm.unwrap_or_else(|e| panic!("{e}")).samples().to_vec()
}

/// The first `samples` samples of `clip`'s looped play, read from its source in
/// chunks of an odd size, as a worker would.
fn looped_samples(clip: &Clip, samples: usize) -> Vec<i16> {
    let Clip::Stream { track, region, .. } = clip else {
        panic!("a track");
    };
    // As a looped play has it: the whole track where there is no region.
    let region = region.get().or(Region::new(0, u64::MAX));
    let mut source = track_source(track, region).unwrap_or_else(|e| panic!("{e}"));
    let mut out = Vec::new();
    let mut chunk = [0; 1234];
    while out.len() < samples {
        let read = source.read(&mut chunk).unwrap_or_else(|e| panic!("{e}"));
        assert!(read > 0, "a looped track doesn't end");
        out.extend_from_slice(&chunk[..read * 2]);
    }
    out.truncate(samples);
    out
}

/// What the intro once, then `region` (in stereo frames) twice and a half, are.
fn intro_then_round(whole: &[i16], start: usize, end: usize) -> Vec<i16> {
    let round = &whole[start * 2..end * 2];
    let mut expected = whole[..end * 2].to_vec();
    expected.extend_from_slice(round);
    expected.extend_from_slice(round);
    expected.extend_from_slice(&round[..round.len() / 2]);
    expected
}

/// Ticket 2397: the file's own region, from its tags, exact at every way round.
#[test]
fn an_ogg_files_own_region_is_gone_round_exactly() {
    let (mut backend, _side) = backend();
    let clip = stream(INTRO_LOOP.to_vec());
    let looping = backend.set_loop_region(&clip, None);
    assert_eq!(
        looping,
        Ok(Looping::Region {
            start: 1.0,
            end: 2.0
        })
    );
    let whole = decoded(INTRO_LOOP);
    let expected = intro_then_round(&whole, 44_100, 88_200);
    assert_eq!(looped_samples(&clip, expected.len()), expected);
}

/// A cue's region wins, in the file's frames, both near the start (read again from
/// the first frame) and far in (an exact seek).
#[test]
fn a_cues_region_wins_over_the_files_in_its_frames() {
    let (mut backend, _side) = backend();
    let whole = decoded(INTRO_LOOP);
    for (start_ms, end_ms, start, end) in [(500, 1500, 22_050, 66_150), (100, 1999, 4410, 88_155)] {
        let clip = stream(INTRO_LOOP.to_vec());
        let asked = LoopRegion::new(start_ms, end_ms);
        let looping = backend.set_loop_region(&clip, asked);
        let secs = |frame: u32| f64::from(frame) / 44_100.0;
        let said = Looping::Region {
            start: secs(start),
            end: secs(end),
        };
        assert_eq!(looping, Ok(said), "{start_ms}");
        let (start, end) = (start as usize, end as usize);
        let expected = intro_then_round(&whole, start, end);
        assert!(
            looped_samples(&clip, expected.len()) == expected,
            "{start_ms}"
        );
    }
}

#[test]
fn a_track_with_no_region_or_tags_that_do_not_read_loops_whole() {
    let (mut backend, _side) = backend();
    let plain = stream(wav(3));
    assert_eq!(backend.set_loop_region(&plain, None), Ok(Looping::Whole));
    let mut track =
        Track::new("intro_loop.ogg", INTRO_LOOP.to_vec()).unwrap_or_else(|e| panic!("{e}"));
    track.file_region = Err("LOOPLENGTH is 0: a region has a frame at least".to_owned());
    let unread = clip_of(track);
    let looping = backend.set_loop_region(&unread, None);
    let why = "LOOPLENGTH is 0: a region has a frame at least".to_owned();
    assert_eq!(looping, Ok(Looping::Unread(why)));
    let whole = decoded(INTRO_LOOP);
    let twice = [whole.as_slice(), whole.as_slice()].concat();
    assert_eq!(looped_samples(&unread, twice.len()), twice);
    // A sound of the bank has nothing to go round but itself.
    let effect = effect(&mut backend, &wav(3));
    let asked = LoopRegion::new(0, 1);
    assert_eq!(backend.set_loop_region(&effect, asked), Ok(Looping::Whole));
}

/// Through the worker and the mix: a cue's region of a WAV track, exact at the mixer's
/// own rate, and a play once ignores it.
#[test]
fn a_tracks_region_is_heard_through_the_mix_and_a_play_once_plays_through() {
    let (mut backend, mut side) = backend();
    let clip = stream(wav(200));
    // 1 ms to 3 ms at 48 kHz: frames 48 to 144, which are numbered 49 to 144.
    let looping = backend.set_loop_region(&clip, LoopRegion::new(1, 3));
    assert_eq!(
        looping,
        Ok(Looping::Region {
            start: 0.001,
            end: 0.003
        })
    );
    backend.play(&clip, 1.0, true);
    let mut heard = Vec::new();
    until(&mut side, "the region never came round", |side| {
        heard.extend(left(side, 16).into_iter().filter(|sample| *sample != 0));
        heard.len() >= 500
    });
    let expected = (1..=144).chain((0..).flat_map(|_| 49..=144));
    for (index, (sample, expected)) in heard.iter().zip(expected).enumerate() {
        assert_eq!(*sample, expected, "{index}");
    }
    backend.play(&clip, 1.0, false);
    let once = left(&mut side, 210);
    assert_eq!(once[..200], (1..=200).collect::<Vec<i16>>()[..]);
}

/// Far into a long file, the way round is a seek that lands on the frame: what
/// comes out is still exactly the whole decode's.
#[test]
fn a_region_far_into_a_long_file_is_gone_round_by_a_seek_exactly() {
    const LONG: &[u8] = include_bytes!("../../../../../tools/sound-parity/corpus/long.ogg");
    let (mut backend, _side) = backend();
    let clip = stream(LONG.to_vec());
    let looping = backend.set_loop_region(&clip, LoopRegion::new(5000, 6000));
    assert_eq!(
        looping,
        Ok(Looping::Region {
            start: 5.0,
            end: 6.0
        })
    );
    let whole = decoded(LONG);
    let expected = intro_then_round(&whole, 220_500, 264_600);
    assert_eq!(looped_samples(&clip, expected.len()), expected);
}

/// Ticket 2203's fixtures: 50 ms of a tone, stereo FLAC and mono MP3, at 44.1 kHz.
pub(super) const FLAC: &[u8] =
    include_bytes!("../../../../assets/tests/fixtures/formats/tone.flac");
pub(super) const MP3: &[u8] = include_bytes!("../../../../assets/tests/fixtures/formats/tone.mp3");
const MP3_UNTAGGED: &[u8] =
    include_bytes!("../../../../assets/tests/fixtures/formats/tone-untagged.mp3");

/// The samples of the WAV `decode_to_wav` makes of `bytes`, named `name`: the
/// whole file decoded apart from the streams (ticket 2234).
pub(super) fn decoded_to_wav(name: &str, bytes: &[u8]) -> Vec<i16> {
    let wav = shuyi_assets::audio::decode_to_wav(name, bytes)
        .unwrap_or_else(|| panic!("{name} is decoded"))
        .unwrap_or_else(|e| panic!("{e}"));
    let samples = wav.get(44..).unwrap_or_default();
    let pairs = samples.as_chunks::<2>().0;
    pairs.iter().map(|pair| i16::from_le_bytes(*pair)).collect()
}

/// Everything a play once of `clip` yields from its source, read in chunks of an
/// odd size, as a worker would.
fn streamed(clip: &Clip) -> Vec<i16> {
    let Clip::Stream { track, .. } = clip else {
        panic!("a track");
    };
    let mut source = track_source(track, None).unwrap_or_else(|e| panic!("{e}"));
    let channels = usize::from(source.format().channels.count());
    let mut out = Vec::new();
    let mut chunk = [0; 1234];
    loop {
        let read = source.read(&mut chunk).unwrap_or_else(|e| panic!("{e}"));
        if read == 0 {
            return out;
        }
        out.extend_from_slice(&chunk[..read * channels]);
    }
}

#[test]
fn a_files_kind_is_what_it_starts_with() {
    let kinds = [
        (&b"RIFF....WAVE"[..], Kind::Wav),
        (b"OggS", Kind::Ogg),
        (b"fLaC", Kind::Flac),
        (b"ID3\x04", Kind::Mp3),
        (&[0xff, 0xfb, 0x90], Kind::Mp3),
        (&[0xff, 0xe0], Kind::Mp3),
    ];
    for (bytes, kind) in kinds {
        assert_eq!(Kind::of(bytes), Ok(kind), "{bytes:?}");
    }
    for bytes in [&b""[..], b"junk", b"fLa", b"ID", &[0xff, 0xdf], &[0xff]] {
        assert_eq!(Kind::of(bytes), Err(UNREAD.to_owned()), "{bytes:?}");
    }
}

/// Ticket 2275: a FLAC or MP3 track streams the samples of the whole file
/// decoded, and says its length as `track_length_ms` does.
#[test]
fn a_flac_or_mp3_track_streams_what_decode_to_wav_makes() {
    let (backend, _side) = backend();
    let fixtures = [
        ("tone.flac", FLAC, Kind::Flac),
        ("tone.mp3", MP3, Kind::Mp3),
        ("tone-untagged.mp3", MP3_UNTAGGED, Kind::Mp3),
    ];
    for (name, bytes, kind) in fixtures {
        let track = Track::new(name, bytes.to_vec()).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(track.kind, kind, "{name}");
        assert_eq!(track.rate, 44_100, "{name}");
        assert_eq!(track.file_region, Ok(None), "{name}");
        let length_ms = shuyi_assets::audio::track_length_ms(name, bytes);
        assert!(length_ms.is_some(), "{name}");
        assert_eq!(track.length_ms, length_ms, "{name}");
        let clip = clip_of(track);
        let seconds = length_ms.map(|ms| f64::from(ms) / 1000.0);
        assert_eq!(backend.length(&clip), seconds, "{name}");
        let want = decoded_to_wav(name, bytes);
        assert!(want.iter().any(|&sample| sample != 0), "{name}: a tone");
        assert_eq!(streamed(&clip), want, "{name}");
    }
}

/// Played, a FLAC and an MP3 track go through a feeding's ring to the mix, and a
/// looped one comes round from its start.
#[test]
fn a_flac_and_an_mp3_track_play_through_the_ring_and_loop() {
    let (mut backend, mut side) = backend();
    for (name, bytes) in [("tone.flac", FLAC), ("tone.mp3", MP3)] {
        let clip = stream(bytes.to_vec());
        assert!(backend.play(&clip, 1.0, true).is_some(), "{name}");
        until(&mut side, "the track was never heard", |side| {
            left(side, 64).iter().any(|sample| *sample != 0)
        });
        backend.stop(&clip);
    }
    assert!(backend.said.is_empty(), "{:?}", backend.said);
    let clip = stream(FLAC.to_vec());
    let whole = decoded_to_wav("tone.flac", FLAC);
    let twice = [whole.as_slice(), whole.as_slice()].concat();
    assert_eq!(looped_samples(&clip, twice.len()), twice);
}

/// A track is named by its file, whichever way the path is written.
#[test]
fn a_track_is_named_by_its_file() {
    for path in ["corpus/music_a.wav", r"corpus\music_a.wav", "music_a.wav"] {
        let track = Track::new(path, wav(4)).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(&*track.name, "music_a.wav", "{path}");
    }
}

/// The margin is what the ring still held each time the worker came round after its
/// first fill, the fewest of them; a stall is what the mix waited (ticket 3320).
#[test]
fn a_feeding_keeps_its_lowest_margin_and_its_stalls() {
    let (feeder, mut feed) = stream::feed(
        PcmFormat::new(RATE, Channels::Stereo, &Limits::default())
            .unwrap_or_else(|e| panic!("{e}")),
        16,
    );
    let source: Box<dyn Source + Send> =
        Box::new(WavSource::new(wav(100), &Limits::default()).unwrap_or_else(|e| panic!("{e}")));
    let stop = Arc::new(AtomicBool::new(false));
    let mut feeding = Feeding::new(feeder, source, stop, "music.wav".into());
    let problems = Mutex::new(Vec::new());
    assert!(feeding.step(&problems));
    assert_eq!(
        feeding.stats(),
        ("music.wav".to_owned(), 0, None),
        "the first fill isn't a margin"
    );
    let mut out = [0; 20];
    let mut take = |feed: &mut stream::Feed, frames: usize| {
        assert_eq!(feed.read(&mut out[..frames * 2]), Ok(frames));
    };
    take(&mut feed, 10);
    assert!(feeding.step(&problems));
    assert_eq!(feeding.stats().2, Some(6));
    take(&mut feed, 3);
    assert!(feeding.step(&problems));
    assert_eq!(feeding.stats().2, Some(6), "the fewest is kept");
    take(&mut feed, 10);
    take(&mut feed, 6);
    assert_eq!(feed.read(&mut out), Err(Error::Underrun));
    feed.stalled(256);
    assert!(feeding.step(&problems));
    assert_eq!(feeding.stats(), ("music.wav".to_owned(), 256, Some(0)));
}

/// The probe's ask lists each track since the last one, those done with first, and
/// clears what it listed of them.
#[cfg(feature = "sound-probe")]
#[test]
fn the_probe_hears_of_each_track_played_since_it_asked() {
    let (mut backend, _side) = backend();
    let (short, long) = (stream(wav(8)), stream(wav(20_000)));
    // All of it fits in the ring at once: its feeding is done with at its start.
    backend.play(&short, 1.0, false);
    backend.play(&long, 1.0, true);
    let stats = backend.stream_stats();
    assert_eq!(stats.len(), 2, "{stats:?}");
    assert_eq!(stats[0], ("track.ogg".to_owned(), 0, None));
    let again = backend.stream_stats();
    assert_eq!(
        again.len(),
        1,
        "the one done with was listed once: {again:?}"
    );
}

/// On Windows the feeder's thread runs above the game's (ticket 3320); elsewhere it
/// isn't raised yet, and says so.
#[cfg(feature = "sound-probe")]
#[test]
fn the_feeder_says_whether_its_thread_was_raised() {
    let (backend, mut side) = backend();
    if cfg!(windows) {
        until(&mut side, "the feeder's thread was never raised", |_| {
            backend.feeder_raised()
        });
    } else {
        std::thread::sleep(Duration::from_millis(50));
        assert!(!backend.feeder_raised());
    }
}

/// Fills the mixer's queue with volume changes for `voice`, as a game that sends one
/// to many sounds each frame does while no callback drains it (ticket 3371).
fn fill_queue(backend: &mut InHouse, voice: Option<VoiceId>) {
    let voice = voice.unwrap_or_else(|| panic!("played"));
    let remote = backend.engine().outbox.remote();
    let mut sent = 0;
    while remote.fade_to(voice, UNITY, VOLUME_RAMP_MS).is_ok() {
        sent += 1;
        assert!(sent <= COMMANDS, "the queue never filled");
    }
}

#[test]
fn a_stop_the_full_queue_refused_is_applied_once_the_callback_drains_it() {
    let (mut backend, mut side) = backend();
    let clip = effect(&mut backend, &wav(100));
    let playing = backend.play(&clip, 1.0, true);
    assert_eq!(left(&mut side, 1), [1]);
    fill_queue(&mut backend, playing);
    backend.frame(true);
    backend.stop_playing(playing);
    // The late callback drains what filled the queue: the stop waited behind it.
    assert_eq!(left(&mut side, 1), [2], "the stop is not lost, only later");
    backend.frame(false);
    assert_eq!(
        left(&mut side, 2),
        [0, 0],
        "silent after the callback that takes it"
    );
    assert!(
        !backend
            .engine()
            .outbox
            .is_playing(playing.unwrap_or_else(|| panic!("played")))
    );
}

#[test]
fn a_pause_and_a_resume_the_full_queue_refused_are_applied_once_it_drains() {
    let (mut backend, mut side) = backend();
    let clip = effect(&mut backend, &wav(100));
    let playing = backend.play(&clip, 1.0, true);
    assert_eq!(left(&mut side, 1), [1]);
    fill_queue(&mut backend, playing);
    assert_eq!(backend.pause(&playing), Ok(()));
    assert_eq!(left(&mut side, 1), [2], "the pause waited");
    backend.frame(true);
    backend.frame(false);
    assert_eq!(left(&mut side, 2), [0, 0], "paused");
    fill_queue(&mut backend, playing);
    assert_eq!(backend.resume(&playing), Ok(()));
    assert_eq!(left(&mut side, 1), [0], "the resume waited");
    backend.frame(true);
    backend.frame(false);
    assert_eq!(left(&mut side, 2), [3, 4], "going on from where it paused");
}

#[test]
fn a_command_sent_after_a_kept_one_does_not_overtake_it() {
    let (mut backend, mut side) = backend();
    let clip = effect(&mut backend, &wav(100));
    let playing = backend.play(&clip, 1.0, true);
    assert_eq!(left(&mut side, 1), [1]);
    fill_queue(&mut backend, playing);
    assert_eq!(backend.pause(&playing), Ok(()));
    assert_eq!(left(&mut side, 1), [2], "drained, the pause still kept");
    // No frame closed: the resume finds room, and the kept pause goes before it.
    assert_eq!(backend.resume(&playing), Ok(()));
    assert_eq!(left(&mut side, 2), [3, 4], "paused, then resumed: playing");
    // A pause sent late, after the resume, would pause it at the frame's close.
    backend.frame(true);
    backend.frame(false);
    assert_eq!(
        left(&mut side, 2),
        [5, 6],
        "still playing, as the game said last"
    );
}

#[test]
fn a_kept_stop_of_a_voice_whose_place_was_played_again_stops_nothing() {
    let (mut backend, mut side) = backend();
    let short = effect(&mut backend, &wav(1));
    let long = effect(&mut backend, &wav(100));
    let first = backend.play(&short, 1.0, false);
    fill_queue(&mut backend, first);
    backend.stop_playing(first);
    // The callback drains the queue and the short sound ends there.
    left(&mut side, 4);
    // The next play reuses its place: the stop went first, and the mixer's
    // generation makes it a no-op on the new voice.
    let second = backend.play(&long, 1.0, true);
    assert_eq!(second.map(|v| v == first.unwrap_or(v)), Some(false));
    backend.frame(true);
    backend.frame(false);
    assert_eq!(left(&mut side, 2), [1, 2], "the new voice plays on");
}

/// A play waits its turn behind a stop kept before it, which it would overtake were
/// the queue to find room between the two.
#[test]
fn a_play_waits_behind_a_command_kept_before_it() {
    let (mut backend, mut side) = backend();
    let clip = effect(&mut backend, &wav(100));
    let playing = backend.play(&clip, 1.0, true);
    assert_eq!(left(&mut side, 1), [1]);
    fill_queue(&mut backend, playing);
    backend.stop_playing(playing);
    let again = backend.play(&clip, 1.0, true);
    assert!(again.is_some(), "its voice at once");
    assert_eq!(backend.engine().outbox.waiting(), ["stop", "play"]);
    assert_eq!(backend.reached(&again), Some(false));
    assert_eq!(left(&mut side, 1), [2], "both waited");
    assert_eq!(backend.reached(&again), Some(false), "not sent yet");
    backend.frame(true);
    backend.frame(false);
    assert_eq!(backend.reached(&again), Some(false), "sent, not taken");
    assert_eq!(
        left(&mut side, 2),
        [1, 2],
        "the old one stopped, the new plays"
    );
    assert_eq!(backend.reached(&again), Some(true));
    assert!(backend.said.is_empty(), "{:?}", backend.said);
}

/// How many places of the bank are free: each reserved, counted and freed again.
fn free_sounds(engine: &mut Engine) -> usize {
    let mut taken = Vec::new();
    while let Ok(sound) = engine.outbox.remote().reserve_sound() {
        taken.push(sound);
    }
    for sound in &taken {
        engine.outbox.remote().release_sound(*sound);
    }
    taken.len()
}

/// How many stream slots are free, as [`free_sounds`] counts the bank's places.
fn free_streams(engine: &mut Engine) -> usize {
    let mut taken = Vec::new();
    while let Ok(stream) = engine.outbox.remote().reserve_stream() {
        taken.push(stream);
    }
    for stream in &taken {
        engine.outbox.remote().release_stream(*stream);
    }
    taken.len()
}

/// Adds sounds with no callback until every box is away, as before a device's first
/// callback or while the output is held (ticket 3372).
fn every_box_away(backend: &mut InHouse) {
    while backend.engine().outbox.away() < JOBS {
        let added = backend.add_sound(&samples(1));
        added.unwrap_or_else(|e| panic!("{e}"));
    }
}

/// A frame of the game's that asks nothing, then a callback of `frames`: left.
fn round(backend: &mut InHouse, side: &mut AudioSide, frames: usize) -> Vec<i16> {
    backend.frame(true);
    backend.frame(false);
    left(side, frames)
}

#[test]
fn a_tracks_slot_whose_take_finds_no_box_comes_back_later() {
    let (mut backend, mut side) = backend();
    let track = stream(wav(4));
    backend.play(&track, 1.0, true);
    left(&mut side, 1);
    backend.stop(&track);
    // The boxes that came back so far are counted, and then all are away.
    every_box_away(&mut backend);
    left(&mut side, 1);
    let engine = backend.engine();
    // The voice is over; the callback had the boxes, but none is counted back yet.
    engine.sweep();
    assert_eq!(engine.outbox.waiting(), ["take"]);
    assert_eq!(free_streams(engine), STREAMS - 1, "held meanwhile");
    round(&mut backend, &mut side, 1);
    assert_eq!(backend.engine().outbox.waiting(), NOTHING, "given");
    backend.tidy();
    let engine = backend.engine();
    assert_eq!(engine.outbox.away(), 0);
    assert_eq!(free_streams(engine), STREAMS, "its slot came back");
    assert!(backend.said.is_empty(), "{:?}", backend.said);
}

#[test]
fn a_sound_removed_while_every_box_is_away_leaves_the_bank_later() {
    let (mut backend, mut side) = backend();
    let first = effect(&mut backend, &wav(1));
    backend.play(&first, 1.0, false);
    let gone = backend.add_sound(&samples(1));
    let gone = gone.unwrap_or_else(|e| panic!("{e}"));
    every_box_away(&mut backend);
    let free = free_sounds(backend.engine());
    backend.remove_sound(gone);
    let engine = backend.engine();
    assert_eq!(engine.outbox.waiting(), ["removal"]);
    assert_eq!(free_sounds(engine), free, "its place is held meanwhile");
    // The late callback; a call that gives the removal; a callback that runs it;
    // a call that collects it.
    left(&mut side, 1);
    backend.tidy();
    assert_eq!(backend.engine().outbox.waiting(), NOTHING, "given");
    left(&mut side, 1);
    backend.tidy();
    let engine = backend.engine();
    assert_eq!(engine.outbox.away(), 0);
    assert_eq!(free_sounds(engine), free + 1, "its place came back");
    assert!(backend.said.is_empty(), "{:?}", backend.said);
}

/// Samples of `level` all through, left and right, `frames` frames of them.
fn steady(level: i16, frames: usize) -> Samples {
    let samples = Samples::new(RATE, 2, vec![level; frames * 2]);
    samples.unwrap_or_else(|e| panic!("{e}"))
}

/// What has no room as the game goes on asking.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Jam {
    /// The mixer's queue of commands.
    Queue,
    /// The boxes of jobs: every one is away.
    Boxes,
    /// The stream slots: every one waits for the audio thread to give it back.
    Slots,
}

/// Fills `jam`, with no callback to empty it. `voice` plays at full volume.
fn fill(backend: &mut InHouse, jam: Jam, voice: Option<VoiceId>) {
    match jam {
        Jam::Queue => fill_queue(backend, voice),
        Jam::Boxes => every_box_away(backend),
        Jam::Slots => {
            for _ in 0..STREAMS {
                let track = stream(steady(1, 9).to_wav());
                assert!(backend.play(&track, 1.0, true).is_some());
                backend.stop(&track);
            }
        }
    }
}

/// The class's guard (tickets 3371, 3372 and 3373): whatever is full, every call of
/// the backend's that reaches the engine answers as it does with room, and what it
/// asked is done once the output calls back. Each sound plays one level all through, a
/// power of two, so that the mix's level says which are heard and how loud.
#[test]
fn whatever_has_no_room_nothing_asked_is_refused_and_all_of_it_happens() {
    for jam in [Jam::Queue, Jam::Boxes, Jam::Slots] {
        everything_asked_while_full(jam);
    }
}

fn everything_asked_while_full(jam: Jam) {
    let (mut backend, mut side) = backend();
    let backend = &mut backend;
    let mut sound = |level: i16| effect(backend, &steady(level, 9).to_wav());
    let (held, stopped, all_stopped) = (sound(1), sound(2), sound(4));
    let (paused, resumed) = (sound(8), sound(16));
    let (quieter, all_quieter) = (sound(64), sound(256));
    let removed = backend.add_sound(&SharedSamples::new(steady(512, 9)));
    let removed = removed.unwrap_or_else(|e| panic!("{e}"));
    let holding = backend.play(&held, 1.0, true);
    let stopping = backend.play(&stopped, 1.0, true);
    backend.play(&all_stopped, 1.0, true);
    let pausing = backend.play(&paused, 1.0, true);
    let resuming = backend.play(&resumed, 1.0, true);
    assert_eq!(backend.pause(&resuming), Ok(()));
    let quietening = backend.play(&quieter, 1.0, true);
    backend.play(&all_quieter, 1.0, true);
    backend.play(&removed, 1.0, true);
    let before = 1 + 2 + 4 + 8 + 64 + 256 + 512;
    assert_eq!(
        left(&mut side, 2),
        [before; 2],
        "{jam:?}: all but the paused"
    );
    backend.tidy();
    fill(backend, jam, holding);
    let free = free_sounds(backend.engine());

    // A frame that asks everything, the output not calling back.
    backend.frame(true);
    let loaded = block_on(backend.load_sound(&steady(1024, 9).to_wav()));
    let read = |_: &str| Some(std::borrow::Cow::Owned(steady(2048, 9).to_wav()));
    let files = Files::new(&read, &|file| file.to_owned(), &|_| false, "music");
    let from_file = block_on(backend.load_sound_file("filed.wav", &files));
    let added = backend.add_sound(&SharedSamples::new(steady(4096, 9)));
    let (Ok(loaded), Ok(from_file), Ok(added)) = (loaded, from_file, added) else {
        panic!("{jam:?}: a load was refused");
    };
    let looped = stream(steady(8192, 20_000).to_wav());
    let once = stream(steady(32, 20_000).to_wav());
    let started = [
        backend.play(&loaded, 1.0, true),
        backend.play(&from_file, 1.0, true),
        backend.play(&added, 1.0, true),
        backend.play(&looped, 1.0, true),
        backend.play(&once, 1.0, false),
    ];
    let dropped = backend.play(&loaded, 1.0, true);
    backend.stop_playing(stopping);
    backend.stop(&all_stopped);
    assert_eq!(backend.pause(&pausing), Ok(()));
    assert_eq!(backend.resume(&resuming), Ok(()));
    backend.set_playing_volume(&quietening, 0.5);
    backend.set_volume(&all_quieter, 0.5);
    backend.remove_sound(removed);
    backend.stop_playing(dropped);
    backend.frame(false);
    for playing in &started {
        assert!(playing.is_some(), "{jam:?}: {:?}", backend.said);
        assert_eq!(backend.reached(playing), Some(false), "{jam:?}");
    }
    assert!(dropped.is_some(), "{jam:?}");
    assert!(backend.said.is_empty(), "{jam:?}: {:?}", backend.said);

    // It calls back: past the volumes' ramp, short of a track's ring.
    for _ in 0..12 {
        round(backend, &mut side, 64);
    }
    let after = 1 + 16 + 64 / 2 + 256 / 2 + 1024 + 2048 + 4096 + 8192 + 32;
    assert_eq!(round(backend, &mut side, 2), [after; 2], "{jam:?}");
    for playing in &started {
        assert_eq!(backend.reached(playing), Some(true), "{jam:?}");
    }
    backend.tidy();
    let engine = backend.engine();
    assert_eq!(engine.outbox.waiting(), NOTHING, "{jam:?}");
    for (voice, on) in [(stopping, false), (pausing, true), (dropped, false)] {
        let voice = voice.unwrap_or_else(|| panic!("played"));
        assert_eq!(engine.outbox.is_playing(voice), on, "{jam:?}");
    }
    assert_eq!(engine.outbox.away(), 0, "{jam:?}: every box came back");
    assert_eq!(free_streams(engine), STREAMS - 2, "{jam:?}: two tracks");
    assert_eq!(
        free_sounds(engine),
        free - 3 + 1,
        "{jam:?}: one was removed"
    );
    assert_eq!(backend.resume(&pausing), Ok(()));
    assert_eq!(left(&mut side, 1), [after + 8], "{jam:?}: paused, not lost");
    assert!(backend.said.is_empty(), "{jam:?}: {:?}", backend.said);
}

/// Every track changed for the next before the output calls back once: the last plays,
/// and no more than its own start waits, however many there were.
#[test]
fn track_changes_past_the_slots_during_one_wake_leave_the_last_playing() {
    let (mut backend, mut side) = backend();
    let mut old: Option<Clip> = None;
    let changes = i16::try_from(STREAMS + 3).unwrap_or(0);
    for level in 1..=changes {
        let track = stream(steady(level, 20_000).to_wav());
        if let Some(old) = old.replace(track) {
            backend.stop(&old);
        }
        let playing = old
            .as_ref()
            .and_then(|track| backend.play(track, 1.0, true));
        assert!(playing.is_some(), "{level}: {:?}", backend.said);
        backend.frame(true);
        backend.frame(false);
        let waits = usize::from(usize::try_from(level).unwrap_or(0) > STREAMS);
        let waiting = backend.engine().outbox.waiting();
        assert_eq!(waiting, vec!["track"; waits], "{level}");
    }
    // Those dropped before they were sent gave their voices back.
    let mut free = Vec::new();
    while let Ok(voice) = backend.engine().outbox.reserve_voice() {
        free.push(voice);
    }
    assert_eq!(free.len(), VOICES - STREAMS - 1);
    for voice in free {
        backend.engine().outbox.remote().release_voice(voice);
    }
    for _ in 0..4 {
        round(&mut backend, &mut side, 8);
    }
    assert_eq!(round(&mut backend, &mut side, 2), [changes; 2]);
    let engine = backend.engine();
    engine.turn();
    assert_eq!((engine.live.len(), engine.outbox.away()), (1, 0));
    assert_eq!(free_streams(engine), STREAMS - 1);
    assert!(backend.said.is_empty(), "{:?}", backend.said);
}

/// Each slot on its way back is for one start: past them it is the real limit, as it
/// would be with callbacks.
#[test]
fn a_track_is_refused_only_while_the_others_going_on_need_every_slot() {
    let (mut backend, mut side) = backend();
    let tracks: Vec<_> = (0..=STREAMS)
        .map(|_| stream(steady(1, 20_000).to_wav()))
        .collect();
    for track in &tracks[..STREAMS] {
        assert!(backend.play(track, 1.0, true).is_some());
    }
    left(&mut side, 1);
    assert_eq!(backend.play(&tracks[STREAMS], 1.0, true), None);
    assert_eq!(backend.said, ["no stream is free"]);
    backend.stop(&tracks[0]);
    let waits = backend.play(&tracks[STREAMS], 1.0, true);
    assert!(waits.is_some(), "for the slot of the one stopped");
    assert_eq!(backend.play(&tracks[0], 1.0, true), None);
    assert_eq!(backend.said, ["no stream is free"; 2]);
    for _ in 0..4 {
        round(&mut backend, &mut side, 8);
    }
    let all = i16::try_from(STREAMS).unwrap_or(0);
    assert_eq!(round(&mut backend, &mut side, 1), [all]);
    assert_eq!(backend.reached(&waits), Some(true));
}

/// A full queue or every box away is never said as a limit, and a limit still is.
#[test]
fn every_voice_busy_and_a_full_bank_are_said_whatever_else_is_full() {
    let (mut backend, mut side) = backend();
    let clip = effect(&mut backend, &steady(1, 9).to_wav());
    let first = backend.play(&clip, 1.0, true);
    left(&mut side, 1);
    fill_queue(&mut backend, first);
    every_box_away(&mut backend);
    for _ in 1..VOICES {
        assert!(backend.play(&clip, 1.0, true).is_some());
    }
    assert!(backend.said.is_empty(), "{:?}", backend.said);
    assert_eq!(backend.play(&clip, 1.0, true), None);
    let track = stream(wav(4));
    assert_eq!(backend.play(&track, 1.0, true), None);
    let said = ["no voice is free: a sound was skipped", "no voice is free"];
    assert_eq!(backend.said, said);
    for _ in 0..free_sounds(backend.engine()) {
        assert!(backend.add_sound(&samples(1)).is_ok());
    }
    let full = backend.add_sound(&samples(1)).err();
    assert_eq!(full.as_deref(), Some("the bank of sounds is full"));
    // Each turn takes as many boxes as there are.
    for _ in 0..=SOUNDS / JOBS {
        round(&mut backend, &mut side, 1);
    }
    let engine = backend.engine();
    engine.turn();
    assert_eq!(engine.outbox.waiting(), NOTHING);
    let all = i16::try_from(VOICES).unwrap_or(0);
    assert_eq!(left(&mut side, 1), [all], "every play came");
}

/// Everything ran on the mixer while it was here, so its own box is the first thing the
/// outbox is given; and were it refused, it would wait, never be dropped.
#[test]
fn the_mixers_own_box_goes_first_and_is_never_dropped() {
    let (mut backend, _side) = backend();
    let clip = effect(&mut backend, &wav(3));
    let outbox = &backend.engine().outbox;
    assert_eq!((outbox.away(), outbox.waiting().len()), (0, 0));
    backend.play(&clip, 1.0, false);
    assert_eq!(backend.engine().outbox.away(), 1);

    let (mut backend, mut side) = self::backend();
    let clip = effect(&mut backend, &wav(3));
    while backend.engine().outbox.away() < JOBS {
        backend.engine().outbox.give(Job::Start(None));
    }
    backend.play(&clip, 1.0, false);
    assert_eq!(backend.engine().outbox.waiting(), ["mixer", "play"]);
    assert_eq!(left(&mut side, 1), [0], "no mixer yet");
    assert_eq!(round(&mut backend, &mut side, 4), [1, 2, 3, 0]);
}

/// A pack whose sounds lie last, as the web's page streams it: opened with only its
/// first folder arrived, and the sounds loaded then, as `run_app` starts a game.
mod streamed {
    use std::collections::BTreeMap;

    use shuyi_assets::audio::{AudioManifest, CreditRef, SoundCue};
    use shuyi_assets::bundle::Bundle;
    use shuyi_assets::pack::{Content, Index, PackInfo, write_first};
    use shuyi_platform::SoundRequest;
    use shuyi_platform::audio::player::Player;

    use super::*;
    use crate::pack_file::stream::Stream;

    /// Each cue and its file: `no`'s is in no pack.
    const CUES: [(&str, &str); 4] = [
        ("a", "sfx/a.wav"),
        ("b", "sfx/b.wav"),
        ("c", "sfx/c.wav"),
        ("no", "sfx/no.wav"),
    ];

    struct Started {
        backend: InHouse,
        side: AudioSide,
        player: Player<InHouse>,
        bundle: Bundle,
        stream: &'static Stream,
        /// The bytes of the pack still to come.
        rest: Vec<u8>,
    }

    /// Calls `load` with the sounds as `bundle` holds them now.
    fn with_files<T>(bundle: &Bundle, load: impl FnOnce(&Files<'_>) -> T) -> T {
        let read = |file: &str| bundle.bytes(file);
        let shown = |file: &str| file.to_owned();
        load(&Files::new(&read, &shown, &|_| false, "music"))
    }

    impl Started {
        fn new() -> Self {
            let mut info = PackInfo::default();
            info.stamp = "demo 1".to_owned();
            let logo = Content::Raw(b"logo".to_vec());
            let mut files = BTreeMap::from([("title/logo.txt".to_owned(), logo)]);
            let mut manifest = AudioManifest::default();
            for (cue, file) in CUES {
                if cue != "no" {
                    files.insert(file.to_owned(), Content::Raw(wav(3)));
                }
                let sound = SoundCue::new(vec![file.to_owned()], 100, CreditRef::Own);
                manifest.sounds.insert(cue.to_owned(), sound);
            }
            let pack = write_first(&info, &["title"], &files);
            let index = Index::read(&pack, "demo 1").unwrap();
            let title = index.file_range("title/logo.txt").unwrap().end;
            let (first, rest) = pack.split_at(usize::try_from(title).unwrap());
            let stream: &'static Stream = Box::leak(Box::new(Stream::new(pack.len())));
            stream.push(first);
            let bundle = Bundle::new(vec![index.into_layer("files", stream)]);
            assert!(bundle.arrived("title") && !bundle.arrived("sfx"));
            let (mut backend, side) = backend();
            backend.coming = Some(Box::new(|| !stream.over()));
            let folder = "none".to_owned();
            let player = with_files(&bundle, |files| {
                let load = Player::load(
                    &mut backend,
                    manifest,
                    files,
                    folder.clone(),
                    folder.clone(),
                );
                block_on(load)
            });
            Self {
                backend,
                side,
                player,
                bundle,
                stream,
                rest: rest.to_vec(),
            }
        }

        /// What a frame loads: how many still wait.
        fn load_late(&mut self) -> usize {
            let (player, backend) = (&mut self.player, &mut self.backend);
            with_files(&self.bundle, |files| {
                block_on(player.load_waiting(backend, files, 2))
            })
        }

        /// What comes out of a frame that asks for each cue once.
        fn hear(&mut self) -> Vec<i16> {
            let asked = CUES.map(|(cue, _)| SoundRequest::sound(cue, 1.0));
            self.player.play(&mut self.backend, &asked, &[], 0.0);
            left(&mut self.side, 4)
        }
    }

    #[test]
    fn sounds_that_arrive_after_the_start_play_from_then_on() {
        let mut game = Started::new();
        assert_eq!(game.load_late(), 4);
        assert_eq!(game.hear(), [0; 4], "none is there");
        assert_eq!(game.player.take_warnings(), Vec::<String>::new());
        game.stream.push(&game.rest);
        // The first frame asks the browser, and each after loads two at the most, of
        // those the thread has decoded by then.
        let mut banked = vec![0];
        let start = Instant::now();
        while game.load_late() > 0 {
            banked.push(game.backend.banked.len());
            assert!(start.elapsed() < Duration::from_secs(20), "{banked:?}");
            std::thread::sleep(Duration::from_millis(1));
        }
        assert_eq!(banked[1], 0);
        let steps = banked.windows(2).map(|pair| pair[1] - pair[0]);
        assert!(steps.max() <= Some(2), "{banked:?}");
        assert_eq!(game.backend.banked.len(), 3);
        assert_eq!(game.hear(), [3, 6, 9, 0]);
        // The file that is in no pack is said once, now that no more comes.
        assert_eq!(
            game.player.take_warnings(),
            ["sound \"no\": sfx/no.wav: not in the asset bundle"]
        );
        assert_eq!(game.load_late(), 0);
        assert_eq!(game.player.take_warnings(), Vec::<String>::new());
    }

    #[test]
    fn a_stream_that_breaks_gives_one_warning_for_each_file() {
        let mut game = Started::new();
        assert_eq!(game.load_late(), 4);
        assert_eq!(game.player.take_warnings(), Vec::<String>::new());
        game.stream.fail("demo.pack: network error".to_owned());
        assert_eq!(game.load_late(), 2);
        assert_eq!(game.load_late(), 0);
        assert_eq!(game.load_late(), 0);
        let each =
            CUES.map(|(cue, file)| format!("sound \"{cue}\": {file}: not in the asset bundle"));
        assert_eq!(game.player.take_warnings(), each);
        assert_eq!(game.hear(), [0; 4]);
    }
}
