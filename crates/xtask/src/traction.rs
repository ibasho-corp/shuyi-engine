//! `cargo xtask traction`: the engine's traction as one dated CSV row
//! (ticket 2860, `docs/traction.md`).
//!
//! It only reads totals GitHub and crates.io already keep, with `gh` and
//! `curl`. Nothing here, in the engine or on the website reports anything
//! (decision `D-2026-11-28.32`); `traction/tests.rs` holds the website and
//! the lock file to that.
//!
//! A number that couldn't be read is an empty field, never a zero.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde_json::Value;

use crate::layers::is_shipped;
use crate::publish;

#[cfg(test)]
mod tests;

/// The repository measured.
const REPO: &str = "ibasho-corp/shuyi-engine";

/// Owners whose repositories and issues are ours, not traction.
const OURS: [&str; 2] = ["ibasho-corp", "Zafnok"];

/// The secret, and the variable that carries it.
const TOKEN: &str = "TRACTION_TOKEN";

/// Where the setup is written.
const SETUP: &str = "add the Actions secret TRACTION_TOKEN (docs/traction.md, Setup)";

/// The days of issues one row counts.
const ISSUE_DAYS: u64 = 7;

/// How crates.io's data-access policy asks a client to name itself.
const AGENT: &str = "shuyi-traction (https://github.com/ibasho-corp/shuyi-engine)";

/// The CSV's columns, in order.
const COLUMNS: [&str; 18] = [
    "date",
    "stars",
    "forks",
    "watchers",
    "issues_by_others_7d",
    "views_14d",
    "unique_visitors_14d",
    "clones_14d",
    "unique_cloners_14d",
    "referrers_14d",
    "views_by_day",
    "clones_by_day",
    "release_downloads",
    "archive_downloads",
    "release_files",
    "crates_downloads",
    "crates_recent_downloads",
    "crates",
];

/// The columns only a repository's admin can read, and the one that needs a
/// token to search.
const DEPENDENTS: &str = "public_dependents";

/// Every column: [`COLUMNS`], then [`DEPENDENTS`].
fn columns() -> impl Iterator<Item = &'static str> {
    COLUMNS.into_iter().chain([DEPENDENTS])
}

/// Which sign-in a GitHub read uses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum With {
    /// Whatever `gh` has: in a workflow, its own `GITHUB_TOKEN`.
    Ambient,
    /// The one that may read traffic and search code.
    Owner,
}

/// Where the numbers come from; the tests answer from recorded files.
trait Source {
    /// `gh api <args>`'s output.
    fn github(&self, with: With, args: &[&str]) -> Result<String, String>;
    /// crates.io's answer to `url`.
    fn crates_io(&self, url: &str) -> Result<String, String>;
}

/// The real sources.
struct Live {
    /// The secret, when the run has one.
    token: Option<String>,
    /// The programs: `gh` and `curl`.
    gh: &'static str,
    curl: &'static str,
}

impl Source for Live {
    fn github(&self, with: With, args: &[&str]) -> Result<String, String> {
        let mut command = Command::new(self.gh);
        command.arg("api").args(args);
        if with == With::Owner
            && let Some(token) = &self.token
        {
            command.env("GH_TOKEN", token);
        }
        output(command, "gh api", args.last().copied().unwrap_or_default())
    }

    fn crates_io(&self, url: &str) -> Result<String, String> {
        let mut command = Command::new(self.curl);
        command.args([
            "--silent",
            "--show-error",
            "--fail",
            "--retry",
            "8",
            "--retry-all-errors",
            "--retry-max-time",
            "400",
            "--max-time",
            "60",
            "--user-agent",
            AGENT,
            url,
        ]);
        output(command, "curl", url)
    }
}

/// `command`'s standard output, or why it failed.
fn output(mut command: Command, program: &str, what: &str) -> Result<String, String> {
    let output = command
        .output()
        .map_err(|e| format!("`{program}` is not available ({e})"))?;
    if !output.status.success() {
        return Err(format!(
            "`{program}` failed for {what}: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// What the run has to read the admin's numbers with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Access {
    /// A sign-in that may read traffic and search code is at hand: the
    /// secret, or a person's own `gh`.
    owner: bool,
}

/// One run's row, and what to say about it.
#[derive(Debug, Default)]
struct Row {
    /// The fields that could be read, by column.
    fields: BTreeMap<&'static str, String>,
    /// What to warn of.
    warnings: Vec<String>,
    /// What makes the run fail, after the row is written.
    errors: Vec<String>,
}

impl Row {
    fn set(&mut self, column: &'static str, value: &impl ToString) {
        self.fields.insert(column, value.to_string());
    }

    /// The CSV's header line.
    fn header() -> String {
        columns().collect::<Vec<_>>().join(",")
    }

    /// The row's line: an unread field is empty.
    fn line(&self) -> String {
        columns()
            .map(|c| self.fields.get(c).map_or("", String::as_str))
            .collect::<Vec<_>>()
            .join(",")
    }
}

/// Reads every number that can be read.
fn collect(source: &dyn Source, access: Access, crates: &[String], now: u64) -> Row {
    let mut row = Row::default();
    row.set("date", &date(now));

    // Public numbers: a failure fails the run, after the row is kept.
    let public = [
        repository(source, &mut row),
        issues(source, &mut row, now),
        releases(source, &mut row),
        crates_io(source, &mut row, crates),
    ];
    row.errors
        .extend(public.into_iter().filter_map(Result::err));

    if access.owner {
        if let Err(e) = traffic(source, &mut row) {
            row.errors
                .push(format!("traffic left empty: {e}; to fix it, {SETUP}"));
        }
        // GitHub's code search is incomplete by nature: a warning.
        match dependents(source, crates) {
            Ok(count) => row.set(DEPENDENTS, &count),
            Err(e) => row
                .warnings
                .push(format!("public dependents left empty: {e}")),
        }
    } else {
        row.warnings.push(format!(
            "traffic and public dependents left empty, with no {TOKEN}: {SETUP}"
        ));
    }
    row
}

fn json(text: &str) -> Result<Value, String> {
    serde_json::from_str(text).map_err(|e| format!("an answer isn't JSON ({e})"))
}

fn number(value: &Value, key: &str) -> Result<u64, String> {
    value[key]
        .as_u64()
        .ok_or_else(|| format!("an answer has no number `{key}`"))
}

fn list<'a>(value: &'a Value, what: &str) -> Result<&'a Vec<Value>, String> {
    value
        .as_array()
        .ok_or_else(|| format!("`{what}` isn't a list"))
}

/// Text made safe for one field: no separator of the CSV or of a list in a
/// field, and nothing a spreadsheet would take for a formula.
fn clean(text: &str) -> String {
    let text: String = text
        .chars()
        .map(|c| match c {
            ',' | ';' | ':' | '"' => ' ',
            c if c.is_control() => ' ',
            c => c,
        })
        .collect();
    text.trim_start_matches(['=', '+', '-', '@', ' '])
        .to_string()
}

/// Every page of `path`'s list, as one list.
fn pages(source: &dyn Source, path: &str) -> Result<Vec<Value>, String> {
    let answer = json(&source.github(With::Ambient, &["--paginate", "--slurp", path])?)?;
    let mut all = Vec::new();
    for page in list(&answer, path)? {
        all.extend(list(page, path)?.iter().cloned());
    }
    Ok(all)
}

fn repository(source: &dyn Source, row: &mut Row) -> Result<(), String> {
    let answer = json(&source.github(With::Ambient, &[&format!("repos/{REPO}")])?)?;
    row.set("stars", &number(&answer, "stargazers_count")?);
    row.set("forks", &number(&answer, "forks_count")?);
    // `watchers_count` is the stars again.
    row.set("watchers", &number(&answer, "subscribers_count")?);
    Ok(())
}

/// Issues opened in the last [`ISSUE_DAYS`] days by neither us nor a bot.
fn issues(source: &dyn Source, row: &mut Row, now: u64) -> Result<(), String> {
    let since = timestamp(now.saturating_sub(ISSUE_DAYS * 86_400));
    let all = pages(
        source,
        &format!("repos/{REPO}/issues?state=all&since={since}&per_page=100"),
    )?;
    let count = all
        .iter()
        .filter(|issue| {
            // The list holds pull requests too.
            issue["pull_request"].is_null()
                && issue["created_at"].as_str().is_some_and(|at| at >= &*since)
                && issue["user"]["type"].as_str() != Some("Bot")
                && issue["user"]["login"]
                    .as_str()
                    .is_some_and(|login| !ours(login))
        })
        .count();
    row.set("issues_by_others_7d", &count);
    Ok(())
}

fn ours(owner: &str) -> bool {
    OURS.iter().any(|o| o.eq_ignore_ascii_case(owner))
}

/// Downloads of each file of each published release.
fn releases(source: &dyn Source, row: &mut Row) -> Result<(), String> {
    let all = pages(source, &format!("repos/{REPO}/releases?per_page=100"))?;
    let (mut total, mut archives, mut files) = (0, 0, Vec::new());
    // A draft shows to an admin's sign-in, and is not public.
    for release in all.iter().filter(|r| r["draft"] != true) {
        let tag = release["tag_name"].as_str().unwrap_or_default();
        let version = tag.strip_prefix('v').unwrap_or(tag);
        for asset in list(&release["assets"], "assets")? {
            let name = asset["name"].as_str().unwrap_or_default();
            let count = number(asset, "download_count")?;
            total += count;
            if is_archive(name, version) {
                archives += count;
            }
            files.push(format!("{}/{}:{count}", clean(tag), clean(name)));
        }
    }
    row.set("release_downloads", &total);
    row.set("archive_downloads", &archives);
    row.set("release_files", &files.join(";"));
    Ok(())
}

/// Whether `name` is a `shuyi-<version>-<platform>` archive.
fn is_archive(name: &str, version: &str) -> bool {
    name.strip_prefix("shuyi-")
        .and_then(|rest| rest.strip_prefix(version))
        .and_then(|rest| rest.strip_prefix('-'))
        .is_some_and(|platform| {
            [".tar.gz", ".zip"]
                .iter()
                .any(|end| platform.strip_suffix(end).is_some())
        })
}

/// Total and recent (90 days) downloads of each published crate.
fn crates_io(source: &dyn Source, row: &mut Row, crates: &[String]) -> Result<(), String> {
    let mut url = "https://crates.io/api/v1/crates?per_page=100".to_string();
    for name in crates {
        let _ = write!(url, "&ids%5B%5D={name}");
    }
    let answer = json(&source.crates_io(&url)?)?;
    let found = list(&answer["crates"], "crates")?;
    let (mut total, mut recent, mut each) = (0, 0, Vec::new());
    for name in crates {
        let Some(one) = found.iter().find(|c| c["name"] == name.as_str()) else {
            return Err(format!("crates.io's answer has no crate {name}"));
        };
        let (all, late) = (number(one, "downloads")?, number(one, "recent_downloads")?);
        total += all;
        recent += late;
        each.push(format!("{name}:{all}:{late}"));
    }
    row.set("crates_downloads", &total);
    row.set("crates_recent_downloads", &recent);
    row.set("crates", &each.join(";"));
    Ok(())
}

/// GitHub's last 14 days of views and clones, and the top referrers. All or
/// nothing, so a row never holds half a refusal.
fn traffic(source: &dyn Source, row: &mut Row) -> Result<(), String> {
    let get = |what: &str| -> Result<Value, String> {
        json(&source.github(With::Owner, &[&format!("repos/{REPO}/traffic/{what}")])?)
    };
    let (views, clones, referrers) = (get("views")?, get("clones")?, get("popular/referrers")?);
    let days = |answer: &Value, what: &str| -> Result<String, String> {
        let mut days = Vec::new();
        for day in list(&answer[what], what)? {
            let at = day["timestamp"].as_str().unwrap_or_default();
            days.push(format!(
                "{}:{}:{}",
                clean(at.get(..10).unwrap_or(at)),
                number(day, "count")?,
                number(day, "uniques")?
            ));
        }
        Ok(days.join(";"))
    };
    let mut from = Vec::new();
    for referrer in list(&referrers, "referrers")? {
        from.push(format!(
            "{}:{}:{}",
            clean(referrer["referrer"].as_str().unwrap_or_default()),
            number(referrer, "count")?,
            number(referrer, "uniques")?
        ));
    }
    let fields = [
        ("views_14d", number(&views, "count")?.to_string()),
        (
            "unique_visitors_14d",
            number(&views, "uniques")?.to_string(),
        ),
        ("clones_14d", number(&clones, "count")?.to_string()),
        (
            "unique_cloners_14d",
            number(&clones, "uniques")?.to_string(),
        ),
        ("referrers_14d", from.join(";")),
        ("views_by_day", days(&views, "views")?),
        ("clones_by_day", days(&clones, "clones")?),
    ];
    for (column, value) in fields {
        row.set(column, &value);
    }
    Ok(())
}

/// How many public repositories that aren't ours have a `Cargo.toml` that
/// depends on the engine. Only the count leaves this function.
fn dependents(source: &dyn Source, crates: &[String]) -> Result<usize, String> {
    let mut found = Vec::new();
    for page in 1.. {
        let path = format!("search/code?q=shuyi+filename%3ACargo.toml&per_page=100&page={page}");
        let answer = json(&source.github(With::Owner, &[&path])?)?;
        if answer["incomplete_results"] != false {
            return Err("GitHub's code search gave up part way".to_string());
        }
        let total = number(&answer, "total_count")?;
        if total > 1000 {
            return Err(format!(
                "{total} matches, more than GitHub's code search gives back"
            ));
        }
        let items = list(&answer["items"], "items")?;
        found.extend(items.iter().cloned());
        if items.is_empty() || found.len() as u64 >= total {
            break;
        }
    }
    // Unrelated projects always match the word. A search that shows only this
    // repository is one the token can't see past, so it counted nothing.
    if found
        .iter()
        .all(|item| item["repository"]["full_name"] == REPO)
    {
        return Err("the search showed no other repository".to_string());
    }
    let mut users = BTreeSet::new();
    for item in &found {
        let repository = &item["repository"];
        let name = repository["full_name"].as_str().unwrap_or_default();
        let owner = name.split('/').next().unwrap_or_default();
        if repository["private"] != false || ours(owner) || users.contains(name) {
            continue;
        }
        let url = item["url"].as_str().unwrap_or_default();
        if !url.starts_with("https://api.github.com/") {
            return Err("a match has no API address".to_string());
        }
        let manifest = source.github(
            With::Owner,
            &["-H", "Accept: application/vnd.github.raw+json", url],
        )?;
        if uses_engine(&manifest, crates) {
            users.insert(name.to_string());
        }
    }
    Ok(users.len())
}

/// Whether a `Cargo.toml` depends on a published engine crate from crates.io,
/// or on anything from this repository by git. The word alone is not enough:
/// other projects are named shuyi.
fn uses_engine(manifest: &str, crates: &[String]) -> bool {
    fn walk(table: &toml::Table, crates: &[String]) -> bool {
        table.iter().any(|(key, value)| {
            let Some(inner) = value.as_table() else {
                return false;
            };
            if matches!(
                key.as_str(),
                "dependencies" | "dev-dependencies" | "build-dependencies"
            ) {
                inner.iter().any(|(name, spec)| depends(name, spec, crates))
            } else {
                // `[workspace]`, `[target.'cfg(…)']`, `[patch.…]`.
                walk(inner, crates)
            }
        })
    }
    fn depends(name: &str, spec: &toml::Value, crates: &[String]) -> bool {
        let ours = |name: &str| crates.iter().any(|c| c == name);
        match spec {
            toml::Value::String(_) => ours(name),
            toml::Value::Table(spec) => {
                let package = spec
                    .get("package")
                    .and_then(toml::Value::as_str)
                    .unwrap_or(name);
                match spec.get("git").and_then(toml::Value::as_str) {
                    Some(git) => git.contains(REPO),
                    None => ours(package) && spec.contains_key("version"),
                }
            }
            _ => false,
        }
    }
    manifest
        .parse::<toml::Table>()
        .is_ok_and(|table| walk(&table, crates))
}

/// The year, month and day of a Unix time, in UTC.
fn civil(now: u64) -> (u64, u64, u64) {
    // Howard Hinnant's `civil_from_days`, for days since 1970.
    let z = now / 86_400 + 719_468;
    let (era, doe) = (z / 146_097, z % 146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + u64::from(month <= 2), month, day)
}

fn date(now: u64) -> String {
    let (year, month, day) = civil(now);
    format!("{year:04}-{month:02}-{day:02}")
}

/// A Unix time as GitHub writes one.
fn timestamp(now: u64) -> String {
    let (hour, minute, second) = (now / 3600 % 24, now / 60 % 60, now % 60);
    format!("{}T{hour:02}:{minute:02}:{second:02}Z", date(now))
}

/// Appends `row` to the CSV at `path`, keeping every earlier row; writes the
/// header first into a new file.
fn append(path: &Path, row: &Row) -> Result<(), String> {
    let at = |e| format!("{}: {e}", path.display());
    let mut text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(at(e)),
    };
    let header = Row::header();
    match text.lines().next() {
        None => text = format!("{header}\n"),
        // A row under another header would be read as other numbers.
        Some(first) if first != header => {
            return Err(format!(
                "{}: its header isn't this collector's columns; move its rows to the new ones first",
                path.display()
            ));
        }
        Some(_) if !text.ends_with('\n') => text.push('\n'),
        Some(_) => {}
    }
    text.push_str(&row.line());
    text.push('\n');
    fs::write(path, text).map_err(at)
}

/// The run's summary, as Markdown.
fn summary(row: &Row) -> String {
    let mut out = String::from("## Traction\n\n| Number | Now |\n| --- | --- |\n");
    for column in columns() {
        // The long lists are in the CSV.
        if matches!(
            column,
            "views_by_day" | "clones_by_day" | "release_files" | "crates"
        ) {
            continue;
        }
        let value = row.fields.get(column).map_or("(empty)", String::as_str);
        let _ = writeln!(out, "| {column} | {value} |");
    }
    for warning in row.warnings.iter().chain(&row.errors) {
        let _ = write!(out, "\n**Warning:** {warning}\n");
    }
    out
}

/// The command's arguments.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Options {
    /// The CSV to append to.
    csv: PathBuf,
    /// Where to write this run's row alone, with the header.
    row: Option<PathBuf>,
}

impl Options {
    pub(crate) fn parse(args: &[String]) -> Option<Self> {
        match args {
            [a, csv] if a == "--csv" => Some(Self {
                csv: csv.into(),
                row: None,
            }),
            [a, csv, b, row] if a == "--csv" && b == "--row" => Some(Self {
                csv: csv.into(),
                row: Some(row.into()),
            }),
            _ => None,
        }
    }
}

/// The published crates, by name.
fn published(root: &Path) -> Result<Vec<String>, String> {
    Ok(publish::read(root)?
        .members
        .into_keys()
        .filter(|name| is_shipped(name))
        .collect())
}

/// What a run is told by its environment.
#[derive(Debug, Default)]
struct Env {
    /// [`TOKEN`]'s value, when there is one.
    token: Option<String>,
    /// Whether GitHub Actions runs this.
    on_github: bool,
    /// Where Actions takes the run's summary.
    step_summary: Option<PathBuf>,
}

impl Env {
    /// Reads the environment through `var`; an empty value is no value.
    fn read(var: impl Fn(&str) -> Option<String>) -> Self {
        let set = |name: &str| var(name).filter(|v| !v.is_empty());
        Self {
            token: set(TOKEN),
            on_github: set("GITHUB_ACTIONS").is_some_and(|v| v == "true"),
            step_summary: set("GITHUB_STEP_SUMMARY").map(PathBuf::from),
        }
    }
}

/// Collects a row from `source`, keeps it and says how it went on `out`.
/// Returns whether nothing failed.
fn record(
    options: &Options,
    env: &Env,
    source: &dyn Source,
    crates: &[String],
    now: u64,
    out: &mut dyn std::io::Write,
) -> bool {
    // A workflow's own token can't read traffic; a person's `gh` may.
    let access = Access {
        owner: env.token.is_some() || !env.on_github,
    };
    let mut row = collect(source, access, crates, now);
    let written = append(&options.csv, &row).and_then(|()| match &options.row {
        Some(path) => fs::write(path, format!("{}\n{}\n", Row::header(), row.line()))
            .map_err(|e| format!("{}: {e}", path.display())),
        None => Ok(()),
    });
    row.errors.extend(written.err());

    let summary = summary(&row);
    // A summary that can't be shown leaves the row written.
    let _ = writeln!(out, "{summary}");
    if let Some(path) = &env.step_summary {
        let appended = fs::OpenOptions::new()
            .append(true)
            .create(true)
            .open(path)
            .and_then(|mut file| writeln!(file, "{summary}"));
        if let Err(e) = appended {
            row.warnings.push(format!("{}: {e}", path.display()));
        }
    }
    for (level, said) in [("warning", &row.warnings), ("error", &row.errors)] {
        for one in said {
            eprintln!("{level}: {one}");
            if env.on_github {
                let line = one.replace('%', "%25").replace('\r', "%0D");
                let _ = writeln!(out, "::{level}::{}", line.replace('\n', "%0A"));
            }
        }
    }
    row.errors.is_empty()
}

/// Runs the command in the repository at `root`.
pub(crate) fn run(root: &Path, options: &Options) -> ExitCode {
    let env = Env::read(|name| std::env::var(name).ok());
    let crates = match published(root) {
        Ok(crates) => crates,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::FAILURE;
        }
    };
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or(Duration::ZERO)
        .as_secs();
    let live = Live {
        token: env.token.clone(),
        gh: "gh",
        curl: "curl",
    };
    let mut stdout = std::io::stdout().lock();
    if record(options, &env, &live, &crates, now, &mut stdout) {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
