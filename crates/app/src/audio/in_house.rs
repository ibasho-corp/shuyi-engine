//! The sound device (ADR-0066, ADR-0075): the shared player's rules over `shuyi-sound`'s mixer and `shuyi-sound-out`'s output.
//!
//! The mixer stays on the game's thread until the first play, so that sounds loading
//! at the start go straight into its bank, and then moves to the callback, which only
//! ever applies what comes and mixes. From there:
//!
//! - **Commands** go as words through the mixer's own queue ([`Remote`]). A stop, a
//!   pause, a resume or a volume the queue has no room for, before a device's first
//!   callback, waits here and goes first once it has (`kept`).
//! - **Sounds and streams** go through a hand-over of boxes, which the callback fills
//!   in and sends back to be freed here: it allocates and frees nothing. This side
//!   names their places ([`Remote::reserve_sound`]), so nothing waits on the audio
//!   thread, and a play sent after its sound always finds it (`Inbox::apply_with`).
//!   A job that empties a place, refused while every box is away, waits here and goes
//!   once one comes back (`emptying`): a place is never lost to a late callback.
//! - **Music and voices** stream. A [`Feeding`] on a worker decodes ahead into a ring
//!   a track's length doesn't change. It loops by starting its decoder again, so a
//!   loop's way back is in the ring before the mix gets there; round a loop region,
//!   the decoder of an Ogg file seeks to the region's exact frame. A WAV, FLAC or MP3
//!   track streams the same way, and goes round a region by decoding from its start. In the browser there
//!   are no threads, and the feeding is done as the page asks for frames.
//!
//! **What the web hands the adapters.** A library's panic stops the program there, as
//! `wasm32-unknown-unknown` doesn't unwind. So a file of the game's goes to the
//! browser's own decoder first, which runs off the page's thread and refuses a corrupt
//! file with an error, and only a file it read goes on. A file that it reads and a
//! library panics on would still stop the program; the game's own files are all that
//! get here. The sounds a game starts with are asked about together, before any is
//! loaded (`vets`), as an answer takes a frame at least. A `.sfx.ron`, `.flac` or
//! `.mp3` sound is never asked about: it reaches the mixer as a WAV the engine wrote.

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, VecDeque};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use shuyi_assets::audio::{Files, LoopRegion, decode_to_wav};
use shuyi_platform::audio::player::{Backend, Looping};
use shuyi_sound::flac::FlacSource;
use shuyi_sound::mix::queue::{Inbox, Remote};
use shuyi_sound::mix::stream::{self, Feeder, LoopedRegion};
use shuyi_sound::mix::{
    Config, Full, Mixer, Params, Region, SharedPcm, SoundId, StreamId, UNITY, VoiceId,
};
use shuyi_sound::mp3::Mp3Source;
use shuyi_sound::vorbis::{SEEK_LEAD, VorbisSource};
use shuyi_sound::wav::WavSource;
use shuyi_sound::{Channels, Error, Limits, Pcm, PcmFormat, Source, read_all};
use shuyi_sound_out::{HandOut, HandTo, Output, OutputConfig, OutputError, handover};
use shuyi_ui::audio::{Samples, SharedSamples};

#[cfg(not(target_arch = "wasm32"))]
use super::pending::Pending;

mod kept;
use kept::Kept;
#[cfg(any(test, target_arch = "wasm32"))]
mod vets;

/// The most voices at once: what the cue rules let sound, while no manifest says.
const VOICES: usize = 32;
/// The most decoded sounds held, variants each counting.
const SOUNDS: usize = 1024;
/// The most tracks at once: a crossfade's two, a voice clip, and those on their way out.
const STREAMS: usize = 6;
/// The most commands waiting: more than a frame sends, by far.
const COMMANDS: usize = 1024;
/// How many hand-overs may be on their way at once.
const JOBS: usize = 64;
/// The frames a ring of decoded sound holds, ahead of the mix, however long the track
/// is: `mixer_memory` in `tools/sound-parity/budget.ron` holds the backend to it.
const FEED_FRAMES: usize = 4096;
/// The frames the callback is asked for at a time: on the web a block of `sound.js`'s
/// lead, which is what a sound waits to be heard there, so small.
const BLOCK_FRAMES: u32 = 256;
/// A volume change's ramp, in milliseconds: a step in a mix's level clicks.
const VOLUME_RAMP_MS: u64 = 8;
/// The mix's rate when the device isn't asked ([`ASKS_THE_RATE`]) or doesn't say:
/// the corpus's own.
const DEFAULT_RATE: u32 = 44_100;
/// Whether the backend asks the device its rate before it opens the output, on the
/// game's thread: not on Windows. There the answer is an audio client activated on
/// the device, which waits on a device asleep as its stream's build does: on a
/// Realtek laptop's S/PDIF output it held the game's thread 0.56 to 2.5 s after a
/// quiet minute, and 0.17 to 0.43 s warm, never within a frame. The
/// mix is then [`DEFAULT_RATE`]'s, fixed from its start, and WASAPI's shared-mode
/// stream takes it and converts to the device's itself (CPAL's output streams ask
/// for `AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM`). Elsewhere the device's own rate is
/// still asked: on macOS CPAL sets a device's own rate to what its stream asks, for
/// every program that plays on it, and neither there nor on Linux was a hold
/// measured.
const ASKS_THE_RATE: bool = !cfg!(windows);

/// What a play is told while a stop, a pause or a volume sent before it still
/// waits for room in the queue.
const QUEUE_FULL: &str = "the sound queue is full: a sound was skipped";

/// What a file of none of the kinds is told.
const UNREAD: &str = "not a readable OGG, WAV, FLAC or MP3 file";

/// What a file that isn't there is told, as [`Backend::load_sound_file`] does by default.
const ABSENT: &str = "not in the asset bundle";

/// A file's kind, from what it starts with: an asset kind's formats, not its name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Wav,
    Ogg,
    Flac,
    Mp3,
}

impl Kind {
    /// As `shuyi-assets`' formats sniff them: an MP3 file starts with an `ID3v2`
    /// tag, or a frame's sync (eleven bits set).
    fn of(bytes: &[u8]) -> Result<Self, String> {
        match bytes {
            [b'R', b'I', b'F', b'F', ..] => Ok(Self::Wav),
            [b'O', b'g', b'g', b'S', ..] => Ok(Self::Ogg),
            [b'f', b'L', b'a', b'C', ..] => Ok(Self::Flac),
            [b'I', b'D', b'3', ..] => Ok(Self::Mp3),
            [0xff, second, ..] if second & 0xe0 == 0xe0 => Ok(Self::Mp3),
            _ => Err(UNREAD.to_owned()),
        }
    }
}

/// `bytes` decoded whole, for the bank.
fn decode(bytes: &[u8]) -> Result<SharedPcm, String> {
    let limits = Limits::default();
    let pcm = match Kind::of(bytes)? {
        Kind::Wav => WavSource::new(bytes, &limits).and_then(|mut s| read_all(&mut s, &limits)),
        Kind::Ogg => VorbisSource::new(bytes, &limits).and_then(|mut s| read_all(&mut s, &limits)),
        Kind::Flac => FlacSource::new(bytes, &limits).and_then(|mut s| read_all(&mut s, &limits)),
        Kind::Mp3 => Mp3Source::new(bytes, &limits).and_then(|mut s| read_all(&mut s, &limits)),
    };
    pcm.map(SharedPcm::new).map_err(|e| e.to_string())
}

/// `samples` a game made, as the bank holds them: copied as they are.
fn pcm_of(samples: &Samples) -> Result<SharedPcm, String> {
    let limits = Limits::default();
    let format = Channels::from_count(u32::from(samples.channels()))
        .and_then(|channels| PcmFormat::new(samples.rate(), channels, &limits));
    let pcm = format.and_then(|format| Pcm::new(format, samples.samples().to_vec(), &limits));
    pcm.map(SharedPcm::new).map_err(|e| e.to_string())
}

/// `first`, and when it has a `region` every next pass round it from `open`, gapless
/// and in the ring before the mix gets there.
fn looping<S, F>(first: S, open: F, region: Option<Region>) -> Box<dyn Source + Send>
where
    S: Source + Send + 'static,
    F: FnMut() -> Result<S, Error> + Send + 'static,
{
    match region {
        Some(region) => Box::new(LoopedRegion::new(first, region, open)),
        None => Box::new(first),
    }
}

/// A long track's length is no limit here: it is never all in memory.
fn track_limits() -> Limits {
    Limits::DEFAULT.with_max_frames(u64::MAX)
}

/// A source of a track's bytes, decoding as it is asked, going round `region` if it
/// has one. An Ogg file's way round a region that starts far in is an exact seek,
/// so the intro isn't decoded again on the worker each time round:
/// decoding a long one would hold the ring up past what it holds. A FLAC or MP3
/// file's starts its decoder again, as a WAV file's does.
fn track_source(track: &Track, region: Option<Region>) -> Result<Box<dyn Source + Send>, String> {
    let limits = track_limits();
    let bytes = Arc::clone(&track.bytes);
    let failed = |e: Error| e.to_string();
    Ok(match track.kind {
        Kind::Wav => {
            let first = WavSource::new(Arc::clone(&bytes), &limits).map_err(failed)?;
            looping(
                first,
                move || WavSource::new(Arc::clone(&bytes), &limits),
                region,
            )
        }
        Kind::Flac => {
            let first = FlacSource::new(Arc::clone(&bytes), &limits).map_err(failed)?;
            looping(
                first,
                move || FlacSource::new(Arc::clone(&bytes), &limits),
                region,
            )
        }
        // `Track::new` read the length: a play and each time round skip the walk over
        // the frames that finds it, which on a long file without a LAME tag would hold
        // the worker up.
        Kind::Mp3 => {
            let first = Mp3Source::unscanned(Arc::clone(&bytes), &limits).map_err(failed)?;
            looping(
                first,
                move || Mp3Source::unscanned(Arc::clone(&bytes), &limits),
                region,
            )
        }
        Kind::Ogg => {
            let first = VorbisSource::new(Arc::clone(&bytes), &limits).map_err(failed)?;
            match region.filter(|region| region.start() > SEEK_LEAD) {
                Some(far) => Box::new(LoopedRegion::landing(first, far, move || {
                    VorbisSource::new_at(Arc::clone(&bytes), &limits, far.start())
                })),
                None => looping(
                    first,
                    move || VorbisSource::new(Arc::clone(&bytes), &limits),
                    region,
                ),
            }
        }
    })
}

/// A track read from its file, not playing. Its bytes are what it holds.
pub struct Track {
    /// Its file's name, which the probe says its stalls by.
    name: Arc<str>,
    bytes: Arc<[u8]>,
    kind: Kind,
    /// How long it plays, if it is an OGG, FLAC or MP3 file that says.
    length_ms: Option<u32>,
    /// Its frames a second.
    rate: u32,
    /// The loop region its file names (an Ogg file's `LOOPSTART` and `LOOPLENGTH`),
    /// or why that doesn't read.
    file_region: Result<Option<Region>, String>,
}

impl Track {
    /// `bytes`, of the file at `path`, as a track: a file whose headers don't read is
    /// an error now. Loop tags that don't read aren't: the track loops whole, and the
    /// player says why.
    fn new(path: &str, bytes: Vec<u8>) -> Result<Self, String> {
        let kind = Kind::of(&bytes)?;
        let limits = track_limits();
        let failed = |e: Error| e.to_string();
        // A FLAC or MP3 file's length is what its adapter reads, as `shuyi-assets`'
        // `track_length_ms` reads it, which only has it with its own features on.
        let said = |source: &dyn Source| {
            let format = source.format();
            (
                format.rate,
                source
                    .total_frames()
                    .and_then(|frames| length_ms(frames, format.rate)),
            )
        };
        let (rate, length_ms, file_region) = match kind {
            Kind::Wav => {
                let source = WavSource::new(&bytes[..], &limits).map_err(failed)?;
                (source.format().rate, None, Ok(None))
            }
            Kind::Ogg => {
                let source = VorbisSource::new(&bytes[..], &limits).map_err(failed)?;
                let length_ms = shuyi_assets::audio::ogg_length_ms(&bytes);
                let region = source.loop_region().map_err(failed);
                (source.format().rate, length_ms, region)
            }
            Kind::Flac => {
                let (rate, length_ms) =
                    said(&FlacSource::new(&bytes[..], &limits).map_err(failed)?);
                (rate, length_ms, Ok(None))
            }
            Kind::Mp3 => {
                let (rate, length_ms) = said(&Mp3Source::new(&bytes[..], &limits).map_err(failed)?);
                (rate, length_ms, Ok(None))
            }
        };
        Ok(Self {
            name: path.rsplit(['/', '\\']).next().unwrap_or(path).into(),
            bytes: bytes.into(),
            kind,
            length_ms,
            rate,
            file_region,
        })
    }

    /// Where `region`, in its frames, is in seconds.
    fn seconds(&self, region: Region) -> Looping {
        // Frames of a track, far below where a float stops counting them.
        #[allow(clippy::cast_precision_loss)]
        let secs = |frame: u64| frame as f64 / f64::from(self.rate);
        Looping::Region {
            start: secs(region.start()),
            end: secs(region.end()),
        }
    }
}

/// How long `frames` frames at `rate` play, in milliseconds to the nearest, as
/// `shuyi-assets` rounds a track's length; `None` if that doesn't fit.
fn length_ms(frames: u64, rate: u32) -> Option<u32> {
    let rate = u64::from(rate);
    let ms = frames.checked_mul(1000)?.checked_add(rate / 2)? / rate;
    u32::try_from(ms).ok()
}

/// A decoded sound in the bank, or a track.
pub enum Clip {
    /// A sound of the bank, with what is playing it.
    Effect {
        id: SoundId,
        rate: Cell<u32>,
        voices: RefCell<Vec<VoiceId>>,
    },
    /// A music track or a voice clip, with its playback.
    Stream {
        track: Track,
        rate: Cell<u32>,
        voice: Cell<Option<VoiceId>>,
        /// The region a looped play goes round: `None` for the whole track.
        region: Cell<Option<Region>>,
    },
}

impl Clip {
    /// The sound at `id` in the bank, at its own rate and with nothing playing it.
    const fn effect(id: SoundId) -> Self {
        Self::Effect {
            id,
            rate: Cell::new(shuyi_sound::mix::RATE_ONE),
            voices: RefCell::new(Vec::new()),
        }
    }

    fn rate(&self) -> &Cell<u32> {
        match self {
            Self::Effect { rate, .. } | Self::Stream { rate, .. } => rate,
        }
    }
}

/// What goes to the audio thread in a box, and comes back holding what is to be freed.
enum Job {
    /// The mixer itself, at the first play; back comes an empty box.
    Start(Option<Box<(Mixer, Inbox)>>),
    /// A sound for its place; back comes what was there.
    Sound(SoundId, Option<SharedPcm>),
    /// A stream for its slot; back comes what was there.
    Stream(StreamId, Option<Box<dyn Source + Send>>),
    /// Takes a stream out of its slot: back it comes.
    Take(StreamId, Option<Box<dyn Source + Send>>),
    /// Takes a sound out of its place in the bank, stopping what plays it: back it
    /// comes.
    Unsound(SoundId, Option<SharedPcm>),
}

impl Job {
    /// Does it, with no allocation and nothing freed.
    fn run(&mut self, mixer: &mut Mixer) {
        match self {
            Self::Start(_) => {}
            Self::Sound(id, pcm) => {
                if let Some(new) = pcm.take() {
                    *pcm = mixer.put_sound(*id, new);
                }
            }
            Self::Stream(id, source) => {
                if let Some(new) = source.take() {
                    *source = mixer.put_stream(*id, new);
                }
            }
            Self::Take(id, source) => *source = mixer.take_stream(*id),
            Self::Unsound(id, pcm) => *pcm = mixer.remove_sound(*id),
        }
    }
}

/// What the callback owns. Nothing here allocates, frees, waits or reads a file.
struct AudioSide {
    seated: Option<Box<(Mixer, Inbox)>>,
    jobs: HandOut<Job>,
    back: HandTo<Job>,
    /// On the web the page's one thread does the decoders' work too.
    #[cfg(target_arch = "wasm32")]
    feeding: Feedings,
    /// When a command last reached the mix, for the probe's measure of latency.
    #[cfg(all(feature = "sound-probe", not(target_arch = "wasm32")))]
    reached: Arc<Reached>,
}

/// Runs what came, and sends each box back to be freed where that may be done.
fn run_jobs(jobs: &mut HandOut<Job>, back: &mut HandTo<Job>, mixer: &mut Mixer) {
    while let Some(mut job) = jobs.take() {
        job.run(mixer);
        // Room for everything on its way, by `JOBS`. If it ever weren't, a leak is
        // what the audio thread can afford and a free isn't.
        if let Err(job) = back.send(job) {
            std::mem::forget(job);
        }
    }
}

impl AudioSide {
    fn fill(&mut self, out: &mut [i16]) {
        #[cfg(target_arch = "wasm32")]
        self.feeding.step();
        // The mixer's own box comes first, and what came after it runs below.
        while self.seated.is_none() {
            let Some(mut job) = self.jobs.take() else {
                break;
            };
            if let Job::Start(seated) = &mut *job {
                self.seated = seated.take();
            }
            if let Err(job) = self.back.send(job) {
                std::mem::forget(job);
            }
        }
        let Some(seated) = &mut self.seated else {
            out.fill(0);
            return;
        };
        let (mixer, inbox) = &mut **seated;
        let (jobs, back) = (&mut self.jobs, &mut self.back);
        #[cfg(all(feature = "sound-probe", not(target_arch = "wasm32")))]
        let reached = &self.reached;
        inbox.apply_with(mixer, |mixer| {
            run_jobs(jobs, back, mixer);
            #[cfg(all(feature = "sound-probe", not(target_arch = "wasm32")))]
            reached.stamp();
        });
        run_jobs(jobs, back, mixer);
        mixer.render(out);
        #[cfg(all(feature = "sound-probe", not(target_arch = "wasm32")))]
        self.reached.peak(out);
    }
}

/// What a track's feeding went through: its file's name, the frames a
/// mix waited on its ring, and the fewest frames the ring held when the worker came
/// round, its margin, if it came round after the first fill.
#[cfg_attr(
    not(any(test, all(feature = "sound-probe", not(target_arch = "wasm32")))),
    allow(dead_code)
)]
type TrackStats = (String, u64, Option<usize>);

/// A worker's decoding of one track into its ring.
struct Feeding {
    feeder: Feeder,
    source: Box<dyn Source + Send>,
    stop: Arc<AtomicBool>,
    /// The track's file's name.
    #[cfg_attr(
        not(any(test, all(feature = "sound-probe", not(target_arch = "wasm32")))),
        allow(dead_code)
    )]
    track: Arc<str>,
    /// The frames the ring holds when it is full.
    capacity: usize,
    /// Whether the ring has been filled once: until then, it is empty because
    /// nothing was written yet, not because the mix caught up.
    filled: bool,
    /// The fewest frames the ring held when the worker came round to it.
    lowest: Option<usize>,
}

impl Feeding {
    fn new(
        feeder: Feeder,
        source: Box<dyn Source + Send>,
        stop: Arc<AtomicBool>,
        track: Arc<str>,
    ) -> Self {
        Self {
            capacity: feeder.room(),
            feeder,
            source,
            stop,
            track,
            filled: false,
            lowest: None,
        }
    }

    /// Tops the ring up: whether there is more to do, later. A file that goes wrong
    /// partway ends there, and says so. What the ring still held before is the
    /// margin the worker kept.
    fn step(&mut self, problems: &Mutex<Vec<String>>) -> bool {
        if self.stop.load(Ordering::Acquire) {
            return false;
        }
        if self.filled {
            let held = self.capacity.saturating_sub(self.feeder.room());
            self.lowest = Some(self.lowest.map_or(held, |lowest| lowest.min(held)));
        }
        self.filled = true;
        match self.feeder.fill_from(&mut self.source) {
            Ok(_) => !self.feeder.is_closed(),
            Err(error) => {
                self.feeder.close();
                problems
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .push(format!("a track stopped partway: {error}"));
                false
            }
        }
    }

    #[cfg_attr(
        not(any(test, all(feature = "sound-probe", not(target_arch = "wasm32")))),
        allow(dead_code)
    )]
    fn stats(&self) -> TrackStats {
        let track = self.track.to_string();
        (track, self.feeder.underrun_frames(), self.lowest)
    }
}

/// Every track being decoded, on the worker's side.
#[derive(Clone, Default)]
struct Feedings {
    list: Arc<Mutex<Vec<Feeding>>>,
    problems: Arc<Mutex<Vec<String>>>,
    /// Whether the worker's thread runs above the game's: only the
    /// probe asks.
    #[cfg_attr(
        not(all(feature = "sound-probe", not(target_arch = "wasm32"))),
        allow(dead_code)
    )]
    raised: Arc<AtomicBool>,
    /// What the feedings done with went through, until the probe asks.
    #[cfg(all(feature = "sound-probe", not(target_arch = "wasm32")))]
    ended: Arc<Mutex<Vec<TrackStats>>>,
}

impl Feedings {
    fn add(&self, feeding: Feeding) {
        self.list
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(feeding);
    }

    /// Tops up each ring, and lets go of those done with.
    fn step(&self) {
        // Only the game's thread adds, and only briefly; a turn missed comes round.
        if let Ok(mut list) = self.list.try_lock() {
            list.retain_mut(|feeding| {
                let more = feeding.step(&self.problems);
                if !more {
                    self.retire(feeding);
                }
                more
            });
        }
    }

    /// Keeps what `feeding` went through for the probe, as it goes: natively only,
    /// where this is the worker's thread, never the audio thread's.
    #[cfg_attr(
        not(all(feature = "sound-probe", not(target_arch = "wasm32"))),
        allow(clippy::unused_self)
    )]
    fn retire(&self, feeding: &Feeding) {
        #[cfg(all(feature = "sound-probe", not(target_arch = "wasm32")))]
        self.ended
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(feeding.stats());
        #[cfg(not(all(feature = "sound-probe", not(target_arch = "wasm32"))))]
        let _ = feeding;
    }

    /// Each track since the last ask: those done with, then those being fed.
    #[cfg(all(feature = "sound-probe", not(target_arch = "wasm32")))]
    fn stats(&self) -> Vec<TrackStats> {
        let list = self.list.lock().unwrap_or_else(PoisonError::into_inner);
        let mut all =
            std::mem::take(&mut *self.ended.lock().unwrap_or_else(PoisonError::into_inner));
        all.extend(list.iter().map(Feeding::stats));
        all
    }

    /// Each track being fed now, leaving what the next [`stats`](Self::stats) says.
    #[cfg(all(feature = "sound-probe", not(target_arch = "wasm32")))]
    fn feeding_now(&self) -> Vec<TrackStats> {
        let list = self.list.lock().unwrap_or_else(PoisonError::into_inner);
        list.iter().map(Feeding::stats).collect()
    }

    fn take_problems(&self) -> Vec<String> {
        std::mem::take(&mut *self.problems.lock().unwrap_or_else(PoisonError::into_inner))
    }
}

/// The worker thread: it keeps every ring topped up until told to stop.
#[cfg(not(target_arch = "wasm32"))]
struct Worker {
    stop: Arc<AtomicBool>,
    thread: Option<std::thread::JoinHandle<()>>,
}

#[cfg(not(target_arch = "wasm32"))]
impl Worker {
    fn start(feedings: Feedings) -> Self {
        // A tenth of a ring: the mix can't catch it up from there.
        let period = std::time::Duration::from_millis(10);
        let stop = Arc::new(AtomicBool::new(false));
        let stopping = Arc::clone(&stop);
        let thread = std::thread::Builder::new()
            .name("sound-feed".to_owned())
            .spawn(move || {
                // Above the game's thread and below the output's (ticket 3320): a
                // turn that waits for a core past what the ring holds stalls the
                // track, and its decoding never keeps the mix waiting.
                let raised = shuyi_sound_out::raise_worker();
                feedings.raised.store(raised, Ordering::Release);
                while !stopping.load(Ordering::Acquire) {
                    feedings.step();
                    std::thread::sleep(period);
                }
            })
            .ok();
        Self { stop, thread }
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl Drop for Worker {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// A stream playing: what ends its feeding, and takes it away, when its voice has ended.
struct Live {
    voice: VoiceId,
    stream: StreamId,
    stop: Arc<AtomicBool>,
}

/// The mixer, the way to it and what feeds it.
struct Engine {
    remote: Remote,
    /// The mixer, until the first play.
    here: Option<Box<(Mixer, Inbox)>>,
    jobs: HandTo<Job>,
    back: HandOut<Job>,
    /// How many boxes are away.
    away: usize,
    /// What the queue refused, sent first once it has room.
    kept: kept::Queue<VoiceId>,
    /// Jobs that empty a place, refused while every box was away: given again,
    /// oldest first, until they go. Each place has at most one, so they are at most
    /// [`STREAMS`] and [`SOUNDS`] together.
    emptying: VecDeque<Job>,
    live: VecDeque<Live>,
    feedings: Feedings,
    #[cfg(not(target_arch = "wasm32"))]
    _worker: Worker,
    /// Dropped first: the callback stops before what it uses goes.
    output: Option<Output>,
    #[cfg(all(feature = "sound-probe", not(target_arch = "wasm32")))]
    reached: Arc<Reached>,
    /// When the output was asked to open: what its firsts are counted from.
    #[cfg(all(feature = "sound-probe", not(target_arch = "wasm32")))]
    opened: std::time::Instant,
    /// How long the game's thread waited on the device's rate, and on the output's
    /// open, as the engine was made.
    #[cfg(all(feature = "sound-probe", not(target_arch = "wasm32")))]
    holds: (std::time::Duration, std::time::Duration),
}

/// Makes the mixer and its two sides, with no output yet.
fn sides(rate: u32) -> (Engine, AudioSide) {
    let config = Config::new(rate, Channels::Stereo, VOICES)
        .with_sounds(SOUNDS)
        .with_streams(STREAMS);
    let mixer = Mixer::new(config);
    let (remote, inbox) = mixer.remote(COMMANDS);
    let (to_audio, from_game) = handover(JOBS);
    let (to_game, from_audio) = handover(JOBS);
    let feedings = Feedings::default();
    #[cfg(all(feature = "sound-probe", not(target_arch = "wasm32")))]
    let reached = Arc::new(Reached::default());
    let side = AudioSide {
        seated: None,
        jobs: from_game,
        back: to_game,
        #[cfg(target_arch = "wasm32")]
        feeding: feedings.clone(),
        #[cfg(all(feature = "sound-probe", not(target_arch = "wasm32")))]
        reached: Arc::clone(&reached),
    };
    let engine = Engine {
        remote,
        here: Some(Box::new((mixer, inbox))),
        jobs: to_audio,
        back: from_audio,
        away: 0,
        kept: kept::Queue::default(),
        emptying: VecDeque::new(),
        live: VecDeque::new(),
        #[cfg(not(target_arch = "wasm32"))]
        _worker: Worker::start(feedings.clone()),
        feedings,
        output: None,
        #[cfg(all(feature = "sound-probe", not(target_arch = "wasm32")))]
        reached,
        #[cfg(all(feature = "sound-probe", not(target_arch = "wasm32")))]
        opened: std::time::Instant::now(),
        #[cfg(all(feature = "sound-probe", not(target_arch = "wasm32")))]
        holds: Default::default(),
    };
    (engine, side)
}

/// `command`, through the mixer's queue.
fn deliver(remote: &Remote, command: Kept<VoiceId>) -> Result<(), Full> {
    match command {
        Kept::Stop(voice) => remote.stop(voice),
        Kept::Pause(voice) => remote.pause(voice),
        Kept::Resume(voice) => remote.resume(voice),
        Kept::Fade(voice, volume, millis) => remote.fade_to(voice, volume, millis),
    }
}

impl Engine {
    /// Sends `command` after what was kept, or keeps it while the queue has no
    /// room: a stop the game sent is never lost to a device that wakes late.
    fn send(&mut self, command: Kept<VoiceId>) {
        let remote = &self.remote;
        self.kept.send(command, |command| deliver(remote, command));
    }

    /// Sends what was kept, as far as the queue has room: whether nothing is kept
    /// now.
    fn flush(&mut self) -> bool {
        let remote = &self.remote;
        self.kept.flush(|command| deliver(remote, command))
    }

    /// Whether a play may go: not while a command sent before it is still kept,
    /// which the play would overtake, as the queue may find room in between.
    fn may_play(&mut self) -> Result<(), String> {
        if self.flush() {
            Ok(())
        } else {
            Err(QUEUE_FULL.to_owned())
        }
    }

    /// Hands `job` over, or does it here while the mixer is here. With every box
    /// away it is refused, and back it comes.
    fn give(&mut self, mut job: Job) -> Result<(), Job> {
        if let Some(here) = &mut self.here {
            job.run(&mut here.0);
            self.done(&job);
            return Ok(());
        }
        self.collect();
        if self.away >= JOBS {
            return Err(job);
        }
        match self.jobs.send(Box::new(job)) {
            Ok(()) => {
                self.away += 1;
                Ok(())
            }
            Err(job) => Err(*job),
        }
    }

    /// Gives `job`, which empties a place, after those kept before it, or keeps it
    /// until a box comes back: its place is freed when it does (`done`), however
    /// late, and never lost.
    fn empty(&mut self, job: Job) {
        self.emptying.push_back(job);
        self.give_emptying();
    }

    /// Gives the jobs that empty a place kept, oldest first, until one is refused.
    fn give_emptying(&mut self) {
        while let Some(job) = self.emptying.pop_front() {
            if let Err(job) = self.give(job) {
                self.emptying.push_front(job);
                return;
            }
        }
    }

    /// Frees what has come back, and the places of the streams taken out.
    fn collect(&mut self) {
        while let Some(job) = self.back.take() {
            self.away = self.away.saturating_sub(1);
            self.done(&job);
        }
    }

    /// Frees the place a job emptied, now that the mixer has.
    fn done(&mut self, job: &Job) {
        match *job {
            Job::Take(stream, _) => self.remote.release_stream(stream),
            Job::Unsound(sound, _) => self.remote.release_sound(sound),
            Job::Start(_) | Job::Sound(..) | Job::Stream(..) => {}
        }
    }

    /// The mixer goes to the callback: from here commands reach it.
    fn seat(&mut self) {
        if let Some(here) = self.here.take()
            && self.jobs.send(Box::new(Job::Start(Some(here)))).is_ok()
        {
            self.away += 1;
        }
    }

    /// Ends the feeding of each stream whose voice has ended, and takes it away.
    fn sweep(&mut self) {
        for _ in 0..self.live.len() {
            let Some(live) = self.live.pop_front() else {
                break;
            };
            if self.remote.is_playing(live.voice) {
                self.live.push_back(live);
                continue;
            }
            live.stop.store(true, Ordering::Release);
            self.empty(Job::Take(live.stream, None));
        }
    }
}

/// `volume`, 0–1, as the mixer's.
fn level(volume: f32) -> u16 {
    let scaled = (volume.clamp(0.0, 1.0) * f32::from(UNITY)).round();
    // Between 0 and `UNITY`, which fits.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let level = scaled as u16;
    level
}

/// The rate the sound gates record at, which their probe mixes at so that nothing
/// resamples what they compare: `SHUYI_SOUND_PROBE_RATE`, set by
/// `capture.py` where the system's own default isn't the sink's.
#[cfg(all(feature = "sound-probe", not(target_arch = "wasm32")))]
fn probe_rate() -> Option<u32> {
    std::env::var("SHUYI_SOUND_PROBE_RATE").ok()?.parse().ok()
}

/// No rate but the system's, outside the probe.
#[cfg(not(all(feature = "sound-probe", not(target_arch = "wasm32"))))]
const fn probe_rate() -> Option<u32> {
    None
}

/// How long the game's thread is held as the engine is made: on the device's rate,
/// then on the output's open. Counted for the probe alone.
#[cfg(all(feature = "sound-probe", not(target_arch = "wasm32")))]
struct Holds {
    start: std::time::Instant,
    rated: Option<std::time::Instant>,
}

#[cfg(all(feature = "sound-probe", not(target_arch = "wasm32")))]
impl Holds {
    fn start() -> Self {
        Self {
            start: std::time::Instant::now(),
            rated: None,
        }
    }

    /// The rate is known.
    fn rated(self) -> Self {
        Self {
            rated: Some(std::time::Instant::now()),
            ..self
        }
    }

    /// The output opened: both holds go to `engine`.
    fn opened(self, engine: &mut Engine) {
        let rated = self.rated.unwrap_or(self.start);
        engine.holds = (rated - self.start, rated.elapsed());
    }
}

/// Nothing counted outside the probe.
#[cfg(not(all(feature = "sound-probe", not(target_arch = "wasm32"))))]
struct Holds;

#[cfg(not(all(feature = "sound-probe", not(target_arch = "wasm32"))))]
impl Holds {
    const fn start() -> Self {
        Self
    }

    const fn rated(self) -> Self {
        self
    }

    #[allow(clippy::unused_self)]
    const fn opened(self, _: &mut Engine) {}
}

/// Plays through the mixer, which it opens with the first sound.
#[derive(Default)]
pub struct InHouse {
    engine: Option<Engine>,
    /// Whether a frame of the player's is open: its commands are held back until
    /// it closes, so that what it starts starts at one block.
    framing: bool,
    /// The place in the bank of each sound file loaded, by its name: the cues that
    /// name one file share it. Never a sound the game made at run time, whose place
    /// is given back when it is removed.
    banked: BTreeMap<String, SoundId>,
    /// What the browser said of the sound files it was asked about.
    #[cfg(any(test, target_arch = "wasm32"))]
    vets: vets::Vets,
    /// Why the output discards, for the probe's log, which has no logger.
    #[cfg(all(feature = "sound-probe", not(target_arch = "wasm32")))]
    silent_because: Option<String>,
    #[cfg(test)]
    said: Vec<String>,
    /// What a test opens in place of the system's output, and the rate it asks.
    #[cfg(test)]
    open_with: Option<(u32, TestOpen)>,
}

/// How a test opens an output for the backend: from the config and the callback.
#[cfg(test)]
type TestOpen = Box<
    dyn FnMut(OutputConfig, Box<dyn FnMut(&mut [i16]) + Send>) -> (Output, Option<OutputError>),
>;

impl InHouse {
    /// Says a problem in the log, as the player's are.
    #[cfg_attr(not(test), allow(clippy::unused_self))]
    fn say(&mut self, line: &str) {
        #[cfg(test)]
        self.said.push(line.to_owned());
        log::warn!(target: "audio", "{line}");
    }

    /// Says once why the output discards: it wouldn't open, or it gave its device up.
    fn silent(&mut self, problem: &OutputError) {
        self.say(&format!("the game runs silent: {problem}"));
        #[cfg(all(feature = "sound-probe", not(target_arch = "wasm32")))]
        {
            self.silent_because = Some(problem.to_string());
        }
    }

    /// The engine, opened on the system's output, or an output that discards: no
    /// sound, and one line to say so, rather than a crash.
    fn engine(&mut self) -> &mut Engine {
        if self.engine.is_none() {
            let held = Holds::start();
            #[cfg(test)]
            let asked = self.open_with.as_ref().map(|(rate, _)| *rate);
            #[cfg(not(test))]
            let asked = None;
            let rate = asked
                .or_else(probe_rate)
                .or_else(|| ASKS_THE_RATE.then(Output::preferred_rate).flatten())
                .unwrap_or(DEFAULT_RATE);
            let held = held.rated();
            let (mut engine, mut side) = sides(rate);
            let config = OutputConfig::new(rate, Channels::Stereo, BLOCK_FRAMES);
            let fill = move |out: &mut [i16]| side.fill(out);
            #[cfg(test)]
            let (output, problem) = match &mut self.open_with {
                Some((_, open)) => open(config, Box::new(fill)),
                None => Output::open_or_null(config, fill),
            };
            #[cfg(not(test))]
            let (output, problem) = Output::open_or_null(config, fill);
            held.opened(&mut engine);
            if let Some(problem) = problem {
                self.silent(&problem);
            }
            engine.output = Some(output);
            if self.framing {
                engine.remote.hold();
            }
            self.engine = Some(engine);
        }
        match &mut self.engine {
            Some(engine) => engine,
            None => unreachable!("made above"),
        }
    }

    /// Puts `bytes`, decoded, in the bank.
    fn load_effect(&mut self, bytes: &[u8]) -> Result<Clip, String> {
        self.effect(decode(bytes)?)
    }

    /// `pcm` in the bank, as a sound to play.
    fn effect(&mut self, pcm: SharedPcm) -> Result<Clip, String> {
        let engine = self.engine();
        let id = engine
            .remote
            .reserve_sound()
            .map_err(|_| "the bank of sounds is full".to_owned())?;
        if engine.give(Job::Sound(id, Some(pcm))).is_err() {
            engine.remote.release_sound(id);
            return Err("the sound queue is full".to_owned());
        }
        Ok(Clip::effect(id))
    }

    /// The sound file `file`, if it needn't be read: from its place in the bank, which
    /// the cues that name one file share, each with a rate and voices of its own; or
    /// as the browser answered about it, from the very bytes it was asked about.
    fn load_known(&mut self, file: &str) -> Option<Result<Clip, String>> {
        if let Some(id) = self.banked.get(file) {
            return Some(Ok(Clip::effect(*id)));
        }
        #[cfg(not(any(test, target_arch = "wasm32")))]
        {
            None
        }
        #[cfg(any(test, target_arch = "wasm32"))]
        Some(match self.vets.take(file)? {
            vets::Answer::Read(bytes) => {
                let loaded = self.bank_file(file, &bytes);
                if loaded.is_err() {
                    self.vets.put_back(file, bytes);
                }
                loaded
            }
            vets::Answer::Refused => Err(UNREAD.to_owned()),
            vets::Answer::Absent => Err(ABSENT.to_owned()),
        })
    }

    /// Puts the sound file `file`, which holds `bytes`, in the bank.
    fn bank_file(&mut self, file: &str, bytes: &[u8]) -> Result<Clip, String> {
        let clip = match decode_to_wav(file, bytes) {
            Some(wav) => self.load_effect(&wav?)?,
            None => self.load_effect(bytes)?,
        };
        if let Clip::Effect { id, .. } = &clip {
            self.banked.insert(file.to_owned(), *id);
        }
        Ok(clip)
    }

    /// Asks the browser about each of the sound files `names` that needs its word.
    #[cfg(target_arch = "wasm32")]
    pub(crate) fn ask_sounds<'a>(
        &mut self,
        names: impl IntoIterator<Item = &'a str>,
        files: &Files<'_>,
    ) {
        self.vets.ask(names, files, &mut web::Page);
    }

    /// Takes what the browser answered: whether it still has a sound file to answer
    /// about.
    #[cfg(target_arch = "wasm32")]
    pub(crate) fn sounds_pending(&mut self, files: &Files<'_>) -> bool {
        self.vets.poll(files, &mut web::Page);
        self.vets.pending()
    }

    /// Starts `track` from its first frame: its stream in the ring and the mixer, its
    /// first frames decoded, so that it starts when asked.
    fn start_stream(
        &mut self,
        track: &Track,
        params: Params,
        region: Option<Region>,
    ) -> Result<VoiceId, String> {
        let source = track_source(track, region)?;
        let engine = self.engine();
        engine.may_play()?;
        engine.seat();
        let (feeder, feed) = stream::feed(source.format(), FEED_FRAMES);
        let stream = engine
            .remote
            .reserve_stream()
            .map_err(|_| "no stream is free".to_owned())?;
        if engine
            .give(Job::Stream(stream, Some(Box::new(feed))))
            .is_err()
        {
            engine.remote.release_stream(stream);
            return Err("the sound queue is full".to_owned());
        }
        let stop = Arc::new(AtomicBool::new(false));
        let mut feeding = Feeding::new(feeder, source, Arc::clone(&stop), Arc::clone(&track.name));
        // Its first frames now, and the worker takes it from there.
        if feeding.step(&engine.feedings.problems) {
            engine.feedings.add(feeding);
        } else {
            engine.feedings.retire(&feeding);
        }
        let Ok(voice) = engine.remote.play_stream(stream, params) else {
            stop.store(true, Ordering::Release);
            engine.empty(Job::Take(stream, None));
            return Err("no voice is free".to_owned());
        };
        engine.live.push_back(Live {
            voice,
            stream,
            stop,
        });
        Ok(voice)
    }

    /// What is left to do at any call: the streams that ended, and what the worker
    /// has to say.
    fn tidy(&mut self) {
        let Some(engine) = &mut self.engine else {
            return;
        };
        let _ = engine.flush();
        engine.collect();
        engine.give_emptying();
        engine.sweep();
        let problems = engine.feedings.take_problems();
        for problem in problems {
            self.say(&problem);
        }
    }

    /// What the output has been through: how often its stream was built again, and how
    /// many callbacks were silence. For the probe's log.
    #[cfg(all(feature = "sound-probe", not(target_arch = "wasm32")))]
    pub fn output_stats(&self) -> (u32, u32) {
        self.engine
            .as_ref()
            .and_then(|engine| engine.output.as_ref())
            .map_or((0, 0), Output::stats)
    }

    /// How many commands the queue refused and were kept to be sent later, and the
    /// most kept at once. For the probe's log.
    #[cfg(all(feature = "sound-probe", not(target_arch = "wasm32")))]
    pub fn output_kept(&self) -> (u32, usize) {
        self.engine
            .as_ref()
            .map_or((0, 0), |engine| (engine.kept.kept, engine.kept.most))
    }

    /// Why the output discards, if it does: the system's wouldn't open. For the probe's
    /// log.
    #[cfg(all(feature = "sound-probe", not(target_arch = "wasm32")))]
    pub fn output_problem(&self) -> Option<&str> {
        self.silent_because.as_deref()
    }

    /// How many callbacks the output's system made, and the frames they asked for. For
    /// the probe's log.
    #[cfg(all(feature = "sound-probe", not(target_arch = "wasm32")))]
    pub fn output_calls(&self) -> (u32, u32) {
        self.engine
            .as_ref()
            .and_then(|engine| engine.output.as_ref())
            .map_or((0, 0), Output::calls)
    }

    /// Why the output's stream was last built again. For the probe's log.
    #[cfg(all(feature = "sound-probe", not(target_arch = "wasm32")))]
    pub fn output_rebuilt_because(&self) -> String {
        self.engine
            .as_ref()
            .and_then(|engine| engine.output.as_ref())
            .map_or_else(String::new, Output::rebuilt_because)
    }

    /// How many times the output's system said its buffer ran dry, and how many streams
    /// were built again for stalling. For the probe's log.
    #[cfg(all(feature = "sound-probe", not(target_arch = "wasm32")))]
    pub fn output_glitches(&self) -> (u32, u32, u32) {
        self.engine
            .as_ref()
            .and_then(|engine| engine.output.as_ref())
            .map_or((0, 0, 0), Output::glitches)
    }

    /// How far ahead of their playing the output's samples were at the most, in
    /// milliseconds. For the probe's log.
    #[cfg(all(feature = "sound-probe", not(target_arch = "wasm32")))]
    pub fn output_ahead_ms(&self) -> f64 {
        self.engine
            .as_ref()
            .and_then(|engine| engine.output.as_ref())
            .map_or(0.0, |output| output.ahead().as_secs_f64() * 1000.0)
    }

    /// When the output's system first called for samples, and first took samples that
    /// weren't silence, each `None` until it has. For the probe's log.
    #[cfg(all(feature = "sound-probe", not(target_arch = "wasm32")))]
    pub fn output_firsts(&self) -> (Option<std::time::Instant>, Option<std::time::Instant>) {
        let Some(engine) = &self.engine else {
            return (None, None);
        };
        engine.output.as_ref().map_or((None, None), Output::firsts)
    }

    /// When the output was opened. For the probe's log.
    #[cfg(all(feature = "sound-probe", not(target_arch = "wasm32")))]
    pub fn output_opened(&self) -> Option<std::time::Instant> {
        self.engine.as_ref().map(|engine| engine.opened)
    }

    /// How long the game's thread was held as the output opened: asking the device's
    /// rate, then opening it; `None` before the output was asked for. For the
    /// probe's log.
    #[cfg(all(feature = "sound-probe", not(target_arch = "wasm32")))]
    pub fn output_holds(&self) -> Option<(std::time::Duration, std::time::Duration)> {
        self.engine.as_ref().map(|engine| engine.holds)
    }

    /// The device and format the output plays on, empty with none. For the probe's log.
    #[cfg(all(feature = "sound-probe", not(target_arch = "wasm32")))]
    pub fn output_device(&self) -> String {
        self.engine
            .as_ref()
            .and_then(|engine| engine.output.as_ref())
            .map_or_else(String::new, Output::device)
    }

    /// How often the output's buffer ran dry, a gap heard, and whether its thread
    /// runs above the game's. For the probe's log.
    #[cfg(all(feature = "sound-probe", not(target_arch = "wasm32")))]
    pub fn output_dry(&self) -> (u32, bool) {
        self.engine
            .as_ref()
            .and_then(|engine| engine.output.as_ref())
            .map_or((0, false), |output| {
                (output.dry_callbacks(), output.raised_priority())
            })
    }

    /// The longest from one of the output's callbacks to the next, and the longest
    /// one ran (`Output::callback_pace`). For the probe's log.
    #[cfg(all(feature = "sound-probe", not(target_arch = "wasm32")))]
    pub fn output_pace(&self) -> (std::time::Duration, std::time::Duration) {
        self.engine
            .as_ref()
            .and_then(|engine| engine.output.as_ref())
            .map_or_else(Default::default, Output::callback_pace)
    }

    /// The least the output's buffer held as a callback came, the gap before that
    /// callback and how long the one before it ran (`Output::least_margin`). For the
    /// probe's log.
    #[cfg(all(feature = "sound-probe", not(target_arch = "wasm32")))]
    pub fn output_margin(
        &self,
    ) -> Option<(
        std::time::Duration,
        std::time::Duration,
        std::time::Duration,
    )> {
        self.engine
            .as_ref()
            .and_then(|engine| engine.output.as_ref())
            .and_then(Output::least_margin)
    }

    /// The callbacks that led to the least margin, oldest first
    /// (`Output::margin_trail`). For the probe's log.
    #[cfg(all(feature = "sound-probe", not(target_arch = "wasm32")))]
    pub fn output_trail(&self) -> Vec<(std::time::Duration, u32, std::time::Duration)> {
        self.engine
            .as_ref()
            .and_then(|engine| engine.output.as_ref())
            .map_or_else(Vec::new, Output::margin_trail)
    }

    /// Each track since the last ask, those done with included: its file's name, the
    /// frames a mix waited on its ring, and the fewest frames its ring held when the
    /// worker came round, its margin. For the probe's log.
    #[cfg(all(feature = "sound-probe", not(target_arch = "wasm32")))]
    pub fn stream_stats(&self) -> Vec<(String, u64, Option<usize>)> {
        self.engine
            .as_ref()
            .map_or_else(Vec::new, |engine| engine.feedings.stats())
    }

    /// Each track being fed now, as [`stream_stats`](Self::stream_stats) says them,
    /// with the tracks playing: a probe's state at a step.
    #[cfg(all(feature = "sound-probe", not(target_arch = "wasm32")))]
    pub fn streams_now(&mut self) -> (usize, Vec<(String, u64, Option<usize>)>) {
        self.tidy();
        self.engine.as_ref().map_or((0, Vec::new()), |engine| {
            (engine.live.len(), engine.feedings.feeding_now())
        })
    }

    /// The loudest sample the mix gave the output since the last ask, of full scale's
    /// 32,767: nothing while it was silent, whatever the device did with it. Beside
    /// what was heard, it says whether a silence was the mix's or below it.
    /// For the probe's log.
    #[cfg(all(feature = "sound-probe", not(target_arch = "wasm32")))]
    pub fn take_mix_peak(&self) -> u32 {
        self.engine
            .as_ref()
            .map_or(0, |engine| engine.reached.take_peak())
    }

    /// Whether the worker that feeds the tracks runs above the game's thread.
    /// For the probe's log.
    #[cfg(all(feature = "sound-probe", not(target_arch = "wasm32")))]
    pub fn feeder_raised(&self) -> bool {
        self.engine
            .as_ref()
            .is_some_and(|engine| engine.feedings.raised.load(Ordering::Acquire))
    }

    /// How long a play takes to reach the mix going to the device's buffer, in
    /// milliseconds: the time to the callback that has it, at no volume so that
    /// nothing is heard. For the probe's `latency` order.
    #[cfg(all(feature = "sound-probe", not(target_arch = "wasm32")))]
    pub fn play_latency_ms(&mut self, sound: &Clip) -> Option<f64> {
        let started = std::time::Instant::now();
        let engine = self.engine.as_ref()?;
        let reached = Arc::clone(&engine.reached);
        let playing = self.play(sound, 0.0, false);
        let waited = reached.wait_after(started)?;
        self.stop_playing(playing);
        Some(waited * 1000.0)
    }

    /// How long the command sent first after `started` waited for the callback that
    /// took it, in milliseconds, waiting a second at the most: the part of a play's
    /// latency that its moment within the output's period decides. The rest is the
    /// output's own path. For the probe's `perf` order, which splits the marker's
    /// latency in the two.
    #[cfg(all(feature = "sound-probe", not(target_arch = "wasm32")))]
    #[must_use]
    pub fn taken_ms_since(&self, started: std::time::Instant) -> Option<f64> {
        let engine = self.engine.as_ref()?;
        let waited = engine.reached.wait_after(started)?;
        Some(waited * 1000.0)
    }
}

impl Backend for InHouse {
    type Sound = Clip;
    #[cfg(not(target_arch = "wasm32"))]
    type Loading = Pending<Result<Track, String>>;
    #[cfg(target_arch = "wasm32")]
    type Loading = macroquad::experimental::coroutines::Coroutine<Result<Track, String>>;
    /// A voice, unless none was free.
    type Playing = Option<VoiceId>;

    #[cfg(not(target_arch = "wasm32"))]
    fn load_sound(
        &mut self,
        bytes: &[u8],
    ) -> impl std::future::Future<Output = Result<Clip, String>> {
        std::future::ready(self.load_effect(bytes))
    }

    #[cfg(target_arch = "wasm32")]
    async fn load_sound(&mut self, bytes: &[u8]) -> Result<Clip, String> {
        web::vetted(bytes).await?;
        self.load_effect(bytes)
    }

    /// As by default, but once for a file that several cues name.
    #[cfg(not(target_arch = "wasm32"))]
    fn load_sound_file(
        &mut self,
        file: &str,
        files: &Files<'_>,
    ) -> impl std::future::Future<Output = Result<Clip, String>> {
        std::future::ready(self.load_known(file).unwrap_or_else(|| {
            let bytes = (files.sound)(file).ok_or(ABSENT)?;
            self.bank_file(file, &bytes)
        }))
    }

    /// As by default, but once for a file that several cues name, and a file played
    /// from its own bytes at the browser's word: what it answered when it was asked
    /// about them all ([`ask_sounds`](Self::ask_sounds)), with no wait, or, for a file
    /// nobody asked about, what it answers now, frames later.
    #[cfg(target_arch = "wasm32")]
    async fn load_sound_file(&mut self, file: &str, files: &Files<'_>) -> Result<Clip, String> {
        if let Some(loaded) = self.load_known(file) {
            return loaded;
        }
        let bytes = (files.sound)(file).ok_or(ABSENT)?;
        if !shuyi_assets::audio::decodes_to_wav(file) {
            web::vetted(&bytes).await?;
        }
        self.bank_file(file, &bytes)
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn load_music(&mut self, path: &str) -> Self::Loading {
        let path = path.to_owned();
        Pending::spawn("music-load", move || {
            Track::new(&path, std::fs::read(&path).map_err(|e| e.to_string())?)
        })
    }

    #[cfg(target_arch = "wasm32")]
    fn load_music(&mut self, path: &str) -> Self::Loading {
        let path = path.to_owned();
        macroquad::experimental::coroutines::start_coroutine(async move {
            let bytes = macroquad::file::load_file(&path)
                .await
                .map_err(|e| e.to_string())?;
            web::vetted(&bytes).await?;
            Track::new(&path, bytes)
        })
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn poll_music(&mut self, loading: &mut Self::Loading) -> Option<Result<Clip, String>> {
        self.tidy();
        loading.poll().map(|r| r.flatten().map(clip_of))
    }

    #[cfg(target_arch = "wasm32")]
    fn poll_music(&mut self, loading: &mut Self::Loading) -> Option<Result<Clip, String>> {
        self.tidy();
        loading.retrieve().map(|r| r.map(clip_of))
    }

    fn length(&self, sound: &Clip) -> Option<f64> {
        match sound {
            Clip::Effect { .. } => None,
            Clip::Stream { track, .. } => track.length_ms.map(|ms| f64::from(ms) / 1000.0),
        }
    }

    fn play(&mut self, sound: &Clip, volume: f32, looped: bool) -> Option<VoiceId> {
        self.tidy();
        let params = Params::new()
            .with_volume(level(volume))
            .with_rate(sound.rate().get());
        let played = match sound {
            Clip::Effect { id, voices, .. } => {
                let engine = self.engine();
                engine.seat();
                let params = if looped { params.looped() } else { params };
                let played = engine.may_play().and_then(|()| {
                    engine
                        .remote
                        .play(*id, params)
                        .map_err(|_| "no voice is free: a sound was skipped".to_owned())
                });
                if let Ok(voice) = played {
                    let remote = &mut engine.remote;
                    let mut voices = voices.borrow_mut();
                    voices.retain(|voice| remote.is_playing(*voice));
                    voices.push(voice);
                }
                played
            }
            Clip::Stream {
                track,
                voice,
                region,
                ..
            } => {
                if let Some(old) = voice.take() {
                    self.stop_playing(Some(old));
                }
                let whole = Region::new(0, u64::MAX);
                let region = region.get().or(whole).filter(|_| looped);
                let played = self.start_stream(track, params, region);
                voice.set(played.as_ref().ok().copied());
                played
            }
        };
        match played {
            Ok(voice) => Some(voice),
            Err(problem) => {
                self.say(&problem);
                None
            }
        }
    }

    fn set_volume(&mut self, sound: &Clip, volume: f32) {
        match sound {
            Clip::Effect { voices, .. } => {
                let voices = voices.borrow().clone();
                for voice in voices {
                    self.set_playing_volume(&Some(voice), volume);
                }
            }
            Clip::Stream { voice, .. } => self.set_playing_volume(&voice.get(), volume),
        }
    }

    fn stop(&mut self, sound: &Clip) {
        match sound {
            Clip::Effect { voices, .. } => {
                let voices = voices.take();
                for voice in voices {
                    self.stop_playing(Some(voice));
                }
            }
            Clip::Stream { voice, .. } => self.stop_playing(voice.take()),
        }
        self.tidy();
    }

    fn set_playing_volume(&mut self, playing: &Option<VoiceId>, volume: f32) {
        if let (Some(voice), Some(engine)) = (playing, &mut self.engine) {
            engine.send(Kept::Fade(*voice, level(volume), VOLUME_RAMP_MS));
        }
    }

    fn stop_playing(&mut self, playing: Option<VoiceId>) {
        if let (Some(voice), Some(engine)) = (playing, &mut self.engine) {
            engine.send(Kept::Stop(voice));
        }
    }

    fn pause(
        &mut self,
        playing: &Option<VoiceId>,
    ) -> Result<(), shuyi_platform::audio::player::Unsupported> {
        if let (Some(voice), Some(engine)) = (playing, &mut self.engine) {
            engine.send(Kept::Pause(*voice));
        }
        Ok(())
    }

    fn resume(
        &mut self,
        playing: &Option<VoiceId>,
    ) -> Result<(), shuyi_platform::audio::player::Unsupported> {
        if let (Some(voice), Some(engine)) = (playing, &mut self.engine) {
            engine.send(Kept::Resume(*voice));
        }
        Ok(())
    }

    fn set_rate(
        &mut self,
        sound: &Clip,
        rate: u32,
    ) -> Result<(), shuyi_platform::audio::player::Unsupported> {
        sound.rate().set(rate);
        Ok(())
    }

    fn set_loop_region(
        &mut self,
        sound: &Clip,
        region: Option<LoopRegion>,
    ) -> Result<Looping, shuyi_platform::audio::player::Unsupported> {
        let Clip::Stream {
            track, region: at, ..
        } = sound
        else {
            return Ok(Looping::Whole);
        };
        // The cue's, in the file's frames, wins over the file's own.
        let found = match region {
            Some(asked) => asked
                .frames(track.rate)
                .and_then(|(start, end)| Region::new(start, end)),
            None => match &track.file_region {
                Ok(found) => *found,
                Err(why) => {
                    at.set(None);
                    return Ok(Looping::Unread(why.clone()));
                }
            },
        };
        at.set(found);
        Ok(found.map_or(Looping::Whole, |found| track.seconds(found)))
    }

    /// Whether the callback has taken the play: an output whose device wakes late
    /// calls back late, and the mix starts the voice from its first frame then.
    /// A play that found no voice plays nothing to wait for.
    fn reached(&mut self, playing: &Option<VoiceId>) -> Option<bool> {
        let engine = self.engine.as_ref()?;
        Some(playing.is_none_or(|voice| engine.remote.reached(voice)))
    }

    fn hold_output(&mut self, on: bool) {
        if let Some(output) = self.engine.as_ref().and_then(|e| e.output.as_ref()) {
            if on {
                output.suspend();
            } else {
                output.resume();
            }
        }
    }

    fn frame(&mut self, open: bool) {
        self.framing = open;
        let mut silent = None;
        if let Some(engine) = &mut self.engine {
            if open {
                engine.remote.hold();
            } else {
                // What the queue refused goes in this frame's, ahead of nothing.
                let _ = engine.flush();
                engine.give_emptying();
                engine.remote.publish();
                // Given once by the output, at the frame after: the device it gave
                // up, said whatever the game asks of the player (ticket 3350).
                silent = engine.output.as_ref().and_then(Output::take_problem);
            }
        }
        if let Some(problem) = silent {
            self.silent(&problem);
        }
    }

    fn add_sound(&mut self, samples: &SharedSamples) -> Result<Clip, String> {
        self.effect(pcm_of(samples)?)
    }

    fn remove_sound(&mut self, sound: Clip) {
        self.stop(&sound);
        // With every box away, it waits for one to come back, and leaves the bank then.
        if let Clip::Effect { id, .. } = sound {
            self.engine().empty(Job::Unsound(id, None));
        }
    }

    fn warn(&mut self, line: &str) {
        log::warn!(target: "audio", "{line}");
    }
}

/// A track read, as a clip.
fn clip_of(track: Track) -> Clip {
    Clip::Stream {
        track,
        rate: Cell::new(shuyi_sound::mix::RATE_ONE),
        voice: Cell::new(None),
        region: Cell::new(None),
    }
}

/// When a command last reached the mix, for the probe's measure: natively, as the web
/// build has no clock to read it by.
#[cfg(all(feature = "sound-probe", not(target_arch = "wasm32")))]
#[derive(Default)]
pub(crate) struct Reached {
    anchor: std::sync::OnceLock<std::time::Instant>,
    micros: std::sync::atomic::AtomicU64,
    /// The loudest sample the mix gave the output since the probe last asked.
    peak: std::sync::atomic::AtomicU32,
}

#[cfg(all(feature = "sound-probe", not(target_arch = "wasm32")))]
impl Reached {
    fn stamp(&self) {
        let anchor = self.anchor.get_or_init(std::time::Instant::now);
        let micros = u64::try_from(anchor.elapsed().as_micros()).unwrap_or(u64::MAX);
        self.micros.store(micros.max(1), Ordering::Release);
    }

    /// Keeps the loudest sample of `out`, with no wait: natively only, where a
    /// fetch-and-max is there to take.
    fn peak(&self, out: &[i16]) {
        let loudest = out
            .iter()
            .map(|s| u32::from(s.unsigned_abs()))
            .max()
            .unwrap_or(0);
        if loudest > self.peak.load(Ordering::Relaxed) {
            self.peak.fetch_max(loudest, Ordering::Relaxed);
        }
    }

    fn take_peak(&self) -> u32 {
        self.peak.swap(0, Ordering::Relaxed)
    }

    /// The seconds from `started` to the next stamp after it, within a second.
    fn wait_after(&self, started: std::time::Instant) -> Option<f64> {
        loop {
            let micros = self.micros.load(Ordering::Acquire);
            if micros > 0 {
                let anchor = *self.anchor.get()?;
                let at = anchor + std::time::Duration::from_micros(micros);
                if at >= started {
                    return Some((at - started).as_secs_f64());
                }
            }
            if started.elapsed().as_secs() >= 1 {
                return None;
            }
            std::thread::yield_now();
        }
    }
}

/// What goes through the browser's decoder before a library sees it.
#[cfg(target_arch = "wasm32")]
mod web {
    /// The page's decoder, through `sound.js`.
    pub(super) struct Page;

    impl super::vets::Browser for Page {
        fn ask(&mut self, bytes: &[u8]) -> u32 {
            shuyi_sound_out::web::vet(bytes)
        }

        fn answer(&self, number: u32) -> Option<bool> {
            shuyi_sound_out::web::vetted(number)
        }
    }

    /// Waits for the browser's own decoder's word on `bytes`.
    pub(super) async fn vetted(bytes: &[u8]) -> Result<(), String> {
        let number = shuyi_sound_out::web::vet(bytes);
        loop {
            match shuyi_sound_out::web::vetted(number) {
                Some(true) => return Ok(()),
                Some(false) => return Err(super::UNREAD.to_owned()),
                None => macroquad::window::next_frame().await,
            }
        }
    }
}

#[cfg(test)]
mod tests;
