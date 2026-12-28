//! The backend with no device: the test thread calls the callback's side itself, so
//! that what comes out is exact, and it runs on any machine.

use std::time::{Duration, Instant};

use shuyi_platform::audio::player::RATE_ONE;

use super::*;

const RATE: u32 = 48_000;

/// A stereo 16-bit WAV at `RATE` of `frames` frames, left counting up from 1, right
/// counting down from -1.
fn wav(frames: i16) -> Vec<u8> {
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
    backend.load_effect(bytes).unwrap_or_else(|e| panic!("{e}"))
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
            .remote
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
    let refused = backend.load_effect(b"not a sound");
    assert_eq!(refused.err().as_deref(), Some(UNREAD));
    let refused = backend.load_effect(b"RIFF too short");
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
        backend.engine().remote.is_playing(voice),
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
            engine.live.is_empty() && engine.away == 0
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
fn a_file_the_browser_refuses_is_the_players_warning_and_the_others_play() {
    use shuyi_assets::audio::{AudioManifest, CreditRef, SoundCue};
    use shuyi_platform::audio::player::Player;
    /// Refuses every file but a WAV, at once.
    struct Strict(Vec<bool>);
    impl vets::Browser for Strict {
        fn ask(&mut self, bytes: &[u8]) -> u32 {
            self.0.push(bytes.starts_with(b"RIFF"));
            u32::try_from(self.0.len() - 1).unwrap_or(u32::MAX)
        }
        fn answer(&self, number: u32) -> Option<bool> {
            self.0.get(usize::try_from(number).ok()?).copied()
        }
    }
    let bytes = wav(3);
    let read = |file: &str| {
        Some(match file {
            "good.wav" => std::borrow::Cow::Owned(bytes.clone()),
            // As much of an Ogg file as the library is ever given.
            _ => std::borrow::Cow::Borrowed(&b"OggS"[..]),
        })
    };
    let files = Files::new(&read, &|file| file.to_owned(), &|_| false, "music");
    let mut manifest = AudioManifest::default();
    for (id, file) in [("bad", "bad.ogg"), ("good", "good.wav")] {
        let cue = SoundCue::new(vec![file.to_owned()], 100, CreditRef::Own);
        manifest.sounds.insert(id.to_owned(), cue);
    }
    let (mut backend, _side) = backend();
    let mut browser = Strict(Vec::new());
    let names = ["bad.ogg", "good.wav"];
    backend.vets.ask(names, &files, &mut browser);
    backend.vets.poll(&files, &mut browser);
    let (music, voice) = ("music".to_owned(), "voice".to_owned());
    let load = Player::load(&mut backend, manifest, &files, music, voice);
    let mut player = block_on(load);
    assert_eq!(
        player.take_warnings(),
        ["sound \"bad\": bad.ogg: not a readable OGG, WAV, FLAC or MP3 file"]
    );
    assert_eq!(backend.banked.keys().collect::<Vec<_>>(), ["good.wav"]);
}

/// A game's hook may hand over other bytes, or none, the next time it is asked for a
/// file: the bank gets those the browser read, and nothing it didn't.
#[test]
fn the_bank_gets_the_very_bytes_the_browser_read() {
    /// Reads every file, at once.
    struct Reads;
    impl vets::Browser for Reads {
        fn ask(&mut self, _bytes: &[u8]) -> u32 {
            0
        }
        fn answer(&self, _number: u32) -> Option<bool> {
            Some(true)
        }
    }
    let reads = Cell::new(0);
    let read = |file: &str| {
        reads.set(reads.get() + 1);
        match (file, reads.get()) {
            ("late.wav", 1) => None,
            ("late.wav", _) => Some(wav(3).into()),
            (_, 1) => Some(wav(2_000).into()),
            _ => Some(b"RIFF, and nothing a library reads".into()),
        }
    };
    let files = Files::new(&read, &|file| file.to_owned(), &|_| false, "music");
    let (mut backend, mut side) = backend();
    backend.vets.ask(["changes.wav"], &files, &mut Reads);
    // As the browser's answer comes, with no other read of the file.
    backend.vets.poll(&files, &mut Reads);
    let clip = block_on(backend.load_sound_file("changes.wav", &files));
    let clip = clip.unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(reads.get(), 1);
    backend.play(&clip, 1.0, false);
    assert_eq!(left(&mut side, 3), [1, 2, 3]);
    // One that came after the last look at it isn't loaded unasked.
    reads.set(0);
    backend.vets.ask(["late.wav"], &files, &mut Reads);
    let late = block_on(backend.load_sound_file("late.wav", &files));
    assert_eq!(late.err().as_deref(), Some(ABSENT));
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
    assert_eq!(engine.away, 0, "the bank's sound came back to be freed");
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
const FLAC: &[u8] = include_bytes!("../../../../assets/tests/fixtures/formats/tone.flac");
const MP3: &[u8] = include_bytes!("../../../../assets/tests/fixtures/formats/tone.mp3");
const MP3_UNTAGGED: &[u8] =
    include_bytes!("../../../../assets/tests/fixtures/formats/tone-untagged.mp3");

/// The samples of the WAV `decode_to_wav` makes of `bytes`, named `name`: the
/// whole file decoded apart from the streams (ticket 2234).
fn decoded_to_wav(name: &str, bytes: &[u8]) -> Vec<i16> {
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
    let remote = &backend.engine().remote;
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
            .remote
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

/// Every command to a voice goes through the kept queue, so that a full queue only
/// delays it (ticket 3371): none is sent to the mixer's queue but by `deliver`, and
/// none it doesn't keep is sent at all.
#[test]
fn every_command_to_a_voice_goes_through_what_keeps_it() {
    let backend = include_str!("../in_house.rs");
    for (call, times) in [
        ("remote.stop(", 1),
        ("remote.pause(", 1),
        ("remote.resume(", 1),
        ("remote.fade_to(", 1),
        ("remote.set_volume(", 0),
        ("remote.set_balance(", 0),
    ] {
        assert_eq!(backend.matches(call).count(), times, "{call}");
    }
}

/// A play would overtake a stop still kept, were the queue to find room between
/// the two: it waits its turn like any later command, refused and said, and goes
/// once what was kept has gone.
#[test]
fn a_play_is_refused_while_a_command_sent_before_it_is_kept() {
    let (mut backend, mut side) = backend();
    let clip = effect(&mut backend, &wav(100));
    let playing = backend.play(&clip, 1.0, true);
    assert_eq!(left(&mut side, 1), [1]);
    fill_queue(&mut backend, playing);
    backend.stop_playing(playing);
    assert_eq!(backend.play(&clip, 1.0, true), None);
    assert_eq!(backend.said, [QUEUE_FULL]);
    let track = stream(wav(4));
    assert_eq!(backend.play(&track, 1.0, false), None, "a track the same");
    assert_eq!(backend.said, [QUEUE_FULL, QUEUE_FULL]);
    left(&mut side, 1);
    let again = backend.play(&clip, 1.0, true);
    assert!(again.is_some(), "the stop went first, then the play");
    assert_eq!(
        left(&mut side, 2),
        [1, 2],
        "the old voice stopped, the new one plays"
    );
}

/// How many places of the bank are free: each reserved, counted and freed again.
fn free_sounds(engine: &mut Engine) -> usize {
    let mut taken = Vec::new();
    while let Ok(sound) = engine.remote.reserve_sound() {
        taken.push(sound);
    }
    for sound in &taken {
        engine.remote.release_sound(*sound);
    }
    taken.len()
}

/// How many stream slots are free, as [`free_sounds`] counts the bank's places.
fn free_streams(engine: &mut Engine) -> usize {
    let mut taken = Vec::new();
    while let Ok(stream) = engine.remote.reserve_stream() {
        taken.push(stream);
    }
    for stream in &taken {
        engine.remote.release_stream(*stream);
    }
    taken.len()
}

/// The mixer seated and every voice busy with a looped sound, then sounds added
/// with no callback until `away` boxes are away, as before a device's first
/// callback or while the output is held (ticket 3372).
fn every_voice_busy_and_boxes_away(backend: &mut InHouse, side: &mut AudioSide, away: usize) {
    let clip = effect(backend, &wav(100));
    assert!(backend.play(&clip, 1.0, true).is_some());
    assert_eq!(left(side, 1), [1], "the mixer is seated");
    for _ in 1..VOICES {
        assert!(backend.play(&clip, 1.0, true).is_some());
    }
    while backend.engine().away < away {
        backend
            .add_sound(&samples(1))
            .unwrap_or_else(|e| panic!("{e}"));
    }
}

#[test]
fn a_tracks_slot_refused_its_take_while_every_box_is_away_comes_back_later() {
    let (mut backend, mut side) = backend();
    every_voice_busy_and_boxes_away(&mut backend, &mut side, JOBS - 1);
    let track = stream(wav(4));
    // Its stream takes the last box; no voice is free, and its take finds no box.
    assert_eq!(backend.play(&track, 1.0, false), None);
    assert_eq!(backend.said, ["no voice is free"]);
    let engine = backend.engine();
    assert_eq!(engine.away, JOBS);
    assert_eq!(engine.emptying.len(), 1, "the take is kept");
    assert_eq!(
        free_streams(engine),
        STREAMS - 1,
        "its slot is held meanwhile"
    );
    // The late callback sends the boxes back; a frame's close gives the take; the
    // next callback runs it, and a call collects it.
    left(&mut side, 1);
    backend.frame(true);
    backend.frame(false);
    assert!(
        backend.engine().emptying.is_empty(),
        "given at the frame's close"
    );
    left(&mut side, 1);
    backend.tidy();
    let engine = backend.engine();
    assert_eq!(engine.away, 0);
    assert_eq!(free_streams(engine), STREAMS, "its slot came back");
    assert_eq!(backend.said, ["no voice is free"], "nothing else said");
}

#[test]
fn a_sound_removed_while_every_box_is_away_leaves_the_bank_later() {
    let (mut backend, mut side) = backend();
    every_voice_busy_and_boxes_away(&mut backend, &mut side, JOBS - 1);
    let gone = backend
        .add_sound(&samples(1))
        .unwrap_or_else(|e| panic!("{e}"));
    let free = free_sounds(backend.engine());
    assert_eq!(backend.engine().away, JOBS);
    backend.remove_sound(gone);
    assert!(backend.said.is_empty(), "nothing said while it waits");
    let engine = backend.engine();
    assert_eq!(engine.emptying.len(), 1, "the removal is kept");
    assert_eq!(free_sounds(engine), free, "its place is held meanwhile");
    // The late callback; a call that gives the removal; a callback that runs it;
    // a call that collects it.
    left(&mut side, 1);
    backend.tidy();
    assert!(
        backend.engine().emptying.is_empty(),
        "given at the next call"
    );
    left(&mut side, 1);
    backend.tidy();
    let engine = backend.engine();
    assert_eq!(engine.away, 0);
    assert_eq!(free_sounds(engine), free + 1, "its place came back");
    assert!(backend.said.is_empty(), "{:?}", backend.said);
}

/// The stream a kept job empties, or the sound.
fn emptied(job: &Job) -> String {
    match job {
        Job::Take(stream, _) => format!("{stream:?}"),
        Job::Unsound(sound, _) => format!("{sound:?}"),
        Job::Start(_) | Job::Sound(..) | Job::Stream(..) => panic!("fills no place"),
    }
}

#[test]
fn the_jobs_that_empty_a_place_are_given_oldest_first_and_stop_at_a_refusal() {
    let (mut engine, mut side) = sides(RATE);
    engine.seat();
    while engine.give(Job::Start(None)).is_ok() {}
    let first = engine
        .remote
        .reserve_stream()
        .unwrap_or_else(|_| panic!("a slot"));
    let second = engine
        .remote
        .reserve_sound()
        .unwrap_or_else(|_| panic!("a place"));
    engine.empty(Job::Take(first, None));
    engine.empty(Job::Unsound(second, None));
    let kept = |engine: &Engine| engine.emptying.iter().map(emptied).collect::<Vec<_>>();
    assert_eq!(kept(&engine), [format!("{first:?}"), format!("{second:?}")]);
    // Every box back, then all but one away again: the oldest goes, the next waits.
    left(&mut side, 1);
    engine.collect();
    while engine.away < JOBS - 1 {
        assert!(engine.give(Job::Start(None)).is_ok());
    }
    engine.give_emptying();
    assert_eq!(kept(&engine), [format!("{second:?}")]);
    // A later one goes after it, never before.
    let third = engine
        .remote
        .reserve_stream()
        .unwrap_or_else(|_| panic!("a slot"));
    engine.empty(Job::Take(third, None));
    assert_eq!(kept(&engine), [format!("{second:?}"), format!("{third:?}")]);
    left(&mut side, 1);
    engine.give_emptying();
    assert!(engine.emptying.is_empty());
    left(&mut side, 1);
    engine.collect();
    assert_eq!(free_streams(&mut engine), STREAMS);
    assert_eq!(free_sounds(&mut engine), SOUNDS);
}

/// Every job that empties a place goes through what keeps it while every box is
/// away (ticket 3372): none is given where a refusal would be dropped or only said.
#[test]
fn every_job_that_empties_a_place_goes_through_what_keeps_it() {
    let backend = include_str!("../in_house.rs");
    for job in ["Job::Take(", "Job::Unsound("] {
        let mut made = 0;
        for line in backend.lines().filter(|line| line.contains(job)) {
            // A match's arm names it; any other line makes one.
            if line.contains("=>") {
                continue;
            }
            assert!(
                line.contains(&format!(".empty({job}")),
                "{job} made outside `Engine::empty`: {line}"
            );
            made += 1;
        }
        assert!(made > 0, "{job} is made somewhere");
    }
}
