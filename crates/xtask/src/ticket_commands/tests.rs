use std::fs;
use std::path::{Path, PathBuf};

use super::*;
use crate::ids::git_tests::git;
use crate::tickets::Sources;

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

// Two versions of a report, as a change to its type would make them.
mod old {
    use super::*;

    #[derive(Serialize, Deserialize, JsonSchema)]
    #[serde(rename_all = "kebab-case")]
    pub enum Kind {
        PlannedTwice,
        SecondWord,
    }

    #[derive(Serialize, Deserialize, JsonSchema)]
    pub struct Report {
        pub id: String,
        pub together: bool,
        pub score_permille: u16,
        pub kind: Kind,
        pub reasons: Vec<String>,
    }

    impl super::Report for Report {
        const COMMAND: &'static str = "t";
        const VERSION: u32 = 1;
    }
}

/// `old::Report`'s schema, then the same with `from` replaced by `to` in
/// its text.
fn changed(from: &str, to: &str) -> (Value, Value) {
    let old = schema_of::<old::Report>();
    let text = serde_json::to_string_pretty(&old).unwrap();
    assert!(text.contains(from), "{from}");
    let new = serde_json::from_str(&text.replacen(from, to, 1)).unwrap();
    (old, new)
}

macro_rules! report {
    ($name:ident { $($field:tt)* }) => {
        mod $name {
            use super::*;
            #[derive(Serialize, Deserialize, JsonSchema)]
            pub struct Report { $($field)* }
            impl super::Report for Report {
                const COMMAND: &'static str = "t";
                const VERSION: u32 = 2;
            }
        }
    };
}

report!(removed {
    pub id: String,
    pub together: bool,
    pub score_permille: u16,
    pub kind: old::Kind,
});
report!(renamed {
    pub id: String,
    pub together: bool,
    pub score_permille: u16,
    pub kind: old::Kind,
    pub why: Vec<String>,
});
report!(retyped {
    pub id: String,
    pub together: bool,
    pub score_permille: u16,
    pub kind: old::Kind,
    pub reasons: Vec<u32>,
});
report!(not_always_written {
    pub id: String,
    #[serde(skip_serializing_if = "std::ops::Not::not", default)]
    pub together: bool,
    pub score_permille: u16,
    pub kind: old::Kind,
    pub reasons: Vec<String>,
});
report!(widened {
    pub id: String,
    pub together: bool,
    pub score_permille: u32,
    pub kind: old::Kind,
    pub reasons: Vec<String>,
});
report!(optional_added {
    pub id: String,
    pub together: bool,
    pub score_permille: u16,
    pub kind: old::Kind,
    pub reasons: Vec<String>,
    /// New, and not always written.
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub note: Option<String>,
});
report!(required_added {
    pub id: String,
    pub together: bool,
    pub score_permille: u16,
    pub kind: old::Kind,
    pub reasons: Vec<String>,
    pub note: String,
});

mod more_kinds {
    use super::*;

    #[derive(Serialize, Deserialize, JsonSchema)]
    #[serde(rename_all = "kebab-case")]
    pub enum Kind {
        PlannedTwice,
        SecondWord,
        UsesWhatAnotherCreates,
    }

    #[derive(Serialize, Deserialize, JsonSchema)]
    pub struct Report {
        pub id: String,
        pub together: bool,
        pub score_permille: u16,
        pub kind: Kind,
        pub reasons: Vec<String>,
    }

    impl super::Report for Report {
        const COMMAND: &'static str = "t";
        const VERSION: u32 = 2;
    }
}

fn breaks_to<T: Report>() -> Vec<String> {
    breaks("t", &schema_of::<old::Report>(), &schema_of::<T>())
}

#[test]
fn a_removed_renamed_or_retyped_field_breaks() {
    let removed = breaks_to::<removed::Report>();
    assert!(
        removed
            .iter()
            .any(|b| b.contains("reasons: the field is gone")),
        "{removed:?}"
    );
    let renamed = breaks_to::<renamed::Report>();
    assert!(
        renamed
            .iter()
            .any(|b| b.contains("reasons: the field is gone")),
        "{renamed:?}"
    );
    assert!(
        renamed
            .iter()
            .any(|b| b.contains("why: a new field is required")),
        "{renamed:?}"
    );
    let retyped = breaks_to::<retyped::Report>();
    assert!(!retyped.is_empty(), "{retyped:?}");
}

#[test]
fn a_field_made_required_or_no_longer_always_written_breaks() {
    let required = breaks_to::<required_added::Report>();
    assert!(
        required
            .iter()
            .any(|b| b.contains("note: a new field is required")),
        "{required:?}"
    );
    // `conflicts` no longer writing `together` when false: its type is
    // unchanged, and a reader that requires it fails.
    let dropped = breaks_to::<not_always_written::Report>();
    assert_eq!(
        dropped,
        ["tools/ticket-commands/t: together: the field may now be absent"]
    );
    // And the other way: an optional field made required.
    let mut old = schema_of::<old::Report>();
    old["properties"]["extra"] = serde_json::json!({"type": "string"});
    let mut new = old.clone();
    new["required"].as_array_mut().unwrap().push("extra".into());
    let made = breaks("t", &old, &new);
    assert!(
        made.iter()
            .any(|b| b.contains("extra: the field is now required")),
        "{made:?}"
    );
}

#[test]
fn a_new_enum_value_breaks() {
    let found = breaks_to::<more_kinds::Report>();
    assert!(
        found
            .iter()
            .any(|b| b.contains("\"uses-what-another-creates\" is new")),
        "{found:?}"
    );
    let (old, new) = changed("\"second-word\"", "\"second-words\"");
    let found = breaks("t", &old, &new);
    assert!(found.iter().any(|b| b.contains("is gone")), "{found:?}");
}

#[test]
fn a_u16_become_u32_breaks_as_its_maximum_goes() {
    let found = breaks_to::<widened::Report>();
    assert!(found.iter().any(|b| b.contains("`format`")), "{found:?}");
    assert!(
        found
            .iter()
            .any(|b| b.contains("`maximum` changed from 65535 to nothing")),
        "{found:?}"
    );
}

#[test]
fn a_new_optional_field_and_new_words_break_nothing() {
    assert_eq!(breaks_to::<optional_added::Report>(), Vec::<String>::new());
    let (old, new) = changed("\"description\": \"", "\"description\": \"New words. ");
    assert_eq!(breaks("t", &old, &new), Vec::<String>::new());
}

#[test]
fn two_inline_fields_once_one_reference_are_each_compared() {
    // `ready`'s `unread.tickets[]` and `waiting[]` are both `Waiting`; a
    // version that inlines both and drops `reason` from the second only
    // breaks a reader of `waiting[]`.
    let old: Value = serde_json::from_str(
        &checked_in()
            .into_iter()
            .find(|(n, _)| n == "ready.v1.schema.json")
            .unwrap()
            .1,
    )
    .unwrap();
    let waiting = old["$defs"]["Waiting"].clone();
    let mut new = old.clone();
    new["$defs"]["Unread"]["properties"]["tickets"]["items"] = waiting.clone();
    let mut short = waiting;
    short["properties"]
        .as_object_mut()
        .unwrap()
        .remove("reason");
    short["required"] = serde_json::json!(["id", "title", "waits_for"]);
    new["properties"]["waiting"]["items"] = short;
    let found = breaks("ready", &old, &new);
    assert!(
        found
            .iter()
            .any(|b| b.contains("waiting[].reason: the field is gone")),
        "{found:?}"
    );
}

fn versions(list: &[(u32, Value)]) -> BTreeMap<u32, Value> {
    list.iter().cloned().collect()
}

#[test]
fn judge_holds_each_version_to_its_breaks() {
    let v1 = schema_of::<old::Report>();
    let broken = schema_of::<removed::Report>();
    let compatible = schema_of::<optional_added::Report>();
    let base = versions(&[(1, v1.clone())]);

    assert_eq!(judge("t", &BTreeMap::new(), &base), Judged::New);
    assert_eq!(judge("t", &base, &base), Judged::Kept);
    assert_eq!(
        judge("t", &base, &versions(&[(1, compatible.clone())])),
        Judged::Kept
    );

    let Judged::Wrong(why) = judge("t", &base, &versions(&[(1, broken.clone())])) else {
        panic!("a break kept v1");
    };
    assert!(
        why[0].contains("Raise the version") && why[0].contains("t v2"),
        "{why:?}"
    );

    let raised = versions(&[(1, v1.clone()), (2, broken.clone())]);
    let Judged::Broke { version, breaks } = judge("t", &base, &raised) else {
        panic!("a break raised to v2");
    };
    assert_eq!(version, 2);
    assert_ne!(breaks, Vec::<String>::new());

    let Judged::Wrong(why) = judge("t", &base, &versions(&[(1, v1.clone()), (2, compatible)]))
    else {
        panic!("a raise with no break");
    };
    assert!(why[0].contains("a version raised with no break"), "{why:?}");

    let Judged::Wrong(why) = judge("t", &base, &versions(&[(2, broken.clone())])) else {
        panic!("the old file gone");
    };
    assert!(why[0].contains("an older version's file stays"), "{why:?}");

    // Once v2 is answered, v1 stays as it was, in every later PR too.
    let after = versions(&[(1, v1.clone()), (2, broken.clone())]);
    assert_eq!(judge("t", &after, &after), Judged::Kept);
    let Judged::Wrong(why) = judge("t", &after, &versions(&[(2, broken.clone())])) else {
        panic!("a superseded file deleted later");
    };
    assert!(
        why[0].contains("t.v1.schema.json: changed or gone"),
        "{why:?}"
    );

    let Judged::Wrong(why) = judge("t", &base, &versions(&[(1, v1), (3, broken)])) else {
        panic!("a raise by two");
    };
    assert!(why[0].contains("v1 to v3"), "{why:?}");

    let Judged::Wrong(why) = judge("t", &base, &BTreeMap::new()) else {
        panic!("the schemas gone");
    };
    assert!(why[0].contains("no schema of `t` is left"), "{why:?}");
}

fn notes(lines: &str) -> String {
    format!("---\nid: \"3770\"\n---\n\n# 3770\n\n## Completion notes\n\n{lines}\n")
}

#[test]
fn the_line_is_read_from_the_notes_naming_its_command_and_version() {
    let body =
        notes("Did it.\n\nTicket commands: conflicts v2: verdict.reasons is a list of objects");
    assert_eq!(
        names_break(&body, "conflicts", 2).as_deref(),
        Some("Ticket commands: conflicts v2: verdict.reasons is a list of objects")
    );
    assert_eq!(names_break(&body, "conflicts", 3), None);
    assert_eq!(names_break(&body, "doubt", 2), None);
    let two = notes("- Ticket commands: doubt v2, ready v3: renamed `kind`");
    assert!(names_break(&two, "ready", 3).is_some());
    // Only the header declares: a mention after it doesn't, and a line
    // that says nothing of what a reader changes doesn't either.
    let mention = notes("Ticket commands: footprint v2: see the examples; doubt v2");
    assert_eq!(names_break(&mention, "doubt", 2), None);
    assert!(names_break(&mention, "footprint", 2).is_some());
    assert_eq!(
        names_break(&notes("Ticket commands: doubt v2:"), "doubt", 2),
        None
    );
    assert_eq!(
        names_break(&notes("Ticket commands: doubt v2"), "doubt", 2),
        None
    );
    // Outside the notes, it isn't read.
    let outside = "# 3770\n\nTicket commands: conflicts v2: x\n\n## Completion notes\n\nnone\n";
    assert_eq!(names_break(outside, "conflicts", 2), None);
}

fn schemas(list: &[(&str, u32, Value)]) -> Schemas {
    let mut schemas = Schemas::new();
    for (command, version, schema) in list {
        schemas
            .entry((*command).to_owned())
            .or_default()
            .insert(*version, schema.clone());
    }
    schemas
}

#[test]
fn a_break_fails_without_its_line_and_passes_with_it() {
    let v1 = schema_of::<old::Report>();
    let base = schemas(&[("t", 1, v1.clone())]);
    let head = schemas(&[
        ("t", 1, v1.clone()),
        ("t", 2, schema_of::<removed::Report>()),
    ]);
    let work = PrKind::Work("3770".to_owned());

    let none = |_: &str| Some(notes("Follow-ups: none"));
    let failed = check(&base, &head, &work, &none, true);
    assert_eq!(failed.errors.len(), 1, "{failed:?}");
    assert!(failed.errors[0].contains("Ticket commands: t v2: <what a reader changes>"));
    let warned = check(&base, &head, &work, &none, false);
    assert!(
        warned.errors.is_empty() && warned.warnings.len() == 1,
        "{warned:?}"
    );

    let said = |_: &str| Some(notes("Ticket commands: t v2: `reasons` is gone"));
    let passed = check(&base, &head, &work, &said, true);
    assert!(passed.errors.is_empty(), "{passed:?}");
    assert_eq!(
        passed.report,
        "t: v2: Ticket commands: t v2: `reasons` is gone\n"
    );

    let bot = check(&base, &head, &PrKind::Bot, &none, true);
    assert!(bot.errors.is_empty() && bot.warnings.len() == 1, "{bot:?}");

    // A pin move breaks no command: the break is a ticket's work (3772).
    let pin = PrKind::CrewPin {
        from: "0.1.0".to_owned(),
        to: "0.2.0".to_owned(),
    };
    let moved = check(&base, &head, &pin, &none, false);
    assert_eq!(moved.errors.len(), 1, "{moved:?}");
    assert!(
        moved.errors[0].contains("a Crew pin PR breaks no ticket command"),
        "{moved:?}"
    );

    // An optional field added passes with no line and no new version.
    let compatible = schemas(&[("t", 1, schema_of::<optional_added::Report>())]);
    let quiet = check(&base, &compatible, &work, &none, true);
    assert!(quiet.errors.is_empty(), "{quiet:?}");
    assert_eq!(quiet.report, "t: no break\n");
}

#[test]
fn a_name_that_is_no_schema_s_fails() {
    assert_eq!(
        parse_name("conflicts.v2.schema.json"),
        Some(("conflicts", 2))
    );
    assert_eq!(parse_name("conflicts.v0.schema.json"), None);
    assert_eq!(parse_name("conflicts.schema.json"), None);
    assert_eq!(parse_name("README.md"), None);
    let errors = schemas_of(&[("notes.txt".to_owned(), "{}".to_owned())]).unwrap_err();
    assert!(errors[0].contains("not named"), "{errors:?}");
}

/// The files on disk, as `tests` reads them.
fn checked_in() -> Vec<(String, String)> {
    files_on_disk(&repo_root()).unwrap()
}

#[test]
fn the_checked_in_schemas_are_what_the_report_types_generate() {
    let errors = stale(&generated(), &checked_in());
    assert!(errors.is_empty(), "{}", errors.join("\n"));
    // A file of a version past the code's, or of no command, fails too.
    let mut extra = checked_in();
    extra.push(("ready.v9.schema.json".to_owned(), "{}".to_owned()));
    extra.push(("nothing.v1.schema.json".to_owned(), "{}".to_owned()));
    let errors = stale(&generated(), &extra);
    assert_eq!(errors.len(), 2, "{errors:?}");
    // And one that differs names the command that rewrites it.
    let mut edited = checked_in();
    let active = generated()[0].name.clone();
    let (_, text) = edited.iter_mut().find(|(name, _)| *name == active).unwrap();
    text.push(' ');
    let errors = stale(&generated(), &edited);
    assert!(errors[0].contains(WRITE), "{errors:?}");
}

/// `text` holds to `T`'s schema: it reads back into its answer, its tag is
/// `T`'s, and its top-level keys are the schema's properties, the required
/// ones among them.
fn holds_to<T: Report>(text: &str) {
    let answer: Answer<T> = serde_json::from_str(text).unwrap_or_else(|e| panic!("{e}: {text}"));
    assert_eq!(answer.schema, tag::<T>());
    assert!(
        text.trim_start().starts_with("{\n  \"schema\": "),
        "the tag comes first"
    );
    let value: Value = serde_json::from_str(text).unwrap();
    let file = file_name(T::COMMAND, T::VERSION);
    let (_, on_disk) = checked_in().into_iter().find(|(n, _)| *n == file).unwrap();
    let schema: Value = serde_json::from_str(&on_disk).unwrap();
    let props = schema["properties"].as_object().unwrap();
    let keys = value.as_object().unwrap();
    for key in keys.keys() {
        assert!(props.contains_key(key), "{file}: `{key}` is no property");
    }
    for required in schema["required"].as_array().unwrap() {
        assert!(
            keys.contains_key(required.as_str().unwrap()),
            "{file}: `{required}` missing"
        );
    }
}

/// The open tickets' ids, this repository's own.
fn open_ids() -> Vec<String> {
    let dir = repo_root().join("tickets/open");
    let mut ids: Vec<String> = fs::read_dir(dir)
        .unwrap()
        .filter_map(|e| {
            let name = e.unwrap().file_name().to_string_lossy().into_owned();
            let id = name.get(..4)?.to_owned();
            id.bytes().all(|b| b.is_ascii_digit()).then_some(id)
        })
        .collect();
    ids.sort();
    ids
}

#[test]
fn ready_answers_its_schema() {
    let no_game = repo_root().join("no-such-game-checkout");
    let (text, _) = ready::run(&repo_root(), true, true, &Sources::at(&no_game)).unwrap();
    holds_to::<ready::Report>(&text);
}

#[test]
fn footprint_answers_its_schema() {
    let (text, _) = footprint::run(&repo_root(), &open_ids()[0], true).unwrap();
    holds_to::<footprint::Footprint>(&text);
}

#[test]
fn conflicts_answers_its_schema() {
    let ids = open_ids();
    let no_prs = || unreachable!("not asked with --open");
    let (text, _) = conflicts::run(&repo_root(), &ids[..2], false, true, &no_prs).unwrap();
    holds_to::<conflicts::Report>(&text);
}

#[test]
fn show_answers_its_schema() {
    // An open ticket, and a done one.
    let ids = open_ids();
    for id in [ids[0].as_str(), "2001"] {
        let (text, _) = show::run(&repo_root(), id, true).unwrap();
        holds_to::<show::Item>(&text);
    }
}

#[test]
fn doubt_answers_its_schema() {
    let (text, _) = doubt::run(&repo_root(), &[], true).unwrap();
    holds_to::<doubt::Report>(&text);
}

/// A temporary repository whose `main` holds the checked-in schemas.
struct Scratch(PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn commit_schemas(dir: &Path, files: &[(String, String)], message: &str) {
    fs::create_dir_all(dir.join(DIR)).unwrap();
    for (name, text) in files {
        fs::write(dir.join(DIR).join(name), text).unwrap();
    }
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-q", "-m", message]);
}

#[test]
fn the_base_is_read_at_the_merge_base_not_at_a_main_that_moved() {
    let dir = std::env::temp_dir().join(format!("xtask-ticket-commands-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let scratch = Scratch(dir.clone());
    git(&dir, &["init", "-q", "--initial-branch=main"]);
    git(&dir, &["config", "user.name", "test"]);
    git(&dir, &["config", "user.email", "test@example.invalid"]);
    let none = dir.join(".git").join("no-hooks");
    git(&dir, &["config", "core.hooksPath", none.to_str().unwrap()]);
    git(&dir, &["config", "commit.gpgsign", "false"]);
    let files = checked_in();
    commit_schemas(&dir, &files, "v1");
    git(&dir, &["checkout", "-q", "-b", "t3770-x"]);
    // `main` moves on: `ready` broke there, to v2.
    git(&dir, &["checkout", "-q", "main"]);
    let mut v2 = files
        .iter()
        .find(|(n, _)| n == "ready.v1.schema.json")
        .unwrap()
        .clone();
    v2.0 = "ready.v2.schema.json".to_owned();
    v2.1 = v2.1.replace("\"position\",", "");
    commit_schemas(&dir, &[v2], "ready v2");
    git(&dir, &["checkout", "-q", "t3770-x"]);

    let options = docs_rules::Options {
        base: Some("main".to_owned()),
        head: None,
        pr_branch: Some("t3770-x".to_owned()),
        pr_title: Some("[3770] x".to_owned()),
    };
    let outcome = run_check(&dir, &options);
    assert!(outcome.errors.is_empty(), "{outcome:?}");
    assert!(outcome.report.contains("ready: no break"), "{outcome:?}");

    // Read at `main`'s tip, `ready` would have gone from v2 to v1.
    let tip = schemas_of(&files_at(&dir, "main").unwrap()).unwrap();
    let head = schemas_of(&files).unwrap();
    let wrong = check(&tip, &head, &PrKind::Work("3770".into()), &|_| None, true);
    assert!(
        wrong.errors.iter().any(|e| e.contains("v2 to v1")),
        "{wrong:?}"
    );
    drop(scratch);
}

#[test]
fn the_options_parse() {
    let args = |list: &[&str]| list.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    assert_eq!(Options::parse(&args(&["--write"])), Some(Options::Write));
    assert_eq!(Options::parse(&args(&["--write", "--base", "x"])), None);
    assert_eq!(
        Options::parse(&args(&["--check", "--base", "HEAD^1"])),
        Some(Options::Check(docs_rules::Options {
            base: Some("HEAD^1".to_owned()),
            ..docs_rules::Options::default()
        }))
    );
    assert_eq!(Options::parse(&args(&["--check", "--head", "x"])), None);
    assert_eq!(Options::parse(&args(&[])), None);
}
