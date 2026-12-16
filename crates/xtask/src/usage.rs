//! What `cargo xtask` says about its commands (ticket 3787): one entry per
//! command, the list `cargo xtask help` prints, and the one message an
//! argument it can't read gets: the command, what was wrong and the
//! argument, then that command's entry alone.

use std::sync::LazyLock;

/// Who runs a command: the list prints them apart.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Runs {
    /// A person or an agent, by hand.
    You,
    /// CI or a bot; the entry's first line says which.
    Ci,
}

/// One command's usage: its synopsis lines (`cargo xtask …`), then what it
/// does.
pub(crate) struct Entry {
    /// The words that name it: `gates`, `tickets ready`.
    pub(crate) command: &'static str,
    pub(crate) runs: Runs,
    /// Built only with the `engine` feature (`| engine`, ticket 3963): a
    /// light build (`cargo xtask-process`) refuses it.
    pub(crate) engine: bool,
    pub(crate) text: &'static str,
}

/// Every command, in the order `help` lists them within each part, read
/// from `usage.txt` (the texts live there, plain).
pub(crate) static ENTRIES: LazyLock<Vec<Entry>> = LazyLock::new(|| parse(TEXT));

/// The entries' file: `== <command> | you` or `| ci`, and `| engine` for a
/// command that needs the engine's crates, then its text; `== end`.
const TEXT: &str = include_str!("usage.txt");

/// `text`'s entries, in order; a malformed header is a bug the tests catch.
fn parse(text: &'static str) -> Vec<Entry> {
    let mut entries = Vec::new();
    for block in text.split("\n== ").skip(1) {
        let (header, body) = block.split_once('\n').unwrap_or((block, ""));
        let mut parts = header.split(" | ").map(str::trim);
        let (Some(command), Some(runs)) = (parts.next(), parts.next()) else {
            continue;
        };
        let runs = if runs == "ci" { Runs::Ci } else { Runs::You };
        let engine = parts.next() == Some("engine");
        entries.push(Entry {
            command,
            runs,
            engine,
            text: body.trim_end(),
        });
    }
    entries
}

/// Where a refusal and an unknown command send the reader.
const SEE_HELP: &str = "`cargo xtask help` lists every command";

/// What `cargo xtask` does with its arguments before any command runs.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Stop {
    /// Print this on stdout and succeed: `help`, `--help`.
    Help(String),
    /// Print this on stderr and fail: no command, or one it can't read.
    Refused(String),
}

/// What the first words of the arguments name.
enum Found {
    /// One entry, after this many words.
    One(&'static Entry, usize),
    /// A family's entries (`tickets`), with none of its words after it.
    Family(Vec<&'static Entry>),
    Unknown,
}

fn find(args: &[String]) -> Found {
    let Some(first) = args.first() else {
        return Found::Unknown;
    };
    let named = |words: &str| ENTRIES.iter().find(|e| e.command == words);
    if let Some(second) = args.get(1)
        && let Some(entry) = named(&format!("{first} {second}"))
    {
        return Found::One(entry, 2);
    }
    // `adr-index` is `adrs`.
    let first = if first == "adr-index" { "adrs" } else { first };
    if let Some(entry) = named(first) {
        return Found::One(entry, 1);
    }
    let family: Vec<&Entry> = ENTRIES
        .iter()
        .filter(|e| e.command.split(' ').next() == Some(first))
        .collect();
    if family.is_empty() {
        Found::Unknown
    } else {
        Found::Family(family)
    }
}

/// An entry's synopsis lines: those starting `cargo xtask`, and the
/// bracketed lines that carry one on.
fn synopsis(entry: &Entry) -> Vec<&'static str> {
    let mut lines = Vec::new();
    let mut in_synopsis = false;
    for line in entry.text.lines() {
        let trimmed = line.trim_start();
        in_synopsis = line.starts_with("cargo xtask ")
            || (in_synopsis && (trimmed.starts_with('[') || trimmed.starts_with('(')));
        if in_synopsis {
            lines.push(line);
        }
    }
    lines
}

/// The flags an entry's synopsis names, each with whether a value follows
/// it (`--base <rev>`, `--runs N`).
fn flags(entry: &Entry) -> Vec<(&'static str, bool)> {
    let mut found: Vec<(&str, bool)> = Vec::new();
    for line in synopsis(entry) {
        let tokens: Vec<&str> = line.split_whitespace().collect();
        for (i, token) in tokens.iter().enumerate() {
            let bare = token.trim_start_matches(['[', '(', '|']);
            if !bare.starts_with('-') || bare.len() < 2 {
                continue;
            }
            let name = bare.trim_end_matches([']', ')', '|']);
            let closed = name.len() != bare.len();
            let next = tokens.get(i + 1).map_or("", |t| {
                t.trim_start_matches(['[', '('])
                    .trim_end_matches([']', ')', '|'])
            });
            // A value: `<rev>`, `N`, or a literal word (`--format
            // keep-a-changelog`); not `|`, another flag or the end.
            let value = !closed && !next.is_empty() && next != "|" && !next.starts_with('-');
            match found.iter_mut().find(|(n, _)| *n == name) {
                Some((_, takes)) => *takes |= value,
                None => found.push((name, value)),
            }
        }
    }
    found
}

/// Whether an entry's synopsis takes anything after its command's words.
fn takes_arguments(entry: &Entry) -> bool {
    let words = entry.command.split(' ').count();
    synopsis(entry)
        .iter()
        .any(|line| line.split_whitespace().count() > 2 + words)
}

/// Whether `arg` is read as a flag: `--name`, or a single dash's word for
/// a command whose synopsis names a single-dash flag (`update-locks -p`).
/// Anywhere else a word starting with one dash (`-g`, `-task.ron`) is a
/// value, as the commands' own parsers read it.
fn looks_like_a_flag(arg: &str, flags: &[(&str, bool)]) -> bool {
    match arg.strip_prefix("--") {
        Some(name) => !name.is_empty(),
        None => {
            arg.len() > 1
                && arg.starts_with('-')
                && flags.iter().any(|(name, _)| !name.starts_with("--"))
        }
    }
}

/// The first argument of `rest` the entry's synopsis can't read, and what
/// is wrong with it: a flag it doesn't name, a flag with no value, or any
/// argument to a command that takes none.
fn unreadable(entry: &Entry, rest: &[String]) -> Option<(&'static str, String)> {
    if !takes_arguments(entry) {
        return rest.first().map(|a| ("takes no arguments", a.clone()));
    }
    let flags = flags(entry);
    let mut args = rest.iter();
    while let Some(arg) = args.next() {
        if !looks_like_a_flag(arg, &flags) {
            continue;
        }
        match flags.iter().find(|(name, _)| name == arg) {
            None => return Some(("unknown flag", arg.clone())),
            Some((_, true)) if args.next().is_none() => {
                return Some(("this flag needs a value", arg.clone()));
            }
            Some(_) => {}
        }
    }
    None
}

/// Whether `rest` asks for help: `--help` where a flag stands, never as the
/// value of a flag that takes one (`--pr-title --help` is a title).
fn asks_help(entry: &Entry, rest: &[String]) -> bool {
    let flags = flags(entry);
    let mut args = rest.iter();
    while let Some(arg) = args.next() {
        if arg == "--help" {
            return true;
        }
        if flags.iter().any(|(name, value)| *value && name == arg) {
            args.next();
        }
    }
    false
}

/// The family's synopses, for a word it doesn't know.
fn family_text(family: &[&Entry]) -> String {
    let first = family[0].command.split(' ').next().unwrap_or_default();
    let mut text: Vec<&str> = family.iter().flat_map(|e| synopsis(e)).collect();
    let more = format!("`cargo xtask {first} <subcommand> --help` says what one does");
    text.push("");
    text.push(&more);
    text.join("\n")
}

/// What `help` says of the commands marked `| engine`, after their first
/// synopsis line.
const ENGINE_MARK: &str = "  (engine)";

/// Every command's synopsis, in two parts: those you run, and those CI and
/// the bots run; a command that needs the engine is marked.
pub(crate) fn list() -> String {
    let mut out = String::from(
        "usage: cargo xtask <command> [<argument>...]\n\
         `cargo xtask <command> --help` says what a command does.\n\
         (engine): needs the engine's crates; `cargo xtask-process`, the light\n\
         build, refuses it.\n",
    );
    for (runs, heading) in [
        (Runs::You, "You run these:"),
        (Runs::Ci, "CI and the bots run these:"),
    ] {
        out.push('\n');
        out.push_str(heading);
        out.push('\n');
        for entry in ENTRIES.iter().filter(|e| e.runs == runs) {
            for (i, line) in synopsis(entry).into_iter().enumerate() {
                out.push_str("  ");
                out.push_str(line.trim_start());
                if i == 0 && entry.engine {
                    out.push_str(ENGINE_MARK);
                }
                out.push('\n');
            }
        }
    }
    out
}

/// What one command, or a family, says with `--help`.
fn help_of(args: &[String]) -> Stop {
    match find(args) {
        Found::One(entry, _) => Stop::Help(entry.text.to_owned()),
        Found::Family(family) => Stop::Help(family_text(&family)),
        Found::Unknown => unknown(args),
    }
}

fn unknown(args: &[String]) -> Stop {
    let command = args.first().map_or("", String::as_str);
    Stop::Refused(format!("xtask: unknown command ({command})\n\n{SEE_HELP}"))
}

/// Reads `args` (after `cargo xtask`) before any command runs: `None` when
/// the command may run, else what to print instead.
pub(crate) fn check(args: &[String]) -> Option<Stop> {
    match args.first().map(String::as_str) {
        None => return Some(Stop::Refused(list())),
        Some("help" | "--help") if args.len() == 1 => return Some(Stop::Help(list())),
        Some("help") => return Some(help_of(&args[1..])),
        _ => {}
    }
    match find(args) {
        Found::Unknown => Some(unknown(args)),
        Found::Family(family) if args.get(1).is_some_and(|a| a == "--help") => {
            Some(Stop::Help(family_text(&family)))
        }
        Found::Family(family) => {
            let (what, argument) = match args.get(1) {
                Some(word) => ("unknown subcommand", word.as_str()),
                None => ("needs a subcommand", "none given"),
            };
            Some(Stop::Refused(format!(
                "{}: {what} ({argument})\n\n{}\n\n{SEE_HELP}",
                args[0],
                family_text(&family)
            )))
        }
        Found::One(entry, words) if asks_help(entry, &args[words..]) => {
            Some(Stop::Help(entry.text.to_owned()))
        }
        Found::One(entry, words) => unreadable(entry, &args[words..])
            .map(|(what, argument)| Stop::Refused(refusal_of(entry, what, &argument))),
    }
}

/// The command's words when `args` (after `cargo xtask`) name one marked
/// `| engine`, which a light build refuses (ticket 3963).
pub(crate) fn needs_engine(args: &[String]) -> Option<&'static str> {
    match find(args) {
        Found::One(entry, _) if entry.engine => Some(entry.command),
        _ => None,
    }
}

fn refusal_of(entry: &Entry, what: &str, argument: &str) -> String {
    format!(
        "{}: {what} ({argument})\n\n{}\n\n{SEE_HELP}",
        entry.command, entry.text
    )
}

/// The one message for arguments a command couldn't read (`args` after
/// `cargo xtask`): the command, `what` was wrong, the arguments it read,
/// then that command's entry alone.
pub(crate) fn refusal(args: &[String], what: &str) -> String {
    match find(args) {
        Found::One(entry, words) => {
            let rest = &args[words..];
            let shown = if rest.is_empty() {
                "none given".to_owned()
            } else {
                rest.join(" ")
            };
            refusal_of(entry, what, &shown)
        }
        Found::Family(_) | Found::Unknown => match check(args) {
            Some(Stop::Refused(text)) => text,
            _ => format!("xtask: {what} ({})\n\n{SEE_HELP}", args.join(" ")),
        },
    }
}

#[cfg(test)]
mod tests;
