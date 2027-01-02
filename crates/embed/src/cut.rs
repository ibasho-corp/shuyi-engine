//! A cut list: what a smaller edition of a game (a demo, a trial) leaves
//! out of the files it embeds, and what it trims in those it keeps.
//! [`Table::cut`](crate::Table::cut) applies one as it writes a table.
//!
//! ```text
//! # A farming game's demo: the first season.
//! maps/
//! + maps/farm.ron
//! keep data/crops.ron: turnip potato
//! keep data/people.ron villagers: mayor smith
//! swap data/calendar.ron: last_season: winter => last_season: spring
//! ```
//!
//! - `maps/` leaves out a folder and everything below it, `maps/town.ron` a
//!   file. `*`, `?` and `**` match as in [`matches()`](crate::matches()).
//! - `+ maps/farm.ron` keeps a file that a line leaves out.
//! - `keep data/crops.ron: turnip potato` keeps only these entries of the
//!   file's top-level map or list; with a name after the file, of that field
//!   of its top-level struct. An entry goes by its key, as the file writes
//!   it: a map's key, a list's string or name, or a struct's `id`. The keys made
//!   from it with a `.` stay too (`turnip` keeps `turnip.plural`). Several
//!   lines for one file and field add up.
//! - `swap file: A => B` puts `B` in place of `A`, which must be in the file
//!   once. The spaces around each are not part of them.
//! - A blank line, or one that starts with `#`, says nothing.
//!
//! Every `.ron` file loses its comments, which can tell what isn't out yet.
//! A file is cut in this order: comments, `keep`, a game's own [`Rule`]s,
//! `swap`. A line that matches nothing is an error ([`Plan::unused`]), so
//! the list can't go stale.
//!
//! A game's own [`Rule`] cuts what the lines can't say: [`keep_entries`] is
//! the cut a `keep` line makes, and [`Plan::keeps_entry`] asks what those
//! lines keep.
//!
//! A [`Plan`] reads no file: it takes the texts handed in, so a game's tests
//! check the cut its build makes.
//!
//! ```
//! use shuyi_embed::cut::Plan;
//!
//! let plan = Plan::parse("maps/\n+ maps/farm.ron\nkeep crops.ron: turnip").unwrap();
//! assert!(plan.left_out("maps/town.ron"));
//! assert!(!plan.left_out("maps/farm.ron"));
//! let crops = r#"{ "turnip": (days: 4), /* year two */ "melon": (days: 9) }"#;
//! assert_eq!(plan.rewrite("crops.ron", crops).unwrap(), "{\n\"turnip\": (days: 4),\n}");
//! assert!(plan.unused().is_empty());
//! ```

use std::borrow::Cow;
use std::collections::BTreeSet;
use std::fmt;
use std::panic::{RefUnwindSafe, UnwindSafe};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::matches;

mod ron;

pub use ron::{keep_entries, strip_comments};

/// What is wrong at a line of a text: of a cut list, or of a RON file.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct LineError {
    /// The line, from 1.
    pub line: usize,
    /// What is wrong with it.
    pub message: String,
}

impl fmt::Display for LineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}: {}", self.line, self.message)
    }
}

impl std::error::Error for LineError {}

/// Why a file couldn't be cut.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Error {
    /// The file.
    pub path: String,
    /// The list's line that asked for the cut, from 1; `None` when no line
    /// did (RON that can't be read, a [`Rule`]'s own error).
    pub line: Option<usize>,
    /// Why.
    pub message: String,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(line) = self.line {
            write!(f, "line {line}: ")?;
        }
        write!(f, "{}: {}", self.path, self.message)
    }
}

impl std::error::Error for Error {}

/// A game's own rule on top of a list ([`Plan::with`]): what a list's lines
/// can't say, such as a translation that goes with the file it translates.
///
/// The [`Plan`] a rule is handed is the list alone, with no rule: asking it
/// about another file ([`Plan::left_out`], [`Plan::keeps_entry`]) never comes
/// back to the rule, and uses up no line. [`keep_entries`] trims the file by
/// its entries.
pub trait Rule: fmt::Debug + Send + Sync + UnwindSafe + RefUnwindSafe {
    /// Whether the file at `path` is left out: `None` leaves it to the next
    /// rule, then to the list.
    fn left_out(&self, path: &str, list: &Plan) -> Option<bool>;

    /// The file at `path` cut further: `text` is without its comments if it
    /// is RON, and holds what the `keep` lines keep. `None` leaves it as it
    /// is; an error, in words, fails the build.
    fn rewrite(&self, path: &str, text: &str, list: &Plan) -> Result<Option<String>, String>;
}

/// What one line of a list does.
#[derive(Debug)]
enum Does {
    LeaveOut(String),
    KeepBack(String),
    Keep {
        path: String,
        field: Option<String>,
        keys: Vec<String>,
    },
    Swap {
        path: String,
        old: String,
        new: String,
    },
}

/// A `keep` line's number, and its keys.
type Keep<'p> = (usize, &'p [String]);

/// A line of a list, and its number.
#[derive(Debug)]
struct Line {
    number: usize,
    does: Does,
}

/// A parsed cut list, with a game's own rules on top.
#[derive(Debug)]
#[non_exhaustive]
pub struct Plan {
    lines: Arc<[Line]>,
    rules: Vec<Arc<dyn Rule>>,
    /// Whether each line has matched something.
    used: Vec<AtomicBool>,
}

impl Plan {
    /// Reads the list `text`; the error is every line it can't read.
    pub fn parse(text: &str) -> Result<Self, Vec<LineError>> {
        let mut lines = Vec::new();
        let mut errors = Vec::new();
        for (number, line) in (1..).zip(text.lines().map(str::trim)) {
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            match parse_line(line) {
                Ok(does) => lines.push(Line { number, does }),
                Err(what) => errors.push(LineError {
                    line: number,
                    message: format!("{what}: `{line}`"),
                }),
            }
        }
        if errors.is_empty() {
            Ok(Self::of(lines.into()))
        } else {
            Err(errors)
        }
    }

    /// A plan of `lines`, none used yet, with no rule.
    fn of(lines: Arc<[Line]>) -> Self {
        Self {
            used: lines.iter().map(|_| AtomicBool::new(false)).collect(),
            lines,
            rules: Vec::new(),
        }
    }

    /// Adds a game's own rule, asked after those added before it.
    #[must_use]
    pub fn with(self, rule: impl Rule + 'static) -> Self {
        self.with_shared(Arc::new(rule))
    }

    /// Adds a rule a [`Table`](crate::Table) holds.
    pub(crate) fn with_shared(mut self, rule: Arc<dyn Rule>) -> Self {
        self.rules.push(rule);
        self
    }

    /// Each line, and whether it was used.
    fn lines(&self) -> impl Iterator<Item = (&Line, &AtomicBool)> {
        self.lines.iter().zip(&self.used)
    }

    /// Whether the edition leaves out the file at `path`: the first rule
    /// that says, or else the list.
    pub fn left_out(&self, path: &str) -> bool {
        let mut out = false;
        for (line, used) in self.lines() {
            if let Does::LeaveOut(named) = &line.does
                && names(named, path)
            {
                used.store(true, Ordering::Relaxed);
                out = true;
            }
        }
        let mut back = false;
        for (line, used) in self.lines() {
            if let Does::KeepBack(named) = &line.does
                && out
                && names(named, path)
            {
                used.store(true, Ordering::Relaxed);
                back = true;
            }
        }
        let list = Self::of(Arc::clone(&self.lines));
        let ruled = self.rules.iter().find_map(|r| r.left_out(path, &list));
        ruled.unwrap_or(out && !back)
    }

    /// Whether the list's `keep` lines for the file at `path` keep its entry
    /// `key`: a line keeps the keys it names and those made from them with a
    /// `.` (`turnip` keeps `turnip.plural`), whichever field it names. `None`
    /// when no `keep` line names the file, so it is whole. The list alone
    /// answers, not a [`Rule`], and asking uses no line, so
    /// [`unused`](Self::unused) still finds a stale one.
    ///
    /// ```
    /// use shuyi_embed::cut::{Plan, Rule, keep_entries};
    ///
    /// /// The descriptions of the crops the list keeps.
    /// #[derive(Debug)]
    /// struct Descriptions;
    ///
    /// impl Rule for Descriptions {
    ///     fn left_out(&self, _: &str, _: &Plan) -> Option<bool> {
    ///         None
    ///     }
    ///
    ///     fn rewrite(&self, path: &str, text: &str, list: &Plan) -> Result<Option<String>, String> {
    ///         if path != "text/crops.ron" {
    ///             return Ok(None);
    ///         }
    ///         keep_entries(text, None, "crop", |crop| {
    ///             list.keeps_entry("data/crops.ron", crop) != Some(false)
    ///         })
    ///         .map(Some)
    ///     }
    /// }
    ///
    /// let plan = Plan::parse("keep data/crops.ron: turnip").unwrap().with(Descriptions);
    /// let text = r#"[(crop: "turnip", text: "Round."), (crop: "melon", text: "Sweet.")]"#;
    /// let cut = plan.rewrite("text/crops.ron", text).unwrap();
    /// assert_eq!(cut, "[\n(crop: \"turnip\", text: \"Round.\"),\n]");
    /// ```
    #[must_use]
    pub fn keeps_entry(&self, path: &str, key: &str) -> Option<bool> {
        self.lines
            .iter()
            .filter_map(|line| match &line.does {
                Does::Keep { path: of, keys, .. } if of == path => {
                    Some(keys.iter().any(|name| dotted(name, key)))
                }
                _ => None,
            })
            .reduce(|kept, here| kept || here)
    }

    /// The edition's copy of the file at `path`, which holds `text`:
    /// borrowed when nothing in it changes.
    pub fn rewrite<'t>(&self, path: &str, text: &'t str) -> Result<Cow<'t, str>, Error> {
        let error = |line, message| Error {
            path: path.to_owned(),
            line,
            message,
        };
        let mut out = Cow::Borrowed(text);
        if is_ron(path) {
            out = strip_comments(text).map_err(|e| error(None, e.to_string()))?;
        }
        for (field, keeps) in self.keeps(path) {
            let cut = keep(&out, field, &keeps).map_err(|(line, why)| error(Some(line), why))?;
            out = Cow::Owned(cut);
        }
        let list = Self::of(Arc::clone(&self.lines));
        for rule in &self.rules {
            let cut = rule.rewrite(path, &out, &list);
            if let Some(cut) = cut.map_err(|why| error(None, why))? {
                out = Cow::Owned(cut);
            }
        }
        for (line, used) in self.lines() {
            if let Does::Swap { path: of, old, new } = &line.does
                && of == path
            {
                let times = out.matches(old.as_str()).count();
                if times != 1 {
                    let why = format!("`{old}` is there {times} times, not once");
                    return Err(error(Some(line.number), why));
                }
                out = Cow::Owned(out.replacen(old.as_str(), new, 1));
                used.store(true, Ordering::Relaxed);
            }
        }
        Ok(out)
    }

    /// [`rewrite`](Self::rewrite) of a file's `bytes`; `None` when nothing in
    /// it changes, as in a picture or a sound, which holds no text to cut.
    pub(crate) fn rewrite_bytes(&self, path: &str, bytes: &[u8]) -> Result<Option<String>, Error> {
        match std::str::from_utf8(bytes) {
            Ok(text) => {
                let cut = self.rewrite(path, text)?;
                Ok((cut != text).then(|| cut.into_owned()))
            }
            // Its comments would ship.
            Err(_) if is_ron(path) => Err(Error {
                path: path.to_owned(),
                line: None,
                message: "it isn't UTF-8".to_owned(),
            }),
            Err(_) => Ok(None),
        }
    }

    /// The `keep` lines of the file at `path`, now used, by field in the
    /// list's order.
    fn keeps(&self, path: &str) -> Vec<(Option<&str>, Vec<Keep<'_>>)> {
        let mut fields: Vec<(Option<&str>, Vec<Keep<'_>>)> = Vec::new();
        for (line, used) in self.lines() {
            if let Does::Keep {
                path: of,
                field,
                keys,
            } = &line.does
                && of == path
            {
                used.store(true, Ordering::Relaxed);
                let (field, keep) = (field.as_deref(), (line.number, keys.as_slice()));
                match fields.iter_mut().find(|(known, _)| *known == field) {
                    Some((_, keeps)) => keeps.push(keep),
                    None => fields.push((field, vec![keep])),
                }
            }
        }
        fields
    }

    /// The lines that have matched nothing so far. Ask once every file has
    /// gone through [`left_out`](Self::left_out), and each one kept through
    /// [`rewrite`](Self::rewrite).
    pub fn unused(&self) -> Vec<LineError> {
        self.lines()
            .filter(|(_, used)| !used.load(Ordering::Relaxed))
            .map(|(line, _)| LineError {
                line: line.number,
                message: match &line.does {
                    Does::LeaveOut(path) => format!("`{path}` names no file"),
                    Does::KeepBack(path) => {
                        format!("`+ {path}` names no file that a line leaves out")
                    }
                    Does::Keep { path, .. } | Does::Swap { path, .. } => {
                        format!("`{path}` is cut, but the edition doesn't hold it")
                    }
                },
            })
            .collect()
    }
}

/// Reads one line of a list, neither blank nor a comment.
fn parse_line(line: &str) -> Result<Does, &'static str> {
    if let Some(path) = line.strip_prefix('+') {
        return one_path(path.trim()).map(Does::KeepBack);
    }
    if let Some(rest) = line.strip_prefix("keep ") {
        let (head, keys) = rest.split_once(':').ok_or("no `:` after the file")?;
        let mut head = head.split_whitespace().map(str::to_owned);
        let path = head.next().ok_or("no file")?;
        let field = head.next();
        if head.next().is_some() {
            return Err("more than a file and one field before the `:`");
        }
        if !is_ron(&path) {
            return Err("`keep` cuts only a `.ron` file");
        }
        let keys: Vec<String> = keys.split_whitespace().map(str::to_owned).collect();
        if keys.is_empty() {
            return Err("no entry to keep");
        }
        return Ok(Does::Keep { path, field, keys });
    }
    if let Some(rest) = line.strip_prefix("swap ") {
        let (path, swap) = rest.split_once(':').ok_or("no `:` after the file")?;
        let (old, new) = swap.split_once("=>").ok_or("no `=>`")?;
        let (path, old) = (path.trim(), old.trim());
        if path.is_empty() {
            return Err("no file");
        }
        if old.is_empty() {
            return Err("no text to replace");
        }
        return Ok(Does::Swap {
            path: path.to_owned(),
            old: old.to_owned(),
            new: new.trim().to_owned(),
        });
    }
    one_path(line).map(Does::LeaveOut)
}

/// `path`, if it is one: no spaces, so a misspelt `keep` isn't read as one.
fn one_path(path: &str) -> Result<String, &'static str> {
    if path.is_empty() || path.contains(char::is_whitespace) {
        return Err("not a path, `+ path`, `keep file: …` or `swap file: … => …`");
    }
    Ok(path.to_owned())
}

/// Whether a line's `named` names the file at `path`: `folder/` does every
/// file below it, anything else is a pattern.
fn names(named: &str, path: &str) -> bool {
    match named.strip_suffix('/') {
        Some(folder) => matches(&format!("{folder}/*/**"), path),
        None => matches(named, path),
    }
}

/// Whether the file at `path` is RON, by its extension.
fn is_ron(path: &str) -> bool {
    path.rsplit_once('.')
        .is_some_and(|(_, extension)| extension.eq_ignore_ascii_case("ron"))
}

/// `text` with only the entries that `keeps`, a list's lines for one field,
/// name; the error is the line at fault, and why.
fn keep(text: &str, field: Option<&str>, keeps: &[Keep<'_>]) -> Result<String, (usize, String)> {
    let mut found = BTreeSet::new();
    let cut = ron::keep_entries(text, field, "id", |key| {
        let named = keeps.iter().flat_map(|(_, keys)| *keys);
        let mut kept = false;
        for name in named.filter(|name| dotted(name, key)) {
            found.insert(name.as_str());
            kept = true;
        }
        kept
    });
    let cut = cut.map_err(|why| (keeps[0].0, why))?;
    for (line, keys) in keeps {
        if let Some(missing) = keys.iter().find(|key| !found.contains(key.as_str())) {
            return Err((*line, format!("`{missing}` is no entry")));
        }
    }
    Ok(cut)
}

/// Whether `key` is `name`, or made from it with a `.` (`turnip.plural`).
fn dotted(name: &str, key: &str) -> bool {
    key.strip_prefix(name)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with('.'))
}

#[cfg(test)]
mod tests;
