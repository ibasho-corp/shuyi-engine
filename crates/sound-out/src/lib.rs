//! Sound output: hands a mix to the system and nothing else. [`Output`] calls a
//! callback for samples, from the system's audio thread where there is one, and the
//! callback knows nothing of where they go.
//!
//! - On Windows, Linux and macOS it is CPAL (`system`): WASAPI, ALSA and Core Audio.
//!   It takes the device's format, converts at the boundary ([`convert`]) and comes
//!   back on the new default device when one goes away.
//! - In the browser it is a worklet of our own (`web`, and `sound.js` beside the
//!   page), which the page's one thread feeds with blocks.
//! - [`Output::null`] calls the callback on a timer and discards what it gives: for
//!   tests, and a machine with no sound, where a caller picks it over a crash.
//!
//! [`handover`] moves what can't cross as plain data to a thread that may neither
//! allocate nor free. Everything that isn't safe code is in `sys`.

#![cfg_attr(docsrs, feature(doc_cfg))]

mod convert_impl;
#[cfg(not(target_arch = "wasm32"))]
mod firsts;
#[cfg(not(target_arch = "wasm32"))]
mod null;
mod sys;
#[cfg(any(windows, target_os = "linux", target_os = "macos"))]
mod system;
#[cfg(target_arch = "wasm32")]
pub mod web;

use std::sync::{Arc, Mutex};

use shuyi_sound::Channels;

/// How samples become what a device takes.
pub mod convert {
    pub use crate::convert_impl::{Boundary, DeviceSample};
}

pub use sys::{HandOut, HandTo, handover};

/// Raises the calling thread, a worker that keeps a stream ahead of the mix, above
/// the game's thread and below the output's own: a worker of normal priority can
/// wait for a core on a busy machine past what its ring holds, and the track stalls.
/// Its decoding never keeps the mix waiting. Call it once, at the thread's start; it
/// lasts as long as the thread. Whether it was raised: on Windows, to the highest
/// priority of its class; on macOS, to a time-constraint policy of its own, a short
/// computation in each period of its loop, or else the user-interactive class;
/// elsewhere it isn't yet, and says false.
pub fn raise_worker() -> bool {
    #[cfg(any(windows, target_os = "macos"))]
    return sys::raised::worker();
    #[cfg(not(any(windows, target_os = "macos")))]
    false
}

/// The callback, shared with whichever stream is running now. Only one stream runs
/// at a time, so its `try_lock` always gets it: it never waits.
type Callback = Arc<Mutex<dyn FnMut(&mut [i16]) + Send>>;

/// What an output is asked for: the format of what its callback writes. The device's
/// own may differ, and [`convert`] makes up the difference.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct OutputConfig {
    /// Frames a second.
    pub rate: u32,
    /// How many channels a frame has.
    pub channels: Channels,
    /// How many frames the callback is asked for at a time, at most.
    pub frames: u32,
}

impl OutputConfig {
    /// These.
    pub const fn new(rate: u32, channels: Channels, frames: u32) -> Self {
        Self {
            rate,
            channels,
            frames,
        }
    }
}

/// Why an output didn't open.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum OutputError {
    /// There is nothing to play on.
    #[error("no sound device")]
    NoDevice,
    /// This target has no way out yet, or this page can't use one.
    #[error("no sound output here: {0}")]
    Unavailable(String),
    /// The device or the system refused.
    #[error("the sound device refused: {0}")]
    Device(String),
    /// The output opened, but its device's streams stopped asking for sound each time
    /// they were built, with no error: it goes on as having no device
    /// ([`Output::take_problem`]).
    #[error("the sound device stopped asking for sound: {0}")]
    Stalled(String),
}

/// An open output. The callback runs until it is dropped.
pub struct Output {
    inner: Inner,
    rate: u32,
}

enum Inner {
    #[cfg(not(target_arch = "wasm32"))]
    Null(null::NullOutput),
    #[cfg(any(windows, target_os = "linux", target_os = "macos"))]
    System(system::SystemOutput),
    #[cfg(target_arch = "wasm32")]
    Web(web::WebOutput),
}

impl std::fmt::Debug for Output {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Output")
            .field("rate", &self.rate)
            .finish_non_exhaustive()
    }
}

impl Output {
    /// The rate the device runs at, if there is one to ask: a mix at that rate needs
    /// no conversion on its way out.
    pub fn preferred_rate() -> Option<u32> {
        #[cfg(any(windows, target_os = "linux", target_os = "macos"))]
        return system::preferred_rate();
        #[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
        None
    }

    /// Opens the system's output, or says why it can't. On Windows, Linux and macOS
    /// it answers at once, and its stream is built on the output's own thread after:
    /// a device that sleeps holds that build until it wakes, about a second on some,
    /// and the caller's frame doesn't wait for it. Until the stream calls back the
    /// callback isn't called. A stream that doesn't open is said once by
    /// [`take_problem`](Self::take_problem), and the output goes on as having no
    /// device for now, its callback on a clock of its own, a stream tried again now
    /// and then.
    pub fn open(
        config: OutputConfig,
        callback: impl FnMut(&mut [i16]) + Send + 'static,
    ) -> Result<Self, OutputError> {
        Self::open_shared(config, Arc::new(Mutex::new(callback)))
    }

    fn open_shared(config: OutputConfig, callback: Callback) -> Result<Self, OutputError> {
        #[cfg(any(windows, target_os = "linux", target_os = "macos"))]
        return system::SystemOutput::open(config, callback).map(|output| Self {
            inner: Inner::System(output),
            rate: config.rate,
        });
        #[cfg(target_arch = "wasm32")]
        return web::WebOutput::open(config, callback, false).map(|output| Self {
            rate: output.rate(),
            inner: Inner::Web(output),
        });
        #[cfg(not(any(
            windows,
            target_os = "linux",
            target_os = "macos",
            target_arch = "wasm32"
        )))]
        {
            let _ = (config, callback);
            Err(OutputError::Unavailable(
                "this system's output isn't written yet".to_owned(),
            ))
        }
    }

    /// An output that calls `callback` on a timer and discards what it gives.
    pub fn null(config: OutputConfig, callback: impl FnMut(&mut [i16]) + Send + 'static) -> Self {
        Self::null_shared(config, Arc::new(Mutex::new(callback)))
    }

    fn null_shared(config: OutputConfig, callback: Callback) -> Self {
        #[cfg(target_arch = "wasm32")]
        {
            // Only the page's own timer can call it: the worklet's never runs.
            let output = web::WebOutput::open(config, callback, true);
            match output {
                Ok(output) => Self {
                    rate: output.rate(),
                    inner: Inner::Web(output),
                },
                Err(_) => Self {
                    rate: config.rate,
                    inner: Inner::Web(web::WebOutput::idle(config.rate)),
                },
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        Self {
            rate: config.rate,
            inner: Inner::Null(null::NullOutput::open(config, callback)),
        }
    }

    /// The system's output, or, if it won't open, [`null`](Self::null) and why: no
    /// sound rather than a crash, and the caller's to say once. On Windows, Linux and
    /// macOS the system's output opens before its stream is built
    /// ([`open`](Self::open)), so a stream that won't open is said later, once, by
    /// [`take_problem`](Self::take_problem), not here.
    pub fn open_or_null(
        config: OutputConfig,
        callback: impl FnMut(&mut [i16]) + Send + 'static,
    ) -> (Self, Option<OutputError>) {
        let callback: Callback = Arc::new(Mutex::new(callback));
        match Self::open_shared(config, Arc::clone(&callback)) {
            Ok(output) => (output, None),
            Err(error) => (Self::null_shared(config, callback), Some(error)),
        }
    }

    /// The rate its callback's samples play at.
    pub const fn rate(&self) -> u32 {
        self.rate
    }

    /// How many times the system's stream was built again, as when its device went
    /// away, and how many of its callbacks were silence instead of the mix. Nothing
    /// asks this but a probe, to say what a recording went through: 0 and 0 where
    /// there is no stream to build.
    #[cfg_attr(
        not(any(windows, target_os = "linux", target_os = "macos")),
        allow(clippy::unused_self)
    )]
    pub fn stats(&self) -> (u32, u32) {
        #[cfg(any(windows, target_os = "linux", target_os = "macos"))]
        if let Inner::System(output) = &self.inner {
            return output.stats();
        }
        (0, 0)
    }

    /// How many times the system's stream found the device's buffer empty: its
    /// callback came late, and the device played silence until it did, a gap a
    /// player hears. Nothing asks this but a probe, to tell a gap in a recording
    /// that is the output's from one that isn't: 0 where there is no stream, and on
    /// Linux and macOS, where a callback's size doesn't say how full the buffer is.
    #[cfg_attr(
        not(any(windows, target_os = "linux", target_os = "macos")),
        allow(clippy::unused_self)
    )]
    pub fn dry_callbacks(&self) -> u32 {
        #[cfg(any(windows, target_os = "linux", target_os = "macos"))]
        if let Inner::System(output) = &self.inner {
            return output.dry_callbacks();
        }
        0
    }

    /// The longest from one of the system's callbacks beginning to the next, and the
    /// longest one ran: the device's buffer drains for as long as either, as the
    /// system has a callback's samples only once it returns. Nothing asks this but a
    /// probe, to say how near the output came to a gap and why; zeros where there is
    /// no stream.
    #[cfg_attr(
        not(any(windows, target_os = "linux", target_os = "macos")),
        allow(clippy::unused_self)
    )]
    pub fn callback_pace(&self) -> (std::time::Duration, std::time::Duration) {
        #[cfg(any(windows, target_os = "linux", target_os = "macos"))]
        if let Inner::System(output) = &self.inner {
            return output.pace();
        }
        (std::time::Duration::ZERO, std::time::Duration::ZERO)
    }

    /// The least sound the device's buffer still held as one of the system's
    /// callbacks came, zero for a callback that found it dry
    /// ([`dry_callbacks`](Self::dry_callbacks)), with the time from the callback
    /// before it beginning and how long that one ran: whether the thread came late or
    /// the mix ran long. Nothing asks this but a probe; `None` where there is no
    /// stream, and where [`dry_callbacks`](Self::dry_callbacks) counts nothing.
    #[cfg_attr(
        not(any(windows, target_os = "linux", target_os = "macos")),
        allow(clippy::unused_self)
    )]
    pub fn least_margin(
        &self,
    ) -> Option<(
        std::time::Duration,
        std::time::Duration,
        std::time::Duration,
    )> {
        #[cfg(any(windows, target_os = "linux", target_os = "macos"))]
        if let Inner::System(output) = &self.inner {
            return output.closest().map(|c| (c.margin, c.gap, c.took));
        }
        None
    }

    /// The callbacks that led to the [`least_margin`](Self::least_margin), oldest
    /// first and it last, at most sixteen: each one's time since the one before it
    /// began, the frames of room it was given, and how far ahead of their playing its
    /// samples were, as the system predicts it. Nothing asks this but a probe, to see
    /// a pass come late and the passes after it; empty where there is no margin.
    #[cfg_attr(
        not(any(windows, target_os = "linux", target_os = "macos")),
        allow(clippy::unused_self)
    )]
    pub fn margin_trail(&self) -> Vec<(std::time::Duration, u32, std::time::Duration)> {
        #[cfg(any(windows, target_os = "linux", target_os = "macos"))]
        if let Inner::System(output) = &self.inner {
            return output.closest().map_or_else(Vec::new, |c| {
                c.trail.steps().map(|s| (s.gap, s.room, s.ahead)).collect()
            });
        }
        Vec::new()
    }

    /// Whether the system's audio thread runs above the game's, as a buffer of a
    /// few tens of milliseconds needs on a busy machine: false where there is no
    /// such thread, or the system refused.
    #[cfg_attr(
        not(any(windows, target_os = "linux", target_os = "macos")),
        allow(clippy::unused_self)
    )]
    pub fn raised_priority(&self) -> bool {
        #[cfg(any(windows, target_os = "linux", target_os = "macos"))]
        if let Inner::System(output) = &self.inner {
            return output.raised_priority();
        }
        false
    }

    /// How many times the system called for samples, and how many frames it asked for
    /// in all: whether a stream that opened runs. Nothing asks this but a probe; 0 and 0
    /// where there is no stream.
    #[cfg_attr(
        not(any(windows, target_os = "linux", target_os = "macos")),
        allow(clippy::unused_self)
    )]
    pub fn calls(&self) -> (u32, u32) {
        #[cfg(any(windows, target_os = "linux", target_os = "macos"))]
        if let Inner::System(output) = &self.inner {
            return output.calls();
        }
        (0, 0)
    }

    /// Why the system's stream was last built again, empty if it never was. Nothing
    /// asks this but a probe.
    #[cfg_attr(
        not(any(windows, target_os = "linux", target_os = "macos")),
        allow(clippy::unused_self)
    )]
    pub fn rebuilt_because(&self) -> String {
        #[cfg(any(windows, target_os = "linux", target_os = "macos"))]
        if let Inner::System(output) = &self.inner {
            return output.rebuilt();
        }
        String::new()
    }

    /// How many times the system said the device's buffer ran dry, how many streams
    /// were built again for having stopped calling back, and how many other errors the
    /// system gave. Nothing asks this but a probe; zeros where there is no stream.
    #[cfg_attr(
        not(any(windows, target_os = "linux", target_os = "macos")),
        allow(clippy::unused_self)
    )]
    pub fn glitches(&self) -> (u32, u32, u32) {
        #[cfg(any(windows, target_os = "linux", target_os = "macos"))]
        if let Inner::System(output) = &self.inner {
            return output.glitches();
        }
        (0, 0, 0)
    }

    /// How far ahead of their playing a callback's samples were at the most, as the
    /// system predicts it: the device's buffer, which a sound waits behind. Nothing
    /// asks this but a probe; zero where there is no stream.
    #[cfg_attr(
        not(any(windows, target_os = "linux", target_os = "macos")),
        allow(clippy::unused_self)
    )]
    pub fn ahead(&self) -> std::time::Duration {
        #[cfg(any(windows, target_os = "linux", target_os = "macos"))]
        if let Inner::System(output) = &self.inner {
            return output.ahead();
        }
        std::time::Duration::ZERO
    }

    /// When its callback was first called, by any of the system's streams or by
    /// [`null`](Self::null)'s timer, and when a call first gave samples that weren't
    /// silence (the moment that call began): each `None` until it has. A device that
    /// wakes from a power save calls back late, and a sound asked for at the open is
    /// heard that late; the caller counts from when it asked for the output, the
    /// system's attempts and a fallback to `null` included. Nothing asks this but a
    /// probe; `None` and `None` on the web.
    #[cfg_attr(target_arch = "wasm32", allow(clippy::unused_self))]
    pub fn firsts(&self) -> (Option<std::time::Instant>, Option<std::time::Instant>) {
        match &self.inner {
            #[cfg(not(target_arch = "wasm32"))]
            Inner::Null(output) => output.firsts(),
            #[cfg(any(windows, target_os = "linux", target_os = "macos"))]
            Inner::System(output) => output.firsts(),
            #[cfg(target_arch = "wasm32")]
            Inner::Web(_) => (None, None),
        }
    }

    /// The system's device and format its stream plays on, as the system names them:
    /// for a probe's log, to say where the sound went. Empty where there is no stream.
    #[cfg_attr(
        not(any(windows, target_os = "linux", target_os = "macos")),
        allow(clippy::unused_self)
    )]
    pub fn device(&self) -> String {
        #[cfg(any(windows, target_os = "linux", target_os = "macos"))]
        if let Inner::System(output) = &self.inner {
            return output.device();
        }
        String::new()
    }

    /// Why an output that opened went silent since, the first time it is asked after
    /// it did, and `None` before and after: the caller's to say once, as
    /// [`open_or_null`](Self::open_or_null)'s reason is. The system's output says
    /// why its first stream didn't open ([`OutputError::NoDevice`] or
    /// [`OutputError::Device`]), as it opens before that stream is built; and it
    /// gives its device up when each stream it builds stops calling back before it
    /// has played ([`OutputError::Stalled`]). Either way it then goes on as having no
    /// device, the callback running on its own clock, rather than hold a stream that
    /// plays nothing.
    #[cfg_attr(
        not(any(windows, target_os = "linux", target_os = "macos")),
        allow(clippy::unused_self)
    )]
    pub fn take_problem(&self) -> Option<OutputError> {
        #[cfg(any(windows, target_os = "linux", target_os = "macos"))]
        if let Inner::System(output) = &self.inner {
            return output.take_problem();
        }
        None
    }

    /// Stops calling the callback, for as long as the system suspends the game.
    pub fn suspend(&self) {
        self.hold(true);
    }

    /// Goes on calling it after [`suspend`](Self::suspend).
    pub fn resume(&self) {
        self.hold(false);
    }

    fn hold(&self, on: bool) {
        match &self.inner {
            #[cfg(not(target_arch = "wasm32"))]
            Inner::Null(output) => output.hold(on),
            #[cfg(any(windows, target_os = "linux", target_os = "macos"))]
            Inner::System(output) => output.hold(on),
            #[cfg(target_arch = "wasm32")]
            Inner::Web(output) => output.hold(on),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::{Duration, Instant};

    use super::*;

    const CONFIG: OutputConfig = OutputConfig::new(48_000, Channels::Stereo, 48);

    fn counting() -> (Arc<AtomicUsize>, impl FnMut(&mut [i16]) + Send + 'static) {
        let count = Arc::new(AtomicUsize::new(0));
        let inner = Arc::clone(&count);
        (count, move |out: &mut [i16]| {
            inner.fetch_add(out.len(), Ordering::AcqRel);
        })
    }

    fn wait_for(count: &AtomicUsize, more_than: usize) {
        let start = Instant::now();
        while count.load(Ordering::Acquire) <= more_than {
            assert!(start.elapsed() < Duration::from_secs(20), "it never asked");
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    #[test]
    fn the_null_output_runs_at_the_rate_it_was_asked_for_and_can_be_held() {
        let (count, callback) = counting();
        let output = Output::null(CONFIG, callback);
        assert_eq!(output.rate(), 48_000);
        assert_eq!(output.stats(), (0, 0), "it has no stream to build or lose");
        assert_eq!(output.dry_callbacks(), 0, "nor a buffer to run dry");
        assert_eq!(output.least_margin(), None, "nor a margin left in one");
        assert!(
            output.margin_trail().is_empty(),
            "nor callbacks leading to one"
        );
        assert_eq!(
            output.callback_pace(),
            (Duration::ZERO, Duration::ZERO),
            "nor a system's callbacks to time"
        );
        assert!(!output.raised_priority(), "nor a system thread");
        assert_eq!(output.take_problem(), None, "nor a device to give up");
        assert!(format!("{output:?}").contains("48000"));
        wait_for(&count, 0);
        assert_eq!(
            count.load(Ordering::Acquire) % 96,
            0,
            "whole blocks of stereo"
        );
        output.suspend();
        std::thread::sleep(Duration::from_millis(20));
        let held = count.load(Ordering::Acquire);
        std::thread::sleep(Duration::from_millis(30));
        assert_eq!(count.load(Ordering::Acquire), held, "it stopped asking");
        output.resume();
        wait_for(&count, held);
    }

    /// The null output counts when it first called the callback, and when the
    /// callback first gave sound: here only from its fourth call.
    #[test]
    fn the_null_output_says_when_it_first_called_and_first_sounded() {
        let calls = Arc::new(AtomicUsize::new(0));
        let counted = Arc::clone(&calls);
        let asked = Instant::now();
        let output = Output::null(CONFIG, move |out: &mut [i16]| {
            if counted.fetch_add(1, Ordering::AcqRel) >= 3 {
                out.fill(7);
            }
        });
        let firsts = |done: &dyn Fn((Option<Instant>, Option<Instant>)) -> bool| {
            let start = Instant::now();
            loop {
                let firsts = output.firsts();
                if done(firsts) {
                    return firsts;
                }
                assert!(start.elapsed() < Duration::from_secs(20), "{firsts:?}");
                std::thread::sleep(Duration::from_millis(1));
            }
        };
        let (call, _) = firsts(&|(call, _)| call.is_some());
        assert!(call.is_some_and(|call| call >= asked), "{call:?}");
        let (again, sound) = firsts(&|(_, sound)| sound.is_some());
        assert_eq!(again, call, "the first is kept");
        assert!(
            calls.load(Ordering::Acquire) >= 4,
            "silent until the fourth"
        );
        assert!(sound > call, "{sound:?} after {call:?}");
    }

    /// Whatever the machine has, a device or none (as CI's have none), the caller gets
    /// an output whose callback runs: the system's, which discards while it has no
    /// stream, or one that discards and the reason the system's wouldn't open, never
    /// a crash.
    #[test]
    fn the_system_or_a_quiet_output_and_why() {
        let (count, callback) = counting();
        let (output, problem) = Output::open_or_null(CONFIG, callback);
        if let Some(problem) = &problem {
            assert_eq!(output.stats(), (0, 0), "{problem}: it discards");
        }
        assert_eq!(output.rate(), 48_000, "{problem:?}");
        wait_for(&count, 0);
    }

    /// Where the system has an output, it opens with no reason given: a stream that
    /// won't open is said later, by `take_problem`.
    #[cfg(any(windows, target_os = "linux", target_os = "macos"))]
    #[test]
    fn the_systems_output_opens_before_its_stream() {
        let (_, callback) = counting();
        let (_output, problem) = Output::open_or_null(CONFIG, callback);
        assert_eq!(problem, None);
    }

    /// Off Windows and macOS a worker isn't raised yet, and says so; on those
    /// `sys.rs`'s tests say what it is raised to.
    #[cfg(not(any(windows, target_os = "macos")))]
    #[test]
    fn a_worker_off_windows_and_macos_says_it_wasnt_raised() {
        assert!(!raise_worker());
    }

    #[test]
    fn errors_say_what_went_wrong() {
        assert_eq!(OutputError::NoDevice.to_string(), "no sound device");
        let refused = OutputError::Device("busy".to_owned());
        assert_eq!(refused.to_string(), "the sound device refused: busy");
        let stalled = OutputError::Stalled("3 streams".to_owned());
        assert_eq!(
            stalled.to_string(),
            "the sound device stopped asking for sound: 3 streams"
        );
    }
}
