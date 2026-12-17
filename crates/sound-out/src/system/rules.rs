//! The rules the system's output keeps a stream by, apart from CPAL so that they are
//! tested alone: how its first stream is built without the opener waiting, how much
//! buffer a stream asks for, the silence it starts with, which errors end one, when one that went quiet counts
//! as lost, and the audio thread's priority where it isn't raised.

use std::ffi::OsStr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use cpal::{BufferSize, ErrorKind, SupportedBufferSize};

use crate::OutputError;

/// Whether a stream asks for [`buffer_size`]'s frames rather than the system's own
/// choice: on Linux, where ALSA's own choice through a sound server's plugin can be
/// seconds of buffer.
pub(super) const FIXED_BUFFER: bool = cfg!(target_os = "linux");

/// The milliseconds of one pass of Windows' audio engine in shared mode: it takes a
/// stream's samples a period at a time, and signals the stream after each.
pub(super) const ENGINE_PASS_MS: u32 = 10;

/// The milliseconds of the whole buffer a Windows stream asks WASAPI to keep
/// ([`whole_buffer`]), where the system's least is about 22 ms: three of the
/// engine's passes and 2 ms (decision `D-2026-12-16.7`). The engine now and then
/// takes a stream's periods early, into its own pipeline, and gives the time back by
/// skipping a pass: on one or two runners in seventeen, 40 to 105 times a minute it
/// took two periods between two callbacks that came on time (CI runs 49726412012 and
/// 49738004272), and once three, which emptied 22 ms and left 8 ms of silence
/// (49484649929). A stream's thread and its mix can't help it; only what is in the
/// buffer when the engine takes it does.
pub(super) const WINDOWS_BUFFER_MS: u32 = 3 * ENGINE_PASS_MS + 2;

/// [`WINDOWS_BUFFER_MS`] where a stream asks for its whole buffer, on Windows.
/// Elsewhere none: a fixed size there is a block ([`buffer_size`]).
pub(super) const WHOLE_BUFFER_MS: Option<u32> = if cfg!(windows) {
    Some(WINDOWS_BUFFER_MS)
} else {
    None
};

/// The milliseconds of silence a stream starts with ([`Lead`]): on Windows, one pass
/// of the audio engine, which is 10 ms in shared mode. The engine now and then fades a
/// stream's first pass in, from nothing to full over its 10 ms: in CI run 49484649929,
/// 3 of 720 in-house recordings had their sound's first 441 frames at 44,100 Hz so
/// faded, each from the stream's first frame, the rest of the sound equal to a clean
/// run's sample for sample (`tools/platform-facts.ron`). Nothing the output asks for
/// says so, and no page of Microsoft's names it. Elsewhere none, as no recording showed
/// it.
pub(super) const LEAD_MS: u32 = if cfg!(windows) { ENGINE_PASS_MS } else { 0 };

/// The silence a stream writes before the first frame of its mix: [`LEAD_MS`] of the
/// device's frames, so that whatever the system does to a stream's first pass falls
/// on silence and no sound starts at a stream's first frame. Nothing of the mix is
/// skipped: it starts that much later. Each stream has its own, the first and each
/// one built again after it.
#[derive(Debug)]
pub(super) struct Lead {
    /// The samples of silence still to write.
    left: usize,
}

impl Lead {
    /// `ms` of silence at `rate`, in whole frames of `channels`.
    pub(super) fn new(rate: u32, channels: usize, ms: u32) -> Self {
        let frames = u64::from(rate) * u64::from(ms) / 1000;
        Self {
            left: usize::try_from(frames)
                .unwrap_or(usize::MAX)
                .saturating_mul(channels),
        }
    }

    /// Writes what is left of the silence at the start of `out`, and gives back the
    /// rest of `out`, for the mix: all of it once the silence is written.
    pub(super) fn write<'a, T: Copy>(&mut self, out: &'a mut [T], silence: T) -> &'a mut [T] {
        let (lead, rest) = out.split_at_mut(self.left.min(out.len()));
        lead.fill(silence);
        self.left -= lead.len();
        rest
    }
}

/// The variable a player sets to ask `PulseAudio`'s client library, and so ALSA's
/// plugin for it, for a buffer of so many milliseconds: common advice against
/// crackling under Wine and Proton.
pub(super) const PULSE_LATENCY: &str = "PULSE_LATENCY_MSEC";

/// [`PULSE_LATENCY`]'s milliseconds, from its value: whole and above zero, or none,
/// as the library ignores any other.
pub(super) fn pulse_latency(value: Option<&OsStr>) -> Option<u32> {
    value?.to_str()?.parse().ok().filter(|&ms| ms > 0)
}

/// The frames a stream asks to be called for: about 20 ms when `fixed`, inside what
/// the device allows; otherwise the system's own choice, as on macOS. Windows asks
/// for its whole buffer instead ([`whole_buffer`]).
///
/// Under [`PULSE_LATENCY`]'s `latency_ms`, at most half that: ALSA's plugin for
/// `PulseAudio` calls a stream whose blocks are about as long as the buffer the
/// variable gives, or longer, once or never, and nothing is heard. Measured in CI at
/// 44,100 Hz on `PulseAudio` 16.1:
/// blocks of 882 frames stalled at 20 ms, of 1,764 at 20, of 4,410 at 20 to 100,
/// and the plugin's own choice at 20; on `PipeWire` 1.0's server for it, 1,764 at 20
/// and 30 and 4,410 at 20 to 60. Half the latency played at each of 1, 2, 5, 10, 15,
/// 20, 25, 30, 60 and 100 on both. `PipeWire`'s own ALSA plugin ignores the
/// variable, and played every block at each.
pub(super) fn buffer_size(
    supported: &SupportedBufferSize,
    rate: u32,
    fixed: bool,
    latency_ms: Option<u32>,
) -> BufferSize {
    if !fixed {
        return BufferSize::Default;
    }
    let mut want = (rate / 50).max(1);
    if let Some(ms) = latency_ms {
        let half = u64::from(rate) * u64::from(ms) / 2_000;
        want = want.min(u32::try_from(half).unwrap_or(u32::MAX).max(1));
    }
    match *supported {
        SupportedBufferSize::Range { min, max } => BufferSize::Fixed(want.max(min).min(max)),
        SupportedBufferSize::Unknown => BufferSize::Fixed(want),
    }
}

/// A buffer of `ms` at `rate`, whole: what CPAL's fixed size means on WASAPI, the
/// duration `IAudioClient::Initialize` is asked for, while the engine still calls back
/// each pass. CPAL says such a stream's buffer range is one period, its stand-in for a
/// software stack's having none, so the range isn't read: shared mode takes any
/// duration, and gives at least the system's least.
pub(super) fn whole_buffer(rate: u32, ms: u32) -> BufferSize {
    let frames = u64::from(rate) * u64::from(ms) / 1000;
    BufferSize::Fixed(u32::try_from(frames).unwrap_or(u32::MAX).max(1))
}

/// Whether a system's errors with no kind of their own pass, as long as the stream
/// still calls back: on Linux, ALSA's plugin for `PulseAudio` says an I/O error early
/// in a stream that plays on (`snd_pcm_avail_delay`, 4 scenarios in 36 of CI run
/// 45205209022), and building it again would cut the sound. A stream
/// that did end stops calling back, and [`Stall`] builds it again.
pub(super) const PASSING_BACKEND_ERRORS: bool = cfg!(target_os = "linux");

/// Whether an error of `kind` is one a stream plays on through, counted at most and
/// never built again for (ADR-0202):
///
/// - an xrun, which the system recovers from under the stream: on Linux CPAL prepares
///   ALSA's PCM again after `-EPIPE`, or resumes it after `-ESTRPIPE`, as ALSA's PCM
///   interface says to, and on macOS it reports Core Audio's processor overload;
/// - the default device changed under a stream that goes on: on macOS CPAL's default
///   stream is Core Audio's default output unit, and CPAL says so when the default
///   moves. Whether the stream follows, the output's watch decides, by the endpoint's
///   id;
/// - a priority refused, as the stream plays at the one it has.
pub(super) const fn plays_on(kind: ErrorKind) -> bool {
    matches!(
        kind,
        ErrorKind::Xrun | ErrorKind::DeviceChanged | ErrorKind::RealtimeDenied
    )
}

/// Whether an error of `kind` ends a stream, so that it is built again at once: the
/// device or the system is gone, the stream is no use, or the error is one the system
/// couldn't name (`backend_passes`: unless such errors pass, as on Linux). What
/// [`plays_on`] never reaches here.
pub(super) const fn ends_the_stream(kind: ErrorKind, backend_passes: bool) -> bool {
    !matches!(kind, ErrorKind::BackendError if backend_passes)
}

/// How long a stream that plays may go without a callback before it counts as lost: a
/// stream on ALSA's plugin for `PulseAudio` can stop calling back with no error at all,
/// and every system calls back many times a second.
const STALLED: Duration = Duration::from_millis(500);

/// How long a stream that has made no callback since it started may wait for its
/// first before it counts as lost. On Windows a device that has idled
/// a while powers up as the stream opens and starts: on a Realtek laptop's S/PDIF
/// output, idle a minute, WASAPI's first event came about 0.6 s after the stream
/// opened, past [`STALLED`], and the stream built again for it waited too, a tenth
/// of a second later than the first would have played. Elsewhere [`STALLED`], as a
/// stream on Linux that never calls back (3350, 3360) is built again soon.
pub(super) const FIRST_CALL: Duration = if cfg!(windows) {
    Duration::from_secs(2)
} else {
    STALLED
};

/// How long after it was built a stream must still be calling back, with a callback
/// after its first, for it to have played: a stall after that is the stream's, and
/// the next may play. Its first callback alone never is, so that one late callback
/// inside [`FIRST_CALL`]'s wait is no playing. A stream that
/// stalls before it has played is the device's way: under a `PULSE_LATENCY_MSEC`
/// shorter than its blocks, ALSA's plugin for `PulseAudio` calls back once and never
/// again, however often the stream is built.
const PLAYED: Duration = Duration::from_secs(1);

/// How many streams in a row may stall before they had played, before the output gives
/// up on the device and goes on as having none: building more would only hold a stream
/// that plays nothing.
pub(super) const GIVE_UP: u32 = 3;

/// What the watch makes of a stream at a look.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Verdict {
    /// It calls back, or is held, or hasn't been quiet long enough to say.
    Plays,
    /// It stopped calling back: build another.
    Stalled,
    /// It stopped calling back, and so did the [`GIVE_UP`] streams before it, each
    /// before it had played: give the device up.
    GiveUp,
}

/// Tells a stream that stopped calling back, as a lost one doesn't always say so, and
/// a device whose every stream does.
#[derive(Debug, Clone, Copy)]
pub(super) struct Stall {
    calls: u32,
    /// The callbacks when the stream started: as many now, it has made none.
    from: u32,
    /// How long a stream that has made none waits for its first ([`FIRST_CALL`]).
    first: Duration,
    since: Instant,
    /// When the stream was built.
    built: Instant,
    /// Whether the watch has seen the stream call back, unheld.
    called: bool,
    /// Whether the stream called back [`PLAYED`] after it was built, past its first.
    played: bool,
    /// How many streams in a row stalled before they had played.
    streak: u32,
}

impl Stall {
    pub(super) const fn new(calls: u32, now: Instant) -> Self {
        Self::with_first(calls, now, FIRST_CALL)
    }

    /// [`new`](Self::new), a stream with no callback yet waiting `first` for one.
    pub(super) const fn with_first(calls: u32, now: Instant, first: Duration) -> Self {
        Self {
            calls,
            from: calls,
            first,
            since: now,
            built: now,
            called: false,
            played: false,
            streak: 0,
        }
    }

    /// A stream was built again at `now`, its callbacks numbering `calls`: the wait
    /// starts again, and the streak goes on.
    pub(super) const fn rebuilt(&mut self, calls: u32, now: Instant) {
        *self = Self {
            streak: self.streak,
            ..Self::with_first(calls, now, self.first)
        };
    }

    /// What a stream whose callbacks number `calls` at `now` is: stalled when it has
    /// made none for [`STALLED`], or for its first-callback allowance
    /// ([`FIRST_CALL`]) while it has made none since it started. A held stream is
    /// meant to be quiet, so it never has.
    /// A callback [`PLAYED`] after the stream was built, and not its first, ends the
    /// streak, and the stream's own stall later doesn't start another.
    pub(super) fn look(&mut self, calls: u32, held: bool, now: Instant) -> Verdict {
        if held || calls != self.calls {
            let again = !held && self.called;
            self.called |= !held;
            if again && now.duration_since(self.built) >= PLAYED {
                self.played = true;
                self.streak = 0;
            }
            self.calls = calls;
            self.since = now;
            return Verdict::Plays;
        }
        let wait = if calls == self.from {
            self.first
        } else {
            STALLED
        };
        if now.duration_since(self.since) < wait {
            return Verdict::Plays;
        }
        // Counted once: the next look is of the stream built for it.
        self.since = now;
        if self.played {
            return Verdict::Stalled;
        }
        self.streak += 1;
        if self.streak >= GIVE_UP {
            Verdict::GiveUp
        } else {
            Verdict::Stalled
        }
    }

    /// The stream was let go at `now`, its callbacks numbering `calls`: the wait
    /// starts here, not at the last look while it was held, which a busy thread
    /// may have taken long before. Whether it plays is counted from here too.
    pub(super) const fn resumed(&mut self, calls: u32, now: Instant) {
        self.rebuilt(calls, now);
    }
}

/// A problem the output's owner is told once: the first time it asks after there is
/// one, however often it asks, and however often the problem comes again.
#[derive(Debug, Default)]
pub(super) struct TellOnce {
    problem: Mutex<Option<OutputError>>,
    told: AtomicBool,
}

impl TellOnce {
    /// There is `problem`: the latest is the one told.
    pub(super) fn keep(&self, problem: OutputError) {
        *self.problem.lock().unwrap_or_else(PoisonError::into_inner) = Some(problem);
    }

    /// The problem, the first time it is asked for after there is one.
    pub(super) fn take(&self) -> Option<OutputError> {
        let problem = self.problem.lock().unwrap_or_else(PoisonError::into_inner);
        let problem = problem.as_ref()?;
        (!self.told.swap(true, Ordering::AcqRel)).then(|| problem.clone())
    }
}

/// The output's first stream, which `build` makes on the output's own thread after
/// the open has answered: a device asleep holds the build until it wakes, about a
/// second after a quiet minute on a Realtek laptop's S/PDIF output (3369), and the
/// one who opened is the game's thread, whose frame would wait as long (3370). A
/// build that fails is kept in `refused`, for the owner to be told once at a later
/// frame, and the thread goes on as it does when a stream is lost: with none, the
/// mix running on its own clock, a stream tried again now and then.
pub(super) fn first_stream<S>(
    build: impl FnOnce() -> Result<S, OutputError>,
    refused: &TellOnce,
) -> Option<S> {
    build()
        .inspect_err(|error| refused.keep(error.clone()))
        .ok()
}

/// Whether the system's default device is a device of its own that follows the
/// default, beside the endpoints themselves, so that a stream that won't open on it
/// can be opened on the endpoint that is the default now: WASAPI's in CPAL 0.18.
/// ALSA's `default` is the only way to the sound server. Core Audio's is a device of
/// its own too, the default output unit, but nothing refuses it as WASAPI's default
/// was refused, and the watch moves its stream by the endpoint's id.
pub(super) const ENDPOINT_ITSELF: bool = cfg!(windows);

/// `first`, a stream opened on the system's default device, or where that refused and
/// the default is a device of its own (`itself`, as [`ENDPOINT_ITSELF`]), one opened
/// on the endpoint that is the default now, which `endpoint` opens if it finds one.
/// With the stream comes why the default refused, when it did. On Windows the default
/// device refused for seconds after a jack went in or out ("Cannot change thread mode
/// after it is set"), while the endpoint itself opened at once. The
/// error of both says both.
pub(super) fn or_the_endpoint<T>(
    first: Result<T, OutputError>,
    itself: bool,
    endpoint: impl FnOnce() -> Option<Result<T, OutputError>>,
) -> Result<(T, Option<OutputError>), OutputError> {
    let refused = match first {
        Ok(playing) => return Ok((playing, None)),
        Err(refused) if itself => refused,
        Err(refused) => return Err(refused),
    };
    match endpoint() {
        Some(Ok(playing)) => Ok((playing, Some(refused))),
        Some(Err(again)) => Err(OutputError::Device(format!(
            "{refused}; on the endpoint itself: {again}"
        ))),
        None => Err(refused),
    }
}

/// Whether the system tells a stream on its default device that another endpoint
/// is the default, so that the output's watch needn't ask. On Windows
/// CPAL registers an `IMMNotificationClient` for every stream on the default
/// device, refuses to build the stream where it can't, and ends the stream with
/// `StreamInvalidated` at `OnDefaultDeviceChanged`, or `DeviceNotAvailable` when no
/// default is left: each one [`ends_the_stream`], and the watch builds the next on
/// the new default. Every move measured on Windows came so; asking the default each
/// 200 ms besides cost the watch 4 % of the in-house backend's cycles. On
/// macOS CPAL says `DeviceChanged` and the stream plays on ([`plays_on`]), so the
/// watch looks; on Linux there is one id, and looking finds no move.
pub(super) const DEFAULT_TOLD: bool = cfg!(windows);

/// Whether the output's watch asks the system for its default device, to find it
/// moved: not for a stream `on_the_default`, the system's default device rather than
/// an endpoint itself as [`or_the_endpoint`] opens one, where the system tells of a
/// new default (`told`, as [`DEFAULT_TOLD`]).
pub(super) const fn looks_for_a_move(on_the_default: bool, told: bool) -> bool {
    !(on_the_default && told)
}

/// How long after a stream that didn't open the next is tried: an endpoint coming up
/// as a jack goes in was asked thirty times a second, and refused each for seconds.
/// Well under the second a player has to be heard again.
const RETRY: Duration = Duration::from_millis(100);

/// When the next stream may be tried while there is none.
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Retry {
    failed: Option<Instant>,
}

impl Retry {
    /// Whether a stream may be tried at `now`: none failed, or [`RETRY`] has passed
    /// since one did.
    pub(super) fn due(&self, now: Instant) -> bool {
        self.failed
            .is_none_or(|failed| now.saturating_duration_since(failed) >= RETRY)
    }

    /// A stream was tried at `now`, and opened or didn't.
    pub(super) const fn opened(&mut self, opened: bool, now: Instant) {
        self.failed = if opened { None } else { Some(now) };
    }
}

/// The audio thread's priority, raised on Windows alone: on Linux and macOS it is
/// CPAL's own thread as CPAL makes it.
#[cfg(not(windows))]
#[derive(Debug)]
pub(super) enum Raised {
    Not,
}

#[cfg(not(windows))]
impl Raised {
    pub(super) const fn current() -> Self {
        Self::Not
    }

    pub(super) const fn is_raised(&self) -> bool {
        !matches!(self, Self::Not)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A stream's first [`LEAD_MS`] are silence, and the mix follows whole: its first
    /// frame right after the silence, none skipped, whatever the callbacks' sizes.
    #[test]
    fn a_stream_starts_with_silence_and_then_the_whole_mix() {
        let mut lead = Lead::new(44_100, 2, 10);
        let mut next = 1i32;
        let mut written = Vec::new();
        for frames in [300, 100, 200, 441] {
            let mut out = vec![-1i32; frames * 2];
            for sample in lead.write(&mut out, 0) {
                *sample = next;
                next += 1;
            }
            written.extend(out);
        }
        let (silence, mix) = written.split_at(441 * 2);
        assert!(
            silence.iter().all(|s| *s == 0),
            "the first 441 frames are silence"
        );
        let counted: Vec<i32> = (1..=i32::try_from(mix.len()).unwrap()).collect();
        assert_eq!(
            mix, counted,
            "then the mix from its first sample, nothing skipped"
        );
        assert_eq!(
            lead.write(&mut [5, 5], 0),
            [5, 5],
            "once written, the silence is done"
        );
    }

    /// On Windows a stream starts with a whole pass of the audio engine, 10 ms, of
    /// silence: the engine may fade that pass in. Elsewhere none.
    #[test]
    fn a_windows_stream_starts_with_one_engine_pass_of_silence() {
        // A pass of WASAPI's shared mode is 441 frames at 44,100 Hz.
        let stream = Lead::new(44_100, 2, LEAD_MS).left;
        if cfg!(windows) {
            assert!(
                stream >= 441 * 2,
                "a Windows stream's lead is {stream} samples"
            );
        } else {
            assert_eq!(stream, 0);
        }
        // A whole frame of every channel, at any rate the device may run at.
        assert_eq!(Lead::new(48_000, 6, 10).left, 480 * 6);
        assert_eq!(Lead::new(44_100, 1, 0).left, 0);
    }

    /// What the default device refused opens on the endpoint itself where there is one,
    /// on a system whose default is a device of its own; a stream the default opened
    /// is that one, and no endpoint is looked for.
    #[test]
    fn a_stream_the_default_refused_opens_on_the_endpoint_itself() {
        let said = || OutputError::Device("Cannot change thread mode".to_owned());
        let refused = || -> Result<u8, OutputError> { Err(said()) };
        let unasked = || -> Option<Result<u8, OutputError>> { panic!("no endpoint is looked for") };
        assert_eq!(or_the_endpoint(Ok(1), true, unasked), Ok((1, None)));
        assert_eq!(
            or_the_endpoint(refused(), true, || Some(Ok(2))),
            Ok((2, Some(said())))
        );
        assert_eq!(
            or_the_endpoint(refused(), true, || Some(Err(OutputError::NoDevice))),
            Err(OutputError::Device(
                concat!(
                    "the sound device refused: Cannot change thread mode; ",
                    "on the endpoint itself: no sound device"
                )
                .to_owned()
            ))
        );
        assert_eq!(or_the_endpoint(refused(), true, || None), Err(said()));
        assert_eq!(or_the_endpoint(refused(), false, unasked), Err(said()));
    }

    /// A first stream that opens is the thread's, and nothing is said; one that
    /// doesn't leaves the thread with none, and why is said once, however often the
    /// owner asks.
    #[test]
    fn a_first_stream_that_does_not_open_is_kept_to_be_said_once() {
        let refused = TellOnce::default();
        assert_eq!(first_stream(|| Ok(7), &refused), Some(7));
        assert_eq!(refused.take(), None, "it opened");
        let none: Option<u8> = first_stream(|| Err(OutputError::NoDevice), &refused);
        assert_eq!(none, None);
        assert_eq!(refused.take(), Some(OutputError::NoDevice));
        assert_eq!(refused.take(), None, "said once");
        refused.keep(OutputError::Device("busy".to_owned()));
        assert_eq!(refused.take(), None, "and never again");
    }

    /// The latest problem kept before the first ask is the one told.
    #[test]
    fn the_latest_problem_is_told() {
        let told = TellOnce::default();
        told.keep(OutputError::NoDevice);
        told.keep(OutputError::Device("busy".to_owned()));
        assert_eq!(told.take(), Some(OutputError::Device("busy".to_owned())));
    }

    /// A stream that didn't open is tried again a tenth of a second later, not at the
    /// quiet output's every turn; one that opened leaves the next free to try at once.
    #[test]
    fn a_stream_that_did_not_open_is_tried_again_after_a_while() {
        let start = Instant::now();
        let at = |ms| start + Duration::from_millis(ms);
        let mut retry = Retry::default();
        assert!(retry.due(at(0)), "nothing failed");
        retry.opened(false, at(0));
        assert!(!retry.due(at(20)));
        assert!(!retry.due(at(99)));
        assert!(retry.due(at(100)));
        retry.opened(false, at(100));
        assert!(!retry.due(at(150)));
        retry.opened(true, at(150));
        assert!(retry.due(at(150)), "it opened");
    }

    /// Off Windows nothing raises the audio thread, and the output says so.
    #[cfg(not(windows))]
    #[test]
    fn the_audio_thread_is_not_raised_off_windows() {
        assert!(!Raised::current().is_raised());
    }

    /// A stream plays on through an xrun, a default that changed under it and a
    /// priority refused, on every system: ALSA's xrun is recovered under it, and Core
    /// Audio's default output unit tells of a move it goes on through. Every error that
    /// says the device or the stream is gone, it doesn't.
    #[test]
    fn a_glitch_or_a_reroute_plays_on() {
        for kind in [
            ErrorKind::Xrun,
            ErrorKind::DeviceChanged,
            ErrorKind::RealtimeDenied,
        ] {
            assert!(plays_on(kind), "{kind:?}");
        }
        for kind in [
            ErrorKind::DeviceNotAvailable,
            ErrorKind::HostUnavailable,
            ErrorKind::StreamInvalidated,
            ErrorKind::BackendError,
            ErrorKind::Other,
        ] {
            assert!(!plays_on(kind), "{kind:?}");
        }
    }

    /// A new default moves a stream either way: one on the default device where the
    /// system tells of a new default isn't looked for, as what the system says ends it
    /// and the next is built on the new default; one on an endpoint itself, or where
    /// the system doesn't tell, is looked for at each look.
    #[test]
    fn a_new_default_moves_a_stream_whether_told_or_looked_for() {
        assert!(!looks_for_a_move(true, true), "told");
        for kind in [ErrorKind::StreamInvalidated, ErrorKind::DeviceNotAvailable] {
            assert!(!plays_on(kind), "{kind:?}");
            assert!(ends_the_stream(kind, PASSING_BACKEND_ERRORS), "{kind:?}");
        }
        assert!(looks_for_a_move(false, true), "an endpoint itself");
        assert!(looks_for_a_move(true, false), "a system that doesn't tell");
        assert!(looks_for_a_move(false, false));
        assert_eq!(DEFAULT_TOLD, cfg!(windows));
    }

    /// Every error ends a stream on Windows and macOS; on Linux an unnamed one passes.
    #[test]
    fn an_unnamed_error_passes_only_where_it_should() {
        for kind in [
            ErrorKind::DeviceNotAvailable,
            ErrorKind::HostUnavailable,
            ErrorKind::StreamInvalidated,
            ErrorKind::Other,
        ] {
            assert!(ends_the_stream(kind, true), "{kind:?}");
            assert!(ends_the_stream(kind, false), "{kind:?}");
        }
        assert!(ends_the_stream(ErrorKind::BackendError, false));
        assert!(!ends_the_stream(ErrorKind::BackendError, true));
    }

    /// A watch whose stream waits half a second for its first callback too, as off
    /// Windows: the rule the tests below hold on every system.
    fn half_second(start: Instant) -> Stall {
        Stall::with_first(0, start, STALLED)
    }

    /// A stream that has made no callback since it started waits its allowance for
    /// its first, as a device waking from a power save takes: on
    /// Windows 2 s, where one was measured at about 0.6 s after its stream opened;
    /// elsewhere half a second, where a stream that never calls back is built again
    /// soon (3350). One that has called back stalls after half a second, as before
    /// (3365's case), and a stream built again or let go waits for its first anew.
    #[test]
    fn a_stream_waits_longer_for_its_first_callback_on_windows() {
        let want = if cfg!(windows) {
            Duration::from_secs(2)
        } else {
            STALLED
        };
        assert_eq!(FIRST_CALL, want);
        let start = Instant::now();
        let at = |ms| start + Duration::from_millis(ms);
        let mut stall = Stall::with_first(0, start, Duration::from_secs(2));
        assert_eq!(stall.look(0, false, at(600)), Verdict::Plays, "waking");
        assert_eq!(stall.look(0, false, at(1_999)), Verdict::Plays);
        assert_eq!(
            stall.look(0, false, at(2_000)),
            Verdict::Stalled,
            "it never woke"
        );
        stall.rebuilt(0, at(2_000));
        assert_eq!(
            stall.look(0, false, at(3_900)),
            Verdict::Plays,
            "the stream built for it waits as long"
        );
        assert_eq!(stall.look(1, false, at(3_950)), Verdict::Plays, "awake");
        // It plays a second and more, then stops.
        let mut calls = 1;
        for ms in (4_050..=5_050).step_by(100) {
            calls += 1;
            assert_eq!(stall.look(calls, false, at(ms)), Verdict::Plays, "{ms}");
        }
        assert_eq!(stall.look(calls, false, at(5_549)), Verdict::Plays);
        assert_eq!(
            stall.look(calls, false, at(5_550)),
            Verdict::Stalled,
            "then half a second, as before"
        );
        stall.rebuilt(calls, at(5_550));
        assert_eq!(stall.look(calls + 1, false, at(5_600)), Verdict::Plays);
        assert_eq!(
            stall.look(calls + 1, true, at(9_000)),
            Verdict::Plays,
            "held"
        );
        stall.resumed(calls + 1, at(9_000));
        assert_eq!(
            stall.look(calls + 1, false, at(10_999)),
            Verdict::Plays,
            "let go, it waits for its first again"
        );
        assert_eq!(
            stall.look(calls + 1, false, at(11_000)),
            Verdict::Stalled,
            "one stall since the stream that played: no giving up"
        );
    }

    /// A stream counts as stalled after half a second with no callback while it
    /// plays, never while held, and a callback starts the wait again.
    #[test]
    fn a_stream_that_stops_calling_back_stalls() {
        let start = Instant::now();
        let at = |ms| start + Duration::from_millis(ms);
        let mut stall = half_second(start);
        assert_eq!(stall.look(0, false, at(200)), Verdict::Plays);
        assert_eq!(stall.look(0, false, at(499)), Verdict::Plays);
        assert_eq!(
            stall.look(0, false, at(500)),
            Verdict::Stalled,
            "half a second with none"
        );
        stall.rebuilt(0, at(500));
        for (calls, ms) in (600..=2_000).step_by(100).enumerate() {
            let calls = u32::try_from(calls).unwrap_or(u32::MAX) + 1;
            assert_eq!(stall.look(calls, false, at(ms)), Verdict::Plays, "{ms}");
        }
        assert_eq!(stall.look(15, false, at(2_499)), Verdict::Plays);
        assert_eq!(stall.look(15, false, at(2_500)), Verdict::Stalled);
        stall.rebuilt(15, at(2_500));
        assert_eq!(
            stall.look(15, true, at(5_000)),
            Verdict::Plays,
            "held: quiet on purpose"
        );
        assert_eq!(
            stall.look(15, false, at(5_400)),
            Verdict::Plays,
            "the wait starts when let go"
        );
        assert_eq!(stall.look(15, false, at(5_500)), Verdict::Stalled);
    }

    /// A stream let go long after its last look while held isn't stalled at once:
    /// the half second starts when it is let go.
    #[test]
    fn a_stream_let_go_late_gets_its_half_second() {
        let start = Instant::now();
        let at = |ms| start + Duration::from_millis(ms);
        let mut stall = half_second(start);
        assert_eq!(
            stall.look(0, true, at(1_000)),
            Verdict::Plays,
            "the last look while held"
        );
        stall.resumed(0, at(1_600));
        assert_eq!(
            stall.look(0, false, at(1_600)),
            Verdict::Plays,
            "let go just now"
        );
        assert_eq!(stall.look(0, false, at(2_099)), Verdict::Plays);
        assert_eq!(
            stall.look(0, false, at(2_100)),
            Verdict::Stalled,
            "half a second with none"
        );
    }

    /// Looks every 200 ms, as the watch does, at a stream built at `from` ms whose
    /// callbacks number `calls` from then on, until it is found stalled: what was
    /// found, and when. The stream built for it starts there.
    fn until_stalled(stall: &mut Stall, start: Instant, calls: u32, from: u64) -> (Verdict, u64) {
        let mut ms = from;
        loop {
            ms += 200;
            let verdict = stall.look(calls, false, start + Duration::from_millis(ms));
            if verdict != Verdict::Plays {
                stall.rebuilt(calls, start + Duration::from_millis(ms));
                return (verdict, ms);
            }
            assert!(ms < from + 10_000, "never found stalled");
        }
    }

    /// A stream that calls back once, late, within the first-callback allowance, and
    /// never again hasn't played, however late that one came: three in a row give
    /// the device up, as before the allowance.
    #[test]
    fn one_late_callback_is_no_playing() {
        let start = Instant::now();
        let at = |ms| start + Duration::from_millis(ms);
        let mut stall = Stall::with_first(0, start, Duration::from_secs(2));
        let mut found = Vec::new();
        let (mut ms, mut calls) = (0, 0);
        for _ in 0..GIVE_UP {
            calls += 1;
            assert_eq!(stall.look(calls, false, at(ms + 1_200)), Verdict::Plays);
            let (verdict, when) = until_stalled(&mut stall, start, calls, ms + 1_200);
            found.push(verdict);
            ms = when;
        }
        assert_eq!(found, [Verdict::Stalled, Verdict::Stalled, Verdict::GiveUp]);
    }

    /// Streams that play, each from 200 ms after it was built to 1.1 s, then stop,
    /// are each the stream's own stall, never the device's: none is given up.
    #[test]
    fn streams_that_play_a_while_and_stop_are_never_given_up() {
        let start = Instant::now();
        let at = |ms| start + Duration::from_millis(ms);
        let mut stall = Stall::with_first(0, start, Duration::from_secs(2));
        let (mut ms, mut calls) = (0, 0);
        for turn in 0..GIVE_UP * 2 {
            for step in (200..=1_100).step_by(100) {
                calls += 1;
                assert_eq!(stall.look(calls, false, at(ms + step)), Verdict::Plays);
            }
            let (verdict, when) = until_stalled(&mut stall, start, calls, ms + 1_100);
            assert_eq!(verdict, Verdict::Stalled, "{turn}");
            ms = when;
        }
    }

    /// Under too short a `PULSE_LATENCY_MSEC` each stream calls back once and never
    /// again: the third in a row gives the device up, about two seconds in.
    #[test]
    fn streams_that_never_play_give_the_device_up() {
        let start = Instant::now();
        let mut stall = half_second(start);
        let mut calls = 0;
        let mut ms = 0;
        let mut found = Vec::new();
        for _ in 0..GIVE_UP {
            calls += 1;
            let first = start + Duration::from_millis(ms + 10);
            assert_eq!(
                stall.look(calls, false, first),
                Verdict::Plays,
                "its one callback"
            );
            let (verdict, when) = until_stalled(&mut stall, start, calls, ms + 10);
            found.push(verdict);
            ms = when;
        }
        assert_eq!(found, [Verdict::Stalled, Verdict::Stalled, Verdict::GiveUp]);
        assert!((1_500..=2_500).contains(&ms), "given up at {ms} ms");
    }

    /// A stream that played a second before it stalled ends the streak: its stall is
    /// its own, not one before it played, and the device gets [`GIVE_UP`] more
    /// streams, each of which must fail.
    #[test]
    fn a_stream_that_played_ends_the_streak() {
        let start = Instant::now();
        let at = |ms| start + Duration::from_millis(ms);
        let mut stall = half_second(start);
        let (first, ms) = until_stalled(&mut stall, start, 0, 0);
        assert_eq!(first, Verdict::Stalled);
        let (second, ms) = until_stalled(&mut stall, start, 0, ms);
        assert_eq!(second, Verdict::Stalled);
        // The third plays a second and a half, then stops.
        let mut calls = 0;
        for step in 1..=15 {
            calls += 1;
            assert_eq!(
                stall.look(calls, false, at(ms + step * 100)),
                Verdict::Plays
            );
        }
        let (third, ms) = until_stalled(&mut stall, start, calls, ms + 1_500);
        assert_eq!(third, Verdict::Stalled, "it had played");
        let (fourth, ms) = until_stalled(&mut stall, start, calls, ms);
        assert_eq!(fourth, Verdict::Stalled);
        let (fifth, ms) = until_stalled(&mut stall, start, calls, ms);
        assert_eq!(fifth, Verdict::Stalled, "two that never played");
        let (sixth, _) = until_stalled(&mut stall, start, calls, ms);
        assert_eq!(sixth, Verdict::GiveUp, "three in a row that never played");
    }

    /// A stream that calls back only within a second of its first callback hasn't
    /// played: its stall goes on the streak. Held, a stream's callbacks never count
    /// as playing.
    #[test]
    fn only_a_callback_a_second_on_and_unheld_ends_the_streak() {
        let start = Instant::now();
        let at = |ms| start + Duration::from_millis(ms);
        let mut stall = half_second(start);
        let (_, ms) = until_stalled(&mut stall, start, 0, 0);
        assert_eq!(
            stall.look(1, false, at(ms + 999)),
            Verdict::Plays,
            "a callback"
        );
        let (_, ms) = until_stalled(&mut stall, start, 1, ms + 999);
        assert_eq!(stall.look(2, true, at(ms + 5_000)), Verdict::Plays, "held");
        stall.resumed(2, at(ms + 5_000));
        let (verdict, _) = until_stalled(&mut stall, start, 2, ms + 5_000);
        assert_eq!(verdict, Verdict::GiveUp);
    }

    /// The variable's value as the library reads it.
    #[test]
    fn the_latency_is_whole_milliseconds_above_zero() {
        let read = |value: &str| pulse_latency(Some(OsStr::new(value)));
        assert_eq!(read("20"), Some(20));
        assert_eq!(read("100"), Some(100));
        for ignored in ["0", "-20", "20ms", "", " 20", "2.5"] {
            assert_eq!(read(ignored), None, "{ignored:?}");
        }
        assert_eq!(pulse_latency(None), None, "unset");
    }

    /// Under the variable a stream asks for at most half its latency, which played
    /// at every value CI tried: 20 ms at 44,100 Hz is 441 frames, not 882.
    #[test]
    fn under_pulse_latency_a_block_is_at_most_half_of_it() {
        let range = |min, max| SupportedBufferSize::Range { min, max };
        let wide = range(16, 174_763);
        assert_eq!(
            buffer_size(&wide, 44_100, true, Some(20)),
            BufferSize::Fixed(441)
        );
        assert_eq!(
            buffer_size(&wide, 44_100, true, Some(30)),
            BufferSize::Fixed(661)
        );
        assert_eq!(
            buffer_size(&wide, 48_000, true, Some(20)),
            BufferSize::Fixed(480)
        );
        assert_eq!(
            buffer_size(&wide, 44_100, true, Some(40)),
            BufferSize::Fixed(882),
            "half of 40 ms is the 20 ms asked anyway"
        );
        assert_eq!(
            buffer_size(&wide, 44_100, true, Some(100)),
            BufferSize::Fixed(882)
        );
        assert_eq!(
            buffer_size(&wide, 44_100, true, Some(1)),
            BufferSize::Fixed(22)
        );
        assert_eq!(
            buffer_size(&range(64, 8192), 44_100, true, Some(1)),
            BufferSize::Fixed(64),
            "the device's least"
        );
        assert_eq!(
            buffer_size(&SupportedBufferSize::Unknown, 1_000, true, Some(1)),
            BufferSize::Fixed(1),
            "never none"
        );
        assert_eq!(
            buffer_size(&wide, 44_100, true, Some(u32::MAX)),
            BufferSize::Fixed(882)
        );
        assert_eq!(
            buffer_size(&wide, 44_100, false, Some(20)),
            BufferSize::Default,
            "the system's own choice where none is asked"
        );
    }

    /// Linux asks for about 20 ms, inside what the device allows; elsewhere the
    /// system chooses.
    #[test]
    fn a_fixed_buffer_is_20_ms_inside_the_devices_range() {
        let range = |min, max| SupportedBufferSize::Range { min, max };
        assert_eq!(
            buffer_size(&range(64, 8192), 48_000, true, None),
            BufferSize::Fixed(960)
        );
        assert_eq!(
            buffer_size(&range(64, 8192), 44_100, true, None),
            BufferSize::Fixed(882)
        );
        assert_eq!(
            buffer_size(&range(2048, 8192), 48_000, true, None),
            BufferSize::Fixed(2048)
        );
        assert_eq!(
            buffer_size(&range(64, 512), 48_000, true, None),
            BufferSize::Fixed(512)
        );
        assert_eq!(
            buffer_size(&SupportedBufferSize::Unknown, 48_000, true, None),
            BufferSize::Fixed(960)
        );
        assert_eq!(
            buffer_size(&range(64, 8192), 48_000, false, None),
            BufferSize::Default
        );
        assert_eq!(
            buffer_size(&range(64, 8192), 0, true, None),
            BufferSize::Fixed(64)
        );
    }

    /// A Windows stream's whole buffer holds three of the engine's passes and more, at
    /// any rate the device may run at: the most the engine was seen to take early. A
    /// smaller one ran dry; this fails if it comes back. Read on every system, as CI's
    /// mutation testing runs on Linux.
    #[test]
    fn a_windows_buffer_holds_three_engine_passes() {
        assert_eq!(WINDOWS_BUFFER_MS, 32, "three passes of 10 ms and 2");
        for rate in [22_050, 44_100, 48_000, 96_000, 192_000] {
            let pass = rate * ENGINE_PASS_MS / 1000;
            let BufferSize::Fixed(frames) = whole_buffer(rate, WINDOWS_BUFFER_MS) else {
                panic!("a fixed buffer at {rate} Hz");
            };
            assert!(
                frames > 3 * pass,
                "{frames} frames at {rate} Hz hold no more than three passes of {pass}"
            );
        }
        let asked = if cfg!(windows) {
            Some(WINDOWS_BUFFER_MS)
        } else {
            None
        };
        assert_eq!(WHOLE_BUFFER_MS, asked);
        assert_eq!(whole_buffer(44_100, 32), BufferSize::Fixed(1411));
        assert_eq!(whole_buffer(48_000, 32), BufferSize::Fixed(1536));
        assert_eq!(whole_buffer(0, 32), BufferSize::Fixed(1));
    }
}
