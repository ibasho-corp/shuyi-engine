//! When a page moves on by itself, in frames whose length a float holds
//! exactly.

use super::*;

/// A frame, in seconds.
const DT: f32 = 0.125;

/// A revealed last page of 20 characters (2 seconds to read), auto on.
fn page<'a>() -> AutoInput<'a> {
    let mut input = AutoInput::new(DT);
    input.on = true;
    input.revealed = true;
    input.last_page = true;
    input.chars = 20;
    input
}

/// The same page, with a voice.
fn voiced(clip: &mut VoiceClip, sounding: bool) -> AutoInput<'_> {
    let mut input = page();
    input.clip = Some(clip);
    input.sounding = sounding;
    input
}

fn auto() -> AutoAdvance {
    AutoAdvance::new(AutoTimes::default())
}

/// The first frame, counted from 1, at which `step` moves on.
fn moves_on_at(mut step: impl FnMut() -> bool) -> Option<usize> {
    (1..=100).find(|_| step())
}

#[test]
fn a_silent_page_moves_on_after_its_reading_time() {
    let mut a = auto();
    assert_eq!(moves_on_at(|| a.step(page())), Some(16));
    // The next page's wait starts from nothing.
    assert_eq!(moves_on_at(|| a.step(page())), Some(16));
}

#[test]
fn a_longer_page_stays_longer() {
    let mut a = auto();
    let step = || {
        let mut input = page();
        input.chars = 40;
        a.step(input)
    };
    assert_eq!(moves_on_at(step), Some(24));
}

#[test]
fn a_voiced_last_page_moves_on_after_its_clip_has_ended() {
    let (mut a, mut clip) = (auto(), VoiceClip::asked());
    // Two frames to load, then four seconds of voice: past the reading time.
    for _ in 0..2 {
        assert!(!a.step(voiced(&mut clip, false)));
    }
    for _ in 0..32 {
        assert!(!a.step(voiced(&mut clip, true)));
    }
    assert_eq!(
        moves_on_at(|| a.step(voiced(&mut clip, false))),
        Some(4),
        "half a second after the clip"
    );
}

#[test]
fn a_voiced_page_before_the_last_moves_on_after_its_reading_time() {
    let (mut a, mut clip) = (auto(), VoiceClip::asked());
    let step = || {
        let mut input = voiced(&mut clip, true);
        input.last_page = false;
        a.step(input)
    };
    assert_eq!(moves_on_at(step), Some(16));
}

#[test]
fn a_clip_that_never_starts_is_given_up_after_the_page_is_revealed() {
    let (mut a, mut clip) = (auto(), VoiceClip::asked());
    // Five seconds of typing, with no sound.
    for _ in 0..40 {
        let mut input = voiced(&mut clip, false);
        input.revealed = false;
        assert!(!a.step(input));
    }
    assert_eq!(
        moves_on_at(|| a.step(voiced(&mut clip, false))),
        Some(8),
        "half a second to start, half a second after"
    );
}

#[test]
fn a_clip_that_starts_late_is_still_heard_out() {
    let (mut a, mut clip) = (auto(), VoiceClip::asked());
    for _ in 0..7 {
        assert!(!a.step(voiced(&mut clip, false)));
    }
    for _ in 0..10 {
        assert!(!a.step(voiced(&mut clip, true)));
    }
    assert_eq!(moves_on_at(|| a.step(voiced(&mut clip, false))), Some(4));
}

#[test]
fn it_never_moves_on_while_something_holds_the_page_and_waits_again_after() {
    let holds: [fn(&mut AutoInput<'_>); 4] = [
        |i| i.on = false,
        |i| i.waiting = true,
        |i| i.pressed = true,
        |i| i.revealed = false,
    ];
    for (n, hold) in holds.into_iter().enumerate() {
        let mut a = auto();
        // Almost there, then held for long.
        for _ in 0..15 {
            assert!(!a.step(page()));
        }
        for _ in 0..40 {
            let mut input = page();
            hold(&mut input);
            assert!(!a.step(input), "hold {n}");
        }
        assert_eq!(moves_on_at(|| a.step(page())), Some(16), "hold {n}");
    }
}

#[test]
fn a_clip_that_ended_while_auto_was_off_is_over_once_it_is_on() {
    let (mut a, mut clip) = (auto(), VoiceClip::asked());
    for sounding in [true, false, false, false, false] {
        let mut input = voiced(&mut clip, sounding);
        input.on = false;
        assert!(!a.step(input));
    }
    assert!(a.step(voiced(&mut clip, false)));
}

#[test]
fn a_games_own_times_are_kept() {
    let mut times = AutoTimes::new();
    times.voice_wait_s = 1.0;
    times.after_voice_s = 0.25;
    times.read_base_s = 0.25;
    times.read_per_char_s = 0.0;
    let mut a = AutoAdvance::new(times);
    assert_eq!(moves_on_at(|| a.step(page())), Some(2));
    let mut clip = VoiceClip::asked();
    assert_eq!(moves_on_at(|| a.step(voiced(&mut clip, false))), Some(10));
}

#[test]
fn a_clip_ends_when_it_stops_sounding_after_it_was_heard() {
    let times = AutoTimes::new();
    let mut clip = VoiceClip::asked();
    assert_eq!(clip.ended_s(false, 0.25, &times), None, "loading");
    assert_eq!(clip.ended_s(true, 0.25, &times), None, "sounding");
    assert_eq!(clip.ended_s(false, 0.125, &times), Some(0.125), "ended");
    assert_eq!(clip.ended_s(false, 0.125, &times), Some(0.25));
    let mut never = VoiceClip::asked();
    assert_eq!(never.ended_s(false, 0.25, &times), None);
    assert_eq!(never.ended_s(false, 0.25, &times), Some(0.0), "given up");
}
