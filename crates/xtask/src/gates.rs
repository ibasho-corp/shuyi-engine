//! `cargo xtask gates` (ticket 2054): the local gates a diff needs, run
//! fast to slow, and a summary block for the PR's body.
//!
//! Which gates a diff needs comes from CI's own rules: the classifier that
//! `.github/workflows/changes.yml` sources, `scripts/ci-changes.sh`, is
//! read at run time, and its `case`
//! arms decide the `code`, `crates` and `sound` outputs for the diff's
//! paths, as they do on a pull request. Each gate names the CI job it
//! mirrors and the output that job's `if:` reads; a test holds [`GATES`]
//! to `ci.yml`'s jobs, so a job CI gains is a gate here, or a CI-only one
//! with its reason.
//!
//! A local run narrows some gates further ([`Local`]), never CI: the site
//! runs only for what it reads, the tutorial's locks for a manifest or a
//! lock (ticket 2073), and the five gates that build whole games (the
//! templates, the skill examples, the tutorial's tries and the exercises)
//! only when a path a game is built from changed ([`builds_a_game`]), or
//! one of the gate's own paths or its runner in xtask (ticket 3501). CI
//! still runs those on every code diff: it is the net for anything a local
//! rule misses.
//!
//! The commands are this table's. The `run-gates` skill's table of gates
//! is generated from it ([`skill_table`], `cargo xtask check-context
//! --write`, ticket 3513), and each gate names the file of the skill's
//! `reference/` that holds its job's detail, which a failure points at.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::io::{Read, Write as _};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

#[cfg(test)]
use serde_norway::Value;

use crate::{exercises, tries};

/// Which of CI's filters a gate's job runs under: the output of
/// `changes.yml` its `if:` reads, or none. The output is named, not a
/// variant of its own, so a gate's filter goes with the gate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Filter {
    /// No filter: every pull request runs it.
    Always,
    /// `needs.changes.outputs.<name>`.
    Output(&'static str),
}

/// `code`: anything but docs-only paths.
const CODE: Filter = Filter::Output("code");
/// `crates`: the crates or what builds them.
const CRATES: Filter = Filter::Output("crates");

impl Filter {
    /// The output's name in `changes.yml`, if any.
    fn output(self) -> Option<&'static str> {
        match self {
            Self::Always => None,
            Self::Output(name) => Some(name),
        }
    }
}

/// A narrower rule a local run adds to CI's filter.
#[derive(Debug, Clone, Copy)]
pub enum Local {
    /// As CI.
    AsCi,
    /// Only when a changed path starts with one of these.
    Under(&'static [&'static str]),
    /// Only when a changed path satisfies the test; the text says what the
    /// test looks for, for the summary.
    When(&'static str, fn(&str) -> bool),
}

/// Whether `--fast` runs a gate.
#[derive(Debug, Clone, Copy)]
pub enum Fast {
    /// Not with `--fast`.
    No,
    /// With `--fast`, when it applies.
    Yes,
    /// With `--fast`, only when a changed path ends with this.
    IfChanged(&'static str),
    /// With `--fast`, only when a changed path satisfies the test; the text
    /// says what the test looks for, for the summary. A full run is as
    /// [`Local`] says (ticket 3946).
    IfTouches(&'static str, fn(&str) -> bool),
}

/// One gate: the CI job it mirrors, when it applies, and its commands, or
/// why it is CI's alone.
#[derive(Debug, Clone, Copy)]
pub struct Gate {
    /// Its name in the summary.
    pub name: &'static str,
    /// The `ci.yml` job it mirrors.
    pub job: &'static str,
    /// The job's filter.
    pub filter: Filter,
    /// What a local run adds to the filter.
    pub local: Local,
    /// Whether `--fast` runs it.
    pub fast: Fast,
    /// Folders removed before it runs, from the root.
    pub fresh: &'static [&'static str],
    /// Its commands, in order: an optional `dir: ` before the command
    /// (from the root), `NAME=value` words, then the program and its
    /// arguments. A word may be in double quotes; `{root}` is the root.
    pub steps: &'static [&'static str],
    /// Why CI alone runs it, when it does.
    pub ci_only: Option<&'static str>,
    /// What to say after a failure: how to fix it.
    pub hint: Option<&'static str>,
    /// The file of [`REFERENCE`] that holds its job's detail: what it
    /// checks, how to run it alone, how to fix it.
    pub reference: &'static str,
}

/// The `run-gates` skill's folder of each job's detail, from the root.
pub const REFERENCE: &str = ".claude/skills/run-gates/reference";

/// The reference of a gate whose job no file of its own covers: when CI
/// fails, and how to read its job.
const CI_FAILS: &str = "ci-fails.md";

const fn gate(name: &'static str, job: &'static str, filter: Filter) -> Gate {
    Gate {
        name,
        job,
        filter,
        local: Local::AsCi,
        fast: Fast::No,
        fresh: &[],
        steps: &[],
        ci_only: None,
        hint: None,
        reference: CI_FAILS,
    }
}

impl Gate {
    const fn steps(mut self, steps: &'static [&'static str]) -> Self {
        self.steps = steps;
        self
    }

    const fn fast(mut self, fast: Fast) -> Self {
        self.fast = fast;
        self
    }

    const fn local(mut self, local: Local) -> Self {
        self.local = local;
        self
    }

    const fn fresh(mut self, fresh: &'static [&'static str]) -> Self {
        self.fresh = fresh;
        self
    }

    const fn hint(mut self, hint: &'static str) -> Self {
        self.hint = Some(hint);
        self
    }

    const fn ci_only(mut self, why: &'static str) -> Self {
        self.ci_only = Some(why);
        self
    }

    const fn reference(mut self, file: &'static str) -> Self {
        self.reference = file;
        self
    }

    /// What a failure of `what` says: it, the hint, and the file to read.
    fn failure(&self, what: &str) -> String {
        let hint = self.hint.map_or_else(String::new, |h| format!("; {h}"));
        format!("{what}{hint}; see {REFERENCE}/{}", self.reference)
    }
}

/// Where a gate runs, in a word or two, for the skill's table.
fn runs(gate: &Gate) -> &'static str {
    if gate.ci_only.is_some() {
        return "CI only";
    }
    match gate.fast {
        Fast::Yes => "fast",
        Fast::IfChanged(_) | Fast::IfTouches(..) => "fast if touched",
        Fast::No => "full",
    }
}

/// The `run-gates` skill's table of gates, one row a gate in [`GATES`]'s
/// order: its name, its CI job, where it runs and its reference file. The
/// skill holds it between two markers (`cargo xtask check-context`).
pub fn skill_table() -> String {
    table_of(GATES)
}

/// [`skill_table`] of `gates`, with `|` in a cell escaped.
fn table_of(gates: &[Gate]) -> String {
    let cell = |text: &str| text.replace('|', "\\|");
    let mut out = String::from("| Gate | CI job | Runs | Reference |\n| --- | --- | --- | --- |\n");
    for gate in gates {
        let _ = writeln!(
            out,
            "| {} | {} | {} | {} |",
            cell(gate.name),
            cell(gate.job),
            runs(gate),
            cell(gate.reference)
        );
    }
    out
}

/// The jobs of `ci.yml` that are no gate: the classifier, the checks
/// that read other jobs' results, and `crew-status`, which reports them to
/// Shuyi Crew on `main` (ticket 3772).
#[cfg(test)]
pub const NOT_GATES: &[&str] = &["changes", "api-label", "ci-result", "crew-status", "reuse"];

/// The tutorial steps' source: the patches and the locks, from the root.
const TUTORIAL_SOURCE: &str = "site/tutorial-steps";

/// Whether a changed path can make a tutorial step's lock stale: a
/// manifest or lock of the engine's crates, the root's, or the steps and
/// their source (their locks are kept there).
fn touches_tutorial_locks(path: &str) -> bool {
    let file = path.rsplit('/').next().unwrap_or(path);
    let manifest = file == "Cargo.toml" || file == "Cargo.lock";
    (manifest && (path.starts_with("crates/") || !path.contains('/')))
        || path.starts_with("site/tutorial/")
        || under(path, TUTORIAL_SOURCE)
}

/// Whether a changed path can change what `cargo xtask tutorial-steps
/// --check` finds (ticket 2858): a step's folder, its source (the patches
/// and the locks), or the tool.
fn touches_tutorial_steps(path: &str) -> bool {
    [exercises::STEPS, TUTORIAL_SOURCE]
        .iter()
        .any(|dir| under(path, dir))
        || xtask_module(path, &["tutorial_steps"])
}

/// Whether a changed path can change what the skill loaders' check finds
/// (ticket 3946): a shared skill, a Codex loader, the skill pack, or the
/// script that writes the loaders.
fn touches_skills(path: &str) -> bool {
    [".claude/skills", ".agents/skills", "skills"]
        .iter()
        .any(|dir| under(path, dir))
        || path == "scripts/sync-agent-skills.ps1"
}

/// What [`builds_a_game`] looks for, in words, for the summary's reasons.
macro_rules! game_inputs {
    () => {
        "crates/ outside xtask and the tests, templates/, skills/, .cargo/, docs/modules.ron, the licenses, the root's Cargo.toml, Cargo.lock and rust-toolchain.toml"
    };
}

/// The folders whose files every game the gates build reads: `shuyi new`
/// embeds the templates and the skill pack; the engine's crates are its
/// dependencies.
const GAME_FOLDERS: [&str; 3] = ["templates", "skills", ".cargo"];

/// The files every game the gates build reads: the catalog (`shuyi new`'s
/// modules), the licenses (its notices) and what builds the engine.
const GAME_FILES: [&str; 6] = [
    "Cargo.toml",
    "Cargo.lock",
    "rust-toolchain.toml",
    "docs/modules.ron",
    "LICENSE-MIT",
    "LICENSE-APACHE",
];

/// Whether `path` is `dir` or under it.
fn under(path: &str, dir: &str) -> bool {
    path.strip_prefix(dir)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}

/// Whether `path` is a test's alone: under a `tests` or `benches` folder, a
/// `tests.rs`, or an insta snapshot. No game is built from it.
fn test_only(path: &str) -> bool {
    let mut segments = path.split('/').collect::<Vec<_>>();
    let file = segments.pop().unwrap_or(path);
    file == "tests.rs"
        || Path::new(file)
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("snap"))
        || segments.iter().any(|s| *s == "tests" || *s == "benches")
}

/// Whether a changed path can change a game the slow gates build (ticket
/// 3501): a new game's from `shuyi new`, a skill's worked example, a
/// tutorial step's copy or the book's game. Each is made by `shuyi-cli` or
/// depends on the engine's crates, so it reads their code outside the tests
/// (not xtask's, which builds none of them), the folders of
/// [`GAME_FOLDERS`] and the files of [`GAME_FILES`].
pub(crate) fn builds_a_game(path: &str) -> bool {
    if under(path, "crates") {
        return !under(path, "crates/xtask") && !test_only(path);
    }
    GAME_FOLDERS.iter().any(|dir| under(path, dir)) || GAME_FILES.contains(&path)
}

/// Whether `path` is one of xtask's modules `names`: its file or its folder.
fn xtask_module(path: &str, names: &[&str]) -> bool {
    names.iter().any(|name| {
        path.strip_prefix("crates/xtask/src/")
            .and_then(|rest| rest.strip_prefix(name))
            .is_some_and(|rest| rest == ".rs" || rest.starts_with('/'))
    })
}

/// Whether a changed path can change what `cargo xtask skill-examples`
/// does: a game's inputs, or its runner (`skills`, and `script`, which
/// runs each example's steps).
fn touches_skill_examples(path: &str) -> bool {
    builds_a_game(path) || xtask_module(path, &["skills", "script"])
}

/// Whether a changed path can change what `cargo xtask tutorial-tries
/// --check` does: a game's inputs, the paths of `tries`' constants (the
/// steps, [`tries::STEPS`], with the list of tries; the pictures,
/// [`tries::PICTURES`]; the pages, [`tries::PAGES`]; the book's game,
/// [`tries::SNIPPETS`]), or its runner.
fn touches_tutorial_tries(path: &str) -> bool {
    builds_a_game(path)
        || [tries::STEPS, tries::PICTURES, tries::SNIPPETS]
            .iter()
            .chain(&tries::PAGES)
            .any(|dir| under(path, dir))
        || xtask_module(path, &["tries"])
}

/// Whether a changed path can change what `cargo xtask exercises` does: a
/// game's inputs, the paths of `exercises`' constants (the steps,
/// [`exercises::STEPS`]; the checks, [`exercises::EXERCISES`]; the steps'
/// pages, [`exercises::PAGES`]), or its runner and what it calls (`book`,
/// `llms` through it, and `tries`' `copy_tree`).
fn touches_exercises(path: &str) -> bool {
    builds_a_game(path)
        || [exercises::STEPS, exercises::EXERCISES, exercises::PAGES]
            .iter()
            .any(|dir| under(path, dir))
        || xtask_module(path, &["exercises", "book", "llms", "tries"])
}

/// The templates' rule: both build a new game, and their steps are their
/// gate's own, so no runner of xtask's matters.
const BUILDS_A_GAME: Local = Local::When(
    concat!(
        "nothing changed that a new game builds from (",
        game_inputs!(),
        ")"
    ),
    builds_a_game,
);

/// Every gate, fast to slow: a run stops at the first failure.
pub const GATES: &[Gate] = &[
    gate("fmt", "lint", CODE)
        .reference("code.md")
        .fast(Fast::Yes)
        .steps(&["cargo fmt --all --check"]),
    gate("typos", "tickets", Filter::Always)
        .reference("tickets.md")
        .fast(Fast::Yes)
        .steps(&["typos"]),
    gate("ticket-lint", "tickets", Filter::Always)
        .reference("tickets.md")
        .fast(Fast::Yes)
        .steps(&["cargo xtask ticket-lint {pr-branch}"]),
    gate("engine lint", "test", CODE)
        .reference("engine-lint.md")
        .fast(Fast::IfChanged(".rs"))
        .steps(&["cargo run -q -p shuyi-cli --locked -- lint"]),
    // The template's, the examples', the snippets' and the skills' imports
    // through the preludes (ADR-0161).
    gate("imports", "checks", CODE)
        .reference("code.md")
        .fast(Fast::Yes)
        .steps(&["cargo xtask check-imports"]),
    gate("skill loaders", "tickets", Filter::Always)
        .reference("tickets.md")
        .fast(Fast::IfTouches(
            "no skill, loader or the loaders' generator changed",
            touches_skills,
        ))
        .steps(&["pwsh -File scripts/sync-agent-skills.ps1 -Check"]),
    // The book's project's steps as their source makes them (ticket 2858,
    // ADR-0168): a few seconds of `git apply`. In `checks`: it needs the
    // engine's crates, which `tickets`' light xtask has none of (ticket
    // 3963), and reads only code paths.
    gate("tutorial steps", "checks", CODE)
        .reference("tutorial.md")
        .fast(Fast::Yes)
        .local(Local::When(
            "nothing changed under site/tutorial/ or site/tutorial-steps/, nor the tool (xtask's tutorial_steps)",
            touches_tutorial_steps,
        ))
        .hint(
            "record a step's edit: cargo xtask tutorial-steps --record NN, or make the steps from the source again: --write",
        )
        .steps(&["cargo xtask tutorial-steps --check"]),
    // A crate's copy of the workspace's lints (ticket 3261).
    gate("lint copy", "checks", CODE)
        .reference("code.md")
        .fast(Fast::Yes)
        .steps(&["cargo xtask lint-copy"]),
    // A limit of the sound gates' budget loosens only with a higher
    // `version` and a `raises` entry naming two sightings and a ticket
    // (ticket 3364): a second's read. In `xtask-tests`, which runs on every
    // push: the ticket is looked for in tickets/, which a docs-only push
    // changes, and it needs the engine's build, which `tickets` has none
    // of (ticket 4239).
    gate("sound budget", "xtask-tests", Filter::Always)
        .reference("tickets.md")
        .fast(Fast::Yes)
        .hint(
            "add a `raises` entry to tools/sound-parity/budget.ron (path, from, to, two \
             sightings, the ticket) and raise its `version`, or keep the limit",
        )
        .steps(&["cargo xtask sound-parity budget --base origin/main"]),
    // Nothing the engine ships names or needs its siblings (tickets 3756
    // and 3771, ADR-0214): a mention in a shipped crate, a template or a
    // pack skill's step counts, whatever the PR touches. The engine's own
    // hooks, workflows and gates may run Shuyi Crew, and aren't read.
    gate("siblings", "tickets", Filter::Always)
        .reference("tickets.md")
        .fast(Fast::Yes)
        .hint(
            "open the pack skill's step with the condition ADR-0214 gives, or drop the mention \
             from what the engine ships",
        )
        .steps(&["cargo xtask check-siblings"]),
    // No file of the engine imports Blender's API, `bpy`: a script that
    // calls it is GPL (ticket 4007, ADR-0227 §5), whatever the PR touches.
    gate("no bpy", "tickets", Filter::Always)
        .reference("tickets.md")
        .fast(Fast::Yes)
        .hint("describe Blender's call in prose or a single call in backticks; a script stays the game's")
        .steps(&["cargo xtask check-bpy"]),
    // The engine's Windows GNU builds link with lld (ticket 3980): the
    // configuration's link-arg and env, and each workflow job that builds
    // for the target.
    gate("lld", "tickets", Filter::Always)
        .reference("tickets.md")
        .fast(Fast::Yes)
        .local(Local::Under(&[
            ".cargo/config.toml",
            ".github/workflows",
            "crates/xtask/src/lld.rs",
        ]))
        .hint("keep .cargo/config.toml's lld flags, and say them in the job's RUSTFLAGS (ticket 3980)")
        .steps(&["cargo xtask check-lld"]),
    // The Shuyi Crew pin's ledger holds the pin (tickets 3772 and 3775):
    // locally, when the pin (`tools/crew/`), its ledger or their
    // reader changed.
    gate("crew pin", "tickets", Filter::Always)
        .reference("tickets.md")
        .fast(Fast::Yes)
        .local(Local::Under(&[
            "tools/crew/",
            "docs/crew-pins.md",
            "crates/xtask/src/crew",
        ]))
        .hint("add the pin's move to docs/crew-pins.md (the work-ticket skill, *A Crew pin PR*)")
        .steps(&["cargo xtask crew-pin --check"]),
    gate("tickets' checks", "tickets", Filter::Always).reference("tickets.md").steps(&[
        "cargo xtask check-links",
        "cargo xtask changelog >null",
        "cargo xtask check-pins",
        "cargo xtask check-workflows",
        "cargo xtask check-toolchain",
        "cargo xtask ci-jobs --check",
        "cargo xtask check-devcontainers",
        "cargo xtask check-docs",
        "cargo xtask check-context",
        "cargo xtask check-platform-facts",
        "cargo xtask check-games",
        "cargo xtask check-guides",
        "cargo xtask check-paths",
        "cargo xtask check-install",
        "cargo xtask check-readme",
        "cargo xtask check-merges",
        "cargo xtask check-license-text",
        "cargo xtask docs-rules",
    ]),
    // `check-publish --index` needs the network: CI's `checks` job runs it.
    gate("layers", "checks", CODE)
        .reference("code.md")
        .steps(&["cargo xtask check-layers", "cargo xtask check-publish"]),
    // CI runs it on every pull request; it reads the site, the problem
    // codes, the examples (Hello, Grid's files, each one's preview.png and
    // shots/), the tickets (the feature cards), the guides (the book's,
    // copied by `site-data`) and the skills (the how-to pages, written by
    // `site-data`, ticket 2843).
    // As CI: the codes' pages, the playground's files, the previews and the
    // shots are written before `zola check` reads them (ticket 3540).
    gate("site", "site", Filter::Always)
        .reference("site.md")
        .local(Local::Under(&[
            "site/",
            "crates/cli/errors/",
            "examples/",
            "tickets/",
            "docs/guides/",
            "skills/",
        ]))
        .steps(&[
            "bash site/errors.sh",
            "cargo xtask site-data --site site",
            "bash site/copy-playground.sh",
            "bash site/copy-previews.sh",
            "bash site/copy-shots.sh",
            "site: zola check --skip-external-links",
            "cargo xtask check-book",
            "bash site/check-build.sh",
        ]),
    // CI's `tutorial` job builds and tests the ten steps; whether a lock is
    // stale takes seconds: `cargo metadata --locked` fails on a lock it
    // would have to change (ticket 2073).
    gate("tutorial locks", "tutorial", CODE)
        .reference("tutorial.md")
        .local(Local::When(
            "nothing changed: no Cargo.toml or Cargo.lock under crates/, no root Cargo.toml or Cargo.lock, nothing under site/tutorial/ or site/tutorial-steps/",
            touches_tutorial_locks,
        ))
        .hint(
            "refresh the locks: for step in site/tutorial/*/; do (cd \"$step\" && cargo metadata --format-version 1 > /dev/null); done; cargo xtask tutorial-steps --locks",
        )
        .steps(&[
        "site/tutorial/01-new: cargo metadata --locked --format-version 1 >null",
        "site/tutorial/02-board: cargo metadata --locked --format-version 1 >null",
        "site/tutorial/03-walk: cargo metadata --locked --format-version 1 >null",
        "site/tutorial/04-push: cargo metadata --locked --format-version 1 >null",
        "site/tutorial/05-undo: cargo metadata --locked --format-version 1 >null",
        "site/tutorial/06-levels: cargo metadata --locked --format-version 1 >null",
        "site/tutorial/07-save: cargo metadata --locked --format-version 1 >null",
        "site/tutorial/08-polish: cargo metadata --locked --format-version 1 >null",
        "site/tutorial/09-test: cargo metadata --locked --format-version 1 >null",
        "site/tutorial/10-ship: cargo metadata --locked --format-version 1 >null",
        ]),
    gate("clippy", "clippy", CODE).reference("code.md").steps(&[
        "cargo clippy --workspace --all-targets --features shuyi-app/capture,hello-grid/capture --locked -- -D warnings",
    ]),
    gate("docs", "checks", CODE).reference("code.md").steps(&[
        "RUSTDOCFLAGS=\"-D warnings\" cargo doc --workspace --no-deps --locked",
        "cargo xtask check-doc-examples",
    ]),
    // `--all-features`, as CI's action passes it: the features off by
    // default bring outside crates too (`net`'s TLS, ticket 2617).
    gate("deny", "lint", CODE).reference("code.md").steps(&[
        "cargo deny --all-features check",
        "cargo deny --all-features --manifest-path tools/crew/Cargo.toml --config deny.toml check",
    ]),
    // `cargo-machete` itself: started by cargo under `cargo xtask`, it
    // reads its subcommand's name as a folder to check.
    gate("machete", "lint", CODE).reference("code.md").steps(&["cargo-machete"]),
    // CI's `test` runs the tests on nextest, then the doctests on cargo
    // (ADR-0206); here `cargo test` runs both, and a person needs no nextest.
    gate("test", "test", CODE)
        .reference("code.md")
        .steps(&["cargo test --workspace --exclude xtask --locked --no-fail-fast"]),
    // xtask's tests read the repository's docs and tickets, so CI runs them
    // on every push, never reused (ticket 4236, ADR-0243).
    gate("xtask", "xtask-tests", Filter::Always)
        .reference("code.md")
        .steps(&["cargo test -p xtask --locked --no-fail-fast"]),
    // The host test denies its warnings through cargo's `build.warnings`,
    // not `RUSTFLAGS`: the flags are part of every unit's hash, so they
    // built each dependency again; the setting is not (ticket 2079). The
    // first build has none of the default engine's kits; the kits' own
    // lines build them, so each stays `no_std` (ADR-0173). The host test
    // has every kit: each crate's dev-dependency on itself names them.
    gate("no-std", "no-std", CODE).reference("code.md").steps(&[
        "cargo build -p shuyi-core -p shuyi-ui -p shuyi-platform -p shuyi-alloc-count -p shuyi-procgen -p shuyi-ecs --no-default-features --target thumbv7em-none-eabihf --locked",
        "cargo build -p shuyi-core --no-default-features --features bots --target thumbv7em-none-eabihf --locked",
        "cargo build -p shuyi-ui --no-default-features --features grid,dialogue,cinematic --target thumbv7em-none-eabihf --locked",
        "cargo build -p shuyi-assets --no-default-features --target thumbv7em-none-eabihf --locked",
        "cargo build -p shuyi-assets --no-default-features --features sfx,corners,parts --target thumbv7em-none-eabihf --locked",
        "cargo build -p shuyi-assets --no-default-features --features json --target thumbv7em-none-eabihf --locked",
        "cargo build -p shuyi-ui --no-default-features --features raster,parts --target thumbv7em-none-eabihf --locked",
        "cargo build -p shuyi-platform --no-default-features --features capture,grid,dialogue,bots --target thumbv7em-none-eabihf --locked",
        "RUSTFLAGS=\"--cfg shuyi_playdate_sdk\" cargo build -p shuyi-playdate --target thumbv7em-none-eabihf --locked",
        "cargo build -p hello-grid --lib --no-default-features --features playdate --target thumbv7em-none-eabihf --locked",
        "cargo xtask check-no-std",
        "CARGO_BUILD_WARNINGS=deny cargo test -p shuyi-core -p shuyi-ui -p shuyi-platform -p shuyi-sound -p shuyi-procgen -p shuyi-ecs --no-default-features --locked --no-fail-fast",
    ]),
    // The default engine without its kits, the macroquad backend's too, and
    // `shuyi-ui` with each kit off in turn (ADR-0173): a part of one that
    // another part names fails here.
    gate("modules", "modules", CODE).reference("code.md").steps(&[
        "cargo xtask check-modules",
        "CARGO_BUILD_WARNINGS=deny cargo check -p shuyi-ui --no-default-features --features std --locked",
        "CARGO_BUILD_WARNINGS=deny cargo check -p shuyi-ui --no-default-features --features std,dialogue,cinematic --locked",
        "CARGO_BUILD_WARNINGS=deny cargo check -p shuyi-ui --no-default-features --features std,grid,cinematic --locked",
        "CARGO_BUILD_WARNINGS=deny cargo check -p shuyi-ui --no-default-features --features std,grid,dialogue --locked",
        "CARGO_BUILD_WARNINGS=deny cargo check -p shuyi-core --no-default-features --features std --locked",
        "CARGO_BUILD_WARNINGS=deny cargo check -p shuyi-platform --no-default-features --features std --locked",
        "CARGO_BUILD_WARNINGS=deny cargo check -p shuyi --no-default-features --features std --locked",
        "CARGO_BUILD_WARNINGS=deny cargo check -p shuyi --no-default-features --features std,app --locked",
        "cargo build -p shuyi --locked",
        "cargo test -p shuyi --all-features --locked",
    ]),
    gate("wasm", "wasm", CODE).reference("code.md").steps(&[
        "examples/hello-grid: cargo shuyi check --target all",
        "examples/snake: cargo shuyi check --target all",
        "examples/trails: cargo shuyi check --target all",
        "examples/embers: cargo shuyi check --target all",
        "cargo clippy --target wasm32-unknown-unknown -p shuyi-app --features capture --lib --examples --locked -- -D warnings",
        "cargo clippy --target wasm32-unknown-unknown -p shuyi-script --lib --locked -- -D warnings",
        "examples/hello-grid: cargo shuyi web --release",
        "examples/snake: cargo shuyi web --release",
        "examples/trails: cargo shuyi web --release",
        "examples/embers: cargo shuyi web --release",
    ]),
    // The demo games are made fresh each run and never edited, so their
    // one target folder keeps no incremental cache: half its disk, and no
    // slower (ticket 2074). Only these steps write there, so the flag,
    // part of each unit's hash, never makes a second copy of a unit.
    gate("templates (grid)", "templates", CODE)
        .reference("templates.md")
        .local(BUILDS_A_GAME)
        .fresh(&["target/gates/demo-grid"])
        .steps(&[
            "cargo run -q -p shuyi-cli --locked -- new target/gates/demo-grid --template grid --engine-path {root} --no-examples",
            "target/gates/demo-grid: cargo generate-lockfile",
            "target/gates/demo-grid: cargo fmt --all --check",
            "target/gates/demo-grid: CARGO_TARGET_DIR={root}/target/gates/games CARGO_INCREMENTAL=0 cargo clippy --workspace --all-targets --locked -- -D warnings",
            "target/gates/demo-grid: CARGO_TARGET_DIR={root}/target/gates/games CARGO_INCREMENTAL=0 cargo test --workspace --locked",
            "target/gates/demo-grid: CARGO_TARGET_DIR={root}/target/gates/games CARGO_INCREMENTAL=0 cargo shuyi check",
            "target/gates/demo-grid: CARGO_TARGET_DIR={root}/target/gates/games CARGO_INCREMENTAL=0 cargo shuyi check --target all",
            "target/gates/demo-grid: CARGO_TARGET_DIR={root}/target/gates/games CARGO_INCREMENTAL=0 cargo shuyi check-keys",
            "target/gates/demo-grid: CARGO_TARGET_DIR={root}/target/gates/games CARGO_INCREMENTAL=0 cargo shuyi check-skills .claude/skills",
            "target/gates/demo-grid: CARGO_TARGET_DIR={root}/target/gates/games CARGO_INCREMENTAL=0 cargo shuyi skills --check",
            "target/gates/demo-grid: CARGO_TARGET_DIR={root}/target/gates/games CARGO_INCREMENTAL=0 cargo shuyi lint",
        ]),
    gate("templates (blank)", "templates", CODE)
        .reference("templates.md")
        .local(BUILDS_A_GAME)
        .fresh(&["target/gates/demo-blank"])
        .steps(&[
            "cargo run -q -p shuyi-cli --locked -- new target/gates/demo-blank --template blank --engine-path {root}",
            "target/gates/demo-blank: cargo generate-lockfile",
            "target/gates/demo-blank: cargo fmt --all --check",
            "target/gates/demo-blank: CARGO_TARGET_DIR={root}/target/gates/games CARGO_INCREMENTAL=0 cargo clippy --workspace --all-targets --locked -- -D warnings",
            "target/gates/demo-blank: CARGO_TARGET_DIR={root}/target/gates/games CARGO_INCREMENTAL=0 cargo test --workspace --locked",
            "target/gates/demo-blank: CARGO_TARGET_DIR={root}/target/gates/games CARGO_INCREMENTAL=0 cargo shuyi check",
            "target/gates/demo-blank: CARGO_TARGET_DIR={root}/target/gates/games CARGO_INCREMENTAL=0 cargo shuyi check --target all",
            "target/gates/demo-blank: CARGO_TARGET_DIR={root}/target/gates/games CARGO_INCREMENTAL=0 cargo shuyi check-keys",
            "target/gates/demo-blank: CARGO_TARGET_DIR={root}/target/gates/games CARGO_INCREMENTAL=0 cargo shuyi check-skills .claude/skills",
            "target/gates/demo-blank: CARGO_TARGET_DIR={root}/target/gates/games CARGO_INCREMENTAL=0 cargo shuyi skills --check",
            "target/gates/demo-blank: CARGO_TARGET_DIR={root}/target/gates/games CARGO_INCREMENTAL=0 cargo shuyi lint",
        ]),
    gate("templates (idle)", "templates", CODE)
        .reference("templates.md")
        .local(BUILDS_A_GAME)
        .fresh(&["target/gates/demo-idle"])
        .steps(&[
            "cargo run -q -p shuyi-cli --locked -- new target/gates/demo-idle --no-input --kind idle --engine-path {root} --no-examples",
            "target/gates/demo-idle: cargo generate-lockfile",
            "target/gates/demo-idle: cargo fmt --all --check",
            "target/gates/demo-idle: CARGO_TARGET_DIR={root}/target/gates/games CARGO_INCREMENTAL=0 cargo clippy --workspace --all-targets --locked -- -D warnings",
            "target/gates/demo-idle: CARGO_TARGET_DIR={root}/target/gates/games CARGO_INCREMENTAL=0 cargo test --workspace --locked",
            "target/gates/demo-idle: CARGO_TARGET_DIR={root}/target/gates/games CARGO_INCREMENTAL=0 cargo shuyi check",
            "target/gates/demo-idle: CARGO_TARGET_DIR={root}/target/gates/games CARGO_INCREMENTAL=0 cargo shuyi check --target all",
            "target/gates/demo-idle: CARGO_TARGET_DIR={root}/target/gates/games CARGO_INCREMENTAL=0 cargo shuyi check-keys",
            "target/gates/demo-idle: CARGO_TARGET_DIR={root}/target/gates/games CARGO_INCREMENTAL=0 cargo shuyi check-skills .claude/skills",
            "target/gates/demo-idle: CARGO_TARGET_DIR={root}/target/gates/games CARGO_INCREMENTAL=0 cargo shuyi skills --check",
            "target/gates/demo-idle: CARGO_TARGET_DIR={root}/target/gates/games CARGO_INCREMENTAL=0 cargo shuyi lint",
        ]),
    // CI's job times the builds too; their budget is a runner's, so a
    // local run holds the crates' count alone.
    gate("compile-times (crates)", "compile-times", CODE)
        .reference("compile-times.md")
        .steps(&["cargo xtask compile-times --budget tools/compile-budget.ron --count-only"]),
    gate("compile-messages", "checks", CODE)
        .reference("compile-messages.md")
        .steps(&["cargo xtask compile-messages"]),
    gate("skill examples", "skills", CODE)
        .reference("skills.md")
        .local(Local::When(
            concat!(
                "nothing changed that a new game builds from (",
                game_inputs!(),
                ") or that runs the examples (xtask's skills and script)"
            ),
            touches_skill_examples,
        ))
        .steps(&["cargo xtask skill-examples"]),
    gate("tutorial-tries", "tutorial-tries", CODE)
        .reference("code.md")
        .local(Local::When(
            concat!(
                "nothing changed that a new game builds from (",
                game_inputs!(),
                "), nor the tutorial's steps, site/snippets/, the pictures or the book's pages, nor the runner (xtask's tries)"
            ),
            touches_tutorial_tries,
        ))
        .steps(&["cargo xtask tutorial-tries --check"]),
    gate("exercises", "exercises", CODE)
        .reference("code.md")
        .local(Local::When(
            concat!(
                "nothing changed that a new game builds from (",
                game_inputs!(),
                "), nor the tutorial's steps, site/exercises/ or the box-pusher pages, nor the runner (xtask's exercises, book, llms and tries)"
            ),
            touches_exercises,
        ))
        .steps(&["cargo xtask exercises"]),
    // CI's alone, with why.
    gate("tutorial", "tutorial", CODE).reference("tutorial.md").ci_only(
        "builds and tests the ten steps of the tutorial's game, each from its own checked-in lock, `--locked`",
    ),
    gate("determinism", "determinism", CODE)
        .reference("determinism.md")
        .ci_only("the tests on wasm32 under wasmtime; natively, `test` runs the golden tables"),
    gate("trails server", "trails-server", Filter::Output("trails_server")).ci_only(
        "release builds of `trails-server` for Linux on x86_64 and aarch64 runners; `cargo test -p trails` runs its tests here",
    ),
    gate("export", "export", CODE)
        .ci_only("exports on the Windows and macOS runners"),
    gate("export web", "export-web", CODE)
        .ci_only("exports the web package that `bench` reads, with Binaryen"),
    gate("export linux", "export-linux", CODE)
        .ci_only("exports in the Steam runtime's image the Linux package that `bench` reads"),
    gate("eval", "eval", CODE).ci_only(
        "grades the eval's references in the Steam runtime's image, where `Export(\"linux\")` builds; `cargo xtask eval-reference <id>` grades one here",
    ),
    gate("render", "render", CODE).reference("render.md").ci_only("needs Xvfb and Mesa"),
    gate("web-render", "web-render", CODE)
        .reference("web-render.md")
        .ci_only("needs headless Chromium and Playwright"),
    gate("web-tutorial", "web-tutorial", CODE)
        .reference("web-render.md")
        .ci_only("needs headless Chromium and Playwright"),
    gate("mcp-client", "mcp-client", CODE).reference("mcp-client.md").ci_only(
        "needs the MCP Python SDK in a venv: `python tools/mcp-check/check.py --shuyi target/debug/shuyi --project examples/hello-grid` runs it here",
    ),
    gate("bench", "bench", CODE).reference("bench.md").ci_only("counts instructions with Valgrind"),
    gate("crew", "crew", Filter::Always).ci_only(
        "plans every ready ticket with the pinned Shuyi Crew, a footprint each, for minutes: `cargo xtask crew` builds it here from the lock, and the program it prints runs `items` and `plan --agents 4`",
    ),
    gate("coverage", "coverage", CODE)
        .reference("coverage.md")
        .ci_only("cargo llvm-cov and the SonarCloud scan"),
    gate("zizmor", "lint", CODE).ci_only("the zizmor action audits the workflows"),
    gate("api", "api", CRATES).reference("api.md").ci_only("needs a nightly and two tools"),
    gate("msrv", "msrv", CODE).reference("code.md").ci_only(
        "installs a second Rust, the root's `rust-version` (ADR-0238), and checks the workspace on it",
    ),
    gate("docs.rs", "checks", CODE).reference("docs-rs.md").ci_only("needs a nightly"),
    gate("sound parity", "sound-parity", Filter::Output("sound"))
        .reference("sound-parity.md")
        .ci_only("records the backend's output from PulseAudio, Chromium and a Windows runner"),
    gate("playtest", "playtest", Filter::Always).ci_only("a bot plays Hello, Grid"),
    // Called from CI with its classifier (ticket 3593); each filters its
    // own jobs by the output it is given.
    gate("fuzz", "fuzz", Filter::Always)
        .ci_only("cargo-fuzz on a dated nightly, Linux only (ADR-0172)"),
    gate("mutants", "mutants", Filter::Always)
        .reference("mutants.md")
        .ci_only("mutation testing runs in CI only, never on Nick's machine"),
    gate("codeql", "codeql", Filter::Always).ci_only("GitHub's CodeQL action"),
    gate("perspectives", "perspectives", Filter::Always).ci_only(
        "builds each game shuyi-cli's `perspectives` test writes in target/tmp/perspectives/, one a pair of ready perspectives, so how many is the catalog's; the templates gates build a new game locally",
    ),
];

/// `gates`' options.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Options {
    /// `--base <rev>`: the diff is from where HEAD left it.
    pub base: Option<String>,
    /// `--fast`: only the gates that take seconds.
    pub fast: bool,
    /// `--list`: say what would run, and run nothing.
    pub list: bool,
    /// `--wip`: a work-in-progress push of an open ticket's branch, whose
    /// ticket lint skips only the ticket's not-yet-done check (the
    /// pre-push hook's `SHUYI_WIP_PUSH=1`, ticket 3741).
    pub wip: bool,
}

impl Options {
    /// The options `args` give, or `None` on anything else.
    pub fn parse(args: &[String]) -> Option<Self> {
        let mut options = Self::default();
        let mut rest = args.iter();
        while let Some(arg) = rest.next() {
            match arg.as_str() {
                "--base" => options.base = Some(rest.next()?.clone()),
                "--fast" => options.fast = true,
                "--list" => options.list = true,
                "--wip" => options.wip = true,
                _ => return None,
            }
        }
        Some(options)
    }
}

/// What a run of the gates does about the trim of the idle worktrees at
/// its end ([`crate::trim`]), before `CI` and `SHUYI_NO_TRIM` are read.
#[cfg(feature = "engine")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrimAfter {
    /// No trim: `--list`, or a gate failed.
    No,
    /// A full run: the trim, waited for.
    Now,
    /// `--fast` (the pre-push hook's): started in the background at most
    /// once a day, never waited for (ticket 3545, ADR-0167).
    Daily,
}

/// What a run with `options` does about the trim, `failed` or not.
#[cfg(feature = "engine")]
pub fn trim_after(options: &Options, failed: bool) -> TrimAfter {
    if options.list || failed {
        TrimAfter::No
    } else if options.fast {
        TrimAfter::Daily
    } else {
        TrimAfter::Now
    }
}

/// What a diff makes of a gate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Plan {
    /// It runs.
    Run,
    /// It doesn't apply, and why.
    NotNeeded(String),
    /// CI alone runs it, and why.
    CiOnly(&'static str),
}

/// The value of each of the classifier's outputs for `paths`, from the
/// `case` arms of its script ([`CLASSIFIER`]), as on a
/// pull request: an output is `true` when the first arm a path matches in
/// some `case` block sets it. The files whose changed lines decide `sound`
/// (`sound_by`, ticket 3908) leave it `false` here: only the script reads
/// them, and the sound gate runs in CI alone.
pub fn classify(script: &str, paths: &[String]) -> Result<BTreeMap<String, bool>, String> {
    let blocks = case_blocks(script);
    if blocks.is_empty() {
        return Err(format!(
            "{CLASSIFIER}: the classifier has no `case \"$path\" in` block"
        ));
    }
    let mut outputs: BTreeMap<String, bool> = script
        .lines()
        .filter_map(|line| line.trim().strip_suffix("=false"))
        .filter(|name| {
            !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
        })
        .map(|name| (name.to_owned(), false))
        .collect();
    if outputs.is_empty() {
        return Err(format!(
            "{CLASSIFIER}: the classifier sets no `<output>=false`"
        ));
    }
    for path in paths {
        for block in &blocks {
            let Some(body) = block
                .iter()
                .find(|(patterns, _)| patterns.iter().any(|p| case_match(p, path)))
                .map(|(_, body)| body)
            else {
                continue;
            };
            for (name, value) in &mut outputs {
                if body.contains(&format!("{name}=true")) {
                    *value = true;
                }
            }
        }
    }
    Ok(outputs)
}

/// An arm of a `case`: its patterns and its body.
type Arm = (Vec<String>, String);

/// The `case "$path" in … esac` blocks of `script`, each a list of arms.
fn case_blocks(script: &str) -> Vec<Vec<Arm>> {
    let mut blocks = Vec::new();
    let mut current: Option<Vec<Arm>> = None;
    for line in script.lines().map(str::trim) {
        if line == "case \"$path\" in" {
            current = Some(Vec::new());
        } else if line == "esac" {
            if let Some(block) = current.take() {
                blocks.push(block);
            }
        } else if let Some(block) = &mut current
            && let Some((patterns, body)) = line.split_once(')')
        {
            let patterns = patterns.split('|').map(|p| p.trim().to_owned()).collect();
            block.push((patterns, body.trim().to_owned()));
        }
    }
    blocks
}

/// Whether `text` matches the shell `case` pattern `pattern`: `*` is any
/// text, `/` included, `?` any one character.
fn case_match(pattern: &str, text: &str) -> bool {
    let pattern: Vec<char> = pattern.chars().collect();
    let text: Vec<char> = text.chars().collect();
    // The classic two-pointer glob match, backtracking to the last `*`.
    let (mut p, mut t) = (0, 0);
    let mut star: Option<(usize, usize)> = None;
    while t < text.len() {
        if p < pattern.len() && (pattern[p] == '?' || pattern[p] == text[t]) {
            p += 1;
            t += 1;
        } else if p < pattern.len() && pattern[p] == '*' {
            star = Some((p, t));
            p += 1;
        } else if let Some((sp, st)) = star {
            p = sp + 1;
            t = st + 1;
            star = Some((sp, st + 1));
        } else {
            return false;
        }
    }
    pattern[p..].iter().all(|&c| c == '*')
}

/// The classifier's path rules, which `changes.yml`'s `classify` step
/// sources (ticket 3991).
pub const CLASSIFIER: &str = "scripts/ci-changes.sh";

/// Each job of `ci.yml`'s text, with the output of `changes.yml` its `if:`
/// reads, if any. `reuse` is no path filter (a local run is of a diff,
/// never a reuse of an earlier run, ticket 3991), so it is passed over.
#[cfg(test)]
pub fn ci_jobs(ci_yml: &str) -> Result<BTreeMap<String, Option<String>>, String> {
    let yaml: Value = serde_norway::from_str(ci_yml).map_err(|e| format!("ci.yml: {e}"))?;
    let jobs = yaml["jobs"]
        .as_mapping()
        .ok_or("ci.yml: no `jobs` mapping")?;
    let mut found = BTreeMap::new();
    for (name, job) in jobs {
        let name = name.as_str().ok_or("ci.yml: a job's name isn't text")?;
        let condition = job["if"].as_str().unwrap_or("");
        let output = condition
            .split("needs.changes.outputs.")
            .skip(1)
            .map(|rest| {
                rest.chars()
                    .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                    .collect::<String>()
            })
            .find(|output| output != "reuse");
        found.insert(name.to_owned(), output);
    }
    Ok(found)
}

/// What `paths` (with the classifier's `outputs`) make of `gate`.
pub fn plan(gate: &Gate, outputs: &BTreeMap<String, bool>, paths: &[String], fast: bool) -> Plan {
    if let Some(why) = gate.ci_only {
        return Plan::CiOnly(why);
    }
    if let Some(output) = gate.filter.output()
        && !outputs.get(output).copied().unwrap_or(true)
    {
        return Plan::NotNeeded(format!("CI's `{output}` filter is false for this diff"));
    }
    if let Local::Under(prefixes) = gate.local
        && !paths
            .iter()
            .any(|p| prefixes.iter().any(|prefix| p.starts_with(prefix)))
    {
        return Plan::NotNeeded(format!("nothing changed under {}", prefixes.join(", ")));
    }
    if let Local::When(what, test) = gate.local
        && !paths.iter().any(|p| test(p))
    {
        return Plan::NotNeeded(what.to_owned());
    }
    if fast {
        match gate.fast {
            Fast::No => return Plan::NotNeeded("not a fast gate (--fast)".into()),
            Fast::IfChanged(suffix) if !paths.iter().any(|p| p.ends_with(suffix)) => {
                return Plan::NotNeeded(format!("no `{suffix}` file changed (--fast)"));
            }
            Fast::IfTouches(what, test) if !paths.iter().any(|p| test(p)) => {
                return Plan::NotNeeded(format!("{what} (--fast)"));
            }
            Fast::Yes | Fast::IfChanged(_) | Fast::IfTouches(..) => {}
        }
    }
    Plan::Run
}

/// One command of a gate, parsed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StepCommand {
    /// The folder it runs in, from the root.
    pub dir: Option<String>,
    /// Its `NAME=value` words.
    pub env: Vec<(String, String)>,
    /// The program and its arguments.
    pub words: Vec<String>,
    /// Whether its standard output is dropped (`>null` at the end).
    pub quiet: bool,
}

/// Parses a step of [`Gate::steps`], with `{root}` as `root` and
/// `{pr-branch}` as `pr_branch`'s words.
pub fn parse_step(step: &str, root: &str, pr_branch: &[String]) -> StepCommand {
    let (dir, line) = match step.split_once(": ") {
        Some((dir, line)) if !dir.contains(' ') => (Some(dir.to_owned()), line),
        _ => (None, step),
    };
    let mut env = Vec::new();
    let mut words = Vec::new();
    let mut quiet = false;
    for word in split_words(line) {
        let word = word.replace("{root}", root);
        if word == ">null" {
            quiet = true;
        } else if word == "{pr-branch}" {
            words.extend(pr_branch.iter().cloned());
        } else if words.is_empty()
            && let Some((name, value)) = word.split_once('=')
            && !name.is_empty()
            && name.chars().all(|c| c.is_ascii_uppercase() || c == '_')
        {
            env.push((name.to_owned(), value.to_owned()));
        } else {
            words.push(word);
        }
    }
    StepCommand {
        dir,
        env,
        words,
        quiet,
    }
}

/// `line`'s words, split at spaces outside double quotes, the quotes
/// dropped.
fn split_words(line: &str) -> Vec<String> {
    let mut words = Vec::new();
    let mut word = String::new();
    let mut quoted = false;
    let mut any = false;
    for c in line.chars() {
        match c {
            '"' => {
                quoted = !quoted;
                any = true;
            }
            ' ' if !quoted => {
                if any {
                    words.push(std::mem::take(&mut word));
                    any = false;
                }
            }
            _ => {
                word.push(c);
                any = true;
            }
        }
    }
    if any {
        words.push(word);
    }
    words
}

/// The ticket-lint's `--pr-branch` words for `branch`: only a branch that
/// names a ticket (`tNNNN-…`), as another names none and would fail.
pub fn pr_branch_words(branch: &str) -> Vec<String> {
    let names_a_ticket = branch.len() > 6
        && branch.starts_with('t')
        && branch[1..5].chars().all(|c| c.is_ascii_digit())
        && branch[5..].starts_with('-');
    if names_a_ticket {
        vec!["--pr-branch".to_owned(), branch.to_owned()]
    } else {
        Vec::new()
    }
}

/// What a run of a gate gave.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// It passed, in this time.
    Passed(Duration),
    /// A step failed, in this time: the step, then each key of the failure
    /// with who is fixing it ([`crate::fix::gate_lines`], ticket 3755).
    Failed(Duration, String, Vec<String>),
    /// An earlier gate failed first.
    NotRun,
}

/// The facts the summary names.
pub struct Header<'a> {
    pub head: &'a str,
    pub base: &'a str,
    pub merge_base: &'a str,
    pub changed: usize,
    pub dirty: bool,
    pub fast: bool,
    /// `--list`: each CI-only gate gets its row, with why.
    pub list: bool,
}

/// The summary block, Markdown for the PR's body. The gates CI alone runs
/// are one line after the table (ticket 3501), and a row each with
/// `--list`, which gives why.
pub fn summary(header: &Header, rows: &[(&Gate, Plan, Option<Outcome>)]) -> String {
    let mut out = String::new();
    let command = match (header.fast, header.list) {
        (true, true) => "cargo xtask gates --fast --list",
        (true, false) => "cargo xtask gates --fast",
        (false, true) => "cargo xtask gates --list",
        (false, false) => "cargo xtask gates",
    };
    let _ = writeln!(
        out,
        "**Local gates** (`{command}`) at `{}`, {} changed file(s) against `{}` (`{}`).",
        header.head, header.changed, header.base, header.merge_base
    );
    if header.dirty {
        let _ = writeln!(
            out,
            "The working tree differed from `HEAD`: the gates ran on uncommitted changes."
        );
    }
    let _ = writeln!(out);
    let _ = writeln!(out, "| Gate | CI job | Result |");
    let _ = writeln!(out, "| --- | --- | --- |");
    let mut ci_only = Vec::new();
    for (gate, plan, outcome) in rows {
        if matches!(plan, Plan::CiOnly(_)) && !header.list {
            ci_only.push(gate.name);
            continue;
        }
        let result = match (plan, outcome) {
            (Plan::CiOnly(why), _) => format!("CI only: {why}"),
            (Plan::NotNeeded(why), _) => format!("not needed: {why}"),
            (Plan::Run, None) => "would run".to_owned(),
            (Plan::Run, Some(Outcome::Passed(time))) => format!("passed ({})", seconds(*time)),
            (Plan::Run, Some(Outcome::Failed(time, step, claims))) => {
                let mut text = format!("**failed** ({}): `{step}`", seconds(*time));
                for claim in claims {
                    let _ = write!(text, "; {claim}");
                }
                text
            }
            (Plan::Run, Some(Outcome::NotRun)) => "not run: an earlier gate failed".to_owned(),
        };
        let _ = writeln!(out, "| {} | `{}` | {result} |", gate.name, gate.job);
    }
    if !ci_only.is_empty() {
        let _ = writeln!(out);
        let _ = writeln!(
            out,
            "CI only (`cargo xtask gates --list` gives each reason): {}.",
            ci_only.join(", ")
        );
    }
    out
}

fn seconds(time: Duration) -> String {
    format!("{} s", time.as_secs())
}

/// Runs `gates`: what the diff needs, then each in order until one fails.
/// The summary goes to stdout; the gates' own output to stderr.
pub fn run(root: &Path, options: &Options) -> Result<(String, bool), String> {
    let base = match &options.base {
        Some(base) => base.clone(),
        None if git(root, &["rev-parse", "--verify", "-q", "origin/main"]).is_ok() => {
            "origin/main".to_owned()
        }
        None => "main".to_owned(),
    };
    let head = git(root, &["rev-parse", "--short=12", "HEAD"])?;
    let Changed { from, paths, dirty } = changed(root, &base)?;

    let outputs = classify(&read(root, CLASSIFIER)?, &paths)?;
    let branch = git(root, &["branch", "--show-current"]).unwrap_or_default();
    let mut pr_branch = pr_branch_words(&branch);
    if options.wip && !pr_branch.is_empty() {
        pr_branch.push("--wip".to_owned());
    }
    let root_text = root.display().to_string().replace('\\', "/");

    // `--fast` shows only the fast gates: the others are the full run's.
    let mut rows: Vec<(&Gate, Plan, Option<Outcome>)> = GATES
        .iter()
        .filter(|gate| !options.fast || !matches!(gate.fast, Fast::No))
        .map(|gate| (gate, plan(gate, &outputs, &paths, options.fast), None))
        .collect();
    let mut failed = false;
    if !options.list {
        // A full run builds into `target/`: compress it first on Windows
        // (ticket 2075). The pre-push hook's `--fast` doesn't wait for it.
        if !options.fast {
            crate::compress::ensure(root);
        }
        for (gate, plan, outcome) in &mut rows {
            if *plan != Plan::Run {
                continue;
            }
            if failed {
                *outcome = Some(Outcome::NotRun);
                continue;
            }
            eprintln!("== gate: {}", gate.name);
            let (mut ran, output) = run_gate(root, gate, &root_text, &pr_branch, None);
            if let Outcome::Failed(_, _, claims) = &mut ran {
                failed = true;
                *claims = claims_of(root, gate, &output);
                for claim in claims.iter() {
                    eprintln!("gate {}: {claim}", gate.name);
                }
            }
            *outcome = Some(ran);
        }
        // A passing run frees the disk of the idle worktrees' builds
        // (tickets 2076 and 3545); this one's own target/ is never touched.
        // The trim is the engine's: a light build refuses `gates` before it
        // runs (`usage.txt` marks it `| engine`, ticket 3963).
        #[cfg(feature = "engine")]
        match trim_after(options, failed) {
            TrimAfter::Now => crate::trim::after_gates(root),
            TrimAfter::Daily => crate::trim::after_fast_gates(root),
            TrimAfter::No => {}
        }
    }
    let short_base = from.get(..12).unwrap_or(&from);
    let header = Header {
        head: &head,
        base: &base,
        merge_base: short_base,
        changed: paths.len(),
        dirty,
        fast: options.fast,
        list: options.list,
    };
    Ok((summary(&header, &rows), !failed))
}

/// Runs each step of `gate` until one fails; gives what it did and what
/// its steps printed, shown on stderr as they print it. `target` is the
/// build folder of a run in another worktree (the base's, [`base_keys`]).
fn run_gate(
    root: &Path,
    gate: &Gate,
    root_text: &str,
    pr_branch: &[String],
    target: Option<&Path>,
) -> (Outcome, String) {
    let start = Instant::now();
    let mut output = String::new();
    for dir in gate.fresh {
        let dir = root.join(dir);
        if dir.exists()
            && let Err(e) = std::fs::remove_dir_all(&dir)
        {
            let text = format!("remove {}: {e}", dir.display());
            return (Outcome::Failed(start.elapsed(), text, Vec::new()), output);
        }
    }
    for step in gate.steps {
        let mut command = parse_step(step, root_text, pr_branch);
        if let Some(target) = target {
            command
                .env
                .push(("CARGO_TARGET_DIR".into(), target.display().to_string()));
        }
        let shown = command.words.join(" ");
        eprintln!("$ {step}");
        let status = spawn(root, &command).and_then(|child| shown_and_kept(child, &mut output));
        match status {
            Ok(status) if status.success() => {}
            Ok(status) => {
                let text = gate.failure(&format!("{step} ({status})"));
                eprintln!("{text}");
                return (Outcome::Failed(start.elapsed(), text, Vec::new()), output);
            }
            Err(e) => {
                let text = gate.failure(&format!("{shown}: {e}"));
                return (Outcome::Failed(start.elapsed(), text, Vec::new()), output);
            }
        }
    }
    (Outcome::Passed(start.elapsed()), output)
}

/// Waits for `child`, showing its output on stderr as it comes and adding
/// it to `kept`: its standard output, then its standard error.
fn shown_and_kept(
    mut child: std::process::Child,
    kept: &mut String,
) -> Result<std::process::ExitStatus, String> {
    fn pump<R: Read + Send + 'static>(stream: Option<R>) -> std::thread::JoinHandle<Vec<u8>> {
        std::thread::spawn(move || {
            let mut seen = Vec::new();
            let Some(mut stream) = stream else {
                return seen;
            };
            let mut buffer = [0u8; 8192];
            while let Ok(n @ 1..) = stream.read(&mut buffer) {
                let _ = std::io::stderr().write_all(&buffer[..n]);
                seen.extend_from_slice(&buffer[..n]);
            }
            seen
        })
    }
    let out = pump(child.stdout.take());
    let err = pump(child.stderr.take());
    let status = child.wait().map_err(|e| e.to_string());
    for pumped in [out, err] {
        kept.push_str(&String::from_utf8_lossy(&pumped.join().unwrap_or_default()));
    }
    status
}

/// The lines a failed `gate`'s row gets: each key of its `output` with who
/// is fixing it, and whether the base fails the same way (ticket 3755).
fn claims_of(root: &Path, gate: &Gate, output: &str) -> Vec<String> {
    let keys = crate::fix::keys(gate.name, output, &crate::fix::Places::of(root));
    if keys.is_empty() {
        return Vec::new();
    }
    let base = base_keys(root, gate);
    let now = || {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |t| t.as_secs())
    };
    let repo = crate::fix::Repo {
        root,
        run: &crate::api::System,
        now: &now,
        me: crate::ids::checkout_owner(root),
    };
    crate::fix::gate_lines(&repo, &keys, base.as_deref())
}

/// The keys of `gate`'s failure on `origin/main`, from one run of it in a
/// temporary worktree that builds into this one's `target/`: none when it
/// passes there, `None` when it could not run.
fn base_keys(root: &Path, gate: &Gate) -> Option<Vec<crate::fix::Key>> {
    let target = root.join("target");
    let dir = target.join(format!("fix-base-{}", std::process::id()));
    let dir_text = dir.display().to_string();
    eprintln!(
        "== gate: {} on origin/main, to see whether the base fails too",
        gate.name
    );
    git(
        root,
        &[
            "worktree",
            "add",
            "-q",
            "--detach",
            &dir_text,
            "refs/remotes/origin/main",
        ],
    )
    .ok()?;
    let (outcome, output) = run_gate(&dir, gate, &dir_text.replace('\\', "/"), &[], Some(&target));
    // An absolute path: the guard refuses a relative one.
    let _ = git(root, &["worktree", "remove", "--force", &dir_text]);
    Some(match outcome {
        Outcome::Failed(..) => crate::fix::keys(gate.name, &output, &crate::fix::Places::of(&dir)),
        _ => Vec::new(),
    })
}

/// Starts `command`: `cargo xtask` as this program, `bash` as Git's on
/// Windows, its output piped for [`shown_and_kept`] to show on stderr, so
/// stdout keeps the summary.
fn spawn(root: &Path, command: &StepCommand) -> Result<std::process::Child, String> {
    let (program, args) = command.words.split_first().ok_or("an empty step")?;
    let mut process = if program == "cargo" && args.first().is_some_and(|a| a == "xtask") {
        let mut process = Command::new(std::env::current_exe().map_err(|e| e.to_string())?);
        process.args(&args[1..]);
        process
    } else {
        let mut process = Command::new(program_path(program));
        process.args(args);
        process
    };
    let dir = command
        .dir
        .as_ref()
        .map_or_else(|| root.to_path_buf(), |dir| root.join(dir));
    process.current_dir(dir);
    for (name, value) in &command.env {
        process.env(name, value);
    }
    let stdout = if command.quiet {
        Stdio::null()
    } else {
        Stdio::piped()
    };
    process
        .stdout(stdout)
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("did not start ({e})"))
}

/// Where `program` is: on Windows, `bash` is Git's (beside its `git`), as
/// the one in System32 is WSL's.
pub(crate) fn program_path(program: &str) -> PathBuf {
    if cfg!(windows) && program == "bash" {
        // `git --exec-path` is …/Git/mingw64/libexec/git-core.
        if let Ok(exec) = git(Path::new("."), &["--exec-path"]) {
            let bash = Path::new(&exec).join("../../../bin/bash.exe");
            if bash.exists() {
                return bash;
            }
        }
    }
    PathBuf::from(program)
}

fn git(root: &Path, args: &[&str]) -> Result<String, String> {
    let output = Command::new("git")
        .args(args)
        .current_dir(root)
        .output()
        .map_err(|e| format!("git did not run ({e})"))?;
    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
    } else {
        Err(format!(
            "git {}: {}",
            args.join(" "),
            String::from_utf8_lossy(&output.stderr).trim()
        ))
    }
}

/// What [`run`] plans from: the files the PR changes and the commit it
/// counts from.
pub(crate) struct Changed {
    /// Where the working tree left the base ([`crate::pr_base::pr_base`]).
    pub from: String,
    /// Sorted, each once.
    pub paths: Vec<String>,
    /// Whether the working tree differs from `HEAD` or has untracked files.
    pub dirty: bool,
}

/// The working tree against where it left `base`, past a pending merge:
/// what that merge brings is not the PR's (ticket 3940). The PR's own
/// commits too, which a push sends whatever the working tree holds, and
/// the untracked files.
pub(crate) fn changed(root: &Path, base: &str) -> Result<Changed, String> {
    let from = crate::pr_base::pr_base(root, base)?;
    let committed_from = crate::pr_base::head_base(root, base)?;
    let diff = |args: &[&str]| -> Result<Vec<String>, String> {
        let mut full = vec!["diff", "--name-only", "--no-renames"];
        full.extend(args);
        Ok(lines(&git(root, &full)?))
    };
    let mut paths = diff(&[&from])?;
    paths.extend(diff(&[&committed_from, "HEAD"])?);
    let uncommitted = diff(&["HEAD"])?;
    let untracked = lines(&git(root, &["ls-files", "--others", "--exclude-standard"])?);
    let dirty = !uncommitted.is_empty() || !untracked.is_empty();
    paths.extend(untracked);
    paths.sort();
    paths.dedup();
    Ok(Changed { from, paths, dirty })
}

fn lines(text: &str) -> Vec<String> {
    text.lines()
        .filter(|l| !l.is_empty())
        .map(str::to_owned)
        .collect()
}

fn read(root: &Path, path: &str) -> Result<String, String> {
    std::fs::read_to_string(root.join(path)).map_err(|e| format!("{path}: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn repo() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    fn outputs_for(paths: &[&str]) -> (BTreeMap<String, bool>, Vec<String>) {
        let script = read(&repo(), CLASSIFIER).unwrap();
        let paths: Vec<String> = paths.iter().map(|p| (*p).to_owned()).collect();
        (classify(&script, &paths).unwrap(), paths)
    }

    /// A passing run trims, `--fast` once a day in the background; `--list`
    /// and a failure never do (tickets 2076 and 3545).
    #[cfg(feature = "engine")]
    #[test]
    fn a_passing_run_trims_and_a_list_never_does() {
        let options = |fast, list| Options {
            base: None,
            fast,
            list,
            wip: false,
        };
        assert_eq!(
            Options::parse(&["--fast".into(), "--wip".into()]).map(|o| (o.fast, o.wip)),
            Some((true, true))
        );
        assert_eq!(trim_after(&options(false, false), false), TrimAfter::Now);
        assert_eq!(trim_after(&options(true, false), false), TrimAfter::Daily);
        assert_eq!(trim_after(&options(false, true), false), TrimAfter::No);
        assert_eq!(trim_after(&options(true, true), false), TrimAfter::No);
        assert_eq!(trim_after(&options(false, false), true), TrimAfter::No);
        assert_eq!(trim_after(&options(true, false), true), TrimAfter::No);
    }

    /// The gates that would run for `paths`, by name.
    fn running(paths: &[&str], fast: bool) -> Vec<&'static str> {
        let (outputs, paths) = outputs_for(paths);
        GATES
            .iter()
            .filter(|g| plan(g, &outputs, &paths, fast) == Plan::Run)
            .map(|g| g.name)
            .collect()
    }

    /// Every `site/copy-*.sh` script runs in the site gate before `zola
    /// check`, which fails on a page whose copied file is missing (ticket
    /// 3540).
    #[test]
    fn the_site_gate_runs_every_copy_script_before_zola_check() {
        let site = GATES.iter().find(|g| g.name == "site").unwrap();
        let check = site
            .steps
            .iter()
            .position(|s| s.contains("zola check"))
            .expect("the site gate runs zola check");
        let before = &site.steps[..check];
        let mut scripts: Vec<String> = std::fs::read_dir(repo().join("site"))
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .filter(|n| {
                n.starts_with("copy-")
                    && Path::new(n)
                        .extension()
                        .is_some_and(|ext| ext.eq_ignore_ascii_case("sh"))
            })
            .collect();
        scripts.sort();
        assert!(scripts.len() >= 3, "too few copy scripts: {scripts:?}");
        for script in scripts {
            let step = format!("bash site/{script}");
            assert!(
                before.contains(&step.as_str()),
                "{step} missing before zola check"
            );
        }
    }

    /// A change to any example's preview or shots runs the site gate,
    /// whose copies read them (ticket 3540).
    #[test]
    fn an_examples_pictures_run_the_site_gate() {
        for path in [
            "examples/snake/preview.png",
            "examples/snake/shots/stage.png",
        ] {
            assert!(running(&[path], false).contains(&"site"), "{path}");
        }
    }

    #[test]
    fn a_docs_only_diff_runs_the_tickets_checks_and_not_clippy() {
        let gates = running(&["docs/README.md", "tickets/open/2054-x.md"], false);
        for name in [
            "typos",
            "ticket-lint",
            "tickets' checks",
            "skill loaders",
            "site",
        ] {
            assert!(gates.contains(&name), "{name} missing from {gates:?}");
        }
        for name in ["clippy", "fmt", "test", "templates (grid)"] {
            assert!(!gates.contains(&name), "{name} in {gates:?}");
        }
    }

    /// Every step building in the demo games' target folder builds without
    /// an incremental cache, so none makes a second copy of a unit there.
    #[test]
    fn the_demo_games_build_without_an_incremental_cache() {
        let mut seen = 0;
        for gate in GATES {
            for step in gate.steps {
                let command = parse_step(step, "/r", &[]);
                let names_games = command.env.iter().any(|(name, value)| {
                    name == "CARGO_TARGET_DIR" && value == "/r/target/gates/games"
                });
                if names_games {
                    seen += 1;
                    assert!(
                        command
                            .env
                            .iter()
                            .any(|(name, value)| name == "CARGO_INCREMENTAL" && value == "0"),
                        "{}: {step}",
                        gate.name
                    );
                }
            }
        }
        assert!(seen > 0, "no step builds in target/gates/games");
    }

    /// The default engine's kits (ADR-0173): the modules gate checks the
    /// default crates without them, warnings denied, and `shuyi-ui` with each
    /// kit off in turn; the no-std gate builds them for a target with no
    /// `std`.
    #[test]
    fn the_kits_are_checked_off_and_built_without_std() {
        let steps = |name: &str| {
            GATES
                .iter()
                .find(|gate| gate.name == name)
                .unwrap_or_else(|| panic!("the {name} gate"))
                .steps
        };
        let modules = steps("modules");
        let checks = [
            ("shuyi-ui", "std"),
            ("shuyi-ui", "std,dialogue,cinematic"),
            ("shuyi-ui", "std,grid,cinematic"),
            ("shuyi-ui", "std,grid,dialogue"),
            ("shuyi-core", "std"),
            ("shuyi-platform", "std"),
            ("shuyi", "std"),
            ("shuyi", "std,app"),
        ];
        for (krate, features) in checks {
            let step = format!(
                "CARGO_BUILD_WARNINGS=deny cargo check -p {krate} --no-default-features \
                 --features {features} --locked"
            );
            assert!(
                modules.contains(&step.as_str()),
                "{step} missing: {modules:?}"
            );
        }
        let no_std = steps("no-std");
        for (krate, features) in [
            ("shuyi-core", "bots"),
            ("shuyi-ui", "grid,dialogue,cinematic"),
            ("shuyi-platform", "capture,grid,dialogue,bots"),
        ] {
            let step = format!(
                "cargo build -p {krate} --no-default-features --features {features} \
                 --target thumbv7em-none-eabihf --locked"
            );
            assert!(
                no_std.contains(&step.as_str()),
                "{step} missing: {no_std:?}"
            );
        }
    }

    /// The no-std gate's host test denies its warnings with cargo's
    /// `build.warnings`, and sets no `RUSTFLAGS`: those are part of each
    /// unit's hash, and built every dependency a second time (ticket 2079).
    #[test]
    fn the_no_std_host_test_denies_warnings_without_rustflags() {
        let gate = GATES
            .iter()
            .find(|gate| gate.name == "no-std")
            .expect("the no-std gate");
        let tests: Vec<_> = gate
            .steps
            .iter()
            .map(|step| parse_step(step, "/r", &[]))
            .filter(|command| command.words.get(1).is_some_and(|word| word == "test"))
            .collect();
        assert_eq!(tests.len(), 1, "{:?}", gate.steps);
        let env = &tests[0].env;
        assert!(
            env.iter()
                .any(|(name, value)| name == "CARGO_BUILD_WARNINGS" && value == "deny"),
            "{env:?}"
        );
        assert!(env.iter().all(|(name, _)| name != "RUSTFLAGS"), "{env:?}");
    }

    #[test]
    fn a_template_change_runs_the_templates_and_the_skill_examples() {
        let gates = running(&["templates/shuyi-default/base/Cargo.toml.tmpl"], false);
        for name in [
            "templates (grid)",
            "templates (blank)",
            "skill examples",
            "clippy",
        ] {
            assert!(gates.contains(&name), "{name} missing from {gates:?}");
        }
        assert!(!gates.contains(&"site"), "{gates:?}");
    }

    #[test]
    fn the_tutorial_locks_run_for_a_manifest_and_not_for_docs() {
        let gates = running(&["crates/cli/Cargo.toml"], false);
        assert!(gates.contains(&"tutorial locks"), "{gates:?}");
        let gates = running(&["Cargo.lock"], false);
        assert!(gates.contains(&"tutorial locks"), "{gates:?}");
        let gates = running(&["site/tutorial/03-walk/Cargo.lock"], false);
        assert!(gates.contains(&"tutorial locks"), "{gates:?}");
        let gates = running(&["crates/cli/src/main.rs"], false);
        assert!(!gates.contains(&"tutorial locks"), "{gates:?}");
        let gates = running(&["docs/x.md"], false);
        assert!(!gates.contains(&"tutorial locks"), "{gates:?}");
    }

    #[test]
    fn the_tutorial_locks_name_each_step_folder() {
        let steps = GATES
            .iter()
            .find(|g| g.name == "tutorial locks")
            .unwrap()
            .steps;
        let mut folders: Vec<String> = std::fs::read_dir(repo().join("site/tutorial"))
            .unwrap()
            .filter_map(Result::ok)
            .filter(|e| e.path().is_dir())
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect();
        folders.sort();
        let named: Vec<String> = steps
            .iter()
            .map(|s| {
                s.strip_prefix("site/tutorial/")
                    .and_then(|r| r.split_once(": "))
                    .unwrap()
                    .0
                    .to_owned()
            })
            .collect();
        assert_eq!(named, folders);
    }

    #[test]
    fn a_site_change_runs_the_site_gate() {
        let gates = running(&["site/content/learn/_index.md"], false);
        assert!(gates.contains(&"site"), "{gates:?}");
        let step = GATES.iter().find(|g| g.name == "site").unwrap().steps;
        assert!(step.contains(&"bash site/check-build.sh"));
    }

    /// The five gates that build whole games (ticket 3501).
    const GAME_GATES: [&str; 5] = [
        "templates (grid)",
        "templates (blank)",
        "skill examples",
        "tutorial-tries",
        "exercises",
    ];

    fn assert_runs(gates: &[&str], names: &[&str]) {
        for name in names {
            assert!(gates.contains(name), "{name} missing from {gates:?}");
        }
    }

    fn assert_skips(gates: &[&str], names: &[&str]) {
        for name in names {
            assert!(!gates.contains(name), "{name} in {gates:?}");
        }
    }

    /// #420: a test of the CLI and its ticket.
    #[test]
    fn a_crates_test_alone_runs_clippy_and_test_and_builds_no_game() {
        let gates = running(
            &[
                "crates/cli/tests/it/binary.rs",
                "docs/ROADMAP.md",
                "tickets/done/2063-the-mcp-servers-forwarding-tests-pass-under-load.md",
                "tickets/open/2063-the-mcp-servers-forwarding-tests-pass-under-load.md",
            ],
            false,
        );
        assert_runs(&gates, &["clippy", "test"]);
        assert_skips(&gates, &GAME_GATES);
    }

    /// #415: a number of the compile-times budget and its ticket.
    #[test]
    fn the_compile_budget_alone_runs_its_gate_and_builds_no_game() {
        let gates = running(
            &[
                "tickets/done/2080-set-the-dependency-budget-to-143.md",
                "tools/compile-budget.ron",
            ],
            false,
        );
        assert_runs(&gates, &["compile-times (crates)", "test"]);
        assert_skips(&gates, &GAME_GATES);
    }

    /// #405: the website's templates, styles and build check, Markdown and
    /// a ticket.
    #[test]
    fn a_website_only_diff_runs_the_site_and_no_rust_gate() {
        let paths = [
            "site/README.md",
            "site/check-build.sh",
            "site/static/book-filter.js",
            "site/static/book-side.js",
            "site/static/style.css",
            "site/templates/base.html",
            "site/templates/book-macros.html",
            "site/templates/chapter.html",
            "site/templates/project.html",
            "tickets/done/2834-book-contents-sidebar.md",
            "tickets/open/2834-book-contents-sidebar.md",
        ];
        let (outputs, _) = outputs_for(&paths);
        assert!(!outputs["code"], "{outputs:?}");
        let gates = running(&paths, false);
        // xtask's tests check the site and the tickets (ticket 4236).
        assert_runs(&gates, &["site", "tickets' checks", "xtask"]);
        // The book's pages are code: `shuyi`'s build embeds them.
        let (outputs, _) = outputs_for(&["site/content/learn/book/_index.md"]);
        assert!(outputs["code"], "{outputs:?}");
        assert_skips(
            &gates,
            &[
                "fmt",
                "clippy",
                "test",
                "docs",
                "no-std",
                "modules",
                "wasm",
                "tutorial locks",
            ],
        );
        assert_skips(&gates, &GAME_GATES);
    }

    #[test]
    fn an_engine_crates_code_builds_every_game() {
        let gates = running(&["crates/app/src/lib.rs"], false);
        assert_runs(&gates, &GAME_GATES);
    }

    #[test]
    fn a_runner_runs_the_game_gates_that_use_it() {
        let only = |path: &str, expected: &[&str]| {
            let gates = running(&[path], false);
            let ran: Vec<&str> = GAME_GATES
                .into_iter()
                .filter(|g| gates.contains(g))
                .collect();
            assert_eq!(ran, expected, "{path}");
        };
        only("crates/xtask/src/skills.rs", &["skill examples"]);
        only("crates/xtask/src/script.rs", &["skill examples"]);
        only("crates/xtask/src/skills/tests.rs", &["skill examples"]);
        only(
            "crates/xtask/src/tries.rs",
            &["tutorial-tries", "exercises"],
        );
        only("crates/xtask/src/exercises.rs", &["exercises"]);
        only("crates/xtask/src/book.rs", &["exercises"]);
        only("crates/xtask/src/llms.rs", &["exercises"]);
        only("crates/xtask/src/gates.rs", &[]);
        only("crates/xtask/src/scripts.rs", &[]);
    }

    #[test]
    fn the_games_own_paths_run_their_gates() {
        let gates = running(&["site/static/tutorial-tries/03-walk/after.png"], false);
        assert_runs(&gates, &["tutorial-tries"]);
        assert_skips(&gates, &["exercises", "skill examples", "templates (grid)"]);
        let gates = running(&["site/exercises/02-board.rs"], false);
        assert_runs(&gates, &["exercises"]);
        assert_skips(&gates, &["tutorial-tries", "skill examples"]);
        for path in ["skills/shuyi-gates/example.ron", "templates/grid/x.rs"] {
            assert_runs(&running(&[path], false), &GAME_GATES);
        }
    }

    /// The rules read `tries`' and `exercises`' own constants, so a path
    /// either runner reads makes its gate run. A code path no game reads
    /// goes with each, as a page is Markdown, which CI's filter alone
    /// counts as docs.
    #[test]
    fn the_runners_constants_run_their_gates() {
        let other = "scripts/x.sh";
        assert_skips(&running(&[other], false), &GAME_GATES);
        let tries = [tries::STEPS, tries::PICTURES, tries::SNIPPETS]
            .into_iter()
            .chain(tries::PAGES);
        for dir in tries {
            let path = format!("{dir}/x");
            assert!(touches_tutorial_tries(&path), "{path}");
            assert_runs(&running(&[&path, other], false), &["tutorial-tries"]);
        }
        for dir in [exercises::STEPS, exercises::EXERCISES, exercises::PAGES] {
            let path = format!("{dir}/x");
            assert!(touches_exercises(&path), "{path}");
            assert_runs(&running(&[&path, other], false), &["exercises"]);
        }
        assert!(!touches_tutorial_tries("site/tutorial-x/a"));
    }

    #[test]
    fn a_game_is_built_from_the_crates_code_the_pack_and_the_root_files() {
        for path in [
            "crates/app/src/lib.rs",
            "crates/cli/errors/SH0001.md",
            "crates/core/Cargo.toml",
            "templates/grid/src/main.rs.tmpl",
            "templates/grid/tests/x.rs",
            "skills/shuyi-gates/example.ron",
            "crates/assets/targets/web.ron",
            ".cargo/config.toml",
            "Cargo.toml",
            "Cargo.lock",
            "rust-toolchain.toml",
            "docs/modules.ron",
            "LICENSE-MIT",
            "LICENSE-APACHE",
        ] {
            assert!(builds_a_game(path), "{path}");
        }
        for path in [
            "crates/assets/tests/golden/formats.ron",
            "crates/xtask/src/api/tests.rs",
            "crates/ui/src/x/tests/y.rs",
            "crates/app/benches/frame.rs",
            "crates/ui/src/snapshots/shuyi_ui__x.snap",
            "crates/xtask/src/gates.rs",
            "crates/xtask/Cargo.toml",
            "tools/compile-budget.ron",
            "docs/modules.md",
            "site/config.toml",
            "templatesx/a",
            "crates-x/a.rs",
            "examples/hello-grid/src/main.rs",
        ] {
            assert!(!builds_a_game(path), "{path}");
        }
    }

    #[test]
    fn the_classifier_splits_the_website_from_the_code_it_reads() {
        for path in [
            "site/config.toml",
            "site/snippets/src/lib.rs",
            "site/tutorial/03-walk/crates/game/src/main.rs",
            "site/exercises/02-board.rs",
            "site/static/tutorial-tries/03-walk/after.png",
        ] {
            let (outputs, _) = outputs_for(&[path]);
            assert!(outputs["code"], "{path}: {outputs:?}");
        }
        for path in [
            "site/templates/base.html",
            "site/static/style.css",
            "site/check-build.sh",
            "site/README.md",
        ] {
            let (outputs, _) = outputs_for(&[path]);
            assert_eq!(
                outputs.values().filter(|v| **v).count(),
                0,
                "{path}: {outputs:?}"
            );
        }
    }

    /// The `macos` output (ticket 4202): what builds or behaves differently
    /// on macOS, and not the repository's own tools.
    #[test]
    fn the_classifier_sets_macos_for_what_macos_runs_differently() {
        for path in [
            "crates/app/src/lib.rs",
            "crates/sound-out/src/lib.rs",
            "crates/platform/src/lib.rs",
            "crates/net/src/lib.rs",
            "crates/cli/src/export/macos.rs",
            "Cargo.lock",
            ".cargo/config.toml",
            ".github/workflows/ci.yml",
        ] {
            let (outputs, _) = outputs_for(&[path]);
            assert!(outputs["macos"], "{path}: {outputs:?}");
        }
        for path in [
            "crates/xtask/src/main.rs",
            "crates/core/src/lib.rs",
            "crates/cli/src/main.rs",
            "docs/x.md",
        ] {
            let (outputs, _) = outputs_for(&[path]);
            assert!(!outputs["macos"], "{path}: {outputs:?}");
        }
    }

    #[test]
    fn fast_runs_the_quick_gates_and_the_lint_only_on_rust() {
        assert_eq!(
            running(&["crates/core/src/lib.rs"], true),
            [
                "fmt",
                "typos",
                "ticket-lint",
                "engine lint",
                "imports",
                "lint copy",
                "sound budget",
                "siblings",
                "no bpy"
            ]
        );
        assert_eq!(
            running(&["crates/core/Cargo.toml"], true),
            [
                "fmt",
                "typos",
                "ticket-lint",
                "imports",
                "lint copy",
                "sound budget",
                "siblings",
                "no bpy"
            ]
        );
        assert_eq!(
            running(&["docs/x.md"], true),
            ["typos", "ticket-lint", "sound budget", "siblings", "no bpy"]
        );
    }

    /// The fast set checks that the Windows GNU builds link with lld when
    /// the configuration, a workflow or the check changed (ticket 3980).
    #[test]
    fn the_fast_set_checks_lld_when_its_files_change() {
        for path in [
            ".cargo/config.toml",
            ".github/workflows/ci.yml",
            "crates/xtask/src/lld.rs",
        ] {
            assert!(running(&[path], true).contains(&"lld"), "{path}");
        }
        assert!(!running(&["docs/x.md"], true).contains(&"lld"));
    }

    /// The fast set checks the Shuyi Crew pin's ledger when the pin, the
    /// ledger or its reader changed (tickets 3772 and 3775).
    #[test]
    fn the_fast_set_checks_the_crew_pin_when_it_moves() {
        for path in [
            "tools/crew/Cargo.toml",
            "tools/crew/Cargo.lock",
            "docs/crew-pins.md",
            "crates/xtask/src/crew/ledger.rs",
        ] {
            assert!(running(&[path], true).contains(&"crew pin"), "{path}");
        }
        assert!(!running(&["docs/x.md"], true).contains(&"crew pin"));
    }

    /// The fast set checks the skill loaders when a skill, a loader, the
    /// skill pack or the loaders' generator changed, and a full run on any
    /// diff, as CI does (ticket 3946).
    #[test]
    fn the_fast_set_checks_the_skill_loaders_when_a_skill_changes() {
        for path in [
            ".claude/skills/run-gates/SKILL.md",
            ".claude/skills/run-gates/reference/api.md",
            ".agents/skills/run-gates/SKILL.md",
            "skills/shuyi-gates/SKILL.md",
            "scripts/sync-agent-skills.ps1",
        ] {
            assert!(running(&[path], true).contains(&"skill loaders"), "{path}");
        }
        for path in [
            "docs/x.md",
            "crates/core/src/lib.rs",
            "skillset/x.md",
            "scripts/other.ps1",
        ] {
            assert!(!running(&[path], true).contains(&"skill loaders"), "{path}");
            assert!(running(&[path], false).contains(&"skill loaders"), "{path}");
        }
        let gate = GATES.iter().find(|g| g.name == "skill loaders").unwrap();
        let (outputs, paths) = outputs_for(&["docs/x.md"]);
        assert_eq!(
            plan(gate, &outputs, &paths, true),
            Plan::NotNeeded("no skill, loader or the loaders' generator changed (--fast)".into())
        );
    }

    /// The fast set (the pre-push hook's) checks the imports of the code a
    /// game learns from, and of the list (ticket 3438).
    #[test]
    fn the_fast_set_runs_check_imports() {
        let imports = GATES.iter().find(|g| g.name == "imports").unwrap();
        assert_eq!(imports.steps, ["cargo xtask check-imports"]);
        for path in ["examples/hello-grid/src/lib.rs", "tools/imports.ron"] {
            assert!(running(&[path], true).contains(&"imports"), "{path}");
        }
    }

    #[test]
    fn the_classifier_reads_each_output() {
        let (outputs, _) = outputs_for(&["docs/x.md", "AGENTS.md", ".claude/skills/a/SKILL.md"]);
        assert_eq!(outputs.values().filter(|v| **v).count(), 0, "{outputs:?}");
        let (outputs, _) = outputs_for(&["README.md"]);
        assert!(outputs["code"]);
        assert!(!outputs["crates"]);
        let (outputs, _) = outputs_for(&["crates/core/src/lib.rs"]);
        assert_eq!((outputs["code"], outputs["crates"]), (true, true));
        let (outputs, _) = outputs_for(&["scripts/git-hooks/pre-push"]);
        assert_eq!((outputs["code"], outputs["crates"]), (true, false));
    }

    #[test]
    fn the_first_arm_a_path_matches_decides_each_block() {
        let script = "code=false
narrow=false
while read path; do
  case \"$path\" in
    lib/a*|x.toml) narrow=true ;;
  esac
  case \"$path\" in
    lib/*) code=true ;;
    *.md|docs/*) echo docs ;;
    *) code=true ;;
  esac
done
";
        let classify = |paths: &[&str]| {
            let paths: Vec<String> = paths.iter().map(|p| (*p).to_owned()).collect();
            let outputs = classify(script, &paths).unwrap();
            (outputs["code"], outputs["narrow"])
        };
        assert_eq!(classify(&["docs/a.md", "b.md"]), (false, false));
        assert_eq!(classify(&["lib/a.md"]), (true, true));
        assert_eq!(classify(&["x.toml"]), (true, true));
        assert_eq!(classify(&["lib/b.rs"]), (true, false));
        assert!(super::classify("echo no case", &[]).is_err());
    }

    #[test]
    fn a_case_pattern_matches_as_the_shell_does() {
        assert!(case_match("crates/*", "crates/a/b.rs"));
        assert!(case_match("*.md", "docs/a.md"));
        assert!(case_match(
            "crates/app/src/audio*",
            "crates/app/src/audio/mod.rs"
        ));
        assert!(case_match("Cargo.toml", "Cargo.toml"));
        assert!(!case_match("Cargo.toml", "crates/a/Cargo.toml"));
        assert!(!case_match("*.md", "docs/a.mdx"));
        assert!(case_match("a?c", "abc"));
        assert!(case_match("*", ""));
    }

    /// Every job of `ci.yml` is a gate, or a check of other jobs, and each
    /// gate's filter is its job's.
    #[test]
    fn every_ci_job_is_a_gate_with_its_filter() {
        let jobs = ci_jobs(&read(&repo(), ".github/workflows/ci.yml").unwrap()).unwrap();
        let (outputs, _) = outputs_for(&[]);
        let mut errors = Vec::new();
        for (job, output) in &jobs {
            if let Some(output) = output
                && !outputs.contains_key(output)
            {
                errors.push(format!(
                    "ci.yml's job `{job}` reads `{output}`, no output of changes.yml"
                ));
            }
            if NOT_GATES.contains(&job.as_str()) {
                continue;
            }
            if !GATES.iter().any(|g| g.job == job) {
                errors.push(format!("ci.yml's job `{job}` is in no gate of gates.rs"));
            }
            for gate in GATES.iter().filter(|g| g.job == job) {
                if gate.filter.output() != output.as_deref() {
                    errors.push(format!(
                        "gate `{}`: filter {:?}, but its job `{job}` reads {output:?}",
                        gate.name, gate.filter
                    ));
                }
            }
        }
        for gate in GATES {
            if !jobs.contains_key(gate.job) {
                errors.push(format!(
                    "gate `{}` names job `{}`, not in ci.yml",
                    gate.name, gate.job
                ));
            }
            assert!(
                gate.ci_only.is_some() == gate.steps.is_empty(),
                "{}: steps or ci_only",
                gate.name
            );
        }
        assert!(errors.is_empty(), "{errors:#?}");
    }

    #[test]
    fn a_new_filtered_job_fails_the_coverage() {
        let ci = "jobs:\n  fmt:\n    if: needs.changes.outputs.code == 'true'\n  shiny:\n    needs: changes\n    if: needs.changes.outputs.sound == 'true'\n";
        let jobs = ci_jobs(ci).unwrap();
        assert_eq!(jobs["shiny"].as_deref(), Some("sound"));
        assert_eq!(jobs["fmt"].as_deref(), Some("code"));
        assert!(!GATES.iter().any(|g| g.job == "shiny"));
        let unfiltered = ci_jobs("jobs:\n  x:\n    runs-on: ubuntu-latest\n").unwrap();
        assert_eq!(unfiltered["x"], None);
    }

    #[test]
    fn a_step_parses_its_folder_variables_and_quotes() {
        let step = parse_step(
            "examples/x: RUSTFLAGS=\"-D warnings\" cargo build --dir {root}/t {pr-branch}",
            "D:/repo",
            &["--pr-branch".into(), "t2054-x".into()],
        );
        assert_eq!(step.dir.as_deref(), Some("examples/x"));
        assert_eq!(
            step.env,
            [("RUSTFLAGS".to_owned(), "-D warnings".to_owned())]
        );
        assert_eq!(
            step.words,
            [
                "cargo",
                "build",
                "--dir",
                "D:/repo/t",
                "--pr-branch",
                "t2054-x"
            ]
        );
        let quiet = parse_step("cargo xtask changelog >null", "r", &[]);
        assert!(quiet.quiet && quiet.dir.is_none());
        assert_eq!(quiet.words, ["cargo", "xtask", "changelog"]);
    }

    #[test]
    fn only_a_ticket_branch_is_given_to_the_ticket_lint() {
        assert_eq!(
            pr_branch_words("t2054-gates"),
            ["--pr-branch", "t2054-gates"]
        );
        assert_eq!(pr_branch_words("main"), Vec::<String>::new());
        assert_eq!(pr_branch_words("claude/x-e86c"), Vec::<String>::new());
        assert_eq!(pr_branch_words("t20-x"), Vec::<String>::new());
    }

    #[test]
    fn the_summary_names_head_each_result_and_the_ci_only_gates() {
        let header = Header {
            head: "abc123",
            base: "origin/main",
            merge_base: "def456",
            changed: 2,
            dirty: false,
            fast: false,
            list: false,
        };
        let rows = [
            (
                &GATES[0],
                Plan::Run,
                Some(Outcome::Passed(Duration::from_secs(3))),
            ),
            (
                &GATES[1],
                Plan::Run,
                Some(Outcome::Failed(
                    Duration::from_secs(1),
                    "typos (exit code: 2)".into(),
                    vec!["`typos-0123456789ab`: nobody fixes it yet".into()],
                )),
            ),
            (&GATES[2], Plan::Run, Some(Outcome::NotRun)),
            (&GATES[3], Plan::NotNeeded("why".into()), None),
            (&GATES[4], Plan::CiOnly("needs Xvfb"), None),
            (&GATES[5], Plan::CiOnly("needs Chromium"), None),
        ];
        let text = summary(&header, &rows);
        assert!(text.contains("at `abc123`"), "{text}");
        assert!(text.contains("| fmt | `lint` | passed (3 s) |"), "{text}");
        assert!(
            text.contains(
                "| typos | `tickets` | **failed** (1 s): `typos (exit code: 2)`; \
                 `typos-0123456789ab`: nobody fixes it yet |"
            ),
            "{text}"
        );
        assert!(
            text.contains("| ticket-lint | `tickets` | not run: an earlier gate failed |"),
            "{text}"
        );
        assert!(
            text.contains("| engine lint | `test` | not needed: why |"),
            "{text}"
        );
        // The CI-only gates are one line after the table, and `--list`
        // gives each its row and its reason.
        assert!(
            text.ends_with(
                "|

CI only (`cargo xtask gates --list` gives each reason): imports, skill loaders.
"
            ),
            "{text}"
        );
        assert!(!text.contains("needs Xvfb"), "{text}");
        let listed = summary(
            &Header {
                list: true,
                ..header
            },
            &rows,
        );
        assert!(listed.contains("(`cargo xtask gates --list`)"), "{listed}");
        assert!(
            listed.contains("| imports | `checks` | CI only: needs Xvfb |"),
            "{listed}"
        );
        assert!(listed.contains("CI only: needs Chromium"), "{listed}");
        assert!(!listed.contains("gives each reason"), "{listed}");
    }

    #[test]
    fn the_skills_table_has_a_row_a_gate_in_order_and_escapes_bars() {
        let table = skill_table();
        let rows: Vec<&str> = table.lines().skip(2).collect();
        assert_eq!(rows.len(), GATES.len());
        for (row, gate) in rows.iter().zip(GATES) {
            assert!(
                row.starts_with(&format!("| {} | {} | ", gate.name, gate.job)),
                "{row}"
            );
            assert!(row.ends_with(&format!(" | {} |", gate.reference)), "{row}");
        }
        assert!(table.contains("| fmt | lint | fast | code.md |"), "{table}");
        assert!(
            table.contains("| clippy | clippy | full | code.md |"),
            "{table}"
        );
        assert!(
            table.contains("| render | render | CI only | render.md |"),
            "{table}"
        );
        let barred = [gate("a|b", "job", CODE).reference("c|d.md").steps(&["x"])];
        assert!(
            table_of(&barred).ends_with("| a\\|b | job | full | c\\|d.md |\n"),
            "{}",
            table_of(&barred)
        );
    }

    #[test]
    fn every_gates_reference_is_a_file_of_the_skill() {
        let dir = repo().join(REFERENCE);
        let missing: Vec<_> = GATES
            .iter()
            .filter(|g| !dir.join(g.reference).is_file())
            .map(|g| format!("{}: {}", g.name, g.reference))
            .collect();
        assert!(missing.is_empty(), "{missing:?}");
    }

    #[test]
    fn a_failed_gates_text_ends_with_its_reference() {
        let fmt = &GATES[0];
        assert_eq!(
            fmt.failure("cargo fmt --all --check (exit code: 1)"),
            "cargo fmt --all --check (exit code: 1); see .claude/skills/run-gates/reference/code.md"
        );
        let hinted = GATES.iter().find(|g| g.hint.is_some()).unwrap();
        let text = hinted.failure("x (exit code: 1)");
        assert!(
            text.contains(hinted.hint.unwrap())
                && text.ends_with(&format!("; see {REFERENCE}/{}", hinted.reference)),
            "{text}"
        );
    }

    /// A gate that fails the same way on the head and on `origin/main`,
    /// run in a clone of a scratch repository: its output is kept, its
    /// key has no claim, and the base's run says it fails there too
    /// (ticket 3755).
    #[test]
    fn a_failed_gates_lines_name_its_key_and_the_base() {
        const FAILING: Gate = gate("scratch", "scratch", Filter::Always)
            .steps(&["git rev-parse --verify refs/heads/no-such-branch-3755"]);
        const PASSING: Gate =
            gate("scratch", "scratch", Filter::Always).steps(&["git rev-parse --verify -q HEAD"]);
        let remote = crate::ids::git_tests::Remote::new("gates-claims");
        let clone = remote.clone_as("3755-gates");
        let text = clone.display().to_string().replace('\\', "/");
        let (outcome, output) = run_gate(&clone, &FAILING, &text, &[], None);
        assert!(matches!(outcome, Outcome::Failed(..)), "{outcome:?}");
        let claims = claims_of(&clone, &FAILING, &output);
        assert_eq!(claims.len(), 1, "{claims:?}");
        assert!(claims[0].starts_with("`scratch-"), "{}", claims[0]);
        assert!(
            claims[0].contains(": nobody fixes it yet: `cargo xtask fix claim scratch-"),
            "{}",
            claims[0]
        );
        assert!(claims[0].ends_with("; the base fails too"), "{}", claims[0]);
        // The base's worktree is gone again.
        let listed = crate::ids::git_tests::git(&clone, &["worktree", "list"]);
        assert!(!listed.contains("fix-base-"), "{listed}");

        let (outcome, output) = run_gate(&clone, &PASSING, &text, &[], None);
        assert!(matches!(outcome, Outcome::Passed(_)), "{outcome:?}");
        assert_eq!(output.trim().len(), 40, "{output}");
    }
}
