//! The acceptance cases of tickets 3570 and 3596, on tickets written here,
//! with the existence check given as a fixed set.

use std::fs;

use super::*;
use crate::tickets::footprint::PathEntry;

/// A ticket's body: `steps` under Implementation steps, `scope` in its
/// **In** list, and a name in its **Out** list that it never names.
fn body(scope: &str, steps: &str) -> String {
    format!(
        "# x\n\n## Context\n\nWhy.\n\n## Scope\n\n**In:**\n{scope}\n\n**Out (do not do):**\n\
         - `out_name` is another's.\n\n## Implementation steps\n\n{steps}\n\n\
         ## Acceptance criteria\n\n- [ ] It works.\n"
    )
}

/// Open ticket `id`, with the clauses the ticket lint finds in its body.
fn open(id: &str, blocked_by: &[&str], scope: &str, steps: &str) -> Open {
    let body = body(scope, steps);
    let clauses = crate::tickets::find_clauses(&body, 1)
        .into_iter()
        .flat_map(|c| c.ids)
        .collect();
    let blocked_by = blocked_by.iter().map(ToString::to_string).collect();
    Open::read(id, blocked_by, clauses, &body, "", Footprint::default())
}

/// A name as its span wrote it: `qualifier::name`, or the name alone.
fn shown(named: &Named) -> String {
    match &named.qualifier {
        Some(q) => format!("{q}::{}", named.name),
        None => named.name.clone(),
    }
}

/// A footprint with one path for each of `paths`.
fn printed(paths: &[&str]) -> Footprint {
    Footprint {
        paths: paths
            .iter()
            .map(|path| PathEntry {
                path: (*path).to_string(),
                planned: false,
                reasons: vec!["named".to_string()],
            })
            .collect(),
        ..Footprint::default()
    }
}

fn of(tickets: &[Open], existing: &[&str]) -> Vec<String> {
    let existing = existing.iter().map(ToString::to_string).collect();
    doubts(tickets, &existing, &[])
        .into_iter()
        .map(|d| d.evidence)
        .collect()
}

#[test]
fn a_name_one_adds_and_another_names_with_no_edge_is_kind_1() {
    let maker = open("3042", &[], "", "1. Add `foo_bar` to the crate.");
    let user = open("3561", &[], "", "1. Call `foo_bar` on each.");
    let found = doubts(&[maker, user], &BTreeSet::new(), &[]);
    assert_eq!(
        found,
        [Doubt {
            kind: Kind::UsesWhatAnotherCreates,
            tickets: vec!["3561".to_string(), "3042".to_string()],
            evidence: "3561 uses `foo_bar`, which 3042 creates; no edge".to_string(),
        }]
    );
    // With the edge, directly or through another ticket, nothing.
    let maker = open("3042", &[], "", "1. Add `foo_bar` to the crate.");
    let between = open("3100", &["3042"], "", "1. Extend `foo_bar`.");
    let user = open(
        "3561",
        &["3100"],
        "",
        "1. After 3100, call `foo_bar` on each.",
    );
    assert_eq!(of(&[maker, between, user], &[]), Vec::<String>::new());
}

#[test]
fn a_name_the_code_has_is_never_created() {
    let maker = open("3042", &[], "", "1. Add `foo_bar` and `Fresh`.");
    let user = open("3561", &[], "", "1. Call `foo_bar` and `Fresh`.");
    let other = open("3562", &[], "", "1. Add `foo_bar`.");
    assert_eq!(
        of(&[maker, user, other], &["foo_bar"]),
        ["3561 uses `Fresh`, which 3042 creates; no edge"]
    );
}

#[test]
fn two_tickets_adding_one_name_are_kind_2() {
    let a = open("2411", &[], "", "1. Write `release_all` and `forget_held`.");
    let b = open("3042", &[], "", "1. The mixer adds `release_all`.");
    let found = doubts(&[a, b], &BTreeSet::new(), &[]);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].kind, Kind::PlannedTwice);
    assert_eq!(found[0].evidence, "2411 and 3042 both create `release_all`");
    // Tied by an edge or a clause, the second plans it knowingly.
    let a = open("2411", &[], "", "1. Write `release_all`.");
    let b = open(
        "3042",
        &[],
        "",
        "1. **Either order with 2411:** if 2411 is done, use it; if not, add `release_all`.",
    );
    assert_eq!(of(&[a, b], &[]), Vec::<String>::new());
}

#[test]
fn an_either_order_clause_between_the_two_silences_kind_1() {
    let user_clause = "1. **Either order with 3042:** if 3042 is done, call `foo_bar`; if \
                       not, nothing to do.";
    let maker = open("3042", &[], "", "1. Add `foo_bar`.");
    let user = open("3561", &[], "", user_clause);
    assert_eq!(of(&[maker, user], &[]), Vec::<String>::new());
    // On the maker's side too.
    let maker_clause = "1. Add `foo_bar`. **Either order with 3561:** if 3561 is done, \
                        nothing; if not, nothing.";
    let maker = open("3042", &[], "", maker_clause);
    let user = open("3561", &[], "", "1. Call `foo_bar`.");
    assert_eq!(of(&[maker, user], &[]), Vec::<String>::new());
    // And a maker that waits on the user comes after it: no edge can be.
    let maker = open("3042", &["3561"], "", "1. After 3561, add `foo_bar`.");
    let user = open("3561", &[], "", "1. Call `foo_bar`.");
    assert_eq!(of(&[maker, user], &[]), Vec::<String>::new());
}

#[test]
fn a_blocker_sharing_nothing_with_its_blocked_ticket_is_kind_3() {
    let awaited = open("3542", &[], "", "1. Add `Mixer`.");
    let waiter = open("3561", &["3542"], "", "1. Something else.");
    let found = doubts(&[awaited, waiter], &BTreeSet::new(), &[]);
    assert_eq!(
        found,
        [Doubt {
            kind: Kind::BlockerMayBeFalse,
            tickets: vec!["3561".to_string(), "3542".to_string()],
            evidence: "3561 waits on 3542 but names nothing it makes".to_string(),
        }]
    );
    // Naming what it creates, naming it, or sharing a path: nothing.
    for steps in ["1. Use `Mixer`.", "1. Build on 3542's work."] {
        let awaited = open("3542", &[], "", "1. Add `Mixer`.");
        let waiter = open("3561", &["3542"], "", steps);
        assert_eq!(of(&[awaited, waiter], &[]), Vec::<String>::new(), "{steps}");
    }
    let entry = |path: &str| PathEntry {
        path: path.to_string(),
        planned: false,
        reasons: vec!["named".to_string()],
    };
    let mut awaited = open("3542", &[], "", "1. Nothing named.");
    awaited.footprint.paths = vec![entry("crates/audio/")];
    let mut waiter = open("3561", &["3542"], "", "1. Something else.");
    waiter.footprint.paths = vec![entry("crates/audio/src/mix.rs")];
    assert_eq!(of(&[awaited, waiter], &[]), Vec::<String>::new());
    // A blocker that makes nothing doubt sees says so; a done or a game
    // blocker is no open one.
    let awaited = open("3542", &[], "", "1. Decide.");
    let waiter = open("3561", &["3542", "2001", "game#1131"], "", "1. Else.");
    assert_eq!(
        of(&[awaited, waiter], &[]),
        ["3561 waits on 3542 but names nothing it makes (doubt sees nothing it makes)"]
    );
}

#[test]
fn a_verb_creates_the_names_after_it_up_to_another_word_or_the_sentence_s_end() {
    let mut creates = BTreeSet::new();
    let mut names = BTreeSet::new();
    let item = "1. Add a new `pub fn alpha_one(x: u8)`, `Beta` and the `Gamma::delta_two`. \
                Then `Epsilon`; write tests for `zeta_three`, and adds: `EtaFour`. \
                **New** `ThetaFive<T>`, then a `Iota` struct. `crates/x/src/kappa_six.rs`: \
                `LambdaSeven`.";
    read_item(item, &mut creates, &mut names);
    let made: Vec<String> = creates.iter().map(shown).collect();
    assert_eq!(
        made,
        [
            "Beta",
            "EtaFour",
            "ThetaFive",
            "alpha_one",
            "Gamma::delta_two"
        ]
    );
    let listed: Vec<String> = names.iter().map(shown).collect();
    for name in ["Epsilon", "zeta_three", "Iota", "Gamma", "LambdaSeven"] {
        assert!(listed.iter().any(|n| n == name), "{name}: {listed:?}");
    }
    assert!(
        !listed.iter().any(|n| n.contains("kappa_six")),
        "{listed:?}"
    );
}

#[test]
fn a_name_has_an_underscore_or_a_capital_and_is_no_path() {
    for name in ["foo_bar", "Foo", "CODE_LICENSES", "SH0042", "Dir8", "_held"] {
        assert!(is_name(name), "{name}");
    }
    for word in ["predict", "NNNN", "JSON", "ab", "8_bit", "foo-bar", "__"] {
        assert!(!is_name(word), "{word}");
    }
    let names = |span: &str| names_in(span).iter().map(shown).collect::<Vec<_>>();
    assert_eq!(names("tickets::footprint::Repo<T>"), ["footprint::Repo"]);
    assert_eq!(names("crates/x/src/foo_bar.rs"), Vec::<String>::new());
    assert_eq!(names("site_data.rs"), Vec::<String>::new());
    let created = |span: &str| created_in(span).as_ref().map(shown);
    assert_eq!(created("Kind::new"), None);
    assert_eq!(created("struct Hold { a: u8 }"), Some("Hold".to_string()));
    assert_eq!(created("x.rs"), None);
    assert_eq!(created("field_name: bool"), Some("field_name".to_string()));
    assert_eq!(
        created("Type::field_name: u8"),
        Some("Type::field_name".to_string())
    );
}

#[test]
fn what_a_ticket_names_leaves_out_its_context_and_its_out_list() {
    let mut body = body("- Read `InScope`.", "1. Call `in_steps`.");
    body = body.replace("Why.", "Why `in_context`.");
    let ticket = Open::read(
        "2001",
        Vec::new(),
        BTreeSet::new(),
        &body,
        "",
        Footprint::default(),
    );
    let named: Vec<String> = ticket.names.iter().map(shown).collect();
    assert_eq!(named, ["InScope", "in_steps"]);
    assert!(ticket.text.contains("in_context"));
    assert!(!ticket.text.contains("out_name"));
}

#[test]
fn a_second_word_is_reported_with_the_glossary_s_word() {
    let vocabulary = parse_vocabulary(
        r#"[(word: "Problem code", others: ["error code"]), (word: "Bot", others: ["ai player"])]"#,
    )
    .unwrap();
    let says = open("2001", &[], "- Every error code is listed.", "1. Nothing.");
    let names = open("2002", &[], "", "1. Write `AiPlayer`.");
    let neither = open(
        "2003",
        &[],
        "",
        "1. Write `ErrorCodes`, the codes of errors.",
    );
    let found: Vec<String> = doubts(&[says, names, neither], &BTreeSet::new(), &vocabulary)
        .into_iter()
        .filter(|d| d.kind == Kind::SecondWord)
        .map(|d| d.evidence)
        .collect();
    assert_eq!(
        found,
        [
            "2001 says \"error code\": the glossary's word is \"Problem code\"",
            "2002 says \"ai player\": the glossary's word is \"Bot\"",
        ]
    );
}

#[test]
fn the_vocabulary_names_glossary_words_in_lower_case() {
    let glossary = "| Word | New to |\n| ---- | --- |\n| `Ctx`, context | Shuyi |\n| Bot | x |\n";
    let words = glossary_words(glossary);
    let listed: Vec<&str> = words.iter().map(String::as_str).collect();
    assert_eq!(listed, ["bot", "context", "ctx"]);
    let vocabulary = parse_vocabulary(
        r#"[(word: "`Ctx`", others: ["the context"]), (word: "Robot", others: ["Droid"])]"#,
    )
    .unwrap();
    assert_eq!(
        check_vocabulary(&vocabulary, &words),
        [
            "tools/vocabulary.ron: `Robot` is no word of site/content/learn/book/glossary.md: \
             name the glossary's word",
            "tools/vocabulary.ron: `Droid` (of `Robot`) must be lower-case",
        ]
    );
}

#[test]
fn the_seeded_vocabulary_names_words_the_book_s_glossary_has() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let vocabulary = parse_vocabulary(&fs::read_to_string(root.join(VOCABULARY)).unwrap()).unwrap();
    let glossary = glossary_words(&fs::read_to_string(root.join(GLOSSARY)).unwrap());
    assert!(!vocabulary.is_empty());
    assert_eq!(
        check_vocabulary(&vocabulary, &glossary),
        Vec::<String>::new()
    );
}

#[test]
fn the_report_groups_the_doubts_by_kind() {
    let maker = open("3042", &[], "", "1. Add `foo_bar`.");
    let twin = open("3043", &[], "", "1. Add `foo_bar`.");
    let user = open("3561", &["3542"], "", "1. Call `foo_bar`.");
    let awaited = open("3542", &[], "", "1. Add `Mixer`.");
    let found = doubts(&[maker, twin, user, awaited], &BTreeSet::new(), &[]);
    assert_eq!(
        render(&found),
        "\
uses what another creates:
  3561 uses `foo_bar`, which 3042 and 3043 create; no edge
planned twice:
  3042 and 3043 both create `foo_bar`
a blocker that may be false:
  3561 waits on 3542 but names nothing it makes
3 doubts, warnings only
"
    );
    let json = serde_json::to_string(&found[1]).unwrap();
    assert!(json.contains("\"kind\":\"planned-twice\""), "{json}");
}

#[test]
fn split_words_reads_snake_and_camel_case() {
    assert_eq!(split_words("release_all"), "release all");
    assert_eq!(split_words("ErrorCode"), "error code");
    assert_eq!(split_words("Dir8Grid"), "dir8 grid");
    assert_eq!(split_words("AIPlayer"), "ai player");
    assert_eq!(split_words("AiPlayer"), "ai player");
    assert_eq!(split_words("HTTP"), "http");
}

#[test]
fn this_command_s_own_examples_are_no_code_that_has_a_name() {
    // `OnlyInDoubtTests` is in this file alone: were it read as code, every
    // example here would exist, and no doubt would hold.
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let names: BTreeSet<String> = ["OnlyInDoubtTests", "BTreeSet"].map(str::to_string).into();
    let found = existing(&root, &names).unwrap();
    assert_eq!(found, ["BTreeSet".to_string()].into());
}

#[test]
fn a_name_keeps_the_path_segment_its_span_puts_before_it() {
    let names = |span: &str| names_in(span).iter().map(shown).collect::<Vec<_>>();
    assert_eq!(names("crash::add_session(id)"), ["crash::add_session"]);
    assert_eq!(names("GizmoRole::Alert"), ["GizmoRole", "GizmoRole::Alert"]);
    assert_eq!(names("Hex(turns)"), ["Hex"]);
    assert_eq!(names("Alert(target)"), ["Alert"]);
    // A start of a path is no place, and only `::` qualifies.
    assert_eq!(names("crate::Curve"), ["Curve"]);
    assert_eq!(names("Self::Patrol"), ["Self", "Patrol"]);
    assert_eq!(names("Grid<Hex>"), ["Grid", "Hex"]);
    assert_eq!(
        created_in("pub fn crash::add_session(id: u8)")
            .as_ref()
            .map(shown),
        Some("crash::add_session".to_string())
    );
    assert_eq!(
        created_in("Projection::Hex").as_ref().map(shown),
        Some("Projection::Hex".to_string())
    );
}

#[test]
fn two_qualifiers_that_differ_are_two_things_and_a_bare_use_is_either() {
    // 2121's grid against 1120's projection: no doubt either way.
    let grid = open("2121", &[], "", "1. Add `GridKind::Hex`.");
    let projection = open("1120", &[], "", "1. Draw with `Projection::Hex`.");
    assert_eq!(of(&[grid, projection], &[]), Vec::<String>::new());
    // The same qualifier is the same thing.
    let grid = open("2121", &[], "", "1. Add `GridKind::Hex`.");
    let user = open("1120", &[], "", "1. Match on `GridKind::Hex`.");
    assert_eq!(
        of(&[grid, user], &[]),
        ["1120 uses `Hex`, which 2121 creates; no edge"]
    );
    // A bare use may be either.
    let grid = open("2121", &[], "", "1. Add `GridKind::Hex`.");
    let user = open("2737", &[], "", "1. Move with `Hex(turns)`.");
    assert_eq!(
        of(&[grid, user], &[]),
        ["2737 uses `Hex`, which 2121 creates; no edge"]
    );
    // A bare creator that never names the use's qualifier puts its name
    // elsewhere; one that names it may put it there.
    let grid = open("2121", &[], "", "1. Add `Hex`, with `Hex::ring`.");
    let user = open("1120", &[], "", "1. Draw with `Projection::Hex`.");
    assert_eq!(of(&[grid, user], &[]), Vec::<String>::new());
    let grid = open("2121", &[], "", "1. Add `Hex`. Read `Projection` too.");
    let user = open("1120", &[], "", "1. Draw with `Projection::Hex`.");
    assert_eq!(
        of(&[grid, user], &[]),
        ["1120 uses `Hex`, which 2121 creates; no edge"]
    );
}

#[test]
fn two_tickets_creating_one_name_under_two_qualifiers_plan_two_things() {
    let accounts = open("2633", &[], "", "1. Add `accounts::add_session`.");
    let crash = open("3060", &[], "", "1. Add `crash::add_session`.");
    assert_eq!(of(&[accounts, crash], &[]), Vec::<String>::new());
    // A bare second creation is the first's only if its ticket names that
    // qualifier, either way round.
    let accounts = open("2633", &[], "", "1. Add `accounts::add_session`.");
    let bare = open("3060", &[], "", "1. Add `add_session`.");
    assert_eq!(of(&[accounts, bare], &[]), Vec::<String>::new());
    let accounts = open("2633", &[], "", "1. Add `accounts::add_session`.");
    let bare = open("3060", &[], "", "1. Add `add_session` to `accounts`.");
    assert_eq!(
        of(&[bare, accounts], &[]),
        ["2633 and 3060 both create `add_session`"]
    );
}

#[test]
fn a_use_sharing_no_crate_with_its_creator_and_naming_neither_is_another_thing() {
    let with = |id: &str, steps: &str, context: &str, paths: &[&str]| {
        let mut ticket = open(id, &[], "", steps);
        ticket.text.push_str(context);
        ticket.footprint = printed(paths);
        ticket.sees = sees(&ticket.footprint, &BTreeMap::new());
        ticket
    };
    let meter = || {
        with(
            "2330",
            "1. Add `widget::Meter`.",
            "",
            &["crates/ui/src/meter.rs"],
        )
    };
    let testimony =
        |context: &str, paths: &[&str]| with("2730", "1. Fill the `Meter`.", context, paths);
    assert_eq!(
        of(&[meter(), testimony("", &["crates/script/"])], &[]),
        Vec::<String>::new()
    );
    let doubt = ["2730 uses `Meter`, which 2330 creates; no edge"];
    // One crate shared, the creator's id named, or its qualifier named: a
    // doubt.
    let shared = testimony("", &["crates/script/", "crates/ui/src/lib.rs"]);
    assert_eq!(of(&[meter(), shared], &[]), doubt);
    let by_id = testimony("2330's meter.", &["crates/script/"]);
    assert_eq!(of(&[meter(), by_id], &[]), doubt);
    let by_qualifier = testimony("A `widget` of the kit.", &["crates/script/"]);
    assert_eq!(of(&[meter(), by_qualifier], &[]), doubt);
    // A footprint with no crate says nothing of where.
    let nowhere = testimony("", &["docs/guides/x.md"]);
    assert_eq!(of(&[meter(), nowhere], &[]), doubt);
}

#[test]
fn a_use_in_a_crate_that_depends_on_the_creator_s_can_be_the_created_thing() {
    // 2299's `crates/assets` shades from 2117's `Dir8` in `crates/core`.
    let mut grid = open("2117", &[], "", "1. Add `Dir8`.");
    grid.footprint = printed(&["crates/core/src/grid.rs"]);
    let mut shade = open("2299", &[], "", "1. Shade `from: Dir8`.");
    shade.footprint = printed(&["crates/assets/src/sprite.rs"]);
    let uses = BTreeMap::from([(
        "crates/assets".to_string(),
        BTreeSet::from(["crates/core".to_string()]),
    )]);
    shade.sees = sees(&shade.footprint, &uses);
    assert_eq!(
        shade.sees,
        BTreeSet::from(["crates/assets".to_string(), "crates/core".to_string()])
    );
    assert_eq!(
        of(&[grid, shade], &[]),
        ["2299 uses `Dir8`, which 2117 creates; no edge"]
    );
    // The other way, core can't name a name of assets.
    let mut sprite = open("2299", &[], "", "1. Add `Shade`.");
    sprite.footprint = printed(&["crates/assets/"]);
    let mut core = open("2117", &[], "", "1. Read `Shade`.");
    core.footprint = printed(&["crates/core/"]);
    core.sees = sees(&core.footprint, &uses);
    assert_eq!(of(&[sprite, core], &[]), Vec::<String>::new());
}

#[test]
fn the_workspace_s_crates_depend_on_the_core() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let uses = crate_uses(&root).unwrap();
    assert!(uses["crates/assets"].contains("crates/core"), "{uses:?}");
    assert!(!uses["crates/core"].contains("crates/assets"), "{uses:?}");
    assert!(uses.contains_key("examples/hello-grid"), "{uses:?}");
}

#[test]
fn crate_of_reads_the_crate_folder_of_a_path() {
    assert_eq!(crate_of("crates/audio/src/mix.rs"), Some("crates/audio"));
    assert_eq!(crate_of("crates/ui/"), Some("crates/ui"));
    assert_eq!(
        crate_of("examples/hello-grid/src/main.rs"),
        Some("examples/hello-grid")
    );
    assert_eq!(crate_of("crates/*/Cargo.toml"), None);
    assert_eq!(crate_of("docs/README.md"), None);
    assert_eq!(crate_of("crates"), None);
}

#[test]
fn an_edge_to_one_qualifier_s_creator_leaves_another_s_doubted() {
    let grid = open("2121", &[], "", "1. Add `GridKind::Hex`.");
    let projection = open("1120", &[], "", "1. Add `Projection::Hex`.");
    let user = open(
        "2737",
        &["2121"],
        "",
        "1. Match on `GridKind::Hex` and `Projection::Hex`.",
    );
    assert_eq!(
        of(&[grid, projection, user], &[]),
        ["2737 uses `Hex`, which 1120 creates; no edge"]
    );
}

#[test]
fn creating_one_qualifier_s_name_leaves_a_use_of_another_s_doubted() {
    let projection = open("1120", &[], "", "1. Add `Projection::Hex`.");
    let user = open(
        "2737",
        &[],
        "",
        "1. Add `GridKind::Hex`. Draw it with `Projection::Hex`.",
    );
    assert_eq!(
        of(&[projection, user], &[]),
        ["2737 uses `Hex`, which 1120 creates; no edge"]
    );
    // Its own creation of the one name it uses is no doubt.
    let projection = open("1120", &[], "", "1. Add `Projection::Hex`.");
    let user = open("2737", &[], "", "1. Add `Projection::Hex` too.");
    let found = of(&[projection, user], &[]);
    assert!(found.iter().all(|d| !d.contains("uses")), "{found:?}");
}

/// A crate's files deleted and not committed yet leave git's index as it was:
/// a manifest git lists but the working tree lacks is no crate.
#[test]
fn a_crate_deleted_from_the_working_tree_is_no_crate() {
    let root = std::env::temp_dir().join(format!("xtask-crate-uses-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    for name in ["kept", "gone"] {
        fs::create_dir_all(root.join("crates").join(name)).unwrap();
        let manifest = format!("[package]\nname = \"{name}\"\n\n[dependencies]\n");
        fs::write(root.join("crates").join(name).join("Cargo.toml"), manifest).unwrap();
    }
    let git = |args: &[&str]| crate::tickets::git(&root, args).unwrap();
    git(&["init", "-q"]);
    git(&["add", "."]);
    fs::remove_dir_all(root.join("crates/gone")).unwrap();
    let uses = crate_uses(&root);
    let _ = fs::remove_dir_all(&root);
    let uses = uses.unwrap();
    assert!(uses.contains_key("crates/kept"), "{uses:?}");
    assert!(!uses.contains_key("crates/gone"), "{uses:?}");
}
