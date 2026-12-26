//! The two layouts of a profile folder, told apart on temp folders.

use std::fs::{self, File, FileTimes};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use super::*;

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("shuyi-layout-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// Writes `path`, its folders made, modified `days` ago.
fn file(path: &Path, days: u64) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, "x").unwrap();
    let time = SystemTime::now() - Duration::from_secs(days * 24 * 60 * 60);
    File::options()
        .write(true)
        .open(path)
        .unwrap()
        .set_times(FileTimes::new().set_modified(time))
        .unwrap();
}

#[test]
fn a_hash_is_sixteen_hex_digits() {
    assert!(is_hash("0123456789abcdef"));
    assert!(is_hash("0123456789ABCDEF"));
    assert!(!is_hash("0123456789abcde"));
    assert!(!is_hash("0123456789abcdef0"));
    assert!(!is_hash("0123456789abcdeg"));
    assert!(!is_hash("cafe"), "a package's name of hex letters");
}

#[test]
fn a_profile_folder_of_either_layout_is_one() {
    let dir = scratch("profiles");
    let old = dir.join("old");
    fs::create_dir_all(old.join(".fingerprint")).unwrap();
    let new = dir.join("new");
    fs::create_dir_all(new.join("build/serde/0123456789abcdef/fingerprint")).unwrap();
    let neither = dir.join("neither");
    fs::create_dir_all(neither.join("build/dep-0123456789abcdef/out")).unwrap();
    fs::create_dir_all(neither.join("build/serde/0123456789abcdef/out")).unwrap();
    assert!(is_profile(&old));
    assert!(is_profile(&new));
    assert!(!is_profile(&neither), "no fingerprint");
    assert_eq!(packages(&neither), [neither.join("build/serde")]);
}

#[test]
fn the_last_build_and_its_layout_are_the_newest_fingerprints() {
    let dir = scratch("last");
    let profile = dir.join("debug");
    assert_eq!(last_build(&profile), None, "nothing built");
    assert!(!built_in_build_dir(&profile), "nothing built");
    let age = |profile: &Path| {
        SystemTime::now()
            .duration_since(last_build(profile).unwrap())
            .unwrap()
            .as_secs()
            / 3600
    };
    file(
        &profile.join(".fingerprint/dep-0123456789abcdef/lib-dep"),
        9,
    );
    assert_eq!(age(&profile), 9 * 24, "only the old layout");
    assert!(!built_in_build_dir(&profile), "only the old layout");
    file(
        &profile.join("build/dep/0123456789abcdef/fingerprint/lib-dep"),
        20,
    );
    assert_eq!(age(&profile), 9 * 24, "the old layout is newer");
    assert!(!built_in_build_dir(&profile), "the old layout is newer");
    file(
        &profile.join("build/dep/fedcba9876543210/fingerprint/lib-dep"),
        2,
    );
    assert_eq!(age(&profile), 2 * 24, "the build-dir layout is newer");
    assert!(
        built_in_build_dir(&profile),
        "the build-dir layout is newer"
    );
    // A unit's output is no fingerprint.
    file(
        &profile.join("build/dep/fedcba9876543210/out/libdep.rlib"),
        0,
    );
    assert_eq!(
        newest_file(&new_fingerprints(&profile)),
        last_build(&profile)
    );
}
