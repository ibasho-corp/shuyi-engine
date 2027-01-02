use super::*;
use crate::profiles::{ProfileId, ProfileStore};
use crate::storage::{FaultyStorage, Kept, KeptSave, MemoryStorage};
use proptest::prelude::*;
use shuyi_assets::format::Formats;
use shuyi_core::made::{ContentHash, Part};
use shuyi_core::state_hash;

/// The fixture: two RON entries and a text, frozen for the golden table.
const FIXTURE: &str = include_str!("../../../tests/fixtures/bundle_v2.ron");

/// A toy save format: a slot of gold, of version 3.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Slot {
    version: u32,
    gold: u32,
}

impl SaveFormat for Slot {
    const NAME: &str = "Slot";
    const VERSION: u32 = 3;
}

/// The fixture's stamp.
fn fixture_made() -> Made {
    let mut made = Made::new("demo 1.0", ContentHash(0x1a2b_3c4d_5e6f_7a8b));
    made.engine = "0.1.0".to_owned();
    made
}

fn storage_of(entries: &[(&str, &str)]) -> MemoryStorage {
    let mut storage = MemoryStorage::new();
    for (key, value) in entries {
        storage.write(key, value).unwrap();
    }
    storage
}

/// Every key and value of `storage`, in key order.
fn contents(storage: &dyn Storage) -> Vec<(String, String)> {
    let mut keys = storage.list().unwrap();
    keys.sort();
    keys.into_iter()
        .map(|key| {
            let value = storage.read(&key).unwrap().unwrap();
            (key, value)
        })
        .collect()
}

fn accept_all(_: &str, _: &str) -> Verdict {
    Verdict::Ready
}

/// The check of slots under `save-slot-…`.
fn slots() -> FormatCheck<Slot> {
    FormatCheck::<Slot>::new(|key| key.starts_with("save-slot-"))
}

fn plan(text: &str, storage: &dyn Storage) -> ImportPlan {
    plan_import(text, storage, &accept_all, &fixture_made()).unwrap()
}

#[test]
fn the_fixture_round_trips_byte_for_byte() {
    let storage = storage_of(&[
        ("settings", "(volume:80)"),
        ("motto", "grow slowly"),
        ("save-slot-1", "(version:3,gold:10)"),
    ]);
    let text = write_bundle(&storage, &fixture_made(), |_| true).unwrap();
    assert_eq!(text, FIXTURE);
    let bundle = read_bundle(FIXTURE).unwrap();
    assert_eq!(bundle.version, SAVE_BUNDLE_VERSION);
    assert_eq!(bundle.made, fixture_made());
    assert_eq!(bundle.to_text(), FIXTURE);
    assert_eq!(SaveBundleRon.encode(&bundle), FIXTURE.as_bytes());
}

#[test]
fn the_same_storage_gives_the_same_text_whatever_its_order() {
    let made = fixture_made();
    let one = storage_of(&[("b", "2"), ("a", "1"), ("c", "3")]);
    let other = storage_of(&[("c", "3"), ("a", "1"), ("b", "2")]);
    let text = write_bundle(&one, &made, |_| true).unwrap();
    assert_eq!(text, write_bundle(&one, &made, |_| true).unwrap());
    assert_eq!(text, write_bundle(&other, &made, |_| true).unwrap());
}

#[test]
fn a_bundle_holds_the_keys_kept_and_never_the_bundles_own() {
    let storage = storage_of(&[
        ("save-slot-1", "one"),
        ("save-slot-2", "two"),
        ("settings", "s"),
        ("_bundle-journal", "[]"),
        ("_bundle-backup-0", "old"),
    ]);
    let text = write_bundle(&storage, &fixture_made(), |key| key != "settings").unwrap();
    let keys: Vec<String> = read_bundle(&text).unwrap().entries.into_keys().collect();
    assert_eq!(keys, ["save-slot-1", "save-slot-2"]);
    let none = write_bundle(&storage, &fixture_made(), |_| false).unwrap();
    assert!(read_bundle(&none).unwrap().entries.is_empty());
}

#[test]
fn a_plan_gives_each_entry_its_verdict_and_marks_what_it_replaces() {
    let bundle = SaveBundle::new(
        fixture_made(),
        [
            ("save-slot-1", "(version:3,gold:10)"),
            ("save-slot-2", "Slot(version:2,gold:\"old\")"),
            ("save-slot-3", "(version:3,gold:\"ten\")"),
            ("save-slot-4", "not a save"),
            ("trophies", "[1,2]"),
        ]
        .into_iter()
        .map(|(k, v)| (k.to_owned(), v.to_owned()))
        .collect(),
    );
    let storage = storage_of(&[("save-slot-1", "(version:3,gold:1)"), ("other", "x")]);
    let plan = plan_import(&bundle.to_text(), &storage, &slots(), &fixture_made()).unwrap();
    let verdicts: Vec<(&str, Verdict, bool)> = plan
        .entries
        .iter()
        .map(|e| (e.key.as_str(), e.verdict, e.replaces))
        .collect();
    assert_eq!(
        verdicts,
        [
            ("save-slot-1", Verdict::Ready, true),
            (
                "save-slot-2",
                Verdict::Incompatible { found: 2, wants: 3 },
                false
            ),
            ("save-slot-3", Verdict::Unreadable, false),
            ("save-slot-4", Verdict::Unreadable, false),
            ("trophies", Verdict::Unknown, false),
        ]
    );
    assert_eq!(plan.mismatch, None);
    assert_eq!(plan.made, fixture_made());
    let slot: Slot = ron::from_str(&plan.entries[0].text).unwrap();
    assert_eq!((slot.version, slot.gold), (3, 10));
    let entry = plan.entry("save-slot-1").unwrap();
    assert_eq!(entry.text, "(version:3,gold:10)");
    assert!(plan.entry("other").is_none());
    let ready: Vec<&str> = plan.ready().map(|e| e.key.as_str()).collect();
    assert_eq!(ready, ["save-slot-1"]);
    // Planning wrote nothing.
    assert_eq!(
        contents(&storage),
        [
            ("other".to_owned(), "x".to_owned()),
            ("save-slot-1".to_owned(), "(version:3,gold:1)".to_owned())
        ]
    );
}

#[test]
fn a_bundle_another_build_wrote_reports_the_mismatch_and_still_plans() {
    let mut other = fixture_made();
    other.engine = "0.2.0".to_owned();
    other.game = "demo 2.0".to_owned();
    let text = write_bundle(
        &storage_of(&[("save-slot-1", "(version:3,gold:10)")]),
        &other,
        |_| true,
    )
    .unwrap();
    let plan = plan_import(&text, &MemoryStorage::new(), &slots(), &fixture_made()).unwrap();
    let mismatch = plan.mismatch.unwrap();
    let parts: Vec<Part> = mismatch.parts.iter().map(|d| d.part).collect();
    assert_eq!(parts, [Part::Engine, Part::Game]);
    assert_eq!(plan.made, other);
    assert_eq!(plan.entries[0].verdict, Verdict::Ready);
}

#[test]
fn checks_give_the_first_verdict_that_knows_the_key() {
    let settings = |key: &str, _: &str| {
        if key == "settings" {
            Verdict::Ready
        } else {
            Verdict::Unknown
        }
    };
    let checks = Checks::new()
        .with(slots())
        .with(settings)
        .with(|key: &str, _: &str| {
            if key.starts_with("save-slot-") || key == "settings" {
                Verdict::Unreadable
            } else {
                Verdict::Unknown
            }
        });
    assert_eq!(
        checks.check("save-slot-1", "(version:3,gold:1)"),
        Verdict::Ready
    );
    assert_eq!(
        checks.check("save-slot-1", "(version:3)"),
        Verdict::Unreadable
    );
    assert_eq!(checks.check("settings", "anything"), Verdict::Ready);
    assert_eq!(checks.check("trophies", "[]"), Verdict::Unknown);
    assert_eq!(Checks::new().check("settings", "x"), Verdict::Unknown);
    assert_eq!(format!("{checks:?}"), "Checks { checks: 3 }");
    let shown = format!("{:?}", slots());
    assert!(
        shown.starts_with("FormatCheck { format: ") && shown.contains("Slot"),
        "{shown}"
    );
}

#[test]
fn what_isnt_a_bundle_this_build_reads_is_refused() {
    let storage = MemoryStorage::new();
    let refused = |text: &str| plan_import(text, &storage, &accept_all, &fixture_made());
    let Err(BundleError::NotABundle { line, column, .. }) =
        refused("SaveBundle(\n  version: 2,\n  oops")
    else {
        panic!("syntax");
    };
    assert_eq!((line, column), (3, 7));
    assert!(matches!(
        refused("[1, 2]"),
        Err(BundleError::NotABundle { .. })
    ));
    assert!(matches!(
        refused("Other(version: 1)"),
        Err(BundleError::NotABundle { .. })
    ));
    // The version reads, the rest doesn't.
    assert!(matches!(
        refused("SaveBundle(version: 2, entries: {})"),
        Err(BundleError::NotABundle { .. })
    ));
    let newer = FIXTURE.replace("version: 2,", "version: 3,");
    assert_eq!(
        refused(&newer),
        Err(BundleError::Version { found: 3, reads: 2 })
    );
    // A bundle of another version is told by its version alone, whatever
    // the rest holds.
    assert_eq!(
        refused("SaveBundle(version: 7, pages: [1])"),
        Err(BundleError::Version { found: 7, reads: 2 })
    );
    for bad in ["Has Space", "_bundle-journal", ""] {
        let text = FIXTURE.replace("\"settings\"", &format!("{bad:?}"));
        assert_eq!(refused(&text), Err(BundleError::BadKey(bad.to_owned())));
        let text = FIXTURE.replace("\"motto\"", &format!("{bad:?}"));
        assert_eq!(refused(&text), Err(BundleError::BadKey(bad.to_owned())));
    }
}

/// The text of the version 1 fixture, which held each entry as a string.
const VERSION_1: &str = "SaveBundle(
    version: 1,
    made: Made(
        engine: \"0.1.0\",
        game: \"demo 1.0\",
        content: \"1a2b3c4d5e6f7a8b\",
    ),
    entries: {
        \"save-slot-1\": \"(version:3,gold:10)\",
        \"settings\": \"(volume:80)\",
    },
)
";

#[test]
fn a_version_1_file_is_refused_by_its_version() {
    assert_eq!(
        read_bundle(VERSION_1),
        Err(BundleError::Version { found: 1, reads: 2 })
    );
}

#[test]
fn a_key_in_both_entries_and_texts_is_not_a_bundle() {
    let text = FIXTURE.replace("\"motto\"", "\"settings\"");
    let Err(BundleError::NotABundle {
        line,
        column,
        message,
    }) = read_bundle(&text)
    else {
        panic!("read {text}");
    };
    assert_eq!((line, column), (18, 9));
    assert_eq!(
        message,
        "the entry \"settings\" is in both `entries` and `texts`"
    );
}

/// A bundle of `entries`, stamped as the fixture is.
fn bundle_of(entries: &[(&str, &str)]) -> SaveBundle {
    SaveBundle::new(
        fixture_made(),
        entries
            .iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect(),
    )
}

#[test]
fn a_ron_entry_is_written_as_ron_over_lines_and_reads_back_exactly() {
    let slot = "(version:2,campaign:(mode:Classic,lead:(name:\"Peter\")),point:WorldMap)";
    let bundle = bundle_of(&[("slot", slot)]);
    let text = bundle.to_text();
    assert!(!text.contains("\\\""), "{text}");
    assert!(!text.contains("texts"), "{text}");
    assert!(
        text.contains(
            "    entries: {
        \"slot\": (
            version: 2,
            campaign: (
                mode: Classic,
                lead: (
                    name: \"Peter\"
                )
            ),
            point: WorldMap
        ),
    },
"
        ),
        "{text}"
    );
    assert_eq!(read_bundle(&text).unwrap(), bundle);
}

#[test]
fn what_isnt_one_ron_value_is_written_as_a_string_under_texts() {
    let values = [
        ("empty", ""),
        ("words", "two words"),
        ("unclosed", "(unclosed"),
        ("spaced", " 3"),
        ("commented", "3 // three"),
        ("loose", "( a : 1 )"),
        ("extension", "#![enable(implicit_some)] 3"),
    ];
    let bundle = bundle_of(&values);
    let text = bundle.to_text();
    assert!(!text.contains("    entries: {\n        \""), "{text}");
    assert!(
        text.contains("    texts: {\n        \"commented\": \"3 // three\",\n"),
        "{text}"
    );
    assert_eq!(read_bundle(&text).unwrap(), bundle);
}

#[test]
fn one_token_and_tricky_strings_read_back_byte_for_byte() {
    let tricky = "(name:\"a, (b) // c\\n\")";
    let bundle = bundle_of(&[
        ("id", "slot_07"),
        ("keys", "Vim"),
        ("count", "3"),
        ("name", tricky),
        ("raw", "r#\"say \"hi\", (ok)\"#"),
    ]);
    let text = bundle.to_text();
    assert!(text.contains("        \"id\": slot_07,\n"), "{text}");
    assert!(text.contains("        \"count\": 3,\n"), "{text}");
    assert!(
        text.contains("        \"name\": (\n            name: \"a, (b) // c\\n\"\n        ),\n"),
        "{text}"
    );
    assert_eq!(read_bundle(&text).unwrap(), bundle);
}

#[test]
fn an_entry_a_player_edited_reads_back_as_the_same_value() {
    let edited = FIXTURE.replace(
        "            gold: 10\n",
        "            // more gold\n            gold:   /* was 10 */ 99   \n",
    );
    let bundle = read_bundle(&edited).unwrap();
    assert_eq!(bundle.entries["save-slot-1"], "(version:3,gold:99)");
    assert_eq!(bundle.entries["settings"], "(volume:80)");
    assert_eq!(bundle.entries["motto"], "grow slowly");
}

#[test]
fn saves_a_game_wrote_with_ron_export_and_import_unchanged() {
    #[derive(Serialize)]
    struct Lead {
        name: String,
        level: i32,
    }
    #[derive(Serialize)]
    enum Mode {
        Classic,
    }
    #[derive(Serialize)]
    struct Save {
        version: u32,
        mode: Mode,
        lead: Lead,
        party: Vec<Option<char>>,
        notes: BTreeMap<String, f32>,
        empty: (),
    }
    let save = Save {
        version: 2,
        mode: Mode::Classic,
        lead: Lead {
            name: "Pe\"ter, (the) // first\n".to_owned(),
            level: -3,
        },
        party: vec![Some('\''), None, Some('(')],
        notes: [("a b".to_owned(), 1.5), ("c".to_owned(), -0.25)]
            .into_iter()
            .collect(),
        empty: (),
    };
    let source = storage_of(&[
        ("save", &ron::to_string(&save).unwrap()),
        ("unit", &ron::to_string(&()).unwrap()),
        ("words", &ron::to_string(&"just words").unwrap()),
    ]);
    let text = write_bundle(&source, &fixture_made(), |_| true).unwrap();
    assert!(!text.contains("texts"), "{text}");
    let mut target = MemoryStorage::new();
    let plan = plan_import(&text, &target, &accept_all, &fixture_made()).unwrap();
    apply(&plan, &mut target, |_| true).unwrap();
    assert_eq!(contents(&target), contents(&source));
}

/// A storage that holds nothing and can't list.
fn unlistable() -> FaultyStorage {
    FaultyStorage::new().failing_lists().with_error("no list")
}

#[test]
fn a_storage_that_fails_fails_the_plan_and_the_bundle() {
    let failed = plan_import(FIXTURE, &unlistable(), &accept_all, &fixture_made());
    assert_eq!(
        failed,
        Err(BundleError::Storage(StorageError::Backend(
            "no list".to_owned()
        )))
    );
    assert!(write_bundle(&unlistable(), &fixture_made(), |_| true).is_err());
}

#[test]
fn errors_say_what_is_wrong() {
    let shown = |e: BundleError| e.to_string();
    assert_eq!(
        shown(BundleError::NotABundle {
            line: 3,
            column: 7,
            message: "Expected comma".to_owned()
        }),
        "not a save bundle: 3:7: Expected comma"
    );
    assert_eq!(
        shown(BundleError::Version { found: 3, reads: 2 }),
        "a save bundle of version 3; this build reads version 2"
    );
    assert_eq!(
        shown(BundleError::BadKey("A B".to_owned())),
        "a save bundle's entry has the bad key \"A B\""
    );
    assert_eq!(
        shown(StorageError::Backend("disk full".to_owned()).into()),
        "storage error: disk full"
    );
}

#[test]
fn apply_writes_only_the_ready_entries_taken() {
    let text = write_bundle(
        &storage_of(&[
            ("save-slot-1", "(version:3,gold:10)"),
            ("save-slot-2", "(version:3,gold:20)"),
            ("save-slot-3", "(version:1,gold:30)"),
            ("trophies", "[1]"),
        ]),
        &fixture_made(),
        |_| true,
    )
    .unwrap();
    let mut storage = storage_of(&[("save-slot-1", "(version:3,gold:1)"), ("other", "x")]);
    let plan = plan_import(&text, &storage, &slots(), &fixture_made()).unwrap();
    let applied = apply(&plan, &mut storage, |e| e.key != "save-slot-2").unwrap();
    assert_eq!(applied.written, ["save-slot-1"]);
    assert_eq!(applied.replaced, ["save-slot-1"]);
    assert_eq!(
        contents(&storage),
        [
            ("other".to_owned(), "x".to_owned()),
            ("save-slot-1".to_owned(), "(version:3,gold:10)".to_owned())
        ]
    );
    let applied = apply(&plan, &mut storage, |_| true).unwrap();
    assert_eq!(applied.written, ["save-slot-1", "save-slot-2"]);
    assert_eq!(applied.replaced, ["save-slot-1"]);
    assert_eq!(
        apply(&plan, &mut storage, |_| false).unwrap(),
        Applied::default()
    );
    assert_eq!(
        storage.read("save-slot-2").unwrap().as_deref(),
        Some("(version:3,gold:20)")
    );
    assert_eq!(storage.read("save-slot-3").unwrap(), None);
    assert_eq!(storage.read("trophies").unwrap(), None);
}

/// `inner`, whose `fail_at`th write (from 1) fails, once.
fn failing_write(inner: &MemoryStorage, fail_at: usize) -> FaultyStorage {
    FaultyStorage::over(inner.clone())
        .failing_write(fail_at)
        .with_error("the third write")
}

#[test]
fn a_storage_that_fails_a_write_keeps_every_key_as_it_was() {
    let text = write_bundle(
        &storage_of(&[("a", "new a"), ("b", "new b"), ("c", "new c")]),
        &fixture_made(),
        |_| true,
    )
    .unwrap();
    let before = storage_of(&[("a", "old a"), ("b", "old b"), ("other", "x")]);
    let plan = plan(&text, &before);
    // Two backups, the journal, three values: six writes. Each fails in
    // turn, the third (the journal) and the fourth (the first value) among
    // them.
    for fail_at in 1..=6 {
        let mut storage = failing_write(&before, fail_at);
        let failed = apply(&plan, &mut storage, |_| true);
        assert!(failed.is_err(), "write {fail_at}");
        assert_eq!(contents(&storage), contents(&before), "write {fail_at}");
    }
    // Past the six, it works.
    let mut storage = failing_write(&before, 7);
    apply(&plan, &mut storage, |_| true).unwrap();
    assert_eq!(
        contents(&storage),
        [
            ("a".to_owned(), "new a".to_owned()),
            ("b".to_owned(), "new b".to_owned()),
            ("c".to_owned(), "new c".to_owned()),
            ("other".to_owned(), "x".to_owned())
        ]
    );
}

#[test]
fn recover_puts_back_what_an_interrupted_import_changed() {
    let mut storage = storage_of(&[
        ("a", "new a"),
        ("b", "new b"),
        ("other", "x"),
        ("_bundle-backup-0", "old a"),
        ("_bundle-backup-7", "stray"),
        (
            "_bundle-journal",
            "[(\"a\", Some(\"_bundle-backup-0\")), (\"b\", None), (\"c\", Some(\"_bundle-backup-1\"))]",
        ),
        ("c", "c"),
    ]);
    assert_eq!(recover(&mut storage), Ok(true));
    assert_eq!(
        contents(&storage),
        [
            ("a".to_owned(), "old a".to_owned()),
            // Its backup was lost: it stays as it is.
            ("c".to_owned(), "c".to_owned()),
            ("other".to_owned(), "x".to_owned())
        ]
    );
    assert_eq!(recover(&mut storage), Ok(false));
    // A journal that doesn't read is dropped.
    storage.write("_bundle-journal", "torn").unwrap();
    assert_eq!(recover(&mut storage), Ok(true));
    assert_eq!(storage.read("_bundle-journal").unwrap(), None);
    assert_eq!(storage.read("a").unwrap().as_deref(), Some("old a"));
    assert!(recover(&mut unlistable()).is_err());
}

#[test]
fn the_format_reads_a_bundle_through_the_registry_and_says_where_one_is_broken() {
    let mut formats = Formats::new();
    formats.register(SaveBundleRon).unwrap();
    let cx = DecodeCx::new();
    let read = |text: &str| {
        formats.decode::<SaveBundle>(&AssetPath::new("saves/backup.ron"), text.as_bytes(), &cx)
    };
    assert_eq!(read(FIXTURE), Ok(read_bundle(FIXTURE).unwrap()));
    let error = |text: &str| read(text).unwrap_err().remove(0);

    let broken = error(&FIXTURE.replace("version: 2,", "version: 2"));
    assert_eq!(broken.file, "saves/backup.ron");
    assert_eq!(broken.line, Some(3));
    assert_eq!(broken.code, Some(codes::PARSE));

    let newer = error(&FIXTURE.replace("version: 2,", "version: 3,"));
    assert_eq!(newer.line, Some(2));
    assert_eq!(newer.code, Some(codes::OUT_OF_RANGE));
    assert_eq!(
        newer.message,
        "a save bundle of version 3; this build reads version 2"
    );

    let bad_key = error(&FIXTURE.replace("\"settings\"", "\"Settings\""));
    assert_eq!(bad_key.line, Some(13));
    assert_eq!(bad_key.code, Some(codes::UNKNOWN_NAME));

    let not_text = read_bad_bytes(&formats);
    assert_eq!(not_text.code, Some(codes::NOT_TEXT));
    assert_eq!(SaveBundleRon.id(), "save-bundle");
    assert_eq!(SaveBundleRon.extensions(), ["ron"]);
    assert_eq!(SaveBundleRon.max_bytes(), TEXT_MAX_BYTES);
}

fn read_bad_bytes(formats: &Formats) -> ContentError {
    formats
        .decode::<SaveBundle>(&AssetPath::new("x.ron"), &[0xff, 0xfe], &DecodeCx::new())
        .unwrap_err()
        .remove(0)
}

#[test]
fn a_storage_error_from_a_plan_is_shown_as_a_content_error_without_a_line() {
    let error = content_error(
        "x.ron",
        FIXTURE,
        &BundleError::Storage(StorageError::Backend("gone".to_owned())),
    );
    assert_eq!(error.line, None);
    assert_eq!(error.message, "storage error: gone");
}

#[test]
fn golden_save_bundle_fixture() {
    let mut golden = shuyi_assets::golden!("tests/golden/bundle.ron");
    let bundle = SaveBundleRon
        .decode(
            &AssetPath::new("bundle_v2.ron"),
            FIXTURE.as_bytes(),
            &DecodeCx::new(),
        )
        .unwrap();
    golden.check("save bundle: save-bundle", state_hash(&bundle).unwrap());
    golden.assert();
}

/// Keys a game may use: never the bundle's own.
fn game_key() -> impl Strategy<Value = String> {
    "[a-z0-9][a-z0-9_-]{0,15}"
}

/// A value as a game stores one: compact RON, as `ron::to_string` writes
/// it, or any text at all.
fn stored_value() -> impl Strategy<Value = String> {
    let leaf = prop_oneof![
        any::<i32>().prop_map(|n| n.to_string()),
        "[A-Za-z_][A-Za-z0-9_]{0,6}",
        any::<String>().prop_map(|s| ron::to_string(&s).unwrap()),
    ];
    let ron = leaf.prop_recursive(3, 16, 4, |inner| {
        prop_oneof![
            prop::collection::vec(inner.clone(), 0..4).prop_map(|v| format!("({})", v.join(","))),
            prop::collection::vec(inner.clone(), 0..4).prop_map(|v| format!("[{}]", v.join(","))),
            prop::collection::vec(("[a-z_]{1,6}", inner), 0..4).prop_map(|v| {
                let fields: Vec<String> = v.into_iter().map(|(k, v)| format!("{k}:{v}")).collect();
                format!("({})", fields.join(","))
            }),
        ]
    });
    prop_oneof![ron, "\\PC{0,30}"]
}

proptest! {
    #[test]
    fn a_bundle_reads_back_from_its_text_as_it_was(
        entries in prop::collection::btree_map(game_key(), stored_value(), 0..6),
    ) {
        let bundle = SaveBundle::new(fixture_made(), entries);
        let text = bundle.to_text();
        prop_assert_eq!(bundle.to_text(), text.clone());
        prop_assert_eq!(read_bundle(&text).unwrap(), bundle);
    }

    #[test]
    fn a_bundle_plans_every_entry_ready_and_applies_to_the_keys_chosen(
        entries in prop::collection::btree_map(game_key(), "\\PC{0,40}", 0..8),
        held in prop::collection::btree_map(game_key(), "\\PC{0,10}", 0..4),
        cut in "[a-z0-9]",
    ) {
        let mut source = MemoryStorage::new();
        for (key, value) in &entries {
            source.write(key, value).unwrap();
        }
        let keep = |key: &str| key < cut.as_str();
        let text = write_bundle(&source, &fixture_made(), keep).unwrap();
        let mut target = MemoryStorage::new();
        for (key, value) in &held {
            target.write(key, value).unwrap();
        }
        let plan = plan_import(&text, &target, &accept_all, &fixture_made()).unwrap();
        prop_assert!(plan.entries.iter().all(|e| e.verdict == Verdict::Ready));
        prop_assert!(plan.entries.iter().all(|e| e.replaces == held.contains_key(&e.key)));
        apply(&plan, &mut target, |_| true).unwrap();
        let mut expected = held.clone();
        expected.extend(
            entries.iter().filter(|(key, _)| keep(key)).map(|(k, v)| (k.clone(), v.clone())),
        );
        let expected: Vec<(String, String)> = expected.into_iter().collect();
        prop_assert_eq!(contents(&target), expected);
    }

    #[test]
    fn a_plan_of_any_text_never_panics(text in "\\PC*") {
        let _ = plan_import(&text, &MemoryStorage::new(), &accept_all, &fixture_made());
    }

    #[test]
    fn a_plan_of_text_shaped_like_a_bundle_never_panics(
        version in "[0-9]{1,3}|-1|99999999999",
        made in "\\(engine: \"[0-9.]{0,6}\", game: \".{0,6}\", content: \"[0-9a-f]{14,18}\"\\)|\\(\\)",
        entries in "\\{(\"[a-zA-Z_ -]{0,8}\": \".{0,8}\",? ?){0,3}\\}|\\[\\]",
    ) {
        let text = format!("SaveBundle(version: {version}, made: {made}, entries: {entries})");
        let _ = plan_import(&text, &MemoryStorage::new(), &slots(), &fixture_made());
        let _ = SaveBundleRon.decode(&AssetPath::new("x.ron"), text.as_bytes(), &DecodeCx::new());
    }

    #[test]
    fn the_format_never_panics_on_any_bytes(bytes in prop::collection::vec(any::<u8>(), 0..200)) {
        let _ = SaveBundleRon.decode(&AssetPath::new("x.ron"), &bytes, &DecodeCx::new());
    }
}

/// [`Slot`] with its version 2 read, whose gold was `coins`.
#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Chain {
    version: u32,
    gold: u32,
}

impl SaveFormat for Chain {
    const NAME: &str = "Slot";
    const VERSION: u32 = 3;
    const OLDEST: u32 = 2;

    fn upgrade<'de, D: serde::Deserializer<'de>>(_: u32, from: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(rename = "Slot")]
        struct V2 {
            coins: u32,
        }
        let gold = V2::deserialize(from)?.coins;
        Ok(Self { version: 3, gold })
    }
}

#[test]
fn an_older_save_the_format_reads_is_written_as_it_is_and_read_as_the_new() {
    let old = "(version:2,coins:10)";
    let bundle = SaveBundle::new(
        fixture_made(),
        [
            ("a", old),
            ("b", "(version:1,coins:10)"),
            ("c", "(version:4)"),
            ("d", "(version:2,gold:10)"),
            ("e", "(version:3,gold:10)"),
        ]
        .into_iter()
        .map(|(k, v)| (k.to_owned(), v.to_owned()))
        .collect(),
    );
    let mut storage = MemoryStorage::new();
    let check = FormatCheck::<Chain>::new(|_| true);
    let plan = plan_import(&bundle.to_text(), &storage, &check, &fixture_made()).unwrap();
    let verdicts: Vec<Verdict> = plan.entries.iter().map(|entry| entry.verdict).collect();
    assert_eq!(
        verdicts,
        [
            Verdict::Migratable { from: 2, to: 3 },
            Verdict::Incompatible { found: 1, wants: 3 },
            Verdict::Incompatible { found: 4, wants: 3 },
            Verdict::Unreadable,
            Verdict::Ready,
        ]
    );
    let applied = apply(&plan, &mut storage, |_| true).unwrap();
    assert_eq!(applied.written, ["a", "e"]);
    assert_eq!(storage.read("a").unwrap().as_deref(), Some(old));
    let gold = Chain {
        version: 3,
        gold: 10,
    };
    assert_eq!(KeptSave::new("a").read(&storage), Kept::Save(gold));
}

#[test]
fn the_engines_keys_read_as_this_build_writes_them() {
    use crate::ctx::GameData;
    let mut c = crate::toy::ctx();
    c.change_settings(|s| s.fullscreen = true)
        .unwrap_or_else(|e| panic!("{e}"));
    let checks = engine_checks(c.game.keymap_def());
    let settings = c.settings().to_ron();
    let keys = crate::input::PlayerKeys::<crate::toy::Action>::default().to_ron();
    let layout = c
        .game
        .keymap_def()
        .first_layout()
        .unwrap_or_else(|| panic!("a layout"));
    for (key, text) in [
        ("settings", settings.as_str()),
        // A record with the game's name before it, as an older one.
        ("settings", "Settings(fullscreen:true)"),
        ("keybindings", keys.as_str()),
        // Edited by hand: comments before the record.
        ("keybindings", "// note\nPlayerKeys(version:2,layouts:{})"),
        ("keybindings", "/* note */ (version:2,layouts:{})"),
        ("layout", layout.name()),
        ("tips_seen", "one\ntwo"),
    ] {
        assert_eq!(checks.check(key, text), Verdict::Ready, "{key}: {text}");
    }
    assert_eq!(checks.check("garden", "()"), Verdict::Unknown);
}

/// ADR-0332: saved keys that leave a required action unbound read in a game
/// played with the pointer alone, and in no other.
#[test]
fn a_pointer_only_games_keys_read_with_an_action_unbound() {
    use crate::ctx::GameData;
    let mut c = crate::toy::ctx();
    let layout = c.layout().unwrap();
    let mut keys = c.layout_bindings(layout);
    keys.clear(crate::toy::Action::Confirm, 0);
    c.set_layout_bindings(layout, keys).unwrap();
    let text = c.player_keys().to_ron();
    let verdict = |checks: Checks| checks.check("keybindings", &text);
    assert_eq!(verdict(engine_checks_of(&c.game)), Verdict::Unreadable);
    c.game.pointer_only = true;
    assert_eq!(verdict(engine_checks_of(&c.game)), Verdict::Ready);
    let by_keymap = engine_checks(c.game.keymap_def());
    assert_eq!(verdict(by_keymap), Verdict::Unreadable);
}

#[test]
fn the_engines_keys_of_another_version_or_broken_are_told_apart() {
    use crate::ctx::GameData;
    let c = crate::toy::ctx();
    let checks = engine_checks(c.game.keymap_def());
    for (key, text, verdict) in [
        ("settings", "(version:9)", incompatible(9, 1)),
        ("settings", "(version:1)", Verdict::Ready),
        ("settings", "(fullscreen:3)", Verdict::Unreadable),
        ("settings", "broken", Verdict::Unreadable),
        ("keybindings", "(version:9,layouts:{})", incompatible(9, 2)),
        ("keybindings", "(version:0,layouts:{})", incompatible(0, 2)),
        ("keybindings", "(layouts:{})", Verdict::Unreadable),
        ("keybindings", "broken", Verdict::Unreadable),
        ("keybindings", "(version:2,layouts:5)", Verdict::Unreadable),
        ("layout", "Sideways", Verdict::Unreadable),
    ] {
        assert_eq!(checks.check(key, text), verdict, "{key}: {text}");
    }
}

fn incompatible(found: u32, wants: u32) -> Verdict {
    Verdict::Incompatible { found, wants }
}

/// A save whose older version this build still reads.
#[derive(Deserialize)]
#[expect(dead_code, reason = "read by serde")]
struct Garden {
    version: u32,
    #[serde(default)]
    rows: u32,
}

impl SaveFormat for Garden {
    const NAME: &str = "Garden";
    const VERSION: u32 = 3;
}

#[test]
fn a_format_check_reads_each_version_in_its_range() {
    let check = FormatCheck::<Garden>::new(|_| true).reading(2..=3);
    for (text, verdict) in [
        ("(version:2)", Verdict::Ready),
        ("(version:3,rows:4)", Verdict::Ready),
        ("(version:1)", incompatible(1, 3)),
        ("(version:4)", incompatible(4, 3)),
        ("(version:2,rows:\"x\")", Verdict::Unreadable),
    ] {
        assert_eq!(check.check("garden", text), verdict, "{text}");
    }
    let only = FormatCheck::<Garden>::new(|_| true);
    assert_eq!(only.check("garden", "(version:2)"), incompatible(2, 3));
}

/// The checks of a profile's file: a game's [`Chain`] save in `slot`, then
/// the engine's own keys, and the plan of `slot`'s text `slot` among them.
fn profile_plan(slot: &str, storage: &dyn Storage) -> ImportPlan {
    use crate::ctx::GameData;
    let c = crate::toy::ctx();
    let checks = Checks::new()
        .with(FormatCheck::<Chain>::new(|key| key == "slot"))
        .with(engine_checks(c.game.keymap_def()));
    let entries = [("slot", slot), ("tips_seen", "one")].map(|(k, v)| (k.to_owned(), v.to_owned()));
    let text = SaveBundle::new(fixture_made(), entries.into_iter().collect()).to_text();
    plan_import(&text, storage, &checks, &fixture_made()).unwrap()
}

#[test]
fn an_imported_profiles_older_save_that_migrates_is_written_and_read() {
    let mut computer = MemoryStorage::new();
    let mut profile = ProfileStore::of(&mut computer, ProfileId::FIRST);
    let plan = profile_plan("(version:2,coins:10)", &profile);
    let slot = plan.entry("slot").map(|entry| entry.verdict);
    assert_eq!(slot, Some(Verdict::Migratable { from: 2, to: 3 }));
    let applied = apply(&plan, &mut profile, |_| true).unwrap();
    assert_eq!(applied.written, ["slot", "tips_seen"]);
    let gold = Chain {
        version: 3,
        gold: 10,
    };
    assert_eq!(KeptSave::new("slot").read(&profile), Kept::Save(gold));
}

#[test]
fn an_imported_profiles_save_that_cant_be_read_is_refused_with_why() {
    for (text, why) in [
        ("(version:1,coins:10)", incompatible(1, 3)),
        ("(version:4,gold:10)", incompatible(4, 3)),
        ("(version:2,gold:10)", Verdict::Unreadable),
    ] {
        let mut computer = MemoryStorage::new();
        let mut profile = ProfileStore::of(&mut computer, ProfileId::FIRST);
        let plan = profile_plan(text, &profile);
        let slot = plan.entry("slot").map(|entry| entry.verdict);
        assert_eq!(slot, Some(why), "{text}");
        let applied = apply(&plan, &mut profile, |_| true).unwrap();
        assert_eq!(applied.written, ["tips_seen"], "{text}");
        assert_eq!(profile.read("slot").unwrap(), None, "{text}");
    }
}
