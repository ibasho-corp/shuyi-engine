use std::fmt::Write as _;
use std::path::PathBuf;

use super::*;

const MANIFEST_TEXT: &str = r#"[workspace]
members = ["crates/*"]

[workspace.package]
version = "0.1.0"  # the one version
# On crates.io since 0.1.0.
publish = true

[workspace.dependencies]
# Exact pins.
shuyi-core = { path = "crates/core", version = "=0.1.0", default-features = false }
shuyi-ui = { path = "crates/ui", version = "=0.1.0", default-features = false }
# Not the engine's: no path.
libm = "0.2"
serde = { version = "1", default-features = false }
"#;

const TEMPLATE: &str = "templates/shuyi-default/template.ron";

const TEMPLATE_TEXT: &str = r#"// The template.
Template(
    id: "shuyi-default",
    version: "1.0.0",
    engine: ">=0.1, <0.2",
    // engine: not this one.
)
"#;

fn v(text: &str) -> Version {
    Version::parse(text).unwrap()
}

/// A lock holding `members` (no source) and `outside` (from a registry).
fn lock(members: &[(&str, &str)], outside: &[(&str, &str)]) -> String {
    let mut text = String::from("version = 4\n");
    for (name, version) in members {
        let _ = write!(
            text,
            "\n[[package]]\nname = \"{name}\"\nversion = \"{version}\"\n"
        );
    }
    for (name, version) in outside {
        let _ = write!(
            text,
            "\n[[package]]\nname = \"{name}\"\nversion = \"{version}\"\nsource = \"registry+x\"\n"
        );
    }
    text
}

/// A committed git checkout under the temporary folder, with the root's
/// manifest and lock, the template and one project that holds no engine
/// crate.
fn checkout(name: &str) -> PathBuf {
    let root =
        std::env::temp_dir().join(format!("xtask-set-version-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let root_lock = lock(&[("shuyi-core", "0.1.0")], &[("libm", "0.2.1")]);
    let other_lock = lock(&[("other", "0.1.0")], &[]);
    for (path, text) in [
        (MANIFEST, MANIFEST_TEXT),
        (TEMPLATE, TEMPLATE_TEXT),
        ("Cargo.lock", &root_lock),
        ("other/Cargo.toml", ""),
        ("other/Cargo.lock", &other_lock),
    ] {
        let file = root.join(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, text).unwrap();
    }
    for args in [
        &["init", "-q"][..],
        &["config", "core.autocrlf", "false"],
        &["add", "-A"],
        &[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "-c",
            "commit.gpgsign=false",
            "-c",
            "core.hooksPath=none",
            "commit",
            "-qm",
            "start",
        ],
    ] {
        locks::git_at(&root, args).unwrap();
    }
    root
}

fn locks_of(root: &Path) -> Locks {
    Locks {
        kept: locks::kept_locks(root).unwrap(),
        all: locks::tracked_locks(root).unwrap(),
    }
}

/// Runs over `root` with a fake cargo that writes the root's lock as
/// `after_refresh` in each folder it is run in.
fn raise(root: &Path, version: &str, after_refresh: &str) -> Result<Vec<String>, Vec<String>> {
    let refresh = |dir: &Path| {
        assert_eq!(dir, root.join(""), "only the root's lock holds the engine");
        fs::write(dir.join("Cargo.lock"), after_refresh).map_err(|e| e.to_string())
    };
    run_with(root, version, &locks_of(root), &refresh, &|_| Vec::new())
}

fn read(root: &Path, path: &str) -> String {
    fs::read_to_string(root.join(path)).unwrap()
}

#[test]
fn a_version_is_three_plain_numbers_ordered_by_them() {
    assert!(v("0.1.10") > v("0.1.9"));
    assert!(v("0.2.0") > v("0.1.10"));
    assert!(v("1.0.0") > v("0.9.9"));
    for bad in [
        "",
        "1",
        "1.2",
        "1.2.3.4",
        "v1.2.3",
        "1.2.3-pre",
        "1.2.3+b",
        "01.2.3",
        "1..3",
        "+1.2.3",
    ] {
        assert_eq!(Version::parse(bad), None, "{bad}");
    }
}

#[test]
fn the_manifest_keeps_its_comments_and_order() {
    let (raised, old, pinned) = set_manifest(MANIFEST_TEXT, v("0.1.1")).unwrap();
    assert_eq!(old, v("0.1.0"));
    assert_eq!(
        pinned.into_iter().collect::<Vec<_>>(),
        ["shuyi-core", "shuyi-ui"]
    );
    let expected = MANIFEST_TEXT
        .replace("version = \"0.1.0\"  #", "version = \"0.1.1\"  #")
        .replace("\"=0.1.0\"", "\"=0.1.1\"");
    assert_eq!(raised, expected);
}

#[test]
fn a_version_not_above_the_workspaces_is_refused() {
    for low in ["0.1.0", "0.0.9"] {
        let error = set_manifest(MANIFEST_TEXT, v(low)).unwrap_err();
        assert!(error.contains("isn't above"), "{error}");
    }
}

#[test]
fn the_templates_range_alone_changes() {
    assert_eq!(
        set_range(TEMPLATE, TEMPLATE_TEXT, v("0.2.0")).unwrap(),
        TEMPLATE_TEXT.replace(">=0.1, <0.2", ">=0.2, <0.3")
    );
    assert_eq!(
        set_range(TEMPLATE, TEMPLATE_TEXT, v("1.0.0")).unwrap(),
        TEMPLATE_TEXT.replace(">=0.1, <0.2", ">=1.0, <1.1")
    );
    assert!(set_range(TEMPLATE, "Template()\n", v("0.2.0")).is_err());
}

#[test]
fn a_patch_leaves_the_templates_range_and_a_minor_moves_it() {
    for (version, range) in [("0.1.1", ">=0.1, <0.2"), ("0.2.0", ">=0.2, <0.3")] {
        let root = checkout(&format!("range-{version}"));
        let after = lock(&[("shuyi-core", version)], &[("libm", "0.2.1")]);
        let done = raise(&root, version, &after).unwrap();
        assert!(done.last().unwrap().contains("SHUYI_BLESS=1"), "{done:?}");
        assert!(read(&root, TEMPLATE).contains(range), "{version}");
        assert!(read(&root, MANIFEST).contains(&format!("\"={version}\"")));
        assert_eq!(read(&root, "Cargo.lock"), after);
        fs::remove_dir_all(&root).unwrap();
    }
}

#[test]
fn an_outside_crate_that_moves_fails_the_run_and_leaves_nothing_changed() {
    let root = checkout("outside");
    let after = lock(&[("shuyi-core", "0.2.0")], &[("libm", "0.2.2")]);
    let errors = raise(&root, "0.2.0", &after).unwrap_err().join("\n");
    assert!(errors.contains("Cargo.lock: packages"), "{errors}");
    assert!(errors.contains("- libm 0.2.1"), "{errors}");
    assert!(errors.contains("+ libm 0.2.2"), "{errors}");
    assert!(errors.contains("as it was"), "{errors}");
    assert_eq!(
        locks::git_at(&root, &["status", "--porcelain"]).unwrap(),
        ""
    );
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn a_failing_cargo_leaves_nothing_changed() {
    let root = checkout("cargo");
    let errors = run_with(
        &root,
        "0.2.0",
        &locks_of(&root),
        &|_| Err("no network".to_owned()),
        &|_| Vec::new(),
    )
    .unwrap_err()
    .join("\n");
    assert!(errors.contains("no network"), "{errors}");
    assert_eq!(
        locks::git_at(&root, &["status", "--porcelain"]).unwrap(),
        ""
    );
    fs::remove_dir_all(&root).unwrap();
}

/// Every kept lock of this checkout that holds `shuyi-core` is one the
/// command refreshes: the list is found, not written.
#[test]
fn every_kept_lock_holding_the_engine_is_found() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let manifest = read(&root, MANIFEST);
    let (_, _, pinned) = set_manifest(&manifest, v("999.0.0")).unwrap();
    let mut found = Vec::new();
    for lock in locks::kept_locks(&root).unwrap() {
        if locks::packages(&lock, &read(&root, &lock))
            .unwrap()
            .iter()
            .any(|(name, _)| name == "shuyi-core")
        {
            assert!(engine_crates(&root, &lock, &pinned).unwrap(), "{lock}");
            found.push(lock);
        }
    }
    for lock in [
        "Cargo.lock",
        "fuzz/Cargo.lock",
        "research/ecs/Cargo.lock",
        "site/tutorial/01-new/Cargo.lock",
    ] {
        assert!(found.iter().any(|f| f == lock), "{lock}: {found:?}");
    }
}

/// This checkout's own manifest and template take a raise, and nothing
/// but the versions changes.
#[test]
fn this_checkouts_manifest_and_template_take_a_raise() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let manifest = read(&root, MANIFEST);
    let (raised, old, pinned) = set_manifest(&manifest, v("999.0.0")).unwrap();
    let expected = manifest
        .replace(&format!("\nversion = \"{old}\""), "\nversion = \"999.0.0\"")
        .replace(&format!("version = \"={old}\""), "version = \"=999.0.0\"");
    assert_eq!(raised.replace('\r', ""), expected.replace('\r', ""));
    assert!(pinned.contains("shuyi-core"));
    let found = templates(&root).unwrap();
    assert!(found.iter().any(|path| path == TEMPLATE), "{found:?}");
    for path in found {
        let template = read(&root, &path);
        let moved = set_range(&path, &template, v("999.0.0")).unwrap();
        assert_eq!(moved.lines().count(), template.lines().count(), "{path}");
        let changed = moved.lines().zip(template.lines()).filter(|(a, b)| a != b);
        assert_eq!(changed.count(), 1, "{path}");
    }
}

#[test]
fn a_manifest_without_what_the_command_needs_is_named() {
    let head = "[workspace.package]\nversion = \"0.1.0\"\n";
    for (manifest, said) in [
        ("[", "Cargo.toml: "),
        ("[package]\nname = \"a\"\n", "no [workspace]"),
        ("[workspace]\n", "no [workspace.package] version"),
        ("[workspace.package]\nversion = \"0.1\"\n", "isn't X.Y.Z"),
        (head, "no [workspace.dependencies]"),
        (
            &format!("{head}[workspace.dependencies]\nlibm = \"0.2\"\n"),
            "no engine pin",
        ),
    ] {
        let error = set_manifest(manifest, v("0.2.0")).unwrap_err();
        assert!(error.contains(said), "{manifest:?}: {error}");
    }
    let open = set_range(TEMPLATE, "    engine: \">=0.1\n", v("0.2.0")).unwrap_err();
    assert!(open.contains("no closing quote"), "{open}");
}

#[test]
fn a_checkout_with_no_template_is_refused_at_a_new_minor() {
    let root = checkout("no-template");
    locks::git_at(&root, &["rm", "-qf", TEMPLATE]).unwrap();
    let errors = raise(&root, "0.2.0", "").unwrap_err().join("\n");
    assert!(errors.contains("no tracked template.ron"), "{errors}");
    fs::remove_dir_all(&root).unwrap();
}

/// [`run`] itself, with the real cargo, over a workspace of one crate that
/// takes nothing from outside: the tutorial steps it has none of stop it,
/// after cargo refreshed the lock, and it writes every file back.
#[test]
fn the_real_cargo_refreshes_a_lock_and_a_later_failure_puts_it_back() {
    let root = checkout("real");
    for (path, text) in [
        (
            MANIFEST,
            "[workspace]\nmembers = [\"crates/core\"]\nresolver = \"3\"\n\n\
             [workspace.package]\nversion = \"0.1.0\"\n\n\
             [workspace.dependencies]\n\
             shuyi-core = { path = \"crates/core\", version = \"=0.1.0\" }\n",
        ),
        (
            "crates/core/Cargo.toml",
            "[package]\nname = \"shuyi-core\"\nversion.workspace = true\nedition = \"2024\"\n",
        ),
        ("crates/core/src/lib.rs", ""),
    ] {
        let file = root.join(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, text).unwrap();
    }
    fs::write(
        root.join("Cargo.lock"),
        lock(&[("shuyi-core", "0.1.0")], &[]),
    )
    .unwrap();
    locks::git_at(&root, &["add", "-A"]).unwrap();

    metadata(&root).unwrap();
    let errors = run(&root, "0.2.0").unwrap_err().join("\n");
    assert!(errors.contains("as it was"), "{errors}");
    assert!(read(&root, MANIFEST).contains("\"=0.1.0\""));
    assert!(read(&root, "Cargo.lock").contains("0.1.0"));

    // The command's own arguments: none, then one the checkout refuses.
    let _ = crate::set_version(&root, &[]);
    let _ = crate::set_version(&root, &["0.0.1".to_owned()]);
    assert!(read(&root, MANIFEST).contains("\"=0.1.0\""));

    fs::write(root.join(MANIFEST), "[").unwrap();
    let error = metadata(&root).unwrap_err();
    assert!(error.contains("`cargo metadata` failed"), "{error}");
    fs::remove_dir_all(&root).unwrap();
}
