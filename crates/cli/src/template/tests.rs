//! Templates: each check of the loader, `When`, the answers, each error
//! of the composer, the merged files, the placeholders, `apply`, and the
//! engine's own template's plans, golden.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use proptest::prelude::*;

use super::*;
use crate::catalog::{Catalog, Concerns, ModuleCrate, ModuleInfo};

/// A fixture template's manifest: three questions, a short name, and
/// parts that need, exclude and write over each other.
const MANIFEST_OK: &str = r#"Template(
    id: "fixture",
    name: "A fixture",
    version: "1.0.0",
    engine: ">=0.1, <0.2",
    license: "MIT OR Apache-2.0",
    format_version: 1,
    questions: [
        Question(
            id: "look",
            text: "Which looks?",
            pick: Many,
            answers: [Answer(id: "a", text: "A"), Answer(id: "b", text: "B")],
            default: ["a"],
        ),
        Question(
            id: "one",
            text: "Which one?",
            pick: One,
            answers: [Answer(id: "x", text: "X"), Answer(id: "y", text: "Y")],
        ),
        Question(
            id: "spare",
            text: "Anything else?",
            pick: Many,
            answers: [Answer(id: "unserved", text: "nothing serves it")],
        ),
        Question(
            id: "extra",
            text: "Extras?",
            pick: One,
            answers: [Answer(id: "none", text: "none, by design"), Answer(id: "more", text: "more")],
            default: ["none"],
        ),
    ],
    short_names: { "plain": {}, "both": { "look": ["a", "b"] } },
    parts: [
        Part(id: "base", when: Always, files: "base", targets: ["desktop"]),
        Part(id: "pa", when: Picked("look", "a"), files: "pa"),
        Part(id: "pb", when: Picked("look", "b"), files: "pb/", conflicts: ["pa"], targets: ["web", "desktop"]),
        Part(id: "px", when: All([Picked("one", "x"), Any([Picked("look", "a"), Picked("look", "b")])]), files: "px", requires: ["py"]),
        Part(id: "py", when: Picked("one", "y"), files: "py"),
    ],
)"#;

/// `files` as a template's files.
fn files(files: &[(&str, &str)]) -> Files {
    files
        .iter()
        .map(|(path, text)| ((*path).to_owned(), text.as_bytes().to_vec()))
        .collect()
}

/// The fixture's files, with `manifest` as its `template.ron`.
fn fixture_files(manifest: &str) -> Files {
    files(&[
        (MANIFEST, manifest),
        (
            "base/Cargo.toml.tmpl",
            "[workspace.dependencies]\nshuyi = { path = \"x\" }\n",
        ),
        ("base/shuyi.ron", "(\n    command: \"x\",\n)\n"),
        ("base/README.md", "# {{name}}\n"),
        ("pa/a.txt", "a of {{crate_name}}\n"),
        ("pb/b.txt", "b\n"),
        ("px/x.txt", "x\n"),
        ("py/y.txt", "y\n"),
    ])
}

/// The engine version the fixture is for.
fn engine() -> Version {
    Version::new(0, 1, 5)
}

/// The fixture template, its manifest `manifest`.
fn fixture(manifest: &str) -> Result<Template, LoadError> {
    Template::read("fixtures/t", fixture_files(manifest), &engine())
}

/// The fixture's manifest with `from` replaced by `to`, read.
fn broken(from: &str, to: &str) -> LoadError {
    assert!(MANIFEST_OK.contains(from), "{from}");
    fixture(&MANIFEST_OK.replacen(from, to, 1)).unwrap_err()
}

/// What fills the fixture's placeholders.
fn filled() -> Fill {
    Fill {
        name: "Moon Garden".to_owned(),
        crate_name: "moon-garden".to_owned(),
        id: "com.example.moon-garden".to_owned(),
        engine: BTreeMap::from([("shuyi".to_owned(), "{ path = 'e' }".to_owned())]),
        engine_ref: "main".to_owned(),
        engine_docs: "- the docs".to_owned(),
        private_url: None,
        made_on: None,
        storage: None,
    }
}

/// A catalog with one module, `shuyi-alpha`, and one planned,
/// `shuyi-gamma`.
fn catalog() -> Catalog {
    let concerns = Concerns::parse(
        r#"(concerns: [(id: "bodies", name: "Bodies", alternatives: true, answers: [
            (id: "soft", name: "soft bodies", by: "shuyi-gamma", status: planned, tickets: ["9"]),
        ])])"#,
    )
    .unwrap();
    Catalog {
        root: PathBuf::from("engine"),
        concerns,
        modules: vec![ModuleCrate {
            name: "shuyi-alpha".to_owned(),
            dir: PathBuf::from("engine/crates/alpha"),
            info: ModuleInfo::default(),
        }],
        skills: crate::skills::Pack::default(),
    }
}

/// `pairs` as answers.
fn answers(pairs: &[(&str, &[&str])]) -> Answers {
    Answers(
        pairs
            .iter()
            .map(|(q, a)| ((*q).to_owned(), a.iter().map(|s| (*s).to_owned()).collect()))
            .collect(),
    )
}

/// The fixture composed for `answers`.
fn composed(template: &Template, answers: &Answers) -> Result<Plan, ComposeError> {
    compose(template, answers, &catalog(), &filled())
}

/// The text of the file `path` of `plan`.
fn text_of(plan: &Plan, path: &str) -> String {
    let bytes = plan
        .files
        .get(Path::new(path))
        .unwrap_or_else(|| panic!("no {path} in {:?}", plan.paths()));
    String::from_utf8(bytes.clone()).unwrap()
}

#[test]
fn the_fixture_reads_with_its_files_and_origin() {
    let template = fixture(MANIFEST_OK).unwrap();
    assert_eq!(template.id, "fixture");
    assert_eq!(template.origin, "fixtures/t");
    assert!(!template.files.contains_key(MANIFEST));
    assert_eq!(template.files.len(), 7);
    assert_eq!(template.short_name("both").unwrap().0["look"], ["a", "b"]);
    assert!(template.short_name("nope").is_none());
}

#[test]
fn each_load_check_names_the_file_and_the_field() {
    let cases: [(LoadError, &str); 18] = [
        (
            fixture("(").unwrap_err(),
            "fixtures/t/template.ron: 1:1-1:2: Unexpected end of RON",
        ),
        (
            broken("license", "licence"),
            "fixtures/t/template.ron: 6:5-6:12: Unexpected field named `licence` in \
             `Template`, expected one of `id`, `name`, `version`, `engine`, `license`, \
             `format_version`, `questions`, `short_names`, or `parts` instead",
        ),
        (
            broken("format_version: 1", "format_version: 2"),
            "fixtures/t/template.ron: format_version: 2: this shuyi reads templates of format 1",
        ),
        (
            broken(">=0.1, <0.2", ">=0.2"),
            "fixtures/t/template.ron: engine: `>=0.2` doesn't match this engine, 0.1.5: the \
             template makes games for another engine",
        ),
        (
            broken("id: \"one\"", "id: \"look\""),
            "fixtures/t/template.ron: questions[look]: a second question with this id",
        ),
        (
            broken("Answer(id: \"b\"", "Answer(id: \"a\""),
            "fixtures/t/template.ron: questions[look].answers: `a` is in twice",
        ),
        (
            broken("default: [\"a\"]", "default: [\"c\"]"),
            "fixtures/t/template.ron: questions[look].default: `c` is no answer of `look`: its \
             answers are `a`, `b`",
        ),
        (
            broken(
                "Answer(id: \"y\", text: \"Y\")],",
                "Answer(id: \"y\", text: \"Y\")], default: [\"x\", \"y\"],",
            ),
            "fixtures/t/template.ron: questions[one].default: `one` takes one answer, not 2",
        ),
        (
            broken("\"plain\": {}", "\"plain\": { \"size\": [\"big\"] }"),
            "fixtures/t/template.ron: short_names[plain]: no question `size`: `shuyi new` asks \
             `perspective`, `bodies`, `online`, `world-drawing`, `kind`, `scripting`, `state`, \
             `targets`, \
             `look`, `one`, `spare`, `extra`",
        ),
        (
            broken("id: \"pa\"", "id: \"base\""),
            "fixtures/t/template.ron: parts[base]: a second part with this id",
        ),
        (
            broken("files: \"pa\"", "files: \"nowhere\""),
            "fixtures/t/template.ron: parts[pa].files: the folder `nowhere/` holds no file",
        ),
        (
            broken("files: \"pa\"", "files: \"../pa\""),
            "fixtures/t/template.ron: parts[pa].files: `../pa` is no folder inside the \
             template: give a path from its folder, with no `.` or `..`",
        ),
        (
            broken("requires: [\"py\"]", "requires: [\"pz\"]"),
            "fixtures/t/template.ron: parts[px].requires: no part `pz`",
        ),
        (
            broken("conflicts: [\"pa\"]", "conflicts: [\"pz\"]"),
            "fixtures/t/template.ron: parts[pb].conflicts: no part `pz`",
        ),
        (
            broken(
                "Picked(\"look\", \"a\"), files: \"pa\"",
                "Picked(\"size\", \"a\"), files: \"pa\"",
            ),
            "fixtures/t/template.ron: parts[pa].when: `Picked` names neither a question of the \
             template nor a concern of the engine's: `size`",
        ),
        (
            broken("Picked(\"one\", \"x\")", "Picked(\"one\", \"z\")"),
            "fixtures/t/template.ron: parts[px].when: `Picked` names no answer of `one`: `z`",
        ),
        (
            broken("files: \"py\"", "files: \"py\", stage: Some(\"Top Down\")"),
            "fixtures/t/template.ron: parts[py].stage: `Top Down`: a stage's id is lowercase \
             letters and digits in words joined by `-`, starting with a letter",
        ),
        (
            Template::read("fixtures/t", Files::new(), &engine()).unwrap_err(),
            "fixtures/t/template.ron: missing: every template has one",
        ),
    ];
    for (error, expected) in cases {
        assert_eq!(error.to_string(), expected);
    }
    let not_text = Template::read(
        "t",
        Files::from([(MANIFEST.to_owned(), vec![0xff])]),
        &engine(),
    )
    .unwrap_err();
    assert!(not_text.message.starts_with("not UTF-8 text"), "{not_text}");
}

#[test]
fn a_manifest_is_read_from_its_tmpl_under_the_name_the_game_gets() {
    let template = fixture(MANIFEST_OK).unwrap();
    assert!(template.files.contains_key("base/Cargo.toml"));
    assert!(!template.files.contains_key("base/Cargo.toml.tmpl"));

    // At the template's root, a plain `Cargo.toml` (as templates had
    // before ticket 2067), and a name that only ends like one.
    let mut more = fixture_files(MANIFEST_OK);
    more.insert(CARGO_TEMPLATE.to_owned(), b"root".to_vec());
    more.insert("pa/Cargo.toml".to_owned(), b"plain".to_vec());
    more.insert("pb/xCargo.toml.tmpl".to_owned(), b"other".to_vec());
    let template = Template::read("fixtures/t", more, &engine()).unwrap();
    assert_eq!(template.files["Cargo.toml"], b"root");
    assert_eq!(template.files["pa/Cargo.toml"], b"plain");
    assert_eq!(template.files["pb/xCargo.toml.tmpl"], b"other");
    assert!(!template.files.contains_key("pb/xCargo.toml"));

    let mut both = fixture_files(MANIFEST_OK);
    both.insert("base/Cargo.toml".to_owned(), Vec::new());
    let clash = Template::read("fixtures/t", both, &engine()).unwrap_err();
    assert_eq!(clash.file, "fixtures/t/base/Cargo.toml.tmpl");
    assert_eq!(
        clash.message,
        "a folder holds both a `Cargo.toml.tmpl` and a `Cargo.toml`: keep only the \
         `Cargo.toml.tmpl`"
    );
}

#[test]
fn the_built_in_templates_manifests_are_all_tmpl() {
    // Cargo reads every `Cargo.toml` of the engine's repository when a
    // game depends on it by git (ticket 2067).
    let plain: Vec<_> = embedded_files(BUILT_IN)
        .into_keys()
        .filter(|path| path == "Cargo.toml" || path.ends_with("/Cargo.toml"))
        .collect();
    assert!(plain.is_empty(), "{plain:?}");
    assert!(built_in().unwrap().files.contains_key("base/Cargo.toml"));
}

#[test]
fn a_template_loads_from_a_folder() {
    let dir = std::env::temp_dir().join(format!("shuyi-template-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let manifest = MANIFEST_OK.replace(">=0.1, <0.2", &format!("={ENGINE_VERSION}"));
    for (path, bytes) in fixture_files(&manifest) {
        let to = dir.join(&path);
        std::fs::create_dir_all(to.parent().unwrap()).unwrap();
        std::fs::write(to, bytes).unwrap();
    }
    let template = Template::load(&dir).unwrap();
    assert_eq!(template.files.len(), 7);
    assert!(template.files.contains_key("base/README.md"));
    let missing = Template::load(&dir.join("nowhere")).unwrap_err();
    assert!(missing.field.is_empty(), "{missing}");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_parts_folder_is_a_relative_path_inside_the_template() {
    assert_eq!(
        folder_of(Path::new("stages/grid/")).unwrap(),
        "stages/grid/"
    );
    assert_eq!(folder_of(Path::new("base")).unwrap(), "base/");
    for bad in ["/pa", "", "/", "a/../b", "./a", "a//b"] {
        assert!(folder_of(Path::new(bad)).is_err(), "{bad}");
    }
}

#[test]
fn a_stage_id_is_lowercase_words_joined_by_dashes() {
    for good in ["top-down-grid", "side-view", "a", "grid2"] {
        assert!(is_stage_id(good), "{good}");
    }
    for bad in ["1abc", "Top", "top--down", "top-", "-top", "top_down", ""] {
        assert!(!is_stage_id(bad), "{bad}");
    }
    // A name the generated `stages.rs` would break on: the flow's modules,
    // a keyword, a crate it names.
    for bad in [
        "flow",
        "door",
        "moves",
        "type",
        "match",
        "self",
        "shuyi",
        "shuyi-cli",
        "std",
    ] {
        assert!(check_stage_id(bad).is_err(), "{bad}");
    }
    for good in [
        "bundle",
        "errors",
        "own",
        "names",
        "type-two",
        "shuyi-world",
    ] {
        assert_eq!(check_stage_id(good), Ok(()), "{good}");
    }
}

#[test]
fn when_holds_and_says_why_in_words() {
    let picked = answers(&[("look", &["a"]), ("one", &["x"])]);
    let a = When::Picked("look".into(), "a".into());
    let b = When::Picked("look".into(), "b".into());
    let x = When::Picked("one".into(), "x".into());
    assert!(When::Always.holds(&picked));
    assert!(a.holds(&picked) && !b.holds(&picked));
    assert!(When::All(vec![a.clone(), x.clone()]).holds(&picked));
    assert!(!When::All(vec![a.clone(), b.clone()]).holds(&picked));
    assert!(When::Any(vec![b.clone(), x.clone()]).holds(&picked));
    assert!(When::All(vec![]).holds(&picked) && !When::Any(vec![]).holds(&picked));
    assert_eq!(When::Always.because(&picked), "always");
    assert_eq!(
        When::All(vec![a.clone(), When::Any(vec![b.clone(), x.clone()])]).because(&picked),
        "`look` is `a` and `one` is `x`"
    );
    assert_eq!(When::All(vec![]).because(&picked), "always");
    assert_eq!(
        When::Any(vec![a, b, x]).picks(),
        [("look", "a"), ("look", "b"), ("one", "x")]
    );
}

#[test]
fn answers_read_from_a_file_and_from_set_flags() {
    let file = Answers::parse("a.ron", "{ \"look\": [\"a\", \"b\"] }").unwrap();
    assert_eq!(file, answers(&[("look", &["a", "b"])]));
    let text = file.to_ron();
    // `answers.ron` is committed: its lines end in `\n` on every system
    // (ticket 3575).
    assert!(text.contains('\n') && !text.contains('\r'), "{text:?}");
    assert_eq!(Answers::parse("a.ron", &text).unwrap(), file);
    assert!(
        Answers::parse("a.ron", "[1]")
            .unwrap_err()
            .starts_with("a.ron: ")
    );
    assert_eq!(
        Answers::parse_set("look = a, b,").unwrap(),
        ("look".to_owned(), vec!["a".to_owned(), "b".to_owned()])
    );
    assert_eq!(
        Answers::parse_set("look=").unwrap(),
        ("look".to_owned(), vec![])
    );
    assert!(Answers::parse_set("look").is_err());
    assert!(Answers::parse_set("=a").is_err());
    let set = answers(&[("one", &["y"]), ("look", &["b"])]);
    assert_eq!(
        file.and(&set),
        answers(&[("look", &["b"]), ("one", &["y"])])
    );
}

#[test]
fn the_parts_whose_when_holds_are_written_with_their_placeholders_filled() {
    let template = fixture(MANIFEST_OK).unwrap();
    let plan = composed(&template, &Answers::default()).unwrap();
    assert_eq!(plan.parts, ["base", "pa"]);
    assert_eq!(
        plan.paths(),
        ["Cargo.toml", "README.md", "a.txt", "shuyi.ron"]
    );
    assert_eq!(text_of(&plan, "README.md"), "# Moon Garden\n");
    assert_eq!(text_of(&plan, "a.txt"), "a of moon-garden\n");
    assert_eq!(plan.answers.0["look"], ["a"]);
    assert_eq!(plan.targets, ["desktop"]);
    assert!(plan.stages.is_empty() && plan.modules.is_empty());
    assert_eq!(
        plan.limits,
        Vec::<String>::new(),
        "the defaults are all served"
    );
    let unserved = composed(&template, &answers(&[("spare", &["unserved"])])).unwrap();
    assert_eq!(
        unserved.limits,
        ["no part of the template for `spare` = `unserved`: nothing added"]
    );
    // A default that adds nothing does so by design, also when it is asked
    // for; another answer no part serves is still a limit.
    let by_design = composed(&template, &answers(&[("extra", &["none"])])).unwrap();
    assert_eq!(by_design.limits, Vec::<String>::new());
    let more = composed(&template, &answers(&[("extra", &["more"])])).unwrap();
    assert_eq!(
        more.limits,
        ["no part of the template for `extra` = `more`: nothing added"]
    );
}

#[test]
fn an_answer_the_template_doesnt_take_is_refused() {
    let template = fixture(MANIFEST_OK).unwrap();
    let cases = [
        (
            answers(&[("size", &["big"])]),
            "no question `size`: `shuyi new` asks `targets`, `look`, `one`, `spare`, `extra`",
        ),
        (
            answers(&[("look", &["c"])]),
            "`c` is no answer of `look`: its answers are `a`, `b`",
        ),
        (
            answers(&[("one", &["x", "y"])]),
            "`one` takes one answer, not 2",
        ),
    ];
    for (picked, expected) in cases {
        let error = composed(&template, &picked).unwrap_err();
        assert_eq!(error.to_string(), expected);
        assert!(matches!(error, ComposeError::Answer { .. }));
    }
}

#[test]
fn a_part_that_needs_another_names_the_answer_that_picked_it() {
    let template = fixture(MANIFEST_OK).unwrap();
    let error = composed(&template, &answers(&[("one", &["x"])])).unwrap_err();
    assert_eq!(
        error.to_string(),
        "part `px` (picked because `one` is `x` and `look` is `a`) needs part `py`, which no \
         answer picks"
    );
}

#[test]
fn two_parts_that_conflict_say_which_answers_led_to_each() {
    let template = fixture(MANIFEST_OK).unwrap();
    let both = template.short_name("both").unwrap().clone();
    let error = composed(&template, &both).unwrap_err();
    assert_eq!(
        error,
        ComposeError::Conflict {
            parts: ["pb".to_owned(), "pa".to_owned()],
            because: "`pb` is picked because `look` is `b`, and `pa` because `look` is `a`"
                .to_owned(),
        }
    );
    assert_eq!(
        error.to_string(),
        "parts `pb` and `pa` can't be in one game: `pb` is picked because `look` is `b`, and \
         `pa` because `look` is `a`"
    );
}

/// The fixture with `extra` files beside its own.
fn with_files(extra: &[(&str, &str)]) -> Template {
    let mut all = fixture_files(MANIFEST_OK);
    all.extend(files(extra));
    Template::read("fixtures/t", all, &engine()).unwrap()
}

#[test]
fn two_parts_writing_one_unmerged_file_fail_naming_both() {
    let template = with_files(&[("base/notes.txt", "one\n"), ("pa/notes.txt", "two\n")]);
    let error = composed(&template, &Answers::default()).unwrap_err();
    assert_eq!(
        error,
        ComposeError::SameFile {
            path: "notes.txt".to_owned(),
            parts: vec!["base".to_owned(), "pa".to_owned()],
        }
    );
    assert_eq!(
        error.to_string(),
        "notes.txt is written by the parts `base` and `pa`, and only a Cargo.toml, a .ron \
         file, a .gitignore or a Markdown file is merged"
    );
}

#[test]
fn ignore_files_gain_the_lines_they_lack_with_their_comments() {
    let template = with_files(&[
        ("base/.gitignore", "/target\n# Built.\n/dist"),
        (
            "pa/.gitignore",
            "# Built.\n/dist\n\n# The private files' checkout.\n/private/\n/target\n",
        ),
        ("base/crates/x/.gitignore", "/a\n"),
    ]);
    let plan = composed(&template, &Answers::default()).unwrap();
    assert_eq!(
        text_of(&plan, ".gitignore"),
        "/target\n# Built.\n/dist\n\n# The private files' checkout.\n/private/\n"
    );
    assert_eq!(text_of(&plan, "crates/x/.gitignore"), "/a\n");
    // The same lines again add nothing.
    let same = with_files(&[
        ("base/.gitignore", "/target\n"),
        ("pa/.gitignore", "/target\n"),
    ]);
    let plan = composed(&same, &Answers::default()).unwrap();
    assert_eq!(text_of(&plan, ".gitignore"), "/target\n");
}

#[test]
fn markdown_files_gain_each_next_parts_text_after_a_blank_line() {
    let template = with_files(&[
        ("base/AGENTS.md", "# Rules\n\nOne.\n\n"),
        ("pa/AGENTS.md", "\n## Private files\n\nTwo.\n"),
        ("pa/docs/NOTES.MD", "Its own.\n"),
    ]);
    let plan = composed(&template, &Answers::default()).unwrap();
    assert_eq!(
        text_of(&plan, "AGENTS.md"),
        "# Rules\n\nOne.\n\n## Private files\n\nTwo.\n"
    );
    assert_eq!(text_of(&plan, "docs/NOTES.MD"), "Its own.\n");
}

#[test]
fn cargo_tomls_merge_key_by_key_with_their_comments() {
    let template = with_files(&[(
        "pa/Cargo.toml",
        "[workspace.dependencies]\n# The rules' own.\nserde = \"1\"\nshuyi = { path = \"x\" }\n\n\
         [workspace]\nmembers = [\"crates/*\"]\n",
    )]);
    let plan = composed(&template, &Answers::default()).unwrap();
    assert_eq!(
        text_of(&plan, "Cargo.toml"),
        "[workspace]\nmembers = [\"crates/*\"]\n[workspace.dependencies]\nshuyi = { path = \"x\" \
         }\n# The rules' own.\nserde = \"1\"\n"
    );
    let clash = with_files(&[(
        "pa/Cargo.toml",
        "[workspace.dependencies]\nshuyi = { path = \"y\" }\n",
    )]);
    let error = composed(&clash, &Answers::default()).unwrap_err();
    assert_eq!(
        error.to_string(),
        "Cargo.toml, written by the parts `base` and `pa`, doesn't merge at \
         `workspace.dependencies.shuyi.path`: `\"x\"` in one, `\"y\"` in another"
    );
    let lists =
        compose::merge_toml("a = [1, 2]\n[t]\nk = 1\n", "a = [2, 3]\n[t]\nj = 2\n").unwrap();
    assert_eq!(lists, "a = [1, 2, 3]\n[t]\nk = 1\nj = 2\n");
    assert!(compose::merge_toml("a = 1\n", "a = \"1\"\n").is_err());
    // A table never merges into a value, nor a value into a table.
    assert!(compose::merge_toml("a = 1\n", "[a]\nb = 2\n").is_err());
    assert!(compose::merge_toml("[a]\nb = 2\n", "a = 1\n").is_err());
    // An inline table merges into a table key by key.
    let inline = compose::merge_toml("[a]\nb = 2\n", "a = { c = 3 }\n").unwrap();
    let read: toml_edit::DocumentMut = inline.parse().unwrap();
    assert_eq!(read["a"]["b"].as_integer(), Some(2), "{inline}");
    assert_eq!(read["a"]["c"].as_integer(), Some(3), "{inline}");
    // Arrays of tables gain the tables they lack, once.
    let bins = compose::merge_toml(
        "[[bin]]\nname = \"a\"\n",
        "[[bin]]\nname = \"a\"\n\n[[bin]]\nname = \"b\"\n",
    )
    .unwrap();
    assert_eq!(bins, "[[bin]]\nname = \"a\"\n\n[[bin]]\nname = \"b\"\n");
    assert!(compose::merge_toml("a = [\n", "").is_err());
}

#[test]
fn ron_files_merge_and_a_clash_names_the_field() {
    let template = with_files(&[("pa/shuyi.ron", "(\n    rules: \"r\",\n)\n")]);
    let plan = composed(&template, &Answers::default()).unwrap();
    let merged = text_of(&plan, "shuyi.ron");
    assert!(
        merged
            .starts_with("(\n    command: \"x\",\n    rules: \"r\",\n    // How `shuyi new` made"),
        "{merged}"
    );
    // The composer keeps how it made the game, every answer among it.
    assert!(
        merged.contains(
            "    created_with: (\n        template: \"fixture\",\n        version: \"1.0.0\",\n        \
             answers: {\n            \"extra\": [\"none\"],\n"
        ),
        "{merged}"
    );
    assert!(merged.ends_with("        },\n    ),\n)\n"), "{merged}");
    let clash = with_files(&[("pa/shuyi.ron", "(command: \"y\")")]);
    let error = composed(&clash, &Answers::default()).unwrap_err();
    assert_eq!(
        error.to_string(),
        "shuyi.ron, written by the parts `base` and `pa`, doesn't merge at `command`: `\"x\"` \
         in one, `\"y\"` in another"
    );
    let not_text = with_files(&[("pa/shuyi.ron", "(\n")]);
    assert!(matches!(
        composed(&not_text, &Answers::default()),
        Err(ComposeError::Merge { .. })
    ));
}

#[test]
fn placeholders_fill_in_text_and_names_and_actions_expressions_pass() {
    let picked = answers(&[("look", &["a", "b"]), ("one", &[])]);
    let with = filled();
    let text = "{{name}} / {{crate_name}} / shuyi = \"{{engine.shuyi}}\" / {{answer.look}} / \
                {{answer.one}} / ${{ matrix.target }} / ${{github.sha}} / @{{engine_ref}} / \
                {{engine.docs}}";
    assert_eq!(
        fill("f", text, &with, &picked).unwrap(),
        "Moon Garden / moon-garden / shuyi = { path = 'e' } / a,b /  / ${{ matrix.target }} / \
         ${{github.sha}} / @main / - the docs"
    );
    // Only a game with a private repository fills its URL.
    let url = "url = \"{{private_url}}\"";
    let error = fill("shuyi.ron", url, &with, &picked).unwrap_err();
    assert_eq!(
        error.to_string(),
        "the template's shuyi.ron:1 has an unknown placeholder {{private_url}}"
    );
    let private = Fill {
        private_url: Some("https://github.com/o/g-assets.git".to_owned()),
        ..filled()
    };
    assert_eq!(
        fill("shuyi.ron", url, &private, &picked).unwrap(),
        "url = \"https://github.com/o/g-assets.git\""
    );
    let unknown = fill("a.rs", "one\ntwo {{nope}} three", &with, &picked).unwrap_err();
    assert_eq!(
        unknown.to_string(),
        "the template's a.rs:2 has an unknown placeholder {{nope}}"
    );
    for bad in [
        "{{crate}}",
        "{{answer.size}}",
        "{{engine.shuyi}}",
        "\"{{engine.core}}\"",
        "{{",
    ] {
        let error = fill("f", bad, &with, &picked).unwrap_err();
        assert!(
            matches!(error, ComposeError::Placeholder { line: 1, .. }),
            "{bad}: {error}"
        );
    }
    let template = with_files(&[("pa/{{crate_name}}.txt", "")]);
    let plan = composed(&template, &Answers::default()).unwrap();
    assert!(plan.files.contains_key(Path::new("moon-garden.txt")));
    let template = with_files(&[("pa/{{what}}.txt", "")]);
    let error = composed(&template, &Answers::default()).unwrap_err();
    assert_eq!(
        error.to_string(),
        "the template's pa/{{what}}.txt:1 has an unknown placeholder {{what}}"
    );
}

#[test]
fn a_parts_modules_are_turned_on_through_adds_code() {
    let manifest = MANIFEST_OK.replace(
        "files: \"pa\"",
        "files: \"pa\", modules: [\"alpha\", \"shuyi-alpha\"]",
    );
    let template = fixture(&manifest).unwrap();
    let plan = composed(&template, &Answers::default()).unwrap();
    assert_eq!(plan.modules, ["shuyi-alpha"]);
    assert_eq!(
        text_of(&plan, "Cargo.toml"),
        "[workspace.dependencies]\nshuyi = { path = \"x\", features = [\"alpha\"] }\n"
    );
    let planned = fixture(&manifest.replace("\"shuyi-alpha\"", "\"gamma\"")).unwrap();
    let error = composed(&planned, &Answers::default()).unwrap_err();
    assert_eq!(
        error.to_string(),
        "part `pa` turns on `gamma`: shuyi-gamma is in the catalog but not built yet: soft \
         bodies is planned (9)"
    );
    let mut no_manifest = fixture(&manifest).unwrap();
    no_manifest.files.remove("base/Cargo.toml");
    let error = composed(&no_manifest, &Answers::default()).unwrap_err();
    assert!(
        error
            .to_string()
            .ends_with("the game has no Cargo.toml to turn it on in"),
        "{error}"
    );
}

#[test]
fn every_game_gets_the_packs_skills_but_the_modules() {
    use crate::skills::{Pack, Skill};
    let skill = |name: &str| Skill {
        name: name.to_owned(),
        files: BTreeMap::from([
            ("SKILL.md".to_owned(), format!("{name}\n").into_bytes()),
            ("references/more.md".to_owned(), b"more\n".to_vec()),
        ]),
    };
    let mut catalog = catalog();
    // `shuyi-alpha` is built and `shuyi-gamma` planned: both are modules.
    catalog.skills = Pack {
        skills: ["shuyi-alpha", "shuyi-gamma", "shuyi-gates", "shuyi-own"]
            .map(skill)
            .to_vec(),
        not_skills: Vec::new(),
    };
    let template = with_files(&[("base/.claude/skills/shuyi-own/SKILL.md", "the game's own\n")]);
    let plan = compose(&template, &Answers::default(), &catalog, &filled()).unwrap();
    assert_eq!(plan.skills, ["shuyi-gates"]);
    assert_eq!(
        text_of(&plan, ".claude/skills/shuyi-gates/references/more.md"),
        "more\n"
    );
    assert_eq!(
        text_of(&plan, ".claude/skills/shuyi-own/SKILL.md"),
        "the game's own\n"
    );
    for module in ["shuyi-alpha", "shuyi-gamma"] {
        assert!(
            !plan
                .paths()
                .iter()
                .any(|p| p.starts_with(&format!(".claude/skills/{module}/"))),
            "{module}: {:?}",
            plan.paths()
        );
    }
}

#[test]
fn the_engine_templates_games_get_the_embedded_pack() {
    let catalog = Catalog::embedded().unwrap();
    for name in ["blank", "grid"] {
        let plan = built_in_plan(name);
        let expected: Vec<&str> = catalog
            .skills
            .skills
            .iter()
            .map(|s| s.name.as_str())
            .filter(|s| !catalog.is_module(s))
            .collect();
        assert_eq!(plan.skills, expected, "{name}");
        for skill in &catalog.skills.skills {
            for (path, bytes) in &skill.files {
                let at = PathBuf::from(format!(".claude/skills/{}/{path}", skill.name));
                let copied = plan.files.get(&at);
                assert_eq!(
                    copied,
                    (!catalog.is_module(&skill.name)).then_some(bytes),
                    "{name}: {}",
                    at.display()
                );
            }
        }
    }
}

/// The fixture with a stage on `pa` (and on `pb` if `two`), and `extra`
/// files.
fn staged(two: bool, extra: &[(&str, &str)]) -> Template {
    let mut manifest =
        MANIFEST_OK.replace("files: \"pa\"", "files: \"pa\", stage: Some(\"side-view\")");
    if two {
        manifest = manifest
            .replace(
                "files: \"pb/\"",
                "files: \"pb/\", stage: Some(\"top-down\")",
            )
            .replace("conflicts: [\"pa\"]", "conflicts: []");
    }
    let mut all = fixture_files(&manifest);
    all.extend(files(extra));
    Template::read("fixtures/t", all, &engine()).unwrap()
}

#[test]
fn a_stage_joins_the_generated_list_of_stages() {
    let module = ("pa/crates/game/src/stages/side_view.rs", "//! A stage.\n");
    let template = staged(false, &[module]);
    let plan = composed(&template, &Answers::default()).unwrap();
    assert_eq!(plan.stages, ["side-view"]);
    assert!(plan.moves.is_empty(), "{:?}", plan.moves);
    let list = text_of(&plan, GENERATED_STAGES);
    assert_eq!(list, stages_rs(&["side-view".to_owned()], &[]));
    for line in [
        "pub mod side_view;\n",
        "&[\"side-view\"]",
        "pub side_view: side_view::Own,",
        "side_view: side_view::own(bundle)?,",
        "    Some(side_view::first(ctx))
",
        "Some(side_view::crash_record)",
        "pub use shuyi::prelude::UiAction as Action;",
        "pub fn tools() -> side_view::Tools {",
    ] {
        assert!(list.contains(line), "{line}: {list}");
    }
    // No flow: nothing to move between.
    for absent in ["pub mod flow;", "fn first(", "fn door(", "fn leaves("] {
        assert!(!list.contains(absent), "{absent}: {list}");
    }
    assert!(!plan.files.contains_key(Path::new(GENERATED_MOVES_TEST)));
    // With the stage's part left out, the list is empty and still written.
    let none = composed(&template, &answers(&[("look", &[])])).unwrap();
    assert!(none.stages.is_empty(), "{:?}", none.stages);
    let list = text_of(&none, GENERATED_STAGES);
    assert_eq!(list, stages_rs(&[], &[]));
    for line in [
        "pub type Own = ();",
        "    None\n",
        "shuyi_cli::BasicTools::new(crate::game())",
    ] {
        assert!(list.contains(line), "{line}: {list}");
    }
    // A template with no stage at all has no list.
    let stageless = fixture(MANIFEST_OK).unwrap();
    let plan = composed(&stageless, &Answers::default()).unwrap();
    assert!(!plan.files.contains_key(Path::new(GENERATED_STAGES)));
}

#[test]
fn the_pair_walk_goes_from_each_stage_to_the_next_and_back_to_the_first() {
    let walk = |stages: &[&str]| -> Vec<String> {
        let stages: Vec<String> = stages.iter().map(|s| (*s).to_owned()).collect();
        crossings(&stages)
            .iter()
            .map(|c| {
                assert_eq!(c.by, None);
                format!("{}>{}", c.from, c.to)
            })
            .collect()
    };
    assert_eq!(walk(&[]), Vec::<String>::new());
    assert_eq!(walk(&["a"]), Vec::<String>::new());
    assert_eq!(walk(&["a", "b"]), ["a>b", "b>a"]);
    assert_eq!(walk(&["a", "b", "c"]), ["a>b", "b>c", "c>a"]);
    assert_eq!(walk(&["c", "a"]), ["c>a", "a>c"]);
}

/// The files of two stages, a flow, a door and a move from `side-view` to
/// `top-down`.
const TWO_STAGES: [(&str, &str); 7] = [
    (
        "flow/crates/game/src/stages/flow.rs",
        "//! The flow.
",
    ),
    ("pa/crates/game/src/stages/side_view.rs", "//! A.\n"),
    ("pb/crates/game/src/stages/top_down.rs", "//! B.\n"),
    ("door/crates/game/src/stages/door.rs", "//! The door.\n"),
    (
        "door/crates/game/files/keymap.ron",
        "(pad: { \"Travel\": [\"North\"] })\n",
    ),
    (
        "mv/crates/game/src/stages/moves/side_view_to_top_down.rs",
        "//! M.\n",
    ),
    (
        "mv/crates/game/tests/moves/side-view-to-top-down.rs",
        "//! M.\n",
    ),
];

/// [`staged`] with both stages, `base`'s flow, its door if `door`, and the move
/// from `side-view` to `top-down` declared by `pa` (and by `pb` too if
/// `twice`).
fn two_stages(door: bool, twice: bool) -> Template {
    let mut manifest = MANIFEST_OK
        .replace(
            "files: \"pa\"",
            "files: \"pa\", stage: Some(\"side-view\"), moves: [Move(from: \"side-view\", to: \
             \"top-down\", files: \"mv\")]",
        )
        .replace(
            "files: \"pb/\"",
            "files: \"pb/\", stage: Some(\"top-down\")",
        )
        .replace("conflicts: [\"pa\"]", "conflicts: []");
    let base = if door {
        "files: \"base\", flow: Some(\"flow\"), door: Some(\"door\")"
    } else {
        "files: \"base\", flow: Some(\"flow\")"
    };
    manifest = manifest.replace("files: \"base\"", base);
    if twice {
        manifest = manifest.replace(
            "stage: Some(\"top-down\")",
            "stage: Some(\"top-down\"), moves: [Move(from: \"side-view\", to: \"top-down\", \
             files: \"mv\")]",
        );
    }
    let mut all = fixture_files(&manifest);
    all.extend(files(&TWO_STAGES));
    Template::read("fixtures/t", all, &engine()).unwrap()
}

#[test]
fn two_stages_make_a_flow_with_the_declared_move_and_a_door_back() {
    let both = answers(&[("look", &["b", "a"])]);
    let plan = composed(&two_stages(true, false), &both).unwrap();
    // In the order picked: `b`'s stage first.
    assert_eq!(plan.stages, ["top-down", "side-view"]);
    let walked: Vec<(&str, &str, Option<&str>)> = plan
        .moves
        .iter()
        .map(|m| (m.from.as_str(), m.to.as_str(), m.by.as_deref()))
        .collect();
    assert_eq!(
        walked,
        [
            ("top-down", "side-view", None),
            ("side-view", "top-down", Some("pa")),
        ]
    );
    let list = text_of(&plan, GENERATED_STAGES);
    assert_eq!(list, stages_rs(&plan.stages, &plan.moves));
    for line in [
        "pub mod door;",
        "pub mod flow;",
        "let flow = flow::Flow::start(ctx)?;",
        "0 => Some(top_down::first(ctx)),",
        "    pub mod side_view_to_top_down;",
        "pub use door::Action;",
        "matches!(stage, 0).then_some(Action::Travel)",
        "1 => moves::side_view_to_top_down::leaves(screen, ctx),",
        "    if let Some(record) = top_down::crash_record(game) {",
        "pub fn tools() -> top_down::Tools {",
    ] {
        assert!(list.contains(line), "{line}: {list}");
    }
    let test = text_of(&plan, GENERATED_MOVES_TEST);
    assert_eq!(test, moves_rs(&plan.stages, &plan.moves));
    assert!(
        test.contains("#[path = \"moves/side-view-to-top-down.rs\"]"),
        "{test}"
    );
    assert!(test.contains("h.act(Action::Travel);"), "{test}");
    let readme = text_of(&plan, "README.md");
    assert!(
        readme.starts_with("# Moon Garden\n\n## Stages and moves"),
        "{readme}"
    );
    assert!(readme.contains("`top-down`, `side-view`"), "{readme}");
    assert!(readme.contains("This move has no guide yet"), "{readme}");
    for path in [
        "crates/game/src/stages/flow.rs",
        "crates/game/src/stages/door.rs",
        "crates/game/src/stages/moves/side_view_to_top_down.rs",
        "crates/game/tests/moves/side-view-to-top-down.rs",
        "crates/game/files/keymap.ron",
    ] {
        assert!(plan.files.contains_key(Path::new(path)), "{path}");
    }
    // Both moves declared: no door, though the base has one.
    let mut template = two_stages(true, false);
    template.parts[2]
        .moves
        .push(Move::new("top-down", "side-view", "mv"));
    let error = composed(&template, &both).unwrap_err();
    assert_eq!(
        error.to_string(),
        "the stages of `pb`: the part's move from `top-down` to `side-view` writes no \
         crates/game/src/stages/moves/top_down_to_side_view.rs"
    );
}

#[test]
fn a_stage_the_flow_cant_take_fails() {
    let error = composed(&staged(false, &[]), &Answers::default()).unwrap_err();
    assert_eq!(
        error.to_string(),
        "the stages of `pa`: the part adds the stage `side-view` but writes no \
         crates/game/src/stages/side_view.rs"
    );
    let both = answers(&[("look", &["a", "b"])]);
    let error = composed(&two_stages(false, false), &both).unwrap_err();
    assert_eq!(
        error.to_string(),
        "the stages of `pa` and `pb`: no part declares the move from `top-down` to \
         `side-view`, and no part picked has a door for it"
    );
    let mut flowless = two_stages(true, false);
    flowless.parts[0].flow = None;
    let error = composed(&flowless, &both).unwrap_err();
    assert_eq!(
        error.to_string(),
        "the stages of `pa` and `pb`: the game has more than one stage, and no part picked has \
         a flow to move between them"
    );
    let module = (
        "pa/crates/game/src/stages/side_view.rs",
        "//! A stage.
",
    );
    let writes_list = staged(false, &[module, ("base/crates/game/src/stages.rs", "")]);
    let error = composed(&writes_list, &Answers::default()).unwrap_err();
    assert_eq!(
        error.to_string(),
        "the stages of `base`: crates/game/src/stages.rs is written by shuyi new from the \
         parts' stages, not by a part"
    );
    let mut same = two_stages(true, false);
    same.parts[2].stage = Some("side-view".to_owned());
    let error = composed(&same, &both).unwrap_err();
    assert_eq!(
        error.to_string(),
        "the stages of `pa` and `pb`: both add the stage `side-view`: a game has each once"
    );
}

#[test]
fn each_check_of_a_part_s_file_asks_whether_that_part_wrote_it() {
    let both = answers(&[("look", &["a", "b"])]);
    // The move's module written by another part, not by the move's folder.
    let mut files = fixture_files(
        &MANIFEST_OK
            .replace(
                "files: \"pa\"",
                "files: \"pa\", stage: Some(\"side-view\"), moves: [Move(from: \"side-view\", \
                 to: \"top-down\", files: \"mv\")]",
            )
            .replace(
                "files: \"pb/\"",
                "files: \"pb/\", stage: Some(\"top-down\")",
            )
            .replace("conflicts: [\"pa\"]", "conflicts: []")
            .replace(
                "files: \"base\"",
                "files: \"base\", flow: Some(\"flow\"), door: Some(\"door\")",
            ),
    );
    files.extend(self::files(&TWO_STAGES));
    files.remove("mv/crates/game/src/stages/moves/side_view_to_top_down.rs");
    files.insert(
        "pb/crates/game/src/stages/moves/side_view_to_top_down.rs".to_owned(),
        b"//! Not the move's.\n".to_vec(),
    );
    let template = Template::read("fixtures/t", files, &engine()).unwrap();
    let error = composed(&template, &both).unwrap_err();
    assert_eq!(
        error.to_string(),
        "the stages of `pa`: the part's move from `side-view` to `top-down` writes no \
         crates/game/src/stages/moves/side_view_to_top_down.rs"
    );
    // The flow's module written by another part, the flow's folder holding
    // only text.
    let mut template = two_stages(true, false);
    let module = template
        .files
        .remove("flow/crates/game/src/stages/flow.rs")
        .unwrap();
    template
        .files
        .insert("pa/crates/game/src/stages/flow.rs".to_owned(), module);
    template
        .files
        .insert("flow/crates/game/files/en.ron".to_owned(), b"{}\n".to_vec());
    let error = composed(&template, &both).unwrap_err();
    assert_eq!(
        error.to_string(),
        "the stages of `base`: the part's flow writes no crates/game/src/stages/flow.rs"
    );
}

#[test]
fn one_folder_for_both_moves_of_a_part_is_written_once() {
    let both = answers(&[("look", &["a", "b"])]);
    let mut template = two_stages(false, false);
    template.parts[1]
        .moves
        .push(Move::new("top-down", "side-view", "mv"));
    for (path, text) in [
        (
            "mv/crates/game/src/stages/moves/top_down_to_side_view.rs",
            "//! M.\n",
        ),
        (
            "mv/crates/game/tests/moves/top-down-to-side-view.rs",
            "//! M.\n",
        ),
    ] {
        template
            .files
            .insert(path.to_owned(), text.as_bytes().to_vec());
    }
    let plan = composed(&template, &both).unwrap();
    let by: Vec<Option<&str>> = plan.moves.iter().map(|m| m.by.as_deref()).collect();
    assert_eq!(by, [Some("pa"), Some("pa")]);
    // No door: every move is declared.
    assert!(
        !plan
            .files
            .contains_key(Path::new("crates/game/src/stages/door.rs"))
    );
}

#[test]
fn a_generated_file_no_folder_may_write_and_the_moves_test_only_where_generated() {
    let both = answers(&[("look", &["a", "b"])]);
    // The door's folder writing the list of stages.
    let mut template = two_stages(true, false);
    template.files.insert(
        "door/crates/game/src/stages.rs".to_owned(),
        b"//! No.\n".to_vec(),
    );
    let error = composed(&template, &both).unwrap_err();
    assert_eq!(
        error.to_string(),
        "the stages of `base`: crates/game/src/stages.rs is written by shuyi new from the \
         parts' stages, not by a part"
    );
    // A one-stage game writes no moves test: a part may have one of its own.
    let module = ("pa/crates/game/src/stages/side_view.rs", "//! A stage.\n");
    let own_test = ("pa/crates/game/tests/moves.rs", "//! The part's own.\n");
    let plan = composed(&staged(false, &[module, own_test]), &Answers::default()).unwrap();
    assert_eq!(
        text_of(&plan, GENERATED_MOVES_TEST),
        "//! The part's own.\n"
    );
}

#[test]
fn a_stage_seen_twice_fails_wherever_it_is_in_the_order() {
    let mut template = two_stages(true, false);
    let mut third = template.parts[2].clone();
    third.id = "pc".to_owned();
    third.when = When::Picked("look".to_owned(), "b".to_owned());
    third.stage = Some("side-view".to_owned());
    template.parts.push(third);
    // `pa` (side-view) first, then `pb` (top-down), then `pc` (side-view).
    let error = composed(&template, &answers(&[("look", &["a", "b"])])).unwrap_err();
    assert_eq!(
        error.to_string(),
        "the stages of `pa` and `pc`: both add the stage `side-view`: a game has each once"
    );
}

#[test]
fn a_stage_named_like_the_readers_locals_reads_its_part() {
    let stages = ["bundle".to_owned(), "errors".to_owned()];
    let list = stages_rs(&stages, &crossings(&stages));
    for line in [
        "let own_0 = bundle::own(bundle).map_err(|e| errors.extend(e));",
        "let own_1 = errors::own(bundle).map_err(|e| errors.extend(e));",
        "if let Ok(own_0) = own_0",
        "bundle: own_0,",
    ] {
        assert!(list.contains(line), "{line}: {list}");
    }
}

/// `text` as rustfmt lays it out, as a game's `cargo fmt` does (its
/// `rustfmt.toml`: a width of 100, edition 2024).
fn rustfmt(text: &str) -> String {
    use std::io::Write as _;
    use std::process::{Command, Stdio};
    let mut child = Command::new("rustfmt")
        .args(["--edition", "2024", "--config", "max_width=100"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap_or_else(|e| panic!("rustfmt: {e}"));
    child
        .stdin
        .take()
        .unwrap()
        .write_all(text.as_bytes())
        .unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success(), "rustfmt failed on:\n{text}");
    String::from_utf8(out.stdout).unwrap()
}

#[test]
fn the_generated_rust_is_as_rustfmt_lays_it_out() {
    let lists: [&[&str]; 6] = [
        &[],
        &["a"],
        &["a", "b"],
        &["bundle", "errors"],
        &["top-down-grid", "side-view", "isometric"],
        &["first-person-grid", "a", "hex-grid", "b"],
    ];
    for list in lists {
        let stages: Vec<String> = list.iter().map(|s| (*s).to_owned()).collect();
        let mut moves = crossings(&stages);
        // Doors only, then the first move declared too.
        for declared in [false, true] {
            if declared && let Some(first) = moves.first_mut() {
                first.by = Some("part".to_owned());
            }
            let text = stages_rs(&stages, &moves);
            assert_eq!(rustfmt(&text), text, "{list:?}");
            if !moves.is_empty() {
                let moves_test = moves_rs(&stages, &moves);
                assert_eq!(rustfmt(&moves_test), moves_test, "{list:?}");
            }
        }
    }
}

#[test]
fn two_declared_moves_that_take_one_module_fail_naming_both() {
    // Stages `a-to-b`, `c`, `a` and `b-to-c`: the moves `a-to-b` to `c` and
    // `a` to `b-to-c` are both `a_to_b_to_c`.
    let manifest = r#"Template(
    id: "t", name: "T", version: "1.0.0", engine: ">=0.1, <0.2",
    license: "MIT OR Apache-2.0", format_version: 1,
    questions: [Question(id: "s", text: "S?", pick: Many, answers: [
        Answer(id: "w", text: "w"), Answer(id: "x", text: "x"),
        Answer(id: "y", text: "y"), Answer(id: "z", text: "z"),
    ])],
    parts: [
        Part(id: "base", when: Always, files: "base", flow: Some("flow"), door: Some("door")),
        Part(id: "p1", when: Picked("s", "w"), files: "p1", stage: Some("a-to-b"),
            moves: [Move(from: "a-to-b", to: "c", files: "m1")]),
        Part(id: "p2", when: Picked("s", "x"), files: "p2", stage: Some("c")),
        Part(id: "p3", when: Picked("s", "y"), files: "p3", stage: Some("a"),
            moves: [Move(from: "a", to: "b-to-c", files: "m2")]),
        Part(id: "p4", when: Picked("s", "z"), files: "p4", stage: Some("b-to-c")),
    ],
)"#;
    let mut all = files(&[
        (MANIFEST, manifest),
        ("base/README.md", "# {{name}}\n"),
        ("flow/crates/game/src/stages/flow.rs", "//! F.\n"),
        ("door/crates/game/src/stages/door.rs", "//! D.\n"),
        ("p1/crates/game/src/stages/a_to_b.rs", "//! S.\n"),
        ("p2/crates/game/src/stages/c.rs", "//! S.\n"),
        ("p3/crates/game/src/stages/a.rs", "//! S.\n"),
        ("p4/crates/game/src/stages/b_to_c.rs", "//! S.\n"),
    ]);
    for folder in ["m1", "m2"] {
        all.extend(files(&[
            (
                &format!("{folder}/crates/game/src/stages/moves/a_to_b_to_c.rs"),
                "//! M.\n",
            ),
            (
                &format!("{folder}/crates/game/tests/moves/a-to-b-to-c.rs"),
                "//! M.\n",
            ),
        ]));
    }
    let template = Template::read("fixtures/t", all, &engine()).unwrap();
    let error = composed(&template, &answers(&[("s", &["w", "x", "y", "z"])])).unwrap_err();
    assert_eq!(
        error.to_string(),
        "the stages of `p1` and `p3`: the moves from `a-to-b` to `c` and from `a` to `b-to-c` \
         both take the module `a_to_b_to_c`: rename a stage"
    );
}

#[test]
fn two_parts_declaring_the_same_move_fail_naming_both() {
    let both = answers(&[("look", &["a", "b"])]);
    let error = composed(&two_stages(true, true), &both).unwrap_err();
    assert_eq!(
        error,
        ComposeError::SameMove {
            from: "side-view".to_owned(),
            to: "top-down".to_owned(),
            parts: ["pa".to_owned(), "pb".to_owned()],
        }
    );
    assert_eq!(
        error.to_string(),
        "the parts `pa` and `pb` both declare the move from `side-view` to `top-down`: keep one"
    );
}

#[test]
fn a_move_or_a_door_the_loader_cant_take_names_its_field() {
    let read = |from: &str, to: &str| {
        let manifest = MANIFEST_OK.replacen(from, to, 1);
        let mut all = fixture_files(&manifest);
        all.extend(files(&TWO_STAGES));
        Template::read("fixtures/t", all, &engine()).unwrap_err()
    };
    let error = read(
        "files: \"pa\"",
        "files: \"pa\", moves: [Move(from: \"a\", to: \"a\", files: \"mv\")]",
    );
    assert_eq!(error.field, "parts[pa].moves[0]");
    assert!(error.message.contains("to itself"), "{error}");
    let error = read(
        "files: \"pa\"",
        "files: \"pa\", moves: [Move(from: \"a\", to: \"B\", files: \"mv\")]",
    );
    assert_eq!(error.field, "parts[pa].moves[0]");
    let error = read(
        "files: \"pa\"",
        "files: \"pa\", moves: [Move(from: \"a\", to: \"b\", files: \"nowhere\")]",
    );
    assert_eq!(error.field, "parts[pa].moves[0].files");
    let error = read(
        "files: \"base\"",
        "files: \"base\", door: Some(\"nowhere\")",
    );
    assert_eq!(error.field, "parts[base].door");
    assert_eq!(error.message, "the folder `nowhere/` holds no file");
    let error = read(
        "files: \"base\"",
        "files: \"base\", flow: Some(\"nowhere\")",
    );
    assert_eq!(error.field, "parts[base].flow");
    let error = read("files: \"pa\"", "files: \"pa\", stage: Some(\"door\")");
    assert_eq!(error.field, "parts[pa].stage");
    assert!(error.message.contains("stages/door.rs"), "{error}");
}

#[test]
fn a_part_built_in_code_with_a_folder_outside_the_template_fails() {
    let mut template = fixture(MANIFEST_OK).unwrap();
    template.parts[1].files = PathBuf::from("../elsewhere");
    let error = composed(&template, &Answers::default()).unwrap_err();
    assert!(
        error
            .to_string()
            .starts_with("part `pa`: `../elsewhere` is no folder"),
        "{error}"
    );
}

#[test]
fn any_answers_over_the_fixture_give_a_plan_or_an_error_and_the_same_twice() {
    let template = fixture(MANIFEST_OK).unwrap();
    let question = prop::sample::select(vec!["look", "one", "spare", "size"]);
    let answer = prop::sample::select(vec!["a", "b", "x", "y", "unserved", "c"]);
    let sets = prop::collection::btree_map(
        question.prop_map(str::to_owned),
        prop::collection::vec(answer.prop_map(str::to_owned), 0..3),
        0..4,
    );
    proptest!(|(set in sets)| {
        let picked = Answers(set);
        let first = composed(&template, &picked);
        prop_assert_eq!(first, composed(&template, &picked));
    });
}

#[test]
fn any_bytes_as_a_manifest_never_panic() {
    proptest!(|(bytes in prop::collection::vec(any::<u8>(), 0..300))| {
        let all = Files::from([(MANIFEST.to_owned(), bytes)]);
        let _ = Template::read("t", all, &engine());
    });
    let pieces = prop::collection::vec(
        prop::sample::select(vec![
            "Template(",
            "Part(",
            "Question(",
            ")",
            "[",
            "]",
            "{",
            "}",
            ",",
            "id: \"a\"",
            "when: Always",
            "Picked(\"q\", \"a\")",
            "files: \"base\"",
            "format_version: 1",
            "engine: \">=0\"",
            "version: \"1.0.0\"",
            "parts: [",
            "questions: [",
        ]),
        0..30,
    );
    proptest!(|(manifest in pieces)| {
        let _ = fixture(&manifest.concat());
    });
}

#[test]
fn apply_writes_into_an_empty_folder_and_over_one_only_with_force() {
    let dir = std::env::temp_dir().join(format!("shuyi-apply-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let template = fixture(MANIFEST_OK).unwrap();
    let plan = composed(&template, &Answers::default()).unwrap();
    let applied = apply(&plan, &dir, false).unwrap();
    assert_eq!(applied.written, plan.paths());
    assert!(applied.overwritten.is_empty(), "{:?}", applied.overwritten);
    assert_eq!(
        std::fs::read_to_string(dir.join("a.txt")).unwrap(),
        "a of moon-garden\n"
    );
    let refused = apply(&plan, &dir, false).unwrap_err();
    assert_eq!(
        refused,
        "is not empty (it would write over Cargo.toml, README.md, a.txt, shuyi.ron): pass \
         --force to write into it"
    );
    std::fs::write(dir.join("a.txt"), "changed").unwrap();
    let forced = apply(&plan, &dir, true).unwrap();
    assert_eq!(forced.overwritten, plan.paths());
    assert_eq!(
        std::fs::read_to_string(dir.join("a.txt")).unwrap(),
        "a of moon-garden\n"
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

/// FNV-1a, 64 bits: a hash of `bytes` that never changes.
fn fnv(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |hash, &b| {
        (hash ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    })
}

/// The engine's own template's plan for its short name `name`, a game
/// called Moon Garden on the engine's `main`; `name` followed by `+private`
/// adds the private files (ADR-0111), in a repository of its own.
fn built_in_plan(name: &str) -> Plan {
    let template = built_in().unwrap_or_else(|e| panic!("{e}"));
    let (short, private) = match name.strip_suffix("+private") {
        Some(short) => (short, true),
        None => (name, false),
    };
    let mut answers = template.short_name(short).unwrap().clone();
    let mut fill = crate::contract::new::fill_for(
        "Moon Garden",
        "moon-garden",
        &crate::contract::new::Engine::Main,
        None,
    );
    if private {
        answers = answers.and(&Answers::parse("set", "{ \"private-files\": [\"yes\"] }").unwrap());
        fill.private_url = Some("https://github.com/you/moon-garden-assets.git".to_owned());
    }
    compose(&template, &answers, &Catalog::embedded().unwrap(), &fill)
        .unwrap_or_else(|e| panic!("{name}: {e}"))
}

/// The golden file of the engine's own template's plans.
const GOLDEN: &str = "src/template/plans.golden";

#[test]
fn the_engine_templates_plans_are_golden() {
    let mut text = String::from(
        "# The engine's own template's plans for Moon Garden on the engine's main: each\n\
         # file's FNV-1a hash and path. Written by `SHUYI_BLESS=1 cargo test -p shuyi-cli\n\
         # --lib template`, after a change to templates/shuyi-default. The skill pack's\n\
         # files in .claude/skills/ are left out: a test checks they are the pack's.\n",
    );
    for name in ["blank", "grid", "blank+private"] {
        let plan = built_in_plan(name);
        assert_eq!(plan, built_in_plan(name), "{name} twice");
        // Writing to a `String` can't fail.
        let _ = write!(text, "\n[{name}] {}\n", plan.parts.join(", "));
        for (path, bytes) in &plan.files {
            let shown = path.to_string_lossy().replace('\\', "/");
            if !shown.starts_with(".claude/skills/") {
                let _ = writeln!(text, "{:016x} {shown}", fnv(bytes));
            }
        }
    }
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join(GOLDEN);
    if std::env::var_os("SHUYI_BLESS").is_some() {
        std::fs::write(&file, &text).unwrap();
    }
    let golden = std::fs::read_to_string(&file)
        .unwrap_or_default()
        .replace("\r\n", "\n");
    assert!(
        golden == text,
        "{GOLDEN} is not the plans the template gives: if the change is meant, write it again \
         with `SHUYI_BLESS=1 cargo test -p shuyi-cli --lib template`. The plans:\n{text}"
    );
}

#[test]
fn the_engine_template_has_blank_and_grid_and_a_stage_for_grid() {
    let template = built_in().unwrap();
    assert_eq!(template.id, "shuyi-default");
    let names: Vec<&str> = template.short_names.keys().map(String::as_str).collect();
    assert_eq!(names, ["blank", "grid"]);
    let blank = built_in_plan("blank");
    assert_eq!(blank.parts, ["base"]);
    assert!(blank.stages.is_empty() && blank.limits.is_empty());
    let grid = built_in_plan("grid");
    assert_eq!(grid.parts, ["base", "stage-top-down-grid"]);
    assert_eq!(grid.stages, ["top-down-grid"]);
    assert_eq!(grid.targets, ["desktop", "web"]);
    for path in [
        "crates/rules/src/lib.rs",
        "crates/rules/clippy.toml",
        "crates/rules/tests/layers.rs",
        "crates/game/src/stages/top_down_grid.rs",
        "crates/game/files/stage.map",
    ] {
        assert!(grid.files.contains_key(Path::new(path)), "{path}");
        assert!(!blank.files.contains_key(Path::new(path)), "{path}");
    }
    // The rules crate's fence came with the grid stage, and the rules
    // crate's own AGENTS.md says so; Claude Code loads it through the
    // folder's CLAUDE.md (ticket 3792).
    let rules = text_of(&grid, "crates/rules/src/lib.rs");
    assert!(
        rules.contains("deny(clippy::float_arithmetic)"),
        "the float ban"
    );
    let agents = text_of(&grid, "crates/rules/AGENTS.md");
    for named in ["crates/rules/clippy.toml", "crates/rules/tests/layers.rs"] {
        assert!(agents.contains(named), "AGENTS.md doesn't name {named}");
    }
    let claude = text_of(&grid, "crates/rules/CLAUDE.md");
    assert!(claude.lines().any(|line| line == "@AGENTS.md"), "{claude}");
    assert!(text_of(&grid, "AGENTS.md").contains("crates/rules/AGENTS.md"));
    let config = crate::project::Config::parse(&text_of(&grid, "shuyi.ron")).unwrap();
    assert_eq!(config.rules, ["moon-garden-rules"]);
    for plan in [&blank, &grid] {
        let config = crate::project::Config::parse(&text_of(plan, "shuyi.ron")).unwrap();
        let ids: Vec<&str> = config.targets.keys().map(String::as_str).collect();
        assert_eq!(ids, ["desktop", "web"]);
        // The backlog's and the decisions' folders, each with the README
        // that says its format, and no entry: a new game's are empty
        // (ticket 4049).
        for (readme, fields) in [
            ("work/README.md", WORK_FIELDS),
            ("decisions/README.md", DECISION_FIELDS),
        ] {
            let text = text_of(plan, readme);
            for field in fields {
                assert!(
                    text.contains(&format!("| `{field}` |")),
                    "{readme}: {field}"
                );
            }
        }
        let entries: Vec<_> = plan
            .files
            .keys()
            .filter(|path| {
                let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
                (path.starts_with("work") && name.starts_with("W-"))
                    || (path.starts_with("decisions") && name.starts_with("D-"))
            })
            .collect();
        assert!(entries.is_empty(), "{entries:?}");
        // The skills are copied as they are, with no placeholder filled.
        let filled = plan
            .files
            .iter()
            .filter(|(path, _)| !path.starts_with(".claude/skills"));
        for (path, bytes) in filled {
            if let Ok(text) = std::str::from_utf8(bytes) {
                let left = text.replace("${{", "");
                assert!(!left.contains("{{"), "{}", path.display());
            }
        }
    }
}

/// A work item's fields, `work/README.md`'s table (ticket 4049).
const WORK_FIELDS: &[&str] = &[
    "id",
    "title",
    "blocked_by",
    "touches",
    "assumes",
    "rank",
    "model",
    "effort",
    "agents",
    "done",
];

/// A decision's fields, `decisions/README.md`'s table (ticket 4049).
const DECISION_FIELDS: &[&str] = &[
    "id",
    "words",
    "by",
    "rule",
    "scope",
    "supersedes",
    "standing",
    "provisional",
];

/// The most words a new game's `AGENTS.md` may hold, its private files'
/// part left out: Claude Code loads it whole into every session, and a
/// rule placed late in a long file gets skimmed (ticket 3792). What a task
/// needs goes in its skill.
const AGENTS_WORDS: usize = 1_200;

#[test]
fn a_new_games_agents_md_keeps_to_its_word_budget_and_its_approvals() {
    for name in ["blank", "grid"] {
        let agents = text_of(&built_in_plan(name), "AGENTS.md");
        let words = agents.split_whitespace().count();
        assert!(
            words <= AGENTS_WORDS,
            "{name}: AGENTS.md has {words} words, over its budget of {AGENTS_WORDS}: \
             move what a task needs into the skill that holds it"
        );
        // The checks before a push, and what to do when the engine is
        // wrong; every line that asks the developer first.
        for held in [
            "Before a push",
            "cargo shuyi verify",
            "engine-notes.md",
            "Before pushing a tag",
            "vX.Y.Z-debug",
            "`agent` answer",
            "shuyi repos`",
        ] {
            assert!(agents.contains(held), "{name}: AGENTS.md lacks {held:?}");
        }
    }
}

#[test]
fn with_examples_no_the_skills_come_without_their_examples() {
    use crate::skills::{Pack, Skill, WITHOUT_EXAMPLES};
    let mut catalog = catalog();
    catalog.skills = Pack {
        skills: vec![Skill {
            name: "shuyi-gates".to_owned(),
            files: BTreeMap::from([
                ("SKILL.md".to_owned(), b"Run [it](example.ron).\n".to_vec()),
                ("example.ron".to_owned(), b"Example()\n".to_vec()),
                ("example/a.rs".to_owned(), b"\n".to_vec()),
                ("references/more.md".to_owned(), b"more\n".to_vec()),
            ]),
        }],
        not_skills: Vec::new(),
    };
    // The fixture asks `examples` too, as the engine's template does.
    let manifest = MANIFEST_OK.replace(
        "    ],\n    short_names",
        "        Question(\n            id: \"examples\",\n            text: \"Examples?\",\n            \
         pick: One,\n            answers: [Answer(id: \"yes\", text: \"yes\"), Answer(id: \"no\", \
         text: \"no\")],\n            default: [\"yes\"],\n        ),\n    ],\n    short_names",
    );
    let template = Template::read("fixtures/t", fixture_files(&manifest), &engine()).unwrap();
    let skill_files = |plan: &Plan| -> Vec<String> {
        plan.paths()
            .into_iter()
            .filter(|p| p.starts_with(".claude/skills/"))
            .collect()
    };
    for set in ["", "{ \"examples\": [\"yes\"] }"] {
        let answers = if set.is_empty() {
            Answers::default()
        } else {
            Answers::parse("set", set).unwrap()
        };
        let plan = compose(&template, &answers, &catalog, &filled()).unwrap();
        assert_eq!(
            skill_files(&plan),
            [
                ".claude/skills/shuyi-gates/SKILL.md",
                ".claude/skills/shuyi-gates/example/a.rs",
                ".claude/skills/shuyi-gates/example.ron",
                ".claude/skills/shuyi-gates/references/more.md",
            ],
            "{set}"
        );
    }
    let no = Answers::parse("set", "{ \"examples\": [\"no\"] }").unwrap();
    let plan = compose(&template, &no, &catalog, &filled()).unwrap();
    assert_eq!(
        skill_files(&plan),
        [
            ".claude/skills/shuyi-gates/SKILL.md",
            ".claude/skills/shuyi-gates/references/more.md",
        ]
    );
    assert_eq!(plan.skills, ["shuyi-gates"]);
    let text = text_of(&plan, ".claude/skills/shuyi-gates/SKILL.md");
    assert!(
        text.starts_with("Run it.\n") && text.contains(WITHOUT_EXAMPLES),
        "{text}"
    );
}

#[test]
fn a_grid_game_without_examples_has_every_skill_and_passes_check_skills() {
    use crate::skills::{self, Against, Pack, Skill};
    let template = built_in().unwrap();
    let with = built_in_plan("grid");
    let answers = template
        .short_name("grid")
        .unwrap()
        .clone()
        .and(&Answers::parse("set", "{ \"examples\": [\"no\"] }").unwrap());
    let fill = crate::contract::new::fill_for(
        "Moon Garden",
        "moon-garden",
        &crate::contract::new::Engine::Main,
        None,
    );
    let without = compose(&template, &answers, &Catalog::embedded().unwrap(), &fill).unwrap();
    // No limit for the answer: the composer serves it.
    assert_eq!(without.limits, with.limits);
    assert_eq!(without.skills, with.skills);
    // Every file outside the skills is the same, but the answer `shuyi.ron`
    // keeps.
    let outside = |plan: &Plan| -> Vec<(PathBuf, Vec<u8>)> {
        plan.files
            .iter()
            .filter(|(p, _)| !p.starts_with(".claude/skills") && *p != Path::new("shuyi.ron"))
            .map(|(p, b)| (p.clone(), b.clone()))
            .collect()
    };
    assert_eq!(outside(&without), outside(&with));
    assert_eq!(
        text_of(&without, "shuyi.ron"),
        text_of(&with, "shuyi.ron").replace("\"examples\": [\"yes\"]", "\"examples\": [\"no\"]")
    );
    // The pack as the game holds it: every skill's SKILL.md, no example.
    let mut pack = Pack::default();
    for name in &without.skills {
        let folder = format!(".claude/skills/{name}/");
        let files: BTreeMap<String, Vec<u8>> = without
            .files
            .iter()
            .filter_map(|(p, b)| {
                let p = p.to_string_lossy().replace('\\', "/");
                p.strip_prefix(&folder)
                    .map(|rest| (rest.to_owned(), b.clone()))
            })
            .collect();
        assert!(files.contains_key(skills::FILE), "{name}");
        assert!(!files.keys().any(|p| skills::is_example(p)), "{name}");
        pack.skills.push(Skill {
            name: name.clone(),
            files,
        });
    }
    let problems = skills::check(&pack, &Against::this_shuyi(None).unwrap());
    assert!(problems.is_empty(), "{problems:#?}");
}

/// The fixture's catalog with an asked concern, `script`: `none` by the
/// default engine and ready, `alpha` by the module `shuyi-alpha` and ready,
/// and `gamma`, parked.
fn asked_catalog() -> Catalog {
    let mut catalog = catalog();
    catalog.concerns = Concerns::parse(
        r#"(concerns: [(id: "script", name: "Scripts", alternatives: true, pick: One,
            question: "Scripts?", answers: [
            (id: "none", name: "none", by: "default", status: ready, tickets: []),
            (id: "alpha", name: "alpha scripts", by: "shuyi-alpha", status: ready, tickets: []),
            (id: "gamma", name: "gamma scripts", by: "shuyi-gamma", status: parked, tickets: ["9"]),
        ])])"#,
    )
    .unwrap();
    catalog
}

#[test]
fn a_concerns_answer_takes_its_default_and_a_modules_answer_turns_it_on_with_no_part() {
    let template = fixture(MANIFEST_OK).unwrap();
    let catalog = asked_catalog();
    let by_default = compose(&template, &Answers::default(), &catalog, &filled()).unwrap();
    assert_eq!(by_default.answers.0["script"], ["none"]);
    assert!(by_default.modules.is_empty() && by_default.limits.is_empty());
    let alpha = answers(&[("script", &["alpha"])]);
    let plan = compose(&template, &alpha, &catalog, &filled()).unwrap();
    assert_eq!(plan.modules, ["shuyi-alpha"]);
    assert!(text_of(&plan, "Cargo.toml").contains("features = [\"alpha\"]"));
    // Its module serves it: no limit.
    assert!(plan.limits.is_empty(), "{:?}", plan.limits);
    let gamma = answers(&[("script", &["gamma"])]);
    let error = compose(&template, &gamma, &catalog, &filled()).unwrap_err();
    assert_eq!(
        error.to_string(),
        "`gamma` (gamma scripts), an answer of `script`, is parked: ticket 9 builds it, so no \
         game picks it yet"
    );
    let both = answers(&[("script", &["none", "alpha"])]);
    let error = compose(&template, &both, &catalog, &filled()).unwrap_err();
    assert_eq!(error.to_string(), "`script` takes one answer, not 2");
}

#[test]
fn tickets_build_reads_as_a_sentence() {
    assert_eq!(super::tickets_build(&[]), "no ticket builds");
    assert_eq!(super::tickets_build(&["1".to_owned()]), "ticket 1 builds");
    let three = ["1".to_owned(), "2".to_owned(), "3".to_owned()];
    assert_eq!(super::tickets_build(&three), "tickets 1, 2 and 3 build");
}

#[test]
fn a_template_question_may_not_be_the_engines() {
    let manifest = MANIFEST_OK.replacen("id: \"look\"", "id: \"targets\"", 1);
    let error = fixture(&manifest).unwrap_err().to_string();
    assert!(
        error.starts_with("fixtures/t/template.ron: questions[targets]: `targets` is the engine's"),
        "{error}"
    );
}

// What the template's CI requires of a commit (ticket 4055).

/// The files a workflow's steps test are committed (`[ ! -f <file> ]`).
fn required_files(workflow: &str) -> Vec<&str> {
    workflow
        .split("[ ! -f ")
        .skip(1)
        .filter_map(|rest| {
            rest.split_once(" ]")
                .map(|(file, _)| file.trim_matches('"'))
        })
        .collect()
}

/// The files `workflow` requires that a first commit of `committed` lacks.
fn lacking<'a>(workflow: &'a str, committed: &std::collections::BTreeSet<String>) -> Vec<&'a str> {
    required_files(workflow)
        .into_iter()
        .filter(|file| !committed.contains(*file))
        .collect()
}

/// Each of the engine template's games, made and then given its
/// repositories by `repos` over the fake host: the first commit holds every
/// file its `ci.yml` requires.
#[test]
fn a_new_games_first_commit_holds_what_its_ci_requires() {
    use crate::repos::fake::Fake;
    use crate::repos::{Args, repos};

    let names: Vec<String> = built_in().unwrap().short_names.keys().cloned().collect();
    for name in names.iter().map(String::as_str).chain(["blank+private"]) {
        let dir = std::env::temp_dir().join(format!(
            "shuyi-template-commit-{name}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        let root = dir.join("game");
        std::fs::create_dir_all(dir.join("temp")).unwrap();
        apply(&built_in_plan(name), &root, false).unwrap();
        let project = crate::project::Project::load(&root).unwrap();
        let mut fake = Fake::new(&root, &dir.join("temp"));
        let report = repos(&project, &Args::default(), &mut fake);
        assert!(report.ok, "{name}: {report:?}");
        let workflow = std::fs::read_to_string(root.join(".github/workflows/ci.yml")).unwrap();
        assert_eq!(required_files(&workflow), ["Cargo.lock"], "{name}");
        assert_eq!(lacking(&workflow, &fake.committed), [""; 0], "{name}");
        // Nor may the game ignore one, which `git add` would leave out.
        let ignored = std::fs::read_to_string(root.join(".gitignore")).unwrap();
        for file in required_files(&workflow) {
            assert!(
                !ignored
                    .lines()
                    .any(|line| line.trim_start_matches('/') == file),
                "{name}: .gitignore drops {file}"
            );
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }
}

#[test]
fn a_file_ci_requires_and_the_first_commit_lacks_is_found() {
    let workflow = "run: |\n  if [ ! -f Cargo.lock ]; then exit 1; fi\n  \
                    [ ! -f \"assets.lock\" ] && exit 1\n";
    let committed = std::collections::BTreeSet::from(["Cargo.lock".to_owned()]);
    assert_eq!(lacking(workflow, &committed), ["assets.lock"]);
}

/// A new game's CI runs `shuyi skills --check`, which passes on it, with
/// the examples and without, with a module on or not, and fails after one
/// of its skills is edited (ticket 2578).
#[test]
fn a_new_games_ci_checks_its_skills_and_passes() {
    use crate::skills::{self, install};

    let template = built_in().unwrap();
    let catalog = Catalog::embedded().unwrap();
    for (name, without, module) in [
        ("blank", false, false),
        ("grid", true, false),
        ("blank", false, true),
        ("grid", true, true),
    ] {
        let dir = std::env::temp_dir().join(format!(
            "shuyi-template-skills-{name}-{without}-{module}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        let mut answers = template.short_name(name).unwrap().clone();
        for (question, answer, set) in [("examples", "no", without), ("online", "lockstep", module)]
        {
            if set {
                let text = format!("{{ \"{question}\": [\"{answer}\"] }}");
                answers = answers.and(&Answers::parse("set", &text).unwrap());
            }
        }
        let fill = crate::contract::new::fill_for(
            "Moon Garden",
            "moon-garden",
            &crate::contract::new::Engine::Main,
            None,
        );
        let plan = compose(&template, &answers, &catalog, &fill).unwrap();
        apply(&plan, &dir, false).unwrap();
        let workflow = std::fs::read_to_string(dir.join(".github/workflows/ci.yml")).unwrap();
        assert!(
            workflow.contains("run: cargo shuyi skills --check"),
            "{name}: {workflow}"
        );
        let check = || install::problems(&dir, &catalog.skills, &catalog);
        assert_eq!(check(), [""; 0], "{name} {without} {module}");
        assert_eq!(
            dir.join(".claude/skills/shuyi-net").is_dir(),
            module,
            "{name}"
        );
        let edited = dir.join(".claude/skills/shuyi-test/SKILL.md");
        let text = std::fs::read_to_string(&edited).unwrap();
        assert_eq!(text.contains(skills::WITHOUT_EXAMPLES), without, "{name}");
        std::fs::write(&edited, format!("{text}mine\n")).unwrap();
        assert_eq!(
            check(),
            [".claude/skills/shuyi-test/SKILL.md: not this shuyi's"]
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }
}

// The engine's notice (ticket 4056).

/// A new game's `engine-changes.yml` takes the `engine_sha` the engine's
/// notice sends (`gh workflow run engine-changes.yml -f engine_sha=<sha>`),
/// reads it through a step's `env` only, and gives `changes` no `--to`.
#[test]
fn a_new_games_engine_changes_takes_the_engines_commit() {
    let text = text_of(
        &built_in_plan("blank"),
        ".github/workflows/engine-changes.yml",
    );
    let workflow: serde_norway::Value = serde_norway::from_str(&text).unwrap();
    let input = &workflow["on"]["workflow_dispatch"]["inputs"]["engine_sha"];
    assert_eq!(input["type"].as_str(), Some("string"), "{text}");
    assert_eq!(input["required"].as_bool(), Some(false), "{text}");
    assert_eq!(input["default"].as_str(), Some(""), "{text}");
    let steps = workflow["jobs"]["changes"]["steps"].as_sequence().unwrap();
    let env: Vec<&str> = steps
        .iter()
        .filter_map(|step| step["env"]["ENGINE_SHA"].as_str())
        .collect();
    assert_eq!(env, ["${{ inputs.engine_sha }}"]);
    for run in steps.iter().filter_map(|step| step["run"].as_str()) {
        assert!(!run.contains("inputs."), "{run}");
        assert!(!run.split_whitespace().any(|word| word == "--to"), "{run}");
    }
}

// The supply-chain checks (ticket 4057).

/// A new game has the supply-chain files, its cargo-deny action is the
/// engine's, and its `deny.toml` judges every advisory.
#[test]
fn a_new_game_gets_the_supply_chain_checks() {
    let plan = built_in_plan("blank");
    for path in [
        ".github/dependabot.yml",
        ".github/workflows/security.yml",
        ".github/workflows/codeql.yml",
        ".github/workflows/scorecard.yml",
        ".github/actions/cargo-deny/action.yml",
        ".github/zizmor.yml",
        "deny.toml",
        "_typos.toml",
    ] {
        assert!(plan.files.contains_key(Path::new(path)), "{path}");
    }
    let engine = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let action = ".github/actions/cargo-deny/action.yml";
    assert_eq!(
        text_of(&plan, action),
        std::fs::read_to_string(engine.join(action)).unwrap(),
        "a copy of the engine's"
    );
    let deny = text_of(&plan, "deny.toml");
    let deny: toml_edit::DocumentMut = deny.parse().unwrap();
    for key in ["unsound", "unmaintained"] {
        assert_eq!(deny["advisories"][key].as_str(), Some("all"), "{key}");
    }
    let git = deny["sources"]["allow-git"].as_array().unwrap();
    assert_eq!(git.len(), 1);
    assert_eq!(
        git.get(0).and_then(toml_edit::Value::as_str),
        Some(crate::contract::new::ENGINE_GIT)
    );
}

/// `ci-result` needs every other job of the game's `ci.yml`, runs whatever
/// they did, and fails on a failed or cancelled one, not on a skipped one.
/// `CodeQL` is skipped on a private repository.
#[test]
fn a_new_games_ci_result_needs_every_job() {
    for name in ["blank", "grid"] {
        let plan = built_in_plan(name);
        let ci: serde_norway::Value =
            serde_norway::from_str(&text_of(&plan, ".github/workflows/ci.yml")).unwrap();
        let mut jobs: Vec<&str> = ci["jobs"]
            .as_mapping()
            .unwrap()
            .keys()
            .filter_map(serde_norway::Value::as_str)
            .filter(|job| *job != "ci-result")
            .collect();
        let result = &ci["jobs"]["ci-result"];
        let mut needs: Vec<&str> = result["needs"]
            .as_sequence()
            .unwrap()
            .iter()
            .filter_map(serde_norway::Value::as_str)
            .collect();
        jobs.sort_unstable();
        needs.sort_unstable();
        assert_eq!(needs, jobs, "{name}");
        assert_eq!(result["if"].as_str(), Some("always()"), "{name}");
        let run = result["steps"][0]["run"].as_str().unwrap();
        assert!(
            run.contains(r#"any(. == "failure" or . == "cancelled")"#),
            "{run}"
        );
        assert!(!run.contains("skipped"), "{run}");
        let codeql: serde_norway::Value =
            serde_norway::from_str(&text_of(&plan, ".github/workflows/codeql.yml")).unwrap();
        assert_eq!(
            codeql["jobs"]["analyze"]["if"].as_str(),
            Some("${{ !github.event.repository.private }}"),
            "{name}"
        );
        let scorecard: serde_norway::Value =
            serde_norway::from_str(&text_of(&plan, ".github/workflows/scorecard.yml")).unwrap();
        assert_eq!(
            scorecard["jobs"]["analysis"]["if"], codeql["jobs"]["analyze"]["if"],
            "{name}"
        );
    }
}
