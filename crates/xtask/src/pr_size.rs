//! `cargo xtask pr-size`: a PR's changed lines, by kind, against the size
//! reviews and mutation testing handle well (ticket 2053, ported from the
//! game's ADR-0101 tool). In the retro of 2026-11-08, 13 of the 15 PRs over
//! 1,500 lines missed mutants in CI, against 8 of the 45 smaller ones.
//!
//! It counts code, tests, docs and hand-written data, the lines added plus
//! removed, and leaves out what no one writes by hand: snapshots, golden
//! tables, the contract's schemas, lock files and generated files, which it
//! totals apart, as it does the tickets. Past [`WARN`] it warns. Past
//! [`LIMIT`], a PR passes only when its done ticket's completion notes have a
//! `Size:` line with the measured number and why it wasn't split.
//!
//! Claude Code runs it as a hook before `git commit`, `git push` and `gh pr
//! create` ([`hook_answer`]). On a commit it answers only when the commit
//! takes the count across a threshold, so a session reads the warning once
//! per threshold, not at every commit (ticket 3950).

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::tickets::{self, Pr, PrKind};

/// Past this many counted lines, a PR warns.
pub const WARN: usize = 1_000;
/// Past this many counted lines, a PR needs a `Size:` line.
pub const LIMIT: usize = 1_500;

/// What the command was asked.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Options {
    pub base: Option<String>,
    pub hook: bool,
    pub ticket: Option<PathBuf>,
    pub pr_branch: Option<String>,
    pub pr_title: Option<String>,
}

impl Options {
    pub fn parse(args: &[String]) -> Option<Self> {
        let mut options = Options::default();
        let mut rest = args.iter();
        while let Some(arg) = rest.next() {
            match arg.as_str() {
                "--hook" => options.hook = true,
                "--base" => options.base = Some(rest.next()?.clone()),
                "--ticket" => options.ticket = Some(PathBuf::from(rest.next()?)),
                "--pr-branch" => options.pr_branch = Some(rest.next()?.clone()),
                "--pr-title" => options.pr_title = Some(rest.next()?.clone()),
                _ => return None,
            }
        }
        Some(options)
    }
}

/// Why a file's lines are left out of the count.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum LeftOut {
    Snapshot,
    Golden,
    Schema,
    Lock,
    Generated,
}

impl LeftOut {
    const ALL: [LeftOut; 5] = [
        LeftOut::Snapshot,
        LeftOut::Golden,
        LeftOut::Schema,
        LeftOut::Lock,
        LeftOut::Generated,
    ];

    fn name(self) -> &'static str {
        match self {
            LeftOut::Snapshot => "snapshots",
            LeftOut::Golden => "golden tables",
            LeftOut::Schema => "schemas",
            LeftOut::Lock => "lock files",
            LeftOut::Generated => "generated",
        }
    }
}

/// What a changed file is, for the count.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    Code,
    Test,
    Docs,
    Data,
    /// `tickets/`: counted apart.
    Tickets,
    LeftOut(LeftOut),
}

impl Kind {
    /// The kinds the PR's size is.
    const COUNTED: [Kind; 4] = [Kind::Code, Kind::Test, Kind::Docs, Kind::Data];

    fn name(self) -> &'static str {
        match self {
            Kind::Code => "code",
            Kind::Test => "tests",
            Kind::Docs => "docs",
            Kind::Data => "data",
            Kind::Tickets => "tickets",
            Kind::LeftOut(why) => why.name(),
        }
    }

    fn counted(self) -> bool {
        Kind::COUNTED.contains(&self)
    }
}

/// Which kind `path` (from the repository's root, `/`-separated) is.
pub fn classify(path: &str) -> Kind {
    let segments: Vec<&str> = path.split('/').collect();
    let name = segments.last().copied().unwrap_or(path);
    let dirs = &segments[..segments.len().saturating_sub(1)];
    let ext = Path::new(name).extension().and_then(|e| e.to_str());
    if ext == Some("snap") || dirs.contains(&"snapshots") {
        Kind::LeftOut(LeftOut::Snapshot)
    } else if dirs.contains(&"golden") && ext != Some("rs") {
        Kind::LeftOut(LeftOut::Golden)
    } else if name.ends_with(".schema.json") || path.starts_with("crates/cli/schemas/") {
        Kind::LeftOut(LeftOut::Schema)
    } else if name == "Cargo.lock" {
        Kind::LeftOut(LeftOut::Lock)
    } else if is_generated(path, name) {
        Kind::LeftOut(LeftOut::Generated)
    } else if path.starts_with("tickets/") {
        Kind::Tickets
    } else if ext == Some("md") || path.starts_with("docs/") || path.starts_with("site/") {
        Kind::Docs
    } else if dirs
        .iter()
        .any(|d| matches!(*d, "tests" | "benches" | "fuzz"))
        || name == "tests.rs"
        || name.ends_with("_tests.rs")
    {
        Kind::Test
    } else if matches!(
        ext,
        Some("ron" | "json" | "map" | "dlg" | "txt" | "csv" | "sfx" | "bdf")
    ) {
        Kind::Data
    } else {
        Kind::Code
    }
}

/// The files a tool writes (`Do not edit` at their top): the agents' skill
/// loaders (`scripts/sync-agent-skills.ps1`), a font's atlas (`cargo shuyi
/// font-atlas`), a game's identity (`cargo shuyi app-info`, outside the
/// engine's own crates), and the book's project's steps after the first
/// (`cargo xtask tutorial-steps --write`, ticket 2858), and the conflict
/// report's fixture, precisions (`cargo xtask conflict-report`, 3571) and
/// weights (3599).
fn is_generated(path: &str, name: &str) -> bool {
    path.starts_with(".agents/skills/")
        || path == crate::conflict_report::FIXTURE
        || path == crate::tickets::conflicts::PRECISION
        || path == crate::tickets::weights::WEIGHTS
        || path.ends_with("/font/atlas.ron")
        || (name == "app_info.rs" && !path.starts_with("crates/"))
        || is_made_step(path)
}

/// Whether `path` is in a step of the book's project that its source makes:
/// `site/tutorial/NN-<name>/` past `01`. The first step, the patches and the
/// locks (`site/tutorial-steps/`) are written by hand.
fn is_made_step(path: &str) -> bool {
    let Some((step, _)) = path
        .strip_prefix("site/tutorial/")
        .and_then(|rest| rest.split_once('/'))
    else {
        return false;
    };
    let bytes = step.as_bytes();
    bytes.len() > 3 && bytes[2] == b'-' && step[..2].parse::<u8>().is_ok_and(|number| number >= 2)
}

/// Each file's added plus removed lines from `git diff --numstat -z`;
/// binary files (`-`) are left out. A rename (`added\tremoved\t\0old\0new\0`)
/// counts under its new path.
pub fn numstat(output: &str) -> Vec<(String, usize)> {
    let mut files = Vec::new();
    let mut fields = output.split('\0');
    while let Some(entry) = fields.next() {
        let mut parts = entry.splitn(3, '\t');
        let (Some(added), Some(removed), Some(path)) = (parts.next(), parts.next(), parts.next())
        else {
            continue;
        };
        let path = if path.is_empty() {
            fields.next();
            fields.next().unwrap_or_default()
        } else {
            path
        };
        if let (Ok(added), Ok(removed)) = (added.parse::<usize>(), removed.parse::<usize>()) {
            files.push((path.to_owned(), added + removed));
        }
    }
    files
}

/// The lines of an untracked file, or `None` for a binary one (a NUL byte,
/// as git judges it).
pub fn untracked_lines(bytes: &[u8]) -> Option<usize> {
    if bytes.contains(&0) {
        return None;
    }
    let pieces = bytes.split(|&b| b == b'\n').count();
    Some(pieces - usize::from(bytes.is_empty() || bytes.ends_with(b"\n")))
}

/// `n` with a comma every three digits.
pub fn thousands(n: usize) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, digit) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }
    out
}

/// A PR's size: its files by kind.
#[derive(Debug, Default)]
pub struct Size {
    pub files: Vec<(String, usize, Kind)>,
}

impl Size {
    pub fn of(files: Vec<(String, usize)>) -> Self {
        Size {
            files: files
                .into_iter()
                .map(|(path, lines)| {
                    let kind = classify(&path);
                    (path, lines, kind)
                })
                .collect(),
        }
    }

    fn total(&self, keep: impl Fn(Kind) -> bool) -> usize {
        self.files
            .iter()
            .filter(|(_, _, kind)| keep(*kind))
            .map(|(_, lines, _)| lines)
            .sum()
    }

    /// The lines the PR's size is.
    pub fn counted(&self) -> usize {
        self.total(Kind::counted)
    }

    /// The lines left out, generated or kept for a test.
    pub fn left_out(&self) -> usize {
        self.total(|k| matches!(k, Kind::LeftOut(_)))
    }

    /// The report: the counted total by kind, the left-out total by why,
    /// the tickets, and the largest counted files.
    pub fn report(&self, from: &str) -> String {
        let mut out = format!(
            "pr-size: {} counted lines (added + removed), {from} to the working tree\n",
            thousands(self.counted())
        );
        let by = |kinds: &mut dyn Iterator<Item = Kind>| {
            kinds
                .map(|k| format!("{} {}", k.name(), thousands(self.total(|f| f == k))))
                .collect::<Vec<_>>()
                .join(", ")
        };
        let _ = writeln!(out, "  counted: {}", by(&mut Kind::COUNTED.into_iter()));
        let _ = writeln!(
            out,
            "  left out: {} lines ({}), and binary files",
            thousands(self.left_out()),
            by(&mut LeftOut::ALL.into_iter().map(Kind::LeftOut))
        );
        let _ = writeln!(
            out,
            "  tickets: {} lines, counted apart",
            thousands(self.total(|k| k == Kind::Tickets))
        );
        let mut largest: Vec<_> = self.files.iter().filter(|f| f.2.counted()).collect();
        largest.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        for (path, lines, kind) in largest.into_iter().take(5) {
            let _ = writeln!(out, "{lines:>7}  {path} ({})", kind.name());
        }
        out
    }
}

/// How a PR's size reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    Fine,
    Warn,
    OverTheLimit,
    /// A bot's, a Sonar batch's or a ticket-only PR: its size is not a
    /// ticket's work.
    Exempt,
}

impl Verdict {
    pub fn of(counted: usize, kind: Option<&PrKind>) -> Self {
        if matches!(
            kind,
            Some(PrKind::Bot | PrKind::Sonar | PrKind::TicketsOnly(_) | PrKind::Post)
        ) {
            Verdict::Exempt
        } else if counted > LIMIT {
            Verdict::OverTheLimit
        } else if counted > WARN {
            Verdict::Warn
        } else {
            Verdict::Fine
        }
    }
}

/// Where the PR's ticket comes from, and so whether a missing `Size:` line
/// fails (CI) or only warns (a local run, the hook).
pub enum TicketSource {
    /// A ticket's file, read: its display path and body.
    File(String, String),
    /// No ticket to read, and why.
    Missing(String),
    /// A bot's, a Sonar batch's or a ticket-only PR.
    Exempt,
}

/// The problem with a PR of `counted` lines, if any, against its ticket's
/// `Size:` line. A number within a tenth of the measured one passes: a
/// merge or the line itself moves it.
pub fn size_problem(counted: usize, ticket: &TicketSource) -> Option<String> {
    if counted <= LIMIT {
        return None;
    }
    let lines = thousands(counted);
    let split = "Past this size reviews and mutation testing miss more (ticket 2053). Split \
                 what can wait into a new ticket (write-ticket), or write `Size: <number> \
                 counted lines, <why it wasn't split>` in the ticket's completion notes \
                 (work-ticket §3). Finished, tested work stays: it lands here with that line, \
                 or moves unchanged to a stacked PR";
    let (path, body) = match ticket {
        TicketSource::Exempt => return None,
        TicketSource::Missing(why) => {
            return Some(format!(
                "this PR is at {lines} counted lines, over the limit of {}: {why}. {split}",
                thousands(LIMIT)
            ));
        }
        TicketSource::File(path, body) => (path, body),
    };
    match tickets::size_line(body) {
        Err(e) => Some(format!("{path}: {e}")),
        Ok(None) => Some(format!(
            "this PR is at {lines} counted lines, over the limit of {}, and {path} has no \
             `Size:` line. {split}",
            thousands(LIMIT)
        )),
        Ok(Some(written)) if written.abs_diff(counted) * 10 > counted => Some(format!(
            "{path}: its `Size:` line says {}, but the PR is at {lines} counted lines: write \
             the measured number",
            thousands(written)
        )),
        Ok(Some(_)) => None,
    }
}

/// The warning for a PR of `counted` lines between [`WARN`] and [`LIMIT`].
fn warning(counted: usize) -> String {
    format!(
        "this PR is at {} counted lines, past {}: past this size reviews and mutation \
         testing miss more (ticket 2053). Split at the ticket's `**Split:**` point, or note \
         where it would split cleanly; past {} CI needs the split or a `Size:` line in the \
         ticket's completion notes (work-ticket §3). Finished, tested work stays: never \
         revert it to get under",
        thousands(counted),
        thousands(WARN),
        thousands(LIMIT)
    )
}

/// What a run found: the report, and the errors and warnings for
/// `report` in `main.rs`.
#[derive(Debug, Default)]
pub struct Outcome {
    pub report: String,
    /// The counted lines, base to the working tree (0 when unmeasured).
    pub counted: usize,
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
}

/// Judges a PR of `size`: past [`WARN`] a warning, and past [`LIMIT`] a
/// problem with its ticket's `Size:` line, an error when `strict` (CI with
/// the PR's title or an explicit ticket) and else a warning.
pub fn judge(
    size: &Size,
    kind: Option<&PrKind>,
    ticket: &TicketSource,
    strict: bool,
) -> (Vec<String>, Vec<String>) {
    let counted = size.counted();
    match Verdict::of(counted, kind) {
        Verdict::Fine | Verdict::Exempt => (Vec::new(), Vec::new()),
        Verdict::Warn => (Vec::new(), vec![warning(counted)]),
        Verdict::OverTheLimit => {
            let problem = size_problem(counted, ticket).into_iter().collect();
            if strict {
                (problem, Vec::new())
            } else {
                (Vec::new(), problem)
            }
        }
    }
}

fn git(repo_root: &Path, args: &[&str]) -> Result<String, String> {
    let output = Command::new("git")
        .args(args)
        .current_dir(repo_root)
        .output()
        .map_err(|e| format!("git did not run ({e})"))?;
    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    } else {
        Err(format!(
            "git {}: {}",
            args.join(" "),
            String::from_utf8_lossy(&output.stderr).trim()
        ))
    }
}

/// Which tree a run measures against the base.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tree {
    /// What `HEAD` holds: a commit's count before it.
    Head,
    /// What the index holds: the tree a plain `git commit` records.
    Index,
    /// The working tree, untracked files included: what a push or a PR
    /// will hold once it is all committed.
    Working,
}

/// The changed files of `repo_root`'s `tree` against `base`'s merge base
/// with `HEAD` (the working tree's untracked files included), and the short
/// hash counted from.
pub fn files_of(
    repo_root: &Path,
    base: &str,
    tree: Tree,
) -> Result<(Vec<(String, usize)>, String), String> {
    let from = git(repo_root, &["merge-base", base, "HEAD"])?
        .trim()
        .to_owned();
    let mut args = vec!["diff", "--numstat", "-z", "-M", "--no-ext-diff"];
    match tree {
        Tree::Head => args.extend([from.as_str(), "HEAD"]),
        Tree::Index => args.extend(["--cached", from.as_str()]),
        Tree::Working => args.push(&from),
    }
    let mut files = numstat(&git(repo_root, &args)?);
    if tree != Tree::Working {
        return Ok((files, from.chars().take(10).collect()));
    }
    let untracked = git(
        repo_root,
        &["ls-files", "--others", "--exclude-standard", "-z"],
    )?;
    for path in untracked.split('\0').filter(|p| !p.is_empty()) {
        if let Some(lines) = std::fs::read(repo_root.join(path))
            .ok()
            .and_then(|bytes| untracked_lines(&bytes))
        {
            files.push((path.to_owned(), lines));
        }
    }
    Ok((files, from.chars().take(10).collect()))
}

/// The counted lines `HEAD` already holds: a commit's count before it.
pub fn counted_at_head(repo_root: &Path, base: &str) -> Result<usize, String> {
    Ok(Size::of(files_of(repo_root, base, Tree::Head)?.0).counted())
}

/// Whether going from `before` counted lines to `after` crosses [`WARN`] or
/// [`LIMIT`], upward.
pub fn crosses_a_threshold(before: usize, after: usize) -> bool {
    [WARN, LIMIT]
        .into_iter()
        .any(|threshold| before <= threshold && after > threshold)
}

/// The top of the git working tree that holds `dir`.
pub fn repo_of(dir: &Path) -> Result<PathBuf, String> {
    Ok(PathBuf::from(
        git(dir, &["rev-parse", "--show-toplevel"])?.trim(),
    ))
}

/// The base a run counts from: `--base`, else `origin/main`, else `main`.
fn base_of(repo_root: &Path, base: Option<&str>) -> String {
    base.map_or_else(
        || {
            if git(repo_root, &["rev-parse", "--verify", "-q", "origin/main"]).is_ok() {
                "origin/main".to_owned()
            } else {
                "main".to_owned()
            }
        },
        str::to_owned,
    )
}

/// The ticket file of `id` in `tickets/done/`, or, when `open_too`, in
/// `tickets/open/` (a session measuring before it archives the ticket).
fn ticket_file(repo_root: &Path, id: &str, open_too: bool) -> TicketSource {
    let folders: &[&str] = if open_too {
        &["done", "open"]
    } else {
        &["done"]
    };
    for folder in folders {
        let dir = repo_root.join("tickets").join(folder);
        let Ok(files) = tickets::read_ticket_files(&dir) else {
            continue;
        };
        if let Some((name, body)) = files
            .into_iter()
            .find(|(name, _)| name.starts_with(&format!("{id}-")))
        {
            return TicketSource::File(format!("tickets/{folder}/{name}"), body);
        }
    }
    TicketSource::Missing(format!("ticket {id} is not in tickets/done/"))
}

/// The PR's kind and ticket, from `--ticket`, else `--pr-branch` and
/// `--pr-title` (CI), else the current branch (a local run). Returns
/// whether a missing `Size:` line fails.
fn pr_ticket(
    repo_root: &Path,
    options: &Options,
) -> Result<(Option<PrKind>, TicketSource, bool), String> {
    if let Some(file) = &options.ticket {
        let body = std::fs::read_to_string(repo_root.join(file))
            .map_err(|e| format!("{}: {e}", file.display()))?;
        return Ok((
            None,
            TicketSource::File(file.display().to_string(), body),
            true,
        ));
    }
    let (branch, title, strict) = match &options.pr_branch {
        Some(branch) => (branch.clone(), options.pr_title.as_deref(), true),
        None => (
            git(repo_root, &["rev-parse", "--abbrev-ref", "HEAD"])?
                .trim()
                .to_owned(),
            None,
            false,
        ),
    };
    let kind = Pr {
        branch: &branch,
        title,
    }
    .kind()?;
    let ticket = match &kind {
        PrKind::Work(id) => ticket_file(repo_root, id, !strict),
        PrKind::Bot | PrKind::Sonar | PrKind::TicketsOnly(_) | PrKind::Post => TicketSource::Exempt,
        // A pin move with more to fix than a pin PR holds is a ticket's work.
        PrKind::CrewPin { .. } => TicketSource::Missing(
            "a Crew pin PR has no ticket to say why: past the limit, its fixes are a ticket's work"
                .to_owned(),
        ),
        PrKind::GameSmall(id) => TicketSource::Missing(format!(
            "game ticket {id}'s small change (`Game {id}: …`) has no ticket here to say why"
        )),
        PrKind::None => TicketSource::Missing(format!("branch `{branch}` names no ticket")),
    };
    Ok((Some(kind), ticket, strict))
}

/// Measures and judges `repo_root`'s PR, its working tree.
pub fn run(repo_root: &Path, options: &Options) -> Outcome {
    run_on(repo_root, options, Tree::Working)
}

/// Measures and judges `repo_root`'s PR as `tree` holds it.
pub fn run_on(repo_root: &Path, options: &Options, tree: Tree) -> Outcome {
    let base = base_of(repo_root, options.base.as_deref());
    let (files, from) = match files_of(repo_root, &base, tree) {
        Ok(found) => found,
        Err(e) => {
            return Outcome {
                errors: vec![e],
                ..Outcome::default()
            };
        }
    };
    let size = Size::of(files);
    let mut outcome = Outcome {
        report: size.report(&from),
        counted: size.counted(),
        ..Outcome::default()
    };
    match pr_ticket(repo_root, options) {
        Ok((kind, ticket, strict)) => {
            let (errors, warnings) = judge(&size, kind.as_ref(), &ticket, strict);
            outcome.errors = errors;
            outcome.warnings = warnings;
        }
        Err(e) => outcome.errors.push(e),
    }
    outcome
}

/// What a Claude Code `PreToolUse` hook is given on stdin, as far as
/// `pr-size` needs it: the session's directory and the shell command.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct HookInput {
    pub cwd: Option<PathBuf>,
    pub command: String,
}

/// Reads the hook's input; a missing field (or no JSON at all, from a
/// person running `--hook` by hand) is left empty.
pub fn hook_input(json: &str) -> HookInput {
    let value: serde_json::Value = serde_json::from_str(json).unwrap_or_default();
    HookInput {
        cwd: value["cwd"]
            .as_str()
            .filter(|cwd| !cwd.is_empty())
            .map(PathBuf::from),
        command: value["tool_input"]["command"]
            .as_str()
            .unwrap_or_default()
            .to_owned(),
    }
}

/// The PR step a shell command runs, for the hook.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrStep {
    /// `git commit` alone: answered only when it crosses a threshold. It
    /// records the index, unless the command stages first (`git add`, `git
    /// commit -a`) or names paths (`--`, `--only`, `--include`), when it
    /// may record the working tree.
    Commit { beyond_the_index: bool },
    /// `git push` or `gh pr create`, with a commit or not: always answered.
    PushOrPr,
}

/// The PR step a shell command runs: `git commit`, `git push` or `gh pr
/// create`. The hooks' `if` rules also fire on commands Claude Code can't
/// analyze (a `$VAR`, a `$(...)`), so the hook checks for itself.
pub fn pr_step(command: &str) -> Option<PrStep> {
    let words: Vec<&str> = command
        .split(|c: char| c.is_whitespace() || ";&|(){}".contains(c))
        .filter(|word| !word.is_empty())
        .collect();
    if words.windows(2).any(|pair| pair == ["git", "push"])
        || words
            .windows(3)
            .any(|three| three == ["gh", "pr", "create"])
    {
        Some(PrStep::PushOrPr)
    } else if let Some(at) = words.windows(2).position(|pair| pair == ["git", "commit"]) {
        // `-a`, `-o`, `-i`, alone or in a cluster (`-am`), and their long
        // forms; `--` before paths.
        let beyond = |word: &&str| {
            matches!(
                *word,
                "--" | "--all" | "--only" | "--include" | "--pathspec-from-file"
            ) || word.starts_with("--pathspec-from-file=")
                || (word.starts_with('-')
                    && !word.starts_with("--")
                    && word.contains(['a', 'o', 'i']))
        };
        let beyond_the_index = words.windows(2).any(|pair| pair == ["git", "add"])
            || words[at + 2..].iter().any(beyond);
        Some(PrStep::Commit { beyond_the_index })
    } else {
        None
    }
}

/// Whether a `git commit` in `command` has a bare argument that names a path
/// in `dir`: `git commit -m x big.rs` commits `big.rs` as the working tree
/// holds it. A message word that happens to name a file errs toward the
/// working tree, which only warns more.
pub fn commit_names_a_path(command: &str, dir: &Path) -> bool {
    let words: Vec<&str> = command
        .split(|c: char| c.is_whitespace() || ";&|(){}\"'".contains(c))
        .filter(|word| !word.is_empty())
        .collect();
    let Some(at) = words.windows(2).position(|pair| pair == ["git", "commit"]) else {
        return false;
    };
    words[at + 2..]
        .iter()
        .any(|word| !word.starts_with('-') && dir.join(word).exists())
}

/// A Claude Code `PreToolUse` hook's answer that gives the session
/// `message` and lets the command run.
fn hook_json(message: &str) -> String {
    serde_json::json!({
        "hookSpecificOutput": {
            "hookEventName": "PreToolUse",
            "additionalContext": format!("pr-size: {message}"),
        }
    })
    .to_string()
}

/// The hook's answer when the PR couldn't be measured: one line, and the
/// command runs.
fn unmeasured(error: &str) -> String {
    let error = error.split_whitespace().collect::<Vec<_>>().join(" ");
    hook_json(&format!("couldn't measure ({error}); CI will")) + "\n"
}

/// The hook's answer for its input `stdin`: nothing unless the command is a
/// PR step, else the warning for the repository of the session's `cwd` (the
/// hook process itself runs in the main checkout, not the worktree).
/// `fallback` is measured when the input names no directory. A commit is
/// judged on the tree it will record (the index, or the working tree when
/// it stages first or names paths), and answered only when that takes the
/// count across
/// [`WARN`] or [`LIMIT`] from the count at `HEAD`; a push or a new PR is
/// judged on the working tree whenever there is a warning. A failed
/// measurement answers so in one line. The command always runs.
pub fn hook_answer(stdin: &str, fallback: &Path, base: Option<&str>) -> String {
    let input = hook_input(stdin);
    // No command (a person running `--hook` by hand) answers as a push.
    let step = if input.command.is_empty() {
        PrStep::PushOrPr
    } else {
        match pr_step(&input.command) {
            Some(step) => step,
            None => return String::new(),
        }
    };
    let root = match &input.cwd {
        Some(cwd) => match repo_of(cwd) {
            Ok(top) => top,
            Err(e) => return unmeasured(&e),
        },
        None => fallback.to_path_buf(),
    };
    let base = base_of(&root, base);
    let options = Options {
        base: Some(base.clone()),
        ..Options::default()
    };
    let cwd = input.cwd.as_deref().unwrap_or(&root);
    let tree = match step {
        PrStep::Commit {
            beyond_the_index: false,
        } if !commit_names_a_path(&input.command, cwd) => Tree::Index,
        _ => Tree::Working,
    };
    let outcome = run_on(&root, &options, tree);
    if !outcome.errors.is_empty() {
        return unmeasured(&outcome.errors.join("; "));
    }
    if outcome.warnings.is_empty() {
        return String::new();
    }
    if matches!(step, PrStep::Commit { .. }) {
        match counted_at_head(&root, &base) {
            Ok(before) if !crosses_a_threshold(before, outcome.counted) => return String::new(),
            Ok(_) => {}
            Err(e) => return unmeasured(&e),
        }
    }
    hook_json(&outcome.warnings.join("\n")) + "\n"
}

#[cfg(test)]
mod tests;
