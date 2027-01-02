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
/// (`<job>/<platform>/perf.jsonl`). It prints each platform's medians and spreads
/// across the jobs, the limits the rule gives (a quarter past the worst median, twice
/// the worst spread), and how far the CPU's absolute median and its ratio to the
/// reference moved across the jobs.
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
    }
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

/// A mix that isn't gapless: inside the block holding a pass's end, the next pass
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
        backend: "in-house".to_owned(),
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
fn a_loops_repeat_leaves_out_a_gap_at_a_join() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let plan: Plan =
        read_ron(&root.join(TOOL).join("scenarios.ron")).unwrap_or_else(|e| panic!("{e}"));
    let mut scenario = plan
        .scenarios
        .into_iter()
        .find(|s| s.name == "loop_gapless")
        .unwrap_or_else(|| panic!("no loop_gapless"));
    let passes = signal("loop.wav").repeat(3);
    let whole = recording(10, &passes);
    // As in ticket 2048's evidence: 441 frames of zeros at the second join.
    let mut gapped = passes;
    let join = frame_index(1000);
    gapped[join..join + 441 * 2].fill(0);
    let runs = [whole, recording(10, &gapped)];
    let status = |scenario: &Scenario| {
        repeat_cell("windows", scenario, &runs, &tolerance())["status"].clone()
    };
    assert_eq!(status(&scenario), "failed", "a gapless loop has none");
    scenario.expect.push(Expect::Boundary { at: 1000 });
    assert_eq!(status(&scenario), "passed", "a boundary leaves it out");
}

/// A streamed loop's recording: the marker, then `tone.wav` round and round from
/// `onset` frames after it, risen over 200 ms and stopped at 4,200 ms.
fn streamed_loop(onset: usize, join: impl Fn(&mut Vec<i16>)) -> Recording {
    let mut pass = signal("tone.wav");
    join(&mut pass);
    let at = |ms: usize| ms * RATE as usize / 1000;
    let rise = at(200);
    let mut samples = signal("marker.wav");
    samples.resize(onset * 2, 0);
    for (frame, both) in pass.chunks(2).cycle().take(at(4200) - onset).enumerate() {
        let gain = frame.min(rise);
        samples.extend(both.iter().map(|s| {
            let risen = i64::from(*s) * i64::try_from(gain).unwrap_or(0);
            i16::try_from(risen / i64::try_from(rise).unwrap_or(1)).unwrap_or(0)
        }));
    }
    samples.resize(at(4800) * 2, 0);
    recording(10, &samples)
}

/// One frame put in, lost or doubled at each join fails the scenario, whose tones
/// alone it would pass, wherever the sound began.
#[test]
fn a_streamed_loops_scenario_fails_a_join_one_frame_wrong() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let plan: Plan =
        read_ron(&root.join(TOOL).join("scenarios.ron")).unwrap_or_else(|e| panic!("{e}"));
    let scenario = plan
        .scenarios
        .into_iter()
        .find(|s| s.name == "streamed_loop_gapless")
        .unwrap_or_else(|| panic!("no streamed_loop_gapless"));
    let judge = |recording: &Recording| {
        let (expect, end) = (&scenario.expect, scenario.end);
        check(expect, end, recording, &done(), &oracle, &tolerance())
    };
    for onset in [24_000, 24_617, 30_001] {
        let good = streamed_loop(onset, |_| ());
        assert_eq!(judge(&good), Vec::<String>::new(), "{onset}");
        let silent = streamed_loop(onset, |pass| pass.extend([0, 0]));
        let lost = streamed_loop(onset, |pass| pass.truncate(pass.len() - 2));
        let doubled = streamed_loop(onset, |pass| {
            let again = [pass[pass.len() - 2], pass[pass.len() - 1]];
            pass.extend(again);
        });
        for (what, broken) in [("silent", silent), ("lost", lost), ("doubled", doubled)] {
            let found = judge(&broken);
            assert!(
                matches!(&found[..], [one] if one.contains("put in")),
                "{what} at {onset}: {found:?}"
            );
        }
    }
    let short = [Expect::Periodic {
        from: 0,
        to: 10,
        frames: 2205,
    }];
    let found = problems(&recording(10, &signal("fmt_44k_s.wav")), &short);
    assert_eq!(found, ["0..10 ms holds no 2205 frames twice"]);
}

/// A CPU measure that reads the injected doubling as less than `MIN_SLOWDOWN` fails
/// `slowdown:cpu_ms`, and so does one with too few slowed runs or none to weigh.
#[test]
fn a_slowdown_must_show_as_most_of_the_doubling() {
    let judged = |name: &str, burned: &[f64]| {
        let dir = empty_folder(name);
        let row = |side: &str, ms: f64| json!({"side": side, "pair": 0, "metrics": {"underruns": 0.0, "cpu_ms": ms}});
        let mut rows = vec![row("a", 40.0); 9];
        rows.extend(burned.iter().map(|ms| row("burn", *ms)));
        fs::write(dir.join("perf.jsonl"), jsonl(&rows)).unwrap_or_else(|e| panic!("{e}"));
        let cells = performance_cells("web", &dir);
        assert_eq!(cells.len(), 2, "the underruns and the slowdown: {cells:?}");
        cells[1].clone()
    };
    let coarse = judged("burn-coarse", &[52.0; 3]);
    assert_eq!(coarse["status"], "failed");
    let detail = coarse["detail"].as_str().unwrap_or_default();
    assert!(
        detail.contains("the slowed runs' own work 0.650 of the others'"),
        "{detail}"
    );
    assert_eq!(
        judged("burn-floor", &[52.0, 60.0, 90.0])["status"],
        "passed"
    );
    assert_eq!(judged("burn-few", &[80.0; 2])["status"], "failed");
    assert_eq!(judged("burn-none", &[])["status"], "failed");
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
fn a_gate_without_samples_fails_closed() {
    let cells = performance_cells("no-such-platform", &empty_folder("no-samples"));
    assert_eq!(cells[0]["status"], "failed");
}

/// The cells made with no recording reach the gate, at its own revision alone, and a
/// stage that made none is missing evidence (ticket 4222).
#[test]
fn the_cells_made_apart_are_read_at_their_revision_or_fail() {
    let dir = empty_folder("cells");
    let failed = |revision: &str| read_cells(&dir, revision)[0]["status"] == "failed";
    assert!(failed("abc"), "no file");
    let made = |cells: &[Value]| {
        let text = json!({"schema": SCHEMA, "revision": "abc", "cells": cells}).to_string();
        fs::write(dir.join(CELLS), text).unwrap_or_else(|e| panic!("{e}"));
    };
    let decoder = cell("decoders", "decoder:x", true, "passed", "");
    made(std::slice::from_ref(&decoder));
    assert!(failed("abc"), "no cell of the mixer");
    // A wrong sample the mixer's stage found fails the gate as its own cell.
    let wrong = verdict(
        "mixer",
        "mixer:loop",
        &["1 apart at sample 3, over 0".to_owned()],
    );
    made(&[decoder, wrong]);
    let cells = read_cells(&dir, "abc");
    assert_eq!(failures(&matrix(&cells)).len(), 1, "{cells:?}");
    assert!(failed("another"), "stale");
}

/// A scenario that fails is listed to be recorded again, alone; recorded again, the
/// matrix says so and the second recording is judged (ticket 4222).
#[test]
fn a_failed_scenario_is_listed_again_and_a_second_recording_shows() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let dir = empty_folder("again");
    let base = dir.join("linux-in-house");
    let write = |run: &str, name: &str, samples: &[i16]| {
        let run = base.join(run);
        fs::create_dir_all(run.join(FIRST)).unwrap_or_else(|e| panic!("{e}"));
        let bytes: Vec<u8> = samples.iter().flat_map(|s| s.to_le_bytes()).collect();
        let log = "{\"event\":\"done\"}\n";
        let meta =
            r#"{"revision":"","backend":"in-house","corpus_sha256":"","scenarios_sha256":""}"#;
        fs::write(run.join("meta.json"), meta).unwrap_or_else(|e| panic!("{e}"));
        fs::write(run.join(format!("{name}.pcm")), bytes).unwrap_or_else(|e| panic!("{e}"));
        fs::write(run.join(format!("{name}.jsonl")), log).unwrap_or_else(|e| panic!("{e}"));
    };
    let padded = |samples: &[i16]| [&[0; 882][..], samples, &vec![0; 88_200]].concat();
    let good = padded(&signal("fmt_44k_s.wav"));
    write("run-0", "wav_44k", &good);
    write("run-1", "wav_44k", &padded(&vec![0; 1000]));
    let listed = || {
        recordings(&root, "linux-in-house", &dir);
        fs::read_to_string(base.join(AGAIN)).unwrap_or_else(|e| panic!("{e}"))
    };
    let scenario = |name: &str| listed().lines().any(|line| line == name);
    assert!(scenario("wav_44k"), "one run is silent");
    assert!(scenario("onset"), "never recorded");
    assert!(!scenario("gain"), "the browser's alone");
    write("run-1", "wav_44k", &good);
    assert!(!scenario("wav_44k"));
    let plan: Plan =
        read_ron(&root.join(TOOL).join("scenarios.ron")).unwrap_or_else(|e| panic!("{e}"));
    let wav = plan
        .scenarios
        .iter()
        .find(|s| s.name == "wav_44k")
        .unwrap_or_else(|| panic!("no wav_44k"));
    let runs = run_dirs(&base);
    assert!(again_cell("linux-in-house", wav, &runs).is_none());
    fs::write(base.join("run-1").join(FIRST).join("wav_44k.pcm"), "")
        .unwrap_or_else(|e| panic!("{e}"));
    let again = again_cell("linux-in-house", wav, &runs).unwrap_or_else(|| panic!("no cell"));
    assert_eq!(again["mandatory"], false, "{again}");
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

/// quad-snd is gone (ticket 3079) and nothing brings it back: not the lock, not
/// macroquad's `audio`, which is quad-snd, nor the patch the two sounds needed.
#[test]
fn nothing_brings_quad_snd_back() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let table = |path: &str| -> toml::Table {
        let text = fs::read_to_string(root.join(path)).unwrap_or_else(|e| panic!("{path}: {e}"));
        toml::from_str(&text).unwrap_or_else(|e| panic!("{path}: {e}"))
    };
    let lock = table("Cargo.lock");
    let locked: Vec<&str> = lock["package"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|package| package["name"].as_str())
        .collect();
    assert!(locked.contains(&"macroquad") && locked.contains(&"cpal"));
    for gone in ["quad-snd", "quad-alsa-sys", "audrey"] {
        assert!(!locked.contains(&gone), "{gone} is in Cargo.lock");
    }
    let workspace = table("Cargo.toml");
    let macroquad = &workspace["workspace"]["dependencies"]["macroquad"];
    assert!(macroquad.get("features").is_none(), "{macroquad:?}");
    assert!(workspace.get("patch").is_none(), "{:?}", workspace["patch"]);
}

/// `in-house-sound` does nothing now, and stays a default feature of `shuyi-app` and
/// `shuyi` for good: a game that names it still builds (ADR-0252 §2). The semver check
/// leaves it out (`api.rs`), so this holds its name.
#[test]
fn the_in_house_sound_feature_stays_and_does_nothing() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    for (path, turns_on) in [
        ("crates/app/Cargo.toml", &[][..]),
        // It turned `app` on before, and still does.
        ("crates/shuyi/Cargo.toml", &["app"][..]),
    ] {
        let text = fs::read_to_string(root.join(path)).unwrap_or_else(|e| panic!("{path}: {e}"));
        let table: toml::Table = toml::from_str(&text).unwrap_or_else(|e| panic!("{path}: {e}"));
        let feature = |name: &str| -> Vec<&str> {
            table["features"][name]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(toml::Value::as_str)
                .collect()
        };
        assert_eq!(feature("in-house-sound"), turns_on, "{path}");
        assert!(feature("default").contains(&"in-house-sound"), "{path}");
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

/// `pairs` decodes of `ms` milliseconds, of a sound of 10 seconds.
fn decode_rows(pairs: usize, ms: f64) -> Vec<Value> {
    (0..pairs)
        .map(|pair| json!({"file": "ogg", "pair": pair, "ms": ms, "audio_ms": 10_000}))
        .collect()
}

fn decoder_limits(text: &str) -> BTreeMap<String, speeds::DecoderLimit> {
    ron::from_str(text).unwrap_or_else(|e| panic!("{e}"))
}

#[test]
fn decoding_is_held_to_a_share_of_the_sounds_length() {
    let limits = decoder_limits(r#"{"ogg": (max_share: 0.1)}"#);
    let status = |rows: &[Value]| {
        let cells = speeds::decoder_cells("p", rows, &limits);
        assert_eq!(cells.len(), 1, "{cells:?}");
        assert_eq!(cells[0]["mandatory"], json!(true));
        decoder_cell_status(&cells, "decoder-share:ogg").to_owned()
    };
    assert_eq!(status(&decode_rows(9, 100.0)), "passed");
    assert_eq!(
        status(&decode_rows(9, 2000.0)),
        "failed",
        "too slow to play"
    );
    assert_eq!(status(&[]), "failed", "no samples");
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
        own: BTreeMap::new(),
        device_loss_ms: BTreeMap::new(),
        device_move_ms: BTreeMap::new(),
        pulse_latency_ms: BTreeMap::new(),
        platforms: BTreeMap::new(),
    };
    let cells = decoder_speed_cells("linux-in-house", &dir, &budget);
    assert_eq!(cells[0]["status"], "failed");
    assert_eq!(cells[0]["detail"], "no budget");
}

/// A budget whose one platform is `new`, held to [`own_limits`].
fn one_platform_budget() -> Budget {
    let one = |text: &str| ron::from_str(text).unwrap_or_else(|e| panic!("{e}"));
    Budget {
        version: 1,
        raises: Vec::new(),
        correctness: tolerance(),
        performance: BTreeMap::new(),
        decoders: BTreeMap::from([(
            "new".to_owned(),
            decoder_limits(r#"{"ogg": (max_share: 0.1)}"#),
        )]),
        mixer: BTreeMap::from([("new".to_owned(), one("(max_share: 0.1, min_slowdown: 1.5)"))]),
        mixer_memory: ron::from_str("(max_held_frames: 1)").unwrap_or_else(|e| panic!("{e}")),
        own: BTreeMap::from([("new".to_owned(), own_limits())]),
        device_loss_ms: BTreeMap::from([("new".to_owned(), 1000.0)]),
        device_move_ms: BTreeMap::from([("new".to_owned(), 1000.0)]),
        pulse_latency_ms: BTreeMap::from([("new".to_owned(), vec![20, 30])]),
        platforms: BTreeMap::from([("new".to_owned(), Contract::Captured)]),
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

/// A platform's own limits: its CPU at most 1.5 times the reference's, its memory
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

/// What a platform's timings hold: each side's CPU and memory, the reference's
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

/// `perf.jsonl` of a platform in a new folder: nine pairs, each a run of side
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

/// A platform's speed is held by limits of its own (ticket 3942): its CPU over
/// the same job's reference, which a slower runner moves too, and its memory in KiB.
#[test]
fn a_platform_is_held_to_limits_of_its_own() {
    let budget = one_platform_budget();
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

/// Seven runs are a verdict and six are none (ticket 4222), as `capture.py` makes seven.
#[test]
fn an_own_verdict_needs_seven_runs() {
    assert_eq!(judge_own(6, 1.0, 0.1, 2.0, 0.2), "inconclusive");
    assert_eq!(judge_own(7, 1.0, 0.1, 2.0, 0.2), "passed");
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let capture =
        fs::read_to_string(root.join(TOOL).join("capture.py")).unwrap_or_else(|e| panic!("{e}"));
    for made in [
        format!("PAIRS = {MIN_RUNS}"),
        format!("BURNS = {MIN_BURNS}"),
        format!("SHARES = {MIN_SHARES}"),
    ] {
        assert!(capture.lines().any(|line| line == made), "{made}");
    }
}

/// What an `own` cell's detail says of a ratio: its median against the reference's,
/// and the medians it came from.
#[test]
fn an_own_ratio_says_its_median_and_what_it_divided() {
    let cells = own_cells(
        "new",
        &own_rows("own-detail", OwnRuns::default()),
        &one_platform_budget(),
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
    let mut budget = one_platform_budget();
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

/// The budget's `own` reads either kind of limit, and every captured platform has one,
/// its CPU over the reference (ticket 3942).
#[test]
fn every_captured_platform_has_its_own_limits() {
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
        if !matches!(contract, Contract::Captured) {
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

/// A platform with no `own` row fails: its limits are mandatory.
#[test]
fn a_platform_without_its_own_limits_fails() {
    let mut budget = one_platform_budget();
    budget.own.clear();
    let runs = own_rows("own-none", OwnRuns::default());
    let cells = speed_cells("new", &runs, &budget);
    assert_eq!(status_of(&cells, "own"), "failed");
    let empty = empty_folder("own-empty");
    let cells = own_cells("new", &empty, &one_platform_budget());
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
    let cells = speed_cells("new", &own_rows("own-again", noisy), &one_platform_budget());
    let listed = failures(&matrix(&cells)).join("\n");
    assert!(listed.contains("new own:cpu_ms: inconclusive"), "{listed}");
    assert!(
        listed.contains("new own:peak_kib: inconclusive"),
        "{listed}"
    );
}

/// Every cell of a platform's speed passes on good timings, `own`'s and the decoders'
/// and mixer's among them (ticket 3942); without its `own` row, without its
/// `decoders.jsonl` or `mixer.jsonl`, or with its CPU doubled against an unchanged
/// reference, the gate fails.
#[test]
fn a_platforms_speed_is_its_own_limits_its_decoders_and_its_mixer() {
    let folder = |name: &str, runs: OwnRuns| {
        let dir = own_rows(name, runs);
        let decodes = jsonl(&decode_rows(9, 100.0));
        fs::write(dir.join("decoders.jsonl"), decodes).unwrap_or_else(|e| panic!("{e}"));
        let mixes: Vec<Value> = (0..9)
            .map(|pair| json!({"pair": pair, "render": 100.0, "burn": 200.0, "audio_ms": 10_000}))
            .collect();
        fs::write(dir.join("mixer.jsonl"), jsonl(&mixes)).unwrap_or_else(|e| panic!("{e}"));
        dir
    };
    let judged = |dir: &Path, budget: &Budget| {
        let mut cells = performance_cells("new", dir);
        cells.extend(speed_cells("new", dir, budget));
        cells.extend(device_loss_cell("new", dir, budget));
        cells
    };
    let mut budget = one_platform_budget();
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
    let budget = one_platform_budget();
    let cells = judged(&doubled, &budget);
    assert_eq!(status_of(&cells, "own:cpu_ms"), "failed");
    let cells = speed_cells("new", &own_rows("no-files", OwnRuns::default()), &budget);
    assert_eq!(status_of(&cells, "decoder-share"), "failed");
    assert_eq!(status_of(&cells, "mixer-share"), "failed");
}

/// A gap or a stalled stream in either side's runs fails `perf:underruns`.
#[test]
fn a_gap_in_a_platforms_own_runs_fails_it() {
    let clear = own_rows("gapless", OwnRuns::default());
    assert_eq!(
        status_of(&performance_cells("new", &clear), "perf:underruns"),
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
        let cells = performance_cells("new", &dir);
        assert_eq!(status_of(&cells, "perf:underruns"), "failed", "{name}");
    }
}

/// A new folder for a test called `name`.
fn empty_folder(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("xtask-sound-gate-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("{e}"));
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
        serde_json::json!({"side": "a", "metrics": {"xruns": 1.0, "silent_callbacks": 0.0, "took_most_ms": 0.5}}),
        serde_json::json!({"side": "b", "metrics": {"xruns": 2.0, "silent_callbacks": 1.0, "took_most_ms": 1.25}}),
        serde_json::json!({"side": "a", "metrics": {"underruns": 0.0}}),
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
    dir
}

/// A stalled stream frame fails the `underruns` cell with no gap in the recording, and
/// its detail names the track (ticket 3320).
#[test]
fn a_stalled_stream_fails_the_underruns_cell_and_names_its_track() {
    let perf = performance_cells("new", &perf_rows("kept-up", 0));
    assert_eq!(status_of(&perf, "perf:underruns"), "passed");
    let cells = performance_cells("new", &perf_rows("stalled", 700));
    assert_eq!(status_of(&cells, "perf:underruns"), "failed");
    let detail = cells
        .iter()
        .find(|cell| cell["check"] == "perf:underruns")
        .and_then(|cell| cell["detail"].as_str())
        .unwrap_or_default();
    assert!(
        detail.ends_with("the feeder fell behind: music_b.ogg stalled 700 frames"),
        "{detail}"
    );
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
fn a_backend_must_come_back_when_its_device_does() {
    let budget = one_platform_budget();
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
    let budget = one_platform_budget();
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
    let budget = one_platform_budget();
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
    let budget = one_platform_budget();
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
    let budget = one_platform_budget();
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
    // Its own pairs, its own limits (ticket 3942), its decoders and its mixer.
    let named = perf_failures(&root, "windows-in-house", &empty).join("\n");
    for check in ["perf", "own", "decoder-share", "mixer-share"] {
        assert!(
            named.contains(&format!("windows-in-house {check}:")),
            "{named}"
        );
    }
}

#[test]
fn every_platform_needs_its_evidence_and_the_budget_says_so() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let budget: Budget =
        read_ron(&root.join(TOOL).join("budget.ron")).unwrap_or_else(|e| panic!("{e}"));
    for platform in [
        "linux-in-house",
        "browser-in-house",
        "windows-in-house",
        "macos-in-house",
    ] {
        assert!(
            matches!(budget.platforms.get(platform), Some(Contract::Captured)),
            "{platform}"
        );
    }
    // Nothing recorded under an empty folder, and it fails: never a skip.
    let empty = empty_folder("windows");
    let plan: Plan =
        read_ron(&root.join(TOOL).join("scenarios.ron")).unwrap_or_else(|e| panic!("{e}"));
    let pins = pins();
    let cells = platform_cells(&empty, "windows-in-house", &plan, &budget, &pins);
    assert_eq!(cells.len(), 1);
    assert_eq!(cells[0]["check"], "capture");
    assert_eq!(cells[0]["status"], "failed");
}

// -- the workflow --

/// The jobs that record a platform, each named after it.
const RECORDERS: [&str; 4] = [
    "sound-parity-linux",
    "sound-parity-browser",
    "sound-parity-windows",
    "sound-parity-macos",
];

/// The job that makes the cells no recording is judged for, and the judge itself.
const CORE: &str = "sound-parity-core";

fn the_workflow() -> serde_norway::Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(".github/workflows/sound-parity.yml");
    let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{e}"));
    serde_norway::from_str(&text).unwrap_or_else(|e| panic!("{e}"))
}

/// The recorders start together: none waits for another job, and the judge waits for
/// all of them. A recorder with a `needs` makes the chain as long as both.
#[test]
fn no_recorder_waits_for_another_job() {
    let workflow = the_workflow();
    let jobs = workflow["jobs"]
        .as_mapping()
        .unwrap_or_else(|| panic!("jobs"));
    // Every job that records, not only those this test knows.
    let recording: Vec<&str> = jobs
        .iter()
        .filter(|(_, job)| {
            let steps = job["steps"].as_sequence().into_iter().flatten();
            steps
                .filter_map(|step| step["run"].as_str())
                .any(|run| run.contains("sound-parity/capture.py "))
        })
        .filter_map(|(name, _)| name.as_str())
        .collect();
    assert_eq!(recording, RECORDERS);
    for name in RECORDERS {
        assert!(jobs[name].get("needs").is_none(), "{name} has a `needs`");
    }
    let waits: Vec<&str> = jobs["sound-parity"]["needs"]
        .as_sequence()
        .into_iter()
        .flatten()
        .filter_map(|job| job.as_str())
        .collect();
    assert_eq!(waits[0], CORE, "and for the cells made apart");
    assert_eq!(waits[1..], RECORDERS, "the judge waits for each");
    assert!(jobs[CORE].get("needs").is_none(), "{CORE} has a `needs`");
}

/// Where `upload-artifact` roots an artifact of `paths`: the one folder it was given,
/// or the deepest folder that holds them all.
fn artifact_root(paths: &[&str]) -> String {
    let split = |path: &str| -> Vec<String> {
        let parts = path.trim().trim_end_matches('/').split('/');
        parts.map(str::to_owned).collect()
    };
    let mut paths = paths.iter().map(|path| split(path));
    let mut root = paths.next().unwrap_or_default();
    for path in paths {
        let same = root.iter().zip(&path).take_while(|(a, b)| a == b).count();
        root.truncate(same);
    }
    root.join("/")
}

/// Each recording the judge downloads comes back to the folder it was uploaded from,
/// where the gate looks for it. Ticket 3079 left Windows and macOS one folder each to
/// upload, where two had shared a parent, and their files came back a folder too high:
/// the gate saw no run of either.
#[test]
fn every_recording_comes_back_to_the_folder_it_was_made_in() {
    assert_eq!(artifact_root(&["a/b/c/"]), "a/b/c");
    assert_eq!(artifact_root(&["a/b/c/", "a/b/d/", "a/b/m.json"]), "a/b");
    let workflow = the_workflow();
    // Each step of `action`: its artifact's name and its paths.
    let steps = |action: &str| -> Vec<(String, String)> {
        let jobs = workflow["jobs"].as_mapping().into_iter().flatten();
        jobs.filter_map(|(_, job)| job["steps"].as_sequence())
            .flatten()
            .filter(|step| step["uses"].as_str().is_some_and(|u| u.contains(action)))
            .map(|step| {
                let with = |key: &str| step["with"][key].as_str().unwrap_or("").to_owned();
                (with("name"), with("path"))
            })
            .collect()
    };
    let uploads = steps("/upload-artifact@");
    let downloads = steps("/download-artifact@");
    assert_eq!(downloads.len(), RECORDERS.len() + 1, "{downloads:?}");
    for (name, into) in downloads {
        let (_, paths) = uploads
            .iter()
            .find(|(uploaded, _)| *uploaded == name)
            .unwrap_or_else(|| panic!("no job uploads {name}"));
        let paths: Vec<&str> = paths.lines().collect();
        assert_eq!(artifact_root(&paths), into, "{name}");
    }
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
    assert_eq!((lists, runs), (7, 2), "the lists and runs this test knows");
}

/// Ticket 2397: `future_region` passes the intro once and the region after it, and
/// fails a whole-file loop, which plays the intro again at its join.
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
    assert!(!read(&["gate", "--dir", "d"]));
    assert!(!read(&["mixer", "extra"]));
}

#[test]
fn arguments_it_cannot_read_fail_before_anything_runs() {
    let failure = format!("{:?}", std::process::ExitCode::FAILURE);
    let code = super::command(Path::new("no-such-root"), &["gate".to_owned()]);
    assert_eq!(format!("{code:?}"), failure);
}
