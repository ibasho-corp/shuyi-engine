//! Ticket 2904's harness: one workload ([`scenario`]) over several stores,
//! each a [`Candidate`], so the determinism test (`tests/determinism.rs`)
//! and the bench (`src/bin/bench.rs`) run every candidate the same way.
//!
//! Without the `std` feature the library is `no_std` + `alloc`: building
//! it for `thumbv7em-none-eabihf` with one candidate's feature is that
//! candidate's rule-3 probe (README.md).

#![cfg_attr(not(feature = "std"), no_std)]

extern crate alloc;

pub mod scenario;

#[cfg(feature = "arena")]
pub mod arena;
#[cfg(feature = "bevy")]
pub mod bevy_store;
#[cfg(feature = "hecs")]
pub mod hecs_store;
#[cfg(feature = "own")]
pub mod own;
#[cfg(feature = "sketches")]
pub mod sketches;

#[cfg(feature = "std")]
use alloc::string::String;

use serde::Serialize;

pub use scenario::Dump;

/// A store running the workload. Every method is deterministic: the same
/// calls give the same answers on every run and platform.
pub trait Candidate: Sized {
    /// Its name in the test's messages, the bench's table and its entry
    /// in `golden/hashes.ron`.
    const NAME: &'static str;

    /// A world of `units` units at tick 0 ([`scenario::start`]).
    fn new(seed: u64, units: usize) -> Self;

    /// One step: tick, churn, move, collide, count ([`scenario`]).
    fn step(&mut self);

    /// The canonical dump: every unit's components sorted by
    /// [`scenario::Unit`], and the resources. Two candidates agree on the
    /// game when their dumps are equal. (`&mut` because some stores query
    /// through `&mut`.)
    fn canonical(&mut self) -> Dump;

    /// The hash of what the store holds, in its own iteration order and
    /// with its own entity ids (use [`raw`]): whether the order and the
    /// ids are themselves deterministic. It need not equal another
    /// candidate's.
    fn raw_hash(&mut self) -> u64;

    /// The world as readable text (RON through serde), between steps and
    /// after at least one ([`scenario`]'s last paragraph).
    #[cfg(feature = "std")]
    fn to_text(&mut self) -> String;

    /// The world [`Candidate::to_text`] wrote, or why it can't be read.
    /// Stepping on from it gives the same canonical hashes as stepping on
    /// from the world that wrote it.
    #[cfg(feature = "std")]
    fn from_text(text: &str) -> Result<Self, String>;
}

/// The `state_hash` of `value` (FNV-1a over serde, `shuyi_core::hash`), as
/// a plain `u64`.
pub fn raw<T: Serialize + ?Sized>(value: &T) -> u64 {
    match shuyi_core::state_hash(value) {
        Ok(hash) => hash.0,
        // The harness's own types never refuse to serialize.
        Err(error) => panic!("{error}"),
    }
}

/// `value` as pretty RON, lines ended by a line feed on every system: the
/// engine's one RON writer (`shuyi_assets::ron`, ticket 3575). Every
/// candidate's `to_text` and the golden file go through it.
#[cfg(feature = "std")]
pub fn to_ron<T: Serialize + ?Sized>(value: &T) -> String {
    match shuyi_assets::ron::to_string_pretty(value, shuyi_assets::ron::pretty_config()) {
        Ok(text) => text,
        // The harness's own types never refuse to serialize.
        Err(error) => panic!("{error}"),
    }
}

/// The canonical hash of a dump: the one every candidate must agree on.
pub fn canonical_hash(dump: &Dump) -> u64 {
    raw(dump)
}

/// Something done once per enabled candidate ([`each_candidate`]).
pub trait Visit {
    /// Does it for candidate `C`.
    fn visit<C: Candidate>(&mut self);
}

/// Calls `visitor` once for each candidate whose feature is on, the arena
/// first (it is the reference). The one list of candidates: the test and
/// the bench go through it.
pub fn each_candidate<V: Visit>(visitor: &mut V) {
    #[cfg(feature = "arena")]
    visitor.visit::<arena::ArenaWorld>();
    #[cfg(feature = "hecs")]
    visitor.visit::<hecs_store::HecsWorld>();
    #[cfg(feature = "bevy")]
    visitor.visit::<bevy_store::BevyWorld>();
    #[cfg(feature = "parallel")]
    visitor.visit::<bevy_store::BevyParallelWorld>();
    #[cfg(feature = "own")]
    visitor.visit::<own::OwnWorld>();
    let _ = visitor;
}
