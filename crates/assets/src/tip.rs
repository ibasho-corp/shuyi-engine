//! One-time contextual tips: what triggers each and what it says. The
//! game's own type names its triggers; its screens decide when one has
//! happened and remember which tips were seen. A tip's text names keys with
//! placeholders (`{Confirm}`), filled in with the player's keys when shown.
//! A tip may keep its instructions apart from its text (`how`): a game whose
//! tips are spoken by a recorded voice keeps the keys there, since a clip
//! made ahead of time can't say a key the player rebound.
use crate::prelude::*;

use alloc::collections::BTreeSet;
use core::fmt::Debug;

use serde::Deserialize;
use serde::de::DeserializeOwned;

use crate::error::ContentError;
use crate::font::CellWidths;
use crate::lang::text_width;
use crate::message::{DEVICE, Message, TARGET};
use crate::ron::parse_ron;
use shuyi_core::text::{Part, split_tokens};

/// How much text a tip's box holds, in cells.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct TipLimits {
    /// Most text lines a tip may have.
    pub text_lines: usize,
    /// Longest text line, before placeholders are filled in.
    pub line_chars: usize,
    /// Longest tip title.
    pub title_chars: usize,
    /// Most lines of a tip's `how`; 0 if the game's tips have none.
    pub how_lines: usize,
}

impl TipLimits {
    /// A box of `text_lines` lines of `line_chars` cells: a width then a
    /// height, as [`DialogueLimits::new`](crate::dialogue::DialogueLimits::new)
    /// takes them. A title as long as a line, and no `how`.
    #[must_use]
    pub const fn new(line_chars: usize, text_lines: usize) -> Self {
        Self {
            text_lines,
            line_chars,
            title_chars: line_chars,
            how_lines: 0,
        }
    }

    /// The same box, its title at most `title_chars` long.
    #[must_use]
    pub const fn with_title_chars(mut self, title_chars: usize) -> Self {
        self.title_chars = title_chars;
        self
    }

    /// The same box, a tip's `how` at most `how_lines` lines.
    #[must_use]
    pub const fn with_how_lines(mut self, how_lines: usize) -> Self {
        self.how_lines = how_lines;
        self
    }
}

/// One tip; `T` is the game's triggers.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
#[serde(bound = "T: DeserializeOwned")]
#[non_exhaustive]
pub struct Tip<T> {
    /// Stable id (`snake_case`); what is remembered once the tip was seen.
    pub id: String,
    /// What makes it appear.
    pub trigger: T,
    /// Shown in the box's border.
    pub title: String,
    /// The body: lines separated by `\n`, with `{Action}` placeholders
    /// for key names. A message (ADR-0127): it may choose its words by
    /// the device the player pressed last,
    /// `{device, select, playdate {…} other {…}}`.
    pub text: String,
    /// What to do, apart from the text: plain instructions, lines
    /// separated by `\n`, with `{Action}` placeholders. Written `how:
    /// "..."`; `None` if the tip has none.
    #[serde(default, deserialize_with = "some_name")]
    pub how: Option<String>,
    /// The expression of whoever speaks the tip while it shows, if it
    /// names one. Written `face: "sad"`.
    #[serde(default, deserialize_with = "some_name")]
    pub face: Option<String>,
}

/// A name written plainly (`face: "sad"`, not `Some("sad")`).
fn some_name<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<String>, D::Error> {
    String::deserialize(d).map(Some)
}

impl<T> Tip<T> {
    /// The expression while the tip shows: its own, else `default`.
    pub fn face_or<'a>(&'a self, default: &'a str) -> &'a str {
        self.face.as_deref().unwrap_or(default)
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
#[serde(bound = "T: DeserializeOwned")]
struct RawFile<T> {
    tips: Vec<Tip<T>>,
}

/// Every tip, in file order.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct TipTable<T> {
    /// The tips.
    pub tips: Vec<Tip<T>>,
}

impl<T> TipTable<T> {
    /// The table of `tips`, in file order.
    #[must_use]
    pub const fn new(tips: Vec<Tip<T>>) -> Self {
        Self { tips }
    }
}

impl<T> Default for TipTable<T> {
    fn default() -> Self {
        Self { tips: Vec::new() }
    }
}

impl<T: PartialEq + Copy> TipTable<T> {
    /// The tip that `trigger` shows, if the file has one.
    pub fn for_trigger(&self, trigger: T) -> Option<&Tip<T>> {
        self.tips.iter().find(|t| t.trigger == trigger)
    }
}

/// What [`from_source`] checks tips against besides their box: which
/// placeholders exist, and what is wrong with a tip's face.
#[non_exhaustive]
pub struct TipRules<'a> {
    /// How much text the box holds.
    pub limits: TipLimits,
    /// How many cells each character takes, which the limits count: the
    /// font atlas's ([`CellWidths::of`]), or [`CellWidths::NARROW`].
    pub widths: &'a CellWidths,
    /// Whether `{name}` is a placeholder the game fills in. The built-in
    /// `device` and `target` always are.
    pub placeholder: &'a dyn Fn(&str) -> bool,
    /// What is wrong with a tip showing the face `face` (its own, or the
    /// game's default), if anything.
    pub face_problem: &'a dyn Fn(&str) -> Option<String>,
    /// The face of a tip that names none.
    pub default_face: &'a str,
}

impl<'a> TipRules<'a> {
    /// Tips in a box of `limits`, measured by `widths`, their
    /// placeholders the ones `placeholder` accepts, their faces judged by
    /// `face_problem`, and `default_face` for a tip that names none.
    #[must_use]
    pub const fn new(
        limits: TipLimits,
        widths: &'a CellWidths,
        placeholder: &'a dyn Fn(&str) -> bool,
        face_problem: &'a dyn Fn(&str) -> Option<String>,
        default_face: &'a str,
    ) -> Self {
        Self {
            limits,
            widths,
            placeholder,
            face_problem,
            default_face,
        }
    }
}

/// Parses and validates tips `source`, attributing errors to `file`: ids
/// are lowercase and used once, a trigger has one tip, the title fits
/// `rules`' box, the text and the how are messages and each text they can
/// show ([`Message::forms`]) fits the box, every placeholder is one of the
/// game's and every face is fine by the game. Reports every problem
/// found.
pub fn from_source<T: DeserializeOwned + Debug + Ord>(
    file: &str,
    source: &str,
    rules: &TipRules<'_>,
) -> Result<TipTable<T>, Vec<ContentError>> {
    let TipLimits {
        text_lines,
        line_chars,
        title_chars,
        how_lines,
    } = rules.limits;
    let raw: RawFile<T> = parse_ron(file, source).map_err(|e| vec![e])?;
    let mut errors = Vec::new();
    let mut ids = BTreeSet::new();
    let mut triggers = BTreeSet::new();
    for tip in &raw.tips {
        let mut err = |message: String| {
            errors.push(ContentError::new(
                file,
                format!("tip \"{}\": {message}", tip.id),
            ));
        };
        let id_ok = !tip.id.is_empty()
            && tip
                .id
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_');
        if !id_ok {
            err("the id must be lowercase letters, digits and `_`".into());
        }
        if !ids.insert(tip.id.as_str()) {
            err("the id is used twice".into());
        }
        if !triggers.insert(&tip.trigger) {
            err(format!("{:?} already has a tip", tip.trigger));
        }
        if tip.title.is_empty() || text_width(&tip.title, rules.widths) > title_chars {
            err(format!("the title must be 1 to {title_chars} cells"));
        }
        let mut problems = Vec::new();
        let texts = [
            ("text", Some(&tip.text), text_lines),
            ("how", tip.how.as_ref(), how_lines),
        ];
        for (what, text, most) in texts {
            let Some(text) = text else {
                continue;
            };
            let message = match Message::parse(text) {
                Ok(message) => message,
                Err(e) => {
                    problems.push(format!("the {what} isn't a message: {e}"));
                    continue;
                }
            };
            for form in message.forms() {
                let lines: Vec<&str> = form.lines().collect();
                if lines.is_empty() || lines.len() > most {
                    problems.push(format!("the {what} must have 1 to {most} lines"));
                }
                for line in lines {
                    if text_width(line, rules.widths) > line_chars {
                        problems.push(format!("a text line is over {line_chars} cells: {line:?}"));
                    }
                }
            }
            for name in message.names() {
                if ![DEVICE, TARGET].contains(&name) && !(rules.placeholder)(name) {
                    problems.push(format!("unknown placeholder {{{name}}}"));
                }
            }
        }
        let mut seen = BTreeSet::new();
        for problem in problems {
            if seen.insert(problem.clone()) {
                err(problem);
            }
        }
        if let Some(problem) = (rules.face_problem)(tip.face_or(rules.default_face)) {
            err(problem);
        }
    }
    if errors.is_empty() {
        Ok(TipTable { tips: raw.tips })
    } else {
        Err(errors)
    }
}

/// The names of the arguments of the message `text`
/// ([`Message::names`]), each once, in the order first used:
/// `{Confirm} {n, plural, one {#} other {# {Cancel}}}` gives `Confirm`,
/// `n`, `Cancel`. For a text that isn't a message, the names between
/// braces, in order ([`split_tokens`]), an unclosed `{` ignored.
pub fn placeholders(text: &str) -> Vec<&str> {
    match Message::parse(text) {
        Ok(message) => message.names(),
        Err(_) => split_tokens(text)
            .filter_map(|part| match part {
                Part::Token(name) => Some(name),
                Part::Text(_) | Part::Unclosed(_) => None,
            })
            .collect(),
    }
}

#[cfg(test)]
mod tests;
