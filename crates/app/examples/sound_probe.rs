//! The sound probe (ticket 2573, ADR-0066): the shared player on the real
//! backend, driven by `tools/sound-parity/scenarios.ron`, with nothing else
//! running. `tools/sound-parity/capture.py` records what it sends to the
//! sound device, and `cargo xtask sound-parity gate` judges the recording.
//!
//! ```text
//! cargo build -p shuyi-app --example sound_probe --features sound-probe --release
//! ```
//!
//! It runs in a folder holding `scenarios.ron`, `corpus/` and `probe.txt`,
//! whose one line says what to do: `scenario <name>`, `perf <burn>` for
//! the timed workload, `<burn>` being the slowdown it injects in percent (0
//! for none), `reference` for the fixed workload its CPU is a ratio to
//! ([`reference`], ticket 3942), or `decoders <pair>` for the old path's whole decodes against
//! `shuyi-sound`'s, the side first going by `<pair>`, or `mixer <pair>` for the
//! mixer's offline render, or, on the in-house backend natively, `latency` for how
//! long a play takes to reach the device's buffer. Every line it says starts
//! `shuyi-sound-probe: ` and ends in a JSON object: on stderr natively, on the console
//! on the web.
//!
//! On the web it waits for a click, the gesture a browser asks for before it
//! sounds anything. Natively it opens no window: the backend needs none.

#[path = "sound_probe/reference.rs"]
mod reference;

use std::borrow::Cow;
use std::collections::BTreeMap;

use quad_snd::AudioContext;
#[cfg(not(feature = "in-house-sound"))]
use quad_snd::Sound;
use serde::Deserialize;
use shuyi_app::SoundProbeBackend;
use shuyi_assets::audio::{AudioManifest, CreditRef, Files, MusicCue, SoundCue};
use shuyi_platform::audio::SoundRequest;
use shuyi_platform::audio::player::{Player, RATE_ONE};
use shuyi_sound::mix::{Config, Mixer, Params, SharedPcm, UNITY};
use shuyi_sound::vorbis::VorbisSource;
use shuyi_sound::wav::WavSource;
use shuyi_sound::{Channels, Limits, SharedSource, read_all};
use shuyi_ui::audio::{AudioQueue, MusicCommand, SoundId};

/// How long one pass of the main loop waits natively, in seconds. The web's
/// is its frame.
#[cfg(not(target_arch = "wasm32"))]
const TICK: f64 = 0.004;
/// How long the perf workload plays, in seconds.
const PERF_PLAY: f64 = 3.0;
/// The copies of a looped sound the perf workload mixes.
const PERF_COPIES: usize = 4;
/// How many whole decodes a decode's time is the sum of: on the web each is
/// seen to end only at a frame, which one alone can't rise above.
const PERF_DECODES: usize = 8;
/// How many times the timed reads read the workload's two files, for the same
/// reason: on the web a read ends at the frame after its bytes came, so two reads
/// took two, three or four frames (26, 40 or 53 ms), and a pair's ratio was 0.67, 1
/// or 1.5 (ticket 2068). Over this many, one frame is a few percent of the measure.
const PERF_READS: usize = 16;
/// How long the perf workload waits for the music's load, in seconds, as a
/// scenario's `settle` does.
const PERF_SETTLE: f64 = 1.5;
/// How many markers the perf workload plays, one at a time (ticket 4227). A play
/// waits for the output's callback, anywhere from none to a period as its moment
/// falls, so one play's latency is one moment's luck. A run's latency is the mean of
/// these, each at its own moment of the period: what a game hears on average.
const MARKERS: u32 = 6;
/// How far apart two markers' moments are at the least, in seconds. The marker
/// sounds for 0.3 s and the next one may wait a period less, 93 ms on quad-snd
/// natively, so each onset still comes after the last marker's sound has ended.
const MARKER_APART: f64 = 0.45;
/// quad-snd's native mix block, in seconds: 4,096 frames at the sink's 44,100 Hz,
/// the longest period of any backend's output.
const QUAD_SND_BLOCK: f64 = 4096.0 / 44_100.0;
/// How long the stretch is that each marker's moment falls in, in seconds: one of
/// quad-snd's blocks, many of every other output's periods.
const MARKER_SPREAD: f64 = QUAD_SND_BLOCK;
/// How far apart the markers' stretches begin, in seconds: whole blocks of
/// quad-snd's, so each stretch lies at one place in them, and the six moments, a
/// sixth of the stretch each, cover a block evenly. quad-snd's wait is its block's
/// sawtooth to 1.7 ms (calibration run 50455582119, on Linux): with stretches 0.55
/// s apart, which drifted 7 ms a marker against the block, a run's mean moved by
/// 9.6 ms from one run to the next. Five blocks between stretches keep the markers
/// [`MARKER_APART`] apart.
const MARKER_EVERY: f64 = 6.0 * QUAD_SND_BLOCK;
// The next stretch begins far enough past the last that its marker is the least apart.
const _: () = assert!(MARKER_EVERY - MARKER_SPREAD >= MARKER_APART);
/// How many whole decodes one decoder measure is the sum of, the slowdown it
/// injects into a third measure of the new side, in percent, and how long
/// `corpus/long`, which they decode, plays, in milliseconds.
const DECODER_DECODES: u32 = 3;
const DECODER_BURN: u32 = 100;
const DECODER_AUDIO_MS: u32 = 10_000;
/// The mixer's measure: the voices it mixes (as the most a backend makes when a
/// manifest doesn't say), how long a sound it renders, in milliseconds, in blocks of
/// how many frames, on an output of what rate, and the slowdown a third measure
/// injects, in percent.
const MIXER_VOICES: usize = 32;
const MIXER_AUDIO_MS: u32 = 10_000;
const MIXER_BLOCK: usize = 512;
const MIXER_RATE: u32 = 48_000;
const MIXER_BURN: u32 = 100;
/// How long the sound plays on after the measure, in seconds, so that what is
/// still on its way to the sink isn't cut off with the process.
const PERF_DRAIN: f64 = 0.5;
/// How long quad-snd's decodes wait, untimed, before each measure, in seconds
/// (ticket 4044). quad-snd hands each decoded sound to its audio thread, which frees
/// it at its next callback once deleted: unwaited, the WAV decodes' eight sounds were
/// freed during the Ogg decodes in the runs without a slowdown, but before them in
/// the slowed runs, whose spin after the WAV decodes gave the thread its time. On
/// macOS that made the slowed runs' own Ogg decodes 0.876 of the others' (median of
/// 40 jobs), and the doubling read as little as 1.41. The in-house decodes free
/// nothing on another thread, and read 0.999.
#[cfg(not(feature = "in-house-sound"))]
const PERF_FREED: f64 = 0.25;
/// The least a scenario settles on quad-snd natively, in milliseconds, its clock
/// starting no sooner after the loads (ticket 3998). quad-snd's output opens with the
/// first sound loaded, and a sound it takes as the loads end can play with nothing
/// queued ahead of it: on Windows, 19 markers of 200 in calibration run 49484649929
/// played at once, and the sound after each a whole buffer later, 4,096 frames,
/// against a marker. None did in a scenario that settled first. On Linux and macOS
/// the marker waited about 35 ms longer than the sound after it. Half a second: each
/// of the 19 played within 12 ms of its step, so the output was steady that soon
/// after the loads.
const OLD_SETTLE_MS: u32 = 500;

/// The part of `scenarios.ron` the probe reads; the gate reads the rest.
#[derive(Deserialize)]
struct Plan {
    /// Sound cues: their file in `corpus/`, and whether they loop.
    sounds: BTreeMap<String, (String, bool)>,
    /// Music cues: their file in `corpus/`, and their length in milliseconds.
    music: BTreeMap<String, (String, u32)>,
    scenarios: Vec<Scenario>,
}

#[derive(Deserialize)]
struct Scenario {
    name: String,
    /// Done before the clock starts, with `settle` milliseconds to finish
    /// ([`settle_ms`]: no less than [`OLD_SETTLE_MS`] on quad-snd natively).
    #[serde(default)]
    setup: Vec<Action>,
    #[serde(default)]
    settle: u32,
    steps: Vec<Step>,
    /// Where the clock stops, in milliseconds.
    end: u32,
}

#[derive(Deserialize)]
struct Step {
    at: u32,
    #[serde(rename = "do")]
    action: Action,
}

#[derive(Clone, Deserialize)]
enum Action {
    Sound(String, f32),
    Start(u32, String, f32),
    Stop(u32),
    Volume(u32, f32),
    /// `count` copies of a cue, numbered from the first, in one frame.
    Copies(u32, u32, String, f32),
    /// Stops the copies `Copies` started.
    StopCopies(u32, u32),
    /// How fast a sound plays from its next play: 1.0 is as recorded.
    Rate(String, f32),
    Pause,
    Resume,
    Load(String),
    Music(String, f32),
    Gain(String, f32),
    StopMusic(String),
    /// Nothing: a moment the state is logged at.
    Tick,
}

fn main() {
    #[cfg(not(target_arch = "wasm32"))]
    block_on(start());
    // What `#[macroquad::main]` expands to.
    #[cfg(target_arch = "wasm32")]
    macroquad::Window::new("Shuyi Engine's sound probe", start());
}

async fn start() {
    if let Err(e) = run().await {
        say(&format!(r#"{{"event":"failed","text":"{}"}}"#, clean(&e)));
    }
    say(r#"{"event":"done"}"#);
    // The page stays open, with its frames running, until it is closed.
    #[cfg(target_arch = "wasm32")]
    loop {
        macroquad::window::next_frame().await;
    }
}

async fn run() -> Result<(), String> {
    let order = String::from_utf8_lossy(&read("probe.txt").await?).into_owned();
    let plan = read("scenarios.ron").await?;
    let plan: Plan = ron::de::from_bytes(&plan).map_err(|e| format!("scenarios.ron: {e}"))?;
    match order.split_whitespace().collect::<Vec<_>>().as_slice() {
        ["scenario", name] => {
            let scenario = plan.scenarios.iter().find(|s| s.name == *name);
            let scenario = scenario.ok_or_else(|| format!("no scenario {name}"))?;
            play_scenario(&plan, scenario).await
        }
        ["perf", burn] => {
            let burn = burn.parse().map_err(|e| format!("burn {burn}: {e}"))?;
            perf(&plan, burn).await
        }
        ["reference"] => run_reference().await,
        ["decoders", pair] => {
            let pair = pair.parse().map_err(|e| format!("pair {pair}: {e}"))?;
            decoders(pair).await
        }
        ["mixer", pair] => {
            let pair: u32 = pair.parse().map_err(|e| format!("pair {pair}: {e}"))?;
            mixer(pair).await
        }
        #[cfg(all(feature = "in-house-sound", not(target_arch = "wasm32")))]
        ["latency"] => latency().await,
        _ => Err(format!("probe.txt says {order:?}")),
    }
}

/// The player on the real backend, with every cue of `plan` loaded.
async fn player(
    plan: &Plan,
    backend: &mut SoundProbeBackend,
) -> Result<Player<SoundProbeBackend>, String> {
    let mut manifest = AudioManifest::default();
    let mut bytes = BTreeMap::new();
    for (cue, (file, looped)) in &plan.sounds {
        let sound = SoundCue::new(vec![file.clone()], 100, CreditRef::Own).with_looped(*looped);
        manifest.sounds.insert(cue.clone(), sound);
        bytes.insert(file.clone(), read(&format!("corpus/{file}")).await?);
    }
    for (cue, (file, length_ms)) in &plan.music {
        let music = MusicCue::new(file.clone(), *length_ms, CreditRef::Own);
        manifest.music.insert(cue.clone(), music);
    }
    let sound = |file: &str| bytes.get(file).map(|b| Cow::Owned(b.clone()));
    let shown = |file: &str| file.to_owned();
    let files = Files::new(&sound, &shown, &|_| false, "corpus");
    let player = Player::load(
        backend,
        manifest,
        &files,
        "corpus".to_owned(),
        "corpus".to_owned(),
    );
    Ok(player.await)
}

/// Waits, on the web, for the click that lets the page sound, and tells the
/// capture when it may click.
// Only the web awaits here.
#[cfg_attr(not(target_arch = "wasm32"), allow(clippy::unused_async))]
async fn wait_for_gesture() {
    say(r#"{"event":"ready"}"#);
    #[cfg(target_arch = "wasm32")]
    {
        use macroquad::input::{MouseButton, is_mouse_button_pressed};
        while !is_mouse_button_pressed(MouseButton::Left) {
            macroquad::window::next_frame().await;
        }
    }
}

/// Seconds on a clock that never goes back, as `shuyi-app`'s loop reads it
/// (its `pacing::seconds()` is the crate's own): an `Instant` natively,
/// the page's `Date.now()` on the web, which has no `Instant` until 3068.
fn seconds() -> f64 {
    #[cfg(not(target_arch = "wasm32"))]
    {
        clock_start().elapsed().as_secs_f64()
    }
    #[cfg(target_arch = "wasm32")]
    {
        // The web build's clock, as in `pacing`, until 3068 replaces both.
        #[allow(clippy::disallowed_methods)]
        macroquad::miniquad::date::now()
    }
}

/// Where [`seconds`] counts from, natively.
#[cfg(not(target_arch = "wasm32"))]
fn clock_start() -> std::time::Instant {
    static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    *START.get_or_init(std::time::Instant::now)
}

/// Seconds since 1970 on the system's clock: a step's `wall`, which
/// `capture.py` sets against the recording's own wall clock to find the
/// output latency. A stamp of the wall time, not a frame clock.
fn wall_seconds() -> f64 {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let since = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
        since.map_or(0.0, |d| d.as_secs_f64())
    }
    #[cfg(target_arch = "wasm32")]
    {
        // The system's time is the one meant here.
        #[allow(clippy::disallowed_methods)]
        macroquad::miniquad::date::now()
    }
}

/// Whether this probe plays through quad-snd natively, where [`OLD_SETTLE_MS`] holds.
const OLD_NATIVE: bool = cfg!(all(
    not(feature = "in-house-sound"),
    not(target_arch = "wasm32")
));

/// How long `scenario` settles before its clock starts, in milliseconds: its own
/// `settle`, and on quad-snd natively no less than [`OLD_SETTLE_MS`], so that its
/// marker waits in the output as every later sound does (ticket 3998).
fn settle_ms(scenario: &Scenario) -> u32 {
    if OLD_NATIVE {
        scenario.settle.max(OLD_SETTLE_MS)
    } else {
        scenario.settle
    }
}

async fn play_scenario(plan: &Plan, scenario: &Scenario) -> Result<(), String> {
    let mut backend = SoundProbeBackend::default();
    let mut player = player(plan, &mut backend).await?;
    let mut ids = Ids::default();
    let mut requests = Vec::new();
    let mut music = Vec::new();
    for action in &scenario.setup {
        request(action, &mut ids, &mut requests, &mut music);
    }
    player.play(&mut backend, &requests, &music, seconds());
    wait_for_gesture().await;
    let settle = seconds() + f64::from(settle_ms(scenario)) / 1000.0;
    while seconds() < settle {
        player.play(&mut backend, &[], &[], seconds());
        tick().await;
    }
    let started = seconds();
    let mut steps = scenario.steps.iter().peekable();
    loop {
        let now = seconds();
        let elapsed_ms = (now - started) * 1000.0;
        requests.clear();
        music.clear();
        let mut due = Vec::new();
        while let Some(step) = steps.next_if(|step| f64::from(step.at) <= elapsed_ms) {
            if let Action::Rate(cue, rate) = &step.action {
                // Fixed point, as the player takes it.
                #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
                let fixed = (f64::from(*rate) * f64::from(RATE_ONE)) as u32;
                player.set_rate(&mut backend, cue, fixed);
            }
            request(&step.action, &mut ids, &mut requests, &mut music);
            due.push(step.at);
        }
        player.play(&mut backend, &requests, &music, now);
        for at in due {
            let (cue, secs) = player.music_playing(now).unwrap_or(("", 0.0));
            let wall = wall_seconds();
            say(&format!(
                r#"{{"event":"step","at":{at},"wall":{wall:.4},"cue":"{cue}","secs":{secs:.4}}}"#
            ));
            say_state(&mut backend, at);
        }
        for warning in player.take_warnings() {
            say(&format!(
                r#"{{"event":"warn","text":"{}"}}"#,
                clean(&warning)
            ));
        }
        if elapsed_ms >= f64::from(scenario.end) {
            break;
        }
        tick().await;
    }
    player.stop_all(&mut backend);
    say_output(&backend);
    say_firsts(&backend, started);
    Ok(())
}

/// When the in-house output's system first called for samples, and first took sound:
/// in milliseconds from the output's open (`*_from_open_ms`), and on the
/// scenario's clock, whose 0 is its first step (`*_at_ms`, below 0 before it). `null`
/// for one that never came. A sound asked for at 0 is heard no sooner than
/// `first_sound_at_ms`. Last, how long the game's thread waited as the output
/// opened: on the device's rate (`rate_hold_ms`) and on the open (`open_hold_ms`).
fn say_firsts(backend: &SoundProbeBackend, started: f64) {
    #[cfg(all(feature = "in-house-sound", not(target_arch = "wasm32")))]
    {
        let (call, sound) = backend.output_firsts();
        let opened = backend.output_opened();
        let ms = |from: Option<std::time::Instant>, at: Option<std::time::Instant>| {
            let (Some(from), Some(at)) = (from, at) else {
                return "null".to_owned();
            };
            format!(
                "{:.1}",
                at.saturating_duration_since(from).as_secs_f64() * 1000.0
            )
        };
        let on_clock = |at: Option<std::time::Instant>| {
            at.map_or_else(
                || "null".to_owned(),
                |at| {
                    // The output may open before the probe's clock is first read.
                    let zero = clock_start();
                    let secs = at.checked_duration_since(zero).map_or_else(
                        || -zero.duration_since(at).as_secs_f64(),
                        |since| since.as_secs_f64(),
                    );
                    format!("{:.1}", (secs - started) * 1000.0)
                },
            )
        };
        let opened_at = on_clock(opened);
        let (call_open, sound_open) = (ms(opened, call), ms(opened, sound));
        let (call_at, sound_at) = (on_clock(call), on_clock(sound));
        // How long the game's thread waited on the device's rate and on the open.
        let held = |hold: Option<std::time::Duration>| {
            hold.map_or_else(
                || "null".to_owned(),
                |hold| format!("{:.1}", hold.as_secs_f64() * 1000.0),
            )
        };
        let holds = backend.output_holds();
        let rate_hold = held(holds.map(|(rate, _)| rate));
        let open_hold = held(holds.map(|(_, open)| open));
        say(&format!(
            r#"{{"event":"firsts","opened_at_ms":{opened_at},"first_callback_from_open_ms":{call_open},"first_sound_from_open_ms":{sound_open},"first_callback_at_ms":{call_at},"first_sound_at_ms":{sound_at},"rate_hold_ms":{rate_hold},"open_hold_ms":{open_hold}}}"#
        ));
    }
    #[cfg(not(all(feature = "in-house-sound", not(target_arch = "wasm32"))))]
    let _ = (backend, started);
}

/// What the in-house output went through natively: streams built again, callbacks
/// silent for the lock, callbacks that found the buffer empty, and whether its
/// thread was raised. A gap in a recording with no dry callback isn't the output's.
fn say_output(backend: &SoundProbeBackend) {
    #[cfg(all(feature = "in-house-sound", not(target_arch = "wasm32")))]
    {
        let (rebuilds, silent) = backend.output_stats();
        let (dry, raised) = backend.output_dry();
        // The system's output, or none and why (ticket 3032).
        let problem = backend
            .output_problem()
            .map_or_else(|| "null".to_owned(), |why| format!("\"{}\"", clean(why)));
        let device = clean(&backend.output_device());
        let ahead = backend.output_ahead_ms();
        let (calls, frames) = backend.output_calls();
        let (xruns, stalls, errors) = backend.output_glitches();
        let rebuilt = clean(&backend.output_rebuilt_because());
        // The commands the full queue refused, kept and sent later (ticket 3371).
        let (kept, kept_most) = backend.output_kept();
        // How near the buffer came to dry, and whether the thread or the mix was
        // late (ticket 3999): the margin is null where it isn't known.
        let (gap_most, took_most) = backend.output_pace();
        let ms = |d: std::time::Duration| d.as_secs_f64() * 1000.0;
        let (margin, margin_gap, margin_took) = backend.output_margin().map_or_else(
            || ("null".to_owned(), "null".to_owned(), "null".to_owned()),
            |(margin, gap, took)| {
                let at = |d| format!("{:.2}", ms(d));
                (at(margin), at(gap), at(took))
            },
        );
        let (gap_most, took_most) = (ms(gap_most), ms(took_most));
        // The callbacks that led to it: gap, frames of room, ahead.
        let trail = backend
            .output_trail()
            .iter()
            .map(|(gap, room, ahead)| format!("[{:.2},{room},{:.2}]", ms(*gap), ms(*ahead)))
            .collect::<Vec<_>>()
            .join(",");
        say(&format!(
            r#"{{"event":"output","rebuilds":{rebuilds},"silent_callbacks":{silent},"dry_callbacks":{dry},"raised":{raised},"silent_because":{problem},"device":"{device}","ahead_ms":{ahead:.1},"callbacks":{calls},"frames":{frames},"xruns":{xruns},"stalls":{stalls},"errors":{errors},"rebuilt_because":"{rebuilt}","kept":{kept},"kept_most":{kept_most},"gap_most_ms":{gap_most:.2},"took_most_ms":{took_most:.2},"margin_least_ms":{margin},"margin_gap_ms":{margin_gap},"margin_took_ms":{margin_took},"margin_trail":[{trail}]}}"#
        ));
        say(&streams_line(
            backend.feeder_raised(),
            &backend.stream_stats(),
        ));
    }
    #[cfg(not(all(feature = "in-house-sound", not(target_arch = "wasm32"))))]
    let _ = backend;
}

/// The in-house output and tracks now, at a step's moment `at` (ticket 3365): the
/// output's counts so far, the loudest sample the mix gave it since the step before
/// (`mix_peak`, of 32,767), the tracks playing and each one fed now. Beside what a
/// listener heard at that moment, it says *when* a sound stopped, and whether the mix
/// stopped giving it or what was below the mix stopped playing it.
fn say_state(backend: &mut SoundProbeBackend, at: u32) {
    #[cfg(all(feature = "in-house-sound", not(target_arch = "wasm32")))]
    {
        let (rebuilds, _) = backend.output_stats();
        let (calls, frames) = backend.output_calls();
        let (_, stalls, errors) = backend.output_glitches();
        let device = clean(&backend.output_device());
        let rebuilt = clean(&backend.output_rebuilt_because());
        let peak = backend.take_mix_peak();
        let (playing, tracks) = backend.streams_now();
        let tracks = tracks_json(&tracks);
        say(&format!(
            r#"{{"event":"state","at":{at},"rebuilds":{rebuilds},"errors":{errors},"stalls":{stalls},"callbacks":{calls},"frames":{frames},"device":"{device}","rebuilt_because":"{rebuilt}","mix_peak":{peak},"streams_playing":{playing},"tracks":[{tracks}]}}"#
        ));
    }
    #[cfg(not(all(feature = "in-house-sound", not(target_arch = "wasm32"))))]
    let _ = (backend, at);
}

/// Each track's file, the frames a mix waited on its ring and its lowest margin, as
/// JSON objects joined by commas.
#[cfg(all(feature = "in-house-sound", not(target_arch = "wasm32")))]
fn tracks_json(tracks: &[(String, u64, Option<usize>)]) -> String {
    let tracks: Vec<String> = tracks
        .iter()
        .map(|(track, stalled, lowest)| {
            let lowest = lowest.map_or_else(|| "null".to_owned(), |frames| frames.to_string());
            format!(
                r#"{{"track":"{}","stalled":{stalled},"lowest":{lowest}}}"#,
                clean(track)
            )
        })
        .collect();
    tracks.join(",")
}

/// What the in-house feeder went through (ticket 3320): whether its thread was
/// raised, and for each track the frames a mix waited on its ring (`stalled`) and
/// the fewest frames its ring held when the worker came round (`lowest`, its
/// margin; `null` if it never came round after the first fill). A stall delays the
/// track: a gap where the output never ran dry may be one.
#[cfg(all(feature = "in-house-sound", not(target_arch = "wasm32")))]
fn streams_line(raised: bool, tracks: &[(String, u64, Option<usize>)]) -> String {
    format!(
        r#"{{"event":"streams","raised":{raised},"tracks":[{}]}}"#,
        tracks_json(tracks)
    )
}

/// The handles the plan's numbers stand for. Only a queue makes a [`SoundId`]
/// (the same calls give the same ids on every run).
#[derive(Default)]
struct Ids {
    queue: AudioQueue<()>,
    by_number: BTreeMap<u32, SoundId>,
}

/// `action` as the requests and commands of a frame.
fn request(
    action: &Action,
    ids: &mut Ids,
    requests: &mut Vec<SoundRequest>,
    music: &mut Vec<MusicCommand>,
) {
    let id = |ids: &Ids, number: &u32| ids.by_number.get(number).copied();
    match action {
        Action::Sound(cue, volume) => requests.push(SoundRequest::sound(cue.as_str(), *volume)),
        Action::Start(number, cue, volume) => {
            let sound = ids.queue.start_sound(cue.as_str());
            ids.queue.take();
            ids.by_number.insert(*number, sound);
            requests.push(SoundRequest::start(sound, cue.as_str(), *volume));
        }
        Action::Copies(first, count, cue, volume) => {
            for number in *first..first + count {
                request(
                    &Action::Start(number, cue.clone(), *volume),
                    ids,
                    requests,
                    music,
                );
            }
        }
        Action::StopCopies(first, count) => {
            for number in *first..first + count {
                request(&Action::Stop(number), ids, requests, music);
            }
        }
        Action::Stop(number) => {
            requests.extend(id(ids, number).map(|id| SoundRequest::Stop { id }));
        }
        Action::Volume(number, volume) => {
            requests.extend(id(ids, number).map(|id| SoundRequest::Volume {
                id,
                volume: *volume,
            }));
        }
        Action::Pause => requests.push(SoundRequest::PauseSounds),
        Action::Resume => requests.push(SoundRequest::ResumeSounds),
        Action::Load(cue) => music.push(MusicCommand::Load { cue: cue.clone() }),
        Action::Music(cue, gain) => music.push(MusicCommand::start(cue.as_str(), *gain)),
        Action::Gain(cue, gain) => music.push(MusicCommand::Gain {
            cue: cue.clone(),
            gain: *gain,
        }),
        Action::StopMusic(cue) => music.push(MusicCommand::Stop { cue: cue.clone() }),
        Action::Tick | Action::Rate(..) => {}
    }
}

/// When each of the perf workload's [`MARKERS`] plays, in seconds after the first
/// could (ticket 4227): the `n`th at `n` times [`MARKER_EVERY`], and a moment of its
/// own within [`MARKER_SPREAD`] past that. The spread is cut in a stretch for each
/// marker, and each marker takes one, in an order and at a place in it that `seed`
/// draws: over a run the plays fall all over the output's period, evenly over
/// quad-snd's block, and no two runs alike.
fn marker_moments(seed: u64) -> Vec<f64> {
    let mut chance = Chance(seed);
    let mut stretches: Vec<(u64, u32)> = (0..MARKERS).map(|n| (chance.next(), n)).collect();
    stretches.sort_unstable();
    (0..MARKERS)
        .zip(stretches)
        .map(|(n, (_, stretch))| {
            let within = (f64::from(stretch) + chance.unit()) / f64::from(MARKERS);
            f64::from(n) * MARKER_EVERY + within * MARKER_SPREAD
        })
        .collect()
}

/// Numbers by chance, `SplitMix64`'s: where the markers' moments fall, no more.
struct Chance(u64);

impl Chance {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// A number from 0 up to 1, not 1.
    fn unit(&mut self) -> f64 {
        let high = u32::try_from(self.next() >> 32).unwrap_or(0);
        f64::from(high) / 4_294_967_296.0
    }
}

/// The perf workload's [`MARKERS`], each `requests` played at its own moment of
/// [`marker_moments`], drawn afresh each run (ticket 4227), the player going on
/// between them.
async fn play_markers(
    player: &mut Player<SoundProbeBackend>,
    backend: &mut SoundProbeBackend,
    requests: &[SoundRequest],
) {
    let first = seconds();
    for at in marker_moments(wall_seconds().to_bits()) {
        while seconds() < first + at {
            player.play(backend, &[], &[], seconds());
            tick().await;
        }
        play_marker(player, backend, requests, at);
    }
}

/// A marker's play and its step, whose wall clock `capture.py` sets against the
/// marker's onset in the recording for its latency; `at` is its moment after the
/// first could play, in milliseconds. On the in-house backend natively, the step
/// also says when the callback that took the play came, from the step's own moment
/// (`taken_ms`): what the play's moment within the output's period decides, which
/// `capture.py` takes off the latency for the output's own path (ticket 3385). Both
/// count from the step, so the path is the callback to the onset whatever the play
/// itself took; a callback that took the play before `play` returned is a negative
/// `taken_ms`. It waits for that callback, a period at most, before it says the step.
fn play_marker(
    player: &mut Player<SoundProbeBackend>,
    backend: &mut SoundProbeBackend,
    requests: &[SoundRequest],
    at: f64,
) {
    #[cfg(all(feature = "in-house-sound", not(target_arch = "wasm32")))]
    let asked = std::time::Instant::now();
    player.play(backend, requests, &[], seconds());
    // The step's moment, on both clocks at once.
    #[cfg(all(feature = "in-house-sound", not(target_arch = "wasm32")))]
    let stepped = std::time::Instant::now();
    let wall = wall_seconds();
    let taken = String::new();
    #[cfg(all(feature = "in-house-sound", not(target_arch = "wasm32")))]
    let taken = backend.taken_ms_since(asked).map_or(taken, |taken| {
        let playing = (stepped - asked).as_secs_f64() * 1000.0;
        format!(r#","taken_ms":{:.3}"#, taken - playing)
    });
    say(&format!(
        r#"{{"event":"step","at":{:.1},"wall":{wall:.4},"cue":"","secs":0{taken}}}"#,
        at * 1000.0
    ));
}

/// The timed workload: file reads and the context's start apart, the same
/// playback for [`PERF_PLAY`] seconds, then whole decodes. Each phase's time
/// grows by `burn` percent of it, so the gate can prove it sees a slowdown.
async fn perf(plan: &Plan, burn: u32) -> Result<(), String> {
    let measure = say_measure;
    let timed = seconds();
    let mut wav = read("corpus/long.wav").await?;
    let mut ogg = read("corpus/long.ogg").await?;
    for _ in 1..PERF_READS {
        wav = read("corpus/long.wav").await?;
        ogg = read("corpus/long.ogg").await?;
    }
    measure("file_io_ms", burned(timed, burn) * 1000.0);

    #[cfg(not(feature = "in-house-sound"))]
    let ctx = {
        let timed = seconds();
        let ctx = AudioContext::new();
        measure("context_ms", burned(timed, burn) * 1000.0);
        ctx
    };

    let mut backend = SoundProbeBackend::default();
    let mut player = player(plan, &mut backend).await?;
    let mut ids = Ids::default();
    let mut requests = Vec::new();
    let mut music = Vec::new();
    let copies = u32::try_from(PERF_COPIES).unwrap_or(u32::MAX);
    for action in [
        Action::Load("music_a".to_owned()),
        Action::Load("music_b".to_owned()),
    ] {
        request(&action, &mut ids, &mut requests, &mut music);
    }
    player.play(&mut backend, &requests, &music, seconds());
    wait_for_gesture().await;
    let settle = seconds() + PERF_SETTLE;
    while seconds() < settle {
        player.play(&mut backend, &[], &[], seconds());
        tick().await;
    }
    requests.clear();
    music.clear();
    // The markers first: their onsets in the recording give the output latency.
    request(
        &Action::Sound("marker".to_owned(), 1.0),
        &mut ids,
        &mut requests,
        &mut music,
    );
    play_markers(&mut player, &mut backend, &requests).await;
    let settle = seconds() + 0.5;
    while seconds() < settle {
        player.play(&mut backend, &[], &[], seconds());
        tick().await;
    }
    requests.clear();
    music.clear();
    for number in 1..=copies {
        let action = Action::Start(number, "noise_loop".to_owned(), 0.25);
        request(&action, &mut ids, &mut requests, &mut music);
    }
    for cue in ["music_a", "music_b"] {
        let action = Action::Music(cue.to_owned(), 0.25);
        request(&action, &mut ids, &mut requests, &mut music);
    }
    player.play(&mut backend, &requests, &music, seconds());
    let cpu = cpu_ns();
    let started = seconds();
    say(r#"{"event":"playing"}"#);
    while seconds() - started < PERF_PLAY {
        let tick_started = seconds();
        player.play(&mut backend, &[], &[], seconds());
        tick().await;
        burned(tick_started, burn);
    }
    #[cfg(all(not(feature = "in-house-sound"), not(target_arch = "wasm32")))]
    let window_ms = (seconds() - started) * 1000.0;
    if let (Some(before), Some(after)) = (cpu, cpu_ns()) {
        #[allow(clippy::cast_precision_loss)]
        measure("cpu_ms", (after - before) as f64 / 1e6);
    }
    say(r#"{"event":"played"}"#);
    let drained = seconds() + PERF_DRAIN;
    while seconds() < drained {
        player.play(&mut backend, &[], &[], seconds());
        tick().await;
    }
    player.stop_all(&mut backend);
    say_output(&backend);
    // Before the decodes: quad-snd frees each on its mixer thread, so how many
    // pile up in the allocator depends on that thread's timing, and identical runs
    // peaked anywhere from 33 to 82 MB. This is what playing holds.
    if let Some(kib) = peak_kib() {
        measure("peak_kib", kib);
    }

    #[cfg(not(feature = "in-house-sound"))]
    perf_decodes_old(&ctx, &wav, &ogg, burn).await;
    #[cfg(all(not(feature = "in-house-sound"), not(target_arch = "wasm32")))]
    decode_ahead(plan, ctx, window_ms)?;
    #[cfg(feature = "in-house-sound")]
    perf_decodes_new(&wav, &ogg, burn)?;
    Ok(())
}

/// The workload's music, decoded once more the way quad-snd loads it natively (ticket
/// 3377): whole, on a `music-load` thread, as `native_music`'s `Music::load` does
/// before the clock starts. The in-house backend decodes as it plays, inside the
/// window, so its `cpu_ms` holds its music's decoding and quad-snd's doesn't: each
/// track says what its decode ran for on its own thread, in `cpu_ms`'s unit
/// ([`thread_cpu`]), its length and the window's, and `capture.py` charges the old
/// side of `old-new` the share of it the window played. The browser decodes ahead on
/// both pages, so it charges nothing there.
#[cfg(all(not(feature = "in-house-sound"), not(target_arch = "wasm32")))]
fn decode_ahead(plan: &Plan, mut ctx: AudioContext, window_ms: f64) -> Result<(), String> {
    for cue in ["music_a", "music_b"] {
        let (file, length_ms) = plan
            .music
            .get(cue)
            .ok_or_else(|| format!("no music cue {cue} in the plan"))?;
        let path = format!("corpus/{file}");
        let bytes = std::fs::read(&path).map_err(|e| format!("{path}: {e}"))?;
        let decoding = std::thread::Builder::new()
            .name("music-load".to_owned())
            .spawn(move || {
                let before = thread_cpu();
                let sound = Sound::load(&ctx, &bytes);
                let ran = thread_cpu()
                    .zip(before)
                    .map(|(after, before)| after - before);
                (ctx, sound, ran)
            })
            .map_err(|e| format!("the music-load thread didn't start: {e}"))?;
        let (back, sound, ran) = decoding
            .join()
            .map_err(|_| format!("{path}: quad-snd's decode failed"))?;
        ctx = back;
        sound.delete(&ctx);
        let ran = ran.ok_or_else(|| "this system says no thread's own time".to_owned())?;
        say(&format!(
            r#"{{"event":"decoded_ahead","cue":"{cue}","cpu_ms":{ran:.3},"length_ms":{length_ms},"window_ms":{window_ms:.1}}}"#
        ));
    }
    Ok(())
}

/// What the calling thread has run for, in the unit `cpu_ms` has on this system:
/// millions of cycles on Windows, as `capture.py` reads the process's
/// (`QueryThreadCycleTime`, the thread's own); elsewhere milliseconds, of its
/// `schedstat` on Linux as [`cpu_ns`] reads each thread's, and of its CPU clock on
/// macOS. `None` where the system says nothing.
#[cfg(all(
    not(target_arch = "wasm32"),
    any(test, not(feature = "in-house-sound"))
))]
#[allow(clippy::cast_precision_loss)]
fn thread_cpu() -> Option<f64> {
    #[cfg(target_os = "linux")]
    let ran = {
        let stat = std::fs::read_to_string("/proc/thread-self/schedstat").ok()?;
        stat.split_whitespace().next()?.parse::<u64>().ok()
    };
    #[cfg(windows)]
    let ran = thread_cycles();
    #[cfg(target_os = "macos")]
    let ran = thread_clock_ns();
    #[cfg(not(any(target_os = "linux", windows, target_os = "macos")))]
    let ran: Option<u64> = None;
    // Nanoseconds to milliseconds, or cycles to millions of them.
    ran.map(|ran| ran as f64 / 1e6)
}

/// The calling thread's cycles so far (`QueryThreadCycleTime`).
// The platform's `unsafe` (game ADR-0034): one system call, as the backend's own.
#[cfg(all(windows, any(test, not(feature = "in-house-sound"))))]
#[allow(unsafe_code)]
fn thread_cycles() -> Option<u64> {
    use std::ffi::c_void;
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentThread() -> *mut c_void;
        fn QueryThreadCycleTime(thread: *mut c_void, cycles: *mut u64) -> i32;
    }
    let mut cycles = 0_u64;
    // SAFETY: `GetCurrentThread` returns a pseudo-handle that needs no closing and
    // stays valid on this thread, and `cycles` is a live `u64` the call writes once.
    let read = unsafe { QueryThreadCycleTime(GetCurrentThread(), &raw mut cycles) };
    (read != 0).then_some(cycles)
}

/// The calling thread's CPU time so far, in nanoseconds (`clock_gettime` of
/// `CLOCK_THREAD_CPUTIME_ID`, `<time.h>`).
// The platform's `unsafe` (game ADR-0034): one system call, as the backend's own.
#[cfg(all(target_os = "macos", any(test, not(feature = "in-house-sound"))))]
#[allow(unsafe_code)]
fn thread_clock_ns() -> Option<u64> {
    /// `struct timespec` on a 64-bit Apple system: two `long`s.
    #[repr(C)]
    struct Timespec {
        seconds: i64,
        nanoseconds: i64,
    }
    /// `CLOCK_THREAD_CPUTIME_ID` in `<time.h>`.
    const THREAD_CLOCK: u32 = 16;
    unsafe extern "C" {
        fn clock_gettime(clock: u32, time: *mut Timespec) -> i32;
    }
    let mut time = Timespec {
        seconds: 0,
        nanoseconds: 0,
    };
    // SAFETY: `time` is a live `timespec` the call writes once, and the clock is
    // one `<time.h>` names.
    let read = unsafe { clock_gettime(THREAD_CLOCK, &raw mut time) };
    let seconds = u64::try_from(time.seconds).ok()?;
    let nanoseconds = u64::try_from(time.nanoseconds).ok()?;
    (read == 0).then_some(seconds * 1_000_000_000 + nanoseconds)
}

/// The reference workload ([`reference`]): its passes, one a tick of the loop as the
/// timed workload's playing is, between `playing` and `played`, which `capture.py`
/// reads the process's CPU at where the probe can't (Windows, macOS, the browser).
/// Where it can ([`cpu_ns`], Linux), it says its own `cpu_ms`. It plays nothing, and
/// fails if its mix isn't [`reference::PINNED`]: a build that computes it otherwise
/// measures other work.
async fn run_reference() -> Result<(), String> {
    let mut work = reference::Reference::new();
    wait_for_gesture().await;
    let cpu = cpu_ns();
    say(r#"{"event":"playing"}"#);
    for pass in 0..reference::PASSES {
        work.pass(pass);
        tick().await;
    }
    if let (Some(before), Some(after)) = (cpu, cpu_ns()) {
        #[allow(clippy::cast_precision_loss)]
        say_measure("cpu_ms", (after - before) as f64 / 1e6);
    }
    say(r#"{"event":"played"}"#);
    let hash = work.hash();
    if hash != reference::PINNED {
        return Err(format!(
            "the reference's mix hashed to {hash:016x}, not {:016x}",
            reference::PINNED
        ));
    }
    Ok(())
}

/// The workload's whole decodes, the old backend's way.
#[cfg(not(feature = "in-house-sound"))]
#[cfg_attr(not(target_arch = "wasm32"), allow(clippy::unused_async))]
async fn perf_decodes_old(ctx: &AudioContext, wav: &[u8], ogg: &[u8], burn: u32) {
    for (metric, bytes) in [("decode_wav_ms", wav), ("decode_ogg_ms", ogg)] {
        // Every side the same: what the audio thread still frees is freed first.
        let freed = seconds() + PERF_FREED;
        while seconds() < freed {
            tick().await;
        }
        let timed = seconds();
        for _ in 0..PERF_DECODES {
            let sound = Sound::load(ctx, bytes);
            // The browser decodes in the background; natively it is done.
            #[cfg(target_arch = "wasm32")]
            while !sound.is_loaded() {
                tick().await;
            }
            sound.delete(ctx);
        }
        say_measure(metric, burned(timed, burn) * 1000.0);
    }
}

/// The workload's whole decodes, the new backend's way.
#[cfg(feature = "in-house-sound")]
fn perf_decodes_new(wav: &[u8], ogg: &[u8], burn: u32) -> Result<(), String> {
    for (metric, kind, bytes) in [
        ("decode_wav_ms", Kind::Wav, wav),
        ("decode_ogg_ms", Kind::Ogg, ogg),
    ] {
        let timed = seconds();
        for _ in 0..PERF_DECODES {
            decode_new(kind, bytes)?;
        }
        say_measure(metric, burned(timed, burn) * 1000.0);
    }
    Ok(())
}

/// One number of the timed workload.
fn say_measure(metric: &str, value: f64) {
    say(&format!(
        r#"{{"event":"perf","metric":"{metric}","value":{value:.3}}}"#
    ));
}

/// How long a play takes to reach the device's buffer, a hundred times at a phase of
/// its own, at no volume, so that it can be measured on a machine someone is at.
#[cfg(all(feature = "in-house-sound", not(target_arch = "wasm32")))]
async fn latency() -> Result<(), String> {
    use shuyi_platform::audio::player::Backend;

    let bytes = read("corpus/silence.wav").await?;
    let mut backend = SoundProbeBackend::default();
    let sound = backend.load_sound(&bytes).await?;
    // The first play moves the mixer to the callback.
    let _ = backend.play(&sound, 0.0, false);
    tick().await;
    let mut measured = Vec::new();
    for turn in 0..100u32 {
        std::thread::sleep(std::time::Duration::from_micros(u64::from(
            7000 + turn * 137 % 5000,
        )));
        if let Some(ms) = backend.play_latency_ms(&sound) {
            measured.push(ms);
        }
    }
    measured.sort_by(f64::total_cmp);
    let at = |share: usize| {
        measured
            .get(measured.len() * share / 100)
            .copied()
            .unwrap_or(0.0)
    };
    say(&format!(
        r#"{{"event":"latency","plays":{},"median_ms":{:.2},"p95_ms":{:.2},"worst_ms":{:.2}}}"#,
        measured.len(),
        at(50),
        at(95),
        measured.last().copied().unwrap_or(0.0),
    ));
    // And how near its buffer came to dry, silently, on a machine someone is at.
    say_output(&backend);
    Ok(())
}

/// Which adapter of `shuyi-sound` a file goes through.
#[derive(Clone, Copy)]
enum Kind {
    Wav,
    Ogg,
}

/// `bytes` decoded whole by `shuyi-sound`.
fn decode_new(kind: Kind, bytes: &[u8]) -> Result<(), String> {
    let limits = Limits::default();
    let pcm = match kind {
        Kind::Wav => WavSource::new(bytes, &limits).and_then(|mut s| read_all(&mut s, &limits)),
        Kind::Ogg => VorbisSource::new(bytes, &limits).and_then(|mut s| read_all(&mut s, &limits)),
    };
    core::hint::black_box(pcm.map_err(|e| e.to_string())?);
    Ok(())
}

/// [`DECODER_DECODES`] whole decodes by `shuyi-sound`, in milliseconds, with
/// `burn` percent more.
fn timed_new(kind: Kind, bytes: &[u8], burn: u32) -> Result<f64, String> {
    let timed = seconds();
    for _ in 0..DECODER_DECODES {
        decode_new(kind, bytes)?;
    }
    Ok(burned(timed, burn) * 1000.0)
}

/// [`DECODER_DECODES`] whole decodes by the old path, in milliseconds.
#[cfg_attr(not(target_arch = "wasm32"), allow(clippy::unused_async))]
async fn timed_old(ctx: &AudioContext, bytes: &[u8]) -> f64 {
    use quad_snd::Sound;

    let timed = seconds();
    for _ in 0..DECODER_DECODES {
        let sound = Sound::load(ctx, bytes);
        // The browser decodes in the background; natively it is done.
        #[cfg(target_arch = "wasm32")]
        while !sound.is_loaded() {
            tick().await;
        }
        sound.delete(ctx);
    }
    (seconds() - timed) * 1000.0
}

/// Old against new on the same bytes in the same process, then the new side
/// slowed: one line per kind of file, in milliseconds per decode. Each side
/// decodes once untimed first, as a process's first decode pays for what later
/// ones find ready, then they take turns old, new, new, old (new first by
/// `pair`), so neither is always measured just after the other (ticket 2044).
async fn decoders(pair: u32) -> Result<(), String> {
    let wav = read("corpus/long.wav").await?;
    let ogg = read("corpus/long.ogg").await?;
    let ctx = AudioContext::new();
    wait_for_gesture().await;
    let per_decode = |ms: f64, measures: u32| ms / f64::from(measures * DECODER_DECODES);
    for (file, kind, bytes) in [("wav", Kind::Wav, &wav), ("ogg", Kind::Ogg, &ogg)] {
        timed_old(&ctx, bytes).await;
        timed_new(kind, bytes, 0)?;
        let (old, new) = if pair.is_multiple_of(2) {
            let first = timed_old(&ctx, bytes).await;
            let new = timed_new(kind, bytes, 0)? + timed_new(kind, bytes, 0)?;
            (first + timed_old(&ctx, bytes).await, new)
        } else {
            let first = timed_new(kind, bytes, 0)?;
            let old = timed_old(&ctx, bytes).await + timed_old(&ctx, bytes).await;
            (old, first + timed_new(kind, bytes, 0)?)
        };
        let burn = timed_new(kind, bytes, DECODER_BURN)?;
        say(&format!(
            r#"{{"event":"decode","file":"{file}","pair":{pair},"old":{:.3},"new":{:.3},"burn":{:.3},"audio_ms":{DECODER_AUDIO_MS}}}"#,
            per_decode(old, 2),
            per_decode(new, 2),
            per_decode(burn, 1),
        ));
    }
    Ok(())
}

/// A file of the corpus, decoded whole.
async fn decoded(file: &str) -> Result<SharedPcm, String> {
    let bytes = read(&format!("corpus/{file}")).await?;
    let limits = Limits::default();
    let pcm = WavSource::new(&bytes, &limits).and_then(|mut s| read_all(&mut s, &limits));
    Ok(SharedPcm::new(pcm.map_err(|e| e.to_string())?))
}

/// The hardest mix a game would make: every voice busy, each at a rate of its own
/// and looped, two of them streams. [`MIXER_AUDIO_MS`] of it, in milliseconds, with
/// `burn` percent more.
fn timed_mix(sounds: &[SharedPcm], burn: u32) -> Result<f64, String> {
    let full = |e| format!("{e}");
    let mut mixer = Mixer::new(Config::new(MIXER_RATE, Channels::Stereo, MIXER_VOICES));
    let mut ids = Vec::new();
    for sound in sounds {
        ids.push(mixer.add_sound(sound.clone()).map_err(full)?);
    }
    let params = |voice: u32| {
        Params::new()
            .looped()
            .with_volume(UNITY / 8)
            .with_rate(50_000 + voice * 1000)
    };
    let mut numbers = 0u32..;
    for stream in sounds.iter().take(2) {
        let number = numbers.next().unwrap_or(0);
        mixer
            .stream(SharedSource::new(stream.clone()), params(number))
            .map_err(full)?;
    }
    for (number, id) in numbers.zip(ids.iter().cycle()).take(MIXER_VOICES - 2) {
        mixer.play(*id, params(number)).map_err(full)?;
    }
    let frames = u64::from(MIXER_RATE) * u64::from(MIXER_AUDIO_MS) / 1000;
    let mut block = vec![0; MIXER_BLOCK * 2];
    let timed = seconds();
    for _ in 0..frames / MIXER_BLOCK as u64 {
        mixer.render(&mut block);
        core::hint::black_box(&block);
    }
    Ok(burned(timed, burn) * 1000.0)
}

/// The mixer rendering to memory, then slowed, so the gate can prove it sees that.
async fn mixer(pair: u32) -> Result<(), String> {
    let mut sounds = Vec::new();
    for file in ["long.wav", "music_a.wav", "fmt_22k_m.wav", "noise_loop.wav"] {
        sounds.push(decoded(file).await?);
    }
    wait_for_gesture().await;
    let render = timed_mix(&sounds, 0)?;
    let burn = timed_mix(&sounds, MIXER_BURN)?;
    say(&format!(
        r#"{{"event":"mix","pair":{pair},"render":{render:.3},"burn":{burn:.3},"audio_ms":{MIXER_AUDIO_MS}}}"#,
    ));
    Ok(())
}

/// The seconds since `timed`, after spinning for `burn` percent more.
fn burned(timed: f64, burn: u32) -> f64 {
    let took = seconds() - timed;
    let until = seconds() + took * f64::from(burn) / 100.0;
    while seconds() < until {
        core::hint::spin_loop();
    }
    seconds() - timed
}

/// What this process's threads have run for, the mixers' among them, in
/// nanoseconds: the first number of each thread's `schedstat`. `None` where
/// that isn't there; on the web the capture reads the browser's.
fn cpu_ns() -> Option<u64> {
    #[cfg(target_os = "linux")]
    {
        let mut total = 0;
        for task in std::fs::read_dir("/proc/self/task").ok()?.flatten() {
            let stat = std::fs::read_to_string(task.path().join("schedstat")).ok()?;
            total += stat.split_whitespace().next()?.parse::<u64>().ok()?;
        }
        Some(total)
    }
    #[cfg(not(target_os = "linux"))]
    None
}

/// This process's peak memory, in KiB, where the system says.
fn peak_kib() -> Option<f64> {
    #[cfg(target_os = "linux")]
    {
        let status = std::fs::read_to_string("/proc/self/status").ok()?;
        let line = status.lines().find(|line| line.starts_with("VmHWM:"))?;
        line.split_whitespace().nth(1)?.parse().ok()
    }
    #[cfg(not(target_os = "linux"))]
    None
}

/// `text` safe inside a JSON string.
fn clean(text: &str) -> String {
    text.replace(['"', '\\', '\n'], " ")
}

/// One line for the capture to read.
fn say(line: &str) {
    #[cfg(not(target_arch = "wasm32"))]
    eprintln!("shuyi-sound-probe: {line}");
    // Straight to the console: the probe installs no logger, and
    // macroquad's `logging` is the `log` crate (ticket 3041).
    #[cfg(target_arch = "wasm32")]
    macroquad::miniquad::info!("shuyi-sound-probe: {}", line);
}

/// One pass of the main loop goes by.
#[cfg_attr(not(target_arch = "wasm32"), allow(clippy::unused_async))]
async fn tick() {
    #[cfg(not(target_arch = "wasm32"))]
    std::thread::sleep(std::time::Duration::from_secs_f64(TICK));
    #[cfg(target_arch = "wasm32")]
    macroquad::window::next_frame().await;
}

#[cfg_attr(not(target_arch = "wasm32"), allow(clippy::unused_async))]
async fn read(path: &str) -> Result<Vec<u8>, String> {
    #[cfg(not(target_arch = "wasm32"))]
    let bytes = std::fs::read(path).map_err(|e| e.to_string());
    #[cfg(target_arch = "wasm32")]
    let bytes = macroquad::file::load_file(path)
        .await
        .map_err(|e| e.to_string());
    bytes.map_err(|e| format!("{path}: {e}"))
}

/// Runs `future` here: natively nothing it awaits ever waits.
#[cfg(not(target_arch = "wasm32"))]
fn block_on(future: impl Future<Output = ()>) {
    let mut future = std::pin::pin!(future);
    let mut context = std::task::Context::from_waker(std::task::Waker::noop());
    while future.as_mut().poll(&mut context).is_pending() {
        std::thread::yield_now();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The scenarios the gates play, read as the test runs: no build reads them.
    fn plan() -> Plan {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../tools/sound-parity/scenarios.ron"
        );
        let text = std::fs::read_to_string(path).expect("scenarios.ron is there");
        ron::de::from_str(&text).expect("scenarios.ron reads")
    }

    /// Every scenario's clock starts at least [`OLD_SETTLE_MS`] after the loads on
    /// quad-snd natively, so that no marker plays before quad-snd's output holds a
    /// buffer ahead of it (ticket 3998); on the other backends at its own `settle`.
    #[test]
    fn a_scenarios_clock_starts_once_quad_snds_output_is_steady() {
        let plan = plan();
        assert!(plan.scenarios.iter().any(|s| s.settle < OLD_SETTLE_MS));
        for scenario in &plan.scenarios {
            let settle = settle_ms(scenario);
            if OLD_NATIVE {
                assert!(settle >= OLD_SETTLE_MS, "{}: {settle} ms", scenario.name);
                assert!(settle >= scenario.settle, "{}: {settle} ms", scenario.name);
            } else {
                assert_eq!(settle, scenario.settle, "{}", scenario.name);
            }
        }
    }

    /// The perf workload's markers (ticket 4227) each fall in a stretch of their own
    /// of the spread, every stretch taken once, at one place in quad-snd's blocks, so
    /// their moments cover its block evenly and every shorter period; each comes
    /// [`MARKER_APART`] after the last at the least, so no onset is lost under the
    /// marker before; and runs differ.
    #[test]
    fn the_markers_cover_the_spread_and_keep_apart() {
        let stretch = MARKER_SPREAD / f64::from(MARKERS);
        let mut orders = std::collections::BTreeSet::new();
        for seed in 0..200u64 {
            let moments = marker_moments(seed.wrapping_mul(0x2545_F491_4F6C_DD1D));
            assert_eq!(moments.len(), 6);
            let mut taken = Vec::new();
            for (n, moment) in (0..MARKERS).zip(&moments) {
                let within = moment - f64::from(n) * MARKER_EVERY;
                assert!(
                    (0.0..MARKER_SPREAD).contains(&within),
                    "{seed}: {moments:?}"
                );
                taken.push((within / stretch).floor().to_string());
            }
            for pair in moments.windows(2) {
                assert!(pair[1] - pair[0] >= MARKER_APART, "{seed}: {moments:?}");
            }
            let mut every = taken.clone();
            every.sort();
            assert_eq!(every, ["0", "1", "2", "3", "4", "5"], "{seed}: {moments:?}");
            orders.insert(taken.join(""));
        }
        let blocks = MARKER_EVERY / QUAD_SND_BLOCK;
        assert!((blocks - blocks.round()).abs() < 1e-9, "{blocks} blocks");
        assert!((MARKER_SPREAD - 0.092_88).abs() < 1e-4, "quad-snd's block");
        assert!(orders.len() > 100, "{} orders of 200", orders.len());
    }

    /// The decode ahead is charged what its own thread ran (ticket 3377): a thread's
    /// own time rises with its work, and not while it sleeps, as other threads run.
    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn a_threads_own_time_counts_its_work_and_not_its_sleep() {
        let ran = || thread_cpu().expect("this system says a thread's own time");
        let wait = std::time::Duration::from_millis(50);
        let start = ran();
        std::thread::sleep(wait);
        let slept = ran() - start;
        let start = ran();
        let clock = std::time::Instant::now();
        while clock.elapsed() < wait {
            core::hint::spin_loop();
        }
        let worked = ran() - start;
        assert!(
            worked > 0.0 && worked > slept * 10.0,
            "worked {worked}, slept {slept}"
        );
    }
}
