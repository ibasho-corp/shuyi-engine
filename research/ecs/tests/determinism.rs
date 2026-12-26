//! Rules 1 and 2 of ticket 2904 for every enabled candidate:
//!
//! - two runs from one seed give the same canonical and raw hashes, step
//!   by step, through churns (despawns, respawns, archetype moves);
//! - every candidate's canonical hashes equal the arena's (the stores
//!   agree on the game);
//! - a world written as text and read back hashes the same, and steps on
//!   to the same hashes as the world that wrote it;
//! - the hashes equal the checked-in `golden/hashes.ron`, so the
//!   native run and CI's run on wasm32 (the `determinism` job) are
//!   compared. `ECS_GOLDEN_WRITE=1` rewrites the files instead.
//!
//! Each test runs every candidate and reports every failure at the end, so
//! one failing candidate doesn't hide another (a panic aborts the whole
//! test program on wasm32).

use std::collections::BTreeMap;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use shuyi_ecs_research::arena::ArenaWorld;
use shuyi_ecs_research::{Candidate, Visit, canonical_hash, each_candidate};

/// The world every test runs. Small, so the run on wasm32 stays quick;
/// 200 steps hold 20 churns.
const SEED: u64 = 2904;
const UNITS: usize = 300;
const STEPS: usize = 200;

/// Where a world is written as text and read back (after at least one
/// step, the scenario's rule), and how far both then step on.
const SAVE_AT: [usize; 3] = [1, 37, 120];
const STEP_ON: usize = 40;

/// The canonical and raw hashes after each step, tick 0 first.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Hashes {
    canonical: Vec<String>,
    raw: Vec<String>,
}

fn hex(hash: u64) -> String {
    format!("{hash:016x}")
}

fn run<C: Candidate>() -> Hashes {
    let mut world = C::new(SEED, UNITS);
    let mut hashes = Hashes {
        canonical: Vec::with_capacity(STEPS + 1),
        raw: Vec::with_capacity(STEPS + 1),
    };
    for step in 0..=STEPS {
        if step > 0 {
            world.step();
        }
        hashes
            .canonical
            .push(hex(canonical_hash(&world.canonical())));
        hashes.raw.push(hex(world.raw_hash()));
    }
    hashes
}

/// The first index where two lists part, if they do.
fn parting(a: &[String], b: &[String]) -> Option<usize> {
    a.iter()
        .zip(b)
        .position(|(x, y)| x != y)
        .or_else(|| (a.len() != b.len()).then(|| a.len().min(b.len())))
}

/// Panics with every failure, if there is one.
fn report(failures: &[String]) {
    assert!(failures.is_empty(), "\n{}", failures.join("\n"));
}

#[test]
fn two_runs_from_one_seed_give_the_same_hashes() {
    struct Twice(Vec<String>);
    impl Visit for Twice {
        fn visit<C: Candidate>(&mut self) {
            let (first, second) = (run::<C>(), run::<C>());
            if let Some(step) = parting(&first.canonical, &second.canonical) {
                self.0.push(format!(
                    "{}: the canonical hashes part at step {step}",
                    C::NAME
                ));
            }
            if let Some(step) = parting(&first.raw, &second.raw) {
                self.0
                    .push(format!("{}: the raw hashes part at step {step}", C::NAME));
            }
        }
    }
    let mut twice = Twice(Vec::new());
    each_candidate(&mut twice);
    report(&twice.0);
}

#[test]
fn every_candidate_agrees_with_the_arena() {
    struct Agree {
        arena: Hashes,
        failures: Vec<String>,
    }
    impl Visit for Agree {
        fn visit<C: Candidate>(&mut self) {
            let own = run::<C>();
            if let Some(step) = parting(&self.arena.canonical, &own.canonical) {
                self.failures.push(format!(
                    "{}: its canonical hashes part from the arena's at step {step}",
                    C::NAME
                ));
            }
        }
    }
    let mut agree = Agree {
        arena: run::<ArenaWorld>(),
        failures: Vec::new(),
    };
    each_candidate(&mut agree);
    report(&agree.failures);
}

/// The workload does what it is for: units despawn and respawn, `Heavy`
/// is inserted after the start (an archetype move, `Added`), velocities
/// are written (`Changed`), and units collide.
#[test]
fn the_workload_exercises_churn_markers_and_collisions() {
    let mut world = ArenaWorld::new(SEED, UNITS);
    let (mut fresh_after_start, mut turned, mut toggled_off) = (0, 0, false);
    let mut heavy_before = None;
    for _ in 0..STEPS {
        world.step();
        let dump = world.canonical();
        assert_eq!(
            dump.rows.len(),
            UNITS,
            "a churn spawns as many as it despawns"
        );
        if dump.clock.tick > 1 {
            fresh_after_start += dump.tally.fresh_heavy;
        }
        turned += dump.tally.turned;
        if let Some(before) = heavy_before {
            // now = before - removed + inserted
            toggled_off |= dump.tally.heavy < before + dump.tally.fresh_heavy;
        }
        heavy_before = Some(dump.tally.heavy);
    }
    let dump = world.canonical();
    let spawned_later = dump.next_unit.0 as usize - UNITS;
    assert!(spawned_later > UNITS / 10, "only {spawned_later} respawns");
    assert!(fresh_after_start > 0, "no Heavy inserted after the start");
    assert!(toggled_off, "no Heavy ever removed or despawned");
    assert!(turned > 0, "no velocity written");
    assert!(dump.tally.hits > 0, "no collision");
    assert!(
        dump.tally.heavy > 0 && (dump.tally.heavy as usize) < UNITS,
        "Heavy filters nothing"
    );
}

/// One candidate's text round trip at tick `at`, or what went wrong.
fn round_trip<C: Candidate>(at: usize) -> Result<(), String> {
    let mut original = C::new(SEED, UNITS);
    for _ in 0..at {
        original.step();
    }
    let text = original.to_text();
    let mut loaded = C::from_text(&text).map_err(|error| format!("does not read back: {error}"))?;
    for step in 0..=STEP_ON {
        if step > 0 {
            original.step();
            loaded.step();
        }
        let (want, got) = (original.canonical(), loaded.canonical());
        if want != got {
            return Err(format!(
                "{} steps on from the text, its world parts from the original's",
                step
            ));
        }
    }
    Ok(())
}

#[test]
fn a_world_read_back_from_its_text_steps_on_the_same() {
    struct Text(Vec<String>);
    impl Visit for Text {
        fn visit<C: Candidate>(&mut self) {
            for at in SAVE_AT {
                if let Err(why) = round_trip::<C>(at) {
                    self.0
                        .push(format!("{}: written at tick {at}: {why}", C::NAME));
                }
            }
        }
    }
    let mut text = Text(Vec::new());
    each_candidate(&mut text);
    report(&text.0);
}

/// Whether `C`'s world read back from its text at tick `at` keeps the
/// store's own ids and order: its raw hash equals the original's at the
/// load and for `STEP_ON` steps after.
fn raw_round_trip<C: Candidate>(at: usize, failures: &mut Vec<String>) {
    let mut original = C::new(SEED, UNITS);
    for _ in 0..at {
        original.step();
    }
    let mut loaded = match C::from_text(&original.to_text()) {
        Ok(loaded) => loaded,
        Err(error) => {
            failures.push(format!("{}: does not read back: {error}", C::NAME));
            return;
        }
    };
    for step in 0..=STEP_ON {
        if step > 0 {
            original.step();
            loaded.step();
        }
        if original.raw_hash() != loaded.raw_hash() {
            failures.push(format!(
                "{}: written at tick {at}, {step} steps on its raw hash parts from the original's",
                C::NAME
            ));
            return;
        }
    }
}

/// The arena and our own ECS keep their ids and iteration order through a
/// save and a load (`docs/research/ecs.md`, rule 1; ADR-0189 §3): their
/// text holds the allocator and the order. `bevy_ecs`'s doesn't, and
/// `hecs`'s raw hash holds change ticks its text leaves out
/// (`hecs_store::text`'s own test checks its ids and order).
#[test]
fn the_arena_and_our_own_keep_their_ids_and_order_through_their_text() {
    let mut failures = Vec::new();
    for at in SAVE_AT {
        raw_round_trip::<ArenaWorld>(at, &mut failures);
        #[cfg(feature = "own")]
        raw_round_trip::<shuyi_ecs_research::own::OwnWorld>(at, &mut failures);
    }
    report(&failures);
}

/// `golden/hashes.ron`: the canonical hashes every candidate gives (the arena's),
/// and each candidate's own raw hashes, after each step, tick 0 first.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Golden {
    seed: u64,
    units: usize,
    steps: usize,
    canonical: Vec<String>,
    raw: BTreeMap<String, Vec<String>>,
}

/// The golden file, as it was when the test was compiled: read with
/// `include_str!`, so the run on wasm32 needs no file system.
const GOLDEN: &str = include_str!("../golden/hashes.ron");

fn golden_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("golden")
        .join("hashes.ron")
}

#[test]
fn the_hashes_equal_the_golden_file() {
    struct Raw(BTreeMap<String, Vec<String>>);
    impl Visit for Raw {
        fn visit<C: Candidate>(&mut self) {
            self.0.insert(C::NAME.to_string(), run::<C>().raw);
        }
    }
    let mut raw = Raw(BTreeMap::new());
    each_candidate(&mut raw);
    let got = Golden {
        seed: SEED,
        units: UNITS,
        steps: STEPS,
        canonical: run::<ArenaWorld>().canonical,
        raw: raw.0,
    };

    if std::env::var_os("ECS_GOLDEN_WRITE").is_some_and(|value| value == "1") {
        // Keeps the raw hashes of the candidates not built this time.
        let path = golden_path();
        let mut written = got;
        if let Ok(old) = std::fs::read_to_string(&path)
            .map_err(|error| error.to_string())
            .and_then(|text| ron::from_str::<Golden>(&text).map_err(|e| e.to_string()))
        {
            for (name, hashes) in old.raw {
                written.raw.entry(name).or_insert(hashes);
            }
        }
        if let Err(error) = std::fs::write(&path, shuyi_ecs_research::to_ron(&written) + "\n") {
            panic!("{}: {error}", path.display());
        }
        return;
    }

    let want: Golden = match ron::from_str(GOLDEN) {
        Ok(want) => want,
        Err(error) => {
            panic!("golden/hashes.ron can't be read ({error}); ECS_GOLDEN_WRITE=1 writes it")
        }
    };
    let mut failures = Vec::new();
    if (want.seed, want.units, want.steps) != (got.seed, got.units, got.steps) {
        failures.push(
            "golden/hashes.ron is of another world; ECS_GOLDEN_WRITE=1 writes it".to_string(),
        );
    }
    if let Some(step) = parting(&want.canonical, &got.canonical) {
        failures.push(format!(
            "the canonical hashes part from golden/hashes.ron's at step {step}"
        ));
    }
    for (name, hashes) in &got.raw {
        match want.raw.get(name) {
            None => failures.push(format!(
                "{name}: no raw hashes in golden/hashes.ron; ECS_GOLDEN_WRITE=1 writes them"
            )),
            Some(want) => {
                if let Some(step) = parting(want, hashes) {
                    failures.push(format!(
                        "{name}: the raw hashes part from golden/hashes.ron's at step {step}"
                    ));
                }
            }
        }
    }
    report(&failures);
}
