//! The system's output through CPAL, on its default device, written from CPAL's
//! documentation (ADR-0066) and read against each system's documentation of what CPAL
//! calls there (ADR-0202, `tools/platform-facts.ron`): WASAPI on Windows, ALSA on
//! Linux, Core Audio on macOS. A
//! stream lives on a thread of this module's, which also watches for its device going
//! away: CPAL's documentation leaves open whether a stream follows the default device,
//! so it covers both ways, a stream rerouted and one lost, and a default that changed
//! under a stream still running. On Linux the default is ALSA's `default` device,
//! which the system's sound server or its card stands behind: what goes away there is
//! the stream, which errs, and the watch then builds another (ADR-0142). A stream that
//! stops calling back is built again too, and when [`GIVE_UP`] in a row stop before
//! they had played, as each does under `PULSE_LATENCY_MSEC` on ALSA's plugin for
//! `PulseAudio` when its blocks are longer than the variable's latency, the device is
//! given up: the mix goes on unheard, and the owner is told why once. Another default
//! device, when the system has one, gets streams of its own.
//!
//! The output answers its open at once, and builds its first stream on its thread
//! after ([`first_stream`]): a device asleep holds that build until it wakes, past
//! a second, and the one who opens is the game's thread. Until the stream calls
//! back nothing mixes, and the mixer's own queue holds what is sent. A first stream
//! that doesn't open leaves the thread as a stream lost later does, and the owner is
//! told why once ([`SystemOutput::take_problem`]).

use std::cell::Cell;
use std::fmt::Write as _;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError, Sender, TryRecvError};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{ErrorKind, OutputCallbackInfo, SampleFormat, SizedSample, Stream, StreamConfig};

use crate::convert_impl::{Boundary, DeviceSample};
use crate::firsts::Firsts;
#[cfg(windows)]
use crate::sys::raised::Raised;
use crate::{Callback, OutputConfig, OutputError};

mod rules;

#[cfg(not(windows))]
use rules::Raised;
use rules::{
    DEFAULT_TOLD, ENDPOINT_ITSELF, FIXED_BUFFER, GIVE_UP, LEAD_MS, Lead, PASSING_BACKEND_ERRORS,
    PULSE_LATENCY, Retry, Stall, TellOnce, Verdict, WHOLE_BUFFER_MS, buffer_size, ends_the_stream,
    first_stream, looks_for_a_move, or_the_endpoint, plays_on, pulse_latency, whole_buffer,
};

/// How often the thread looks at the default device, where it looks
/// ([`looks_for_a_move`]): well under the second a player has to be heard on the
/// speakers again.
const WATCH: Duration = Duration::from_millis(200);
/// The most a stream may take to open.
const OPEN: Duration = Duration::from_secs(5);
/// How many looks in a row must see another default device before the stream moves:
/// one look that finds none, as the system's list changes, is no reason to drop a
/// stream that plays.
const MOVED_LOOKS: u32 = 2;

/// Whether [`Dry`] reads this system's callbacks: only where the room a callback is
/// given says how full the device's buffer is.
const COUNTS_DRY: bool = cfg!(windows);

/// What the output's owner asks of its thread.
enum Order {
    Hold(bool),
    Close,
}

/// See the [module docs](self).
pub(crate) struct SystemOutput {
    orders: Sender<Order>,
    thread: Option<JoinHandle<()>>,
    stats: Arc<Stats>,
}

/// What a session of the output has been through, for a probe to read.
#[derive(Debug, Default)]
pub(crate) struct Stats {
    /// When any of its streams first called back, and first carried sound, from the
    /// output's open.
    pub(crate) firsts: Firsts,
    /// How many times a stream was built after the first.
    pub(crate) rebuilds: AtomicU32,
    /// How many callbacks were silence, the mix's lock held elsewhere.
    pub(crate) silent: AtomicU32,
    /// How many callbacks found the device's buffer empty ([`Dry`]).
    pub(crate) dry: AtomicU32,
    /// The longest from one callback of a stream beginning to the next, and the
    /// longest a callback ran, in microseconds ([`Pace`]).
    pub(crate) gap_most_us: AtomicU32,
    pub(crate) took_most_us: AtomicU32,
    /// The least the device's buffer held as a callback came, where that is known
    /// ([`COUNTS_DRY`]), and what came before it.
    pub(crate) closest: Mutex<Option<Closest>>,
    /// How many times the output was held ([`Pace`]).
    pub(crate) holds: AtomicU32,
    /// Whether the latest stream's thread runs above normal (`sys::raised`).
    pub(crate) raised: AtomicBool,
    /// The latest stream's device and format, as CPAL names them.
    pub(crate) device: Mutex<String>,
    /// The most a callback's samples were ahead of their playing, as the system
    /// predicts it, in microseconds: the device's buffer.
    pub(crate) ahead_us: AtomicU32,
    /// How many callbacks the system made, and the frames they asked for.
    pub(crate) callbacks: AtomicU32,
    pub(crate) frames: AtomicU32,
    /// How many times the system said the device's buffer ran dry (`ErrorKind::Xrun`).
    pub(crate) xruns: AtomicU32,
    /// How many streams were built again for making no callback ([`Stall`]).
    pub(crate) stalls: AtomicU32,
    /// The latest error the system gave a stream, as it says it, and how many it gave
    /// that weren't glitches it plays on through.
    pub(crate) error: Mutex<String>,
    pub(crate) errors: AtomicU32,
    /// Why a stream was last built again.
    pub(crate) rebuilt: Mutex<String>,
    /// Why the output gave its device up and went on as having none, if it did
    /// ([`Verdict::GiveUp`]), told its owner once.
    gave_up: TellOnce,
    /// Why its first stream didn't open, if it didn't ([`first_stream`]), told its
    /// owner once.
    refused: TellOnce,
}

impl Stats {
    /// The device was given up: [`GIVE_UP`] of its streams in a row stopped calling
    /// back before they had played.
    fn give_up(&self) {
        let why = format!("{GIVE_UP} streams in a row stopped calling back before they had played");
        *self.rebuilt.lock().unwrap_or_else(PoisonError::into_inner) = format!("given up: {why}");
        self.gave_up.keep(OutputError::Stalled(why));
    }

    /// Why the output's first stream didn't open, then why its device was given up,
    /// each the first time it is asked after it was so: told once, however often
    /// the owner asks.
    fn take_problem(&self) -> Option<OutputError> {
        self.refused.take().or_else(|| self.gave_up.take())
    }
}

/// How much the device's buffer still held when a callback came, and so when it
/// found the buffer empty: the device has played all of it, and nothing more, since
/// the callback before, so a gap is heard. CPAL asks each time for the buffer's room,
/// which is all of it only at the first callback and after it ran dry: at its pace a
/// callback finds about one period's room, and the rest is what is left to play. That
/// is WASAPI's way: Core Audio hands a block of its own size to every callback, and
/// on a hosted Mac each was read as dry, so it is counted on Windows alone
/// ([`COUNTS_DRY`]).
#[derive(Debug, Default)]
struct Dry {
    /// The most room a callback was given, in samples: the whole buffer.
    whole: usize,
}

impl Dry {
    /// The samples the buffer still held when a callback given `room` samples came:
    /// none known at the first, which fills an empty buffer, and 0 when it ran dry.
    fn left(&mut self, room: usize) -> Option<usize> {
        let left = (self.whole > 0).then(|| self.whole.saturating_sub(room));
        self.whole = self.whole.max(room);
        left
    }
}

/// The pace of one stream's callbacks (ticket 3999): how long since the callback
/// before began, and how long that one ran. CPAL hands the system a callback's
/// samples only once it returns, so the device's buffer drains for as long as a
/// callback runs, as it does while its thread waits for a core. Read with
/// [`Dry::left`], a buffer that ran low says which of the two it was.
#[derive(Debug, Default)]
struct Pace {
    /// When the callback before began, how long it ran, and the output's holds then:
    /// a hold since, the stream paused, leaves nothing to say of the next.
    before: Option<(Instant, Duration, u32)>,
}

/// What came before one callback: the time since the one before began, and how long
/// that one ran. The rest of the gap is the thread's, between two callbacks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Beat {
    gap: Duration,
    took: Duration,
}

impl Pace {
    /// What came before a callback beginning at `at` after `holds` holds: none for a
    /// stream's first, or its first since a hold.
    fn began(&self, at: Instant, holds: u32) -> Option<Beat> {
        let (began, took, then) = self.before?;
        (then == holds).then(|| Beat {
            gap: at.saturating_duration_since(began),
            took,
        })
    }

    /// The callback that began at `began`, after `holds` holds, ran for `took`.
    fn ended(&mut self, began: Instant, took: Duration, holds: u32) {
        self.before = Some((began, took, holds));
    }
}

/// The least the device's buffer held as a callback came, and what came before
/// that callback ([`Pace`]): how close the output came to a gap, and why, with the
/// [`TRAIL`] callbacks that led to it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Closest {
    pub(crate) margin: Duration,
    pub(crate) gap: Duration,
    pub(crate) took: Duration,
    pub(crate) trail: Trail,
}

/// How many callbacks a [`Trail`] keeps: about a sixth of a second at WASAPI's
/// 10 ms, enough to see a pass come late and the passes that followed it.
pub(crate) const TRAIL: usize = 16;

/// One callback as a [`Trail`] keeps it: the time since the one before began
/// (zero for a stream's first), the frames of room it was given, and how far ahead
/// of their playing its samples were, as the system predicts it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Step {
    pub(crate) gap: Duration,
    pub(crate) room: u32,
    pub(crate) ahead: Duration,
}

/// A stream's last [`TRAIL`] callbacks, oldest first once read: what the device's
/// buffer went through before its least margin (ticket 3999).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Trail {
    steps: [Step; TRAIL],
    /// Where the next step goes, and how many were ever kept.
    next: usize,
    kept: usize,
}

impl Trail {
    fn push(&mut self, step: Step) {
        self.steps[self.next] = step;
        self.next = (self.next + 1) % TRAIL;
        self.kept = self.kept.saturating_add(1);
    }

    /// The steps kept, oldest first.
    pub(crate) fn steps(&self) -> impl Iterator<Item = Step> + '_ {
        let start = if self.kept < TRAIL { 0 } else { self.next };
        (0..self.kept.min(TRAIL)).map(move |i| self.steps[(start + i) % TRAIL])
    }
}

/// Microseconds as an atomic counter keeps them, the most it holds past about 71
/// minutes.
fn micros(of: Duration) -> u32 {
    u32::try_from(of.as_micros()).unwrap_or(u32::MAX)
}

/// The time `samples` of `channels` take to play at `rate`.
fn playing(samples: usize, channels: usize, rate: u32) -> Duration {
    let frames = u64::try_from(samples / channels.max(1)).unwrap_or(u64::MAX);
    Duration::from_micros(frames.saturating_mul(1_000_000) / u64::from(rate.max(1)))
}

impl Stats {
    /// One callback's pace, and, where the buffer's margin is known, the margin it
    /// came with: kept if it is the least yet. Never waits: this is the audio thread.
    fn paced(&self, beat: Beat, margin: Option<Duration>, trail: &Trail) {
        self.gap_most_us
            .fetch_max(micros(beat.gap), Ordering::Relaxed);
        let Some(margin) = margin else { return };
        if let Ok(mut closest) = self.closest.try_lock()
            && closest.is_none_or(|c| margin < c.margin)
        {
            *closest = Some(Closest {
                margin,
                gap: beat.gap,
                took: beat.took,
                trail: *trail,
            });
        }
    }
}

fn device_error(error: &cpal::Error) -> OutputError {
    match error.kind() {
        ErrorKind::DeviceNotAvailable | ErrorKind::HostUnavailable => OutputError::NoDevice,
        _ => OutputError::Device(error.to_string()),
    }
}

/// The rate the default device runs at.
pub(crate) fn preferred_rate() -> Option<u32> {
    let device = cpal::default_host().default_output_device()?;
    Some(device.default_output_config().ok()?.sample_rate())
}

/// A stream on `device`: paused, as they start. `lost` is set when it stops being any
/// use. Samples convert on the audio thread, and never wait: only one stream runs at
/// a time, so `try_lock` finds the callback free, and otherwise this block is silent.
fn build<T: SizedSample + DeviceSample + Send + 'static>(
    device: &cpal::Device,
    stream: StreamConfig,
    config: OutputConfig,
    callback: Callback,
    lost: Arc<AtomicBool>,
    stats: Arc<Stats>,
) -> Result<Stream, OutputError> {
    let from = usize::from(config.channels.count());
    let mut boundary = Boundary::new(
        from,
        config.rate,
        usize::try_from(config.frames).unwrap_or(1),
        usize::from(stream.channels),
        stream.sample_rate,
    );
    let silence = T::from_mix(0);
    let channels = usize::from(stream.channels).max(1);
    let counted = Arc::clone(&stats);
    let on_error = move |error: cpal::Error| {
        let kind = error.kind();
        if kind == ErrorKind::Xrun {
            counted.xruns.fetch_add(1, Ordering::Relaxed);
        }
        if plays_on(kind) {
            return;
        }
        // Never waited for: this may be the audio thread.
        if let Ok(mut said) = counted.error.try_lock() {
            *said = error.to_string();
        }
        counted.errors.fetch_add(1, Ordering::Relaxed);
        if ends_the_stream(kind, PASSING_BACKEND_ERRORS) {
            lost.store(true, Ordering::Release);
        }
    };
    // Raised at the first callback, the only way onto CPAL's thread, and let go with
    // the callback, which CPAL drops on that thread.
    let mut raised: Option<Raised> = None;
    let mut dry = Dry::default();
    let mut pace = Pace::default();
    let mut trail = Trail::default();
    let rate = stream.sample_rate;
    // This stream's own silence before its mix: the system may fade its first pass.
    let mut lead = Lead::new(stream.sample_rate, channels, LEAD_MS);
    device
        .build_output_stream::<T, _, _>(
            stream,
            move |out: &mut [T], info: &OutputCallbackInfo| {
                let began = Instant::now();
                stats.firsts.called(began);
                stats.callbacks.fetch_add(1, Ordering::Relaxed);
                stats.frames.fetch_add(
                    u32::try_from(out.len() / channels).unwrap_or(u32::MAX),
                    Ordering::Relaxed,
                );
                let when = info.timestamp();
                let ahead = when.playback.duration_since(when.callback).as_micros();
                stats
                    .ahead_us
                    .fetch_max(u32::try_from(ahead).unwrap_or(u32::MAX), Ordering::Relaxed);
                if raised.is_none() {
                    let now = Raised::current();
                    stats.raised.store(now.is_raised(), Ordering::Relaxed);
                    raised = Some(now);
                }
                let left = if COUNTS_DRY {
                    dry.left(out.len())
                } else {
                    None
                };
                if left == Some(0) {
                    stats.dry.fetch_add(1, Ordering::Relaxed);
                }
                let holds = stats.holds.load(Ordering::Relaxed);
                let beat = pace.began(began, holds);
                trail.push(Step {
                    gap: beat.map_or(Duration::ZERO, |beat| beat.gap),
                    room: u32::try_from(out.len() / channels).unwrap_or(u32::MAX),
                    ahead: Duration::from_micros(u64::try_from(ahead).unwrap_or(u64::MAX)),
                });
                if let Some(beat) = beat {
                    let margin = left.map(|left| playing(left, channels, rate));
                    stats.paced(beat, margin, &trail);
                }
                let mix = lead.write(out, silence);
                if let Ok(mut callback) = callback.try_lock() {
                    boundary.fill(mix, &mut *callback);
                } else {
                    stats.silent.fetch_add(1, Ordering::Relaxed);
                    mix.fill(silence);
                }
                stats.firsts.gave(out, &silence, began);
                let took = began.elapsed();
                stats
                    .took_most_us
                    .fetch_max(micros(took), Ordering::Relaxed);
                pace.ended(began, took, holds);
            },
            on_error,
            Some(OPEN),
        )
        .map_err(|e| device_error(&e))
}

/// Whether `a` and `b` are one endpoint: by the system's id for it, as a device that
/// stands for "the default" (WASAPI's in CPAL 0.18) equals every other such device
/// whichever endpoint is the default now.
fn same_endpoint(a: &cpal::Device, b: &cpal::Device) -> bool {
    match (a.id(), b.id()) {
        (Ok(a), Ok(b)) => a == b,
        _ => a == b,
    }
}

/// A stream on the default device, in the device's own format, paused,
/// or on the endpoint that is the default now where the system's own default device
/// refused one ([`or_the_endpoint`]). Which it was, and why, is in the device's name,
/// and whether it was the default device comes with the stream.
fn open_stream(
    host: &cpal::Host,
    config: OutputConfig,
    callback: &Callback,
    lost: &Arc<AtomicBool>,
    stats: &Arc<Stats>,
) -> Result<(Playing, bool), OutputError> {
    let device = host.default_output_device().ok_or(OutputError::NoDevice)?;
    let first = open_on(device, config, callback, lost, stats);
    let endpoint = || {
        let id = host.default_output_device()?.id().ok()?;
        let endpoint = host.device_by_id(&id)?;
        Some(open_on(endpoint, config, callback, lost, stats))
    };
    let (playing, refused) = or_the_endpoint(first, ENDPOINT_ITSELF, endpoint)?;
    if let Some(refused) = &refused {
        let mut device = stats.device.lock().unwrap_or_else(PoisonError::into_inner);
        let _ = write!(
            device,
            ", the endpoint itself as the default refused: {refused}"
        );
    }
    Ok((playing, refused.is_none()))
}

/// A stream on `device`, in its own format, paused: it plays when told.
fn open_on(
    device: cpal::Device,
    config: OutputConfig,
    callback: &Callback,
    lost: &Arc<AtomicBool>,
    stats: &Arc<Stats>,
) -> Result<(Stream, cpal::Device), OutputError> {
    let default = device
        .default_output_config()
        .map_err(|e| device_error(&e))?;
    // The mix's own rate where the device takes it in its own format, so that nothing
    // between converts it: ALSA's sound-server plugins take any rate and say 48,000 Hz
    // whatever the server runs at (ticket 3032).
    let supported = device
        .supported_output_configs()
        .ok()
        .into_iter()
        .flatten()
        .filter(|range| {
            range.sample_format() == default.sample_format()
                && range.channels() == default.channels()
        })
        .find_map(|range| range.try_with_sample_rate(config.rate))
        .unwrap_or(default);
    let format = supported.sample_format();
    let mut stream_config: StreamConfig = supported.config();
    stream_config.buffer_size = match WHOLE_BUFFER_MS {
        Some(ms) => whole_buffer(stream_config.sample_rate, ms),
        None => buffer_size(
            supported.buffer_size(),
            stream_config.sample_rate,
            FIXED_BUFFER,
            pulse_latency(std::env::var_os(PULSE_LATENCY).as_deref()),
        ),
    };
    let (shared, flag, counted) = (Arc::clone(callback), Arc::clone(lost), Arc::clone(stats));
    let stream = match format {
        SampleFormat::F32 => build::<f32>(&device, stream_config, config, shared, flag, counted),
        SampleFormat::F64 => build::<f64>(&device, stream_config, config, shared, flag, counted),
        SampleFormat::I16 => build::<i16>(&device, stream_config, config, shared, flag, counted),
        SampleFormat::I32 => build::<i32>(&device, stream_config, config, shared, flag, counted),
        SampleFormat::U16 => build::<u16>(&device, stream_config, config, shared, flag, counted),
        SampleFormat::U8 => build::<u8>(&device, stream_config, config, shared, flag, counted),
        other => Err(OutputError::Device(format!("a device format of {other:?}"))),
    }?;
    let named = format!(
        "{} ({}): {format:?}, {} channels at {} Hz, {:?}",
        device
            .id()
            .map_or_else(|e| e.to_string(), |id| id.to_string()),
        device
            .description()
            .map_or_else(|e| e.to_string(), |about| about.to_string()),
        stream_config.channels,
        stream_config.sample_rate,
        stream_config.buffer_size,
    );
    *stats.device.lock().unwrap_or_else(PoisonError::into_inner) = named;
    Ok((stream, device))
}

impl SystemOutput {
    /// The output, answered at once: its thread builds the first stream after
    /// ([`first_stream`]). Only a thread that won't start is an error.
    pub(crate) fn open(config: OutputConfig, callback: Callback) -> Result<Self, OutputError> {
        Self::start(move |stats, inbox| run(config, &callback, stats, inbox))
    }

    /// The output's thread, running `body` with what the thread counts and what its
    /// owner asks, answered as soon as the thread starts: never after anything
    /// `body` does.
    fn start(
        body: impl FnOnce(&Arc<Stats>, &mpsc::Receiver<Order>) + Send + 'static,
    ) -> Result<Self, OutputError> {
        let (orders, inbox) = mpsc::channel();
        let stats = Arc::new(Stats::default());
        let counted = Arc::clone(&stats);
        let thread = std::thread::Builder::new()
            .name("sound-out".to_owned())
            .spawn(move || body(&counted, &inbox))
            .map_err(|e| OutputError::Device(e.to_string()))?;
        Ok(Self {
            orders,
            thread: Some(thread),
            stats,
        })
    }

    pub(crate) fn hold(&self, on: bool) {
        let _ = self.orders.send(Order::Hold(on));
    }

    pub(crate) fn stats(&self) -> (u32, u32) {
        (
            self.stats.rebuilds.load(Ordering::Relaxed),
            self.stats.silent.load(Ordering::Relaxed),
        )
    }

    pub(crate) fn device(&self) -> String {
        self.stats
            .device
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    pub(crate) fn calls(&self) -> (u32, u32) {
        (
            self.stats.callbacks.load(Ordering::Relaxed),
            self.stats.frames.load(Ordering::Relaxed),
        )
    }

    pub(crate) fn rebuilt(&self) -> String {
        self.stats
            .rebuilt
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    pub(crate) fn glitches(&self) -> (u32, u32, u32) {
        (
            self.stats.xruns.load(Ordering::Relaxed),
            self.stats.stalls.load(Ordering::Relaxed),
            self.stats.errors.load(Ordering::Relaxed),
        )
    }

    pub(crate) fn ahead(&self) -> Duration {
        Duration::from_micros(u64::from(self.stats.ahead_us.load(Ordering::Relaxed)))
    }

    /// How long after the output opened its first callback came, and its first that
    /// carried sound, of any of its streams: each `None` until it has.
    pub(crate) fn firsts(&self) -> (Option<Instant>, Option<Instant>) {
        self.stats.firsts.get()
    }

    pub(crate) fn dry_callbacks(&self) -> u32 {
        self.stats.dry.load(Ordering::Relaxed)
    }

    pub(crate) fn pace(&self) -> (Duration, Duration) {
        let most = |us: &AtomicU32| Duration::from_micros(u64::from(us.load(Ordering::Relaxed)));
        (
            most(&self.stats.gap_most_us),
            most(&self.stats.took_most_us),
        )
    }

    pub(crate) fn closest(&self) -> Option<Closest> {
        *self
            .stats
            .closest
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    pub(crate) fn raised_priority(&self) -> bool {
        self.stats.raised.load(Ordering::Relaxed)
    }

    /// Why the output's first stream didn't open, or why it gave its device up,
    /// each the first time it is asked after it did.
    pub(crate) fn take_problem(&self) -> Option<OutputError> {
        self.stats.take_problem()
    }
}

impl Drop for SystemOutput {
    fn drop(&mut self) {
        let _ = self.orders.send(Order::Close);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// A stream and the device it plays on.
type Playing = (Stream, cpal::Device);

/// What the thread opens a stream with.
struct Opener<'a> {
    host: cpal::Host,
    config: OutputConfig,
    callback: &'a Callback,
    lost: Arc<AtomicBool>,
    stats: &'a Arc<Stats>,
    /// Whether the last stream that opened is on the system's default device, not on
    /// an endpoint itself.
    on_the_default: Cell<bool>,
}

impl Opener<'_> {
    fn open(&self) -> Result<Playing, OutputError> {
        let Self {
            host,
            config,
            callback,
            lost,
            stats,
            on_the_default,
        } = self;
        let (playing, default) = open_stream(host, *config, callback, lost, stats)?;
        on_the_default.set(default);
        Ok(playing)
    }

    /// Whether the watch asks the system for its default device to find the
    /// current stream moved: not where the system tells of a new default itself.
    fn looks_for_a_move(&self) -> bool {
        looks_for_a_move(self.on_the_default.get(), DEFAULT_TOLD)
    }

    /// Builds a stream again on the default device, `current`'s dropped first as only
    /// one may hold the callback. A stream on another device than `before`'s, the
    /// last stream's, gets a count of its own: the streams that never played are the
    /// device's. What it answers is the new stream, paused, and the device to compare
    /// the next with if there is none, or if this one won't start: the one it was
    /// compared with.
    fn reopen(
        &self,
        current: Option<Playing>,
        before: Option<cpal::Device>,
        stall: &mut Stall,
    ) -> (Option<Playing>, Option<cpal::Device>) {
        let before = current.map(|(_, device)| device).or(before);
        // Before the stream starts: a callback that comes as it does is its first.
        let calls = self.stats.callbacks.load(Ordering::Relaxed);
        let now = self
            .open()
            .inspect_err(|refused| {
                // What the next stream built is said to be for, and why this one isn't.
                let mut said = self
                    .stats
                    .rebuilt
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner);
                let _ = write!(said, "; it didn't open: {refused}");
            })
            .ok();
        self.stats.rebuilds.fetch_add(1, Ordering::Relaxed);
        match (&now, &before) {
            (Some((_, device)), Some(was)) if !same_endpoint(device, was) => {
                *stall = Stall::new(calls, Instant::now());
            }
            _ => stall.rebuilt(calls, Instant::now()),
        }
        (now, before)
    }
}

/// Whether `device` is the default device now.
fn is_default(host: &cpal::Host, device: &cpal::Device) -> bool {
    host.default_output_device()
        .is_some_and(|now| same_endpoint(&now, device))
}

/// A stream as the output starts and holds it: CPAL's with its device, or a test's.
trait Paused {
    /// What the next stream is compared with once this one is gone.
    type Device;
    fn play(&self) -> Result<(), OutputError>;
    fn pause(&self);
    fn into_device(self) -> Self::Device;
}

impl Paused for Playing {
    type Device = cpal::Device;

    fn play(&self) -> Result<(), OutputError> {
        self.0.play().map_err(|e| device_error(&e))
    }

    fn pause(&self) {
        // A device that can't pause is one whose voices the player holds.
        let _ = self.0.pause();
    }

    fn into_device(self) -> cpal::Device {
        self.1
    }
}

/// The output held, or let go: `playing`'s stream with it.
fn hold<P: Paused>(playing: Option<&P>, on: bool, stall: &mut Stall, stats: &Stats) {
    // Before the stream starts again: a callback that comes as it does is its first.
    let calls = stats.callbacks.load(Ordering::Relaxed);
    if on {
        // A callback's pace runs from the last hold, not across it.
        stats.holds.fetch_add(1, Ordering::Relaxed);
    }
    if let Some(stream) = playing {
        if on {
            stream.pause();
        } else {
            let _ = stream.play();
        }
    }
    if !on {
        stall.resumed(calls, Instant::now());
    }
}

/// Starts `current`, a stream built paused and never played. One that won't start is
/// dropped, as one that didn't open, and its device answered for the next to be
/// compared with: why goes in what the last build says, and, while none of the
/// output's streams has played (`ever`), is told its owner once, as a first stream
/// that didn't open.
fn first_play<P: Paused>(
    current: &mut Option<P>,
    ever: &mut bool,
    stats: &Stats,
) -> Option<P::Device> {
    let stream = current.as_ref()?;
    match stream.play() {
        Ok(()) => {
            *ever = true;
            None
        }
        Err(refused) => {
            let mut said = stats.rebuilt.lock().unwrap_or_else(PoisonError::into_inner);
            let _ = write!(said, "; it didn't start: {refused}");
            if !*ever {
                stats.refused.keep(refused);
            }
            current.take().map(Paused::into_device)
        }
    }
}

/// The thread: builds the first stream, after the open has answered, then keeps a
/// stream going until told otherwise, as with none if the first didn't open.
fn run(
    config: OutputConfig,
    callback: &Callback,
    stats: &Arc<Stats>,
    inbox: &mpsc::Receiver<Order>,
) {
    let streams = Opener {
        host: cpal::default_host(),
        config,
        callback,
        lost: Arc::new(AtomicBool::new(false)),
        stats,
        on_the_default: Cell::new(false),
    };
    let host = &streams.host;
    // Every stream is built paused: what the owner asked while it built, a hold or a
    // close, is done before its first callback, as the open answered before the
    // first, and a stream that won't start is one that didn't open.
    let mut current = first_stream(|| streams.open(), &stats.refused);
    // Before the stream starts: a callback that comes as it does is its first.
    let calls = stats.callbacks.load(Ordering::Relaxed);
    let mut started = Starts::default();
    // The device of the last stream that opened, while none is open.
    let Ok(mut opened_on) = started.built(inbox, &mut current, stats) else {
        return;
    };
    let mut quiet = Quiet::new(config);
    let mut moved_looks = 0;
    let mut stall = Stall::new(calls, Instant::now());
    // The device given up on: no stream is built again while it is the default, and
    // the mix goes on unheard. Another default is looked for at the watch's pace.
    let mut given_up: Option<cpal::Device> = None;
    let mut looked = Instant::now();
    let mut retry = Retry::default();
    retry.opened(current.is_some(), Instant::now());
    loop {
        match inbox.recv_timeout(if current.is_some() {
            WATCH
        } else {
            quiet.period
        }) {
            Ok(Order::Close) | Err(RecvTimeoutError::Disconnected) => return,
            Ok(Order::Hold(on)) => {
                started.hold(on, current.as_ref(), &mut stall, stats);
            }
            Err(RecvTimeoutError::Timeout) => {}
        }
        let had_stream = current.is_some();
        // Where the system tells of a new default, what it says ends the stream.
        let moved = current
            .as_ref()
            .is_some_and(|(_, device)| streams.looks_for_a_move() && !is_default(host, device));
        moved_looks = if moved { moved_looks + 1 } else { 0 };
        let calls = stats.callbacks.load(Ordering::Relaxed);
        let verdict = if current.is_some() {
            stall.look(calls, started.held, Instant::now())
        } else {
            Verdict::Plays
        };
        let stalled = verdict != Verdict::Plays;
        if stalled {
            stats.stalls.fetch_add(1, Ordering::Relaxed);
        }
        // A device given up is the one the streams stalled on: a default that differs
        // at this look, even once, gets streams of its own first.
        if verdict == Verdict::GiveUp && !moved {
            stats.give_up();
            given_up = current.take().map(|(_, device)| device);
        }
        let erred = streams.lost.swap(false, Ordering::AcqRel);
        let why = if let Some(device) = &given_up {
            let look = looked.elapsed() >= WATCH;
            if look {
                looked = Instant::now();
            }
            let other = look && host.default_output_device().is_some() && !is_default(host, device);
            other.then(|| "another default device than the one given up".to_owned())
        } else if moved_looks >= MOVED_LOOKS {
            Some("the default device moved".to_owned())
        } else if stalled {
            Some("no callback for half a second".to_owned())
        } else if erred {
            let said = stats.error.lock().unwrap_or_else(PoisonError::into_inner);
            Some(format!("the system said: {said}"))
        } else if current.is_none() && retry.due(Instant::now()) {
            Some("no stream".to_owned())
        } else {
            None
        };
        if let Some(why) = why {
            *stats.rebuilt.lock().unwrap_or_else(PoisonError::into_inner) = why;
            moved_looks = 0;
            let retrying = given_up.is_some();
            let before = opened_on.take().or_else(|| given_up.take());
            let reopen = |stall: &mut Stall| streams.reopen(current.take(), before, stall);
            let Ok(rebuilt) = started.rebuild(reopen, &mut stall, inbox, stats) else {
                return;
            };
            (current, opened_on) = rebuilt;
            retry.opened(current.is_some(), Instant::now());
            // Another default that didn't open leaves the device given up as it was.
            if retrying && current.is_none() {
                given_up = opened_on.take();
            }
        }
        if current.is_none() && !started.held {
            // A stream that played up to this look owes nothing before it.
            if had_stream {
                quiet.idle(Instant::now());
            }
            quiet.run(Instant::now(), callback);
        } else {
            quiet.idle(Instant::now());
        }
    }
}

/// The owner closed the output while a stream built.
#[derive(Debug)]
struct Closed;

/// Whether the output is held, and how its streams have started.
#[derive(Debug, Default)]
struct Starts {
    held: bool,
    /// Whether the current stream was built while the output was held, and hasn't
    /// played since.
    unplayed: bool,
    /// Whether any of the output's streams has played.
    ever: bool,
}

impl Starts {
    /// A stream was built paused, or none was: what the owner asked meanwhile is
    /// done, then the stream starts unless the output is held. The device of a
    /// stream that wouldn't start, or [`Closed`] when the owner closed the output.
    fn built<P: Paused>(
        &mut self,
        inbox: &mpsc::Receiver<Order>,
        current: &mut Option<P>,
        stats: &Stats,
    ) -> Result<Option<P::Device>, Closed> {
        self.held = asked_meanwhile(inbox, self.held).ok_or(Closed)?;
        self.unplayed = self.held && current.is_some();
        Ok(if self.held {
            None
        } else {
            first_play(current, &mut self.ever, stats)
        })
    }

    /// `reopen` ([`Opener::reopen`]), then [`built`](Self::built): the new stream, started
    /// unless held, and the device to compare the next with while there is none. A
    /// stream that won't start is one that didn't open: the next is compared with
    /// what this one was, a device given up stays so, and the streams that never
    /// played go on counting as that device's.
    fn rebuild<P: Paused>(
        &mut self,
        reopen: impl FnOnce(&mut Stall) -> (Option<P>, Option<P::Device>),
        stall: &mut Stall,
        inbox: &mpsc::Receiver<Order>,
        stats: &Stats,
    ) -> Result<(Option<P>, Option<P::Device>), Closed> {
        let kept = *stall;
        let (mut now, compared) = reopen(stall);
        let opened = now.is_some();
        self.built(inbox, &mut now, stats)?;
        if opened && now.is_none() {
            *stall = kept;
            stall.rebuilt(stats.callbacks.load(Ordering::Relaxed), Instant::now());
        }
        let compared = if now.is_some() { None } else { compared };
        Ok((now, compared))
    }

    /// The output held, or let go, `current`'s stream with it. A stream built while
    /// the output was held that won't start when let go stays, as any stream let go
    /// does: the stall watch builds it again, and counts it toward giving its device
    /// up. While none of the output's streams has played, why is told its owner
    /// once, as a first stream that didn't open.
    fn hold<P: Paused>(&mut self, on: bool, current: Option<&P>, stall: &mut Stall, stats: &Stats) {
        self.held = on;
        if !self.unplayed || on {
            hold(current, on, stall, stats);
            return;
        }
        self.unplayed = false;
        let Some(stream) = current else {
            return;
        };
        stall.resumed(stats.callbacks.load(Ordering::Relaxed), Instant::now());
        match stream.play() {
            Ok(()) => self.ever = true,
            Err(refused) if !self.ever => stats.refused.keep(refused),
            Err(_) => {}
        }
    }
}

/// Whether the output is held after the orders its owner sent while a stream built,
/// `held` before them: `None` when it was closed.
fn asked_meanwhile(inbox: &mpsc::Receiver<Order>, mut held: bool) -> Option<bool> {
    loop {
        match inbox.try_recv() {
            Ok(Order::Hold(on)) => held = on,
            Ok(Order::Close) | Err(TryRecvError::Disconnected) => return None,
            Err(TryRecvError::Empty) => return Some(held),
        }
    }
}

/// The most blocks a quiet output mixes at a turn: past that, what a pause in its
/// thread owed is let go.
const QUIET_MOST: f64 = 64.0;

/// With no device for now the mix still goes on, discarded, so that what plays ends
/// when it should and the game's commands don't pile up. It owes the mix only the time
/// with no stream: while a stream plays, or the output is held, its clock waits
/// ([`idle`](Self::idle)), so a stream lost minutes in isn't pulled through at once,
/// faster than a worker feeds a track's ring.
struct Quiet {
    block: Vec<i16>,
    frames: u32,
    rate: u32,
    period: Duration,
    last: Instant,
}

impl Quiet {
    fn new(config: OutputConfig) -> Self {
        let channels = usize::from(config.channels.count());
        let frames = config.frames.max(1);
        Self {
            block: vec![0; usize::try_from(frames).unwrap_or(1) * channels],
            frames,
            rate: config.rate.max(1),
            period: Duration::from_millis(20),
            last: Instant::now(),
        }
    }

    /// Nothing is owed up to `now`: a stream plays, or the output is held.
    fn idle(&mut self, now: Instant) {
        self.last = now;
    }

    /// Mixes, discarded, the whole blocks of what went by since it last did or idled.
    /// What is left of a block is owed at the next turn, so that the mix keeps the
    /// rate's time whatever its turns' length: up to what a pause in here could owe.
    fn run(&mut self, now: Instant, callback: &Callback) {
        let frames = now.saturating_duration_since(self.last).as_secs_f64() * f64::from(self.rate);
        let owed = frames / f64::from(self.frames);
        // Whole blocks of what has gone by, and the most a pause in here could owe.
        let blocks = owed.min(QUIET_MOST);
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let blocks = blocks as u32;
        if blocks == 0 {
            return;
        }
        self.last = if owed >= QUIET_MOST {
            now
        } else {
            let mixed = f64::from(blocks) * f64::from(self.frames) / f64::from(self.rate);
            self.last + Duration::from_secs_f64(mixed)
        };
        if let Ok(mut callback) = callback.try_lock() {
            for _ in 0..blocks {
                callback(&mut self.block);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// As CPAL asks on a buffer of 1,000 samples played 400 at a time: what is left is
    /// the rest, and only a callback given the whole buffer after the first ran dry.
    #[test]
    fn only_a_callback_given_the_whole_buffer_after_the_first_ran_dry() {
        let mut dry = Dry::default();
        assert_eq!(dry.left(1_000), None, "the first fills an empty buffer");
        for (room, left) in [(400, 600), (400, 600), (600, 400), (400, 600)] {
            assert_eq!(
                dry.left(room),
                Some(left),
                "{room} is a callback at its pace"
            );
        }
        assert_eq!(dry.left(1_000), Some(0), "late: the device played it all");
        assert_eq!(dry.left(400), Some(600));
    }

    /// A callback's pace: the gap from the one before it began and how long that one
    /// ran, none for a stream's first or its first after a hold.
    #[test]
    fn a_callbacks_pace_is_what_came_since_the_one_before_began() {
        let start = Instant::now();
        let at = |ms| start + Duration::from_millis(ms);
        let mut pace = Pace::default();
        assert_eq!(pace.began(at(0), 0), None, "a stream's first");
        pace.ended(at(0), Duration::from_millis(2), 0);
        let beat = Beat {
            gap: Duration::from_millis(31),
            took: Duration::from_millis(2),
        };
        assert_eq!(pace.began(at(31), 0), Some(beat));
        assert_eq!(pace.began(at(31), 1), None, "the output was held since");
        pace.ended(at(31), Duration::from_millis(25), 0);
        assert_eq!(
            pace.began(at(41), 0),
            Some(Beat {
                gap: Duration::from_millis(10),
                took: Duration::from_millis(25),
            })
        );
    }

    /// The longest gap is kept, and the least margin with what came before it: a
    /// callback with no margin known leaves the closest as it was.
    #[test]
    fn the_least_margin_is_kept_with_its_gap_and_the_run_before_it() {
        let ms = Duration::from_millis;
        let stats = Stats::default();
        let beat = |gap, took| Beat {
            gap: ms(gap),
            took: ms(took),
        };
        let mut trail = Trail::default();
        let step = |gap, room| Step {
            gap: ms(gap),
            room,
            ahead: ms(40),
        };
        trail.push(step(10, 441));
        stats.paced(beat(10, 1), Some(ms(12)), &trail);
        trail.push(step(30, 882));
        stats.paced(beat(30, 2), Some(ms(1)), &trail);
        trail.push(step(10, 441));
        stats.paced(beat(10, 1), Some(ms(11)), &trail);
        stats.paced(beat(45, 1), None, &trail);
        let output = SystemOutput {
            orders: mpsc::channel().0,
            thread: None,
            stats: Arc::new(stats),
        };
        assert_eq!(output.pace().0, ms(45));
        assert_eq!(
            output.closest(),
            Some(Closest {
                margin: ms(1),
                gap: ms(30),
                took: ms(2),
                trail: {
                    let mut kept = Trail::default();
                    kept.push(step(10, 441));
                    kept.push(step(30, 882));
                    kept
                },
            })
        );
    }

    /// A trail keeps the last [`TRAIL`] callbacks, oldest first, and fewer before it
    /// has seen that many.
    #[test]
    fn a_trail_keeps_the_last_callbacks_oldest_first() {
        let step = |room| Step {
            room,
            ..Step::default()
        };
        let mut trail = Trail::default();
        assert_eq!(trail.steps().count(), 0);
        trail.push(step(1));
        trail.push(step(2));
        let rooms = |trail: &Trail| trail.steps().map(|s| s.room).collect::<Vec<_>>();
        assert_eq!(rooms(&trail), [1, 2]);
        for room in 3..=40 {
            trail.push(step(room));
        }
        let last: Vec<u32> = (41 - u32::try_from(TRAIL).unwrap()..=40).collect();
        assert_eq!(rooms(&trail), last);
    }

    /// Samples left in the buffer as the time they take to play.
    #[test]
    fn samples_left_are_the_time_they_play_for() {
        assert_eq!(playing(882, 2, 44_100), Duration::from_millis(10));
        assert_eq!(playing(176, 2, 44_100), Duration::from_micros(1_995));
        assert_eq!(playing(960, 1, 48_000), Duration::from_millis(20));
        assert_eq!(micros(Duration::from_secs(1)), 1_000_000);
        assert_eq!(micros(Duration::from_secs(1 << 33)), u32::MAX);
    }

    /// The owner is told why the device was given up once, and not before it was.
    #[test]
    fn a_device_given_up_is_told_once() {
        let stats = Stats::default();
        assert_eq!(stats.take_problem(), None, "nothing given up");
        assert_eq!(stats.take_problem(), None);
        stats.give_up();
        let why = "3 streams in a row stopped calling back before they had played";
        assert_eq!(
            stats.take_problem(),
            Some(OutputError::Stalled(why.to_owned()))
        );
        assert_eq!(
            *stats.rebuilt.lock().unwrap_or_else(PoisonError::into_inner),
            format!("given up: {why}")
        );
        assert_eq!(stats.take_problem(), None, "told already");
        assert_eq!(stats.take_problem(), None);
    }

    /// The output's thread as `run` starts it, apart from CPAL: its first stream from
    /// `build`, then nothing until it is closed.
    fn first_then_wait(
        build: impl FnOnce() -> Result<(), OutputError> + Send + 'static,
    ) -> impl FnOnce(&Arc<Stats>, &mpsc::Receiver<Order>) + Send + 'static {
        move |stats, inbox| {
            let _ = first_stream(build, &stats.refused);
            while !matches!(inbox.recv(), Ok(Order::Close) | Err(_)) {}
        }
    }

    /// The open answers before its first stream is built: a build that waits ten
    /// seconds, as a device waking past any frame, doesn't hold the one who opened,
    /// and nothing is said while it builds. Were the open to wait for it, the
    /// assertion would fail after the build's ten seconds.
    #[test]
    fn the_open_answers_before_its_first_stream() {
        let (go, wait) = mpsc::channel::<()>();
        let asked = Instant::now();
        let output = SystemOutput::start(first_then_wait(move || {
            let _ = wait.recv_timeout(Duration::from_secs(10));
            Ok(())
        }));
        let waited = asked.elapsed();
        let output = output.unwrap_or_else(|e| panic!("{e}"));
        assert!(waited < Duration::from_secs(1), "waited {waited:?}");
        assert_eq!(output.take_problem(), None, "still building");
        let _ = go.send(());
        drop(output);
    }

    /// A hold the owner asked while the first stream built is kept before the stream
    /// plays, and so is the hold's end; a close ends the thread before it plays.
    #[test]
    fn what_was_asked_while_the_first_stream_built_comes_first() {
        let (orders, inbox) = mpsc::channel();
        assert_eq!(asked_meanwhile(&inbox, false), Some(false), "nothing asked");
        let _ = orders.send(Order::Hold(true));
        assert_eq!(asked_meanwhile(&inbox, false), Some(true));
        let _ = orders.send(Order::Hold(false));
        assert_eq!(asked_meanwhile(&inbox, true), Some(false));
        for asked in [true, false] {
            let _ = orders.send(Order::Hold(asked));
        }
        assert_eq!(asked_meanwhile(&inbox, false), Some(false), "the last");
        let _ = orders.send(Order::Hold(true));
        let _ = orders.send(Order::Close);
        assert_eq!(asked_meanwhile(&inbox, false), None, "closed");
        drop(orders);
        assert_eq!(asked_meanwhile(&inbox, false), None, "its owner gone");
    }

    /// A stream as a test builds it: whether it starts, and how often it was told
    /// to play and to pause.
    struct Fake {
        starts: bool,
        device: u8,
        played: std::cell::Cell<u32>,
        paused: std::cell::Cell<u32>,
    }

    impl Paused for Fake {
        type Device = u8;

        fn play(&self) -> Result<(), OutputError> {
            self.played.set(self.played.get() + 1);
            if self.starts {
                Ok(())
            } else {
                Err(OutputError::Device("busy".to_owned()))
            }
        }

        fn pause(&self) {
            self.paused.set(self.paused.get() + 1);
        }

        fn into_device(self) -> u8 {
            self.device
        }
    }

    fn fake(starts: bool, device: u8) -> Fake {
        Fake {
            starts,
            device,
            played: std::cell::Cell::new(0),
            paused: std::cell::Cell::new(0),
        }
    }

    /// A stream built while nothing held the output starts at once; one built while
    /// a hold was asked waits, paused, and starts when the output is let go.
    #[test]
    fn a_built_stream_starts_unless_held() {
        let (stats, mut started) = (Stats::default(), Starts::default());
        let (orders, inbox) = mpsc::channel();
        let mut stall = Stall::new(0, Instant::now());
        let mut current = Some(fake(true, 1));
        assert!(matches!(
            started.built(&inbox, &mut current, &stats),
            Ok(None)
        ));
        assert_eq!(current.as_ref().map(|s| s.played.get()), Some(1));
        assert!(started.ever && !started.unplayed && !started.held);
        let _ = orders.send(Order::Hold(true));
        let mut current = Some(fake(true, 2));
        assert!(matches!(
            started.built(&inbox, &mut current, &stats),
            Ok(None)
        ));
        assert_eq!(current.as_ref().map(|s| s.played.get()), Some(0), "held");
        assert!(started.unplayed && started.held);
        started.hold(true, current.as_ref(), &mut stall, &stats);
        assert_eq!(current.as_ref().map(|s| s.paused.get()), Some(1));
        started.hold(false, current.as_ref(), &mut stall, &stats);
        assert_eq!(current.as_ref().map(|s| s.played.get()), Some(1), "let go");
        assert!(!started.unplayed);
        started.hold(false, current.as_ref(), &mut stall, &stats);
        assert_eq!(current.as_ref().map(|s| s.played.get()), Some(2));
        assert_eq!(stats.take_problem(), None);
        let _ = orders.send(Order::Close);
        assert!(
            started
                .built(&inbox, &mut Some(fake(true, 3)), &stats)
                .is_err()
        );
    }

    /// A stream that builds but won't start is dropped as one that didn't open, its
    /// device answered; while none has played, why is said once, and not after one
    /// has.
    #[test]
    fn a_stream_that_will_not_start_is_one_that_did_not_open() {
        let (stats, mut started) = (Stats::default(), Starts::default());
        let (_orders, inbox) = mpsc::channel();
        let mut current = Some(fake(false, 7));
        assert!(matches!(
            started.built(&inbox, &mut current, &stats),
            Ok(Some(7))
        ));
        assert!(current.is_none());
        assert!(
            stats
                .rebuilt
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .contains("it didn't start")
        );
        assert_eq!(
            stats.take_problem(),
            Some(OutputError::Device("busy".to_owned()))
        );
        assert_eq!(stats.take_problem(), None, "said once");
        let mut fresh = (Stats::default(), Starts::default());
        let mut playing = Some(fake(true, 1));
        let _ = fresh.1.built(&inbox, &mut playing, &fresh.0);
        let mut current = Some(fake(false, 8));
        assert!(matches!(
            fresh.1.built(&inbox, &mut current, &fresh.0),
            Ok(Some(8))
        ));
        assert_eq!(fresh.0.take_problem(), None, "a stream has played");
    }

    /// A stream built while held that won't start when let go stays, for the stall
    /// watch to build again; why is said once while none has played.
    #[test]
    fn a_stream_built_while_held_that_will_not_start_stays() {
        let (stats, mut started) = (Stats::default(), Starts::default());
        let (orders, inbox) = mpsc::channel();
        let mut stall = Stall::new(0, Instant::now());
        let _ = orders.send(Order::Hold(true));
        let mut current = Some(fake(false, 4));
        assert!(matches!(
            started.built(&inbox, &mut current, &stats),
            Ok(None)
        ));
        started.hold(false, current.as_ref(), &mut stall, &stats);
        assert_eq!(
            current.as_ref().map(|s| s.played.get()),
            Some(1),
            "it stays"
        );
        assert_eq!(
            stats.take_problem(),
            Some(OutputError::Device("busy".to_owned()))
        );
        assert!(!started.ever);
    }

    /// A rebuilt stream on another device that won't start leaves what the watch
    /// counted as it was, the streams that never played still the compared
    /// device's, and answers that device; one that starts answers none.
    #[test]
    fn a_rebuilt_stream_that_will_not_start_keeps_the_count_and_the_device() {
        let (stats, mut started) = (Stats::default(), Starts::default());
        let (_orders, inbox) = mpsc::channel();
        let start = Instant::now();
        let at = |ms| start + Duration::from_millis(ms);
        let wait = Duration::from_millis(500);
        let mut stall = Stall::with_first(0, start, wait);
        // Two streams in a row stalled before they had played.
        for ms in [500, 1_000] {
            assert_eq!(stall.look(0, false, at(ms)), Verdict::Stalled);
            stall.rebuilt(0, at(ms));
        }
        let other = |stall: &mut Stall| {
            *stall = Stall::with_first(0, Instant::now(), wait);
            (Some(fake(false, 2)), Some(1))
        };
        let rebuilt = started.rebuild(other, &mut stall, &inbox, &stats);
        assert!(matches!(rebuilt, Ok((None, Some(1)))));
        let later = Instant::now() + Duration::from_millis(600);
        assert_eq!(
            stall.look(0, false, later),
            Verdict::GiveUp,
            "the third in a row"
        );
        let opens = |_: &mut Stall| (Some(fake(true, 3)), Some(1));
        let rebuilt = started.rebuild(opens, &mut stall, &inbox, &stats);
        assert!(matches!(rebuilt, Ok((Some(_), None))));
    }

    /// A first stream that doesn't open is said once, at a later ask, as a device
    /// given up is: not by the open, which answered before it.
    #[test]
    fn a_first_stream_that_does_not_open_is_said_once_later() {
        let (built, done) = mpsc::channel();
        let output = SystemOutput::start(first_then_wait(move || {
            let _ = built.send(());
            Err(OutputError::NoDevice)
        }))
        .unwrap_or_else(|e| panic!("{e}"));
        done.recv_timeout(Duration::from_secs(20))
            .unwrap_or_else(|e| panic!("{e}"));
        let start = Instant::now();
        let told = loop {
            if let Some(told) = output.take_problem() {
                break told;
            }
            assert!(start.elapsed() < Duration::from_secs(20), "never said");
            std::thread::sleep(Duration::from_millis(1));
        };
        assert_eq!(told, OutputError::NoDevice);
        assert_eq!(output.take_problem(), None, "said once");
        output.stats.give_up();
        assert!(
            matches!(output.take_problem(), Some(OutputError::Stalled(_))),
            "a device given up after is said too"
        );
        assert_eq!(output.take_problem(), None);
    }

    /// A quiet output owes the mix the time since its stream went, not the time since
    /// the output opened: a stream lost long after the start isn't made up for at
    /// once, which ran a track's ring dry.
    #[test]
    fn a_quiet_output_mixes_only_the_time_with_no_stream() {
        let blocks = Arc::new(AtomicU32::new(0));
        let counted = Arc::clone(&blocks);
        let callback: Callback = Arc::new(Mutex::new(move |_: &mut [i16]| {
            counted.fetch_add(1, Ordering::Relaxed);
        }));
        let config = OutputConfig::new(48_000, crate::Channels::Stereo, 480);
        let mut quiet = Quiet::new(config);
        let start = quiet.last;
        let ms = |ms| start + Duration::from_millis(ms);
        // A stream played for ten seconds, its watch coming round.
        for at in (0..=10_000).step_by(200) {
            quiet.idle(ms(at));
        }
        quiet.run(ms(10_030), &callback);
        assert_eq!(blocks.load(Ordering::Relaxed), 3, "30 ms of 10 ms blocks");
        quiet.run(ms(10_050), &callback);
        assert_eq!(blocks.load(Ordering::Relaxed), 5);
        // Held a minute, then quiet again: the held time isn't owed either.
        quiet.idle(ms(70_000));
        quiet.run(ms(70_020), &callback);
        assert_eq!(blocks.load(Ordering::Relaxed), 7);
    }

    /// A quiet output whose turns don't end on a block's edge keeps the rate's time:
    /// at 44,100 Hz in blocks of 256 frames, turns of 20 ms owe 882 frames each, and
    /// a second of them mixes the 172 whole blocks of 44,100 frames, not 3 a turn.
    /// A pause past what it may owe is let go.
    #[test]
    fn a_quiet_output_carries_what_is_left_of_a_block() {
        let blocks = Arc::new(AtomicU32::new(0));
        let counted = Arc::clone(&blocks);
        let callback: Callback = Arc::new(Mutex::new(move |_: &mut [i16]| {
            counted.fetch_add(1, Ordering::Relaxed);
        }));
        let config = OutputConfig::new(44_100, crate::Channels::Stereo, 256);
        let mut quiet = Quiet::new(config);
        let start = quiet.last;
        let ms = |ms| start + Duration::from_millis(ms);
        for at in (20..=1_000).step_by(20) {
            quiet.run(ms(at), &callback);
        }
        assert_eq!(blocks.load(Ordering::Relaxed), 172);
        // Ten seconds' pause: 64 blocks, and the rest let go.
        quiet.run(ms(11_000), &callback);
        assert_eq!(blocks.load(Ordering::Relaxed), 236);
        quiet.run(ms(11_020), &callback);
        assert_eq!(blocks.load(Ordering::Relaxed), 239, "from the pause's end");
    }

    /// The watch asks for the default device for a stream on an endpoint itself, and
    /// for one on the default device only where the system doesn't tell of a new
    /// default: on Windows, what the system says moves that stream.
    #[test]
    fn the_watch_looks_for_a_move_only_where_it_isnt_told() {
        let callback: Callback = Arc::new(Mutex::new(|_: &mut [i16]| {}));
        let stats = Arc::new(Stats::default());
        let opener = Opener {
            host: cpal::default_host(),
            config: OutputConfig::new(44_100, crate::Channels::Stereo, 256),
            callback: &callback,
            lost: Arc::new(AtomicBool::new(false)),
            stats: &stats,
            on_the_default: Cell::new(false),
        };
        assert!(opener.looks_for_a_move(), "an endpoint itself");
        opener.on_the_default.set(true);
        assert_eq!(
            opener.looks_for_a_move(),
            !cfg!(windows),
            "the default device"
        );
    }

    /// A first callback given less than the buffer: the empty buffer later is larger.
    #[test]
    fn more_room_than_ever_is_dry_too() {
        let mut dry = Dry::default();
        assert_eq!(dry.left(400), None);
        assert_eq!(dry.left(1_000), Some(0));
        assert_eq!(dry.left(1_000), Some(0));
        assert_eq!(dry.left(999), Some(1));
    }
}
