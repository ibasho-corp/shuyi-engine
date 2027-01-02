//! The player's sounds that stream: opened at a start, raised when late, let go
//! at a stop.

use shuyi_assets::audio::{CreditRef, SoundCue};
use shuyi_ui::audio::{AudioQueue, SoundBed};

use super::tests::{Fake, Take, block_on, levels};
use super::*;

/// The file of the cue `river`, as the backend is asked for it.
const RIVER: &str = "music/river.ogg";

/// Two looped cues of the same file at half volume: `river` streams, and
/// `kept` is decoded whole.
fn manifest() -> AudioManifest {
    let cue = SoundCue::new(vec!["river.ogg".into()], 50, CreditRef::Own).with_looped(true);
    let mut manifest = AudioManifest::default();
    manifest.sounds.insert("kept".into(), cue.clone());
    let streams = cue.with_streams(true);
    manifest.sounds.insert("river".into(), streams);
    manifest
}

/// A player of [`manifest`] with `backend`, and the queue a game asks.
struct Rig {
    player: Player<Fake>,
    backend: Fake,
    queue: AudioQueue<Take>,
}

impl Rig {
    /// With the file in the music folder there at once, or not yet.
    fn new(there: bool) -> Self {
        let mut backend = Fake {
            rates: true,
            ..Fake::default()
        };
        let player = Player::unloaded(manifest(), "music".into(), "voice".into());
        backend.ready.extend(there.then(|| RIVER.to_owned()));
        Self {
            player,
            backend,
            queue: AudioQueue::default(),
        }
    }

    /// The file has come.
    fn arrive(&mut self) {
        self.backend.ready.push(RIVER.to_owned());
    }

    /// A frame at `now`, in which the queue's requests are played: what the
    /// backend was told.
    fn frame(&mut self, now: f64) -> Vec<String> {
        let requests = self.queue.take();
        self.player.hear(&mut self.backend, &requests, &[], now);
        self.backend.calls()
    }
}

const NOTHING: [&str; 0] = [];

#[test]
fn a_sound_that_streams_is_never_among_the_files_to_load() {
    let mut rig = Rig::new(true);
    rig.player.load_first(["river"]);
    let bytes = |_: &str| None;
    let files = Files::new(&bytes, &|f| f.to_owned(), &|_| false, "music");
    let left = block_on(rig.player.load_waiting(&mut rig.backend, &files, 9));
    assert_eq!(left, 0);
    assert_eq!(rig.backend.ahead, [["river.ogg"]], "the kept one's");
    assert_eq!(
        rig.player.take_warnings(),
        ["sound \"kept\": river.ogg: not in the asset bundle"]
    );
    assert_eq!(rig.frame(0.0), NOTHING, "nor opened before its start");
}

#[test]
fn each_start_opens_the_file_and_each_stop_lets_go_of_it() {
    let mut rig = Rig::new(true);
    for (at, play) in [(0.0, 1), (1.0, 2)] {
        let id = rig.queue.start_sound("river");
        assert_eq!(
            rig.frame(at),
            ["load music/river.ogg", "play music/river.ogg 0.50 looped"],
            "there at once, it is at its volume"
        );
        rig.queue.set_sound_volume(id, 0.5);
        assert_eq!(rig.frame(at), [format!("volume #{play} 0.25")]);
        let quiet = levels(100, 50, 100);
        rig.player.set_gains(&mut rig.backend, quiet.view());
        assert_eq!(rig.frame(at), [format!("volume #{play} 0.12")]);
        rig.player
            .set_gains(&mut rig.backend, levels(100, 100, 100).view());
        rig.frame(at);
        // A fade, then the stop.
        rig.queue.stop_sound(id, 500);
        rig.queue.advance(0.25);
        assert_eq!(rig.frame(at), [format!("volume #{play} 0.12")]);
        rig.queue.advance(0.25);
        assert_eq!(rig.frame(at), [format!("stop #{play}")]);
        assert!(rig.player.handled.is_empty(), "its stream went with it");
    }
}

#[test]
fn a_start_plays_at_the_cues_volume_times_its_own_and_its_gain() {
    let mut rig = Rig::new(true);
    rig.player
        .set_gains(&mut rig.backend, levels(100, 40, 100).view());
    rig.queue.start_sound_at("river", 0.5);
    let play = "play music/river.ogg 0.10 looped";
    assert_eq!(rig.frame(0.0), ["load music/river.ogg", play]);
}

/// The device hands on what its player says of files it can't open, and says
/// nothing before the game has loaded.
#[test]
fn the_device_says_which_sounds_failed() {
    use crate::{Audio as _, AudioFrame, Millis, SoundRequest};
    let mut rig = Rig::new(false);
    rig.backend.broken.push(RIVER.to_owned());
    let id = rig.queue.start_sound("river");
    let requests = [SoundRequest::start(id, "river", 1.0)];
    let full = levels(100, 100, 100);
    let frame = AudioFrame {
        requests: &requests,
        music: &[],
        gains: full.view(),
    };
    let mut device = PlayerDevice::new(rig.backend);
    device.play(&frame, Millis(0));
    assert_eq!(device.take_failed_sounds(), Vec::<String>::new());
    device.set_player(rig.player);
    device.play(&frame, Millis(0));
    assert_eq!(device.take_failed_sounds(), ["river"]);
    assert_eq!(device.take_failed_sounds(), Vec::<String>::new());
}

#[test]
fn a_file_a_second_late_rises_from_silence_over_the_first_fifth_of_a_second() {
    let mut rig = Rig::new(false);
    let id = rig.queue.start_sound("river");
    assert_eq!(rig.frame(0.0), ["load music/river.ogg"]);
    assert_eq!(rig.frame(0.5), NOTHING);
    // What is asked meanwhile holds when it comes.
    rig.queue.set_sound_volume(id, 0.8);
    assert_eq!(rig.frame(0.9), NOTHING);
    rig.arrive();
    assert_eq!(rig.frame(1.0), ["play music/river.ogg 0.00 looped"]);
    assert_eq!(rig.frame(1.05), ["volume #1 0.10"]);
    assert_eq!(rig.frame(1.1), ["volume #1 0.20"]);
    // A change on the way up counts at once, and at the top.
    rig.queue.set_sound_volume(id, 0.4);
    assert_eq!(rig.frame(1.15), ["volume #1 0.10", "volume #1 0.15"]);
    assert_eq!(rig.frame(1.25), ["volume #1 0.20"]);
    assert_eq!(rig.frame(1.3), NOTHING, "the rise is over");
}

#[test]
fn a_rise_counts_only_what_is_heard() {
    let mut rig = Rig::new(false);
    rig.queue.start_sound("river");
    rig.frame(0.0);
    rig.arrive();
    // The output hasn't taken it until 2 s.
    rig.backend.reached = Some(false);
    assert_eq!(rig.frame(1.0), ["play music/river.ogg 0.00 looped"]);
    assert_eq!(rig.frame(1.9), NOTHING);
    rig.backend.reached = Some(true);
    assert_eq!(rig.frame(2.0), NOTHING, "taken somewhere before this frame");
    assert_eq!(rig.frame(2.1), ["volume #1 0.25"]);
    // Neither a menu's pause nor the system's counts.
    rig.queue.pause_sounds();
    rig.frame(2.1);
    assert_eq!(rig.frame(3.0), NOTHING);
    rig.queue.resume_sounds();
    rig.frame(3.0);
    rig.player.suspend(&mut rig.backend);
    // A backend may go on with its frames while it is held.
    rig.frame(5.0);
    rig.player.resume(&mut rig.backend);
    rig.backend.calls();
    assert_eq!(rig.frame(9.0), NOTHING);
    assert_eq!(rig.frame(9.2), ["volume #1 0.50"]);
}

#[test]
fn a_stop_before_the_file_comes_leaves_it_unheard() {
    let mut rig = Rig::new(false);
    let id = rig.queue.start_sound("river");
    rig.frame(0.0);
    rig.queue.stop_sound(id, 0);
    assert_eq!(rig.frame(0.5), NOTHING);
    assert_eq!(rig.player.abandoned.len(), 1, "until it is there to drop");
    rig.arrive();
    assert_eq!(rig.frame(1.0), NOTHING);
    assert!(rig.player.abandoned.is_empty() && rig.player.late.is_empty());
    // And a stop of everything.
    rig.backend.ready.clear();
    rig.queue.start_sound("river");
    rig.frame(2.0);
    rig.player.stop_all(&mut rig.backend);
    rig.arrive();
    assert_eq!(rig.frame(3.0), NOTHING);
    assert_eq!(rig.player.abandoned.len(), 0);
}

#[test]
fn a_file_that_comes_while_its_sound_is_held_starts_when_that_ends() {
    let mut rig = Rig::new(false);
    rig.queue.start_sound("river");
    rig.queue.pause_sounds();
    rig.frame(0.0);
    rig.arrive();
    assert_eq!(rig.frame(1.0), NOTHING, "paused");
    rig.player.suspend(&mut rig.backend);
    rig.queue.resume_sounds();
    assert_eq!(rig.frame(2.0), NOTHING, "suspended");
    // One whose file is there at once waits for the system too.
    rig.queue.start_sound_at("river", 0.5);
    assert_eq!(rig.frame(2.0), ["load music/river.ogg"]);
    rig.player.resume(&mut rig.backend);
    let play = "play music/river.ogg 0.00 looped";
    assert_eq!(rig.frame(3.0), [play, play]);
    assert_eq!(rig.frame(4.0), ["volume #1 0.50", "volume #2 0.25"]);
}

#[test]
fn a_rate_is_the_streams_each_time_it_opens() {
    let mut rig = Rig::new(true);
    rig.player.set_rate(&mut rig.backend, "river", RATE_ONE / 2);
    assert_eq!(rig.frame(0.0), NOTHING);
    for _ in 0..2 {
        rig.queue.start_sound("river");
        let calls = rig.frame(0.0);
        assert_eq!(calls[1], "rate music/river.ogg 32768", "{calls:?}");
    }
}

#[test]
fn a_missing_file_is_warned_of_once_then_silent_and_the_game_is_told() {
    for there_to_tell in [true, false] {
        let mut rig = Rig::new(false);
        let ids = [(); 2].map(|()| rig.queue.start_sound("river"));
        if there_to_tell {
            rig.backend.broken.push(RIVER.to_owned());
        } else {
            rig.frame(0.0);
            rig.backend.broken.push(RIVER.to_owned());
        }
        rig.frame(0.0);
        let why = "sound \"river\": music/river.ogg: no such file";
        assert_eq!(rig.player.take_warnings(), [why]);
        let failed = rig.player.take_failed_sounds();
        assert_eq!(failed, ["river"]);
        assert!(rig.player.late.is_empty());
        // A start by a game that wasn't told opens nothing, and tells it.
        rig.queue.start_sound("river");
        assert_eq!(rig.frame(0.0), NOTHING);
        assert_eq!(rig.player.take_failed_sounds(), ["river"]);
        for cue in &failed {
            rig.queue.sound_failed(cue);
        }
        assert!(ids.iter().all(|&id| !rig.queue.sound_is_live(id)));
        rig.queue.take();
        let never = rig.queue.start_sound("river");
        assert!(!rig.queue.sound_is_live(never));
        assert_eq!(rig.queue.take(), []);
        assert_eq!(rig.player.take_warnings(), Vec::<String>::new());
        assert_eq!(rig.player.take_failed_sounds(), Vec::<String>::new());
    }
}

/// The requests are the same whether the cue streams or not, a bed's too: only
/// what the backend does for them differs.
#[test]
fn a_bed_asks_the_same_of_a_cue_that_streams() {
    let asked = |cue: &str| {
        let (mut bed, mut queue) = (SoundBed::new(), AudioQueue::<Take>::default());
        let mut rig = Rig::new(true);
        let mut all = Vec::new();
        for frame in 0..40_u8 {
            let wanted = (frame < 20).then_some(cue);
            bed.play(&mut queue, "farm", wanted, frame == 12, 0.0625);
            queue.advance(0.0625);
            let requests = queue.take();
            let now = f64::from(frame) / 16.0;
            rig.player.hear(&mut rig.backend, &requests, &[], now);
            all.push(format!("{requests:?}").replace(cue, "bed"));
        }
        assert!(rig.player.handled.is_empty() && rig.player.late.is_empty());
        (all, rig.backend.calls())
    };
    let (streamed, calls) = asked("river");
    assert_eq!(streamed, asked("kept").0);
    let count = |call: &str| calls.iter().filter(|c| c.starts_with(call)).count();
    assert_eq!((count("load"), count("play"), count("stop")), (1, 1, 1));
}
