use std::path::PathBuf;

use super::*;

fn package(name: &str, version: &str) -> Package {
    (name.to_owned(), version.to_owned())
}

fn set(packages: &[(&str, &str)]) -> BTreeSet<Package> {
    packages
        .iter()
        .map(|(name, version)| package(name, version))
        .collect()
}

fn args(text: &str) -> Vec<String> {
    text.split_whitespace().map(str::to_owned).collect()
}

fn options(text: &str) -> Options {
    Options::parse(&args(text)).unwrap()
}

/// A lock's text holding `packages`.
fn lock(packages: &[(&str, &str)]) -> String {
    let mut text = String::from("version = 4\n");
    for (name, version) in packages {
        let _ = write!(
            text,
            "\n[[package]]\nname = \"{name}\"\nversion = \"{version}\"\n"
        );
    }
    text
}

/// A fresh folder for `name` under the system's temporary folder.
fn scratch(name: &str) -> PathBuf {
    let root =
        std::env::temp_dir().join(format!("xtask-update-locks-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).unwrap();
    root
}

/// Writes `files` (path from the root, text) under `root`.
fn write(root: &Path, files: &[(&str, &str)]) {
    for (path, text) in files {
        let file = root.join(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, text).unwrap();
    }
}

#[test]
fn the_options_take_a_spec_a_precise_version_and_allow_others() {
    let parsed = options("-p serde_json@1.0.154 --precise 1.0.157 --allow-others");
    assert_eq!(parsed.spec, Spec::parse("serde_json@1.0.154").unwrap());
    assert_eq!(parsed.precise.as_deref(), Some("1.0.157"));
    assert!(parsed.allow_others);
    assert_eq!(
        parsed.cargo_args(),
        args("update -p serde_json@1.0.154 --precise 1.0.157")
    );
    assert_eq!(options("-p a").cargo_args(), args("update -p a"));
}

#[test]
fn the_options_refuse_anything_else() {
    for bad in [
        "",
        "-p",
        "--precise 1.0",
        "-p a -p b",
        "-p a --precise",
        "-p a --other",
        "-p a@",
        "-p @1.0",
    ] {
        assert_eq!(Options::parse(&args(bad)), None, "{bad}");
    }
}

#[test]
fn a_bare_name_selects_every_lock_holding_the_name() {
    let spec = Spec::parse("serde_json").unwrap();
    assert_eq!(
        holds(&spec, &set(&[("serde_json", "1.0.154"), ("a", "1.0.0")])),
        Holds::Yes
    );
    assert_eq!(holds(&spec, &set(&[("a", "1.0.0")])), Holds::No);
}

#[test]
fn a_name_at_a_version_selects_only_the_locks_holding_that_version() {
    let spec = Spec::parse("serde_json@1.0.154").unwrap();
    assert_eq!(
        holds(
            &spec,
            &set(&[("serde_json", "1.0.154"), ("serde_json", "0.9.0")])
        ),
        Holds::Yes
    );
    assert_eq!(
        holds(
            &spec,
            &set(&[("serde_json", "1.0.100"), ("serde_json", "0.9.0")])
        ),
        Holds::OtherVersions(vec!["0.9.0".to_owned(), "1.0.100".to_owned()])
    );
    assert_eq!(holds(&spec, &set(&[("a", "1.0.154")])), Holds::No);
}

#[test]
fn a_partial_version_selects_its_releases_as_cargo_does() {
    let spec = Spec::parse("serde_json@1.0").unwrap();
    assert_eq!(holds(&spec, &set(&[("serde_json", "1.0.154")])), Holds::Yes);
    assert!(matches!(
        holds(&spec, &set(&[("serde_json", "1.01.0")])),
        Holds::OtherVersions(_)
    ));
}

#[test]
fn the_specs_own_move_is_no_other_package() {
    let spec = Spec::parse("serde_json").unwrap();
    let before = set(&[("serde_json", "1.0.154"), ("a", "1.0.0")]);
    let after = set(&[("serde_json", "1.0.157"), ("a", "1.0.0")]);
    assert_eq!(others_moved(&spec, &before, &after), Vec::<String>::new());
}

#[test]
fn another_package_added_removed_or_moved_is_listed() {
    let spec = Spec::parse("serde_json").unwrap();
    let before = set(&[("serde_json", "1.0.154"), ("a", "1.0.0"), ("gone", "2.0.0")]);
    let after = set(&[("serde_json", "1.0.157"), ("a", "1.1.0"), ("new", "0.1.0")]);
    assert_eq!(
        others_moved(&spec, &before, &after),
        ["- a 1.0.0", "- gone 2.0.0", "+ a 1.1.0", "+ new 0.1.0"]
    );
}

#[test]
fn another_version_of_the_name_removed_is_another_packages_move() {
    let spec = Spec::parse("serde_json@1.0.154").unwrap();
    let before = set(&[("serde_json", "1.0.154"), ("serde_json", "0.9.0")]);
    let after = set(&[("serde_json", "1.0.157")]);
    assert_eq!(others_moved(&spec, &before, &after), ["- serde_json 0.9.0"]);
}

/// A fake `cargo update`: rewrites the folder's lock to `to`.
fn rewriting(to: String) -> impl Fn(&Path, &[String]) -> Result<(), String> {
    move |dir, _| fs::write(dir.join("Cargo.lock"), &to).map_err(|e| e.to_string())
}

fn nothing_after(_: &Path) -> Vec<String> {
    Vec::new()
}

fn locks(kept: &[&str], others: &[&str]) -> Locks {
    Locks {
        kept: kept.iter().map(|lock| (*lock).to_owned()).collect(),
        all: kept
            .iter()
            .chain(others)
            .map(|lock| (*lock).to_owned())
            .collect(),
    }
}

#[test]
fn every_lock_holding_the_spec_moves_and_the_rest_are_left() {
    let root = scratch("moves");
    let old = lock(&[("serde_json", "1.0.154"), ("a", "1.0.0")]);
    let other = lock(&[("a", "1.0.0")]);
    write(
        &root,
        &[
            ("Cargo.lock", &old),
            ("fuzz/Cargo.lock", &old),
            ("x/Cargo.lock", &other),
        ],
    );
    let new = lock(&[("serde_json", "1.0.157"), ("a", "1.0.0")]);
    let update = rewriting(new.clone());
    let done = run_with(
        &root,
        &options("-p serde_json --precise 1.0.157"),
        &locks(&["Cargo.lock", "fuzz/Cargo.lock", "x/Cargo.lock"], &[]),
        &update,
        &nothing_after,
    )
    .unwrap();
    assert_eq!(
        done,
        [
            "Cargo.lock: serde_json now 1.0.157",
            "fuzz/Cargo.lock: serde_json now 1.0.157"
        ]
    );
    assert_eq!(
        fs::read_to_string(root.join("fuzz/Cargo.lock")).unwrap(),
        new
    );
    assert_eq!(
        fs::read_to_string(root.join("x/Cargo.lock")).unwrap(),
        other
    );
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn a_lock_holding_the_name_at_another_version_is_listed_not_failed() {
    let root = scratch("other-version");
    let held = lock(&[("serde_json", "1.0.154")]);
    let elsewhere = lock(&[("serde_json", "1.0.100")]);
    write(
        &root,
        &[("Cargo.lock", &held), ("fuzz/Cargo.lock", &elsewhere)],
    );
    let update = rewriting(lock(&[("serde_json", "1.0.157")]));
    let done = run_with(
        &root,
        &options("-p serde_json@1.0.154 --precise 1.0.157"),
        &locks(&["Cargo.lock", "fuzz/Cargo.lock"], &[]),
        &update,
        &nothing_after,
    )
    .unwrap();
    assert_eq!(
        done,
        [
            "Cargo.lock: serde_json now 1.0.157",
            "fuzz/Cargo.lock: skipped, it holds serde_json at 1.0.100 only"
        ]
    );
    assert_eq!(
        fs::read_to_string(root.join("fuzz/Cargo.lock")).unwrap(),
        elsewhere
    );
    fs::remove_dir_all(&root).unwrap();
}

/// The refused run: another package moves in the second lock. Every lock,
/// the first one moved and the source lock no `cargo update` touched,
/// is left as it was, byte for byte.
#[test]
fn a_refused_run_leaves_every_locks_bytes_unchanged() {
    let root = scratch("refused");
    // CRLF and no final newline: bytes, not a re-serialization.
    let first = "version = 4\r\n\r\n[[package]]\r\nname = \"serde_json\"\r\nversion = \"1.0.154\"";
    let second = lock(&[("serde_json", "1.0.154"), ("a", "1.0.0")]);
    let source = "# not even toml";
    write(
        &root,
        &[
            ("Cargo.lock", first),
            ("site/tutorial/01-new/Cargo.lock", &second),
            ("site/tutorial-steps/locks/01-new/Cargo.lock", source),
        ],
    );
    let update = |dir: &Path, _: &[String]| {
        let moved = if dir.ends_with("01-new") {
            lock(&[("serde_json", "1.0.157"), ("a", "1.1.0")])
        } else {
            lock(&[("serde_json", "1.0.157")])
        };
        fs::write(dir.join("Cargo.lock"), moved).map_err(|e| e.to_string())
    };
    let after = |_: &Path| -> Vec<String> { panic!("no tutorial-steps after a refusal") };
    let errors = run_with(
        &root,
        &options("-p serde_json --precise 1.0.157"),
        &locks(
            &["Cargo.lock", "site/tutorial/01-new/Cargo.lock"],
            &["site/tutorial-steps/locks/01-new/Cargo.lock"],
        ),
        &update,
        &after,
    )
    .unwrap_err();
    assert!(
        errors[0].starts_with("site/tutorial/01-new/Cargo.lock: ")
            && errors[0].contains("- a 1.0.0")
            && errors[0].contains("+ a 1.1.0"),
        "{errors:?}"
    );
    assert!(errors.last().unwrap().contains("as it was"), "{errors:?}");
    assert_eq!(fs::read(root.join("Cargo.lock")).unwrap(), first.as_bytes());
    assert_eq!(
        fs::read(root.join("site/tutorial/01-new/Cargo.lock")).unwrap(),
        second.as_bytes()
    );
    assert_eq!(
        fs::read(root.join("site/tutorial-steps/locks/01-new/Cargo.lock")).unwrap(),
        source.as_bytes()
    );
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn allow_others_lets_other_packages_move() {
    let root = scratch("allow");
    write(
        &root,
        &[(
            "Cargo.lock",
            &lock(&[("serde_json", "1.0.154"), ("a", "1.0.0")]),
        )],
    );
    let update = rewriting(lock(&[("serde_json", "1.0.157"), ("a", "1.1.0")]));
    let done = run_with(
        &root,
        &options("-p serde_json --allow-others"),
        &locks(&["Cargo.lock"], &[]),
        &update,
        &nothing_after,
    )
    .unwrap();
    assert_eq!(
        done,
        ["Cargo.lock: serde_json now 1.0.157 (and - a 1.0.0, + a 1.1.0)"]
    );
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn a_failure_after_the_move_or_cargos_own_error_writes_every_lock_back() {
    let root = scratch("after");
    let old = lock(&[("serde_json", "1.0.154")]);
    write(&root, &[("Cargo.lock", &old), ("fuzz/Cargo.lock", &old)]);
    let update = rewriting(lock(&[("serde_json", "1.0.157")]));
    let failing = |_: &Path| vec!["site/tutorial/02-board/Cargo.lock differs".to_owned()];
    let all = locks(&["Cargo.lock", "fuzz/Cargo.lock"], &[]);
    let errors = run_with(&root, &options("-p serde_json"), &all, &update, &failing).unwrap_err();
    assert_eq!(errors[0], "site/tutorial/02-board/Cargo.lock differs");
    assert_eq!(fs::read_to_string(root.join("Cargo.lock")).unwrap(), old);

    // Cargo's error, on the second lock, after the first moved.
    let calls = std::cell::Cell::new(0);
    let offline = |dir: &Path, args: &[String]| {
        calls.set(calls.get() + 1);
        if calls.get() == 2 {
            return Err("error: no matching package named `serde_json` found".to_owned());
        }
        rewriting(lock(&[("serde_json", "1.0.157")]))(dir, args)
    };
    let errors = run_with(
        &root,
        &options("-p serde_json"),
        &all,
        &offline,
        &nothing_after,
    )
    .unwrap_err();
    assert!(
        errors[0].starts_with("fuzz/Cargo.lock: error: no matching package"),
        "{errors:?}"
    );
    assert_eq!(fs::read_to_string(root.join("Cargo.lock")).unwrap(), old);
    assert_eq!(
        fs::read_to_string(root.join("fuzz/Cargo.lock")).unwrap(),
        old
    );
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn a_spec_no_lock_holds_fails() {
    let root = scratch("absent");
    write(&root, &[("Cargo.lock", &lock(&[("a", "1.0.0")]))]);
    let update = |_: &Path, _: &[String]| -> Result<(), String> { panic!("no lock to update") };
    let errors = run_with(
        &root,
        &options("-p serde_json"),
        &locks(&["Cargo.lock"], &[]),
        &update,
        &nothing_after,
    )
    .unwrap_err();
    assert_eq!(errors[0], "no kept lock holds serde_json");
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn a_version_matches_as_cargos_partial_versions_do() {
    for (wanted, version) in [
        ("1", "1.0.154"),
        ("1.0", "1.0.154"),
        ("1.0.154", "1.0.154"),
        ("1.0.0", "1.0.0+meta"),
        ("1.0.0+meta", "1.0.0+meta"),
        ("1.0.0-alpha.1", "1.0.0-alpha.1"),
        ("1.0.0-alpha.1", "1.0.0-alpha.1+meta"),
    ] {
        assert!(
            version_matches(wanted, version),
            "{wanted} should match {version}"
        );
    }
    for (wanted, version) in [
        ("1.0", "1.01.0"),
        ("1.0.15", "1.0.154"),
        ("1.0.154", "1.0"),
        ("1.0.0", "1.0.0-alpha.1"),
        ("1", "1.0.0-alpha.1"),
        ("1.0.0-alpha.2", "1.0.0-alpha.1"),
        ("1.0.0+other", "1.0.0+meta"),
        ("1.0.0+meta", "1.0.0"),
    ] {
        assert!(
            !version_matches(wanted, version),
            "{wanted} shouldn't match {version}"
        );
    }
}

/// A lock no `cargo update` ran in, a steps' source lock rewritten by
/// `tutorial-steps --locks`, is held to the same guard: another package
/// moved in it refuses the run and writes every lock back.
#[test]
fn a_source_lock_where_another_package_moved_refuses_the_run() {
    let root = scratch("source-lock");
    let kept = lock(&[("serde_json", "1.0.154"), ("a", "1.0.0")]);
    let source = lock(&[("serde_json", "1.0.154"), ("b", "2.0.0")]);
    write(
        &root,
        &[
            ("Cargo.lock", &kept),
            ("site/tutorial-steps/locks/02-board/Cargo.lock", &source),
        ],
    );
    let update = rewriting(lock(&[("serde_json", "1.0.157"), ("a", "1.0.0")]));
    // `--locks` copies steps that held another `b` over the source lock.
    let stale_steps = |root: &Path| {
        let file = root.join("site/tutorial-steps/locks/02-board/Cargo.lock");
        fs::write(file, lock(&[("serde_json", "1.0.154"), ("b", "1.0.0")])).unwrap();
        Vec::new()
    };
    let all = locks(
        &["Cargo.lock"],
        &["site/tutorial-steps/locks/02-board/Cargo.lock"],
    );
    let errors = run_with(
        &root,
        &options("-p serde_json"),
        &all,
        &update,
        &stale_steps,
    )
    .unwrap_err();
    assert!(
        errors[0]
            .starts_with("site/tutorial-steps/locks/02-board/Cargo.lock: other packages moved")
            && errors[0].contains("- b 2.0.0")
            && errors[0].contains("+ b 1.0.0"),
        "{errors:?}"
    );
    assert_eq!(fs::read_to_string(root.join("Cargo.lock")).unwrap(), kept);
    assert_eq!(
        fs::read_to_string(root.join("site/tutorial-steps/locks/02-board/Cargo.lock")).unwrap(),
        source
    );

    // With --allow-others the same run is kept.
    write(&root, &[("Cargo.lock", &kept)]);
    run_with(
        &root,
        &options("-p serde_json --allow-others"),
        &all,
        &update,
        &stale_steps,
    )
    .unwrap();
    fs::remove_dir_all(&root).unwrap();
}

/// A lock that can't be written back is named, and the run says so
/// rather than that every lock is as it was.
#[test]
fn a_lock_not_written_back_is_named_with_how_to_restore_it() {
    let root = scratch("not-written-back");
    write(
        &root,
        &[(
            "Cargo.lock",
            &lock(&[("serde_json", "1.0.154"), ("a", "1.0.0")]),
        )],
    );
    // The fake cargo leaves a folder where the lock was: no file can be
    // written there.
    let update = |dir: &Path, _: &[String]| {
        let file = dir.join("Cargo.lock");
        fs::remove_file(&file).map_err(|e| e.to_string())?;
        fs::create_dir(&file).map_err(|e| e.to_string())?;
        Ok(())
    };
    let errors = run_with(
        &root,
        &options("-p serde_json"),
        &locks(&["Cargo.lock"], &[]),
        &update,
        &nothing_after,
    )
    .unwrap_err();
    assert!(
        errors
            .iter()
            .any(|e| e.starts_with("Cargo.lock: not written back")),
        "{errors:?}"
    );
    let last = errors.last().unwrap();
    assert!(
        last.contains("may still hold the refused change")
            && last.contains("git checkout -- Cargo.lock"),
        "{errors:?}"
    );
    assert!(
        !errors.iter().any(|e| e.contains("as it was")),
        "{errors:?}"
    );
    fs::remove_dir_all(&root).unwrap();
}

/// A lock that already moved before the run (cargo resolving the root's
/// lock as `cargo xtask` starts) is held to its committed text: only the
/// spec's own move passes.
#[test]
fn a_lock_already_moved_from_head_is_held_to_the_guard() {
    let spec = Spec::parse("serde_json").unwrap();
    let committed = lock(&[("serde_json", "1.0.154"), ("a", "1.0.0")]);
    assert_eq!(drifted(&spec, "Cargo.lock", &committed, &committed), None);
    let own = lock(&[("serde_json", "1.0.157"), ("a", "1.0.0")]);
    assert_eq!(drifted(&spec, "Cargo.lock", &committed, &own), None);
    let other = lock(&[("serde_json", "1.0.157"), ("a", "1.1.0")]);
    let error = drifted(&spec, "Cargo.lock", &committed, &other).unwrap();
    assert!(
        error.starts_with("Cargo.lock: already differs from HEAD")
            && error.contains("- a 1.0.0")
            && error.contains("+ a 1.1.0"),
        "{error}"
    );
}

/// `git` in `dir`, which must succeed.
fn git_in(dir: &Path, args: &[&str]) {
    let status = std::process::Command::new("git")
        .args(args)
        .current_dir(dir)
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE")
        .status()
        .unwrap();
    assert!(status.success(), "git {args:?}");
}

/// A lock staged but not committed has no text at `HEAD`: it is no error,
/// and a committed lock beside it is still held to the guard.
#[test]
fn a_lock_not_at_head_is_skipped_and_a_committed_one_still_checked() {
    let root = scratch("head");
    let committed = lock(&[("serde_json", "1.0.154"), ("a", "1.0.0")]);
    write(&root, &[("Cargo.lock", &committed)]);
    git_in(&root, &["init", "-q"]);
    git_in(&root, &["add", "Cargo.lock"]);
    git_in(
        &root,
        &[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "-c",
            "commit.gpgsign=false",
            "commit",
            "-q",
            "-m",
            "lock",
        ],
    );
    write(&root, &[("fresh/Cargo.lock", &lock(&[("b", "1.0.0")]))]);
    git_in(&root, &["add", "fresh/Cargo.lock"]);
    let spec = Spec::parse("serde_json").unwrap();
    let kept = ["Cargo.lock".to_owned(), "fresh/Cargo.lock".to_owned()];
    assert_eq!(
        drifted_from_head(&root, &spec, &kept).unwrap(),
        Vec::<String>::new()
    );

    write(
        &root,
        &[(
            "Cargo.lock",
            &lock(&[("serde_json", "1.0.154"), ("a", "1.1.0")]),
        )],
    );
    let errors = drifted_from_head(&root, &spec, &kept).unwrap();
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert!(
        errors[0].starts_with("Cargo.lock: already differs from HEAD"),
        "{errors:?}"
    );
    fs::remove_dir_all(&root).unwrap();
}
