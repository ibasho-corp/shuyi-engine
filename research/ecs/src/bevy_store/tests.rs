//! The multi-threaded executor and `par_iter_mut` change nothing: many
//! runs of [`BevyParallelWorld`] give the canonical and raw hashes of one
//! run of [`BevyWorld`], step by step.

use alloc::vec::Vec;

use super::{BevyParallelWorld, BevyWorld};
use crate::{Candidate, canonical_hash};

/// Enough units that `par_iter_mut` splits them into batches, and steps
/// that hold several churns.
const SEED: u64 = 2904;
const UNITS: usize = 2_000;
const STEPS: usize = 60;
const RUNS: usize = 20;

fn hashes<C: Candidate>() -> Vec<(u64, u64)> {
    let mut world = C::new(SEED, UNITS);
    (0..=STEPS)
        .map(|step| {
            if step > 0 {
                world.step();
            }
            (canonical_hash(&world.canonical()), world.raw_hash())
        })
        .collect()
}

#[test]
fn the_parallel_schedule_gives_the_single_threaded_hashes_every_run() {
    let single = hashes::<BevyWorld>();
    for run in 0..RUNS {
        let parallel = hashes::<BevyParallelWorld>();
        if let Some(step) = single.iter().zip(&parallel).position(|(a, b)| a != b) {
            panic!(
                "run {run}: the parallel world parts from the single-threaded one at step {step}"
            );
        }
    }
}
