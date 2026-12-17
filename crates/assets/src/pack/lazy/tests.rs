//! A pack opened by its index (ticket 3842, ADR-0234): it reads every file
//! as a pack opened whole does, hashes only its header and index to open,
//! and refuses a changed file on its read, once, while the others read.
use std::io::Write as _;
use std::time::Instant;

use proptest::prelude::*;

use super::super::tests::{STAMP, baked, pack_files, raw_pack, resummed, test_info};
use super::super::{FileError, HASHED, HEADER, Index, Pack, PackError};
use crate::bundle::Bundle;
use crate::fuzz::opened_lazily;

/// Bytes LZ4 makes no smaller: a pack keeps them as they are.
const STORED: [u8; 15] = [
    114, 46, 97, 97, 97, 97, 97, 148, 80, 97, 200, 132, 63, 251, 183,
];

/// A pack of a stored file (`a.bin`), a compressed one (`b.bin`) and a
/// third (`c.txt`), with a byte of each of the files at `flip` changed.
fn flipped(flip: &[&str]) -> Vec<u8> {
    let files = [
        ("a.bin".to_owned(), STORED.to_vec()),
        ("b.bin".to_owned(), vec![0; 100]),
        ("c.txt".to_owned(), b"c".to_vec()),
    ];
    let mut bytes = raw_pack(&test_info(), &files);
    let index = Index::read(&bytes, STAMP).unwrap();
    for path in flip {
        let range = index.file_range(path).unwrap();
        bytes[usize::try_from(range.start).unwrap()] ^= 0x10;
    }
    bytes
}

/// How many bytes `f` hashes with the pack's checksum, and what it gives.
fn hashed<T>(f: impl FnOnce() -> T) -> (u64, T) {
    HASHED.with(|hashed| hashed.set(0));
    let out = f();
    (HASHED.with(std::cell::Cell::get), out)
}

#[test]
fn lazy_and_eager_open_agree_on_every_file_of_a_valid_pack() {
    let bytes = &baked().bytes;
    let whole = Pack::open(bytes, STAMP).unwrap();
    let lazy = Pack::open_lazy(bytes, STAMP).unwrap();
    assert_eq!(lazy.info(), whole.info());
    let paths: Vec<&str> = lazy.paths().collect();
    let whole_paths: Vec<&str> = whole.files().iter().map(|f| f.path.as_str()).collect();
    assert_eq!(paths, whole_paths);
    for path in paths {
        assert_eq!(lazy.get(path), whole.get(path), "{path}");
        assert!(lazy.get(path).is_some(), "{path}");
    }
    assert_eq!(lazy.get("no/such.file"), None);
}

#[test]
fn a_pack_with_a_flipped_file_opens_and_refuses_that_file_once_however_often_read() {
    for path in ["a.bin", "b.bin"] {
        let bytes: &'static [u8] = flipped(&[path]).leak();
        // Opened whole, the pack is refused whole, as before.
        assert_eq!(Pack::open(bytes, STAMP).err(), Some(PackError::Checksum));
        assert_eq!(Pack::open_lazy(bytes, STAMP).unwrap().get(path), None);
        let layer = Pack::open_lazy(bytes, STAMP).unwrap().into_layer("pack");
        let bundle = Bundle::new(vec![layer]);
        assert!(layer.problems().is_empty(), "nothing read yet");
        for _ in 0..3 {
            assert_eq!(bundle.bytes(path), None, "{path}");
        }
        assert!(bundle.has(path), "the index still lists {path}");
        for other in ["a.bin", "b.bin", "c.txt"]
            .into_iter()
            .filter(|p| *p != path)
        {
            assert!(bundle.bytes(other).is_some(), "{other} reads beside {path}");
        }
        let problems = layer.problems();
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert_eq!(problems[0].path, path);
        assert_eq!(problems[0].error, FileError::Pack(PackError::Checksum));
    }
}

#[test]
fn a_layer_opened_by_its_index_lends_each_file_once_unpacked() {
    let bytes: &'static [u8] = flipped(&[]).leak();
    let layer = Pack::open_lazy(bytes, STAMP).unwrap().into_layer("pack");
    let bundle = Bundle::new(vec![layer]);
    for path in ["a.bin", "b.bin"] {
        let first = bundle.bytes(path).unwrap();
        let second = bundle.bytes(path).unwrap();
        assert!(matches!(first, std::borrow::Cow::Borrowed(_)), "{path}");
        // The same bytes, unpacked once and kept.
        assert_eq!(first.as_ptr(), second.as_ptr(), "{path}");
    }
    assert_eq!(bundle.files_under(""), ["a.bin", "b.bin", "c.txt"]);
    assert_eq!(bundle.fingerprint(), test_info().content);
}

#[test]
fn opening_by_the_index_hashes_only_the_header_and_the_index() {
    let bytes = &baked().bytes;
    let index = Index::read(bytes, STAMP).unwrap();
    let head = index.data_at;
    // The header's checksum covers the header and the index, but for its
    // own 8 bytes.
    let (count, lazy) = hashed(|| Pack::open_lazy(bytes, STAMP).unwrap());
    assert_eq!(count, head - 8);
    assert!(
        head < bytes.len() as u64 / 2,
        "the files outweigh the index"
    );
    // Each read hashes that file's bytes the first time only.
    let path = lazy.paths().next().unwrap();
    let range = index.file_range(path).unwrap();
    let (count, _) = hashed(|| lazy.get(path));
    assert_eq!(count, range.end - range.start);
    let (count, _) = hashed(|| lazy.get(path));
    assert_eq!(count, 0);
    // Opened whole, every file is hashed.
    let (count, _) = hashed(|| Pack::open(bytes, STAMP).unwrap());
    let files: u64 = lazy
        .paths()
        .map(|p| index.file_range(p).map_or(0, |r| r.end - r.start))
        .sum();
    assert_eq!(count, head - 8 + files);
}

#[test]
fn the_fuzz_drivers_two_opens_agree_on_whole_cut_and_flipped_packs() {
    assert_eq!(opened_lazily(&flipped(&[]), STAMP), 3);
    assert_eq!(opened_lazily(&flipped(&["b.bin"]), STAMP), 2);
    let bytes = flipped(&["a.bin", "b.bin"]);
    assert_eq!(opened_lazily(&bytes, STAMP), 1);
    // Another stamp, or cut short: refused both ways.
    assert_eq!(opened_lazily(&bytes, "another game"), 0);
    for cut in [0, 1, HEADER - 1, HEADER, HEADER + 1, bytes.len() - 1] {
        assert_eq!(opened_lazily(&bytes[..cut], STAMP), 0, "{cut}");
    }
    let files = Pack::open_lazy(&baked().bytes, STAMP)
        .unwrap()
        .paths()
        .count();
    assert_eq!(opened_lazily(&baked().bytes, STAMP), files);
}

#[test]
fn a_lazy_pack_shows_its_file_count_and_never_reads_to_answer_has() {
    let bytes: &'static [u8] = flipped(&["a.bin"]).leak();
    let lazy = Pack::open_lazy(bytes, STAMP).unwrap();
    let shown = format!("{lazy:?}");
    assert!(shown.starts_with("LazyPack"), "{shown}");
    assert!(shown.contains("files: 3"), "{shown}");
    let layer = lazy.into_layer("pack");
    let bundle = Bundle::new(vec![layer]);
    assert!(bundle.has("a.bin"));
    assert!(!bundle.has("no/such.file"));
    // `has` reads the index alone: the changed file isn't read, so it is no
    // problem yet.
    assert_eq!(layer.problems(), []);
    assert_eq!(bundle.bytes("a.bin"), None);
    assert_eq!(layer.problems().len(), 1);
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    #[test]
    fn every_file_read_by_the_index_equals_the_file_opened_whole(files in pack_files()) {
        let bytes = raw_pack(&test_info(), &files);
        let whole = Pack::open(&bytes, STAMP).unwrap();
        let lazy = Pack::open_lazy(&bytes, STAMP).unwrap();
        for (path, written) in &files {
            prop_assert_eq!(lazy.get(path), whole.get(path));
            prop_assert_eq!(lazy.get(path), Some(written.as_slice()));
        }
    }

    #[test]
    fn a_pack_changed_under_a_right_checksum_never_panics_opened_by_the_index(
        at in any::<prop::sample::Index>(),
        by in 1..=255_u8,
        tail in proptest::collection::vec(any::<u8>(), 0..8),
    ) {
        let bytes = resummed(&baked().bytes, |b| {
            let at = HEADER + at.index(b.len() - HEADER);
            b[at] ^= by;
            b.extend_from_slice(&tail);
        });
        opened_lazily(&bytes, STAMP);
    }

    #[test]
    fn no_bytes_panic_a_pack_opened_by_the_index(
        random in proptest::collection::vec(any::<u8>(), 0..400),
    ) {
        prop_assert_eq!(opened_lazily(&random, STAMP), 0);
        let mut pack = flipped(&[]);
        let at = HEADER + random.first().map_or(0, |&b| usize::from(b)) % (pack.len() - HEADER);
        pack[at] ^= random.get(1).copied().unwrap_or(1) | 1;
        prop_assert!(opened_lazily(&pack, STAMP) <= 3);
    }
}

/// A pack of `count` files adding up to about `total` bytes unpacked, half
/// of them text LZ4 shrinks to almost nothing and half noise it keeps as
/// is: the shape of a big game's pack. 140 MB of them make a pack of about
/// 73 MB (ticket 3842's measure: 73 MB, 7,248 files).
fn big_pack(count: usize, total: usize) -> Vec<u8> {
    let each = total / count;
    let mut state = 0x2545_f491_4f6c_dd1d_u64;
    let files: Vec<(String, Vec<u8>)> = (0..count)
        .map(|n| {
            let bytes: Vec<u8> = if n % 2 == 0 {
                format!("(id: {n}, name: \"thing {n}\", hp: 10, tags: [a, b, c]),\n")
                    .bytes()
                    .cycle()
                    .take(each)
                    .collect()
            } else {
                (0..each)
                    .map(|_| {
                        state ^= state << 13;
                        state ^= state >> 7;
                        state ^= state << 17;
                        state.to_le_bytes()[0]
                    })
                    .collect()
            };
            (format!("files/{:02}/{n:05}.bin", n % 64), bytes)
        })
        .collect();
    raw_pack(&test_info(), &files)
}

/// The median of 20 runs of `f`, in milliseconds.
fn median_ms(mut f: impl FnMut()) -> f64 {
    let mut times: Vec<f64> = (0..20)
        .map(|_| {
            let start = Instant::now();
            f();
            start.elapsed().as_secs_f64() * 1000.0
        })
        .collect();
    times.sort_by(f64::total_cmp);
    f64::midpoint(times[9], times[10])
}

/// The measure the ticket's notes give: the median of 20 opens of a 73 MB
/// pack of 7,248 files, whole and by its index. Run it built for release:
/// `cargo test -p shuyi-assets --release --lib -- --ignored --nocapture
/// the_time_to_open_a_big_pack`.
#[test]
#[ignore = "a measure, not a check: run it by hand, built for release"]
fn the_time_to_open_a_big_pack() {
    let bytes = big_pack(7_248, 140_000_000);
    let whole = median_ms(|| {
        std::hint::black_box(Pack::open(&bytes, STAMP).unwrap());
    });
    let lazy = median_ms(|| {
        std::hint::black_box(Pack::open_lazy(&bytes, STAMP).unwrap());
    });
    // `--nocapture` shows it; the test asserts nothing.
    writeln!(
        std::io::stdout(),
        "{} bytes, 7248 files: opened whole {whole:.2} milliseconds, by its index {lazy:.2} \
         milliseconds (median of 20)",
        bytes.len()
    )
    .unwrap();
}
