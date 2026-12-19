//! The comparator on signals made here: what's right passes, and each fault
//! fails naming what is wrong. CI runs the same faults on real recordings.

use serde_json::json;

use super::compare::{Ch, Class, Fault, align, check, inject, repeat_difference};
use super::corpus::{MARKER_HEAD_MS, RATE, marker, sources};
use super::*;

/// The probe's reference workload, the same file it builds (ticket 3942).
#[path = "../../../app/examples/sound_probe/reference.rs"]
mod reference;

/// `perf.jsonl`'s rows of `platform` in one calibration job's folder.
fn job_rows(job: &Path, platform: &str, file: &str) -> Vec<Value> {
    fs::read_to_string(job.join(platform).join(file))
        .unwrap_or_default()
        .lines()
        .filter_map(|line| serde_json::from_str(line).ok())
        .collect()
}

/// `value` rounded up to a hundredth: a limit set from a measure is never under it.
fn up(value: f64) -> f64 {
    (value * 100.0).ceil() / 100.0
}

/// The least and the most of `values`.
fn extremes(values: &[f64]) -> (f64, f64) {
    values.iter().fold(
        (f64::INFINITY, f64::NEG_INFINITY),
        |(least, most), value| (least.min(*value), most.max(*value)),
    )
}

/// Works `budget.ron`'s `own` limits out of a calibration (ticket 3942), with the
/// gate's own median and spread, never by hand: `SHUYI_OWN_CALIBRATION` names a folder
/// with a folder per job, each holding the job's artifacts as CI uploads them
/// (`<job>/<platform>/perf.jsonl`). It prints each in-house row's medians and spreads
/// across the jobs, the limits `old_new`'s rule gives (a quarter past the worst
/// median, twice the worst spread), how far the CPU's absolute median and its ratio
/// to the reference moved across the jobs, and the browser's `peak_kib` limits of
/// `performance` and `old_new` by their own rules.
#[test]
#[ignore = "run by hand over a calibration's artifacts"]
fn calibrate_own() {
    let Ok(dir) = std::env::var("SHUYI_OWN_CALIBRATION") else {
        return;
    };
    let mut jobs: Vec<PathBuf> = fs::read_dir(&dir)
        .unwrap_or_else(|e| panic!("{dir}: {e}"))
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.is_dir())
        .collect();
    jobs.sort();
    for platform in [
        "linux-in-house",
        "browser-in-house",
        "windows-in-house",
        "macos-in-house",
    ] {
        own_calibration(&jobs, platform);
        old_new_cpu_calibration(&jobs, platform);
    }
    browser_memory_calibration(&jobs);
    latency_calibration(&jobs);
}

/// [`calibrate_own`]'s report of every `latency_ms` limit but `own`'s (ticket 4227),
/// once a run's latency is the mean of markers spread over the output's period:
/// `performance`'s of each platform, by its rule (1 and twice the worst distance of a
/// median from 1, at least 1.05; twice the worst spread, at least 0.05), and
/// `old_new`'s of each in-house platform against quad-snd's, by its own (a quarter past
/// the worst median, twice the worst spread). Each with the jobs' medians, so a job
/// past a limit is found by its index.
fn latency_calibration(jobs: &[PathBuf]) {
    const LATENCY: &str = "latency_ms";
    let platforms = [
        "linux-native",
        "browser-chromium",
        "windows",
        "macos",
        "linux-in-house",
        "browser-in-house",
        "windows-in-house",
        "macos-in-house",
    ];
    for platform in platforms {
        let (mut medians, mut distance, mut widest) = (Vec::new(), 0.0f64, 0.0f64);
        for job in jobs {
            let rows = job_rows(job, platform, "perf.jsonl");
            let (before, after) = paired(&rows, "a", "b", LATENCY);
            let same = ratios(&before, &after);
            if same.pairs > 0 {
                medians.push(format!("{:.3}", same.median));
                distance = distance.max((same.median - 1.0).abs());
                widest = widest.max(same.spread);
            }
        }
        if medians.is_empty() {
            continue;
        }
        eprintln!(
            "{platform} performance latency_ms over {} jobs: medians {}; at most {distance:.3} \
             from 1, spreads at most {widest:.3} -> (max_ratio: {:.2}, max_spread: {:.2})",
            medians.len(),
            medians.join(", "),
            up(1.0 + 2.0 * distance).max(1.05),
            up(2.0 * widest).max(0.05),
        );
    }
    for platform in &platforms[4..] {
        let (mut medians, mut widest) = (Vec::new(), 0.0f64);
        for job in jobs {
            let rows = job_rows(job, platform, "old-new.jsonl");
            let (before, after) = paired(&rows, "old", "new", LATENCY);
            let against = ratios(&before, &after);
            if against.pairs > 0 {
                medians.push(against.median);
                widest = widest.max(against.spread);
            }
        }
        if medians.is_empty() {
            continue;
        }
        let (least, most) = extremes(&medians);
        let each: Vec<String> = medians.iter().map(|m| format!("{m:.3}")).collect();
        eprintln!(
            "{platform} old_new latency_ms over {} jobs: medians {least:.3} to {most:.3} ({}), \
             spreads at most {widest:.3} -> (max_ratio: {:.2}, max_spread: {:.2})",
            medians.len(),
            each.join(", "),
            up(most * 1.25),
            up(widest * 2.0),
        );
    }
}

/// [`calibrate_own`]'s report of an in-house row's `old_new` `cpu_ms` (ticket 3377):
/// the median and spread of the gate's paired ratios in each job, the limits
/// `old_new`'s rule gives, and the median the window alone gives, before quad-snd
/// was charged the music it decoded ahead of it (`window_cpu_ms`).
fn old_new_cpu_calibration(jobs: &[PathBuf], platform: &str) {
    let (mut medians, mut window, mut widest) = (Vec::new(), Vec::new(), 0.0f64);
    for job in jobs {
        let rows = job_rows(job, platform, "old-new.jsonl");
        let (old, new) = paired(&rows, "old", "new", "cpu_ms");
        let against = ratios(&old, &new);
        if against.pairs == 0 {
            continue;
        }
        medians.push(against.median);
        widest = widest.max(against.spread);
        // What each run's window alone ran, before quad-snd was charged its music.
        let (old, new) = paired_by(&rows, "old", "new", |row| {
            row["window_cpu_ms"]
                .as_f64()
                .or_else(|| row["metrics"]["cpu_ms"].as_f64())
        });
        window.push(ratios(&old, &new).median);
    }
    if medians.is_empty() {
        return;
    }
    let (least, most) = extremes(&medians);
    let (window_least, window_most) = extremes(&window);
    let each: Vec<String> = medians.iter().map(|m| format!("{m:.3}")).collect();
    eprintln!(
        "  old_new cpu_ms over {} jobs: medians {least:.3} to {most:.3} ({}), spreads at most \
         {widest:.3} -> (max_ratio: {:.2}, max_spread: {:.2}); the window alone {window_least:.3} to \
         {window_most:.3}",
        medians.len(),
        each.join(", "),
        up(most * 1.25),
        up(widest * 2.0),
    );
}

/// [`calibrate_own`]'s report of one in-house row.
fn own_calibration(jobs: &[PathBuf], platform: &str) {
    {
        let mut cpu_ratio = (Vec::new(), Vec::new());
        let mut cpu_absolute = Vec::new();
        let mut absolute: BTreeMap<&str, (Vec<f64>, Vec<f64>)> = BTreeMap::new();
        let mut named = Vec::new();
        for job in jobs {
            let rows = job_rows(job, platform, "perf.jsonl");
            let timed = |metric: &str| -> Vec<(u64, f64)> {
                ["a", "b"]
                    .iter()
                    .flat_map(|side| own_runs(&rows, side, metric))
                    .collect()
            };
            let reference = own_runs(&rows, "reference", "cpu_ms");
            if reference.is_empty() {
                continue;
            }
            named.push(
                job.file_name()
                    .map_or_else(String::new, |n| n.to_string_lossy().into_owned()),
            );
            let over = over_reference(&timed("cpu_ms"), &reference);
            cpu_ratio.0.push(median(&over));
            cpu_ratio.1.push(relative_spread(&over));
            let values: Vec<f64> = timed("cpu_ms").iter().map(|(_, v)| *v).collect();
            cpu_absolute.push(median(&values));
            for metric in ["peak_kib", "latency_ms", "path_ms"] {
                let values: Vec<f64> = timed(metric).iter().map(|(_, v)| *v).collect();
                if values.is_empty() {
                    continue;
                }
                let entry = absolute.entry(metric).or_default();
                entry.0.push(median(&values));
                entry.1.push(relative_spread(&values));
            }
        }
        eprintln!("{platform}: {} jobs ({})", named.len(), named.join(", "));
        let (least, most) = extremes(&cpu_ratio.0);
        let (_, widest) = extremes(&cpu_ratio.1);
        let (low, high) = extremes(&cpu_absolute);
        eprintln!(
            "  cpu_ms: ratio medians {least:.3} to {most:.3}, spreads at most {widest:.3} \
             -> (max_ratio: {:.2}, max_spread: {:.2}); across the jobs the ratio's spread is \
             {:.3} and its range {:.3}, the absolute median's {:.3} and {:.3} ({low:.2} to {high:.2})",
            up(most * 1.25),
            up(widest * 2.0),
            relative_spread(&cpu_ratio.0),
            (most - least) / median(&cpu_ratio.0),
            relative_spread(&cpu_absolute),
            (high - low) / median(&cpu_absolute),
        );
        for (metric, (medians, spreads)) in &absolute {
            let (least, most) = extremes(medians);
            let (_, widest) = extremes(spreads);
            eprintln!(
                "  {metric}: medians {least:.2} to {most:.2}, spreads at most {widest:.3} \
                 -> (max: {:.0}, max_spread: {:.2})",
                (most * 1.25).ceil(),
                up(widest * 2.0),
            );
        }
    }
}

/// [`calibrate_own`]'s report of the browser's memory, now a sampled peak:
/// `performance`'s rule for each side against the other, and `old_new`'s for the
/// in-house page against quad-snd's.
fn browser_memory_calibration(jobs: &[PathBuf]) {
    for platform in ["browser-chromium", "browser-in-house"] {
        let (mut distance, mut widest) = (0.0f64, 0.0f64);
        for job in jobs {
            let rows = job_rows(job, platform, "perf.jsonl");
            let (before, after) = paired(&rows, "a", "b", "peak_kib");
            let same = ratios(&before, &after);
            if same.pairs > 0 {
                distance = distance.max((same.median - 1.0).abs());
                widest = widest.max(same.spread);
            }
        }
        eprintln!(
            "{platform} performance peak_kib: medians at most {distance:.3} from 1, spreads at \
             most {widest:.3} -> (max_ratio: {:.2}, max_spread: {:.2})",
            up(1.0 + 2.0 * distance).max(1.05),
            up(2.0 * widest).max(0.05),
        );
    }
    let (mut medians, mut widest) = (Vec::new(), 0.0f64);
    for job in jobs {
        let rows = job_rows(job, "browser-in-house", "old-new.jsonl");
        let (before, after) = paired(&rows, "old", "new", "peak_kib");
        let against = ratios(&before, &after);
        if against.pairs > 0 {
            medians.push(against.median);
            widest = widest.max(against.spread);
        }
    }
    let (least, most) = extremes(&medians);
    eprintln!(
        "browser-in-house old_new peak_kib: medians {least:.3} to {most:.3}, spreads at most \
         {widest:.3} -> (max_ratio: {:.2}, max_spread: {:.2})",
        up(most * 1.25),
        up(widest * 2.0),
    );
}

/// The reference workload's last mix is pinned: a change to it changes what
/// `own:cpu_ms` is a ratio to, so `budget.ron`'s `own` is calibrated again with it.
/// Each pass's mix depends only on its number, so the last alone is the run's.
#[test]
fn the_reference_workload_is_pinned() {
    let mut work = reference::Reference::default();
    work.pass(reference::PASSES - 1);
    let hash = work.hash();
    assert_eq!(hash, reference::PINNED, "the mix hashed to {hash:#018x}");
}

fn tolerance() -> Tolerance {
    Tolerance {
        timing_ms: 40,
        level_db: 1.0,
        silent_peak: 8,
        silent_tone: 0.002,
        marker_correlation: 0.95,
        exact_peak: 1,
        decoded_peak: 4,
        repeat_db: 1.0,
    }
}

fn done() -> Log {
    Log {
        done: true,
        ..Log::default()
    }
}

/// `pad` frames of silence, then `samples`, then 200 ms of silence.
fn recording(pad: usize, samples: &[i16]) -> Recording {
    let mut all = vec![0; pad * 2];
    all.extend_from_slice(samples);
    all.extend(vec![0; RATE as usize / 5 * 2]);
    Recording::new(&all)
}

fn signal(name: &str) -> Vec<i16> {
    sources()
        .into_iter()
        .find(|(n, _)| *n == name)
        .map_or_else(|| panic!("no {name}"), |(_, s)| s.samples)
}

fn oracle(file: &str) -> Option<Vec<i16>> {
    sources()
        .into_iter()
        .find(|(n, _)| *n == file)
        .map(|(_, s)| s.samples)
}

fn tone_file() -> Vec<Expect> {
    vec![
        Expect::Waveform {
            file: "fmt_44k_s.wav".to_owned(),
            repeats: 1,
            class: Class::Exact,
            smear: 0,
        },
        Expect::Tone {
            from: 400,
            to: 1200,
            ch: Ch::Left,
            hz: 1000.0,
            amp: 0.5,
        },
        Expect::Tone {
            from: 400,
            to: 1200,
            ch: Ch::Right,
            hz: 500.0,
            amp: 0.5,
        },
        Expect::Silent {
            from: 1350,
            to: 1450,
        },
    ]
}

fn problems(recording: &Recording, expect: &[Expect]) -> Vec<String> {
    check(expect, 1450, recording, &done(), &oracle, &tolerance())
}

#[test]
fn the_right_signal_passes() {
    let good = recording(4000, &signal("fmt_44k_s.wav"));
    assert_eq!(problems(&good, &tone_file()), Vec::<String>::new());
}

#[test]
fn the_marker_places_the_recording_to_the_frame() {
    let good = recording(4321, &signal("fmt_44k_s.wav"));
    assert_eq!(align(&good, &tolerance()), Ok(4321));
}

#[test]
fn a_rounding_step_of_conversion_passes_and_a_gain_does_not() {
    let source = signal("fmt_44k_s.wav");
    let off_by_one: Vec<i16> = source.iter().map(|s| s.saturating_add(1)).collect();
    assert_eq!(
        problems(&recording(100, &off_by_one), &tone_file()),
        Vec::<String>::new()
    );
    let quieter: Vec<i16> = source.iter().map(|s| s / 2).collect();
    let found = problems(&recording(100, &quieter), &tone_file());
    assert!(found.iter().any(|p| p.contains("differs")), "{found:?}");
    assert!(found.iter().any(|p| p.contains("Hz")), "{found:?}");
}

/// Each fault of the gate's list, by what the comparator says of it.
#[test]
fn every_fault_fails_naming_what_is_wrong() {
    let good = recording(4000, &signal("fmt_44k_s.wav"));
    let cases = [
        (Fault::Silence, "silent recording"),
        (Fault::SwapChannels, "missing marker"),
        (Fault::WrongRate(1.06), "missing marker"),
        (Fault::Drop(400, 1300), "differs"),
        (Fault::Clip, "clipping"),
        (Fault::MissingMarker, "missing marker"),
    ];
    for (fault, says) in cases {
        let broken = inject(&good, fault, &tolerance());
        let found = problems(&broken, &tone_file());
        assert!(
            found.iter().any(|p| p.contains(says)),
            "{fault:?}: {found:?}"
        );
    }
}

#[test]
fn a_wrong_rate_or_channel_after_a_good_marker_fails_on_the_tone() {
    let (left, right) = marker(300);
    let mut samples: Vec<i16> = left
        .iter()
        .zip(&right)
        .flat_map(|(l, r)| [*l, *r])
        .collect();
    // The tone of the file, with its channels the wrong way round.
    let tone = signal("tone.wav");
    let swapped: Vec<i16> = tone.chunks(2).flat_map(|p| [p[1], p[0]]).collect();
    samples.extend_from_slice(&swapped);
    let expect = [Expect::Tone {
        from: 400,
        to: 1200,
        ch: Ch::Left,
        hz: 440.0,
        amp: 0.5,
    }];
    let found = problems(&recording(10, &samples), &expect);
    assert!(found.iter().any(|p| p.contains("440")), "{found:?}");
}

#[test]
fn a_missing_loop_pass_fails_and_whole_passes_pass() {
    let pass = signal("loop.wav");
    let mut three = pass.clone();
    three.extend_from_slice(&pass);
    three.extend_from_slice(&pass);
    let expect = [Expect::Waveform {
        file: "loop.wav".to_owned(),
        repeats: 3,
        class: Class::Exact,
        smear: 0,
    }];
    let check_it = |r: &Recording| check(&expect, 1500, r, &done(), &oracle, &tolerance());
    assert_eq!(check_it(&recording(50, &three)), Vec::<String>::new());
    // A gap of one frame at the first boundary shifts all that follows.
    let mut gap = pass.clone();
    gap.extend_from_slice(&[0, 0]);
    gap.extend_from_slice(&pass);
    gap.extend_from_slice(&pass);
    let found = check_it(&recording(50, &gap));
    assert!(found.iter().any(|p| p.contains("pass 2")), "{found:?}");
}

/// quad-snd's native mix: inside the block holding a pass's end, the next pass
/// lands on top. A smear allows that block, and nothing else.
#[test]
fn a_smear_forgives_the_block_of_a_boundary_and_nothing_else() {
    let pass = signal("loop.wav");
    let frames = pass.len() / 2;
    let block = 4096;
    let mut three = [pass.clone(), pass.clone(), pass].concat();
    // Spoil the block holding the first boundary.
    let start = frames / block * block;
    three[start * 2..(start + block) * 2].fill(1);
    let waveform = |smear| {
        [Expect::Waveform {
            file: "loop.wav".to_owned(),
            repeats: 3,
            class: Class::Exact,
            smear,
        }]
    };
    let good = recording(50, &three);
    let run =
        |r: &Recording, smear| check(&waveform(smear), 1500, r, &done(), &oracle, &tolerance());
    assert_eq!(run(&good, block), Vec::<String>::new());
    assert_ne!(run(&good, 0).len(), 0, "gapless holds every frame");
    // The same damage a block later isn't forgiven.
    let mut later = three.clone();
    later[(start + block) * 2] = 9;
    assert_ne!(run(&recording(50, &later), block).len(), 0);
}

#[test]
fn a_silent_recording_is_a_failure_and_only_no_signal_expects_one() {
    let silent = Recording::new(&vec![0; RATE as usize]);
    let found = problems(&silent, &tone_file());
    assert!(found.iter().any(|p| p.contains("silent")), "{found:?}");
    assert_eq!(problems(&silent, &[Expect::NoSignal]), Vec::<String>::new());
    let good = recording(10, &signal("marker.wav"));
    assert_ne!(problems(&good, &[Expect::NoSignal]).len(), 0);
}

#[test]
fn a_probe_that_failed_or_never_finished_fails() {
    let good = recording(10, &signal("fmt_44k_s.wav"));
    let log = Log {
        failed: Some("no device".to_owned()),
        ..Log::default()
    };
    let found = check(&tone_file(), 1450, &good, &log, &oracle, &tolerance());
    assert!(found.iter().any(|p| p.contains("no device")), "{found:?}");
    assert!(found.iter().any(|p| p.contains("done")), "{found:?}");
}

#[test]
fn the_state_and_warnings_are_checked_against_the_log() {
    let good = recording(10, &signal("fmt_44k_s.wav"));
    let log = Log {
        steps: vec![(100, "music_a".to_owned(), 1.0)],
        warnings: vec!["this backend can't pause sounds".to_owned()],
        done: true,
        ..Log::default()
    };
    let state = |cue: &str, secs| Expect::State {
        at: 100,
        cue: cue.to_owned(),
        secs,
    };
    let run = |expect: &[Expect]| check(expect, 100, &good, &log, &oracle, &tolerance());
    assert_eq!(run(&[state("music_a", 1.01)]).len(), 0);
    assert_ne!(run(&[state("music_b", 1.0)]).len(), 0);
    assert_ne!(run(&[state("music_a", 1.5)]).len(), 0);
    assert_eq!(run(&[Expect::Warned("can't pause".to_owned())]).len(), 0);
    assert_ne!(run(&[Expect::Warned("something else".to_owned())]).len(), 0);
}

#[test]
fn two_good_runs_are_alike_and_a_dropped_stretch_is_not() {
    let good = recording(10, &signal("fmt_44k_s.wav"));
    let later = recording(777, &signal("fmt_44k_s.wav"));
    let same = repeat_difference(&good, &later, &[], 1300, &tolerance());
    assert_eq!(same, Ok(0.0));
    let broken = inject(&later, Fault::Drop(600, 900), &tolerance());
    let apart = repeat_difference(&good, &broken, &[], 1300, &tolerance());
    assert!(apart.is_ok_and(|db| db > 10.0));
}

#[test]
fn the_marker_head_is_what_alignment_matches() {
    assert_eq!(
        marker(MARKER_HEAD_MS).0.len(),
        (MARKER_HEAD_MS * RATE / 1000) as usize
    );
}

/// What the in-house decoder makes of the committed `fmt_44k_s.ogg`: within
/// `decoded_peak` of the oracle, as every `ogg_44k` cell holds it.
fn decoded_ogg_44k() -> Vec<i16> {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tools/sound-parity/corpus/fmt_44k_s.ogg");
    let bytes = fs::read(path).unwrap_or_else(|e| panic!("{e}"));
    let limits = shuyi_sound::Limits::default();
    let mut source =
        shuyi_sound::vorbis::VorbisSource::new(&bytes, &limits).unwrap_or_else(|e| panic!("{e}"));
    let pcm = shuyi_sound::read_all(&mut source, &limits).unwrap_or_else(|e| panic!("{e}"));
    pcm.samples().to_vec()
}

/// What Windows' audio engine did now and then to a stream's first pass (ticket
/// 3996): its 441 frames at 44,100 Hz faded in from nothing to full. The gain is
/// least squares' fit to run 12's faded `ogg_44k` against run 15's clean one, in
/// 1/10,000: -103 + 2,127 x + 8,047 x², x the frame over 441.
fn fade_first_pass(samples: &mut [i16]) {
    const PASS: i64 = 441;
    for (frame, pair) in (0..PASS).zip(samples.as_chunks_mut::<2>().0) {
        let gain = (-103 * PASS * PASS + 2_127 * PASS * frame + 8_047 * frame * frame).max(0);
        for sample in pair {
            let faded = i64::from(*sample) * gain / (10_000 * PASS * PASS);
            *sample = i16::try_from(faded).unwrap_or(0);
        }
    }
}

/// The 0.948 of CI run 49484649929's runs 12 and 15 (ticket 3996), on the marker as
/// the in-house backend plays it: the Ogg file's first pass faded, its sound having
/// started at the stream's first frame. Its Vorbis marker is at 0.975 and 0.977
/// whole, so a fade that leaves a WAV's marker at 0.973 takes this one under 0.95. A
/// stream that starts with a pass of silence (`shuyi-sound-out`'s `Lead`) has the
/// fade fall on that silence, and the marker is whole.
#[test]
fn the_ogg_marker_with_its_first_pass_faded_is_ci_s_0_948_and_a_pass_of_silence_keeps_it() {
    let decoded = decoded_ogg_44k();
    assert_eq!(
        align(&recording(10_584, &decoded), &tolerance()),
        Ok(10_584)
    );
    let mut faded = decoded.clone();
    fade_first_pass(&mut faded);
    assert_eq!(
        align(&recording(10_584, &faded), &tolerance()),
        Err(
            "missing marker: its best match has correlation 0.948 on the left and 0.951 on \
             the right, under 0.95"
                .to_owned()
        )
    );
    let mut led = vec![0; 441 * 2];
    led.extend_from_slice(&decoded);
    fade_first_pass(&mut led);
    assert_eq!(align(&recording(10_143, &led), &tolerance()), Ok(10_584));
}

// -- the matrix --

const PINS: (&str, &str, &str) = ("rev", "corpus", "scenarios");

fn pins() -> Pins {
    Pins {
        revision: PINS.0.to_owned(),
        corpus: PINS.1.to_owned(),
        scenarios: PINS.2.to_owned(),
    }
}

fn meta(revision: &str, corpus: &str, scenarios: &str) -> Meta {
    Meta {
        revision: revision.to_owned(),
        backend: "quad-snd".to_owned(),
        corpus_sha256: corpus.to_owned(),
        scenarios_sha256: scenarios.to_owned(),
        environment: Value::Null,
    }
}

#[test]
fn stale_evidence_is_refused() {
    assert_eq!(stale(&meta(PINS.0, PINS.1, PINS.2), &pins()), Ok(()));
    for old in [
        meta("older", PINS.1, PINS.2),
        meta(PINS.0, "older", PINS.2),
        meta(PINS.0, PINS.1, "older"),
    ] {
        let why = stale(&old, &pins()).err().unwrap_or_default();
        assert!(why.contains("stale"), "{why}");
    }
}

#[test]
fn a_malformed_log_line_is_an_error() {
    assert!(parse_log("{\"event\":\"done\"}\n").is_ok_and(|log| log.done));
    assert!(parse_log("{\"event\":\"do").is_err());
}

fn matrix(cells: &[Value]) -> String {
    json!({"schema": SCHEMA, "cells": cells}).to_string()
}

#[test]
fn every_mandatory_cell_but_a_passed_one_fails_the_gate() {
    for status in ["failed", "inconclusive", "unsupported"] {
        let one = matrix(&[cell("p", "c", true, status, "why")]);
        assert_eq!(failures(&one).len(), 1, "{status}");
    }
    assert_eq!(
        failures(&matrix(&[cell("p", "c", true, "passed", "")])).len(),
        0
    );
    assert_eq!(
        failures(&matrix(&[cell("p", "c", false, "unsupported", "")])).len(),
        0
    );
}

#[test]
fn a_broken_matrix_fails_the_gate() {
    assert_ne!(failures("not json").len(), 0);
    assert_ne!(failures(&matrix(&[])).len(), 0);
    assert_ne!(
        failures(&json!({"schema": SCHEMA + 1, "cells": []}).to_string()).len(),
        0
    );
    assert_ne!(failures(&json!({"schema": SCHEMA}).to_string()).len(), 0);
}

#[test]
fn a_port_needs_real_evidence() {
    let blocked = matrix(&[cell("windows", "capture", false, "unsupported", "3031")]);
    assert!(port_ready(&blocked, "windows").is_err());
    assert!(port_ready(&blocked, "macos").is_err());
    let good = matrix(&[
        cell("windows", "capture", true, "passed", ""),
        cell("windows", "scenario:onset", true, "passed", ""),
    ]);
    assert_eq!(port_ready(&good, "windows"), Ok(()));
    let only_capture = matrix(&[cell("windows", "capture", true, "passed", "")]);
    assert!(port_ready(&only_capture, "windows").is_err());
    let bad = matrix(&[
        cell("windows", "scenario:onset", true, "passed", ""),
        cell("windows", "scenario:loop", true, "failed", ""),
    ]);
    assert!(port_ready(&bad, "windows").is_err());
    assert!(port_ready("not json", "windows").is_err());
}

// -- the performance verdict --

const LIMIT: Limit = Limit {
    max_ratio: 1.2,
    max_spread: 0.1,
    slows: true,
};

#[test]
fn equal_work_passes_a_slowdown_fails_and_noise_is_inconclusive() {
    let before = [10.0; 9];
    let same = ratios(&before, &[10.0; 9]);
    assert_eq!(same.median, 1.0);
    assert_eq!(judge(&same, LIMIT), "passed");
    assert_eq!(judge(&ratios(&before, &[15.0; 9]), LIMIT), "failed");
    let noisy = [5.0, 15.0, 5.0, 15.0, 5.0, 15.0, 5.0, 15.0, 10.0];
    assert_eq!(judge(&ratios(&before, &noisy), LIMIT), "inconclusive");
}

#[test]
fn a_repeat_ignores_where_a_sound_ends_by_itself() {
    // The same sound starting a little later ends a little later too.
    let pass = signal("fmt_44k_s.wav");
    let early = recording(10, &pass);
    let mut late = pass.clone();
    late.splice(frame_index(800)..frame_index(800), vec![0; frame_index(20)]);
    let late = recording(10, &late);
    let end = 1300 + 20;
    let edges = [800, 1300];
    let apart = repeat_difference(&early, &late, &edges, end, &tolerance());
    assert!(apart.clone().is_ok_and(|db| db < 1.0), "{apart:?}");
    let apart = repeat_difference(&early, &late, &[800], end, &tolerance());
    assert!(apart.clone().is_ok_and(|db| db > 10.0), "{apart:?}");
}

/// The index of `ms` in interleaved samples at the corpus's main rate.
fn frame_index(ms: usize) -> usize {
    ms * RATE as usize / 1000 * 2
}

#[test]
fn a_boundary_is_only_left_out_of_the_repeat_and_checks_nothing() {
    let good = recording(10, &signal("fmt_44k_s.wav"));
    assert_eq!(problems(&good, &[Expect::Boundary { at: 700 }]).len(), 0);
    let broken = inject(&good, Fault::Drop(600, 900), &tolerance());
    assert_ne!(
        problems(&broken, &tone_file()).len(),
        0,
        "a check still sees it"
    );
}

#[test]
fn the_loops_repeat_leaves_out_quad_snds_gap_at_a_join() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let plan: Plan =
        read_ron(&root.join(TOOL).join("scenarios.ron")).unwrap_or_else(|e| panic!("{e}"));
    let mut scenario = plan
        .scenarios
        .into_iter()
        .find(|s| s.name == "loop")
        .unwrap_or_else(|| panic!("no loop"));
    let passes = signal("loop.wav").repeat(3);
    let whole = recording(10, &passes);
    // Ticket 2048's evidence: one Windows run had 441 frames of zeros at the second join.
    let mut gapped = passes;
    let join = frame_index(1000);
    gapped[join..join + 441 * 2].fill(0);
    let runs = [whole, recording(10, &gapped)];
    let status = |scenario: &Scenario| {
        repeat_cell("windows", scenario, &runs, &tolerance())["status"].clone()
    };
    assert_eq!(status(&scenario), "passed");
    scenario
        .expect
        .retain(|e| !matches!(e, Expect::Boundary { .. }));
    assert_eq!(
        status(&scenario),
        "failed",
        "the gap is what the boundaries leave out"
    );
}

/// A measure that reads the injected doubling as less than `MIN_SLOWDOWN` fails its
/// `slowdown:` cell, even above its limit: one ended at a frame did (ticket 2068).
#[test]
fn a_slowdown_must_show_as_most_of_the_doubling() {
    let mut budget = new_backend_budget();
    let limit = Limit {
        max_ratio: 1.25,
        max_spread: 0.52,
        slows: true,
    };
    let metrics = BTreeMap::from([("file_io_ms".to_owned(), limit)]);
    budget.performance.insert("web".to_owned(), metrics);
    let status = |name: &str, burned: f64| {
        let dir = empty_folder(name);
        let mut text = String::new();
        for pair in 0..9 {
            for (side, ms) in [("a", 40.0), ("b", 40.0), ("burn", burned)] {
                let metrics = json!({"underruns": 0.0, "file_io_ms": ms});
                let row = json!({"side": side, "pair": pair, "metrics": metrics});
                text.push_str(&row.to_string());
                text.push('\n');
            }
        }
        fs::write(dir.join("perf.jsonl"), text).unwrap_or_else(|e| panic!("{e}"));
        let cells = performance_cells("web", &dir, &budget);
        assert_eq!(status_of(&cells, "perf:file_io_ms"), "passed");
        status_of(&cells, "slowdown:file_io_ms").to_owned()
    };
    // Two reads of 26 ms doubled, against pairs of 40: above the limit, yet a third
    // of the doubling lost.
    assert_eq!(status("burn-coarse", 52.0), "failed");
    assert_eq!(status("burn-at-the-floor", 60.0), "passed");
    assert_eq!(status("burn-doubled", 80.0), "passed");
}

/// Job 2 of calibration run 49724715213, quad-snd's Ogg decodes on macOS (ticket
/// 4044): the slowed runs did their own decodes faster, as their sounds' frees fell
/// in the spin before them, and the cell says so beside its failure. Its samples to
/// the millisecond: the run read 1.414.
#[test]
fn a_slowdown_cell_says_how_fast_the_slowed_runs_own_work_was() {
    let a = [
        343.0, 310.0, 243.0, 362.0, 292.0, 438.0, 377.0, 353.0, 251.0,
    ];
    let b = [
        330.0, 372.0, 250.0, 336.0, 309.0, 281.0, 303.0, 309.0, 297.0,
    ];
    let burn = [
        422.0, 683.0, 616.0, 440.0, 457.0, 444.0, 481.0, 500.0, 439.0,
    ];
    let mut budget = new_backend_budget();
    let limit = Limit {
        max_ratio: 1.29,
        max_spread: 0.70,
        slows: true,
    };
    let metrics = BTreeMap::from([("decode_ogg_ms".to_owned(), limit)]);
    budget.performance.insert("macos".to_owned(), metrics);
    let dir = empty_folder("burn-own-work");
    let mut text = String::new();
    for pair in 0..9 {
        for (side, ms) in [("a", a[pair]), ("b", b[pair]), ("burn", burn[pair])] {
            let metrics = json!({"underruns": 0.0, "decode_ogg_ms": ms});
            let row = json!({"side": side, "pair": pair, "metrics": metrics});
            text.push_str(&row.to_string());
            text.push('\n');
        }
    }
    fs::write(dir.join("perf.jsonl"), text).unwrap_or_else(|e| panic!("{e}"));
    let cells = performance_cells("macos", &dir, &budget);
    let slowdown = cells
        .iter()
        .find(|c| c["check"] == "slowdown:decode_ogg_ms")
        .unwrap_or_else(|| panic!("no slowdown cell in {cells:?}"));
    assert_eq!(slowdown["status"], "failed");
    let detail = slowdown["detail"].as_str().unwrap_or_default();
    assert!(
        detail.contains("median ratio 1.416, spread 0.519")
            && detail.contains("the slowed runs' own work 0.737 of the others'"),
        "{detail}"
    );
}

/// The gate's `INJECTED` is the doubling `capture.py`'s `BURN` asks the probe for.
#[test]
fn the_gates_doubling_is_the_captures_burn() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let capture =
        fs::read_to_string(root.join(TOOL).join("capture.py")).unwrap_or_else(|e| panic!("{e}"));
    let burn: f64 = capture
        .lines()
        .find_map(|line| line.strip_prefix("BURN = "))
        .and_then(|value| value.trim().parse().ok())
        .unwrap_or_else(|| panic!("no `BURN = <percent>` line in capture.py"));
    assert!(
        (1.0 + burn / 100.0 - INJECTED).abs() < f64::EPSILON,
        "capture.py burns {burn} percent, the gate reads a factor of {INJECTED}"
    );
}

#[test]
fn too_few_pairs_is_inconclusive() {
    let few = ratios(&[10.0; 8], &[10.0; 8]);
    assert_eq!(few.pairs, 8);
    assert_eq!(judge(&few, LIMIT), "inconclusive");
}

#[test]
fn a_gate_without_budget_or_samples_fails_closed() {
    let budget = Budget {
        version: 1,
        raises: Vec::new(),
        correctness: tolerance(),
        performance: BTreeMap::new(),
        decoders: BTreeMap::new(),
        mixer: BTreeMap::new(),
        mixer_memory: ron::from_str("(max_held_frames: 1)").unwrap_or_else(|e| panic!("{e}")),
        old_new: BTreeMap::new(),
        own: BTreeMap::new(),
        device_loss_ms: BTreeMap::new(),
        device_move_ms: BTreeMap::new(),
        pulse_latency_ms: BTreeMap::new(),
        platforms: BTreeMap::new(),
    };
    let dir = std::env::temp_dir();
    let cells = performance_cells("no-such-platform", &dir, &budget);
    assert_eq!(cells[0]["status"], "failed");
}

#[test]
fn the_files_in_the_repository_parse() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let tool = root.join(TOOL);
    let budget: Result<Budget, _> = read_ron(&tool.join("budget.ron"));
    let plan: Result<Plan, _> = read_ron(&tool.join("scenarios.ron"));
    let manifest: Result<Manifest, _> = read_ron(&tool.join("corpus.ron"));
    assert!(budget.is_ok(), "{:?}", budget.err());
    assert!(manifest.is_ok(), "{:?}", manifest.err());
    let plan = plan.unwrap_or_else(|e| panic!("{e}"));
    for (_, scenario, _) in FAULTS {
        assert!(
            plan.scenarios.iter().any(|s| s.name == scenario),
            "{scenario}"
        );
    }
}

#[test]
fn the_corpus_is_what_its_manifest_pins() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let manifest: Manifest =
        read_ron(&root.join(TOOL).join("corpus.ron")).unwrap_or_else(|e| panic!("{e}"));
    for (name, signal) in sources() {
        assert_eq!(
            manifest.wav.get(name),
            Some(&sha256(&corpus::wav(&signal))),
            "{name}"
        );
    }
}

/// ADR-0068's fence: going back stays possible. 3084 took out the default's
/// check when it made the new backend the default (ADR-0203); 3079 takes out
/// the rest.
#[test]
fn quad_snd_stays_selectable() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let table = |path: &str| -> toml::Table {
        let text = fs::read_to_string(root.join(path)).unwrap_or_else(|e| panic!("{path}: {e}"));
        toml::from_str(&text).unwrap_or_else(|e| panic!("{path}: {e}"))
    };
    let app = table("crates/app/Cargo.toml");
    let quad_snd = app["dependencies"].get("quad-snd");
    assert!(
        quad_snd.is_some_and(|dep| dep.get("optional").is_none()),
        "only 3079 removes quad-snd; an optional one comes back with no feature (ADR-0203)"
    );
    let has = |list: Option<&toml::Value>, name: &str| {
        list.and_then(toml::Value::as_array)
            .is_some_and(|items| items.iter().any(|item| item.as_str() == Some(name)))
    };
    let workspace = table("Cargo.toml");
    let macroquad = &workspace["workspace"]["dependencies"]["macroquad"];
    assert!(
        has(macroquad.get("features"), "audio"),
        "only 3079 removes macroquad's audio (ADR-0068)"
    );
}

/// 3084's default reaches a game by either door: `shuyi-app`'s own default
/// features, and `shuyi`'s `in-house-sound`, on by default, which turns that
/// one on; and the example games, which pick their kits, name it (ADR-0203).
#[test]
fn the_in_house_sound_is_the_default_by_either_door() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let feature = |path: &str, name: &str| -> Vec<String> {
        let text = fs::read_to_string(root.join(path)).unwrap_or_else(|e| panic!("{path}: {e}"));
        let table: toml::Table = toml::from_str(&text).unwrap_or_else(|e| panic!("{path}: {e}"));
        table["features"]
            .get(name)
            .and_then(toml::Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|item| item.as_str().map(str::to_owned))
            .collect()
    };
    let has = |list: &[String], item: &str| list.iter().any(|one| one == item);
    assert!(has(
        &feature("crates/app/Cargo.toml", "default"),
        "in-house-sound"
    ));
    let shuyi = "crates/shuyi/Cargo.toml";
    assert!(has(&feature(shuyi, "default"), "in-house-sound"));
    let own = feature(shuyi, "in-house-sound");
    assert!(has(&own, "shuyi-app?/in-house-sound"), "{own:?}");
    for game in ["hello-grid", "snake", "trails"] {
        let window = feature(&format!("examples/{game}/Cargo.toml"), "window");
        assert!(has(&window, "shuyi/in-house-sound"), "{game}: {window:?}");
    }
    // docs.rs builds the API check's list alone in both, as the default's backend
    // doesn't build outside this workspace.
    for path in ["crates/app/Cargo.toml", "crates/shuyi/Cargo.toml"] {
        let text = fs::read_to_string(root.join(path)).unwrap_or_else(|e| panic!("{path}: {e}"));
        let table = crate::docs_rs::table(&text)
            .unwrap_or_else(|e| panic!("{path}: {e}"))
            .unwrap_or_else(|| panic!("{path}: no docs.rs table"));
        assert!(table.no_default_features, "{path}");
    }
}

// -- the decoder stage --

fn decoder_cell_status<'a>(cells: &'a [Value], check: &str) -> &'a str {
    let found = cells.iter().find(|cell| cell["check"] == check);
    found
        .and_then(|cell| cell["status"].as_str())
        .unwrap_or("absent")
}

/// A folder with the corpus's files and no oracle.
fn corpus_only(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("xtask-decoders-{name}-{}", std::process::id()));
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let errors = write_corpus(
        &root,
        &CorpusOptions {
            out: dir.clone(),
            oracle: false,
        },
    );
    assert_eq!(errors, Vec::<String>::new());
    dir
}

#[test]
fn the_adapters_pass_on_every_wav_and_refuse_every_malformed_file() {
    let dir = corpus_only("wavs");
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let cells = decoder_cells(&root, &dir, &tolerance()).unwrap_or_else(|e| panic!("{e}"));
    let _ = fs::remove_dir_all(&dir);
    let wavs = sources().len();
    let passed = |prefix: &str| {
        cells
            .iter()
            .filter(|c| c["status"] == "passed")
            .filter(|c| c["check"].as_str().is_some_and(|n| n.starts_with(prefix)))
            .count()
    };
    assert_eq!(passed("decoder:"), wavs, "every WAV, and no Ogg file yet");
    let refusals = corpus::malformed_wavs().len() + 7;
    assert_eq!(passed("decoder-refuses:"), refusals);
    // No oracle is a failure, never a skip.
    assert_eq!(decoder_cell_status(&cells, "decoder:long.ogg"), "failed");
}

/// The oracle is CI's, as `oggdec` isn't everywhere: this holds what needs none.
#[test]
fn an_ogg_file_decodes_near_its_source_and_its_oracle_is_held_to_the_sample() {
    let dir = corpus_only("oggs");
    let bytes = fs::read(dir.join("corpus/fmt_44k_s.ogg")).unwrap_or_else(|e| panic!("{e}"));
    let limits = shuyi_sound::Limits::default();
    let mut source =
        shuyi_sound::vorbis::VorbisSource::new(&bytes, &limits).unwrap_or_else(|e| panic!("{e}"));
    let pcm = shuyi_sound::read_all(&mut source, &limits).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(pcm.samples().len(), signal("fmt_44k_s.wav").len());
    assert!(snr_db(&signal("fmt_44k_s.wav"), pcm.samples()) > 15.0);

    // A oracle of what the decoder gives passes; one sample off by more fails.
    let oracle = dir.join("oracle");
    let write = |samples: &[i16]| {
        let raw: Vec<u8> = samples.iter().flat_map(|s| s.to_le_bytes()).collect();
        fs::write(oracle.join("fmt_44k_s.ogg.pcm"), raw).unwrap_or_else(|e| panic!("{e}"));
    };
    let names = ["fmt_44k_s.ogg".to_owned()];
    let names: Vec<&String> = names.iter().collect();
    let status = || {
        let cells = decoders::correctness_cells(&dir, &names, &tolerance());
        decoder_cell_status(&cells, "decoder:fmt_44k_s.ogg").to_owned()
    };
    write(pcm.samples());
    assert_eq!(status(), "passed");
    let mut off = pcm.samples().to_vec();
    off[1000] = off[1000].wrapping_add(100);
    write(&off);
    assert_eq!(status(), "failed");
    write(&pcm.samples()[2..]);
    assert_eq!(status(), "failed");
    let _ = fs::remove_dir_all(&dir);
}

/// `rows` of old, new and slowed times over a sound of 10 seconds.
fn decode_rows(pairs: usize, old: f64, new: f64, burn: f64) -> Vec<Value> {
    (0..pairs)
        .map(|pair| {
            json!({"file": "ogg", "pair": pair, "old": old, "new": new, "burn": burn, "audio_ms": 10_000})
        })
        .collect()
}

fn decoder_limits(text: &str) -> BTreeMap<String, decoders::DecoderLimit> {
    ron::from_str(text).unwrap_or_else(|e| panic!("{e}"))
}

#[test]
fn decoder_speed_is_judged_against_the_old_path_and_the_sounds_length() {
    let limits = decoder_limits(
        r#"{"ogg": (ratio: Some((max_ratio: 1.05, max_spread: 0.1, slows: true)), max_share: 0.1)}"#,
    );
    let verdicts = |old, new, burn, pairs| {
        let cells = decoders::speed_cells("p", &decode_rows(pairs, old, new, burn), &limits, true);
        [
            "decoder-speed:ogg",
            "decoder-slowdown:ogg",
            "decoder-share:ogg",
        ]
        .map(|check| decoder_cell_status(&cells, check).to_owned())
    };
    assert_eq!(
        verdicts(100.0, 100.0, 200.0, 9),
        ["passed", "passed", "passed"]
    );
    assert_eq!(verdicts(100.0, 200.0, 400.0, 9)[0], "failed", "a slowdown");
    assert_eq!(verdicts(100.0, 100.0, 100.0, 9)[1], "failed", "not caught");
    assert_eq!(
        verdicts(9000.0, 2000.0, 4000.0, 9)[2],
        "failed",
        "too slow to play"
    );
    assert_eq!(verdicts(100.0, 100.0, 200.0, 8)[0], "inconclusive");
    let none = decoders::speed_cells("p", &[], &limits, true);
    assert_eq!(decoder_cell_status(&none, "decoder-speed:ogg"), "failed");
}

#[test]
fn where_old_and_new_are_not_the_same_work_only_the_share_is_a_verdict() {
    let limits = decoder_limits(r#"{"ogg": (ratio: None, max_share: 0.1)}"#);
    let cells = decoders::speed_cells("p", &decode_rows(9, 10.0, 500.0, 900.0), &limits, true);
    assert_eq!(
        decoder_cell_status(&cells, "decoder-speed:ogg"),
        "unsupported"
    );
    assert_eq!(cells[0]["mandatory"], json!(false));
    assert_eq!(
        decoder_cell_status(&cells, "decoder-slowdown:ogg"),
        "absent"
    );
    assert_eq!(decoder_cell_status(&cells, "decoder-share:ogg"), "passed");
}

#[test]
fn a_platform_without_decoder_evidence_fails_closed() {
    let dir = std::env::temp_dir();
    let budget = Budget {
        version: 1,
        raises: Vec::new(),
        correctness: tolerance(),
        performance: BTreeMap::new(),
        decoders: BTreeMap::new(),
        mixer: BTreeMap::new(),
        mixer_memory: ron::from_str("(max_held_frames: 1)").unwrap_or_else(|e| panic!("{e}")),
        old_new: BTreeMap::new(),
        own: BTreeMap::new(),
        device_loss_ms: BTreeMap::new(),
        device_move_ms: BTreeMap::new(),
        pulse_latency_ms: BTreeMap::new(),
        platforms: BTreeMap::new(),
    };
    let cells = decoder_speed_cells("linux-native", &dir, &budget);
    assert_eq!(cells[0]["status"], "failed");
    assert_eq!(cells[0]["detail"], "no budget");
}

/// A budget holding a new backend's `cpu_ms` to at most 1.5 times the old one's.
fn new_backend_budget() -> Budget {
    let limit = Limit {
        max_ratio: 1.5,
        max_spread: 0.2,
        slows: false,
    };
    let metrics = BTreeMap::from([("cpu_ms".to_owned(), limit)]);
    Budget {
        version: 1,
        raises: Vec::new(),
        correctness: tolerance(),
        performance: BTreeMap::new(),
        decoders: BTreeMap::new(),
        mixer: BTreeMap::new(),
        mixer_memory: ron::from_str("(max_held_frames: 1)").unwrap_or_else(|e| panic!("{e}")),
        old_new: BTreeMap::from([("new".to_owned(), metrics)]),
        own: BTreeMap::from([("new".to_owned(), own_limits())]),
        device_loss_ms: BTreeMap::from([("new".to_owned(), 1000.0)]),
        device_move_ms: BTreeMap::from([("new".to_owned(), 1000.0)]),
        pulse_latency_ms: BTreeMap::from([("new".to_owned(), vec![20, 30])]),
        platforms: BTreeMap::from([("new".to_owned(), Contract::NewBackend)]),
    }
}

/// `rows`, a line each, as `capture.py` writes its files.
fn jsonl(rows: &[Value]) -> String {
    rows.iter().fold(String::new(), |mut text, row| {
        text.push_str(&row.to_string());
        text.push('\n');
        text
    })
}

/// A new backend's own limits: its CPU at most 1.5 times the reference's, its memory
/// at most 20,000 KiB, each with a spread of 0.2 at most (ticket 3942).
fn own_limits() -> BTreeMap<String, Own> {
    BTreeMap::from([
        (
            "cpu_ms".to_owned(),
            Own::Ratio {
                max_ratio: 1.5,
                max_spread: 0.2,
            },
        ),
        (
            "peak_kib".to_owned(),
            Own::Absolute {
                max: 20_000.0,
                max_spread: 0.2,
            },
        ),
    ])
}

/// What an in-house row's timings hold: each side's CPU and memory, the reference's
/// CPU, the most a run's numbers move from the middle as a share of it, and whether
/// the reference runs are there.
#[derive(Clone, Copy)]
struct OwnRuns {
    cpu: f64,
    reference: Option<f64>,
    kib: f64,
    jitter: f64,
}

impl Default for OwnRuns {
    fn default() -> Self {
        Self {
            cpu: 70.0,
            reference: Some(60.0),
            kib: 15_000.0,
            jitter: 0.02,
        }
    }
}

/// `perf.jsonl` of an in-house row in a new folder: nine pairs, each a run of side
/// `a`, one of the reference and one of side `b`, as `capture.py` writes them, with
/// no gap and no stall; the sides' runs alternate above and below the middle by
/// `jitter`, the reference's stay at it, and the slowed runs come after.
fn own_rows(name: &str, runs: OwnRuns) -> PathBuf {
    let dir = empty_folder(name);
    let mut text = String::new();
    let mut line = |row: Value| {
        text.push_str(&row.to_string());
        text.push('\n');
    };
    for pair in 0..9u32 {
        let moved = if pair % 2 == 0 {
            1.0 + runs.jitter
        } else {
            1.0 - runs.jitter
        };
        let timed = |side: &str| {
            json!({"side": side, "pair": pair, "metrics": {
                "cpu_ms": runs.cpu * moved, "peak_kib": runs.kib * moved,
                "underruns": 0.0, "stalled_frames": 0.0,
            }})
        };
        line(timed("a"));
        if let Some(cpu) = runs.reference {
            line(json!({"side": "reference", "pair": pair, "metrics": {"cpu_ms": cpu}}));
        }
        line(timed("b"));
    }
    for pair in 0..9u32 {
        line(json!({"side": "burn", "pair": pair, "metrics": {"cpu_ms": runs.cpu * 30.0}}));
    }
    fs::write(dir.join("perf.jsonl"), text).unwrap_or_else(|e| panic!("{e}"));
    dir
}

/// An in-house row's speed is held by limits of its own (ticket 3942): its CPU over
/// the same job's reference, which a slower runner moves too, and its memory in KiB.
#[test]
fn a_new_backend_is_held_to_limits_of_its_own() {
    let budget = new_backend_budget();
    let verdicts = |name: &str, runs: OwnRuns| {
        let cells = own_cells("new", &own_rows(name, runs), &budget);
        [
            status_of(&cells, "own:cpu_ms").to_owned(),
            status_of(&cells, "own:peak_kib").to_owned(),
        ]
    };
    let good = OwnRuns::default();
    assert_eq!(verdicts("own-good", good), ["passed", "passed"]);
    let slower_runner = OwnRuns {
        cpu: 140.0,
        reference: Some(120.0),
        ..good
    };
    assert_eq!(
        verdicts("own-runner", slower_runner)[0],
        "passed",
        "a slower runner slows the reference too"
    );
    let slower_backend = OwnRuns { cpu: 140.0, ..good };
    assert_eq!(verdicts("own-slower", slower_backend)[0], "failed");
    let no_reference = OwnRuns {
        reference: None,
        ..good
    };
    assert_eq!(verdicts("own-alone", no_reference)[0], "failed");
    let bigger = OwnRuns {
        kib: 30_000.0,
        ..good
    };
    assert_eq!(verdicts("own-bigger", bigger)[1], "failed");
    let noisy = OwnRuns {
        jitter: 0.3,
        ..good
    };
    assert_eq!(
        verdicts("own-noisy", noisy),
        ["inconclusive", "inconclusive"],
        "a spread of about 0.46 says nothing under a limit of 0.2"
    );
}

/// What an `own` cell's detail says of a ratio: its median against the reference's,
/// and the medians it came from.
#[test]
fn an_own_ratio_says_its_median_and_what_it_divided() {
    let cells = own_cells(
        "new",
        &own_rows("own-detail", OwnRuns::default()),
        &new_backend_budget(),
    );
    let detail = cells
        .iter()
        .find(|cell| cell["check"] == "own:cpu_ms")
        .and_then(|cell| cell["detail"].as_str())
        .unwrap_or_default();
    assert!(
        detail.starts_with(
            "median 1.190 of the reference's, spread 0.039, 18 runs; 71.40 against 60.00"
        ),
        "{detail}"
    );
}

/// A limit of the wrong kind is a broken budget, and fails: the CPU moves with the
/// runner and is held over the reference, memory and latency in their own unit.
#[test]
fn an_own_limit_of_the_wrong_kind_fails() {
    let mut budget = new_backend_budget();
    budget.own.insert(
        "new".to_owned(),
        BTreeMap::from([
            (
                "cpu_ms".to_owned(),
                Own::Absolute {
                    max: 1000.0,
                    max_spread: 1.0,
                },
            ),
            (
                "peak_kib".to_owned(),
                Own::Ratio {
                    max_ratio: 10.0,
                    max_spread: 1.0,
                },
            ),
        ]),
    );
    let cells = own_cells("new", &own_rows("own-kind", OwnRuns::default()), &budget);
    assert_eq!(status_of(&cells, "own:cpu_ms"), "failed");
    assert_eq!(status_of(&cells, "own:peak_kib"), "failed");
}

/// The budget's `own` reads either kind of limit, and every in-house row has one,
/// its CPU over the reference (ticket 3942).
#[test]
fn every_new_backend_has_its_own_limits() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let budget: Budget =
        read_ron(&root.join(TOOL).join("budget.ron")).unwrap_or_else(|e| panic!("{e}"));
    let parsed: BTreeMap<String, Own> = ron::from_str(
        "{\"a\": (max: 1.0, max_spread: 0.1), \"b\": (max_ratio: 2.0, max_spread: 0.2)}",
    )
    .unwrap_or_else(|e| panic!("{e}"));
    assert!(matches!(parsed["a"], Own::Absolute { .. }), "{parsed:?}");
    assert!(matches!(parsed["b"], Own::Ratio { .. }), "{parsed:?}");
    for (platform, contract) in &budget.platforms {
        if !matches!(contract, Contract::NewBackend) {
            continue;
        }
        let own = budget
            .own
            .get(platform)
            .unwrap_or_else(|| panic!("{platform} has no `own` row"));
        assert!(
            matches!(own.get(OWN_RATIO), Some(Own::Ratio { .. })),
            "{platform}: {own:?}"
        );
        for metric in ["peak_kib", "latency_ms"] {
            assert!(
                matches!(own.get(metric), Some(Own::Absolute { .. })),
                "{platform} {metric}: {own:?}"
            );
        }
    }
}

/// A new backend with no `own` row fails: its limits are mandatory.
#[test]
fn a_new_backend_without_its_own_limits_fails() {
    let mut budget = new_backend_budget();
    budget.own.clear();
    let runs = own_rows("own-none", OwnRuns::default());
    let cells = speed_cells("new", &runs, &budget);
    assert_eq!(status_of(&cells, "own"), "failed");
    let empty = empty_folder("own-empty");
    let cells = own_cells("new", &empty, &new_backend_budget());
    assert_eq!(status_of(&cells, "own"), "failed", "no samples");
}

/// An `own` cell whose spread is too wide is measured again: the job's list of what
/// didn't pass names it.
#[test]
fn an_inconclusive_own_cell_is_listed_to_measure_again() {
    let noisy = OwnRuns {
        jitter: 0.3,
        ..OwnRuns::default()
    };
    let cells = speed_cells("new", &own_rows("own-again", noisy), &new_backend_budget());
    let listed = failures(&matrix(&cells)).join("\n");
    assert!(listed.contains("new own:cpu_ms: inconclusive"), "{listed}");
    assert!(
        listed.contains("new own:peak_kib: inconclusive"),
        "{listed}"
    );
}

/// A new backend with no old one beside it (ticket 3942): its folder holds only its
/// own recordings, no `old-new.jsonl`, and the budget no old row and no `old_new`. Every
/// cell of its speed passes, `own`'s and the decoders' and mixer's among them, with no
/// ratio to an old one; without its `own` row, or with its CPU doubled against an
/// unchanged reference, the gate fails.
#[test]
fn a_new_backend_alone_is_held_by_its_own_limits() {
    let alone = || {
        let mut budget = new_backend_budget();
        budget.old_new.clear();
        budget.performance.insert("new".to_owned(), BTreeMap::new());
        budget.decoders.insert(
            "new".to_owned(),
            decoder_limits(r#"{"ogg": (ratio: None, max_share: 0.1)}"#),
        );
        budget.mixer.insert(
            "new".to_owned(),
            ron::from_str("(max_share: 0.1, min_slowdown: 1.5)").unwrap_or_else(|e| panic!("{e}")),
        );
        budget
    };
    let folder = |name: &str, runs: OwnRuns| {
        let dir = own_rows(name, runs);
        let decodes = jsonl(&decode_rows(9, 0.0, 100.0, 200.0));
        fs::write(dir.join("decoders.jsonl"), decodes).unwrap_or_else(|e| panic!("{e}"));
        let mixes: Vec<Value> = (0..9)
            .map(|pair| json!({"pair": pair, "render": 100.0, "burn": 200.0, "audio_ms": 10_000}))
            .collect();
        fs::write(dir.join("mixer.jsonl"), jsonl(&mixes)).unwrap_or_else(|e| panic!("{e}"));
        dir
    };
    let judged = |dir: &Path, budget: &Budget| {
        let mut cells = performance_cells("new", dir, budget);
        cells.extend(speed_cells("new", dir, budget));
        cells.extend(device_loss_cell("new", dir, budget));
        cells
    };
    let mut budget = alone();
    budget.device_loss_ms.clear();
    let dir = folder("alone", OwnRuns::default());
    let cells = judged(&dir, &budget);
    assert!(failures(&matrix(&cells)).is_empty(), "{cells:#?}");
    let checks: Vec<&str> = cells
        .iter()
        .filter_map(|cell| cell["check"].as_str())
        .collect();
    for check in [
        "perf:underruns",
        "own:cpu_ms",
        "own:peak_kib",
        "decoder-share:ogg",
        "mixer-share",
        "mixer-slowdown",
    ] {
        assert!(checks.contains(&check), "{check}: {checks:?}");
    }
    assert!(
        !checks
            .iter()
            .any(|check| check.starts_with("old-new") || check.starts_with("decoder-speed")),
        "nothing old to divide by: {checks:?}"
    );
    budget.own.clear();
    assert!(
        !failures(&matrix(&judged(&dir, &budget))).is_empty(),
        "no own row"
    );
    let doubled = folder(
        "alone-doubled",
        OwnRuns {
            cpu: 140.0,
            ..OwnRuns::default()
        },
    );
    let mut budget = alone();
    budget.device_loss_ms.clear();
    let cells = judged(&doubled, &budget);
    assert_eq!(status_of(&cells, "own:cpu_ms"), "failed");
}

/// The decoders and the mixer are measured on the old backend's row while it is
/// recorded (ticket 3942): the in-house row then gets none of their cells, and the
/// old row's ratio fails without the old side's samples. Once it has no old backend,
/// the in-house row judges their shares from its own folder, and a missing file fails.
#[test]
fn the_decoders_and_mixer_are_judged_on_the_old_row_while_there_is_one() {
    let budget = new_backend_budget();
    let runs = own_rows("beside", OwnRuns::default());
    let checks: Vec<String> = speed_cells("new", &runs, &budget)
        .iter()
        .filter_map(|cell| cell["check"].as_str().map(str::to_owned))
        .collect();
    assert!(
        !checks
            .iter()
            .any(|check| check.starts_with("decoder") || check.starts_with("mixer")),
        "{checks:?}"
    );
    let limits = decoder_limits(
        r#"{"ogg": (ratio: Some((max_ratio: 1.05, max_spread: 0.1, slows: true)), max_share: 0.1)}"#,
    );
    let no_old: Vec<Value> = decode_rows(9, 100.0, 100.0, 200.0)
        .into_iter()
        .map(|mut row| {
            row.as_object_mut().map(|row| row.remove("old"));
            row
        })
        .collect();
    let cells = decoders::speed_cells("p", &no_old, &limits, true);
    assert_eq!(
        decoder_cell_status(&cells, "decoder-speed:ogg"),
        "inconclusive"
    );
    assert!(
        !failures(&matrix(&cells)).is_empty(),
        "the gate doesn't pass it"
    );
    let mut alone = new_backend_budget();
    alone.old_new.clear();
    alone.decoders.insert("new".to_owned(), limits);
    alone.mixer.insert(
        "new".to_owned(),
        ron::from_str("(max_share: 0.1, min_slowdown: 1.5)").unwrap_or_else(|e| panic!("{e}")),
    );
    let cells = speed_cells("new", &runs, &alone);
    assert_eq!(
        status_of(&cells, "decoder-share"),
        "failed",
        "no decoders.jsonl"
    );
    assert_eq!(status_of(&cells, "mixer-share"), "failed", "no mixer.jsonl");
    let only_share = decoders::speed_cells("new", &no_old, &alone.decoders["new"], false);
    assert_eq!(
        decoder_cell_status(&only_share, "decoder-share:ogg"),
        "passed"
    );
    assert_eq!(
        decoder_cell_status(&only_share, "decoder-speed:ogg"),
        "absent"
    );
    assert_eq!(
        decoder_cell_status(&only_share, "decoder-slowdown:ogg"),
        "absent"
    );
}

/// The in-house row's gaps stay judged once `old-new:underruns` goes: `perf:underruns`
/// reads its sides `a` and `b` (ticket 3942).
#[test]
fn a_gap_in_an_in_house_rows_own_runs_fails_it_with_no_old_backend() {
    let mut budget = new_backend_budget();
    budget.old_new.clear();
    budget.performance.insert("new".to_owned(), BTreeMap::new());
    let clear = own_rows("gapless", OwnRuns::default());
    assert_eq!(
        status_of(&performance_cells("new", &clear, &budget), "perf:underruns"),
        "passed"
    );
    for (name, side, metric) in [
        ("gap-a", "a", "underruns"),
        ("stall-b", "b", "stalled_frames"),
    ] {
        let dir = own_rows(name, OwnRuns::default());
        let path = dir.join("perf.jsonl");
        let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{e}"));
        let mut lines: Vec<Value> = text
            .lines()
            .map(|line| serde_json::from_str(line).unwrap_or_else(|e| panic!("{e}")))
            .collect();
        if let Some(row) = lines
            .iter_mut()
            .find(|row| row["side"] == side && row["pair"] == 4)
        {
            row["metrics"][metric] = json!(1.0);
        }
        fs::write(&path, jsonl(&lines)).unwrap_or_else(|e| panic!("{e}"));
        let cells = performance_cells("new", &dir, &budget);
        assert_eq!(status_of(&cells, "perf:underruns"), "failed", "{name}");
    }
}

/// A new folder for a test called `name`.
fn empty_folder(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("xtask-old-new-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("{e}"));
    dir
}

/// `old-new.jsonl` in a new folder: nine pairs, with these numbers.
fn old_new_rows(name: &str, old: f64, new: f64, gaps: f64) -> PathBuf {
    let dir = empty_folder(name);
    let mut text = String::new();
    for pair in 0..9 {
        for (side, cpu, underruns) in [("old", old, 0.0), ("new", new, gaps)] {
            let row = json!({"side": side, "pair": pair, "metrics": {"cpu_ms": cpu, "underruns": underruns}});
            text.push_str(&row.to_string());
            text.push('\n');
        }
    }
    fs::write(dir.join("old-new.jsonl"), text).unwrap_or_else(|e| panic!("{e}"));
    dir
}

fn status_of<'a>(cells: &'a [Value], check: &str) -> &'a str {
    cells
        .iter()
        .find(|cell| cell["check"] == check)
        .and_then(|cell| cell["status"].as_str())
        .unwrap_or("missing")
}

/// The output's own count says whose a gap is, and changes no verdict.
#[test]
fn a_gap_says_whether_the_outputs_buffer_ran_dry() {
    assert_eq!(
        gaps_detail(0.0, &[], &OutputSaid::default(), None),
        "0 gaps while everything played"
    );
    assert_eq!(
        gaps_detail(1.0, &[], &OutputSaid::default(), None),
        "1 gaps while everything played"
    );
    assert_eq!(
        gaps_detail(1.0, &[0.0, 2.0, 0.0], &OutputSaid::default(), None),
        "1 gaps while everything played; the output's buffer ran dry 2 times"
    );
    assert_eq!(
        gaps_detail(1.0, &[0.0, 0.0], &OutputSaid::default(), None),
        "1 gaps while everything played; the output's buffer never ran dry, so not the output's"
    );
    assert_eq!(
        gaps_detail(0.0, &[0.0, 0.0], &OutputSaid::default(), None),
        "0 gaps while everything played; the output's buffer ran dry 0 times"
    );
}

/// The feeder's count says whether a gap, or a stall that made none, is the
/// feeder's; with neither count up, a gap is neither's (ticket 3320).
#[test]
fn a_gap_or_a_stall_says_whether_the_feeder_fell_behind() {
    let stalls = |pairs: &[(&str, f64)]| -> BTreeMap<String, f64> {
        pairs
            .iter()
            .map(|(track, frames)| ((*track).to_owned(), *frames))
            .collect()
    };
    let behind = stalls(&[("music_a.ogg", 0.0), ("music_b.ogg", 512.0)]);
    assert_eq!(
        gaps_detail(1.0, &[0.0, 0.0], &OutputSaid::default(), Some(&behind)),
        "1 gaps while everything played; the output's buffer never ran dry; \
         the feeder fell behind: music_b.ogg stalled 512 frames"
    );
    assert_eq!(
        gaps_detail(0.0, &[0.0], &OutputSaid::default(), Some(&behind)),
        "0 gaps while everything played; the output's buffer ran dry 0 times; \
         the feeder fell behind: music_b.ogg stalled 512 frames",
        "a stall with no gap is the feeder's too"
    );
    let kept_up = stalls(&[("music_a.ogg", 0.0)]);
    assert_eq!(
        gaps_detail(1.0, &[0.0, 0.0], &OutputSaid::default(), Some(&kept_up)),
        "1 gaps while everything played; the output's buffer never ran dry; \
         no stream stalled, so neither the output's nor the feeder's: the loopback, or the mix"
    );
    assert_eq!(
        gaps_detail(1.0, &[3.0], &OutputSaid::default(), Some(&kept_up)),
        "1 gaps while everything played; the output's buffer ran dry 3 times; no stream stalled"
    );
}

/// What else the output said is named beside a gap (ticket 3363): a callback silent
/// for the mix's lock makes it the output's, and its overloads and its slowest callback
/// say whether the system ran it late. With no gap they are left out.
#[test]
fn a_gap_names_the_outputs_silent_callbacks_overloads_and_slowest_callback() {
    let kept_up: BTreeMap<String, f64> = [("music_a.ogg".to_owned(), 0.0)].into();
    let late = OutputSaid {
        silent: 0.0,
        xruns: 2.0,
        slowest_ms: Some(0.07),
    };
    assert_eq!(
        gaps_detail(1.0, &[0.0], &late, Some(&kept_up)),
        "1 gaps while everything played; its device ran late 2 times; \
         its slowest callback ran 0.07 ms; the output's buffer never ran dry; \
         no stream stalled, so neither the output's nor the feeder's: the loopback, or the mix"
    );
    let silent = OutputSaid {
        silent: 3.0,
        xruns: 0.0,
        slowest_ms: None,
    };
    assert_eq!(
        gaps_detail(1.0, &[0.0], &silent, Some(&kept_up)),
        "1 gaps while everything played; 3 callbacks were silent for the mix's lock, \
         so the output's; the output's buffer ran dry 0 times; no stream stalled"
    );
    assert_eq!(
        gaps_detail(0.0, &[0.0], &late, None),
        "0 gaps while everything played; the output's buffer ran dry 0 times"
    );
}

/// A timing's rows give what the output said: summed counts, the slowest callback.
#[test]
fn what_the_output_said_is_read_from_the_rows() {
    let rows = [
        serde_json::json!({"side": "new", "metrics": {"xruns": 1.0, "silent_callbacks": 0.0, "took_most_ms": 0.5}}),
        serde_json::json!({"side": "new", "metrics": {"xruns": 2.0, "silent_callbacks": 1.0, "took_most_ms": 1.25}}),
        serde_json::json!({"side": "new", "metrics": {"underruns": 0.0}}),
    ];
    let said = OutputSaid::of(&rows);
    assert_eq!(
        (said.silent, said.xruns, said.slowest_ms),
        (1.0, 3.0, Some(1.25))
    );
    let none = OutputSaid::of(&rows[2..]);
    assert_eq!((none.silent, none.xruns, none.slowest_ms), (0.0, 0.0, None));
}

/// `perf.jsonl` in a new folder: nine pairs of both sides, with no gap, and the
/// in-house feeder's tracks, `music_b.ogg` stalling `stalled` frames in pair 4.
fn perf_rows(name: &str, stalled: u32) -> PathBuf {
    let dir = empty_folder(name);
    let mut text = String::new();
    for pair in 0..9 {
        for side in ["a", "b"] {
            let frames = if pair == 4 && side == "b" { stalled } else { 0 };
            let row = json!({
                "side": side,
                "pair": pair,
                "metrics": {"underruns": 0.0, "dry_callbacks": 0.0, "stalled_frames": f64::from(frames)},
                "streams": [
                    {"track": "music_a.ogg", "stalled": 0, "lowest": 2816},
                    {"track": "music_b.ogg", "stalled": frames, "lowest": 0},
                ],
            });
            text.push_str(&row.to_string());
            text.push('\n');
        }
    }
    fs::write(dir.join("perf.jsonl"), &text).unwrap_or_else(|e| panic!("{e}"));
    let old_new = text
        .replace(r#""side":"a""#, r#""side":"old""#)
        .replace(r#""side":"b""#, r#""side":"new""#);
    fs::write(dir.join("old-new.jsonl"), old_new).unwrap_or_else(|e| panic!("{e}"));
    dir
}

/// A stalled stream frame fails both `underruns` cells with no gap in the
/// recording, and their detail names the track (ticket 3320).
#[test]
fn a_stalled_stream_fails_the_underruns_cells_and_names_its_track() {
    let mut budget = new_backend_budget();
    budget.performance.insert("new".to_owned(), BTreeMap::new());
    let kept_up = perf_rows("kept-up", 0);
    let perf = performance_cells("new", &kept_up, &budget);
    assert_eq!(status_of(&perf, "perf:underruns"), "passed");
    let old_new = old_new_cells("new", &kept_up, &budget);
    assert_eq!(status_of(&old_new, "old-new:underruns"), "passed");
    let stalled = perf_rows("stalled", 700);
    for (cells, check) in [
        (
            performance_cells("new", &stalled, &budget),
            "perf:underruns",
        ),
        (old_new_cells("new", &stalled, &budget), "old-new:underruns"),
    ] {
        assert_eq!(status_of(&cells, check), "failed", "{check}");
        let detail = cells
            .iter()
            .find(|cell| cell["check"] == check)
            .and_then(|cell| cell["detail"].as_str())
            .unwrap_or_default();
        assert!(
            detail.ends_with("the feeder fell behind: music_b.ogg stalled 700 frames"),
            "{check}: {detail}"
        );
    }
}

/// A scenario's log says which tracks stalled, and a failed scenario's message says
/// so beside what failed; one with no stall adds nothing (ticket 3320).
#[test]
fn a_failed_scenario_says_which_stream_stalled_in_it() {
    let lines = [
        r#"{"event":"output","rebuilds":0,"silent_callbacks":0,"dry_callbacks":0,"raised":true}"#,
        r#"{"event":"streams","raised":true,"tracks":[{"track":"loop.wav","stalled":0,"lowest":2816},{"track":"music_a.ogg","stalled":96,"lowest":0}]}"#,
        r#"{"event":"done"}"#,
    ];
    let log = parse_log(&lines.join("\n")).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(log.stalls, vec![("music_a.ogg".to_owned(), 96)]);
    assert_eq!(
        stalls_note(Path::new("evidence/windows-in-house/run-2"), &log).as_deref(),
        Some("in run-2 the feeder fell behind: music_a.ogg stalled 96 frames")
    );
    let quiet = parse_log(lines[2]).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(stalls_note(Path::new("run-0"), &quiet), None);
}

#[test]
fn a_new_backend_is_held_to_the_old_ones_speed_and_to_no_gaps() {
    let budget = new_backend_budget();
    let good = old_new_rows("good", 10.0, 12.0, 0.0);
    let cells = old_new_cells("new", &good, &budget);
    assert_eq!(status_of(&cells, "old-new:underruns"), "passed");
    assert_eq!(status_of(&cells, "old-new:cpu_ms"), "passed");
    let slow = old_new_rows("slow", 10.0, 16.0, 0.0);
    let cells = old_new_cells("new", &slow, &budget);
    assert_eq!(status_of(&cells, "old-new:cpu_ms"), "failed");
    let gaps = old_new_rows("gaps", 10.0, 12.0, 1.0);
    let cells = old_new_cells("new", &gaps, &budget);
    assert_eq!(status_of(&cells, "old-new:underruns"), "failed");
}

/// A run with no value of a metric, such as a timing whose marker went unheard
/// (ticket 4227), leaves its pair out of both sides: every other pair still sets each
/// run against the other side's run of its own pair, never the next one's.
#[test]
fn a_run_without_a_value_leaves_its_pair_out_of_both_sides() {
    let budget = new_backend_budget();
    let dir = empty_folder("unpaired");
    let mut text = String::new();
    for pair in 0..10u32 {
        // Each pair a little slower than the last, new always 1.1 of old.
        let old = 10.0 + 2.0 * f64::from(pair);
        let rows = [
            (
                "old",
                if pair == 0 {
                    json!({"underruns": 0.0})
                } else {
                    json!({"cpu_ms": old, "underruns": 0.0})
                },
            ),
            ("new", json!({"cpu_ms": old * 1.1, "underruns": 0.0})),
        ];
        for (side, metrics) in rows {
            text.push_str(&json!({"side": side, "pair": pair, "metrics": metrics}).to_string());
            text.push('\n');
        }
    }
    fs::write(dir.join("old-new.jsonl"), text).unwrap_or_else(|e| panic!("{e}"));
    let rows: Vec<Value> = fs::read_to_string(dir.join("old-new.jsonl"))
        .unwrap_or_default()
        .lines()
        .filter_map(|line| serde_json::from_str(line).ok())
        .collect();
    let (old, new) = paired(&rows, "old", "new", "cpu_ms");
    assert_eq!(old.len(), 9);
    let against = ratios(&old, &new);
    assert!(
        (against.median - 1.1).abs() < 1e-9 && against.spread < 1e-9,
        "{against:?}"
    );
    let cells = old_new_cells("new", &dir, &budget);
    let detail = cells
        .iter()
        .find(|cell| cell["check"] == "old-new:cpu_ms")
        .and_then(|cell| cell["detail"].as_str())
        .unwrap_or_default();
    assert!(
        detail.contains("median ratio 1.100, spread 0.000, 9 pairs"),
        "{detail}"
    );
}

#[test]
fn a_backend_must_come_back_when_its_device_does() {
    let budget = new_backend_budget();
    let report = |name: &str, text: &str| {
        let dir = empty_folder(name);
        fs::write(dir.join("device-loss.json"), text).unwrap_or_else(|e| panic!("{e}"));
        let cell = device_loss_cell("new", &dir, &budget).unwrap_or_else(|| panic!("a limit"));
        cell["status"].as_str().unwrap_or("").to_owned()
    };
    assert_eq!(
        report(
            "in-time",
            r#"{"clock":"wall","still_running":true,"heard_ms":300.0}"#
        ),
        "passed"
    );
    assert_eq!(
        report(
            "late",
            r#"{"clock":"wall","still_running":true,"heard_ms":1300.0}"#
        ),
        "failed"
    );
    assert_eq!(
        report(
            "never",
            r#"{"clock":"wall","still_running":true,"heard_ms":null}"#
        ),
        "failed"
    );
    assert_eq!(
        report(
            "crashed",
            r#"{"clock":"wall","still_running":false,"heard_ms":300.0}"#
        ),
        "failed"
    );
}

/// Streamed music must be heard on each endpoint the default moves to, in time, and
/// still sound at the end of each recording (ticket 3365).
#[test]
fn streamed_music_must_be_heard_on_each_endpoint_the_default_moves_to() {
    let budget = new_backend_budget();
    let report = |name: &str, text: &str| {
        let dir = empty_folder(&format!("device-move-{name}"));
        fs::write(dir.join("device-move.json"), text).unwrap_or_else(|e| panic!("{e}"));
        let cell = device_move_cell("new", &dir, &budget).unwrap_or_else(|| panic!("a limit"));
        cell["status"].as_str().unwrap_or("").to_owned()
    };
    let moves = |second: &str| {
        format!(r#"{{"still_running":true,"moves":[{{"heard_ms":250.0,"kept":true}},{second}]}}"#)
    };
    assert_eq!(
        report("both", &moves(r#"{"heard_ms":900.0,"kept":true}"#)),
        "passed"
    );
    assert_eq!(
        report("late", &moves(r#"{"heard_ms":1100.0,"kept":true}"#)),
        "failed"
    );
    assert_eq!(
        report("never", &moves(r#"{"heard_ms":null,"kept":false}"#)),
        "failed"
    );
    assert_eq!(
        report("went-quiet", &moves(r#"{"heard_ms":200.0,"kept":false}"#)),
        "failed",
        "heard, then silent: the silence the ticket is about"
    );
    assert_eq!(
        report(
            "erred",
            &moves(r#"{"heard_ms":200.0,"kept":true,"error":"x"}"#)
        ),
        "failed"
    );
    assert_eq!(
        report(
            "one",
            r#"{"still_running":true,"moves":[{"heard_ms":250.0,"kept":true}]}"#
        ),
        "failed",
        "there and back"
    );
    assert_eq!(
        report(
            "crashed",
            &moves(r#"{"heard_ms":200.0,"kept":true}"#).replace("true,\"moves", "false,\"moves")
        ),
        "failed"
    );
    assert_eq!(report("missing", ""), "failed");
    assert!(device_move_cell("another", &empty_folder("device-move-other"), &budget).is_none());
}

/// A device-loss time counts only on a clock that saw the moment it counts from: a
/// recording that began after it says 0 whatever the backend took.
#[test]
fn a_device_loss_time_counts_only_on_a_clock_that_saw_the_loss() {
    let budget = new_backend_budget();
    let report = |name: &str, text: &str| {
        let dir = empty_folder(name);
        fs::write(dir.join("device-loss.json"), text).unwrap_or_else(|e| panic!("{e}"));
        let cell = device_loss_cell("new", &dir, &budget).unwrap_or_else(|| panic!("a limit"));
        cell["status"].as_str().unwrap_or("").to_owned()
    };
    let recorded = |lead: f64| {
        format!(
            r#"{{"clock":"recording","lead_ms":{lead},"still_running":true,"heard_ms":30.0,"output":{{"rebuilds":1}}}}"#
        )
    };
    assert_eq!(report("lead", &recorded(2_400.0)), "passed");
    assert_eq!(report("lead-at-least", &recorded(500.0)), "passed");
    assert_eq!(report("lead-short", &recorded(499.0)), "failed");
    assert_eq!(
        report(
            "no-lead",
            r#"{"clock":"recording","still_running":true,"heard_ms":0.0}"#
        ),
        "failed",
        "a recording that began after the loss"
    );
    assert_eq!(
        report("no-clock", r#"{"still_running":true,"heard_ms":0.0}"#),
        "failed",
        "a report that doesn't say its clock, as 3032's first Linux one"
    );
    assert_eq!(
        report(
            "moved",
            r#"{"clock":"recording","lead_ms":520.0,"still_running":true,"heard_ms":0.0,"output":{"rebuilds":0}}"#
        ),
        "failed",
        "a stream the server moved, never rebuilt, as 3032's second Linux one"
    );
    assert_eq!(
        report(
            "no-output",
            r#"{"clock":"recording","lead_ms":2400.0,"still_running":true,"heard_ms":30.0}"#
        ),
        "failed",
        "a backend that didn't say what it went through"
    );
}

/// Under `PULSE_LATENCY_MSEC` a backend is heard, or says why it isn't: never silent
/// with nothing said (ticket 3350), and every value is played.
#[test]
fn under_pulse_latency_a_backend_is_heard_or_says_why_not() {
    let budget = new_backend_budget();
    let report = |name: &str, rows: &[&str]| {
        let dir = empty_folder(name);
        let text = rows.join("\n") + "\n";
        fs::write(dir.join("pulse-latency.jsonl"), text).unwrap_or_else(|e| panic!("{e}"));
        let cell = pulse_latency_cell("new", &dir, &budget).unwrap_or_else(|| panic!("values"));
        assert_eq!(cell["check"], "pulse-latency");
        assert_eq!(cell["mandatory"], true);
        cell["status"].as_str().unwrap_or("").to_owned()
    };
    let heard = |ms: u32, heard: f64| {
        format!(r#"{{"latency_ms":{ms},"heard_ms":{heard},"output":{{"silent_because":null}}}}"#)
    };
    let said = r#"{"latency_ms":30,"heard_ms":0.0,"output":{"silent_because":"the sound device stopped asking for sound: 3 streams"}}"#;
    assert_eq!(
        report("heard", &[&heard(20, 1_100.0), &heard(30, 800.0)]),
        "passed"
    );
    assert_eq!(
        report("said", &[&heard(20, 1_100.0), said]),
        "passed",
        "silent, and said why"
    );
    assert_eq!(
        report("unsaid", &[&heard(20, 1_100.0), &heard(30, 799.0)]),
        "failed",
        "silent with nothing said, as before 3350"
    );
    assert_eq!(
        report("missing", &[&heard(20, 1_100.0)]),
        "failed",
        "a value not played"
    );
    assert_eq!(
        report(
            "no-output",
            &[&heard(20, 1_100.0), r#"{"latency_ms":30,"heard_ms":0.0}"#]
        ),
        "failed",
        "a backend that said nothing at all"
    );
    assert_eq!(
        report(
            "crashed",
            &[
                &heard(20, 1_100.0),
                r#"{"latency_ms":30,"heard_ms":1100.0,"failed":{"event":"failed","text":"exit 101"}}"#
            ]
        ),
        "failed",
        "a play that failed"
    );
    let empty = empty_folder("no-pulse-latency");
    let cell = pulse_latency_cell("new", &empty, &budget).unwrap_or_else(|| panic!("values"));
    assert_eq!(cell["status"], "failed", "no evidence is a failure");
    assert!(
        pulse_latency_cell("another", &empty, &budget).is_none(),
        "no values to play"
    );
}

#[test]
fn a_report_that_is_not_there_fails() {
    let budget = new_backend_budget();
    let empty = empty_folder("no-report");
    let cell = device_loss_cell("new", &empty, &budget).unwrap_or_else(|| panic!("a limit"));
    assert_eq!(cell["status"], "failed", "no evidence is a failure");
    assert!(
        device_loss_cell("another", &empty, &budget).is_none(),
        "no device to lose"
    );
}

#[test]
fn the_timings_a_job_measures_again_are_every_one_the_gate_judges() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let empty = empty_folder("perf-only");
    let named = |platform: &str| perf_failures(&root, platform, &empty).join("\n");
    // A captured platform's: its own timings, and its decoders' and mixer's.
    let reference = named("windows");
    for check in ["perf", "decoder-speed", "mixer-share"] {
        assert!(
            reference.contains(&format!("windows {check}:")),
            "{reference}"
        );
    }
    // A new backend's: its own pairs, its own limits (ticket 3942) and against the
    // old; the decoders are the old one's while it is recorded.
    let new = named("windows-in-house");
    assert!(new.contains("windows-in-house old-new:"), "{new}");
    assert!(new.contains("windows-in-house own:"), "{new}");
    assert!(!new.contains("decoder-speed"), "{new}");
}

#[test]
fn a_new_backend_without_its_evidence_or_a_budget_fails_closed() {
    let budget = new_backend_budget();
    let empty = empty_folder("closed");
    let cells = old_new_cells("new", &empty, &budget);
    assert_eq!(status_of(&cells, "old-new"), "failed");
    // A platform with no `old_new` row has no old backend to divide by (ticket 3942):
    // no cell, and `own` holds its speed.
    assert_eq!(
        old_new_cells("another", &empty, &budget),
        Vec::<Value>::new()
    );
}

#[test]
fn the_windows_port_needs_its_evidence_and_the_budget_says_so() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let budget: Budget =
        read_ron(&root.join(TOOL).join("budget.ron")).unwrap_or_else(|e| panic!("{e}"));
    assert!(matches!(
        budget.platforms.get("windows"),
        Some(Contract::Captured)
    ));
    for platform in ["windows-in-house", "browser-in-house"] {
        assert!(
            matches!(budget.platforms.get(platform), Some(Contract::NewBackend)),
            "{platform}"
        );
        assert!(budget.old_new.contains_key(platform), "{platform}");
        assert!(budget.performance.contains_key(platform), "{platform}");
    }
    // Nothing recorded under an empty folder, and it fails: never a skip.
    let empty = empty_folder("windows");
    let plan: Plan =
        read_ron(&root.join(TOOL).join("scenarios.ron")).unwrap_or_else(|e| panic!("{e}"));
    let pins = pins();
    let cells = platform_cells(&empty, "windows", &plan, &budget, &pins);
    assert_eq!(cells.len(), 1);
    assert_eq!(cells[0]["check"], "capture");
    assert_eq!(cells[0]["status"], "failed");
}

// -- mutants --

/// Each adapter of `shuyi-sound`, built only with its feature, is on every list of
/// the mutants workflow that sets the adapters apart, and its feature is on where
/// they run: a shard builds without the features, and every mutant of a file it
/// can't build is missed (2275's first run missed all of `flac.rs` and `mp3.rs`).
#[test]
fn the_mutants_workflow_tests_every_sound_adapter_with_its_feature() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let read =
        |path: &str| fs::read_to_string(root.join(path)).unwrap_or_else(|e| panic!("{path}: {e}"));
    let lib = read("crates/sound/src/lib.rs");
    let lines: Vec<&str> = lib.lines().map(str::trim).collect();
    // `#[cfg(feature = "x")]` right above `pub mod m;`: adapter `m`, feature `x`.
    let adapters: Vec<(&str, &str)> = lines
        .windows(2)
        .filter_map(|pair| {
            let feature = pair[0]
                .strip_prefix("#[cfg(feature = \"")?
                .strip_suffix("\")]")?;
            let module = pair[1].strip_prefix("pub mod ")?.strip_suffix(';')?;
            Some((module, feature))
        })
        .collect();
    let names: Vec<&str> = adapters.iter().map(|(module, _)| *module).collect();
    assert_eq!(names, ["flac", "mp3", "vorbis", "wav"]);
    let workflow = read(".github/workflows/mutants.yml");
    let mut lists = 0;
    let mut runs = 0;
    for line in workflow.lines() {
        if let Some(at) = line.find(" crates/sound/src/") {
            lists += 1;
            let flag = &line[at - 2..at];
            for (module, _) in &adapters {
                let listed = format!("{flag} crates/sound/src/{module}.rs");
                assert!(line.contains(&listed), "{listed} is missing from: {line}");
            }
        }
        if let Some((_, features)) = line.split_once("--features ") {
            runs += 1;
            let on: Vec<&str> = features
                .split_whitespace()
                .next()
                .unwrap_or("")
                .split(',')
                .collect();
            for (_, feature) in &adapters {
                assert!(on.contains(feature), "{feature} is missing from: {line}");
            }
        }
    }
    assert_eq!((lists, runs), (6, 2), "the lists and runs this test knows");
}

// -- giving up --

#[test]
fn giving_up_covers_all_the_chain_added() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    assert_eq!(give_up::run(&root, false), Vec::<String>::new());
}

#[test]
fn a_file_naming_the_chain_outside_the_footprint_is_caught() {
    let owned = ["tools/sound-parity".to_owned()];
    let files = |names: &[&str]| -> Vec<String> { names.iter().map(|n| (*n).to_owned()).collect() };
    let clean = files(&[
        "tools/sound-parity/a.ron",
        "tickets/open/1.md",
        "docs/adr/1.md",
    ]);
    let none = BTreeMap::new();
    assert_eq!(give_up::uncovered(&clean, &owned, &none).len(), 0);
    let stray = files(&["crates/new/Cargo.toml"]);
    assert_eq!(give_up::uncovered(&stray, &owned, &none).len(), 1);
    // An edit counts only if it leaves nothing of the chain behind.
    let mut edited = BTreeMap::new();
    edited.insert("crates/new/Cargo.toml".to_owned(), "clean".to_owned());
    assert_eq!(give_up::uncovered(&stray, &owned, &edited).len(), 0);
    edited.insert(
        "crates/new/Cargo.toml".to_owned(),
        "shuyi-sound = 1".to_owned(),
    );
    assert_eq!(give_up::uncovered(&stray, &owned, &edited).len(), 1);
}

#[test]
fn only_the_kept_lines_may_stay() {
    let (file, line) = give_up::KEPT[0];
    let files = [file.to_owned()];
    let after = |text: &str| BTreeMap::from([(file.to_owned(), text.to_owned())]);
    let owned: [String; 0] = [];
    // The kept line alone passes, with what surrounds it.
    let kept = format!("[features]\n# Does nothing.\n{line}\n");
    assert_eq!(give_up::uncovered(&files, &owned, &after(&kept)).len(), 0);
    // The same line anywhere else, or anything else naming it, doesn't.
    let elsewhere = ["crates/new/Cargo.toml".to_owned()];
    let there = BTreeMap::from([(elsewhere[0].clone(), kept.clone())]);
    assert_eq!(give_up::uncovered(&elsewhere, &owned, &there).len(), 1);
    let comment = format!("# `in-house-sound` does nothing.\n{line}\n");
    assert_eq!(
        give_up::uncovered(&files, &owned, &after(&comment)).len(),
        1
    );
    let still = "in-house-sound = [\"dep:shuyi-sound\"]\n";
    assert_eq!(give_up::uncovered(&files, &owned, &after(still)).len(), 1);
}

#[test]
fn an_edit_that_no_longer_matches_is_an_error() {
    let replace = |find: &str| give_up::Edit::Replace {
        file: "f".to_owned(),
        find: find.to_owned(),
        with: "x".to_owned(),
    };
    assert_eq!(replace("b").apply("abc"), Ok("axc".to_owned()));
    assert!(replace("z").apply("abc").is_err());
    assert!(replace("a").apply("aa").is_err());
    let cut = |from: &str, to: &str| give_up::Edit::Cut {
        file: "f".to_owned(),
        from: from.to_owned(),
        to: to.to_owned(),
    };
    assert_eq!(cut("b", "d").apply("abcde"), Ok("ade".to_owned()));
    assert!(cut("d", "b").apply("abcde").is_err());
    assert!(cut("z", "b").apply("abcde").is_err());
}

#[test]
fn an_edit_reads_an_action_by_its_name_whatever_its_pin() {
    let job = "      - uses: actions/checkout@\n        with:\n";
    let edit = give_up::Edit::Replace {
        file: "f".to_owned(),
        find: format!("before\n{job}"),
        with: String::new(),
    };
    for pin in [
        "3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1",
        "0000000000000000000000000000000000000000 # v8.0.0",
    ] {
        let file = format!("before\n      - uses: actions/checkout@{pin}\n        with:\nafter");
        assert_eq!(edit.apply(&file), Ok("after".to_owned()), "{pin}");
    }
    // Another action is not the same key.
    let other = "before\n      - uses: actions/cache@3d3c42e5 # v4\n        with:\n";
    assert!(edit.apply(other).is_err());
}

#[test]
fn an_edit_reads_a_dependency_by_its_name_whatever_its_version() {
    let edit = give_up::Edit::Replace {
        file: "f".to_owned(),
        find: "\nsha2 = { version = \"\", default-features = false }\n".to_owned(),
        with: "\n".to_owned(),
    };
    for version in ["0.10", "0.11", "1.0.0-rc.1"] {
        let file = format!(
            "[deps]\nsha2 = {{ version = \"{version}\", default-features = false }}\nron = 1\n"
        );
        assert_eq!(
            edit.apply(&file),
            Ok("[deps]\nron = 1\n".to_owned()),
            "{version}"
        );
    }
    // Another dependency, or other features, is not a match.
    assert!(
        edit.apply("\nsha3 = { version = \"0.11\", default-features = false }\n")
            .is_err()
    );
    assert!(
        edit.apply("\nsha2 = { version = \"0.11\", default-features = true }\n")
            .is_err()
    );
}

/// Ticket 2397: `future_region` passes the intro once and the region after it, and
/// fails quad-snd's whole-file loop, which plays the intro again at its join.
#[test]
fn the_regions_scenario_holds_the_intro_once_and_catches_a_whole_file_loop() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let plan: Plan =
        read_ron(&root.join(TOOL).join("scenarios.ron")).unwrap_or_else(|e| panic!("{e}"));
    let scenario = plan
        .scenarios
        .into_iter()
        .find(|s| s.name == "future_region")
        .unwrap_or_else(|| panic!("no future_region"));
    let (marker, music) = (signal("marker.wav"), signal("intro_loop.wav"));
    let region = &music[music.len() / 2..];
    // The marker at 0, the track from 500 ms, stopped at 3700 ms.
    let heard = |passes: &[&[i16]]| {
        let mut all = marker.clone();
        all.resize(frame_index(500), 0);
        for pass in passes {
            all.extend_from_slice(pass);
        }
        all.truncate(frame_index(3700));
        all.resize(frame_index(scenario.end as usize), 0);
        recording(10, &all)
    };
    let check = |recording: &Recording| {
        check(
            &scenario.expect,
            scenario.end,
            recording,
            &done(),
            &oracle,
            &tolerance(),
        )
    };
    let right = heard(&[&music, region, region, region]);
    assert_eq!(check(&right), Vec::<String>::new());
    let whole = heard(&[&music, &music]);
    assert_ne!(check(&whole), Vec::<String>::new(), "the intro came back");
    let late = heard(&[&music, &music[..music.len() / 4], region, region]);
    assert_ne!(check(&late), Vec::<String>::new(), "an intro played twice");
}

#[test]
fn only_the_shapes_run_takes_are_read() {
    let read =
        |words: &[&str]| super::reads(&words.iter().map(|w| (*w).to_owned()).collect::<Vec<_>>());
    assert!(read(&["gate", "--dir", "d", "--revision", "abc"]));
    assert!(read(&["corpus", "--out", "d", "--oracle"]));
    assert!(read(&["give-up", "--apply"]));
    assert!(!read(&["gate", "--dir", "d"]));
    assert!(!read(&["mixer", "extra"]));
}

#[test]
fn arguments_it_cannot_read_fail_before_anything_runs() {
    let failure = format!("{:?}", std::process::ExitCode::FAILURE);
    let code = super::command(Path::new("no-such-root"), &["gate".to_owned()]);
    assert_eq!(format!("{code:?}"), failure);
}
