//! `budget --base`: each section's loosening fails without its entry, and a
//! raise with a valid entry and a higher `version` passes.

use super::*;

/// A budget with one row in every map and every optional limit set.
const FULL: &str = r#"(
    version: 3,
    correctness: (
        timing_ms: 100, level_db: 1.0, silent_peak: 2, silent_tone: 0.001,
        marker_correlation: 0.95, exact_peak: 2, decoded_peak: 2, repeat_db: 1.0,
    ),
    performance: {
        "linux-native": { "cpu_ms": (max_ratio: 1.05, max_spread: 0.10, slows: true) },
    },
    decoders: {
        "linux-native": {
            "ogg": (ratio: Some((max_ratio: 1.05, max_spread: 0.05, slows: true)), max_share: 0.03),
        },
    },
    mixer: { "linux-native": (max_share: 0.13, min_slowdown: 1.5) },
    mixer_memory: (max_held_frames: 4224),
    old_new: {
        "windows-in-house": { "cpu_ms": (max_ratio: 5.32, max_spread: 0.60, slows: true) },
    },
    own: {
        "windows-in-house": {
            "cpu_ms": (max_ratio: 0.67, max_spread: 0.31),
            "peak_kib": (max: 23205, max_spread: 0.04),
        },
    },
    device_loss_ms: { "windows-in-house": 1000 },
    device_move_ms: { "windows-in-house": 1000 },
    pulse_latency_ms: { "linux-in-house": [20] },
    platforms: { "linux-native": Captured },
)"#;

fn full() -> Budget {
    ron::from_str(FULL).expect("the fixture reads")
}

fn known(id: &str) -> bool {
    id == "3364"
}

fn raise(path: &str, from: f64, to: Option<f64>, sightings: &[&str], ticket: &str) -> Raise {
    Raise {
        path: path.to_owned(),
        from,
        to,
        sightings: sightings.iter().map(|s| (*s).to_owned()).collect(),
        ticket: ticket.to_owned(),
    }
}

/// `head` checked against [`full`].
fn against_full(head: &Budget) -> Vec<String> {
    check(Some(&full()), head, &known)
}

fn performance(budget: &mut Budget) -> &mut Limit {
    budget
        .performance
        .get_mut("linux-native")
        .and_then(|m| m.get_mut("cpu_ms"))
        .expect("the fixture's row")
}

/// An edit of a budget.
type Edit = fn(&mut Budget);

/// One edit for each path, and the path it loosens.
fn loosenings() -> Vec<(&'static str, Edit)> {
    let mut all = limit_loosenings();
    all.extend(other_loosenings());
    all.extend(own_loosenings());
    all
}

/// The fixture's `own` limit of `windows-in-house`'s `metric`.
fn own<'a>(budget: &'a mut Budget, metric: &str) -> &'a mut Own {
    budget
        .own
        .get_mut("windows-in-house")
        .and_then(|m| m.get_mut(metric))
        .expect("the fixture's row")
}

/// A new backend's own limits' loosenings (ticket 3942): each number a ceiling.
fn own_loosenings() -> Vec<(&'static str, Edit)> {
    vec![
        ("own.windows-in-house.cpu_ms.max_ratio", |b| {
            if let Own::Ratio { max_ratio, .. } = own(b, "cpu_ms") {
                *max_ratio = 0.8;
            }
        }),
        ("own.windows-in-house.cpu_ms.max_spread", |b| {
            if let Own::Ratio { max_spread, .. } = own(b, "cpu_ms") {
                *max_spread = 0.5;
            }
        }),
        ("own.windows-in-house.peak_kib.max", |b| {
            if let Own::Absolute { max, .. } = own(b, "peak_kib") {
                *max = 30_000.0;
            }
        }),
        ("own.windows-in-house.peak_kib.max_spread", |b| {
            if let Own::Absolute { max_spread, .. } = own(b, "peak_kib") {
                *max_spread = 0.1;
            }
        }),
    ]
}

/// The ratio limits' and the shares' loosenings.
fn limit_loosenings() -> Vec<(&'static str, Edit)> {
    vec![
        ("performance.linux-native.cpu_ms.max_ratio", |b| {
            performance(b).max_ratio = 1.2;
        }),
        ("performance.linux-native.cpu_ms.max_spread", |b| {
            performance(b).max_spread = 0.2;
        }),
        ("performance.linux-native.cpu_ms.slows", |b| {
            performance(b).slows = false;
        }),
        ("decoders.linux-native.ogg.max_share", |b| {
            let row = b
                .decoders
                .get_mut("linux-native")
                .and_then(|m| m.get_mut("ogg"));
            row.expect("the fixture's row").max_share = 0.04;
        }),
        ("decoders.linux-native.ogg.ratio.max_ratio", |b| {
            let row = b
                .decoders
                .get_mut("linux-native")
                .and_then(|m| m.get_mut("ogg"));
            let ratio = row.expect("the fixture's row").ratio.as_mut();
            ratio.expect("the fixture's ratio").max_ratio = 1.1;
        }),
        ("decoders.linux-native.ogg.ratio.max_spread", |b| {
            let row = b
                .decoders
                .get_mut("linux-native")
                .and_then(|m| m.get_mut("ogg"));
            let ratio = row.expect("the fixture's row").ratio.as_mut();
            ratio.expect("the fixture's ratio").max_spread = 0.1;
        }),
        ("decoders.linux-native.ogg.ratio.slows", |b| {
            let row = b
                .decoders
                .get_mut("linux-native")
                .and_then(|m| m.get_mut("ogg"));
            let ratio = row.expect("the fixture's row").ratio.as_mut();
            ratio.expect("the fixture's ratio").slows = false;
        }),
        ("mixer.linux-native.max_share", |b| {
            let row = b.mixer.get_mut("linux-native");
            row.expect("the fixture's row").max_share = 0.2;
        }),
        ("mixer.linux-native.min_slowdown", |b| {
            let row = b.mixer.get_mut("linux-native");
            row.expect("the fixture's row").min_slowdown = 1.2;
        }),
    ]
}

/// The other sections' loosenings: memory, devices, correctness, cases.
fn other_loosenings() -> Vec<(&'static str, Edit)> {
    vec![
        ("mixer_memory.max_held_frames", |b| {
            b.mixer_memory.max_held_frames = 8192;
        }),
        ("old_new.windows-in-house.cpu_ms.max_ratio", |b| {
            let row = b
                .old_new
                .get_mut("windows-in-house")
                .and_then(|m| m.get_mut("cpu_ms"));
            row.expect("the fixture's row").max_ratio = 6.0;
        }),
        ("old_new.windows-in-house.cpu_ms.max_spread", |b| {
            let row = b
                .old_new
                .get_mut("windows-in-house")
                .and_then(|m| m.get_mut("cpu_ms"));
            row.expect("the fixture's row").max_spread = 0.7;
        }),
        ("old_new.windows-in-house.cpu_ms.slows", |b| {
            let row = b
                .old_new
                .get_mut("windows-in-house")
                .and_then(|m| m.get_mut("cpu_ms"));
            row.expect("the fixture's row").slows = false;
        }),
        ("device_loss_ms.windows-in-house", |b| {
            b.device_loss_ms
                .insert("windows-in-house".to_owned(), 1500.0);
        }),
        ("device_move_ms.windows-in-house", |b| {
            b.device_move_ms
                .insert("windows-in-house".to_owned(), 1500.0);
        }),
        ("correctness.timing_ms", |b| {
            b.correctness.timing_ms = 120;
        }),
        ("correctness.level_db", |b| {
            b.correctness.level_db = 1.5;
        }),
        ("correctness.silent_peak", |b| {
            b.correctness.silent_peak = 3;
        }),
        ("correctness.silent_tone", |b| {
            b.correctness.silent_tone = 0.01;
        }),
        ("correctness.exact_peak", |b| {
            b.correctness.exact_peak = 3;
        }),
        ("correctness.decoded_peak", |b| {
            b.correctness.decoded_peak = 3;
        }),
        ("correctness.repeat_db", |b| {
            b.correctness.repeat_db = 1.5;
        }),
        ("correctness.marker_correlation", |b| {
            b.correctness.marker_correlation = 0.9;
        }),
        ("pulse_latency_ms.linux-in-house.20", |b| {
            b.pulse_latency_ms
                .insert("linux-in-house".to_owned(), Vec::new());
        }),
        ("platforms.linux-native.mandatory", |b| {
            b.platforms.insert(
                "linux-native".to_owned(),
                Contract::Blocked("who".to_owned()),
            );
        }),
    ]
}

#[test]
fn the_flattening_names_every_field() {
    let paths: Vec<String> = flatten(&full()).into_keys().collect();
    assert_eq!(
        paths,
        [
            "correctness.decoded_peak",
            "correctness.exact_peak",
            "correctness.level_db",
            "correctness.marker_correlation",
            "correctness.repeat_db",
            "correctness.silent_peak",
            "correctness.silent_tone",
            "correctness.timing_ms",
            "decoders.linux-native.ogg.max_share",
            "decoders.linux-native.ogg.ratio.max_ratio",
            "decoders.linux-native.ogg.ratio.max_spread",
            "decoders.linux-native.ogg.ratio.slows",
            "device_loss_ms.windows-in-house",
            "device_move_ms.windows-in-house",
            "mixer.linux-native.max_share",
            "mixer.linux-native.min_slowdown",
            "mixer_memory.max_held_frames",
            "old_new.windows-in-house.cpu_ms.max_ratio",
            "old_new.windows-in-house.cpu_ms.max_spread",
            "old_new.windows-in-house.cpu_ms.slows",
            "own.windows-in-house.cpu_ms.max_ratio",
            "own.windows-in-house.cpu_ms.max_spread",
            "own.windows-in-house.peak_kib.max",
            "own.windows-in-house.peak_kib.max_spread",
            "performance.linux-native.cpu_ms.max_ratio",
            "performance.linux-native.cpu_ms.max_spread",
            "performance.linux-native.cpu_ms.slows",
            "platforms.linux-native.mandatory",
            "pulse_latency_ms.linux-in-house.20",
        ]
    );
    // Each path has a case below, so a new field gets its direction tested.
    let cases: Vec<&str> = loosenings().iter().map(|(path, _)| *path).collect();
    let mut sorted = cases.clone();
    sorted.sort_unstable();
    assert_eq!(
        sorted, paths,
        "a path with no loosening case, or a case with no path"
    );
}

#[test]
fn each_loosening_fails_without_its_entry() {
    for (path, edit) in loosenings() {
        let mut head = full();
        head.version = 4;
        edit(&mut head);
        let errors = against_full(&head);
        assert_eq!(errors.len(), 1, "{path}: {errors:?}");
        assert!(
            errors[0].starts_with(&format!("`{path}` loosens")),
            "{path}: {errors:?}"
        );
    }
}

#[test]
fn each_loosening_passes_with_its_entry_and_a_higher_version() {
    let base = flatten(&full());
    for (path, edit) in loosenings() {
        let mut head = full();
        head.version = 4;
        edit(&mut head);
        let to = flatten(&head).get(path).map(|n| n.value);
        let from = base[path].value;
        head.raises = vec![raise(path, from, to, &["111", "222"], "3364")];
        assert_eq!(against_full(&head), Vec::<String>::new(), "{path}");
    }
}

#[test]
fn a_removed_limit_needs_an_entry_with_no_value() {
    let path = "old_new.windows-in-house.cpu_ms.max_ratio";
    let mut head = full();
    head.version = 4;
    head.old_new.clear();
    let errors = against_full(&head);
    assert_eq!(errors.len(), 3, "{errors:?}");
    assert!(
        errors.iter().any(|e| e.contains("to removed")),
        "{errors:?}"
    );

    // An entry with a value doesn't match a removal.
    let paths = ["max_ratio", "max_spread", "slows"];
    let from =
        |name: &str| flatten(&full())[&format!("old_new.windows-in-house.cpu_ms.{name}")].value;
    head.raises = vec![raise(path, 5.32, Some(6.0), &["1", "2"], "3364")];
    assert_eq!(against_full(&head).len(), 3);

    head.raises = paths
        .iter()
        .map(|name| {
            let path = format!("old_new.windows-in-house.cpu_ms.{name}");
            raise(&path, from(name), None, &["1", "2"], "3364")
        })
        .collect();
    assert_eq!(against_full(&head), Vec::<String>::new());
}

#[test]
fn an_entry_needs_two_sightings_and_a_known_ticket() {
    let path = "performance.linux-native.cpu_ms.max_ratio";
    let with = |sightings: &[&str], ticket: &str| {
        let mut head = full();
        head.version = 4;
        performance(&mut head).max_ratio = 1.2;
        head.raises = vec![raise(path, 1.05, Some(1.2), sightings, ticket)];
        against_full(&head)
    };
    let fewer = "fewer than two sightings";
    assert!(with(&["111"], "3364")[0].contains(fewer));
    // The same run twice, or a run and one of its jobs, is one sighting.
    assert!(with(&["111", "111"], "3364")[0].contains(fewer));
    assert!(with(&["111", "111/3"], "3364")[0].contains(fewer));
    assert!(with(&["111/x", "222"], "3364")[0].contains("not `<run id>`"));
    assert!(with(&["111", "222"], "9999")[0].contains("ticket `9999`"));
    // Two jobs of one calibration run are two sightings.
    assert_eq!(with(&["111/3", "111/14"], "3364"), Vec::<String>::new());
    assert_eq!(with(&["111", "222/1"], "3364"), Vec::<String>::new());
}

#[test]
fn an_entry_must_match_the_values() {
    let path = "performance.linux-native.cpu_ms.max_ratio";
    let mut head = full();
    head.version = 4;
    performance(&mut head).max_ratio = 1.2;
    for (from, to) in [(1.0, Some(1.2)), (1.05, Some(1.3)), (1.05, None)] {
        head.raises = vec![raise(path, from, to, &["1", "2"], "3364")];
        let errors = against_full(&head);
        assert!(
            errors[0].contains("no `raises` entry"),
            "{from} {to:?}: {errors:?}"
        );
    }
    head.raises = vec![raise(
        "performance.linux-native.cpu_ms.max_spread",
        1.05,
        Some(1.2),
        &["1", "2"],
        "3364",
    )];
    assert!(against_full(&head)[0].contains("no `raises` entry"));
}

#[test]
fn a_raise_needs_a_higher_version() {
    let path = "performance.linux-native.cpu_ms.max_ratio";
    let mut head = full();
    performance(&mut head).max_ratio = 1.2;
    head.raises = vec![raise(path, 1.05, Some(1.2), &["1", "2"], "3364")];
    let errors = against_full(&head);
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert!(errors[0].contains("`version` stays 3"), "{errors:?}");
}

#[test]
fn tightening_and_a_new_platform_need_nothing() {
    let mut head = full();
    performance(&mut head).max_ratio = 1.01;
    head.correctness.marker_correlation = 0.99;
    let row = head
        .mixer
        .get_mut("linux-native")
        .expect("the fixture's row");
    row.min_slowdown = 1.8;
    head.pulse_latency_ms
        .insert("linux-in-house".to_owned(), vec![20, 30]);
    let new_row = head.performance["linux-native"].clone();
    head.performance.insert("macos".to_owned(), new_row);
    head.device_loss_ms
        .insert("macos-in-house".to_owned(), 1000.0);
    head.platforms
        .insert("macos".to_owned(), Contract::Captured);
    assert_eq!(against_full(&head), Vec::<String>::new());
}

#[test]
fn a_base_with_no_file_passes() {
    let mut head = full();
    performance(&mut head).max_ratio = 9.0;
    assert_eq!(check(None, &head, &known), Vec::<String>::new());
}

/// `main`'s file against its parent's, as CI runs it on a push: the working
/// tree's `budget.ron` against `HEAD^`'s.
#[test]
fn the_real_budget_passes_against_its_parent() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("xtask is at <repo>/crates/xtask");
    if crate::docs_rules::git(root, &["rev-parse", "--verify", "-q", "HEAD^"]).is_err() {
        eprintln!("skipped: this checkout has no parent commit");
        return;
    }
    assert_eq!(run(root, "HEAD^"), Vec::<String>::new());
}
