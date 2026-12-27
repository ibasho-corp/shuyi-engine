//! A bug that a release's public text names holds the next release (ticket
//! 4730).
//!
//! An introduction (`site/content/news/intro/vX.Y.Z.md`) lists the ticket of
//! each bug it speaks of, fixed or not, in its front matter (`[extra] bugs`).
//! A shipped page names an open one with a line a reader doesn't see:
//! `<!-- known-bug: NNNN -->` in Markdown, `// known-bug: NNNN` in Rust.
//!
//! [`holding`] is the one place that says which of them hold a version: the
//! ticket lint asks it for each open `Release X.Y.Z` ticket ([`lint`]), and
//! `check-publish --bump` for the workspace's version
//! (`changelog::bump::check`). The one exception is Nick's: a rule of
//! `docs/decisions.md` with `**Ships without:** NNNN in X.Y.Z.`

use std::collections::HashSet;
use std::fs;
use std::io;
use std::path::Path;

use crate::decisions;
use crate::tickets::read_ticket_files;

#[cfg(test)]
mod tests;

/// The folder of the releases' introductions.
const INTROS: &str = "site/content/news/intro";
/// What a shipped page says of a bug that a later release is to fix.
const PHRASES: [&str; 2] = ["release that fixes", "release fixes"];
/// The word a hidden line names its bug's ticket with.
const MARK: &str = "known-bug:";

/// `X.Y.Z` as three numbers.
pub(crate) type Version = [u64; 3];

/// A bug that a public text names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Named {
    /// Its ticket's id.
    pub ticket: String,
    /// The file that names it, from the repository's root.
    pub file: String,
    /// The introduction's version; `None` for a shipped page.
    pub version: Option<Version>,
}

/// An open release ticket, as the ticket lint read it.
pub(crate) struct Plan<'a> {
    /// Its file, from the repository's root.
    pub path: &'a str,
    pub title: &'a str,
    pub blocked_by: &'a [String],
}

/// `X.Y.Z`, if `text` is exactly that.
pub(crate) fn version(text: &str) -> Option<Version> {
    let parts: Vec<&str> = text.split('.').collect();
    let [major, minor, patch] = parts.as_slice() else {
        return None;
    };
    let number = |part: &str| {
        part.bytes()
            .all(|b| b.is_ascii_digit())
            .then(|| part.parse().ok())
            .flatten()
    };
    Some([number(major)?, number(minor)?, number(patch)?])
}

/// The version of a release ticket, from a title that starts `Release X.Y.Z`.
fn release_of(title: &str) -> Option<Version> {
    let rest = title.strip_prefix("Release ")?;
    let end = rest.find(|c: char| !c.is_ascii_digit() && c != '.');
    version(rest[..end.unwrap_or(rest.len())].trim_end_matches('.'))
}

fn shown([major, minor, patch]: Version) -> String {
    format!("{major}.{minor}.{patch}")
}

/// The ids of the tickets in `tickets/<folder>/`.
fn ids(root: &Path, folder: &str) -> Result<HashSet<String>, String> {
    match read_ticket_files(&root.join("tickets").join(folder)) {
        Ok(files) => Ok(files
            .iter()
            .filter_map(|(name, _)| name.get(..4).map(str::to_string))
            .collect()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(HashSet::new()),
        Err(e) => Err(format!("tickets/{folder}: {e}")),
    }
}

/// The names in the folder `dir`, in order; none if there is no such folder.
fn entries(root: &Path, dir: &str) -> Result<Vec<String>, String> {
    let failed = |e: io::Error| format!("{dir}: {e}");
    let read = match fs::read_dir(root.join(dir)) {
        Ok(read) => read,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(failed(e)),
    };
    let mut names = Vec::new();
    for entry in read {
        if let Ok(name) = entry.map_err(failed)?.file_name().into_string() {
            names.push(name);
        }
    }
    names.sort();
    Ok(names)
}

/// Each Markdown file under `dir`, at any depth.
fn markdown_under(root: &Path, dir: &str, out: &mut Vec<String>) -> Result<(), String> {
    for name in entries(root, dir)? {
        let path = format!("{dir}/{name}");
        if root.join(&path).is_dir() {
            markdown_under(root, &path, out)?;
        } else if Path::new(&name).extension().is_some_and(|e| e == "md") {
            out.push(path);
        }
    }
    Ok(())
}

/// The shipped pages: the root `README.md`, each crate's `README.md` and
/// `src/lib.rs`, and each Markdown file of the skills.
fn pages(root: &Path) -> Result<Vec<String>, String> {
    let mut pages = vec!["README.md".to_string()];
    for name in entries(root, "crates")? {
        pages.push(format!("crates/{name}/README.md"));
        pages.push(format!("crates/{name}/src/lib.rs"));
    }
    markdown_under(root, "skills", &mut pages)?;
    pages.retain(|page| root.join(page).is_file());
    Ok(pages)
}

fn read(root: &Path, file: &str) -> Result<String, String> {
    let text = fs::read_to_string(root.join(file)).map_err(|e| format!("{file}: {e}"))?;
    Ok(text.trim_start_matches('\u{feff}').replace("\r\n", "\n"))
}

/// The words of `text`, in lower case.
fn words(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_lowercase)
        .collect()
}

/// Whether `text` speaks of a bug: "bug" or "bugs", but for a "bug fix", or
/// a "known issue".
fn speaks_of_a_bug(text: &str) -> bool {
    let words = words(text);
    words.iter().enumerate().any(|(at, word)| {
        let next = words.get(at + 1).map_or("", String::as_str);
        match word.as_str() {
            "bug" | "bugs" => !matches!(next, "fix" | "fixes"),
            "known" => matches!(next, "issue" | "issues"),
            _ => false,
        }
    })
}

/// The `bugs` of an introduction's front matter, and the text under it.
fn declared(text: &str) -> Result<(Vec<String>, &str), String> {
    const HOW: &str = "list the ticket of each bug the text speaks of, fixed or not, in its front \
                       matter (`[extra]`, then `bugs = [\"NNNN\"]`, or `bugs = []` when there is \
                       none)";
    let (front, body) = text
        .strip_prefix("+++\n")
        .and_then(|rest| rest.split_once("\n+++"))
        .ok_or_else(|| format!("no front matter: {HOW}"))?;
    let table: toml::Table = toml::from_str(front).map_err(|e| format!("front matter: {e}"))?;
    let bugs = table
        .get("extra")
        .and_then(|extra| extra.get("bugs")?.as_array())
        .ok_or_else(|| format!("no `bugs` key: {HOW}"))?
        .iter()
        .map(|bug| bug.as_str().map(str::to_string))
        .collect::<Option<Vec<_>>>()
        .ok_or_else(|| format!("`bugs` holds something other than ticket ids: {HOW}"))?;
    Ok((bugs, body))
}

/// A page's words as one line: its comment or quote marks off each line, so a
/// phrase that wraps is still found.
fn flowed(text: &str, rust: bool) -> String {
    let lines = text.lines().map(|line| {
        let line = line.trim_start();
        if rust {
            line.trim_start_matches(['/', '!'])
        } else {
            line.trim_start_matches('>')
        }
    });
    let words: Vec<&str> = lines.flat_map(str::split_whitespace).collect();
    words.join(" ").to_lowercase()
}

/// The ticket of a line that is a hidden mark.
fn mark(line: &str, rust: bool) -> Option<&str> {
    let line = line.trim();
    let inner = if rust {
        line.strip_prefix("// ")?
    } else {
        line.strip_prefix("<!--")?.strip_suffix("-->")?.trim()
    };
    let id = inner.strip_prefix(MARK)?.trim();
    (id.len() == 4 && id.bytes().all(|b| b.is_ascii_digit())).then_some(id)
}

/// Every bug the introductions and the shipped pages name, or what is wrong
/// with how they name them.
pub(crate) fn named(root: &Path) -> Result<Vec<Named>, Vec<String>> {
    let one = |e| vec![e];
    let open = ids(root, "open").map_err(one)?;
    let done = ids(root, "done").map_err(one)?;
    let mut named = Vec::new();
    let mut errors = Vec::new();

    for name in entries(root, INTROS).map_err(one)? {
        let Some(of) = name
            .strip_prefix('v')
            .and_then(|n| version(n.strip_suffix(".md")?))
        else {
            continue;
        };
        let file = format!("{INTROS}/{name}");
        let text = read(root, &file).map_err(one)?;
        let (bugs, body) = match declared(&text) {
            Ok(found) => found,
            Err(e) => {
                errors.push(format!("{file}: {e}"));
                continue;
            }
        };
        if bugs.is_empty() && speaks_of_a_bug(body) {
            errors.push(format!(
                "{file}: it speaks of a bug and its `bugs` list is empty: list the bug's ticket, \
                 writing it first if there is none"
            ));
        }
        for ticket in bugs {
            if !open.contains(&ticket) && !done.contains(&ticket) {
                errors.push(format!(
                    "{file}: `bugs` names {ticket}, which is in neither tickets/open/ nor \
                     tickets/done/"
                ));
            }
            named.push(Named {
                ticket,
                file: file.clone(),
                version: Some(of),
            });
        }
    }

    for file in pages(root).map_err(one)? {
        let text = read(root, &file).map_err(one)?;
        let rust = Path::new(&file).extension().is_some_and(|e| e == "rs");
        let form = if rust {
            "// known-bug: NNNN"
        } else {
            "<!-- known-bug: NNNN -->"
        };
        let mut marked = false;
        for (at, line) in text.lines().enumerate() {
            if !line.contains(MARK) {
                continue;
            }
            marked = true;
            let place = format!("{file}:{}", at + 1);
            let Some(ticket) = mark(line, rust) else {
                errors.push(format!(
                    "{place}: a `{MARK}` line is `{form}` on a line of its own, so that no reader \
                     sees it"
                ));
                continue;
            };
            if done.contains(ticket) {
                errors.push(format!(
                    "{place}: {ticket} is done, so the warning is out of date: take it out, with \
                     its `{MARK}` line"
                ));
            } else if !open.contains(ticket) {
                errors.push(format!(
                    "{place}: `{MARK}` names {ticket}, which is in neither tickets/open/ nor \
                     tickets/done/"
                ));
            } else {
                named.push(Named {
                    ticket: ticket.to_string(),
                    file: file.clone(),
                    version: None,
                });
            }
        }
        let flowed = flowed(&text, rust);
        if !marked && PHRASES.iter().any(|phrase| flowed.contains(phrase)) {
            errors.push(format!(
                "{file}: it warns of a bug (\"release that fixes\" or \"release fixes\") and names \
                 no ticket: add a line `{form}` with the open bug's ticket"
            ));
        }
    }

    if errors.is_empty() {
        Ok(named)
    } else {
        Err(errors)
    }
}

/// The bugs of `named` that hold `release`: each open one that an earlier
/// introduction or a shipped page names, and no exception covers. One entry a
/// ticket.
pub(crate) fn holding<'a>(
    named: &'a [Named],
    open: &HashSet<String>,
    release: Version,
    exceptions: &[(String, Version)],
) -> Vec<&'a Named> {
    let mut seen = HashSet::new();
    named
        .iter()
        .filter(|bug| bug.version.is_none_or(|of| of < release))
        .filter(|bug| open.contains(&bug.ticket))
        .filter(|bug| {
            !exceptions
                .iter()
                .any(|(ticket, of)| *ticket == bug.ticket && *of == release)
        })
        .filter(|bug| seen.insert(bug.ticket.as_str()))
        .collect()
}

/// Nick's `Ships without:` of each rule that no later one revised.
fn exceptions(root: &Path) -> Result<Vec<(String, Version)>, String> {
    let text = match fs::read_to_string(root.join(decisions::DECISIONS)) {
        Ok(text) => text,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(format!("{}: {e}", decisions::DECISIONS)),
    };
    Ok(decisions::parse(&text)
        .rules
        .into_iter()
        .filter(|rule| rule.revised_by.is_empty())
        .flat_map(|rule| rule.ships_without)
        .filter_map(|(ticket, of)| Some((ticket, version(&of)?)))
        .collect())
}

/// The way past a held release that is Nick's to give.
fn ask_nick(ticket: &str, release: &str) -> String {
    format!(
        "ask Nick (the `ask-nick` skill), whose rule in docs/decisions.md then ends \
         `**Ships without:** {ticket} in {release}.`"
    )
}

/// What the ticket lint fails: how the texts name their bugs, then each open
/// release ticket whose `blocked_by` lacks a bug that holds it.
pub(crate) fn lint(root: &Path, plans: &[Plan]) -> Vec<String> {
    let named = match named(root) {
        Ok(named) => named,
        Err(errors) => return errors,
    };
    let plans: Vec<(&Plan, Version)> = plans
        .iter()
        .filter_map(|plan| Some((plan, release_of(plan.title)?)))
        .collect();
    if plans.is_empty() {
        return Vec::new();
    }
    let read = ids(root, "open").and_then(|open| Ok((open, exceptions(root)?)));
    let (open, exceptions) = match read {
        Ok(read) => read,
        Err(e) => return vec![e],
    };
    let mut errors = Vec::new();
    for (plan, release) in plans {
        for bug in holding(&named, &open, release, &exceptions) {
            if plan.blocked_by.contains(&bug.ticket) {
                continue;
            }
            let Named { ticket, file, .. } = bug;
            let release = shown(release);
            errors.push(format!(
                "{}: {file} names bug {ticket}, which is open, and `blocked_by` misses it: add \
                 {ticket} to `blocked_by`, or {}",
                plan.path,
                ask_nick(ticket, &release)
            ));
        }
    }
    errors
}

/// What `check-publish --bump` says of the workspace's version `release`: an
/// error for how the texts name their bugs, and for each bug that holds it
/// an error or, in a `rehearsal`, a warning.
pub(crate) fn check_tag(
    root: &Path,
    release: &str,
    rehearsal: bool,
    errors: &mut Vec<String>,
    warnings: &mut Vec<String>,
) -> Result<(), String> {
    let Some(of) = version(release) else {
        return Err(format!("the version `{release}` isn't `X.Y.Z`"));
    };
    let named = match named(root) {
        Ok(named) => named,
        Err(found) => {
            errors.extend(found);
            return Ok(());
        }
    };
    let (open, exceptions) = (ids(root, "open")?, exceptions(root)?);
    for Named { ticket, file, .. } in holding(&named, &open, of, &exceptions) {
        let found = format!("{file} names bug {ticket}, which is open");
        let ways = format!("fix it first, or {}", ask_nick(ticket, release));
        if rehearsal {
            warnings.push(format!(
                "a tag v{release} would be refused: {found}: {ways}"
            ));
        } else {
            errors.push(format!("v{release} can't be released: {found}: {ways}"));
        }
    }
    Ok(())
}
