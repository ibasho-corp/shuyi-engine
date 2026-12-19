use std::collections::HashSet;

use super::*;

/// The fixture crate's index (`rustdoc_index/fixture`).
fn index() -> Index {
    Index::read(include_str!("../rustdoc_index/fixture/fixture.json")).unwrap()
}

/// The fixture crate's listing, as `cargo public-api --simplified` wrote it.
fn listing() -> Vec<String> {
    include_str!("../rustdoc_index/fixture/listing.txt")
        .lines()
        .map(str::to_owned)
        .collect()
}

fn ids(list: &[&str]) -> HashSet<String> {
    list.iter().map(|id| (*id).to_owned()).collect()
}

/// A row with a counterpart, naming `path` with `aliases`.
fn row(path: &str, aliases: &[&str]) -> Term {
    Term {
        shuyi: "a `Countdown`".to_owned(),
        paths: vec![path.to_owned()],
        aliases: aliases.iter().map(|a| (*a).to_owned()).collect(),
        godot: "a timer".to_owned(),
        unity: "—".to_owned(),
        bevy: "`Timer`".to_owned(),
        gamemaker: "an alarm".to_owned(),
        pico8: "—".to_owned(),
        ..Term::default()
    }
}

/// A "none yet" row planned by `ticket`.
fn none_yet(ticket: Option<&str>, planned: Option<bool>) -> Term {
    Term {
        shuyi: "none yet".to_owned(),
        paths: Vec::new(),
        aliases: Vec::new(),
        ticket: ticket.map(str::to_owned),
        planned,
        ..row("x", &[])
    }
}

/// The terms the fixture's aliases match: the row gives `Timer`, two guesses
/// `Alarm` and `Delay`.
fn matching() -> Terms {
    Terms {
        term: vec![row("fixture::timer::Countdown", &["Timer"])],
        guess: vec![
            Guess {
                name: "Alarm".to_owned(),
                path: "fixture::Countdown".to_owned(),
            },
            Guess {
                name: "Delay".to_owned(),
                path: "fixture::timer::Countdown".to_owned(),
            },
        ],
    }
}

#[test]
fn options_read_out_plain_or_check() {
    let args = |list: &[&str]| list.iter().map(|a| (*a).to_owned()).collect::<Vec<_>>();
    let write = |out: Option<&str>, plain: Option<&str>| {
        Some(Options::Write {
            out: out.map(PathBuf::from),
            plain: plain.map(PathBuf::from),
        })
    };
    assert_eq!(Options::parse(&args(&["--check"])), Some(Options::Check));
    assert_eq!(
        Options::parse(&args(&["--out", "site/public/api"])),
        write(Some("site/public/api"), None)
    );
    assert_eq!(
        Options::parse(&args(&["--plain", "listings"])),
        write(None, Some("listings"))
    );
    assert_eq!(
        Options::parse(&args(&["--plain", "p", "--out", "o"])),
        write(Some("o"), Some("p"))
    );
    assert_eq!(Options::parse(&args(&["--out"])), None);
    assert_eq!(Options::parse(&args(&["--out", "o", "--plain"])), None);
    assert_eq!(Options::parse(&args(&["--out", "a", "--out", "b"])), None);
    assert_eq!(Options::parse(&args(&["--check", "--out", "x"])), None);
    assert_eq!(Options::parse(&args(&[])), None);
}

#[test]
fn the_plain_listing_is_its_lines_as_they_are() {
    let listing = listing();
    let text = plain(&listing);
    assert_eq!(text.lines().collect::<Vec<_>>(), listing);
    assert!(text.ends_with('\n'));
    // No header and no doc sentence.
    assert!(!text.starts_with('#'));
    assert!(!text.contains(" // "));
    assert_eq!(plain(&[]), "");
}

#[test]
fn the_terms_in_the_repository_have_their_shape() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let terms = read_terms(&fs::read_to_string(root.join(TERMS)).unwrap()).unwrap();
    let open = ticket_ids(&root.join("tickets/open")).unwrap();
    let done = ticket_ids(&root.join("tickets/done")).unwrap();
    assert_eq!(shape(&terms, &open, &done), Vec::<String>::new());
    assert!(terms.term.len() >= 19, "{}", terms.term.len());
    // The tween row is no longer "none yet" (2109 shipped `Tween`).
    let tween = terms
        .term
        .iter()
        .find(|term| term.godot == "a tween")
        .unwrap();
    assert_eq!(tween.paths, ["shuyi_core::ease::Tween"]);
    assert!(tween.shuyi.contains("frame-and-skins.md#things-that-move"));
    for name in [
        "draw_sprite",
        "is_key_down",
        "just_pressed",
        "TileMap",
        "Vec2",
        "Timer",
    ] {
        assert!(terms.guess.iter().any(|guess| guess.name == name), "{name}");
    }
}

#[test]
fn read_terms_refuses_a_field_it_doesnt_know() {
    let error = read_terms("[[term]]\nshuyi = \"x\"\ncolour = \"red\"\n").unwrap_err();
    assert!(error.contains(TERMS) && error.contains("colour"), "{error}");
}

#[test]
fn a_none_yet_row_whose_ticket_is_done_is_out_of_date() {
    let terms = Terms {
        term: vec![none_yet(Some("2109"), None)],
        guess: Vec::new(),
    };
    let errors = shape(&terms, &ids(&[]), &ids(&["2109"]));
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert!(
        errors[0].contains("its ticket 2109 is done: the row is out of date"),
        "{errors:?}"
    );
}

#[test]
fn a_none_yet_row_names_an_open_ticket_or_says_unplanned() {
    let check = |term: Term| {
        shape(
            &Terms {
                term: vec![term],
                guess: Vec::new(),
            },
            &ids(&["2221"]),
            &ids(&[]),
        )
    };
    assert_eq!(check(none_yet(Some("2221"), None)), Vec::<String>::new());
    assert_eq!(check(none_yet(None, Some(false))), Vec::<String>::new());
    assert!(check(none_yet(Some("9999"), None))[0].contains("isn't in tickets/open/"));
    assert!(check(none_yet(None, None))[0].contains("`planned = false`"));
    assert!(check(none_yet(Some("2221"), Some(false)))[0].contains("`planned = false`"));
    let mut with_path = none_yet(Some("2221"), None);
    with_path.paths = vec!["fixture::Inner".to_owned()];
    assert!(check(with_path)[0].contains("names a path"));
    let mut counterpart = row("fixture::Inner", &[]);
    counterpart.ticket = Some("2221".to_owned());
    assert!(check(counterpart)[0].contains("are for a \"none yet\" row"));
}

#[test]
fn the_shape_refuses_an_alias_with_a_space_or_no_path_and_a_bad_guess() {
    let mut no_path = row("x", &["Timer"]);
    no_path.paths.clear();
    let mut blank = row("fixture::Inner", &[]);
    blank.pico8 = " ".to_owned();
    let guess = Guess {
        name: "draw sprite".to_owned(),
        path: "fixture::Inner".to_owned(),
    };
    let terms = Terms {
        term: vec![row("fixture::Inner", &["a timer"]), no_path, blank],
        guess: vec![guess.clone(), guess],
    };
    let errors = shape(&terms, &ids(&[]), &ids(&[]));
    assert_eq!(errors.len(), 6, "{errors:?}");
    assert!(errors[0].contains("`a timer` isn't an identifier"));
    assert!(errors[1].contains("has aliases and no path"));
    assert!(errors[2].contains("has no PICO-8 words"));
    assert!(errors[3].contains("the guess `draw sprite` isn't an identifier"));
    assert!(errors[5].contains("is there twice"));
}

#[test]
fn the_check_passes_when_the_terms_and_the_aliases_agree() {
    assert_eq!(
        check(&matching(), &[index()], &ids(&[]), &ids(&[])),
        Vec::<String>::new()
    );
}

#[test]
fn the_check_fails_on_a_path_that_names_no_item_or_no_crate() {
    let mut terms = matching();
    terms.term.push(row("fixture::timer::Stopwatch", &[]));
    terms.term.push(row("shuyi_nope::Thing", &[]));
    let errors = check(&terms, &[index()], &ids(&[]), &ids(&[]));
    assert_eq!(
        errors,
        [
            format!("{TERMS}: `fixture::timer::Stopwatch` names no public item of fixture"),
            format!("{TERMS}: `shuyi_nope::Thing` names no crate of {API_TOML}"),
        ]
    );
}

#[test]
fn the_check_fails_on_an_alias_the_item_lacks() {
    let mut terms = matching();
    terms.guess.push(Guess {
        name: "Cooldown".to_owned(),
        path: "fixture::Countdown".to_owned(),
    });
    let errors = check(&terms, &[index()], &ids(&[]), &ids(&[]));
    assert_eq!(
        errors,
        [format!(
            "`fixture::Countdown` lacks `#[doc(alias = \"Cooldown\")]`, which {TERMS} gives it"
        )]
    );
}

#[test]
fn the_check_fails_on_a_doc_alias_the_terms_lack() {
    let mut terms = matching();
    terms.guess.pop();
    let errors = check(&terms, &[index()], &ids(&[]), &ids(&[]));
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert!(
        errors[0].starts_with(
            "`fixture::Countdown` has `#[doc(alias = \"Delay\")]`, which site/data/engine-terms.toml \
             doesn't name"
        ),
        "{errors:?}"
    );
}

#[test]
fn the_check_fails_on_a_none_yet_row_whose_ticket_is_done() {
    let mut terms = matching();
    terms.term.push(none_yet(Some("2109"), None));
    let errors = check(&terms, &[index()], &ids(&[]), &ids(&["2109"]));
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert!(errors[0].contains("is done"), "{errors:?}");
}

#[test]
fn listed_path_reads_an_items_path_without_its_generics() {
    let cases = [
        (
            "pub fn shuyi_ui::input::frame::FrameInput<A>::held(&self) -> &[A]",
            Some("shuyi_ui::input::frame::FrameInput::held"),
        ),
        (
            "#[non_exhaustive] pub struct shuyi_core::ease::Tween<T, E>",
            Some("shuyi_core::ease::Tween"),
        ),
        (
            "pub const fn shuyi_core::timer::Countdown::new(u32) -> Self",
            Some("shuyi_core::timer::Countdown::new"),
        ),
        (
            "pub shuyi_core::grid::Pos::x: i16",
            Some("shuyi_core::grid::Pos::x"),
        ),
        (
            "pub fixture::Align::Centered",
            Some("fixture::Align::Centered"),
        ),
        (
            "pub const shuyi_core::rng::SimRng::SEED: u64",
            Some("shuyi_core::rng::SimRng::SEED"),
        ),
        ("pub mod fixture", None),
        ("impl core::clone::Clone for fixture::Countdown", None),
        (
            "pub fn shuyi_ui::screen::Transition<G>::pop_with<T: core::any::Any>(T) -> Self",
            Some("shuyi_ui::screen::Transition::pop_with"),
        ),
        ("pub macro shuyi::files!", Some("shuyi::files")),
    ];
    for (line, path) in cases {
        assert_eq!(listed_path(line).as_deref(), path, "{line}");
    }
}

#[test]
fn first_sentence_takes_the_first_paragraph_to_its_first_stop() {
    assert_eq!(
        first_sentence("A timer: it fires once.\n\nMore words."),
        "A timer: it fires once."
    );
    assert_eq!(
        first_sentence("A sprite: part of an image,\ndrawn at a rectangle. It is more."),
        "A sprite: part of an image, drawn at a rectangle."
    );
    assert_eq!(
        first_sentence("Reads [`Pos`](crate::Pos) and [the map][map]. Then [`x`]."),
        "Reads `Pos` and the map."
    );
    assert_eq!(
        first_sentence("Calls `a.b()` first. Then."),
        "Calls `a.b()` first."
    );
    assert_eq!(first_sentence("No stop at all"), "No stop at all");
    assert_eq!(first_sentence("\nStarts late?\n"), "Starts late?");
    assert_eq!(first_sentence("Ends at code\n```\nx\n```"), "Ends at code");
    assert_eq!(first_sentence(""), "");
}

#[test]
fn an_auto_traits_impl_is_left_out_and_another_kept() {
    assert!(is_auto_impl("impl core::marker::Send for fixture::Align"));
    assert!(is_auto_impl(
        "impl<T> core::panic::unwind_safe::UnwindSafe for fixture::Tween<T> where T: x"
    ));
    assert!(is_auto_impl("impl !core::marker::Sync for fixture::Cell"));
    assert!(!is_auto_impl(
        "impl core::clone::Clone for fixture::Countdown"
    ));
    assert!(!is_auto_impl("impl fixture::Countdown"));
    assert!(!is_auto_impl(
        "pub fn fixture::Countdown::restart(&mut self)"
    ));
}

#[test]
fn the_text_of_the_fixture_crate() {
    insta::assert_snapshot!(text(
        "fixture",
        "a crate for the tests",
        &listing(),
        &index()
    ));
}

#[test]
fn the_workflows_install_the_api_jobs_tools_and_run_api_text() {
    let pages = include_str!("../../../../.github/workflows/pages.yml");
    let ci = include_str!("../../../../.github/workflows/ci.yml");
    for pinned in [
        format!(
            "bash scripts/install-rust.sh toolchain install {} --profile minimal",
            api::NIGHTLY
        ),
        format!(
            "cargo install --locked cargo-public-api@{}",
            api::PUBLIC_API
        ),
        "cargo xtask api-text --out site/public/api".to_owned(),
    ] {
        assert!(pages.contains(&pinned), "pages.yml lacks `{pinned}`");
    }
    // After the API docs are copied in (they replace site/public/api), and
    // before llms.txt's links to the files are checked.
    let text = pages.find("cargo xtask api-text").unwrap();
    assert!(pages.find("cp -r target/doc site/public/api").unwrap() < text);
    assert!(text < pages.find("cargo xtask llms --public").unwrap());
    assert!(ci.contains("cargo xtask api-text --check"));
}

#[test]
fn site_crates_pairs_each_crate_of_api_toml_with_its_check() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let crates = site_crates(&root).unwrap();
    // Not a count: the `sound-give-up` job runs the tests with the sound
    // crates removed from api.toml.
    for Documented { row, entry } in &crates {
        assert_eq!(entry.name.replace('-', "_"), row.name);
    }
    for lib in ["shuyi", "shuyi_core", "shuyi_ui", "shuyi_platform"] {
        assert!(crates.iter().any(|krate| krate.row.name == lib), "{lib}");
    }
    let ui = crates
        .iter()
        .find(|krate| krate.row.name == "shuyi_ui")
        .unwrap();
    assert_eq!(ui.entry.name, "shuyi-ui");
    assert!(ui.row.text.contains("frame"));
    // The repository's own lists agree, as `cargo xtask llms` checks.
    let rows = site_rows(&root).unwrap();
    let packages = engine_packages(&root).unwrap();
    assert_eq!(check_rows(&rows, &packages), Vec::<String>::new());
}

/// A scratch workspace at a folder of its own: each `(folder, manifest)`
/// under `crates/`, and `api.toml` with a row for each of `rows`.
struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str, crates: &[(&str, &str)], rows: &[&str]) -> Self {
        let root =
            std::env::temp_dir().join(format!("xtask-api-rows-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        for (folder, manifest) in crates {
            let dir = root.join("crates").join(folder);
            fs::create_dir_all(&dir).unwrap();
            fs::write(dir.join("Cargo.toml"), manifest).unwrap();
        }
        let mut toml = String::new();
        for row in rows {
            let _ = write!(toml, "[[crate]]\nname = \"{row}\"\ntext = \"words\"\n\n");
        }
        fs::create_dir_all(root.join("site/data")).unwrap();
        fs::write(root.join(API_TOML), toml).unwrap();
        Self(root)
    }

    fn check(&self) -> Vec<String> {
        check_rows(
            &site_rows(&self.0).unwrap(),
            &engine_packages(&self.0).unwrap(),
        )
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

const CORE: (&str, &str) = (
    "core",
    "[package]\nname = \"shuyi-core\"\ndescription = \"The core.\"\n",
);
const APP: (&str, &str) = (
    "app",
    "[package]\nname = \"shuyi-app\"\n\n[lib]\nname = \"shuyi_window\"\n",
);
const GUARD: (&str, &str) = (
    "guard",
    "[package]\nname = \"shuyi-guard\"\npublish = false\n",
);
const HELPER: (&str, &str) = ("helper", "[package]\nname = \"helper\"\n");

#[test]
fn a_rustdoc_name_is_the_lib_name_or_the_package_s_with_underscores() {
    assert_eq!(rustdoc_name("shuyi-alloc-count", None), "shuyi_alloc_count");
    assert_eq!(
        rustdoc_name("shuyi-app", Some("shuyi_window")),
        "shuyi_window"
    );
}

#[test]
fn the_packages_are_the_shuyi_ones_by_rustdoc_name_with_publish_read() {
    let scratch = Scratch::new("packages", &[CORE, APP, GUARD, HELPER], &[]);
    let packages = engine_packages(&scratch.0).unwrap();
    let names: Vec<(&str, &str, bool)> = packages
        .iter()
        .map(|p| (p.name.as_str(), p.lib.as_str(), p.published))
        .collect();
    assert_eq!(
        names,
        [
            ("shuyi-core", "shuyi_core", true),
            ("shuyi-guard", "shuyi_guard", false),
            ("shuyi-app", "shuyi_window", true),
        ]
    );
    assert_eq!(packages[0].description, "The core.");
}

#[test]
fn every_published_package_has_a_row_by_its_rustdoc_name() {
    // Each published package with its row, the unpublished one without:
    // the lists agree.
    let scratch = Scratch::new(
        "agree",
        &[CORE, APP, GUARD, HELPER],
        &["shuyi_core", "shuyi_window"],
    );
    assert_eq!(scratch.check(), Vec::<String>::new());

    // A published package with no row.
    let scratch = Scratch::new("missing", &[CORE, APP], &["shuyi_window"]);
    assert_eq!(
        scratch.check(),
        ["site/data/api.toml has no row for shuyi-core (its API docs, /api/shuyi_core/)"]
    );

    // A row under the package's name, not its library's, names no package,
    // and leaves the package without its row.
    let scratch = Scratch::new("lib-name", &[CORE, APP], &["shuyi_core", "shuyi_app"]);
    assert_eq!(
        scratch.check(),
        [
            "site/data/api.toml has no row for shuyi-app (its API docs, /api/shuyi_window/)",
            "site/data/api.toml: the row shuyi_app names no shuyi package under crates/",
        ]
    );

    // A row naming no package at all.
    let scratch = Scratch::new("stray", &[CORE], &["shuyi_core", "shuyi_gone"]);
    assert_eq!(
        scratch.check(),
        ["site/data/api.toml: the row shuyi_gone names no shuyi package under crates/"]
    );
}

#[test]
fn site_crates_finds_a_crate_by_its_lib_name() {
    let scratch = Scratch::new("site-crates", &[CORE, APP], &["shuyi_window", "shuyi_core"]);
    let crates = site_crates(&scratch.0).unwrap();
    let pairs: Vec<(&str, &str)> = crates
        .iter()
        .map(|krate| (krate.row.name.as_str(), krate.entry.name))
        .collect();
    assert_eq!(
        pairs,
        [("shuyi_window", "shuyi-app"), ("shuyi_core", "shuyi-core")]
    );
    let scratch = Scratch::new("site-crates-stray", &[CORE], &["shuyi_gone"]);
    let error = site_crates(&scratch.0).unwrap_err();
    assert!(
        error.contains("the row shuyi_gone names no shuyi package"),
        "{error}"
    );
}

/// An index of a crate `spelled` with a module `screens` that holds the
/// functions `print_centred` (deprecated when `deprecated`) and
/// `print_centered`, the enum `Rule` with the variant `SharedColour`, and the
/// struct `Rim` with the field `colour`; `print_centred` is re-exported at
/// the root as `old_centre`.
fn spelled(deprecated: bool) -> Index {
    let item = |name: &str, inner: serde_json::Value| {
        serde_json::json!({
            "name": name,
            "docs": null,
            "attrs": [],
            "deprecation": null,
            "inner": inner,
        })
    };
    let mut old = item("print_centred", serde_json::json!({ "function": {} }));
    if deprecated {
        old["deprecation"] =
            serde_json::json!({ "since": null, "note": "renamed `print_centered`" });
    }
    let json = serde_json::json!({
        "root": 0,
        "index": {
            "0": item("spelled", serde_json::json!({ "module": { "items": [1, 6] } })),
            "1": item("screens", serde_json::json!({ "module": { "items": [2, 3, 4, 7] } })),
            "2": old,
            "3": item("print_centered", serde_json::json!({ "function": {} })),
            "4": item("Rule", serde_json::json!({ "enum": { "variants": [5], "impls": [] } })),
            "5": item("SharedColour", serde_json::json!({ "variant": {} })),
            "6": {
                "name": null,
                "inner": { "use": { "id": 2, "name": "old_centre", "is_glob": false } },
            },
            "7": item("Rim", serde_json::json!({ "struct": {
                "kind": { "plain": { "fields": [8] } },
                "impls": [],
            } })),
            "8": item("colour", serde_json::json!({ "struct_field": {} })),
        },
    });
    Index::read(&json.to_string()).unwrap()
}

#[test]
fn the_uk_spellings_are_the_tickets_with_their_us_ones() {
    let uk: Vec<&str> = UK_SPELLINGS.iter().map(|(uk, _)| *uk).collect();
    assert_eq!(
        uk,
        [
            "centre",
            "centred",
            "colour",
            "behaviour",
            "normalise",
            "initialise",
            "favour",
            "licence"
        ]
    );
    for (uk, us) in UK_SPELLINGS {
        assert_eq!(us_name(uk), us);
        assert_eq!(uk_spelling(uk), Some((uk, us)));
    }
    assert!(!uk.contains(&"grey"));
}

#[test]
fn a_uk_spelling_is_found_in_any_case_the_longest_first() {
    assert_eq!(uk_spelling("print_centred"), Some(("centred", "centered")));
    assert_eq!(uk_spelling("centre_x"), Some(("centre", "center")));
    assert_eq!(uk_spelling("SharedColour"), Some(("colour", "color")));
    assert_eq!(uk_spelling("GIF_COLOURS"), Some(("colour", "color")));
    assert_eq!(uk_spelling("print_centered"), None);
    assert_eq!(uk_spelling("grey"), None);
    assert_eq!(uk_spelling(""), None);
}

#[test]
fn the_us_name_keeps_each_words_case() {
    assert_eq!(us_name("print_centred_styled"), "print_centered_styled");
    assert_eq!(us_name("centre_x"), "center_x");
    assert_eq!(us_name("Centred"), "Centered");
    assert_eq!(us_name("SharedColour"), "SharedColor");
    assert_eq!(us_name("GIF_COLOURS"), "GIF_COLORS");
    assert_eq!(us_name("CentreFill"), "CenterFill");
    assert_eq!(us_name("favourite_behaviour"), "favorite_behavior");
    assert_eq!(us_name("print_centered"), "print_centered");
}

#[test]
fn the_spelling_check_names_each_public_uk_name_not_deprecated() {
    let errors = spellings(&[spelled(false)]);
    let named: Vec<&str> = errors
        .iter()
        .map(|e| e.split('`').nth(1).unwrap())
        .collect();
    assert_eq!(
        named,
        [
            "spelled::old_centre",
            "spelled::screens::print_centred",
            "spelled::screens::Rule::SharedColour",
            "spelled::screens::Rim::colour",
        ],
        "{errors:#?}"
    );
    assert!(
        errors[1].contains("holds the UK spelling `centred`"),
        "{}",
        errors[1]
    );
    assert!(
        errors[1].contains("name it `print_centered`"),
        "{}",
        errors[1]
    );
    assert!(errors[1].contains("`#[deprecated]` alias"), "{}", errors[1]);
    assert!(errors[2].contains("name it `SharedColor`"), "{}", errors[2]);
    assert!(errors[3].contains("name it `color`"), "{}", errors[3]);
    assert!(errors[3].contains("a field has no alias"), "{}", errors[3]);
    assert!(
        !errors[3].contains("`#[deprecated]` alias"),
        "{}",
        errors[3]
    );
}

#[test]
fn the_spelling_check_passes_a_deprecated_uk_name() {
    let errors = spellings(&[spelled(true)]);
    let named: Vec<&str> = errors
        .iter()
        .map(|e| e.split('`').nth(1).unwrap())
        .collect();
    // The deprecated function at both its paths is passed; the variant and
    // the field are not deprecated.
    assert_eq!(
        named,
        [
            "spelled::screens::Rule::SharedColour",
            "spelled::screens::Rim::colour",
        ],
        "{errors:#?}"
    );
}

#[test]
fn the_spelling_check_passes_the_fixture_crate() {
    // `Align::Centered` is the US spelling, and `reset` isn't spelled.
    assert_eq!(spellings(&[index()]), Vec::<String>::new());
}
