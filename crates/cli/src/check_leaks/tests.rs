//! `check-leaks`' rules: the cases of the game's own check (game ticket
//! 0157) and of its workflow guard (game tickets 0171 and 0198), on a
//! made-up story.

use std::fs;
use std::path::PathBuf;

use proptest::collection::vec;
use proptest::prelude::*;
use proptest::sample::Index;

use super::*;
use crate::project::AllowedUpload;

/// A script of the made-up story the tests look for.
const SCRIPT: &str = "\
# A comment is never looked for: the lantern swings over the cold water.
@scene made_up
@caption The mill at Underbridge, after dark
@left miller neutral
> The lantern swings over the cold water and nobody says a word.
miller[sad] (quietly): Grind it fine, {n:baker}, the way your mother ground it every winter.
@place mill_yard 3,4
@choice
* earnest: Keep the wheel turning.
  miller: You will see the flour come down like snow from the loft above.
* wry: Let it rot.
@endchoice
@if baker
baker: The river rises every spring and takes the lower field.
@else
> Nobody answers the door at the bottom of the lane tonight.
@endif
@end
";

/// A map of the made-up story.
const MAP: &str = "(\n    name: \"Underbridge\",\n)\n---\n..TT~~~~..::..\n....\n";

fn sources() -> Sources {
    let mut sources = Sources::new(&Leaks::default());
    sources.add_script("private/files/dialogue/made_up.dlg", SCRIPT);
    sources.add_map("private/files/maps/made_up.map", MAP);
    sources
}

/// `(line, source)` of each quote, the source a line of the script.
fn at(found: &[(usize, &str)]) -> Vec<(usize, String)> {
    found
        .iter()
        .map(|&(line, from)| (line, format!("private/files/{from}")))
        .collect()
}

#[test]
fn a_line_wrapped_in_a_text_box_is_found_and_named_by_its_source() {
    let snapshot = "\
┌──────────────────────────────┐
│ The lantern swings over the  │
│ cold water and nobody says a │
│ word.                        │
└──────────────────────────────┘
";
    assert_eq!(
        sources().find(snapshot),
        at(&[(2, "dialogue/made_up.dlg:5")])
    );
}

#[test]
fn a_speech_a_reaction_and_both_parts_of_an_if_are_lines_but_not_a_comment() {
    let sources = sources();
    let speech = "let line = \"the way your mother ground it every winter\";";
    assert_eq!(sources.find(speech), at(&[(1, "dialogue/made_up.dlg:6")]));
    let reaction = "see the flour come down like snow";
    assert_eq!(
        sources.find(reaction),
        at(&[(1, "dialogue/made_up.dlg:10")])
    );
    let then = "the river rises every spring and takes";
    assert_eq!(sources.find(then), at(&[(1, "dialogue/made_up.dlg:14")]));
    let otherwise = "answers the door at the bottom of the lane";
    assert_eq!(
        sources.find(otherwise),
        at(&[(1, "dialogue/made_up.dlg:16")])
    );
    // The comment's words are not, nor the speaker's id and direction run
    // into the line, nor a game's directive.
    assert_eq!(sources.find("a comment is never looked for"), []);
    assert_eq!(sources.find("sad quietly grind it fine the way"), []);
    assert_eq!(sources.find("@place mill_yard 3,4"), []);
}

#[test]
fn a_short_line_a_reply_and_a_caption_are_found_whole_as_written() {
    let sources = sources();
    assert_eq!(
        sources.find("> Keep the wheel turning."),
        at(&[(1, "dialogue/made_up.dlg:9")])
    );
    assert_eq!(
        sources.find("The mill at Underbridge, after dark"),
        at(&[(1, "dialogue/made_up.dlg:3")])
    );
    // A short line in other words, or cased otherwise, is not a quote; nor
    // is a reply of fewer words than `short`.
    assert_eq!(sources.find("keep the wheel turning"), []);
    assert_eq!(sources.find("Keep turning the wheel."), []);
    assert_eq!(sources.find("Let it rot."), []);
}

#[test]
fn a_common_six_word_phrase_is_not_a_quote() {
    // Six words of the narration, in order: one short of `phrase`.
    assert_eq!(sources().find("over the cold water and nobody"), []);
    assert_eq!(
        sources().find("swings over the cold water and nobody"),
        at(&[(1, "dialogue/made_up.dlg:5")])
    );
}

#[test]
fn a_token_splits_a_line_into_parts_looked_for_apart() {
    // "Grind it fine," is short and the token cuts it from the rest.
    assert_eq!(sources().find("Grind it fine, Bob, the way"), []);
}

#[test]
fn a_map_row_is_found_but_not_a_short_or_plain_one() {
    let sources = sources();
    assert_eq!(
        sources.find("let map = \"..TT~~~~..::..\";"),
        at(&[(1, "maps/made_up.map:5")])
    );
    assert_eq!(sources.find("...."), []);
    // The map's header is not a row.
    assert_eq!(sources.find("name: \"Underbridge\","), []);
    // A row of one tile, however long, is not looked for, nor one of two.
    let mut plain = Sources::new(&Leaks::default());
    plain.add_map("m.map", "()\n---\n~~~~~~~~~~~~~~~~\n~~~~~~~~..~~~~~~\n");
    assert!(plain.is_empty());
}

#[test]
fn the_thresholds_come_from_the_rules() {
    let rules = Leaks {
        phrase: 5,
        short: 2,
        row: 4,
        ..Leaks::default()
    };
    let mut sources = Sources::new(&rules);
    sources.add_script("a.dlg", SCRIPT);
    sources.add_map("a.map", "()\n---\n.T~.\n");
    assert_eq!(
        sources.find("cold water and nobody says"),
        [(1, "a.dlg:5".to_owned())]
    );
    assert_eq!(sources.find("Let it rot."), [(1, "a.dlg:11".to_owned())]);
    assert_eq!(sources.find(".T~."), [(1, "a.map:3".to_owned())]);
}

#[test]
fn a_made_up_line_is_not_found() {
    let other = "The lantern swings over the warm water and everybody sings.";
    assert_eq!(sources().find(other), []);
}

#[test]
fn the_tickets_and_the_checkout_are_not_searched_but_a_readme_is() {
    let rules = Leaks::default();
    assert!(!searched("tickets/open/0160-x.md", &rules, "private"));
    assert!(!searched("private/files/a.dlg", &rules, "private"));
    for path in [
        "tickets/README.md",
        "crates/game/files/dialogue/made_up.dlg",
        "crates/game/tests/snapshots/x.snap",
        "docs/story.md",
        "privateer.md",
    ] {
        assert!(searched(path, &rules, "private"), "{path}");
    }
    let none = Leaks {
        unsearched: Vec::new(),
        ..Leaks::default()
    };
    assert!(searched("tickets/open/0160-x.md", &none, "private"));
}

/// A folder of `files` under the system's temp folder.
fn folder(name: &str, files: &[(&str, &str)]) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("shuyi-leaks-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    for (path, text) in files {
        let path = dir.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    dir
}

/// The private files of the template's games.
fn private() -> PrivateAssets {
    PrivateAssets {
        checkout: "private".to_owned(),
        folders: vec!["files".to_owned(), "docs".to_owned()],
        ..PrivateAssets::default()
    }
}

#[test]
fn the_sources_are_every_script_and_map_under_the_checkouts_folders() {
    let root = folder(
        "sources",
        &[
            (
                "crates/game/files/dialogue/made_up.dlg",
                "@scene a\n> Public words only here for the placeholder scene.\n@end\n",
            ),
            ("private/files/dialogue/made_up.dlg", SCRIPT),
            (
                "private/docs/drafts/old.dlg",
                "@scene b\n> An old draft line that never made it into the game.\n@end\n",
            ),
            ("private/files/maps/deep/made_up.map", MAP),
            (
                "private/library/pack.dlg",
                "@scene c\n> A bought pack is not in the checkout's folders at all.\n@end\n",
            ),
            (
                "private/files/notes.txt",
                "The lantern swings over the cold water and nobody says a word.",
            ),
            (
                "docs/notes.md",
                "nobody says a word.\nThe lantern swings over the cold water and\nan old draft line that never made it\n",
            ),
            (
                "README.md",
                "..TT~~~~..::..\nPublic words only here for the placeholder scene.\n",
            ),
        ],
    );
    let sources = Sources::read(&root, &private()).unwrap();
    let tracked = ["docs/notes.md", "README.md"].map(str::to_owned);
    assert_eq!(
        quotes(&root, &tracked, &sources),
        [
            "docs/notes.md:2 quotes private/files/dialogue/made_up.dlg:5",
            "docs/notes.md:3 quotes private/docs/drafts/old.dlg:2",
            "README.md:1 quotes private/files/maps/deep/made_up.map:5",
        ]
    );
    // Without the checkout there is nothing to look for.
    fs::remove_dir_all(root.join("private")).unwrap();
    assert!(Sources::read(&root, &private()).unwrap().is_empty());
    fs::remove_dir_all(&root).unwrap();
}

const PACK: &str = r#"[(key: "a.one", source: "One", text: "Un"),
(key: "a.two", source: "x", text: "The miller grinds the winter flour at {n:count} stones before dawn.")]"#;

#[test]
fn a_packs_nested_strings_and_a_tables_are_read_and_a_key_is_not() {
    let root = folder(
        "tables",
        &[
            ("private/files/lang/en/ui.ron", PACK),
            (
                "private/files/data/cards.json",
                r#"{"cards": [{"name": "Ember", "flavor": "A spark remembers the whole forest it came from."}]}"#,
            ),
            (
                "private/files/data/items.csv",
                "id,text\n1,\"The brass key turns slowly, then the door gives way.\"\n",
            ),
            (
                "private/files/data/skipped.txt",
                "Not named by any glob in the rules at all, so never read.",
            ),
            (
                "README.md",
                "x\nthe miller grinds the winter flour at\na spark remembers the whole forest it came from\nthe brass key turns slowly, then the door gives way\nnot named by any glob in the rules at all so never read\n",
            ),
        ],
    );
    let mut with = private();
    with.leaks.text = vec!["files/data/*.json".to_owned(), "**/items.csv".to_owned()];
    let sources = Sources::read(&root, &with).unwrap();
    let tracked = ["README.md".to_owned()];
    assert_eq!(
        quotes(&root, &tracked, &sources),
        [
            "README.md:2 quotes private/files/lang/en/ui.ron",
            "README.md:3 quotes private/files/data/cards.json",
            "README.md:4 quotes private/files/data/items.csv",
        ]
    );
    // Without the globs the tables aren't read, the pack still is.
    let plain = Sources::read(&root, &private()).unwrap();
    assert_eq!(
        quotes(&root, &tracked, &plain),
        ["README.md:2 quotes private/files/lang/en/ui.ron"]
    );
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn a_table_that_does_not_read_is_an_error_naming_the_file_only() {
    let root = folder(
        "badtable",
        &[("private/files/data/t.json", "{ oops secret")],
    );
    let mut with = private();
    with.leaks.text = vec!["files/data/*".to_owned()];
    let error = Sources::read(&root, &with).unwrap_err();
    assert_eq!(
        error,
        "can't read private/files/data/t.json: not a JSON file"
    );
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn globs_match_a_name_within_a_folder_and_stars_across_folders() {
    assert!(glob_matches("files/*.json", "files/a.json"));
    assert!(!glob_matches("files/*.json", "files/x/a.json"));
    assert!(glob_matches("**/a.csv", "a.csv"));
    assert!(glob_matches("**/a.csv", "x/y/a.csv"));
    assert!(glob_matches("files/**", "files/x/y.ron"));
    assert!(glob_matches("f?les/a.*", "files/a.ron"));
    assert!(!glob_matches("files/a.ron", "files/b.ron"));
}

#[test]
fn a_byte_equal_copy_fails_by_both_paths_but_not_under_the_floor() {
    let big = "p".repeat(300);
    let small = "tiny license";
    let root = folder(
        "copies",
        &[
            ("private/files/art/sheet.png", &big),
            ("private/files/LICENSE", small),
            ("private/files/art/other.png", &"q".repeat(300)),
            ("assets/sheet_copy.png", &big),
            ("assets/different.png", &"r".repeat(300)),
            ("LICENSE", small),
        ],
    );
    let tracked: Vec<String> = ["assets/sheet_copy.png", "assets/different.png", "LICENSE"]
        .map(str::to_owned)
        .to_vec();
    assert_eq!(
        copies(&root, &tracked, &private()).unwrap(),
        ["assets/sheet_copy.png is byte-equal to private/files/art/sheet.png"]
    );
    fs::remove_dir_all(&root).unwrap();
}

const HEAD: &str = "name: Made up\non:\n  push:\njobs:\n";

/// A job with the private files and `steps` after them.
fn job(name: &str, steps: &str) -> String {
    format!(
        "  {name}:\n    runs-on: ubuntu-latest\n    steps:\n      \
         - uses: actions/checkout@abc # v1\n      \
         - name: The private files\n        \
         if: hashFiles('.github/actions/private-files/action.yml') != ''\n        \
         uses: ./.github/actions/private-files\n{steps}"
    )
}

/// A job with the private files and one rust-cache step `with` it.
fn cached(with: &str) -> String {
    let with = if with.is_empty() {
        String::new()
    } else {
        format!("        with:\n          {with}\n")
    };
    format!(
        "{HEAD}{}",
        job(
            "build",
            &format!("      - uses: Swatinem/rust-cache@abc # v2\n{with}")
        )
    )
}

fn check(file: &str, text: &str, rules: &Leaks) -> Vec<String> {
    check_workflow(file, text, rules).unwrap()
}

#[test]
fn a_rust_cache_passes_only_with_cache_targets_or_save_if_false() {
    let rules = Leaks::default();
    let fails = |with: &str| check("ci.yml", &cached(with), &rules);
    let problems = fails("");
    assert_eq!(
        problems,
        ["\
.github/workflows/ci.yml: job `build`: step 3 (Swatinem/rust-cache) caches target/: rust-cache \
needs `cache-targets: false`, or `save-if: false` to only restore what a job without the \
private files saved"]
    );
    for passes in [
        "cache-targets: false",
        "cache-targets: \"false\"",
        "save-if: false",
        "save-if: 'false'",
        // The template's guard, false wherever the action is.
        "cache-targets: ${{ hashFiles('.github/actions/private-files/action.yml') == '' }}",
    ] {
        assert_eq!(fails(passes), Vec::<String>::new(), "{passes}");
    }
    for still_fails in [
        "cache-targets: true",
        "save-if: true",
        "save-if: ${{ github.ref == 'refs/heads/main' }}",
        "cache-targets: ${{ hashFiles('.github/actions/private-files/action.yml') != '' }}",
    ] {
        assert_eq!(fails(still_fails).len(), 1, "{still_fails}");
    }
    // The two crates' switches leave `target/` saved, and its cleaning
    // misses folders such as `target/doc/` (game ticket 0171).
    let pair = "cache-workspace-crates: \"false\"\n          cache-all-crates: \"false\"";
    assert_eq!(fails(pair).len(), 1);
}

#[test]
fn a_job_without_the_private_files_and_a_step_that_never_runs_pass() {
    let rules = Leaks::default();
    let public = format!(
        "{HEAD}  public:\n    runs-on: ubuntu-latest\n    steps:\n      \
         - uses: Swatinem/rust-cache@abc # v2\n      \
         - uses: actions/upload-artifact@abc\n        with:\n          \
         path: target/release/x\n"
    );
    assert_eq!(check("ci.yml", &public, &rules), Vec::<String>::new());
    let guarded = format!(
        "{HEAD}{}",
        job(
            "build",
            "      - uses: actions/upload-artifact@abc\n        \
             if: ${{ hashFiles('.github/actions/private-files/action.yml') == '' && true }}\n        \
             with:\n          path: target/release/x\n"
        )
    );
    assert_eq!(check("ci.yml", &guarded, &rules), Vec::<String>::new());
    // With `||`, it may run.
    let either = guarded.replace("&& true", "|| true");
    assert_eq!(check("ci.yml", &either, &rules).len(), 1);
}

#[test]
fn caching_target_or_an_upload_fails_but_an_allowed_upload_passes() {
    let text = format!(
        "{HEAD}{}",
        job(
            "package",
            "      - uses: actions/cache@abc\n        with:\n          \
             path: |\n            ~/.cargo/registry\n            target\n          \
             key: k\n      \
             - uses: actions/cache/restore@abc\n        with:\n          \
             path: target\n          key: k\n      \
             - uses: actions/cache@abc\n        with:\n          \
             path: ~/.cargo/registry\n          key: k\n      \
             - name: The package\n        uses: actions/upload-artifact@abc\n        with:\n          \
             name: package-linux\n          path: dist/export/linux/*.zip\n"
        )
    );
    let rules = Leaks::default();
    let problems = check("export.yml", &text, &rules);
    assert_eq!(problems.len(), 2, "{problems:#?}");
    assert!(
        problems[0].starts_with(".github/workflows/export.yml: job `package`: step 3 (actions/cache) caches a `target` folder"),
        "{}",
        problems[0]
    );
    assert!(
        problems[1].starts_with(
            ".github/workflows/export.yml: job `package`: step 6 (The package) uploads an artifact"
        ),
        "{}",
        problems[1]
    );
    let allow = |workflow: &str, job: &str, artifact: &str| Leaks {
        uploads: vec![AllowedUpload {
            workflow: workflow.to_owned(),
            job: job.to_owned(),
            artifact: artifact.to_owned(),
        }],
        ..Leaks::default()
    };
    // Allowed by its name or one of its paths, only where it is.
    for allowed in [
        allow("export.yml", "package", "package-linux"),
        allow("export.yml", "package", "dist/export/linux/*.zip"),
    ] {
        assert_eq!(check("export.yml", &text, &allowed).len(), 1);
    }
    for elsewhere in [
        allow("ci.yml", "package", "package-linux"),
        allow("export.yml", "build", "package-linux"),
        allow("export.yml", "package", "package-web"),
    ] {
        assert_eq!(check("export.yml", &text, &elsewhere).len(), 2);
    }
}

#[test]
fn the_private_files_action_is_the_rules() {
    let text = cached("").replace(
        "./.github/actions/private-files",
        "./.github/actions/private-assets",
    );
    assert_eq!(
        check("ci.yml", &text, &Leaks::default()),
        Vec::<String>::new()
    );
    let theirs = Leaks {
        action: "./.github/actions/private-assets/".to_owned(),
        ..Leaks::default()
    };
    assert_eq!(check("ci.yml", &text, &theirs).len(), 1);
    // Their guard names their action.
    let guarded = text.replace(
        "      - uses: Swatinem/rust-cache@abc # v2\n",
        "      - uses: Swatinem/rust-cache@abc # v2\n        with:\n          \
         cache-targets: ${{ hashFiles('.github/actions/private-assets/action.yml') == '' }}\n",
    );
    assert_eq!(check("ci.yml", &guarded, &theirs), Vec::<String>::new());
}

#[test]
fn a_workflow_that_isnt_yaml_is_an_error() {
    let error = check_workflow("ci.yml", "jobs: [", &Leaks::default()).unwrap_err();
    assert!(error.starts_with(".github/workflows/ci.yml: "), "{error}");
}

/// The template's workflows, as a game with private files has them: every
/// file of its parts' `.github/workflows/`.
fn template_workflows() -> Vec<(String, String)> {
    let template = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../templates/shuyi-default");
    let mut out = Vec::new();
    for part in ["base", "private-files", "stages/top-down-grid"] {
        let dir = template.join(part).join(WORKFLOWS);
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries {
            let path = entry.unwrap().path();
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            out.push((name, fs::read_to_string(&path).unwrap()));
        }
    }
    assert!(out.iter().any(|(name, _)| name == "ci.yml"), "{out:?}");
    out
}

/// The `leaks` part of the template's private files' `shuyi.ron`.
fn template_rules() -> Leaks {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../templates/shuyi-default/private-files/shuyi.ron");
    let text = fs::read_to_string(path)
        .unwrap()
        .replace("{{private_url}}", "https://github.com/someone/private")
        .replace("{{name}}", "Game");
    let config = crate::project::Config::parse(&text).unwrap();
    config.private_assets.unwrap().leaks
}

#[test]
fn the_templates_workflows_pass_with_its_rules() {
    let rules = template_rules();
    for (file, text) in template_workflows() {
        assert_eq!(check(&file, &text, &rules), Vec::<String>::new(), "{file}");
    }
    // Without its allowed uploads, its export's two uploads fail: the check
    // reads the template's jobs.
    let bare = Leaks::default();
    let export = template_workflows()
        .into_iter()
        .find(|(file, _)| file == "export.yml")
        .unwrap();
    assert_eq!(check(&export.0, &export.1, &bare).len(), 2);
}

/// The cases of the game's workflow guard (`crates/xtask/src/workflow_guard.rs`,
/// game tickets 0171 and 0198), with the game's action.
#[test]
fn the_games_rust_cache_cases() {
    let rules = Leaks {
        action: "./.github/actions/private-assets".to_owned(),
        ..Leaks::default()
    };
    let theirs = |name: &str, steps: &str| {
        job(name, steps).replace(
            ".github/actions/private-files",
            ".github/actions/private-assets",
        )
    };
    // Each keeps `target/` and saves it, on main at least.
    let saves = [
        "shared-key: deps-test\n          save-if: ${{ github.ref == 'refs/heads/main' }}\n",
        "shared-key: deps-test\n          save-if: true\n",
        "shared-key: deps-test\n",
        "cache-workspace-crates: \"false\"\n          cache-all-crates: \"false\"\n",
        "cache-targets: true\n          save-if: \"true\"\n",
    ];
    for with in saves {
        let step =
            format!("      - uses: Swatinem/rust-cache@abc # v2\n        with:\n          {with}");
        let text = format!("{HEAD}{}", theirs("test", &step));
        let problems = check("ci.yml", &text, &rules);
        assert_eq!(problems.len(), 1, "{with}: {problems:#?}");
        assert!(problems[0].contains("`save-if: false`"), "{}", problems[0]);
        // The same step in a job without the private files saves freely:
        // the game's `deps-cache`.
        let public = format!("{HEAD}  deps-cache:\n    runs-on: ubuntu-latest\n    steps:\n{step}");
        assert_eq!(
            check("ci.yml", &public, &rules),
            Vec::<String>::new(),
            "{with}"
        );
    }
    // Its `test` and `bench` jobs: restore only, or no target at all, with a
    // comment among the inputs.
    let text = format!(
        "{HEAD}{}{}",
        theirs(
            "test",
            "      - uses: Swatinem/rust-cache@abc # v2\n        with:\n          \
             shared-key: deps-test\n          save-if: false\n"
        ),
        theirs(
            "bench",
            "      - uses: Swatinem/rust-cache@abc # v2\n        with:\n          \
             # a comment\n          cache-targets: false\n"
        ),
    );
    assert_eq!(check("ci.yml", &text, &rules), Vec::<String>::new());
}

#[test]
fn every_upload_of_a_job_with_the_private_files_fails_unless_allowed() {
    // The game's guard read only uploads under `target/` and `dist/`: any
    // upload of such a job may hold a build, so each is named here.
    let text = format!(
        "{HEAD}{}",
        job(
            "build",
            "      - uses: actions/upload-artifact@abc\n        with:\n          \
             name: x\n          path: target/release/x\n      \
             - uses: actions/upload-artifact@abc\n        with:\n          \
             path: |\n            reports/\n            dist/export/web\n      \
             - uses: actions/upload-pages-artifact@abc\n        with:\n          \
             path: dist/export/web\n      \
             - uses: Actions/Cache@abc\n        with:\n          \
             path: |\n            ~/.cargo/registry\n            target\n          \
             key: k\n"
        )
    );
    let problems = check("ci.yml", &text, &Leaks::default());
    assert_eq!(problems.len(), 4, "{problems:#?}");
    assert!(problems[0].contains("step 3 (actions/upload-artifact) uploads"));
    assert!(problems[1].contains("step 4 (actions/upload-artifact) uploads"));
    assert!(problems[2].contains("step 5 (actions/upload-pages-artifact) uploads"));
    // An action's name is read without its case, as GitHub reads it.
    assert!(problems[3].contains("step 6 (Actions/Cache) caches a `target` folder"));
    // A page allowed by one of its paths.
    let pages = Leaks {
        uploads: vec![AllowedUpload {
            workflow: "ci.yml".to_owned(),
            job: "build".to_owned(),
            artifact: "dist/export/web".to_owned(),
        }],
        ..Leaks::default()
    };
    let left = check("ci.yml", &text, &pages);
    assert_eq!(left.len(), 2, "{left:#?}");
    assert!(left[0].contains("step 3"), "{}", left[0]);
    assert!(left[1].contains("step 6"), "{}", left[1]);
}

#[test]
fn the_workflows_folder_is_read_whole() {
    // No folder: nothing read.
    let root = folder("no-workflows", &[("README.md", "")]);
    assert_eq!(
        workflows(&root, &Leaks::default()).unwrap(),
        Workflows::default()
    );
    fs::remove_dir_all(&root).unwrap();
    let (fails, passes) = (cached(""), cached("save-if: false"));
    let root = folder(
        "workflows",
        &[
            (".github/workflows/a.yml", &fails),
            (".github/workflows/b.yaml", &passes),
            (".github/workflows/notes.md", "jobs: ["),
        ],
    );
    let dir = root.join(WORKFLOWS);
    let read = workflows(&root, &Leaks::default()).unwrap();
    assert_eq!((read.files, read.jobs), (2, 2));
    let problems = read.problems;
    assert_eq!(problems.len(), 1, "{problems:#?}");
    assert!(
        problems[0].starts_with(".github/workflows/a.yml: "),
        "{}",
        problems[0]
    );
    fs::write(dir.join("c.yml"), "jobs: [").unwrap();
    assert!(workflows(&root, &Leaks::default()).is_err());
    fs::remove_dir_all(&root).unwrap();
}

/// [`Sources::find`] as it was before the one pass, the slow answer: every
/// run of words copied to be looked up, and every line asked for each short
/// line and map row in turn.
fn slow_find(sources: &Sources, text: &str) -> Vec<(usize, String)> {
    let mut first: BTreeMap<&str, usize> = BTreeMap::new();
    let mut tokens = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let line = line.replace('\u{2019}', "'").to_lowercase();
        let runs = line.split(|c: char| !(c.is_alphanumeric() || c == '\''));
        for word in runs.map(|w| w.trim_matches('\'')).filter(|w| !w.is_empty()) {
            tokens.push((index + 1, word.to_owned()));
        }
    }
    let mut quotes = Vec::new();
    for run in tokens.windows(sources.phrase) {
        let words: Vec<&str> = run.iter().map(|(_, w)| w.as_str()).collect();
        if let Some(from) = sources.phrases.get(&words.join(" ")) {
            quotes.push((from, run[0].0));
        }
    }
    for (index, line) in text.lines().enumerate() {
        let whole = sources.shorts.iter().chain(&sources.rows);
        for (_, from) in whole.filter(|(said, _)| line.contains(said.as_str())) {
            quotes.push((from, index + 1));
        }
    }
    for (from, line) in quotes {
        let at = first.entry(from).or_insert(line);
        *at = (*at).min(line);
    }
    let mut found: Vec<(usize, String)> = first
        .into_iter()
        .map(|(from, line)| (line, from.to_owned()))
        .collect();
    found.sort();
    found
}

#[test]
fn rows_that_overlap_and_one_inside_another_are_each_found() {
    let rules = Leaks {
        row: 4,
        ..Leaks::default()
    };
    let mut sources = Sources::new(&rules);
    sources.add_map("m.map", "()\n---\n.T~#\nT~#=\n.T~#=+\n");
    let found = [1, 2, 3].map(|row| (2, format!("m.map:{}", row + 2)));
    assert_eq!(sources.find("a\n.T~#=+"), found);
    assert_eq!(sources.find(".T~"), []);
}

#[test]
fn a_row_at_a_lines_start_or_end_is_found_and_one_across_lines_is_not() {
    let rules = Leaks {
        row: 4,
        ..Leaks::default()
    };
    let mut sources = Sources::new(&rules);
    sources.add_map("m.map", "()\n---\n.T~#\n");
    let from = || "m.map:3".to_owned();
    assert_eq!(sources.find(".T~# and after"), [(1, from())]);
    assert_eq!(sources.find("x\r\nbefore .T~#\r\n.T~#"), [(2, from())]);
    assert_eq!(sources.find(".T\n~#"), []);
}

#[test]
fn rows_that_start_alike_past_eight_bytes_are_told_apart() {
    let mut sources = Sources::new(&Leaks::default());
    sources.add_map(
        "m.map",
        "()\n---\n..........T~.#\n..........T~\n..........~T\n",
    );
    let found = |rows: &[usize]| -> Vec<(usize, String)> {
        rows.iter().map(|row| (1, format!("m.map:{row}"))).collect()
    };
    assert_eq!(sources.find("x..........T~.#x"), found(&[3, 4]));
    assert_eq!(sources.find("..........~T"), found(&[5]));
    assert_eq!(sources.find("..........T."), []);
}

#[test]
fn letters_of_more_than_one_byte_are_found_whole_and_as_words() {
    let rules = Leaks {
        phrase: 3,
        short: 2,
        row: 3,
        ..Leaks::default()
    };
    let mut sources = Sources::new(&rules);
    sources.add_string("short", "Ça brûle");
    sources.add_string("long", "L’été très chaud");
    sources.add_map("m.map", "()\n---\n≈▲·≈\n");
    assert_eq!(sources.find("é≈▲·≈é"), [(1, "m.map:3".to_owned())]);
    assert_eq!(sources.find("« Ça brûle »"), [(1, "short".to_owned())]);
    assert_eq!(
        sources.find("ω\nL'ÉTÉ,\ntrès CHAUD"),
        [(2, "long".to_owned())]
    );
}

#[test]
fn a_source_added_after_a_search_is_looked_for() {
    let mut sources = sources();
    assert_eq!(sources.find("one two three four"), []);
    sources.add_string("later", "one two three four");
    assert_eq!(
        sources.find("one two three four"),
        [(1, "later".to_owned())]
    );
    sources.add_map("m.map", "()\n---\n.T~#.T~#.T~#\n");
    assert_eq!(sources.find(".T~#.T~#.T~#"), [(1, "m.map:3".to_owned())]);
}

/// Text of few letters, so that lines overlap and hold one another, with
/// breaks, apostrophes, tokens and letters of more than one byte.
const SOUP: &str = "([abAÉ~.'’ ]|\r|\n|\\{t\\}|≈){0,24}";

proptest! {
    #[test]
    fn the_one_pass_gives_exactly_the_slow_answer(
        phrase in 1_usize..5,
        short in 1_usize..4,
        row in 1_usize..5,
        lines in vec(SOUP, 0..8),
        maps in vec(SOUP, 0..3),
        noise in vec(SOUP, 0..6),
        quoted in vec(any::<Index>(), 0..6),
    ) {
        let rules = Leaks { phrase, short, row, ..Leaks::default() };
        let mut sources = Sources::new(&rules);
        for (n, line) in lines.iter().enumerate() {
            sources.add_string(&format!("s{n}"), line);
        }
        for (n, map) in maps.iter().enumerate() {
            sources.add_map(&format!("m{n}"), &format!("()\n---\n{map}"));
        }
        // The text is noise with pieces of the sources through it.
        let mut text = noise;
        let said: Vec<&String> = lines.iter().chain(&maps).collect();
        for index in quoted {
            if !said.is_empty() {
                let at = index.index(text.len() + 1);
                text.insert(at, (*index.get(&said)).clone());
            }
        }
        let text = text.concat();
        prop_assert_eq!(sources.find(&text), slow_find(&sources, &text));
    }
}
