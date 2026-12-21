//! What the engine recommends beside it, and `doctor`'s check of it.
//!
//! Shuyi Crew and Shuyi Studio are a sidecar install (ADR-0248): the engine
//! names them to recommend them, in `shuyi new`'s closing lines, this
//! optional row of `doctor`, the install scripts' last lines and the
//! install docs, and never needs them. A game without them works as
//! before, `doctor` passes without them, and no command installs them.
//!
//! This file is the one place under `crates/` that `cargo xtask
//! check-siblings` lets name them, so the text is written once, here, and
//! the scripts and the docs copy it: a test below holds each copy to it.

use super::{Check, Probe, fail, first_line, optional, pass};

/// The name of `doctor`'s row, and the program it looks for.
pub(crate) const CHECK: &str = "shuyi-crew";

/// The recommendation, for people: its prose, then each install command
/// on a line of its own, indented by two spaces. `shuyi new` ends with it,
/// and `site/static/install.sh`, `site/static/install.ps1`, `README.md` and
/// the book's quick start copy it. It holds no quote, `$`, backtick or
/// backslash, so the scripts print it as written.
pub(crate) const RECOMMENDATION: &str = "\
For best results, use Shuyi Crew and Shuyi Studio beside the engine.
Shuyi Crew runs many coding agents on one game at once, and Shuyi Studio
makes Claude Code one pane for that work. Each is its own install, and
no game needs them:
  cargo install shuyi-crew --locked
  claude plugin install shuyi-studio --marketplace ibasho-corp/shuyi-crew
";

/// The install commands of [`RECOMMENDATION`]: its indented lines.
fn commands() -> impl Iterator<Item = &'static str> {
    RECOMMENDATION
        .lines()
        .filter_map(|line| line.strip_prefix("  "))
}

/// The prose of [`RECOMMENDATION`], its lines joined by spaces.
fn prose() -> String {
    RECOMMENDATION
        .lines()
        .filter(|line| !line.starts_with("  "))
        .collect::<Vec<_>>()
        .join(" ")
}

/// `doctor`'s optional row: the version of the `shuyi-crew` on `PATH`, or
/// the recommendation with its commands. It never fails `doctor`, and its
/// `install` stays empty: that field is what `shuyi setup` runs.
pub(super) fn check(probe: &dyn Probe) -> Check {
    if let Some(version) = probe.output(CHECK, &["--version"]) {
        return optional(pass(CHECK, first_line(&version)));
    }
    let said = prose();
    let commands: Vec<String> = commands().map(|c| format!("`{c}`")).collect();
    let help = format!(
        "optional: {}{} {}",
        said[..1].to_lowercase(),
        &said[1..],
        commands.join(" and ")
    );
    optional(fail(CHECK, None, help))
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;

    use super::super::tests::rust;
    use super::super::{DoctorInput, doctor, text};
    use super::*;
    use crate::contract::codes;

    /// A Windows machine that passes every check `doctor` needs.
    fn passing() -> super::super::tests::Fake {
        let targets = "x86_64-pc-windows-msvc\nwasm32-unknown-unknown\n";
        rust("x86_64-pc-windows-msvc").with("rustup target list --installed", targets)
    }

    /// The row of `doctor`'s answer on `machine`.
    fn row(machine: &super::super::tests::Fake) -> Check {
        let answer = doctor(machine, &DoctorInput::default());
        let output = answer.result.unwrap();
        output.checks.into_iter().find(|c| c.name == CHECK).unwrap()
    }

    #[test]
    fn found_it_passes_with_its_version() {
        let machine = passing().with("shuyi-crew --version", "shuyi-crew 0.2.0\n");
        let check = row(&machine);
        assert!(check.ok && check.optional, "{check:?}");
        assert_eq!(check.found.as_deref(), Some("shuyi-crew 0.2.0"));
        assert_eq!((check.help, check.install), (None, None));
    }

    #[test]
    fn not_found_it_recommends_them_and_installs_nothing() {
        let check = row(&passing());
        assert!(!check.ok && check.optional, "{check:?}");
        assert_eq!(check.install, None, "shuyi setup never installs it");
        let help = check.help.unwrap();
        assert!(
            help.starts_with("optional: for best results, use "),
            "{help}"
        );
        for command in commands() {
            assert!(help.contains(&format!("`{command}`")), "{help}");
        }
        let said = text(&doctor(&passing(), &DoctorInput::default()).result.unwrap());
        assert!(
            said.contains("  --   shuyi-crew\n       help: optional: for best results"),
            "{said}"
        );
    }

    /// Found or not, `doctor`'s verdict is what the other checks make it.
    #[test]
    fn it_never_changes_doctors_verdict() {
        let found =
            |m: super::super::tests::Fake| m.with("shuyi-crew --version", "shuyi-crew 0.2.0\n");
        let failing = rust("x86_64-pc-windows-msvc");
        for (machine, ok) in [(passing(), true), (failing, false)] {
            for machine in [machine.clone(), found(machine)] {
                let answer = doctor(&machine, &DoctorInput::default());
                assert_eq!(answer.ok, ok, "{answer:?}");
                assert_eq!(answer.code.is_some(), !ok, "{answer:?}");
                if !ok {
                    assert_eq!(answer.code.as_deref(), Some(codes::TOOLCHAIN.0));
                }
            }
        }
    }

    /// The text stays one the scripts print as written, and a terminal
    /// shows whole.
    #[test]
    fn the_text_is_plain_and_short() {
        for line in RECOMMENDATION.lines() {
            assert!(!line.contains(['"', '\'', '$', '`', '\\']), "{line}");
            assert!(line.len() <= 76, "{line}");
        }
        assert_eq!(commands().count(), 2);
    }

    /// The repository's root, where the copies are.
    fn root() -> &'static Path {
        Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))
    }

    fn read(file: &str) -> String {
        fs::read_to_string(root().join(file)).unwrap_or_else(|e| panic!("{file}: {e}"))
    }

    /// The lines a script prints, in its file's order: each `say "…"` of
    /// `install.sh`, and each `Write-Host '…'` or `Write-Host "…"` of
    /// `install.ps1` with its `shuyi-install: ` taken off.
    fn printed(script: &str) -> Vec<String> {
        script
            .lines()
            .filter_map(|line| {
                let line = line.trim();
                let quoted = line
                    .strip_prefix("say ")
                    .or_else(|| line.strip_prefix("Write-Host "))?;
                let quote = quoted.chars().next().filter(|c| matches!(c, '"' | '\''))?;
                let inner = quoted.strip_prefix(quote)?.strip_suffix(quote)?;
                Some(
                    inner
                        .strip_prefix("shuyi-install: ")
                        .unwrap_or(inner)
                        .to_owned(),
                )
            })
            .collect()
    }

    /// Each install script prints the recommendation last, line for line.
    #[test]
    fn the_install_scripts_print_it_last() {
        let want: Vec<&str> = RECOMMENDATION.lines().collect();
        for file in ["site/static/install.sh", "site/static/install.ps1"] {
            let said = printed(&read(file));
            let last = &said[said.len().saturating_sub(want.len())..];
            assert_eq!(last, want, "{file} must end with the recommendation");
        }
    }

    /// The README's and the book's install sections carry its prose as one
    /// paragraph (however it is wrapped) and each command as a line.
    #[test]
    fn the_install_docs_carry_it() {
        let flat = |text: &str| text.split_whitespace().collect::<Vec<_>>().join(" ");
        for file in ["README.md", "site/content/learn/book/quick-start.md"] {
            let doc = read(file);
            assert!(
                flat(&doc).contains(&prose()),
                "{file}: no paragraph `{}`",
                prose()
            );
            for command in commands() {
                assert!(
                    doc.lines().any(|line| line.trim() == command),
                    "{file}: no line `{command}`"
                );
            }
        }
    }
}
