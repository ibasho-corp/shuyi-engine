//! No tracked file that runs commands installs with `pacman` as a partial
//! upgrade (ticket 4242).
//!
//! A `pacman` sync (`-S`) refreshes the package lists and upgrades what is
//! installed in the same run (`-Syu`), on MSYS2 and on Arch. `-Sy` installs
//! against fresh lists without upgrading, which pacman doesn't support: on
//! a runner image, whose MSYS2 is a snapshot, the new package can need
//! libraries newer than the image's. A bare `-S` installs against the
//! snapshot's own lists, whose packages the mirrors may no longer hold.
//!
//! The guard reads the files that *run* their text, told by name
//! ([`runs_commands`]): workflows and actions (`.yml`, `.yaml`), shell,
//! PowerShell and batch scripts, and Dockerfiles, the templates' among
//! them. A help text written for a person (`pacman -S mingw-w64-…` in a
//! Rust string, a skill, a page of `docs/` or the book, a comment of
//! `.cargo/config.toml`) is in none of those: the person runs it on their
//! own MSYS2, which they upgrade themselves, and it stays as it is. A `#`
//! comment line in a file that is read is skipped the same way.
//!
//! `shuyi setup`'s own commands are built in Rust, and
//! `no_pacman_command_is_a_partial_upgrade`
//! (`crates/cli/src/contract/doctor/install.rs`, ticket 3591) holds them.

/// One `pacman` sync found in a file.
#[derive(Debug, PartialEq, Eq)]
pub struct Sync {
    /// The line it starts on, from 1.
    pub line: usize,
    /// The run, from `pacman` to the end of its command.
    pub command: String,
    /// Whether it refreshes the lists and upgrades with them.
    pub whole: bool,
}

/// Whether the file at `path` runs its text as commands: a workflow or an
/// action, a script, or a Dockerfile.
pub fn runs_commands(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    let extension = name.rsplit_once('.').map_or("", |(_, e)| e);
    name.starts_with("Dockerfile")
        || matches!(
            extension,
            "yml" | "yaml" | "sh" | "bash" | "ps1" | "cmd" | "bat"
        )
}

/// Each `pacman` sync in `text`: a run of `pacman` or `pacman.exe` whose
/// operation is `-S` (or `--sync`), with whether its flags also refresh
/// (`y`, `--refresh`) and upgrade (`u`, `--sysupgrade`). A command ends at
/// `;`, `&&`, `||` or `|`, or at its line's end unless a `\` or a backtick
/// continues it. Comment lines are skipped.
pub fn syncs(text: &str) -> Vec<Sync> {
    let mut found = Vec::new();
    let mut lines = text.lines().enumerate();
    while let Some((index, first)) = lines.next() {
        if first.trim_start().starts_with('#') {
            continue;
        }
        let mut logical = first.trim_end().to_owned();
        while logical.ends_with(['\\', '`']) {
            logical.pop();
            let Some((_, next)) = lines.next() else { break };
            logical.push(' ');
            logical.push_str(next.trim());
        }
        let spaced = logical
            .replace("&&", " ; ")
            .replace("||", " ; ")
            .replace(['|', ';'], " ; ");
        for command in spaced.split(" ; ") {
            let words: Vec<&str> = command.split_whitespace().collect();
            for (at, word) in words.iter().enumerate() {
                if is_pacman(word) {
                    found.extend(sync_of(index + 1, &words[at..]));
                }
            }
        }
    }
    found
}

/// Whether `word` names the program: `pacman` or `pacman.exe`, bare or at
/// the end of a path, quoted or not.
fn is_pacman(word: &str) -> bool {
    let word = word.trim_matches(['"', '\'']);
    let name = word.rsplit(['/', '\\']).next().unwrap_or(word);
    name == "pacman" || name == "pacman.exe"
}

/// The sync that `run` (`pacman` and the words after it) is, if its
/// operation is one.
fn sync_of(line: usize, run: &[&str]) -> Option<Sync> {
    let has = |short: char, long: &str| {
        run[1..].iter().any(|word| {
            *word == long
                || (word.starts_with('-') && !word.starts_with("--") && word.contains(short))
        })
    };
    has('S', "--sync").then(|| Sync {
        line,
        command: run.join(" "),
        whole: has('y', "--refresh") && has('u', "--sysupgrade"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;
    use std::process::Command;

    /// The whole flags of each sync in `text`, as `(line, whole)`.
    fn found(text: &str) -> Vec<(usize, bool)> {
        syncs(text).iter().map(|s| (s.line, s.whole)).collect()
    }

    // The guard itself: no tracked workflow, action, script or Dockerfile,
    // the templates' included, syncs without refreshing and upgrading.
    #[test]
    fn no_tracked_file_that_runs_commands_is_a_partial_upgrade() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let listed = Command::new("git")
            .args(["ls-files", "-z"])
            .current_dir(&root)
            .output()
            .expect("git ls-files runs");
        assert!(listed.status.success(), "git ls-files failed");
        let listed = String::from_utf8(listed.stdout).expect("tracked paths are UTF-8");
        let mut read = Vec::new();
        let mut partial = Vec::new();
        for path in listed.split('\0').filter(|p| runs_commands(p)) {
            // A tracked file deleted in the working tree is not there to read.
            let Ok(text) = std::fs::read_to_string(root.join(path)) else {
                continue;
            };
            for sync in syncs(&text) {
                read.push(path);
                if !sync.whole {
                    partial.push(format!("{path}:{}: {}", sync.line, sync.command));
                }
            }
        }
        assert!(
            partial.is_empty(),
            "a pacman sync must refresh and upgrade in the same run (`-Syu --needed --noconfirm \
             <packages>`), never a partial upgrade (ticket 4242):\n{}",
            partial.join("\n")
        );
        // It reads what it is for: both export workflows' three runs, and
        // Arch's install in both copies of the Linux setup script.
        for (path, runs) in [
            (".github/workflows/export.yml", 3),
            (
                "templates/shuyi-default/base/.github/workflows/export.yml",
                3,
            ),
            ("scripts/setup-linux.sh", 1),
            ("templates/shuyi-default/base/scripts/setup-linux.sh", 1),
        ] {
            assert_eq!(read.iter().filter(|p| **p == path).count(), runs, "{path}");
        }
    }

    #[test]
    fn a_workflow_with_sy_or_a_bare_s_fails_and_syu_passes() {
        let step = "      - name: Set up the Windows GNU target\n        run: |\n          \
                    /c/msys64/usr/bin/pacman.exe FLAGS --noconfirm --needed mingw-w64-x86_64-gcc\n";
        assert_eq!(found(&step.replace("FLAGS", "-Sy")), [(3, false)]);
        assert_eq!(found(&step.replace("FLAGS", "-S")), [(3, false)]);
        assert_eq!(found(&step.replace("FLAGS", "-Su")), [(3, false)]);
        assert_eq!(found(&step.replace("FLAGS", "-Syu")), [(3, true)]);
        assert_eq!(found(&step.replace("FLAGS", "-Syyuu")), [(3, true)]);
        // The flags apart, in any order, or by their long names.
        assert_eq!(found("pacman --noconfirm -S -y -u x"), [(1, true)]);
        assert_eq!(found("pacman --noconfirm -S -y x"), [(1, false)]);
        assert_eq!(found("pacman --sync --refresh --sysupgrade x"), [(1, true)]);
        assert_eq!(found("pacman --sync --refresh x"), [(1, false)]);
        // Another operation is no sync.
        assert_eq!(found("pacman -Q x > /dev/null 2>&1"), []);
        assert_eq!(found("command -v pacman > /dev/null"), []);
        assert_eq!(found("echo \"  pacman: $PACMAN\" >&2"), []);
    }

    #[test]
    fn each_run_of_a_line_is_read_with_its_own_flags() {
        // The flags of one run don't cover the next.
        assert_eq!(
            found("pacman -Syu --noconfirm; pacman -Sy x"),
            [(1, true), (1, false)]
        );
        assert_eq!(
            found("sudo pacman -Sy x && pacman -Syu || pacman -Qu | pacman -S -"),
            [(1, false), (1, true), (1, false)]
        );
        // A status left unread, as the export workflows' first run.
        assert_eq!(
            syncs("  /c/msys64/usr/bin/pacman.exe -Syu --noconfirm || echo \"stopped\""),
            [Sync {
                line: 1,
                command: "/c/msys64/usr/bin/pacman.exe -Syu --noconfirm".to_owned(),
                whole: true,
            }]
        );
        // A continued line is one run, under the line it starts on.
        assert_eq!(found("true\npacman -S \\\n  -yu x\n"), [(2, true)]);
        assert_eq!(
            found("pacman -S \\\n  x\npacman -Sy x\n"),
            [(1, false), (3, false)]
        );
        assert_eq!(
            found("& \"C:\\msys64\\usr\\bin\\pacman.exe\" -Sy `\n  x"),
            [(1, false)]
        );
        // A comment runs nothing.
        assert_eq!(found("  # never `pacman -Sy x`\n# pacman -S x\n"), []);
    }

    #[test]
    fn the_files_read_are_those_that_run_commands() {
        for path in [
            ".github/workflows/export.yml",
            ".github/actions/setup-zola/action.yaml",
            "templates/shuyi-default/base/scripts/setup-linux.sh",
            "scripts/install.ps1",
            "tools/run.cmd",
            "tools/run.bat",
            ".devcontainer/book/Dockerfile",
            "Dockerfile.ci",
        ] {
            assert!(runs_commands(path), "{path}");
        }
        // Help written for a person is not read.
        for path in [
            "crates/cli/src/export/desktop.rs",
            "skills/shuyi-new-game/SKILL.md",
            "docs/targets/playdate.md",
            "site/content/learn/book/quick-start.md",
            ".cargo/config.toml",
            "scripts/README",
        ] {
            assert!(!runs_commands(path), "{path}");
        }
    }
}
