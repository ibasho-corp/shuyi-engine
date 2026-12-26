//! `shuyi check-leaks` as the binary runs it, on a temporary git repository
//! with a private checkout laid over its files.

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use crate::scratch;

/// The project file of a game with private files in `private/`.
const PROJECT: &str = r#"(
    private_assets: (
        url: "https://github.com/someone/private",
        checkout: "private",
        pin_file: "private.rev",
        folders: ["files", "docs"],
    ),
)"#;

/// The private script, which no public file may quote.
const SCRIPT: &str = "\
@scene gate
@caption The east gate, dusk
> Lanterns sway above the gate while the riders wait in silence.
@end
";

/// A job with the private files that saves its `target/` in a cache.
const CACHED: &str = "\
on: push
jobs:
  gates:
    runs-on: ubuntu-latest
    steps:
      - uses: ./.github/actions/private-files
      - uses: Swatinem/rust-cache@abc # v2
";

/// `shuyi <args>` run in `dir`.
fn shuyi(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_shuyi"))
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap_or_else(|e| panic!("spawn shuyi: {e}"))
}

/// `git <args>` in `dir`, which must pass.
fn git(dir: &Path, args: &[&str]) {
    let status = Command::new("git")
        .args(["-c", "core.autocrlf=false"])
        .args(args)
        .current_dir(dir)
        .status()
        .unwrap_or_else(|e| panic!("spawn git: {e}"));
    assert!(status.success(), "git {args:?}");
}

/// A git repository of `files`, with every one of them outside `private/`
/// tracked.
fn repository(name: &str, files: &[(&str, &str)]) -> std::path::PathBuf {
    let dir = scratch(name);
    for (path, text) in files {
        let path = dir.join(path);
        let write = |e: std::io::Error| panic!("{}: {e}", path.display());
        fs::create_dir_all(path.parent().unwrap_or(&dir)).unwrap_or_else(write);
        fs::write(&path, text).unwrap_or_else(write);
    }
    fs::write(dir.join(".gitignore"), "/private/\n")
        .unwrap_or_else(|e| panic!("{}: {e}", dir.display()));
    git(&dir, &["init", "-q"]);
    git(&dir, &["add", "."]);
    dir
}

fn said(output: &Output) -> (String, String) {
    (
        String::from_utf8_lossy(&output.stdout).into_owned(),
        String::from_utf8_lossy(&output.stderr).into_owned(),
    )
}

#[test]
fn a_readme_quoting_a_private_line_fails_by_place_only() {
    let dir = repository(
        "leaks-quote",
        &[
            ("shuyi.ron", PROJECT),
            ("private/files/dialogue/gate.dlg", SCRIPT),
            (
                "README.md",
                "# A game\n\nIt opens: lanterns sway above the gate while the riders wait.\n",
            ),
            ("docs/notes.md", "The gate opens at dusk.\n"),
        ],
    );
    let output = shuyi(&dir, &["check-leaks"]);
    let (out, err) = said(&output);
    assert_eq!(output.status.code(), Some(1), "{out}{err}");
    assert!(
        err.contains("\n  README.md:3 quotes private/files/dialogue/gate.dlg:3\n"),
        "{err}"
    );
    // The output names places only: not one word of the line.
    for word in ["lanterns", "sway", "riders", "silence"] {
        let all = format!("{out}{err}").to_lowercase();
        assert!(!all.contains(word), "{word}: {out}{err}");
    }
    // The quote taken out, the check passes, though the private file is
    // there.
    fs::write(dir.join("README.md"), "# A game\n").unwrap();
    let output = shuyi(&dir, &["check-leaks"]);
    let (out, err) = said(&output);
    assert_eq!(output.status.code(), Some(0), "{out}{err}");
    assert!(
        out.contains("check-leaks: 4 tracked files quote no line or map row"),
        "{out}"
    );
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_job_with_the_private_files_caching_target_fails() {
    let dir = repository(
        "leaks-workflow",
        &[("shuyi.ron", PROJECT), (".github/workflows/ci.yml", CACHED)],
    );
    let output = shuyi(&dir, &["check-leaks"]);
    let (out, err) = said(&output);
    assert_eq!(output.status.code(), Some(1), "{out}{err}");
    assert!(out.contains("no private script or map in private"), "{out}");
    assert!(
        err.contains(
            "\n  .github/workflows/ci.yml: job `gates`: step 2 (Swatinem/rust-cache) caches target/"
        ),
        "{err}"
    );
    let restore_only = format!("{CACHED}        with:\n          save-if: false\n");
    fs::write(dir.join(".github/workflows/ci.yml"), restore_only).unwrap();
    let output = shuyi(&dir, &["check-leaks"]);
    let (out, err) = said(&output);
    assert_eq!(output.status.code(), Some(0), "{out}{err}");
    assert!(
        out.contains(
            "check-leaks: 1 workflow(s), 1 job(s) with the private files \
             (./.github/actions/private-files): none caches"
        ),
        "{out}"
    );
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn without_private_assets_there_is_nothing_to_do() {
    let dir = repository(
        "leaks-none",
        &[("shuyi.ron", "()"), (".github/workflows/ci.yml", CACHED)],
    );
    let output = shuyi(&dir, &["check-leaks"]);
    let (out, err) = said(&output);
    assert_eq!(output.status.code(), Some(0), "{out}{err}");
    assert!(
        out.starts_with("check-leaks: nothing to do: shuyi.ron has no `private_assets`"),
        "{out}"
    );
    let output = shuyi(&dir, &["check-leaks", "--now"]);
    assert_eq!(output.status.code(), Some(2));
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_pack_string_a_table_string_and_a_copied_picture_fail_by_place_only() {
    let project = PROJECT.replace(
        "folders: [\"files\", \"docs\"],",
        "folders: [\"files\", \"docs\"],\n        leaks: (text: [\"files/tables/*.json\"]),",
    );
    let picture = "sprite-bytes ".repeat(40);
    let dir = repository(
        "leaks-packs",
        &[
            ("shuyi.ron", &project),
            (
                "private/files/lang/en/ui.ron",
                "{\"a.one\": \"The ferryman counts every coin twice before he poles away.\"}",
            ),
            (
                "private/files/tables/cards.json",
                "[{\"text\": \"Wolves gather where the old road meets the frozen river.\"}]",
            ),
            ("private/files/art/sheet.png", &picture),
            (
                "README.md",
                "# A game\n\nthe ferryman counts every coin twice before he poles away\n",
            ),
            (
                "docs/cards.md",
                "wolves gather where the old road meets the frozen river\n",
            ),
            ("assets/sheet.png", &picture),
        ],
    );
    let output = shuyi(&dir, &["check-leaks"]);
    let (out, err) = said(&output);
    assert_eq!(output.status.code(), Some(1), "{out}{err}");
    for line in [
        "\n  README.md:3 quotes private/files/lang/en/ui.ron\n",
        "\n  docs/cards.md:1 quotes private/files/tables/cards.json\n",
        "\n  assets/sheet.png is byte-equal to private/files/art/sheet.png\n",
    ] {
        assert!(err.contains(line), "{line}: {err}");
    }
    for word in ["ferryman", "wolves", "sprite-bytes"] {
        let all = format!("{out}{err}").to_lowercase();
        assert!(!all.contains(word), "{word}: {out}{err}");
    }
    fs::remove_dir_all(&dir).unwrap();
}
