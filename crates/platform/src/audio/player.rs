//! [`Player`]: the rules of playing a frame's audio, shared by every backend
//! (ADR-0063), behind the small [`Backend`] trait a backend
//! writes: the sound and voice requests and the music commands
//! [`App`](crate::App) hands the sound device ([`AudioFrame`]).
//!
//! The player keeps the cues' volumes, picks a variant, plays at most two
//! tracks in a crossfade, their gains moving opposite ways (ADR-0054), and
//! plays the voice clips. [`PlayerDevice`] is the whole of a
//! backend's [`Audio`] over it.
//!
//! Every sound, track and voice clip plays at its own volume times its
//! gain: the frame's [`Gains`] (ADR-0091), one gain
//! per cue, which a change of the player's volumes moves while it plays.
//!
//! A sound started with a handle (`SoundRequest::Start`) is one playback
//! the player keeps by its id, so that one copy stops alone and its volume
//! follows the requests and its cue's gain. So is each copy of a sound cue
//! the cue rules counted (`SoundRequest::Sound`'s `copy`, ADR-0139 §4), kept
//! by its [`CopyId`] until `SoundRequest::StopCopy` stops it alone or its
//! file's length has passed: a copy of unknown length keeps nothing.
//!
//! **Holding a sound** (ADR-0056). A sound paused under a menu
//! (`SoundRequest::PauseSounds`), and everything sounding while the system
//! suspends the game ([`Player::suspend`]: the sounds started with a handle,
//! the voice and the music), is held with [`Backend::pause`]. A backend that
//! can't pause says [`Unsupported`], and the player mutes instead: the sound
//! runs on silently, so a track's clock runs too, and comes back at the
//! volume it would have had. A paused track's clock holds.
//!
//! **A sound file still on its way.** The files of a player that starts
//! [`unloaded`](Player::unloaded), and one the backend says may still come
//! ([`Backend::still_arriving`]), wait, and [`Player::load_waiting`] loads them
//! while the game runs, those asked for first. Meanwhile a sound played once plays nothing, as a late
//! one is worse than none, and one started with a handle is kept: it starts
//! once its file is loaded, unless it was stopped.
//!
//! **A sound that streams** (`SoundCue::streams`, ADR-0328) is never among
//! those files. Each start with a handle opens the cue's file in the music
//! folder, as a track's is opened, and its stop lets go of it, before it is
//! there or after. A file that comes after its start was asked for rises from
//! silence over [`LATE_RISE_S`]. One that can't be opened is warned of once,
//! and [`Player::take_failed_sounds`] says so to the game.
//!
//! It also knows when each track really started ([`Player::music_playing`]):
//! a track asked for only sounds once its file has loaded, and
//! screens that keep time with the music need the real moment.

#[cfg(test)]
mod stream_tests;
pub(crate) mod voice;

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::format;
use core::fmt;
use core::future::Future;

use shuyi_assets::audio::{AudioManifest, Files, LoopRegion, MusicCue, decode_to_wav};
use shuyi_ui::audio::{Gain, Gains, GroupGains, MusicCommand, SharedSamples, SoundGroups, SoundId};

use self::voice::Voices;
use super::{Audio, AudioFrame, CopyId, SoundRequest};
use crate::alloc_prelude::*;
use crate::platform::Millis;

/// A playback rate of 1.0, as [`Backend::set_rate`] takes it: 16.16 fixed
/// point, so a sound plays as recorded.
pub const RATE_ONE: u32 = 1 << 16;

/// How long a sound that streams takes to rise to its volume, in seconds, when
/// its file came after its start was asked for: one that cut in so late would
/// be heard as a mistake. *Tunable.*
pub const LATE_RISE_S: f64 = 0.2;

/// What a [`Backend`]'s provided method says on a backend without the
/// feature: the player then carries on with the feature's fallback.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unsupported;

impl fmt::Display for Unsupported {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("this backend doesn't have this feature")
    }
}

impl core::error::Error for Unsupported {}

/// Where a looped track goes round, as its backend will play it: what
/// [`Backend::set_loop_region`] says. More may come
/// (ADR-0039): a match on it has a `_` arm.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum Looping {
    /// The whole track, from its end back to its start.
    Whole,
    /// From the start up to `end` once, then from `start` to `end` again and
    /// again: seconds into the track, from the frames the backend plays.
    Region {
        /// Where it goes back to.
        start: f64,
        /// Where it comes round, after its last frame.
        end: f64,
    },
    /// The whole track, because the region its file names doesn't read:
    /// why, naming the field at fault.
    Unread(String),
}

/// What playing audio needs from the platform: all a backend writes for the
/// sound of a game (ADR-0063).
///
/// A feature some backends lack is a provided method, whose default does
/// nothing and says [`Unsupported`], so that adding one breaks no backend.
pub trait Backend {
    /// A decoded sound or track.
    type Sound;
    /// A music track or voice clip being loaded.
    type Loading;
    /// One playback of a sound, which stops alone.
    type Playing;

    /// Decodes a sound file's bytes.
    fn load_sound(&mut self, bytes: &[u8]) -> impl Future<Output = Result<Self::Sound, String>>;
    /// Starts loading and decoding the music or voice file at `path`.
    fn load_music(&mut self, path: &str) -> Self::Loading;
    /// The track, once `loading` has finished (called once per frame).
    fn poll_music(&mut self, loading: &mut Self::Loading) -> Option<Result<Self::Sound, String>>;
    /// How long `sound` plays, in seconds, if that is known: it is for an
    /// OGG, FLAC or MP3 file loaded with [`load_music`](Self::load_music).
    fn length(&self, sound: &Self::Sound) -> Option<f64>;
    /// Plays `sound` from the start at `volume` (0–1): this playback.
    fn play(&mut self, sound: &Self::Sound, volume: f32, looped: bool) -> Self::Playing;
    /// Changes the volume of `sound` wherever it plays.
    fn set_volume(&mut self, sound: &Self::Sound, volume: f32);
    /// Stops `sound`.
    fn stop(&mut self, sound: &Self::Sound);
    /// Changes the volume of `playing` alone.
    fn set_playing_volume(&mut self, playing: &Self::Playing, volume: f32);
    /// Stops `playing` alone: other copies of its sound play on.
    fn stop_playing(&mut self, playing: Self::Playing);

    /// Readies the sound file `file` of the manifest. By default it reads
    /// the file with `files` and decodes it with
    /// [`load_sound`](Self::load_sound): a FLAC or MP3 file as the WAV
    /// [`decode_to_wav`] makes of it, which every backend reads, and one
    /// that doesn't decode is an error that never reaches
    /// the backend. A device that loads a sound from its own path says so
    /// here.
    fn load_sound_file(
        &mut self,
        file: &str,
        files: &Files<'_>,
    ) -> impl Future<Output = Result<Self::Sound, String>> {
        let bytes = (files.sound)(file);
        let decoded = bytes
            .as_deref()
            .and_then(|bytes| decode_to_wav(file, bytes));
        async move {
            match (bytes, decoded) {
                (None, _) => Err("not in the asset bundle".to_owned()),
                (Some(bytes), None) => self.load_sound(&bytes).await,
                (Some(_), Some(Ok(wav))) => self.load_sound(&wav).await,
                (Some(_), Some(Err(why))) => Err(why),
            }
        }
    }

    /// A frame's share of readying sound files ahead of their load: `wanted`
    /// is every file the player still waits for, the one it wants most first.
    /// [`Player::load_waiting`] calls it once, before it asks
    /// [`still_arriving`](Self::still_arriving) of each. A backend that
    /// decodes on a thread hands files over here, and one without threads
    /// decodes for a bounded time; either says a file is still arriving until
    /// it is ready. By default nothing is done.
    fn load_ahead(&mut self, _wanted: &[&str], _files: &Files<'_>) {}

    /// Whether the sound file `file` of the manifest, which can't be loaded
    /// now, may be later: a page still receives the game's files, or
    /// [`load_ahead`](Self::load_ahead) hasn't readied it yet. The player asks
    /// it of a file that failed to load, and then before each new try
    /// ([`Player::load_waiting`]): `false` means that loading it now gives the
    /// sound or its error. By default `false`: every file is there from the
    /// start.
    fn still_arriving(&mut self, _file: &str, _files: &Files<'_>) -> bool {
        false
    }

    /// Stops `playing` so that [`resume`](Self::resume) goes on from where
    /// it was. Without it the player mutes the sound, which runs on silently.
    fn pause(&mut self, playing: &Self::Playing) -> Result<(), Unsupported> {
        let _ = playing;
        Err(Unsupported)
    }

    /// Goes on with `playing` from where [`pause`](Self::pause) stopped it.
    fn resume(&mut self, playing: &Self::Playing) -> Result<(), Unsupported> {
        let _ = playing;
        Err(Unsupported)
    }

    /// Sets how fast `sound` plays from its next [`play`](Self::play), in
    /// 16.16 fixed point ([`RATE_ONE`] plays it as recorded). Without it the
    /// sound plays at 1.0.
    fn set_rate(&mut self, sound: &Self::Sound, rate: u32) -> Result<(), Unsupported> {
        let _ = (sound, rate);
        Err(Unsupported)
    }

    /// Readies the music track `sound`'s looped plays, from its next
    /// [`play`](Self::play), to go round a region: `region`,
    /// the cue's, or where that is `None` the region the file itself names
    /// (an Ogg file's `LOOPSTART` and `LOOPLENGTH`), and says which it will
    /// play. The way round is the backend's to make exact, never a seek of
    /// the main thread's at the moment it is heard. Without it a track loops
    /// whole, and a cue that names a region is warned of once.
    fn set_loop_region(
        &mut self,
        sound: &Self::Sound,
        region: Option<LoopRegion>,
    ) -> Result<Looping, Unsupported> {
        let _ = (sound, region);
        Err(Unsupported)
    }

    /// Readies `samples`, samples a game made at run time, as a sound to play
    /// like one loaded from a file. By default it can't, and the cue plays
    /// nothing, with a warning in the log.
    fn add_sound(&mut self, samples: &SharedSamples) -> Result<Self::Sound, String> {
        let _ = samples;
        Err(Unsupported.to_string())
    }

    /// Lets go of `sound`, which [`add_sound`](Self::add_sound) made: it
    /// stops wherever it plays and its memory is freed. By default it is
    /// stopped and dropped.
    fn remove_sound(&mut self, sound: Self::Sound) {
        self.stop(&sound);
    }

    /// The system suspends the game (`on`) or has resumed it: a backend whose output
    /// can stop stops it here, after the player has held what sounds.
    fn hold_output(&mut self, on: bool) {
        let _ = on;
    }

    /// Whether `playing` has reached the output, as far as the backend can tell:
    /// `Some(false)` while it waits for an output that hasn't taken it yet, as one
    /// whose device is waking from a power save calls back seconds late, and
    /// `Some(true)` once the output has it. The player holds the clocks it keeps
    /// from a play (a track's seconds, the end of a voice clip or of a counted copy)
    /// at the play while it hasn't, so that none counts a time nobody heard. By
    /// default `None`: the backend can't say, and each counts from its play.
    fn reached(&mut self, playing: &Self::Playing) -> Option<bool> {
        let _ = playing;
        None
    }

    /// A frame of the player's opens (`open`) or has closed: what the backend is
    /// told in between is one frame's, and a backend whose output runs on a thread
    /// of its own sends it there together, so that what a frame starts starts at
    /// once. By default nothing is done.
    fn frame(&mut self, open: bool) {
        let _ = open;
    }

    /// Says a problem of the player's in the backend's log, by default
    /// nowhere.
    fn warn(&mut self, _line: &str) {}
}

/// The next of `starts`, counting it.
fn next(starts: &mut u64) -> u64 {
    *starts += 1;
    *starts
}

/// Where a play is on its way to the output ([`Backend::reached`]), for the clocks
/// the player keeps from it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Reach {
    /// The backend said the output hasn't taken it: its clock holds at its start,
    /// and what a clock reports of it between frames holds too.
    Waiting,
    /// The output took it, or the backend can't say: its clock runs, and the
    /// backend isn't asked again.
    Taken,
}

impl Reach {
    /// Where `playing`, just played, is: asked at once, so that a clock read before
    /// the next frame already holds.
    pub(crate) fn of<B: Backend>(backend: &mut B, playing: &B::Playing) -> Self {
        if backend.reached(playing) == Some(false) {
            Self::Waiting
        } else {
            Self::Taken
        }
    }

    /// Whether the output hasn't taken it, as the backend last said.
    pub(crate) fn waiting(self) -> bool {
        self == Self::Waiting
    }
}

/// Whether the clock of `playing`, which waited for the output, starts again at this
/// frame ([`Backend::reached`]): while it still waits, and at the frame that first
/// sees it taken, as it was taken somewhere since the frame before, and a clock
/// never counts from before it was heard.
pub(crate) fn unheard<B: Backend>(
    backend: &mut B,
    playing: &B::Playing,
    reach: &mut Reach,
) -> bool {
    if *reach == Reach::Taken {
        return false;
    }
    *reach = Reach::of(backend, playing);
    true
}

/// A copy of a sound cue the cue rules counted, until its length has passed.
struct Kept<P> {
    playing: P,
    /// When it ends, on [`Player::play`]'s clock.
    ends: f64,
    /// How long it plays, in seconds.
    length: f64,
    /// Where it is on its way to the output: until it is taken, its end moves with
    /// the clock.
    reach: Reach,
}

/// A [`Backend`]'s provided feature, each warned of once.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Feature {
    Pause,
    Rate,
    Region,
}

impl Feature {
    /// What the log says of a backend without it.
    const fn warning(self) -> &'static str {
        match self {
            Self::Pause => "this backend can't pause sounds: they are muted instead",
            Self::Rate => "this backend can't change a sound's rate: it plays as recorded",
            Self::Region => {
                "this backend can't loop part of a track: a track with a loop region loops whole"
            }
        }
    }
}

/// Readies `sound`, the track of music cue `cue` (`def`), to go round its
/// region, and says where it goes round in seconds, for the clock: `None`
/// for the whole track, as on a backend that can't (warned of once, if the
/// cue names a region) and for a file whose region doesn't read (warned of
/// each time it loads, naming the file).
fn loop_region<B: Backend>(
    backend: &mut B,
    sound: &B::Sound,
    (cue, def): (&str, &MusicCue),
    music_dir: &str,
    provided: &mut Provided,
    warnings: &mut Vec<String>,
) -> Option<(f64, f64)> {
    let asked = def.loop_region();
    match backend.set_loop_region(sound, asked) {
        Ok(Looping::Region { start, end }) => {
            // The clock's length is the cue's: a file's region a hair past it
            // ends there for the clock, and the sound is as the file says.
            let end = end.min(f64::from(def.length_ms) / 1000.0);
            (start < end).then_some((start, end))
        }
        Ok(Looping::Unread(why)) => {
            let file = &def.file;
            warnings.push(format!(
                "music \"{cue}\": {music_dir}/{file}: {why}; it loops whole"
            ));
            None
        }
        Ok(_) => None,
        Err(unsupported) => {
            if asked.is_some() {
                provided.call(Feature::Region, Err(unsupported), warnings);
            }
            None
        }
    }
}

/// Where a track is `elapsed` seconds after it started, going round
/// `region` (`start`, `end`) if it has one: up to its end it is `elapsed`,
/// and from there back by the region's length as often as it fits.
fn through(region: Option<(f64, f64)>, elapsed: f64) -> f64 {
    match region {
        Some((start, end)) if elapsed >= end => start + (elapsed - start) % (end - start),
        _ => elapsed,
    }
}

/// What the player knows of the backend's provided methods.
#[derive(Debug, Default)]
pub(crate) struct Provided {
    /// The features already warned of.
    warned: BTreeSet<Feature>,
    /// Whether the backend can't pause: a held sound is muted.
    mutes: bool,
}

impl Provided {
    /// Whether `result`, of a call to a provided method for `feature`, is
    /// done: the first [`Unsupported`] of each feature is a warning.
    fn call(
        &mut self,
        feature: Feature,
        result: Result<(), Unsupported>,
        warnings: &mut Vec<String>,
    ) -> bool {
        if result.is_ok() {
            return true;
        }
        if self.warned.insert(feature) {
            warnings.push(feature.warning().to_owned());
        }
        self.mutes |= feature == Feature::Pause;
        false
    }

    /// Pauses `playing`, or resumes it if not `on`: whether the backend did.
    pub(crate) fn hold<B: Backend>(
        &mut self,
        backend: &mut B,
        playing: &B::Playing,
        on: bool,
        warnings: &mut Vec<String>,
    ) -> bool {
        if self.mutes {
            return false;
        }
        let result = if on {
            backend.pause(playing)
        } else {
            backend.resume(playing)
        };
        self.call(Feature::Pause, result, warnings)
    }
}

/// A sound cue's file.
enum Slot<S> {
    /// Loaded.
    Ready(S),
    /// It failed, and was warned of then.
    Failed,
    /// It isn't loaded yet: nobody tried, or it may still arrive
    /// ([`Backend::still_arriving`]).
    Waiting,
}

impl<S> Slot<S> {
    /// The sound, once loaded.
    const fn ready(&self) -> Option<&S> {
        match self {
            Self::Ready(sound) => Some(sound),
            Self::Failed | Self::Waiting => None,
        }
    }
}

/// The files still to load, in the order they are loaded.
#[derive(Default)]
struct Queue {
    /// Each one's cue, and its place in the cue's files.
    files: Vec<(String, usize)>,
    /// How many at the front a screen asked for, in the order it did.
    asked: usize,
}

impl Queue {
    /// Moves file `variant` of `cue`, which a screen asked for, before all that
    /// nobody did.
    fn ask(&mut self, cue: &str, variant: usize) {
        let unasked = self.files.iter().skip(self.asked);
        if let Some(at) = unasked
            .enumerate()
            .find_map(|(at, (c, v))| (c == cue && *v == variant).then_some(at))
        {
            self.files[self.asked..=self.asked + at].rotate_right(1);
            self.asked += 1;
        }
    }
}

/// A sound started with a handle whose file is still on its way.
struct Late<B: Backend> {
    cue: String,
    picked: Picked,
    /// Whether `PauseSounds` paused it, until `ResumeSounds`.
    paused: bool,
    from: Origin<B>,
}

/// Where the file of a [`Late`] sound comes from.
enum Origin<B: Backend> {
    /// The cue's slot, once it is filled.
    Bank,
    /// The music folder, for this start alone: it is being opened.
    Opening(B::Loading),
    /// The music folder: it is open, and may not start yet.
    Open(B::Sound),
}

/// How far a sound whose file came late has risen ([`LATE_RISE_S`]).
struct Rise {
    /// The seconds of it heard.
    heard: f64,
    /// The clock they were last counted at: `None` after the system held the
    /// game, whose time away doesn't count.
    at: Option<f64>,
    /// Where the play is on its way to the output: none is heard until it is
    /// taken.
    reach: Reach,
}

impl Rise {
    /// Its share of the volume, 0–1.
    fn gain(&self) -> f32 {
        // Between 0 and 1.
        #[allow(clippy::cast_possible_truncation)]
        let gain = (self.heard / LATE_RISE_S).clamp(0.0, 1.0) as f32;
        gain
    }
}

/// The audio player: owns the decoded sounds and the music tracks.
pub struct Player<B: Backend> {
    manifest: AudioManifest,
    /// Every sound cue's decoded files, one slot per file of its `files`: none
    /// for a cue that streams.
    sounds: BTreeMap<String, Vec<Slot<B::Sound>>>,
    /// The files whose slot waits.
    queue: Queue,
    /// The sounds started with a handle whose file is still on its way.
    late: BTreeMap<SoundId, Late<B>>,
    /// The cues that stream whose file couldn't be opened: warned of once,
    /// and not tried again.
    unopened: BTreeSet<String>,
    /// Those of `unopened` the game wasn't told of yet.
    failed: Vec<String>,
    /// The rate asked for a cue while one of its files was on its way, or
    /// that streams.
    late_rates: BTreeMap<String, u32>,
    /// The sounds the game added at run time, by cue.
    added: BTreeMap<String, B::Sound>,
    /// Music tracks loading or loaded, by cue.
    tracks: BTreeMap<String, Track<B>>,
    /// Loads stopped before they finished: polled until they do, then
    /// dropped, so a finished decode doesn't stay in memory.
    abandoned: Vec<B::Loading>,
    /// Where music files are, e.g. `music` or `C:/Games/some-game/music`.
    music_dir: String,
    /// The voice clips.
    voices: Voices<B>,
    /// Problems to log (missing files, decode errors).
    warnings: Vec<String>,
    /// The last frame's gains (ADR-0091), kept while suspended: every
    /// sound, track and voice clip plays at its own volume times its gain.
    gains: KeptGains,
    /// The sounds started with a handle and not stopped.
    handled: BTreeMap<SoundId, Handled<B>>,
    /// The copies of sound cues the cue rules counted, until they are
    /// stopped or their length has passed: each one's playback and when it
    /// ends, on [`play`](Self::play)'s clock.
    copies: BTreeMap<CopyId, Kept<B::Playing>>,
    /// Whether the system suspended the game: everything is held.
    suspended: bool,
    /// What the backend's provided methods have said.
    provided: Provided,
    /// The clock at the last [`play`](Self::play).
    now: Option<f64>,
    /// How many tracks were ever started: the latest start's order.
    starts: u64,
}

/// A sound started with a handle: its playback and what its volume is
/// made of.
struct Handled<B: Backend> {
    playing: B::Playing,
    /// Its sound cue.
    cue: String,
    /// The cue's own volume, 0–1.
    cue_volume: f32,
    /// The volume its requests gave, 0–1.
    volume: f32,
    /// Its cue's gain, as the last frame gave it.
    gain: Gain,
    /// Whether `PauseSounds` paused it, until `ResumeSounds`.
    paused: bool,
    /// The stream it plays, which is this start's alone: `None` for a sound
    /// of the bank.
    _stream: Option<B::Sound>,
    /// Its rise from silence, if its file came late, until it is over.
    rise: Option<Rise>,
}

impl<B: Backend> Handled<B> {
    /// What it plays at: nothing while the game is `suspended`, or while it
    /// is paused on a backend that `mutes`.
    fn level(&self, suspended: bool, mutes: bool) -> f32 {
        if suspended || (self.paused && mutes) {
            0.0
        } else {
            let rise = self.rise.as_ref().map_or(1.0, Rise::gain);
            self.cue_volume * self.volume * factor(self.gain) * rise
        }
    }
}

/// The gains a frame gave, kept from one frame to the next: full until the
/// first.
struct KeptGains {
    groups: SoundGroups,
    gains: GroupGains,
    muted: bool,
}

impl KeptGains {
    /// Every group at full gain.
    fn full() -> Self {
        let groups = SoundGroups::default();
        let gains = GroupGains::full(&groups);
        Self {
            groups,
            gains,
            muted: false,
        }
    }

    /// The gains kept.
    fn view(&self) -> Gains<'_> {
        let view = Gains::new(&self.groups, &self.gains);
        if self.muted { view.muted() } else { view }
    }

    /// Keeps `gains` in place of the gains kept.
    fn keep(&mut self, gains: Gains<'_>) {
        if self.groups != *gains.sound_groups() {
            self.groups.clone_from(gains.sound_groups());
        }
        self.gains.clone_from(gains.group_gains());
        self.muted = gains.is_muted();
    }
}

/// `gain` as the 0–1 volume a [`Backend`] takes: where a gain becomes a
/// float.
fn factor(gain: Gain) -> f32 {
    f32::from(gain.get()) / f32::from(Gain::UNIT)
}

struct Track<B: Backend> {
    state: TrackState<B>,
    /// Asked to play (it starts as soon as it's loaded).
    playing: bool,
    /// Its playback, once the backend was told to play it.
    playback: Option<B::Playing>,
    /// When the backend was told to play it, in the seconds of the clock
    /// given to [`Player::play`]; `None` until then.
    started_at: Option<f64>,
    /// Where its playback is on its way to the output: until it is taken, its start
    /// moves with the clock ([`Backend::reached`]).
    reach: Reach,
    /// Which start it was, of all the player's: of two tracks, the later started
    /// sounds, whatever their clocks say while they wait for the output.
    order: u64,
    /// When the backend paused it, until the frame after its resume: its
    /// clock holds.
    held_at: Option<f64>,
    /// Fade gain, 0–1.
    gain: f32,
    /// The cue's own volume, 0–1.
    volume: f32,
    /// Its cue's gain, as the last frame gave it.
    group_gain: Gain,
    looped: bool,
    /// Where it goes round, in seconds, as the backend said once it loaded:
    /// `None` for the whole track.
    region: Option<(f64, f64)>,
}

impl<B: Backend> Track<B> {
    /// What it plays at: its volume times its fade gain and its cue's
    /// gain, and nothing while the game is `suspended`.
    fn level(&self, suspended: bool) -> f32 {
        if suspended {
            0.0
        } else {
            self.volume * self.gain * factor(self.group_gain)
        }
    }
}

enum TrackState<B: Backend> {
    Loading(B::Loading),
    Ready(B::Sound),
    Failed,
}

impl<B: Backend> Player<B> {
    /// Readies every sound in `manifest` but those that stream (reading its files through `files`,
    /// the game's own sounds). A sound that fails is left out with a warning,
    /// but for one whose file may still arrive, which waits for
    /// [`load_waiting`](Self::load_waiting).
    /// Music tracks are looked for in `music_dir` and voice clips in
    /// `voice_dir`. Which file of a cue plays, and at what volume, is the
    /// request's ([`SoundRequest::Sound`]): the cue rules picked them.
    pub async fn load(
        backend: &mut B,
        manifest: AudioManifest,
        files: &Files<'_>,
        music_dir: String,
        voice_dir: String,
    ) -> Self {
        let mut player = Self::unloaded(manifest, music_dir, voice_dir);
        for (cue, variant) in core::mem::take(&mut player.queue.files) {
            let file = &player.manifest.sounds[&cue].files[variant];
            let slot = match backend.load_sound_file(file, files).await {
                Ok(sound) => Slot::Ready(sound),
                Err(_) if backend.still_arriving(file, files) => {
                    player.queue.files.push((cue, variant));
                    continue;
                }
                Err(e) => {
                    let warning = failed_sound(&cue, file, files, &e);
                    player.warnings.push(warning);
                    Slot::Failed
                }
            };
            player.fill(&cue, variant, slot);
        }
        player
    }

    /// A player of `manifest` with none of its sounds loaded, for a backend
    /// that loads them while the game runs, with
    /// [`load_waiting`](Self::load_waiting) once a frame: until its file is
    /// loaded, a sound played once plays nothing, then or later, and one
    /// started with a handle starts when it is. The files load in this order:
    /// those a screen has asked for, those of [`load_first`](Self::load_first),
    /// then the manifest's. A cue that streams isn't among them. The folders are [`load`](Self::load)'s.
    pub fn unloaded(manifest: AudioManifest, music_dir: String, voice_dir: String) -> Self {
        let sounds = manifest.sounds.iter();
        let waiting = sounds.clone().map(|(cue, sound)| {
            let banked = sound.files.iter().filter(|_| !sound.streams);
            (cue.clone(), banked.map(|_| Slot::Waiting).collect())
        });
        let files = sounds
            .filter(|(_, sound)| !sound.streams)
            .flat_map(|(cue, sound)| (0..sound.files.len()).map(|variant| (cue.clone(), variant)))
            .collect();
        Self {
            sounds: waiting.collect(),
            queue: Queue { files, asked: 0 },
            manifest,
            late: BTreeMap::new(),
            unopened: BTreeSet::new(),
            failed: Vec::new(),
            late_rates: BTreeMap::new(),
            added: BTreeMap::new(),
            tracks: BTreeMap::new(),
            abandoned: Vec::new(),
            music_dir,
            voices: Voices::new(voice_dir),
            warnings: Vec::new(),
            gains: KeptGains::full(),
            handled: BTreeMap::new(),
            copies: BTreeMap::new(),
            suspended: false,
            provided: Provided::default(),
            now: None,
            starts: 0,
        }
    }

    /// Loads the files of `cues` before the rest of the manifest's, in that
    /// order: the menus' own sounds, say. A cue the manifest hasn't is passed
    /// over, and what a screen has asked for still comes first.
    pub fn load_first<'a>(&mut self, cues: impl IntoIterator<Item = &'a str>) {
        let mut rest = self.queue.files.split_off(self.queue.asked);
        for cue in cues {
            let (first, others) = rest.into_iter().partition(|(c, _)| c == cue);
            self.queue.files.extend::<Vec<_>>(first);
            rest = others;
        }
        self.queue.files.append(&mut rest);
    }

    /// Loads the sound files that still wait and that the backend has ready
    /// (they are no longer [`still_arriving`](Backend::still_arriving)), at
    /// most `most` of them, once the backend has done a frame's share of
    /// readying them ([`Backend::load_ahead`]): how many still wait. A
    /// file that fails now is left out with a warning, as at the
    /// [`load`](Self::load). A sound started with a handle meanwhile starts at
    /// the next [`play`](Self::play). With `most` 0 it only counts.
    pub async fn load_waiting(&mut self, backend: &mut B, files: &Files<'_>, most: usize) -> usize {
        if most == 0 || self.queue.files.is_empty() {
            return self.queue.files.len();
        }
        let Queue {
            files: queued,
            asked,
        } = core::mem::take(&mut self.queue);
        let name = |(cue, variant): &(String, usize)| &*self.manifest.sounds[cue].files[*variant];
        let wanted: Vec<&str> = queued.iter().map(name).collect();
        backend.load_ahead(&wanted, files);
        let mut tried = 0;
        for (at, (cue, variant)) in queued.into_iter().enumerate() {
            let file = &self.manifest.sounds[&cue].files[variant];
            if tried == most || backend.still_arriving(file, files) {
                self.queue.files.push((cue, variant));
                self.queue.asked += usize::from(at < asked);
                continue;
            }
            tried += 1;
            let slot = match backend.load_sound_file(file, files).await {
                Ok(sound) => {
                    if let Some(rate) = self.late_rates.get(&cue) {
                        let result = backend.set_rate(&sound, *rate);
                        self.provided
                            .call(Feature::Rate, result, &mut self.warnings);
                    }
                    Slot::Ready(sound)
                }
                Err(e) => {
                    self.warnings.push(failed_sound(&cue, file, files, &e));
                    Slot::Failed
                }
            };
            self.fill(&cue, variant, slot);
        }
        self.queue.files.len()
    }

    /// Puts `slot` in the place of file `variant` of sound `cue`.
    fn fill(&mut self, cue: &str, variant: usize, slot: Slot<B::Sound>) {
        let slots = self.sounds.get_mut(cue);
        if let Some(place) = slots.and_then(|slots| slots.get_mut(variant)) {
            *place = slot;
        }
    }

    /// Plays at `gains` from now on (the frame's, ADR-0091): every sound
    /// and track at its own volume times its cue's gain, and the voice at
    /// the voice's. A change reaches what plays already: each track and
    /// sound started with a handle whose gain changed, and the voice.
    pub fn set_gains(&mut self, backend: &mut B, gains: Gains<'_>) {
        if self.gains.view() == gains {
            return;
        }
        self.gains.keep(gains);
        let view = self.gains.view();
        let (suspended, mutes) = (self.suspended, self.provided.mutes);
        for handled in self.handled.values_mut() {
            let gain = view.sound(&handled.cue);
            if gain != handled.gain {
                handled.gain = gain;
                let level = handled.level(suspended, mutes);
                backend.set_playing_volume(&handled.playing, level);
            }
        }
        for (cue, track) in &mut self.tracks {
            let gain = view.music(cue);
            if gain != track.group_gain {
                track.group_gain = gain;
                if let (true, TrackState::Ready(sound)) = (track.playing, &track.state) {
                    backend.set_volume(sound, track.level(suspended));
                }
            }
        }
        if !suspended {
            self.voices.set_volume(backend, factor(view.voice()));
        }
    }

    /// Sets every track playing to its level.
    fn set_track_volumes(&self, backend: &mut B) {
        for track in self.tracks.values() {
            if let (true, TrackState::Ready(sound)) = (track.playing, &track.state) {
                backend.set_volume(sound, track.level(self.suspended));
            }
        }
    }

    /// The level of `handled`, as things are.
    fn level_of(&self, handled: &Handled<B>) -> f32 {
        handled.level(self.suspended, self.provided.mutes)
    }

    /// Sets every sound started with a handle to its level.
    fn set_handled_volumes(&self, backend: &mut B) {
        for handled in self.handled.values() {
            backend.set_playing_volume(&handled.playing, self.level_of(handled));
        }
    }

    /// Pauses everything sounding, or resumes it if not `on`, while the
    /// system holds the game: the sounds started with a handle (those a
    /// `PauseSounds` holds stay as they are), the tracks and the voice.
    fn hold_all(&mut self, backend: &mut B, on: bool) {
        let (provided, warnings) = (&mut self.provided, &mut self.warnings);
        for handled in self.handled.values().filter(|handled| !handled.paused) {
            provided.hold(backend, &handled.playing, on, warnings);
        }
        for track in self.tracks.values_mut() {
            if let (true, Some(playback)) = (track.playing, &track.playback)
                && provided.hold(backend, playback, on, warnings)
                && on
            {
                track.held_at = self.now;
            }
        }
        self.voices.hold(backend, on, self.now, provided, warnings);
    }

    /// Holds everything sounding while the system suspends the game: the
    /// sounds started with a handle, the voice and the music. It pauses them,
    /// or mutes them on a backend that can't. Sounds played once finish. A
    /// second call does nothing.
    pub fn suspend(&mut self, backend: &mut B) {
        if self.suspended {
            return;
        }
        self.suspended = true;
        for rise in self.handled.values_mut().filter_map(|h| h.rise.as_mut()) {
            rise.at = None;
        }
        self.hold_all(backend, true);
        if self.provided.mutes {
            self.set_handled_volumes(backend);
            self.set_track_volumes(backend);
            self.voices.set_volume(backend, 0.0);
        }
    }

    /// Brings back what [`suspend`](Self::suspend) held, at the volumes
    /// asked for meanwhile; a sound paused under a menu stays held. A call
    /// while not suspended does nothing.
    pub fn resume(&mut self, backend: &mut B) {
        if !self.suspended {
            return;
        }
        self.suspended = false;
        self.hold_all(backend, false);
        self.set_handled_volumes(backend);
        self.set_track_volumes(backend);
        let voice = factor(self.gains.view().voice());
        self.voices.set_volume(backend, voice);
    }

    /// Plays one frame's sound and voice `requests`, applies the `music`
    /// commands and checks on tracks and clips still loading. `now` is the
    /// time in seconds on a clock that keeps running while the game isn't
    /// drawn: a track that starts in this call started at `now`.
    pub fn play(
        &mut self,
        backend: &mut B,
        requests: &[SoundRequest],
        music: &[MusicCommand],
        now: f64,
    ) {
        self.now = Some(now);
        if !self.suspended {
            self.release_clocks(now);
        }
        // Before anything ends by its clock: what wasn't heard by now hasn't begun.
        self.hold_unheard(backend, now);
        // A copy whose length has passed gives its playback back.
        self.copies
            .retain(|_, kept| kept.ends > now || kept.reach.waiting());
        backend.frame(true);
        for request in requests {
            self.sound(backend, request);
            self.voices
                .request(backend, request, now, &mut self.abandoned);
        }
        self.start_late(backend);
        self.raise(backend, now);
        for command in music {
            self.music(backend, command, now);
        }
        self.poll(backend, now);
        backend.frame(false);
    }

    /// Holds at `now` the clocks of what hasn't reached the output yet:
    /// a track's start, and the end of a counted copy or a voice clip. An output whose
    /// device wakes late plays them that late, from their first frame.
    fn hold_unheard(&mut self, backend: &mut B, now: f64) {
        if self.suspended {
            return;
        }
        for track in self.tracks.values_mut() {
            if let (Some(playback), None) = (&track.playback, track.held_at)
                && track.started_at.is_some()
                && unheard(backend, playback, &mut track.reach)
            {
                track.started_at = Some(now);
            }
        }
        for kept in self.copies.values_mut() {
            if unheard(backend, &kept.playing, &mut kept.reach) {
                kept.ends = now + kept.length;
            }
        }
        self.voices.hold_unheard(backend, now);
    }

    /// After a resume, moves the clocks that held on by the time away.
    fn release_clocks(&mut self, now: f64) {
        for track in self.tracks.values_mut() {
            if let (Some(at), Some(started_at)) = (track.held_at.take(), &mut track.started_at) {
                *started_at += (now - at).max(0.0);
            }
        }
        self.voices.release_clock(now);
    }

    /// The music sounding at `now` (on [`play`](Self::play)'s clock): its
    /// cue and the seconds since it started. `None` in silence, which
    /// includes a track still loading or whose file failed. Of two tracks
    /// (a crossfade) it is the newest that sounds: the old one until the
    /// new one has loaded. A track played once is still reported after it has ended
    /// (not every device says when it does; `ui` knows its length). A paused
    /// track's seconds hold; a muted one's run on. A track that goes round a
    /// region is where it really is: past the region's end, back by its
    /// length as often as it has gone round, and a track the
    /// backend loops whole counts on whatever its cue says.
    pub fn music_playing(&self, now: f64) -> Option<(&str, f64)> {
        self.tracks
            .iter()
            .filter_map(|(cue, track)| Some((cue.as_str(), track.started_at?, track)))
            .max_by_key(|(_, _, track)| track.order)
            .map(|(cue, started_at, track)| {
                // Not heard yet: nothing of it has played, between frames too.
                let elapsed = if track.reach.waiting() {
                    0.0
                } else {
                    (track.held_at.unwrap_or(now) - started_at).max(0.0)
                };
                (cue, through(track.region, elapsed))
            })
    }

    /// The file of the voice clip sounding at `now` (on
    /// [`play`](Self::play)'s clock), or asked for and still loading and
    /// not yet late (0.3 s after it was asked for). `None` once it has ended, or was
    /// stopped, failed or given up on. A paused clip still sounds; a clip
    /// whose length the backend doesn't know sounds until it is stopped.
    pub fn voice_playing(&self, now: f64) -> Option<&str> {
        self.voices.sounding(now)
    }

    /// Applies one sound request (the voice's are [`Voices`]').
    fn sound(&mut self, backend: &mut B, request: &SoundRequest) {
        match request {
            SoundRequest::Sound {
                cue,
                volume,
                variant,
                cue_volume,
                copy,
            } => {
                // A looped cue played this way (a bug the debug build
                // catches) plays once: nothing could stop it.
                let picked = Picked::new(*variant, *cue_volume, *volume);
                if let Some((playing, _)) = self.play_sound(backend, cue, picked, false) {
                    self.keep_copy(backend, *copy, (cue, *variant), playing);
                }
            }
            SoundRequest::StopCopy { copy } => {
                if let Some(kept) = self.copies.remove(copy) {
                    backend.stop_playing(kept.playing);
                }
            }
            SoundRequest::Start {
                id,
                cue,
                volume,
                variant,
                cue_volume,
            } => {
                let picked = Picked::new(*variant, *cue_volume, *volume);
                self.start_sound(backend, *id, cue, picked);
            }
            SoundRequest::Stop { id } => {
                self.drop_late(*id);
                if let Some(handled) = self.handled.remove(id) {
                    backend.stop_playing(handled.playing);
                }
            }
            SoundRequest::Volume { id, volume } => {
                if let Some(late) = self.late.get_mut(id) {
                    late.picked.volume = *volume;
                }
                if let Some(handled) = self.handled.get_mut(id) {
                    handled.volume = *volume;
                    let level = handled.level(self.suspended, self.provided.mutes);
                    backend.set_playing_volume(&handled.playing, level);
                }
            }
            SoundRequest::PauseSounds => self.pause_handled(backend, true),
            SoundRequest::ResumeSounds => self.pause_handled(backend, false),
            SoundRequest::Add { cue, samples, .. } => self.add_sound(backend, cue, samples),
            SoundRequest::Remove { cue } => {
                if let Some(sound) = self.added.remove(cue) {
                    backend.remove_sound(sound);
                }
            }
            _ => {}
        }
    }

    /// Keeps `playing`, file `variant` of `cue`, as the copy `copy` until
    /// its length has passed: nothing for a copy no rules counted or whose
    /// length is unknown.
    fn keep_copy(
        &mut self,
        backend: &mut B,
        copy: CopyId,
        (cue, variant): (&str, usize),
        playing: B::Playing,
    ) {
        let length = self
            .manifest
            .sounds
            .get(cue)
            .and_then(|def| def.length_ms(variant));
        if let (false, Some(length)) = (copy == CopyId::NONE, length.filter(|&ms| ms > 0)) {
            let length = f64::from(length) / 1000.0;
            let kept = Kept {
                reach: Reach::of(backend, &playing),
                playing,
                ends: self.now.unwrap_or(0.0) + length,
                length,
            };
            self.copies.insert(copy, kept);
        }
    }

    /// Makes `samples` the sound cue `cue`, in place of one added before.
    fn add_sound(&mut self, backend: &mut B, cue: &str, samples: &SharedSamples) {
        if let Some(old) = self.added.remove(cue) {
            backend.remove_sound(old);
        }
        match backend.add_sound(samples) {
            Ok(sound) => {
                self.added.insert(cue.to_owned(), sound);
            }
            Err(e) => self
                .warnings
                .push(format!("sound \"{cue}\": can't be added: {e}")),
        }
    }

    /// Plays the file of sound `cue` that `picked` names, at its volumes
    /// and the cue's gain, looped or not: the playback and the cue's own
    /// volume (0–1), unless the cue is unknown or that file isn't loaded.
    fn play_sound(
        &mut self,
        backend: &mut B,
        cue: &str,
        picked: Picked,
        looped: bool,
    ) -> Option<(B::Playing, f32)> {
        let manifest = self.manifest.sounds.get(cue);
        let (sound, own) = match (manifest, self.sounds.get(cue), self.added.get(cue)) {
            (Some(_), Some(files), _) => (
                files.get(picked.variant).and_then(Slot::ready),
                percent(picked.cue_volume),
            ),
            // A sound added plays at its own volume, full.
            (None, _, Some(added)) => (Some(added), 1.0),
            _ => {
                self.warnings.push(format!("unknown sound cue \"{cue}\""));
                return None;
            }
        };
        // A file that failed to load (warned then) plays nothing, and so does
        // one still on its way: a sound played late is worse than none. That
        // one loads before those nobody asked for.
        let Some(sound) = sound else {
            self.queue.ask(cue, picked.variant);
            return None;
        };
        let volume = own * picked.volume * factor(self.gains.view().sound(cue));
        Some((backend.play(sound, volume, looped), own))
    }

    /// Pauses every sound started with a handle, or resumes the ones paused.
    /// While suspended they are held already, and stay so until the resume.
    fn pause_handled(&mut self, backend: &mut B, paused: bool) {
        for late in self.late.values_mut() {
            late.paused = paused;
        }
        let suspended = self.suspended;
        let (provided, warnings) = (&mut self.provided, &mut self.warnings);
        for handled in self.handled.values_mut() {
            if handled.paused != paused {
                handled.paused = paused;
                if !suspended {
                    provided.hold(backend, &handled.playing, paused, warnings);
                }
                if provided.mutes {
                    let level = handled.level(suspended, true);
                    backend.set_playing_volume(&handled.playing, level);
                }
            }
        }
    }

    /// Whether file `variant` of sound `cue` is still on its way.
    fn is_waiting(&self, cue: &str, variant: usize) -> bool {
        let slot = self.sounds.get(cue).and_then(|slots| slots.get(variant));
        matches!(slot, Some(Slot::Waiting))
    }

    /// Starts the sounds asked for with a handle whose file has loaded since,
    /// and lets go of those whose file failed: none paused, and none while
    /// the system holds the game, which start when that ends.
    fn start_late(&mut self, backend: &mut B) {
        for (id, mut late) in core::mem::take(&mut self.late) {
            if let Origin::Opening(loading) = &mut late.from {
                match backend.poll_music(loading) {
                    None => {}
                    Some(Ok(stream)) => late.from = Origin::Open(stream),
                    Some(Err(why)) => {
                        self.fail_stream(&late.cue, &why);
                        continue;
                    }
                }
            }
            let held = self.suspended || late.paused;
            match late.from {
                Origin::Open(stream) if !held => {
                    self.start_stream(backend, id, (&late.cue, late.picked), stream, true);
                }
                Origin::Bank if !held && !self.is_waiting(&late.cue, late.picked.variant) => {
                    self.start_sound(backend, id, &late.cue, late.picked);
                }
                from => {
                    self.late.insert(id, Late { from, ..late });
                }
            }
        }
    }

    /// Lets go of the sound started as `id`, if its file is still on its way: a
    /// file being opened is dropped once it is there.
    fn drop_late(&mut self, id: SoundId) {
        if let Some(late) = self.late.remove(&id)
            && let Origin::Opening(loading) = late.from
        {
            self.abandoned.push(loading);
        }
    }

    /// Opens the file of sound `cue`, which streams, for the start `id`, and
    /// starts it if it is there at once. A cue whose file couldn't be opened
    /// before plays nothing, and the game is told again: one that asks for it
    /// hasn't heard.
    fn open_stream(&mut self, backend: &mut B, id: SoundId, cue: &str, picked: Picked) {
        self.drop_late(id);
        let file = self.manifest.sounds.get(cue).and_then(|d| d.files.first());
        let Some(file) = file else {
            return;
        };
        if self.unopened.contains(cue) {
            if !self.failed.iter().any(|told| told == cue) {
                self.failed.push(cue.to_owned());
            }
            return;
        }
        let mut loading = backend.load_music(&format!("{}/{file}", self.music_dir));
        let from = match backend.poll_music(&mut loading) {
            None => Origin::Opening(loading),
            Some(Ok(stream)) if !self.suspended => {
                self.start_stream(backend, id, (cue, picked), stream, false);
                return;
            }
            Some(Ok(stream)) => Origin::Open(stream),
            Some(Err(why)) => {
                self.fail_stream(cue, &why);
                return;
            }
        };
        let late = Late {
            cue: cue.to_owned(),
            picked,
            paused: false,
            from,
        };
        self.late.insert(id, late);
    }

    /// Notes that the file of sound `cue`, which streams, can't be opened for
    /// `why`: once, whatever was started meanwhile.
    fn fail_stream(&mut self, cue: &str, why: &str) {
        if self.unopened.insert(cue.to_owned()) {
            let file = self.manifest.sounds.get(cue).and_then(|d| d.files.first());
            let (dir, file) = (&self.music_dir, file.map_or("?", String::as_str));
            self.warnings
                .push(format!("sound \"{cue}\": {dir}/{file}: {why}"));
            self.failed.push(cue.to_owned());
        }
    }

    /// Plays `stream`, the file of sound `cue`, looped as `id`: from silence up
    /// to its volume if it came `late`.
    fn start_stream(
        &mut self,
        backend: &mut B,
        id: SoundId,
        (cue, picked): (&str, Picked),
        stream: B::Sound,
        late: bool,
    ) {
        if let Some(rate) = self.late_rates.get(cue) {
            let result = backend.set_rate(&stream, *rate);
            self.provided
                .call(Feature::Rate, result, &mut self.warnings);
        }
        let (own, gain) = (percent(picked.cue_volume), self.gains.view().sound(cue));
        let volume = if late {
            0.0
        } else {
            own * picked.volume * factor(gain)
        };
        let playing = backend.play(&stream, volume, true);
        let rise = late.then(|| Rise {
            heard: 0.0,
            at: self.now,
            reach: Reach::of(backend, &playing),
        });
        let handled = Handled {
            playing,
            cue: cue.to_owned(),
            cue_volume: own,
            volume: picked.volume,
            gain,
            paused: false,
            _stream: Some(stream),
            rise,
        };
        if let Some(old) = self.handled.insert(id, handled) {
            backend.stop_playing(old.playing);
        }
    }

    /// Raises the sounds whose file came late by the time since the last call
    /// that they were heard in.
    fn raise(&mut self, backend: &mut B, now: f64) {
        let (suspended, mutes) = (self.suspended, self.provided.mutes);
        for handled in self.handled.values_mut() {
            let Some(rise) = &mut handled.rise else {
                continue;
            };
            if suspended {
                // The time until the game is given back isn't heard either.
                rise.at = None;
                continue;
            }
            let since = rise.at.replace(now).unwrap_or(now);
            if handled.paused || unheard(backend, &handled.playing, &mut rise.reach) {
                continue;
            }
            let heard = rise.heard + (now - since).max(0.0);
            if heard > rise.heard {
                rise.heard = heard;
                if heard >= LATE_RISE_S {
                    handled.rise = None;
                }
                let level = handled.level(suspended, mutes);
                backend.set_playing_volume(&handled.playing, level);
            }
        }
    }

    /// The sound cues that stream whose file couldn't be opened since the last
    /// call, each once: they play nothing for the rest of the run, and a start
    /// of one says it again.
    pub fn take_failed_sounds(&mut self) -> Vec<String> {
        core::mem::take(&mut self.failed)
    }

    /// Starts sound `cue` as `id`, looped if its cue says so: once its file is
    /// loaded, if that is still on its way.
    fn start_sound(&mut self, backend: &mut B, id: SoundId, cue: &str, picked: Picked) {
        if self.manifest.sounds.get(cue).is_some_and(|d| d.streams) {
            self.open_stream(backend, id, cue, picked);
            return;
        }
        if self.is_waiting(cue, picked.variant) {
            let late = Late {
                cue: cue.to_owned(),
                picked,
                paused: false,
                from: Origin::Bank,
            };
            self.late.insert(id, late);
            self.queue.ask(cue, picked.variant);
            return;
        }
        let looped = self.manifest.sounds.get(cue).is_some_and(|d| d.looped);
        if let Some((playing, cue_volume)) = self.play_sound(backend, cue, picked, looped) {
            let handled = Handled {
                playing,
                cue: cue.to_owned(),
                cue_volume,
                volume: picked.volume,
                gain: self.gains.view().sound(cue),
                paused: false,
                _stream: None,
                rise: None,
            };
            if self.suspended {
                backend.set_playing_volume(&handled.playing, 0.0);
            }
            if let Some(old) = self.handled.insert(id, handled) {
                backend.stop_playing(old.playing);
            }
        }
    }

    fn music(&mut self, backend: &mut B, command: &MusicCommand, now: f64) {
        match command {
            MusicCommand::Load { cue } => {
                self.stop_track(backend, cue);
                let Some(def) = self.manifest.music.get(cue) else {
                    self.warnings.push(format!("unknown music cue \"{cue}\""));
                    return;
                };
                let path = format!("{}/{}", self.music_dir, def.file);
                let track = Track {
                    state: TrackState::Loading(backend.load_music(&path)),
                    playing: false,
                    playback: None,
                    started_at: None,
                    reach: Reach::Taken,
                    order: 0,
                    held_at: None,
                    gain: 1.0,
                    volume: percent(def.volume),
                    group_gain: self.gains.view().music(cue),
                    looped: def.looped,
                    region: None,
                };
                self.tracks.insert(cue.clone(), track);
            }
            MusicCommand::Start { cue, gain, .. } => {
                let suspended = self.suspended;
                if let Some(track) = self.tracks.get_mut(cue) {
                    track.playing = true;
                    track.gain = *gain;
                    if let TrackState::Ready(sound) = &track.state {
                        let volume = track.level(suspended);
                        let playback = backend.play(sound, volume, track.looped);
                        track.reach = Reach::of(backend, &playback);
                        track.playback = Some(playback);
                        track.started_at = Some(now);
                        track.order = next(&mut self.starts);
                        track.held_at = None;
                    }
                }
            }
            MusicCommand::Gain { cue, gain } => {
                let suspended = self.suspended;
                if let Some(track) = self.tracks.get_mut(cue) {
                    track.gain = *gain;
                    if let (true, TrackState::Ready(sound)) = (track.playing, &track.state) {
                        backend.set_volume(sound, track.level(suspended));
                    }
                }
            }
            MusicCommand::Stop { cue } => self.stop_track(backend, cue),
            // A command this player doesn't know yet plays nothing.
            _ => {}
        }
    }

    /// Stops and frees `cue`'s track, if it has one.
    fn stop_track(&mut self, backend: &mut B, cue: &str) {
        let Some(track) = self.tracks.remove(cue) else {
            return;
        };
        match track.state {
            TrackState::Ready(sound) if track.playing => backend.stop(&sound),
            TrackState::Loading(loading) => self.abandoned.push(loading),
            TrackState::Ready(_) | TrackState::Failed => {}
        }
    }

    /// Stops all music, the voice and the sounds started with a handle
    /// (the game quit, e.g. on the web page that stays open).
    pub fn stop_all(&mut self, backend: &mut B) {
        let cues: Vec<String> = self.tracks.keys().cloned().collect();
        for cue in cues {
            self.stop_track(backend, &cue);
        }
        for (_, late) in core::mem::take(&mut self.late) {
            if let Origin::Opening(loading) = late.from {
                self.abandoned.push(loading);
            }
        }
        for handled in core::mem::take(&mut self.handled).into_values() {
            backend.stop_playing(handled.playing);
        }
        self.voices.stop_all(backend, &mut self.abandoned);
    }

    /// Looks for voice clips in `voice_dir` from now on (another language's
    /// folder): the voice playing stops, and the clips loaded are let go.
    pub fn set_voice_dir(&mut self, backend: &mut B, voice_dir: String) {
        self.voices.set_dir(backend, voice_dir, &mut self.abandoned);
    }

    /// Sets how fast sound `cue` plays from its next play, in 16.16 fixed
    /// point ([`RATE_ONE`] as recorded). On a backend without a rate it plays
    /// as recorded, and the log says so once. A file still on its way gets the
    /// rate once it is loaded, and one that streams each time it is opened.
    pub fn set_rate(&mut self, backend: &mut B, cue: &str, rate: u32) {
        if self.manifest.sounds.get(cue).is_some_and(|d| d.streams) {
            self.late_rates.insert(cue.to_owned(), rate);
        }
        for slot in self.sounds.get(cue).into_iter().flatten() {
            match slot {
                Slot::Ready(sound) => {
                    let result = backend.set_rate(sound, rate);
                    self.provided
                        .call(Feature::Rate, result, &mut self.warnings);
                }
                Slot::Waiting => {
                    self.late_rates.insert(cue.to_owned(), rate);
                }
                Slot::Failed => {}
            }
        }
    }

    /// Finishes loads: a track asked to play starts now.
    fn poll(&mut self, backend: &mut B, now: f64) {
        let suspended = self.suspended;
        let (provided, warnings) = (&mut self.provided, &mut self.warnings);
        for (cue, track) in &mut self.tracks {
            let TrackState::Loading(loading) = &mut track.state else {
                continue;
            };
            match backend.poll_music(loading) {
                None => {}
                Some(Ok(sound)) => {
                    if let (true, Some(def)) = (track.looped, self.manifest.music.get(cue)) {
                        let dir = &self.music_dir;
                        let cue = (cue.as_str(), def);
                        track.region = loop_region(backend, &sound, cue, dir, provided, warnings);
                    }
                    if track.playing {
                        let volume = track.level(suspended);
                        let playback = backend.play(&sound, volume, track.looped);
                        track.reach = Reach::of(backend, &playback);
                        track.playback = Some(playback);
                        track.started_at = Some(now);
                        track.order = next(&mut self.starts);
                    }
                    track.state = TrackState::Ready(sound);
                }
                Some(Err(e)) => {
                    let file = self
                        .manifest
                        .music
                        .get(cue)
                        .map_or("?", |m| m.file.as_str());
                    let dir = &self.music_dir;
                    warnings.push(format!("music \"{cue}\": {dir}/{file}: {e}"));
                    track.state = TrackState::Failed;
                }
            }
        }
        self.voices
            .poll(backend, now, &mut self.warnings, &mut self.abandoned);
        self.abandoned
            .retain_mut(|loading| backend.poll_music(loading).is_none());
    }

    /// Problems found since the last call, for the log.
    pub fn take_warnings(&mut self) -> Vec<String> {
        core::mem::take(&mut self.warnings)
    }
}

/// The [`Audio`] of a backend that writes only [`Backend`]: its backend and,
/// once the game has loaded, the [`Player`] over it. Before that there is
/// nothing to play.
pub struct PlayerDevice<B: Backend> {
    backend: B,
    player: Option<Player<B>>,
}

impl<B: Backend> PlayerDevice<B> {
    /// The device on `backend`, with no player yet.
    pub const fn new(backend: B) -> Self {
        Self {
            backend,
            player: None,
        }
    }

    /// The backend, for [`Player::load`].
    pub const fn backend_mut(&mut self) -> &mut B {
        &mut self.backend
    }

    /// The game has loaded: `player` plays from now on.
    pub fn set_player(&mut self, player: Player<B>) {
        self.player = Some(player);
    }

    /// Looks for voice clips in `voice_dir` from now on
    /// ([`Player::set_voice_dir`]); nothing before the game has loaded.
    pub fn set_voice_dir(&mut self, voice_dir: String) {
        if let Some(player) = &mut self.player {
            player.set_voice_dir(&mut self.backend, voice_dir);
        }
    }

    /// Loads the sound files that have arrived since the player was made, at
    /// most `most` of them ([`Player::load_waiting`]): how many still wait,
    /// none with no player. A backend with a
    /// [`still_arriving`](Backend::still_arriving) of its own calls it once a
    /// frame until it answers 0.
    pub async fn load_waiting(&mut self, files: &Files<'_>, most: usize) -> usize {
        let Some(player) = &mut self.player else {
            return 0;
        };
        let waiting = player.load_waiting(&mut self.backend, files, most).await;
        self.log_warnings();
        waiting
    }

    /// Says the player's problems in the backend's log.
    fn log_warnings(&mut self) {
        if let Some(player) = &mut self.player {
            for warning in player.take_warnings() {
                self.backend.warn(&warning);
            }
        }
    }
}

impl<B: Backend> fmt::Debug for PlayerDevice<B> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PlayerDevice")
            .field("loaded", &self.player.is_some())
            .finish_non_exhaustive()
    }
}

impl<B: Backend> Audio for PlayerDevice<B> {
    fn music_playing(&self, now: Millis) -> Option<(&str, f64)> {
        self.player.as_ref()?.music_playing(now.as_secs_f64())
    }

    fn voice_playing(&self, now: Millis) -> Option<&str> {
        self.player.as_ref()?.voice_playing(now.as_secs_f64())
    }

    fn take_failed_sounds(&mut self) -> Vec<String> {
        let player = self.player.as_mut();
        player.map_or_else(Vec::new, Player::take_failed_sounds)
    }

    fn play(&mut self, frame: &AudioFrame<'_>, now: Millis) {
        let Some(player) = &mut self.player else {
            return;
        };
        let backend = &mut self.backend;
        player.set_gains(backend, frame.gains);
        player.play(backend, frame.requests, frame.music, now.as_secs_f64());
        self.log_warnings();
    }

    fn stop_all(&mut self) {
        if let Some(player) = &mut self.player {
            player.stop_all(&mut self.backend);
        }
    }

    fn suspend(&mut self) {
        if let Some(player) = &mut self.player {
            player.suspend(&mut self.backend);
        }
        self.backend.hold_output(true);
        self.log_warnings();
    }

    fn resume(&mut self) {
        self.backend.hold_output(false);
        if let Some(player) = &mut self.player {
            player.resume(&mut self.backend);
        }
        self.log_warnings();
    }
}

/// The warning of `file`, a file of sound `cue` that didn't load for `why`.
fn failed_sound(cue: &str, file: &str, files: &Files<'_>, why: &str) -> String {
    let shown = (files.sound_shown)(file);
    format!("sound \"{cue}\": {shown}: {why}")
}

/// A manifest volume (percent) as a 0–1 factor.
fn percent(volume: u8) -> f32 {
    f32::from(volume) / 100.0
}

/// What a sound request picked: its file, the cue's volume in percent, and
/// the request's own volume (0–1).
#[derive(Debug, Clone, Copy)]
struct Picked {
    variant: usize,
    cue_volume: u8,
    volume: f32,
}

impl Picked {
    const fn new(variant: usize, cue_volume: u8, volume: f32) -> Self {
        Self {
            variant,
            cue_volume,
            volume,
        }
    }
}

#[cfg(test)]
mod tests {
    use core::cell::RefCell;

    use alloc::rc::Rc;
    use core::pin::pin;
    use core::task::{Context, Poll, Waker};

    use alloc::borrow::Cow;

    use serde::Deserialize;
    use shuyi_assets::audio::{Bytes, CreditRef, MusicCue, SoundCue};
    use shuyi_assets::voice::ClipVariant;
    use shuyi_ui::audio::AudioRequest;

    use super::Player as Audio;
    use super::*;

    /// Which recording of a line a test clip is: its only one, or a
    /// second take.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default, Deserialize)]
    pub(crate) enum Take {
        /// The line's only clip.
        #[default]
        Only,
        /// A second take.
        Second,
    }

    impl ClipVariant for Take {
        fn suffix(self) -> &'static str {
            match self {
                Self::Only => "",
                Self::Second => ".2",
            }
        }

        fn split() -> &'static [Self] {
            &[Self::Second]
        }
    }

    /// The audio requests of the tests.
    pub(crate) type Request = AudioRequest<Take>;

    /// Gains a test can name: the music's, the sounds' (the menus' too) and
    /// the voice's, in percent of full, under a full master.
    pub(crate) struct Levels {
        groups: SoundGroups,
        gains: GroupGains,
    }

    impl Levels {
        /// The frame's gains, as the player takes them.
        pub(crate) fn view(&self) -> Gains<'_> {
            Gains::new(&self.groups, &self.gains)
        }
    }

    /// [`Levels`] of `music`, `sound` and `voice` percent.
    pub(crate) fn levels(music: u16, sound: u16, voice: u16) -> Levels {
        use shuyi_ui::audio::groups::{MUSIC, SFX, UI, VOICE};
        let groups = SoundGroups::default();
        let at = |percent: u16| {
            let units = u32::from(percent) * u32::from(Gain::UNIT) / 100;
            Gain::new(u16::try_from(units).unwrap_or(Gain::UNIT))
        };
        let gains = GroupGains::full(&groups)
            .with(&groups, MUSIC, at(music))
            .with(&groups, SFX, at(sound))
            .with(&groups, UI, at(sound))
            .with(&groups, VOICE, at(voice));
        Levels { groups, gains }
    }

    impl<B: Backend> Audio<B> {
        /// [`play`](Audio::play) with the screens' own requests, as `App`
        /// hands them to the device.
        pub(crate) fn hear(
            &mut self,
            backend: &mut B,
            requests: &[Request],
            music: &[MusicCommand],
            now: f64,
        ) {
            // As `App` hands them over: through the cue rules.
            let (mut picked, mut dropped) = (Vec::new(), Vec::new());
            let mut cues = crate::audio::cues::Cues::new(7);
            cues.apply(
                &self.manifest,
                Millis(0),
                requests,
                &mut picked,
                &mut dropped,
            );
            self.play(backend, &picked, music, now);
        }
    }

    /// Runs a future that never waits on anything external.
    pub(crate) fn block_on<F: Future>(future: F) -> F::Output {
        let mut future = pin!(future);
        let mut cx = Context::from_waker(Waker::noop());
        loop {
            if let Poll::Ready(v) = future.as_mut().poll(&mut cx) {
                return v;
            }
        }
    }

    /// A mono 16-bit WAV of `samples` of a square wave, made here so no
    /// test file is shipped.
    fn wav(samples: u16) -> Vec<u8> {
        let data_len = u32::from(samples) * 2;
        let mut w = Vec::new();
        w.extend_from_slice(b"RIFF");
        w.extend_from_slice(&(36 + data_len).to_le_bytes());
        w.extend_from_slice(b"WAVEfmt ");
        w.extend_from_slice(&16u32.to_le_bytes());
        w.extend_from_slice(&1u16.to_le_bytes()); // PCM
        w.extend_from_slice(&1u16.to_le_bytes()); // mono
        w.extend_from_slice(&22_050u32.to_le_bytes());
        w.extend_from_slice(&44_100u32.to_le_bytes());
        w.extend_from_slice(&2u16.to_le_bytes());
        w.extend_from_slice(&16u16.to_le_bytes());
        w.extend_from_slice(b"data");
        w.extend_from_slice(&data_len.to_le_bytes());
        for i in 0..samples {
            let s: i16 = if i % 50 < 25 { 8_000 } else { -8_000 };
            w.extend_from_slice(&s.to_le_bytes());
        }
        w
    }

    /// Reads a PCM WAV's sample count, the way a decoder would refuse
    /// anything else.
    fn decode_wav(bytes: &[u8]) -> Result<usize, String> {
        let field = |at: usize| {
            bytes
                .get(at..at + 4)
                .and_then(|b| <[u8; 4]>::try_from(b).ok())
        };
        let ok =
            field(0) == Some(*b"RIFF") && field(8) == Some(*b"WAVE") && field(36) == Some(*b"data");
        let len = field(40).map_or_default(u32::from_le_bytes) as usize;
        if ok && bytes.len() == 44 + len {
            Ok(len / 2)
        } else {
            Err("not a PCM WAV".to_owned())
        }
    }

    pub(crate) type Log = Rc<RefCell<Vec<String>>>;

    /// Records every call. Sounds are names; music and voice loads finish
    /// when their path is put in `ready` (or fail if in `broken`). A file
    /// plays for `length` seconds, if set. Each play is a playback,
    /// numbered from 1 (`#1`).
    #[derive(Default)]
    pub(crate) struct Fake {
        pub(crate) log: Log,
        pub(crate) ready: Vec<String>,
        pub(crate) broken: Vec<String>,
        pub(crate) length: Option<f64>,
        pub(crate) plays: u32,
        /// Logs the frames' opening and closing too.
        pub(crate) frames: bool,
        /// What `set_loop_region` says with no region asked for, the file's:
        /// `None` for a backend that can't loop a region at all.
        pub(crate) looping: Option<Looping>,
        /// What `reached` says of every playback: `None`, it can't say.
        pub(crate) reached: Option<bool>,
        /// Whether a file that isn't there may still arrive.
        pub(crate) coming: bool,
        /// Whether it can set a rate.
        pub(crate) rates: bool,
        /// The files each `load_ahead` was told of.
        pub(crate) ahead: Vec<Vec<String>>,
    }

    impl Backend for Fake {
        type Sound = String;
        type Loading = String;
        type Playing = u32;

        fn load_sound(&mut self, bytes: &[u8]) -> impl Future<Output = Result<String, String>> {
            core::future::ready(decode_wav(bytes).map(|samples| format!("wav{samples}")))
        }

        fn load_music(&mut self, path: &str) -> String {
            self.log.borrow_mut().push(format!("load {path}"));
            path.to_owned()
        }

        fn poll_music(&mut self, loading: &mut String) -> Option<Result<String, String>> {
            if self.broken.contains(loading) {
                Some(Err("no such file".into()))
            } else if self.ready.contains(loading) {
                Some(Ok(loading.clone()))
            } else {
                None
            }
        }

        fn length(&self, _sound: &String) -> Option<f64> {
            self.length
        }

        fn play(&mut self, sound: &String, volume: f32, looped: bool) -> u32 {
            let looped = if looped { " looped" } else { "" };
            self.log
                .borrow_mut()
                .push(format!("play {sound} {volume:.2}{looped}"));
            self.plays += 1;
            self.plays
        }

        fn set_volume(&mut self, sound: &String, volume: f32) {
            self.log
                .borrow_mut()
                .push(format!("volume {sound} {volume:.2}"));
        }

        fn stop(&mut self, sound: &String) {
            self.log.borrow_mut().push(format!("stop {sound}"));
        }

        fn set_playing_volume(&mut self, playing: &u32, volume: f32) {
            self.log
                .borrow_mut()
                .push(format!("volume #{playing} {volume:.2}"));
        }

        fn stop_playing(&mut self, playing: u32) {
            self.log.borrow_mut().push(format!("stop #{playing}"));
        }

        fn set_loop_region(
            &mut self,
            sound: &String,
            region: Option<LoopRegion>,
        ) -> Result<Looping, Unsupported> {
            let file = self.looping.clone().ok_or(Unsupported)?;
            let asked = region.map(|r| (r.start_ms, r.end_ms));
            self.log
                .borrow_mut()
                .push(format!("loop {sound} {asked:?}"));
            Ok(region.map_or(file, |r| Looping::Region {
                start: f64::from(r.start_ms) / 1000.0,
                end: f64::from(r.end_ms) / 1000.0,
            }))
        }

        fn add_sound(&mut self, samples: &SharedSamples) -> Result<String, String> {
            let sound = format!("pcm{}", samples.frames());
            self.log.borrow_mut().push(format!("add {sound}"));
            Ok(sound)
        }

        fn warn(&mut self, line: &str) {
            self.log.borrow_mut().push(format!("warn {line}"));
        }

        fn still_arriving(&mut self, file: &str, files: &Files<'_>) -> bool {
            self.coming && (files.sound)(file).is_none()
        }

        fn load_ahead(&mut self, wanted: &[&str], _files: &Files<'_>) {
            let wanted = wanted.iter().map(|file| (*file).to_owned());
            self.ahead.push(wanted.collect());
        }

        fn set_rate(&mut self, sound: &String, rate: u32) -> Result<(), Unsupported> {
            if !self.rates {
                return Err(Unsupported);
            }
            self.log.borrow_mut().push(format!("rate {sound} {rate}"));
            Ok(())
        }

        fn reached(&mut self, _playing: &u32) -> Option<bool> {
            self.reached
        }

        fn frame(&mut self, open: bool) {
            if self.frames {
                let what = if open { "frame" } else { "end" };
                self.log.borrow_mut().push(what.to_owned());
            }
        }
    }

    impl Fake {
        pub(crate) fn calls(&self) -> Vec<String> {
            core::mem::take(&mut self.log.borrow_mut())
        }
    }

    fn manifest() -> AudioManifest {
        let mut m = AudioManifest::default();
        let sound = |files: &[&str], volume| {
            SoundCue::new(
                files.iter().map(|f| (*f).to_owned()).collect(),
                volume,
                CreditRef::Own,
            )
        };
        let mut beep = sound(&["sfx/beep.wav"], 50);
        beep.lengths_ms = vec![Some(500)];
        m.sounds.insert("beep".into(), beep);
        let rain = sound(&["sfx/beep.wav"], 50).with_looped(true);
        m.sounds.insert("rain".into(), rain);
        let steps = ["sfx/step_1.wav", "sfx/step_2.wav", "sfx/step_3.wav"];
        m.sounds.insert("step".into(), sound(&steps, 100));
        m.sounds
            .insert("broken".into(), sound(&["sfx/broken.wav"], 100));
        let track = |file: &str, volume, looped| {
            MusicCue::new(file.into(), 60_000, CreditRef::Own)
                .with_volume(volume)
                .with_looped(looped)
        };
        m.music.insert("title".into(), track("title.ogg", 80, true));
        m.music
            .insert("sting".into(), track("sting.ogg", 100, false));
        m.music.insert("lost".into(), track("lost.ogg", 100, true));
        // A second of intro, then round the next three.
        let around = LoopRegion::new(1000, 4000)
            .map(|region| track("intro.ogg", 100, true).with_loop(region));
        m.music.extend(around.map(|cue| ("intro".to_owned(), cue)));
        m
    }

    /// The generated WAV for every sound but `broken`, which isn't a WAV.
    fn bytes(file: &str) -> Bytes {
        thread_local! {
            static WAVS: (&'static [u8], &'static [u8], &'static [u8], &'static [u8]) = (
                Vec::leak(wav(100)),
                Vec::leak(wav(200)),
                Vec::leak(wav(300)),
                Vec::leak(wav(400)),
            );
        }
        let wav = WAVS.with(|w| match file {
            "sfx/beep.wav" => Some(w.0),
            "sfx/step_1.wav" => Some(w.1),
            "sfx/step_2.wav" => Some(w.2),
            "sfx/step_3.wav" => Some(w.3),
            "sfx/broken.wav" => Some(&w.0[..20]),
            _ => None,
        });
        wav.map(Cow::Borrowed)
    }

    /// How the warnings name a sound file.
    fn shown(file: &str) -> String {
        format!("bundle/{file}")
    }

    /// The sounds of [`bytes`], named by [`shown`].
    pub(crate) fn files() -> Files<'static> {
        Files::new(&bytes, &shown, &|_: &str| false, "music")
    }

    pub(crate) fn audio(backend: &mut Fake) -> Audio<Fake> {
        let (music, voice) = ("music".into(), "voice/en".into());
        block_on(Audio::load(backend, manifest(), &files(), music, voice))
    }

    fn sound(cue: &str, volume: f32) -> Request {
        Request::play_sound(cue, volume)
    }

    fn cmd(f: fn(String) -> MusicCommand, cue: &str) -> MusicCommand {
        f(cue.into())
    }

    fn load(cue: String) -> MusicCommand {
        MusicCommand::Load { cue }
    }

    fn start(cue: String) -> MusicCommand {
        MusicCommand::start(cue, 1.0)
    }

    fn stop(cue: String) -> MusicCommand {
        MusicCommand::Stop { cue }
    }

    fn gain(cue: &str, gain: f32) -> MusicCommand {
        MusicCommand::Gain {
            cue: cue.into(),
            gain,
        }
    }

    #[test]
    fn a_started_sound_is_one_playback_its_requests_and_its_gain_reach() {
        let mut fake = Fake::default();
        let mut audio = audio(&mut fake);
        audio.take_warnings();
        let mut queue = shuyi_ui::audio::AudioQueue::<Take>::default();
        let [first, second] = [queue.start_sound("rain"), queue.start_sound("rain")];
        let once = queue.start_sound("beep");
        audio.hear(&mut fake, &queue.take(), &[], 0.0);
        assert_eq!(
            fake.calls(),
            [
                "play wav100 0.50 looped",
                "play wav100 0.50 looped",
                "play wav100 0.50"
            ]
        );
        queue.set_sound_volume(first, 0.5);
        audio.hear(&mut fake, &queue.take(), &[], 0.0);
        assert_eq!(fake.calls(), ["volume #1 0.25"]);
        // The sounds' gain reaches every playback, at its own volume.
        audio.set_gains(&mut fake, levels(100, 40, 100).view());
        assert_eq!(
            fake.calls(),
            ["volume #1 0.10", "volume #2 0.20", "volume #3 0.20"]
        );
        // A stop stops that copy alone; the other plays on.
        queue.stop_sound(first, 0);
        queue.stop_sound(once, 0);
        audio.hear(&mut fake, &queue.take(), &[], 0.0);
        assert_eq!(fake.calls(), ["stop #1", "stop #3"]);
        audio.hear(&mut fake, &[], &[], 0.0);
        let got = fake.calls();
        assert!(got.is_empty(), "{got:?}");
        audio.stop_all(&mut fake);
        assert_eq!(fake.calls(), ["stop #2"]);
        queue.set_sound_volume(second, 1.0);
        queue.stop_sound(second, 0);
        audio.hear(&mut fake, &queue.take(), &[], 0.0);
        assert!(fake.calls().is_empty(), "a stopped id is gone");
    }

    /// Of two copies of one file, a `StopCopy` stops the one it names; a
    /// copy whose length has passed gives its playback back.
    #[test]
    fn a_copy_stops_alone_and_one_whose_length_has_passed_is_let_go() {
        let mut fake = Fake::default();
        let mut audio = audio(&mut fake);
        audio.take_warnings();
        let copy = |n| SoundRequest::sound("beep", 1.0).with_copy(CopyId::new(n));
        let stop = |n| SoundRequest::StopCopy {
            copy: CopyId::new(n),
        };
        audio.play(&mut fake, &[copy(1), copy(2)], &[], 0.0);
        assert_eq!(fake.calls(), ["play wav100 1.00", "play wav100 1.00"]);
        audio.play(&mut fake, &[stop(2)], &[], 0.1);
        assert_eq!(fake.calls(), ["stop #2"], "copy 1 plays on");
        assert_eq!(
            audio.copies.keys().copied().collect::<Vec<_>>(),
            [CopyId::new(1)]
        );
        // At its 500 ms copy 1 has ended: a stop of it stops nothing.
        audio.play(&mut fake, &[stop(1)], &[], 0.5);
        let got = fake.calls();
        assert!(got.is_empty(), "{got:?}");
        assert!(audio.copies.is_empty(), "copy 1 let go");
        // A copy no rules counted, one of unknown length, and a copy never
        // played keep and stop nothing.
        let unknown = SoundRequest::sound("step", 1.0).with_copy(CopyId::new(4));
        let asked = [SoundRequest::sound("beep", 1.0), unknown, stop(0), stop(9)];
        audio.play(&mut fake, &asked, &[], 1.0);
        assert_eq!(fake.calls(), ["play wav100 1.00", "play wav200 1.00"]);
        assert!(audio.copies.is_empty(), "no copy kept");
        // Nor does one 0 ms long, even stopped in the frame it played in.
        if let Some(beep) = audio.manifest.sounds.get_mut("beep") {
            beep.lengths_ms = vec![Some(0)];
        }
        audio.play(&mut fake, &[copy(5), stop(5)], &[], 2.0);
        assert_eq!(fake.calls(), ["play wav100 1.00"]);
        assert!(audio.copies.is_empty(), "a copy of no length");
    }

    #[test]
    fn a_pause_mutes_the_sounds_playing_and_its_resume_restores_them() {
        let mut fake = Fake::default();
        let mut audio = audio(&mut fake);
        let mut queue = shuyi_ui::audio::AudioQueue::<Take>::default();
        let below = queue.start_sound("rain");
        queue.pause_sounds();
        let menu = queue.start_sound_at("rain", 0.5);
        audio.hear(&mut fake, &queue.take(), &[], 0.0);
        assert_eq!(
            fake.calls(),
            [
                "play wav100 0.50 looped",
                "volume #1 0.00",
                "play wav100 0.25 looped"
            ]
        );
        // A paused sound keeps the volumes it is given, silently.
        queue.set_sound_volume(below, 0.5);
        audio.hear(&mut fake, &queue.take(), &[], 0.0);
        audio.set_gains(&mut fake, levels(100, 50, 100).view());
        assert_eq!(
            fake.calls(),
            ["volume #1 0.00", "volume #1 0.00", "volume #2 0.12"]
        );
        queue.resume_sounds();
        audio.hear(&mut fake, &queue.take(), &[], 0.0);
        assert_eq!(fake.calls(), ["volume #1 0.12"]);
        assert!(queue.sound_is_live(menu));
    }

    #[test]
    fn a_suspend_mutes_the_sounds_and_the_music_and_the_resume_restores_them() {
        let mut fake = Fake {
            ready: vec!["music/title.ogg".into()],
            ..Fake::default()
        };
        let mut audio = audio(&mut fake);
        let mut queue = shuyi_ui::audio::AudioQueue::<Take>::default();
        let [below, other] = [queue.start_sound("rain"), queue.start_sound("rain")];
        queue.pause_sounds();
        let music = [cmd(load, "title"), cmd(start, "title")];
        audio.hear(&mut fake, &queue.take(), &music, 0.0);
        fake.calls();
        audio.suspend(&mut fake);
        assert_eq!(
            fake.calls(),
            [
                "volume #1 0.00",
                "volume #2 0.00",
                "volume music/title.ogg 0.00"
            ]
        );
        audio.suspend(&mut fake);
        assert!(fake.calls().is_empty(), "a second suspend does nothing");
        // It mutes: the track's clock runs on.
        assert_eq!(audio.music_playing(2.0), Some(("title", 2.0)));
        audio.resume(&mut fake);
        // The pause under a menu holds; the music comes back.
        assert_eq!(
            fake.calls(),
            [
                "volume #1 0.00",
                "volume #2 0.00",
                "volume music/title.ogg 0.80"
            ]
        );
        audio.resume(&mut fake);
        assert!(fake.calls().is_empty(), "a second resume does nothing");
        queue.resume_sounds();
        audio.hear(&mut fake, &queue.take(), &[], 3.0);
        assert_eq!(fake.calls(), ["volume #1 0.50", "volume #2 0.50"]);
        assert!(queue.sound_is_live(below) && queue.sound_is_live(other));
    }

    /// A player loaded while none of its files is there.
    fn started_early() -> (Audio<Fake>, Fake) {
        let mut fake = Fake {
            coming: true,
            rates: true,
            ..Fake::default()
        };
        let none = |_: &str| None;
        let files = Files::new(&none, &shown, &|_: &str| false, "music");
        let (music, voice) = ("music".into(), "voice/en".into());
        let load = Audio::load(&mut fake, manifest(), &files, music, voice);
        let mut audio = block_on(load);
        assert_eq!(audio.take_warnings(), Vec::<String>::new());
        (audio, fake)
    }

    /// Loads at most `most` files, those of `there` having arrived.
    fn arrive(audio: &mut Audio<Fake>, fake: &mut Fake, there: &[&str], most: usize) -> usize {
        let read = |file: &str| bytes(file).filter(|_| there.contains(&file));
        let files = Files::new(&read, &shown, &|_: &str| false, "music");
        block_on(audio.load_waiting(fake, &files, most))
    }

    const BEEP: &str = "sfx/beep.wav";

    #[test]
    fn a_sound_missing_for_some_reads_plays_from_when_it_is_there() {
        let (mut audio, mut fake) = started_early();
        let beep = [sound("beep", 1.0)];
        for _ in 0..3 {
            assert_eq!(arrive(&mut audio, &mut fake, &[], 2), 6);
            audio.hear(&mut fake, &beep, &[], 0.0);
        }
        // Played once while it waited: nothing, then or later, and no warning.
        assert_eq!(arrive(&mut audio, &mut fake, &[BEEP], 2), 4);
        audio.hear(&mut fake, &[], &[], 0.0);
        assert_eq!(fake.calls(), Vec::<String>::new());
        audio.hear(&mut fake, &beep, &[], 0.0);
        assert_eq!(fake.calls(), ["play wav100 0.50"]);
        assert_eq!(audio.take_warnings(), Vec::<String>::new());
    }

    #[test]
    fn a_file_that_never_arrives_is_warned_of_once_when_no_more_comes() {
        let (mut audio, mut fake) = started_early();
        let mut queue = shuyi_ui::audio::AudioQueue::<Take>::default();
        queue.start_sound("rain");
        audio.hear(&mut fake, &queue.take(), &[], 0.0);
        fake.coming = false;
        while arrive(&mut audio, &mut fake, &["sfx/broken.wav"], 2) > 0 {}
        assert_eq!(
            audio.take_warnings(),
            [
                "sound \"rain\": bundle/sfx/beep.wav: not in the asset bundle",
                "sound \"beep\": bundle/sfx/beep.wav: not in the asset bundle",
                "sound \"broken\": bundle/sfx/broken.wav: not a PCM WAV",
                "sound \"step\": bundle/sfx/step_1.wav: not in the asset bundle",
                "sound \"step\": bundle/sfx/step_2.wav: not in the asset bundle",
                "sound \"step\": bundle/sfx/step_3.wav: not in the asset bundle",
            ]
        );
        assert_eq!(arrive(&mut audio, &mut fake, &[BEEP], 2), 0);
        // What was started with a handle meanwhile is let go.
        audio.hear(&mut fake, &[], &[], 0.0);
        assert!(audio.late.is_empty());
        assert_eq!(audio.take_warnings(), Vec::<String>::new());
        assert_eq!(fake.calls(), Vec::<String>::new());
    }

    #[test]
    fn no_more_files_load_at_once_than_asked() {
        let (mut early, mut fake) = started_early();
        let steps = ["sfx/step_1.wav", "sfx/step_2.wav", "sfx/step_3.wav"];
        assert_eq!(arrive(&mut early, &mut fake, &steps, 0), 6, "only counted");
        assert_eq!(arrive(&mut early, &mut fake, &steps, 2), 4);
        let ready = early.sounds["step"].iter().filter_map(Slot::ready).count();
        assert_eq!(ready, 2);
        assert_eq!(arrive(&mut early, &mut fake, &steps, 2), 3);
        // With every file there at the start none waits.
        let mut fake = Fake::default();
        let mut whole = audio(&mut fake);
        assert_eq!(arrive(&mut whole, &mut fake, &[], 2), 0);
    }

    #[test]
    fn a_sound_started_while_its_file_waits_starts_once_unless_it_was_stopped() {
        let (mut audio, mut fake) = started_early();
        let mut queue = shuyi_ui::audio::AudioQueue::<Take>::default();
        let rain = queue.start_sound("rain");
        let stopped = queue.start_sound("rain");
        audio.hear(&mut fake, &queue.take(), &[], 0.0);
        queue.set_sound_volume(rain, 0.5);
        queue.stop_sound(stopped, 0);
        audio.hear(&mut fake, &queue.take(), &[], 0.0);
        audio.set_gains(&mut fake, levels(100, 40, 100).view());
        assert_eq!(arrive(&mut audio, &mut fake, &[BEEP], 2), 4);
        assert_eq!(fake.calls(), Vec::<String>::new());
        // At the volume it was turned down to, and the gain of now.
        audio.hear(&mut fake, &[], &[], 0.0);
        assert_eq!(fake.calls(), ["play wav100 0.10 looped"]);
        audio.hear(&mut fake, &[], &[], 0.0);
        assert_eq!(fake.calls(), Vec::<String>::new());
        queue.stop_sound(rain, 0);
        audio.hear(&mut fake, &queue.take(), &[], 0.0);
        assert_eq!(fake.calls(), ["stop #1"]);
    }

    #[test]
    fn a_waiting_sound_paused_or_suspended_starts_when_that_ends() {
        let (mut audio, mut fake) = started_early();
        let mut queue = shuyi_ui::audio::AudioQueue::<Take>::default();
        queue.start_sound("rain");
        queue.pause_sounds();
        // The menu's own, asked for over the pause, isn't paused.
        queue.start_sound_at("rain", 0.5);
        audio.hear(&mut fake, &queue.take(), &[], 0.0);
        audio.suspend(&mut fake);
        assert_eq!(arrive(&mut audio, &mut fake, &[BEEP], 2), 4);
        audio.hear(&mut fake, &[], &[], 0.0);
        assert_eq!(fake.calls(), Vec::<String>::new(), "suspended");
        audio.resume(&mut fake);
        audio.hear(&mut fake, &[], &[], 0.0);
        assert_eq!(fake.calls(), ["play wav100 0.25 looped"]);
        queue.resume_sounds();
        audio.hear(&mut fake, &queue.take(), &[], 0.0);
        assert_eq!(fake.calls(), ["play wav100 0.50 looped"]);
    }

    #[test]
    fn a_stop_of_everything_lets_go_of_the_sounds_that_wait() {
        let (mut audio, mut fake) = started_early();
        let mut queue = shuyi_ui::audio::AudioQueue::<Take>::default();
        queue.start_sound("rain");
        audio.hear(&mut fake, &queue.take(), &[], 0.0);
        audio.stop_all(&mut fake);
        arrive(&mut audio, &mut fake, &[BEEP], 2);
        audio.hear(&mut fake, &[], &[], 0.0);
        assert_eq!(fake.calls(), Vec::<String>::new());
    }

    #[test]
    fn a_rate_set_while_a_file_waits_is_the_files_once_it_is_there() {
        let (mut audio, mut fake) = started_early();
        audio.set_rate(&mut fake, "beep", RATE_ONE * 2);
        audio.set_rate(&mut fake, "beep", RATE_ONE / 2);
        assert_eq!(fake.calls(), Vec::<String>::new());
        arrive(&mut audio, &mut fake, &[BEEP], 2);
        assert_eq!(fake.calls(), ["rate wav100 32768"], "beep's alone");
        audio.set_rate(&mut fake, "beep", RATE_ONE);
        assert_eq!(fake.calls(), ["rate wav100 65536"]);
    }

    /// A player with nothing loaded, whose backend decodes elsewhere.
    fn unloaded() -> (Audio<Fake>, Fake) {
        let audio = Audio::unloaded(manifest(), "music".into(), "voice/en".into());
        (audio, Fake::default())
    }

    /// The files in the order they are to load, a cue's by its number.
    fn order(audio: &Audio<Fake>) -> Vec<String> {
        let files = audio.queue.files.iter();
        files.map(|(cue, at)| format!("{cue}{at}")).collect()
    }

    #[test]
    fn an_unloaded_player_loads_the_manifest_while_the_game_runs() {
        let (mut audio, mut fake) = unloaded();
        audio.hear(&mut fake, &[sound("beep", 1.0)], &[], 0.0);
        assert_eq!(audio.take_warnings(), Vec::<String>::new());
        let mut left = Vec::new();
        for _ in 0..4 {
            left.push(block_on(audio.load_waiting(&mut fake, &files(), 2)));
        }
        assert_eq!(left, [4, 2, 0, 0]);
        assert_eq!(fake.ahead.len(), 3, "once a frame while a file waits");
        assert_eq!(fake.ahead[0][..2], [BEEP, "sfx/broken.wav"]);
        assert_eq!(audio.take_warnings().len(), 1, "the broken file's");
        audio.hear(&mut fake, &[sound("beep", 1.0)], &[], 0.0);
        assert_eq!(fake.calls(), ["play wav100 0.50"]);
    }

    #[test]
    fn what_was_asked_for_loads_first_then_the_first_cues_then_the_rest() {
        let (mut audio, mut fake) = unloaded();
        let whole = ["beep0", "broken0", "rain0", "step0", "step1", "step2"];
        assert_eq!(order(&audio), whole);
        audio.load_first(["step", "none", "rain", "step"]);
        let menu = ["step0", "step1", "step2", "rain0", "beep0", "broken0"];
        assert_eq!(order(&audio), menu);
        let mut queue = shuyi_ui::audio::AudioQueue::<Take>::default();
        queue.start_sound("broken");
        queue.play_sound("beep");
        queue.play_sound("beep");
        audio.hear(&mut fake, &queue.take(), &[], 0.0);
        let asked = ["broken0", "beep0", "step0", "step1", "step2", "rain0"];
        assert_eq!(order(&audio), asked);
        // A frame in which none is ready changes nothing.
        fake.coming = true;
        assert_eq!(arrive(&mut audio, &mut fake, &[], 2), 6);
        assert_eq!(
            (order(&audio), audio.queue.asked),
            (asked.map(String::from).to_vec(), 2)
        );
        // One loaded leaves the other asked for ahead of what is asked for next.
        assert_eq!(block_on(audio.load_waiting(&mut fake, &files(), 1)), 5);
        audio.hear(&mut fake, &[sound("rain", 1.0)], &[], 0.0);
        audio.load_first(["step"]);
        let left = ["beep0", "rain0", "step0", "step1", "step2"];
        assert_eq!(order(&audio), left);
    }

    /// The device logs what its player warns of, and has nothing to load without one.
    #[test]
    fn the_device_loads_what_waits_and_logs_its_warnings() {
        let (player, mut fake) = started_early();
        fake.coming = false;
        let log = Rc::clone(&fake.log);
        let mut device = PlayerDevice::new(fake);
        assert_eq!(block_on(device.load_waiting(&files(), 9)), 0);
        assert!(log.borrow().is_empty());
        device.set_player(player);
        assert_eq!(block_on(device.load_waiting(&files(), 1)), 5);
        assert!(log.borrow().is_empty());
        assert_eq!(block_on(device.load_waiting(&files(), 9)), 0);
        assert_eq!(
            *log.borrow(),
            ["warn sound \"broken\": bundle/sfx/broken.wav: not a PCM WAV"]
        );
    }

    /// `frames` frames of 8-bit silence, mono, at 11,025 a second.
    fn added(frames: usize) -> shuyi_ui::audio::Samples {
        let samples = shuyi_ui::audio::Samples::from_u8(11_025, 1, &vec![128; frames]);
        samples.unwrap_or_else(|e| panic!("{e}"))
    }

    #[test]
    fn an_added_sound_plays_as_a_cue_at_its_own_volume_until_it_is_removed() {
        let mut fake = Fake::default();
        let mut audio = audio(&mut fake);
        audio.take_warnings();
        fake.calls();
        let mut queue = shuyi_ui::audio::AudioQueue::<Take>::default();
        assert_eq!(queue.add_sound("tone", added(1102)), Ok(()));
        queue.play_sound_at("tone", 0.5);
        let id = queue.start_sound("tone");
        audio.hear(&mut fake, &queue.take(), &[], 0.0);
        assert_eq!(
            fake.calls(),
            ["add pcm1102", "play pcm1102 0.50", "play pcm1102 1.00"]
        );
        // The sounds' gain scales it as any cue's.
        audio.set_gains(&mut fake, levels(100, 50, 100).view());
        fake.calls();
        queue.play_sound("tone");
        audio.hear(&mut fake, &queue.take(), &[], 0.0);
        assert_eq!(fake.calls(), ["play pcm1102 0.50"]);
        // Added again, it replaces the one before; removed, it stops.
        assert_eq!(queue.add_sound("tone", added(551)), Ok(()));
        queue.play_sound("tone");
        queue.remove_sound("tone");
        queue.stop_sound(id, 0);
        audio.hear(&mut fake, &queue.take(), &[], 0.0);
        assert_eq!(
            fake.calls(),
            [
                "stop pcm1102",
                "add pcm551",
                "play pcm551 0.50",
                "stop pcm551",
                "stop #2"
            ]
        );
        let found = audio.take_warnings();
        assert!(found.is_empty(), "{found:?}");
        // A request for it after its removal is a cue the player doesn't know.
        audio.hear(&mut fake, &[sound("tone", 1.0)], &[], 0.0);
        let found = fake.calls();
        assert!(found.is_empty(), "{found:?}");
        assert_eq!(audio.take_warnings(), ["unknown sound cue \"tone\""]);
    }

    #[test]
    fn a_looped_cue_played_without_a_handle_plays_once() {
        let mut fake = Fake::default();
        let mut audio = audio(&mut fake);
        audio.hear(&mut fake, &[sound("rain", 1.0)], &[], 0.0);
        assert_eq!(fake.calls(), ["play wav100 0.50"]);
    }

    /// What one frame starts, the backend hears between a frame's opening and its
    /// closing, so that it can start it all at once.
    #[test]
    fn a_frames_plays_come_between_its_opening_and_its_closing() {
        let mut fake = Fake {
            frames: true,
            ..Fake::default()
        };
        let mut audio = audio(&mut fake);
        fake.calls();
        audio.hear(
            &mut fake,
            &[sound("beep", 1.0), sound("beep", 0.5)],
            &[],
            0.0,
        );
        assert_eq!(
            fake.calls(),
            ["frame", "play wav100 0.50", "play wav100 0.25", "end"]
        );
        audio.hear(&mut fake, &[], &[], 0.1);
        assert_eq!(
            fake.calls(),
            ["frame", "end"],
            "every frame, even an empty one"
        );
    }

    #[test]
    fn a_generated_wav_plays_through_the_app_path() {
        let mut fake = Fake::default();
        let mut audio = audio(&mut fake);
        assert_eq!(
            audio.take_warnings(),
            ["sound \"broken\": bundle/sfx/broken.wav: not a PCM WAV"]
        );
        let music_request = Request::play_music("title", None);
        audio.hear(
            &mut fake,
            &[sound("beep", 1.0), music_request, sound("beep", 0.5)],
            &[],
            0.0,
        );
        assert_eq!(fake.calls(), ["play wav100 0.50", "play wav100 0.25"]);
        // A sound whose file failed to decode is silent, not a crash.
        audio.hear(&mut fake, &[sound("broken", 1.0)], &[], 0.0);
        let got = fake.calls();
        assert!(got.is_empty(), "{got:?}");
        let got = audio.take_warnings();
        assert!(got.is_empty(), "{got:?}");
    }

    #[test]
    fn unknown_or_missing_files_are_warnings() {
        let mut fake = Fake::default();
        let mut m = manifest();
        if let Some(beep) = m.sounds.get_mut("beep") {
            beep.files.push("sfx/gone.wav".into());
        }
        let dirs = ("music".into(), "voice/en".into());
        let mut audio = block_on(Audio::load(&mut fake, m, &files(), dirs.0, dirs.1));
        assert_eq!(
            audio.take_warnings()[0],
            "sound \"beep\": bundle/sfx/gone.wav: not in the asset bundle"
        );
        audio.hear(&mut fake, &[sound("nope", 1.0)], &[cmd(load, "nope")], 0.0);
        assert_eq!(
            audio.take_warnings(),
            ["unknown sound cue \"nope\"", "unknown music cue \"nope\""]
        );
        let got = fake.calls();
        assert!(got.is_empty(), "{got:?}");
    }

    /// The player plays the file a request names at the volume it says;
    /// a file that failed keeps its slot, so the others keep their index.
    #[test]
    fn the_file_a_request_names_plays_at_its_volume_and_a_failed_file_plays_nothing() {
        let mut fake = Fake::default();
        let mut m = manifest();
        if let Some(step) = m.sounds.get_mut("step") {
            step.files[1] = "sfx/broken.wav".into();
        }
        let dirs = ("music".into(), "voice/en".into());
        let mut audio = block_on(Audio::load(&mut fake, m, &files(), dirs.0, dirs.1));
        assert_eq!(
            audio.take_warnings(),
            [
                "sound \"broken\": bundle/sfx/broken.wav: not a PCM WAV",
                "sound \"step\": bundle/sfx/broken.wav: not a PCM WAV"
            ]
        );
        let step =
            |variant, cue_volume| SoundRequest::sound("step", 0.5).with_pick(variant, cue_volume);
        let requests = [step(2, 80), step(1, 80), step(0, 40), step(3, 80)];
        audio.play(&mut fake, &requests, &[], 0.0);
        assert_eq!(
            fake.calls(),
            ["play wav400 0.40", "play wav200 0.20"],
            "the third file, nothing for the failed second or a fourth past the end, then the first"
        );
        assert_eq!(audio.take_warnings(), [] as [String; 0]);
    }

    #[test]
    fn variants_are_picked_at_random() {
        let mut fake = Fake::default();
        let mut audio = audio(&mut fake);
        let steps: Vec<_> = (0..30).map(|_| sound("step", 1.0)).collect();
        audio.hear(&mut fake, &steps, &[], 0.0);
        let calls = fake.calls();
        assert_eq!(calls.len(), 30);
        for variant in ["wav200", "wav300", "wav400"] {
            assert!(
                calls.iter().any(|c| c.contains(variant)),
                "{variant} never played: {calls:?}"
            );
        }
    }

    #[test]
    fn music_loads_then_starts_when_ready() {
        let mut fake = Fake::default();
        let mut audio = audio(&mut fake);
        audio.play(
            &mut fake,
            &[],
            &[cmd(load, "title"), cmd(start, "title")],
            0.0,
        );
        assert_eq!(fake.calls(), ["load music/title.ogg"]);
        audio.play(&mut fake, &[], &[], 0.0);
        assert!(fake.calls().is_empty(), "still loading");
        fake.ready.push("music/title.ogg".into());
        audio.play(&mut fake, &[], &[], 0.0);
        assert_eq!(fake.calls(), ["play music/title.ogg 0.80 looped"]);
        audio.play(&mut fake, &[], &[], 0.0);
        assert!(fake.calls().is_empty(), "started once");
        // A fade scales the cue's own volume; then stop frees it.
        audio.play(&mut fake, &[], &[gain("title", 0.5)], 0.0);
        assert_eq!(fake.calls(), ["volume music/title.ogg 0.40"]);
        audio.play(&mut fake, &[], &[cmd(stop, "title")], 0.0);
        assert_eq!(fake.calls(), ["stop music/title.ogg"]);
        assert!(audio.tracks.is_empty());
    }

    /// Ticket 0805, and 2342: the gains multiply every cue's own volume,
    /// each cue its group's.
    #[test]
    fn the_gains_scale_sounds_and_music() {
        let mut fake = Fake::default();
        fake.ready.push("music/title.ogg".into());
        let mut audio = audio(&mut fake);
        audio.set_gains(&mut fake, levels(50, 20, 100).view());
        assert!(fake.calls().is_empty(), "nothing is playing yet");
        // Sounds: the cue's 50 %, the request's volume, the sounds' 20 %.
        audio.hear(
            &mut fake,
            &[sound("beep", 1.0), sound("beep", 0.5)],
            &[],
            0.0,
        );
        assert_eq!(fake.calls(), ["play wav100 0.10", "play wav100 0.05"]);
        // Music starts at the cue's 80 % times the music's 50 %.
        let begin = [cmd(load, "title"), cmd(start, "title")];
        audio.play(&mut fake, &[], &begin, 0.0);
        assert_eq!(
            fake.calls(),
            ["load music/title.ogg", "play music/title.ogg 0.40 looped"]
        );
        // The same gains again change nothing; a new music gain reaches
        // the track playing, and a fade multiplies with it.
        audio.set_gains(&mut fake, levels(50, 20, 100).view());
        let got = fake.calls();
        assert!(got.is_empty(), "{got:?}");
        audio.set_gains(&mut fake, levels(100, 20, 100).view());
        assert_eq!(fake.calls(), ["volume music/title.ogg 0.80"]);
        audio.play(&mut fake, &[], &[gain("title", 0.5)], 0.0);
        assert_eq!(fake.calls(), ["volume music/title.ogg 0.40"]);
        audio.set_gains(&mut fake, levels(50, 20, 100).view());
        assert_eq!(fake.calls(), ["volume music/title.ogg 0.20"]);
        // Silent: sounds and music at 0.
        audio.set_gains(&mut fake, levels(0, 0, 100).view());
        assert_eq!(fake.calls(), ["volume music/title.ogg 0.00"]);
        audio.hear(&mut fake, &[sound("beep", 1.0)], &[], 0.0);
        assert_eq!(fake.calls(), ["play wav100 0.00"]);
    }

    /// A track already loaded and started later, or still loading when the
    /// gains are set, starts at the music's gain.
    #[test]
    fn a_track_that_starts_later_uses_the_musics_gain() {
        let mut fake = Fake::default();
        let mut audio = audio(&mut fake);
        let begin = [cmd(load, "title"), cmd(start, "title")];
        audio.play(&mut fake, &[], &begin, 0.0);
        fake.calls();
        // Still loading: nothing to change yet.
        audio.set_gains(&mut fake, levels(25, 100, 100).view());
        let got = fake.calls();
        assert!(got.is_empty(), "{got:?}");
        fake.ready.push("music/title.ogg".into());
        audio.play(&mut fake, &[], &[], 0.0);
        assert_eq!(fake.calls(), ["play music/title.ogg 0.20 looped"]);
        // Started again once loaded (game ADR-0026: `Start` on a ready track).
        audio.play(&mut fake, &[], &[cmd(start, "title")], 0.0);
        assert_eq!(fake.calls(), ["play music/title.ogg 0.20 looped"]);
    }

    #[test]
    fn a_loaded_track_starts_at_once_and_plays_once_if_not_looped() {
        let mut fake = Fake::default();
        fake.ready.push("music/sting.ogg".into());
        let mut audio = audio(&mut fake);
        audio.play(&mut fake, &[], &[cmd(load, "sting")], 0.0);
        assert_eq!(fake.calls(), ["load music/sting.ogg"]);
        audio.play(
            &mut fake,
            &[],
            &[gain("sting", 0.5), cmd(start, "sting")],
            0.0,
        );
        assert_eq!(fake.calls(), ["play music/sting.ogg 1.00"]);
    }

    #[test]
    fn a_gain_before_the_track_is_ready_applies_when_it_starts() {
        let mut fake = Fake::default();
        let mut audio = audio(&mut fake);
        audio.play(
            &mut fake,
            &[],
            &[cmd(load, "title"), cmd(start, "title")],
            0.0,
        );
        audio.play(&mut fake, &[], &[gain("title", 0.5)], 0.0);
        fake.ready.push("music/title.ogg".into());
        audio.play(&mut fake, &[], &[], 0.0);
        assert_eq!(
            fake.calls(),
            ["load music/title.ogg", "play music/title.ogg 0.40 looped"]
        );
    }

    #[test]
    fn a_stopped_load_is_polled_until_done_then_dropped() {
        let mut fake = Fake::default();
        let mut audio = audio(&mut fake);
        audio.play(
            &mut fake,
            &[],
            &[cmd(load, "title"), cmd(stop, "title")],
            0.0,
        );
        assert_eq!(audio.abandoned.len(), 1);
        audio.play(&mut fake, &[], &[], 0.0);
        assert_eq!(audio.abandoned.len(), 1);
        fake.ready.push("music/title.ogg".into());
        audio.play(&mut fake, &[], &[], 0.0);
        assert!(audio.abandoned.is_empty(), "{:?}", audio.abandoned);
        assert_eq!(fake.calls(), ["load music/title.ogg"], "never played");
    }

    #[test]
    fn a_missing_track_is_a_warning_and_silence() {
        let mut fake = Fake::default();
        fake.broken.push("music/lost.ogg".into());
        let mut audio = audio(&mut fake);
        audio.take_warnings();
        audio.play(
            &mut fake,
            &[],
            &[cmd(load, "lost"), cmd(start, "lost")],
            0.0,
        );
        assert_eq!(
            audio.take_warnings(),
            ["music \"lost\": music/lost.ogg: no such file"]
        );
        audio.play(&mut fake, &[], &[gain("lost", 0.5), cmd(stop, "lost")], 0.0);
        assert_eq!(fake.calls(), ["load music/lost.ogg"]);
    }

    #[test]
    fn loading_again_replaces_the_track() {
        let mut fake = Fake::default();
        fake.ready.push("music/title.ogg".into());
        let mut audio = audio(&mut fake);
        audio.play(
            &mut fake,
            &[],
            &[cmd(load, "title"), cmd(start, "title")],
            0.0,
        );
        audio.play(&mut fake, &[], &[], 0.0);
        audio.play(&mut fake, &[], &[cmd(load, "title")], 0.0);
        assert_eq!(
            fake.calls(),
            [
                "load music/title.ogg",
                "play music/title.ogg 0.80 looped",
                "stop music/title.ogg",
                "load music/title.ogg",
            ]
        );
    }

    #[test]
    fn a_ready_track_not_started_is_freed_silently() {
        let mut fake = Fake::default();
        fake.ready.push("music/title.ogg".into());
        let mut audio = audio(&mut fake);
        audio.play(&mut fake, &[], &[cmd(load, "title")], 0.0);
        audio.play(
            &mut fake,
            &[],
            &[gain("title", 0.5), cmd(stop, "title")],
            0.0,
        );
        assert_eq!(fake.calls(), ["load music/title.ogg"]);
        assert!(audio.tracks.is_empty());
        // Commands for tracks that aren't there do nothing.
        audio.play(
            &mut fake,
            &[],
            &[cmd(start, "title"), gain("title", 1.0)],
            0.0,
        );
        let got = fake.calls();
        assert!(got.is_empty(), "{got:?}");
    }

    #[test]
    fn stop_all_silences_every_track() {
        let mut fake = Fake::default();
        fake.ready.push("music/title.ogg".into());
        let mut audio = audio(&mut fake);
        let cmds = [cmd(load, "title"), cmd(start, "title"), cmd(load, "sting")];
        audio.play(&mut fake, &[], &cmds, 0.0);
        audio.stop_all(&mut fake);
        assert!(audio.tracks.is_empty());
        assert_eq!(
            fake.calls(),
            [
                "load music/title.ogg",
                "load music/sting.ogg",
                "play music/title.ogg 0.80 looped",
                "stop music/title.ogg",
            ]
        );
        assert_eq!(audio.abandoned.len(), 1);
    }

    /// Ticket 0227: nothing is reported while the track loads; from the
    /// moment it starts, the seconds since; nothing after its stop.
    #[test]
    fn the_music_playing_is_reported_from_its_real_start() {
        let mut fake = Fake::default();
        let mut audio = audio(&mut fake);
        assert_eq!(audio.music_playing(10.0), None);
        let cmds = [cmd(load, "title"), cmd(start, "title")];
        audio.play(&mut fake, &[], &cmds, 10.0);
        audio.play(&mut fake, &[], &[], 11.0);
        assert_eq!(audio.music_playing(11.5), None, "still loading");
        fake.ready.push("music/title.ogg".into());
        assert_eq!(audio.music_playing(12.0), None, "loaded, not yet started");
        audio.play(&mut fake, &[], &[], 12.5);
        assert_eq!(audio.music_playing(12.5), Some(("title", 0.0)));
        assert_eq!(audio.music_playing(14.0), Some(("title", 1.5)));
        // A fade doesn't move it, and it keeps counting past the loop
        // (`ui` wraps it at the track's length).
        audio.play(&mut fake, &[], &[gain("title", 0.5)], 15.0);
        assert_eq!(audio.music_playing(100.0), Some(("title", 87.5)));
        // A clock that stepped back gives 0, not a negative time.
        assert_eq!(audio.music_playing(12.0), Some(("title", 0.0)));
        audio.play(&mut fake, &[], &[cmd(stop, "title")], 101.0);
        assert_eq!(audio.music_playing(101.0), None);
    }

    /// While the output hasn't taken a play, as one whose device wakes
    /// late, the clocks the player keeps from it wait at each frame: a track's
    /// seconds and a counted copy's end. They run from the frame that sees it taken,
    /// never from before it was heard, and the backend isn't asked again.
    #[test]
    fn the_clocks_of_a_play_wait_until_it_reaches_the_output() {
        let mut fake = Fake::default();
        fake.ready.push("music/title.ogg".into());
        let mut audio = audio(&mut fake);
        audio.take_warnings();
        fake.reached = Some(false);
        let copy = SoundRequest::sound("beep", 1.0).with_copy(CopyId::new(1));
        let start = [cmd(load, "title"), cmd(start, "title")];
        audio.play(&mut fake, &[copy], &start, 10.0);
        let ends = |audio: &Audio<Fake>| audio.copies.get(&CopyId::new(1)).map(|kept| kept.ends);
        audio.play(&mut fake, &[], &[], 11.0);
        assert_eq!(audio.music_playing(11.0), Some(("title", 0.0)), "unheard");
        assert_eq!(ends(&audio), Some(11.5), "its 500 ms from the latest frame");
        // Read before the next frame, as a game's frame reads it: still unheard.
        assert_eq!(
            audio.music_playing(11.2),
            Some(("title", 0.0)),
            "between frames"
        );
        fake.reached = Some(true);
        audio.play(&mut fake, &[], &[], 11.25);
        assert_eq!(audio.music_playing(11.25), Some(("title", 0.0)), "taken");
        assert_eq!(ends(&audio), Some(11.75), "from the frame that saw it");
        fake.reached = Some(false);
        audio.play(&mut fake, &[], &[], 11.5);
        assert_eq!(
            audio.music_playing(11.5),
            Some(("title", 0.25)),
            "not asked again"
        );
        assert_eq!(ends(&audio), Some(11.75), "it runs");
        audio.play(&mut fake, &[], &[], 11.75);
        assert_eq!(ends(&audio), None, "ended");
    }

    /// Of two tracks started a second apart, both waiting for the output, the later
    /// sounds, while they wait and once they are taken, though their clocks start at
    /// the same frame: a crossfade's new track wins as it would have.
    #[test]
    fn the_later_of_two_tracks_waiting_for_the_output_is_the_one_playing() {
        let mut fake = Fake::default();
        fake.ready
            .extend(["music/title.ogg".into(), "music/sting.ogg".into()]);
        let mut audio = audio(&mut fake);
        fake.reached = Some(false);
        audio.play(
            &mut fake,
            &[],
            &[cmd(load, "title"), cmd(start, "title")],
            10.0,
        );
        audio.play(
            &mut fake,
            &[],
            &[cmd(load, "sting"), cmd(start, "sting")],
            11.0,
        );
        audio.play(&mut fake, &[], &[], 12.0);
        assert_eq!(audio.music_playing(12.0), Some(("sting", 0.0)));
        fake.reached = Some(true);
        audio.play(&mut fake, &[], &[], 12.5);
        audio.play(&mut fake, &[], &[], 13.0);
        assert_eq!(audio.music_playing(13.0), Some(("sting", 0.5)));
    }

    /// A backend that can't say counts each clock from its play, as before.
    #[test]
    fn a_backend_that_cannot_say_counts_from_the_play() {
        let mut fake = Fake::default();
        fake.ready.push("music/title.ogg".into());
        let mut audio = audio(&mut fake);
        audio.play(
            &mut fake,
            &[],
            &[cmd(load, "title"), cmd(start, "title")],
            10.0,
        );
        audio.play(&mut fake, &[], &[], 11.0);
        assert_eq!(audio.music_playing(11.0), Some(("title", 1.0)));
    }

    #[test]
    fn a_loaded_track_is_reported_from_its_start_command() {
        let mut fake = Fake::default();
        fake.ready.push("music/sting.ogg".into());
        let mut audio = audio(&mut fake);
        audio.play(&mut fake, &[], &[cmd(load, "sting")], 1.0);
        assert_eq!(audio.music_playing(2.0), None, "ready, not asked to play");
        audio.play(&mut fake, &[], &[cmd(start, "sting")], 3.0);
        assert_eq!(audio.music_playing(3.25), Some(("sting", 0.25)));
        // Loading it again replaces the track: silence until it restarts.
        audio.play(&mut fake, &[], &[cmd(load, "sting")], 4.0);
        assert_eq!(audio.music_playing(4.5), None);
    }

    #[test]
    fn a_track_that_fails_to_load_is_never_reported() {
        let mut fake = Fake::default();
        fake.broken.push("music/lost.ogg".into());
        let mut audio = audio(&mut fake);
        let cmds = [cmd(load, "lost"), cmd(start, "lost")];
        audio.play(&mut fake, &[], &cmds, 1.0);
        audio.play(&mut fake, &[], &[], 2.0);
        assert_eq!(audio.music_playing(3.0), None);
    }

    /// As `MusicState` switches tracks: the new one loads during the fade,
    /// then the old one stops and the new one starts.
    #[test]
    fn after_a_switch_the_report_follows_the_new_track_once_it_starts() {
        let mut fake = Fake::default();
        fake.ready.push("music/title.ogg".into());
        let mut audio = audio(&mut fake);
        let cmds = [cmd(load, "title"), cmd(start, "title")];
        audio.play(&mut fake, &[], &cmds, 1.0);
        let fading = [cmd(load, "sting"), gain("title", 0.5)];
        audio.play(&mut fake, &[], &fading, 5.0);
        assert_eq!(audio.music_playing(5.25), Some(("title", 4.25)));
        // The fade ends before the new track has loaded: silence.
        let switch = [cmd(stop, "title"), cmd(start, "sting")];
        audio.play(&mut fake, &[], &switch, 5.5);
        assert_eq!(audio.music_playing(6.0), None);
        fake.ready.push("music/sting.ogg".into());
        audio.play(&mut fake, &[], &[], 7.0);
        assert_eq!(audio.music_playing(7.5), Some(("sting", 0.5)));
    }

    /// Should two tracks ever sound at once, the one that started last is
    /// reported, whichever its cue.
    #[test]
    fn of_two_tracks_the_one_started_last_is_reported() {
        for (first, second) in [("sting", "title"), ("title", "sting")] {
            let mut fake = Fake::default();
            fake.ready.push("music/title.ogg".into());
            fake.ready.push("music/sting.ogg".into());
            let mut audio = audio(&mut fake);
            let cmds = [cmd(load, first), cmd(load, second)];
            audio.play(&mut fake, &[], &cmds, 0.0);
            audio.play(&mut fake, &[], &[cmd(start, first)], 1.0);
            audio.play(&mut fake, &[], &[cmd(start, second)], 2.0);
            assert_eq!(audio.music_playing(2.5), Some((second, 0.5)));
        }
    }

    /// A track that fades in starts at its `Start`'s gain, loaded or not.
    #[test]
    fn a_start_at_gain_zero_plays_at_volume_zero() {
        let mut fake = Fake::default();
        fake.ready.push("music/sting.ogg".into());
        let mut audio = audio(&mut fake);
        let silent = MusicCommand::start("sting", 0.0);
        audio.play(&mut fake, &[], &[cmd(load, "sting"), silent], 0.0);
        audio.play(&mut fake, &[], &[gain("sting", 0.5)], 0.0);
        assert_eq!(
            fake.calls(),
            [
                "load music/sting.ogg",
                "play music/sting.ogg 0.00",
                "volume music/sting.ogg 0.50"
            ]
        );
        // Still loading: it starts at that gain once loaded.
        let silent = MusicCommand::start("title", 0.0);
        audio.play(&mut fake, &[], &[cmd(load, "title"), silent], 0.0);
        fake.ready.push("music/title.ogg".into());
        audio.play(&mut fake, &[], &[], 0.0);
        assert_eq!(
            fake.calls(),
            ["load music/title.ogg", "play music/title.ogg 0.00 looped"]
        );
    }

    /// A crossfade, as `MusicState` sends it: the two tracks play at once,
    /// their gains moving opposite ways, and the report follows the new
    /// one once it sounds.
    #[test]
    fn two_tracks_play_at_once_in_a_crossfade() {
        let mut fake = Fake::default();
        fake.ready.push("music/title.ogg".into());
        let mut audio = audio(&mut fake);
        let cmds = [cmd(load, "title"), cmd(start, "title")];
        audio.play(&mut fake, &[], &cmds, 1.0);
        let crossfade = [cmd(load, "sting"), MusicCommand::start("sting", 0.0)];
        audio.play(&mut fake, &[], &crossfade, 2.0);
        assert_eq!(audio.music_playing(2.5), Some(("title", 1.5)));
        fake.ready.push("music/sting.ogg".into());
        audio.play(&mut fake, &[], &[], 3.0);
        assert_eq!(audio.music_playing(3.5), Some(("sting", 0.5)));
        let halfway = [gain("title", 0.5), gain("sting", 0.5)];
        audio.play(&mut fake, &[], &halfway, 3.5);
        audio.play(
            &mut fake,
            &[],
            &[cmd(stop, "title"), gain("sting", 1.0)],
            4.0,
        );
        assert_eq!(
            fake.calls(),
            [
                "load music/title.ogg",
                "play music/title.ogg 0.80 looped",
                "load music/sting.ogg",
                "play music/sting.ogg 0.00",
                "volume music/title.ogg 0.40",
                "volume music/sting.ogg 0.50",
                "stop music/title.ogg",
                "volume music/sting.ogg 1.00",
            ]
        );
        assert_eq!(audio.music_playing(4.5), Some(("sting", 1.5)));
    }

    #[test]
    fn percent_is_a_factor() {
        assert!((percent(100) - 1.0).abs() < f32::EPSILON);
        assert!((percent(60) - 0.6).abs() < f32::EPSILON);
        assert!(percent(0).abs() < f32::EPSILON);
    }

    /// A backend of the required methods alone, as a new platform's first day
    /// is: every provided method is at its default.
    #[derive(Default)]
    struct Required {
        volumes: Vec<(u32, f32)>,
        plays: u32,
    }

    impl Backend for Required {
        type Sound = u8;
        type Loading = u8;
        type Playing = u32;

        fn load_sound(&mut self, _: &[u8]) -> impl Future<Output = Result<u8, String>> {
            core::future::ready(Ok(0))
        }

        fn load_music(&mut self, _: &str) -> u8 {
            0
        }

        fn poll_music(&mut self, _: &mut u8) -> Option<Result<u8, String>> {
            Some(Ok(0))
        }

        fn length(&self, _: &u8) -> Option<f64> {
            None
        }

        fn play(&mut self, _: &u8, _: f32, _: bool) -> u32 {
            self.plays += 1;
            self.plays
        }

        fn set_volume(&mut self, _: &u8, _: f32) {}

        fn stop(&mut self, _: &u8) {}

        fn set_playing_volume(&mut self, playing: &u32, volume: f32) {
            self.volumes.push((*playing, volume));
        }

        fn stop_playing(&mut self, _: u32) {}
    }

    /// The player of the tests' manifest on `backend`.
    fn loaded<B: Backend>(backend: &mut B) -> Player<B> {
        let (music, voice) = ("music".to_owned(), "voice".to_owned());
        let files = files();
        let mut player = block_on(Player::load(backend, manifest(), &files, music, voice));
        player.take_warnings();
        player
    }

    /// A handle, as a queue gives one.
    fn handle() -> SoundId {
        shuyi_ui::audio::AudioQueue::<Take>::default().start_sound("rain")
    }

    fn required() -> (Required, Player<Required>) {
        let mut backend = Required::default();
        let player = loaded(&mut backend);
        (backend, player)
    }

    /// Ticket 2203's FLAC fixture: 50 ms of stereo at 44.1 kHz.
    const FLAC: &[u8] = include_bytes!("../../../assets/tests/fixtures/formats/tone.flac");

    /// The files of a FLAC sound, `sfx/tone.flac`, and of a broken one.
    fn flac_files(file: &str) -> Bytes {
        match file {
            "sfx/tone.flac" => Some(Cow::Borrowed(FLAC)),
            "sfx/broken.flac" => Some(Cow::Borrowed(&FLAC[..40])),
            _ => None,
        }
    }

    #[test]
    fn a_flac_sound_reaches_the_backend_as_a_wav() {
        let files = Files::new(&flac_files, &shown, &|_: &str| false, "music");
        // The fake reads only a PCM WAV: 2,205 frames of two samples.
        let loaded = block_on(Fake::default().load_sound_file("sfx/tone.flac", &files));
        assert_eq!(loaded, Ok("wav4410".to_owned()));
        // A backend that takes anything never gets the broken one.
        let broken = block_on(Required::default().load_sound_file("sfx/broken.flac", &files));
        let why = broken.unwrap_err();
        assert!(why.starts_with("not a readable FLAC file: "), "{why}");
        // The player warns, as for any sound that doesn't load.
        let mut m = AudioManifest::default();
        let files_of = ["sfx/tone.flac", "sfx/broken.flac"].map(str::to_owned);
        let chime = SoundCue::new(files_of.to_vec(), 100, CreditRef::Own);
        m.sounds.insert("chime".into(), chime);
        let mut fake = Fake::default();
        let (music, voice) = ("music".into(), "voice".into());
        let mut audio = block_on(Audio::load(&mut fake, m, &files, music, voice));
        assert_eq!(
            audio.take_warnings(),
            [format!("sound \"chime\": bundle/sfx/broken.flac: {why}")]
        );
    }

    #[test]
    fn a_backend_that_says_nothing_of_late_files_waits_for_none() {
        let mut backend = Required::default();
        let (music, voice) = ("music".into(), "voice".into());
        let none = |_: &str| None;
        let files = Files::new(&none, &shown, &|_: &str| false, "music");
        let load = Audio::load(&mut backend, manifest(), &files, music, voice);
        let mut audio = block_on(load);
        assert_eq!(audio.take_warnings().len(), 6, "each file, at the load");
        assert_eq!(block_on(audio.load_waiting(&mut backend, &files, 0)), 0);
    }

    #[test]
    fn the_provided_methods_default_to_unsupported() {
        let mut backend = Required::default();
        assert_eq!(RATE_ONE, 65_536);
        assert_eq!(backend.pause(&1), Err(Unsupported));
        assert_eq!(backend.resume(&1), Err(Unsupported));
        assert_eq!(backend.set_rate(&0, RATE_ONE), Err(Unsupported));
        backend.warn("said nowhere");
        assert_eq!(
            Unsupported.to_string(),
            "this backend doesn't have this feature"
        );
        assert_eq!(
            block_on(backend.load_sound_file("nope", &files())),
            Err("not in the asset bundle".to_owned())
        );
        let samples = SharedSamples::new(added(4));
        assert_eq!(backend.add_sound(&samples), Err(Unsupported.to_string()));
        backend.remove_sound(0);
        assert_eq!(
            backend.reached(&1),
            None,
            "it can't say: clocks run from the play"
        );
    }

    #[test]
    fn a_backend_that_cant_add_a_sound_warns_and_plays_nothing() {
        let (mut backend, mut player) = required();
        let mut queue = shuyi_ui::audio::AudioQueue::<Take>::default();
        assert_eq!(queue.add_sound("tone", added(4)), Ok(()));
        queue.play_sound("tone");
        player.hear(&mut backend, &queue.take(), &[], 0.0);
        assert_eq!(backend.plays, 0);
        assert_eq!(
            player.take_warnings(),
            [
                "sound \"tone\": can't be added: this backend doesn't have this feature",
                "unknown sound cue \"tone\""
            ]
        );
    }

    /// The acceptance's backend: it pauses twice, warns once, naming the
    /// feature, and the sound is muted until it resumes.
    #[test]
    fn pausing_without_a_pause_warns_once_and_mutes_until_the_resume() {
        let (mut backend, mut player) = required();
        let start = SoundRequest::start(handle(), "rain", 1.0).with_pick(0, 50);
        player.play(&mut backend, &[start], &[], 0.0);
        for _ in 0..2 {
            player.play(&mut backend, &[SoundRequest::PauseSounds], &[], 0.0);
            player.play(&mut backend, &[SoundRequest::ResumeSounds], &[], 0.0);
        }
        assert_eq!(
            player.take_warnings(),
            ["this backend can't pause sounds: they are muted instead"]
        );
        assert_eq!(
            backend.volumes,
            [(1, 0.0), (1, 0.5), (1, 0.0), (1, 0.5)],
            "muted until each resume"
        );
        player.suspend(&mut backend);
        player.resume(&mut backend);
        assert_eq!(player.take_warnings(), [] as [String; 0]);
    }

    #[test]
    fn a_rate_without_a_rate_warns_once_and_plays_as_recorded() {
        let (mut backend, mut player) = required();
        player.set_rate(&mut backend, "beep", 2 * RATE_ONE);
        player.set_rate(&mut backend, "beep", RATE_ONE);
        player.set_rate(&mut backend, "nope", RATE_ONE);
        assert_eq!(
            player.take_warnings(),
            ["this backend can't change a sound's rate: it plays as recorded"]
        );
    }

    /// A device before the game has loaded plays nothing, and after it is
    /// the player, its warnings in the backend's log.
    #[test]
    fn the_device_is_the_player_once_the_game_has_loaded() {
        use crate::audio::Audio as _;
        let mut device = PlayerDevice::new(Fake::default());
        let requests = [SoundRequest::Sound {
            cue: "nope".to_owned(),
            volume: 1.0,
            variant: 0,
            cue_volume: 100,
            copy: CopyId::NONE,
        }];
        let half = levels(50, 50, 50);
        let frame = AudioFrame {
            requests: &requests,
            music: &[],
            gains: half.view(),
        };
        device.play(&frame, Millis(0));
        device.suspend();
        device.resume();
        device.stop_all();
        assert_eq!(device.music_playing(Millis(0)), None);
        assert!(format!("{device:?}").contains("loaded: false"));
        let player = audio(device.backend_mut());
        device.set_player(player);
        device.play(&frame, Millis(0));
        assert!(format!("{device:?}").contains("loaded: true"));
        let said = device.backend_mut().calls();
        let nope = "warn unknown sound cue \"nope\"".to_owned();
        assert!(said.contains(&nope), "{said:?}");
        let music = [cmd(load, "title"), cmd(start, "title")];
        device.backend_mut().ready.push("music/title.ogg".into());
        let frame = AudioFrame {
            requests: &[],
            music: &music,
            ..frame
        };
        device.play(&frame, Millis(1000));
        assert_eq!(device.music_playing(Millis(2000)), Some(("title", 1.0)));
        assert_eq!(device.voice_playing(Millis(2000)), None);
        let say = [SoundRequest::Voice {
            clip: "a.ogg".into(),
        }];
        device.play(
            &AudioFrame {
                requests: &say,
                ..frame
            },
            Millis(2000),
        );
        assert_eq!(device.voice_playing(Millis(2000)), Some("a.ogg"));
        device.set_voice_dir("voice/fr".to_owned());
        assert_eq!(device.voice_playing(Millis(2000)), None, "let go");
        device.backend_mut().calls();
        device.suspend();
        let said = device.backend_mut().calls();
        let muted = "volume music/title.ogg 0.00".to_owned();
        assert!(said.contains(&muted), "{said:?}");
        let warned = "warn this backend can't pause sounds: they are muted instead".to_owned();
        assert!(said.contains(&warned), "{said:?}");
        device.resume();
        let said = device.backend_mut().calls();
        let back = "volume music/title.ogg 0.40".to_owned();
        assert!(said.contains(&back), "{said:?}");
        device.stop_all();
        assert_eq!(device.music_playing(Millis(2000)), None);
    }

    /// A frame sends the gains every time: the same ones touch nothing
    /// playing, and a change of another group's leaves a sound alone.
    #[test]
    fn the_same_gain_again_leaves_a_started_sound_alone() {
        let mut fake = Fake::default();
        let mut audio = audio(&mut fake);
        let start_rain = SoundRequest::start(handle(), "rain", 1.0).with_pick(0, 50);
        audio.play(&mut fake, &[start_rain], &[], 0.0);
        fake.calls();
        audio.set_gains(&mut fake, levels(100, 100, 100).view());
        assert_eq!(fake.calls(), [] as [String; 0]);
        audio.set_gains(&mut fake, levels(50, 100, 50).view());
        assert_eq!(fake.calls(), [] as [String; 0]);
    }

    /// Gains over other groups (another game's menus' cues) are kept with
    /// their groups: a cue plays in the group the frame says.
    #[test]
    fn gains_over_other_groups_bring_their_groups() {
        use shuyi_ui::audio::AudioConfig;
        use shuyi_ui::audio::groups::UI;
        let mut fake = Fake::default();
        let mut audio = audio(&mut fake);
        let mut config = AudioConfig::DEFAULT;
        config.cursor_cue = "beep";
        let groups = SoundGroups::new(&config, &AudioManifest::default());
        let gains = GroupGains::full(&groups).with(&groups, UI, Gain::new(1024));
        audio.set_gains(&mut fake, Gains::new(&groups, &gains));
        audio.hear(&mut fake, &[sound("beep", 1.0)], &[], 0.0);
        assert_eq!(
            fake.calls(),
            ["play wav100 0.12"],
            "beep is a menu's cue there"
        );
    }

    /// A sound started with a handle and not paused comes back from a
    /// suspend at its level.
    #[test]
    fn a_started_sound_comes_back_from_a_suspend_at_its_level() {
        let mut fake = Fake::default();
        let mut audio = audio(&mut fake);
        audio.set_gains(&mut fake, levels(100, 50, 100).view());
        audio.play(
            &mut fake,
            &[SoundRequest::start(handle(), "rain", 1.0).with_pick(0, 50)],
            &[],
            0.0,
        );
        audio.suspend(&mut fake);
        fake.calls();
        audio.resume(&mut fake);
        assert_eq!(fake.calls(), ["volume #1 0.25"]);
    }

    /// The menus' sounds play in `ui`, under the sounds' group; another
    /// sound in `sfx`.
    #[test]
    fn a_menus_sound_plays_at_the_ui_groups_gain() {
        use shuyi_ui::audio::groups::UI;
        let mut fake = Fake::default();
        let mut m = manifest();
        let beep = m.sounds.get("beep").cloned();
        m.sounds.extend(beep.map(|b| ("ui_move".to_owned(), b)));
        let dirs = ("music".into(), "voice/en".into());
        let mut audio = block_on(Audio::load(&mut fake, m, &files(), dirs.0, dirs.1));
        let quiet = levels(100, 50, 100);
        let gains = quiet.gains.clone().with(&quiet.groups, UI, Gain::new(1024));
        audio.set_gains(&mut fake, Gains::new(&quiet.groups, &gains));
        audio.hear(
            &mut fake,
            &[sound("ui_move", 1.0), sound("beep", 1.0)],
            &[],
            0.0,
        );
        assert_eq!(fake.calls(), ["play wav100 0.12", "play wav100 0.25"]);
    }

    /// A loaded track starts at its cue's volume times its fade gain and the
    /// music's gain, and a fade multiplies with all of them.
    #[test]
    fn a_ready_track_starts_at_its_gain_and_a_fade_keeps_the_musics_gain() {
        let mut fake = Fake::default();
        fake.ready.push("music/title.ogg".into());
        let mut audio = audio(&mut fake);
        audio.set_gains(&mut fake, levels(50, 100, 100).view());
        audio.play(&mut fake, &[], &[cmd(load, "title")], 0.0);
        fake.calls();
        let start_half = MusicCommand::start("title", 0.5);
        audio.play(&mut fake, &[], &[start_half], 0.0);
        assert_eq!(fake.calls(), ["play music/title.ogg 0.20 looped"]);
        audio.play(&mut fake, &[], &[gain("title", 0.25)], 0.0);
        assert_eq!(fake.calls(), ["volume music/title.ogg 0.10"]);
    }

    /// The player on [`Fake`] with `intro` and `title` loaded and ready, the
    /// backend saying `looping` of a file with no region asked for.
    fn looping(looping: Option<Looping>) -> (Fake, Audio<Fake>) {
        let mut fake = Fake {
            looping,
            ..Fake::default()
        };
        fake.ready
            .extend(["music/intro.ogg".into(), "music/title.ogg".into()]);
        let mut audio = audio(&mut fake);
        audio.take_warnings();
        (fake, audio)
    }

    /// Where the music's clock is `at`.
    fn at(audio: &Audio<Fake>, at: f64) -> Option<f64> {
        audio.music_playing(at).map(|(_, secs)| secs)
    }

    /// Whether `secs` is `expected`, to well under a frame.
    fn near(secs: Option<f64>, expected: f64) -> bool {
        secs.is_some_and(|secs| (secs - expected).abs() < 1e-9)
    }

    /// Ticket 2397: the intro once, then round the region, however often.
    #[test]
    fn a_track_with_a_region_plays_its_intro_once_then_goes_round_it() {
        let (mut fake, mut audio) = looping(Some(Looping::Whole));
        let cmds = [cmd(load, "intro"), cmd(start, "intro")];
        audio.play(&mut fake, &[], &cmds, 10.0);
        let calls = fake.calls();
        assert!(
            calls.contains(&"loop music/intro.ogg Some((1000, 4000))".to_owned()),
            "{calls:?}"
        );
        assert!(
            calls.contains(&"play music/intro.ogg 1.00 looped".to_owned()),
            "{calls:?}"
        );
        for (secs, position) in [
            (0.0, 0.0),
            (0.999, 0.999),
            (1.0, 1.0),
            (3.999, 3.999),
            // Round from the end to the start, once.
            (4.0, 1.0),
            (4.5, 1.5),
            (6.999, 3.999),
            (7.0, 1.0),
            // A long way in: 333 times round and half a second.
            (4.0 + 3.0 * 333.0 + 0.5, 1.5),
        ] {
            let got = at(&audio, 10.0 + secs);
            assert!(near(got, position), "{secs}: {got:?}");
        }
        assert_eq!(audio.take_warnings(), [] as [String; 0]);
    }

    #[test]
    fn a_track_without_a_region_is_asked_for_its_files_and_goes_round_that() {
        // The backend found the file's own: 0.5 s to 1.5 s.
        let (mut fake, mut audio) = looping(Some(Looping::Region {
            start: 0.5,
            end: 1.5,
        }));
        audio.play(
            &mut fake,
            &[],
            &[cmd(load, "title"), cmd(start, "title")],
            0.0,
        );
        assert!(
            fake.calls()
                .contains(&"loop music/title.ogg None".to_owned())
        );
        assert!(near(at(&audio, 1.25), 1.25));
        assert!(near(at(&audio, 1.75), 0.75));
        assert!(near(at(&audio, 3.5), 0.5));
        // A track played once is never asked: it has nothing to go round.
        audio.play(
            &mut fake,
            &[],
            &[cmd(stop, "title"), cmd(load, "sting")],
            5.0,
        );
        fake.ready.push("music/sting.ogg".into());
        audio.play(&mut fake, &[], &[cmd(start, "sting")], 5.0);
        assert!(!fake.calls().iter().any(|call| call.starts_with("loop")));
        assert!(near(at(&audio, 8.0), 3.0));
    }

    #[test]
    fn a_files_region_past_the_cues_length_ends_there_for_the_clock() {
        // `title` is 60 s long; the file says its region runs to 60.001 s.
        let (mut fake, mut audio) = looping(Some(Looping::Region {
            start: 30.0,
            end: 60.001,
        }));
        audio.play(
            &mut fake,
            &[],
            &[cmd(load, "title"), cmd(start, "title")],
            0.0,
        );
        assert!(near(at(&audio, 59.999), 59.999));
        assert!(near(at(&audio, 60.0), 30.0));
        // An intro longer than the region is counted as it is, until the region's end.
        let (mut fake, mut audio) = looping(Some(Looping::Region {
            start: 30.0,
            end: 31.0,
        }));
        audio.play(
            &mut fake,
            &[],
            &[cmd(load, "title"), cmd(start, "title")],
            0.0,
        );
        assert!(near(at(&audio, 10.0), 10.0));
        assert!(near(at(&audio, 31.25), 30.25));
        // One that starts past the length isn't one the clock can follow.
        let (mut fake, mut audio) = looping(Some(Looping::Region {
            start: 60.0,
            end: 61.0,
        }));
        audio.play(
            &mut fake,
            &[],
            &[cmd(load, "title"), cmd(start, "title")],
            0.0,
        );
        assert!(near(at(&audio, 60.5), 60.5));
    }

    #[test]
    fn a_files_region_that_does_not_read_is_warned_of_naming_the_file() {
        let why = Looping::Unread("LOOPLENGTH is 0: a region has a frame at least".into());
        let (mut fake, mut audio) = looping(Some(why));
        audio.play(
            &mut fake,
            &[],
            &[cmd(load, "title"), cmd(start, "title")],
            0.0,
        );
        assert_eq!(
            audio.take_warnings(),
            [
                "music \"title\": music/title.ogg: LOOPLENGTH is 0: a region has a frame at least; it loops whole"
            ]
        );
        assert!(
            near(at(&audio, 70.0), 70.0),
            "ui wraps it at the whole length"
        );
    }

    /// A whole-file backend: the cue's region is warned of once, and the
    /// clock counts on as the whole track plays (`ui` wraps it at its length).
    #[test]
    fn a_backend_without_regions_loops_whole_and_warns_once() {
        let (mut fake, mut audio) = looping(None);
        audio.play(
            &mut fake,
            &[],
            &[cmd(load, "intro"), cmd(start, "intro")],
            0.0,
        );
        assert!(
            fake.calls()
                .contains(&"play music/intro.ogg 1.00 looped".to_owned())
        );
        let warned =
            ["this backend can't loop part of a track: a track with a loop region loops whole"];
        assert_eq!(audio.take_warnings(), warned);
        assert!(near(at(&audio, 5.0), 5.0));
        // Loaded again, and a track with no region: nothing more is said.
        audio.play(
            &mut fake,
            &[],
            &[cmd(load, "intro"), cmd(start, "intro")],
            6.0,
        );
        audio.play(
            &mut fake,
            &[],
            &[cmd(load, "title"), cmd(start, "title")],
            6.0,
        );
        assert_eq!(audio.take_warnings(), [] as [String; 0]);
    }

    /// Both tracks of a crossfade go round their own regions, and the clock
    /// follows the newest.
    #[test]
    fn both_tracks_of_a_crossfade_go_round_their_regions() {
        let (mut fake, mut audio) = looping(Some(Looping::Region {
            start: 0.5,
            end: 1.5,
        }));
        audio.play(
            &mut fake,
            &[],
            &[cmd(load, "intro"), cmd(start, "intro")],
            0.0,
        );
        assert!(near(at(&audio, 4.5), 1.5));
        let switch = [cmd(load, "title"), cmd(start, "title"), gain("intro", 0.5)];
        audio.play(&mut fake, &[], &switch, 5.0);
        assert_eq!(audio.music_playing(5.0).map(|(cue, _)| cue), Some("title"));
        assert!(near(at(&audio, 7.0), 1.0));
        audio.play(&mut fake, &[], &[cmd(stop, "title")], 7.0);
        // The old one went round on its own all along: 9 s in is 3 s.
        assert!(near(at(&audio, 9.0), 3.0));
    }

    /// A pause holds the clock; it goes on round the region from there.
    #[test]
    fn a_paused_track_holds_its_place_in_the_region() {
        let mut backend = Pausing::default();
        backend.inner.looping = Some(Looping::Whole);
        backend.inner.ready.push("music/intro.ogg".into());
        let mut player = loaded(&mut backend);
        let music = [cmd(load, "intro"), cmd(start, "intro")];
        player.play(&mut backend, &[], &music, 0.0);
        player.play(&mut backend, &[], &[], 5.0);
        player.suspend(&mut backend);
        let secs = |player: &Player<Pausing>, now| player.music_playing(now).map(|(_, s)| s);
        // 5 s in is 2 s: once round.
        assert!(near(secs(&player, 50.0), 2.0));
        player.resume(&mut backend);
        player.play(&mut backend, &[], &[], 50.0);
        // 5 s of it before, 2.5 s after: 7.5 s in is 1.5 s, twice round.
        assert!(near(secs(&player, 52.5), 1.5));
        assert_eq!(player.take_warnings(), [] as [String; 0]);
    }

    /// A backend that pauses: what a held playback does, by the numbers.
    #[derive(Default)]
    struct Pausing {
        inner: Fake,
        paused: Vec<u32>,
    }

    impl Backend for Pausing {
        type Sound = String;
        type Loading = String;
        type Playing = u32;

        fn load_sound(&mut self, bytes: &[u8]) -> impl Future<Output = Result<String, String>> {
            self.inner.load_sound(bytes)
        }

        fn load_music(&mut self, path: &str) -> String {
            self.inner.load_music(path)
        }

        fn poll_music(&mut self, loading: &mut String) -> Option<Result<String, String>> {
            self.inner.poll_music(loading)
        }

        fn length(&self, sound: &String) -> Option<f64> {
            self.inner.length(sound)
        }

        fn play(&mut self, sound: &String, volume: f32, looped: bool) -> u32 {
            self.inner.play(sound, volume, looped)
        }

        fn set_volume(&mut self, sound: &String, volume: f32) {
            self.inner.set_volume(sound, volume);
        }

        fn stop(&mut self, sound: &String) {
            self.inner.stop(sound);
        }

        fn set_playing_volume(&mut self, playing: &u32, volume: f32) {
            self.inner.set_playing_volume(playing, volume);
        }

        fn stop_playing(&mut self, playing: u32) {
            self.inner.stop_playing(playing);
        }

        fn set_loop_region(
            &mut self,
            sound: &String,
            region: Option<LoopRegion>,
        ) -> Result<Looping, Unsupported> {
            self.inner.set_loop_region(sound, region)
        }

        fn pause(&mut self, playing: &u32) -> Result<(), Unsupported> {
            self.paused.push(*playing);
            Ok(())
        }

        fn resume(&mut self, playing: &u32) -> Result<(), Unsupported> {
            self.paused.retain(|paused| paused != playing);
            Ok(())
        }
    }

    fn pausing() -> (Pausing, Player<Pausing>) {
        let mut backend = Pausing::default();
        backend.inner.ready.push("music/title.ogg".into());
        let player = loaded(&mut backend);
        (backend, player)
    }

    #[test]
    fn a_backend_that_pauses_holds_its_playbacks_and_their_clock() {
        let (mut backend, mut player) = pausing();
        let start_rain = SoundRequest::start(handle(), "rain", 1.0).with_pick(0, 50);
        let music = [cmd(load, "title"), cmd(start, "title")];
        player.play(&mut backend, &[start_rain], &music, 1.0);
        backend.inner.calls();
        player.play(&mut backend, &[], &[], 2.0);
        player.suspend(&mut backend);
        assert_eq!(backend.paused, [1, 2], "the sound and the track");
        // No fallback: nothing went silent by its volume.
        assert_eq!(backend.inner.calls(), [] as [String; 0]);
        // The clock holds at the frame before the suspend.
        assert_eq!(player.music_playing(50.0), Some(("title", 1.0)));
        player.resume(&mut backend);
        assert_eq!(backend.paused, [] as [u32; 0]);
        assert_eq!(player.music_playing(50.0), Some(("title", 1.0)));
        player.play(&mut backend, &[], &[], 50.0);
        assert_eq!(player.music_playing(51.5), Some(("title", 2.5)));
        assert_eq!(player.take_warnings(), [] as [String; 0]);
    }

    /// Paused by a menu and held by a suspend, a playback is paused once, and
    /// goes on only when neither holds it.
    #[test]
    fn a_menus_pause_and_a_suspend_hold_one_playback_once() {
        let (mut backend, mut player) = pausing();
        let start_rain = SoundRequest::start(handle(), "rain", 1.0).with_pick(0, 50);
        player.play(&mut backend, &[start_rain], &[], 0.0);
        player.play(&mut backend, &[SoundRequest::PauseSounds], &[], 0.0);
        assert_eq!(backend.paused, [1]);
        player.suspend(&mut backend);
        assert_eq!(backend.paused, [1], "not paused twice");
        player.play(&mut backend, &[SoundRequest::ResumeSounds], &[], 0.0);
        assert_eq!(backend.paused, [1], "still suspended");
        player.resume(&mut backend);
        assert_eq!(backend.paused, [] as [u32; 0]);
        // The other way round: paused by a menu during the suspend.
        player.suspend(&mut backend);
        assert_eq!(backend.paused, [1]);
        player.play(&mut backend, &[SoundRequest::PauseSounds], &[], 0.0);
        player.resume(&mut backend);
        assert_eq!(backend.paused, [1], "the menu holds it still");
        player.play(&mut backend, &[SoundRequest::ResumeSounds], &[], 0.0);
        assert_eq!(backend.paused, [] as [u32; 0]);
    }
}
