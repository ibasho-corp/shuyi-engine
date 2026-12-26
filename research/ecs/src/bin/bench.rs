//! Rule 7 of ticket 2904: how long one step takes, for every enabled
//! candidate, at 1 000 and 10 000 units. Run it in release:
//!
//! ```text
//! cargo run --release --manifest-path research/ecs/Cargo.toml --features hecs,bevy,own --bin bench
//! cargo run --release --manifest-path research/ecs/Cargo.toml --features hecs,bevy,own,parallel --bin bench -- --json bench.json
//! ```
//!
//! Each world is built (not timed), stepped `--warmup` times, then timed
//! over `--runs` runs of `--steps` steps; the table gives the median run's
//! time per step, and the fastest and slowest. Options: `--units 1000,10000`,
//! `--steps 100`, `--runs 9`, `--warmup 50`, `--json <path>` (the table as
//! JSON too).

use std::fmt::Write as _;
use std::hint::black_box;
use std::time::Instant;

use shuyi_ecs_research::{Candidate, Visit, canonical_hash, each_candidate};

/// The bench's options.
struct Options {
    units: Vec<usize>,
    steps: u32,
    runs: usize,
    warmup: u32,
    json: Option<String>,
}

impl Options {
    fn parse() -> Result<Self, String> {
        let mut options = Self {
            units: vec![1_000, 10_000],
            steps: 100,
            runs: 9,
            warmup: 50,
            json: None,
        };
        let mut args = std::env::args().skip(1);
        while let Some(flag) = args.next() {
            let value = args.next().ok_or_else(|| format!("{flag} needs a value"))?;
            let number = |value: &str| {
                value
                    .parse::<u32>()
                    .map_err(|error| format!("{flag} {value}: {error}"))
            };
            match flag.as_str() {
                "--units" => {
                    options.units = value
                        .split(',')
                        .map(|units| number(units).map(|units| units as usize))
                        .collect::<Result<_, _>>()?;
                }
                "--steps" => options.steps = number(&value)?.max(1),
                "--runs" => options.runs = number(&value)?.max(1) as usize,
                "--warmup" => options.warmup = number(&value)?,
                "--json" => options.json = Some(value),
                _ => return Err(format!("unknown option {flag}")),
            }
        }
        Ok(options)
    }
}

/// One line of the table, in nanoseconds per step.
struct Line {
    candidate: &'static str,
    units: usize,
    median: u128,
    fastest: u128,
    slowest: u128,
}

struct Bench<'a> {
    options: &'a Options,
    lines: Vec<Line>,
}

impl Visit for Bench<'_> {
    fn visit<C: Candidate>(&mut self) {
        let Options {
            steps,
            runs,
            warmup,
            ..
        } = *self.options;
        for &units in &self.options.units {
            let mut world = C::new(2904, units);
            for _ in 0..warmup {
                world.step();
            }
            let mut per_step: Vec<u128> = (0..runs)
                .map(|_| {
                    let started = Instant::now();
                    for _ in 0..steps {
                        world.step();
                    }
                    started.elapsed().as_nanos() / u128::from(steps)
                })
                .collect();
            black_box(canonical_hash(&world.canonical()));
            per_step.sort_unstable();
            self.lines.push(Line {
                candidate: C::NAME,
                units,
                median: per_step[per_step.len() / 2],
                fastest: per_step[0],
                slowest: per_step[per_step.len() - 1],
            });
        }
    }
}

fn micros(nanos: u128) -> String {
    format!("{}.{:03}", nanos / 1_000, nanos % 1_000)
}

fn main() {
    let options = match Options::parse() {
        Ok(options) => options,
        Err(error) => {
            eprintln!("bench: {error}");
            std::process::exit(2);
        }
    };
    if cfg!(debug_assertions) {
        eprintln!("bench: a debug build; run it with --release for numbers that mean anything");
    }
    let mut bench = Bench {
        options: &options,
        lines: Vec::new(),
    };
    each_candidate(&mut bench);

    println!(
        "{} steps a run, {} runs, {} warm-up steps; microseconds per step",
        options.steps, options.runs, options.warmup
    );
    println!(
        "| {:<14} | {:>6} | {:>10} | {:>10} | {:>10} |",
        "candidate", "units", "median", "fastest", "slowest"
    );
    println!(
        "|{:-<16}|{:->8}|{:->12}|{:->12}|{:->12}|",
        "", "", "", "", ""
    );
    for line in &bench.lines {
        println!(
            "| {:<14} | {:>6} | {:>10} | {:>10} | {:>10} |",
            line.candidate,
            line.units,
            micros(line.median),
            micros(line.fastest),
            micros(line.slowest)
        );
    }

    if let Some(path) = &options.json {
        let mut json = String::from("[\n");
        for (k, line) in bench.lines.iter().enumerate() {
            let comma = if k + 1 < bench.lines.len() { "," } else { "" };
            let _ = writeln!(
                json,
                "  {{\"candidate\": \"{}\", \"units\": {}, \"steps\": {}, \"runs\": {}, \"median_ns\": {}, \"fastest_ns\": {}, \"slowest_ns\": {}}}{comma}",
                line.candidate,
                line.units,
                options.steps,
                options.runs,
                line.median,
                line.fastest,
                line.slowest
            );
        }
        json.push_str("]\n");
        if let Err(error) = std::fs::write(path, json) {
            eprintln!("bench: {path}: {error}");
            std::process::exit(1);
        }
    }
}
