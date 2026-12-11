use super::*;

/// A root manifest like the repository's: members, inherited fields, path
/// dependencies, lints and a patch.
const ROOT: &str = r#"[workspace]
members = ["crates/*", "examples/*"]
resolver = "3"

[workspace.package]
version = "0.1.0"
edition = "2024"

[workspace.dependencies]
# An engine crate.
shuyi-core = { path = "crates/core", version = "=0.1.0", default-features = false }
serde = { version = "1", default-features = false }

[patch.crates-io]
held-sys = { path = "tools/held-sys" }

[workspace.lints.rust]
missing_docs = "warn"
"#;

/// A crate's manifest, with a feature to leave out.
const CRATE: &str = r#"[package]
name = "shuyi-thing"
version.workspace = true

[package.metadata.docs.rs]
features = ["one", "two"]
rustdoc-args = ["--cfg", "docsrs"]
targets = ["x86_64-unknown-linux-gnu"]

[lints]
workspace = true

[features]
default = ["one"]
one = ["dep:shared"]
two = []
# The feature to leave out.
other-backend = ["dep:mixer", "dep:output", "dep:shared", "dep:plain"]

[dependencies]
shuyi-core.workspace = true
shared = { version = "1", optional = true }
mixer = { version = "1", optional = true }
plain = "1"

[target.'cfg(windows)'.dependencies]
output = { version = "1", optional = true }
winthing = "1"

[dev-dependencies]
mixer = { path = "../mixer" }
"#;

fn parsed(text: &str) -> DocumentMut {
    text.parse().unwrap()
}

#[test]
fn a_crates_copy_is_a_workspace_of_its_own_with_its_paths_from_its_folder() {
    let own = parsed(&own_root(CRATE, ROOT, "crates/thing", &[]).unwrap());
    let workspace = own["workspace"].as_table().unwrap();
    assert!(workspace.get("members").is_none(), "{workspace}");
    assert_eq!(workspace["resolver"].as_str(), Some("3"));
    assert_eq!(workspace["package"]["version"].as_str(), Some("0.1.0"));
    assert_eq!(
        workspace["dependencies"]["shuyi-core"]["path"].as_str(),
        Some("../../crates/core")
    );
    assert_eq!(
        workspace["dependencies"]["shuyi-core"]["version"].as_str(),
        Some("=0.1.0")
    );
    assert!(workspace["dependencies"]["serde"].get("path").is_none());
    assert_eq!(
        workspace["lints"]["rust"]["missing_docs"].as_str(),
        Some("warn")
    );
    // The patch is the root's, never the crate's.
    assert!(own.get("patch").is_none());
    // The rest of the crate's manifest is as it was, its comments too.
    assert_eq!(
        own["features"]["other-backend"].as_array().unwrap().len(),
        4
    );
    assert!(own.to_string().contains("# The feature to leave out."));
    // A folder one deeper climbs one more.
    let deeper = parsed(&own_root(CRATE, ROOT, "crates/embed/fixture", &[]).unwrap());
    assert_eq!(
        deeper["workspace"]["dependencies"]["shuyi-core"]["path"].as_str(),
        Some("../../../crates/core")
    );
}

#[test]
fn a_left_out_feature_is_empty_and_its_own_dependencies_go() {
    let own = parsed(&own_root(CRATE, ROOT, "crates/thing", &["other-backend"]).unwrap());
    let features = own["features"].as_table().unwrap();
    // Still declared, so its `cfg` is no unknown one; it turns nothing on.
    assert_eq!(features["other-backend"].as_array().unwrap().len(), 0);
    assert_eq!(features["one"].as_array().unwrap().len(), 1);
    let dependencies = own["dependencies"].as_table().unwrap();
    // Named by it alone, and optional: gone, from every table of normal
    // dependencies.
    assert!(dependencies.get("mixer").is_none());
    assert!(
        own["target"]["cfg(windows)"]["dependencies"]
            .get("output")
            .is_none()
    );
    // Named by another feature too, or not optional: kept.
    assert!(dependencies.get("shared").is_some());
    assert!(dependencies.get("plain").is_some());
    assert!(
        own["target"]["cfg(windows)"]["dependencies"]
            .get("winthing")
            .is_some()
    );
    // A dev-dependency of the same name is no optional one.
    assert!(own["dev-dependencies"].get("mixer").is_some());
}

#[test]
fn leaving_out_a_feature_the_crate_lacks_fails() {
    let error = own_root(CRATE, ROOT, "crates/thing", &["gone"]).unwrap_err();
    assert!(error.contains("no feature `gone`"), "{error}");
    let error = own_root("[package]\nname = \"x\"\n", ROOT, "crates/x", &["gone"]).unwrap_err();
    assert!(error.contains("no `[features]`"), "{error}");
}

#[test]
fn the_root_loses_its_patch_and_keeps_the_rest() {
    let root = parsed(&without_patch(ROOT).unwrap());
    assert!(root.get("patch").is_none());
    assert!(root["workspace"].get("members").is_some());
    let kept = "[workspace]\n\n[patch.crates-io]\na = \"1\"\n\n[patch.other]\nb = \"1\"\n";
    let kept = parsed(&without_patch(kept).unwrap());
    assert!(kept["patch"].get("crates-io").is_none());
    assert!(kept["patch"].get("other").is_some());
}

#[test]
fn the_docs_rs_table_is_read_and_a_missing_one_is_none() {
    assert_eq!(
        table(CRATE).unwrap(),
        Some(DocsRs {
            features: vec!["one".into(), "two".into()],
            rustdoc_args: vec!["--cfg".into(), "docsrs".into()],
            targets: vec!["x86_64-unknown-linux-gnu".into()],
            no_default_features: false,
        })
    );
    let alone = "[package.metadata.docs.rs]\nno-default-features = true\n";
    assert!(table(alone).unwrap().unwrap().no_default_features);
    let wrong = "[package.metadata.docs.rs]\nno-default-features = \"yes\"\n";
    assert!(table(wrong).unwrap_err().contains("no boolean"));
    assert_eq!(table("[package]\nname = \"x\"\n").unwrap(), None);
    let metadata_only = "[package]\nname = \"x\"\n\n[package.metadata.shuyi]\nkind = 1\n";
    assert_eq!(table(metadata_only).unwrap(), None);
    let empty = "[package.metadata.docs.rs]\n";
    assert_eq!(table(empty).unwrap(), Some(DocsRs::default()));
    let wrong = "[package.metadata.docs.rs]\nfeatures = \"one\"\n";
    assert!(table(wrong).unwrap_err().contains("`features` is no array"));
    let wrong = "[package.metadata.docs.rs]\nfeatures = [1]\n";
    assert!(table(wrong).unwrap_err().contains("no string"));
}

/// What `nightly-2026-08-16` writes on an item's page: plural even for one
/// feature, and singular on another.
#[test]
fn a_label_is_found_in_either_number() {
    let plural = r#"<span class="item-info"><div class="stab portability">Available on <strong>crate features <code>harness</code></strong> only.</div></span>"#;
    let singular = r#"<div class="stab portability">Available on <strong>crate feature <code>harness</code></strong> only.</div>"#;
    assert!(has_label(plural, "harness"));
    assert!(has_label(singular, "harness"));
    assert!(!has_label(plural, "link"));
    // A label that ends before the feature is named isn't its.
    let other = r#"<div class="stab portability">Available on <strong>crate feature <code>std</code></strong> only.</div><code>harness</code>"#;
    assert!(!has_label(other, "harness"));
    // The name in the page's text, but in no label.
    assert!(!has_label(
        "<p>the <code>harness</code> feature</p>",
        "harness"
    ));
}

#[test]
fn the_first_error_is_kept() {
    let stderr = "\
 Documenting shuyi-ui v0.1.0
error: public documentation for `PIECE` links to private item `PIECE_RGB`
   --> src/toy/grid.rs:102:7
    |
    = note: `-D rustdoc::private-intra-doc-links` implied by `-D warnings`

error: unresolved link to `reference`
   --> src/frame/onebit.rs:32:7

error: could not document `shuyi-ui`
";
    let first = first_error(stderr);
    assert!(
        first.starts_with("error: public documentation for `PIECE`"),
        "{first}"
    );
    assert!(first.contains("implied by `-D warnings`"), "{first}");
    assert!(!first.contains("reference"), "{first}");
    // Nothing called an error: what it printed last.
    assert_eq!(first_error("a\nb\n"), "a\nb");
    let long = (0..30)
        .map(|n| format!("line {n}"))
        .collect::<Vec<_>>()
        .join("\n");
    assert!(first_error(&long).starts_with("line 10\n"));
}

#[test]
fn the_features_flag_names_every_crates_list() {
    let lists = vec![
        (
            "shuyi-core".to_owned(),
            vec!["std".to_owned(), "toy".to_owned()],
        ),
        ("shuyi-playdate".to_owned(), Vec::new()),
        ("shuyi-net".to_owned(), vec!["testing".to_owned()]),
    ];
    assert_eq!(
        features_flag(&lists),
        "shuyi-core/std,shuyi-core/toy,shuyi-net/testing"
    );
    // The repository's: every crate's docs.rs list, which is its API list.
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let flag = workspace_features(&root).unwrap();
    let expected: Vec<String> = API_CRATES
        .iter()
        .flat_map(|krate| {
            let crate::api::Features::Only(features) = krate.features;
            features.iter().map(|f| format!("{}/{f}", krate.name))
        })
        .collect();
    assert_eq!(flag, expected.join(","));
    for wanted in ["shuyi-platform/harness", "shuyi/script"] {
        assert!(flag.split(',').any(|f| f == wanted), "{wanted} in {flag}");
    }
}

#[test]
fn the_options_are_crates_or_the_features_flag() {
    let args = |list: &[&str]| list.iter().map(|a| (*a).to_owned()).collect::<Vec<_>>();
    assert_eq!(Options::parse(&[]), Some(Options::default()));
    assert_eq!(
        Options::parse(&args(&["shuyi-core", "shuyi-ui"])),
        Some(Options {
            crates: args(&["shuyi-core", "shuyi-ui"]),
            features_flag: false,
        })
    );
    assert_eq!(
        Options::parse(&args(&["--features-flag"])),
        Some(Options {
            crates: Vec::new(),
            features_flag: true,
        })
    );
    assert_eq!(
        Options::parse(&args(&["--features-flag", "shuyi-core"])),
        None
    );
    assert_eq!(Options::parse(&args(&["--other"])), None);
}

#[test]
fn a_crate_not_in_the_catalog_is_refused() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let error = chosen(&root, &["shuyi-gone".to_owned()]).unwrap_err();
    assert!(
        error.contains("`shuyi-gone` is no crate of `API_CRATES`"),
        "{error}"
    );
    let one = chosen(&root, &["shuyi-net".to_owned()]).unwrap();
    assert_eq!(one.len(), 1);
    assert_eq!(one[0].1, "crates/net");
}
