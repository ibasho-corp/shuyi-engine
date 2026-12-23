//! What [`Arrivals`] says for nothing, part and all arrived, and for a
//! source that failed, over a pack whose bytes arrive in parts.

use alloc::format;
use core::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use shuyi_assets::bundle::{Bundle, Layer};
use shuyi_assets::format::Formats;
use shuyi_assets::pack::{Bake, InMemory, Index, Source, SourceError};
use shuyi_ui::toy::Toy;

use super::*;

/// A pack as a page streams it: its first `filled` bytes have arrived, and
/// once `failed` the rest never will.
pub(crate) struct Streaming {
    bytes: &'static [u8],
    filled: AtomicU64,
    failed: AtomicBool,
}

impl Streaming {
    /// The pack `bytes`, baked with `stamp`, its index alone arrived; and a
    /// layer `files` over it.
    pub(crate) fn of(bytes: Vec<u8>, stamp: &str) -> (&'static Self, Layer) {
        let bytes: &'static [u8] = bytes.leak();
        let index = Index::read(bytes, stamp).unwrap_or_else(|e| panic!("{e}"));
        let starts = index.paths().filter_map(|path| index.file_range(path));
        let filled = starts.map(|range| range.start).min().unwrap_or_default();
        let source: &'static Self = Box::leak(Box::new(Self {
            bytes,
            filled: AtomicU64::new(filled),
            failed: AtomicBool::new(false),
        }));
        (source, index.into_layer("files", source))
    }

    /// The first half of its bytes has arrived.
    pub(crate) fn half(&self) {
        self.fill(self.bytes.len() as u64 / 2);
    }

    /// Every byte has arrived.
    pub(crate) fn all(&self) {
        self.fill(self.bytes.len() as u64);
    }

    /// The rest will never arrive.
    pub(crate) fn fail(&self) {
        self.failed.store(true, Ordering::Relaxed);
    }

    fn fill(&self, bytes: u64) {
        self.filled.store(bytes, Ordering::Relaxed);
    }

    fn has(&self, at: u64, len: u64) -> bool {
        at + len <= self.filled.load(Ordering::Relaxed)
    }
}

impl Source for Streaming {
    fn read(&self, at: u64, into: &mut [u8]) -> Result<(), SourceError> {
        if self.has(at, into.len() as u64) {
            return InMemory::new(self.bytes).read(at, into);
        }
        if self.failed.load(Ordering::Relaxed) {
            return Err(SourceError::Failed("the fetch broke".to_owned()));
        }
        Err(SourceError::NotYet)
    }

    fn arrived(&self, at: u64, len: u64) -> bool {
        self.has(at, len) || self.failed.load(Ordering::Relaxed)
    }
}

/// Bytes that don't compress, so the last file is as big in its pack.
static NOISE: [u8; 4096] = noise();

const fn noise() -> [u8; 4096] {
    let mut bytes = [0; 4096];
    let (mut seed, mut at) = (1_u32, 0);
    while at < bytes.len() {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        bytes[at] = seed.to_be_bytes()[0];
        at += 1;
    }
    bytes
}

/// Two files at the root and two in one folder, the last by far the
/// biggest.
static FILES: &[(&str, &[u8])] = &[
    ("a.txt", b"a"),
    ("b/one.txt", b"one"),
    ("b/two.txt", b"two"),
    ("c.bin", &NOISE),
];

/// The pack of [`FILES`], its index alone arrived.
fn streamed() -> (&'static Streaming, Bundle) {
    let loose = Bundle::new(vec![Layer::table("files", FILES)]);
    let baked = Bake::new("test 1").bake(&Formats::standard(), &loose, None);
    let baked = baked.unwrap_or_else(|e| panic!("{e:?}"));
    let (source, layer) = Streaming::of(baked.bytes, "test 1");
    (source, Bundle::new(vec![layer]))
}

/// What a poll says: `done/of`, `wait` or `all`.
fn said(arrivals: &mut Arrivals, bundle: &Bundle) -> String {
    match arrivals.poll::<Toy>(bundle) {
        Some(Progress::Of { done, of }) => format!("{done}/{of}"),
        Some(Progress::Wait) => "wait".to_owned(),
        Some(_) => "something else".to_owned(),
        None => "all".to_owned(),
    }
}

#[test]
fn it_counts_and_waits_by_turns_until_all_has_arrived() {
    let (source, bundle) = streamed();
    let mut arrivals = Arrivals::whole(&bundle);
    // The folder is one unit.
    for expected in ["0/3", "wait", "0/3", "wait"] {
        assert_eq!(said(&mut arrivals, &bundle), expected);
    }
    // All but the last file, which is more than half the pack.
    source.half();
    for expected in ["2/3", "wait", "2/3"] {
        assert_eq!(said(&mut arrivals, &bundle), expected);
    }
    source.all();
    for _ in 0..2 {
        assert_eq!(said(&mut arrivals, &bundle), "all");
    }
}

#[test]
fn it_waits_for_the_named_paths_alone() {
    let (source, bundle) = streamed();
    let mut arrivals = Arrivals::of(&["a.txt", "b/"]);
    assert_eq!(said(&mut arrivals, &bundle), "0/2");
    source.half();
    assert_eq!(said(&mut arrivals, &bundle), "all");
    assert!(!bundle.arrived(""));
}

#[test]
fn a_source_that_failed_ends_the_wait() {
    let (source, bundle) = streamed();
    let mut arrivals = Arrivals::whole(&bundle);
    assert_eq!(said(&mut arrivals, &bundle), "0/3");
    source.fail();
    assert_eq!(said(&mut arrivals, &bundle), "all");
}

#[test]
fn files_there_from_the_start_are_no_wait() {
    let bundle = Bundle::new(vec![Layer::table("files", FILES)]);
    let mut arrivals = Arrivals::whole(&bundle);
    assert_eq!(said(&mut arrivals, &bundle), "all");
}
