//! `cargo xtask tickets docs <NNNN> [--limit N]` (ticket 4047): the docs
//! search's hits for a ticket's title, as `shuyi docs` prints them, so a
//! worker starting it sees the pages that answer it. Shuyi Crew's
//! `context.docs` runs it.
//!
//! It runs the `shuyi` binary of this checkout (`cargo run -q -p
//! shuyi-cli -- docs <title> --limit N`), not the search's library: the
//! ticket commands run in the light build (`cargo xtask-process`, ADR-0236),
//! which builds none of the engine's crates, and the binary's corpus is
//! this checkout's, the revision the search answers for (ADR-0154).

use std::path::Path;

use super::{footprint, show};
use crate::api::Runner;

/// The hits it asks for when `--limit` names no number.
pub const DEFAULT_LIMIT: u32 = 10;

/// The hits for ticket `id`'s title, at most `limit`, as `shuyi docs`
/// prints them; an error naming `id` when no ticket has it, or saying why
/// the search failed.
pub fn run(root: &Path, id: &str, limit: u32, runner: &dyn Runner) -> Result<String, String> {
    let title = show::item(id, &footprint::ticket_file(root, id)?)?.title;
    let limit = limit.to_string();
    let args = [
        "run",
        "-q",
        "-p",
        "shuyi-cli",
        "--",
        "docs",
        title.as_str(),
        "--limit",
        limit.as_str(),
    ];
    let ran = runner.run(root, "cargo", &args)?;
    if ran.ok {
        Ok(ran.stdout)
    } else {
        Err(format!(
            "`cargo {}` failed: {}",
            args.join(" "),
            ran.stderr.trim()
        ))
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::path::PathBuf;

    use super::*;
    use crate::api::Ran;

    /// Records what it was asked to run, and answers `ok` with a hit.
    struct Fake {
        ok: bool,
        asked: RefCell<Vec<String>>,
    }

    impl Runner for Fake {
        fn run(&self, _: &Path, program: &str, args: &[&str]) -> Result<Ran, String> {
            self.asked.borrow_mut().push(program.to_owned());
            self.asked
                .borrow_mut()
                .extend(args.iter().map(|&a| a.to_owned()));
            Ok(Ran {
                code: None,
                ok: self.ok,
                stdout: "1234  Play a sound  [learn]\n".to_owned(),
                stderr: "no such crate".to_owned(),
            })
        }
    }

    fn fixture(name: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!("xtask-tickets-docs-{name}"));
        let _ = std::fs::remove_dir_all(&root);
        let open = root.join("tickets/open");
        std::fs::create_dir_all(&open).unwrap();
        std::fs::create_dir_all(root.join("tickets/done")).unwrap();
        std::fs::write(
            open.join("9001-a-fixture.md"),
            "---\nid: \"9001\"\ntitle: \"Play a sound when a door opens\"\nstatus: todo\n---\n\n# 9001\n",
        )
        .unwrap();
        root
    }

    #[test]
    fn the_title_goes_to_the_search_and_its_hits_come_back_as_printed() {
        let root = fixture("hits");
        let fake = Fake {
            ok: true,
            asked: RefCell::new(Vec::new()),
        };
        let out = run(&root, "9001", 3, &fake).unwrap();
        assert_eq!(out, "1234  Play a sound  [learn]\n");
        assert_eq!(
            fake.asked.into_inner(),
            [
                "cargo",
                "run",
                "-q",
                "-p",
                "shuyi-cli",
                "--",
                "docs",
                "Play a sound when a door opens",
                "--limit",
                "3"
            ]
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn an_unknown_id_and_a_failed_search_are_errors() {
        let root = fixture("errors");
        let fails = Fake {
            ok: false,
            asked: RefCell::new(Vec::new()),
        };
        let unknown = run(&root, "9002", 10, &fails).unwrap_err();
        assert!(unknown.contains("no ticket 9002"), "{unknown}");
        let failed = run(&root, "9001", 10, &fails).unwrap_err();
        assert!(failed.contains("no such crate"), "{failed}");
        let _ = std::fs::remove_dir_all(&root);
    }
}
