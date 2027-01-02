//! What `changes` found, as text: the news a game must act on first and
//! the API's lines last, so that a text cut to a limit loses the least.
//!
//! The text is made of [`Unit`]s in the order of [`Kind`]: a line, a
//! migration or an API line, each whole. A limit keeps the first units that
//! fit and says how many of each kind it left out.

use std::collections::{BTreeMap, HashSet};
use std::fmt::Write as _;

use super::{ChangesOutput, CrateApi, Entry, Line, Migration, holds_anything, short};

/// The least `--max-bytes` takes: room for the first lines, the count of
/// what was left out and the answer's limits.
pub const MIN_TEXT_BYTES: usize = 2_000;

/// What a part of the text is, in the text's order: what a limit drops
/// last comes first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Kind {
    Breaking,
    /// A default feature the game misses: like a break, a line of the
    /// game's own to change, and a short one.
    Default,
    /// A migration with a call site in the game.
    Found,
    Behavior,
    /// A migration with no call site, or one not searched for.
    NotFound,
    Api,
}

impl Kind {
    /// Every kind, in order.
    const ALL: [Kind; 6] = [
        Kind::Breaking,
        Kind::Default,
        Kind::Found,
        Kind::Behavior,
        Kind::NotFound,
        Kind::Api,
    ];

    /// The heading its units stand under.
    fn heading(self) -> &'static str {
        match self {
            Kind::Breaking => "Breaking",
            Kind::Default => "Default features this game doesn't name",
            Kind::Found => "Migrations with call sites in this game",
            Kind::Behavior => "Behaviour",
            Kind::NotFound => "Migrations with no call site found",
            Kind::Api => "API",
        }
    }

    /// `count` of it, for the line that says what was left out.
    fn counted(self, count: usize) -> String {
        let (one, many) = match self {
            Kind::Breaking => ("breaking line", "breaking lines"),
            Kind::Default => ("default feature", "default features"),
            Kind::Found => ("migration with call sites", "migrations with call sites"),
            Kind::Behavior => ("behaviour line", "behaviour lines"),
            Kind::NotFound => ("other migration", "other migrations"),
            Kind::Api => ("API line", "API lines"),
        };
        format!("{count} {}", if count == 1 { one } else { many })
    }
}

/// The least a limit keeps or leaves out.
struct Unit {
    kind: Kind,
    /// How many of its kind it holds.
    count: usize,
    /// Its text, with the headings that start at it.
    text: String,
    /// What ends the text when it is the last one kept: a fence's end.
    close: &'static str,
}

/// The units of a text, as they are written.
#[derive(Default)]
struct Units {
    units: Vec<Unit>,
    /// The line of the pull request the last line stands under.
    under: Option<String>,
}

impl Units {
    /// Adds `text` as `count` of `kind`, under the kind's heading if it is
    /// the first.
    fn push(&mut self, kind: Kind, count: usize, text: &str, close: &'static str) {
        let mut whole = String::new();
        if self.units.last().is_none_or(|last| last.kind != kind) {
            self.under = None;
            let _ = write!(whole, "\n## {}\n", kind.heading());
            if kind == Kind::Default {
                whole.push('\n');
            }
        }
        whole.push_str(text);
        self.units.push(Unit {
            kind,
            count,
            text: whole,
            close,
        });
    }

    /// Adds each of `lines`, of `entry`, under the line of its pull request.
    fn lines(&mut self, kind: Kind, entry: &Entry, lines: &[Line]) {
        for line in lines {
            let under = format!("{}{}", pull(entry, &line.ticket), partly(entry));
            let crates = if line.crates.is_empty() {
                String::new()
            } else {
                format!("{}: ", line.crates.join(", "))
            };
            let item = format!("- {crates}{}\n", line.text);
            let first = self.units.last().is_none_or(|last| last.kind != kind)
                || self.under.as_ref() != Some(&under);
            if first {
                self.push(kind, 1, &format!("\n{under}:\n\n{item}"), "");
                self.under = Some(under);
            } else {
                self.push(kind, 1, &item, "");
            }
        }
    }

    /// Adds `lines` in one fence of `lang` under `lead`, a unit each.
    fn fence(&mut self, lead: &mut String, lang: &str, lines: &[String]) {
        for (at, line) in lines.iter().enumerate() {
            let mut text = String::new();
            if at == 0 {
                text = std::mem::take(lead);
                let _ = writeln!(text, "```{lang}");
            }
            text.push_str(line);
            text.push('\n');
            let close = if at + 1 == lines.len() {
                text.push_str("```\n");
                ""
            } else {
                "```\n"
            };
            self.push(Kind::Api, 1, &text, close);
        }
    }
}

/// Said after an entry's pull request or range when the pin or `--to` is
/// inside the entry.
fn partly(entry: &Entry) -> &'static str {
    if entry.partial { " (partial)" } else { "" }
}

/// `entry`'s range of commits, in backticks.
fn range(entry: &Entry) -> String {
    let from = entry.from.as_deref().map_or("", short);
    format!("`{from}..{}`", short(&entry.to))
}

/// A pull request's number. In backticks: bare, GitHub would link it to
/// the game's own issue of that number.
fn number(pr: u32) -> String {
    format!("`#{pr}`")
}

/// The subject of the commit that brought `ticket` in `entry`, without its
/// pull request's number, and that number (the `(#10)` on its end).
fn brought<'a>(entry: &'a Entry, ticket: &str) -> Option<(&'a str, Option<u32>)> {
    let start = format!("[{ticket}]");
    let subject = entry.subjects.iter().find(|s| s.starts_with(&start))?;
    let split = subject.trim_end().strip_suffix(')').and_then(|s| {
        let (subject, pr) = s.rsplit_once(" (#")?;
        Some((subject, Some(pr.parse().ok()?)))
    });
    Some(split.unwrap_or((subject, None)))
}

/// The line the lines of `ticket` in `entry` stand under: its pull request's
/// number and subject, or what the feed says of them.
fn pull(entry: &Entry, ticket: &str) -> String {
    match brought(entry, ticket) {
        Some((subject, Some(pr))) => format!("{} {subject}", number(pr)),
        Some((subject, None)) => subject.to_owned(),
        None => format!("Ticket {ticket}"),
    }
}

/// Adds a fenced block of `text`, with `lang`.
fn fenced(out: &mut String, lang: &str, text: &str) {
    // Writing to a `String` can't fail.
    let _ = writeln!(out, "```{lang}\n{}\n```", text.trim_end());
}

/// A migration, for people.
fn migration_text(entry: &Entry, migration: &Migration) -> String {
    let pr = brought(entry, &migration.ticket)
        .and_then(|(_, pr)| pr)
        .map_or_else(String::new, |pr| format!("{}, ", number(pr)));
    let mut out = format!(
        "\n### Migration ({pr}{}){}: {}\n\nBefore:\n\n",
        migration.ticket,
        partly(entry),
        migration.what
    );
    fenced(&mut out, "rust", &migration.before);
    out.push_str("\nAfter:\n\n");
    fenced(&mut out, "rust", &migration.after);
    if migration.find.iter().all(String::is_empty) {
        out.push_str(
            "\nCall sites: not searched (this migration has no find strings): look for its \
             \"before\" by hand.\n",
        );
    } else if migration.found.is_empty() {
        out.push_str("\nCall sites: none in this game's code, data, scripts and workflows.\n");
    } else {
        out.push_str("\nCall sites:\n\n");
        let sites: Vec<String> = migration
            .found
            .iter()
            .map(|s| format!("{}:{}:{}: {}", s.file, s.line, s.column, s.text))
            .collect();
        fenced(&mut out, "text", &sites.join("\n"));
    }
    out
}

/// The traits a type derives or has by itself, as a listing writes them.
const QUIET_TRAITS: [&str; 20] = [
    "core::clone::Clone",
    "core::cmp::Eq",
    "core::cmp::Ord",
    "core::cmp::PartialEq",
    "core::cmp::PartialOrd",
    "core::default::Default",
    "core::fmt::Debug",
    "core::hash::Hash",
    "core::marker::Copy",
    "core::marker::Freeze",
    "core::marker::Send",
    "core::marker::StructuralPartialEq",
    "core::marker::Sync",
    "core::marker::Unpin",
    "core::marker::UnsafeUnpin",
    "core::panic::unwind_safe::RefUnwindSafe",
    "core::panic::unwind_safe::UnwindSafe",
    "schemars::JsonSchema",
    "serde_core::de::Deserialize<'de>",
    "serde_core::ser::Serialize",
];

/// What a listing's line of a method of [`QUIET_TRAITS`] holds: the
/// listing gives each impl's methods a line of their own, after it. `__D`,
/// `__H` and `__S` are the names a derive writes.
const QUIET_METHODS: [&str; 13] = [
    "::clone(&self) -> ",
    "::cmp(&self, &",
    "::default() -> ",
    "::deserialize<__D",
    "::eq(&self, &",
    "::fmt(&self, &mut core::fmt::Formatter<",
    "::hash<__H",
    "::inline_schema() -> bool",
    "::json_schema(&mut schemars::",
    "::partial_cmp(&self, &",
    "::schema_id() -> ",
    "::schema_name() -> ",
    "::serialize<__S",
];

/// Whether the listing's `line` is a derived or automatic impl, or a method
/// of one.
pub(super) fn is_quiet(line: &str) -> bool {
    if line.starts_with("pub fn ") {
        return QUIET_METHODS.iter().any(|method| line.contains(method));
    }
    let Some(rest) = line
        .strip_prefix("unsafe impl")
        .or_else(|| line.strip_prefix("impl"))
    else {
        return false;
    };
    QUIET_TRAITS.iter().any(|name| {
        rest.match_indices(name).any(|(at, _)| {
            rest[..at].ends_with([' ', '!']) && rest[at + name.len()..].starts_with(" for ")
        })
    })
}

/// The lines of `lines` a reader is shown, and how many are left out:
/// those [`is_quiet`] and each repeat of a line.
fn loud(lines: &[String]) -> (Vec<String>, usize) {
    let mut seen = HashSet::new();
    let shown: Vec<String> = lines
        .iter()
        .filter(|line| !is_quiet(line) && seen.insert(line.as_str()))
        .cloned()
        .collect();
    let quiet = lines.len() - shown.len();
    (shown, quiet)
}

/// Adds what changed in the crate `krate`, its `lead` before its first line.
fn api_text(units: &mut Units, lead: &mut String, krate: &CrateApi) {
    let (removed, _) = loud(&krate.removed);
    let (added, _) = loud(&krate.added);
    if krate.changed.is_empty() && removed.is_empty() && added.is_empty() {
        return;
    }
    let _ = write!(lead, "\n#### {}\n\n", krate.krate);
    let changed: Vec<String> = krate
        .changed
        .iter()
        .map(|c| format!("- {}\n+ {}", c.old, c.new))
        .collect();
    units.fence(lead, "diff", &changed);
    for (name, lines) in [("Removed", &removed), ("Added", &added)] {
        if lines.is_empty() {
            continue;
        }
        if lead.is_empty() {
            lead.push('\n');
        }
        let _ = write!(lead, "{name}:\n\n");
        units.fence(lead, "text", lines);
    }
}

/// The line that counts each crate's lines not listed, and their sum.
fn quiet_line(entries: &[Entry]) -> Option<(usize, String)> {
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    for krate in entries.iter().flat_map(|e| &e.api) {
        let count = loud(&krate.removed).1 + loud(&krate.added).1;
        if count > 0 {
            *counts.entry(&krate.krate).or_default() += count;
        }
    }
    if counts.is_empty() {
        return None;
    }
    let each: Vec<String> = counts.iter().map(|(k, n)| format!("{k} {n}")).collect();
    Some((
        counts.values().sum(),
        format!(
            "\nNot listed, derived and automatic impls and repeated lines (`--json` has them): \
             {}.\n",
            each.join(", ")
        ),
    ))
}

/// The units of `entries`, in the text's order.
fn units(entries: &[Entry]) -> Vec<Unit> {
    let mut units = Units::default();
    for entry in entries {
        units.lines(Kind::Breaking, entry, &entry.breaking);
    }
    for site in entries.iter().flat_map(|e| &e.defaults) {
        let text = format!(
            "- `{}:{}`: `{}` has its default features off and doesn't name `{}`, which the \
             engine's default build now has: name it to keep that build, or leave it off\n",
            site.file, site.line, site.krate, site.feature
        );
        units.push(Kind::Default, 1, &text, "");
    }
    let migrations = |units: &mut Units, kind: Kind| {
        for entry in entries {
            for m in &entry.migrations {
                if m.found.is_empty() == (kind == Kind::NotFound) {
                    units.push(kind, 1, &migration_text(entry, m), "");
                }
            }
        }
    };
    migrations(&mut units, Kind::Found);
    for entry in entries {
        units.lines(Kind::Behavior, entry, &entry.behavior);
    }
    migrations(&mut units, Kind::NotFound);
    if let Some((count, line)) = quiet_line(entries) {
        units.push(Kind::Api, count, &line, "");
    }
    for entry in entries {
        let prs: Vec<String> = entry.prs.iter().map(|pr| number(*pr)).collect();
        let mut lead = format!(
            "\n### {} ({}){}",
            range(entry),
            entry.version,
            partly(entry)
        );
        if !prs.is_empty() {
            let _ = write!(lead, ": {}", prs.join(", "));
        }
        lead.push('\n');
        for krate in &entry.api {
            api_text(&mut units, &mut lead, krate);
        }
    }
    units.units
}

/// What `changes` found, for an agent or a person: Markdown, a first line
/// with the range, then every entry's `Breaking:` lines, the default
/// features the game misses, the migrations with a call site, the
/// `Behaviour:` lines, the other migrations, and under `## API` the rest.
pub fn text(output: &ChangesOutput) -> String {
    text_within(output, None)
}

/// [`text`] in at most `max` bytes ([`MIN_TEXT_BYTES`] or more): the first
/// lines and migrations that fit, each whole, then how many of each kind
/// were left out and the command that prints them.
pub fn text_within(output: &ChangesOutput, max: Option<usize>) -> String {
    let count = output.entries.len() + output.quiet as usize;
    let (from, to) = (short(&output.from), short(&output.to));
    let mut out = format!(
        "the engine: {from} to {to}, {count} {} ({} quiet)\n",
        if count == 1 { "entry" } else { "entries" },
        output.quiet
    );
    let partial: Vec<String> = output
        .entries
        .iter()
        .filter(|e| e.partial)
        .map(|e| format!("{} ({})", range(e), e.version))
        .collect();
    if !partial.is_empty() {
        let _ = writeln!(
            out,
            "\nPartial: the range starts or ends inside {}, so some of what is marked partial \
             may already be in your engine.",
            partial.join(" and ")
        );
    }
    let units = units(&output.entries);
    let current = if output.entries.iter().any(holds_anything) {
        ""
    } else {
        "\nNothing to change: the game's engine is current.\n"
    };
    let whole = out.len() + units.iter().map(|u| u.text.len()).sum::<usize>() + current.len();
    let Some(max) = max.filter(|&max| whole > max) else {
        out.extend(units.iter().map(|u| u.text.as_str()));
        out.push_str(current);
        return out;
    };
    // How many of each kind are left out after the units kept so far, and
    // the longest start that fits with its own ending.
    let mut left = [0; Kind::ALL.len()];
    for unit in &units {
        left[unit.kind as usize] += unit.count;
    }
    let ending = |left: &[usize; Kind::ALL.len()], close: &str| {
        let each: Vec<String> = Kind::ALL
            .iter()
            .filter(|&&kind| left[kind as usize] > 0)
            .map(|&kind| kind.counted(left[kind as usize]))
            .collect();
        format!(
            "{close}\nLeft out to fit the limit: {}. `cargo shuyi changes --from {from} --to \
             {to}` prints everything.\n",
            each.join(", ")
        )
    };
    let mut size = out.len();
    let (mut kept, mut end) = (0, ending(&left, ""));
    for (at, unit) in units.iter().enumerate() {
        size += unit.text.len();
        if size > max {
            break;
        }
        left[unit.kind as usize] -= unit.count;
        let ended = ending(&left, unit.close);
        if size + ended.len() <= max {
            (kept, end) = (at + 1, ended);
        }
    }
    out.extend(units[..kept].iter().map(|u| u.text.as_str()));
    out.push_str(&end);
    out
}
