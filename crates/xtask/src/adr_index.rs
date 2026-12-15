//! `cargo xtask adr-index`: the table of `docs/adr/README.md`, made from
//! the ADR files and written only by the bot on `main` (ticket 3565,
//! ADR-0182).
//!
//! Every PR that added an ADR appended a row at the table's end, and every
//! PR that extended an old ADR rewrote its row, so two such PRs conflicted
//! in the index. Now each row is the file's number, its heading after
//! `ADR-NNNN: ` and its `Status:` bullet joined onto one line; the table
//! sits between [`START`] and [`END`], and the text around it stays
//! hand-written.
//!
//! - `--write` writes the block from the files, each ADR's changed-by
//!   block ([`adrs`], ticket 3516), and the page of the decisions' rules in
//!   force ([`decisions`], ticket 3917);
//! - `--check` fails when any differs from what `--write` makes (the
//!   bot's run's last step);
//! - `--untouched <base>` fails when any differs from `<base>`'s: a PR
//!   edited it. `check-docs` runs it, choosing the base from where it
//!   runs ([`guard_base`]).

use std::fs;
use std::path::Path;

use crate::adrs;
use crate::decisions;
use crate::generated;
use crate::ids::{ADR_DIR, ADR_INDEX, leading_number};
use crate::merges::git;

/// The line before the generated table.
pub const START: &str = "<!-- adr-index: generated on main by .github/workflows/adr-index.yml -->";
/// The line after it.
pub const END: &str = "<!-- /adr-index -->";

/// What the bot says when a PR edits the table.
const BOT: &str = "the table between the adr-index markers is written on `main` by the \
                   adr-index bot (.github/workflows/adr-index.yml) after each merge, so no PR \
                   edits it (ADR-0182); put the block back as the base has it, and change an \
                   ADR's title or status in its own file";

/// One row of the index.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub number: u32,
    pub file: String,
    pub title: String,
    pub status: String,
}

/// What `adr-index` is asked to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Mode {
    Write,
    Check,
    Untouched(String),
}

impl Mode {
    /// `--write`, `--check` or `--untouched <base>`.
    pub fn parse(args: &[String]) -> Option<Self> {
        match args {
            [flag] if flag == "--write" => Some(Self::Write),
            [flag] if flag == "--check" => Some(Self::Check),
            [flag, base] if flag == "--untouched" => Some(Self::Untouched(base.clone())),
            _ => None,
        }
    }
}

/// Runs `mode` in `root`; the errors, empty when it passed.
pub fn run(root: &Path, mode: &Mode) -> Vec<String> {
    let result = match mode {
        Mode::Write => write(root),
        Mode::Check => check(root),
        Mode::Untouched(base) => untouched(root, base),
    };
    result.err().unwrap_or_default()
}

/// Writes the index, every ADR's changed-by block (ticket 3516) and the
/// standing rules (ticket 3917).
fn write(root: &Path) -> Result<(), Vec<String>> {
    let index = read_index(root)?;
    let adrs = adrs::load(root)?;
    let new = replace_block(&index, &render(&rows_of(&adrs))).map_err(|e| vec![e])?;
    if new != index {
        fs::write(root.join(ADR_INDEX), new).map_err(|e| vec![format!("{ADR_INDEX}: {e}")])?;
    }
    adrs::write_blocks(root, &adrs)?;
    decisions::write(root).map_err(|e| vec![e])
}

fn check(root: &Path) -> Result<(), Vec<String>> {
    let index = read_index(root)?;
    let adrs = adrs::load(root)?;
    let new = replace_block(&index, &render(&rows_of(&adrs))).map_err(|e| vec![e])?;
    let mut errors = Vec::new();
    if normalized(&new) != normalized(&index) {
        errors.push(format!(
            "{ADR_INDEX}: the table differs from the ADR files; the adr-index bot writes it on \
             `main` (`cargo xtask adrs --write`)"
        ));
    }
    errors.extend(adrs::stale_blocks(&adrs));
    errors.extend(decisions::stale(root));
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

/// Also reads every ADR file, so a PR whose new ADR the bot couldn't write
/// a row for fails here, not in the bot's run after the merge.
fn untouched(root: &Path, base: &str) -> Result<(), Vec<String>> {
    let index = read_index(root)?;
    rows(root)?;
    let before = base_index(root, base).map_err(|e| vec![e])?;
    let mut errors: Vec<String> = compare_blocks(&before, &index).err().into_iter().collect();
    errors.extend(adrs::untouched_blocks(root, base));
    errors.extend(decisions::untouched(root, base));
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

/// The index at `base`: empty when `base` has no such file; an error when
/// `base` itself can't be read, so a mistyped or unfetched base never
/// passes as one without markers.
fn base_index(root: &Path, base: &str) -> Result<String, String> {
    base_file(root, base, ADR_INDEX)
}

/// The file `path` at `base`: empty when `base` has no such file; an error
/// when `base` itself can't be read. The roadmap's guard reads its base
/// here too (ticket 3906).
pub fn base_file(root: &Path, base: &str, path: &str) -> Result<String, String> {
    git(
        root,
        &["rev-parse", "--verify", "-q", &format!("{base}^{{commit}}")],
    )
    .map_err(|_| {
        format!("{path}: the base `{base}` is not a commit here; fetch it (`git fetch origin`)")
    })?;
    let listed = git(root, &["ls-tree", "--name-only", base, "--", path])?;
    if listed.trim().is_empty() {
        return Ok(String::new());
    }
    git(root, &["show", &format!("{base}:{path}")])
}

/// Passes when `head`'s block is `base`'s, or `base` has no block yet (the
/// PR that adds the markers).
pub fn compare_blocks(base: &str, head: &str) -> Result<(), String> {
    let Some(before) = block(base) else {
        return Ok(());
    };
    match block(head) {
        Some(after) if normalized(after) == normalized(before) => Ok(()),
        Some(_) => Err(format!("{ADR_INDEX}: a row was edited; {BOT}")),
        None => Err(format!(
            "{ADR_INDEX}: the adr-index markers were removed; {BOT}"
        )),
    }
}

/// The base `check-docs` holds the block to, or `None` where nothing is
/// held: on a PR in CI, its base branch; by hand on any branch but `main`,
/// its merge base with `origin/main`; on `main`, nothing (the bot's run
/// checks freshness there).
pub fn guard_base(root: &Path) -> Result<Option<String>, String> {
    let env = |name: &str| std::env::var(name).ok().filter(|v| !v.is_empty());
    if let Some(base) = env("GITHUB_BASE_REF") {
        // CI checks out GitHub's merge of the PR: its first parent is the
        // base it was built from, which `origin/{base}` may have passed
        // since (the bot's own push, for one). A shallow job has both
        // parents at depth 2.
        let resolves = |rev: &str| {
            git(
                root,
                &["rev-parse", "--verify", "-q", &format!("{rev}^{{commit}}")],
            )
            .is_ok()
        };
        if resolves("HEAD^2") && resolves("HEAD^1") {
            return Ok(Some("HEAD^1".to_owned()));
        }
        let origin = format!("origin/{base}");
        if resolves(&origin) {
            return Ok(Some(origin));
        }
        return Err(format!(
            "{ADR_INDEX}: neither origin/{base} nor HEAD^1 is fetched; the checks of the ADR \
             index and the roadmap's generated parts need the PR's base"
        ));
    }
    let branch = if env("GITHUB_ACTIONS").is_some() {
        env("GITHUB_REF_NAME").unwrap_or_default()
    } else {
        git(root, &["rev-parse", "--abbrev-ref", "HEAD"])?
            .trim()
            .to_owned()
    };
    if branch == "main" {
        return Ok(None);
    }
    let main = ["origin/main", "main"]
        .into_iter()
        .find(|rev| git(root, &["rev-parse", "--verify", "-q", rev]).is_ok())
        .ok_or_else(|| {
            format!(
                "{ADR_INDEX}: no origin/main to check the ADR index and the roadmap against; \
                 `git fetch origin`"
            )
        })?;
    let base = git(root, &["merge-base", "HEAD", main])?;
    Ok(Some(base.trim().to_owned()))
}

/// `check-docs`'s guard: `check` (there, [`untouched`] and the roadmap's
/// `roadmap_guard::untouched`, ticket 3906) against [`guard_base`]; its
/// errors, then its warnings, a base that can't be chosen reported once. A
/// shallow clone without the base (CI's `test` and `mutants` jobs, at
/// depth 1) is a warning: the `tickets` job, which fetches the whole
/// history, holds the PR to it.
pub fn guard_with(root: &Path, check: impl Fn(&str) -> Vec<String>) -> (Vec<String>, Vec<String>) {
    match guard_base(root) {
        Ok(Some(base)) => (check(&base), Vec::new()),
        Ok(None) => (Vec::new(), Vec::new()),
        Err(e) if is_shallow(root) => (
            Vec::new(),
            vec![format!("{e} (a shallow clone: not checked here)")],
        ),
        Err(e) => (vec![e], Vec::new()),
    }
}

fn is_shallow(root: &Path) -> bool {
    git(root, &["rev-parse", "--is-shallow-repository"]).is_ok_and(|out| out.trim() == "true")
}

fn read_index(root: &Path) -> Result<String, Vec<String>> {
    fs::read_to_string(root.join(ADR_INDEX)).map_err(|e| vec![format!("{ADR_INDEX}: {e}")])
}

/// Every ADR file's row, sorted by number; the template (0000) is none.
fn rows(root: &Path) -> Result<Vec<Row>, Vec<String>> {
    Ok(rows_of(&adrs::load(root)?))
}

/// The rows of `adrs`: each Status cell is the file's `Status:` line and
/// the changed-by list the newer ADRs' forward lines make (ticket 3516).
fn rows_of(adrs: &[adrs::Adr]) -> Vec<Row> {
    let changes = adrs::changes(adrs);
    adrs.iter()
        .map(|adr| Row {
            status: adrs::row_status(
                &adr.row.status,
                changes.get(&adr.row.number).map_or(&[][..], Vec::as_slice),
            ),
            ..adr.row.clone()
        })
        .collect()
}

/// The row of the ADR file `name` whose text is `text`.
pub fn parse(name: &str, text: &str) -> Result<Row, String> {
    let at = |what: &str| format!("{ADR_DIR}/{name}: {what}");
    let number = leading_number(name).ok_or_else(|| at("not named `NNNN-<slug>.md`"))?;
    let heading = text
        .lines()
        .next()
        .and_then(|line| line.strip_prefix("# "))
        .ok_or_else(|| at("its first line is not a `# ADR-NNNN: <title>` heading"))?;
    let prefix = format!("ADR-{number:04}: ");
    let title = heading.trim_end().strip_prefix(&prefix).ok_or_else(|| {
        at(&format!(
            "its heading doesn't start with `{prefix}` (the number of its file)"
        ))
    })?;
    let status = status(text).ok_or_else(|| at("it has no `- **Status:**` bullet"))?;
    Ok(Row {
        number,
        file: name.to_owned(),
        title: title.trim().to_owned(),
        status,
    })
}

/// The text of the `- **Status:**` bullet, its wrapped lines joined.
fn status(text: &str) -> Option<String> {
    let mut lines = text.lines();
    let first = lines.find_map(|line| line.strip_prefix("- **Status:**"))?;
    let mut words: Vec<&str> = vec![first.trim()];
    for line in lines {
        let continues = line.starts_with(' ') || line.starts_with('\t');
        if !continues || line.trim().is_empty() {
            break;
        }
        words.push(line.trim());
    }
    Some(words.join(" ").trim().to_owned())
}

/// The table, header and rows, each line ending in `\n`.
pub fn render(rows: &[Row]) -> String {
    let header = String::from("| ADR | Title | Status |\n| --- | ----- | ------ |\n");
    rows.iter().fold(header, |out, row| {
        out + &format!(
            "| [{:04}]({}) | {} | {} |\n",
            row.number,
            row.file,
            cell(&row.title),
            cell(&row.status)
        )
    })
}

/// A cell's text: a `|` escaped, so it stays in its column.
fn cell(text: &str) -> String {
    text.replace('|', "\\|")
}

/// The text between [`START`]'s line and [`END`]'s, or `None` without
/// both.
fn block(index: &str) -> Option<&str> {
    generated::block(index, START, END)
}

/// The lines of `index`, counted from 1, from [`START`]'s to [`END`]'s, or
/// `None` without both. `check-links` leaves their links to the bot: they
/// are the files' own names, which a PR that renames an ADR can't change
/// there (ticket 3592), and the bot's run checks the table on `main`.
pub fn block_lines(index: &str) -> Option<std::ops::RangeInclusive<usize>> {
    let start = index.find(START)?;
    let end = start + index[start..].find(END)?;
    let line = |at: usize| index[..at].matches('\n').count() + 1;
    Some(line(start)..=line(end))
}

/// `index` with the block between the markers made `table`, the text
/// around it kept byte for byte.
pub fn replace_block(index: &str, table: &str) -> Result<String, String> {
    generated::replace_block(index, START, END, &format!("\n\n{table}\n"))
        .map_err(|e| format!("{ADR_INDEX}: {e} around the table"))
}

/// `text` with CRLF read as LF, so a Windows checkout compares equal.
fn normalized(text: &str) -> String {
    text.replace("\r\n", "\n")
}

#[cfg(test)]
mod tests;
