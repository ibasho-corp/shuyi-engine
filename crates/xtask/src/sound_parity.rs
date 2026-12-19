//! `cargo xtask sound-parity`: the first gate on leaving quad-snd (ticket
//! 2573, ADR-0066). `tools/sound-parity/README.md` says how to run it and
//! what each stage needs.
//!
//! - `corpus` writes the test signals into `--out`, each checked against its
//!   hash in `tools/sound-parity/corpus.ron`, and with `--oracle` what a
//!   decoder apart from the backend makes of each Ogg file.
//! - `gate` reads what `capture.py` recorded and writes `matrix.json`: one
//!   cell per platform and check, and exits non-zero unless every mandatory
//!   one passed. Missing, stale or silent evidence is a failure, never a skip.
//! - `port-ready <platform>` reads a matrix and exits non-zero unless that
//!   platform has real evidence: what a port's output work must pass first.
//! - `perf <platform> --dir D` judges only that platform's timings: what a job that
//!   measures again when they are noisy reads, on a machine with no oracle.
//! - `decoders --dir D` holds `shuyi-sound`'s adapters to the corpus and the
//!   oracle under `D`, as `gate` does too ([`decoders`]): no capture needed.
//! - `mixer` holds `shuyi-sound`'s mixer to expected samples worked out from the
//!   corpus's numbers, as `gate` does too ([`mixer`]): no capture and no oracle.
//! - `budget --base <rev>` fails a limit of `budget.ron` loosened against the
//!   base's with no higher `version` and no `raises` entry ([`budget`]).
//! - `give-up [--apply]` takes the whole replacement out, on Nick's word alone
//!   ([`give_up`], ADR-0068).

mod budget;
mod compare;
mod corpus;
mod decoders;
mod give_up;
mod mixer;
#[cfg(test)]
mod tests;

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde::Deserialize;
use serde_json::{Value, json};

use self::compare::{Expect, Fault, Log, Recording, Tolerance};
use self::corpus::sha256;
use self::give_up::read_ron;

const TOOL: &str = "tools/sound-parity";
/// A matrix's own version: a reader refuses any other.
const SCHEMA: u64 = 1;
/// How many interleaved pairs per workload the performance verdict needs.
const MIN_PAIRS: usize = 9;
/// The least median ratio an equal-work measure must show of the doubling the
/// `burn` side injects, as the mixer's `min_slowdown` (ticket 2068). A measure that
/// reads a doubling as less is too coarse to judge a limit near 1: the browser's
/// file reads, each ended at a frame, read 1.25 and 1.47 in 100 jobs, where every
/// other measure read 1.55 at the least but one browser Ogg decode (1.34, its burned
/// side's decodes half as long as its pairs').
const MIN_SLOWDOWN: f64 = 1.5;
/// What the `burn` side multiplies each phase's time by: `capture.py`'s `BURN` of
/// 100 percent, a doubling.
const INJECTED: f64 = 2.0;

/// `tools/sound-parity/corpus.ron`: each file's hash and how it was made.
#[derive(Debug, Deserialize)]
struct Manifest {
    /// Each `.wav` by name: its SHA-256.
    wav: BTreeMap<String, String>,
    /// Each `.ogg` by name.
    ogg: BTreeMap<String, OggFile>,
    /// How much the lossy encoding may differ from its source, in dB of
    /// signal to noise: a different thing from decoded equality.
    lossy_min_snr_db: f64,
    /// The tools that made the Ogg files and the decoded hashes.
    encoder: String,
    decoder: String,
}

#[derive(Debug, Deserialize)]
struct OggFile {
    sha256: String,
    /// The SHA-256 of what the pinned decoder makes of it, as raw 16-bit.
    decoded_sha256: String,
}

/// `tools/sound-parity/budget.ron`.
#[derive(Debug, Deserialize)]
pub(crate) struct Budget {
    version: u64,
    /// Each limit that loosened, with the runs that saw it and the ticket that
    /// raised it: what `budget --base` reads (ticket 3364).
    #[serde(default)]
    raises: Vec<budget::Raise>,
    correctness: Tolerance,
    /// Each platform's verdicts, by metric.
    performance: BTreeMap<String, BTreeMap<String, Limit>>,
    /// Each platform's decoder limits, by kind of file.
    decoders: BTreeMap<String, BTreeMap<String, decoders::DecoderLimit>>,
    /// Each platform's limit on a mix's time.
    mixer: mixer::MixerLimits,
    /// What a stream may hold decoded.
    mixer_memory: mixer::MixerMemory,
    /// Each new backend's verdicts against the old one, by metric, while there is an
    /// old one: a platform with no row is held by `own` alone (ticket 3942).
    #[serde(default)]
    old_new: BTreeMap<String, BTreeMap<String, Limit>>,
    /// Each new backend's limits of its own, by metric (ticket 3942): what holds its
    /// speed whether or not the old one is recorded beside it. Missing reads as
    /// empty, so that a budget from before it still reads (the `budget` check reads
    /// the base's): a new backend with no row fails its `own` cells all the same.
    #[serde(default)]
    own: BTreeMap<String, BTreeMap<String, Own>>,
    /// How long each new backend with a device to lose may take to be heard again,
    /// in milliseconds.
    device_loss_ms: BTreeMap<String, f64>,
    /// How long each new backend whose system has a default endpoint to move may take
    /// to be heard on the new one, in milliseconds (ticket 3365).
    #[serde(default)]
    device_move_ms: BTreeMap<String, f64>,
    /// The values of `PULSE_LATENCY_MSEC` each new backend that plays through ALSA's
    /// `PulseAudio` plugin must be heard under, or say why it isn't (ticket 3350).
    pulse_latency_ms: BTreeMap<String, Vec<u32>>,
    /// Which platforms a parity claim needs, and who establishes the others.
    platforms: BTreeMap<String, Contract>,
}

/// How far an equal-work ratio of a metric may go.
#[derive(Debug, Clone, Copy, Deserialize)]
pub(crate) struct Limit {
    /// The largest median ratio that isn't a slowdown.
    pub(crate) max_ratio: f64,
    /// The largest spread of the ratios (their interquartile range) that
    /// still says anything: past it the verdict is inconclusive.
    pub(crate) max_spread: f64,
    /// Whether the injected slowdown moves it, so that it must be caught:
    /// memory and latency it doesn't touch.
    pub(crate) slows: bool,
}

/// A limit of a new backend's own on a metric of its timed workload (ticket 3942),
/// with the most the interquartile range over the median may be: past it the
/// verdict is inconclusive, and CI measures it again.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(untagged)]
pub(crate) enum Own {
    /// The most its median may be over the same job's reference workload's, from
    /// each pair's runs: what the runner's speed moves, so held as a ratio.
    Ratio { max_ratio: f64, max_spread: f64 },
    /// The most its median may be in the metric's own unit: what no runner's clock
    /// moves, memory and latency.
    Absolute { max: f64, max_spread: f64 },
}

/// The metric `own` holds as a ratio to the reference workload: the others are held
/// in their own unit.
const OWN_RATIO: &str = "cpu_ms";

#[derive(Debug, Clone, Deserialize)]
enum Contract {
    /// Its capture runs in CI: every cell of it is mandatory.
    Captured,
    /// A new backend, captured in CI beside the one it would replace on the same
    /// platform while that one is there: every cell is mandatory. Its speed is held
    /// by `own`, and by `old_new` while there is an old backend. The decoders and the
    /// mixer are measured on the old one's row while it is recorded, as they are the
    /// same code, and on its own row once there is no old one to divide by.
    NewBackend,
    /// Nothing captures it yet: this ticket has to establish that before
    /// that port's output work starts.
    Blocked(String),
}

/// The part of `scenarios.ron` the gate reads.
#[derive(Debug, Deserialize)]
struct Plan {
    scenarios: Vec<Scenario>,
}

#[derive(Debug, Deserialize)]
struct Scenario {
    name: String,
    /// The backends it holds on; `None` is every backend.
    backends: Option<Vec<String>>,
    steps: Vec<Step>,
    end: u32,
    expect: Vec<Expect>,
}

#[derive(Debug, Deserialize)]
struct Step {
    at: u32,
}

/// One run's meta file, written by `capture.py`.
#[derive(Debug, Deserialize)]
struct Meta {
    revision: String,
    backend: String,
    corpus_sha256: String,
    scenarios_sha256: String,
    /// The tools, the machine, the build's time and size: saved in the matrix.
    #[serde(default)]
    environment: Value,
}

/// Options of `corpus`.
struct CorpusOptions {
    out: PathBuf,
    oracle: bool,
}

/// `cargo xtask sound-parity <args>`: arguments it can't read go through
/// the one refusal (ticket 3787), what failed through `report`.
pub(crate) fn command(root: &Path, args: &[String]) -> std::process::ExitCode {
    if !reads(args) {
        return crate::usage_error(crate::DONT_FIT);
    }
    crate::report("sound-parity", &run(root, args), &[])
}

/// Whether `run` reads `args`: one of its shapes.
fn reads(args: &[String]) -> bool {
    let strs: Vec<&str> = args.iter().map(String::as_str).collect();
    matches!(
        strs.as_slice(),
        ["corpus", "--out", _]
            | ["corpus", "--out", _, "--oracle"]
            | ["gate", "--dir", _, "--revision", _]
            | ["port-ready", _, "--matrix", _]
            | ["perf", _, "--dir", _]
            | ["decoders", "--dir", _]
            | ["budget", "--base", _]
            | ["mixer" | "give-up"]
            | ["give-up", "--apply"]
    )
}

/// Runs `cargo xtask sound-parity <args>`: what failed, if anything.
pub(crate) fn run(root: &Path, args: &[String]) -> Vec<String> {
    let strs: Vec<&str> = args.iter().map(String::as_str).collect();
    match strs.as_slice() {
        ["corpus", "--out", out] => write_corpus(
            root,
            &CorpusOptions {
                out: PathBuf::from(out),
                oracle: false,
            },
        ),
        ["corpus", "--out", out, "--oracle"] => write_corpus(
            root,
            &CorpusOptions {
                out: PathBuf::from(out),
                oracle: true,
            },
        ),
        ["gate", "--dir", dir, "--revision", revision] => gate(root, Path::new(dir), revision)
            .err()
            .unwrap_or_default(),
        ["port-ready", platform, "--matrix", matrix] => {
            match fs::read_to_string(matrix).map_err(|e| format!("{matrix}: {e}")) {
                Ok(text) => port_ready(&text, platform).err().into_iter().collect(),
                Err(e) => vec![e],
            }
        }
        ["perf", platform, "--dir", dir] => perf_failures(root, platform, Path::new(dir)),
        ["decoders", "--dir", dir] => decoder_failures(root, Path::new(dir)),
        ["mixer"] => mixer_failures(root),
        ["budget", "--base", rev] => budget::run(root, rev),
        ["give-up"] => give_up::run(root, false),
        ["give-up", "--apply"] => give_up::run(root, true),
        _ => vec![format!("sound-parity: don't know {args:?}")],
    }
}

/// The decoder stage's correctness cells, from the corpus and oracle under `dir`.
fn decoder_cells(root: &Path, dir: &Path, tolerance: &Tolerance) -> Result<Vec<Value>, String> {
    let manifest: Manifest = read_ron(&root.join(TOOL).join("corpus.ron"))?;
    let names: Vec<&String> = manifest.ogg.keys().collect();
    Ok(decoders::correctness_cells(dir, &names, tolerance))
}

/// What `decoders` prints: every cell of them that didn't pass.
fn decoder_failures(root: &Path, dir: &Path) -> Vec<String> {
    let budget: Budget = match read_ron(&root.join(TOOL).join("budget.ron")) {
        Ok(budget) => budget,
        Err(e) => return vec![e],
    };
    match decoder_cells(root, dir, &budget.correctness) {
        Ok(cells) => failures(&json!({"schema": SCHEMA, "cells": cells}).to_string()),
        Err(e) => vec![e],
    }
}

/// What `perf` prints: every cell of the platform's timings that didn't pass.
fn perf_failures(root: &Path, platform: &str, dir: &Path) -> Vec<String> {
    let budget: Budget = match read_ron(&root.join(TOOL).join("budget.ron")) {
        Ok(budget) => budget,
        Err(e) => return vec![e],
    };
    let base = dir.join(platform);
    let mut cells = performance_cells(platform, &base, &budget);
    // Every timing the gate judges of it, so that a noisy one is measured again.
    cells.extend(speed_cells(platform, &base, &budget));
    failures(&json!({"schema": SCHEMA, "cells": cells}).to_string())
}

/// A platform's speed beyond its own pairs: a new backend's own limits, and the old
/// one's while it is recorded beside it; the decoders and the mixer on the old
/// backend's row, or on the new one's once it has no old one (ticket 3942).
fn speed_cells(platform: &str, base: &Path, budget: &Budget) -> Vec<Value> {
    if !matches!(budget.platforms.get(platform), Some(Contract::NewBackend)) {
        let mut cells = decoder_speed_cells(platform, base, budget);
        cells.extend(mixer_speed_cells(platform, base, budget));
        return cells;
    }
    let mut cells = old_new_cells(platform, base, budget);
    cells.extend(own_cells(platform, base, budget));
    if !budget.old_new.contains_key(platform) {
        cells.extend(decoder_speed_cells(platform, base, budget));
        cells.extend(mixer_speed_cells(platform, base, budget));
    }
    cells
}

/// What `mixer` prints: every cell of it that didn't pass.
fn mixer_failures(root: &Path) -> Vec<String> {
    match read_ron::<Budget>(&root.join(TOOL).join("budget.ron")) {
        Ok(budget) => {
            let cells = mixer::correctness_cells(budget.mixer_memory);
            failures(&json!({"schema": SCHEMA, "cells": cells}).to_string())
        }
        Err(e) => vec![e],
    }
}

/// Writes every corpus file into `options.out/corpus`, and the decoded
/// expectations into `options.out/oracle`, proving each against its hash.
fn write_corpus(root: &Path, options: &CorpusOptions) -> Vec<String> {
    let tool = root.join(TOOL);
    let manifest: Manifest = match read_ron(&tool.join("corpus.ron")) {
        Ok(manifest) => manifest,
        Err(e) => return vec![e],
    };
    let dir = options.out.join("corpus");
    let oracle = options.out.join("oracle");
    if let Err(e) = fs::create_dir_all(&dir).and_then(|()| fs::create_dir_all(&oracle)) {
        return vec![format!("{}: {e}", options.out.display())];
    }
    let mut errors = Vec::new();
    let sources = corpus::sources();
    for (name, signal) in &sources {
        let bytes = corpus::wav(signal);
        let hash = sha256(&bytes);
        if manifest.wav.get(*name) != Some(&hash) {
            errors.push(format!("{name}: its hash is {hash}, not corpus.ron's"));
        }
        if let Err(e) = fs::write(dir.join(name), bytes) {
            errors.push(format!("{name}: {e}"));
        }
    }
    for (name, ogg) in &manifest.ogg {
        let path = tool.join("corpus").join(name);
        let Ok(bytes) = fs::read(&path) else {
            errors.push(format!("{}: can't read it", path.display()));
            continue;
        };
        if sha256(&bytes) != ogg.sha256 {
            errors.push(format!("{name}: not the file corpus.ron pinned"));
        }
        if let Err(e) = fs::write(dir.join(name), &bytes) {
            errors.push(format!("{name}: {e}"));
        }
        if options.oracle {
            let source = name.replace(".ogg", ".wav");
            let source = sources.iter().find(|(n, _)| *n == source).map(|(_, s)| s);
            errors.extend(decode_oracle(&dir, &oracle, name, ogg, source, &manifest));
        }
    }
    errors
}

/// Runs the pinned decoder on `name` and holds what it makes to the manifest:
/// equal to the hash, and near enough to the lossy file's source.
fn decode_oracle(
    dir: &Path,
    oracle: &Path,
    name: &str,
    ogg: &OggFile,
    source: Option<&corpus::Signal>,
    manifest: &Manifest,
) -> Option<String> {
    let out = oracle.join(format!("{name}.pcm"));
    let ran = Command::new("oggdec")
        .args([
            "--quiet",
            "--raw",
            "--bits=16",
            "--endianness=0",
            "--sign=1",
        ])
        .arg("--output")
        .arg(&out)
        .arg(dir.join(name))
        .status();
    if !ran.is_ok_and(|status| status.success()) {
        return Some(format!(
            "{name}: `oggdec` ({}) didn't run",
            manifest.decoder
        ));
    }
    let bytes = fs::read(&out).ok()?;
    if sha256(&bytes) != ogg.decoded_sha256 {
        return Some(format!(
            "{name}: decoded to {}, not corpus.ron's: not the pinned decoder ({})",
            sha256(&bytes),
            manifest.decoder
        ));
    }
    let source = source?;
    let decoded = corpus::samples(&bytes);
    let snr = snr_db(&source.samples, &decoded);
    (snr < manifest.lossy_min_snr_db).then(|| {
        format!(
            "{name}: {snr:.1} dB from its source, under {} ({})",
            manifest.lossy_min_snr_db, manifest.encoder
        )
    })
}

/// How far `decoded` is from `source`, in dB of signal to noise.
fn snr_db(source: &[i16], decoded: &[i16]) -> f64 {
    let (mut signal, mut noise) = (0.0, 0.0);
    for (a, b) in source.iter().zip(decoded) {
        signal += f64::from(*a).powi(2);
        noise += (f64::from(*a) - f64::from(*b)).powi(2);
    }
    if noise == 0.0 {
        f64::INFINITY
    } else {
        10.0 * (signal / noise).log10()
    }
}

/// One cell of the matrix.
fn cell(platform: &str, check: &str, mandatory: bool, status: &str, detail: &str) -> Value {
    json!({
        "platform": platform,
        "check": check,
        "mandatory": mandatory,
        "status": status,
        "detail": detail,
    })
}

/// A verdict as a cell: passed when there are no problems.
fn verdict(platform: &str, check: &str, problems: &[String]) -> Value {
    let status = if problems.is_empty() {
        "passed"
    } else {
        "failed"
    };
    cell(platform, check, true, status, &problems.join("; "))
}

/// Holds the evidence under `dir` to the budget and writes `dir/matrix.json`.
fn gate(root: &Path, dir: &Path, revision: &str) -> Result<(), Vec<String>> {
    let tool = root.join(TOOL);
    let one = |e| vec![e];
    let budget: Budget = read_ron(&tool.join("budget.ron")).map_err(one)?;
    let plan: Plan = read_ron(&tool.join("scenarios.ron")).map_err(one)?;
    let hash = |name: &str| {
        fs::read(tool.join(name))
            .map(|bytes| sha256(&bytes))
            .map_err(|e| vec![format!("{name}: {e}")])
    };
    let pins = Pins {
        revision: revision.to_owned(),
        corpus: hash("corpus.ron")?,
        scenarios: hash("scenarios.ron")?,
    };
    let mut cells = decoder_cells(root, dir, &budget.correctness).map_err(one)?;
    cells.extend(mixer::correctness_cells(budget.mixer_memory));
    for (platform, contract) in &budget.platforms {
        match contract {
            Contract::Blocked(who) => {
                cells.push(cell(platform, "capture", false, "unsupported", who));
            }
            Contract::Captured | Contract::NewBackend => {
                cells.extend(platform_cells(dir, platform, &plan, &budget, &pins));
            }
        }
    }
    let matrix = json!({
        "schema": SCHEMA,
        "revision": revision,
        "budget_version": budget.version,
        "corpus_sha256": pins.corpus,
        "scenarios_sha256": pins.scenarios,
        "cells": cells,
    });
    let text = serde_json::to_string_pretty(&matrix).unwrap_or_default();
    fs::create_dir_all(dir).map_err(|e| vec![format!("{}: {e}", dir.display())])?;
    fs::write(dir.join("matrix.json"), &text).map_err(|e| vec![format!("matrix.json: {e}")])?;
    let failures = failures(&text);
    if failures.is_empty() {
        Ok(())
    } else {
        Err(failures)
    }
}

/// What a run's evidence must match to count.
struct Pins {
    revision: String,
    corpus: String,
    scenarios: String,
}

/// Every mandatory cell that didn't pass, one line each.
fn failures(matrix: &str) -> Vec<String> {
    let Ok(matrix) = serde_json::from_str::<Value>(matrix) else {
        return vec!["the matrix isn't JSON".to_owned()];
    };
    if matrix["schema"].as_u64() != Some(SCHEMA) {
        return vec![format!("the matrix's schema isn't {SCHEMA}")];
    }
    let Some(cells) = matrix["cells"].as_array() else {
        return vec!["the matrix has no cells".to_owned()];
    };
    if cells.is_empty() {
        return vec!["the matrix has no cells".to_owned()];
    }
    cells
        .iter()
        .filter(|cell| cell["mandatory"] != json!(false) && cell["status"] != "passed")
        .map(|cell| {
            format!(
                "{} {}: {}: {}",
                cell["platform"].as_str().unwrap_or("?"),
                cell["check"].as_str().unwrap_or("?"),
                cell["status"].as_str().unwrap_or("?"),
                cell["detail"].as_str().unwrap_or(""),
            )
        })
        .collect()
}

/// Whether `platform` has passed real evidence in a matrix: a port's prerequisite.
fn port_ready(matrix: &str, platform: &str) -> Result<(), String> {
    let matrix: Value = serde_json::from_str(matrix).map_err(|e| format!("the matrix: {e}"))?;
    if matrix["schema"].as_u64() != Some(SCHEMA) {
        return Err(format!("the matrix's schema isn't {SCHEMA}"));
    }
    let cells: Vec<&Value> = matrix["cells"]
        .as_array()
        .map_or_default(|cells| cells.iter().filter(|c| c["platform"] == platform).collect());
    let real = |cell: &&&Value| cell["status"] == "passed" && cell["check"] != "capture";
    if cells.iter().filter(real).count() == 0 {
        return Err(format!("{platform} has no passed capture evidence"));
    }
    let unmet: Vec<_> = cells
        .iter()
        .filter(|c| c["mandatory"] != json!(false) && c["status"] != "passed")
        .collect();
    if unmet.is_empty() {
        Ok(())
    } else {
        Err(format!("{platform} has {} unmet cells", unmet.len()))
    }
}

/// One platform's cells: stale evidence refused, every scenario in every run,
/// the runs against each other, the faults, and the performance.
fn platform_cells(
    dir: &Path,
    platform: &str,
    plan: &Plan,
    budget: &Budget,
    pins: &Pins,
) -> Vec<Value> {
    let tolerance = &budget.correctness;
    let base = dir.join(platform);
    let runs = run_dirs(&base);
    if runs.len() < 2 {
        let why = format!(
            "{} runs under {}, and it takes two",
            runs.len(),
            base.display()
        );
        return vec![cell(platform, "capture", true, "failed", &why)];
    }
    let mut backend = String::new();
    let mut environment = String::new();
    for run in &runs {
        let meta = read_meta(run);
        match meta.and_then(|m| stale(&m, pins).map(|()| m)) {
            Ok(meta) => {
                backend = meta.backend;
                environment = meta.environment.to_string();
            }
            Err(e) => {
                let why = format!("{}: {e}", run.display());
                return vec![cell(platform, "capture", true, "failed", &why)];
            }
        }
    }
    let oracle = |file: &str| oracle_samples(dir, file);
    let detail = format!("{backend}: {environment}");
    let mut cells = vec![cell(platform, "capture", true, "passed", &detail)];
    for scenario in &plan.scenarios {
        let holds = scenario
            .backends
            .as_ref()
            .is_none_or(|names| names.contains(&backend));
        if !holds {
            let name = format!("scenario:{}", scenario.name);
            cells.push(cell(platform, &name, false, "unsupported", &backend));
            continue;
        }
        cells.extend(scenario_cells(
            platform, scenario, &runs, &oracle, tolerance,
        ));
    }
    cells.extend(fault_cells(platform, plan, &runs[0], &oracle, tolerance));
    cells.extend(performance_cells(platform, &base, budget));
    cells.extend(speed_cells(platform, &base, budget));
    cells.extend(device_loss_cell(platform, &base, budget));
    cells.extend(device_move_cell(platform, &base, budget));
    cells.extend(pulse_latency_cell(platform, &base, budget));
    cells
}

/// The least a recording must have run before the moment a device-loss time counts
/// from, in milliseconds: a sink's first block is late, so a recording that starts at
/// or after that moment can't see the time the backend took.
const DEVICE_LOSS_LEAD_MS: f64 = 500.0;

/// Whether a backend came back when its device did, from `base/device-loss.json`: none
/// for a platform with no device to lose. Evidence that isn't there fails, and so does
/// a time on a clock that can't see it: the wall clock's (`clock: "wall"`), or a
/// recording's that ran [`DEVICE_LOSS_LEAD_MS`] before the moment it counts from
/// (`clock: "recording"`, `lead_ms`) on a backend that built its stream again
/// (`output.rebuilds`): one whose stream the server moved to another device itself
/// never saw the loss.
fn device_loss_cell(platform: &str, base: &Path, budget: &Budget) -> Option<Value> {
    let limit = budget.device_loss_ms.get(platform)?;
    let path = base.join("device-loss.json");
    let report: Value = fs::read_to_string(&path)
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default();
    let alive = report["still_running"] == json!(true);
    let heard = report["heard_ms"].as_f64();
    let seen = match report["clock"].as_str() {
        Some("wall") => true,
        // A stream the server moved itself never tested the backend: it must have
        // built its stream again.
        Some("recording") => {
            report["lead_ms"]
                .as_f64()
                .is_some_and(|ms| ms >= DEVICE_LOSS_LEAD_MS)
                && report["output"]["rebuilds"]
                    .as_u64()
                    .is_some_and(|rebuilds| rebuilds >= 1)
        }
        _ => false,
    };
    let status = if alive && seen && heard.is_some_and(|ms| ms <= *limit) {
        "passed"
    } else {
        "failed"
    };
    let detail = format!("{report} from {}, limit {limit} ms", path.display());
    Some(cell(platform, "device-loss", true, status, &detail))
}

/// Whether streamed music was heard on each endpoint the default moved to while it
/// played, from `base/device-move.json` (ticket 3365): none for a platform with no
/// limit. Each move is timed on the wall clock from the system's default naming the
/// new endpoint to its first sound there, and the music must still sound at the end
/// of the recording of it. Fewer than two moves, a move with an error, a probe that
/// ended early or a report that isn't there fails: evidence missing is never a pass.
fn device_move_cell(platform: &str, base: &Path, budget: &Budget) -> Option<Value> {
    let limit = budget.device_move_ms.get(platform)?;
    let path = base.join("device-move.json");
    let report: Value = fs::read_to_string(&path)
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default();
    let moves = report["moves"].as_array().map_or(&[][..], Vec::as_slice);
    let heard = |one: &Value| {
        one["error"].is_null()
            && one["heard_ms"].as_f64().is_some_and(|ms| ms <= *limit)
            && one["kept"] == json!(true)
    };
    let alive = report["still_running"] == json!(true) && report["error"].is_null();
    let status = if alive && moves.len() >= 2 && moves.iter().all(heard) {
        "passed"
    } else {
        "failed"
    };
    let detail = format!("{report} from {}, limit {limit} ms", path.display());
    Some(cell(platform, "device-move", true, status, &detail))
}

/// The least a play of `onset` under `PULSE_LATENCY_MSEC` must sound to be heard, in
/// milliseconds: its tone alone lasts a second, and a stream that stalls sounds none.
const PULSE_LATENCY_HEARD_MS: f64 = 800.0;

/// Whether a backend under each of the budget's `PULSE_LATENCY_MSEC` values was heard,
/// or said why it was silent, from `base/pulse-latency.jsonl` (ticket 3350): none for
/// a platform with no values. Silent with nothing said fails, and so does a value not
/// played or a play that failed: evidence missing is never a pass.
fn pulse_latency_cell(platform: &str, base: &Path, budget: &Budget) -> Option<Value> {
    let values = budget.pulse_latency_ms.get(platform)?;
    let path = base.join("pulse-latency.jsonl");
    let rows: Vec<Value> = fs::read_to_string(&path)
        .unwrap_or_default()
        .lines()
        .filter_map(|line| serde_json::from_str(line).ok())
        .collect();
    let mut problems = Vec::new();
    let mut said = Vec::new();
    for &ms in values {
        let Some(row) = rows.iter().find(|row| row["latency_ms"] == json!(ms)) else {
            problems.push(format!("{ms} ms: not played"));
            continue;
        };
        let heard = row["heard_ms"].as_f64().unwrap_or(0.0);
        let why = row["output"]["silent_because"].as_str();
        if !row["failed"].is_null() {
            problems.push(format!("{ms} ms: the play failed: {}", row["failed"]));
        } else if heard < PULSE_LATENCY_HEARD_MS {
            match why {
                Some(why) => said.push(format!("{ms} ms: silent, and said so: {why}")),
                None => problems.push(format!("{ms} ms: {heard:.0} ms heard, and nothing said")),
            }
        }
    }
    let status = if problems.is_empty() {
        "passed"
    } else {
        "failed"
    };
    let detail = format!(
        "{} from {}, heard at least {PULSE_LATENCY_HEARD_MS} ms or said why: {}",
        problems
            .iter()
            .chain(&said)
            .cloned()
            .collect::<Vec<_>>()
            .join("; "),
        path.display(),
        rows.iter()
            .map(|row| format!("{}: {} ms", row["latency_ms"], row["heard_ms"]))
            .collect::<Vec<_>>()
            .join(", "),
    );
    Some(cell(platform, "pulse-latency", true, status, &detail))
}

/// A new backend against the old on its platform, from `base/old-new.jsonl`: the same
/// workload in turn. Nothing here is equal work to the sample, so each metric has a
/// limit of its own, and a gap in the new one's recording is a failure. None for a
/// platform with no `old_new` row: no old backend to divide by (ticket 3942), and
/// `own` holds its speed.
fn old_new_cells(platform: &str, base: &Path, budget: &Budget) -> Vec<Value> {
    let Some(limits) = budget.old_new.get(platform) else {
        return Vec::new();
    };
    let path = base.join("old-new.jsonl");
    let rows: Vec<Value> = fs::read_to_string(&path)
        .unwrap_or_default()
        .lines()
        .filter_map(|line| serde_json::from_str(line).ok())
        .collect();
    if rows.is_empty() {
        let why = format!("no samples in {}", path.display());
        return vec![cell(platform, "old-new", true, "failed", &why)];
    }
    let side = |name: &str, metric: &str| -> Vec<f64> {
        rows.iter()
            .filter(|row| row["side"] == name)
            .filter_map(|row| row["metrics"][metric].as_f64())
            .collect()
    };
    // A stalled stream is heard as a gap is: the track stops while the rest plays on.
    let gaps: f64 = side("new", "underruns").iter().sum();
    let stalled: f64 = side("new", "stalled_frames").iter().sum();
    let status = if gaps == 0.0 && stalled == 0.0 && !side("new", "underruns").is_empty() {
        "passed"
    } else {
        "failed"
    };
    let stalls = stalls_of(rows.iter().filter(|row| row["side"] == "new"));
    let output = OutputSaid::of(rows.iter().filter(|row| row["side"] == "new"));
    let detail = gaps_detail(
        gaps,
        &side("new", "dry_callbacks"),
        &output,
        stalls.as_ref(),
    );
    let mut cells = vec![cell(platform, "old-new:underruns", true, status, &detail)];
    for (metric, limit) in limits {
        let (old, new) = paired(&rows, "old", "new", metric);
        let against = ratios(&old, &new);
        let detail = format!(
            "new against old: median ratio {:.3}, spread {:.3}, {} pairs, new {:.2}, old {:.2}",
            against.median,
            against.spread,
            against.pairs,
            median(&new),
            median(&old),
        );
        cells.push(cell(
            platform,
            &format!("old-new:{metric}"),
            true,
            judge(&against, *limit),
            &detail,
        ));
    }
    cells
}

/// The verdicts from `base/mixer.jsonl`; no budget for a platform is a failure.
fn mixer_speed_cells(platform: &str, base: &Path, budget: &Budget) -> Vec<Value> {
    let rows: Vec<Value> = fs::read_to_string(base.join("mixer.jsonl"))
        .unwrap_or_default()
        .lines()
        .filter_map(|line| serde_json::from_str(line).ok())
        .collect();
    match budget.mixer.get(platform) {
        Some(limit) => mixer::speed_cells(platform, &rows, *limit),
        None => vec![cell(platform, "mixer-share", true, "failed", "no budget")],
    }
}

/// The verdicts from `base/decoders.jsonl`; no budget for a platform is a failure. A
/// new backend's row, which has no old path to divide by, is judged on its share alone
/// (ticket 3942).
fn decoder_speed_cells(platform: &str, base: &Path, budget: &Budget) -> Vec<Value> {
    let path = base.join("decoders.jsonl");
    let rows: Vec<Value> = fs::read_to_string(&path)
        .unwrap_or_default()
        .lines()
        .filter_map(|line| serde_json::from_str(line).ok())
        .collect();
    let Some(limits) = budget.decoders.get(platform) else {
        return vec![cell(platform, "decoder-speed", true, "failed", "no budget")];
    };
    let new_backend = matches!(budget.platforms.get(platform), Some(Contract::NewBackend));
    if rows.is_empty() {
        let why = format!("no samples in {}", path.display());
        let check = if new_backend {
            "decoder-share"
        } else {
            "decoder-speed"
        };
        return vec![cell(platform, check, true, "failed", &why)];
    }
    decoders::speed_cells(platform, &rows, limits, !new_backend)
}

/// A platform's numbered runs, in order.
fn run_dirs(base: &Path) -> Vec<PathBuf> {
    let mut runs: Vec<PathBuf> = fs::read_dir(base)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.starts_with("run-"))
        })
        .collect();
    runs.sort();
    runs
}

fn read_meta(run: &Path) -> Result<Meta, String> {
    let text = fs::read_to_string(run.join("meta.json")).map_err(|e| format!("meta.json: {e}"))?;
    serde_json::from_str(&text).map_err(|e| format!("meta.json: {e}"))
}

/// Why a run's evidence no longer counts, if it doesn't.
fn stale(meta: &Meta, pins: &Pins) -> Result<(), String> {
    if meta.revision != pins.revision {
        return Err(format!(
            "stale: recorded at {}, not {}",
            meta.revision, pins.revision
        ));
    }
    if meta.corpus_sha256 != pins.corpus {
        return Err("stale: recorded with another corpus".to_owned());
    }
    if meta.scenarios_sha256 != pins.scenarios {
        return Err("stale: recorded with other scenarios".to_owned());
    }
    Ok(())
}

/// `file`'s expected samples: what the separate decoder made of an Ogg file,
/// the numbers themselves of a WAV.
fn oracle_samples(dir: &Path, file: &str) -> Option<Vec<i16>> {
    if Path::new(file).extension().is_some_and(|e| e == "ogg") {
        let bytes = fs::read(dir.join("oracle").join(format!("{file}.pcm"))).ok()?;
        return Some(corpus::samples(&bytes));
    }
    let sources = corpus::sources();
    let (_, signal) = sources.iter().find(|(name, _)| *name == file)?;
    Some(signal.samples.clone())
}

/// A scenario's recording and log in `run`.
fn read_run(run: &Path, scenario: &str) -> Result<(Recording, Log), String> {
    let pcm = run.join(format!("{scenario}.pcm"));
    let bytes = fs::read(&pcm).map_err(|e| format!("missing capture {}: {e}", pcm.display()))?;
    let text = fs::read_to_string(run.join(format!("{scenario}.jsonl")))
        .map_err(|e| format!("missing log of {scenario}: {e}"))?;
    Ok((Recording::new(&corpus::samples(&bytes)), parse_log(&text)?))
}

/// The probe's lines as a [`Log`]. A line that isn't JSON is a broken run.
fn parse_log(text: &str) -> Result<Log, String> {
    let mut log = Log::default();
    for line in text.lines() {
        let event: Value =
            serde_json::from_str(line).map_err(|e| format!("a malformed log line: {e}: {line}"))?;
        let text = event["text"].as_str().unwrap_or_default().to_owned();
        match event["event"].as_str() {
            Some("step") => log.steps.push((
                u32::try_from(event["at"].as_u64().unwrap_or(0)).unwrap_or(0),
                event["cue"].as_str().unwrap_or_default().to_owned(),
                event["secs"].as_f64().unwrap_or(0.0),
            )),
            Some("warn") => log.warnings.push(text),
            Some("failed") => log.failed = Some(text),
            Some("done") => log.done = true,
            Some("streams") => {
                log.stalls
                    .extend(
                        event["tracks"]
                            .as_array()
                            .into_iter()
                            .flatten()
                            .filter_map(|track| {
                                let stalled =
                                    track["stalled"].as_u64().filter(|frames| *frames > 0)?;
                                Some((track["track"].as_str()?.to_owned(), stalled))
                            }),
                    );
            }
            _ => {}
        }
    }
    Ok(log)
}

/// What a failed scenario's run adds when a stream stalled in it: a stall delays the
/// track for the rest of it, so everything after differs (ticket 3320).
fn stalls_note(run: &Path, log: &Log) -> Option<String> {
    if log.stalls.is_empty() {
        return None;
    }
    let stalled: Vec<String> = log
        .stalls
        .iter()
        .map(|(track, frames)| format!("{track} stalled {frames} frames"))
        .collect();
    let run = run.file_name().map_or_else(
        || run.display().to_string(),
        |name| name.to_string_lossy().into_owned(),
    );
    Some(format!(
        "in {run} the feeder fell behind: {}",
        stalled.join(", ")
    ))
}

/// A scenario against its expected signals in each run, and the runs against
/// each other.
fn scenario_cells(
    platform: &str,
    scenario: &Scenario,
    runs: &[PathBuf],
    oracle: &dyn Fn(&str) -> Option<Vec<i16>>,
    tolerance: &Tolerance,
) -> Vec<Value> {
    let name = &scenario.name;
    let mut problems = Vec::new();
    let mut recordings = Vec::new();
    for run in runs {
        match read_run(run, name) {
            Ok((recording, log)) => {
                let found = compare::check(
                    &scenario.expect,
                    scenario.end,
                    &recording,
                    &log,
                    oracle,
                    tolerance,
                );
                if !found.is_empty() {
                    problems.extend(stalls_note(run, &log));
                }
                problems.extend(found);
                recordings.push(recording);
            }
            Err(e) => problems.push(e),
        }
    }
    let mut cells = vec![verdict(platform, &format!("scenario:{name}"), &problems)];
    let silent = scenario
        .expect
        .iter()
        .any(|e| matches!(e, Expect::NoSignal));
    if !silent {
        cells.push(repeat_cell(platform, scenario, &recordings, tolerance));
    }
    cells
}

/// The first run against each other, away from where commands land.
fn repeat_cell(
    platform: &str,
    scenario: &Scenario,
    recordings: &[Recording],
    tolerance: &Tolerance,
) -> Value {
    let check = format!("repeat:{}", scenario.name);
    // Where a command lands, a sound ends by itself or a loop comes round: runs
    // may differ there, so a window across one says nothing.
    let mut edges: Vec<u32> = scenario.steps.iter().map(|step| step.at).collect();
    edges.extend(scenario.expect.iter().filter_map(|expect| match expect {
        Expect::Rise { at } | Expect::Fall { at } | Expect::Boundary { at } => Some(*at),
        _ => None,
    }));
    let [first, rest @ ..] = recordings else {
        return cell(platform, &check, true, "failed", "no recordings");
    };
    if rest.is_empty() {
        return cell(platform, &check, true, "failed", "one recording");
    }
    let mut worst = 0.0f64;
    for other in rest {
        match compare::repeat_difference(first, other, &edges, scenario.end, tolerance) {
            Ok(difference) => worst = worst.max(difference),
            Err(e) => return cell(platform, &check, true, "failed", &e),
        }
    }
    let detail = format!("{worst:.3} dB apart at worst");
    let status = if worst > tolerance.repeat_db {
        "failed"
    } else {
        "passed"
    };
    cell(platform, &check, true, status, &detail)
}

/// The faults: each must be caught, on a real recording of its scenario.
const FAULTS: [(&str, &str, Fault); 7] = [
    ("silent", "onset", Fault::Silence),
    ("channel", "onset", Fault::SwapChannels),
    ("rate", "wav_22k", Fault::WrongRate(1.06)),
    ("voice", "crossfade", Fault::Drop(2400, 2950)),
    ("loop", "loop", Fault::Drop(520, 1500)),
    ("clipping", "gain", Fault::Clip),
    ("marker", "onset", Fault::MissingMarker),
];

/// Whether the checks catch every fault in `run`'s recordings.
fn fault_cells(
    platform: &str,
    plan: &Plan,
    run: &Path,
    oracle: &dyn Fn(&str) -> Option<Vec<i16>>,
    tolerance: &Tolerance,
) -> Vec<Value> {
    FAULTS
        .iter()
        .map(|(name, scenario_name, fault)| {
            let check = format!("fault:{name}");
            let scenario = plan.scenarios.iter().find(|s| s.name == *scenario_name);
            let (Some(scenario), Ok((recording, log))) = (scenario, read_run(run, scenario_name))
            else {
                return cell(platform, &check, true, "failed", "no recording to break");
            };
            let judge = |recording: &Recording| {
                compare::check(
                    &scenario.expect,
                    scenario.end,
                    recording,
                    &log,
                    oracle,
                    tolerance,
                )
            };
            // Breaking what is already broken proves nothing.
            if let Some(already) = judge(&recording).first() {
                let why = format!("the recording to break isn't good: {already}");
                return cell(platform, &check, true, "failed", &why);
            }
            let caught = judge(&compare::inject(&recording, *fault, tolerance));
            if caught.is_empty() {
                cell(platform, &check, true, "failed", "the fault wasn't caught")
            } else {
                cell(platform, &check, true, "passed", &caught[0])
            }
        })
        .collect()
}

/// What a metric's paired ratios say.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Ratios {
    pub(crate) median: f64,
    pub(crate) spread: f64,
    pub(crate) pairs: usize,
}

/// The median and interquartile range of `after[i] / before[i]`.
pub(crate) fn ratios(before: &[f64], after: &[f64]) -> Ratios {
    let mut all: Vec<f64> = before
        .iter()
        .zip(after)
        .filter(|(a, _)| **a > 0.0)
        .map(|(a, b)| b / a)
        .collect();
    all.sort_by(f64::total_cmp);
    let at = |numerator: usize| {
        all.get((all.len().saturating_sub(1)) * numerator / 4)
            .copied()
    };
    Ratios {
        median: at(2).unwrap_or(0.0),
        spread: at(3).unwrap_or(0.0) - at(1).unwrap_or(0.0),
        pairs: all.len(),
    }
}

/// `passed`, `failed` or `inconclusive`, as a metric's ratios are to its limit.
pub(crate) fn judge(ratios: &Ratios, limit: Limit) -> &'static str {
    if ratios.pairs < MIN_PAIRS || ratios.spread > limit.max_spread {
        "inconclusive"
    } else if ratios.median > limit.max_ratio {
        "failed"
    } else {
        "passed"
    }
}

/// What an `underruns` cell says: the gaps a recording showed and whose they are.
/// Where the output counts the callbacks that found its buffer empty (`dry`, one
/// sample a run, ticket 3089), a gap with none isn't the output's. Where the feeder
/// counts each track's stalled frames (`stalls`, by track, ticket 3320), a stall is
/// the feeder's, a gap or not: the track stopped while the rest played on. A gap
/// that is neither's is the loopback's, or what the mix was given. Beside a gap, what
/// else the output said (`output`, ticket 3363) is named: a callback silent for the
/// mix's lock makes it the output's, and its device's overloads and its slowest
/// callback say whether the system ran it late.
fn gaps_detail(
    gaps: f64,
    dry: &[f64],
    output: &OutputSaid,
    stalls: Option<&BTreeMap<String, f64>>,
) -> String {
    let mut said = vec![format!("{gaps} gaps while everything played")];
    let times: f64 = dry.iter().sum();
    if gaps > 0.0 && output.silent > 0.0 {
        said.push(format!(
            "{} callbacks were silent for the mix's lock, so the output's",
            output.silent
        ));
    }
    if gaps > 0.0 && output.xruns > 0.0 {
        said.push(format!("its device ran late {} times", output.xruns));
    }
    if let Some(slowest) = output.slowest_ms.filter(|_| gaps > 0.0) {
        said.push(format!("its slowest callback ran {slowest:.2} ms"));
    }
    let output_clear = gaps > 0.0 && !dry.is_empty() && times == 0.0 && output.silent == 0.0;
    let stalled: Vec<String> = stalls
        .into_iter()
        .flatten()
        .filter(|(_, frames)| **frames > 0.0)
        .map(|(track, frames)| format!("{track} stalled {frames} frames"))
        .collect();
    if output_clear && stalls.is_none() {
        said.push("the output's buffer never ran dry, so not the output's".to_owned());
    } else if output_clear {
        said.push("the output's buffer never ran dry".to_owned());
    } else if !dry.is_empty() {
        said.push(format!("the output's buffer ran dry {times} times"));
    }
    if !stalled.is_empty() {
        said.push(format!("the feeder fell behind: {}", stalled.join(", ")));
    } else if stalls.is_some() && output_clear {
        said.push(
            "no stream stalled, so neither the output's nor the feeder's: the loopback, or the mix"
                .to_owned(),
        );
    } else if stalls.is_some() {
        said.push("no stream stalled".to_owned());
    }
    said.join("; ")
}

/// What the in-house output said over a cell's timings beside their gaps (ticket
/// 3363): its callbacks silent for the mix's lock and its device's overloads, summed,
/// and its slowest callback in milliseconds. Zero and `None` where no row says.
#[derive(Debug, Default)]
struct OutputSaid {
    silent: f64,
    xruns: f64,
    slowest_ms: Option<f64>,
}

impl OutputSaid {
    fn of<'a>(rows: impl IntoIterator<Item = &'a Value>) -> Self {
        let mut said = Self::default();
        for metrics in rows.into_iter().map(|row| &row["metrics"]) {
            said.silent += metrics["silent_callbacks"].as_f64().unwrap_or(0.0);
            said.xruns += metrics["xruns"].as_f64().unwrap_or(0.0);
            if let Some(took) = metrics["took_most_ms"].as_f64() {
                said.slowest_ms = Some(said.slowest_ms.map_or(took, |most| most.max(took)));
            }
        }
        said
    }
}

/// Each track's stalled frames over `rows`, the timings' rows, by track: `None` where
/// no row says (a backend whose feeder doesn't count them).
fn stalls_of<'a>(rows: impl IntoIterator<Item = &'a Value>) -> Option<BTreeMap<String, f64>> {
    let mut counted = false;
    let mut stalls = BTreeMap::new();
    for streams in rows.into_iter().filter_map(|row| row["streams"].as_array()) {
        counted = true;
        for track in streams {
            let name = track["track"].as_str().unwrap_or("a track").to_owned();
            *stalls.entry(name).or_insert(0.0) += track["stalled"].as_f64().unwrap_or(0.0);
        }
    }
    counted.then_some(stalls)
}

/// The performance verdicts from `base/perf.jsonl`: old against old, which
/// must pass, and old against a slowed old, which must not.
fn performance_cells(platform: &str, base: &Path, budget: &Budget) -> Vec<Value> {
    let path = base.join("perf.jsonl");
    let rows: Vec<Value> = fs::read_to_string(&path)
        .unwrap_or_default()
        .lines()
        .filter_map(|line| serde_json::from_str(line).ok())
        .collect();
    let Some(limits) = budget.performance.get(platform) else {
        return vec![cell(platform, "perf", true, "failed", "no budget")];
    };
    if rows.is_empty() {
        let why = format!("no samples in {}", path.display());
        return vec![cell(platform, "perf", true, "failed", &why)];
    }
    let side = |name: &str, metric: &str| -> Vec<f64> {
        rows.iter()
            .filter(|row| row["side"] == name)
            .filter_map(|row| row["metrics"][metric].as_f64())
            .collect()
    };
    // A count, not a ratio: a gap in either side is a gap, and so is a stalled
    // stream, which the other sounds playing on hide from the recording.
    let both = |metric: &str| -> Vec<f64> {
        ["a", "b"]
            .iter()
            .flat_map(|name| side(name, metric))
            .collect()
    };
    let underruns: f64 = both("underruns").iter().sum();
    let stalled: f64 = both("stalled_frames").iter().sum();
    let status = if underruns == 0.0 && stalled == 0.0 && !side("a", "underruns").is_empty() {
        "passed"
    } else {
        "failed"
    };
    let timed = || {
        rows.iter()
            .filter(|row| row["side"] == "a" || row["side"] == "b")
    };
    let stalls = stalls_of(timed());
    let output = OutputSaid::of(timed());
    let detail = gaps_detail(underruns, &both("dry_callbacks"), &output, stalls.as_ref());
    let mut cells = vec![cell(platform, "perf:underruns", true, status, &detail)];
    for (metric, limit) in limits {
        let (before, after) = paired(&rows, "a", "b", metric);
        let same = ratios(&before, &after);
        let status = judge(&same, *limit);
        let detail = format!(
            "median ratio {:.3}, spread {:.3}, {} pairs, median {:.2}",
            same.median,
            same.spread,
            same.pairs,
            median(&before),
        );
        cells.push(cell(
            platform,
            &format!("perf:{metric}"),
            true,
            status,
            &detail,
        ));
        if !limit.slows {
            continue;
        }
        let slowed = side("burn", metric);
        let (unslowed, burnt) = paired(&rows, "a", "burn", metric);
        let burned = ratios(&unslowed, &burnt);
        // Noise is `perf:`'s to judge: a slowdown has to show above the limit, and
        // as at least `MIN_SLOWDOWN` of the doubling injected.
        let caught = burned.pairs >= MIN_PAIRS
            && burned.median > limit.max_ratio
            && burned.median >= MIN_SLOWDOWN;
        let detail = format!(
            "with the injected slowdown: median ratio {:.3}, spread {:.3}; {}",
            burned.median,
            burned.spread,
            own_work(&slowed, &both(metric)),
        );
        let status = if caught { "passed" } else { "failed" };
        cells.push(cell(
            platform,
            &format!("slowdown:{metric}"),
            true,
            status,
            &detail,
        ));
    }
    cells
}

/// What a `slowdown:` cell says of the slowed runs' own work: the median of `slowed`
/// without its doubling, against the median of `others`, the runs with none (ticket
/// 4044). The probe doubles a phase by spinning as long again, so a doubling read as
/// less than `MIN_SLOWDOWN` is either noise in the pairs or slowed runs that did their
/// own work faster: quad-snd's macOS Ogg decodes, whose sounds the audio thread
/// freed in the spin rather than during them, did it in 0.876 of the time.
fn own_work(slowed: &[f64], others: &[f64]) -> String {
    let others = median(others);
    if slowed.is_empty() || others <= 0.0 {
        return "no slowed runs to weigh".to_owned();
    }
    format!(
        "the slowed runs' own work {:.3} of the others'",
        median(slowed) / INJECTED / others
    )
}

/// A new backend's limits of its own (ticket 3942), from `base/perf.jsonl`'s sides
/// `a` and `b` pooled, the runs `performance_cells` judges against each other: its
/// memory and latency at most `max` in their own unit, and its CPU at most
/// `max_ratio` of the reference workload's, run in the same pairs, as a runner's
/// speed moves both. Past `max_spread` a verdict is inconclusive, and CI measures it
/// again. No row for the platform, no samples or no reference fails.
fn own_cells(platform: &str, base: &Path, budget: &Budget) -> Vec<Value> {
    let Some(limits) = budget.own.get(platform) else {
        return vec![cell(platform, "own", true, "failed", "no budget")];
    };
    let path = base.join("perf.jsonl");
    let rows: Vec<Value> = fs::read_to_string(&path)
        .unwrap_or_default()
        .lines()
        .filter_map(|line| serde_json::from_str(line).ok())
        .collect();
    if rows.is_empty() {
        let why = format!("no samples in {}", path.display());
        return vec![cell(platform, "own", true, "failed", &why)];
    }
    limits
        .iter()
        .map(|(metric, own)| {
            let (status, detail) = own_verdict(&rows, metric, *own);
            cell(platform, &format!("own:{metric}"), true, status, &detail)
        })
        .collect()
}

/// One metric's verdict of [`own_cells`], and what it says.
fn own_verdict(rows: &[Value], metric: &str, own: Own) -> (&'static str, String) {
    let runs = |side: &str| own_runs(rows, side, metric);
    let timed: Vec<(u64, f64)> = runs("a").into_iter().chain(runs("b")).collect();
    if timed.is_empty() {
        return ("failed", format!("no samples of {metric}"));
    }
    match (own, metric == OWN_RATIO) {
        (
            Own::Ratio {
                max_ratio,
                max_spread,
            },
            true,
        ) => {
            let reference = runs("reference");
            if reference.is_empty() {
                return ("failed", "no reference runs to divide by".to_owned());
            }
            let ratios = over_reference(&timed, &reference);
            let values: Vec<f64> = timed.iter().map(|(_, value)| *value).collect();
            let against: Vec<f64> = reference.iter().map(|(_, value)| *value).collect();
            let (middle, spread) = (median(&ratios), relative_spread(&ratios));
            let detail = format!(
                "median {middle:.3} of the reference's, spread {spread:.3}, {} runs; \
                 {:.2} against {:.2}; limits {max_ratio} and {max_spread}",
                ratios.len(),
                median(&values),
                median(&against),
            );
            let status = judge_own(ratios.len(), middle, spread, max_ratio, max_spread);
            (status, detail)
        }
        (Own::Absolute { max, max_spread }, false) => {
            let values: Vec<f64> = timed.iter().map(|(_, value)| *value).collect();
            let (middle, spread) = (median(&values), relative_spread(&values));
            let detail = format!(
                "median {middle:.2}, spread {spread:.3}, {} runs; limits {max} and {max_spread}",
                values.len(),
            );
            (
                judge_own(values.len(), middle, spread, max, max_spread),
                detail,
            )
        }
        (Own::Ratio { .. }, false) => (
            "failed",
            format!("the budget holds {metric} to `max_ratio`: it is held in its own unit, `max`"),
        ),
        (Own::Absolute { .. }, true) => (
            "failed",
            format!(
                "the budget holds {metric} to `max`: it moves with the runner, so `max_ratio` \
                 over the reference"
            ),
        ),
    }
}

/// `metric`'s values of the sides `before` and `after` in `rows`, matched by their
/// `pair`: only the pairs whose runs on both sides hold it, in `before`'s order. A run
/// with no value, such as a timing whose marker went unheard (ticket 4227), leaves its
/// pair out of both sides, never shifting every pair after it onto another's runs.
fn paired(rows: &[Value], before: &str, after: &str, metric: &str) -> (Vec<f64>, Vec<f64>) {
    paired_by(rows, before, after, |row| row["metrics"][metric].as_f64())
}

/// [`paired`], each run's value read by `value`.
fn paired_by(
    rows: &[Value],
    before: &str,
    after: &str,
    value: impl Fn(&Value) -> Option<f64>,
) -> (Vec<f64>, Vec<f64>) {
    let runs = |side: &str| -> Vec<(u64, f64)> {
        rows.iter()
            .filter(|row| row["side"] == side)
            .filter_map(|row| Some((row["pair"].as_u64()?, value(row)?)))
            .collect()
    };
    let later = runs(after);
    runs(before)
        .into_iter()
        .filter_map(|(pair, earlier)| {
            let (_, other) = later.iter().find(|(p, _)| *p == pair)?;
            Some((earlier, *other))
        })
        .unzip()
}

/// The runs of `side` in `perf.jsonl`'s `rows` that hold `metric`: each its pair and
/// its value.
fn own_runs(rows: &[Value], side: &str, metric: &str) -> Vec<(u64, f64)> {
    rows.iter()
        .filter(|row| row["side"] == side)
        .filter_map(|row| Some((row["pair"].as_u64()?, row["metrics"][metric].as_f64()?)))
        .collect()
}

/// Each of the `timed` runs over the `reference` run of its own pair.
fn over_reference(timed: &[(u64, f64)], reference: &[(u64, f64)]) -> Vec<f64> {
    timed
        .iter()
        .filter_map(|(pair, value)| {
            let (_, against) = reference.iter().find(|(p, _)| p == pair)?;
            (*against > 0.0).then(|| value / against)
        })
        .collect()
}

/// `passed`, `failed` or `inconclusive`, as an `own` median and spread are to their
/// limits: too few runs or too wide a spread says nothing.
fn judge_own(runs: usize, median: f64, spread: f64, max: f64, max_spread: f64) -> &'static str {
    if runs < 2 * MIN_PAIRS || spread > max_spread {
        "inconclusive"
    } else if median > max {
        "failed"
    } else {
        "passed"
    }
}

/// The interquartile range of `values` over their [`median`], its quartiles taken as
/// [`ratios`] takes them: how far apart the middle half lies, as a share of the
/// middle. Infinite with no middle to share.
fn relative_spread(values: &[f64]) -> f64 {
    let mut sorted = values.to_vec();
    sorted.sort_by(f64::total_cmp);
    let at = |numerator: usize| {
        sorted
            .get((sorted.len().saturating_sub(1)) * numerator / 4)
            .copied()
            .unwrap_or(0.0)
    };
    let middle = median(values);
    if middle > 0.0 {
        (at(3) - at(1)) / middle
    } else {
        f64::INFINITY
    }
}

fn median(values: &[f64]) -> f64 {
    let mut sorted = values.to_vec();
    sorted.sort_by(f64::total_cmp);
    sorted.get(sorted.len() / 2).copied().unwrap_or(0.0)
}
